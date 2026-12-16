# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-16 · etapa 51 ACTIVA (`etape/51-compatibilitate-2008.md`); etapa 50 AMANATA (#18 unit; asteapta secretul `CLAUDE_CODE_OAUTH_TOKEN` si prima proba a echipei); etapele 49 si 48 AMANATE (asteapta proba lui Mihai); etapa 47 (jurnalul de diagnostic) INCHEIATA; etapa 46 AMANATA (asteapta proba lui Mihai); etapele 45 si 44 AMANATE (asteapta „da"); etapa 41 AMANATA; etapele 42 si 43 INCHEIATE · ultima versiune: `main` (etapa 40 AMANATA, asteapta raspunsurile lui Mihai)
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

**2026-12-14 — etapa 49 (resize fluid).** Cauza sacadarii: aplicatia
desena pe **OpenGL (femtovg) fara `--gpu`** — cu ambele randari compilate,
Slint il ia implicit, iar codul alegea doar la `--gpu`. Pe iGPU-ul lui Mihai
(3 monitoare) fiecare pas de resize tinea ~500 ms si sacada si YouTube-ul.
Acum randarea se alege mereu explicit (`cadre::randarea`): software, femtovg
doar la `--gpu`; jurnalul scrie `randarea ferestrei randare=...` la pornire.
Masurat pe fereastra reala sub Xvfb (`examples/masura_resize_winit.rs`):
3,5 ms pe cadru software, 31 ms femtovg. Tot in etapa: redimensionarea si
mutarea le face sistemul (`resize-border-width`, `drag_window` din filtrul
winit); histerezis de 24 px la pragul barii; lista ascunsa nu mai cere
redesenari la fiecare pixel. **Astept de la Mihai:** in jurnal
`randare="software"`; resize de margini si colt, mutare din bara de titlu
(si marita), dublu-clic pe bara, pe Conectare si Lista, cu YouTube alaturi.
**Urmatorul pas:** dupa raspuns, etapa se inchide. **Capcane:** orice
masuratoare de pe Windows dintre etapa 33 si 2026-12-14 a fost pe OpenGL;
un banc fara ecran (`MinimalSoftwareWindow`) nu vede randarea aleasa de
binar. Cat sistemul trage fereastra, bucla noastra sta: diagnosticul o scrie
`Tragere`, nu sughit. `ingusta` din shell are memorie (`ingusta-inainte`).
Un buton nou in bara de titlu mareste `titlu-butoane`.

