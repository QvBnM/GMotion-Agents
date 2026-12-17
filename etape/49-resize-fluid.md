# Etapa 49 — Redimensionarea fluida, si pe masini slabe

**Stare:** AMANATA
**Amanata:** asteapta proba lui Mihai pe Windows (resize, mutare, dublu-clic, jurnalul `randare="software"`); lucrul s-a mutat pe etapa 50 (echipa de PR-uri). O reporneste raspunsul lui.
**Branch:** claude/gmotion-ultima-2026-12-14
**Deschisa:** 2026-12-14 · **Incheiata:** —

## Scop

Mihai (2026-12-14, jurnal): la tragerea ferestrei de margine pe Conectare
interfata se opreste de 5 ori in 3 s (435-543 ms fiecare) si bara se
lateste / strange de cateva ori pe secunda. La final, tragerea marginii e
fluida si bara nu mai sare in jurul pragului, si pe o masina slaba.

## Criterii de terminare

- [x] cauza masurata, nu ghicita: desenarea Slint a unui pas de resize, cu
      si fara trecerea pragului (`examples/masura_resize.rs`)
- [x] redimensionarea o face sistemul (`resize-border-width`), nu Rust pe
      fiecare miscare de mouse; tragerea de mana scoasa (test pe shell)
- [x] mutarea din bara de titlu o face sistemul (`drag_window`), dublu-clicul
      mareste / readuce (Mihai, 2026-12-14)
- [x] aplicatia deseneaza software fara `--gpu` (era OpenGL implicit, ales
      de Slint); jurnalul spune randarea la pornire (test, binarul rulat)
- [x] diagnosticul nu raporteaza tragerea sistemului ca sughit (test, vazut
      cazand)
- [x] bara are histerezis la prag: stransa sub prag, lata abia de la
      prag + 24 px (test, vazut cazand fara histerezis)
- [x] lista ascunsa nu mai cere o redesenare a aplicatiei la fiecare pixel
      de redimensionare; pe lista, cel mult una la 50 ms
- [ ] proba lui Mihai pe Windows: fereastra trasa de margine (dreapta, apoi
      stanga) peste pragul barii, pe Conectare si pe Lista, si mutata din
      bara de titlu (si una marita, si dublu-clic); si trasa de colt, si cu
      YouTube alaturi; jurnalul fara `sughit` in timpul tragerii
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. Banc fara ecran: cadrul la fiecare pas de latime, la prag, la schimbarea
   scarii, in repaus.
2. Tragerea marginii: ancora, geometria absoluta, aplicarea grupata.
3. Histerezisul barii; redesenarile cerute de lista ascunsa.

## Jurnal de lucru

- **2026-12-14** Bancul (`masura_resize`, randare software, 900-1400 px):
  6-13 ms pe pas, la fel la trecerea pragului; schimbarea scarii 7-9 ms;
  un cadru in repaus cu nucleul nou ~3 ms. Deci cele ~500 ms nu sunt
  desenarea Slint. Ce era pe drum: (1) tragerea citea mouse-ul fata de
  marginea care se muta odata cu fereastra si aduna delte, cu
  `set_position` + `set_size` la fiecare eveniment; (2) minimul era 900 px
  fizici, Slint il tine 900 logici: la 125% tragerea de stanga muta
  fereastra fara s-o micsoreze; (3) fara histerezis, bara (252 <-> 64 px)
  sarea la fiecare oscilatie in jurul pragului; (4) `latime-nume` din lista
  se schimba la fiecare pixel, pe orice ecran, si cerea de fiecare data o
  redesenare intreaga a aplicatiei. Toate patru reparate; ce costa exact pe
  Windows un `SetWindowPos` nu se poate masura aici — de aia proba.

- **2026-12-14** Proba lui Mihai dupa prima runda: aceleasi opriri
  (~550 ms pe pas). Tragerea ancorata n-a ajuns: costul e chiar
  mutarea + redimensionarea ceruta de noi la fiecare miscare. Acum o face
  sistemul (Slint, `resize-border-width`), ca la o fereastra cu rama;
  tragerea de mana a fost scoasa. Poarta verifica si compilarea pe
  `x86_64-pc-windows-msvc` (tinta instalata in sesiunea asta).

- **2026-12-14** Mihai a cerut si mutarea prin sistem: filtrul winit prinde
  apasarea pe bara de titlu, in afara butoanelor, si cheama `drag_window`;
  apasarea nu mai ajunge la Slint. Dublu-clicul, numarat in filtru.

- **2026-12-14** Proba a treia: tot ~500 ms, si YouTube-ul sacada alaturi.
  Profilul ferestrei reale (`masura_resize_winit`, Xvfb + callgrind) a
  aratat femtovg: aplicatia desena pe OpenGL fara `--gpu`, fiindca Slint il
  ia implicit cand e compilat. Acum randarea se alege explicit (software,
  femtovg doar la `--gpu`): 3,5 ms pe cadru la resize, fata de 31 ms.

## Ce a iesit altfel decat planul

Cauza reala n-a fost in drumul tragerii, ci in randare: bancul fara ecran
(`MinimalSoftwareWindow`) masura software, iar aplicatia rula pe OpenGL. Un
banc trebuie sa mearga pe acelasi drum ca binarul (fereastra reala, aceeasi
alegere de randare), altfel masoara altceva.

