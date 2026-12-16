# Kamikaze CORE (rust/core) — raport

Commit atacat: `70e9374`. Toate masuratorile de timp sunt in **debug** (regula: fara
`--release`), pe o masina incarcata de alti 5 agenti; contau raporturile la dublare, nu
valorile absolute. Reproducerile au stat in fisiere temporare
`rust/core/tests/kamikaze_core_*.rs`, sterse la final.

Ce a rezistat (nu se mai cauta acolo): 0 panici pe 29^3 combinatii de fragmente
patologice (BOM, NUL, CR singur, NEL, U+2028, `'`/`[`/`"`/`/*` neinchise, emoji, CJK,
`CASE`/`END`/`BEGIN` orfane) trecute prin `aliniaza_cu`, `compune`, `aplica_blocuri`,
`aplica_blocuri_la`+`loc_la_linie`, `pregateste_afisare`, `normalizeaza`,
`structura::verifica`, `script::analizeaza`, `antet_create`, `clasifica_diferente`,
`plasari_aliniere`, `marcaje_pe_linii`. Fuzz propriu (1500 perechi, fragmente cu CRLF in
siruri, `N'..'` Unicode, `[end]`/`"begin"`, tab-uri, linii goale in instructiuni):
`compune` cu nimic aplicat = dreapta octet cu octet in 1500/1500; `rezumat_rapid` ==
`rezumat_diff` in 1500/1500; nicio linie aplicata pierduta de `aplica_blocuri`. B-4 din
auditul clever-cerf (antet rupt de linie goala) e reparat. Segmentarea pe 100.000 de
linii, 20.000 de `UPDATE` fara `SET`, 20.000 de `IF`, 3.000 de cursoare: liniara.

---

### K-CORE-1: `analizeaza` nu vede DML-ul de dupa `SET ... ON` fara `;`
- Gravitate: MARE
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:1070 (`date`: `if e_unul(inainte, &["on", "for", "then"])`)
- Ce se intampla: garda care sare peste `ON DELETE CASCADE` / `FOR UPDATE` se uita doar
  la jetonul dinainte. `ON`-ul de la capatul lui `SET NOCOUNT ON`, `SET XACT_ABORT ON`,
  `SET IDENTITY_INSERT dbo.T ON` (fara `;`, cum se scrie de obicei) face ca urmatorul
  `DELETE` / `INSERT` / `UPDATE` / `MERGE` / `TRUNCATE` sa nu existe pentru analiza.
  Previzualizarea scriptului de deploy nu arata tabelul atins.
- Reproducere: `analizeaza("SET NOCOUNT ON\nDELETE FROM dbo.Clienti")` -> 0 instructiuni
  (cu `ON;` -> 1). La fel `SET IDENTITY_INSERT dbo.T ON\nINSERT INTO dbo.T (id) VALUES (1)`,
  `SET XACT_ABORT ON\nTRUNCATE TABLE dbo.Facturi`, `SET NOCOUNT ON\nMERGE dbo.A ...`,
  `SET NOCOUNT ON\nUPDATE x SET a=1 FROM dbo.A x` -> toate 0.
- Ce ar trebui: garda sa ceara contextul real (`ON DELETE`/`ON UPDATE` in definitie de FK,
  `FOR UPDATE OF` in cursor, `THEN` in MERGE), nu orice `ON`; `sesiune_din` sa consume si
  `SET <optiune> <nume> ON` (IDENTITY_INSERT). Caz nou in `tests/date/scripturi/`.

### K-CORE-2: numele pe 3-4 parti pierd baza si serverul; operatia e pusa pe baza analizata
- Gravitate: MARE
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:296 (`schema_si_nume`), `Instructiune` n-are camp de baza
  proprie; consumat in module/diff-obiecte/src/analiza_script.rs:524 (`decide.baza`)
- Ce se intampla: `DROP TABLE AltaBaza.dbo.Clienti` iese `Stergere dbo.Clienti baza=B`
  (baza din `USE`). Daca B are si ea `dbo.Clienti`, previzualizarea spune „exista in baza;
  scriptul il sterge" pentru un tabel pe care scriptul nu-l atinge, iar stergerea reala, din
  alta baza, nu apare ca `AltaBaza` nicaieri. La fel `DELETE FROM Srv.AltaBaza.dbo.Facturi`
  (linked server).
