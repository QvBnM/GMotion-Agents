# Etapa 34 — Tema spatiala: pornire, meniu, ecrane dedicate

**Stare:** INCHEIATA
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-11-28 · **Incheiata:** 2026-12-05

## Scop

Aplicatia porneste cu intrarea `goMotion` si intra intr-un meniu din care se
alege una din cele patru directii; fiecare isi deschide ecranul ei. Pornirea
si meniul sunt pe tema spatiala; de la conectare incolo, materialul de azi.
Azi aplicatia porneste direct in conectare si nu exista meniu.

Decizia si limitele: `JURNAL.md`, 2026-11-28. Machetele:
`cercetare/machete/tema-spatiala/`.

## Criterii de terminare

- [x] **Masuratoarea, inainte de orice cod de desen.** `masura_ui` da costul
      pe cadru al cerului in trei variante: imagine coapta statica, imagine
      coapta cu deriva, desenat integral. Cifra intra in jurnalul de lucru si
      decide varianta. Fara cifra, nu se alege.
- [x] **Sfera:** se alege cadre pregenerate sau `SharedPixelBuffer`, cu
      motivul si cifra in `JURNAL.md`. O dependinta noua are intrare proprie.
- [x] Ecran nou `meniu` in `ECRANE` din `rust/fereastra/build_shell.rs`, cu
      `.slint`-ul lui si reexport in `fereastra.slint`.
- [x] Intrarea ruleaza o data pe sesiune si se sare cu orice tasta sau clic.
      **Schimbata fata de plan:** nu e un ecran nou, ci o stare a meniului
      (`intrare`) — motivul e in jurnalul de lucru de mai jos.
- [x] Cele patru categorii vin din `Registru` (`rust/platforma/src/modul.rs`),
      nu dintr-o lista scrisa de mana in interfata. `diff-obiecte` e singurul
      inregistrat; celelalte trei sunt declarate ca „in curand", intr-un loc
      unde se vede ca nu sunt module.
- [x] Fiecare categorie deschide un ecran al ei. Cele trei viitoare deschid un
      ecran propriu cu ramurile planificate si „in curand", nu un mesaj de
      eroare si nu nimic.
- [x] Taste: `1`-`4` si sagetile aleg, `Enter` deschide, `Esc` intoarce in
      meniu. Probate cu testele headless (`dispatch_event`), nu cu capturi:
      sub Xvfb tastele trimise cu XTest nu ajung in aplicatie.
- [x] Tot textul nou trece prin `fereastra::texte`, in romana si engleza.
- [x] Meniul si ecranul „in curand" raman intunecate si cu comutatorul de tema pe
      „luminos"; comutatorul isi pastreaza efectul de la conectare incolo.
- [x] Fara diacritice nicaieri, inclusiv in textele noi.
- [x] Se poate ajunge la orice din meniu si fara meniu: `cli` nu capata un pas
      in plus, iar aplicatia accepta o optiune care sare direct in comparare.
- [x] ~~**Meniul dupa macheta din 2026-12-04**~~ — **anulat in aceeasi zi**:
      macheta cu previzualizare nu i-a placut lui Mihai. Vezi criteriul de mai
      jos si `JURNAL.md`.
- [x] ~~**Meniul de pe tot ecranul**, in oricare din formele lui~~ —
      **anulat 2026-12-05**: Mihai a cerut sa renuntam la modelul de meniu si
      sa trecem pe zone intr-o bara laterala permanenta. Criteriile de mai jos
      care priveau meniul raman marcate, dar nu mai sunt tinta; vezi
      `JURNAL.md` 2026-12-05 si criteriile noi de la finalul listei.
- [-] *(anulat odata cu meniul, 2026-12-05)* **Meniul mic** (Mihai, 2026-12-04, seara): o singura coloana ingusta pe
      mijloc — marca sus cu animatia ei, categoriile dedesubt, fara
      previzualizare. Clicul pe rand alege; deschide doar butonul sau Enter;
      trecerea cu mouse-ul nu schimba alegerea.
      *Facut; ramane „da"-ul lui Mihai.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **Bara laterala cu categoriile pe ecranele de lucru**, ca in Opera, cu
      marca de sus care duce inapoi in meniu. O singura data, in shell, nu in
      fiecare ecran; ascunsa pe meniu si pe „in curand".
      *Facut; ramane „da"-ul lui Mihai.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **Animatiile ambientale din macheta, in meniu**: praful care deriva,
      haloul sferei care respira, steaua cazatoare. Numai cat meniul e pe
      ecran (`activ`), ca aplicatia sa nu deseneze continuu pe ecranele de
      lucru. Probate cu `captura_meniu --film`, nu doar cu o captura.
      *Facut: `cer::praf_derivant` si `cer::stea`, `activ` legat de
      generatorul shell-ului, randurile listei care se aprind pe rand.
      Ramane „da"-ul lui Mihai pe cum arata.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **O singura marca**: lockup-ul din meniu si in bara ecranelor de lucru,
      in locul lui `g.motion`, cu culorile din tema (pe „luminos" numele nu mai
      e gradient alb). Captura in ambele teme.
