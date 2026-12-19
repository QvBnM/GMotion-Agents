# Audit design — asezare, spatiu, latimi mici

**Data:** 2026-12-18 · **Etapa:** 54 (`etape/54-design-fereastra.md`)
**Zona:** machetele `.slint` ale celor patru ecrane de lucru, la 1440x900,
1366x768, 1024x768 si 800x700, in ambele teme si ambele limbi
**HEAD:** `eb2ef0a269bba03cf3ca59bb2f99d8e453a82c65`

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-DESIGN-21 | Harta diferentelor pune marcajele in alt loc decat diferentele, cand textul incape pe ecran | MARE |
| K-DESIGN-22 | Ecranul de conectare lasa ~60% din inaltime gol: 4 baze intr-un chenar de 620 px | MEDIU |
| K-DESIGN-23 | Randurile fata in fata se desincronizeaza la prima linie care se rupe doar intr-un panou | MEDIU |
| K-DESIGN-24 | Numele bazei se taie in Before si nu in After, desi panourile sunt egale | MEDIU |
| K-DESIGN-25 | Mesajul de eroare din planul de deploy e taiat cu patru puncte, si repetat in alt loc | MEDIU |
| K-DESIGN-26 | Comutatorul de limba dispare cand bara se strange, fara niciun indiciu | MIC |

**Ce **nu** e o gasire, si merita spus:** stransul de la etapa 49 chiar
functioneaza. La 1024x768 bara laterala trece la pictograme, coloanele
secundare ale listei dispar in ordinea scrisa in `Coloane` (`lista.slint`),
numele obiectelor raman intregi, comutatorul „Alaturat / Unificat" intra in
meniul „…", iar insulele editorului trec pe doua randuri. La 800x700 nimic nu
iese din fereastra. Am masurat si latimea celor doua panouri ale editorului la
800 px: **365 px fiecare**, exact egale.

---

## K-DESIGN-21 — Harta diferentelor arata marcajele in alt loc decat diferentele

