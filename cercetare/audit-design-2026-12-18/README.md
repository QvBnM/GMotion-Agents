# Audit design 2026-12-18 — sumar

Audit ostil, dedicat, pe o singura intrebare: **ce e gresit sau urat in
interfata.** Pasul 1 din `etape/54-design-fereastra.md`, cerut de Mihai in trei
pasi separati (audit → reparare → verificare dupa reparatii), de agenti
diferiti, ca sa nu auditeze si sa repare acelasi.

**Aici nu se repara nimic.** Niciun fisier din `rust/` nu e atins de sesiunea
asta. Ce urmeaza sunt gasirile, fiecare cu locul ei, o captura, cum se
reproduce si cat de sigura e.

**32 de gasiri: CRITIC 0, MARE 6, MEDIU 18, MIC 8.**

| Zona | Raport | CRITIC | MARE | MEDIU | MIC |
|---|---|---|---|---|---|
| culori, teme, contrast | `culori-si-teme.md` | 0 | 2 | 3 | 0 |
| texte, traduceri, punctuatie | `texte.md` | 0 | 3 | 5 | 7 |
| asezare, spatiu, latimi mici | `asezare.md` | 0 | 1 | 4 | 1 |
| consecventa: scari, pictograme, tinte | `consecventa.md` | 0 | 0 | 6 | 0 |

**Niciun CRITIC, si asta e un rezultat, nu o scapare.** Nimic din ce am gasit
nu face un ecran de nefolosit, nu ascunde o actiune necesara si nu minte despre
ce se scrie pe server. Interfata e ingrijita: contrastele paletei principale
sunt aparate de teste si trec toate (am recalculat toate cele 252 de perechi
text/fundal din `.slint` — niciuna sub 4,5:1), stransul de la etapa 49
functioneaza pana la 800 px, iar textele sunt complete in ambele limbi (394 de
campuri, niciunul lipsa).

Ce **nu** e ingrijit e consecventa: aceleasi lucruri sunt scrise, numite,
colorate si masurate in mai multe feluri, si fiecare ecran a decis singur.

---

## Ce doare cel mai tare, in ordine

1. **Harta diferentelor arata marcajele in alt loc decat diferentele**
   (K-DESIGN-21, MARE, `asezare.md`). Banda din marginea editorului aseaza
   marcajele proportional cu numarul de randuri, intinse pe toata inaltimea ei;
   cand textul incape pe ecran — adica des — marcajul ajunge la 45-80% din
   banda in timp ce diferenta se vede la 12-19% din panou. **Masurat: 34 de
   puncte procentuale decalaj.** Reparatia nu schimba ce se vede.

2. **In engleza, doua stari opuse ale deploy-ului poarta aceleasi cuvinte**
   (K-DESIGN-06, MARE, `texte.md`). „Deploy: Not sent" numeste starea „nu e in
   plan", iar sfatul starii opuse („e in plan") spune „not sent yet". Pe
   ecranul de dinaintea scrierii scripturilor, exact distinctia care conteaza
   nu se citeste. In romana perechea e corecta. **Schimba un text: alegerea lui
   Mihai.**

