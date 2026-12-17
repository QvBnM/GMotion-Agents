# gmotion-core

<!-- api-hash: a07f518707cdc6ac -->

## Rol

Motorul de comparare a obiectelor SQL: normalizare, segmentare in blocuri, diff
aliniat, plasare, scoruri si rezumate. Singura implementare a acestei logici in
tot proiectul.

Detaliul fiecarui element sta in comentariul lui din cod; aici e doar
contractul.

## Nu face

- **Fara I/O.** Niciun `std::fs`, nicio retea, nicio baza de date. Compileaza pe
  `wasm32-unknown-unknown`, ca sa fie acelasi motor in backend si in editorul
  live: asa nu reapar cele doua motoare divergente din v3.4.
- Nimic specific unei interfete: fara culori, fara HTML, fara formatare de afisat.
- Nu citeste obiecte din baza (`db`) si nu decide ce se compara cu ce (modulul).

## API public

| Modul | Elemente | Ce face |
|---|---|---|
| `lexer` | `segmente`, `linii_go`, `linii_sqlcmd`, `comentariu_neinchis`, `Segment`, `Fel` | granitele cod / sir / identificator / comentariu (in octeti) si daca fiecare se inchide; liniile `GO` si comenzile / variabilele `sqlcmd`; `/*` neinchis |
| `compatibilitate` | `constructii_dupa_2008`, `ConstructieNoua` | constructiile T-SQL mai noi de SQL Server 2008 dintr-un text (doar pe cod), cu linia si versiunea: ce n-are voie sa trimita GMotion la un server |
| `structura` | `verifica`, `Problema`, `FelProblema`, `Bloc` | ce nu se inchide in text (`BEGIN`/`END`, `TRY`/`CATCH`, `CASE`, paranteze, siruri, `GO`), cu linia |
| `script` | `analizeaza`, `instructiuni`, `Script`, `Instructiune`, `Actiune`, `FelObiect`, `antet_create` | ce atinge un script de deploy, batch cu batch, doar pe cod; antetul de modul adus la `CREATE <FEL>` pentru comparare |
| `normalizare` | `norm`, `normalizeaza`, `pregateste_afisare`, `unifica_linii`, `calc_hash` | forma de comparare (doar pe cod), forma canonica, forma de afisare (care e si cea trimisa in baza), hash-ul |
| | `hinturi`, `amprenta_comentarii` | ce sterge normalizarea, ca amprente separate (invarianta 1d) |
| | `scor_similaritate`, `scor_pe_tokeni`, `tokeni_scor`, `round_py`, `scor_maxim_posibil` | scorul 0-100, rotunjirea ca in Python, marginea exacta de sus a scorului |
| `segmentare` | `segmenteaza`, `Segmentare`, `Bloc`, `split_statements`, `linii_start`, `cheie_bloc`, `are_cursor` | obiectul taiat in blocuri, **cu liniile pe care stau**; cheia de imperechere |
| `diff` | `compara`, `Comparare` | tot ce iese dintr-o comparare, calculat o data |
| | `diff_aliniat`, `RandDiff`, `Segment`, `FelSchimbare`, `TipDiferenta` | randurile diferentei; `Mutat` vine pe doua randuri legate prin `mutat_cu` |
| | `rezumat_rapid`, `rezumat_si_masura_rapide`, `rezumat_diff`, `masoara`, `Masura` | rezumatul si masura pentru lista |
| | `marcaje_pe_linii`, `e_bloc_banal` | bucatile schimbate pe liniile blocului (**in caractere**); blocurile care nu pot ancora |
| `aliniere` | `aliniaza`, `aliniaza_cu`, `Aliniere`, `RandAliniat`, `Linie` | diff-ul asezat pe linii, ce deseneaza editorul |
| | `diff_aliniat_cu`, `diff_aliniat_cu_raport` | diff-ul cu unirea ciclului de cursor |
| | `aplica_blocuri`, `aplica_blocuri_la`, `Loc`, `loc_la_linie`, `loc_al_randului` | **„Aplica bloc"**: singura cale prin care editorul, tragerea, modul ghidat si `cli` scriu un bloc; locul unui bloc lasat (doar o diferenta se inlocuieste) |
| | `compune`, `compune_plasat` | textul din dreapta cu blocurile alese luate din stanga |
| | `plasari_aliniere`, `plasari_aliniere_cu_raport` | plasarea pe o aliniere, ce arata ecranul |
| `plasare` | `plasari`, `plasari_cu_raport`, `RaportPlasare`, `grupuri_diferente` | unde ajunge fiecare bloc care difera; grupurile cum le vede omul |
| | `sugereaza`, `Sugestie`, `Tinta`, `cel_mai_apropiat`, `tokeni_potrivire` | port 1:1 al plasarii din `mostenire/ui.py`, cu pragurile lui |
| `seqmatch` | `SequenceMatcher` | port fidel al `difflib.SequenceMatcher`, `autojunk=False`; `operatii()` numara pasii |
| `clasificare` | `clasifica_diferente`, `clasifica_randuri`, `Clasificare` | in ce difera doua versiuni: cod / siruri / comentarii |
| | `propozitie`, `eticheta`, `*_in`, `traduce_eticheta` | textele din previzualizare si din coloana „Difera in" |
| radacina | `TIPURI_OBIECTE`, `nume_tip`, `nume_tip_in`, `Limba` | tipurile comparate (`P`, `V`, `FN`/`IF`/`TF`, `TR`) si numele lor, in romana sau engleza |

