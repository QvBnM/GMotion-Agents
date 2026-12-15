# Kamikaze CLI (rust/cli, binarul `gmotion`, debug)

Mediu de proba: `GMOTION_DIR_DATE=<scratch>/kz-cli/date`, `GMOTION_JURNAL=error`,
binar `rust/target/debug/gmotion`, instantanee scrise de mana in
`/tmp/claude-0/s/404502656501/scratchpad/kz-cli/` (ex. `base.json` = cel din
`tests/cli.rs::scrie_instantaneu`, `ed.json` = R/C cu `dbo.p`).

NOTA DE INCIDENT: proba `instantaneu -o /dev/null` (K-CLI-03) a inlocuit, ca
root, `/dev/null` si `/dev/full` cu fisiere obisnuite (~18:44). Le-am refacut
imediat (`mknod -m 666 /dev/null c 1 3`, `/dev/full c 1 7`). Un alt agent care
a scris in `/dev/null` in acele cateva secunde poate fi vazut un comportament
ciudat.

---

### K-CLI-01: `editare --aplica N --la L` pe o diferenta „adaugat" nu face nimic, salveaza Modificata ca text final si obiectul dispare tacut din deploy
- Gravitate: CRITIC (deploy gresit)
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs:1077-1097 (ramura `Some(linie)` marcheaza `schimbat = true` fara sa verifice ce a iesit); rust/core/src/aliniere.rs:632-643 (`aplica_blocuri_la` intoarce `text_dreapta` neschimbat cand blocul exista doar in dreapta)
- Ce se intampla: diferenta 2 din `ed.json` e `SELECT 4;` care exista doar in modificata (aplicarea ar trebui sa o stearga). Cu `--la` orice linie, textul ramane exact Modificata, dar se salveaza ca „text final", cu iesire 0 si mesajul „text final salvat". La `deploy`, un text final egal cu Modificata inseamna „nimic de facut": obiectul nu mai apare in script, desi progresul spune „1 obiecte se deployeaza cu textul final din editor". Cu un singur obiect: GM-MOD-002 cu mesaj fals („exista doar in bazele After"). E exact clasa de bug `--aplica ""` reparata in 2026-11-23, pe alt drum.
- Reproducere:
  ```
  gmotion editare --sursa ed2.json --referinta R --baza C --obiect dbo.p --aplica 2 --la 6   # rc=0, "text final salvat", diferentele 1 si 2 tot acolo
  gmotion deploy  --sursa ed2.json --referinta R -d dep6
  # "1 obiecte se deployeaza cu textul final din editor..."  "Scris 1 fisiere in dep6 (1 obiecte)."
  grep '═══' dep6/C.sql   ->  doar "-- ═══ dbo.q ═══"   (dbo.p lipseste, fara niciun avertisment)
  ```
  Fara `--la`, `--aplica 2` sterge corect `SELECT 4;`.
- Ce ar trebui: daca `aplica_blocuri_la` nu schimba textul (bloc doar in dreapta), GM-CLI-001 „diferenta N nu are ce aduce din martor; foloseste --aplica N fara --la" si nimic salvat. In general: un text final egal cu Modificata nu se salveaza din `--aplica`.

### K-CLI-02: `editare --aplica 1 --la 1` inlocuieste antetul `CREATE PROCEDURE`, salveaza un text care nu se poate deploya, iesire 0; deploy-ul intreg se blocheaza apoi
- Gravitate: MARE
- Stare: CONFIRMAT (efectul); cauza SUSPECTAT
- Unde: rust/cli/src/comenzi.rs:1077-1097 (nu se cheama `modul::verifica_text_final`, desi `--din-fisier` o cheama la :1118); rust/core/src/aliniere.rs:587-600 (`loc_la_linie`), :655-661
- Ce se intampla: ajutorul spune „Pe o linie dintr-un bloc il inlocuieste; altfel se insereaza inaintea ei". Linia 1 (`CREATE PROCEDURE dbo.p AS`) nu e in nicio diferenta, dar e inlocuita cu `  SELECT 2;`. Textul final rezultat nu incepe cu CREATE si e salvat fara obiectie. `--aplica 1 --la 2` sterge `BEGIN` (doar avertisment „nu se mai compileaza"). La urmatorul `deploy`, GM-MOD-015 opreste tot deploy-ul (toate obiectele, toate bazele).
- Reproducere:
  ```
  gmotion editare --sursa ed.json --referinta R --baza C --obiect dbo.p --aplica 1 --la 1 --arata-final
    SELECT 2;
  BEGIN
    SELECT 1;
  ...          (rc=0; "1. sters martor: CREATE PROCEDURE dbo.p AS")
  gmotion deploy --sursa ed.json --referinta R -d dep3
  Eroare: [GM-MOD-015] codul de deploy al lui dbo.p nu incepe cu `CREATE PROCEDURE` ...
  ```
