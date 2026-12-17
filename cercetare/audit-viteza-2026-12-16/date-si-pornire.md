# Audit viteza — date si pornire

**Data:** 2026-12-16 · **Etapa:** 52 · **Branch:** `claude/viteza-17974456315451`
**Zona:** `rust/db`, `rust/platforma` si drumul de pornire al aplicatiei
(`rust/app`, pana la primul cadru desenat).

Judecata e facuta pentru un Windows Server fara placa video, cu procesor slab
si putine fire. Nu s-a modificat niciun fisier de cod. Nu exista SQL Server
aici, deci tot ce tine de retea si de TDS e citit, nu rulat; la fel tot ce e
`cfg(windows)` (DPAPI, consola, monitoare).

## Sumar

| Cod | Titlu | Gravitate |
|---|---|---|
| K-VIT-DATE-1 | Toate sesiunile se citesc, se decripteaza si se parseaza de doua ori pe firul ferestrei, inainte de primul cadru | MARE |
| K-VIT-DATE-2 | Fereastra nu foloseste citirea paralela din `db`: o conexiune noua (si un runtime tokio nou) pe fiecare baza, secvential | MARE |
| K-VIT-DATE-3 | Doua interogari pe baza, toate coloanele tuturor tabelelor, si ~6 siruri alocate pe fiecare rand de coloana | MARE |
| K-VIT-DATE-4 | Jurnalul: scriere nebufferata in fisier plus a doua formatare pentru tampon, la fiecare eveniment `gmotion=debug` | MEDIU |
| K-VIT-DATE-5 | Verificarea actualizarii la pornire: doua conexiuni TLS separate, pornite inainte de primul cadru | MEDIU |
| K-VIT-DATE-6 | `curata_la_pornire()`: creare si blocare de fisier in directorul programului, pe firul ferestrei | MEDIU |
| K-VIT-DATE-7 | Configurarea se rescrie cu `sync_all` pe firul ferestrei la fiecare schimbare de tema, limba sau pliere | MEDIU |
| K-VIT-DATE-8 | Dupa fiecare salvare sosita si dupa redenumire/uitare se reciteste tot directorul de sesiuni, pe firul ferestrei | MEDIU |
| K-VIT-DATE-9 | Cu `--sursa`, instantaneul se citeste si se parseaza intreg la fiecare deschidere, iar obiectele se cloneaza pe baza | MEDIU |
| K-VIT-DATE-10 | `date_salvare` cloneaza in adanc revizuirea, editarile si taburile pe firul ferestrei | MIC |
| K-VIT-DATE-11 | Un runtime tokio multi-thread si un text SQL construit din nou pentru fiecare sursa deschisa | MIC |
| K-VIT-DATE-12 | Rotatia jurnalului (citire de director, stergeri, deschidere exclusiva) e pe drumul primului cadru | MIC |

Ordinea pe drumul pana la primul cadru, din `ruleaza()`:
`jurnal` (main.rs:528) -> `Sesiuni::pentru_modul` (568) -> **`recente()` (575)**
-> registru module (593) -> `Aplicatie::new()` (651) -> **`leaga_actualizarea`
(668, cu `curata_la_pornire` si pornirea verificarii)** -> configurare (672) ->
geometrie (679) -> cateva sute de legari de callback-uri -> `deseneaza()`
(2886) -> `run_event_loop()` (2898). Tot ce e mai sus intarzie primul cadru.

---

## K-VIT-DATE-1 — Sesiunile, citite si parsate de doua ori inainte de primul cadru

**Unde:** `rust/app/src/main.rs:575` -> `rust/app/src/stare.rs:1992`
(`recente`) -> `rust/platforma/src/sesiune.rs:552` (`lista`) ->
`rust/module/diff-obiecte/src/revizuire.rs:356` si
`rust/module/diff-obiecte/src/editare.rs:259` (`din_sesiune`).