## Invariante

Numerele sunt citate din cod si teste; nu se renumeroteaza.

1. **Semantica portata e cea a motorului JS** din `mostenire/ui.py`, nu cea din
   `mostenire/motor.py`: diferentele fata de `motor.py` sunt corecturi de bug.
   Abaterile deliberate (normalizarea nu atinge sirurile si identificatorii
   ne-simpli) stau in `DIVERGENTE_DELIBERATE` din `tests/conformitate.rs`,
   niciodata in fixture-ul regenerat.
1a. **Alinierea nu se ancoreaza pe blocuri banale**, iar antetul obiectului e
   perechea antetului, oricat de diferite ar fi (`tests/aliniere_reala.rs`).
1b. **Doua texte cu aceeasi forma normalizata sunt identice; orice alta
   diferenta e diferenta.** „Identic" nu foloseste nici scorul, nici
   segmentarea. Segmentarea lor e aceeasi doar pentru antet (nu se desparte
   pana la `AS`-ul lui); in rest blocurile se taie pe linii, deci doua
   instructiuni lipite pe o linie sau despartite pe doua dau alte blocuri
   la acelasi hash, iar editorul arata asezarea diferita (K-CORE-13).
1c. **Un comentariu lipit de o instructiune e al ei**: se aplica si se muta
   odata cu ea.
1d. **Comentariile si hinturile sunt vizibile fara sa fie „cod".** Au amprente
   proprii, aratate in „Difera in"; verdictul pe cod nu se schimba.
1e. **Fals, deliberat, pe intrare malformata** (un `[`, un `'` sau un `/*`
   neinchis): invarianta 5, idempotenta lui `pregateste_afisare` si a doua
   jumatate din 5b cad. Un `/*` neinchis in dreapta face din restul ei
   comentariu, iar „Aplica toate" pune blocurile stangii tot in el (liniile
   apar de doua ori); rezultatul ramane cu comentariul neinchis, deci deploy-ul
   il refuza (GM-MOD-019, K-CORE-15). Acolo nu exista un raspuns corect.
2. `scor_similaritate(x, x) == 100.0`.
3. `norm` e idempotenta.
4. `split_statements` nu taie in interiorul unui literal, al unui comentariu
   bloc, al unei paranteze deschise sau al unui `CASE`.
4b. **Granitele le da `lexer`**, si in segmentare: nu exista al doilea lexer.
    Comentariul `--` se inchide la `\n` si la capetele fara `\n` (CR singur,
    NEL, U+2028, U+2029), ca `GO` in `linii_go` (K-CORE-8).
4c. **Un bloc e o instructiune intreaga si nimic in plus.** `BEGIN` si `END` au
   blocuri proprii (afara de corpul unui `IF` / `WHILE` / `ELSE`); o
   instructiune neterminata nu se rupe. O diferenta aplicata singura nu
   dezechilibreaza `BEGIN` / `END`.
4d. **O instructiune neterminata nu inghite obiectul**: peste
   `MAX_LINII_INSTRUCTIUNE` se termina cu forta si
   `Segmentare::instructiuni_retezate` o spune.
4e. **Un bloc e exact liniile lui din original, unite cu `\n`** (`Bloc::linii`).
   Pozitia unui bloc nu se cauta niciodata in text.
4f. **`Segmentare::normalizate` e `norm` pe blocuri, bloc cu bloc**: aceeasi
   lungime ca `blocuri` si `normalizate[i] == norm(&blocuri[i].text)`.
   Segmentarea le calcula oricum; cine imperecheaza blocuri le primeste gata,
   in loc sa normalizeze a doua oara (K-VIT-MOTOR-2).
5. `split_statements` nu pierde si nu dubleaza cod:
   `norm(blocuri.join("\n")) == norm(cod)`. Forma mai tare (concatenare egala
   cu intrarea) e falsa intentionat: se arunca liniile goale separatoare si
   blocurile numai comentariu, iar blocurile unite se lipesc cu un `\n`. Deci
   textul unui bloc nu e garantat subsir al originalului; pozitia vine din
   `Bloc::linii` (4e).
5b. **`compune` cu nimic aplicat da exact textul din dreapta, octet cu octet;
   cu toate diferentele aplicate, forma normalizata e a stangii.**
   `aplica_blocuri` pastreaza prima jumatate; in schimb blocul aplicat ajunge
   intreg, iar din dreapta nu se pierde mai mult decat blocul inlocuit.
5c. **Alinierea pe linii nu schimba ce linii apartin unui bloc**, doar cum se
   aseaza fata in fata.
