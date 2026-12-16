# Audit viteza 2026-12-16 — motorul (`rust/core`, `rust/module/diff-obiecte`)

**Data:** 2026-12-16 · **Zona:** motorul comparatiei si al diferentei ·
**Cod la:** `4a65a4f` (branch `claude/viteza-17974456315451`)

Judecata e pe tinta reala: ~12.000 de obiecte pe baza si un procesor slab,
fara placa video. Masuratorile de mai jos s-au facut pe
`Intel Xeon @ 2,10 GHz`, 4 fire, `--release`, cu un banc scris in afara
repo-ului (`/tmp/claude-0/s/443823829773/scratchpad/bancmotor`, dependinta
`path` pe `rust/core`) — nu s-a atins niciun fisier din repo. Pe masina lui
Mihai, fara placa video si cu procesor mai incet, inmulteste cifrele cu 2-4.

**Nu exista CRITIC in motor.** Imaginea sacadata nu vine de aici: costul
motorului e o data pe comparare, pe firul de lucru, cu progres. Dar faza de
comparare pe 12.000 de obiecte costa cateva secunde si cam 40% din ea e
acelasi text normalizat de mai multe ori — asta se poate taia fara sa se
schimbe niciun rezultat.

| Cod | Titlu | Gravitate |
|---|---|---|
| K-VIT-MOTOR-1 | Fiecare obiect diferit plateste doua treceri complete (scor + rezumat), 0,51 ms/KB | MARE |
| K-VIT-MOTOR-2 | Acelasi bloc se normalizeaza de 3-4 ori pe drumul listei | MARE |
| K-VIT-MOTOR-3 | Obiect lipsa: scanare liniara peste toate cheile bazei, pentru fiecare lipsa | MEDIU |
| K-VIT-MOTOR-4 | `afisare` calculata si tinuta pentru toate obiectele, folosita doar la ~5% | MEDIU |
| K-VIT-MOTOR-5 | `norm()` = ~8 treceri de regex peste textul intreg; 69% din faza de pregatire | MEDIU |
| K-VIT-MOTOR-6 | Scorul aceleiasi perechi de blocuri calculat de doua-trei ori | MIC |
| K-VIT-MOTOR-7 | Textul din dreapta se segmenteaza de doua ori pe drumul editorului | MIC |
| K-VIT-MOTOR-8 | `masoara()` in `detalii_obiect`, cu rezultatul aruncat de lista | MIC |
| K-VIT-MOTOR-9 | Copii de blocuri si de definitii in bucle fierbinti | MIC |
| K-VIT-MOTOR-10 | `cuvinte_de_cod` colectat intreg ca sa se caute un singur cuvant | MIC |

## Masuratorile de baza

Corpus: cele 36 de obiecte reale din
`referinta/instantanee/testsimilitudine.json` (medie 1.148 octeti),
inmultite la 12.000 de obiecte pe baza, 5% diferite in tinta.

```
A  pregateste 2 x 12.000 obiecte               1.102 ms
A' pe 2.000 de obiecte, pe functii:
     normalizeaza          51 ms   (25,5 us / obiect de 1,1 KB)
     pregateste_afisare    13 ms
     hinturi                4 ms
     amprenta_comentarii    4 ms
     calc_hash              2 ms
B  bucla de comparare (11.400 identice, 600 diferite)   317 ms
B' pe cele 600 de perechi diferite:
     scor_similaritate            67 ms   (0,11 ms / obiect)
     rezumat_si_masura_rapide    243 ms   (0,41 ms / obiect)
C  1.000 de obiecte lipsa x scanare peste 11.000 de chei   48 ms
C' 6.000 de obiecte lipsa x scanare peste 6.000 de chei   145 ms
E  detalii_obiect pe un obiect real de 1 KB    0,775 ms
     din care masoara()                        6%
F  aliniaza_cu, toate blocurile modificate: 300 -> 17 ms, 600 -> 36 ms,
     1.200 -> 80 ms, 2.400 -> 137 ms  (liniar, nu patratic)
```

---

## K-VIT-MOTOR-1 — fiecare obiect diferit plateste doua treceri complete (MARE)

**Unde:** `rust/module/diff-obiecte/src/comparare.rs:507` si `:513`