3. **Bara laterala ramane neagra in tema luminoasa, si amesteca doua palete**
   (K-DESIGN-01, MARE, `culori-si-teme.md`). O cincime din latimea ferestrei nu
   urmeaza tema aleasa. Mai rau: comutatoarele din josul ei si sfaturile lor
   sunt desenate cu paleta temei, deci in modul luminos ies **pastile albe pe
   fundal negru**, in coltul din stanga jos. Bara intunecata e pe jumatate
   voita („cerul"); ce nu e voit e ca jumatate din ce sta pe ea nu stie asta.
   **Schimba ce se vede: alegerea lui Mihai.**

4. **Paleta `SPATIU` nu trece prin niciun test de contrast** (K-DESIGN-02,
   MARE, `culori-si-teme.md`). Jetoanele barii laterale, ale meniului si ale
   ecranelor „In curand" sunt in afara tuturor testelor din `jetoane.rs`, si una
   dintre perechile lor e deja sub AA (`text-tert` pe `rand-ales`, **4,32:1**).
   Azi nu se vede nicaieri; maine, nimic n-ar prinde-o.

5. **Aceleasi taste, scrise in doua feluri, pe doua ecrane** (K-DESIGN-08,
   MARE, `texte.md`). Bara de jos scrie „ctrl j k" in lista si „Ctrl J K" in
   editor. Pe ecranul listei, campul de cautare arata `Ctrl F` cu majuscula si
   bara de jos `ctrl f` cu minuscula — **in aceeasi imagine**.

6. **81 de siruri pentru om scrise direct in `.slint`, pe care poarta le
   scuteste** (K-DESIGN-07, MARE, `texte.md`). Verificarea „niciun text pentru
   om scris direct in .slint" cere doua litere la rand, deci trece orice
   separator, sageata, semn de punctuatie si nume de tasta. Din gaura asta ies
   trei dintre gasirile de mai jos: tastele in doua capitalizari, „Before ?", si
   separatorul scris in cinci feluri.

Dupa ele, in ordine descrescatoare de cat se vad: ecranul de conectare care lasa
500 px goi sub patru baze (K-DESIGN-22), randurile fata in fata care se
desincronizeaza la prima linie lunga (K-DESIGN-23), cele trei numaratori ale
aceluiasi lucru (K-DESIGN-12), lipsa oricarei scari tipografice
(K-DESIGN-27: 19 marimi, din care 12 px si 12,5 px de cate ~85 de ori) si de
colturi (K-DESIGN-28: 26 de raze, printre care 7,1 px si 7,75 px).

---

## Gasirile care schimba ce se vede si cer alegerea lui Mihai

Niciuna nu se repara fara ca el sa aleaga, ca intro-ul si tranzitia din etapa 52:

| Cod | Ce s-ar schimba | Unde |
|---|---|---|
| K-DESIGN-01 | bara laterala urmeaza tema, **sau** tot ce sta pe ea trece pe paleta „cerului" | `culori-si-teme.md` |
| K-DESIGN-04 | „editabil" pierde movul; pe antet raman doua accente in loc de patru | `culori-si-teme.md` |
| K-DESIGN-05 | butonul rotund al diferentei curente nu mai e negru plin, ci accentul | `culori-si-teme.md` |
| K-DESIGN-06 | „Not sent" devine „Not in plan" | `texte.md` |
| K-DESIGN-09 | „Extra" devine „Doar in After" / „Only in After" | `texte.md` |
| K-DESIGN-10 | „TOATE" devine „RESTUL", sau grupul repeta bazele recente | `texte.md` |
| K-DESIGN-11 | „doar citire" si „editabil" devin o pereche de aceeasi forma | `texte.md` |
| K-DESIGN-22 | cardurile de conectare nu mai cresc degeaba, sau primesc continut | `asezare.md` |
| K-DESIGN-27 | cateva zeci de texte se muta cu jumatate de pixel (scara tipografica) | `consecventa.md` |
| K-DESIGN-28 | colturile si spatiile intra pe o scara | `consecventa.md` |
| K-DESIGN-29 | pictogramele-caractere devin forme desenate | `consecventa.md` |
| K-DESIGN-31 | creionul si crucea sesiunii primesc un indiciu permanent | `consecventa.md` |

K-DESIGN-21 (harta) si K-DESIGN-02 (testele paletei `SPATIU`) **nu** schimba ce
se vede: prima pune marcajele unde trebuie, a doua adauga teste.

---

## Capturi

Toate in `capturi/`. Facute cu uneltele repo-ului
(`docs/agenti/fereastra.md`, `cercetare/capturi/README.md`):

- **Aplicatia adevarata**, sub Xvfb, condusa cu
  `cercetare/capturi/etapa-31/conduce_x.py`, la **`SLINT_SCALE_FACTOR=2`**
  (2880x1800), ambele teme: `app-conectare-*`, `app-lista-*`, `app-editor-*`,
  plus decupajele-dovada `sfat-pe-bara-luminos-scara2.png`,
  `doua-numaratori-editor-scara2.png`, `blocuri-nealiniate-scara2.png`,
  `pictograme-amestecate-scara2.png`, `bara-jos-lista-minuscule-scara2.png`.
  ```
  Xvfb :99 -screen 0 2880x1800x24 &
  DISPLAY=:99 SLINT_SCALE_FACTOR=2 rust/target/proba/gmotion-ui \
      --sursa referinta/instantanee/previzualizare.json --tema intunecat
  DISPLAY=:99 import -window root -crop 2880x1800+0+0 x.png
  ```
- **Exemplele `captura*`**, la 1440x900 in **ambele teme si ambele limbi**
  (`lista-1440-*`, `editor-1440-*`, `deploy-1440-*`, `conectare-1440-*`), si la
  latimi mici pentru stransul de la etapa 49: 1366x768, 1024x768, 800x700
  (`*-1366x768-*`, `*-1024x768-*`, `*-800x700-*`).

**De stiut pentru pasul 2:** exemplele `captura*` **nu** randeaza la scara 2 —
`SLINT_SCALE_FACTOR` n-are efect pe `MinimalSoftwareWindow`, iar
`fereastra.set_size(PhysicalSize::new(w, h))` (`captura.rs:236`) fixeaza pixeli
fizici. Scara 2 se obtine doar prin binarul adevarat sub Xvfb. Si vezi
K-DESIGN-32: contorul de diferente arata altceva in capturile de exemplu decat
in aplicatie.

## Ce nu a intrat in audit

- **Intro-ul de la pornire** (`intro.rs`, 2914 de linii) si marca animata: s-au
  schimbat in etapa 52 prin alegerea lui Mihai (intro de 3 s, marca oprita cand
  fereastra nu e in fata), si n-am vrut sa redeschid o decizie proaspata.
- **Ecranele `offline`, `sesiuni`, `curand`, `intrare`** au fost citite, si
  gasirile lor apar unde se potrivesc (K-DESIGN-02, -31), dar n-au primit o
  trecere dedicata ca cele patru ecrane de lucru.
- **Proba pe un ecran adevarat**: tot ce e aici vine din capturi sub Xvfb si
  din cod. Culorile pe un monitor real, fonturile pe Windows si marirea la 125%
  sau 150% raman de vazut pe masina lui Mihai.
