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

## Gasirile care schimba ce se vede: ce a ales Mihai (2026-12-19)

Toate cele 12 au primit raspuns. **Asta e ce se repara la pasul 2**, si asa:

| Cod | Alegerea | Ce inseamna, concret | Unde |
|---|---|---|---|
| K-DESIGN-01 | **tot ce sta pe bara trece pe paleta „cerului"** | bara ramane neagra in ambele teme, cum a fost gandita; comutatoarele de tema si de limba din josul ei si sfaturile lor nu mai iau din `Tema`, ci din `Spatiu`. Cere jetoane noi in `SPATIU`: contur de focus, apasat, fundal de sfat (si atunci intra si in testele cerute de K-DESIGN-02) | `culori-si-teme.md` |
| K-DESIGN-04 + K-DESIGN-11 | **pereche pe culorile rolului** | „doar citire" si „editabil" devin pastile de aceeasi forma, Before pe chihlimbar si After pe albastrul rolului. Movul (`Tema.tine`) dispare din antet; raman doua accente pe rand in loc de patru. Rezolva si taierea asimetrica a numelui bazei (K-DESIGN-24) | `culori-si-teme.md`, `texte.md` |
| K-DESIGN-05 | **trece pe accent** | butonul rotund al diferentei curente ia `Tema.accent` / `pe-accent` in loc de `Tema.text`, ca restul butoanelor primare (`editor.slint:1081`) | `culori-si-teme.md` |
| K-DESIGN-06 | **„Not in plan"** | `neintrodus` EN urmeaza romana („Neintrodus"), `texte.rs:578`. Nu „Not in deploy plan": ar creste pastila cu ~30 px si ar impinge celelalte doua pe randul urmator la latimi mici | `texte.md` |
| K-DESIGN-09 | **„Doar in After" / „Only in After"** | `categorie_doar_modificata`, `texte.rs:783`. Perechea devine simetrica si respecta regula Before/After din `docs/agenti/fereastra.md`. Eticheta creste cu ~35 px pe randul de filtre: de verificat la 1024 si 800 px | `texte.md` |
| K-DESIGN-10 | **„RESTUL" / „THE REST"** | `grup_toate`, `texte.rs:738`. Titlul spune adevarul; logica din `model_conectare.rs` ramane neatinsa, grupul nu repeta bazele recente | `texte.md` |
| K-DESIGN-22 | **cardul creste doar cat ii trebuie** | chenarul listei de baze se opreste sub ultima baza, pana la o inaltime maxima. Cu multe baze arata exact ca azi. Nu se adauga continut nou in golul ramas | `asezare.md` |
| K-DESIGN-27 | **scara tipografica completa** | sase trepte (de pilda 11 / 12,5 / 14 / 16 / 18 / 26 px), fiecare text pe cea mai apropiata. Dispar 12 px **sau** 12,5 px ca marimi paralele, si treptele de 0,5 px. Cateva zeci de texte se misca; o singura trecere | `consecventa.md` |
| K-DESIGN-28 | **doar valorile ciudate** | 7,1 -> 7, 7,75 -> 8, 6,5 -> 6, 3,8 -> 4; spatierile sub pixel (0,4 / 0,9 / 1,2 / 1,4 / 1,6 / 1,8 / 2,2) la 1 sau 2. **Nicio scara impusa** pe restul razelor: nimic nu trebuie sa arate schimbat | `consecventa.md` |
| K-DESIGN-29 | **doar cele care bat la ochi** | trec pe `Path` caracterele care stau langa forme desenate sau arata prost: `◆` `⇅` `«` `»` `▸` `▾` (si `▼` `▲` din deploy, din acelasi motiv). **Raman caractere** sagetile simple `↑` `↓` `←` `→` si bifa `✓` | `consecventa.md` |
| K-DESIGN-31 | **vizibile estompat** | creionul si crucea randului de sesiune: `opacity` ~0,35 in repaus si 1 la hover, in loc de 0; tintele cresc la 24x24 px, cu 6 px intre ele (`comune.slint:1186-1212`) | `consecventa.md` |

**Ce nu s-a ales, si de ce conteaza pentru pasul 2:** nicio alegere nu cere
bara laterala deschisa in tema luminoasa, nicio scara impusa pe raze, si niciun
set complet de pictograme desenate. Cele trei variante mai ample au fost puse
pe masa si refuzate — pasul 2 nu le reia.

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