- Reproducere: `analizeaza("USE B\nGO\nDROP TABLE AltaBaza.dbo.Clienti\nDELETE FROM Srv.AltaBaza.dbo.Facturi")`
  -> `Stergere Tabel dbo.Clienti baza=Some("B")`, `Date(DELETE) Tabel dbo.Facturi baza=Some("B")`.
- Ce ar trebui: partea de baza (si server) din nume sa ajunga in `Instructiune` si sa bata
  `USE`-ul; analiza sa le treaca la `AltaBaza` / „alt server".

### K-CORE-3: `GO` despartit cu CR singur ascunde tot restul liniei fizice
- Gravitate: MARE
- Stare: CONFIRMAT (inconsistenta interna; comportamentul SSMS pe CR singur e premisa
  proiectului, din comentariul lui `linii_go`)
- Unde: rust/core/src/script.rs:620-627 (`text`: taiere pe `split('\n')`), vs
  rust/core/src/lexer.rs:155-165 (`linii_go` gaseste `GO` si dupa `\r`)
- Ce se intampla: `linii_go` raporteaza linia fizica (pe `\n`) ca linie `GO`; `text()`
  inchide batch-ul la **inceputul** liniei si reporneste dupa **sfarsitul** ei. Tot ce sta
  pe linia fizica — si inainte si dupa `GO` — nu mai e analizat. Un fisier salvat cu CR
  (Mac clasic, unele unelte) devine o singura linie: scriptul intreg dispare din analiza.
- Reproducere: `analizeaza("SELECT 1\rGO\rDROP TABLE dbo.Clienti")` -> 0 instructiuni.
  Fara `GO` (`"SELECT 1\rDROP TABLE dbo.Clienti"`) -> 1 instructiune.
- Ce ar trebui: aceeasi notiune de capat de linie in `linii_go` si in `text()` (taiere pe
  bucatile `\r`/NEL/U+2028 si in `text`, cu pozitiile lor), sau refuz explicit al
  scriptului cu terminatori ne-`\n`.

### K-CORE-4: forme uzuale de SQL dinamic trec nevazute
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:813-850 (`dinamic`)
- Ce se intampla: se recunosc doar `EXEC('...')` si `EXEC [schema.]sp_executesql [@statement =] N'...'`.
  Scapa: (a) `sp_executesql N'...'` fara `EXEC` ca prima instructiune a batch-ului (valid
  in T-SQL); (b) `EXEC @r = sp_executesql N'...'`; (c) `EXEC sp_executesql @stmt = N'...'` —
  parametrul real se numeste `@stmt`, `@statement` nu exista; codul da avertizarea falsa
  „SQL dinamic din variabila"; (d) `EXEC("DROP TABLE ...")` cu `QUOTED_IDENTIFIER OFF` (sirul
  in ghilimele e jeton `Identificator`), fara nicio avertizare.
- Reproducere: fiecare din `"GO\nsp_executesql N'DROP TABLE dbo.Clienti'"`,
  `"EXEC @r = sp_executesql N'DROP TABLE dbo.Clienti'"`,
  `"SET QUOTED_IDENTIFIER OFF\nGO\nEXEC(\"DROP TABLE dbo.Clienti\")"` -> 0 instructiuni, 0
  avertizari; `@stmt =` -> 0 instructiuni + avertizarea despre variabila.
- Ce ar trebui: `@stmt`; `EXEC @var =`; apel fara `EXEC` la inceput de batch; sir in
  ghilimele cand `quoted_identifier == Some(false)`; in orice alt caz neinteles, avertizare.

### K-CORE-5: numele unui CTE ascunde tabelul cu acelasi nume in tot restul batch-ului
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:673 (`self.cte.clear()` doar la batch nou), :1111
- Ce se intampla: un CTE traieste doar in instructiunea lui; aici numele ramane pana la
  `GO`. Orice `DELETE`/`UPDATE`/`INSERT` ulterior pe tabelul real cu acelasi nume e sarit.
- Reproducere: `analizeaza("WITH Clienti AS (SELECT 1 AS x)\nSELECT * FROM Clienti;\nDELETE FROM Clienti;")`
  -> 0 instructiuni (`DELETE FROM Clienti` e pe tabelul real).
- Ce ar trebui: setul de CTE golit la sfarsitul instructiunii care il foloseste (`;` sau
  urmatorul inceput de instructiune de nivel 0).

