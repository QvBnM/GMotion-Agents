# Etapa 52 — Viteza pe masini fara placa video

**Stare:** INCHEIATA
**Branch:** claude/viteza-17974456315451
**Deschisa:** 2026-12-16 · **Incheiata:** 2026-12-18

## Scop

Mihai (2026-12-16): pe un Windows Server fara placa video imaginea pare
sacadata. La final stim, cu masuratori, unde se duce timpul pe o masina
numai cu procesor, iar lucrurile care se pot repara fara sa schimbe
comportamentul sunt reparate. Audit „kamikaze" (ostil, cu reproducere
pentru fiecare gasire), de data asta numai pe viteza.

## Scopul auditului

Zonele si ce se cauta in fiecare:

1. **Randare si fereastra** (`rust/fereastra`, `.slint`, `rust/app/cadre.rs`):
   cat costa un cadru software, ce se redeseneaza degeaba, ce cere cadre cand
   nimic nu s-a schimbat, timere, animatii, umbre si gradienti scumpi la CPU.
2. **Interfata cu date multe** (`rust/app`, lista, arborele, editorul): ce se
   recalculeaza la fiecare apasare de tasta sau la fiecare cadru (filtre,
   sortare, scor de similitudine), cat se copiaza in modelele Slint, cate
   alocari pe cadru.
3. **Motorul** (`rust/core`, `rust/module/diff-obiecte`): caile fierbinti ale
   comparatiei si ale diferentei — complexitate, alocari, copii de siruri,
   lucru facut de doua ori.
4. **Date si pornire** (`rust/db`, `rust/platforma`, pornirea aplicatiei): cat
   tine pana la primul cadru, ce blocheaza bucla de interfata (I/O, DB,
   fisiere, jurnal), paralelismul pe masini cu putine fire.

Fiecare gasire: `Unde:` (fisier si linie), cum se reproduce, cat costa
(masurat sau estimat explicit), si cat de sigur e (CONFIRMAT / PRESUPUS).

## Criterii de terminare

- [x] raport pe zone in `cercetare/audit-viteza-2026-12-16/`, cu sumar si
      gasirile clasate CRITIC / MARE / MEDIU / MIC
- [x] masuratori reproductibile inainte si dupa, pe caile fierbinti, cu
      unealta si comanda scrise in raport
- [ ] fiecare gasire CRITIC si MARE: reparata, sau cu motivul pentru care nu
      se repara notat in raport
- [ ] niciun comportament schimbat fara ca Mihai sa fi ales (viteza nu se ia
      din corectitudine: fixture-urile de referinta raman octet cu octet)
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie
- [ ] Mihai: aplicatia pe serverul fara placa video, cu jurnalul de cadre

## Pasi

1. Auditul pe cele patru zone, in paralel, fiecare cu raportul lui.
2. Sumarul: ce costa cel mai mult, in ordine.
3. Reparatiile, de sus in jos, cu masuratoare inainte si dupa.
4. Proba lui Mihai pe server.

## Jurnal de lucru

- **2026-12-16** Mihai a probat cu exe-ul cel mai nou (471, randarea
  software aleasa explicit din etapa 49): sacadarea e tot acolo. Deci nu e
  randarea OpenGL de dinainte, si nu e ceva ce se repara doar pe masina lui
  — reparatia trebuie sa tina pe orice masina fara placa video.
- **2026-12-16** Deschisa. Etapa 51 a trecut pe AMANATA (asteapta probele
  reale ale lui Mihai).

- **2026-12-16** Auditul gata: 51 de gasiri (CRITIC 6, MARE 12, MEDIU 22,
  MIC 11), sumarul in `cercetare/audit-viteza-2026-12-16/README.md`. Cel mai
  scump lucru nu e nici motorul, nici randarea in sine: intro-ul de la
  pornire tine 15 s de cadre pline, iar in interfata sortarea listei si
  copiile de la terminarea compararii fac restul. Trei reparatii schimba ce
  se vede si asteapta alegerea lui Mihai.

- **2026-12-16** Toate cele 6 gasiri CRITIC reparate si unite (#25,
  publicat ca numarul 473). Trei dintre ele schimba ce se vede si le-a ales
  Mihai: intro de 3 s, tranzitia dintre ecrane taiata, marca oprita cand
  fereastra nu e in fata (`JURNAL.md`).
- **2026-12-17** Gasirile MARE din interfata si primele doua din motor:
  UI-6..UI-10 (indexuri tinute minte in loc de reconstruite, cautari liniare
  scoase, filtrul fara alocari), MOTOR-2 (formele normalizate vin de la
  segmentare, o normalizare pe bloc in loc de doua-trei) si MOTOR-3
  (variantele de majuscule cautate printr-un index, nu prin toata baza).
  Ramane zona pornire/conectare.
- **2026-12-17** Pornit pe gasirile MARE. K-VIT-UI-9 (filtrul listei fara
  alocari, cu tampoane reutilizate) gata pe `claude/viteza-mare-*`. Urmeaza
  UI-6, -7, -8, -10, apoi motorul, apoi pornirea si conectarea.

- **2026-12-17** MOTOR-1: scorul perechii de blocuri se duce din
  imperechere pana in masura (nu se mai recalculeaza, cu tot cu tokenizare),
  profilul tine tokenii intregi (nu doar cati sunt), iar scorul pe obiect
  imprumuta tokenii din forma normalizata in loc sa-i copieze unul cate unul.
  Masurat pe corpusul real, in `--release`: 0,624 -> 0,472 ms pe obiect
  diferit (scor 0,164 -> 0,132, rezumat 0,459 -> 0,340), adica **-24%**.
  Ce **nu** s-a facut din propunerea auditului: scorul pe obiect tot
  normalizeaza textul intreg separat de segmentare — formele pe blocuri nu se
  pot lipi ca sa dea forma intregului fara a presupune ca `norm` e
  distributiva pe linii, si aia ar fi exact genul de presupunere care
  desparte doua motoare.

