# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-18 · activa: etapa 52 (`etape/52-viteza-fara-placa-video.md`); 53 si 54 NEPORNITE. Starea si „ce o reporneste" pentru fiecare etapa stau in fisierul ei din `etape/` (poarta le verifica), nu aici.
**Poarta:** verde, 1170 teste (pe `claude/jurnal-tamponat-date-4`, pornit de pe `main`). In modul `rapid`, intr-un container nou, 7 verificari sunt sarite din lipsa de tinte si unelte — vezi capcanele.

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

**Etapa 52 (viteza pe masini fara placa video), ACTIVA.** Sacadarea se vede si
cu randarea software, deci nu e OpenGL-ul din etapa 49. Audit ostil numai pe
viteza, 51 de gasiri: `cercetare/audit-viteza-2026-12-16/README.md`. Cele 6
CRITIC, plus UI-6..10, MOTOR-1..3, DATE-1 si DATE-2, sunt unite (#24, #25,
#27); cifrele si alegerile lui Mihai, in jurnalul etapei si in `JURNAL.md`.

**DATE-3 partea Rust e unita (#29)**; cifrele, in jurnalul etapei 52.
**Partea de SQL nu se mai face** (M-CLIENT-1, masurat pe server de client):
coloanele sunt 6% din citire, nu gatuirea. Costul adevarat e `m.definition`,
~66%, si auditul n-are nicio gasire pe el — atentia s-a dus spre numarul de
randuri, nu spre cat cantareste un rand. Nereparat, cere trei masuratori in
SSMS: `cercetare/audit-viteza-2026-12-16/masuratori-client-2026-12-17.md`.

**Publicat: `GMotion 4.80`**, din `main` la zi. `workflow_dispatch` forteaza
compilarea cand o unire doar de documentatie ar sari publicarea.

**Release-urile s-au schimbat, si schema e probata (2026-12-18, pe
publicarea reala 4.80).** Un release pe versiune, tag `v4.80`, patru asset-uri
cu nume fixe; `ultima` ramane doar punte pentru aplicatiile de pana la 4.78;
`URL_IMPLICIT` = `releases/latest/download`. Regula: `docs/agenti/git.md` 8b;
motivele: `JURNAL.md` 2026-12-17. Numarul cu punct se vede si in
fereastra: ecranul „Despre" scrie „GMotion 4.80", iar starea actualizarii
spune versiunea publicata in loc de commit (commit-ul ramane in jurnal si in
`gmotion actualizare`); un binar compilat local n-are numar si arata mai
departe `0.1.0`. **Ce s-a verificat pe release-ul publicat:**
„Latest" e `v4.80`, nu puntea; ambele cai de actualizare
(`releases/latest/download` si `releases/download/ultima`) dau acelasi
`versiune.json`, octet cu octet; ambele release-uri au exact cele patru
fisiere, iar din punte au disparut numele cu numar; exe-urile se descarca de
pe amandoua si incep cu `MZ`. **Capcana:** la acea publicare, o aplicatie
476-478 care tocmai descarca `gmotion-ui-478.exe` ia o eroare si reincearca —
e asteptat, nu e regresie.

**DATE-4 e gata** (jurnalul tamponat, a doua formatare ieftinita, un `warn!` pe
baza in loc de unul pe obiect criptat); cifre in
`cercetare/audit-viteza-2026-12-16/masuratori-jurnal-2026-12-18.md`. Jurnalul
in fisier are de acum tampon: cine porneste `porneste_cu_fisier` raspunde de
`jurnal::goleste_fisierul()` — fereastra il cheama la bataia de 120 ms, in
carligul de panica si la iesire; un drum nou de iesire fara el **pierde
ultimele linii cand cade ceva**.

**Urmatorul pas: DATE-5** (doua conexiuni TLS
pornite inaintea primului cadru). Ramane si K-VIT-UI-5:
memorarea ecranului de deploy intre redesenari, care cere un contor de
versiune pe editari. **Capcana:** `Obiect` din `model_lista` are campuri
publice si se construieste in multe locuri — un camp nou (`id` precalculat)
sparge toate constructiile; de aia filtrul foloseste tampoane reutilizate, nu
un camp.

**Etapele 53 (un singur exe la release) si 54 (design de fereastra, in trei
pasi: kamikaze, cine repara, cine verifica dupa) sunt NEPORNITE.** Ce trebuie
hotarat inainte e in fisierele lor din `etape/`.

**Echipa de PR-uri merge** (etapa 50): secretul `CLAUDE_CODE_OAUTH_TOKEN` e
pus; un push de bot nu porneste workflow-uri. **Ramas de probat:** un PR cu
proba cazuta sau verdict „asteapta" **nu** se uneste.

---

## Ce astept de la Mihai

**Doua probe ramase din etapa 33** (etapa s-a inchis fara ele, vezi
`JURNAL.md` 2026-11-28; se pot face oricand, nu blocheaza etapa 34).
`unelte\porneste.bat --fps`, pe baza reala de ~12.000:

1. Lasa aplicatia 30 s fara s-o atingi: in jurnal nu trebuie sa apara nicio
   linie `gmotion::cadre`.
2. Clic in Object Explorer, schimbat de taburi, Ctrl+W: cifra `peste_16_7`
   din jurnal. Ea decide daca mai e nevoie de lucru pe desenarea editorului.

**Etapele amanate** (40, 41, 44, 45, 46, 48, 49, 50, 51) asteapta fiecare o
proba sau un raspuns al tau, scris in linia `**Amanata:**` si in criteriile
din fisierul ei. Etapa 36 e incheiata fara proba: `analizeaza-script` pe un
server real, cu scriptul tau. Nelegate de o etapa anume:

- ecranul Deploy cu o baza cu nume lung, la 1366x768: „Alege..." se vede.
- in editor: Aplica pe un `END` mutat nu-l dubleaza; un bloc tras peste o
  linie identica in ambele texte se insereaza inaintea ei (chenar verde), iar
  peste o diferenta o inlocuieste.
- deciziile din PR-urile auditului si K-LIVRARE-13 (date ale clientului in
  repo-ul public), la revizuirea finala.
- **panoul de jurnal pornit lenes?** (din DATE-4) `StratTampon` ar porni abia
  dupa prima deschidere a panoului: a doua formatare ar disparea de tot, dar
  panoul n-ar avea istoricul de dinainte — fix contra a ce ai cerut pe
  2026-12-07. Nefacut (`JURNAL.md` 2026-12-18).

**Decizii inca deschise** (nu blocheaza nimic): dialogul nativ de fisiere
(`rfd`); textul ecranului „Despre" (cerut de licenta Slint); implicitul pentru
`--certificat`; specificatia modulului `upgrade`; repo-ul public; paritatea
portii pe `cmd` (acum cere Git Bash sau WSL).

Deciziile din audit (F-M3, F-A18, F-B5) si din etapa 12 (`DROP`, „Ruleaza")
au primit raspuns pe 2026-11-19: vezi `JURNAL.md`.

## Capcane active

Lucruri care te-ar face sa gresesti chiar acum, daca nu le stii:

- **`etape/52` si `rust/platforma/CRATE.md` sunt la cativa octeti sub pragul
  lor (2026-12-18).** Urmatoarea intrare nu mai incape: intai se muta
  ce e vechi (cifre in `cercetare/`, decizii in `JURNAL.md`), apoi se scrie.

- **Carligele din `.claude/settings.json` (2026-12-17).** `Read` pe un fisier
  intreg peste 600 de linii e blocat: cauti in `HARTA-COD.md`, apoi citesti
  intervalul. Pornirea ruleaza singura pasii 0 si 4. Vezi
  `docs/agenti/verificare.md`.

- **CI si poarta:** testele ruleaza si in release, deci ce cere `file://` sau
  cheia de proba merge doar sub `#[cfg(debug_assertions)]`; local,
  `cargo test --release -j 2` (altfel SIGKILL, memorie). SHA-ul lui
  `actions/download-artifact` (doar in jobul de publicare) nu se verifica pe
  PR: daca publicarea cade la „Unable to resolve action", SHA-ul e gresit.
  `workflow_run` ruleaza `echipa.yml` doar de pe `main`: o schimbare in el se
  vede abia dupa unire.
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

- **Poarta de aici nu e poarta lui Mihai.** Containerul are clippy 1.97,
  masina lui 1.100: doua lint-uri cadeau doar la el, pe cod care trecea aici
  (`cargo +1.100 clippy --all-targets`, fara `-D warnings` la prima rulare,
  altfel primul crate cazut ascunde restul). Tintele `wasm32` si
  `windows-msvc` lipsesc dintr-un container nou — `rustup target add
  wasm32-unknown-unknown x86_64-pc-windows-msvc`, altfel poarta le sare si o
  spune in iesire: se citeste, nu se presupune verde. Pentru capturi sub Xvfb
  mai trebuie `libxkbcommon-x11-0` si `pip install python-xlib`.
- **Fixture-urile nu trec prin autocrlf (din 2026-11-25).** `referinta/` si
  `mostenire/` sunt `-text` in `.gitattributes`, fiindca poarta le compara
  octet cu octet. Fara asta, pe Windows poarta e rosie pe veci, iar
  `git diff` nu arata nimic, fiindca normalizeaza terminatoarele. Daca cineva
  pune o regula noua in `.gitattributes`, ultima linie care se potriveste
  castiga: exceptiile stau la sfarsit, nu la inceput. Si un generator de
  fixture scrie LF explicit (`newline=""` in Python, octeti in JS): in modul
  text, pe Windows, Python traduce `\n` in `\r\n` si fixture-ul iese altul
  decat pe Linux.
- **Poarta nu regenereaza fixture-urile de referinta, le compara.** Pasul
  „harness" cazut cu „regenerarea ar schimba ..." inseamna, pana la proba
  contrara, ca portul Rust e gresit (regula 2).
- **Discul containerului se umple din `target`** (8-30 GB). Simptomul e „ld
  terminated with signal 7 [Bus error]", nu „no space". Tine `target` mic cu
  `~/.cargo/config.toml` fara debuginfo si cu `CARGO_INCREMENTAL=0`; daca s-a
  umplut, sterge `target/debug/incremental` si `target/debug/examples`.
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