### K-CORE-6: `fara_sqlcmd` goleste linii din interiorul sirurilor si schimba lexarea
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:453 (`fara_sqlcmd`)
- Ce se intampla: orice linie care incepe cu `:` + litera e inlocuita cu spatii, si cand e
  in interiorul unui sir sau comentariu pe mai multe linii. Daca linia golita continea
  apostroful de inchidere, sirul nu se mai inchide si inghite restul scriptului.
- Reproducere: `analizeaza("PRINT 'x\n:a' DROP TABLE dbo.Clienti")` -> 0 instructiuni (in
  SSMS, mod normal, `DROP TABLE` ruleaza).
- Ce ar trebui: golire doar pentru liniile care incep in cod (pozitia de inceput a liniei
  in afara oricarui segment non-cod din `lexer::segmente`).

### K-CORE-7: comenzi distructive in afara obiectelor nu dau nici instructiune, nici avertizare
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:1289 (`drop`: fel necunoscut -> `i + 1` tacut),
  `FelObiect::din_cuvant`
- Ce se intampla: `DROP DATABASE`, `ALTER DATABASE ... SET SINGLE_USER`, `DROP USER`,
  `DROP LOGIN`, `EXEC xp_cmdshell '...'` trec fara urma. Previzualizarea unui script de
  deploy care le contine arata „nimic deosebit".
- Reproducere: `analizeaza("DROP DATABASE Productie\nALTER DATABASE B SET SINGLE_USER\nDROP USER u\nDROP LOGIN l\nEXEC xp_cmdshell 'del c:\\*'")`
  -> 0 instructiuni, 0 avertizari.
- Ce ar trebui: cel putin o avertizare pe `DROP`/`ALTER` de fel necunoscut si pe
  `xp_cmdshell`/`SHUTDOWN`/`KILL`/`RESTORE`.

### K-CORE-8: comentariul `--` se inchide doar la `\n`; `normalizeaza` si `analizeaza` nu sunt de acord pe CR singur
- Gravitate: MEDIU
- Stare: SUSPECTAT (nu am SQL Server; inconsistenta interna e CONFIRMATA)
- Unde: rust/core/src/lexer.rs:68-74
- Ce se intampla: in `SELECT 1 -- x\rDROP TABLE t`, lexerul pune `DROP TABLE t` in
  comentariu. `normalizeaza` face intai `\r` -> `\n` (`unifica_linii`) si vede `DROP` ca
  cod; `script::analizeaza`, `structura`, `pregateste_afisare` (care lucreaza pe
  `segmente` inainte de unificare) nu. Daca SQL Server inchide `--` si la CR (cred ca da,
  nu pot verifica), analiza scriptului ascunde o comanda care ruleaza.
- Reproducere: `analizeaza("SELECT 1 -- nimic\rDROP TABLE dbo.Clienti")` -> 0 instructiuni;
  `normalizeaza("SELECT 1 -- x\rDROP TABLE t") != normalizeaza("SELECT 1")`.
- Ce ar trebui: de verificat pe server; apoi un singur raspuns, in lexer, pentru CR singur.

### K-CORE-9: „Aplica" pe un `END` mutat il dubleaza; dezechilibreaza BEGIN/END (4c)
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/aliniere.rs:741-830 (`compune_plasat`) + plasarea blocului `Mutat`
  banal (`plasari` da `inlocuieste: false` pentru capatul din Martor)
