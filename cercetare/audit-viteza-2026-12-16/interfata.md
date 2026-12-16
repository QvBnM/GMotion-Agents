# Audit kamikaze de viteza — logica de interfata cu date multe

Data: 2026-12-16
Etapa: 52 (viteza fara placa video)
Zona: `rust/app` (lista, filtre, sortare, arbore, taburi, deploy) plus
logica fara randare din `rust/fereastra` (`model_lista`, `model_arbore`,
`model_deploy`, functiile `incarca_*` din `lib.rs`). Nu randarea, nu `.slint`.

Judecata e pe o masina fara placa video (randare software, deci firul
ferestrei e deja ocupat cu pictatul) si pe ~12.000 de obiecte.

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-VIT-UI-1 | Sortarea listei aloca doua `String` la fiecare comparatie (`cheie()` in comparator) | CRITIC |
| K-VIT-UI-2 | „Compara" copiaza tot codul ambelor baze ca sa porneasca firul de detalii | CRITIC |
| K-VIT-UI-3 | Ecranul de deploy cloneaza intregul corpus la fiecare redesenare | CRITIC |
| K-VIT-UI-4 | `marcheaza_deployate` + `pune_deploy`: O(n²) cu `format!` in bucla interioara | CRITIC |
| K-VIT-UI-5 | Ecranul de deploy reface planul, scripturile si `+N −M` la fiecare redesenare | CRITIC |
| K-VIT-UI-6 | Editorul: SHA-256 pe tot textul la fiecare redesenare, ca sa afle daca s-a schimbat | MARE |
| K-VIT-UI-7 | Editorul: patru copii complete ale textului obiectului pe redesenare | MARE |
| K-VIT-UI-8 | `are_cursor` si `probleme_text_final`: segmentare si parsare completa pe redesenare | MARE |
| K-VIT-UI-9 | Filtrul listei aloca `id().to_lowercase()` pentru fiecare obiect, la fiecare tasta | MARE |
| K-VIT-UI-10 | Bataia de 120 ms reface indexul pe chei si redeseneaza tot cat sosesc detaliile | MARE |
| K-VIT-UI-11 | `in_plan()` construieste un `Vec` de chei doar ca sa fie numarat, de 3-4 ori pe redesenare | MEDIU |
| K-VIT-UI-12 | `set_mai_multe_baze`: `BTreeSet` peste toate obiectele la fiecare redesenare a listei | MEDIU |
| K-VIT-UI-13 | `j` / `k` in editor reconstruieste tot arborele si toate cheile vizibile | MEDIU |
| K-VIT-UI-14 | `contoare_tipuri` / `progres_revizuire` / `contoare_stari` chemate de mai multe ori pe redesenare | MEDIU |
| K-VIT-UI-15 | `format!("{c:?}")` pe comanda, cu textul final intreg, inainte de taiere la 200 de caractere | MEDIU |
| K-VIT-UI-16 | Lista pasilor de deploy se reface integral la fiecare tasta in cautarea ecranului | MEDIU |
| K-VIT-UI-17 | Recompararea cloneaza toata lista, si salvarea cloneaza textele finale de 3 ori | MIC |
| K-VIT-UI-18 | Memorarea previzualizarii compara doua texte intregi in loc de amprente | MIC |

Masuratorile marcate „masurat" vin din doua micro-bancuri scrise pentru
auditul asta, compilate cu `rustc -O` si rulate in container, pe 12.000 de
obiecte cu nume realiste (`usp_Nume_Lung_De_Procedura_000123`, 3 baze
comparate). Nu sunt in repo; comanda e data la fiecare gasire ca sa se poata
reface. Procesorul containerului e mai rapid decat un Windows Server fara
placa video: cifrele de acolo sunt de asteptat de 2-4 ori mai mari.

`rust/app/examples/masura_ui` ar fi masurat drumul intreg; compilarea lui pe
profilul `proba` a stat blocata tot auditul pe lacatul `rust/target`, ocupat
de celelalte trei agenti. Unde scrie „estimat", nu s-a masurat.

---

## K-VIT-UI-1 — Sortarea listei aloca doua `String` la fiecare comparatie

**Gravitate:** CRITIC

**Unde:** `rust/fereastra/src/model_lista.rs:961` (in `recalculeaza`), plus
`rust/fereastra/src/model_lista.rs:255` (`Obiect::cheie`) si `:249`
(`Obiect::id`).

**Ce se intampla:** departajarea stabila a sortarii e
`c.then_with(|| o[a].cheie().cmp(&o[b].cheie()))`. `cheie()` intoarce
`(String, String)` si cheama `id()`, care e un `format!("{}.{}", schema,
nume)`. Deci **fiecare comparatie** a sortarii aloca patru `String` (doua pe
fiecare parte) si formateaza doua. La 12.000 de randuri sortarea face ~170.000
de comparatii, deci ~680.000 de alocari si 340.000 de `format!` la fiecare
`recalculeaza`.

`recalculeaza` ruleaza la **fiecare** tasta din cautare (`cauta` →
`recalculeaza`), la fiecare filtru (zece functii `filtreaza_*`), la fiecare
clic pe antet (`sorteaza`), la `vederea_implicita`, la `restrange_la`, la
`preia_vederea`, la `pune_stari_multe` si la `detalii_sosite` cand ordinea e
„Linii" sau „Difera in".

Acelasi tipar, mai mic, in restaurarea selectiei de la sfarsitul lui
`recalculeaza` (`:969`) si in `selecteaza_cheie` (`:466`) /
`preia_vederea` (`:509`): `position(|&i| self.obiecte[i].cheie() == c)`
aloca doua `String` pentru fiecare candidat pana gaseste.