- Ce ar trebui: dupa `--aplica` (cu sau fara `--la`) sa se ruleze aceeasi `verifica_text_final` ca la `--din-fisier`, si refuz pe loc; `--la` pe o linie din afara unui bloc sa insereze, cum spune ajutorul.

### K-CLI-03: `instantaneu -o` inlocuieste prin redenumire orice tinta: fisiere speciale, linkuri simbolice; temporarul previzibil urmeaza linkuri
- Gravitate: MARE
- Stare: CONFIRMAT
- Unde: rust/db/src/fixture.rs:66-83 (`Instantaneu::scrie`: `with_extension("tmp-gmotion")` + `fs::write` + `rename`)
- Ce se intampla:
  1. `-o /dev/null` si `-o /dev/full` (ca root) au inlocuit nodurile de dispozitiv cu fisiere obisnuite; comanda a spus „Scris /dev/full", iesire 0 (pe `/dev/full` ar fi trebuit sa cada). A stricat sistemul pentru toate procesele pana la refacere.
  2. `-o link.json` (link catre `tgt.json`): linkul e inlocuit de un fisier, tinta ramane neatinsa.
  3. Temporarul are nume fix (`out.tmp-gmotion`). Daca exista deja ca link simbolic, `fs::write` scrie prin el in fisierul tinta al linkului (suprascriere arbitrara intr-un director comun), apoi linkul e redenumit in `out.json`.
- Reproducere:
  ```
  echo "victim content" > victim.txt; ln -s victim.txt out.tmp-gmotion
  gmotion instantaneu --sursa base.json -o out.json      # rc=0
  head -c 20 victim.txt  ->  {"versiune": 1, ...     ; out.json -> victim.txt
  ```
- Ce ar trebui: temporar creat exclusiv (`create_new`, nume aleator) si fara urmarirea linkurilor; refuz daca tinta exista si nu e fisier obisnuit; pe esecul redenumirii, eroare.

### K-CLI-04: `export -o` / `plan -o` / `instantaneu -o` suprascriu fara intrebare si instantaneul de intrare
- Gravitate: MARE (pierdere de date)
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs:1253-1258 (export), plan (`iesire`), instantaneu; rust/module/diff-obiecte/src/export.rs:51 (`File::create`)
- Ce se intampla: `-o` egal cu `--sursa` (o greseala usoara de tastare / istoric) distruge instantaneul, adesea singura copie a unui bug de pe productie. Nicio verificare „exista deja" sau „e chiar sursa". Iesire 0.
- Reproducere:
  ```
  cp base.json b2.json
  gmotion export --sursa b2.json --referinta Referinta -o b2.json   # rc=0 "Scris b2.json (3 randuri)"
  gmotion compara --sursa b2.json --referinta Referinta             # [GM-DB-007] ... expected value at line 1 column 1
  (la fel: plan -o b3.json peste --sursa b3.json)
  ```
- Ce ar trebui: refuz (GM-CLI-007) cand iesirea e acelasi fisier ca intrarea (`canonicalize`); pentru fisiere existente fie refuz, fie `--suprascrie`.

