# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-14 · etapa 49 ACTIVA (`etape/49-resize-fluid.md`), sacadarea la resize; etapa 48 AMANATA (asteapta proba lui Mihai); etapa 47 (jurnalul de diagnostic) INCHEIATA; etapa 46 AMANATA (asteapta proba lui Mihai); etapele 45 si 44 AMANATE (asteapta „da"); etapa 41 AMANATA; etapele 42 si 43 INCHEIATE · branch `claude/gmotion-ultima-2026-12-14`
(acelasi commit ca `claude/friendly-darwin-c20mql`, adus pe varf pe 2026-12-07; etapa 40 AMANATA, asteapta raspunsurile lui Mihai)
**Poarta:** verde, 1020 teste, wasm32 si windows-msvc incluse (tintele se instaleaza cu `rustup target add`; altfel poarta le sare si o spune).

> **`main` e oglinda varfului, nu un branch de lucru.** De pe 2026-12-07,
> `.github/workflows/main-la-zi.yml` il muta pe commit-ul impins la fiecare
> push pe `claude/**`, daca acela e mai nou. Deci cine cloneaza repo-ul ia
> ultima forma. Pe `main` nu se commiteaza si nu se porneste lucrul;
> `unelte/ultima-versiune` il sare cand alege ultima versiune.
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

**2026-12-14 — bugetul de context (`praguri.toml`, `unelte/buget.py`).**
Toate `CRATE.md`-urile sunt sub 12 KB (`fereastra` 47,5 -> 10,6, `app`
33 -> 8, `core` 29,8 -> 10,3, `diff-obiecte` 20,6 -> 8,8); `[avertisment]`
din `praguri.toml` e gol. Regula, aleasa de Mihai: CRATE.md tine doar
contractul; detaliul unui element sta in comentariul lui din cod.
**Urmatorul pas:** rezolvarea contradictiilor de mai jos (cod sau comentariu,
dupa caz), apoi pasul 4 din planul de trecere la agenti, cand il da Mihai.
**Ramase din `fereastra`, nerezolvate:** comentarii care contrazic codul sau
CRATE.md-ul vechi: `cer::sfera_asamblare` (pe cadru sau coapta?), harta pe
`h` sau Ctrl+H, `double-clicked` folosit in arborele din `editor.slint`;
comentarii invechite in `comune.slint` (`ButonFereastra`, `Marca`, eticheta
ratacita deasupra `Cadre`) si in `lista.slint` (antetul care „curge").
**Ramase din `app`:** comentarii invechite in `rutare.rs` (impactul
„lexat la prima cerere", acum calculat la construire), `main.rs` (`arata`
descrie inca ferestrele multiple; `leaga_evenimentele_ferestrei` nu exista;
„sub 1200 px"), `stare.rs` (`SalvareAmanata` trimite la `goleste`, care nu
exista), `meniu.rs` (`ID_DIFF`: „altfel la formularul de conectare").
**Ramase din `core`:** daca un obiect care difera doar intr-un comentariu
intra in lista (vechea invarianta 1d zicea da; `amprenta_comentarii` si
testul `comentariul_singur_ramane_zgomot_filtrat` zic nu); `conformitate.rs`
trimite la `node referinta/genereaza.mjs`, nu la
`unelte/regenereaza-fixture.sh`; `linii_start_blocuri` inca pomenit in
`cli/src/comenzi.rs` si `core/examples/bench.rs`, `bloc_este_continuat` in
doc-ul `StareInstructiune`; `tests/cost.rs` zice ~960 mil. pasi, vechiul
CRATE 1,43 mld.; `FRAGMENTE_RUPTE` cere „sa nu se piarda cod", dar invarianta
5 cade pe intrare malformata (1e); fuzz-ul invariantei 4 nu urmareste `CASE`.
**Ramase din `diff-obiecte`:** `Rand::creat` e `None` la `Diferit` cu scor
(posibil bug); `ObiectPregatit::definitie` spune ca afisarea atinge
sirurile (nu mai e asa, C5); mesajul `GM-MOD-008` vorbeste doar de caractere
de control, dar iese si pentru nume gol si `;1`; filtrul „pastreaza tinta"
e doar in `de_deployat_cu_tinte`; doc-uri dublate pe `Impact::motive` si
deasupra lui `Cautare` (`plan.rs`).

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
