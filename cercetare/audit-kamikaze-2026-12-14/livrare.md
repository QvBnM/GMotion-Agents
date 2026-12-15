# Kamikaze: LIVRARE

Zona: .github/workflows, release -> manifest -> sha256 -> actualizare, Cargo.toml/Cargo.lock,
unelte/*, poarta, .gitignore / date in git. Branch auditat: claude/agents-pas4 (70e9374).
Starea GitHub citita prin `gh api repos/QvBnM/GMotion-Agents/...` (REST, doar citire).

Verificat si NU vulnerabil (ca sa nu se mai caute):
- injectie in `run:` prin nume de branch / mesaj de commit: nu exista `${{ }}` cu date controlate
  de utilizator; `GITHUB_REF_NAME` si mesajul trec prin variabile de mediu, cu ghilimele, iar
  heredoc-ul Python e `<<'EOF'`.
- PR din fork: workflow-ul nu are `pull_request` / `pull_request_target`, deci un fork nu poate
  rula nimic si nu vede tokenul.
- manifestul: numele de fisier sunt validate (fara `/`, `..`, `.` la inceput), amprenta e
  64 hex mici, marimea si SHA-256 se verifica inainte de orice inlocuire.

---

### K-LIVRARE-1: orice push pe `claude/**` ajunge direct la toate aplicatiile instalate, fara teste si ocolind regula „main doar prin PR"
- Gravitate: CRITIC
- Stare: CONFIRMAT
- Unde: .github/workflows/ultima-versiune.yml:14-17 si 66-71; ruleset-ul 29488826 din GMotion-Agents
- Ce se intampla: workflow-ul se declanseaza pe `push` pe `main` SI pe `claude/**`, compileaza
  si publica in `ultima`, adica exact ce descarca butonul de actualizare. Nu ruleaza nici
  `cargo test`, nici poarta: doar `cargo build --release`. Ruleset-ul de pe GMotion-Agents
  (cerere de PR, fara force-push) se aplica numai pe `~DEFAULT_BRANCH`; `claude/**` nu e
  protejat deloc. Deci protectia lui `main` (JURNAL 2026-12-14) nu protejeaza canalul de
  livrare: un branch de lucru, un experiment neterminat sau un branch vechi rebazat (data de
  commit noua) devine imediat versiunea clientilor. Exact asta s-a intamplat deja: release-ul
  `ultima` e acum `claude/agents-pas4` (70e9374), al carui PR #1 e inca deschis, nemerged.
  Doi agenti care imping in paralel pe branch-uri diferite isi inlocuiesc unul altuia
  versiunea publicata dupa data commit-ului, nu dupa ce contine.
- Reproducere: `gh api repos/QvBnM/GMotion-Agents/releases --jq '.[0].name,.[0].target_commitish'`
  -> „Ultima versiune (70e9374, 2026-12-14)", 70e93742...; manifestul publicat are
  `"branch": "claude/agents-pas4"`; `gh api repos/QvBnM/GMotion-Agents/pulls?state=all` ->
  #1 head=claude/agents-pas4, state=open, merged_at=null; ruleset: `conditions.ref_name.include
  = ["~DEFAULT_BRANCH"]`; `gh api repos/QvBnM/GMotion-Agents/branches/main/protection` -> 404.
- Ce ar trebui: publicarea doar de pe `main` (dupa merge), iar jobul de publicare sa depinda de
  un job care ruleaza testele (cel putin `cargo test --locked` pe Windows). Branch-urile
  `claude/**` pot construi artefacte de proba, dar nu in `ultima`.

### K-LIVRARE-2: un commit cu data in viitor ingheata actualizarile pentru totdeauna (si in workflow, si in aplicatii)
- Gravitate: MARE
- Stare: CONFIRMAT
- Unde: .github/workflows/ultima-versiune.yml:43,51; rust/platforma/src/actualizare.rs:177-180 si 510-520
- Ce se intampla: „mai nou" = data de committer, care e ce spune ceasul masinii care face
  commit-ul (sau `GIT_COMMITTER_DATE`). Un singur commit cu data in viitor (ceas gresit intr-un
  container de agent, fus orar gresit, sau intentionat) se publica si apoi:
  (a) workflow-ul refuza orice commit real ulterior („Publicata e mai noua; nu inlocuiesc");
  (b) fiecare aplicatie care a luat versiunea aceea vede orice versiune reala ulterioara ca
  `MaiNouaDecatPublicata` si nu se mai actualizeaza niciodata din fereastra. Iesirea cere
  stergerea manuala a release-ului si `gmotion actualizare --forteaza` pe fiecare masina (UI-ul
  nu ofera fortarea). `data_valida` verifica doar forma, nu si valoarea: accepta
  `9999-99-99T99:99:99Z`. Acelasi criteriu (`committerdate`) e in unelte/ultima-versiune.sh,
  deci acelasi branch ar fi raportat „ultima versiune" la pornirea fiecarei sesiuni.
- Reproducere: test temporar in rust/platforma/tests (sters):
  `Manifest::din_json(.. "data":"9999-99-99T99:99:99Z" ..)` -> Ok; `compara(Versiune{commit:c,
  data:"2099-01-01T00:00:00Z"}, manifest{commit:d, data:"2026-12-20T10:00:00Z"})` ->
  `Verdict::MaiNouaDecatPublicata`. Workflow: intr-un repo de proba,
  `GIT_COMMITTER_DATE=2099-01-01T00:00:00Z git commit` + logica de la liniile 43/51 cu un commit
  real din 2026-12-20 -> „publica=nu".
- Ce ar trebui: ordonare dupa ceva monoton controlat de CI (`github.run_number`, sau numarul
  de commit-uri de pe `main`), nu dupa ceasul autorului; respingerea in workflow a unei date mai
  mari decat ora runner-ului; in client, refuzarea unei date mai mari decat „acum + marja" si
  validarea lunii/zilei/orei.

### K-LIVRARE-3: actiuni neprinse la SHA si tokenul `contents: write` disponibil cat ruleaza tot `cargo build`
- Gravitate: MARE
- Stare: SUSPECTAT (din config; un atac pe lantul de aprovizionare nu se reproduce aici)
- Unde: .github/workflows/ultima-versiune.yml:24-25, 35, 37, 58, 61, 71
- Ce se intampla: `dtolnay/rust-toolchain@stable` (un branch, nu un tag), `Swatinem/rust-cache@v2`
  si `actions/checkout@v4` sunt referinte mutabile. `GH_TOKEN` (contents: write) e pus la nivel
  de job, deci e in mediul tuturor pasilor, inclusiv in `cargo build`, care ruleaza `build.rs`
  si proc-macro-urile celor ~620 de pachete din Cargo.lock. In plus, `actions/checkout` lasa
  implicit tokenul in `.git/config` (`persist-credentials`). Orice actiune compromisa sau orice
  `build.rs` compromis poate inlocui exe-urile si manifestul din `ultima` (manifestul se
  calculeaza din ce e pe disc, deci sha256 se potriveste) si muta tag-ul `ultima`: cod
  arbitrar pe toate masinile clientilor (precedentul tj-actions/changed-files, martie 2025).
- Reproducere: n/a (analiza de configuratie).
- Ce ar trebui: actiunile prinse la SHA complet; doua joburi: build (permissions:
  contents: read, `persist-credentials: false`, fara GH_TOKEN) care urca artefactul, si
  publicare (contents: write) care doar descarca artefactul si il pune in release.

### K-LIVRARE-4: autenticitatea actualizarii se sprijina doar pe contul GitHub; nicio semnatura
- Gravitate: MEDIU
- Stare: CONFIRMAT (din cod: nu exista verificare de semnatura; nimic de reprodus dincolo de lipsa ei)
- Unde: rust/platforma/src/actualizare.rs:276-282, 431-452; ultima-versiune.yml:110
- Ce se intampla: manifestul si exe-urile vin din acelasi loc, iar amprenta SHA-256 doar
  leaga exe-ul de manifest; protejeaza de trunchiere, nu de falsificare. Oricine are drept de
  scriere in repo (toti agentii care imping pe `claude/**`), orice token cu `contents: write`
  (K-LIVRARE-3) sau un cont GitHub compromis publica cod care se instaleaza fara alta verificare.
  Exe-urile nu au semnatura Authenticode, iar nota release-ului ii invata pe utilizatori sa
  treaca de SmartScreen („More info -> Run anyway").
- Reproducere: n/a.
- Ce ar trebui: manifest semnat (de exemplu minisign / ed25519) cu cheia publica compilata in
  aplicatie si cheia privata intr-un secret folosit doar de jobul de publicare de pe `main`;
  pe termen lung, semnatura Authenticode.

### K-LIVRARE-5: garda pe data se dezactiveaza in tacere cand citirea manifestului publicat esueaza
- Gravitate: MEDIU
- Stare: SUSPECTAT (comportament GitHub/gh; nu am rulat workflow-ul)
- Unde: .github/workflows/ultima-versiune.yml:46-56
- Ce se intampla: `gh release download ultima ... 2>/dev/null` intr-un `if`: orice esec (limita
  de rata, retea, eroare API, release ramas in ciorna, vezi K-LIVRARE-6; API-ul „release by
  tag" nu intoarce ciornele) lasa `PUBLICAT=""`, iar asta e tratat ca „nimic publicat" ->
  `publica=da`. Atunci un push de pe un branch vechi inlocuieste o versiune mai noua, exact ce
  garda trebuia sa opreasca.
- Reproducere: n/a; logica: `PUBLICAT` gol => ramura `else` => `publica=da`.
- Ce ar trebui: distinge „release-ul nu exista" (404 explicit) de „n-am putut citi"; la al
  doilea caz, jobul cade.

### K-LIVRARE-6: `cancel-in-progress` comun tuturor branch-urilor: un push vechi opreste un build nou, iar o oprire la momentul gresit lasa release-ul in ciorna
- Gravitate: MEDIU
- Stare: SUSPECTAT (semantica concurrency din GitHub Actions; nu am rulat)
- Unde: .github/workflows/ultima-versiune.yml:20-22, 123-140
- Ce se intampla: (a) grupul `ultima-versiune` e unul pentru toate branch-urile: build-ul unui
  commit nou (30+ minute) e anulat de un push ulterior pe un branch cu commit mai vechi; acel
  push compara cu ce era publicat inainte (inca vechi), publica, si versiunea noua nu mai ajunge
  publicata pana la urmatorul push. (b) Anularea poate cadea intre cele doua `PATCH`-uri
  (draft=true / draft=false): release-ul ramane ciorna, URL-ul `releases/download/ultima/...`
  da 404 si fiecare aplicatie raporteaza eroare de actualizare; repararea de la linia 113 ruleaza
  doar intr-un run care ajunge la pasul de publicare, iar ciorna dezactiveaza si garda de data
  (K-LIVRARE-5). (c) Anularea intre cele doua `upload --clobber` lasa exe nou cu manifest vechi.
- Reproducere: n/a.
- Ce ar trebui: `cancel-in-progress: false` (sau grup per branch pentru build si un grup
  separat, fara anulare, pentru publicare); pasul de publicare scurt si fara anulare.

### K-LIVRARE-7: actualizarea a doua exe-uri se poate opri la jumatate si lasa versiuni amestecate
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/platforma/src/actualizare.rs:379-393 (si 454-466)
- Ce se intampla: inlocuirea merge fisier cu fisier; daca al doilea cade, primul ramane
  inlocuit, nu se revine. Ordinea e alfabetica (`gmotion-ui.exe` < `gmotion.exe`), deci
  scenariul real: `gmotion.exe.vechi` de la actualizarea trecuta nu se poate sterge (CLI-ul vechi
  inca ruleaza intr-un terminal) -> eroare GM-PLAT-015 dupa ce `gmotion-ui.exe` e deja nou.
  Aplicatia arata „actualizarea a cazut", dar la repornire ruleaza versiunea noua, cu un
  `gmotion.exe` vechi alaturi. Comentariul modulului promite „drum de intoarcere".
- Reproducere: test temporar rust/platforma/tests/kamikaze_livrare_1.rs (sters): director cu
  `gmotion-ui.exe`="vechi-ui", `gmotion.exe`="vechi-cli", `gmotion.exe.vechi/plin/` (director
  nevid) -> `aplica` = Err("GM-PLAT-015"), `gmotion-ui.exe` = "nou-ui", `gmotion.exe` = "vechi-cli".
- Ce ar trebui: intai se sterg/verifica toate `.vechi` (sau se face tot pasul 2 pe toate
  fisierele si, la orice esec, se pun la loc cele deja mutate), apoi se inlocuieste.

### K-LIVRARE-8: poarta intrerupta lasa fixture-ul protejat regenerat, iar rularea urmatoare e verde
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: unelte/verifica.sh:505-523 (functia `harness`), unelte/verifica.bat:41-62
- Ce se intampla: generatorul scrie direct in `referinta/rezultate_js.json` /
  `rezultate_python.json`; copia originalului e in `mktemp`, fara `trap`. Ctrl-C (sau o oprire de
  sesiune) cat ruleaza generatorul lasa fixture-ul regenerat pe disc si copia pierduta in /tmp.
  Rularea urmatoare compara regenerat cu regenerat -> „ok". Doua porti in paralel pe acelasi
  checkout (5 agenti!) pot ajunge la acelasi rezultat: una salveaza drept „original" fixture-ul
  deja rescris de cealalta. E varianta neacoperita a lui D-1 (auditul 2026-11-23, reparat doar
  pe calea normala). Pe Windows, `.copie` ramane in referinta/.
- Reproducere: functia `harness` extrasa verbatim, rulata pe un fixture „ORIGINAL" cu un
  generator care scrie „REGENERAT" si doarme 5 s; `kill` dupa 1 s -> fixture-ul contine
  „REGENERAT".
- Ce ar trebui: generatorii scriu intr-un fisier temporar (argument de iesire) si se compara
  cu fixture-ul, fara sa-l atinga; sau `trap` care pune originalul la loc.
- Reparat: c019028 (generatorii scriu intr-un fisier temporar comparat cu fixture-ul; poarta, sh si bat, nu mai atinge fixture-ul)

### K-LIVRARE-9: verificarea „core nu atinge I/O" se ocoleste cu un `use` grupat
- Gravitate: MEDIU
- Stare: CONFIRMAT (regex-ul copiat verbatim din poarta)
- Unde: unelte/verifica.sh:117-129
- Ce se intampla: regex-ul cere `std::fs` lipit. Scapa: `use std::{fs, io::Read};`, un `use std::{`
  pe mai multe linii, `use std::*;`, `extern crate std as s; s::fs::...`, si orice linie care are
  `//` intr-un sir inainte de cod (`let u = "http://x"; std::fs::read(..)` - linia se taie la `//`).
  Toate compileaza si pe wasm32, deci regula 3 din CLAUDE.md trece verde.
- Reproducere: `python3 -I` cu `INTERZIS` din verifica.sh:119 pe liniile de mai sus -> SCAPA
  pentru toate, PRINS doar pentru `use ::std::fs;`.
- Ce ar trebui: verificare pe cod, nu pe text: de exemplu `#![cfg_attr(not(test), no_std)]` +
  `alloc` in core, sau `clippy::disallowed_methods`/`disallowed_types` in clippy.toml pentru
  `std::fs`, `std::net`, `std::process`, `std::env`.
- Reparat: e6b242e (regula in rust/core/clippy.toml, disallowed-methods/types/macros; poarta probeaza formele ocolite si un allow in core)

### K-LIVRARE-10: directia dependentelor se ocoleste in continuare (cheie cu ghilimele, indentata, `package` cu apostrof)
- Gravitate: MEDIU
- Stare: CONFIRMAT (regex-urile copiate verbatim din poarta)
- Unde: unelte/verifica.sh:175-178
- Ce se intampla: dupa D-6 s-au adaugat doua regex-uri, dar toate raman pe text. Scapa forme
  TOML valide pe care Cargo le accepta: `"gmotion-app" = { path = "../app" }`, `  gmotion-app = ...`
  (indentat), `baza = { package = 'gmotion-app', path = ... }`, `[dependencies."gmotion-app"]`.
  Regresie / reparare incompleta a lui D-6.
- Reproducere: cele trei regex-uri din verifica.sh:175-177 pe cele patru forme -> SCAPA la toate.
- Ce ar trebui: din `cargo metadata` (deja folosit la MSRV): `packages[].dependencies[].name`.
- Reparat: 5e3c839 (dependentele din `cargo metadata --no-deps`; cele patru forme cad acum)

### K-LIVRARE-11: `unelte/ultima-versiune.*` se uita doar la `origin`, care aici e repo-ul parasit
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: unelte/ultima-versiune.sh:17-28, 58; unelte/ultima-versiune.ps1:9-19, 41-52
- Ce se intampla: in acest checkout `origin` = QvBnM/GMotion-rust (unde „nu se mai lucreaza"),
  iar GMotion-Agents e remote-ul `agents`. Pasul 0 de pornire spune „Esti pe varf" si nu vede
  niciun branch sau PR din GMotion-Agents, deci lucrul paralel de acolo e invizibil. Pe Windows,
  `ultima-versiune.ps1` nici nu iese cu 2 la lucru paralel (CLAUDE.md pasul 0 se bazeaza pe
  „scriptul iese cu 2").
- Reproducere: scriptul rulat fara `git fetch` -> „Ultima versiune:
  claude/gmotion-ultima-2026-12-14 ... Esti pe varf", rc=0; `git remote -v` -> origin =
  GMotion-rust, agents = GMotion-Agents.
- Ce ar trebui: remote-ul ales din URL (GMotion-Agents) sau toate remote-urile; `.ps1` cu
  `exit 2` ca varianta bash.
- Reparat: ac27b06 (sh si ps1 aleg remote-ul GMotion-Agents, `origin` doar rezerva; ps1 iese cu 2 la lucru paralel)

### K-LIVRARE-12: `verifica.bat` scrie „POARTA VERDE" dupa ce a sarit majoritatea verificarilor, fara sa le numeasca
- Gravitate: MEDIU
- Stare: SUSPECTAT (citit; nu am Windows)
- Unde: unelte/verifica.bat:1-39
- Ce se intampla: ruleaza fmt, clippy, teste, harness si buget. Nu ruleaza: directia
  dependentelor, core fara I/O, wasm, MSRV, CRATE.md/api-hash, stare si etape, diacritice,
  butoane, texte/culori in .slint, `mostenire/` neschimbat, paritate. Le mentioneaza doar intr-un
  comentariu REM, nu in iesire, si totusi incheie cu „POARTA VERDE". CLAUDE.md §1 numeste
  `verifica.bat` poarta si cere ca poarta sa spuna explicit ce a sarit.
- Reproducere: n/a.
- Ce ar trebui: lista de „sarit" tiparita, sau `verifica.bat` sa cheme `bash unelte/verifica.sh`
  cand exista Git Bash si sa spuna „POARTA PARTIALA" altfel.
- Reparat: 40f003b (verifica.bat tipareste ce sare si incheie cu POARTA PARTIALA, nu POARTA VERDE)

### K-LIVRARE-13: date reale de client si cod proprietar intr-un repo public
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: referinta/instantanee/testsimilitudine.json (camp `server` + numele bazelor);
  unelte/etapa6.ps1:21-26 (valori implicite: instanta interna, utilizatorul `sa`, bazele);
  rust/core/tests/date/*.sql (bo_reconcile_*, updateitemcost_*, deploy_uspD406_*, eutransactiontype_*);
  numele instantei apare in 9 fisiere urmarite (inclusiv rust/cli/src/sursa.rs,
  rust/db/src/sqlserver.rs, rust/fereastra/src/model_conectare.rs, JURNAL.md), numele bazelor
  clientului in 18
- Ce se intampla: repo-ul GMotion-Agents (si GMotion-rust) e public. Instantaneul contine
  numele real al instantei SQL interne si numele bazelor ERP ale unui client; fisierele SQL de
  test sunt proceduri de productie proprietare, cu numele autorilor reali in antet. Combinat cu
  utilizatorul implicit `sa`, e harta pentru un atacator din reteaua interna. Nu am gasit parole,
  tokenuri, IP-uri sau chei (cautare pe tipare `ghp_`, `AKIA`, chei private, `password=`); IBAN-urile
  din instantaneu sunt sintetice.
- Reproducere: `git ls-files referinta/instantanee rust/core/tests/date`; `git grep -l <instanta>`
  -> 9 fisiere; continutul nu e copiat aici.
- Ce ar trebui: decizie explicita a lui Mihai (JURNAL) daca acestea pot fi publice; altfel
  anonimizare (instanta, baze, autori) si, pentru codul proprietar, inlocuire cu echivalente
  sintetice; istoricul git le pastreaza oricum (ar cere rescriere de istoric).

### K-LIVRARE-14: etapa6.ps1 scrie „local" intr-un fisier urmarit si poate lasa parola in mediul sesiunii
- Gravitate: MIC
- Stare: SUSPECTAT (nu am PowerShell/Windows)
- Unde: unelte/etapa6.ps1:31, 47-49, 88-90, 112
- Ce se intampla: pasul 6 spune „(ramane local)", dar `$fixture` =
  `referinta\instantanee\testsimilitudine.json`, fisier urmarit: rularea il suprascrie cu date
  extrase acum din baza reala, gata de `git commit -a`. Separat: `$env:GMOTION_PAROLA` se sterge
  doar la ultima linie; o eroare care opreste scriptul sau Ctrl-C o lasa in mediul sesiunii
  PowerShell (variabilele `$env:` ale unui script rulat cu `-File` mor cu procesul, dar rulat
  din sesiune cu `.\unelte\etapa6.ps1` raman), si urmatorul `cargo build` din aceeasi sesiune o
  da tuturor `build.rs` - exact ce comentariul de la linia 42 vrea sa evite.
- Reproducere: n/a.
- Ce ar trebui: iesire in `rust\target\...` sau alt loc ignorat; `try { } finally { Remove-Item
  Env:GMOTION_PAROLA }`.
- Reparat: 2dd338a (fixture-ul in rust\target\etapa6, parola scoasa intr-un `finally`)

### K-LIVRARE-15: canale de publicare vechi inca vii (main-la-zi pe main-ul din GMotion-Agents, release-ul din GMotion-rust)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: `agents/main:.github/workflows/main-la-zi.yml`; QvBnM/GMotion-rust: `.github/workflows/`
- Ce se intampla: PR #1 (care scoate `main-la-zi.yml`) nu e unit, deci orice branch nou pornit
  din `main`-ul GMotion-Agents contine inca `main-la-zi.yml`, care la fiecare push incearca
  `git push --force` pe `main`. Acum il opreste ruleset-ul (run rosu, zgomot); daca ruleset-ul e
  relaxat, `main` e mutat cu forta pe langa PR-uri. In GMotion-rust (public, fara protectie pe
  main) `ultima-versiune.yml` si `main-la-zi.yml` sunt inca active si release-ul `ultima` de
  acolo e citit de aplicatiile inca neactualizate: orice push pe `claude/**` in repo-ul vechi
  (inclusiv un branch vechi cu `URL_IMPLICIT` spre GMotion-rust si data noua) le publica ceva.
- Reproducere: `git ls-tree -r --name-only agents/main .github` -> main-la-zi.yml prezent;
  `gh api repos/QvBnM/GMotion-rust/contents/.github/workflows --jq '.[].name'` -> ambele;
  `gh api repos/QvBnM/GMotion-rust/branches/main/protection` -> 404.
- Ce ar trebui: unirea PR #1; in GMotion-rust, workflow-urile dezactivate (sau repo arhivat)
  dupa ce aplicatiile vechi au trecut pe URL-ul nou.
- Reparat: deja reparat in acest repo de 76dda01 (main-la-zi.yml scos, PR #1 unit); raman workflow-urile si release-ul `ultima` din QvBnM/GMotion-rust, in afara acestui repo

### K-LIVRARE-16: paritatea ruleaza un binar la cale fixa, care poate fi vechi
- Gravitate: MIC
- Stare: SUSPECTAT (n-am setat CARGO_TARGET_DIR, interzis de brief)
- Unde: unelte/verifica.sh:560-573
- Ce se intampla: `cargo build -p gmotion-cli` respecta `CARGO_TARGET_DIR` / `build.target-dir`,
  dar paritatea foloseste `rust/target/debug/gmotion`. Cu target-dir mutat, ruleaza un binar
  ramas de la o compilare veche (paritate verde pe cod vechi) sau cade cu „nu exista".
- Reproducere: n/a.
- Ce ar trebui: calea luata din `cargo build --message-format=json` (campul `executable`) sau
  din `cargo metadata` (`target_directory`).
- Reparat: 0d647c0 (calea binarului din `cargo build --message-format=json`)

### K-LIVRARE-17: `stare.sh` raporteaza „0 teste" cand compilarea cade
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: unelte/stare.sh:24-27
- Ce se intampla: `awk '{s+=$1} END {print s+0}'` tipareste mereu un numar, deci `[ -z "$teste" ]`
  nu e niciodata adevarat; o compilare cazuta (stderr aruncat) da „0 teste" in antetul de copiat
  in STARE.md, in loc de „?".
- Reproducere: `printf '' | awk '{s+=$1} END {print s+0}'` -> `0`.
- Ce ar trebui: verificat codul de iesire al lui `cargo test`; la esec, „?".
- Reparat: 98998d5 (codul de iesire al lui `cargo test` decide: la esec, `?`)

### K-LIVRARE-18: descarcarea accepta redirect spre http si URL-uri http/file din mediu
- Gravitate: MIC
- Stare: SUSPECTAT
- Unde: rust/platforma/src/actualizare.rs:212-223, 267-273
- Ce se intampla: `curl --location` fara `--proto =https --proto-redir =https`: un redirect spre
  `http://` e urmat. `GMOTION_ACTUALIZARE_URL` e citit si in binarul de release si accepta
  `http://` sau `file://`; cine poate pune o variabila de mediu utilizatorului redirectioneaza
  actualizarile (fara semnatura, K-LIVRARE-4, nimic nu le opreste).
- Reproducere: n/a.
- Ce ar trebui: `--proto =https --proto-redir =https`; variabila de mediu doar in build-uri de
  proba (sau doar `file://` explicit cerut din linia de comanda).
- Reparat: deja reparat de 5c35bfc (`--proto =https,file --proto-redir =https`) si f281137 (K-PLATFORMA-3: variabila de mediu doar https, `file://` doar in depanare)

### K-LIVRARE-19: nicio verificare de vulnerabilitati in dependinte; cateva crate-uri vechi sau nementinute
- Gravitate: MIC
- Stare: SUSPECTAT (fara cargo-audit si fara retea spre baza RustSec)
- Unde: rust/Cargo.lock; rust/db/Cargo.toml (feature `winauth` / `rustls` ale lui tiberius)
- Ce se intampla: nici poarta, nici CI nu ruleaza `cargo audit` / `cargo deny`. In arbore:
  `rand 0.7.3` + `getrandom 0.1.16` prin `winauth 0.0.4` (NTLM, nementinut) din tiberius;
  `rustls 0.21.12` / `rustls-webpki 0.101.7` (linie EOL; doar pe Linux, prin tiberius); 44 de
  crate-uri in versiuni duble (windows-sys x3, syn 2 si 3, thiserror 1 si 2). Nu afirm un
  avertisment RustSec anume: nu l-am putut verifica. Nicio dependinta declarata nefolosita
  (verificat fiecare `use` per crate).
- Reproducere: `cargo tree --offline -i getrandom@0.1.16 --target all` -> rand 0.7.3 <- winauth
  0.0.4 <- tiberius 0.12.3; `cargo tree -i rustls` -> 0.21.12 <- tokio-rustls 0.24.1 <- tiberius.
- Ce ar trebui: `cargo deny check advisories` in poarta (sare explicit daca lipseste unealta) si
  in jobul de CI.
- Reparat: 74f35e1 (`cargo deny check advisories` in poarta, rust/deny.toml; sare explicit fara unealta; CI si actualizarea dependintelor raman decizia lui Mihai)

### K-LIVRARE-20: poarta si CI nu verifica acelasi lucru (`--locked`, profilul release)
- Gravitate: MIC
- Stare: SUSPECTAT
- Unde: unelte/verifica.sh:39-95; ultima-versiune.yml:71
- Ce se intampla: CI construieste cu `--locked --release` si `crt-static` (lto, panic=abort),
  poarta nu foloseste niciodata `--locked` si nu construieste profilul release. Un Cargo.toml
  modificat fara Cargo.lock actualizat trece poarta (cargo rescrie lock-ul local) si cade abia in
  CI; o problema care apare doar in release (lto, panic=abort) nu e vazuta de nimeni inainte de
  livrare - iar CI nu ruleaza teste deloc (K-LIVRARE-1).
- Reproducere: n/a.
- Ce ar trebui: `--locked` in toate comenzile cargo din poarta; testele rulate o data si in
  profilul release, in CI.
- Reparat: 78a329f (`--locked` in poarta sh si bat; CI ruleaza testele si in profilul release, cu RUSTFLAGS de livrare)

### K-LIVRARE-21: fereastra de cateva secunde in care aplicatiile vad exe nou cu manifest vechi sau 404
- Gravitate: MIC
- Stare: SUSPECTAT
- Unde: ultima-versiune.yml:123-124, 134-140
- Ce se intampla: `upload --clobber` sterge asset-ul si apoi il urca; intre exe-uri si manifest,
  si apoi in secunda de ciorna, un client care actualizeaza ia 404 sau „amprenta SHA-256 nu se
  potriveste" (eroare cu aspect de atac, fara motiv real). Nimic nu se strica (verificarea
  opreste), dar mesajul sperie.
- Reproducere: n/a.
- Ce ar trebui: fisiere cu nume versionat (`gmotion-ui-<commit>.exe`) urcate intai, manifestul
  care le numeste la urma; atunci un manifest arata mereu spre asset-uri existente.
- Reparat: 2dd03ff, 2a40f49 (manifestul numeste asset-uri `gmotion-ui-<numar>.exe`, urcate primele; aplicatia le descarca pe acelea)

### K-LIVRARE-22: `regenereaza-fixture-plasare.sh` pune o cale in codul Python intre apostroafe
- Gravitate: COSMETIC
- Stare: SUSPECTAT
- Unde: unelte/regenereaza-fixture-plasare.sh:30-34
- Ce se intampla: `open('$tmp/v34.html', ...)` - `$tmp` vine din `mktemp -d`, deci din `TMPDIR`;
  un `TMPDIR` cu apostrof rupe scriptul (eroare de sintaxa Python, nu injectie practica).
- Reproducere: n/a.
- Ce ar trebui: calea data ca argument (`python3 -I -c '...' "$tmp/v34.html"`, citita din `sys.argv`).
- Reparat: 954ed56 (calea data ca argument, citita din sys.argv)
