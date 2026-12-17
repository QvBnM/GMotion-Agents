# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-17 · etapa 52 ACTIVA (`etape/52-viteza-fara-placa-video.md`); etapele 54 (design) si 53 NEPORNITE; etapa 51 AMANATA; etapa 50 AMANATA (echipa merge; ramane proba cu PR cazut); etapele 49 si 48 AMANATE (asteapta proba lui Mihai); etapa 47 INCHEIATA; etapa 46 AMANATA (asteapta proba lui Mihai); etapele 45, 44 si 41 AMANATE; etapele 42 si 43 INCHEIATE · ultima versiune: `main` (etapa 40 AMANATA, asteapta raspunsurile lui Mihai)
**Poarta:** verde, 1150 teste (pe `main`, dupa #20), wasm32 si windows-msvc incluse (tintele se instaleaza cu `rustup target add`; altfel poarta le sare si o spune).

> **Se lucreaza in `QvBnM/GMotion-Agents`** (de pe 2026-12-14; `GMotion-rust`
> ramane cum e). Acolo `main` e protejat: intra pe el doar un PR, unit cu
> merge commit. Lucrul porneste de pe `main`, intr-un branch `claude/<nume>`.
---

## Unde suntem

Etapele 0-7 incheiate. **Exista o aplicatie completa si utilizabila**, fara
interfata grafica: binarul `gmotion`.

| Crate | Stare |
|---|---|
| `rust/core` | gata, 166 teste, fuzz pe invariante, harness de calitate (mutatii pe obiecte reale), lexer T-SQL |
| `rust/db` | gata, verificat pe SQL Server real (auth SQL si Windows), citire paralela, 57 teste |
| `rust/platforma` | gata, DPAPI verificat pe Windows, 55 teste |
| `rust/module/diff-obiecte` | gata, 147 teste; planul de deploy cu garda si revenirea (etapa 12) |
| `rust/cli` | gata, 65 teste, din care 42 pe binarul adevarat; `plan`, `deploy --plan` |
| `rust/fereastra` | aspectul nou (etapa 13): conectarea, lista cu harta, editorul cu doua panouri, planul de deploy; doua moduri (intunecat / luminos) cu butonul de tema. Lista are acum coloanele Similar si Deploy, filtre pe stare si pe scor, sortare pe fiecare coloana, Export CSV, Ctrl+F |
| `rust/app` | `gmotion-ui`: conectare → lista ↔ editor → deploy (garda, revenirea, scrierea); **la paritate cu v3.4**, in afara randurilor ramase in `cercetare/lipsuri-portare.md` |

```
cd rust && cargo build --release -p gmotion-cli
./rust/target/release/gmotion --help
```

## Urmatorul pas concret

**2026-12-16/17 — etapa 52 (viteza pe masini fara placa video), ACTIVA.**
Sacadarea se vede si cu exe-ul 471 (randare software), deci nu e OpenGL-ul de
dinainte (etapa 49). Audit ostil numai pe viteza, 51 de gasiri, sumarul si
ordinea costului in `cercetare/audit-viteza-2026-12-16/README.md`.
**Toate cele 6 CRITIC sunt reparate si unite** (#24 auditul, #25
reparatiile; publicate, numarul 473): intro de 3 s (`intro::DURATA`),
sortarea si filtrul listei fara alocari, bazele in `Arc`, indexuri in locul
cautarilor liniare per pas de deploy, tranzitia dintre ecrane 0, marca
oprita cand fereastra e in spate (alegerile lui Mihai sunt in `JURNAL.md`).
**Gata pe branch-ul curent, neunit (PR #26):** UI-6, -7, -8 (editorul:
amprenta ieftina in locul SHA-256, `are_cursor` si problemele textului tinute
minte), UI-9 (filtrul fara alocari), UI-10 (indexul listei construit o data,
nu la fiecare lot de detalii), MOTOR-2 (`Segmentare::normalizate`: formele
normalizate vin de la segmentare, o normalizare pe bloc in loc de doua-trei)
MOTOR-3 (variantele de majuscule printr-un index lenes, nu prin toata baza)
si MOTOR-1 (scorul perechii dus din imperechere pana in masura, tokenii
tinuti in profil: 0,624 -> 0,472 ms pe obiect diferit, masurat in release pe
corpusul real). DATE-1: starile se citesc fara copia in adanc (26,8 -> 8,5 ms
la 16,7 MB) si bara laterala porneste goala, umpluta dupa primul cadru (ales
de Mihai). DATE-2: bazele se citesc in paralel, cu `paralelism_citire` in
configurare. **Urmatorul pas: DATE-3** — interogarea cere coloane care nu se
folosesc. **Sesiune noua pentru el** (Mihai, 2026-12-17: un task = o sesiune,
ca sa nu se umfle contextul); **PR #27 se uneste intai** (#26 s-a unit cand
avea doar primul commit, restul au ramas pe branch). Ramane si K-VIT-UI-5: memorarea ecranului de deploy intre
redesenari, care cere un contor de versiune pe editari. **Capcana:** `Obiect` din `model_lista` are
campuri publice si se construieste in multe locuri — un camp nou (`id`
precalculat) sparge toate constructiile; de aia filtrul foloseste tampoane
reutilizate, nu un camp.

