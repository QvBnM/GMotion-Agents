# Audit viteza — randare si fereastra

**Data:** 2026-12-16 · **Etapa:** 52 (`etape/52-viteza-fara-placa-video.md`)
**Zona:** `rust/fereastra` (inclusiv `.slint`), `rust/app/src/cadre.rs`, bucla de
evenimente si cererile de redesenare din `rust/app`
**HEAD:** `4a65a4f968b47cd9eccb56107f810b4cd8ffeb10` (branch
`claude/viteza-17974456315451`)
**Context:** Windows Server fara placa video, deci randare software
(`cadre::randarea(false) == "software"`, `rust/app/src/cadre.rs:213`).

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-VIT-RANDARE-1 | Intro-ul deseneaza toata fereastra in Rust, 14,95 s la fiecare pornire (~26 ms/cadru masurat) | CRITIC |
| K-VIT-RANDARE-2 | Tranzitia intre ecrane (180 ms) deseneaza doua ecrane complete, cu alfa, pe fiecare cadru | MARE |
| K-VIT-RANDARE-3 | Rotirea lenta a marcii cere 12 cadre/s la nesfarsit, si cand fereastra nu e in fata | MARE |
| K-VIT-RANDARE-4 | Monitorul de cadre pune un apel in coada buclei la fiecare eveniment de mouse, mereu, nu doar cu `--fps` | MEDIU |
| K-VIT-RANDARE-5 | Harta se repicteaza integral la fiecare pixel de redimensionare (lista are ragaz, harta nu) | MEDIU |
| K-VIT-RANDARE-6 | `Rotitor` (`animation-tick`) cere cadre la rata maxima exact cat ruleaza compararea | MEDIU |
| K-VIT-RANDARE-7 | Umbrele cu blur 24-48 px se recalculeaza analitic la fiecare cadru care le atinge (fara cache) — masurat 2026-12-18: 2,2 ms/cadru, si doar cu bara laterala deschisa; **Mihai a ales sa nu se plafoneze acum** | MEDIU |
| K-VIT-RANDARE-8 | Hasura din editor e o imagine repetata desenata pe fiecare rand fara linie — masurat 2026-12-18: **gresita, nu costa nimic, nu se repara** | MEDIU |
| K-VIT-RANDARE-9 | Bataia de 120 ms face lucru de Rust pe firul ferestrei si cand nu s-a schimbat nimic | MEDIU |
| K-VIT-RANDARE-10 | Hover-ul peste lista tine banda de randuri in redesenare (animatii de 90 ms pe rand + regiune murdara de cel mult 3 dreptunghiuri) | MEDIU |
| K-VIT-RANDARE-11 | Trecerea mouse-ului peste harta cheama Rust de doua ori pe miscare | MIC |

Nimic din ce urmeaza nu e o curatenie de cod: fiecare punct cere cadre, cere
pixeli sau tine firul ferestrei ocupat.

## Masuratoarea mea (de aici pornesc cifrele „un cadru plin")

```
python3 -I unelte/genereaza-mare.py 12000 /tmp/mare.json
cd rust && CARGO_INCREMENTAL=0 cargo build --profile proba -p gmotion-app --example masura_ui -j 2
./target/proba/examples/masura_ui /tmp/mare.json
```

Container Linux, 4 nuclee **partajate cu alti trei agenti**, 1920x1080, randare
software. `masura_ui` foloseste `MinimalSoftwareWindow` cu
`RepaintBufferType::NewBuffer`, deci fiecare cadru masurat e un **cadru plin**
(capcana etapei 49: nu vede randarea aleasa de binar, dar aici chiar cadrul plin
ne intereseaza). Iesirea, partea de desenare:

