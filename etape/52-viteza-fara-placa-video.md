# Etapa 52 — Viteza pe masini fara placa video

**Stare:** ACTIVA
**Branch:** claude/viteza-17974456315451
**Deschisa:** 2026-12-16 · **Incheiata:** —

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

- **2026-12-16** Auditul gata: 51 de gasiri (CRITIC 6, MARE 12, MEDIU 22, MIC
  11), sumarul in `cercetare/audit-viteza-2026-12-16/README.md`. Cel mai scump
  lucru nu e nici motorul, nici randarea: intro-ul de la pornire tine 15 s de
  cadre pline, iar in interfata sortarea listei si copiile de la terminarea
  compararii fac restul.

- **2026-12-16** Toate cele 6 gasiri CRITIC reparate si unite (#25,
  publicat ca numarul 473). Trei dintre ele schimba ce se vede si le-a ales
  Mihai: intro de 3 s, tranzitia dintre ecrane taiata, marca oprita cand
  fereastra nu e in fata (`JURNAL.md`).
- **2026-12-17** Gasirile MARE din interfata si primele doua din motor:
  UI-6..UI-10, MOTOR-2 (o normalizare pe bloc in loc de doua-trei) si MOTOR-3
  (variantele de majuscule printr-un index). Ramane pornire/conectare.
- **2026-12-17** MOTOR-1: scorul perechii de blocuri nu se mai recalculeaza din
  imperechere pana in masura, profilul tine tokenii intregi, iar scorul pe
  obiect ii imprumuta din forma normalizata. Pe corpusul real, `--release`:
  0,624 -> 0,472 ms pe obiect diferit, **-24%**. Ce **nu** s-a facut: scorul pe
  obiect tot normalizeaza textul intreg separat de segmentare — formele pe
  blocuri nu se pot lipi fara a presupune ca `norm` e distributiva pe linii, si
  exact asa se despart doua motoare.

- **2026-12-17** DATE-1, partea care nu schimba nimic din ce se vede: starile
  modulului se citesc direct din `Value`, fara copia in adanc a arborelui
  sesiunii, si pornirea masoara pasul `recente`. In `--release`, pe o sesiune de
  16,7 MB: 26,8 -> 8,5 ms, -68%. **Ramane de decis** (schimba ce se vede): bara
  laterala sa porneasca goala si sa se umple dupa primul cadru, pe un fir de
  lucru, in loc sa tina fereastra inchisa pana se citesc toate sesiunile.

- **2026-12-17** DATE-2: fereastra citeste bazele bifate prin
  `obiecte_multe`, adica pe conexiuni paralele, ca `gmotion compara` de mult.
  Inainte deschidea o conexiune noua pe baza, in bucla (pe VPN, zeci de
  secunde in plus). Paralelismul nu mai e constanta 4: implicit `min(4,
  max(2, fire))`, si se poate fixa din `paralelism_citire` in
  `configurare.json` (0 = automat, pana la 16) — pe un server cu doua fire,
  patru conexiuni pot fi mai rele decat doua. „Anuleaza" a ramas: progresul
  poate spune `false`, si atunci nu se mai porneste nicio citire si se intorc
  doar bazele terminate.

- **2026-12-17** DATE-3, numai partea Rust. Gasirea („interogarea cere coloane
  nefolosite") era gresita: toate cele 11 ajung in obiect. Risipa era alta, si
  masurata: pe 200.000 de randuri de coloana, in release, conversia costa
  **149 ms, 3.168.351 de alocari, 97 MB** — auditul estimase jumatate. Dupa
  trei taieturi (consum rand cu rand, copii o data pe tabel, un singur `String`
  cu capacitate rezervata): **23,9 ms, 430.017 alocari, 13 MB** (6,2x / 7,4x /
  7,5x). Partea de SQL n-a fost atinsa, si `futures-util` a devenit dependinta
  directa in `rust/db`: ambele in `JURNAL.md`.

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

- **2026-12-18** M-CLIENT-5 (clicul de 163 ms): amandoi candidatii masurati
  (`masura_ui`, `--release`, 1920x1080, 12.000 de obiecte). **Niciunul nu-l
  explica**, si unul dintre ei nu exista. RANDARE-8 (hasura): fara hasura e
  **mai incet** (clic 6,3 -> 7,5 ms), tigla fiind opaca tine locul fondului —
  gasire gresita, nu se repara (`JURNAL.md`). RANDARE-7 (umbrele): **2,2 ms din
  11,4 pe cadru**, si numai cu bara laterala deschisa peste continut — Mihai a
  ales **sa nu** se plafoneze acum (`JURNAL.md`). Cifrele si de ce, in `randare.md`. In treacat, nu e in
  audit: bara deschisa costa ~6,5 ms/cadru, din care umbra doar 2,2 — restul e
  continutul barii, redesenat la fiecare cadru al listei.

## Ce a iesit altfel decat planul

- **Auditul a estimat gresit a treia oara, in acelasi sens** (dupa DATE-3 si
  M-CLIENT-1): RANDARE-8 nu costa nimic. Toate trei erau costuri **citite din
  cod**. Deci pasul 3 din plan e in ordinea gresita pentru gasirile estimate:
  la ele masuratoarea nu e „inainte si dupa reparatie", e **inainte de a decide
  daca se repara**.
- **`masura_ui` nu masura ce credeam.** Doua din cele trei umbre mari de pe
  ecranul listei stau pe `PopupWindow`-uri, iar a treia cerea o stare pe care
  harness-ul n-o punea niciodata. O masuratoare poate sa nu atinga deloc lucrul
  pe care-l cantareste, si asta nu se vede din cifra.
