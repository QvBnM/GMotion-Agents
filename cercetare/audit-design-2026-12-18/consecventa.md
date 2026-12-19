# Audit design — consecventa: scari, pictograme, tinte

**Data:** 2026-12-18 · **Etapa:** 54 (`etape/54-design-fereastra.md`)
**Zona:** toate `rust/fereastra/ui/*.slint`, numarate mecanic
**HEAD:** `eb2ef0a269bba03cf3ca59bb2f99d8e453a82c65`

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-DESIGN-27 | Nicio scara tipografica: 19 marimi de font, din care doua aproape egale folosite de ~85 de ori fiecare | MEDIU |
| K-DESIGN-28 | Nicio scara de colturi si spatii: 26 de raze, 22 de spatieri, cu valori sub pixel | MEDIU |
| K-DESIGN-29 | Pictograme in doua sisteme: 14 caractere Unicode alaturi de forme desenate cu `Path` | MEDIU |
| K-DESIGN-30 | Separatorul „·" scris in cinci feluri, si trei liniute diferite in acelasi tabel | MIC |
| K-DESIGN-31 | Creionul si crucea unei sesiuni: invizibile pana la hover, 22 px, lipite, una distructiva | MEDIU |
| K-DESIGN-32 | Capturile editorului nu arata ce arata aplicatia: contorul scrie „0 / N" in loc de „1 / N" | MEDIU |

---

## K-DESIGN-27 — Nicio scara tipografica

