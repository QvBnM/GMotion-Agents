# Audit design — texte, traduceri, punctuatie

**Data:** 2026-12-18 · **Etapa:** 54 (`etape/54-design-fereastra.md`)
**Zona:** `rust/fereastra/src/texte.rs` (394 de campuri x 2 limbi), sirurile
scrise direct in `rust/fereastra/ui/*.slint`, regula din
`docs/agenti/fereastra.md`
**HEAD:** `eb2ef0a269bba03cf3ca59bb2f99d8e453a82c65`

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-DESIGN-06 | In engleza, „Not sent" numeste starea „nu e in plan", iar sfatul starii opuse spune tot „not sent yet" | MARE |
| K-DESIGN-07 | 81 de siruri pentru om scrise direct in `.slint`; poarta le scuteste pe toate | MARE |
| K-DESIGN-08 | Aceleasi taste, scrise „ctrl j k" in lista si „Ctrl J K" in editor | MARE |
| K-DESIGN-09 | Categoriile „Doar in Before" si „Extra": jumatate din pereche numita dupa rol, jumatate nu | MEDIU |
| K-DESIGN-10 | Grupul „TOATE" din lista bazelor nu contine toate bazele | MEDIU |
| K-DESIGN-11 | „doar citire" (text gri) si „editabil" (pastila mov): acelasi rol, doua forme | MEDIU |
| K-DESIGN-12 | Trei numaratori ale aceluiasi lucru, doua dintre ele pe acelasi ecran | MEDIU |
| K-DESIGN-13 | „Before ?" / „After ?": semn de intrebare cu spatiu inainte, concatenat in `.slint` | MEDIU |
| K-DESIGN-14 | Puncte de suspensie in doua feluri (`…` si `...`) pe acelasi ecran | MIC |
| K-DESIGN-15 | „Ctrl+Enter" cu plus, „Ctrl H" / „Ctrl F" fara | MIC |
| K-DESIGN-16 | „Space" ramane „Space" in romana | MIC |
| K-DESIGN-17 | Sfaturi scrise ca si cum ar continua o eticheta, folosite si singure | MIC |
| K-DESIGN-18 | Punctuatia sfaturilor: 3 cu punct, 20 fara | MIC |
| K-DESIGN-19 | Antetul coloanei: spatierea facuta cu doua spatii in text | MIC |
| K-DESIGN-20 | Numele produsului scris in trei feluri: `gmotion`, `gMotion`, `GMotion` | MIC |

**Ce **nu** e o gasire:** cele doua tabele de texte sunt complete si sincrone —
394 de campuri in `RO`, 394 in `EN`, niciunul lipsa intr-o parte. Nicio valoare
engleza nu contine cuvinte romanesti ramase netraduse. Cele 27 de campuri
identice in ambele limbi sunt in marea lor parte corecte (`Before`, `After`,
`Deploy`, `Export CSV`, `Impact`, numele tastelor).

---

## K-DESIGN-06 — In engleza, doua stari opuse ale deploy-ului poarta aceleasi cuvinte

**Gravitate:** MARE (ecranul de deploy; cuvintele spun contrariul starii)

**Unde:**
- `rust/fereastra/src/texte.rs:578` — `neintrodus: RO "Neintrodus" / EN "Not sent"`
- `rust/fereastra/src/texte.rs:849` — `sfat_deploy_neintrodus: RO "nu e in planul
  de deploy" / EN "not in the deploy plan"` (sfatul **aceleiasi** stari)
- `rust/fereastra/src/texte.rs:846` — `sfat_deploy_pregatit: RO "e in planul de
  deploy, inca netrimis" / EN "in the deploy plan, **not sent yet**"` (sfatul
  starii **opuse**)