### K-CLI-05: Citiri nelimitate: `--sursa /dev/zero` umple memoria si declanseaza OOM killer-ul
- Gravitate: MEDIU
- Stare: CONFIRMAT pentru `--sursa`; SUSPECTAT pentru celelalte (acelasi tipar, nerulate ca sa nu omor alti agenti)
- Unde: rust/db/src/fixture.rs:96 si :270 (`std::fs::read`), rust/cli/src/comenzi.rs:1108 (`--din-fisier`), :1491 (`--plan`, `read_to_string`), rust/cli/src/acreditari.rs:89 (`--parola-fisier`, `read_to_string`); `--before/--after`, `--script` trec prin `citeste_text`
- Ce se intampla: `timeout 10 gmotion baze --sursa /dev/zero` -> rc=137, kernelul a omorat un proces din lipsa de memorie (memorie comuna cu alti agenti). Un FIFO ca `--sursa` sau `--parola-fisier` atarna la nesfarsit (rc=124 la timeout).
- Reproducere: `timeout 10 gmotion baze --sursa /dev/zero; echo $?` -> 137 (si notificarea OOM)
- Ce ar trebui: refuz pentru ce nu e fisier obisnuit (`metadata().is_file()`) si o limita de marime (instantaneu cateva sute de MB, parola 4 KiB, plan cativa MB).
- Reparat: b87ac07 (`db::citeste_octeti`: doar fisiere obisnuite, cu limita: instantaneu 512 MiB, text 128 MiB, plan 64 MiB, parola 4 KiB).

### K-CLI-06: Lucru pierdut la rulari `revizuire` concurente: 20 de bife, 9 raman, toate cu iesire 0
- Gravitate: MEDIU (pierdere de date)
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs (revizuire / editare: citeste sesiunea -> modifica -> `sesiuni.salveaza`, fara lacat si fara unire)
- Ce se intampla: doua procese `gmotion` (sau un script paralel, sau cli + fereastra pe chei diferite) citesc aceeasi sesiune, fiecare scrie peste celalalt. Auditul 2026-11-23 a reparat fereastra contra cli (unire in trei cai); cli contra cli nu e acoperit.
- Reproducere:
  ```
  for i in $(seq 0 19); do gmotion revizuire --sursa conc.json --referinta R --marcheaza dbo.p$i & done; wait
  gmotion --json revizuire --sursa conc.json --referinta R  ->  "revizuite": 9 din 20
  ```
- Ce ar trebui: lacat pe fisierul de sesiune (sau aceeasi unire in trei cai ca in fereastra), si re-citire inainte de scriere.
- Reparat: 40d8d1a (`Sesiuni::blocheaza`, lacat exclusiv al sistemului tinut de `cli` de la recitirea sesiunii pana dupa salvare; fereastra nu-l ia inca).

### K-CLI-07: Iesire pierduta cu cod 0: in mod text o scriere esuata pe stdout nu schimba codul de iesire; cu stdout inchis nici `--json` nu esueaza
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/cli/src/afisare.rs:401-409 (`linie`), :393-398 (`bucata`): eroarea doar se tipareste pe stderr; Rust trateaza EBADF pe stdout ca reusita
- Ce se intampla: `gmotion compara ... > /dev/full` -> „Eroare la scrierea iesirii: No space left on device", dar rc=0. O rulare programata cu redirectare pe un disc plin raporteaza succes cu un fisier gol. `gmotion --json compara ... >&-` -> rc=0, nimic scris (invarianta 1 si 3).
- Reproducere: `gmotion compara --sursa base.json --referinta Referinta > /dev/full; echo $?` -> 0 ; `gmotion --json compara ... >&-; echo $?` -> 0
- Ce ar trebui: prima eroare de scriere (alta decat teava rupta) sa fie tinuta minte si sa dea cod nenul la final.
- Reparat: cd0754c (prima eroare de scriere pe stdout se tine minte si da GM-CLI-011; `>&-` nu se poate prinde: Rust redeschide iesirea pe `/dev/null` la pornire).