**Gravitate:** MEDIU (fiecare ecran decide singur ce inseamna „text normal")

**Numarat** pe `rust/fereastra/ui/*.slint`:

| Marime | De cate ori | | Marime | De cate ori |
|---|---|---|---|---|
| 8,5 px | 2 | | 13 px | 37 |
| 9 px | 2 | | 13,5 px | 4 |
| 9,5 px | 1 | | 14 px | 7 |
| 10 px | 6 | | 15 px | 13 |
| 10,5 px | 14 | | 15,5 px | 1 |
| 11 px | 30 | | 16 px | 7 |
| 11,5 px | 34 | | 17 px | 2 |
| **12 px** | **89** | | 18 px | 4 |
| **12,5 px** | **85** | | 26 px | 1 |

**Ce inseamna:** 19 marimi distincte, cu trepte de 0,5 px pe care ochiul nu le
distinge dar care inmultesc deciziile. Cele doua cele mai folosite — 12 px (89
de locuri) si 12,5 px (85) — sunt in acelasi rol: eticheta unui `Tab`
(`comune.slint:719`) e 12,5 px, titlul unei zone (`comune.slint:1155`) e tot
12,5 px, dar monitorul de cadre (`comune.slint:804`) si eticheta de pe insula
listei sunt 12 px. Nimic nu spune care e implicitul.

**Cum se reproduce:**
```
grep -rhoE "font-size:\s*[0-9.]+px" rust/fereastra/ui/*.slint \
  | grep -oE "[0-9.]+" | sort -n | uniq -c
```

**Siguranta:** CONFIRMAT (numarat).

**Schimba ce se vede: alegerea lui Mihai.** O scara (de exemplu 11 / 12,5 / 14 /
16 / 18 / 26) muta cateva zeci de texte cu jumatate de pixel. E ieftin de facut
si imposibil de facut „fara sa se vada".

---

## K-DESIGN-28 — Nicio scara de colturi si spatii

**Gravitate:** MEDIU

**`border-radius`, 26 de valori distincte:** 1 · 1,1 · 1,4 · 1,5 · 1,6 · 2 ·
2,5 · 3 · 3,5 · 3,8 · 4 · 4,5 · 5 · 6 · 6,5 · 7 · 7,1 · 7,75 · 8 · 9 · 10 · 11 ·
12 · 13 · 14 · 15 · 16 px.

Patru dintre ele apar o singura data si sunt vizual identice cu vecina lor:
**7,1 px**, **7,75 px**, **6,5 px**, **3,8 px**. La scara 1 niciun ochi nu le
separa de 7, 8, 6 si 4.

**`spacing`, 22 de valori distincte**, printre care **0,4 · 0,9 · 1,2 · 1,4 ·
1,6 · 1,8 · 2,2 px** — spatieri sub pixel, care la scara 1 se rotunjesc la
acelasi lucru si la scara 2 dau jumatati de pixel.

**`padding`:** 20 de valori distincte.

**Cum se reproduce:**
```
grep -rhoE "border-radius:\s*[0-9.]+px" rust/fereastra/ui/*.slint \
  | grep -oE "[0-9.]+" | sort -n | uniq -c
grep -rhoE "\bspacing:\s*[0-9.]+px" rust/fereastra/ui/*.slint \
  | grep -oE "[0-9.]+" | sort -n | uniq -c
```

**Siguranta:** CONFIRMAT (numarat).

**Schimba ce se vede: alegerea lui Mihai.**

---

## K-DESIGN-29 — Pictograme in doua sisteme

**Gravitate:** MEDIU (caracterele depind de fontul incarcat; formele desenate nu)

**Caracterele folosite ca pictograme**, scrise direct in `.slint` (toate trec de
poarta, vezi K-DESIGN-07 in `texte.md`):

| Caracter | Unde |
|---|---|
| `↑` `↓` | `editor.slint:1873`, `:1883`; `lista.slint:230` |
| `←` | `editor.slint:1834` |
| `→` | `conectare.slint:1087`, `editor.slint:1085`, `sesiuni.slint:116` |
| `‹` `›` | `editor.slint:1845`, `:1846`, `:1706` |
| `«` `»` | `editor.slint:1590` |
| `▾` `▸` | `deploy.slint:795`, `editor.slint:1692`, `:761` |
| `▼` `▲` | `deploy.slint:670` |
| `◆` | `editor.slint:735` |
| `⇅` | `lista.slint:1890` |
| `✓` | `conectare.slint:356`, `editor.slint:1113`, `:1718` |
| `···` | `editor.slint:1920` |

**Alaturi**, aceleasi roluri desenate cu `Path`: bifa casutei
(`comune.slint:754-758`), chevronul (`comune.slint:587`), lupa, lacatul,
creionul (`comune.slint:1195-1201`), crucea (`ButonInchide`).

**Ce se vede** (`capturi/pictograme-amestecate-scara2.png`, antetul panoului
„Obiecte" din editor): pe un rand stau insigna text „Ctrl B", rombul `◆`,
sagetile `⇄` si chevronul `«` — trei caractere si o insigna, cu grosimi de
trasatura si inaltimi optice diferite, fiindca vin din font, nu dintr-un set.

**Siguranta:** CONFIRMAT (numarate si vazute la scara 2).

**Schimba ce se vede: alegerea lui Mihai.**

---

## K-DESIGN-30 — Separatorul scris in cinci feluri, si trei liniute

**Gravitate:** MIC

**Separatorul „·"**, scris direct in `.slint` in cinci forme, cu spatiere
diferita de fiecare data:

| Forma | Unde |
|---|---|
| `'·'` | `lista.slint:1883`, `:1885` |
| `' ·'` | `conectare.slint:546`, `:1120` |
| `'· '` | `conectare.slint:1095`, `:1122` |
| `'\u{00b7} '` | `conectare.slint:532`, `:762` |
| `'  ·  '` | `deploy.slint:661` |

**Trei liniute diferite**, in acelasi panou de detalii al listei:
`'–'` en dash (`lista.slint:1884`, `:1886`), `'−'` semn minus
(`lista.slint:1888`), `'— '` em dash (`editor.slint:1389`).

**Siguranta:** CONFIRMAT (numarate).

---

## K-DESIGN-31 — Creionul si crucea unei sesiuni: ascunse, mici si lipite

**Gravitate:** MEDIU (una din cele doua sterge ceva)

**Unde:** `rust/fereastra/ui/comune.slint:1186-1212` — randul unei sesiuni
stivuite sub zona ei, in bara laterala:

```
opacity: zs.has-hover || zr.has-hover || root.in-redenumire ? 1 : 0;
```
- creionul (intra in redenumire): `width: 22px; height: 22px`, pictograma 10x10
- crucea (`zu := ButonInchide { latura: 22px; cruce: 8px; apasat => { root.uita(); } }`),
  imediat la dreapta lui, cu aceeasi conditie de opacitate

**Ce se vede:** randul „Sesiuni / 2 salvate" din bara laterala nu arata nimic.
Ca sa afli ca o sesiune se poate redenumi sau uita, trebuie sa treci mouse-ul
peste rand. Atunci apar doua tinte de **22x22 px** — sub cele 24 px pe care
WCAG 2.2 le cere ca minim — lipite una de alta, dintre care a doua arunca
sesiunea.

**Captura:** `capturi/app-conectare-scara2-intunecat.png` (randul „Sesiuni",
fara mouse: nicio pictograma).

**Cum se reproduce:** porneste aplicatia pe instantaneu, bara lata, mouse-ul pe
randul unei sesiuni salvate.

**Siguranta:** CONFIRMAT pentru cod si pentru starea fara hover.
**PRESUPUS** pentru clicul gresit: nu l-am provocat.

**Schimba ce se vede: alegerea lui Mihai** (orice indiciu permanent inseamna
ceva nou pe rand).

---

## K-DESIGN-32 — Capturile editorului arata „0 / N" acolo unde aplicatia arata „1 / N"

**Gravitate:** MEDIU (tine de unelte, nu de interfata — dar `docs/agenti/fereastra.md`
spune ca *„un ecran facut dupa o macheta trebuie sa arate ca macheta"*, si
capturile sunt ce se pune langa macheta)

**Unde:**
- `rust/fereastra/ui/editor.slint:1875` — contorul:
  `root.total-diferente == 0 ? "0 / 0" : (root.diferenta-curenta + 1) + " / " + root.total-diferente`
- `rust/fereastra/src/lib.rs:1608` — `ui.set_diferenta_curenta(-1)`, cu
  comentariul care explica de ce: *„-1: `incarca_editarea` vede ca e alta decat
  cea ceruta si derulam la ea"*
- `rust/fereastra/examples/captura.rs` — nu cheama `incarca_editarea`, deci `-1`
  ramane si `(-1) + 1` se afiseaza ca **0**

**Ce se vede:** toate capturile de editor facute cu exemplul `captura` arata
„**0 / 1**" in bara de sus, in timp ce eticheta blocului de dedesubt, in aceeasi
imagine, arata „**1 / 1**". In aplicatia adevarata, deschizand acelasi obiect
din lista, bara arata „1 / 1".

**Capturi:**
- `capturi/contor-0-din-1.png` — decupaj din captura de exemplu: „0 / 1"
- `capturi/eticheta-bloc-1-din-1.png` — din aceeasi imagine, 160 px mai jos: „1 / 1"
- `capturi/app-editor-scara2-luminos.png` — aplicatia adevarata: „1 / 1"

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura \
    ../referinta/instantanee/previzualizare.json \
    CharismaERP_Referinta CharismaERP_Client1 dbo.uspReproceseazaFacturi \
    /tmp/x.png --tema luminos
```
apoi aceeasi pereche in aplicatie, prin lista.

**Siguranta:** CONFIRMAT pentru capturi si pentru aplicatie (amandoua vazute).
**PRESUPUS** ca in aplicatie exista o clipa de „0 / N" intre `incarca_editor`
si `incarca_editarea`: nu am prins-o intr-un cadru.

**Reparatie propusa:** `captura.rs` sa treaca prin acelasi drum ca aplicatia,
sau contorul sa nu arate niciodata 0 cand sunt diferente
(`Math.max(1, diferenta-curenta + 1)`). A doua e mai sigura: scoate marcajul
intern din ochii utilizatorului, oricine ar incarca editorul.