**Ce se vede:** in panoul de detalii, un obiect care **nu e in plan** are pastila
„Deploy: Not sent". Un obiect care **e in plan** are, la hover, „in the deploy
plan, not sent yet". Pentru cineva care citeste engleza, ambele spun „nu s-a
trimis" — iar diferenta dintre ele (in plan / in afara planului) e exact ce
trebuie sa se vada pe ecranul de dinaintea scrierii scripturilor. In romana
perechea e corecta: „Neintrodus" fata de „e in planul de deploy".

**Captura:** `capturi/lista-1440-luminos-en.png` — pastila „Deploy: Not sent"
in panoul din dreapta.

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura_lista \
    ../referinta/instantanee/previzualizare.json \
    CharismaERP_Referinta CharismaERP_Client1 /tmp/x.png \
    dbo.uspReproceseazaFacturi --tema luminos --limba en
```

**Siguranta:** CONFIRMAT (cele trei linii din `texte.rs` plus captura).

**Reparatie propusa:** `neintrodus` EN devine „Not in plan" (perechea romaneasca
spune deja asta). **Schimba un text vizibil: alegerea lui Mihai.**

---

## K-DESIGN-07 — 81 de siruri pentru om scrise direct in `.slint`, pe care poarta le lasa sa treaca

**Gravitate:** MARE (regula din `docs/agenti/fereastra.md` e ocolita sistematic,
iar verificarea care ar trebui s-o apere nu le vede)

**Unde:** `unelte/verifica.sh:593-618`, pasul „niciun text pentru om scris direct
in .slint". Testul cere `re.search(r"[A-Za-z]{2,}", continut)` si scuteste
explicit ce se potriveste cu `TASTE`. Deci trece orice sir fara doua litere la
rand, si orice sir care arata a nume de tasta.

**Ce scapa, numarat pe `rust/fereastra/ui/*.slint`:** 81 de siruri in 54 de
forme. Cele care se vad:

| Sir | De cate ori | Unde (primele) |
|---|---|---|
| `'+'` | 5 | `editor.slint:761`, `editor.slint:1840`, `lista.slint:563` |
| `' / '` | 4 | `conectare.slint:580`, `editor.slint:944`, `editor.slint:962` |
| `'✓'` | 3 | `conectare.slint:356`, `editor.slint:1113`, `editor.slint:1718` |
| `' ?'` | 3 | `conectare.slint:1086`, `conectare.slint:1088` |
| `'Ctrl B'` | 2 | `editor.slint:1607`, `editor.slint:2012` |
| `'Ctrl E' 'Ctrl Z' 'Ctrl O' 'Ctrl J K' 'Ctrl R' 'Ctrl I' 'Ctrl P'` | 1 fiecare | `editor.slint:1940`, `:1942`, `:1953`, `:2012` |
| `'ctrl j k' 'ctrl r' 'ctrl i' 'ctrl o' 'ctrl h' 'ctrl f'` | 1 fiecare | `lista.slint:2089` |
| `'0 / 0'` | 1 | `editor.slint:1875` |
| sageti si triunghiuri: `↑ ↓ ← ‹ › « » ▾ ▸ ▼ ▲ ◆ ⇅ →` | 14 | peste tot |
| separatori: `'·' ' ·' '· ' '  ·  ' '\u{00b7} '` | 8 | `conectare.slint`, `deploy.slint`, `lista.slint` |
| liniute: `'–'` (en dash), `'— '` (em dash), `'−'` (minus) | 4 | `lista.slint:1884-1888`, `editor.slint:1389` |

**Cum se reproduce:**
```
python3 -I - <<'PY'
import glob, re
LITERAL = re.compile(r'"(?:[^"\\]|\\.)*"')
TASTE = re.compile(r'^(?:(?:ctrl|shift|alt|esc|enter|tab|f\d{1,2}|[a-z])\b\s*)+$', re.I)
n = 0
for f in sorted(glob.glob("rust/fereastra/ui/*.slint")):
    for nr, l in enumerate(open(f, encoding="utf-8"), 1):
        if "text-permis" in l or l.lstrip().startswith(("//", "import")): continue
        if not re.search(r"\b(?:text|t|gol|title)\s*:", l): continue
        for m in LITERAL.finditer(l):
            c = m.group(0)[1:-1]
            if c.strip() and not (re.search(r"[A-Za-z]{2,}", c) and not TASTE.match(c.strip())):
                print(f"{f}:{nr}: {c!r}"); n += 1
print(n)
PY
```

**Siguranta:** CONFIRMAT (numarate mecanic; poarta ruleaza verde pe ele).

**De ce conteaza:** trei consecinte vizibile, fiecare cu gasirea ei mai jos —
tastele in doua capitalizari (K-DESIGN-08), „Before ?" (K-DESIGN-13), si
separatorii scrisi in cinci feluri (`consecventa.md`, K-DESIGN-25).

---

## K-DESIGN-08 — Aceleasi taste, doua capitalizari, pe doua ecrane

**Gravitate:** MARE (bara de jos e acelasi element, cu acelasi rol, si arata
altfel dupa ecranul pe care esti)

**Unde:**
- `rust/fereastra/ui/lista.slint:2089` — `"ctrl j k"`, `"ctrl r"`, `"ctrl i"`,
  `"ctrl o"`, `"ctrl h"`, `"ctrl f"` — **minuscule**
- `rust/fereastra/ui/editor.slint:2012` — `"Ctrl J K"`, `"Ctrl R"`, `"Ctrl I"`,
  `"Ctrl B"`, `"Ctrl P"` — **majuscule**
- iar in `texte.rs` exista deja campurile pentru asta, nefolosite de ele:
  `tasta_ctrl_f` (`:711`), `tasta_harta` (`:746`), `tasta_cauta` (`:747`),
  `tasta_ajutor` (`:748`)

**Ce se vede:** in lista, bara de jos scrie „ctrl j k obiect · clic detalii ·
enter deschide · ctrl r revizuit"; deschizi un obiect si aceeasi bara scrie
„Ctrl J K obiect · Ctrl (Shift) N diferenta · Ctrl R revizuit". Pe acelasi
ecran al listei, campul de cautare arata insigna **`Ctrl F`** cu majuscula, iar
bara de jos **`ctrl f`** cu minuscula.

**Capturi:**
- `capturi/bara-jos-lista-minuscule-scara2.png` (aplicatia adevarata, scara 2)
- `capturi/bara-jos-editor-majuscule.png`
- `capturi/app-lista-scara2-luminos.png` — `Ctrl F` in camp si `ctrl f` in bara,
  in aceeasi imagine

**Cum se reproduce:** aplicatia pe instantaneul de previzualizare; compara
randul de jos in lista si dupa Enter pe un obiect.

**Siguranta:** CONFIRMAT (linii si capturi).

---

## K-DESIGN-09 — „Doar in Before" si „Extra": jumatate din pereche numita dupa rol

**Gravitate:** MEDIU

**Unde:**
- `rust/fereastra/src/texte.rs:782` — `categorie_doar_martor: RO "Doar in Before" / EN "Only in Before"`
- `rust/fereastra/src/texte.rs:783` — `categorie_doar_modificata: RO "Extra" / EN "Extra"`

**Ce se vede:** randul de filtre din capul listei: „Modificate · Doar in Before ·
**Extra** · Identice · Criptate". Cele doua categorii sunt simetrice (obiecte
numai intr-o parte), dar una isi spune partea si cealalta nu. Numele intern o
confirma: `categorie_doar_modificata` — adica „doar in After".

`docs/agenti/fereastra.md` spune raspicat: *„Denumirile celor doua parti sunt
«Before» si «After», in ambele limbi (Mihai, 2026-11-25; inainte «Martor» /
«Modificata», care induceau in eroare)"*. „Extra" e ultima ramasita a vechii
numiri, scapata de redenumire.

**Captura:** `capturi/lista-1440-intunecat-ro.png` si
`capturi/lista-1440-luminos-en.png` (randul de sus).

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** „Doar in After" / „Only in After".
**Schimba un text vizibil: alegerea lui Mihai.**

---

## K-DESIGN-10 — Grupul „TOATE" nu contine toate bazele

**Gravitate:** MEDIU (cine cauta o baza sub „TOATE" n-o gaseste acolo)

**Unde:**
- `rust/fereastra/src/texte.rs:737-738` — `grup_recente: "RECENTE"`,
  `grup_toate: "TOATE"` / `"ALL"`
- `rust/fereastra/src/model_conectare.rs:501-506` — `rest` e construit ca
  `parte.baze.iter().filter(|b| !recente.contains(b))`, iar `recente.extend(rest)`
- `rust/fereastra/ui/conectare.slint:386` — titlul grupului al doilea

**Ce se vede:** lista bazelor are doua grupe. Sub „RECENTE" stau cele folosite
ultima oara; sub „TOATE" stau **toate celelalte**, fara ele. Cu 14 baze si 2
recente, grupul „TOATE" are 12 randuri, si cele doua baze cu care ai lucrat ieri
lipsesc din el.

**Captura:** `capturi/conectare-1440-intunecat.png` — in stanga, CharismaDev si
CharismaTest sunt sub „RECENTE" si nu mai apar sub „TOATE".

**Cum se reproduce:**
```
cd rust && ./target/release/examples/captura_conectare /tmp/x.png
```
(exemplul are recente in starea lui de proba)

**Siguranta:** CONFIRMAT (cod plus captura).

**Reparatie propusa:** titlul devine „RESTUL" / „THE REST", sau grupul al doilea
le repeta pe cele recente. Prima e mai ieftina.
**Schimba un text vizibil: alegerea lui Mihai.**

---

## K-DESIGN-11 — „doar citire" si „editabil": acelasi rol, doua forme cu totul diferite

**Gravitate:** MEDIU

**Unde:** antetul celor doua panouri ale editorului, `rust/fereastra/ui/editor.slint`:
panoul Before primeste un lacat plus textul gri „doar citire"; panoul After
primeste o pastila plina, mov (`Tema.tine` / `Tema.pe-tine`), cu „editabil".

**Ce se vede:** doua etichete care raspund la aceeasi intrebare („pot scrie
aici?"), una desenata ca text secundar cu pictograma, cealalta ca insigna
colorata plina. Nu se citesc ca pereche; movul pastilei nu mai apare nicaieri pe
ecran (vezi si K-DESIGN-04 in `culori-si-teme.md`).

**Captura:** `capturi/editor-1440-luminos-ro.png`,
`capturi/app-editor-scara2-luminos.png` (randul antetelor).

**Siguranta:** CONFIRMAT (vizual, scara 2).

**Schimba ce se vede: alegerea lui Mihai.**

---

## K-DESIGN-12 — Trei numaratori ale aceluiasi lucru, doua pe acelasi ecran

**Gravitate:** MEDIU

**Unde si ce scrie:**
- lista, bara de sus: **„0/8 revizuite · 0 in plan"** (8 = toate categoriile
  fara identice)
- lista, antetul coloanei: **„Obiect 6 nerevizuite din 6"** (6 = filtrul curent)
- editor, panoul „Obiecte", jos: **„6 nerevizuite din 6"**
- editor, coltul din dreapta jos: **„obiectul 1 din 6"**

**Ce se vede:** in editor, ultimele doua stau pe acelasi rand de jos, la 1300 px
una de alta: in stanga „6 nerevizuite din 6", in dreapta „obiectul 1 din 6".
Aceeasi multime, doua formulari, doua ordini ale cifrelor. In lista, bara de sus
numara pe tot setul (8) si antetul numara pe filtru (6), fara ca ceva sa spuna
care e care.

**Captura:** `capturi/doua-numaratori-editor-scara2.png` (randul de jos intreg,
aplicatia adevarata, scara 2); `capturi/app-lista-scara2-luminos.png` pentru 0/8
si 6 din 6.

**Siguranta:** CONFIRMAT.

---

## K-DESIGN-13 — „Before ?" si „After ?": semn de intrebare cu spatiu inainte, pus in `.slint`

**Gravitate:** MEDIU (primul ecran al aplicatiei; arata a greseala de tipar)

**Unde:** `rust/fereastra/ui/conectare.slint:1086` si `:1088` —
`root.sursa.eticheta + " ?"`, respectiv `root.baza.eticheta + " ?"`.

**Ce se vede:** la pornire, inainte de a alege bazele, in josul ecranului de
conectare scrie **„Before ? → After ?"**. Spatiul dinaintea semnului de intrebare
nu e romanesc si nu e englezesc (e regula franceza), iar enuntul nu spune nimic:
nu e o intrebare, e un loc gol.

**Captura:** `capturi/app-conectare-scara2-intunecat.png` si
`capturi/app-conectare-ales-scara2-intunecat.png` (coltul din stanga jos).

**Cum se reproduce:** porneste aplicatia pe instantaneu si nu alege nicio baza.

**Siguranta:** CONFIRMAT (aplicatia adevarata, scara 2).

**Reparatie propusa:** un text din `texte.rs` („Before: nealeasa"), ca sa treaca
si prin engleza. Vezi si K-DESIGN-07: asa a ajuns sirul in `.slint`.

---

## K-DESIGN-14 — Puncte de suspensie in doua feluri, pe acelasi ecran

**Gravitate:** MIC

**Unde, in `texte.rs`:**

| Cu `…` (U+2026) | Cu `...` (trei puncte) |
|---|---|
| `:491` `actualizare_se_cauta` „Caut actualizari…" | `:681` `verifica_in_lucru` „Se verifica..." |
| `:505` `alege_fisierul` „Alege fisierul…" | `:709` `numele_obiectului` „Numele obiectului..." |
| `:506` `alege_folderul` „Alege folderul…" | `:722` `alege_scurt` „Alege..." |
| `:574` `offline_calculez` „Se pregateste editorul…" | `:873` `compar_in_curs` „Compar..." |

**Pe acelasi ecran:** `deploy.slint` foloseste si `Texte.alege-folderul`
(„Alege folderul…") si `Texte.alege-scurt` („Alege...") si
`Texte.verifica-in-lucru` („Se verifica..."). `conectare.slint` foloseste si
`Texte.alege-fisierul` („Alege fisierul…") si `Texte.compar-in-curs`
(„Compar...").

**Captura:** `capturi/deploy-1440-luminos-ro.png` — butonul „Alege…" in panoul
din dreapta, „Se verifica..." in pasul 1.

**Siguranta:** CONFIRMAT.

---

## K-DESIGN-15 — „Ctrl+Enter" cu plus, „Ctrl H" si „Ctrl F" fara

**Gravitate:** MIC

**Unde:** `rust/fereastra/src/texte.rs:740` `tasta_compara: "Ctrl+Enter"`, fata
de `:711` `tasta_ctrl_f: "Ctrl F"`, `:746` `tasta_harta: "Ctrl H"`, `:747`
`tasta_cauta: "Ctrl F"`, `:724` `tasta_diferenta: "Ctrl (Shift) N"`.

**Ce se vede:** butonul „Compara **Ctrl+Enter**" pe ecranul de conectare, si
„Harta **Ctrl H**" in lista.

**Captura:** `capturi/conectare-1440-intunecat.png` (coltul din dreapta jos),
`capturi/app-lista-scara2-luminos.png` (butonul Harta).

**Siguranta:** CONFIRMAT.

---

## K-DESIGN-16 — „Space" ramane „Space" in romana

**Gravitate:** MIC

**Unde:** `rust/fereastra/src/texte.rs:712` — `tasta_space: RO "Space" / EN "Space"`.

**Ce se vede:** singurul nume de tasta netradus. Celelalte fie n-au traducere
(„Ctrl", „F1"), fie nu apar ca atare. In romana, „Spatiu".

**Siguranta:** CONFIRMAT.

---

## K-DESIGN-17 — Sfaturi scrise ca urmare a unei etichete, folosite si singure

**Gravitate:** MIC

**Unde:**
- `rust/fereastra/ui/lista.slint:604` — `Texte.impact-ridicat + " — " +
  Texte.sfat-impact-ridicat` → „Impact ridicat — multe obiecte depind de el…"
- `rust/fereastra/ui/lista.slint:1909` — **acelasi** `Texte.sfat-impact-ridicat`
  **singur** → „multe obiecte depind de el, iar schimbarea e mare: verifica-le
  dupa deploy"
- `rust/fereastra/ui/lista.slint:1903` — `Texte.sfat-revizuit` singur →
  „l-ai verificat (Ctrl+R)"
- `rust/fereastra/ui/conectare.slint:215` — `Texte.sfat-cauta-servere` singur →
  „cauta serverele SQL din retea"

**Ce se vede:** 15 din cele 23 de sfaturi incep cu litera mica, fiindca au fost
scrise ca sa continue o eticheta. Opt sunt folosite si asa, dar restul apar
singure, si atunci sfatul incepe cu litera mica fara nimic inaintea lui. Pe
ecranul de conectare, butonul de cautare a serverelor are sfatul „cauta
serverele SQL din retea" chiar langa butonul de tema, al carui sfat e „Tema:
luminos sau intunecat".

**Siguranta:** CONFIRMAT (cele patru linii din `.slint`).

---

## K-DESIGN-18 — Punctuatia sfaturilor: 3 cu punct, 20 fara

**Gravitate:** MIC

**Unde:** `texte.rs`. Cu punct final: `sfat_diferenta_curenta` (`:795`),
`sfat_before` (`:801`), `sfat_after` (`:802`). Fara: celelalte 20, inclusiv
`sfat_tema` (`:492`), `sfat_limba` (`:493`), `sfat_reseteaza_filtrele` (`:800`),
care sunt tot propozitii intregi.

**Siguranta:** CONFIRMAT (numarat).

---

## K-DESIGN-19 — Spatierea antetului de coloana facuta cu doua spatii in text

**Gravitate:** MIC

**Unde:** `rust/fereastra/src/texte.rs:585` — `obiect_cap: RO "Obiect  " / EN
"Object  "`, cu **doua spatii la sfarsit**, lipit apoi de `root.rezumat-lista`
(`lista.slint:1667`).

**Ce se vede:** „Obiect  5 nerevizuite din 6". Distanta dintre numele coloanei si
rezumat depinde de latimea spatiului in fontul fiecarei limbi, nu de o masura. Si
capul coloanei poarta trei lucruri deodata: numele, o stare si sageata de
sortare.

**Captura:** `capturi/lista-1440-intunecat-ro.png` (antetul tabelului).

**Siguranta:** CONFIRMAT.

---

## K-DESIGN-20 — Numele produsului scris in trei feluri

**Gravitate:** MIC

**Unde:**
- `rust/fereastra/ui/lista.slint:937`, `conectare.slint:844`, `curand.slint:14` —
  `titlu: "gmotion"` (`text-permis: marca`)
- `rust/fereastra/ui/deploy.slint:349` — `titlu: "gmotion — deploy"`
- marca desenata in bara laterala: **gMotion**
- `STARE.md`, release-urile si ecranul „Despre": **GMotion 4.80**

**Ce se vede:** bara de titlu a ferestrei si bara de activitati din Windows scriu
`gmotion`, iar la 20 px sub ea marca scrie `gMotion`. Titlurile sunt si
inconsecvente intre ele: deploy-ul adauga numele ecranului („gmotion — deploy"),
editorul numele obiectului („gmotion — uspFactura"), lista si conectarea nu
adauga nimic.

**Captura:** `capturi/app-lista-scara2-luminos.png` si
`capturi/app-editor-scara2-luminos.png` (bara de titlu, sus de tot).

**Siguranta:** CONFIRMAT.