**Cost:** masurat. Sortare pe 12.000 de obiecte, ordinea implicita (Scor) cu
departajarea de acum: **26,5 ms**. Aceeasi sortare cu departajare pe
`(&baza, &schema, &nume)`, fara alocare: **2,3 ms**. Deci ~24 ms aruncati la
fiecare tasta, numai aici. Pe Windows Server, estimat 70-120 ms pe tasta —
adica exact „imaginea e sacadata" cand scrii in cautare.

```
rustc -O /tmp/.../m.rs && ./m     # micro-bancul auditului, sectiunea 2
```

**Cum se reproduce:** comparare cu ~12.000 de obiecte, ecranul listei, scrii
repede in campul de cautare. Fiecare tasta plateste filtrul + sortarea
completa.

**Siguranta:** CONFIRMAT (cod citit, cost masurat pe aceeasi forma de date).

**Reparatie propusa:** departajarea sa nu mai construiasca chei. Varianta
minima, fara schimbare de structura: `.then_with(|| (&o[a].baza, &o[a].schema,
&o[a].nume).cmp(&(&o[b].baza, &o[b].schema, &o[b].nume)))` — ordinea rezultata
e identica (verificat in micro-banc cu `assert_eq!` pe vectorul de indici,
fiindca `baza` apoi `schema.nume` compara la fel ca `(baza, format!("{schema}.{nume}"))`
cat timp `schema` nu contine `.`). Varianta curata: `Obiect` sa tina `id:
String` precalculat la construire (se construieste o data, in `noua_cu`), iar
`id()` sa intoarca `&str` si `cheie()` `(&str, &str)`. Asta repara dintr-o
lovitura si K-VIT-UI-9, -11, -12 si -13.

---

## K-VIT-UI-2 — „Compara" copiaza tot codul ambelor baze ca sa porneasca firul de detalii

**Gravitate:** CRITIC

**Unde:** `rust/app/src/stare.rs:1976` (`porneste_detalii`) →
`rust/app/src/rutare.rs:963` (`Aplicatie::lucrari_detalii`), campurile
`a: a.afisare.clone(), b: b.afisare.clone()` la `rutare.rs:972-973`.

**Ce se intampla:** la terminarea compararii, `primeste_compararea`
(`stare.rs:737`) cheama `porneste_detalii(&app)` **pe firul ferestrei**.
Acesta construieste un `Vec<LucruDetalii>` cu cate o copie a textului din
ambele parti pentru **fiecare obiect modificat fara detalii** — adica, la
prima comparare, pentru toate. `ObiectPregatit` tine textul in `definitie` si
`afisare` (`module/diff-obiecte/src/comparare.rs:115-141`), deci `afisare` e
textul intreg al obiectului.

Pe instantaneul de proba de 12.000 de obiecte generat cu
`unelte/genereaza-mare.py` (57 MB JSON) asta inseamna zeci de MB alocati si
copiati sincron, inainte ca fereastra sa apuce sa deseneze ecranul de
rezultate. Dupa aceea firul lucrator mai cloneaza o data cheia la fiecare
trimitere (`stare.rs:1981`).

**Cost:** estimat. Nu s-a masurat (vezi nota despre `masura_ui`), dar e o
copie completa a corpusului: la ~5 KB de obiect, ~120 MB de `memcpy` plus
~24.000 de alocari, pe firul ferestrei. Pe o masina care randeaza software,
asta e si presiune pe latimea de banda a memoriei, nu doar timp.

**Cum se reproduce:** „Compara" pe o baza mare, prima data. Fereastra sta pe
formular pana se termina copia.

**Siguranta:** CONFIRMAT ca se intampla (cod citit); marimea e estimata.

**Nota — legatura cu etapa 41:** „prima apasare pe Compara nu ma baga in
ecran" e exact forma pe care o ia o pauza lunga intre terminarea compararii
si prima desenare: omul mai apasa o data pentru ca nu s-a intamplat nimic.
Reconcilierea de la 120 ms (etapa 41) repara simptomul de ecran, dar nu si
pauza. `K-VIT-UI-2` e cel mai probabil candidat pentru pauza aia.

**Reparatie propusa:** firul de detalii sa primeasca `Arc<Baza>` pentru sursa
si pentru fiecare tinta, plus lista de chei de calculat, nu textele copiate.
`LucruDetalii` devine `{ cheie, setari }` si `calculeaza` ia textele din
`Arc`-uri. `Baza` e `BTreeMap<String, ObiectPregatit>`; `Arc<Baza>` se
imparte intre `Aplicatie` si fir fara nicio copie.

---

## K-VIT-UI-3 — Ecranul de deploy cloneaza intregul corpus la fiecare redesenare

**Gravitate:** CRITIC

**Unde:** `rust/app/src/main.rs:1288-1291`:

```rust
let sursa = app.sursa().clone();
let tinte = app.tinte().to_vec();
let texte_finale = app.texte_finale();
```

**Ce se intampla:** `sursa()` e `&Baza` = `&BTreeMap<String, ObiectPregatit>`
cu toate obiectele referintei, fiecare cu `definitie` **si** `afisare`.
`tinte()` e `&[(String, Baza)]` — acelasi lucru pentru fiecare baza comparata.
Amandoua se cloneaza **la fiecare redesenare** a ecranului de deploy: la
fiecare comanda, la fiecare bataie de 120 ms care aduce ceva, la fiecare clic
pe un pas.

`texte_finale()` (`rutare.rs:718` → `module/diff-obiecte/src/editare.rs:221`)
parcurge toate randurile si cloneaza textul final al fiecarui obiect care are
unul. Dupa un „Aplica toate" asta e inca o copie completa. Si se face de
**doua** ori: o data aici, o data in `deploy::Cheie::a_aplicatiei` prin
`amprenta_texte_finale` (`rutare.rs:571`), care in plus concateneaza toate
textele finale intr-un singur `String` si face SHA-256 pe el — tot la fiecare
redesenare.

