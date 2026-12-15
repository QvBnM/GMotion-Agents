# Kamikaze - zona PLATFORMA (rust/db, rust/platforma)

Branch: claude/agents-pas4 (acelasi commit ca claude/gmotion-ultima-2026-12-14).
Reproducerile: `rust/platforma/tests/kamikaze_platforma_1.rs` si
`rust/db/tests/kamikaze_platforma_1.rs`, compilate cu `rustc --test` direct pe
rlib-urile existente din `rust/target/debug/deps` (iesire de 2-5 MB in
scratchpad, `-C debuginfo=0`): discul avea 81 MB liberi, un binar de test prin
cargo are 40 MB. Ambele fisiere sterse la final, binarele la fel.
SQL Server real nu exista aici: tot ce cere server e SUSPECTAT.

Rezumat: CRITIC 0, MARE 2, MEDIU 6, MIC 15, COSMETIC 2.

---

### K-PLATFORMA-1: Data commit-ului (controlabila) decide actualizarea: downgrade automat si blocare
- Gravitate: MARE
- Stare: CONFIRMAT (partea din aplicatie); workflow-ul prin citire de cod
- Unde: rust/platforma/src/actualizare.rs:172-184 (`compara`); .github/workflows/ultima-versiune.yml:14-16, 42-55
- Ce se intampla: `compara` considera „Noua" orice manifest cu alt commit si
  `data` mai mare; `data` e data de committer (`git log --format=%cd`), pe care
  o pune oricine face commit-ul (ceas gresit in sandbox, `GIT_COMMITTER_DATE`,
  rebase). Workflow-ul publica de pe **orice** `claude/**` si compara tot data.
  Deci (a) un branch vechi (exact cazul din AGENTS.md, 2026-11-23: o zi pe o
  versiune veche) cu un commit nou de data ajunge automat la toti utilizatorii
  ca „versiune noua" = downgrade de cod; (b) un singur commit cu data in viitor
  blocheaza publicarea pentru toata lumea pana la acea data (workflow-ul
  refuza `PUBLICAT > DATA`), iar binarul publicat cu data aceea vede orice
  versiune reala ca `MaiNouaDecatPublicata` si nu se mai actualizeaza niciodata.
- Reproducere: test `k5_data_din_manifest_decide_tot`:
  binar `cccc...` din 2026-12-14 vs manifest `aaaa...` (commit vechi) cu data
  2030-01-01 -> `Verdict::Noua` (true); binar cu data 2030 vs publicare reala
  din 2026-12-20 -> `MaiNouaDecatPublicata` (true).
- Ce ar trebui: ordinea versiunilor din istoria git (ancestry pe un branch
  fix, sau numar de build monoton dat de workflow), nu data de committer;
  publicare doar de pe branch-ul declarat „ultima versiune"; refuz la date din
  viitor (data > acum + toleranta).

### K-PLATFORMA-2: Actualizarea nu e autentificata: SHA-256 vine din acelasi canal ca exe-ul
- Gravitate: MARE
- Stare: SUSPECTAT (proiectare; urmarire de cod)
- Unde: rust/platforma/src/actualizare.rs:62-105, 356-376, 431-453; .github/workflows/ultima-versiune.yml:14-16, 78-124
- Ce se intampla: manifestul (marime + SHA-256) si exe-urile vin de la acelasi
  URL, fara semnatura; exe-urile sunt nesemnate (notele release-ului o spun).
  Amprenta prinde doar coruptia. Oricine poate scrie in release (orice push pe
  orice `claude/**`, orice token cu `contents: write`, orice sesiune de agent)
  livreaza cod arbitrar pe masinile care se conecteaza la bazele de productie,
  la urmatorul clic pe „Actualizeaza". Nu exista nicio cheie de verificare
  compilata in binar.
- Reproducere: urmarire: `Manifest::din_json` valideaza doar forma;
  `verifica_fisier` compara cu `m.fisiere[..]` din acelasi manifest;
  `URL_IMPLICIT` + `VAR_URL` sunt singura ancora de incredere.
- Ce ar trebui: manifest semnat (ed25519/minisign) cu cheia publica in binar,
  verificat inainte de orice descarcare; sau Authenticode pe exe verificat cu
  `WinVerifyTrust` inainte de inlocuire. Publicare doar din branch-ul ales.