**Etapele 53 (un singur exe la release) si 54 (design de fereastra, in trei
pasi: kamikaze, cine repara, cine verifica dupa) sunt NEPORNITE.** Ce trebuie
hotarat inainte e in fisierele lor din `etape/`.

**Echipa de PR-uri merge** (etapa 50, din 2026-12-16): secretul
`CLAUDE_CODE_OAUTH_TOKEN` e pus; pe #22 testerul a dat 11/11 pe 2017 si 2022,
managerul a unit PR-ul, a deschis #23 si a pornit publicarea cu
`workflow_dispatch` (un push de bot nu porneste workflow-uri). **Ramas de
probat:** un PR cu proba cazuta sau verdict „asteapta" **nu** se uneste.

**Istoric, pe scurt:** auditul Kamikaze (115 gasiri) e reparat, in afara de
K-LIVRARE-13 (decizia lui Mihai): `cercetare/audit-kamikaze-2026-12-14/`.
Etapa 51 (SQL 2008, Windows 7) e unita si publicata, amanata pana la probele
lui Mihai.

---

## Ce astept de la Mihai

**Doua probe ramase din etapa 33** (etapa s-a inchis fara ele, vezi
`JURNAL.md` 2026-11-28; se pot face oricand, nu blocheaza etapa 34).
`unelte\porneste.bat --fps`, pe baza reala de ~12.000:

1. Lasa aplicatia 30 s fara s-o atingi: in jurnal nu trebuie sa apara nicio
   linie `gmotion::cadre`.
2. Clic in Object Explorer, schimbat de taburi, Ctrl+W: cifra `peste_16_7`
   din jurnal. Ea decide daca mai e nevoie de lucru pe desenarea editorului.

**Etapele amanate**, fiecare cu ce asteapta in capul ei si in jurnalul ei:

- 49 (resize fluid): in jurnal `randare="software"`; resize de margini si
  colt, mutare din bara de titlu (si marita), dublu-clic pe bara, pe
  Conectare si Lista, cu YouTube alaturi.
- ecranul Deploy cu o baza cu nume lung, la 1366x768: „Alege..." se vede.
- in editor: Aplica pe un `END` mutat nu-l dubleaza; un bloc tras peste o
  linie identica in ambele texte se insereaza inaintea ei (chenar verde), iar
  peste o diferenta o inlocuieste.
- deciziile din PR-urile auditului si K-LIVRARE-13 (date ale clientului in
  repo-ul public), la revizuirea finala.
