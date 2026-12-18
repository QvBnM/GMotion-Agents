# Audit design — culori, teme, contrast

**Data:** 2026-12-18 · **Etapa:** 54 (`etape/54-design-fereastra.md`)
**Zona:** `rust/fereastra/src/jetoane.rs`, globalele `Tema` si `Spatiu` din
`rust/fereastra/ui/comune.slint`, barele si ecranele care le amesteca
**HEAD:** `eb2ef0a269bba03cf3ca59bb2f99d8e453a82c65` (branch
`claude/audit-design-2026-12-18`)
**Cum s-a lucrat:** capturi din aplicatia adevarata sub Xvfb la
`SLINT_SCALE_FACTOR=2` (2880x1800), plus capturile exemplelor `captura*` la
1440x900, 1366x768, 1024x768 si 800x700, in ambele teme si ambele limbi.
Contrastele sunt calculate dupa WCAG 2.1 peste paletele din `jetoane.rs`.

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-DESIGN-01 | Bara laterala ramane neagra in tema luminoasa, iar ce e desenat pe ea cu paleta temei iese pastila alba pe negru | MARE |
| K-DESIGN-02 | Paleta `SPATIU` nu trece prin niciun test de contrast, si una din perechile ei e sub AA (4,32:1) | MARE |
| K-DESIGN-03 | Sfatul comutatorului de tema acopera randul „Ajutor" si iese din bara | MEDIU |
| K-DESIGN-04 | Trei accente pe acelasi rand in editor: chihlimbar (Before), albastru (After, „In plan"), mov („editabil") | MEDIU |
| K-DESIGN-05 | Cercul negru cu sageata e cel mai contrastant element de pe ecranul luminos, peste butonul primar | MEDIU |

**Ce **nu** e o gasire, si merita spus:** perechile text/fundal din paleta
`Tema` sunt bine aparate. Am extras din `.slint` toate cele 252 de locuri unde
un `Text` sau `TextInput` isi pune `color:` explicit, am aflat fundalul fiecaruia
urmarind stiva de elemente, si am calculat contrastul in ambele moduri:
**niciunul sub 4,5:1**. Cele 10 texte fara `color:` propriu sunt toate
`visible: false` sau cu text gol. Testele din `jetoane.rs` (`PERECHI`,
`TREPTE`, `ABATERI`) fac treaba pentru care au fost scrise.

---

## K-DESIGN-01 — Bara laterala ramane neagra in tema luminoasa, si amesteca doua palete

**Gravitate:** MARE (o cincime din latimea ecranului nu urmeaza tema aleasa;
pe ea, elementele temei luminoase ies alb orbitor pe negru)

**Unde:**
- `rust/fereastra/src/jetoane.rs:193-217` — `struct Spatiu` si `pub const SPATIU`:
  **o singura paleta**, fara varianta luminoasa. `rand: 0x0d1324`,
  `text: 0xeef1ff` — intunecate prin constructie.
- `rust/fereastra/ui/comune.slint:427-436` — globalul `Spatiu`, cu propriile
  `text`, `text-secundar`, `text-tert`, `rand`, `rand-hover`, `rand-ales`,
  `linie`, `accent`, `pe-accent`, paralel cu `Tema`.
- `rust/fereastra/ui/comune.slint:1564-1870` — `BaraLaterala`: randurile zonelor
  se deseneaza din `Spatiu`, dar comutatoarele din josul ei (`ButonTema`
  `:1834`, `ButonLimba` `:1835`) si sfatul (`ZonaSfat`) se deseneaza din `Tema`.

**Ce se vede:** alegi tema luminoasa si bara laterala de 250 px, pe toata
inaltimea ferestrei, ramane neagra. In coltul din stanga jos, comutatoarele de
tema si de limba sunt desenate cu albastrul si albul temei luminoase, peste
fundalul negru al barei; la hover, sfatul „Tema: luminos sau intunecat" apare ca
un dreptunghi **alb cu text negru**, lipit de marginea ferestrei, peste negru.

**Capturi:**
- `capturi/app-lista-scara2-luminos.png` — aplicatia adevarata, tema luminoasa,
  scara 2. Bara neagra, restul alb.
- `capturi/sfat-pe-bara-luminos-scara2.png` — decupajul coltului: pastila alba
  si comutatoarele albastre pe negru.