### K-PLATFORMA-3: URL-ul de actualizare accepta http://, file:// si redirect spre http
- Gravitate: MEDIU
- Stare: CONFIRMAT (http/file acceptate); SUSPECTAT (redirect)
- Unde: rust/platforma/src/actualizare.rs:213-224 (`--location` fara `--proto`), 264-271 (`url_baza`)
- Ce se intampla: `GMOTION_ACTUALIZARE_URL` e luat cum e; `http://...` trece,
  iar pe un HTTP intre statie si mirror oricine din retea serveste manifest +
  exe cu amprente potrivite (vezi K-2). `curl --location` fara `--proto =https
  --proto-redir =https` urmeaza si un redirect https -> http (implicitul curl
  permite HTTP/HTTPS/FTP/FTPS la redirect).
- Reproducere: `k6_...`: `GMOTION_ACTUALIZARE_URL=http://exemplu.invalid/x`
  -> `url_baza()` = `http://exemplu.invalid/x`, fara avertisment. Redirectul nu
  l-am probat (fara retea externa).
- Ce ar trebui: `--proto =https --proto-redir =https` (si `file` doar in
  build de test), refuz explicit al altor scheme in `url_baza`.

### K-PLATFORMA-4: curl citeste .curlrc al utilizatorului si un URL care incepe cu `-` devine optiune
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/platforma/src/actualizare.rs:196-226, 245-257
- Ce se intampla: `Curl::comanda` nu pune `-q`/`--disable` ca prim argument,
  deci `~/.curlrc` / `%APPDATA%\_curlrc` se aplica (poate pune `insecure`,
  proxy, `write-out`, `output`). URL-ul e dat pozitional fara `--url`/`--`, deci
  `GMOTION_ACTUALIZARE_URL=-K<dir>` face din `<dir>/versiune.json` un fisier de
  configurare curl.
- Reproducere: `k6_...`: HOME cu `.curlrc` = `write-out = "INJECTAT-DIN-CURLRC"`
  -> `Curl.text(file://.../m.txt)` = `Ok("continutINJECTAT-DIN-CURLRC")`;
  `GMOTION_ACTUALIZARE_URL=-K/tmp/...` -> `url_baza()` = `-K/tmp/...`, iar
  `Curl.text("-K/tmp/.../versiune.json")` a citit configurarea si a intors
  continutul altui fisier.
- Ce ar trebui: `--disable` primul argument, URL-ul prin `--url`, refuz al
  bazei care nu incepe cu `https://`.
- Acoperit de: 5c35bfc (`-q` primul argument, URL-ul prin `--url`, `--proto =https,file`) si f281137 (`url_baza` doar `https://`); `.curlrc` si `-K...` nu mai trec.

### K-PLATFORMA-5: O actualizare cazuta la al doilea fisier ramane pe jumatate si nu se mai reia
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/platforma/src/actualizare.rs:356-372 (bucla de inlocuire), 172-184
- Ce se intampla: inlocuirea e per fisier; daca `gmotion.exe` nu poate fi
  inlocuit (pe Windows: `gmotion.exe.vechi` inca ruleaza, adica un `gmotion`
  pornit inainte de actualizarea trecuta), `gmotion-ui.exe` e deja nou si nu
  se pune inapoi. Dupa repornire UI-ul ruleaza commit-ul publicat -> `LaZi`,
  deci CLI-ul ramane vechi pana la urmatoarea publicare. CRATE.md 10a promite
  ca „nu atinge nimic pana nu e totul verificat" - adevarat - dar nu spune ca
  inlocuirea in sine nu e tranzactionala.
- Reproducere: `k4_...`: director cu `gmotion-ui.exe`=UI-VECHI,
  `gmotion.exe`=CLI-VECHI, `gmotion.exe.vechi` ocupat ->
  `Err("[GM-PLAT-015] nu pot inlocui .../gmotion.exe: Is a directory")`,
  `ui="UI-NOU" cli="CLI-VECHI"`, verdictul dupa repornire `LaZi` = true.