### K-CLI-08: Panica (101; 134 in release cu `panic = "abort"`) pe teava rupta: trei `println!` ramase in `editare` si toate `eprintln!`
- Gravitate: MEDIU (regresie partiala N7)
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs:1200, :1205, :1206 (`println!`); rust/cli/src/main.rs:618-627 si afisare.rs:42 (`eprintln!` pe calea de eroare si la progres)
- Ce se intampla:
  - `editare` cu un text final care nu se compileaza: `println!("Atentie: ...")` -> panica „failed printing to stdout: Broken pipe".
  - orice eroare cu `2>&1 | head -c 10`: `eprintln!` panica -> rc=101 in loc de 1.
  - stderr pe un disc plin (`2>/dev/full`) cu `--json`: progresul (`eprintln!`) panica -> rc=101, desi comanda reusise.
- Reproducere:
  ```
  gmotion editare --sursa ed.json --referinta R --baza C --obiect dbo.p --aplica 1 --la 2
  strace -o /dev/null -e trace=write -e inject=write:error=EPIPE:when=5 gmotion editare --sursa ed.json --referinta R --baza C --obiect dbo.p
    -> thread 'main' panicked ... failed printing to stdout: Broken pipe (os error 32), rc=101
       (aceeasi injectie pe o linie scrisa cu scrie!, when=4: rc=0)
  gmotion compara --sursa base.json --referinta $(python3 -c 'print("A"*100000)') 2>&1 >/dev/null | head -c 10   -> rc=101
  gmotion --json compara --sursa base.json --referinta Referinta 2>/dev/full   -> rc=101
  ```
  (In plus, mesajul serverului de la `--pe-server` si `p` din `probleme` ies fara `fara_control`.)
- Ce ar trebui: `scrie!` in loc de `println!`; un `eroare!` echivalent pentru stderr care nu da panica (`let _ = writeln!(stderr)`).
- Reparat: b9e1346 (`scrie!` si `eroare!` nou in loc de `println!`/`eprintln!`; un test cade daca reapar in `src`).

