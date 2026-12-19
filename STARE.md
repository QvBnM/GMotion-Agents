# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-18 · activa: etapa 54 (`etape/54-design-fereastra.md`); 52 INCHEIATA, 53 NEPORNITA. Starea si „ce o reporneste" pentru fiecare etapa stau in fisierul ei din `etape/` (poarta le verifica), nu aici.
**Poarta:** verde, 1170 teste (pe `claude/audit-design-2026-12-18`, pornit de pe `main`). Intr-un container nou se sar 2 verificari din lipsa de unelte (`nightly-2026-12-01` cu `rust-src`, `cargo-deny`) — se citeste iesirea, nu doar codul de retur.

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

**Etapa 54 (design de fereastra), ACTIVA. Pasul 1 (kamikaze) e gata.**
32 de gasiri, CRITIC 0 / MARE 6 / MEDIU 18 / MIC 8:
`cercetare/audit-design-2026-12-18/README.md`. Nimic din `rust/` n-a fost
atins: auditul scrie, nu repara (Mihai: trei pasi, agenti diferiti).

**Mihai a raspuns la toate cele 12 gasiri care schimba ce se vede
(2026-12-19).** Alegerile, fiecare cu ce inseamna concret, sunt in tabelul din
`cercetare/audit-design-2026-12-18/README.md`; motivul lor comun, in
`JURNAL.md` 2026-12-19.

**Urmatorul pas: pasul 2, reparatiile, intr-o sesiune proprie** (alta decat
cea care a auditat, asa a cerut Mihai), cu `docs/agenti/fereastra.md` citit
inainte. **13 reparatii:** cele 11 alese, plus K-DESIGN-21 (harta
diferentelor aseaza marcajele fata de inaltimea benzii, nu a continutului:
pana la 34 de puncte procentuale pe langa) si K-DESIGN-02 (paleta `SPATIU` nu
e in niciun test de contrast, si are deja o pereche la 4,32:1), care n-au
cerut nicio alegere. Dupa ele, pasul 3: verificarea, cu capturi inainte/dupa
pe aceleasi ecrane.

**Capcana pentru pasul 2:** Mihai a ales de 10 ori din 11 varianta mica, si a
refuzat explicit trei variante ample — bara laterala deschisa in tema
luminoasa, o scara impusa pe raze, si setul complet de pictograme desenate.
**Nu se reiau.** Singura reparatie larga e scara tipografica, luata intreaga.
Doua se intalnesc: jetoanele noi cerute de `SPATIU` la K-DESIGN-01 (contur de
focus, apasat, fundal de sfat) intra direct cu testele de la K-DESIGN-02.
Doua cresc etichete si cer verificate latimile mici: „Doar in After"
(K-DESIGN-09, ~35 px in plus pe randul de filtre) si pastilele pereche de la
K-DESIGN-04 + -11.

**Capturi la scara 2:** exemplele `captura*` nu pot — `SLINT_SCALE_FACTOR`
n-are efect pe `MinimalSoftwareWindow`. Se face doar cu binarul adevarat sub
Xvfb (reteta in `cercetare/audit-design-2026-12-18/README.md`), si atunci mai
trebuie `libxkbcommon-x11-0`, `imagemagick` si `python-xlib`.

**Etapa 52 (viteza) e INCHEIATA pe 2026-12-18**, cu trei lucruri neterminate
scrise in fisierul ei. Singurul care nu poate astepta acolo: **PR #36
(`claude/randare-hasura-umbre`) a ramas deschis** si il uneste Mihai.

**Publicat: `GMotion 4.80`**, din `main` la zi. `workflow_dispatch` forteaza
compilarea cand o unire doar de documentatie ar sari publicarea. **Schema noua
de release-uri e probata pe publicarea reala 4.80** (un release pe versiune,
tag `v4.80`, patru asset-uri cu nume fixe; `ultima` ramane doar punte pentru
aplicatiile de pana la 4.78): regula in `docs/agenti/git.md` 8b, ce anume s-a
verificat si motivele, in `JURNAL.md` 2026-12-17 si 2026-12-18.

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

**Decizii inca deschise** (nu blocheaza nimic): dialogul nativ de fisiere
(`rfd`); textul ecranului „Despre" (cerut de licenta Slint); implicitul pentru
`--certificat`; specificatia modulului `upgrade`; repo-ul public; paritatea
portii pe `cmd` (acum cere Git Bash sau WSL).

Deciziile din audit (F-M3, F-A18, F-B5) si din etapa 12 (`DROP`, „Ruleaza")
au primit raspuns pe 2026-11-19: vezi `JURNAL.md`.

## Capcane active

Lucruri care te-ar face sa gresesti chiar acum, daca nu le stii:

- **Jurnalul in fisier are tampon (2026-12-18, DATE-4).** Cine porneste
  `porneste_cu_fisier` raspunde de `jurnal::goleste_fisierul()` — fereastra il
  cheama la bataia de 120 ms, in carligul de panica si la iesire. **Un drum nou
  de iesire fara el pierde ultimele linii cand cade ceva.**

- **`Obiect` din `model_lista` are campuri publice si se construieste in multe
  locuri** — un camp nou (de pilda un `id` precalculat) sparge toate
  constructiile; de aia filtrul foloseste tampoane reutilizate, nu un camp.

- **`rust/platforma/CRATE.md` e la cativa octeti sub pragul lui
  (2026-12-18).** Urmatoarea intrare nu mai incape: intai se muta ce e vechi
  (cifre in `cercetare/`, decizii in `JURNAL.md`), apoi se scrie. `etape/52` a
  depasit pragul de 8 KB la inchidere, si asta e in regula: pragul
  `etape/<activa>.md` se uita doar la etapa ACTIVA, acum 54.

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