**Cost:** estimat. Doua copii complete ale corpusului (sursa + tinte) plus doua
copii ale tuturor textelor finale plus un SHA-256 peste ele, de ~8 ori pe
secunda cat timp ecranul de deploy e deschis si bataia aduce ceva.

**Cum se reproduce:** pune ~12.000 de obiecte in plan („Toate in plan"), intra
pe ecranul de deploy, misca mouse-ul / apasa orice.

**Siguranta:** CONFIRMAT (cod citit; tipurile verificate in
`module/diff-obiecte/src/comparare.rs`).

**Reparatie propusa:** `deploy::ecran` primeste `&Baza` si `&[(String, Baza)]`
direct; copiile exista doar ca sa scape de conflictul de imprumut intre `app`
si `s.deploy` in `main.rs`. Se rezolva ca mai sus, cu destructurarea pe campuri
separate — tiparul e deja folosit la `main.rs:1128-1134` pentru
`asigura_planul`. `amprenta_texte_finale` sa se calculeze incremental (un
contor de versiune incrementat de `schimba_textul`), nu prin reconcatenarea
tuturor textelor.

---

## K-VIT-UI-4 — `marcheaza_deployate` + `pune_deploy`: O(n²) cu `format!` in bucla interioara

**Gravitate:** CRITIC

**Unde:** `rust/app/src/rutare.rs:1522-1539` (`marcheaza_deployate`) si
`rust/fereastra/src/model_lista.rs:610-621` (`Lista::pune_deploy`).

**Ce se intampla:** dupa scrierea scripturilor, pentru **fiecare pas din plan**:

1. `self.randuri.iter().find(|r| r.baza == pas.baza && r.obiect == pas.obiect)`
   — o trecere liniara peste toate randurile compararii;
2. `self.lista.pune_deploy(&pas.baza, &pas.obiect, Deploy::Deployat)` — inca o
   trecere liniara peste **toate** obiectele listei, si fiecare iteratie a
   filtrului aloca un `String` (`o.id()` e `format!`).

Cu 12.000 de pasi in plan si 12.000+ de obiecte in lista asta inseamna ~144 de
milioane de comparatii si, mai rau, ~144 de milioane de `format!`.

**Cost:** masurat, pe 400 de pasi, extrapolat liniar (costul e patratic in
total): **0,45 ms per pas** → **~5,5 s pentru 12.000 de pasi**, in container.
Pe Windows Server, estimat 15-25 s de fereastra inghetata, imediat dupa
„Scrie scripturile".

```
rustc -O /tmp/.../m2.rs && ./m2
```

**Cum se reproduce:** „Toate in plan" pe 12.000 de obiecte, garda, „Scrie
scripturile". Inghetarea vine dupa ce fisierele sunt deja scrise.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** un index `HashMap<(&str,&str), usize>` peste `randuri`
si unul peste `obiecte`, construite o data inainte de bucla — exact tiparul
deja folosit in `randuri_vizibile` (`rutare.rs:1552`), `plan` (`:1643`) si
`pune_detalii_multe` (`model_lista.rs:754`). `pune_deploy` sa primeasca un lot,
ca `pune_stari_multe`, nu sa fie chemat o data pe pas. In plus, `o.id()` in
filtru dispare singur daca `Obiect` tine `id` precalculat (K-VIT-UI-1).

---

## K-VIT-UI-5 — Ecranul de deploy reface planul, scripturile si `+N −M` la fiecare redesenare

**Gravitate:** CRITIC

**Unde:** `rust/app/src/deploy.rs:363-420` (`ecran`), cu
`rust/app/src/deploy.rs:563-582` (`linii`) si
`rust/fereastra/src/lib.rs:2540` (`let pasi = std::rc::Rc::new(e.pasi.clone())`).

**Ce se intampla:** `deploy::ecran` nu e memorat deloc — numai *planul* e
(prin `Deschis.cheie`, `asigura_planul`). La fiecare redesenare a ecranului de
deploy, `ecran` face:

- `st.de_scris(...)` — reface ce s-ar scrie, din toata baza;
- `st.revenirea()` — reface scripturile de revenire;
- pentru fiecare pas: `modul::deploy::text_pas(o)` — construieste scriptul
  complet al obiectului, ca `String`;
- pentru fiecare pas: `linii(...)` — **un diff complet al obiectului**
  (`modul::detalii_obiect(pleaca, acum, &[])`), doar ca sa afle `+N −M`.
  Plus doua alocari per pas numai pentru cheia de cautare
  (`baza.to_string()`, `obiect.to_string()`, `deploy.rs:571-572`);
- pentru fiecare pas: `st.plan.pasi.iter().find(...)` — cautare liniara in
  plan, deci O(n²) peste pasi (acelasi tipar si in `pasi_in_ordine`,
  `deploy.rs:97-103`).

Apoi `incarca_deploy` cloneaza tot `Vec<PasDeploy>` (`lib.rs:2540`) — si
`PasDeploy` tine `script: String`, scriptul intreg al obiectului
(`model_deploy.rs:26`). Deci inca o copie completa a tuturor scripturilor, la
fiecare redesenare, doar ca sa poata fi tinuta intr-un `Rc` pentru callback-ul
`reimprospateaza`.

`+N −M`-ul e deja calculat in lista (`Obiect::detalii`), pe alt fir. Aici se
recalculeaza de la zero, sincron, pe firul ferestrei, pentru toti pasii.

**Cost:** estimat pentru diff-uri (un diff de obiect e ordinul milisecundelor;
12.000 de diff-uri pe redesenare = secunde). Masurat doar partea de cautare
liniara: o trecere peste 12.000 de randuri cu doua comparatii de siruri costa
**0,070 ms**, deci 12.000 de cautari ≈ **0,8 s per redesenare** in container.

```
rustc -O /tmp/.../m3.rs && ./m3
```

**Cum se reproduce:** plan mare, ecranul de deploy, orice actiune.

**Siguranta:** CONFIRMAT (cod citit); marimea diff-urilor e estimata.

**Reparatie propusa:** (1) `ecran` sa fie memorat pe aceeasi cheie ca planul
plus garda plus modul de impartire — ecranul se schimba doar cand se schimba
una din ele; (2) `linii` sa ia `+N −M` din detaliile deja calculate ale listei,
nu sa refaca diff-ul; (3) `find`-ul in `plan.pasi` sa treaca prin index;
(4) `script` sa nu se duplice: `PasDeploy` sa tina `Rc<str>` sau indexul
pasului, iar scriptul sa se construiasca doar pentru pasul **ales**
(`umple_deploy` oricum coloreaza doar unul).

---

## K-VIT-UI-6 — Editorul: SHA-256 pe tot textul la fiecare redesenare

**Gravitate:** MARE

**Unde:** `rust/app/src/rutare.rs:898-920` (`cheie_model`), linia
`text: gmotion_core::calc_hash(text)`; `calc_hash` e SHA-256 + `hex::encode`
(`rust/core/src/normalizare.rs:461`).

**Ce se intampla:** memorarea modelului editorului (P1 din auditul QA) e
corecta ca idee: modelul nu se reface daca nu s-a schimbat cheia. Dar
**cheia** contine amprenta SHA-256 a textului intreg, recalculata la fiecare
chemare a lui `model_editor()`, adica la fiecare redesenare a editorului.
Pentru un obiect de 30.000 de linii (~1 MB) asta inseamna un SHA-256 peste
1 MB plus un `String` hexazecimal de 64 de octeti, de fiecare data.

`model_editor()` e chemat si de `numar_diferente()` (`rutare.rs:1412`) si de
`treci()` (`rutare.rs:1685`), nu doar de desenare.

**Cost:** estimat. SHA-256 software e ~150-400 MB/s pe un procesor de server
fara accelerare: ~3-7 ms pentru 1 MB, la fiecare redesenare, plus inca o data
pentru fiecare `numar_diferente`.

**Cum se reproduce:** deschide un obiect mare in editor si apasa orice tasta
care nu schimba textul (`r`, `i`, `n`, `p`).

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** cheia nu are nevoie de o amprenta criptografica — are
nevoie doar sa se schimbe cand se schimba textul. Un contor de versiune al
textului final, incrementat de `Editari` la fiecare modificare, plus un
`(baza, id)`, e suficient si costa zero. Daca se tine neaparat o amprenta, un
hash necriptografic peste lungime + cateva esantioane, sau pur si simplu
`Rc::ptr_eq` pe textul final.

---

## K-VIT-UI-7 — Editorul: patru copii complete ale textului obiectului pe redesenare

**Gravitate:** MARE

**Unde:** `rust/app/src/rutare.rs:771-776` (`texte_curente`),
`rust/app/src/main.rs:1262`, `rust/fereastra/src/lib.rs:1738-1739`
(`incarca_editarea`).

**Ce se intampla:** `texte_curente()` intoarce `(String, String)`, adica
`a.to_string()` si `curent(r, b).to_string()` — doua copii complete ale
textelor. `main.rs:1262` le cere la fiecare redesenare a editorului. Apoi
`incarca_editarea` face `ui.set_text_sursa(e.text_sursa.into())` si
`set_text_final(...)` — inca doua copii, in `SharedString`, puse in proprietati
Slint (ceea ce invalideaza si tot ce depinde de ele in `.slint`).

In plus `probleme_text_final()` (`rutare.rs:759`) cheama inca o data
`texte_curente()`: inca doua copii.

Deci pe un obiect de 1 MB: ~6 MB copiati si alocati la fiecare redesenare a
editorului, inclusiv la o redesenare care nu schimba nimic.

**Cost:** estimat. ~6 copii de 1 MB = cateva milisecunde de `memcpy` plus
alocari mari, de ~8 ori pe secunda cat bataia aduce ceva.

**Cum se reproduce:** obiect mare in editor, orice comanda.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** `texte_curente` sa intoarca `(&str, &str)` — se poate,
`curent(r, b)` intoarce deja `&str`; `StareEditare` ia deja `&str`. Pentru
proprietatile Slint, `set_text_*` doar daca textul chiar s-a schimbat
(comparatie pe o amprenta ieftina, nu pe continut), ca sa nu se mai
invalideze arborele de proprietati degeaba.

---

## K-VIT-UI-8 — `are_cursor` si `probleme_text_final`: segmentare si parsare completa pe redesenare

**Gravitate:** MARE

**Unde:** `rust/app/src/main.rs:1259` (`e_ui.set_are_cursor(app.are_cursor())`)
→ `rust/app/src/rutare.rs:737-743`, care cheama
`gmotion_core::are_cursor` pe **amandoua** textele
(`rust/core/src/segmentare.rs:550`: `segmenteaza(cod, false)` complet, cu
blocuri, apoi `nume_cursor_din_bloc` pe fiecare bloc).
Si `rust/app/src/main.rs:1267` (`app.probleme_text_final()`) →
`rutare.rs:755-764` → `gmotion_core::structura::verifica`
(`rust/core/src/structura.rs:99`), care tokenizeaza tot textul.

**Ce se intampla:** amandoua sunt derivate pure ale textului obiectului, si
amandoua se recalculeaza integral la fiecare redesenare a editorului, desi
raspunsul nu se schimba decat cand se schimba textul. `are_cursor` segmenteaza
doua texte complete; `verifica` construieste indexul de linii si vectorul de
jetoane peste textul final intreg.

**Cost:** estimat. Segmentarea e drumul cel mai scump din `core` (comentariul
din `rutare.rs:361` da 2,4 s pentru construirea modelului unui obiect de
30.000 de linii, iar segmentarea e o parte din el). Doua segmentari plus o
tokenizare completa pe redesenare, pe un obiect mare, sunt ordinul sutelor de
milisecunde.

**Cum se reproduce:** obiect mare cu text final scris de mana, in editor,
apasa `r` sau `i` (bifa; nu schimba textul). Jurnalul ar trebui sa arate
„redesenare lenta".

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** amandoua intra in lucrurile memorate pe `CheieModel`,
langa `model` si `previzualizari` — `Aplicatie` are deja tiparul
(`RefCell<Option<(CheieModel, _)>>`). `are_cursor` se poate calcula chiar o
data, la construirea modelului, fiindca modelul segmenteaza oricum.

---

## K-VIT-UI-9 — Filtrul listei aloca `id().to_lowercase()` pentru fiecare obiect, la fiecare tasta

**Gravitate:** MARE

**Unde:** `rust/fereastra/src/model_lista.rs:886-912` (filtrul din
`recalculeaza`), liniile cu `o.id().to_lowercase()` (`:890` pentru `restrans`,
`:896` pentru cautare) si `o.baza.to_lowercase()` (`:897`).

**Ce se intampla:** pentru fiecare obiect si fiecare trecere a filtrului se
construieste `id()` (un `format!`), apoi `to_lowercase()` (inca un `String`),
si inca o data daca lista e restransa. Plus `o.baza.to_lowercase()`. La 12.000
de obiecte: 24.000-48.000 de alocari pe tasta, numai pentru filtru. Acelasi
tipar in `model_arbore.rs:138-142` (cautarea din coloana editorului).

**Cost:** masurat. Filtrul cu `id().to_lowercase()` pe 12.000 de obiecte:
**2,5 ms**; aceeasi conditie pe `schema` si `nume` separat, fara `format!`:
**0,9 ms**. Mic fata de K-VIT-UI-1, dar se aduna la acelasi eveniment (tasta).

```
rustc -O /tmp/.../m.rs && ./m     # sectiunea 1
```

**Cum se reproduce:** scrie in cautarea listei.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** `Obiect` sa tina `id: String` si `id_mic: String`
(minuscule) calculate o data la construire; filtrul compara pe `&str`. Sau,
daca nu se vrea un camp nou, cautarea pe `schema`/`nume` separat cu
`eq_ignore_ascii_case` / `to_ascii_lowercase` pe bucati scurte.

---

## K-VIT-UI-10 — Bataia de 120 ms reface indexul pe chei si redeseneaza tot cat sosesc detaliile

**Gravitate:** MARE

**Unde:** `rust/app/src/main.rs:2543-2567` (ceasul de 120 ms),
`rust/app/src/stare.rs:969-998` (lotul de detalii),
`rust/fereastra/src/model_lista.rs:754-770` (`pune_detalii_multe`).

**Ce se intampla:** cat timp firul de detalii trimite rezultate, fiecare
bataie de 120 ms:

1. `pune_detalii_multe(lot)` reconstruieste un
   `HashMap<(String,String), usize>` peste **toate** obiectele, cu `o.cheie()`
   pe fiecare — 24.000 de alocari, indiferent cat de mic e lotul;
2. `s_a_schimbat = true` → `deseneaza()` → `incarca_lista` complet, cu
   `contoare_stari`, `contoare_tipuri` (de doua ori), `progres_revizuire`,
   `rezumat_vizibile`, `BTreeSet` peste toate obiectele (K-VIT-UI-12),
   `panou_detalii`, `incarca_previzualizare`;
3. daca ordinea e „Linii" sau „Difera in", `detalii_sosite()` mai cheama si
   `recalculeaza()` — deci si cele 26,5 ms din K-VIT-UI-1.

Asta tine cat tine calculul detaliilor pentru toate obiectele modificate,
adica minute pe o baza mare. In tot acest timp interfata face de ~8 ori pe
secunda munca de mai sus, peste randarea software.

**Cost:** masurat pentru index: construirea `HashMap`-ului pe chei pentru
12.000 de obiecte costa **2,9 ms**, deci ~24 ms/s aruncati numai pe index.
Restul redesenarii e estimat.

**Cum se reproduce:** dupa „Compara" pe 12.000 de obiecte, lasa lista
nemiscata si uita-te la ea: se misca in salturi cat sosesc detaliile. Cu
sortarea pe „Linii" e vizibil mai rau.

**Siguranta:** CONFIRMAT (cod citit, index masurat).

**Reparatie propusa:** (1) indexul `(cheie → indici)` sa fie tinut in `Lista`
si actualizat la schimbarile de obiecte, nu reconstruit la fiecare lot;
(2) lotul sa se adune mai rar (de pilda la 500 ms sau de la N elemente), nu la
fiecare bataie; (3) redesenarea dupa detalii sa atinga doar randurile sosite —
mecanismul de amprente din `incarca_lista` face deja asta pe randuri, dar
restul functiei (contoare, previzualizare, panou) ruleaza integral oricum.

---

## K-VIT-UI-11 — `in_plan()` construieste un `Vec` de chei doar ca sa fie numarat

**Gravitate:** MEDIU

**Unde:** `rust/fereastra/src/model_lista.rs:728-735` (`in_plan`), chemat din
`rust/app/src/main.rs:1186` (`in_plan: app.lista().in_plan().len()`),
`rust/fereastra/src/lib.rs:1392` (`ui.set_numar_deploy(lista.in_plan().len())`),
`rust/app/src/deploy.rs:261` (`Cheie::a_aplicatiei`), si
`rust/app/src/rutare.rs:1259`, `:1264`, `:1771` (`.is_empty()`).

**Ce se intampla:** `in_plan()` intoarce `Vec<(String, String)>` construit cu
`Obiect::cheie` peste toate obiectele. De trei-patru ori pe redesenare, iar de
trei ori pe **fiecare** comanda (`executa` / `ecran_tinta`), doar ca sa afle un
numar sau daca e gol.

**Cost:** masurat. Cu toate cele 12.000 de obiecte in plan, un apel costa
**2,1 ms**; la 4 apeluri pe redesenare, ~8 ms pe redesenare, plus ~6 ms pe
comanda.

```
rustc -O /tmp/.../m.rs && ./m     # sectiunea 4
```

**Cum se reproduce:** „Toate in plan" pe 12.000 de obiecte, apoi orice
navigare.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** `Lista::numar_in_plan() -> usize` si
`Lista::are_in_plan() -> bool` care doar numara (`filter().count()`), fara sa
construiasca chei; `in_plan()` ramane doar pentru cine chiar are nevoie de
chei (planul). Si mai bine, un contor tinut la zi in `Lista`, fiindca
`comuta_in_plan` / `pune_vizibilele_in_plan` / `scoate_din_plan` sunt singurele
cai care il schimba.

---

## K-VIT-UI-12 — `set_mai_multe_baze`: `BTreeSet` peste toate obiectele la fiecare redesenare a listei

**Gravitate:** MEDIU

**Unde:** `rust/fereastra/src/lib.rs:2054-2062`.

**Ce se intampla:**

```rust
ui.set_mai_multe_baze(
    baze.len() > 1
        || lista.obiecte().iter().map(|o| o.baza.as_str())
            .collect::<std::collections::BTreeSet<_>>().len() > 1,
);
```

Cand exista o singura baza cu diferente — cazul obisnuit — prima conditie e
falsa, deci se construieste un `BTreeSet` peste **toate** cele 12.000+ de
obiecte, cu alocare de nod pe fiecare element nou, la fiecare redesenare a
listei, ca sa se afle un `bool`.

**Cost:** estimat ~1-3 ms per redesenare in container (o trecere peste 12.000
cu comparatii de siruri intr-un arbore), mai mult pe Windows Server. De ~8 ori
pe secunda cat sosesc detaliile.

**Cum se reproduce:** comparare cu o singura baza tinta, lista deschisa.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** nu e nevoie de un set ca sa stii daca sunt mai multe
valori distincte: `let b0 = &lista.obiecte()[0].baza; lista.obiecte().iter().any(|o| &o.baza != b0)`
se opreste la prima diferita. Sau, mai bine, numarul de baze comparate se stie
deja in `Aplicatie::tinte()` si poate intra in `AntetLista`.

---

## K-VIT-UI-13 — `j` / `k` in editor reconstruieste tot arborele si toate cheile vizibile

**Gravitate:** MEDIU

**Unde:** `rust/app/src/rutare.rs:1835-1854` (`pas_tab`).

**Ce se intampla:** la fiecare `j` / `k` in editor se cheama
`self.arbore.noduri(&self.lista, Limba::Romana)` — care construieste nodurile
pentru **toate** obiectele vizibile, cu `o.id()` si `format!("o:{}/{}")` pe
fiecare (`model_arbore.rs:195-203`), deci ~3 `String` per nod — si apoi se mai
construieste un `Vec<Cheie>` cu `o.cheie()` pe fiecare (inca 2 `String`), si se
filtreaza cu `self.texte(b, id)` (doua cautari in `BTreeMap`) pe fiecare.

La 12.000 de obiecte vizibile: ~60.000 de alocari pe apasare de tasta, plus
24.000 de cautari in arbore. Si asta **inainte** de redesenare, care mai face
o data arborele daca amprenta s-a schimbat.

`dupa_schimbarea_tabului` adauga `selecteaza_cheie` (`model_lista.rs:466`),
inca o trecere liniara cu alocari.

**Cost:** estimat, pe aceeasi scara cu K-VIT-UI-1 (zeci de milisecunde in
container, peste 100 ms pe Windows Server). Nu s-a masurat separat.

**Cum se reproduce:** editor deschis pe o lista nefiltrata de 12.000 de
obiecte, tine `j` apasat.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** `pas_tab` are nevoie doar de **ordinea** obiectelor din
arbore, nu de noduri cu etichete si chei. O functie
`Arbore::ordinea_pozitiilor(&Lista) -> Vec<usize>` care intoarce doar pozitiile,
fara niciun `String`, rezolva. Mai departe, arborele poate fi memorat pe
aceeasi amprenta pe care o calculeaza deja `incarca_coloana_lista`.

---

## K-VIT-UI-14 — Contoarele se calculeaza de mai multe ori pe aceeasi redesenare

**Gravitate:** MEDIU

**Unde:** `rust/fereastra/src/lib.rs:1986` si `:2026` (`contoare_tipuri` de
doua ori), `:1487` si `:1986` (`contoare_stari` in coloana si in lista),
`:2003` (`progres_revizuire`) si `:2147` (`progres_deploy`);
implementarile in `rust/fereastra/src/model_lista.rs:812-868`.

**Ce se intampla:**

- `contoare_stari` face **cinci** treceri peste toate obiectele (una pe stare);
- `contoare_tipuri` face o trecere cu `rez.iter_mut().find(...)` si
  `o.tip.clone()` pe fiecare tip nou, si e chemata de doua ori in aceeasi
  functie (o data pentru model, o data ca sa afle pozitia tipului activ);
- `contoare_baze` la fel, chemata o data dar folosita de trei ori (bine);
- `progres_deploy` si `progres_revizuire` colecteaza fiecare un
  `Vec<&Obiect>` peste toate obiectele care difera, doar ca sa numere doua
  lucruri.

Total: ~9-10 treceri complete peste 12.000 de obiecte pe fiecare redesenare a
listei.

**Cost:** estimat ~1-3 ms per redesenare in container. Nu e cauza principala,
dar e munca refacuta pentru acelasi rezultat.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** un singur `Contoare` calculat printr-o trecere unica
(stari, tipuri, baze, revizuite, deployate), memorat pe aceeasi amprenta ca
randurile. `progres_*` sa numere fara `collect`.

---

## K-VIT-UI-15 — `format!("{c:?}")` pe comanda, cu textul final intreg

**Gravitate:** MEDIU

**Unde:** `rust/app/src/main.rs:1431`:

```rust
let text: String = format!("{c:?}").chars().take(200).collect();
```

si macro-ul `pe_comanda!` la `rust/app/src/main.rs:1988`:
`&format!("{:?}", ($(&$a,)*))`.

**Ce se intampla:** inainte de orice filtrare de nivel de jurnal, comanda se
formateaza **integral** cu `Debug` si abia apoi se taie la 200 de caractere.
`Comanda::SalveazaText { id, text }` poarta textul final complet al obiectului
(`rutare.rs:129`); `Debug` pe `String` nu copiaza, ci **escapeaza** fiecare
caracter (ghilimele, `\n`, `\t`), deci costa mai mult decat o copie. Pe un
obiect de 1 MB asta e un `String` de peste 1 MB construit caracter cu caracter,
aruncat imediat.

Acelasi lucru in `actiune(...)`: `format!("{:?}", (&id, &t))` cu textul
intreg, inainte ca `actiune` sa taie si el la 200.

Nu se intampla la fiecare tasta (textul se trimite la „Salveaza" sau la
schimbarea obiectului, `lib.rs:1574`), dar se intampla la fiecare salvare de
text final si la fiecare schimbare de obiect cu text netrimis.

**Cost:** estimat, ordinul a 10-50 ms pentru un obiect de 1 MB (escapare
caracter cu caracter), de doua ori (macro + invelis).

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** un nume scurt pentru jurnal in loc de `Debug` pe toata
comanda — `Comanda::nume(&self) -> &'static str` plus eventual un argument
scurt. Daca se vrea neaparat `Debug`, `SalveazaText` sa aiba `Debug` scris de
mana care tipareste `text.len()` in loc de text (exista precedent in regula
„un tip care tine acreditari nu are `Debug` derivat").

---

## K-VIT-UI-16 — Lista pasilor de deploy se reface integral la fiecare tasta in cautare

**Gravitate:** MEDIU

**Unde:** `rust/fereastra/src/lib.rs:2552-2634` (`umple_deploy`), in special
`ui.set_pasi(ModelRc::new(VecModel::from(randuri)))` la `:2633`.

**Ce se intampla:** cautarea si filtrele ecranului de deploy cheama
`reimprospateaza` → `umple_deploy`, care reconstruieste **tot** modelul Slint
al pasilor si il inlocuieste. Lista mare a primit la etapa 33 mecanismul de
amprente (`amprente_randuri` + `set_row_data` doar pe randurile schimbate);
ecranul de deploy n-a primit nimic echivalent. La 12.000 de pasi in plan,
fiecare tasta din cautarea de acolo inseamna 12.000 de `PasDeployUi` noi, cu
~10 `SharedString` fiecare, plus inlocuirea completa a modelului (deci
reconstructia tuturor elementelor de interfata).

In plus `titlu_baza` face `pasi.iter().filter(...).count()` — o trecere
completa — pentru fiecare cap de baza.

**Cost:** estimat. ~120.000 de `SharedString` pe tasta, plus repictarea
completa a listei.

**Cum se reproduce:** plan de 12.000 de pasi, scrie in cautarea ecranului de
deploy.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** acelasi tipar ca la lista: amprenta pe rand si
`set_row_data` doar unde s-a schimbat; `titlu_baza` sa ia numerele dintr-o
singura trecere facuta inainte de bucla.

---

## K-VIT-UI-17 — Recompararea cloneaza toata lista, salvarea cloneaza textele finale de trei ori

**Gravitate:** MIC

**Unde:** `rust/app/src/stare.rs:681` (`let vederea = ... a.lista().clone()`),
`rust/app/src/stare.rs:580-591` (`date_salvare`),
`rust/app/src/rutare.rs:711` (`editari_de_salvat`).

**Ce se intampla:** la recomparare se cloneaza intreaga `Lista` (12.000+ de
`Obiect`, fiecare cu 6-8 `String`) doar ca sa i se preia filtrul, ordinea si
selectia — adica vreo zece campuri mici. La fiecare salvare amanata (1,2 s de
inactivitate) se cloneaza `Revizuire`, `Editari` si inca o data
`salvate_ultima`, deci trei copii ale tuturor textelor finale, pe firul
ferestrei.

**Cost:** estimat. Recompararea: ~100.000 de alocari, o data per recomparare.
Salvarea: proportional cu cate texte finale exista; dupa un „Aplica toate" pe
mii de obiecte, zeci de MB la fiecare 1,2 s de lucru.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** `cu_vederea` sa primeasca un `Vedere { filtru, ordine,
descrescator, restrans, selectat, in_plan }` extras din lista veche, nu lista
intreaga. Pentru salvare, `DateSalvare` sa tina `Arc<Editari>` /
`Arc<Revizuire>` — firul de scriere doar citeste.

---

## K-VIT-UI-18 — Memorarea previzualizarii compara doua texte intregi in loc de amprente

**Gravitate:** MIC

**Unde:** `rust/fereastra/src/lib.rs:2359-2367` si `:2387-2395`.

**Ce se intampla:** memorarea e corecta si salveaza diff-ul de 1,2 s, dar
cheia pastreaza **doua copii ale textelor** si le compara integral
(`a == text_sursa && b == text_baza`) la fiecare redesenare a listei. Pe un
obiect de 1 MB asta e un `memcmp` de 2 MB pe redesenare, plus 2 MB tinuti in
`thread_local` pe langa cei din `Baza`.

**Cost:** estimat ~0,2-0,5 ms per redesenare in container (un `memcmp` e
rapid), dar se plateste de ~8 ori pe secunda cat sosesc detaliile.

**Siguranta:** CONFIRMAT (cod citit).

**Reparatie propusa:** cheia sa fie `(hash_sursa, hash_baza, setari, limba,
wrap)` — cu un hash ieftin, nu SHA-256 (vezi K-VIT-UI-6). Sau `(baza, id,
versiune_text)`, care e deja disponibil pe apelant.

---

## Ce NU e de vina

Lucruri la care m-am uitat si care s-au dovedit **corecte** — ca sa nu fie
reparate de doua ori si ca sa nu se piarda timp pe ele:

- **Amprentele randurilor listei** (`amprente_randuri`, `amprenta_randuri`,
  `lib.rs:1258-1292`). Par scumpe (hash octet cu octet peste patru siruri pe
  fiecare rand vizibil), dar sunt **masurate la 0,5 ms pentru 12.000 de
  randuri**. Mecanismul care actualizeaza doar randurile cu alta amprenta
  (`incarca_lista`, `lib.rs:1944-1967`) face exact ce trebuie si e cea mai
  buna piesa de performanta din zona. Nu se atinge.
- **`amprenta_noduri` cu `format!("{arbore:?}")`** (`lib.rs:1222`). Arata rau,
  dar `Arbore` tine doar un `BTreeSet<String>` cu nodurile inchise si textul
  cautat; pe uzul normal e cateva zeci de octeti. Nu e in drumul fierbinte.
- **`randuri_vizibile`** (`rutare.rs:1552`) si **`plan`** (`rutare.rs:1643`):
  amandoua au deja index in loc de cautare liniara, cu motivul scris in
  comentariu (K-UI-15). Corecte.
- **`pune_detalii_multe` pe lot in loc de element** (`model_lista.rs:754`):
  decizia e corecta si comentata; ce a ramas de reparat e doar reconstructia
  indexului (K-VIT-UI-10), nu lotizarea.
- **Memorarea modelului editorului pe `CheieModel`** (`rutare.rs:884-920`):
  ideea e corecta si se poate proba (`refaceri_model`). Problema e doar
  **cheia**, nu memorarea (K-VIT-UI-6).
- **Memorarea previzualizarilor la hover** (`previzualizari`,
  `rutare.rs:1475`) si **`asigura_detalii` doar pe randurile de pe ecran**
  (`rutare.rs:999`): amandoua corecte, calculul lenes e bine asezat.
- **`Revizuire::e_revizuit` / `e_omis` / `e_deployat`**
  (`module/diff-obiecte/src/revizuire.rs:270`): cautare in `map`, nu liniara.
  Corect.
- **`pune_stari_multe`** (`model_lista.rs:665`): indexul si o singura
  resortare, cu motivul in comentariu. Corect ca lot; singura paza care
  lipseste e ca `pune_stare_cheie` (un singur obiect) trece prin acelasi drum
  si reconstruieste indexul plus `recalculeaza` — dar nu e pe un drum
  fierbinte.
- **Salvarea amanata la 1,2 s** (`stare.rs:1904`) si **ceasul de bataie la
  120 ms** (`main.rs:295`): intervalele sunt rezonabile. Problema nu e cat de
  des bate, ci cata munca face o bataie (K-VIT-UI-10).
- **`Aplicatie::rand`, cautare liniara** (`rutare.rs:825`): **masurat la
  0,070 ms** pe 12.000 de randuri. Chemat de 6-8 ori pe o redesenare a
  editorului, deci sub 1 ms. Nu merita reparat **in sine** — dar aceeasi
  cautare, pusa intr-o bucla peste pasii planului, devine K-VIT-UI-4.
- **`randuri_lista_ui` / `rand_lista_ui`** (`lib.rs:1299-1363`): construieste
  `SharedString` si cateva `format!` pe rand, dar e chemat **numai** pentru
  randurile schimbate (sau o data, la schimbarea lungimii listei). Corect.
- **`ecran_tinta` ca singur loc care decide ecranul** si reconcilierea de la
  120 ms (etapa 41): nu costa nimic masurabil (o comparatie de numere pe
  bataie) si nu e candidat pentru sacadare.

### Ordinea in care as repara

1. **K-VIT-UI-1** — un `then_with` schimbat, 24 ms recuperati pe fiecare tasta
   si pe fiecare filtru. Cel mai mare castig pe cea mai mica schimbare.
2. **K-VIT-UI-2** — `Arc<Baza>` in loc de copie; scoate pauza de dupa
   „Compara", cea reclamata la etapa 41.
3. **K-VIT-UI-3** + **K-VIT-UI-5** — ecranul de deploy, care azi reface tot
   corpusul si toate diff-urile la fiecare redesenare.
4. **K-VIT-UI-4** — inghetarea de dupa „Scrie scripturile", 5,5 s masurati in
   container.
5. **K-VIT-UI-6**, **-7**, **-8** — editorul pe obiecte mari: o cheie de
   memorare ieftina si `&str` in loc de `String` rezolva toate trei.