- de comparat cu `capturi/app-lista-scara2-intunecat.png`, unde nimic nu sare
  in ochi, fiindca acolo cele doua palete se potrivesc din intamplare.

**Cum se reproduce:**
```
Xvfb :99 -screen 0 2880x1800x24 &
DISPLAY=:99 SLINT_SCALE_FACTOR=2 rust/target/proba/gmotion-ui \
    --sursa referinta/instantanee/previzualizare.json --tema luminos
```
sau, in aplicatie, butonul-soare din josul barii.

**Siguranta:** CONFIRMAT (captura din aplicatia adevarata plus cele doua
definitii de paleta).

**De stiut inainte de reparatie:** e pe jumatate voit. `curand.slint:48-50`
spune explicit de ce butonul „inapoi" al ecranului „In curand" e desenat de mana
si nu luat din `comune`: *„acela isi ia culorile din tema, si pe cer ar fi alb pe
alb in modul luminos"*. Deci bara e gandita ca „spatiu cosmic", mereu intunecat,
peste care sta marca. Problema nu e ca bara e intunecata, ci ca **jumatate din ce
sta pe ea nu stie asta**: comutatoarele si sfatul au fost puse acolo mai tarziu
(Mihai, 2026-12-11) si trag din `Tema`. Fie bara devine o suprafata a temei, fie
tot ce sta pe ea trece pe `Spatiu` — si atunci `Spatiu` are nevoie de jetoanele
care azi vin din `Tema` (contur de focus, apasat, fundal de sfat).
**Schimba ce se vede: alegerea lui Mihai.**

---

## K-DESIGN-02 — Paleta `SPATIU` nu e verificata de niciun test, si o pereche e sub AA