| Ce | Desenare |
|---|---|
| derulare in lista, lent | medie 7,1 ms · p95 9,2 ms · max 10,8 ms (60 cadre) |
| derulare in lista, rapid | medie 9,0 ms · p95 9,5 ms · max 9,7 ms (60 cadre) |
| editor, acelasi obiect din nou (cadru plin „ieftin") | 12,0 ms |
| editor, alt obiect din Object Explorer | 23,3-30,4 ms |
| editor, dupa „Aplica" / anulare / wrap | 35,0-38,0 ms |
| lista, la intoarcerea din editor (cadru plin) | 34,6 ms |
| lista, clic pe rand | 14,4 ms |

**Concluzia care conteaza pentru tot restul raportului:** un cadru **plin** in
randarea software costa 12-38 ms chiar pe o masina de dezvoltare cu patru
nuclee, adica deja peste pragul de 16,7 ms. Pe un server fara placa video,
estimat de 2-3 ori mai mult. Deci **orice** lucru care forteaza un cadru plin
(tranzitia de ecran, o umbra mare atinsa, o animatie peste tot ecranul) se vede
ca sacadare, iar randarea partiala — care merge (vezi „Ce NU e de vina") — e
singurul motiv pentru care restul aplicatiei se misca.

---

## K-VIT-RANDARE-1 — Intro-ul deseneaza toata fereastra in Rust, pe fiecare cadru, 14,95 s la fiecare pornire

**Gravitate:** CRITIC (sacadare vizibila mereu: sunt primele 14 secunde ale
fiecarei porniri)

**Unde:**
- `rust/app/src/main.rs:2612-2680` — ceasul intrarii, `TimerMode::Repeated`, 16 ms
- `rust/fereastra/src/intro.rs:1210` — `cadru(t, latime, inaltime, dpi)`
- `rust/fereastra/src/intro.rs:1328-1348` — fundalul copiat pe `N` fire pornite pe cadru
- `rust/fereastra/src/marca.rs:341-365` — `imagine_opaca`: `SharedPixelBuffer` nou pe cadru
- `rust/fereastra/ui/intrare.slint:45-51` — `Image { source: root.cadru; image-fit: fill }` pe toata fereastra
- `rust/app/src/meniu.rs:170` — `unde: Pornire::Intrare` e starea de pornire

**Ce se intampla:** la fiecare pornire, pana la `T_GATA = DL + 13.55 = 14,95 s`
(`intro.rs:22-25`), un ceas de 16 ms picteaza in Rust un cadru de marimea
intregii ferestre si il pune ca `Image` in Slint. Un cadru inseamna: o panza
`f32` de `latime * inaltime * 4` (33 MB la 1920x1080) parcursa de mai multe ori
(fundal, impulsuri, scena, stingere), un `SharedPixelBuffer` RGB **nou** alocat
si umplut (6 MB la 1920x1080), si de doua ori `std::thread::scope` cu
`available_parallelism()` fire **pornite si oprite pe cadru**. Peste asta,
Slint deseneaza imaginea pe toata suprafata ferestrei.

**Cost:** **masurat** (nu de mine, dar in repo, cu unealta si comanda):
`etape/43-logo-d.md:44` — „software, 1920x1080, 4 nuclee, `cadre_intro
--masoara`: imaginea ~23 ms medie (p95 38 ms), textele Slint ~3 ms, primul cadru
~100 ms"; `etape/43-logo-d.md:122` — „~26 ms/cadru la 1920x1080 software: daca pe
Windows sacadeaza, de acolo se incepe". Separat, `rust/app/src/main.rs:3101-3104`
noteaza ca **numai blit-ul** unei imagini de marimea ferestrei costa ~2,7 ms/cadru
fata de un fond plin (`masura_cer`, 1920x1080). Deci ceasul cere 60 de cadre/s de
la ceva care tine ~26 ms pe o masina de dezvoltare cu 4 nuclee: ~35-38 cadre/s in
cel mai bun caz. Pe un server fara placa video, cu mai putine nuclee utile si RAM
mai lenta, **estimat** 50-100 ms/cadru, adica 10-20 cadre/s — exact „imaginea pare
sacadata".

**Cum se reproduce:** se porneste `gmotion-ui` pe masina fara placa video, cu
fereastra maximizata, si se lasa intro-ul sa curga (orice tasta sau clic il sare,
deci nu se atinge nimic). Cu `--fps` cifrele intra si in jurnal
(`gmotion::cadre`). Fara aplicatie: `cargo run --release -p gmotion-fereastra
--example cadre_intro -- <dir> --latime 1920 --inaltime 1080 --masoara 60`.

**Siguranta:** CONFIRMAT pentru mecanism si pentru costul pe masina de
dezvoltare (masuratoare in repo, unealta dedicata). PRESUPUS pentru factorul de
pe serverul lui Mihai.

**Reparatie propusa:** trei trepte, de la cea mai ieftina:
1. **sarit automat cand randarea e software** (`cadre::randarea(gpu) ==
   "software"`) sau cand primul cadru trece de un prag (primul cadru se masoara
   oricum, `intro.rs` il face o data pe marime) — plus un comutator explicit
   (`--fara-intro` / setare in bara), ca Mihai sa poata alege;
2. **pret mai mic pe cadru:** panza la o rezolutie fixa (de exemplu 1440x900,
   marimea machetei) intinsa pe fereastra, un singur `SharedPixelBuffer`
   refolosit intre cadre, si fire pornite o data (pool), nu pe cadru;
3. **ceas adaptiv:** daca un cadru a tinut peste ~33 ms, urmatoarea bataie se
   programeaza mai rar (animatia merge oricum pe timp, nu pe numar de cadre —
   `intro.rs` calculeaza din `t`).
Punctele 1 si 3 **schimba comportamentul vizibil** (intro mai scurt sau mai
putin fin), deci sunt alegerea lui Mihai. Punctul 2 nu schimba nimic vizibil.

---

## K-VIT-RANDARE-2 — Tranzitia intre ecrane deseneaza doua ecrane complete, cu alfa, pe fiecare cadru

**Gravitate:** MARE (sacadare in cazul cel mai obisnuit: intrarea in editor)

**Unde:**
- `rust/fereastra/build_shell.rs:402-421` — shell-ul generat: fiecare ecran e
  pus in arbore cu `opacity: root.ecran == N ? 1 : 0; visible: self.opacity > 0;
  animate opacity { duration: root.durata-tranzitie; easing: ease-out; }`
- `rust/app/src/main.rs:392` — `const DURATA_TRANZITIE_MS: i64 = 180`
- `rust/app/src/main.rs:2687`, `:2894` — se pune 180 ms dupa intro

**Ce se intampla:** cat tine tranzitia, **ambele** ecrane au `opacity > 0`, deci
ambele sunt vizibile, parcurse si desenate la fiecare cadru, fiecare element cu
alfa. In randarea software asta inseamna: de doua ori arborele de elemente, de
doua ori asezarea paragrafelor de text (randarea software reface asezarea la
fiecare desenare — `i-slint-renderer-software-1.19.0/lib.rs:2743`,
`draw_text_paragraph`), si amestecare in loc de copiere pe toti pixelii
ferestrei. Regiunea murdara e toata fereastra, pentru ca opacitatea se schimba
pe radacina fiecarui ecran (`i-slint-core-1.19.0/partial_renderer.rs:584-588`:
o schimbare de opacitate forteaza reimprospatarea tuturor copiilor).

**Cost:** **masurat** pretul unui cadru plin al fiecarui ecran (tabelul de mai
sus, `masura_ui`): lista 14,4-34,6 ms, editorul 12,0-38,0 ms la 1920x1080
software. Tranzitia le cere pe amandoua in acelasi cadru, plus alfa pe fiecare
element: **estimat** 25-50 ms pe cadru de tranzitie, adica 4-7 cadre pentru cele
180 ms, fiecare mult peste pragul de 16,7 ms. Pe serverul lui Mihai,
estimat de 2-3 ori mai mult: tranzitia devine o sacadare de ~0,2 s la fiecare
intrare in editor si la fiecare iesire.

**Cum se reproduce:** `gmotion-ui --fps` pe masina fara placa video, dublu clic pe
un obiect (lista -> editor) si Esc inapoi; in jurnal (`gmotion::cadre`) secunda
tranzitiei are `peste_16_7` > 0 si `cel_mai_lung_ms` mare. Pe Linux, acelasi
lucru sub Xvfb cu binarul adevarat (un banc cu `MinimalSoftwareWindow` nu vede
randarea aleasa de binar — capcana etapei 49).

**Siguranta:** CONFIRMAT pentru mecanism (codul generat si semantica
opacitatii in randarea partiala, citita in sursa Slint 1.19). PRESUPUS pentru
cifra.

**Reparatie propusa:** `durata-tranzitie = 0` cand randarea e software (se stie
din `cadre::randarea`), sau de tot. Schimba comportamentul vizibil (ecranele se
schimba taiat, fara stingere) — deci e o alegere, dar e exact alegerea pe care
intro-ul o face deja la `T_APLICATIE` (`main.rs:2670`:
`a.set_durata_tranzitie(0)`), unde nimeni n-a reclamat-o.

---

## K-VIT-RANDARE-3 — Rotirea lenta a marcii cere 12 cadre/s la nesfarsit

**Gravitate:** MARE (nu prin pretul unui cadru, ci prin faptul ca aplicatia nu
sta niciodata linistita: pe RDP fiecare cadru e si trafic)

**Unde:**
- `rust/app/src/marca_bara.rs:30` — `PAS_LENT = 83 ms` (~12 cadre/s)
- `rust/app/src/marca_bara.rs:121-132` — `porneste_rotirea`, `TimerMode::Repeated`
- `rust/app/src/marca_bara.rs:140-156` — `bataie_lenta`: deseneaza daca `vizibila`
- `rust/app/src/main.rs:851-856` — conditia: `w.is_visible() && !w.is_minimized()`
- `rust/app/src/marca_bara.rs:175-182` — `deseneaza`: doua imagini noi pe bataie

**Ce se intampla:** cat fereastra e aratata si nu e minimizata, nucleul si sfera
din capul barii se redeseneaza de 12 ori pe secunda, pentru totdeauna, fara ca
utilizatorul sa fi facut nimic. Fiecare bataie: doua imagini noi pictate in Rust
(`nucleu`, `sfera_noua`), doua proprietati `Image` schimbate, deci un cadru
Slint. Un cadru Slint inseamna si parcurgerea arborelui de elemente al ecranului
vizibil pentru a afla regiunea murdara (randarea partiala calculeaza geometria
fiecarui element la fiecare cadru — `partial_renderer.rs:475-560`), nu doar
blit-ul celor 38x38 px. Conditia `is_visible` e despre „fereastra e aratata", nu
despre „se vede": o fereastra acoperita de alta, sau un RDP neatins, inca
deseneaza.

**Cost:** desenul propriu-zis e **masurat** ieftin: „Logo-ul: 0,53 ms pe cadru la
12 cadre" (`etape/45-offline-alaturat.md:69`). Restul — parcurgerea arborelui,
blit-ul si, pe RDP, trimiterea dreptunghiului prin retea — e **estimat**: 1-3%
dintr-un nucleu in repaus, plus un flux constant de actualizari pe sesiunea la
distanta. Important pentru simptomul lui Mihai: cat aplicatia cere cadre la 12/s,
nicio bucata de lucru de pe firul ferestrei (bataia de 120 ms, sosirea
detaliilor) nu mai are un moment linistit in care sa intre.

**Cum se reproduce:** `gmotion-ui --fps`, mouse-ul in afara ferestrei, nimic
atins: monitorul arata ~12 cadre/s in loc de 0. (Fara rotire, in repaus, ar
trebui sa fie 0 — asta a fost tot rostul reparatiei din 2026-11-25, vezi
`rust/app/src/cadre.rs:6-7`.)

**Siguranta:** CONFIRMAT (ceasul porneste neconditionat la pornirea aplicatiei si
nu se opreste decat la minimizare; testul
`rotirea_lenta_merge_doar_cat_fereastra_se_vede` chiar asta fixeaza).

**Reparatie propusa:** una din trei, in ordinea pretului:
1. rotirea oprita cand randarea e software (ramane pe `--gpu`);
2. ritm mai rar (3-4 cadre/s) si/sau oprita cand fereastra nu are focus
   (`winit` da `Focused`; `occluded` unde exista);
3. nimic in repaus, miscare doar sub mouse (cum era inainte de etapa 45).
Toate trei **schimba comportamentul vizibil**, iar miscarea in repaus a fost
ceruta explicit de Mihai la etapa 45 („sa se miste, dar fara sa consume") — deci
alegerea e a lui. Varianta 2 pastreaza intentia.

---

## K-VIT-RANDARE-4 — Monitorul de cadre pune un apel in coada buclei la fiecare eveniment, mereu

**Gravitate:** MEDIU

**Unde:**
- `rust/app/src/main.rs:146-160` — `pe_eveniment`, la final `let _ = slint::invoke_from_event_loop(sfarsit);`
- `rust/app/src/main.rs:1814` — `aplicatie.window().on_winit_window_event(move |w, ev| { cadre(ev); ... })`
- `rust/app/src/main.rs:126-128` — „cadrele se masoara **mereu**, pentru rezumatul diagnosticului"

**Ce se intampla:** pentru **fiecare** eveniment de fereastra — inclusiv fiecare
`CursorMoved`, care pe Windows vine de 125-1000 de ori pe secunda cat se misca
mouse-ul — se aloca o inchidere si se posteaza in coada buclei de evenimente
(`EventLoopProxy`, pe Windows un mesaj postat ferestrei). Bucla se trezeste
pentru fiecare, ruleaza coada, verifica ceasurile si animatiile.

**Cost:** **estimat** 5-50 µs pe eveniment (alocare + mesaj + trezire);
la 500-1000 de evenimente/s cat se trage mouse-ul peste lista, 2,5-50 ms de lucru
pe secunda, plus un val de treziri exact cand firul ar avea de desenat. Nu e
cauza principala, dar e lucru pur de masurare, pe calea cea mai fierbinte, si
ruleaza si cand nimeni n-a cerut `--fps`.

**Cum se reproduce:** `GMOTION_JURNAL=debug gmotion-ui`, mouse-ul plimbat
continuu peste lista; bataia de diagnostic si cadrele raman in regula, dar firul
are de procesat o coada proportionala cu rata mouse-ului. Masurabil doar cu un
profiler sau punand un contor in `pe_eveniment`.

**Siguranta:** CONFIRMAT pentru mecanism; PRESUPUS pentru cost.

**Reparatie propusa:** `invoke_from_event_loop` doar pentru evenimentele care pot
incheia un cadru (nu `CursorMoved` / `MouseWheel` / `AxisMotion`), sau cel mult
unul in zbor odata (un `Cell<bool>` „deja pus in coada"). Nu schimba nimic
vizibil; cifrele monitorului raman aceleasi, pentru ca urmatorul eveniment
inchide oricum masuratoarea (`cadre.rs:62`, `eveniment_sfarsit`).

---

## K-VIT-RANDARE-5 — Harta se repicteaza integral la fiecare pas de redimensionare

**Gravitate:** MEDIU (doar cu harta deschisa, dar atunci e grav)

**Unde:**
- `rust/fereastra/ui/lista.slint:1227-1231` — `changed width => { if (root.arata-harta) { root.harta-redimensionata(); } }`
- `rust/fereastra/ui/lista.slint:1247-1249` — acelasi pe `changed height`
- `rust/fereastra/src/lib.rs:3321-3325` — `on_harta_redimensionata` -> `incarca_harta`
- `rust/fereastra/src/harta.rs:385-421` — `picteaza_la`: un `Vec<[u8;4]>` nou si un patrat scris pixel cu pixel pentru fiecare obiect
- de comparat cu `rust/app/src/main.rs:269-272` — lista **are** ragaz: `PAS_REDIMENSIONARE = 50 ms`

**Ce se intampla:** cat harta (Ctrl+H) e deschisa si fereastra se trage, fiecare
pixel de latime sau inaltime reface toate imaginile hartii: cate un buffer nou pe
grup si un patrat de `latura x latura` pixeli scris pentru fiecare obiect. La
28.000 de obiecte si patrate de 8-16 px asta inseamna milioane de scrieri de
pixeli si zeci de alocari mari, **pe fiecare eveniment de redimensionare**.
Lista si wrap-ul editorului au ragaz (50 ms, respectiv 120 ms) tocmai pentru
asta; harta a ramas pe dinafara.

**Cost:** **estimat** (nu exista banc pentru harta): zeci de ms pe reasezare la
zeci de mii de obiecte. Pe Windows, cat sistemul trage fereastra, bucla noastra
oricum sta (etapa 49), deci efectul se vede ca o fereastra care „se agata" la
fiecare oprire a mouse-ului.

**Cum se reproduce:** lista cu un instantaneu mare (`python3 -I
unelte/genereaza-mare.py 12000 mare.json`), Ctrl+H, apoi tras de coltul
ferestrei; cu `GMOTION_JURNAL=debug` se vad redesenarile.

**Siguranta:** CONFIRMAT pentru mecanism (nu exista niciun ragaz pe calea asta);
PRESUPUS pentru cifra.

**Reparatie propusa:** aceeasi functie `rarita` de la lista
(`main.rs:2070-2097`) pusa si pe `harta-redimensionata`, cu ultima reasezare dupa
ce mouse-ul s-a oprit. Nu schimba nimic vizibil in afara de harta care se
reaseaza cu o intarziere de cel mult 50 ms.

---

## K-VIT-RANDARE-6 — `Rotitor` cere cadre la rata maxima exact cat ruleaza compararea

**Gravitate:** MEDIU

**Unde:**
- `rust/fereastra/ui/comune.slint:2645-2662` — `Rotitor`: `opacity: 0.25 + 0.75 * Math.max(0, Math.sin((animation-tick() / 1ms * 0.36 - i * 60) * 1deg))`
- folosit in `rust/fereastra/ui/conectare.slint:213` (butonul „lucreaza"), `:338`
  (lista de baze se incarca), `:1344` (voalul „se compara")

**Ce se intampla:** `animation-tick()` face fereastra sa ceara cadre
neintrerupt cat elementul exista (comentariul de la `comune.slint:2644` o spune:
„cat se vede, fereastra se redeseneaza continuu"). Toate cele trei folosiri sunt
sub `if`, deci nu e pornit in repaus — dar e pornit **exact** cat compararea
macina pe celelalte fire, adica atunci cand procesorul e deja plin. Pe deasupra,
voalul compararii e un dreptunghi semitransparent peste tot ecranul, cu un card
cu `drop-shadow-blur: 24px` (`conectare.slint:1324-1338`).

**Cost:** **estimat** 1-3 ms pe cadru (parcurgerea arborelui + trei puncte +
regiunile lor), la rata maxima a ferestrei: 6-18% dintr-un nucleu, luat din
compararea paralela. Pe o masina cu 2 nuclee utile, asta incetineste chiar
compararea pe care o anunta.

**Cum se reproduce:** comparare mare pe masina fara placa video, cu `--fps`:
cadrele/s raman la maxim tot timpul compararii.

**Siguranta:** CONFIRMAT pentru mecanism (asa e definit `animation-tick`);
PRESUPUS pentru cifra.

**Reparatie propusa:** punctele pe un `Timer` de 120-150 ms care muta un indice
(trei stari de opacitate), in loc de `animation-tick()`. Vizibil: pulsatia devine
in pasi in loc de continua — o schimbare mica, dar vizibila, deci de confirmat.

---

## K-VIT-RANDARE-7 — Umbrele cu blur mare se recalculeaza la fiecare cadru care le atinge

**Gravitate:** MEDIU

**Unde (cele mari):**
- `rust/fereastra/ui/comune.slint:1609-1611` — bara laterala deschisa peste
  continut: `drop-shadow-blur: 48px; drop-shadow-offset-x: 20px`
- `rust/fereastra/ui/comune.slint:2704-2706` — `PanouJurnal`: 48 px, offset 18 px
- `rust/fereastra/ui/editor.slint:2054-2056` — 40 px, offset-y 14 px; `:1580`,
  `:1934`, `:2035` — 24 px
- `rust/fereastra/ui/lista.slint:297`, `:1601`, `:2279` — 24 px
- randarea: `i-slint-renderer-software-1.19.0/box_shadow.rs:1-5` — „Box shadows,
  blurred **analytically line by line, without a texture**"

**Ce se intampla:** in randarea software umbra nu e o textura pastrata, ci o
formula evaluata pe fiecare pixel al dreptunghiului ei largit cu raza blur-ului,
de fiecare data cand regiunea murdara il atinge. O umbra de 48 px pe un panou
inalt cat fereastra inseamna o banda de ~68 x inaltime px de aritmetica, platita
din nou la fiecare cadru in care se schimba ceva peste ea (si integral la fiecare
tranzitie de ecran — vezi K-VIT-RANDARE-2).

**Cost:** **estimat**, dar cu o masuratoare proprie a proiectului langa:
`rust/fereastra/ui/comune.slint:1930-1934` noteaza ca „umbra cu blur" sub lista
costa ~2 ms pe cadru de derulare la 1920x1080 (`masura_ui`) — de aia `Zona` a
fost facuta fara `drop-shadow`. Umbrele de mai sus sunt de 2-4 ori mai late
decat aceea.

**Cum se reproduce:** `masura_ui` (derularea listei) cu si fara umbrele din
editor/lista; sau, in aplicatie, cu panoul de jurnal deschis, derulare in lista.

**Siguranta:** CONFIRMAT ca nu exista cache de umbra in randarea software
(citit in sursa 1.19); PRESUPUS pentru cat costa fiecare umbra anume.

**Reparatie propusa:** blur mic (12-16 px) cand randarea e software — o singura
proprietate globala in `Tema` (de exemplu `Tema.blur-umbra`), citita de toate
umbrele, pusa din Rust dupa `cadre::randarea`. Vizibil, dar putin: umbrele devin
mai stranse. Alternativa fara nicio schimbare de aspect nu exista.

---

**MASURAT INTRE TIMP (2026-12-17):** pe masina clientului, un clic pe un rand
opreste interfata **163 ms**, cu `ms_comanda=0` — deci tot timpul e in
redesenarea de dupa comanda, nu in logica listei. Gasirea asta si urmatoarea
sunt candidatii. Cifrele si cadrele in
`masuratori-client-2026-12-17.md`, M-CLIENT-5.

---

**MASURAT (2026-12-18), `--release`, 1920x1080, instantaneu de 12.000 de
obiecte, `masura_ui`.** Cifra nu mai e estimata: **2,2 ms pe cadru**, si numai
intr-o singura stare.

Prima constatare e despre masuratoare, nu despre umbre: pe ecranul listei, in
starea obisnuita, **niciuna dintre umbrele mari nu se deseneaza**. Cele trei de
24 px din `lista.slint` (`:297`, `:1601`, `:2279`) stau pe meniuri si pe panoul
de filtre — `PopupWindow`-uri care nu sunt pe ecran cat timp nu le deschizi.
`PanouJurnal` (48 px) la fel. Singura umbra mare care chiar ajunge pe ecran e
cea a barei laterale deschise peste continut (`comune.slint:1609`, 48 px,
decalaj 20 px, inalta cat fereastra). `masura_ui` nu o atingea deloc: fara
`zone-bara`, `bara-lat` e 0 si `BaraLaterala` nici nu se instantiaza. De aia
masuratoarea de derulare are acum si varianta cu bara deschisa.

Derularea listei, media pe 60 de cadre randate in pixeli:

| stare | plafon blur | medie | p95 |
|---|---|---|---|
| bara inchisa | 48 px (ca acum) | 4,0-5,5 ms | 4,2-6,1 ms |
| bara inchisa | 12 px | 4,0-4,5 ms | 4,1-4,6 ms |
| **bara deschisa peste continut** | **48 px (ca acum)** | **11,4 ms** | **11,7 ms** |
| **bara deschisa peste continut** | **12 px** | **9,2 ms** | **9,4 ms** |
| bara deschisa peste continut | 0 (fara umbra) | 9,2 ms | 9,4 ms |

Deci: cu bara inchisa reparatia nu ia nimic, fiindca n-are ce (diferentele de
acolo sunt sub zgomotul dintre doua rulari, care e de ±25%). Cu bara deschisa
ia **2,2 ms din 11,4**, adica 19% din cadru. Intre 12 px si 0 nu mai e nimic:
tot costul sta in latimea benzii, iar la 12 px banda e deja ieftina — plafonul
de 12-16 px propus de audit e exact unde trebuie, nu e nevoie sa dispara umbra.

**Masurat in treacat, si nu e in audit:** bara laterala deschisa costa in total
**~6,5 ms pe cadru de derulare** (4,9 -> 11,4), din care umbra e doar 2,2.
Restul de ~4,3 ms e continutul barii, redesenat la fiecare cadru in care se
deruleaza lista de langa el. Nemasurat mai departe, neraportat ca gasire noua.

**DECIS (2026-12-18): nu se plafoneaza acum.** Mihai, pe cifra de mai sus:
2,2 ms intr-o singura stare a interfetei nu platesc o schimbare de aspect cata
vreme cele 163 ms din M-CLIENT-5 raman neexplicate. Umbrele raman cum sunt,
`Tema` n-a primit nicio proprietate noua. Motivul in `JURNAL.md`. Se redeschide
daca proba cu `--fps` de pe serverul fara placa video arata ca varfurile lungi
apar doar cu bara laterala deschisa.

---

## K-VIT-RANDARE-8 — Hasura din editor e o imagine repetata, desenata pe fiecare rand fara linie

**Gravitate:** MEDIU

**Unde:**
- `rust/fereastra/ui/comune.slint:2079-2090` — `Hasura`: `Image` cu
  `horizontal-tiling: repeat; vertical-tiling: repeat; image-rendering: pixelated`
- `rust/fereastra/ui/comune.slint:2164` — `if root.fara-linie && root.stare != 0: Hasura { ... }`, **in fiecare rand** de editor

**Ce se intampla:** partea fara linii a fiecarui rand din editor primeste propria
imagine repetata. Pe un bloc lipsa de cateva sute de linii, asta inseamna cateva
sute de elemente `Image` cu esantionare per pixel in loc de un fond plin, la
fiecare cadru plin al editorului (deci si la fiecare derulare, unde regiunea
murdara e tot panoul).

**Cost:** **estimat** 1-3 ms pe cadru plin de editor la 1920x1080, in plus fata
de un fond plin. (Reper: imaginea de fundal a ecranului „in curand", tot pe toata
suprafata, costa ~2,7 ms/cadru fata de un fond plin — `main.rs:3101-3104`.)

**Cum se reproduce:** `masura_ui` pe un instantaneu cu un obiect care are un bloc
mare „doar in sursa", in editor, comparand cadrele cu si fara hasura.

**Siguranta:** PRESUPUS (mecanismul e sigur, cifra nu e masurata).

**Reparatie propusa:** o singura `Hasura` pe panou, pusa ca strat sub randuri si
decupata de randurile care au linie (sau desenata doar pe intervalele de bloc,
nu pe rand). Nu schimba nimic vizibil daca tigla ramane aliniata la panou.

---

**MASURAT (2026-12-18): gasirea e gresita, hasura nu costa nimic. NU SE
REPARA.** `--release`, 1920x1080, instantaneu de 12.000 de obiecte,
`masura_ui`, acelasi binar, pornit o data cu hasura si o data fara (tigla
inlocuita cu o imagine goala, deci `Image` fara sursa: ramane doar fondul plin
`Tema.hasura-a`). Fara hasura nu e mai repede, e **mai incet**:

| masuratoare | cu hasura | fara hasura |
|---|---|---|
| derulare lent (medie) | 4,0 ms | 5,0 ms |
| derulare rapid (medie) | 4,5 ms | 5,5 ms |
| clic pe rand in lista (desenare) | 6,3 ms | 7,5 ms |
| editor, deschide (desenare) | 18,4 ms | 18,7 ms |
| editor, explorer: deschide 3 | 15,4 ms | 16,8 ms |
| editor, aplica diferenta | 13,3 ms | 15,7 ms |
| editor, wrap pornit | 13,7 ms | 15,1 ms |

Diferenta e mica dar sistematica si in acelasi sens peste tot, pe un singur
binar care difera doar printr-o variabila de mediu — deci nu e zgomot, si nu e
nici „comutatorul n-a avut efect" (altfel cifrele ar fi identice).

**De ce:** tigla e **opaca** (alfa 255 pe toti cei 7x7 pixeli) si acopera 100%
din `Hasura`. Imaginea nu se adauga peste fond, ci **tine locul** fondului si a
ce e sub el. Scoasa, randarea software are de umplut acelasi dreptunghi cu
`Tema.hasura-a` si nu mai poate sari peste ce e dedesubt.

Si: randurile sunt intr-un `ListView` virtualizat (`editor.slint:903`), deci
„cateva sute de elemente `Image`" nu se intampla niciodata — la 1080 px si
randuri de 22 px sunt cel mult ~49 randuri x 2 jumatati pe ecran, iar in
previzualizarea din lista (randuri de 18 px, `lista.slint:2019`) si mai putine.

Masuratoarea de mai sus e **limita de jos a oricarei reparatii**: a sterge
hasura cu totul e tot ce s-ar putea castiga, si nici atat nu castiga nimic.
Reparatia propusa (o `Hasura` pe panou, sub randuri) ar desena hasura pe
**toata** suprafata panoului si ar lasa randurile cu linie s-o acopere, adica
strict mai mult lucru decat acum. In plus n-ar fi nici „fara schimbare
vizibila": tigla are pasul 7 px, randul are 22 px (editor) sau 18 px
(previzualizare), si niciunul nu se imparte la 7 — azi dungile reincep la
fiecare rand, lipite pe panou ar deveni diagonale continue peste randuri.

---

## K-VIT-RANDARE-9 — Bataia de 120 ms face lucru de Rust pe firul ferestrei si cand nu s-a schimbat nimic

**Gravitate:** MEDIU

**Unde:** `rust/app/src/main.rs:2535-2592` (`BATAIE_INTERVAL_MS = 120`,
`main.rs:295`)

**Ce se intampla:** de 8,3 ori pe secunda, pe firul ferestrei: un `store` atomic,
diagnosticul (`d.bataie`), `verifica_lucrarile()`, `verifica_salvarea()`,
`verifica_compararea()`, si „plasa de siguranta" care imprumuta starea, citeste
`ecran_tinta()` si compara cu proprietatea `ecran`. Niciuna nu provoaca o
redesenare cat nu se schimba nimic — am verificat ca `d()` e chemat doar pe
schimbare, iar Slint nu murdareste o proprietate pusa la aceeasi valoare
(`i-slint-core-1.19.0/properties.rs:1057-1067`). Deci problema nu e redesenarea,
ci ca firul ferestrei nu doarme niciodata mai mult de 120 ms, si ca fiecare
bataie imprumuta starea (pe care o tine si desenarea).

**Cost:** **nemasurat**. Il scriu ca MEDIU pentru ca e singurul lucru periodic
care atinge starea aplicatiei; cat de mult costa depinde de
`verifica_lucrarile`, care e in zona 2/4 a auditului.

**Cum se reproduce:** `GMOTION_JURNAL=debug` si bataia din diagnostic; o bataie
intarziata e deja raportata („interfata raspunde din nou", `main.rs:260`).

**Siguranta:** CONFIRMAT ca ruleaza mereu; PRESUPUS ca e semnificativ.

**Reparatie propusa:** nimic de schimbat in randare. De masurat in zona 2/4 cat
tine o bataie pe un instantaneu mare; daca trece de ~1 ms, verificarile fara
treaba (fara lucrari in curs, fara comparare) ar trebui sa iasa pe un drum
scurt.

---

## K-VIT-RANDARE-10 — Hover-ul peste lista tine banda de randuri in redesenare

**Gravitate:** MEDIU

**Unde:**
- `rust/fereastra/ui/lista.slint:472-474` — `background: ... zona.has-hover ? ... : transparent; animate background { duration: 90ms; }` pe fiecare rand
- `rust/fereastra/ui/lista.slint:544`, `:562`, `:2344` — aceeasi animatie pe
  butoanele din rand
- regiunea murdara: `i-slint-core-1.19.0/partial_renderer.rs:272-273` —
  `DirtyRegion::MAX_COUNT = 3`; peste trei dreptunghiuri, regiunea se
  simplifica la o cutie mai mare decat uniunea reala

**Ce se intampla:** trecerea mouse-ului peste lista aprinde si stinge fundalul
fiecarui rand cu o animatie de 90 ms — adica ~6 cadre pentru fiecare rand
traversat, suprapuse (randul parasit inca se stinge cat urmatorul se aprinde),
plus butoanele „Deschide" / „+" care isi animeaza fundalul si conturul, plus
`SfatAfisat`. Cand sunt mai mult de trei zone schimbate, regiunea murdara se
contopeste intr-un dreptunghi mai mare, adica o banda din lista se redeseneaza
integral pe fiecare cadru cat mouse-ul se plimba.

**Cost:** **estimat** pe baza masuratorii mele: un cadru plin de derulare in
lista tine 7-11 ms (tabelul de mai sus), deci o banda de cateva randuri e o
fractiune din el, 1-3 ms. La 60 de cadre/s cat mouse-ul se misca, asta e un nucleu partial
ocupat doar de hover.

**Cum se reproduce:** `gmotion-ui --fps`, mouse-ul plimbat continuu peste lista,
fara clic: cadrele/s urca la maxim si `p99_ms` creste.

**Siguranta:** PRESUPUS (mecanismul e sigur; marimea regiunii si cifra nu sunt
masurate).

**Reparatie propusa:** `animate background` scos de pe rand cand randarea e
software (hover-ul devine instant, ceea ce in software arata oricum mai bine
decat o animatie care sare), si pastrat pe butoane. Schimba comportamentul
vizibil, dar foarte putin.

---

## K-VIT-RANDARE-11 — Trecerea mouse-ului peste harta cheama Rust de doua ori pe miscare

**Gravitate:** MIC

**Unde:** `rust/fereastra/ui/lista.slint:2202-2203` (`changed mouse-x` si
`changed mouse-y`, amandoua cheama `root.peste-harta(gi, mouse-x, mouse-y)`),
`rust/fereastra/src/lib.rs:3328-3352`

**Ce se intampla:** la o miscare de mouse se schimba de obicei si `mouse-x` si
`mouse-y`, deci `peste-harta` se executa de doua ori pentru aceeasi pozitie.
Fiecare executie face doua cautari in modele, un `format!` cu alocare si pune
patru proprietati.

**Cost:** **estimat** zeci de µs pe miscare, dublat degeaba. Conteaza doar cat
harta e deschisa.

**Siguranta:** CONFIRMAT pentru dublare (ambele `changed` cheama acelasi lucru).

**Reparatie propusa:** un singur `changed` (pe o proprietate derivata, de exemplu
`property <point>`-ul compus, sau doar pe `mouse-y`), si iesire scurta daca
patratul de sub mouse e acelasi ca data trecuta. Nu schimba nimic vizibil.

---

## Ce NU e de vina

Verificat, e in regula — nu mai cautati aici:

- **Randarea partiala merge, inclusiv pe Windows.** `softbuffer` pe Win32
  raporteaza `age = 1` dupa prima prezentare
  (`softbuffer-0.4.8/src/backends/win32.rs:308`), deci Slint foloseste
  `RepaintBufferType::ReusedBuffer` si deseneaza doar regiunea murdara, iar
  `present_with_damage` face `BitBlt` doar pe dreptunghiurile ei
  (`i-slint-backend-winit-1.19.0/renderer/sw.rs`). Fereastra **nu** se
  redeseneaza integral la fiecare cadru. Atentie insa la bancurile cu
  `MinimalSoftwareWindow`: `masura_ui` si `masura` folosesc
  `RepaintBufferType::NewBuffer`, deci masoara cadre pline — cifrele lor sunt un
  plafon, nu ce se intampla in aplicatie.
- **Ecranele ascunse nu costa pe cadru.** Toate cele 8 ecrane stau in arbore
  (`build_shell.rs:402-421`), dar `visible: false` se compileaza intr-un clip de
  vizibilitate, iar subarborele lui nu mai e parcurs la desenare
  (`i-slint-core-1.19.0/item_tree.rs:466-479` si clipul din `item_rendering.rs`).
  Costul lor apare doar in tranzitie (K-VIT-RANDARE-2).
- **Nicio animatie infinita ramasa pornita.** `animation-tick()` apare o singura
  data in tot `.slint`-ul (`Rotitor`), si numai sub `if`. Bara nedefinita a
  actualizarii (`comune.slint:1389`, `iteration-count: -1`) traieste doar cat
  `Actualizare.instaleaza`, iar panoul ei e pus sub `if`
  (`build_shell.rs:447`). Ceasurile din `.slint` (sfatul 450 ms / 7 s
  `comune.slint:2551-2560`, cursorul 530 ms `editor.slint:1474-1478`) au
  `running` legat de o conditie.
- **Nicio cerere de redesenare din cod.** `window().request_redraw()` apare doar
  in teste (`rust/fereastra/src/lib.rs`, dupa linia 3354); in productie nu se
  cere niciun cadru de mana.
- **Listele sunt virtualizate si randurile se recicleaza.** Lista mare
  (`lista.slint:1766`), editorul (`editor.slint:903`, `:1661`), previzualizarea
  (`lista.slint:2003`), deploy-ul (`deploy.slint:302`, `:625`) si arborele
  (lista plata, `model_arbore`) sunt `ListView`. `examples/masura` verifica tocmai
  ca timpul pe cadru nu creste cu numarul de randuri.
- **Modelele nu se refac la fiecare redesenare.** Randurile listei se compara pe
  amprenta si se inlocuiesc doar cele schimbate
  (`rust/fereastra/src/lib.rs:1937-1960`), iar editorul are `semnatura-randuri`
  si iese din `incarca_editor` dupa trei proprietati daca modelul si optiunile
  sunt aceleasi (`lib.rs:1499-1517`).
- **O proprietate pusa la aceeasi valoare nu murdareste nimic**
  (`i-slint-core-1.19.0/properties.rs:1057-1067`), deci `deseneaza()`, care pune
  zeci de proprietati la fiecare comanda, nu provoaca singur o redesenare.
- **Redimensionarea listei si wrap-ul editorului au ragaz** (50 ms,
  `main.rs:269-272` si `:2070-2097`; 120 ms, `main.rs:2510-2520`), iar mutarea
  ferestrei o face sistemul (`drag_window`, `main.rs:1886`), nu Rust-ul la
  fiecare miscare de mouse. Astea au fost deja reparate (etapele 43, 49).
- **`Zona` e deja facuta pentru randarea software**: fara `drop-shadow` si fara
  dreptunghi rotunjit mare plin, cu masuratorile notate langa cod
  (`comune.slint:1920-1940`).
- **Glifele sunt in cache** in randarea software
  (`i-slint-renderer-software-1.19.0/fonts/vectorfont.rs:86-93`, cache CLRU); se
  reface pe cadru doar asezarea paragrafului (`lib.rs:2743`), ceea ce conteaza in
  cadrele pline, nu in repaus.
- **Cerul ecranului „in curand" se face o data pe marime**, nu pe cadru
  (`main.rs:3105-3113`), si ecranele de lucru n-au fond-imagine.
- **Imaginile din lista si harta sunt pictate la pixelii fizici si afisate 1:1**
  (`lista.slint:2173-2193`, `image-rendering: pixelated`, impartirea la
  `factor-harta`), deci nu se redimensioneaza la fiecare cadru.
- **Gradienti aproape nu exista** (o singura aparitie a cuvantului „gradient" in
  tot `.slint`-ul) si nu exista `blur` in afara umbrelor.

## Ce ar mai trebui masurat (propuneri, nu facute in auditul asta)

1. **Un banc de cadru plin pe fereastra adevarata**, nu pe
   `MinimalSoftwareWindow`: `masura_resize_winit` are deja tot ce trebuie (winit
   + softbuffer, randarea aleasa ca in aplicatie, sub Xvfb) — ii lipseste doar
   un mod „stai pe un ecran si deseneaza N cadre", ca sa dea pretul unui cadru
   plin pe lista, pe editor si **in tranzitie**, exact pe masina lui Mihai.
2. **Un contor de cadre pe secunda in repaus**, pornit automat in jurnalul de
   diagnostic: azi se vede doar cu `--fps`. Un „12 cadre/s in repaus" in
   rezumatul diagnosticului ar fi raspuns singur la intrebarea asta.
3. `cadre_intro --masoara` rulat pe serverul lui Mihai, la marimea reala a
   ferestrei lui: e singura cifra care decide daca intro-ul se sare automat sau
   doar se ieftineste.