- **2026-12-17** DATE-1, partea care nu schimba nimic din ce se vede:
  starile modulului se citesc direct din `Value`, fara copia in adanc a
  arborelui sesiunii, si pornirea masoara pasul `recente` (nu era masurat
  deloc). Masurat in `--release` pe o sesiune de 16,7 MB: 26,8 -> 8,5 ms pe
  sesiune, -68%. **Ramane de decis** (schimba ce se vede, deci asteapta
  alegerea lui Mihai): bara laterala sa porneasca goala si sa se umple dupa
  primul cadru, pe un fir de lucru, in loc sa tina fereastra inchisa pana se
  citesc toate sesiunile.

- **2026-12-17** DATE-2: fereastra citeste bazele bifate prin
  `obiecte_multe`, adica pe conexiuni paralele, ca `gmotion compara` de mult.
  Inainte deschidea o conexiune noua pe baza, in bucla (pe VPN, zeci de
  secunde in plus). Paralelismul nu mai e constanta 4: implicit `min(4,
  max(2, fire))`, si se poate fixa din `paralelism_citire` in
  `configurare.json` (0 = automat, pana la 16) — pe un server cu doua fire,
  patru conexiuni pot fi mai rele decat doua. „Anuleaza" a ramas: progresul
  poate spune `false`, si atunci nu se mai porneste nicio citire si se intorc
  doar bazele terminate.

- **2026-12-17** DATE-3, numai partea Rust. Gasirea spunea „interogarea cere
  coloane care nu se folosesc" si nu e adevarat: toate cele 11 coloane cerute
  ajung in `CREATE TABLE`-ul sintetic sau in datele obiectului. Risipa era
  alta, si masurata acum, nu estimata: pe 200.000 de randuri de coloana (5000
  de tabele x 40), in release, conversia costa **149 ms, 3.168.351 de alocari
  si 97 MB** — auditul estimase ~1,5 M alocari, jumatate din realitate. Trei
  taieturi: interogarea se consuma rand cu rand (`into_row_stream`), iar
  randurile primei interogari se elibereaza inainte de a doua; schema, numele
  tabelului si datele lui se copiaza **o data pe tabel**, nu pe fiecare
  coloana (`tabele::StrangeTabele`); `definitie_tabel` scrie intr-un singur
  `String` cu capacitate rezervata, in loc de `Vec<String>` + `join`. Dupa:
  **23,9 ms, 430.017 alocari, 13 MB** (6,2x / 7,4x / 7,5x). Un banc din afara
  repo-ului compara cele doua drumuri si verifica ca dau obiecte identice,
  camp cu camp. Partea de SQL n-a fost atinsa, si `futures-util` a devenit
  dependinta directa in `rust/db`: ambele in `JURNAL.md`.

- **2026-12-17** Primele masuratori pe baze reale, din doua jurnale trimise
  de Mihai (versiunea 476). Cele cinci observatii sunt in
  `cercetare/audit-viteza-2026-12-16/masuratori-client-2026-12-17.md`. Pe
  scurt: coloanele iau **900 ms din ~15 s**, obiectele 9.920 ms, deci **partea
  de SQL din DATE-3 nu se face**, iar costul adevarat e `m.definition`. In
  plus, Before si After se citesc prin doua implementari diferite, deci
  `paralelism_citire` nu atinge Before; un clic pe un rand opreste interfata
  163 ms, toate in redesenare; doua instante se incetinesc reciproc fara
  eroare si fara lacat. Nereparate, si neincepute: Mihai a cerut sa fie doar
  scrise.

- **2026-12-18** DATE-4: jurnalul tamponat, a doua formatare ieftinita, un
  `warn!` pe baza in loc de unul pe obiect criptat. Cifrele, in dosarul
  auditului: `masuratori-jurnal-2026-12-18.md`. Panoul ramane cum e
  (`JURNAL.md` 2026-12-18).

## Ce a iesit altfel decat planul

Inchisa de Mihai pe 2026-12-18 cu trei lucruri neterminate, ca sa poata porni
etapa 54 (poarta nu lasa doua etape ACTIVE):

- **DATE-5** (doua conexiuni TLS pornite inaintea primului cadru) si
  **K-VIT-UI-5** (memorarea ecranului de deploy intre redesenari, care cere un
  contor de versiune pe editari) raman nereparate. Gasirile stau mai departe
  in `cercetare/audit-viteza-2026-12-16/`.
- **PR #36** (`claude/randare-hasura-umbre`, cei doi candidati ai clicului de
  163 ms) era deschis la inchidere; il uneste Mihai.
- **Proba pe serverul fara placa video**, cu jurnalul de cadre, n-a fost
  facuta. Fara ea nu stim daca sacadarea chiar a trecut: tot ce avem sunt
  masuratorile din container si cele doua jurnale ale clientului de pe 476.

Lucrul pe viteza a mers mai bine decat planul in motor si in date (MOTOR-1
-24%, DATE-1 -68%, DATE-3 6,2x) si mai prost in diagnoza: cele cinci
observatii de pe baze reale (`masuratori-client-2026-12-17.md`) arata ca
auditul s-a uitat la numarul de randuri, nu la cat cantareste un rand —
`m.definition` e ~66% din citire si n-are nicio gasire pe el.
