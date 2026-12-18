# Masuratori pe baze reale, 2026-12-17

**Sursa:** doua jurnale `GMOTION_JURNAL=debug` trimise de Mihai, din
versiunea publicata **476** (deci **fara** K-VIT-DATE-3, unit mai tarziu in
#29 si publicat ca 477). O rulare pe un server de client
(`CHARISMA-DB\CHARISMA`, auth SQL, prin retea) si una pe masina lui
(`TS2409\MIHAIG`, auth Windows). Masurate de aplicatie, nu de mine.

Auditul din 2026-12-16 a fost facut **fara SQL Server**: costurile de acolo
sunt citite din cod si estimate. Fisierul asta e prima confruntare a acelor
estimari cu baze adevarate, si rastoarna una dintre ele.

## Ce s-a masurat

Server, o comparare (Before 15,0 s · After 13,9 s · comparare 5,7 s):

| interogare | randuri | timp | din citire |
|---|---|---|---|
| obiecte (cu `m.definition`) | 18.469 | **9.920 ms** | ~66% |
| coloane (tabelele) | 49.281 | **900 ms** | ~6% |

Local, aceeasi comparare (Before 2:07 · After 27,9 s · comparare 4,5 s):

| interogare | randuri | timp |
|---|---|---|
| obiecte | 21.249 | 50.148 ms |
| coloane | 61.111 | 70.890 ms |

Rularea locala e vizibil bolnava (vezi M-CLIENT-3), deci cifrele curate sunt
cele de pe server.

---

## M-CLIENT-1 — K-VIT-DATE-3 isi supraestima partea: coloanele sunt 6%, nu gatuirea

**Ce spunea auditul:** a doua interogare intoarce un rand pe coloana, deci
sute de mii de randuri pe o baza CharismaERP, si de aici „~1,5 milioane de
alocari pe baza". Reparatia propusa avea doua jumatati: taierea alocarilor
(partea Rust) si scoaterea datelor tabelului din randul de coloana (partea
SQL, care schimba ce se cere de pe server).

**Ce arata masuratoarea:** pe server, interogarea de coloane ia **900 ms din
~15 s**. Partea de SQL ar taia o fractiune din acei 6%, in schimbul unui
dus-intors in plus pe fiecare baza — si bazele se citesc acum in paralel
(K-VIT-DATE-2), deci costul se inmulteste cu numarul lor.

**Concluzie: partea de SQL din K-VIT-DATE-3 nu se face.** Partea Rust, deja
unita in #29, ramane justificata pe cont propriu: 149 → 23,9 ms si 97 → 13 MB
pe 200.000 de randuri de coloana, masurat in release, si taie varful de
memorie, care pe o masina cu putina memorie se simte ca sacadare.

**De retinut pentru alte gasiri:** proba intermediara a testerului din CI
dadea exact pe dos (3,2 s pe coloane fata de 21 ms pe obiecte), pentru ca baza
lui sintetica avea 3000 de tabele si obiecte goale. O baza de proba fara text
SQL adevarat in obiecte masoara altceva decat CharismaERP.

---

## M-CLIENT-2 — Costul adevarat al citirii e `m.definition`, si nu e in audit

**Unde:** `rust/db/src/sqlserver.rs`, `interogare_obiecte()`.

**Ce se intampla:** interogarea de obiecte aduce `m.definition` — textul SQL
intreg al fiecarei proceduri, functii, vederi si trigger. Pe 18.469 de
obiecte asta inseamna 9,9 s, adica **de unsprezece ori** cat costa cele 49.281
de randuri de coloane. Auditul nu are nicio gasire pe interogarea asta:
atentia s-a dus spre numarul de randuri, nu spre cat cantareste un rand.

Pe langa text, fiecare rand mai cere serverului doua calcule proprii:
`OBJECTPROPERTY(o.object_id, 'IsEncrypted')` si un `EXISTS` peste
`sys.crypt_properties`. Primul se foloseste **numai** cand definitia e `NULL`
(obiect criptat sau fara drept), adica aproape niciodata.

**Cost:** CONFIRMAT ca interogarea domina citirea (9,9 s din ~15 s). NEMASURAT
cat din ea e transferul textului, cat e `OBJECTPROPERTY` si cat `EXISTS`.

**Cum se desparte:** aceeasi interogare rulata de mana in SSMS, o data cum e,
o data fara cele doua coloane calculate, o data cu `LEN(m.definition)` in loc
de `m.definition`. Trei cifre, si se stie incotro.

**Nereparat.** Nu se atinge fara masuratoarea de mai sus: tot ce se taie de
aici schimba ce se citeste de pe server.

---

## M-CLIENT-3 — Before se citeste pe alt drum decat After, si nu e niciodata paralel

**Unde:** `rust/app/src/pornire.rs:489` (`sursa_db.obiecte(...)`, pentru
Before) fata de `:508`/`:510` (`obiecte_multe(...)`, pentru After).

**Ce se intampla:** cele doua jumatati ale unei comparari trec prin **doua
implementari diferite** ale aceleiasi treburi. Before merge prin drumul
sincron, o baza, o conexiune; After merge prin drumul paralel. In jurnal se
vede direct: `citesc bazele baze=1 paralel=1` apare numai pentru After.
Consecinta practica: **`paralelism_citire` nu atinge niciodata partea Before**,
oricat ar fi pus.

AGENTS.md, regula 3: „Un singur motor. Daca apare a doua implementare a
aceleiasi logici, aia nu e o optimizare, e bug-ul din v3.4 reintrodus."

**Observatia care a scos asta la iveala:** local, Before a durat **2:07** iar
After **27,9 s**, pe aceeasi conexiune si cu baze practic identice ca marime
(21.249 fata de 21.234 obiecte, 61.111 fata de 61.117 coloane). De 4,3 ori.
Pe server aceeasi pereche a dat 15,0 fata de 13,9 s, adica nimic.

**Ce nu stim:** daca cele 4,3 ori vin din drumul de cod, din cache-ul rece al
serverului la prima citire, sau din a doua instanta a aplicatiei care rula
atunci pe aceeasi masina. Nu se pot separa dintr-o singura rulare.

**Cum se separa:** aceeasi comparare de doua ori la rand, cu o singura
aplicatie pornita (a doua rulare are cache-ul cald), apoi inca o data cu doua
aplicatii. Daca a doua rulare singura e rapida, era cache-ul; daca ramane
lenta, e drumul de cod.

---

## M-CLIENT-4 — Doua instante se incetinesc reciproc, fara nicio eroare

**Ce a observat Mihai:** cu aplicatia deja pornita, a doua instanta „mergea cu
timpul aiurea", fara eroare si fara sa para ca o lasa sa continue.

**Ce arata jurnalele:** niciun mesaj de eroare, niciun lacat, amandoua
rularile s-au terminat. Singurul lacat intre procese e cel de sesiune din
`platforma::sesiune::blocheaza` (asteapta tacut pana la 60 s), dar el e
folosit **numai din CLI**, nu din fereastra. Deci nu e un blocaj, ci concurenta
pe resurse: doua ferestre plus SQL Server pe aceeasi masina.

**Siguranta:** CONFIRMAT ca nu exista blocaj intre doua ferestre (cod si
jurnale). PRESUPUS pentru cauza incetinirii.

**Nereparat.** Daca proba din M-CLIENT-3 arata ca a doua instanta e de vina,
intrebarea devine „ce face aplicatia cand mai exista una" — si aia e o decizie
de produs, nu o reparatie de viteza.

---

## M-CLIENT-5 — Un clic pe un rand opreste interfata 163 ms

**Unde:** drumul de redesenare dupa `ClicPeRand`; candidatii sunt
K-VIT-RANDARE-7 (umbrele cu blur, recalculate pixel cu pixel in randarea
software) si K-VIT-RANDARE-8 (hasura ca imagine repetata pe fiecare rand).

**Ce arata jurnalul:**

```
sughit: interfata s-a oprit si si-a revenit durata_ms=163 ecran=Lista
        cauza=comanda ClicPeRand(32) ms_comanda=0
```

`ms_comanda=0` e partea importanta: **comanda in sine a durat zero**. Cele 163
ms sunt redesenarea de dupa ea. Deci nu e logica de lista, e desenarea.

**Cadrele din aceleasi jurnale**, pe secvente de cate un minut:

| cand | cadre | peste 16,7 ms | p99 / cel mai lung |
|---|---|---|---|
| dupa comparare | 1437 | 147 (10%) | 79,1 ms |
| in repaus | 721 | 0 | 7,9 ms |
| derulare | 816 | 12 | 27,9 ms |
| clic pe rand | 781 | 20 | 289,7 ms |
| local, derulare | 3505 | 49 | 141,7 ms |

Deci sacadarea e reala dar moderata (1-10% din cadre), cu varfuri rare si
mari. In repaus e zero, ceea ce confirma ca nu e o taxa pe cadru.

**Nereparat.** K-VIT-RANDARE-7 schimba ce se vede (umbrele devin mai stranse)
si asteapta decizia lui Mihai; K-VIT-RANDARE-8 nu schimba nimic vizibil.

### Amandoi candidatii masurati (2026-12-18): niciunul nu explica cele 163 ms

`masura_ui`, `--release`, 1920x1080, instantaneu de 12.000 de obiecte, pe
containerul asistentului. Cifrele si de ce, pe larg, in `randare.md`, sub
fiecare gasire. Pe scurt:

- **K-VIT-RANDARE-8 (hasura): nu costa nimic.** Acelasi binar, pornit o data cu
  hasura si o data fara, e **mai incet fara** (clic pe rand 6,3 -> 7,5 ms).
  Tigla e opaca si acopera tot: nu se adauga peste fond, ii tine locul.
  **Gasirea e gresita si nu se repara.**
- **K-VIT-RANDARE-7 (umbre): 2,2 ms pe cadru, si numai cu bara laterala
  deschisa** peste continut (derulare 11,4 -> 9,2 ms cu plafonul la 12 px). Cu
  bara inchisa, zero: pe ecranul listei celelalte umbre de 24 px stau pe meniuri
  si pe panoul de filtre, care nu sunt pe ecran.

Un clic pe un rand, redesenat intreg la 1920x1080, costa aici **6-8 ms**.
Amandoua gasirile la un loc sunt sub 10% din cadrul asta. Chiar inmultit cu cat
e masina clientului mai inceata, nu se ajunge la 163 ms dintr-un cadru de ~10
ms, si nici la cele 289,7 ms ale celui mai lung cadru din secventa de clicuri.

**Deci M-CLIENT-5 ramane neexplicat, si cauza nu e pe lista candidatilor.** Ce
nu s-a masurat inca, si ce ar trebui incercat mai departe:

- cele 163 ms sunt un varf rar (20 de cadre din 781, cel mai lung 289,7 ms), nu
  taxa pe cadru — forma asta nu seamana cu cost de pixeli, ci cu ceva facut o
  singura data: o alocare mare, un asezat in pagina al intregii liste, o cautare
  de font care nu era in cache.
- lista clientului are 28.405 randuri vizibile si 18.469 obiecte; aici au fost
  12.000. Daca pretul creste cu numarul de randuri **din model**, nu cu cele de
  pe ecran, atunci nu e desenare, e asezare in pagina — si se vede marind
  instantaneul, nu plafonand umbrele.
- urmatoarea masuratoare utila nu e inca o gasire din audit, ci un jurnal de la
  Mihai cu `--fps` pe acelasi server, cu bara laterala o data deschisa si o data
  inchisa: asta separa cele doua ipoteze fara sa ghicim.