**Ce se intampla:** pentru fiecare obiect care nu trece de egalitatea de
hash, bucla cheama intai `scor_similaritate(&r.afisare, &c.afisare)` (care
normalizeaza amandoua textele intregi si pune `SequenceMatcher` pe toti
token-ii obiectului), apoi `rezumat_si_masura_rapide` (care segmenteaza
amandoua textele, normalizeaza fiecare bloc si construieste planul de
imperechere). Doua drumuri separate peste acelasi text, amandoua eager:
nimic nu e amanat pentru randurile pe care omul chiar le vede, desi
`detalii_obiect` — vecinul din aceeasi lista — e explicit „la cerere".

**Cost:** masurat. 0,11 ms + 0,41 ms = 0,52 ms pe obiect diferit de 1,1 KB.
Pe o baza unde 3.000 de obiecte difera: 1,6 s aici, 3-6 s pe un procesor
slab. Pe una unde difera toate 12.000 (cazul „baza foarte veche"): 6,2 s
aici, peste 20 s pe serverul lui Mihai. Costul creste liniar in numarul de
obiecte diferite, nu in cel total — de aia pe baze aproape identice nu se
vede.

**Cum se reproduce:** bancul de mai sus, faza B'; sau, in repo,
`cargo run --release --example bench` (masoara aceeasi pereche
`scor_similaritate` + `rezumat_rapid` pe corpusul de referinta).

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** in ordinea profitului, niciuna nu schimba rezultatul:
1. scorul si rezumatul impart aceeasi segmentare si aceleasi forme
   normalizate (vezi K-VIT-MOTOR-2): o singura trecere in loc de doua;
2. `rezumat` si `schimbat` se cer doar pentru randurile afisate, ca
   `detalii_obiect` — dar atentie, `schimbat` intra azi pe `Rand` si e
   sortabil in lista, deci amanarea cere ca sortarea sa stie sa astepte
   (decizie de interfata, nu de motor);
3. bucla pe obiecte e perfect paralelizabila (fiecare obiect e independent);
   pe 4 fire ar scadea de ~3 ori. Pe o masina cu 2 fire castigul e mic, si
   un `rayon` in plus trebuie cantarit la `dependente.md`.

## K-VIT-MOTOR-2 — acelasi bloc se normalizeaza de 3-4 ori (MARE)

**Unde:**
- `rust/core/src/segmentare.rs:758` — `let normalizate: Vec<String> = blocuri.iter().map(|b| norm(&b.text))`, apoi se arunca;
- `rust/core/src/diff.rs:591` — `Profil::din`: `norm(b)` pe fiecare bloc, din nou;
- `rust/core/src/diff.rs:290-291` — `perechi_replace`: `tokeni_scor(b)` = `normalizeaza(b)` a treia oara, pe blocurile libere;
- `rust/core/src/diff.rs:1055-1056` — `masoara_din`: `tokeni_scor` a patra oara, pe randurile `Modificat`.

**Ce se intampla:** `segmenteaza` calculeaza forma normalizata a fiecarui
bloc (ii trebuie pentru `UNION` la final si pentru filtrarea blocurilor
goale) si o arunca la iesire. Imediat dupa, `Profil::din` o recalculeaza
pentru cheie, pentru „e banal" si pentru numarul de token-i — comentariul
de la `Profil` spune chiar ca inainte erau trei normalizari pe bloc si ca
s-au strans la una, dar strangerea nu a ajuns pana la `segmentare` si nici
pana la `perechi_replace`, care renormalizeaza blocul ca sa-i ia token-ii
(`Profil` tine doar numarul lor, nu si token-ii).

**Cost:** estimat, din masuratori. O trecere de `norm` costa 25,5 us pe 1,1
KB (A'). Pe drumul `rezumat_si_masura_rapide` (0,41 ms / obiect) textul
fiecarei parti se normalizeaza de cel putin 3 ori, deci ~150 us din 410 us
sunt munca refacuta: in jur de 35% din faza B. Pe un obiect mare raportul
e acelasi, fiindca `norm` e liniar.

**Cum se reproduce:** `Segmentare::normalizari` numara deja normalizarile
din segmentare; pentru restul, `cargo run --release --example masura_scor`
arata scorul si alinierea pe acelasi text, iar diferenta dintre ele e
tocmai munca dublata. Verificare directa: pune un contor static in `norm`
si compara numarul de apeluri cu numarul de blocuri.

**Siguranta:** CONFIRMAT (citit, si confirmat de comentariul lui `Profil`,
care numeste aceeasi categorie de risipa — K-CORE-20).

**Reparatie propusa:** `Bloc` capata forma normalizata (sau `Segmentare` o
intoarce alaturi, `Vec<String>`, pentru blocurile finale), iar `Profil`
tine `Vec<Vec<String>>` cu token-ii, nu doar numarul lor; `perechi_replace`
primeste token-ii in loc sa-i recalculeze, iar `masoara_din` primeste
scorul perechii gata calculat de `perechi_replace`. **Nu schimba
rezultatul**: aceeasi functie pe acelasi text da acelasi sir; singurul caz
in care forma precalculata nu mai corespunde e blocul unit la `UNION`, pe
care `segmenteaza` oricum il renormalizeaza explicit azi. Pretul e memorie:
token-ii tuturor blocurilor, pe obiectul curent — nu pe toata baza.

## K-VIT-MOTOR-3 — obiect lipsa: scanare liniara peste toate cheile (MEDIU)

**Unde:** `rust/module/diff-obiecte/src/comparare.rs:430-434`

```rust
let varianta = obiecte
    .keys()
    .find(|n| n.eq_ignore_ascii_case(nume))
    .cloned();
```

**Ce se intampla:** pentru fiecare obiect care lipseste din baza comparata
se parcurg **toate** cheile ei, ca sa se vada daca exista o varianta care
difera doar prin majuscule. `lipsa x N` comparatii de siruri. E exact
bug-ul reparat deja in `plan.rs:138-172` (`Cautare`), unde comentariul
spune negru pe alb: „parcursa toata baza pentru fiecare obiect care lipsea
din ea, planul cu «Toate in plan» pe 12.000 de obiecte tinea firul
ferestrei 1,1 s". Reparatia nu a ajuns si aici.

**Cost:** masurat. 1.000 de lipsa x 11.000 de chei = 48 ms; 6.000 x 6.000 =
145 ms; extrapolat liniar in produs, 12.000 x 12.000 (baza tinta goala, un
prim deploy) ≈ 0,6 s aici, 1,5-2,5 s pe procesor slab. Pe o baza unde nu
lipseste nimic, zero.

**Cum se reproduce:** faza C si C' din banc; sau `gmotion compara` cu un
instantaneu de tinta din care s-au scos jumatate din obiecte.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** acelasi index ca in `plan.rs::Cautare` — un
`HashMap<String, Option<&str>>` cu numele in litere mici, construit o data
pe baza tinta, inainte de bucla. Nu schimba rezultatul cat timp
comportamentul la ambiguitate ramane cel de azi (azi se ia **prima** cheie
care se potriveste, in ordinea `BTreeMap`; un index care intoarce `None`
cand sunt mai multe variante **ar schimba** textul rezumatului in cazul
rar cu doua variante, deci ori se pastreaza „prima in ordine
alfabetica", ori se marcheaza drept schimbare de comportament).

## K-VIT-MOTOR-4 — `afisare` pentru toate obiectele, folosita la ~5% (MEDIU)

**Unde:** `rust/module/diff-obiecte/src/comparare.rs:150`
(`ObiectPregatit::din`)

**Ce se intampla:** `pregateste` calculeaza, pentru fiecare obiect al
fiecarei baze, inca o copie a textului lui (`pregateste_afisare`). Ea se
citeste doar pentru obiectele **diferite** (scor, rezumat, detalii, editor
— toate call-site-urile iau `.afisare` pe un obiect anume:
`app/src/rutare.rs:846`, `:972`, `:1012`, `app/src/deploy.rs:574`,
`cli/src/comenzi.rs:661`). Pe o baza aproape identica, 95% din ea e
calculata si tinuta in RAM degeaba.

**Cost:** masurat pentru calcul: 13 ms / 2.000 de obiecte, deci ~160 ms pe
2 x 12.000. Memoria e estimata: o a doua copie a definitiei fiecarui
obiect — la 12.000 de obiecte x 2 baze x 1,1 KB sunt ~26 MB in plus; pe
proceduri reale de 10 KB, ~240 MB in plus. Pe un server fara placa video,
cu RAM impartit cu SQL Server, asta conteaza mai mult decat milisecundele.

**Cum se reproduce:** faza A' din banc (`pregateste_afisare` masurat
separat); memoria, prin dimensiunea structurii.

**Siguranta:** CONFIRMAT pentru calcul, PRESUPUS pentru efectul de memorie
(nu s-a masurat RSS).

**Reparatie propusa:** `afisare` devine lenesa — calculata la prima cerere
(`OnceCell<String>`) sau cu totul in afara lui `ObiectPregatit`, pe
drumul care o foloseste. Aceeasi functie, acelasi text, deci nu schimba
rezultatul. Atentie: `ObiectPregatit` e `Clone` si intra in sesiuni, deci
`OnceCell` cere putina grija la `Clone`.

## K-VIT-MOTOR-5 — `norm()` = ~8 treceri de regex peste text (MEDIU)

**Unde:** `rust/core/src/normalizare.rs:197-273` (`norm`)

**Ce se intampla:** dupa lexer, `norm` trece textul prin
`RE_WITH_HINTURI`, `RE_HINTURI`, `sterge_dbo` x2, `RE_COLLATE`,
`RE_PARANTEZE_DREPTE`, `RE_SPATII`, `RE_SPATIU_ORFAN`, apoi
`to_lowercase()`, apoi inca o trecere de restaurare a marcajelor. Fiecare
`replace_all` e o scanare a textului intreg; `Cow` salveaza copia cand nu
se potriveste nimic, dar nu si scanarea.

**Cost:** masurat la nivel de functie: 25,5 us pe un obiect de 1,1 KB,
adica 69% din toata faza de pregatire (A'); 1,1 s pentru 2 x 12.000 de
obiecte. Defalcarea pe regexuri e PRESUPUSA — nu s-a masurat fiecare pas
in parte.

**Cum se reproduce:** faza A' din banc, linia `normalizeaza`.

**Siguranta:** CONFIRMAT pe total, PRESUPUS pe defalcare.

**Reparatie propusa:** inainte de orice, **masoara fiecare pas** (un
exemplu nou in `rust/core/examples/`, ca `masura_scor.rs`). Apoi:
un `RegexSet` care spune dintr-o scanare care dintre regexuri au ce cauta,
si se sar cele care n-au; `to_lowercase` inlocuit cu
`make_ascii_lowercase` pe partea ASCII (atentie: ar schimba rezultatul pe
text neASCII, deci doar pe calea in care textul e deja stiut ASCII).
Orice schimbare aici trece prin `tests/conformitate.rs` si
`referinta/rezultate_js.json` **fara** regenerarea fixture-ului.

## K-VIT-MOTOR-6 — scorul aceleiasi perechi, calculat de doua-trei ori (MIC)

**Unde:** `rust/core/src/diff.rs:302` (`perechi_replace`, matricea `s`),
`rust/core/src/diff.rs:1055-1059` (`masoara_din`, ramura `Modificat`),
`rust/core/src/plasare.rs:404-407` (`plasari_cu_raport`, randurile deja
imperecheate).

**Ce se intampla:** `perechi_replace` calculeaza scorul fiecarei perechi
candidate ca sa aleaga imperecherea, apoi il arunca: `masoara_din` il
recalculeaza pentru perechile ramase `Modificat`, iar `plasare`, pe un rand
deja imperecheat, cheama `scor_similaritate` pe aceleasi doua blocuri — a
treia oara, de data asta renormalizand si textul.

**Cost:** masurat indirect: `plasari_aliniere` pe 2.400 de blocuri toate
modificate = 25 ms, aproape tot in acest scor refacut (pe 2.400 de blocuri
doar-in-martor, unde nu exista perechi, aceeasi functie face 24 ms pentru
cu totul altceva — cautarea de plasare). `masoara_din` intra in cele 6%
masurate la K-VIT-MOTOR-8.

**Cum se reproduce:** faza F din banc.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** `plan_blocuri` intoarce scorul fiecarei perechi
alese odata cu perechea (e deja in matricea `s`), iar `masoara_din` si
`plasare` il primesc. Nu schimba rezultatul: e exact aceeasi valoare,
`scor_pe_tokeni` pe aceiasi token-i.

## K-VIT-MOTOR-7 — segmentare dubla pe drumul editorului (MIC)

**Unde:** `rust/core/src/aliniere.rs:547` (`plasari_aliniere_cu_raport`)

**Ce se intampla:** `aliniaza_cu` segmenteaza amandoua textele si tine
blocurile in `Comparare::tinta`; imediat dupa, `plasari_aliniere` cheama
`split_statements(text_dreapta, ...)` si le segmenteaza inca o data.
Comentariul de la `diff::Comparare` spune ca exact asta s-a reparat intre
`aliniaza_cu` si `diff_aliniat_cu_raport` („segmentarea e 60% din costul
diff-ului, masurat 2026-11-24"), dar `plasari_aliniere` a ramas pe dinafara.

**Cost:** masurat. `split_statements` pe 2.400 de blocuri = 10,7 ms (fata
de 137 ms cat ia `aliniaza_cu` pe acelasi obiect), deci ~8% din
construirea modelului de editor; pe un obiect obisnuit, sub o milisecunda.

**Cum se reproduce:** faza G din banc.

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** `Aliniere` tine deja blocurile tintei (vin din
`diff::compara`); `plasari_aliniere` le ia de acolo in loc sa
resegmenteze. Nu schimba rezultatul doar daca `uneste_cursor` e acelasi pe
amandoua drumurile — azi se da ca parametru la amandoua, deci da, dar
reparatia trebuie sa-l scoata de tot din semnatura ca sa nu se poata
desincroniza.

## K-VIT-MOTOR-8 — `masoara()` cu rezultatul aruncat (MIC)

**Unde:** `rust/module/diff-obiecte/src/diferente.rs:245-250`
(`detalii_obiect`), consumat in `rust/app/src/rutare.rs:397` si `:1012`

**Ce se intampla:** `detalii_obiect` calculeaza `masoara(&randuri)` (care
recalculeaza token-ii fiecarui rand, vezi K-VIT-MOTOR-2) pentru campurile
`schimbat` si `mutate`. Lista pastreaza din `Detalii` numai `difera_in`,
`linii_plus` si `linii_minus` — restul se arunca pe loc. `schimbat` vine
oricum din alta parte, de pe `Rand`, calculat la comparare.

**Cost:** masurat. 6% din `detalii_obiect`, adica 0,05 ms pe obiect de 1
KB; pe un ecran de 30 de randuri, 1,5 ms. Mic, dar e munca din care nu
iese nimic.

**Cum se reproduce:** faza E din banc (`detalii_obiect intreg` vs `fara
masoara`).

**Siguranta:** CONFIRMAT.

**Reparatie propusa:** campurile scumpe din `Detalii` se calculeaza doar
pentru cine le cere (`cli` le arata, lista nu). Nu schimba rezultatul.

## K-VIT-MOTOR-9 — copii de blocuri si de definitii in bucle fierbinti (MIC)

**Unde:**
- `rust/core/src/segmentare.rs:772` — `rezultat.push(blocuri[i].clone())`: fiecare bloc pastrat se **copiaza** (text + vectorul de linii) in loc sa se mute;
- `rust/core/src/diff.rs:835-836` — `sv` / `sn`: inca o copie a textului fiecarui bloc, desi `Segmentare` il tine deja;
- `rust/core/src/diff.rs:782-783` — `bv` / `bn`: inca o copie, pentru fiecare subgol;
- `rust/module/diff-obiecte/src/plan.rs:37` — `amprenta_exacta`: `format!` copiaza toata definitia doar ca s-o treaca prin SHA-256;
- `rust/module/diff-obiecte/src/plan.rs:308`, `:322`, `:414`, `:425`, `:438` — `texte.get(&(p.baza.clone(), p.obiect.clone()))`: doua `String` alocate pentru fiecare cautare in harta, pe fiecare pas al planului.

**Ce se intampla:** textul fiecarui obiect ajunge sa existe in memorie in
4-5 exemplare in timpul unei comparari a unui obiect, iar pe 12.000 de pasi
de plan se aloca ~24.000 de siruri doar pentru chei.

**Cost:** estimat. Pe un obiect de 2.400 de blocuri, `segmentare.rs:772`
plus `diff.rs:835` inseamna doua copii complete ale textului (zeci de
KB), iar `bv`/`bn` inca una pe subgol; in masuratoarea F asta e o parte
din cele 137 ms ale lui `aliniaza_cu`, dar nu s-a izolat. Alocarile
din `plan.rs` sunt sub 50 ms pe 12.000 de pasi, dupa costul tipic al unui
`String` scurt.

**Cum se reproduce:** nu s-a izolat; se vede cu `valgrind --tool=dhat` sau
cu un alocator care numara, pe faza F.

**Siguranta:** PRESUPUS (codul e CONFIRMAT, efectul in milisecunde nu e
masurat separat).

**Reparatie propusa:** `std::mem::take` / `drain` in loc de `clone` la
segmentare; `plan_blocuri` si `perechi_replace` pe `&[&str]` in loc de
`&[String]`; `amprenta_exacta` cu `Sha256::update` de trei ori, fara
`format!`; cheia hartii de texte finale cautata cu un tip imprumutat
(`(&str, &str)` prin `Borrow`) sau harta schimbata pe o cheie plata. Niciuna
nu schimba rezultatul.

## K-VIT-MOTOR-10 — `cuvinte_de_cod` colectat intreg pentru un cuvant (MIC)

**Unde:** `rust/module/diff-obiecte/src/deploy.rs:145-148` si `:1387`

**Ce se intampla:** ca sa se afle daca un view contine `SCHEMABINDING`, se
construieste intai `Vec<Cuvant>` cu **toate** cuvintele de cod ale
obiectului, apoi `.iter().any(...)`. La fel la verificarea legaturilor de
pe server. Pe langa asta, la generarea deploy-ului lexerul trece prin
textul fiecarui obiect de ~10 ori (`capul`, `verifica_capul`, `span_nume`,
`cod_inchis`, `structura::verifica`, `nume_referite`, `constructii_dupa_2008`).

**Cost:** estimat: lexerul costa ~2 us pe KB (diferenta dintre `hinturi` si
`normalizeaza` in A'), deci ~10 treceri pe 12.000 de obiecte sunt ~0,25 s
la „Toate in plan". `Vec`-ul de cuvinte e o alocare per obiect.

**Cum se reproduce:** nu s-a masurat direct (ar cere binarul `gmotion` si
un instantaneu mare).

**Siguranta:** PRESUPUS.

**Reparatie propusa:** `cuvinte_de_cod` devine iterator (`impl Iterator`),
ca `any` sa se opreasca la primul cuvant gasit; pe termen lung, o singura
trecere de lexer per obiect, impartita de toti verificatorii din `deploy`.
Nu schimba rezultatul.

---

## Ce NU e de vina

Verificate si gasite nevinovate — ca sa nu se piarda timp pe ele a doua oara:

- **`seqmatch` nu e cubic.** Automatul de sufixe peste pragul de 250.000
  de perechi isi face treaba: scorul pe un obiect de 3.000 de instructiuni
  = 20 ms, alinierea completa 32 ms. Vechea bucla `difflib` era 38 s pe
  16.000 de linii; nu mai e cazul.
- **`perechi_replace` nu compara tot cu tot degeaba.** Retezarea pe
  `scor_maxim_posibil` e exacta (marginea din lungimi), iar plafonul
  `MAX_PRODUS_ALINIERE` taie segmentele patologice si le **raporteaza**,
  nu le degradeaza in tacere.
- **`plasare` nu e patratica in practica.** Candidatii sunt doar blocurile
  libere ale tintei, token-ii se calculeaza o data, si exista plafonul
  `MAX_COMPARATII_PLASARE`. Masurat: 2.400 de blocuri doar-in-martor = 24 ms.
- **`grupuri_diferente`, `uneste_dupa_plasare`, `echilibreaza_grupuri_din_tinta`
  au cautari liniare in bucle**, deci arata patratic la citire — dar lista
  de plasari contine numai blocurile fara pereche, deci e scurta. Masurat:
  5 ms pe 2.400 de blocuri, in amandoua cazurile extreme. Nu merita atins.
- **`plan.rs::Cautare` si `analiza_script.rs::IndexBaza`** sunt deja
  indexate; `impact::dependente` trece prin harti, nu prin cautare liniara,
  si e deja mutata de pe firul ferestrei (~0,5 s pe 12.000 de obiecte,
  dupa comentariul din `app/src/pornire.rs:421`).
- **`segmentare::StareInstructiune`** e liniara, nu mai renormalizeaza
  instructiunea intreaga la fiecare linie, si echivalenta cu varianta veche
  e probata prin oracol in teste.
- **Egalitatea de hash inainte de scor** (`comparare.rs:477`) e scurtatura
  care tine toata comparatia in picioare: 11.400 din 12.000 de obiecte se
  opresc acolo. Nu se atinge.
- **`aliniaza_cu` scaleaza liniar** in numarul de blocuri (17 / 36 / 80 /
  137 ms la 300 / 600 / 1.200 / 2.400), deci nu are un cost ascuns in
  numarul de blocuri.