**Gravitate:** MARE (jetoanele barii laterale, ale meniului si ale ecranelor
„In curand" n-au nicio plasa de siguranta; una din perechile lor cade deja)

**Unde:**
- `rust/fereastra/src/jetoane.rs:206-216` — `pub const SPATIU`.
- `rust/fereastra/src/jetoane.rs:612` — `const MODURI: [(&str, &Paleta); 2] =
  [("intunecat", &INTUNECAT), ("luminos", &LUMINOS)]`. Toate testele de contrast
  (`fiecare_pereche_text_fundal_trece_contrastul_aa_in_ambele_moduri`,
  `treptele_de_suprafata_se_vad_una_pe_alta_in_ambele_moduri`,
  `abaterile_acceptate_sunt_tot_peste_minimul_notat`) merg pe `MODURI`.
  `SPATIU` nu apare in niciunul: `grep -n SPATIU rust/fereastra/src/jetoane.rs`
  da **o singura linie**, definitia.

**Contrastele reale ale paletei `SPATIU`** (WCAG 2.1, calculate peste valorile
de la `:206`):

| text | pe `rand` | pe `rand-hover` | pe `rand-ales` |
|---|---|---|---|
| `text` (`0xeef1ff`) | 16,43:1 | 14,29:1 | 13,59:1 |
| `text-secundar` (`0xa3acd0`) | 8,25:1 | 7,17:1 | 6,82:1 |
| `text-tert` (`0x7d87ab`) | 5,22:1 | **4,54:1** | **4,32:1 — sub AA** |
| `accent` (`0xfbbf24`) | 11,08:1 | 9,63:1 | 9,16:1 |

**Cum se reproduce:**
```
python3 -I - <<'PY'
import re, pathlib
s = pathlib.Path("rust/fereastra/src/jetoane.rs").read_text().splitlines()
P = {}
for l in s[205:]:
    if l.strip() == "};": break
    m = re.match(r'\s*([\w_]+)\s*:\s*0x([0-9a-fA-F]+)\s*,', l)
    if m: P[m.group(1)] = int(m.group(2), 16)
def lum(v):
    def c(x):
        x /= 255
        return x/12.92 if x <= 0.04045 else ((x+0.055)/1.055)**2.4
    return 0.2126*c((v>>16)&255) + 0.7152*c((v>>8)&255) + 0.0722*c(v&255)
def k(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la+0.05)/(lb+0.05)
print(round(k(P["text_tert"], P["rand_ales"]), 2))   # 4.32
print(round(k(P["text_tert"], P["rand_hover"]), 2))  # 4.54
PY
```

**Siguranta:** CONFIRMAT pentru cifre si pentru lipsa testului. **PRESUPUS**
pentru cat de des se vede: azi `Spatiu.text-tert` apare o singura data
(`curand.slint:101`, insigna „IN CURAND"), si acolo nu sta pe `rand-ales`, ci
direct pe cerul cu stele — adica pe un fundal care **nu e niciun jeton**, deci
nici masurabil, nici pazit. Perechea de 4,32:1 nu se vede azi nicaieri; ea
spune ca paleta are deja o valoare care nu trece, si ca nimic n-ar prinde-o.

**Reparatie propusa:** `SPATIU` intra in testele de contrast cu propriile ei
perechi (text/secundar/tert pe rand, rand-hover, rand-ales; `pe-accent` pe
`accent`), iar insigna de pe cer fie primeste un fundal din paleta, fie trece
pe `Spatiu.text-secundar` (8,25:1). Nu schimba ce se vede azi.

---

## K-DESIGN-03 — Sfatul comutatorului de tema acopera randul de deasupra si iese din bara

**Gravitate:** MEDIU

**Unde:** `rust/fereastra/ui/comune.slint:811-856` (`Sfat` si `ZonaSfat`),
asezate peste `BaraLaterala` (`:1826-1840`).

**Ce se vede:** cu mouse-ul pe butonul de tema, sfatul „Tema: luminos sau
intunecat" se deschide **in sus**, acopera randul „Ajutor F1", si depaseste
latimea barii (250 px): in tema luminoasa, un dreptunghi alb care incepe la
x = 40 px si se termina la 365 px, adica peste marginea barii.

**Captura:** `capturi/sfat-pe-bara-luminos-scara2.png`.

**Cum se reproduce:** aplicatia la 1440x900 sau mai mare, mouse-ul pe
butonul-soare din josul barii laterale.

**Siguranta:** CONFIRMAT (captura din aplicatia adevarata).

---

## K-DESIGN-04 — Trei accente pe acelasi rand, in antetul editorului

**Gravitate:** MEDIU (nu stii care culoare inseamna „apasa aici")

**Unde:** `rust/fereastra/ui/editor.slint`, randul antetului celor doua panouri:
- `Tema.before` (chihlimbar) pe eticheta „Before"
- `Tema.after` (albastru) pe eticheta „After"
- `Tema.tine` (mov, `pe-tine` pe el) pe pastila „editabil"
- `Tema.accent` (albastru de buton) pe „In plan", in acelasi rand de sus

**Ce se vede:** pe un singur rand de 40 px inaltime stau patru culori tari:
chihlimbar, albastru-rol, mov, albastru-buton. Albastrul rolului „After" si
albastrul butonului „In plan" sunt apropiate dar nu egale, iar movul lui
„editabil" nu apare nicaieri altundeva pe ecran.

**Captura:** `capturi/app-editor-scara2-luminos.png` (randul de sus),
`capturi/editor-1440-luminos-ro.png`.

**Siguranta:** CONFIRMAT (vizual, scara 2).

**Reparatie propusa:** „editabil" si „doar citire" sunt o pereche (vezi
K-DESIGN-11 din `texte.md`) si ar trebui sa foloseasca jetoanele rolului
(`before` / `after`) sau o pereche neutra, nu un al treilea accent.
**Schimba ce se vede: alegerea lui Mihai.**

---

## K-DESIGN-05 — Cercul cu sageata, cel mai negru lucru de pe ecranul luminos

**Gravitate:** MEDIU (ierarhie vizuala pe dos)

**Unde:** `rust/fereastra/ui/editor.slint:1079-1090` — butonul rotund dintre
panouri (`background: r.diferenta == root.diferenta-curenta ? Tema.text : ...`):
pe diferenta curenta, fundalul butonului e **`Tema.text`**, adica culoarea
textului, si sageata din el e `Tema.fundal`.

**Ce se vede:** in tema luminoasa, un disc negru plin de 28 px, pe fundalul
galben pal al blocului. E cel mai contrastant element al ecranului — peste
butonul primar „In plan", care e albastru. Ochiul merge intai la el.

**Captura:** `capturi/blocuri-nealiniate-scara2.png` (dreapta).

**Siguranta:** CONFIRMAT (vizual, scara 2, plus linia din `.slint`).

**Reparatie propusa:** pe diferenta curenta, `Tema.accent` cu `pe-accent`, ca
restul butoanelor primare, nu `Tema.text`.
**Schimba ce se vede: alegerea lui Mihai.**