**De probat
pe Windows:** dublu clic pe un obiect din arborele editorului deschide tab
nou (`DubluClic`).
Repo-ul `QvBnM/GMotion-Agents` e cel de lucru (public, ruleset pe `main`);
actualizarile vin de aici.
Audit Kamikaze (2026-12-14): 115 gasiri, in
`cercetare/audit-kamikaze-2026-12-14/` (README = sumar si ce s-a reparat).
Actualizarea e reparata si publicata semnat (PR #2, numar 452; JURNAL,
2026-12-14).
K-CLI-01 si K-CLI-02 reparate (2026-12-15, README-ul auditului).
**2026-12-15 — toate gasirile MARE reparate** (README-ul auditului).
Coduri noi:
`GM-MOD-019` (comentariu bloc neinchis), `GM-MOD-020` (comanda / `$(`
sqlcmd), `GM-CLI-010` (`-o` = intrarea). **Astept de la Mihai:** ecranul Deploy cu o baza cu nume lung, la
1366x768: „Alege..." se vede. **2026-12-15 — MEDIU din deploy, core, platforma reparate** (README-ul
auditului). `deploy --plan` cere `--amprenta` (`GM-MOD-021`). **Astept:** in editor, Aplica pe un `END` mutat nu-l
dubleaza (tragerea la un loc ales ramane cum era).
**2026-12-16 — tot restul auditului, in PR #13-#17** (README-ul auditului;
fiecare PR are deciziile de confirmat si probele pe Windows / SQL Server).
Se unesc **in ordine, #13 -> #17**: fiecare branch il contine pe cel
dinainte; unite si publicate pe 2026-12-16. **Astept de la Mihai:**
deciziile din PR-uri, la final.
**2026-12-16 — etapa 50, echipa de PR-uri** (`echipa.yml`, PR #18): tester
pe SQL Server 2017 si 2022 (`unelte/proba-sql.sh`) + manager; un PR verde se
uneste si se publica singur. Deciziile: issue-ul „Decizii pentru revizuirea
finala". `sqlcmd` nu taie la un `GO` din comentariu bloc (K-CORE-19).
**Etapa 51:** deploy pe forma de 2008 si exe pentru Windows 7 — unite pe
`main` (#19, #20) si publicate: numarul **469** are exe-uri
`x86_64-win7-windows-msvc`, cu `importuri-win7.py --toate` verde in CI
(deci `__pfnDliFailureHook2` si `combase.dll` intarziat tin la legare). **Astept de la Mihai:** `proba-sql.sh` pe un 2008 / 2008 R2 real.
**2026-12-16 — prima proba reala a echipei, pe #19 si #20: testerul merge,
managerul nu.** Pe toate rularile `echipa` (workflow_run pe #19 si #20)
jobul `pr` si ambii testeri (2017 si 2022) sunt verzi, iar `manager` cade la
pasul „Managerul (Claude)" cu *„Either ANTHROPIC_API_KEY,
CLAUDE_CODE_OAUTH_TOKEN ... is required"*: **lipseste secretul
`CLAUDE_CODE_OAUTH_TOKEN` din repo** (Settings -> Secrets and variables ->
Actions). Pana nu e pus, nu exista verdict, nu se face comentariul pe PR, nu
se creeaza issue-ul „Decizii pentru revizuirea finala" (nu exista inca) si
nu se uneste nimic automat: #18, #19 si #20 le-a unit Mihai manual.
**Urmatorul pas:** secretul, apoi primul PR e proba echipei; apoi un
PR cu o proba cazuta, care trebuie sa ramana neunit. **Capcane:**
`workflow_run` ruleaza doar `echipa.yml` de pe `main`: o schimbare in el se
vede abia dupa unire.
CI-ul ruleaza testele si in release: ce cere `file://` sau cheia de proba
merge doar sub `#[cfg(debug_assertions)]`. `cargo test --release` local:
`-j 2` (altfel SIGKILL, memorie). **Alte capcane:** SHA-ul lui
`actions/download-artifact` (doar in jobul de publicare, pe `main`) nu se
verifica pe PR: daca publicarea cade la „Unable to resolve action", SHA-ul e
gresit. `unelte/api-hash.sh` sterge tot ce e intre un `/*` si urmatorul `*/`
din fisier, si cand `/*` e intr-un sir sau intr-un comentariu `///`: API-ul de
dupa nu intra in hash (nereparat; nu scrie `/*` in documentatia unui element
public). Fisierele GMotion se scriu doar cu `platforma::cai::scrie_atomic`.
**Astept de la Mihai:** in editor, un bloc tras peste o linie identica in
ambele texte (antetul, o instructiune neschimbata) se insereaza inaintea ei
(chenar verde), nu o mai inlocuieste; peste o diferenta, o inlocuieste.
**Urmatorul pas:** pasul 5 din plan (corpusul de caracterizare), cand il da
Mihai. **Capcane:** `core::aplica_blocuri_la`
intoarce `Option` (`None` = nimic aplicat, nu se pune text final); locul unui
bloc lasat se ia doar din `core::loc_al_randului`. `unelte/api-hash.sh` scoate
acum doar elementele marcate `#[cfg(test)]` (inainte taia fisierul la primul),
deci un `pub` din `mod teste` nu mai cere hash nou, dar API-ul din
`core/aliniere.rs`, `core/segmentare.rs`, `fereastra/lib.rs` si
`app/monitor.rs` cere. **Decizie la Mihai:** K-LIVRARE-13, date
ale clientului in repo-ul public.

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

- 48 (bara si explorer): proba in aplicatie si „da".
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