6. Functiile sunt totale pe UTF-8 valid: nu intorc `Result`, nu dau panica.

## Erori tipice

| Simptom | Unde caut |
|---|---|
| Obiecte identice raportate „modificate" | `normalizare.rs` |
| Modificare reala raportata „identic" | granitele din `lexer.rs`, apoi `normalizare.rs` |
| Scor absurd | `scor_similaritate`, `round_py` |
| Bloc taiat intr-un sir / comentariu / `CASE`; obiect intreg intr-un bloc | `segmentare.rs` (stiva, `lexer::segmente`) |
| `UNION`, cursor `FOR`, `INSERT ... SELECT` rupt in doua | `uneste_blocuri_compuse`, `uneste_cicluri_cursor` |
| Bloc „modificat" printr-un `BEGIN` / `END` lipit; „Aplica" pierde un `END` | `RE_INCEPUT_INSTRUCTIUNE`, `asteapta_corp` |
| Bloc desenat la alta linie; „Aplica" schimba alte linii | `Bloc::linii`, `linii_start`, `aliniaza` |
| Numar de blocuri diferit de cel din editor | `segmentare.rs` |
| Segmentarea unui obiect mare dureaza secunde | `StareInstructiune`, `MAX_LINII_INSTRUCTIUNE` |
| „sters + adaugat" in loc de „modificat" | `perechi_replace` in `diff.rs` |
| „Aplica" pune text final desi nu s-a aplicat nimic | `aplica_blocuri_la` da `Option`: `None` = nimic aplicat |
| Reordonare iesita „modificat" in loc de „mutat" | `plan_blocuri`, `marcheaza_mutarile` |
| Lista si editorul numara altfel diferentele | `plan_blocuri`: singurul loc al imperecherii |
| Doua linii fara legatura fata in fata intr-un bloc | `perechi_linii`, `PRAG_LINIE` |
| Rezumat cu blocuri inexistente | `rezumat_rapid`, `rezumat_diff` |
| Rezultat diferit de `difflib` | `seqmatch.rs`, `autojunk=False` |
| Sugestie de plasare diferita de v3.4 | pragurile din `plasare.rs` |
| „Difera in: comentarii" pe hash identic | intentionat, invarianta 1d |

### Capcane

- **Un test de conformitate cazut inseamna intai ca portul Rust e gresit.**
  Versiunea Rust nu e identica cu `motor.py`, si e corect asa; nu o „repara"
  spre el. Orice diferenta noua fata de v3.4 intra in `*.asteptari.json` cu
  motivul ei, niciodata „ca sa treaca poarta".
- **Granitele cod / sir / comentariu se decid doar in `lexer.rs`.** O regula noua
  pe text care nu trece prin el reintroduce clasa de bug-uri reparata la etapa 7.
- **Textul de afisare e si textul care pleaca in baza**: o regula noua in
  `pregateste_afisare` schimba datele produse de proceduri in PROD.
- **Fixture-ul de plasare se regenereaza ruland pagina v3.4**:
  `unelte/regenereaza-fixture-plasare.sh` (cere `node` si `playwright`), cu
  motivul in `JURNAL.md`.
- **Un fuzz care trece nu e un fuzz care functioneaza**: strica deliberat codul
  si uita-te daca il prinde.

## Testare

```
cd rust && cargo test -p gmotion-core
```

| Fisier | Ce pazeste |
|---|---|
| teste unitare | cazuri numite, per modul |
| `tests/conformitate.rs` | `referinta/cazuri.json` contra fixture-ului JS (`referinta/rezultate_js.json`) |
| `tests/plasare.rs` | paritatea plasarii cu pagina v3.4 (`referinta/plasare_js.json`) |
| `tests/invariante.rs` | fuzz dirijat, determinist, pe invariantele 2-6 |
| `tests/calitate.rs` | mutatii cunoscute pe obiectele reale: se raporteaza exact mutatia |
| `tests/aliniere_reala.rs`, `tests/script.rs`, `tests/structura.rs` | obiecte si scripturi reale |
| `tests/cost.rs` | garzi de cost pe numere deterministe (pasi, normalizari, comparatii), nu pe timp |

Nu acopera: performanta (`examples/bench.rs`) si alinierea din `diff.rs` la
nivel de invariante.

## Depanare

```
cd rust && cargo test -p gmotion-core <nume_test> -- --nocapture
cargo run --release --example bench      # cere referinta/corpus_bench.json
```

- Un caz nou intra in `referinta/cazuri.json`, fixture-ul se regenereaza prin
  `unelte/regenereaza-fixture.sh` (cere `node`), si abia apoi se repara codul.
- Un esec de fuzz se reproduce cu seed-ul din mesaj (`SEED_URI` in
  `tests/invariante.rs`).
- `referinta/corpus_bench.json` nu e in git:
  `python3 -I referinta/genereaza_corpus.py`.
- Unde difera de motorul vechi: `python3 -I referinta/compara.py`.