### K-CLI-09: Injectie de optiuni in `curl` prin `GMOTION_ACTUALIZARE_URL` (lipseste `--`); orice schema acceptata, si `http://` fara TLS
- Gravitate: MIC (cere controlul mediului)
- Stare: CONFIRMAT
- Unde: rust/platforma/src/actualizare.rs:251-262 (`c.arg(url)` fara `--`), :265-271 (`url_baza` nu verifica schema)
- Ce se intampla: `GMOTION_ACTUALIZARE_URL="-K<dir>"` devine argumentul `-K<dir>/versiune.json`: curl citeste fisierul ca **configurare** (url, output, write-out...). Dovada: configurarea indica alt manifest, si eroarea vine din acel manifest. `ftp://`, `http://` sunt acceptate (manifestul si sha256 vin de la aceeasi sursa, deci un `http://` interceptat poate livra orice executabil cu amprenta „corecta").
- Reproducere:
  ```
  mkdir cfg; echo 'url = "file://<K>/upd/versiune.json"' > cfg/versiune.json   # upd/versiune.json = {"format":1}
  GMOTION_ACTUALIZARE_URL="-K<K>/cfg" gmotion actualizare --verifica
  -> [GM-PLAT-013] ... missing field `commit`  (manifestul din upd/, citit prin configurarea injectata)
  ```
- Ce ar trebui: `c.arg("--").arg(url)` (sau `--url`), si doar `https://` si `file://` acceptate; `--proto =https,file`.
- Reparat deja de K-PLATFORMA-3 `f281137` (doar `https://`, `file://` numai in depanare) si de `5c35bfc` (`--url`, `--proto =https,file`); reprobat pe binar: `-K...` si `http://` dau GM-PLAT-012. Nimic de facut aici.

### K-CLI-10: Fisierul de parola scris de PowerShell 5.1 cu `>` (UTF-16LE cu BOM) e refuzat cu un mesaj neclar; UTF-16 fara BOM trece ca parola cu NUL-uri
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/acreditari.rs:89 (`read_to_string`, nu `gmotion_db::text_din_octeti`, cum fac instantaneul, `--din-fisier` si `--before`)
- Ce se intampla: `"parola" > p.txt` in PowerShell 5.1 scrie UTF-16LE cu BOM -> „[GM-CLI-002] nu pot citi parola din p.txt: stream did not contain valid UTF-8". UTF-16 fara BOM (`S\0e\0c\0`) e acceptat ca parola cu NUL-uri si da apoi „login refuzat" fara explicatie.
- Reproducere: `printf '\xff\xfeS\x00e\x00c\x00\n\x00' > pw16bom.txt; gmotion baze --server 127.0.0.1 --port 1 --utilizator sa --parola-fisier pw16bom.txt`
- Ce ar trebui: acelasi decodor `text_din_octeti`, si refuz la caractere de control in parola.
- Reparat: e4165b4 (`--parola-fisier` prin `text_din_octeti`; parola cu caractere de control refuzata cu GM-CLI-002).

### K-CLI-11: Planul cu BOM (sau UTF-16) e refuzat, desi instantaneul si `--din-fisier` le accepta
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs:1491-1494
- Ce se intampla: un `plan.json` deschis si salvat in PowerShell (`Set-Content -Encoding UTF8`) sau Notepad vechi da „[GM-CLI-004] planul ... nu e valid: expected value at line 1 column 1"; in UTF-16: „stream did not contain valid UTF-8".
- Reproducere: `printf '\xef\xbb\xbf' > pbom.json; cat p.json >> pbom.json; gmotion deploy --sursa base.json --referinta Referinta --plan pbom.json -d dp`
- Ce ar trebui: `gmotion_db::text_din_octeti`, ca peste tot.
- Reparat: 64207ba (`deploy --plan` prin `text_din_octeti`).

### K-CLI-12: Erorile lui clap ocolesc contractul: in engleza, fara cod GM, fara JSON sub `--json`, cod 2
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/main.rs:509 (`Argumente::parse()`)
- Ce se intampla: `gmotion --json compara --sursa base.json` -> „error: the following required arguments were not provided: --referinta" pe stderr, nu `{"eroare":{"cod":...}}`. La fel pentru subcomanda necunoscuta, argument dublat, `--aplica -1`, `--la 18446744073709551616`. Pe o eroare de I/O cu `--json`, `cod` e `null` („No space left on device", fara GM-CLI-007).
- Reproducere: `gmotion --json compara --sursa base.json; echo $?` -> text, rc=2
- Ce ar trebui: `Argumente::try_parse()` si eroarea impachetata ca GM-CLI-001 (text si JSON); scrierea esuata pe stdout cu cod propriu.
- Reparat: c5ed50a (`try_parse`, GM-CLI-001 si JSON sub `--json`; textul lui clap ramane in engleza, codul de iesire ramane 2).