- [-] *(anulat odata cu meniul, 2026-12-05)* **Captura langa macheta**, la aceeasi rezolutie, pereche cu pereche
      (pornire, meniu, un ecran „in curand"), si „da"-ul lui Mihai pe fiecare
      pereche. Fara asta etapa nu se bifeaza, oricat de complet ar fi codul.
      *Capturile sunt facute (`cercetare/machete/tema-spatiala/aplicatie-*.png`,
      1440x900, langa machetele HTML la aceeasi rezolutie); ramane „da"-ul.*
### Criterii noi, dupa trecerea pe zone (2026-12-05)

- [x] **Macheta zonelor, validata de Mihai inainte de orice cod.**
      `cercetare/machete/zone/` — bara laterala cu zonele, cele sase ecrane,
      intrarea, rezultatul alaturat si unificat. „E perfect. Imi place."
      (Mihai, 2026-12-05).
- [x] Bara laterala in aplicatie, in locul meniului: zonele din `Registru`,
      starea conexiunii sub `Conexiuni`, cele trei stari (lata / stransa /
      desfasurata peste continut).
- [x] Zona `Comparare offline`: text lipit, fisier `.sql` (si UTF-16, cum
      salveaza SSMS) si instantaneu `.json`, fara conexiune la baza. Si din
      `cli` (`gmotion compara-texte`). Instantaneul intra pe drumul lui
      obisnuit, nu ca al treilea fel de text.
- [x] Ecranul de rezultat isi pierde antetul propriu (marca, `Lista Esc`, tema,
      limba trec in bara) si capata `Alaturat | Unificat`.
- [x] Intrarea in trei timpi (nucleu, rotatie, carcasa) si fundalul cu panglici,
      in `rust/fereastra`, cu acelasi motor, nu cu al doilea.
- [x] Captura din aplicatie langa fiecare captura din macheta, la aceeasi
      rezolutie, si „da"-ul lui Mihai pe fiecare pereche.
      *„Da" de la Mihai, 2026-12-05: „a fost finalizata acum", inchide-o.*

- [x] poarta verde: `unelte/verifica.sh` (inclusiv wasm32 si windows-msvc)
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat

## Pasi

1. `masura_ui`: costul cerului in cele trei variante. Se alege varianta.
2. Ecranul `meniu`, static, pe materialul spatial ales la pasul 1. Fara
   animatii inca: asezarea si tastele intai.
3. Rutarea: `Registru` -> randurile meniului -> ecranul fiecarei categorii.
   Cele trei viitoare, cu ramurile lor.
4. Ecranele „in curand", unul singur parametrizat, nu trei copii.
5. Ecranul `pornire`: sfera, literele, bara de incarcare pe pasii adevarati.
   Scannerul urca pe procentul citit.
6. Mutarea lockup-ului intre pornire, meniu si antetul ecranului dedicat.
7. Steaua cazatoare, legata de o lucrare terminata pe firul de fundal, nu de
   un cronometru.
8. Capturile, langa machete, pentru „da"-ul lui Mihai.

## Jurnal de lucru

- **2026-12-05 — se renunta la meniu; navigarea trece pe o bara laterala.**
  Decizia si motivul: `JURNAL.md`, 2026-12-05. Macheta:
  `cercetare/machete/zone/zone.html`, validata de Mihai. Nimic in `rust/` inca:
  acesta e commit-ul machetei.

  Ce s-a asezat, pe scurt: bara cu zonele `Conexiuni` / `Comparare obiecte` /
  `Comparare offline`, apoi `Kit SQL pe baza` / `Analiza initiala` (in curand),
  apoi `Configurare` / `Ajutor` / tema / limba. Sfera din capul barii e si
  indicatorul de conexiune. Ecranul de rezultat are lista de obiecte, taburi,
  si cele doua vederi (alaturat / unificat).

  **Ce a iesit altfel decat planul**, adica ce am gasit doar uitandu-ma:

  1. **Glitch la pornire.** In primele ~700 ms ieseau poligoane cat ecranul.
     Doua cauze, amandoua reale: colturile celulelor se scalau fata de centrul
     sferei (acum corpurile se imprastie rigid), si perspectiva impartea la un
     numitor negativ cand `z` era mare (acum se plafoneaza la 0.4).
  2. **Alinierea celor doua coloane de cod.** La 1024 px banda de bloc din
     Before se rupea pe doua randuri si muta tot restul coloanei cu un rand
     fata de After. Benzile au acum inaltime fixa si nu curg; unde o parte are
     banda si cealalta nu, partea fara primeste o banda goala de aceeasi
     inaltime.
  3. **Bara nu se deschidea mereu la apasare.** Apasarea comuta: cu mouse-ul
     hover-ul o deschidea si clicul o inchidea inapoi; pe tactil hover-ul
     emulat facea acelasi lucru. Acum apasarea pe bara stransa o deschide,
     oriunde ar cadea, si abia a doua alege zona.
  4. **Pe telefon, alaturat nu e o comparatie.** Doua coloane puse una sub
     alta sunt doua liste. Sub 980 px ramane numai vederea unificata.
  5. **Intrarea era prea rapida** (2,8 s): nu se vedea nici sfera adunandu-se,
     nici pasii citindu-se. Ritmul sta acum intr-un singur obiect, `RITM`, si
     tine ~4,8 s.

- **2026-12-04, dupa-amiaza — meniul nou e in aplicatie.** `meniu.slint`
  refacut pe cele trei zone: lista compacta la stanga (randul ales se
  desfasoara cu descrierea si butonul `Deschide`), marca ancorata sus in banda
  din dreapta, previzualizarea dedesubt intr-o rama in raportul 1440x900.
  Latimile in `min`/`max`, probat la 1440x900 si 1024x768 (`captura_meniu`).

  **Previzualizarea e un PNG randat din acelasi editor**, nu ecranul desenat
  viu, si asta a fost singura decizie de implementare: Slint nu are scalare
  pentru o componenta oarecare, iar aplicatia nu poate porni a doua platforma
  (`MinimalSoftwareWindow` cere `set_platform`, care se cheama o data) ca sa
  randeze singura ecranul intr-un `SharedPixelBuffer`. Deci imaginea se face
  cu `unelte/previzualizare-meniu.sh`, din acelasi `captura`, si se
  commiteaza — exact varianta de rezerva scrisa in decizie.

  **Pretul, scris aici ca sa nu se uite:** imaginea se invecheste. Se
  regenereaza in acelasi commit cu orice schimbare a editorului; nimic nu
  verifica asta automat inca. O verificare in poarta ar insemna randarea
  editorului la fiecare rulare.

  **Ce a iesit altfel:** la 1024x768 lista de 248 px taia titlurile
  („Comparare…"). Minimul a urcat la 320 px, cifra probata, nu ghicita.

- **2026-12-04, dupa-amiaza — animatiile ambientale.** Mihai, dupa ce a vazut
  meniul in aplicatie: „nu mai sunt animatiile, vreau si animatiile". Intrarea
  era intacta; ce lipsea era ambientul din macheta. Decizia si pretul: in
  `JURNAL.md`.

  Praful si steaua sunt imagini facute o data in Rust; ecranul le muta.
  Haloul sferei respira (5,2 s), randurile listei se aprind pe rand
  (260 ms + 110 ms pe rand) cand se iese din intrare.

  **Ce a iesit altfel:** (1) prima stea trecea pe diagonala peste
  previzualizare si arata ca o zgarietura pe cod, nu ca o stea — a fost mutata
  in banda marcii si culcata. (2) Nu se vedea in film: la 17 s, un film de
  20 s o rata intre cadre, de-aia perioada a devenit proprietate
  (`stea-la`), iar capturile o cer la 3 s. (3) Primul test de cusatura al
  prafului **nu a cazut** cand am scos adunarea ciclica: masura densitatea pe
  coloanele de la margini, cu o toleranta care ierta orice. A fost inlocuit cu
  unul pe `Panza::aduna_ciclic`, vazut cazand.

- **2026-12-04 — meniul se regandeste: lista pe stanga, ecranul pe dreapta.**
  Mihai, dupa ce a vazut meniul aprobat: nu se vede ce se deschide. Macheta
  noua e in `cercetare/machete/meniu-previzualizare/`, decizia in `JURNAL.md`.

  Trei zone: lista compacta pe toata inaltimea la stanga; marca ancorata sus in
  banda din dreapta; dedesubt previzualizarea, care e **chiar ecranul de
  comparare**, randat intreg si micsorat, cu praful stelar peste el. S-a ales
  zona cu zona, din cate cinci variante puse alaturi (lista: „compacta";
  marca: lockup centrat, dar ancorat sus; previzualizare: ecranul insusi).

  **Previzualizarea nu e o schita.** O a doua macheta a aceluiasi ecran
  divergeaza de el si nimeni nu observa. Pentru Slint inseamna ca ecranul de
  comparare trebuie sa se poata desena la scara, intr-un dreptunghi dat.

  **Redimensionarea intra in macheta, nu dupa.** Fereastra nu are latime fixa:
  lista `flex: 0 1 360px` intre 248 si 430, fara `flex-wrap`, banda marcii in
  `clamp`, iar previzualizarea se rescaleaza la fiecare redimensionare.
  Probat la 1440x900 si 1024x768.

  **Marca devine una singura**, folosita si in bara ecranelor de lucru in locul
  lui `g.motion`, si isi ia culorile din tema (pe luminos gradientul alb al
  numelui era invizibil — l-am vazut disparand in verificare).

  **Ce a iesit altfel:** am pornit refacand ecranul de comparare dupa o
  macheta veche, fiindca sesiunea era pe `claude/clever-cerf-hjk2qh`, cu trei
  commit-uri in urma fata de `claude/admiring-mccarthy-o6s86e`. Mihai a trimis
  o captura a aplicatiei de azi si asa s-a vazut. Pasul 0 din `CLAUDE.md`
  exista exact pentru asta si nu l-am facut. Branch-ul a fost adus la zi
  (`merge --ff-only`) inainte de commit.

  Ecranul din macheta e refacut dupa `rust/fereastra/ui/editor.slint`, cu
  cotele reale (rand 22 px, jgheab 44 px, bara de sus 56, cea de jos 26) si cu
  **ambele palete din `jetoane.rs`** ca jetoane, nu culori scrise de mana.

- **2026-11-28, seara — intrarea.** „Du-o pana la capat". Intrarea e gata:
  marca mare in mijloc, bara cu pasii adevarati de pornire si durata
  fiecaruia, apoi aceeasi marca pleaca spre locul ei din meniu si randurile
  se aprind. Orice tasta sau clic sare peste.

  **Abatere de la plan, cu motiv.** Criteriul cerea un ecran nou, `pornire`.
  L-am facut stare a ecranului de meniu (`intrare`), fiindca doua ecrane din
  shell nu pot decat sa se stinga unul in altul: marca ar fi disparut din
  mijloc si ar fi aparut, alta, in dreapta. Asa e acelasi obiect, si se muta
  (`animate x, y, marime`, 620 ms) — exact ce arata macheta.

  **Pasii sunt adevarati.** Se masoara la pornire (jurnal, sesiuni, module,
  configurare, interfata) si se arata cu durata lor, cate unul la 190 ms.
  Daca pornirea tine 12 ms, atat scrie: nu exista bara umflata ca sa para
  ca se intampla ceva.

  **Ce a iesit altfel:** capturile prindeau animatia la inceput. Intr-un
  harness fara bucla de evenimente, ceasul animatiilor nu bate singur —
  `slint::platform::update_timers_and_animations()` trebuie chemat de mana
  intre cadre. Pana atunci, `captura_meniu` arata marca inca in mijloc pe
  ecranul de meniu.

- **2026-11-28, mai tarziu — meniul merge.** Mihai: „termina ce e de
  terminat si fa-mi main-ul". Etapa 33 s-a inchis (vezi acolo de ce), etapa
  asta a pornit.

  **Masuratoarea, intai** (`cargo run --release -p gmotion-fereastra
  --example masura_cer`, meniul la 1920x1080, randare software):

  | varianta | mediu | p95 | maxim |
  |---|---|---|---|
  | fara cer | 2,0 ms | 2,3 | 2,4 |
  | cer ca imagine | 4,7 ms | 5,3 | 5,6 |
  | cer refacut la fiecare cadru | 8,8 ms | 11,9 | 14,1 |

  Deci cerul ca imagine costa **+2,7 ms pe cadru**, si se plateste doar cand
  se schimba ceva pe ecran (meniul nu se deruleaza si nu se reda in repaus).
  Facerea imaginii tine ~50 ms, o data per marime de fereastra. Un cer care
  se misca ar costa de trei ori mai mult; nu intra.

  **Sfera:** nici cadre pregenerate, nici rasterizare pe cadru, ci a treia
  cale — desenata in pixeli in Rust **o singura data**, intr-un
  `SharedPixelBuffer` (`fereastra::cer`). Fara dependinta noua, fara nimic
  in binar, si se poate lega mai tarziu de date (fisura e deja parametru).

  **Ce s-a facut:** ecranele `meniu` si `curand` (numerele 4 si 5 in shell),
  categoriile din `Registru` prin `app::meniu`, textele in romana si
  engleza, tastele cu teste headless, paleta `Spatiu` care nu asculta de
  comutatorul de tema, si `captura_meniu` pentru capturile de langa macheta.
  Poarta verde, inclusiv wasm32 si windows-msvc (tintele au fost instalate
  in container).

  **Ce a iesit altfel:** testul `generatorul_gaseste_declaratiile_fiecarui_ecran`
  cerea peste 10 declaratii pe ecran. Meniul are 9, „in curand" 7. Pragul era
  arbitrar si masura altceva decat intentia lui; l-am coborat la 5, cu motivul
  scris langa el.

- **2026-11-28** Criteriile scrise, etapa inca nepornita (33 e activa).
  Machetele si prototipul rulabil sunt gata si
  aprobate; nu s-a atins inca niciun fisier din `rust/`. Presupunerea cu care
  s-au scris criteriile: „tema spatiala" inseamna taietura din `JURNAL.md`
  (spatial pe pornire si meniu, sculptat pe ecranele de lucru). Daca Mihai
  vrea spatial si pe ecranele de lucru, criteriile de mai sus se rescriu
  inainte de a incepe, si se masoara intai derularea listei peste cer.

- **2026-12-05, seara — portarea machetei zonelor in aplicatie (pasii 1-5).**
  Cinci commit-uri: bara laterala in shell, sfera barii ca indicator de
  conexiune cu marca intreaga in cap, intrarea in trei timpi pe fundal de
  panglici, scoaterea antetului propriu al ecranelor de lucru, si compararea
  offline prin modul si din `cli`. Poarta verde la fiecare.

  **Ce a iesit altfel decat planul:**

  1. **Un `if` nu se vede intr-o componenta care mosteneste un layout.**
     `Marca inherits HorizontalLayout` desena doar sfera; paranteze, glifa si
     cuvant lipseau fara nicio eroare. S-a facut `Rectangle` cu layout
     inauntru. Masurat cu PIL pe captura, nu ghicit.
  2. **Panglicile aproape invizibile** la prima randare: macheta le deseneaza
     pe fond curat, aici cad peste cerul cu stele. Alpha x1.6, fara impartirea
     la doi.
  3. **Ecranele de lucru nu mai au antet deloc.** Nu era in plan ca o
     consecinta: scotand marca si bazele din antet, tema si limba au ramas
     fara loc, si au trecut in bara, pe shell. Trei teste de clic care cautau
     butoane la coordonate scrise de mana au cazut si cauta acum.
  4. **Compararea offline era in spatele unui buton.** Isi facea singura
     obiectele in `app`, deci `cli` n-avea cum s-o ruleze (CLAUDE.md §3).
     Drumul comun a urcat in `modul::compara_texte`; `gmotion compara-texte`
     intra pe acelasi.
  5. **Citirea unui `.sql` a urcat in platforma.** Fereastra si `cli` citesc
     acelasi fisier, deci trebuie sa-l citeasca la fel; `read_to_string`
     cadea pe UTF-16, cum salveaza SSMS pe „Unicode". `GM-PLAT-016/017`.
  6. **Zona offline nu e un ecran.** Panoul sta peste conectare, deci
     `deschide_id` o refuza ca pe ajutor. Macheta o deseneaza ca ecran
     propriu — diferenta de cerut lui Mihai inainte de bifa.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**Etapa 34 (inchisa 2026-12-05), ce era aici inainte** — intrebarile 2-3 de
mai jos raman deschise pentru Mihai:


**„Da"-ul lui Mihai pe perechile captura-macheta.** E singurul lucru care mai
tine etapa 34 deschisa. Capturile din aplicatie sunt in
`cercetare/machete/zone/aplicatie/`, la 1440x900, cu tabelul perechilor si
cele trei diferente fata de macheta in README-ul de acolo.

Meniul de pe tot ecranul nu mai exista. Navigarea e o bara laterala
permanenta cu zone (lata 252 px / stransa 64 px / deschisa peste continut),
pusa o singura data in shell (`rust/fereastra/build_shell.rs`); marca si
sfera-indicator de conexiune stau in capul ei, tema si limba in josul ei.
Ecranele de lucru n-au antet propriu.

**Ce astept de la tine:**

1. perechile captura-macheta, una cate una: „da" sau ce difera;
2. **compararea offline** — macheta o deseneaza ca ecran al ei, in aplicatie
   e un panou peste conectare. Ramane asa, sau o facem ecran?
3. intrarea in trei timpi: e ce voiai? (pe 2026-12-04 spuneai ca „nu face ce
   trebuie", dar nu stiam ce anume).

**Pasul 5 e intreg:** text lipit, fisier `.sql` (si UTF-16 cu BOM, cum
salveaza SSMS) si instantaneu `.json`, din fereastra si din `cli`
(`gmotion compara-texte --before A.sql --after B.sql`, cu `--detalii` si
`--json`). Citirea fisierului sta in `platforma::fisiere`, ca amandoua
drumurile sa citeasca la fel. Fiecare parte are
doua surse langa eticheta ei: „Fisier .sql" si „Instantaneu .json" (din
instantaneu se alege un obiect dintr-o lista). In `cli`:
`--before fisier.json --before-obiect BAZA:schema.nume`.

**De probat pe Windows** (nu se poate aici, container fara ecran):
tragerea unui fisier peste fereastra. Comanda:

```
unelte\porneste.bat
```

Deschide „Comparare offline" din bara, trage un `.sql` peste jumatatea
stanga, apoi un `.json` peste jumatatea dreapta. Astept: primul intra ca
text in Before, al doilea deschide lista de obiecte si cel ales intra in
After. Daca nu se intampla nimic la tragere, spune-mi — atunci winit nu
trimite evenimentul si se scoate butonul din planuri.

**Capcana activa (platita azi):** in Slint, **un `if` nu se vede intr-o
componenta care mosteneste un layout** (`inherits HorizontalLayout`). Nicio
eroare, nicio avertizare: copiii conditionati pur si simplu lipsesc. `Marca`
desena doar sfera din acest motiv. Componenta se face `Rectangle` cu layout
inauntru.

**A doua capcana:** ce arata bine in macheta cade peste alt fundal in
aplicatie. Panglicile, calculate cu aceleasi formule, erau aproape invizibile
peste cerul cu stele (macheta le deseneaza pe fond curat). Te uiti la
captura, nu la cod.

### Meniul de pe tot ecranul (anulat 2026-12-05)

**2026-12-04, seara, etapa 34 — meniul s-a facut mic, iar categoriile au
ramas la indemana.** Macheta cu previzualizare (`cercetare/machete/
meniu-previzualizare/`) **e abandonata**; decizia noua e in `JURNAL.md`.

Meniul e acum o singura coloana ingusta pe mijloc (330-430 px): marca sus cu
animatia ei, tagline mono dedesubt, apoi categoriile. Aspectul e de unealta,
nu de pagina (Mihai: „sa aduca mai mult a zona de IT, ERP, SQL"): colturi de
3 px, dunga de accent in stanga randului ales ca in jgheabul unui editor,
titluri si insigne in mono, descrierea scrisa ca un comentariu `--`, antet de
panou `MODULE ──── [4]`. Clicul pe rand **alege**; deschide doar butonul
„Deschide" sau Enter pe randul ales — trecerea cu mouse-ul nu mai porneste
nimic. Previzualizarea, PNG-ul randat si `unelte/previzualizare-meniu.sh` au
fost sterse.

Pe ecranele de lucru e o **bara laterala** ingusta cu aceleasi categorii (ca
in Opera), cu marca sus care duce inapoi in meniu. E pusa **o singura data, in
shell** (`rust/fereastra/build_shell.rs`), care si ingusteaza ecranele cu
`bara-lat` si o ascunde pe meniu si pe „in curand"
(`ULTIMUL_ECRAN_DE_LUCRU`). `BaraLaterala` e in `comune.slint`, langa
`CategorieMeniuUi`, mutata acolo fiindca o folosesc si meniul si bara.

**Animatiile ambientale sunt in meniu** (cerute de Mihai pe 2026-12-04):
praful care deriva (un tur in 150 s), haloul sferei care respira (5,2 s),
steaua cazatoare (o traversare la 17 s, prin banda marcii), si randurile
listei care se aprind pe rand cand se iese din intrare. **Toate exista numai
cat meniul e pe ecran**: ecranul are `in property <bool> activ`, legat de
generatorul shell-ului, fiindca o legatura la `animation-tick()` cere cadre
continuu, pe orice ecran. Regula, pentru orice animatie continua de aici
inainte: sub `activ`, altfel aplicatia deseneaza non-stop si pe RDP.

Se probeaza cu `cargo run --release -p gmotion-app --example captura_meniu --
<dir> --film 10`: cate un cadru la 500 ms. O captura singura nu spune nimic
despre o animatie. Steaua are perioada ca proprietate (`stea-la`), fiindca
filmul scurt o rateaza la 17 s.

**Urmatorul pas concret:** „da"-ul lui Mihai pe meniul mic si pe bara
laterala (capturi noi, la 1440x900 si 1024x768). Apoi: marca unica si in
antetul ecranelor de lucru (acolo e inca `g.motion`), cu culorile din tema.

**Ce astept de la tine:** parerea pe meniul mic si pe bara laterala, si pe
intrare: Mihai spune ca „nu face ce trebuie" si ca nu-i prea place, dar nu
stiu inca ce anume sa schimb la ea.

**Capcana, platita o data azi:** sesiunea a pornit pe `claude/clever-cerf-hjk2qh`,
cu trei commit-uri in urma, si am lucrat o vreme dupa o macheta veche a
ecranului de comparare. Pasul 0 din `CLAUDE.md` (`unelte/ultima-versiune.sh`)
exista exact pentru asta.

---


**2026-11-28, etapa 34 — tema spatiala. Codul e gata; ramane „da"-ul tau.**
Etapa 33 s-a inchis (cele doua probe de Windows raman mai jos, nebifate), si
34 e acum ACTIVA. Mihai a
aprobat: pornirea si meniul pe tema spatiala (cer cu praf stelar, sfera
hexagonala taiata in diagonala pe post de litera „o"), iar de la conectare
incolo materialul sculptat de azi. Machetele si prototipul rulabil sunt in
`cercetare/machete/tema-spatiala/`; decizia, cu alternativele cantarite, in
`JURNAL.md` la 2026-11-28; criteriile, in `etape/34-tema-spatiala.md`.

**Primul pas al etapei e o masuratoare, nu cod de desen:** `masura_ui` da
costul pe cadru al cerului in trei variante (imagine coapta statica, imagine
coapta cu deriva, desenat integral), si cifra decide varianta. Al doilea
lucru nedecis e sfera: cadre pregenerate (ieftin, fara mouse) sau
rasterizare in Rust intr-un `SharedPixelBuffer` (cu mouse, dependinta noua).

**Ce exista acum in aplicatie** (`cargo run -p gmotion-app`, sau
`unelte/porneste.sh`):

- aplicatia porneste cu **intrarea**: marca mare in mijloc, bara cu pasii
  adevarati de pornire si durata fiecaruia (masurati, nu inventati). Orice
  tasta sau clic sare peste. La final, aceeasi marca se muta spre dreapta si
  apare **meniul**: patru directii stanga, marca pe cer dreapta. `1`-`4` si sagetile aleg, Enter deschide, Esc inchide.
- „Comparare obiecte" duce in conectare, ca pana acum. Celelalte trei isi
  deschid **ecranul lor** „in curand", cu explicatia a ce vor face; Esc sau
  butonul „Meniu" intorc.
- `gmotion-ui --fara-meniu` porneste direct in conectare.
- cerul si sfera se deseneaza in pixeli in `fereastra::cer`, o data per
  marime de fereastra. Capturile: `cargo run --release -p gmotion-app
  --example captura_meniu -- <director>`.
- meniul **nu asculta de comutatorul de tema** (ar fi alb pe alb pe cer);
  de la conectare incolo, comutatorul face ce facea.

**Masurat** (`--example masura_cer`, 1920x1080, randare software): cerul ca
imagine costa +2,7 ms pe cadru fata de un fond plin, si doar cand se schimba
ceva pe ecran. Cifrele intregi sunt in `JURNAL.md`.

**Urmatorul pas concret: „da"-ul lui Mihai pe capturi.** E singurul criteriu
nebifat al etapei 34. Capturile aplicatiei sunt in
`cercetare/machete/tema-spatiala/aplicatie-*.png` (intrare, meniu, „in
curand", si meniul cu tema pe luminos), la 1440x900, langa machetele HTML la
aceeasi rezolutie. Daca ceva nu seamana cu macheta, se spune inainte, nu se
explica dupa.

Dupa bifa, ce urmeaza din foaia de idei (`schite-sfera.html`): sfera din
antetul ecranelor de lucru, cu fisura legata de cate obiecte difera.

**2026-11-27, aspectul, in continuare valabil pe ecranele de lucru.** Fara
fundal decorativ acolo. Stilul e „sculptat": tot ecranul e un singur
material, iar zonele de continut sunt sapate in el, cu umbra interioara egala
pe toate laturile (`Zona` / `Card` in `comune.slint`). De la Mihai: „da" pe
capturi in aplicatia lui. Materialul vechi cu unde ramane in
`cercetare/fundal-unde/`; ecranul de pornire se face acum din macheta
spatiala, nu din el.

**2026-11-25, etapa 33 — de probat de Mihai pe Windows**
(`unelte\porneste.bat --fps`, baza reala de ~12.000):

1. Deschide un obiect. In Object Explorer (stanga) da un clic pe alt obiect:
   randul se alege, nu se deschide; apar „Deschide" si „+ Tab nou". „+ Tab
   nou" il deschide in tab nou, iar tabul de dinainte ramane. Dublu clic =
   tab nou. Acelasi obiect inca o data: se activeaza tabul lui, nu apare al
   doilea.
2. In lista: „+" langa „Deschide" pe fiecare rand (pe ecrane inguste doar
   „+ Tab nou" din panou). Inchide aplicatia si reporneste: taburile, ordinea
   lor si tabul activ revin.
3. Side-by-side: deruleaza la mijloc, transpune un bloc (sageata), Aplica,
   Ctrl+Z, trage un bloc: vederea nu mai sare in capul paginii.
4. Lasa aplicatia 30 s fara sa atingi nimic (fara focus in vreun camp de
   text): in jurnal nu trebuie sa apara nicio linie `gmotion::cadre`. Cand
   lucrezi, linia spune `cadre`, `p99_ms`, `peste_16_7`, `cel_mai_lung_ms`.
   Trimite-mi jurnalul: cifrele `peste_16_7` la clic in Object Explorer, pe
   taburi si la Ctrl+W decid daca mai e nevoie de lucru pe desenarea
   editorului.
5. „Cauta servere": 15 servere intr-o lista de 5 randuri, cu derulare;
   scrie in camp si lista se filtreaza.
6. Compara de doua ori la rand: daca a doua citire revine la ~9 / ~6 s,
   incetinirea era cache-ul serverului (codul de citire n-a mai fost atins).
7. A2: mutarea intre monitoare, fara inghetare.
8. Cadrele, cu placa video: acelasi flux (deschidere, clicuri in Object
   Explorer, taburi, inchiderea ultimului tab) o data cu
   `unelte\porneste.bat --fps` si o data cu `unelte\porneste.bat --fps --gpu`.
   In jurnal: `desenez pe placa video` (sau `placa video nu porneste`), si
   `peste_16_7` pe fiecare. Trimite-mi ambele jurnale: ele decid daca `--gpu`
   devine implicit.


**2026-11-25, etapa 32 — de probat de Mihai pe Windows** (`unelte\porneste.bat`,
pe baza reala de ~12.000 de obiecte; cu monitorul de cadre:
`unelte\porneste.bat --fps`):

1. Conectare: panourile se cheama **Before** / **After**; hover pe titlu
   spune care e starea de dinainte si care cea de dupa. La fel pe eticheta
   din antet (lista, editor, deploy) si pe capetele panourilor din editor.
2. Compara → lista: Modificate, Similar crescator; **panoul de detalii e
   deschis** pe primul obiect si ramane deschis (clic pe alt rand il muta).
   Clic pe bifa „Revizuit" sau pe cercul „Deploy" din lista: doar selecteaza
   randul. „Reset filter" (dupa ce schimbi filtre) readuce Modificate /
   Similar crescator, cu numarul actualizat.
3. Impactul: cerc verde / triunghi chihlimbar / octogon rosu; hover pe capul
   coloanelor Impact, Revizuit, Deploy = legenda. Meniul „Any operation" are
   toate optiunile in cadru.
4. Panoul: codul are restul inaltimii; „Used by" / „Uses" sunt file, lista
   aleasa intreaga (cinci randuri, bara de derulare, nume rupte, nu taiate).
5. Editor: „Wrap lines ✓" de la inceput; „editable" → textul e la fel de
   clar ca la vizualizare (fara dublura); „Actions → Check on the server" pe
   un text gresit: eroarea, linia si mesajul intr-o banda **sub** cod, care
   nu acopera nimic; jurnalul scrie `cod_valid=false` cu eroarea.
6. Trage un bloc din Before intr-un loc ales de tine: banda chihlimbar spune
   ca e pus altundeva si ca Ctrl+Z il ia inapoi. Bara groasa din stanga =
   diferenta curenta (hover), nu mai e rosie pe liniile identice.
7. × (mesaje, taburi, planul de deploy): hover = fundal, apasat = mai inchis.
8. Derulare rapida pe lista si in editor cu `--fps`: cifra din monitor
   (cadre/s, cel mai lung cadru). In jurnal, cautam `redesenare lenta` si
   `comanda lenta`: nu trebuie sa apara. Bifa „Revizuit" de 20 de ori
   repede: o singura linie `sesiune salvata`, dupa ~1 s. Trimite-mi
   fisierul de jurnal (Ajutor → Despre arata calea).
9. A2 din etapa 31, neschimbat: mutarea intre monitoare, fara inghetare.

**2026-11-25, etapa 31 — de probat de Mihai pe Windows** (`unelte\porneste.bat`):

1. Porneste: fereastra apare pe monitorul cu cursorul, centrata, intreaga.
   Inchide-o pe al doilea monitor si reporneste: trebuie sa revina acolo.
2. Muta fereastra intre monitoare (cu mariri diferite) de 10 ori, si pe
   conectare, si pe lista, si in editor: nu ingheata. Daca ingheata, in
   jurnal trebuie sa apara `interfata nu raspunde ... dupa=...`: trimite-mi
   fisierul.
3. Conectare: lupa (fara suprapunere, puncte care pulseaza cat cauta),
   „Adu bazele de date" pe ambele parti, bara de derulare vizibila, eticheta
   cu baza aleasa langa Martor / Modificata, o singura sesiune + „Toate
   sesiunile".
4. Compara: totul acoperit, cu etapele si durata lor; la final lista apare in
   aceeasi fereastra, fara inchis / redeschis.
5. Lista: Modificate, Similar crescator; „Deschide" pe rand (dublu clic nu mai
   deschide); nume fara `dbo.`, taiat pe mijloc, intreg la hover; Tip scurt;
   data fara ora; Impact / Deploy ca semne, cu explicatia la hover.
6. Panoul de detalii: Linii (+ − ~ ⇅, cu hover), Foloseste / Folosit de ca
   text de copiat (clic nu mai sare nicaieri), jos doar diferentele.
7. Jurnalul de pe conectare: fara server / baza / utilizator, fara fiecare
   clic, certificatul o singura data.


**2026-11-25, dupa prima rulare a portii pe masina lui Mihai.** Instalarea
locala (clona noua, `rustup component add rustfmt clippy`) a scos trei lucruri
pe care containerul nu le putea vedea, toate reparate in aceeasi zi: poarta de
pe Windows isi rescria fixture-ul in loc sa-l compare, doua teste de `cli`
citeau sesiunea criptata ca text, si doua lint-uri de clippy 1.100. Vezi
„Capcane active". **Probat:** pe masina lui Mihai poarta iese acum POARTA VERDE, cu
amandoua fixture-urile „neschimbat". Verificarea noua s-a vazut cazand pe date
adevarate, nu pe o stricare artificiala: a dat ROSIE intai pe fixture-ul JS
(autocrlf), apoi pe cel Python (modul text din Python), si a trecut pe verde
abia dupa ce cauza a fost reparata — de fiecare data cu mesajul „regenerarea ar
schimba ...".

Cine mai are o clona facuta inainte de `.gitattributes` o renormalizeaza o
data, altfel fixture-urile ii rama cu CRLF pe disc:

```
git rm -r --cached .
git reset --hard
```

**2026-11-25, de la tine (Mihai), pe etapa 30 (motorul):**

1. **Vorba din pastila blocului mutat**: „MUTAT, din Martor" /
   „MUTAT, in Modificata". Daca vrei altceva, sau vrei si o culoare proprie
   (atunci e macheta noua), spune.
2. **Comentariile in deploy.** Un obiect care difera doar intr-un comentariu
   intra acum in plan. E ce vrei, sau il filtram la plan?
3. **Coloana „Schimbat" in lista** din fereastra: o vrei? Daca da, e macheta
   noua, pe care o desenez si o pui langa captura.
4. De probat, cand ajungi la o baza reala: un obiect cu instructiuni
   reordonate trebuie sa arate „N mutate" in lista, iar in editor blocul mutat
   pe amandoua partile. Pe Linux am probat-o doar pe instantanee.

**Tot ce urmeaza mai jos a ramas de la etapa 29 si inainte, neschimbat.**

**2026-11-24, de la tine (Mihai), ca sa se poata incheia etapa 29:**

1. **Capturile noi**, pereche cu macheta: `cercetare/capturi/lista-*.png`,
   `editor-*.png` (refacute azi) si cele la 1024x768. Intrebarea concreta:
   la 1024, lista ascunde pe rand coloanele secundare („Ultima modificare",
   „Impact", „Folosit de"...) ca sa incapa numele obiectului. E bine asa, sau
   preferi sa ramana toate coloanele si lista sa se deruleze pe orizontala?
2. **Proba de SQL pentru F-D7** (mai jos, neschimbata). Pana la ea,
   scripturile impartite in mai multe fisiere spun in antet ca oprirea dupa
   un obiect cazut tine doar pana la capatul fisierului, si cer `sqlcmd -b`.
3. **Proba noua, D-17 din audit**: „Verifica pe server" promite ca nu are
   efecte, dar un text final care contine `SET NOEXEC OFF;` ar putea anula
   garda. Pe o baza de test:

```sql
SET NOEXEC ON;
GO
CREATE TABLE dbo.gmotion_proba_noexec (x INT);
SET NOEXEC OFF;
CREATE TABLE dbo.gmotion_proba_noexec2 (x INT);
GO
SET NOEXEC OFF;
SELECT name FROM sys.tables WHERE name LIKE 'gmotion_proba_noexec%';
```

Daca apare `gmotion_proba_noexec2`, `verifica_cod` trebuie sa refuze textele
care contin `NOEXEC` / `PARSEONLY` inainte de a le trimite.

**Ramase, cu motiv** (din auditul 2026-11-23, dupa remediere): configurarea
si stergerea jurnalului de sesiune se pot face doar din fereastra, nu si din
`cli` (CLAUDE.md §3 le-ar vrea in amandoua — e o decizie, nu o scapare);
paleta de comenzi Ctrl+K si banda de mediu DEV/TEST/PROD din
`cercetare/design-aprobat.md` nu exista inca; bula hartii acopera patratele
de langa ea.


**2026-11-22, etapele 27-28, de probat de Mihai pe un server:** compararea
cu tabele (interogarea pe `sys.tables` / `sys.columns` e noua): tabelele apar
in lista, filtrul „Tabele", in editor coloanele diferite. Si filtrele pe data
(`create_date` e citita acum). **De decis:** coloana „Linii" numara pe
instructiune (un tabel cu o coloana lipsa arata `+6 −5`); vrei numarare pe
linii, pentru toate obiectele?

**2026-11-22, etapa 26, de probat de Mihai pe un SQL Server (baza de test):**
in editor, pe un obiect, „Actiuni -> Verifica pe server". (1) Fara nicio
schimbare: trebuie verde, „serverul accepta textul final". (2) Cu un text
stricat (Ctrl+E, sterge un `END`, Salveaza): trebuie rosu, cu linia. (3) Cu o
coloana inexistenta dintr-o tabela care exista (`SELECT coloana_care_nu_exista
FROM dbo.TabelaReala`): imi trebuie daca iese rosu (NOEXEC compileaza corpul)
sau verde. Din linie de comanda, acelasi lucru: `gmotion editare --server ...
--referinta ... --baza ... --obiect ... --pe-server`. Nimic nu se creeaza pe
server; daca totusi obiectul apare modificat, opreste si spune-mi.

**2026-11-22:** locul de inserare e acum o banda rosie mica pe primul rand
al golului (ales de Mihai, capturile in `cercetare/machete/inserare-propunere/`).

**2026-11-22, etapa 25, de vazut si probat de Mihai:**

1. Capturile din `cercetare/machete/etapa-25/` (lista in recomparare cu
   coloana „Ultima modificare", „Despre", editarea colorata): „da" sau ce
   schimb.
2. Pe Windows: „Deschide un instantaneu" -> „Alege fisierul…"; la deploy,
   „Alege folderul…" si „Deschide folderul" dupa scriere. Dialogul nativ nu
   se poate proba pe Linux.
3. Pe un server real: coloana „Ultima modificare" vine din
   `sys.objects.modify_date` (interogarea e noua, neprobata pe SQL Server).
4. In editare (`e`): scrisul, selectia si cursorul raman normale, iar
   culorile urmeaza textul fara intarziere.

**2026-11-22, de probat de Mihai pe Windows** (etapa 24, nimic din asta nu se
poate vedea pe Linux):

1. **Proba de SQL pentru F-D7** (mai jos, neschimbata). Garda e deja in
   scripturi; proba spune daca chiar opreste. Apoi, pe o baza de test, un
   deploy cu un obiect stricat la mijloc: scriptul trebuie sa se opreasca cu
   „GMotion: <obiect> a cazut; restul scriptului nu se mai executa."
2. In `gmotion-ui`: un obiect doar in Martor se deschide cu Enter (tot codul
   verde); „Anuleaza" in timpul unei comparari lungi elibereaza procesorul;
   o recomparare pe o baza oprita spune pe lista ca a esuat si lasa lista.

Candidatii pentru etapa urmatoare (alege Mihai): evidentierea de sintaxa in
timp ce scrii; deciziile vechi (selectorul de fisiere, `DROP` la deploy,
„Ruleaza" din aplicatie); proba pe Windows vechi.

**Capcana noua:** `target` creste repede peste discul sesiunii (35 GB). Pe
Linux, poarta se ruleaza cu `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0`; un „Bus error" la linker inseamna disc plin.

**2026-11-23, audit independent: `cercetare/audit-qa-2026-11-23.md` (nota
6/10 la pornire), remediat in aceeasi zi** — vezi „Verdicte" la final.
**Urmatorul pas:** un audit nou, independent, pe codul de acum, ca sa existe
o nota masurata; apoi probele pe SQL Server de mai jos si deciziile lui Mihai.

**2026-11-22/23, audit nou: `cercetare/audit-qa-2026-11-22.md` (nota 6/10
la pornire).** Mihai: varianta 2 la C2, apoi „rezolva toate problemele".
Facute: toate criticele si marile (A1-A3, B1-B4), toate mediile (C1-C12) si
aproape tot din D si din itemii vechi — vezi „Verdicte" si „Ramase, cu
motiv" la finalul auditului. **Urmatorul pas:** raspunsurile lui Mihai la
deciziile de mai jos, apoi „da"-ul pe capturile etapei 23.

**Decizii de la Mihai** (blocheaza doar punctele lor): PageUp/PageDown in
editor (obiect sau derulare); `a=1` / `a = 1` sa fie identice (divergenta
noua fata de v3.4); schimbarile de aspect din V5/V11/V14/V17 si F-A9
(obiect dintr-o singura parte in editor), care cer macheta.

**De probat de Mihai pe SQL Server real** (C11, F-B2, F-B3, F-B6, scrise
fara server): cu un utilizator fara `VIEW DEFINITION` pe o baza si fara
`VIEW SERVER STATE`:

```
gmotion testeaza --server SRV --utilizator u_limitat --parola-stdin
gmotion baze --server SRV --utilizator u_limitat --parola-stdin
gmotion compara --server SRV --utilizator u_limitat --parola-stdin --referinta Martor
```

Astept: `testeaza` merge (fara eroare pe `dm_os_sys_info`); `baze` nu
listeaza bazele fara acces; `compara` se opreste cu `GM-DB-012` si numele
primelor obiecte, nu le arata „criptate". Imi trebuie iesirea celor trei.

**2026-11-21, de probat de Mihai:** segmentarea nu mai lipeste `BEGIN` /
`END` de vecini (vezi `JURNAL.md`). In `gmotion-ui`, pe
`uspMnfg_WizOnJobLevelBeforeSave` (`CharismaERP_CEAAS` -> `CharismaERP_GetsBet_Copy`):
antetul trebuie sa fie acum „egal", iar `BEGIN`-ul si corpul diferente
separate; „Aplica" pe oricare nu mai strica obiectul. Si pe cateva proceduri
reale cu `IF ... BEGIN ... END`: o instructiune adaugata la capatul unui
`BEGIN` trebuie sa fie o diferenta singura, fara `END`-ul.


**Proba pe Windows vechi (cerut de Mihai, 2026-11-20), in asteptare.** Din
Rust 1.78 executabilul obisnuit cere Windows 10 / Server 2016+; `JURNAL.md`
(„tinta e si un Server 2012 curat") e deci depasit pana la proba. Varianta
`x86_64-win7-windows-*` (nightly, `-Z build-std`) compileaza tot workspace-ul
fara schimbari. Importurile, verificate pe build-ul GNU facut aici:
`gmotion.exe` n-are nimic peste Windows 7; `gmotion-ui.exe` cere
`combase.dll` si `api-ms-win-core-winrt-error` (Windows 8+, din `windows-core`,
adus de `fontique` / Slint), deci fereastra nu porneste pe 2008 R2. Mihai
construieste cu `unelte\construieste-win7.bat` si ruleaza pe server
`gmotion.exe --help`, `gmotion.exe compara ...`, `gmotion-ui.exe
--previzualizare`; imi trebuie versiunea de Windows si ce se intampla la
fiecare. Dupa proba: etapa cu scriptul in poarta si verificarea importurilor.

De cerut pe Windows, cand are timp: cat dureaza deschiderea listei dupa
comparare pe baza lui (dependentele se calculeaza acum acolo); tragerea unui
bloc se simte natural; previzualizarea la hover apare fara intarziere.

**Tot pe „da"-ul lui Mihai, mai vechi:** capturile hartii
(`cercetare/capturi/harta-*.png`) si perechile conectarii
(`cercetare/machete/conectare-noua/capturi/pereche-*.png`).

Fara etapa inca: evidentierea de sintaxa **in timp ce scrii** in editare
(`cercetare/lipsuri-portare.md`). De probat intai daca se poate in Slint
(`TextInput` nu are culori pe bucati).

La pornire: `python3 -I unelte/harta-cod.py`, apoi cauti in `HARTA-COD.md`
si citesti doar intervalul (CLAUDE.md §0).

- **Platforma cu module:** deocamdata ramane un singur modul, „comparare
  obiecte" (`diff-obiecte`).

**Rulare pe Windows, de cerut lui Mihai cand are timp** (ce n-am putut proba
pe Linux):

```
gmotion-ui --previzualizare
gmotion-ui --tema luminos --previzualizare
```

si, pe un server real, o comparare cu **doua-trei baze bifate**. Ce vreau sa
stiu: (1) daca umbrele insulelor din editor se misca greu prin RDP (daca da,
se scot umbrele, nu insulele); (2) cat tine bara de progres pe bazele lui si
daca „Anuleaza" raspunde pe loc; (3) daca tragerea unui bloc peste panoul din
dreapta se simte natural sau e prea sensibila.

**Si o proba de SQL, pentru F-D7** (oprirea deploy-ului intre obiecte). Nu pot
afla pe Linux ce vede `@@ERROR` **dupa un `GO`**, iar fara asta n-am ce scrie
in script. Pe o baza de test, in SSMS sau `sqlcmd`:

```
CREATE OR ALTER PROCEDURE dbo.pTestEroare AS SELECT * FROM dbo.TabelaCareNuExista;
GO
IF @@ERROR <> 0 PRINT 'eroarea se vede dupa GO'; ELSE PRINT 'nu se vede';
GO
```

Imi trebuie exact ce tipareste al doilea batch. Daca iese „nu se vede",
oprirea intre obiecte se face altfel (`sqlcmd -b`, sau o variabila de
sesiune scrisa de fiecare batch), si atunci e o decizie, nu o reparatie.

Ramase deschise, documentate: performanta patratica pe obiecte uriase (se
vede si in editor: ~3,1 s pentru un obiect de 20.000 de linii, o singura data,
la deschidere), nume case-insensitive intre baze, divergentele Unicode fata de
JS (in afara de BOM), serverul in cheia sesiunii, nume rezervate Windows ca
nume de modul, dependentele prin SQL dinamic sau sinonime.

**Si o privire pe meniul nou** (`cargo run -p gmotion-app`, sau
`unelte\porneste.bat`): arata ca macheta? Capturile din container sunt in
`cercetare/machete/tema-spatiala/aplicatie-*.png`.

## Ce a iesit altfel decat planul

- **Meniul de pe tot ecranul a disparut.** Etapa s-a deschis pentru un meniu
  spatial cu patru directii; pe drum s-a micsorat, apoi Mihai a cerut zone
  intr-o bara laterala permanenta (`JURNAL.md`, 2026-12-05). Criteriile
  meniului au ramas in lista, marcate anulate, nu bifate.
- Intrarea a iesit o stare, nu un ecran, apoi a devenit intrarea in trei
  timpi pe panglici.
- Compararea offline (text, `.sql`, instantaneu) a intrat in etapa, desi nu
  era in planul initial: a venit cu macheta zonelor.
- Etapa s-a inchis pe „da"-ul global al lui Mihai (2026-12-05), nu pereche cu
  pereche; cele trei diferente fata de macheta sunt in
  `cercetare/machete/zone/aplicatie/README.md`.