**Gravitate:** MARE (banda din marginea editorului e facuta ca sa spuna „unde
sunt diferentele"; cand textul incape pe ecran, spune altceva)

**Unde:**
- `rust/fereastra/ui/editor.slint:1495-1515` — banda: `height: parent.height - 30px`,
  iar fiecare marcaj la `y: m.pozitie * parent.height`, inalt
  `Math.max(3px, m.inaltime * parent.height)`
- `rust/fereastra/src/lib.rs:1530-1546` — `pozitie: s as f32 / total`, unde
  `total = randuri.len()`

**Ce se intampla:** marcajul e asezat proportional cu **numarul de randuri ale
modelului**, intins peste **toata inaltimea benzii**. Cat timp textul e mai lung
decat panoul, cele doua coincid. Cand textul incape pe ecran (si incape des: un
obiect cu doua-trei diferente, cu zonele identice pliate in randuri de felul
„12 linii identice, 17-28"), continutul desenat ocupa o fractiune din panou, dar
marcajele raman intinse pe toata banda. Indicatorul de vizibilitate de deasupra
lor (`lista.visible-height / lista.content-height`, `:1503-1504`) se intinde
corect pe tot, deci nu corecteaza nimic.

**Masurat** pe `capturi/editor-1440-luminos-ro.png` (1440x900, obiect cu o
singura diferenta, 11 randuri de model):

| Ce | Unde e pe ecran |
|---|---|
| banda hartii | y 82 … 874 (792 px) |
| marcajul din banda | y 442 … 513 → **45,5% … 54,4%** din banda |
| diferenta desenata, in panou | y 175 … 233 → **11,7% … 19,1%** din panou |

Decalaj de **34 de puncte procentuale**. In `capturi/app-editor-scara2-luminos.png`
(aplicatia adevarata) decalajul e si mai mare: marcajul la ~63-80%, diferenta la
~13-18%.

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura \
    ../referinta/instantanee/previzualizare.json \
    CharismaERP_Referinta CharismaERP_Client1 dbo.uspReproceseazaFacturi \
    /tmp/editor.png --tema luminos
python3 -I - <<'PY'
from PIL import Image
im = Image.open("/tmp/editor.png").convert("RGB")
col = [im.getpixel((1434, y)) for y in range(im.size[1])]
marc = [y for y, c in enumerate(col) if max(c) - min(c) > 40]
print("marcaj la y", min(marc), "..", max(marc), "; blocul se vede la y 175..233")
PY
```

**Siguranta:** CONFIRMAT (masurat in doua capturi, mecanismul citit in cod).

**Reparatie propusa:** marcajul se aseaza fata de inaltimea desenata a
continutului, nu fata de banda: `y: m.pozitie * Math.min(parent.height,
lista.content-height)` — sau banda se scurteaza la inaltimea continutului cand
acesta incape. A doua varianta **schimba ce se vede** (banda nu mai merge pana
jos); prima nu.

---

## K-DESIGN-22 — Ecranul de conectare lasa doua treimi din inaltime goale

**Gravitate:** MEDIU (primul ecran al aplicatiei, si cel mai gol)

**Unde:** `rust/fereastra/ui/conectare.slint` — cele doua carduri Before/After,
fiecare cu un `ListView` care creste pana la inaltimea cardului, oricate baze ar
fi in el.

**Ce se vede, in aplicatia adevarata la 1440x900** (`capturi/app-conectare-ales-scara2-intunecat.png`,
instantaneul de previzualizare, 4 baze):

- lista celor 4 baze: y 196 … 316, adica **120 px**
- chenarul listei: y 160 … 782, adica **622 px**
- rest gol: **500 px**, peste 55% din inaltimea ferestrei

Inainte de „Adu bazele de date" (`capturi/app-conectare-scara2-intunecat.png`)
e si mai rau: un buton singur, centrat vertical in mijlocul unui chenar de
1050 px, cu un gol de 500 px deasupra si dedesubt. Pe un server cu 14 baze,
golul ramane ~300 px.

**Cum se reproduce:**
```
Xvfb :99 -screen 0 2880x1800x24 &
DISPLAY=:99 SLINT_SCALE_FACTOR=2 rust/target/proba/gmotion-ui \
    --sursa referinta/instantanee/previzualizare.json --tema intunecat
```

**Siguranta:** CONFIRMAT (masurat in captura din aplicatia adevarata).
**PRESUPUS** pentru un server cu sute de baze, unde lista umple cardul si
problema dispare.

**Schimba ce se vede: alegerea lui Mihai.** Cardul poate creste doar cat ii
trebuie, sau golul poate primi ceea ce ecranul n-are azi (ultimele comparari,
starea conexiunii) — dar oricare dintre ele reaseaza primul ecran.

---

## K-DESIGN-23 — Randurile fata in fata se desincronizeaza la prima linie lunga

**Gravitate:** MEDIU (editorul alaturat isi pierde exact proprietatea pentru
care exista)

**Unde:** `rust/fereastra/ui/editor.slint`, randurile celor doua panouri: fiecare
panou isi rupe liniile dupa propria latime, si inaltimea randului urmeaza
numarul de linii rupte, fara sa se uite la randul pereche.

**Ce se vede** (`capturi/app-editor-scara2-luminos.png`, `dbo.uspFactura`):
linia 3 din Before incape pe un rand; aceeasi linie 3 din After e mai lunga cu
`AND stearsa = 0;` si se rupe pe doua randuri. De aici in jos, randul N din
stanga nu mai e in dreptul randului N din dreapta: blocul galben din After e cu
un rand (22 px la scara 1) mai inalt decat cel din Before.

**Captura:** `capturi/blocuri-nealiniate-scara2.png` (decupajul celor doua
blocuri, scara 2).

**Cum se reproduce:** deschide `dbo.uspFactura` din instantaneul de
previzualizare, in modul „Alaturat".

**Siguranta:** CONFIRMAT (vizual, aplicatia adevarata, scara 2).

---

## K-DESIGN-24 — Numele bazei se taie in Before si nu in After

**Gravitate:** MEDIU

**Unde:** antetele celor doua panouri ale editorului. Panoul Before poarta, pe
langa nume: eticheta rolului, un lacat, textul „doar citire" si butonul de
copiere. Panoul After poarta: eticheta rolului, pastila „editabil" si butonul de
copiere.

**Ce se vede, la 800x700** (`capturi/editor-800x700-intunecat.png`): panourile
sunt **egale** — masurat, 365 px fiecare (Before x 0…365, After x 410…775) — dar
Before arata „CharismaERP_…" taiat, iar After arata „CharismaERP_Client1" intreg.
Cauza nu e latimea panoului, ci ca lacatul plus „doar citire" iau mai mult decat
pastila „editabil".

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura \
    ../referinta/instantanee/previzualizare.json \
    CharismaERP_Referinta CharismaERP_Client1 dbo.uspReproceseazaFacturi \
    /tmp/x.png --tema intunecat --latime 800 --inaltime 700
```

**Siguranta:** CONFIRMAT (masurat).

**De legat de K-DESIGN-11** (`texte.md`): daca cele doua etichete de stare devin
o pereche de aceeasi forma, taierea asimetrica dispare odata cu ea.

---

## K-DESIGN-25 — Eroarea unui pas de deploy: taiata cu patru puncte, si spusa de doua ori

**Gravitate:** MEDIU (ecranul de dinaintea scrierii scripturilor)

**Unde:** `rust/fereastra/ui/deploy.slint` — randul de eroare din tabelul
planului, si banda rosie din panoul din dreapta.

**Ce se vede** (`capturi/deploy-1440-luminos-ro.png`):

1. Randul 4 al planului poarta, sub el, mesajul rosu intreg:
   „definitia lui dbo.uspRaportLunar are linia `GO` (liniile 17); sqlcmd si SSMS
   taie batch-ul acolo, chiar si in interiorul unui string, deci restul s-ar
   executa separat**....**" — **taiat cu patru puncte**, exact inainte de
   consecinta, pe un rand de tabel care are 900 px latime la 1440.
2. Acelasi lucru, cu alte cuvinte, in banda rosie din dreapta: „Nu s-a scris
   nimic. GM-MOD-009 la dbo.uspRaportLunar (pasul 4)."
3. Si a treia oara, in coloana „Stare" a aceluiasi rand: „GM-MOD-009".

Trei locuri pentru o eroare, iar singurul care spune ce s-a intamplat e cel
taiat.

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura_deploy \
    ../referinta/instantanee/previzualizare.json \
    CharismaERP_Referinta CharismaERP_Client1 /tmp/x.png --tema luminos
```

**Siguranta:** CONFIRMAT (captura). **PRESUPUS** pentru cele patru puncte: pot
fi „..." din text plus taierea cu un punct, sau o taiere cu patru puncte; oricum
arata gresit.

---

## K-DESIGN-26 — Comutatorul de limba dispare cand bara se strange

**Gravitate:** MIC (e o decizie scrisa, dar nu lasa niciun indiciu)

**Unde:** `rust/fereastra/ui/comune.slint:1825-1840` — `if root.cu-etichete:
ButonLimba`, cu comentariul: *„In bara stransa (64 px) incape doar cel de tema;
limba se schimba deschizand bara."*

**Ce se vede:** sub 1198 px latime (`stare.rs:409`, `prag_bara_lata`), si pe
ecranele Editor si Deploy la orice latime (`stare.rs:417`: `bara_stransa` e
mereu `true` acolo), in josul barii raman doar soarele si luna. RO/EN nu mai
exista, si nimic nu spune ca se gasesc deschizand bara.

**Capturi:** `capturi/lista-1024x768-intunecat.png` (doar tema) fata de
`capturi/lista-1440-intunecat-ro.png` (tema si limba).

**Siguranta:** CONFIRMAT (captura plus cele doua locuri din cod).