### K-CLI-13: Argumente contradictorii sau goale acceptate tacut
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/main.rs (definitiile clap), rust/cli/src/comenzi.rs (revizuire), rust/cli/src/acreditari.rs:75
- Ce se intampla:
  - `revizuire --marcheaza X --omite X` -> X omis, fara semn; `--marcheaza X --scoate X` -> nimic, rc=0.
  - `--utilizator ""` -> SQL Auth cu utilizator gol, ajunge pana la conectare.
  - `--port 0` acceptat.
  - `editare --pe-server` cu `--sursa`: intai citeste si compara tot, abia apoi GM-DB-012 (invarianta 4: cerintele inainte de citire).
  - `editare --baza R` cand R e martorul: GM-PLAT-010 („a primit referinta setata, 0 baze de comparat"), nu un mesaj de om.
- Reproducere: `gmotion revizuire --sursa base.json --referinta Referinta --marcheaza dbo.pClienti --omite dbo.pClienti` -> „Omise: 1", rc=0
- Ce ar trebui: GM-CLI-001 pe acelasi obiect in doua actiuni, pe utilizator gol, port 0, `--pe-server` fara `--server` (verificat in `main` inainte de citire).
- Reparat: 4876619 (toate inainte de citire; `--pe-server` pe instantaneu pastreaza GM-DB-012).

### K-CLI-14: Caractere bidi si de latime zero din nume trec in terminal (spoofing, tabel decalat)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/afisare.rs:50-63 (`fara_control`/`celula` filtreaza doar `char::is_control`, adica Cc); rust/db/src/eroare.rs:136 (numele de baza accepta U+202E)
- Ce se intampla: un obiect `p<U+202E>gnp.exe` sau o baza `Ref<U+202E>` din instantaneu (instantaneele circula intre oameni) intoarce vizual restul randului; `zw<U+200B>sp` arata ca `zwsp`; coloanele se decaleaza (latimea se numara pe `chars()`).
- Reproducere: `weird.json` (nume cu U+202E, U+200B); `gmotion compara --sursa weird.json --referinta $'Ref<U+202E>' | cat -v` -> `dbo.pM-bM-^@M-.gnp.exe` iar coloana TIP decalata
- Ce ar trebui: si categoria Cf (U+200B..U+200F, U+202A..U+202E, U+2066..U+2069, U+FEFF) inlocuita cu `?` in `fara_control`/`celula`; `valideaza_baza` sa refuze bidi.
- Reparat: ef64048 (Unicode Cf inlocuite cu `?` la afisare; `valideaza_baza` refuza bidi).

### K-CLI-15: Potrivirea numelor e inconsecventa intre comenzi
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/cli/src/comenzi.rs (cautarea bazelor si a obiectelor, `--before-obiect`)
- Ce se intampla: `diferente/revizuire/impact --obiect DBO.PCLIENTI` merg (fara majuscule), dar `--referinta referinta` -> GM-CLI-005, `--baze client1` -> GM-DB-005 (pe SQL Server numele de baze nu tin cont de majuscule in colatia obisnuita), `--before-obiect c:A:B.P` -> GM-CLI-005. `[dbo].[pClienti]` (copiat din SSMS) si `pClienti` fara schema nu sunt gasite. `impact --obiect dbo.nope` spune „nu difera", desi obiectul nu exista (`diferente` spune corect „nu exista").
- Reproducere: `gmotion compara --sursa base.json --referinta Referinta --baze client1` -> `[GM-DB-005] baza client1 nu exista pe SRV-TEST`
- Ce ar trebui: aceeasi regula peste tot (`acelasi_nume`), parantezele drepte acceptate, si mesajul „nu exista" vs „nu difera" ca la `diferente`.
- Reparat: 9f6165b (bazele rezolvate la numele exact din sursa, si in cheia sesiunii; `[dbo].[p]` acceptat; `impact` spune „nu exista"). Numele fara schema (`pClienti`) tot nu se gaseste.

### K-CLI-16: `compara-texte` pe 50.000 de linii: cost supraliniar
- Gravitate: MIC
- Stare: SUSPECTAT (masurat doar in debug; release nu e voie de construit aici)
- Unde: drumul `modul::compara_texte` -> motorul din `gmotion-core`
- Ce se intampla (debug, 100 de linii schimbate la fiecare 500): 6.250 linii 2,5 s; 12.500 6,3 s; 25.000 18,5 s; 50.000 64 s (77 s cu `--detalii`). Fiecare dublare costa x2,5 -> x3,5, deci tinde spre patratic. `diferente` pe acelasi obiect: 45 s; `editare --aplica 1 --la 3`: 112 s. Fara panici, iesire corecta.
- Reproducere: generatorul din raport (linii `SELECT i AS c FROM T{i%97} WHERE x = i;`, fiecare a 500-a cu `y =`); `gmotion compara-texte --before big_b.sql --after big_a.sql`
- Ce ar trebui: de masurat in release; daca raportul se pastreaza, de cautat bucla patratica (P7 din auditul 2026-11-22 numea `linii_go`, `linii_ignorate`, `reaseaza`).
- Nereparat: masurat in release (2026-12-15): 6.250 linii 0,21 s; 12.500 0,57 s; 25.000 2,2 s; 50.000 10,1 s (11,6 s cu `--detalii`). Timpul e tot in `scor_similaritate` (recursia Ratcliff-Obershelp din `seqmatch::blocuri`: cea mai lunga potrivire e aleasa cea mai din stanga, deci fiecare nivel reia aproape tot intervalul, O(N x blocuri)). Un hash mai rapid in automat a castigat doar 6%; o reparatie exacta cere alt algoritm in motorul de paritate.

### K-CLI-17: Mesaje care spun altceva decat se intampla
- Gravitate: COSMETIC
- Stare: CONFIRMAT
- Unde: rust/module/diff-obiecte/src/comparare.rs:571, rust/module/diff-obiecte/src/eroare.rs:15, rust/cli/src/comenzi.rs (instantaneu, deploy --plan)
- Ce se intampla:
  - in CLI („martor / modificata") progresul spune „Gata. 3 obiecte in Before" si GM-MOD-002/GM-MOD-012 vorbesc de „Before/After"; „2 obiecte in Before: ... 6 diferite" (numaratoare pe baze amestecata cu cea pe martor).
  - `instantaneu --sursa x.json` spune „iau toate bazele de pe server".
  - `deploy --plan` spune „Baza modificata n-a mai fost atinsa..." si abia apoi cade cu GM-MOD-013.
  - eroarea `--la` foloseste sintaxa Rust: „(1..=8)".
  - instantaneul facut din instantaneu primeste `creat` = acum si pierde data capturii originale.
  - `compara-texte --before-obiect C:a:b.p` afiseaza obiectul `dbo.x` (numele din text, nu cel ales).
  - `compara --detalii`: linia se termina cu spatii cand coloana NOTE e goala.
- Reproducere: `gmotion compara --sursa base.json --referinta Referinta` -> „Gata. 3 obiecte in Before: ..."
- Ce ar trebui: termenii CLI-ului in mesajele modulului (sau termeni neutri), ordinea mesajelor dupa verificari, `creat` pastrat.
- Reparat: b035365 (progresul si GM-MOD-* cu „martor (Before)"/„modificate (After)", data capturii pastrata, ordinea mesajelor la `deploy --plan`, `--la` fara `1..=`, obiectul ales la `compara-texte`, fara spatii la capat).

---

Verificat si gasit in regula (nu sunt gasiri): `--sursa` inexistent / director / `/dev/null` / gunoi / `[]` / `{}` (GM-DB-007, rc=1); `--json` valid pe 15 comenzi si JSON de eroare pe stderr; caractere de control in nume (`?`); injectie prin numele serverului / nota / numele obiectului (CR, LF) in script (GM-MOD-008); traversare de cale si coliziuni de nume la `deploy` (`../../esc` -> `esc.sql`, `a/b` vs `a_b` vs `A_B` -> `_2`, `_3`); `deploy -d` pe fisier / `/dev/null` / director plin (GM-MOD-003/010); planuri modificate de mana (tinta scoasa, pas dublat, tip schimbat, majuscule, `sarite` negativ: toate oprite); `--aplica 0/99/1;2/1,1`, `--la 0` si prea mare; `compara-texte` pe texte goale / identice / NUL / UTF-16; `analizeaza-script` pe gol / doar `GO` / `:r` / `$(...)`; parola nu apare in jurnal la `GMOTION_JURNAL=trace`; CSV cu formule neutralizate; BOM si CR singur la `--din-fisier`.

Fisiere temporare in repo: niciunul creat de zona CLI. `git status --short` arata doar `rust/core/tests/kamikaze_core_*.rs` (ale agentului de core, nu ale mele).