- Ce se intampla: refactorul obisnuit „corpul WHILE-ului mai cuprinde o instructiune" iese
  corect „1 mutate", dar „Aplica" pe grup **insereaza** `END`-ul la noul loc fara sa-l
  scoata pe cel vechi: dupa un singur Aplica textul are doua `END` la un `BEGIN`. Abia a
  doua trecere („1 adaugate") repara. Invarianta 4c („o diferenta aplicata singura nu
  dezechilibreaza BEGIN/END") cade pe T-SQL valid. Pe un text dreapta cu structura
  stricata (`BEGIN CATCH`/`END TRY` inversate) nu converge deloc: fiecare Aplica mai
  adauga un `END TRY` (rezumat „1 mutate" -> „1 adaugate, 1 mutate" -> „2 adaugate, ...").
- Reproducere: Martor `CREATE PROC dbo.p AS\nWHILE @i < 3\nBEGIN\nSET @i = @i + 1\nEND\nSELECT @i\nPRINT @i`,
  Modificata `...\nBEGIN\nSET @i = @i + 1\nSELECT @i\nEND\nPRINT @i`;
  `aplica_blocuri(st, dr, false, &[3])` -> `...BEGIN\nSET @i = @i + 1\nEND\nSELECT @i\nEND\nPRINT @i`.
  Neconvergenta: Martor `BEGIN TRY\nSELECT 1\nEND TRY\nBEGIN CATCH\nSELECT 2\nEND CATCH`,
  Modificata cu liniile 3-4 ale corpului inversate (`BEGIN CATCH\nEND TRY`): 4 pasi, 4
  `END TRY` in plus.
- Ce ar trebui: aplicarea unui `Mutat` sa scoata si capatul din dreapta (perechea
  `mutat_cu`), ca un singur grup; test de proprietate „dupa un grup aplicat, echilibrul
  BEGIN/END al rezultatului e al Martorului sau al Modificatei".

### K-CORE-10: diff-ul din interiorul unui bloc e patratic pe linii lungi (fara plafon)
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/diff.rs:170 (`diff_intra_cu`: `SequenceMatcher` pe toti tokenii,
  `autojunk=False`)
- Ce se intampla: un `WHERE id IN (...)` pe o singura linie, cu valorile schimbate,
  costa patratic in `aliniaza` (ce face editorul la deschidere). Nu exista echivalentul
  lui `MAX_PRODUS_LINII`/`MAX_PRODUS_ALINIERE` la nivel de token, iar `tests/cost.rs` nu-l
  acopera. `rezumat_rapid` ramane liniar (nu intra in bloc), deci lista e rapida si
  editorul ingheata.
- Reproducere (debug): `IN` cu 1000/2000/4000/8000 de valori (3/6/12/24 KB), alta lista
  in dreapta: `aliniaza` 0,48 s / 1,75 s / 6,8 s / 27,3 s (x4 la dublare). O linie de 600 KB
  (`, a` x100.000 vs `, b` x100.000): peste 10 minute, oprit de mine.
- Ce ar trebui: plafon pe `len(ta) * len(tb)` cu cadere pe marcarea intregului bloc
  (raportata, ca `blocuri_nealiniate`), si garda in `tests/cost.rs` pe pasii lui seqmatch.

### K-CORE-11: `structura::verifica` e patratic in numarul de probleme
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/core/src/structura.rs:100 (`linie_la` numara `\n` de la inceputul textului la
  fiecare problema)
- Ce se intampla: un text cu multe paranteze / blocuri neinchise (ex. un text final lipit
  gresit) blocheaza verificarea; e chemata in deploy (`deploy.rs:101`), in fereastra
  (`app/src/rutare.rs:760`) si in cli.
- Reproducere (debug): `structura::verifica(&"(\n".repeat(50_000))` (100 KB) -> 32,9 s.
- Ce ar trebui: indexul de capete de linie + cautare binara (exact ce s-a facut deja in
  `script::linia`).

### K-CORE-12: `structura` nu vede sirurile / identificatorii neinchisi care se termina in delimitator dublat
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/structura.rs:247 (`inchis`), :141
- Ce se intampla: `'abc''` (apostroful final e dublat, deci sirul nu se inchide), `[a]]`,
  `"a""` si un comentariu imbricat neinchis care se termina in `*/` (`/* a /* b */` la
  final) sunt socotite inchise; lexerul le-a intins pana la capat, deci tot codul de dupa
  e „sir"/„comentariu" fara nicio problema raportata.
- Reproducere: `structura::verifica("SELECT 'abc''")`, `("SELECT [a]]")`, `("SELECT \"a\"\"")` -> `[]`.
- Ce ar trebui: lexerul sa spuna explicit daca segmentul s-a inchis (camp in `Segment`),
  in loc ca `structura` sa ghiceasca din ultimul caracter.
- Reparat: 3611b1d (lexerul pune `inchis` pe fiecare segment; `structura` il citeste in loc sa ghiceasca din ultimul caracter)

### K-CORE-13: invarianta 1b („aceeasi forma normalizata => aceeasi segmentare") e falsa in general
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/segmentare.rs:579 (taiere pe linii) vs normalizare.rs:99 (`norm`
  strange capetele de linie); CRATE.md invarianta 1b
- Ce se intampla: B-4 a fost reparat doar pentru antet. Orice reformatare care lipeste
  sau desparte instructiuni pe linii pastreaza hash-ul si schimba blocurile: lista spune
  „identic", editorul (daca e deschis) arata diferente.
- Reproducere: `CREATE PROC dbo.p AS\nSELECT 1\nSELECT 2` vs `...\nSELECT 1 SELECT 2`:
  hash egal, `rezumat_rapid` = „1 modificate, 1 sterse"; la fel `SELECT 1\n;WITH c AS ...`
  vs `SELECT 1;WITH c AS ...`.
- Ce ar trebui: fie 1b reformulata (doar „identic" nu foloseste segmentarea), fie
  editorul sa nu arate diferente cand hash-ul e egal.
- Reparat: c80deb6 (invarianta era falsa, codul corect: 1b reformulata, segmentarea e aceeasi doar pentru antet; test pe ambele jumatati)

### K-CORE-14: in siruri, orice spatiere care trece de rand e egala cu un spatiu
- Gravitate: MIC (de confirmat cu Mihai; vine din decizia C2 din auditul 2026-11-22)
- Stare: CONFIRMAT
- Unde: rust/core/src/normalizare.rs:74, :133 (`RE_SPATII_CU_RAND` pe `Fel::Sir`)
- Ce se intampla: `'x y'` si `'x\r\n\r\n   y'` au acelasi hash: doua linii goale si
  indentare aparute intr-un mesaj, un corp de e-mail sau un fisier generat ies „identic"
  (rezumat „diferente minore") si nu se deployeaza. Decizia viza reindentarea SQL-ului
  dinamic, dar regula nu deosebeste un spatiu de N capete de rand.
- Reproducere: `normalizeaza("...SELECT 'x y' AS c") == normalizeaza("...SELECT 'x\r\n\r\n   y' AS c")` -> true.
- Ce ar trebui: macar numarul de capete de rand pastrat (`\n` x k), sau „difera doar in
  spatierea sirurilor" ca amprenta separata (ca hinturile).
- Reparat: 99dc9fe, ebde7a5 (in siruri ramane numarul de capete de rand, se strang doar indentarea si spatiile de la capat; acelasi lucru in evidentiere; scorul ramane neschimbat; de confirmat de Mihai)

### K-CORE-15: „Aplica toate" dubleaza linii cand dreapta are un `/*` neinchis
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/aliniere.rs:741 (`compune_plasat`); CRATE.md 1e excepteaza doar `[` si `'`
- Ce se intampla: blocul cu comentariul neinchis inghite tot restul dreptei si iese
  `Egal` cu antetul stangii; blocurile stangii se insereaza dupa el, tot in interiorul
  comentariului, iar textul are liniile de doua ori.
- Reproducere: st `CREATE PROCEDURE dbo.p\nAS\n/* a\n*/\nSELECT 3\nSELECT 4`,
  dr `CREATE PROCEDURE dbo.p\nAS\n/* a\nSELECT 3\nSELECT 4`; `compune(.., |_| true)` ->
  `...\n/* a\nSELECT 3\nSELECT 4\nSELECT 3\nSELECT 4`; `normalizeaza` != stanga. Gasit de
  fuzz de 3 ori in 1500.
- Ce ar trebui: 1e extinsa explicit la `/*` (si spus in CRATE.md), sau refuz de aplicare
  cand `structura::verifica(dreapta)` are `ComentariuNeinchis`.
- Reparat: 324e724 (1e extinsa la `/*`; testul pazeste ca rezultatul ramane cu comentariul neinchis, deci GM-MOD-019 il opreste)

### K-CORE-16: `e_cte` e patratic pe `, nume (` neinchise
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:498-516
- Ce se intampla: pentru fiecare jeton precedat de `,` si urmat de `(` se cauta `)` pana la
  capatul batch-ului.
- Reproducere (debug): `analizeaza(&", a (\n".repeat(30_000))` -> 14,2 s.
- Ce ar trebui: cautarea limitata (ca `tabel_alias`, 300 de jetoane) sau adancime de
  paranteze precalculata.
- Reparat: b065a6f (lista de coloane citita doar cat are nume si virgule; parantezele imperecheate o data pe batch si in `sfarsit_cte`, gasit tot patratic; 18 s si 29 s -> sub 0,4 s in debug)

### K-CORE-17: dupa primul `IF` din batch, tot restul batch-ului e „conditionat"
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/script.rs:676-681 (`conditionat = true`, nu se mai reseteaza)
- Ce se intampla: `IF 1=1 PRINT 1\nDELETE FROM dbo.Clienti` -> `DELETE` cu
  `conditionat=true`; comenzile care ar cadea neconditionat nu mai sunt semnalate
  (comentariul campului spune exact asta).
- Reproducere: `analizeaza("IF 1=1 PRINT 1\nDELETE FROM dbo.Clienti")` -> `cond=true`.
- Ce ar trebui: conditionat doar corpul `IF`-ului (instructiunea urmatoare sau blocul
  `BEGIN...END`).
- Reparat: 62ed66f, 24a2d56 (corpul `IF` / `WHILE` / `ELSE` calculat: instructiunea de dupa conditie, blocul `BEGIN ... END` sau `TRY`/`CATCH`, ramura `ELSE`)

### K-CORE-18: normalizarea face egale nume care se rezolva diferit
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/core/src/normalizare.rs:64 (`RE_DBO`), :71, :113-114
- Ce se intampla: `EXEC dbo.sp_who` == `EXEC sp_who` (un `sp_` fara schema se cauta intai
  in `master`), `SELECT dbo.fn(1)` == `SELECT fn(1)` (functia scalara cere schema; fara
  ea e alta functie sau eroare); `[select]` == `select`; `SELECT \u{E000}0\u{E001}` ==
  `SELECT \u{FFFD}0\u{FFFD}` (marcajul din cod e inlocuit, deci doua texte diferite dau
  aceeasi forma).
- Reproducere: `normalizeaza` pe perechile de mai sus -> egale.
- Ce ar trebui: `dbo.` pastrat inaintea unui nume `sp_*` si inaintea unui apel `(`;
  restul, decizie documentata.
- Reparat: 450e6f7 (`dbo.` pastrat inaintea unui `sp_*` si a unui apel scalar `nume(`; `[select]` si marcajele raman egale, documentat in `norm`)

### K-CORE-19: `linii_go` ignora `GO` din comentarii bloc; batch-parserul clientului poate sa nu o faca
- Gravitate: MIC
- Stare: SUSPECTAT (nu am SSMS/sqlcmd)
- Unde: rust/core/src/lexer.rs:139-178
- Ce se intampla: din memorie, SSMS taie pe `GO` si in interiorul unui `/* ... */` (eroarea
  „Missing end comment mark"). Daca e asa, `"/*\nGO\nDROP TABLE dbo.A\nGO\n*/"` ruleaza
  `DROP TABLE dbo.A` ca batch separat, iar `analizeaza` nu-l vede si garda GM-MOD-009 lasa
  un text final cu `GO` in comentariu.
- Reproducere: `analizeaza("/* \nGO\nDROP TABLE dbo.A")` -> 0 instructiuni (comentariu
  neinchis). Comportamentul clientului: neverificat.
- Ce ar trebui: verificat in SSMS si sqlcmd; daca taie, `linii_go` sa raporteze si `GO`
  din comentarii (partea sigura: refuz).
- Reparat: a4499b2 (partea sigura: `linii_go` raporteaza si `GO` din comentariu bloc, deci deploy-ul refuza; analiza scriptului avertizeaza; comportamentul SSMS/sqlcmd ramane de verificat de Mihai)

### K-CORE-20: obiect de 100.000 de linii: ~17 s pana la aliniere (debug)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: diff.rs `compara`/`plan_blocuri`, aliniere.rs `aliniaza_cu`
- Ce se intampla: 100.000 de `SELECT` (3,5 MB), o valoare schimbata: `segmenteaza` 2,2 s,
  `normalizeaza` 1,1 s, `rezumat_rapid` 16,3 s, `aliniaza` 16,9 s (debug). Liniar-ish, dar
  `rezumat_rapid` costa cat alinierea intreaga desi lista vrea doar numaratoarea.
- Reproducere: `kamikaze_core_min::k_cost` (sters), textul de mai sus.
- Ce ar trebui: masurat in release inainte de orice decizie; daca ramane peste o secunda,
  hash pe blocuri inainte de seqmatch.
- Reparat: 269af1a (masurat in release: seqmatch era ~0,1 s, restul trei normalizari pe bloc; acum una: `rezumat_rapid` 1,93 -> 0,79 s, `aliniaza` 1,96 -> 1,05 s)