**Ce se intampla:** `recente()` ruleaza pe firul ferestrei, inainte de
`Aplicatie::new()`. `lista()` citeste **fiecare** `.dat` din
`<date>/sesiuni/diff-obiecte`, il trece prin `deprotejeaza` (pe Windows:
`CryptUnprotectData`, un apel DPAPI pe fisier) si il parseaza cu
`serde_json::from_slice` intr-un `Sesiune` al carui camp `date` e un
`BTreeMap<String, serde_json::Value>` — deci tot progresul (bife, omise,
deployate, note, **textele finale editate**) ajunge ca arbore `Value` in
memorie. Apoi, pentru fiecare sesiune, `recente()` cheama `Revizuire::din_sesiune`
si `Editari::din_sesiune`, care fac fiecare `v.clone()` pe acel `Value` si
`serde_json::from_value` — doar ca sa afle **trei numere** („N revizuite · M
omise · K editate"). Adica aceeasi informatie se parcurge de trei ori pe
sesiune, din care de doua ori inutil.

In plus, lista nu e plafonata: comentariul din `stare.rs:1990` spune explicit
„**Toate**: bara laterala le stivuieste sub zona lor, deci nu se mai taie la
opt". Costul creste la nesfarsit cu numarul de comparari facute vreodata, si
nimic nu citeste intai `mtime` ca sa parseze doar ce se arata.

**Cost (masurat partial, extrapolat explicit):** un `.dat` real scris de
`gmotion revizuire` are **~185-235 octeti pe obiect bifat** (masurat: 1029
octeti pentru 3 obiecte; 3.701.071 octeti pentru 20.003). O comparare
CharismaERP cu cateva mii de obiecte diferite da deci sesiuni de ordinul
megaoctetilor, iar `editari` (textul final intreg al fiecarui obiect atins)
poate adauga inca atat.

Masurat aici, pe o sesiune de 3,7 MB, cu binarul **de depanare** (`cargo` fara
`--release`), diferenta fata de o sesiune de 1 KB:

```
export GMOTION_DIR_DATE=<dir temporar>
# sesiune mica vs. sesiune de 3,7 MB, acelasi `revizuire`, alternativ
./rust/target/debug/gmotion revizuire --sursa referinta/instantanee/previzualizare.json \
  --referinta CharismaERP_Referinta --baze CharismaERP_Client1
mic 787 ms · mare 967 ms · mic 748 ms · mare 884 ms
```

deci **~150-180 ms pentru 3,7 MB**, pentru **o** citire si **un** `din_sesiune`
(cat face CLI-ul). Fereastra face `from_slice` + doua `clone`+`from_value` pe
sesiune, deci de ordinul a de 2-3 ori mai mult, inmultit cu numarul de
sesiuni. Chiar daca `--release` ar fi de 10 ori mai rapid decat depanarea, pe
un procesor de server slab (de 3-4 ori mai lent decat cel de aici) raman zeci
de milisecunde pe megaoctet si pe sesiune: cu 10 sesiuni de cateva MB,
**sute de milisecunde pana la o secunda de fereastra inexistenta**, plus un
apel DPAPI pe fisier (nemasurabil aici, PRESUPUS).

**Cum se reproduce:** se pun N fisiere `.dat` mari in
`%APPDATA%\GMotion\sesiuni\diff-obiecte` (sau se fac N comparari reale si se
bifeaza mult), apoi se porneste `gmotion-ui.exe` cu `GMOTION_JURNAL=debug` si
se citesc liniile `pas=... "pornire"` din jurnal. **Atentie:** pasul `recente`
nu e masurat de `masoara(...)` — intre „sesiuni" si „module" nu exista niciun
reper, deci exact acest cost e invizibil azi in jurnal.

**Siguranta:** CONFIRMAT pentru drumul de cod si pentru dimensiunile de fisier
(masurate); PRESUPUS pentru costul in milisecunde pe masina lui Mihai.

**Reparatie propusa:**
1. un pas `masoara("recente", t)` in jur de `main.rs:575`, ca sa nu mai
   discutam din presupuneri;
2. `recente()` sa nu mai treaca prin `din_sesiune`: numerele de afisat se pot
   lua direct din `Value` (`as_object().len()` pe `revizuire.baze[*]`), fara
   `clone` si fara `from_value`;
3. ordinea listei vine din `salvata`, care e in fisier, dar sortarea dupa
   `mtime` permite citirea lenesa: se parseaza doar primele cateva sesiuni, si
   restul la derulare;
4. mai bine: `recente()` mutat pe un `fir::Lucru` ca orice lucru lung
   (exista deja mecanismul si ceasul de 120 ms care aduce rezultatele), iar
   fereastra porneste cu bara laterala goala si se umple dupa primul cadru.

---

## K-VIT-DATE-2 — Fereastra citeste bazele secvential, cu o conexiune noua pe baza

**Unde:** `rust/app/src/pornire.rs:495-503` (bucla din `citeste`);
`rust/db/src/sqlserver.rs:556` (`obiecte_multe`, **nefolosit de fereastra**).

**Ce se intampla:** `pornire::citeste` deschide sursa (martorul), apoi, pentru
**fiecare** baza bifata, cheama `deschide(c, &c.baza)` *in bucla* si
`db.obiecte(nume)`. `deschide` construieste de fiecare data un
`SursaSqlServer` nou — deci un runtime tokio nou, o conexiune TCP noua, TLS,
login — si, pentru o instanta numita, inca o intrebare UDP la SQL Browser
(`port_tinta`, `sqlserver.rs:641`, timeout 2 s). Sursa `db` are deja metoda
facuta pentru asta, `obiecte_multe`, cu `PARALELISM = 4` conexiuni, dar o
folosesc **doar** `rust/cli/src/comenzi.rs:247` si `:364`. Fereastra, adica
exact locul unde omul asteapta uitandu-se la ecran, merge pe drumul lent.

Propriul comentariu din `sqlserver.rs:553` spune cat costa: „Secvential, pe o
retea cu latenta mare (VPN) citirea a doua baze CharismaERP a durat 48,6 s
fata de 28,9 s in v3.4; pe LAN diferenta nu se vedea (19 s)." Acela e exact
comportamentul ferestrei de azi.

**Cost:** pentru N baze, N+1 conexiuni (TCP+TLS+login, ~100-500 ms fiecare pe
retea obisnuita, mai mult pe VPN) + N+1 cautari de port la SQL Browser pentru
instante numite + 2(N+1) interogari, toate in serie. Estimat, pe baza
numerelor din comentariul citat: diferenta de ordinul **zecilor de secunde**
pe VPN, pe o comparare cu cateva baze. Nemasurat aici (fara SQL Server).

**Cum se reproduce:** `gmotion-ui.exe`, conectare la un server cu 3-4 baze
bifate, `GMOTION_JURNAL=debug`; in jurnal apar N+1 linii „deschid conexiunea"
una dupa alta, niciodata suprapuse. Aceeasi comparare din `gmotion compara`
scrie „citesc bazele ... paralel=4".

**Siguranta:** CONFIRMAT (cod).

**Reparatie propusa:** `pornire::citeste` sa cheme `obiecte_multe` cand sursa e
un server si bazele au aceeasi conexiune de tinta, cu `progres` legat la
`Pas`. **Atentie la masina lui Mihai:** `PARALELISM = 4` pe un server cu doua
fire poate fi mai rau decat 2 (patru runtime-uri tokio si patru deserializari
de randuri pe doua nuclee, plus memorie de patru ori). Deci paralelismul
trebuie sa devina `min(4, max(2, available_parallelism()))` si sa poata fi
fixat din `configurare.json`, nu o constanta.

---

## K-VIT-DATE-3 — Cat se cere si cat se copiaza degeaba de pe server

**Unde:** `rust/db/src/sqlserver.rs:490` (`obiecte`), `:664` (`citeste_baza`),
`:718` (`tabele_din_randuri`), `:836` (`obiecte_din_randuri`);
`rust/db/src/tabele.rs:17` (`INTEROGARE_TABELE`), `:92`
(`tabele_din_coloane`).

**Ce se intampla:**
1. **Doua interogari pe baza**: obiectele (`sys.sql_modules`) si *toate
   coloanele tuturor tabelelor utilizatorului*. A doua intoarce **un rand pe
   coloana**, nu pe tabel: pe o baza CharismaERP cu mii de tabele a zeci de
   coloane sunt sute de mii de randuri.
2. `modify_date` si `create_date` ale tabelului sunt in **fiecare** rand de
   coloana, deci se transmit si se aloca de zeci de ori pe tabel.
3. `tabele_din_randuri` aloca, pe fiecare rand de coloana, 4 `String`
   (`schema`, `tabel`, `nume coloana`, `tip`) plus doua `Option<String>`
   pentru date — ~6 alocari pe coloana. Apoi `tabele_din_coloane` ->
   `definitie_tabel` mai face cate un `format!` pe coloana plus un `join`.
   Pentru 200.000 de coloane inseamna ordinul a **1,5 milioane de alocari si
   eliberari** pe baza, pe un procesor slab.
4. `into_first_result()` materializeaza **toate** randurile intr-un
   `Vec<Row>` inainte de conversie, deci varful de memorie e „randuri brute +
   obiecte convertite" in acelasi timp. Pe un server cu putina memorie asta
   inseamna paginare — iar paginarea, nu CPU-ul, e cea care se simte ca
   sacadare.

**MASURAT INTRE TIMP (2026-12-17):** estimarea de mai jos era gresita in
proportie. Pe o baza CharismaERP reala, interogarea de coloane ia **900 ms din
~15 s de citire**, iar cea de obiecte 9.920 ms. Deci partea de SQL din
reparatia propusa **nu se face**; partea Rust e facuta si unita in #29. Vezi
`masuratori-client-2026-12-17.md`, M-CLIENT-1 si M-CLIENT-2.

**Cost:** estimat, din numarul de randuri si de alocari de mai sus; nemasurat
(fara SQL Server). Comentariul din `sqlserver.rs:106` da un reper vechi: „~21.000
de obiecte dureaza ~10 s pe o retea locala" — acolo nu intra numarul de
coloane.

**Cum se reproduce:** `gmotion compara --server ... --baze <baza mare>` cu
`GMOTION_JURNAL=debug`: liniile „interogare ... randuri=... ms=..." arata
separat cele doua interogari; a doua (coloanele) are de obicei un ordin de
marime mai multe randuri decat prima.

**Siguranta:** CONFIRMAT pentru forma interogarilor si pentru alocari
(cod); PRESUPUS pentru ponderea in timpul total.

**Reparatie propusa:** nu se schimba ce se compara (fixture-urile raman octet
cu octet), doar cum se aduce:
- datele tabelului scoase din randul de coloana intr-o a doua interogare mica
  pe tabel, sau citite o data pe tabel prin `ORDER BY` + prima aparitie;
- conversia facuta in flux (`into_row_stream` / `into_results` consumat rand
  cu rand) in loc de `Vec<Row>` intreg, ca varful de memorie sa fie o singura
  reprezentare;
- `definitie_tabel` sa scrie intr-un singur `String` cu `write!` si capacitate
  rezervata, in loc de `Vec<String>` + `join`.

---

## K-VIT-DATE-4 — Jurnalul: o scriere nebufferata si doua formatari pe eveniment

**Unde:** `rust/platforma/src/jurnal.rs:367-375` (stratul de fisier),
`:132-196` (`StratTampon`), `:101-126` (`Curatat::write`), `:204`
(`curata_linie`); `rust/db/src/sqlserver.rs:849` (un `warn!` pe obiect
criptat).

**Ce se intampla:** aplicatia cu fereastra porneste **mereu**
`porneste_cu_fisier` (main.rs:528), iar stratul de fisier are filtrul
`gmotion=debug`. Scriitorul e `Mutex::new(Curatat(File))` — **fara**
`BufWriter`. Deci fiecare eveniment `gmotion` de la `debug` in sus inseamna:
o formatare completa a liniei, un `Vec` alocat in `Curatat::write` (copiaza
octet cu octet si face `format!("\\x{b:02x}")` pe fiecare caracter de
control), si un `write` de sistem propriu. In paralel, `StratTampon`
(filtru `FILTRU_PANOU = gmotion=debug`) formateaza **a doua oara** acelasi
eveniment: un `format!` pe camp in `Culege`, apoi linia, apoi `curata_linie`
care mai construieste un `String` caracter cu caracter — **si asta se intampla
chiar daca panoul de jurnal nu e deschis niciodata**, fiindca nivelul e
pornit, nu panoul.

Pe drumul de desenare nu exista `debug!`/`trace!` (verificat: zero in
`rutare.rs`, unul in `cadre.rs`), deci nu e o taxa pe cadru. Taxa cade unde
evenimentele vin in rafala: cate o linie pe interogare, si — mai rau — cate un
`warn!` pe **fiecare** obiect fara definitie (`sqlserver.rs:849`). O baza de
furnizor cu mii de obiecte criptate inseamna mii de perechi
formatare+`write`, in mijlocul citirii.

**Cost:** estimat ~5-20 us pe eveniment pe o masina slaba (doua formatari, o
alocare, un `write` nebufferat); nemasurat.

**Cum se reproduce:** o comparare pe o baza cu multe obiecte criptate, apoi
`gmotion-<moment>.log` din `%APPDATA%\GMotion\jurnale`: o linie „obiect fara
definitie (criptat)" pe obiect.

**Siguranta:** CONFIRMAT (cod); PRESUPUS pentru microsecunde.

**Reparatie propusa:** `BufWriter` in jurul fisierului (cu golire la bataia de
120 ms si la iesire — jurnalul tot trebuie sa supravietuiasca unei caderi, deci
nu un tampon mare si lenes); `Curatat::write` sa scrie direct in scriitor cand
bucata n-are caractere de control (cazul normal), fara `Vec` intermediar;
`StratTampon` pornit numai cand panoul de jurnal a fost deschis macar o data
(sau un `Mutex` de linii scrise lenes din fisier); si un singur `warn!`
agregat „N obiecte criptate", nu unul pe obiect.

---

## K-VIT-DATE-5 — Verificarea actualizarii: doua conexiuni TLS, pornite inaintea primului cadru

**Unde:** `rust/app/src/main.rs:668` (`leaga_actualizarea`) si `:3085`
(`cauta()`); `rust/platforma/src/actualizare.rs:263` (`Https::agent`), `:433`
(`text`), `:512` (`citeste_manifest_semnat`).

**Ce se intampla:** verificarea e corect mutata pe alt fir
(`std::thread::spawn` in `cauta`), deci **nu** blocheaza bucla. Dar firul
porneste la `main.rs:668`, cu peste 2000 de linii de legari si primul
`deseneaza()` inca in fata, si face: doua apeluri `d.text(...)` (manifestul si
semnatura), fiecare construind un **agent ureq nou**, cu un provider rustls
nou si radacinile webpki, deci **doua stranse de mana TLS** separate catre
GitHub, fara reutilizarea conexiunii. Pe o masina cu doua fire, exact in
secundele in care randarea software are nevoie de tot CPU-ul, un fir arde un
nucleu cu TLS si cu verificarea semnaturii Ed25519.

Cand reteaua e taiata (server inchis intr-o retea fara iesire — scenariul
lui Mihai), `ia` reincearca de 3 ori, cu `sleep` de 1 s si 2 s, cu
`timeout_connect` de 15 s: pana la ~50 s de fir ocupat si de „Caut..." in bara.

**Cost:** estimat; nemasurat (nu se poate pleca in retea de aici in conditiile
masinii lui Mihai).

**Cum se reproduce:** pornire cu `GMOTION_FARA_ACTUALIZARE=1` fata de pornire
fara ea, pe aceeasi masina, cu jurnalul de cadre pornit (`--fps`): se compara
percentila 99 a duratei cadrelor din primele secunde.

**Siguranta:** CONFIRMAT ca sunt doua agente si doua cereri, si ca firul
porneste inainte de primul cadru; PRESUPUS ca se vede in cadre.

**Reparatie propusa:** un singur `ureq::Agent` construit o data (static /
`OnceLock`) si refolosit pentru manifest si semnatura (o singura strangere de
mana); pornirea verificarii **amanata** dupa primul cadru (un
`Timer::single_shot` de ~1-2 s dupa `deseneaza()`), nu la legare; si, pentru
serverele fara iesire in internet, o nota in documentatie ca
`GMOTION_FARA_ACTUALIZARE=1` e setarea corecta acolo.

---

## K-VIT-DATE-6 — `curata_la_pornire()` scrie in directorul programului, pe firul ferestrei

**Unde:** `rust/app/src/main.rs:3079` -> `rust/app/src/actualizare.rs:90`
(`curata_la_pornire`) -> `rust/platforma/src/actualizare.rs:741` (`curata`),
`:687` (`lacat_director`).

**Ce se intampla:** inainte de orice cadru, pe firul ferestrei: se afla calea
exe-ului, se **creeaza si se blocheaza** `.gmotion-actualizare.lacat` in
directorul programului (`OpenOptions::create(true)` + `try_lock`), apoi 8
`exists()` si eventuale `remove_file`. Pe un disc local costa putin. Pe o
instalare pusa pe un share de retea (obisnuit pe servere) sau pe un director
in care utilizatorul n-are drept de scriere, deschiderea si blocarea
fisierului sunt un drum pe retea, respectiv o eroare — ignorata, dar platita.

**Cost:** estimat 1-5 ms pe disc local, zeci de ms pe share de retea;
nemasurat.

**Cum se reproduce:** `gmotion-ui.exe` pornit dintr-un director UNC
(`\\server\share\gmotion\`), cu pasii de pornire din jurnal; se compara cu
acelasi exe copiat local. **Nu se poate verifica aici** (Windows, retea).

**Siguranta:** CONFIRMAT (cod), PRESUPUS ca marime.

**Reparatie propusa:** `curata_la_pornire()` mutat pe firul care face si
verificarea actualizarii (e aceeasi treaba, acelasi lacat), dupa primul cadru.
Nimic din ce face nu trebuie sa se intample inainte ca fereastra sa apara.

---

## K-VIT-DATE-7 — Configurarea se rescrie cu `sync_all` pe firul ferestrei

**Unde:** `rust/app/src/stare.rs:2086` (`salveaza_in_configurare`) ->
`rust/platforma/src/configurare.rs:134` (`scrie`) ->
`rust/platforma/src/cai.rs:78` (`scrie_atomic`). Apelanti:
`main.rs:717` (inchidere), `:781` (limba), `:820` (tema), `:2488` (plierea).

**Ce se intampla:** la fiecare apasare pe butonul de tema, pe comutatorul de
limba sau pe plierea liniilor identice, callback-ul face **sincron, pe firul
ferestrei**: citirea fisierului de configurare, parsarea lui, validarea,
serializarea, scrierea unui fisier temporar, **`sync_all()`** (fsync adevarat,
asteapta discul) si `rename`. Un fsync pe un disc de server incarcat sau
virtualizat inseamna uzual 5-50 ms, uneori mult mai mult — adica exact un
cadru sau zece pierdute fix in momentul in care omul a apasat ceva si se
uita la animatia de schimbare a temei.

**Cost:** estimat, din costul tipic al unui fsync; nemasurat (fsync-ul de aici
nu spune nimic despre discul lui).

**Cum se reproduce:** apasari repetate pe butonul de tema cu `--fps` pornit;
se compara duratele de cadru cu si fara `GMOTION_DIR_DATE` pus pe un disc
lent.

**Siguranta:** CONFIRMAT (cod); PRESUPUS ca marime.

**Reparatie propusa:** aceeasi solutie ca la sesiuni — amanare si grupare
(`SalvareAmanata` exista deja) plus scrierea pe `fir::Lucru`. Configurarea nu
are nevoie de durabilitate imediata: daca se pierde ultima schimbare de tema
la o cadere de curent, nu pierde nimeni nimic. `sync_all` are rost pentru
sesiuni (munca omului), nu pentru `configurare.json`.

---

## K-VIT-DATE-8 — Re-citirea intregului director de sesiuni dupa fiecare salvare sosita

**Unde:** `rust/app/src/stare.rs:869-873` (`verifica_lucrarile`, chemat de
ceasul de 120 ms), `:1316` (redenumire), `:1339` (uitare);
`rust/app/src/offline.rs:399` (`sesiune_schimbata`).

**Ce se intampla:** cand firul offline anunta ca a scris o sesiune,
`verifica_lucrarile` face pe loc, pe firul ferestrei, `recente(&self.sesiuni)`
— adica tot ce descrie K-VIT-DATE-1, din nou — si imediat dupa
`perechea.sesiune_schimbata(&self.sesiuni)`, care mai **incarca o data
sesiunea curenta intreaga de pe disc** (citire + DPAPI + parsare) numai ca
sa-i ia eticheta. Acelasi lucru se repeta la redenumirea si la uitarea unei
comparari. Nu e pe fiecare cadru, dar e pe o actiune a omului, pe firul care
deseneaza, si costul creste cu numarul si marimea sesiunilor.

**Cost:** cat K-VIT-DATE-1, pe actiune. Estimat.

**Cum se reproduce:** cu 10 sesiuni mari in director, „Compara" in panoul
offline, cu `--fps`: cadrul din momentul in care sosesc vestile.

**Siguranta:** CONFIRMAT (cod).

**Reparatie propusa:** eticheta sesiunii se stie deja in memorie la scriere —
firul offline o poate trimite inapoi in loc sa fie recitita; iar `recente()`
dupa o scriere poate actualiza **doar randul schimbat**, nu toata lista.

---

## K-VIT-DATE-9 — Instantaneul se parseaza intreg la fiecare deschidere

**Unde:** `rust/app/src/pornire.rs:22` (`deschide`), `:465` (`citeste`),
`:625` (`reciteste`), `:84` (`citeste_bazele`);
`rust/db/src/fixture.rs:118` (`Instantaneu::citeste`), `:259` (`obiecte`).

**Ce se intampla:** `deschide` cu `--sursa` construieste de fiecare data
`SursaFixture::din_fisier`, adica: citirea intregului fisier in memorie
(`LIMITA_INSTANTANEU = 512 MiB`), `text_din_vec`, apoi
`serde_json::from_str(&text)` — deci textul **si** arborele parsat in memorie
in acelasi timp — plus `valideaza()` peste tot continutul. Asta se intampla la
listarea bazelor din ecranul de conectare, la fiecare „Compara", la fiecare
„Recompara" si la `reciteste` (garda de deploy). Pe deasupra, `obiecte(baza)`
face `.cloned()` pe tot vectorul de obiecte al bazei (definitiile intregi),
deci inca o copie completa inainte de `modul::pregateste`.

**Cost:** liniar in marimea instantaneului; un instantaneu real CharismaERP
are zeci-sute de MB, deci secunde pe fiecare deschidere, de doua-trei ori pe
comparare. Estimat (instantaneul de proba din repo are 19 obiecte, 256 KB —
nu spune nimic despre scara reala).

**Cum se reproduce:** `gmotion compara --sursa <instantaneu mare>` de doua
ori la rand si, in fereastra, „Recompara" pe acelasi instantaneu, cu
`GMOTION_JURNAL=debug`.

**Siguranta:** CONFIRMAT (cod).

**Reparatie propusa:** instantaneul deschis o data si tinut (`Rc`) cat timp
calea nu se schimba — nici fisierul nu se schimba sub noi intr-o sesiune de
lucru; `serde_json::from_slice` direct pe octeti, fara `String` intermediar;
si `obiecte()` sa intoarca ceva care nu copiaza (`Rc<[Obiect]>` sau mutarea
bazei consumate), ca sa nu existe doua copii ale aceluiasi cod T-SQL.

---

## K-VIT-DATE-10 — `date_salvare` cloneaza in adanc pe firul ferestrei

**Unde:** `rust/app/src/stare.rs:566-595`.

**Ce se intampla:** scrierea sesiunii e corect amanata si dusa pe alt fir, dar
**datele** pentru ea se adune pe firul ferestrei: `revizuire_de_salvat()
.clone()`, `editari_de_salvat().clone()`, `taburi().clone()`, plus `baze()` si
`sesiuni.clone()`. Pentru o comparare mare asta inseamna clonarea unor
`BTreeMap` cu mii de intrari si a textelor finale, in callback.

**Cost:** estimat zeci de ms la mii de obiecte editate/bifate; nemasurat.

**Siguranta:** CONFIRMAT (cod), PRESUPUS ca marime.

**Reparatie propusa:** `Arc` pe structurile de salvat in loc de `clone` (se
scriu rar, se citesc des), sau mutarea lor in `DateSalvare` cu
`std::mem::take` + repunere, daca proprietarul le mai are nevoie.

---

## K-VIT-DATE-11 — Un runtime tokio si un text SQL nou pe fiecare sursa

**Unde:** `rust/db/src/sqlserver.rs:159` (`new_multi_thread().worker_threads(1)`),
`:31` (`interogare_obiecte()`).

**Ce se intampla:** fiecare `SursaSqlServer::nou` construieste un runtime
tokio multi-thread propriu (fir de lucru plus bazinul de blocare), iar
`pornire::citeste` face N+1 astfel de surse pe comparare (K-VIT-DATE-2). Pe o
masina cu doua fire, N+1 runtime-uri create si distruse in serie sunt fire
sistem create degeaba. `interogare_obiecte()` reconstruieste textul SQL (cu
`format!` si un `Vec<String>` intermediar) la fiecare apel, inclusiv in
`citeste_baza`, deci o data pe baza.

**Cost:** ordinul milisecundelor pe sursa; estimat.

**Siguranta:** CONFIRMAT (cod).

**Reparatie propusa:** `new_current_thread()` ajunge (totul e `block_on`,
nimic nu cere mai multe fire), si un singur runtime per comparare, impartit
intre surse; `interogare_obiecte()` intr-un `OnceLock<String>`.

---

## K-VIT-DATE-12 — Rotatia jurnalului, pe drumul primului cadru

**Unde:** `rust/platforma/src/jurnal.rs:332` (`fisier_nou`), `:303`
(`deschide_nou`); chemate din `main.rs:528`, primul lucru din `ruleaza()`.

**Ce se intampla:** `create_dir_all`, `read_dir` peste directorul de jurnale,
sortare, stergerea celor peste `PASTRATE = 10`, apoi deschidere exclusiva
(`create_new`, cu pana la 100 de incercari de nume). Toate inainte de orice
altceva, pe firul ferestrei.

**Cost:** cateva milisecunde pe disc local; estimat.

**Siguranta:** CONFIRMAT (cod).

**Reparatie propusa:** nimic urgent. Daca se atinge: stergerea jurnalelor
vechi poate pleca pe acelasi fir de fundal cu `curata_la_pornire`
(K-VIT-DATE-6); deschiderea fisierului curent trebuie sa ramana sincrona, ca
o eroare de pornire sa aiba unde fi scrisa.

---

## Ce NU e de vina

- **Arhitectura de fire e corecta.** Compararea, citirea bazelor, testarea
  conexiunii, cautarea serverelor, salvarea si verificarea actualizarii sunt
  **toate** pe `fir::Lucru` / fire proprii, cu rezultatele aduse de ceasul de
  120 ms. Nu am gasit nicio interogare SQL si nicio cerere de retea executata
  pe firul ferestrei. Problema nu e „DB pe firul de interfata".
- **Ceasul de 120 ms e ieftin.** `Diagnostic::bataie` (`diagnostic.rs:265`)
  aloca un `Vec` gol pe bataie si compara numere; `verifica_lucrarile` /
  `verifica_salvarea` / `verifica_compararea` sunt `try_recv`-uri. Cand nu
  soseste nimic, bataia nu face nimic. Nu e sursa sacadarii.
- **Jurnalul nu scrie pe cadru.** Zero `debug!`/`trace!` in `rutare.rs`, unul
  in `cadre.rs`; actiunile dese (mouse peste harta, schimbarea diferentei)
  sunt pe `trace`, deci filtrate de ambele straturi. Taxa pe `actiune()`
  (un `format!` si un `lock`) exista si cand nivelul e oprit, dar se plateste
  o data pe apasare, nu pe cadru — nu merita schimbata.
- **Salvarea sesiunii nu blocheaza.** E amanata (`AMANARE_SALVARE`), grupata
  si facuta pe alt fir; `sync_all` e acolo justificat (e munca omului).
  Singurul rest e clona de la K-VIT-DATE-10.
- **Timeout-urile nu tin fereastra.** `TIMEOUT_CONECTARE` 30 s si
  `TIMEOUT_INTEROGARE` 600 s sunt pe firele de fundal; interogarile scurte au
  deja timeout-ul mic (`timeout_pentru`, `sqlserver.rs:239`).
- **Descoperirea instantelor** (`db/descoperire.rs`) e doar la cererea
  omului, cu plafoane pe datagrame si instante. Nu intra in pornire.
- **DPAPI nu se poate acuza de aici.** `protejeaza`/`deprotejeaza` sunt
  `CryptProtectData`/`CryptUnprotectData` pe Windows si no-op in dezvoltare
  (`protejare.rs:145`), deci costul lor real pe sesiunile mari ramane
  **neverificat**; e singurul numar din K-VIT-DATE-1 care nu se poate obtine
  decat pe masina lui Mihai.
- **Fonturile sunt mici** (6 x ~72 KB, incluse in exe). Slint 1.19 e compilat
  cu `software-renderer-systemfonts`, deci descopera si fonturile sistemului
  prin `fontique` (`i-slint-common/sharedfontique.rs:27`, `system_fonts:
  true`); cat costa asta la prima asezare de text e o intrebare pentru zona
  „randare si fereastra", nu pentru aceasta. Nu am verificat-o.
- **`mostenire/` si `referinta/rezultate_js.json`** nu au fost atinse, iar
  niciuna dintre reparatiile propuse nu schimba ce se compara sau ce iese din
  motor.