- 48 (bara si explorer): proba in aplicatie si „da"; in editor, dublu clic
  pe un obiect din arbore deschide tab nou (`DubluClic`).
- 46 (offline in editor): doua perechi, un bloc adus, repornire, tabul
  redeschis din bara cu blocul inca acolo.
- 45 (offline alaturat): „da"-ul pe logo.
- 44 (orice marime): „da" pe foaia de marimi si proba pe Windows.
- 41 (review): prima apasare pe Compara, bara de titlu, cadrele pe baza reala.
- 40 (upgrade ecran): doua raspunsuri.
- 36, incheiata fara proba: `analizeaza-script` pe un server real, cu
  scriptul tau.

**Decizii inca deschise** (nu blocheaza nimic): dialogul nativ de fisiere
(`rfd`); textul ecranului „Despre" (cerut de licenta Slint); implicitul pentru
`--certificat`; specificatia modulului `upgrade`; repo-ul public; paritatea
portii pe `cmd` (acum cere Git Bash sau WSL).

Deciziile din audit (F-M3, F-A18, F-B5) si din etapa 12 (`DROP`, „Ruleaza")
au primit raspuns pe 2026-11-19: vezi `JURNAL.md`.

## Capcane active

Lucruri care te-ar face sa gresesti chiar acum, daca nu le stii:

- **CI si poarta:** testele ruleaza si in release, deci ce cere `file://` sau
  cheia de proba merge doar sub `#[cfg(debug_assertions)]`; local,
  `cargo test --release -j 2` (altfel SIGKILL, memorie). SHA-ul lui
  `actions/download-artifact` (doar in jobul de publicare) nu se verifica pe
  PR: daca publicarea cade la „Unable to resolve action", SHA-ul e gresit.
  `workflow_run` ruleaza `echipa.yml` doar de pe `main`: o schimbare in el se
  vede abia dupa unire.
- **`unelte/api-hash.sh`** sterge tot ce e intre un `/*` si urmatorul `*/`,
  si cand `/*` e intr-un sir sau intr-un comentariu `///`: API-ul de dupa nu
  intra in hash (nereparat; nu scrie `/*` in documentatia unui element
  public). Scoate doar elementele marcate `#[cfg(test)]`, deci un `pub` din
  `mod teste` nu cere hash nou.
- **Fisierele GMotion se scriu doar cu `platforma::cai::scrie_atomic`.**
  `core::aplica_blocuri_la` intoarce `Option` (`None` = nimic aplicat, nu se
  pune text final); locul unui bloc lasat se ia doar din
  `core::loc_al_randului`.

- **Un PR doar de documentatie nu compileaza si nu publica (2026-12-16).**
  Jobul `schimbari` sare compilarile cand s-au schimbat numai `*.md`,
  `docs/`, `etape/` sau `cercetare/`; atunci si `publica` e sarit, deci dupa
  un merge de felul asta release-ul ramane cel dinainte, cu numar mai mic
  decat `main`. E voit (JURNAL, 2026-12-16).

- **`cargo deny` instalat = poarta rosie (2026-12-16)** pana se decide ce
  se actualizeaza si ce se accepta (PR #13, K-LIVRARE-19).

- **Doua sesiuni pe aceeasi gasire (2026-12-15).** api-hash si K-CLI-02 au
  fost reparate de doua ori in paralel (PR #5 unit, PR #6 inchis). Inainte
  de o gasire din audit: `unelte/ultima-versiune.sh` si PR-urile deschise
  (`gh api repos/QvBnM/GMotion-Agents/pulls`), si intreaba daca alta
  sesiune o are.

- **Tintele wasm32 / windows-msvc** lipsesc dintr-un container nou:
  `rustup target add wasm32-unknown-unknown x86_64-pc-windows-msvc`, altfel
  poarta le sare (si o spune). Pentru capturi sub Xvfb mai trebuie
  `libxkbcommon-x11-0` si `pip install python-xlib`.
- **Poarta de aici nu e poarta lui Mihai.** Containerul are clippy 1.97,
  masina lui 1.100: doua lint-uri cadeau doar la el, pe cod care trecea aici.
  Cand vrei sa stii ce vede el, `cargo +1.100 clippy --all-targets`, si fara
  `-D warnings` la prima rulare, altfel primul crate cazut ascunde restul.
  Tintele `wasm32` si `windows-msvc` lipsesc si ele aici: poarta le sare si o
  spune in iesire — se citeste, nu se presupune verde.
- **Fixture-urile nu trec prin autocrlf (din 2026-11-25).** `referinta/` si
  `mostenire/` sunt `-text` in `.gitattributes`, fiindca poarta le compara
  octet cu octet. Fara asta, pe Windows poarta e rosie pe veci, iar
  `git diff` nu arata nimic, fiindca normalizeaza terminatoarele. Daca cineva
  pune o regula noua in `.gitattributes`, ultima linie care se potriveste
  castiga: exceptiile stau la sfarsit, nu la inceput. Si un generator de
  fixture scrie LF explicit (`newline=""` in Python, octeti in JS): in modul
  text, pe Windows, Python traduce `\n` in `\r\n` si fixture-ul iese altul
  decat pe Linux.
- **Poarta nu mai regenereaza fixture-urile de referinta, le compara.** Daca
  pasul „harness" cade cu „regenerarea ar schimba ...", intai presupui ca
  portul Rust e gresit (regula 2). Regenerarea intentionata trece prin
  `unelte/regenereaza-fixture.sh`, cu motivul in `JURNAL.md`.
- **Discul containerului se umple din `target/debug/incremental`** (~8 GB
  dupa o zi). Simptomul e „ld terminated with signal 7 [Bus error]", nu
  „no space". Se sterge `target/debug/incremental` si `target/debug/examples`;
  `CARGO_INCREMENTAL=0` il tine mic.
- **Mediul cloud: `~/.cargo/config.toml` fara debuginfo si incremental.**
  Altfel `target` creste la ~30 GB si linkerul cade cu „Bus error" (disc plin).
- **Fara diacritice nicaieri** (poarta cade). Datele de test care verifica
  nume cu diacritice raman, marcate cu `diacritice-permise` pe aceeasi linie;
  `cargo fmt` poate muta comentariul pe randul urmator, si atunci poarta cade.
- **Nu da comenzi cu parola scrisa in ele, nici in PowerShell.**
  `$env:GMOTION_PAROLA = "..."` ajunge in istoricul PSReadLine, pe disc. Parola
  se ia prin `Get-Credential`.
- **Pe Windows ruleaza cu 2 teste mai putin decat pe Linux, si e corect**
  (`auth_integrata_e_refuzata_devreme_pe_linux`, `pe_linux_marcajul_...`). Pe
  Windows in schimb ruleaza `pe_windows_datele_nu_apar_in_clar`.
- **Codul in spatele unui `cfg` pe alta tinta nu e verificat de nimic local.**
  Nici `build`, nici `clippy`, nici testele se uita la el. Poarta ruleaza
  `cargo check` si pe windows-msvc, dar verificarea e **sarita in modul
  `rapid`** — deci inainte de a declara gata cod `cfg(windows)`, rulezi poarta
  completa.
- **CI verde nu probeaza nici SQL Server 2008, nici Windows 7 (2026-12-17).**
  Cea mai veche imagine din `echipa.yml` e 2017 (sub ea Microsoft nu publica
  imagini), iar `exe-win7` ruleaza pe `windows-latest`: verifica static
  antetul PE, nu porneste nimic pe 7. Nu raporta „merge pe 2008/7" pe baza
  unui CI verde; de ce, si cat prinde totusi verificarea statica, in
  `etape/51-compatibilitate-2008.md`.