- Ce ar trebui: toate `.vechi` sterse/eliberate inainte de prima redenumire
  (sau inlocuire in doua faze cu revenire pe toate); verdictul sa verifice si
  amprentele fisierelor surori din director.

### K-PLATFORMA-6: Exe redenumit (browser „(1)", alte majuscule) = actualizare imposibila, cu mesaj care acuza release-ul
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/platforma/src/actualizare.rs:331-335; rust/app/src/actualizare.rs:113-124
- Ce se intampla: numele exe-ului care ruleaza (`current_exe`) trebuie sa fie
  cheie exacta in manifest. Un al doilea download in browser da
  `gmotion-ui (1).exe`; pe Windows `GMotion-UI.exe` e acelasi fisier, dar alta
  cheie. Mesajul e GM-PLAT-013 („versiunea publicata nu poate fi citita"),
  care trimite omul la release, nu la numele fisierului.
- Reproducere: `k9_...`: `Err("[GM-PLAT-013] versiunea publicata nu poate fi
  citita: versiunea publicata nu contine gmotion-ui (1).exe")`; la fel pentru
  `GMotion-UI.exe`.
- Ce ar trebui: potrivire fara majuscule pe Windows, si mesaj propriu („exe-ul
  se numeste X; redenumeste-l gmotion-ui.exe").
- Reparat: d601826 (potrivire fara majuscule pe Windows; un exe redenumit da GM-PLAT-017 cu numele publicate, nu GM-PLAT-013).

### K-PLATFORMA-7: Pe Linux repornirea dupa actualizare porneste exe-ul vechi; `.nou` comun intre doua instante
- Gravitate: MIC
- Stare: CONFIRMAT (Linux); SUSPECTAT (doua instante)
- Unde: rust/app/src/actualizare.rs:100-106; rust/platforma/src/actualizare.rs:343-346, 456-480
- Ce se intampla: (a) pe Linux `current_exe()` citeste `/proc/self/exe`, care
  dupa redenumire arata `...vechi`; `reporneste` relanseaza versiunea veche, iar
  `curata` din ea cauta `*.vechi.vechi`. (b) Doua instante care actualizeaza in
  acelasi timp scriu in acelasi `<exe>.nou`; pe Linux una poate redenumi in loc
  un fisier pe care cealalta inca il scrie (verificat de prima, trunchiat de a
  doua). Pe Windows redenumirea unui fisier deschis de curl cade, deci acolo
  ramane doar o eroare.
- Reproducere: (a) `cp /bin/sleep gm-ui; ./gm-ui 5 & mv gm-ui gm-ui.vechi;
  readlink /proc/$!/exe` -> `.../gm-ui.vechi`. (b) urmarire de cod.
- Ce ar trebui: calea exe-ului retinuta la pornire; `.nou` cu nume unic si
  lacat pe director cat dureaza actualizarea.
- Reparat: e28288e (fereastra retine calea exe-ului la pornire, fara `.vechi`; lacat al sistemului pe `.gmotion-actualizare.lacat` in director cat dureaza `aplica`, iar `curata` nu atinge o actualizare in curs).

### K-PLATFORMA-8: Doua sesiuni puse deoparte in acelasi minut: a doua o sterge pe prima
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/platforma/src/sesiune.rs:390-412 (`pune_deoparte`, marcaj din `timp::acum()` = rezolutie de minut, `rename` care inlocuieste)
- Ce se intampla: copia „corupta" e singura urma a muncii (ex. sesiune de alt
  utilizator/alta versiune). A doua punere deoparte in acelasi minut are
  acelasi nume si `rename` o inlocuieste tacut. Testul existent spune exact
  contrariul („a doua sesiune ilizibila n-o acopera pe prima").
- Reproducere: `k1_...`: a = b = `ref-91fbb0b34af3.corupt-202612141836.dat.bak`,
  continutul lui a = `"A-DOUA-COPIE"`, un singur fisier in director.
- Ce ar trebui: marcaj cu secunde + contor, sau `create_new` si sufix
  incrementat cand exista.

### K-PLATFORMA-9: Invariantul 3d („o sesiune ilizibila nu se suprascrie") nu e impus de platforma; fereastra il ocoleste la salvare
- Gravitate: MEDIU
- Stare: CONFIRMAT (platforma); SUSPECTAT (calea din fereastra, urmarire de cod)
- Unde: rust/platforma/src/sesiune.rs:251-278 (`salveaza`); rust/app/src/stare.rs:299-309 (`scrie_sesiunea`: `.incarca(..).ok().flatten().unwrap_or_else(noua)`); rust/app/src/offline.rs:420
- Ce se intampla: `salveaza` scrie peste orice fisier, citibil sau nu. Garda
  exista doar la deschidere (`sesiune_salvata` -> `pune_deoparte`). La
  **salvare**, fereastra inghite eroarea de citire: daca intre timp sesiunea a
  devenit ilizibila pentru ea (un `gmotion` mai nou a scris `versiune: 2`;
  DPAPI refuza dupa resetarea parolei; fisier atins de altcineva), unirea in
  trei cai porneste de la o sesiune goala si suprascrie tot (baze, texte
  finale, bife ale altor baze).
- Reproducere: `k2_...`: fisier de sesiune cu `MUNCA-DE-ALTA-VERSIUNE`,
  `incarca` -> Err, apoi `salveaza` -> fisierul devine o sesiune goala, munca
  disparuta fara urma.
- Ce ar trebui: `salveaza` sa refuze (sau sa puna deoparte singur) cand
  fisierul existent nu se poate citi; `scrie_sesiunea` sa nu transforme Err in
  „sesiune noua".

### K-PLATFORMA-10: Cheia de sesiune uneste tinte diferite (`SRV\INST,1433` = `SRV\INST`)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/platforma/src/sesiune.rs:156-159 (`server_normalizat`)
- Ce se intampla: `,1433` se taie si dupa o instanta numita. Dar portul dat
  bate instanta (`port_tinta`, db/src/sqlserver.rs:622-626), deci
  `SRV\INST,1433` e instanta implicita de pe 1433, iar `SRV\INST` e instanta
  numita gasita prin SQL Browser: doua servere, aceeasi sesiune (bife si texte
  finale ale unuia aplicate la deploy pe celalalt). Invers, `.` si `localhost`
  (acelasi server) au sesiuni separate.
- Reproducere: `k3_...`: `"srv\\inst"` pentru ambele forme, `slug egal: true`;
  `'.' vs localhost egal: false`.
- Ce ar trebui: `:1433` taiat doar cand nu exista `\instanta`; `.`/`(local)`
  -> `localhost`.
- Reparat: d8f75a5 (`:1433` taiat doar fara `\instanta`, `.`/`(local)` = `localhost`; sesiunea de sub cheia veche se muta la serverul care a scris-o).

### K-PLATFORMA-11: Doua ferestre pornite in aceeasi secunda isi trunchiaza jurnalul
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/platforma/src/jurnal.rs:257-264 (`File::create`), 270-289 (`fisier_nou`), timp.rs:80-89
- Ce se intampla: numele are rezolutie de o secunda si fisierul se deschide cu
  `File::create` (trunchiere), fara `create_new`. A doua instanta (dublu clic
  repetat, repornirea dupa actualizare cat prima inca se inchide) goleste
  jurnalul primei; prima continua sa scrie la offsetul ei, deci fisierul
  primeste o gaura de NUL-uri si liniile primei pornirii se pierd - exact
  jurnalul cerut „trimite-mi ce s-a intamplat". In plus rotatia (`>= PASTRATE`)
  poate sterge fisierul activ al altei instante (pe Linux reuseste).
  Tot aici: `porneste_cu_fisier` creeaza (si trunchiaza) fisierul **inainte**
  sa verifice `PORNIT`, deci si o a doua chemare in acelasi proces il goleste.
- Reproducere: `k7_...`: dupa prima linie fisierul are 215 octeti; a doua
  `porneste_cu_fisier` in aceeasi secunda intoarce aceeasi cale, fisierul are
  0 octeti, iar dupa urmatoarea linie contine 215 octeti NUL.
- Ce ar trebui: `create_new` + sufix (pid sau contor) la coliziune; verificarea
  `PORNIT` inainte de creare.

### K-PLATFORMA-12: Jurnalul pe disc si pe stderr lasa trecute ESC[..m (inclusiv „ascuns"), bidi, U+2028, U+0085
- Gravitate: MIC
- Stare: CONFIRMAT (F-B7 reparat doar in tamponul din memorie)
- Unde: rust/platforma/src/jurnal.rs:96-129 (`Curatat`)
- Ce se intampla: `Curatat` scapa doar octetii < 0x20 si 0x7f si lasa orice
  `ESC [ cifre ; m`. Un nume venit de pe server/din instantaneu cu `ESC[8m`
  face restul liniei invizibil in terminal; U+202E inverseaza textul; U+2028 si
  U+0085 (NEL) rup linia in editoarele care le trateaza ca rand nou, deci se
  pot fabrica linii `[ERROR]` false in fisierul trimis la depanare. `curata_linie`
  (tamponul) le scapa corect - doua reguli pentru acelasi lucru.
- Reproducere: `k8_...` cu `%server` =
  `"SRV\x1b[8mASCUNS\x1b[0m\u{202e}exe.txt\u{2028}[ERROR] fals\u{85}x"`:
  fisierul contine octetii bruti (`\u{1b}[8m`, `\u{202e}`, `\u{2028}`, `\u{85}`),
  stderr la fel (`^[[8mASCUNS`), tamponul `\\u{1b}[8m...`.
- Ce ar trebui: aceeasi functie de curatare pe valorile campurilor in toate
  straturile; culorile doar de la formatter (cu `with_ansi`), nu din date.
- Reparat: f89c048 (fisierul si stderr formateaza campurile prin aceeasi functie ca tamponul, cu invizibilele din `db::caracter_invizibil`; culorile doar de la formatter).

### K-PLATFORMA-13: Fisierul de jurnal e 0644 pe Unix
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/platforma/src/jurnal.rs:258
- Ce se intampla: sesiunile sunt 0600 (F-B7), jurnalul - cu servere,
  utilizatori SQL, baze, inceputul interogarilor - e creat cu umask-ul (0644).
- Reproducere: `k7_...`: `drepturi fisier: 644`.
- Ce ar trebui: `OpenOptions` cu `mode(0o600)`, ca `scrie_atomic`.
- Reparat: 6b20d2c (`deschide_nou` creeaza jurnalul cu `mode(0o600)`).

### K-PLATFORMA-14: `Instantaneu::scrie` are nume temporar fix si nu face sync (F-B7, partea din fixture.rs, nereparata)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/db/src/fixture.rs:68-88
- Ce se intampla: `cai::scrie_atomic` a fost reparat (nume unic, `sync_all`,
  0600); `Instantaneu::scrie` foloseste in continuare `x.tmp-gmotion` fix,
  `std::fs::write` (trunchiere) si fara `sync_all`. Doua scrieri pe aceeasi
  cale (doua `gmotion instantaneu --iesire`, fereastra + CLI) isi amesteca
  temporarul si lasa un instantaneu stricat; o cadere de curent poate lasa
  fisier gol.
- Reproducere: `d4_...`: 4 fire cu bariera, 60 de runde, instantanee de
  ~2,5 MB: `scrieri cazute: 48, instantanee ramase stricate: 1 din 60`
  (`GM-DB-007 ... trailing characters at line 30022 column 8`).
- Ce ar trebui: aceeasi regula ca `platforma::cai::scrie_atomic` (nume
  temporar unic pe proces si apel, `create_new`, `sync_all`).
- Acoperit de: c9f3caa (K-CLI-03: `Instantaneu::scrie` scos, instantaneul se scrie prin `platforma::cai::scrie_atomic`).

### K-PLATFORMA-15: Instantaneu cu aceeasi baza de doua ori: ultima castiga tacut
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/db/src/fixture.rs:41, 130-160 (`valideaza`)
- Ce se intampla: `baze` e `BTreeMap`; serde_json pastreaza ultima cheie
  duplicata fara eroare. `valideaza` prinde obiectele duplicate in aceeasi
  baza, dar nu bazele duplicate. Un instantaneu lipit de mana din doua
  exporturi pierde tacut toate obiectele primei copii.
- Reproducere: `d1_...`: `"B":[pImportant], "B":[pAltul]` ->
  `obiecte in B: ["dbo.pAltul"]`, fara eroare.
- Ce ar trebui: deserializare cu detectarea cheilor duplicate (visitor propriu
  sau `serde_json::Value` + verificare) -> GM-DB-007.
- Reparat: 5a01ef1 (`baze`, `evenimente`, `stari_upgrade` printr-un vizitator care refuza cheia repetata, GM-DB-007).

### K-PLATFORMA-16: GM-DB-011 lasa trecute bidi, separatori de rand, zero-width, BOM, nume doar din spatii; limita e in caractere, nu in UTF-16
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/db/src/eroare.rs:133-138 (`valideaza_baza`)
- Ce se intampla: `char::is_control` acopera doar Cc. Trec: `Prod\u{202e}txt.exe`,
  `a\u{2028}b`, `a\u{200b}b`, `\u{feff}Prod`, `" "`, `"Prod "`. Comentariul
  spune ca aceste nume „ar strica jurnalele si scripturile" - tocmai ele trec,
  si ajung in fisierul de jurnal (K-12), in antetul scripturilor si in lista
  de baze. Limita de 128 e pe `chars()`; SQL Server numara unitati UTF-16:
  128 de emoji (256 unitati) trec validarea si cad abia pe server.
- Reproducere: `d2_...`: toate de mai sus -> `Ok(())`; `"😀"x128 (utf16=256)
  -> Ok(())`; `x\u{85}y` -> GM-DB-011 (singurul refuzat).
- Ce ar trebui: refuz si pe categoriile Cf/Zl/Zp (bidi, zero-width, BOM),
  numele doar din spatii, `encode_utf16().count() > 128`.
- Reparat: 781fcae (refuz pe Unicode Cf, U+2028/U+2029, nume doar din spatii, peste 128 unitati UTF-16); bidi era deja refuzat de ef64048 (K-CLI-14).

### K-PLATFORMA-17: Serverul declarat in instantaneu nu e validat deloc
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/db/src/fixture.rs:130-160, 214-219 (`identitate`)
- Ce se intampla: `valideaza` verifica bazele si obiectele, nu `server`.
  ESC, NUL, rand nou ajung in `identitate()` -> cheia si campul `server` al
  sesiunii, bara laterala, antetul compararii, jurnalul pe disc (ESC de
  culoare trece, vezi K-12).
- Reproducere: `d3_...`: `"server":"PROD\u001b[2J\u0000\n[ERROR] fals"` se
  incarca; `identitate = "instantaneu PROD\u{1b}[2J\0\n[ERROR] fals"`.
- Ce ar trebui: `server` prin aceeasi regula ca numele de baza (fara
  control/format), altfel GM-DB-007.
- Reparat: ea6555e (`server` prin aceeasi regula ca numele de baza, altfel GM-DB-007).

### K-PLATFORMA-18: Instantaneu fara limita de marime, ~3x memorie
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/db/src/fixture.rs:92-104, 295-304 (`std::fs::read` + `o.to_vec()` + `from_str`)
- Ce se intampla: tot fisierul in memorie, apoi copiat (`to_vec`, chiar fara
  BOM), apoi parsat; `obiecte()` mai cloneaza o data. Un instantaneu de 1-2 GB
  primit de la cineva opreste aplicatia (OOM, abort, nu eroare).
- Reproducere: `d5_...`: obiect cu definitie de 100.000.000 octeti -> `Ok`
  in 446 ms, `VmHWM: 296332 kB`.
- Ce ar trebui: plafon declarat (ex. 512 MB) verificat pe `metadata().len()`
  cu GM-DB-007; `String::from_utf8(o)` pe vectorul primit, fara copie.
- Plafonul acoperit de: b87ac07 (K-CLI-05, 512 MiB pe metadata). Reparat: 11106eb (decodarea fara copie a vectorului citit).

### K-PLATFORMA-19: „Verifica pe server" trimite codul dupa `SET NOEXEC ON` fara garda contra `SET NOEXEC OFF` (D-17, nereparat)
- Gravitate: MEDIU
- Stare: SUSPECTAT (cere SQL Server)
- Unde: rust/db/src/sqlserver.rs:317-345 (`verifica_pe_conexiune`)
- Ce se intampla: proba `SELECT 1` confirma modul doar **inainte** de cod.
  Codul utilizatorului (sau text final lipit de undeva) cu `SET NOEXEC OFF;
  DROP ...` sau `SET PARSEONLY OFF; ...` in acelasi batch reactiveaza executia
  in mijlocul lui - functia promite „fara efecte" (CRATE.md). Raportat ca D-17
  in audit-qa-2026-11-23-clever-cerf.md, proba nerulata, codul neschimbat.
- Reproducere: proba din auditul citat, pe o baza de test:
  `SET NOEXEC OFF; CREATE TABLE dbo.gmotion_proba (x INT);` trimis prin
  `gmotion ... --pe-server` -> daca tabela exista dupa, e confirmat.
- Ce ar trebui: refuz (GM-DB-013) daca textul contine `SET NOEXEC` /
  `SET PARSEONLY` / `SET FMTONLY` in afara comentariilor si sirurilor (lexerul
  din `core`), si/sau totul intr-o tranzactie cu `ROLLBACK` garantat.

### K-PLATFORMA-20: `acum_compact` citeste ceasul de doua ori
- Gravitate: MIC
- Stare: SUSPECTAT (fereastra de microsecunde, nedeterminist)
- Unde: rust/platforma/src/timp.rs:80-89
- Ce se intampla: minutul vine din `acum()`, secunda din al doilea
  `SystemTime::now()`. La 14:52:59.9999 -> 14:53:00.0001 iese `..._145200`:
  un marcaj cu ~60 s in urma, nemonoton. Numele de jurnal se sorteaza gresit
  (rotatia poate sterge cel mai nou), iar un deploy ulterior poate primi
  acelasi director ca unul de la 14:52:00 (GM-MOD-010).
- Reproducere: urmarire de cod.
- Ce ar trebui: un singur `now()`, din care se calculeaza tot.
- Reparat: 39852c2 (marcajul compact dintr-o singura citire a ceasului).

### K-PLATFORMA-21: Descoperirea poate fi blocata de un host de pe LAN
- Gravitate: MIC
- Stare: SUSPECTAT (n-am inundat reteaua)
- Unde: rust/db/src/descoperire.rs:143-154
- Ce se intampla: orice datagrama pe portul nostru e parsata (64 KB pot purta
  ~2000 de instante) si deduplicata cu `gasite.iter().any` - O(n^2), fara
  plafon. Bucla se opreste dupa timeout doar intre datagrame; doua secunde de
  raspunsuri inundate dau milioane de comparatii de siruri si o lista enorma in
  interfata. Primul raspuns pentru un nume castiga (afisarea IP-ului poate fi
  falsificata).
- Reproducere: urmarire de cod.
- Ce ar trebui: `HashSet` pe nume, plafon de instante (ex. 1000) si de
  datagrame.
- Reparat: bc26be0 (deduplicare pe `HashSet`, plafon 1000 de instante si 4096 de datagrame).

### K-PLATFORMA-22: Timeout de 600 s si pe interogarile de 1 rand („Testeaza conexiunea", lista de baze)
- Gravitate: MIC
- Stare: SUSPECTAT (fara server TDS fals aici)
- Unde: rust/db/src/sqlserver.rs:108, 239-252, 361-376, 425-435
- Ce se intampla: `TIMEOUT_INTEROGARE` (gandit pentru 21.000 de obiecte) se
  aplica si lui `INTEROGARE_INFO` / `INTEROGARE_BAZE`. Un server care accepta
  login-ul si apoi tace tine ecranul de conectare 10 minute in „se conecteaza".
- Reproducere: urmarire de cod.
- Ce ar trebui: timeout scurt (ex. `timeout_conectare`) pentru interogarile
  de verificare/listare.
- Reparat: bf1b93e (lista de baze si verificarea au timeout-ul conectarii; neprobat pe un server care tace).

### K-PLATFORMA-23: Resturi nereparate din F-B7
- Gravitate: MIC
- Stare: CONFIRMAT (citire de cod)
- Unde: rust/platforma/src/timp.rs:10-21, 43-54; rust/db/src/model.rs:141-145
- Ce se intampla: `acum()` / `ceas()` sunt tot UTC fara marcaj (ora din
  panoul de jurnal, antetul scripturilor, „salvata" a sesiunilor e decalata cu
  2-3 ore fata de ora locala). Parola ramane `String` simplu toata sesiunea,
  fara stergere la iesire (copiata si in `SursaSqlServer`, in `AuthMethod`).
- Reproducere: citire de cod; F-B7 din audit-qa-2026-11-18.md le listeaza.
- Ce ar trebui: fus orar local sau sufix `UTC` vizibil; `zeroize` pe parola.
- Nereparat: decizia lui Mihai (ora locala sau sufix UTC; `acum()` e in sesiuni, antete si filtrele de data). `zeroize` ar cere o dependinta noua si n-ar sterge copia din `tiberius::AuthMethod`.

### K-PLATFORMA-24: Documentatia DPAPI promite mai mult decat face
- Gravitate: COSMETIC
- Stare: SUSPECTAT (Windows; nu exista masina aici)
- Unde: rust/platforma/src/protejare.rs:8-9, 101-112
- Ce se intampla: „legat de utilizator si masina... nimeni altcineva nu poate
  citi fisierul, nici copiindu-l". Fara `CRYPTPROTECT_LOCAL_MACHINE` si fara
  entropie, DPAPI e legat doar de utilizator: sesiunile din `%APPDATA%`
  (Roaming) se decripteaza pe orice masina cu profilul lui, si de orice proces
  al lui. Invers, o resetare de parola de catre admin (nu schimbare) face
  toate sesiunile GM-PLAT-004, iar fereastra le pune deoparte una cate una -
  criptarea unor date fara secrete aduce doar riscul de pierdere. O sesiune
  scrisa pe Linux (marcaj in clar) citita pe Windows da tot GM-PLAT-004 „alt
  utilizator sau alt calculator", desi e text clar.
- Reproducere: citire de cod.
- Ce ar trebui: textul corectat; decizie in JURNAL.md daca sesiunile fara
  secrete trebuie criptate.
- Reparat: 9809271 (textul spune DPAPI legat doar de utilizator, roaming, parola resetata, fisier clar de pe Linux; GM-PLAT-004 spune „contul Windows"). Criptarea sesiunilor fara secrete: decizia lui Mihai.

### K-PLATFORMA-25: Cod public mort
- Gravitate: COSMETIC
- Stare: CONFIRMAT
- Unde: rust/platforma/src/retea.rs:16 (`port_deschis`); rust/db/src/eroare.rs:106 (`merita_reincercat`)
- Ce se intampla: niciun apelant in workspace (`grep -rn` pe `app cli module`).
  `port_deschis` mai are si rezolvarea DNS blocanta fara timeout si
  incercari secventiale (n adrese x timeout).
- Reproducere: `grep -rn 'port_deschis\|merita_reincercat' rust --include=*.rs`
  -> doar definitiile si testele lor.
- Ce ar trebui: scoase, sau legate de ce promite CRATE.md.
- Reparat: 2a006c8 (`retea::port_deschis`, `GazdaNerezolvata` si `merita_reincercat` scoase; GM-PLAT-016 retras).

---

## Ce a tinut

- Parola: `Autentificare`/`SursaSqlServer`/`Acreditari` au `Debug` scris de
  mana; `descriere()` foloseste `Redactat`; callback-ul campului de parola e
  `secret` (fara argumente in jurnal); `Sesiune` n-are camp de parola; nicio
  cale gasita prin care parola ajunge in jurnal, sesiune, instantaneu sau
  clipboard.
- Sirul de conexiune: nu exista; `Config` se construieste pe campuri, deci `;`,
  `=`, `{` in utilizator/baza nu injecteaza nimic. Serverul e strict ASCII.
- Manifestul: `nume_valid` refuza `..`, separatori, nume care incep cu `.`;
  amprenta e hex mic de 64; `data` are forma fixa.
- Instantaneu malformat / UTF-16 / BOM / versiune: erori cu cod, fara panica;
  JSON adanc e oprit de limita de recursivitate a serde_json.
- `scrie_atomic` (sesiuni, configurare): nume unic, `sync_all`, 0600.
