# Jurnal de decizii

Append-only. Nu se rescrie o intrare veche; daca o decizie se schimba, se scrie
una noua care o anuleaza explicit, cu motivul. Asa se vede de ce codul arata
cum arata, fara arheologie in istoricul git.

Format: `## <data> — <decizia>`, apoi **Context**, **Alternative**, **Motiv**,
si unde e relevant **Consecinte**.

---

## 2026-11-17 — CLI headless inainte de interfata

**Context.** Planul initial trecea de la `db` si `platforma` direct la
prototipul de interfata.

**Alternative.** (a) prototip de editor de diferente devreme, ca sa se afle
costul partii grele; (b) CLI si paritate intai, interfata dupa.

**Motiv.** (b). Mediul de dezvoltare al asistentului e Linux, fara SQL Server si
fara fereastra. Daca tot ce e valoros traieste in spatele unui GUI Windows,
fiecare bug devine o rulare manuala pe masina utilizatorului. Paritatea cu
Python — singurul lucru care permite retragerea versiunii vechi — nu depinde
deloc de interfata, deci nu are sens sa fie blocata de componenta cu cea mai
mare incertitudine de efort.

**Consecinte.** La finalul etapei `cli` exista o aplicatie completa si
utilizabila. `cli` ramane permanent, ca mod de depanare, si dupa ce apare
interfata. Riscul asumat: costul real al editorului de diferente se afla mai
tarziu decat in planul initial.

---

## 2026-11-17 — `SursaObiecte` ca trait, cu implementare din fixture

**Context.** Vezi decizia de mai sus.

**Motiv.** Tot ce e deasupra `db` trebuie testabil fara baza de date. In plus,
`gmotion instantaneu` scrie obiectele brute dintr-o comparare reala intr-un
JSON, care se reia offline — deci un bug de pe o baza de productie devine un
test de regresie.

**Consecinte.** `db` expune un trait, nu un tip concret. Modulele nu stiu
niciodata daca vorbesc cu SQL Server sau cu un fisier.

---

## 2026-11-17 — Portul Rust urmeaza semantica JS, nu `motor.py`

**Context.** Motorul de comparare exista in doua copii divergente. Masurat pe 24
de cazuri: 8 diverg, toata divergenta provenind din segmentare. Detalii in
`referinta/README.md`.

**Motiv.** Portul JS din `ui.py` e varianta mai noua si corecta; `motor.py` a
ramas in urma si produce fals pozitive vizibile utilizatorului (un comentariu
bloc pe mai multe linii il face sa raporteze doua blocuri sterse care nu
exista).

**Consecinte.** Fixture-ul de referinta e `referinta/rezultate_js.json`. Cand
testul de conformitate cade, presupunerea implicita e ca portul Rust e gresit,
nu fixture-ul. Divergentele raman deci intentionate: versiunea Rust **nu** e
identica cu `motor.py`, si asta e corect.

---

## 2026-11-17 — Dependentele lui `gmotion-core`

`regex`, `once_cell`, `md-5`, `sha2`, `hex`. `md-5` doar pentru cheia de bloc,
nu in context de securitate. `serde`/`serde_json` sunt dev-dependencies, fiindca
doar testele de conformitate si exemplul de bench citesc JSON — `core` insusi nu
face I/O si trebuie sa ramana compilabil pe wasm.

---

## 2026-11-17 — Driver SQL Server: `tiberius`

**Context.** Decizia deschisa din etapa 0. Versiunea Python foloseste ODBC si
cere un driver instalat pe masina tinta.

**Alternative.** (a) `odbc-api` — comportament identic cu azi, dar ramane
dependenta de driver; (b) `tiberius` — TDS nativ, pur Rust.

**Motiv.** (b), si nu pentru argumentul din plan. Scoaterea ODBC de pe masina
tinta era stiuta. Ce a cantarit mai mult: `tiberius` **se compileaza pe Linux**,
in 15 secunde, deci stratul de date poate fi scris si verificat pe masina pe
care se scrie codul. `odbc-api` ar cere headerele de unixODBC, deci ar fi fost
cod pe care nu-l pot nici compila. Verificat intr-un proiect de proba inainte de
a decide: `tiberius` are SQL auth, `AuthMethod::Integrated` prin SSPI pe Windows
(feature `winauth`), si descoperire prin SQL Browser — acopera tot ce face
versiunea Python.

**Consecinte.** Testul pe server real ramane necesar, dar ca **validare**, nu ca
alegere, si nu blocheaza etapele urmatoare. Daca validarea cade pe
autentificarea integrata intr-un domeniu, alternativa nu e intoarcerea la ODBC
ci `integrated-auth-gssapi`.

---

## 2026-11-17 — TLS: `native-tls` pe Windows, `rustls` pe Linux

**Context.** `tiberius` cere un furnizor de TLS.

**Motiv.** Tinta de rulare e si un Server 2012 curat, unde SQL Server poate
vorbi doar TLS 1.0/1.1. `rustls` nu coboara sub TLS 1.2, deci ar refuza exact
serverele vechi pe care rescrierea trebuie sa mearga. `native-tls` pe Windows e
SChannel, deja in sistem, fara dependinta de instalat.

Pe Linux (doar dezvoltare si teste) se foloseste `rustls`, fiindca `native-tls`
ar cere headerele de OpenSSL. Selectia e pe `[target.'cfg(windows)']` in
`rust/db/Cargo.toml`.

**Consecinte.** Codul de conectare e acelasi; doar furnizorul difera. O
conectare care merge pe Linux nu dovedeste nimic despre TLS pe Windows, si
invers.

---

## 2026-11-17 — Un tip care tine acreditari nu are `Debug` derivat

**Context.** Un test avea nevoie de `Debug` pe `SursaSqlServer`. Reflexul ar fi
fost `#[derive(Debug)]`.

**Motiv.** Ar fi tiparit parola la primul `dbg!` si in orice mesaj de panica.
Scris de mana, cu redactare (`parola` devine numarul de caractere), plus test
care verifica. `Autentificare` nu implementeaza `Serialize` deloc, tot
deliberat.

**Consecinte.** Regula generala, de aplicat la `platforma` cand ajunge la
sesiuni.

---

## 2026-11-17 — `db` intoarce text brut, nenormalizat

**Context.** `aduce_obiecte()` din versiunea Python normaliza, calcula hash-ul
si tinea token-ii la citire, pentru fiecare obiect din fiecare baza.

**Motiv.** Memoria era motivul initial (punctul 3 din `README.md`). Dar e si un
motiv mai bun: daca `db` ar intoarce text deja normalizat, un instantaneu ar fi
legat de versiunea de motor care l-a produs, deci nefolositor ca test de
regresie dupa o schimbare in `core`.

**Consecinte.** `Obiect` tine doar `schema`, `nume`, `tip`, `definitie`.
Normalizarea o face cine are nevoie de ea.

---

## 2026-11-17 — Poarta verifica si tinta Windows

**Context.** Tinta de rulare e Windows; dezvoltarea se face pe Linux. Codul
`#[cfg(windows)]` — DPAPI, auth integrata, viitorul strat Win32 — nu e nici
compilat nici analizat aici.

**Motiv.** `cargo check --target x86_64-pc-windows-msvc` nu cere linker, doar
biblioteca standard a tintei, si functioneaza inclusiv cu `tiberius` pe
SChannel. Deci codul de Windows poate fi verificat la compilare fara Windows.

**Consecinte.** S-a platit in aceeasi zi: prima versiune a FFI-ului DPAPI nu
compila pe Windows (closure Rust pasat unde se cerea pointer `extern "system"`)
si nimic de pe Linux nu o arata. Regula generala a intrat in `CLAUDE.md`.
Verificarea e sarita in modul `rapid` al portii, deci inainte de a declara
gata cod de Windows se ruleaza poarta completa.

---

## 2026-11-17 — Sesiunile au spatiu de nume per modul

**Context.** In versiunea Python cheia de sesiune era numele bazei de referinta
(`_cale_sesiune(referinta)` -> `<slug>.dat`).

**Motiv.** Cu patru module, al doilea care salveaza progres pe aceeasi baza
suprascrie sesiunea primului. Era un bug garantat, nu probabil.

**Consecinte.** Cheia e `<date>/sesiuni/<modul>/<slug>.dat`, iar un `Sesiuni` e
legat de un modul: un modul nu poate ajunge la sesiunile altuia nici din
greseala. Identificatorul de modul e validat strict, fiindca devine nume de
director.

---

## 2026-11-17 — O sesiune nu contine secrete, deci clar pe non-Windows e acceptabil

**Context.** DPAPI exista doar pe Windows. Pe Linux ar trebui ori criptare cu
altceva, ori nimic.

**Alternative.** (a) un alt mecanism de criptare pe Linux; (b) refuz de a salva;
(c) scriere in clar, cu marcaj.

**Motiv.** (c), dar **numai** fiindca o sesiune nu contine secrete prin
constructie: `Sesiune` nu are camp de parola, iar `Autentificare` nu
implementeaza `Serialize`. Parola se cere la fiecare pornire, ca in versiunea
Python. Non-Windows e oricum doar mediu de dezvoltare.

**Consecinte.** Daca vreodata trebuie salvat un secret, calea de non-Windows
din `protejare.rs` trebuie sa **refuze**, nu sa scrie in clar. Scris in
`protejare.rs` si in `CRATE.md`, ca invariant.

---

## 2026-11-17 — Id-ul de rand de diff e cel stabil din `core`, nu indexul

**Context.** `Diferenta` din modul expune randurile de diff catre interfata si
catre linia de comanda. Prima versiune folosea indexul din lista.

**Motiv.** `gmotion_core::RandDiff` are deja un `id` stabil intre recalculari:
pozitia blocului in referinta pentru randurile ancorate, numere negative unice
pentru cele doar-adaugate. Deciziile utilizatorului din editor („linia asta o
iau in deploy, asta nu") se tin minte pe acel id. Cu indexul din lista, orice
schimbare in tinta le-ar muta pe alte linii.

**Consecinte.** Scris ca invariant in `rust/module/diff-obiecte/CRATE.md`. Cand
apare editorul, cheia de override e `id`, niciodata pozitia.

---

## 2026-11-17 — Citirea bazelor ramane secventiala, deocamdata

**Context.** `aduce_obiecte` din versiunea Python citea bazele cu 4 conexiuni
simultane (`ThreadPoolExecutor`).

**Motiv.** Nu am portat paralelismul: nu am cu ce masura daca merita, si ar
aduce anulare, erori partiale si un runtime in plus in `platforma`.

**Consecinte.** De masurat la etapa de paritate, pe baze reale. Daca citirea
dureaza inacceptabil, se adauga in `db::obiecte_multe`, nu in modul — ca sa
ramana un singur loc. Notat ca neacoperit in `CRATE.md`.

---

## 2026-11-17 — Jurnalul scrie la iesirea de erori, nu la cea standard

**Context.** `tracing_subscriber::fmt::layer()` scrie implicit la iesirea
standard. Linia de comanda scrie JSON tot acolo.

**Motiv.** `gmotion compara --json` producea o iesire neparsabila, fiindca
liniile de jurnal se amestecau cu JSON-ul. Niciun test de unitate nu o arata:
toate chemau functii, nu procese.

**Consecinte.** Jurnalul merge la erori. In mod text progresul merge la iesirea
standard; pe `--json` se muta si el la erori. Acoperit de un test care parseaza
iesirea binarului. Regula generala in `CLAUDE.md`: un binar se probeaza
rulandu-l.

---

## 2026-11-17 — `SursaObiecte::obiecte_multe` ia `&mut dyn FnMut`, nu `impl FnMut`

**Context.** Scris la etapa 2 cu un parametru generic, ceea ce face traitul
incompatibil cu `dyn`.

**Motiv.** Linia de comanda alege intre server si instantaneu **la rulare**,
deci are nevoie de `Box<dyn SursaObiecte>`. Defectul era in `db` de la etapa 2 si
nu putea fi observat pana la primul consumator care avea nevoie de asta la
rulare.

**Consecinte.** Schimbat in `db`, nu ocolit in CLI, plus un test in `db` care
verifica explicit compatibilitatea cu `dyn`. E si un argument in plus pentru
ordinea aleasa (CLI inainte de interfata): daca primul consumator ar fi fost
interfata, defectul s-ar fi descoperit mult mai tarziu.

---

## 2026-11-17 — Paritatea ruleaza Python-ul vechi pe instantaneu, nu compara exporturi

**Context.** Planul pentru etapa 6 era: Mihai exporta CSV din aplicatia Python,
eu il compar cu `rust.json`. Asta inseamna o rulare manuala pe Windows pentru
fiecare iteratie, si un CSV care depinde de filtrele active in interfata.

**Alternative.** (a) comparatie de exporturi, ca in plan; (b) reimplementarea
logicii din `Api._comparatie` intr-un script; (c) rularea `Api._comparatie`
din `mostenire/app.py` neatins, cu `pyodbc` inlocuit de un modul care
serveste randurile din instantaneu.

**Motiv.** (c). `_comparatie` si `aduce_obiecte` nu au nevoie de altceva decat
de randurile interogarii. (b) ar fi exact o a doua implementare a aceleiasi
logici — ar putea „trece" fara sa spuna nimic despre codul din productie.
Arbitrul pentru rezumatele diferite e motorul JS extras din `ui.py`, prin
`referinta/rezumat_js.mjs`: daca JS da ce da Rust, diferenta e corectura.

**Consecinte.** `referinta/paritate.py`, rulat si de poarta pe un instantaneu
sintetic din `cazuri.json`. De pe Windows mai trebuie doar instantaneul; CSV-ul
ramane, optional, ca dovada ca `tiberius` si `pyodbc` aduc aceleasi obiecte.
Modulele `pyodbc`/`webview` se inlocuiesc doar in procesul scriptului;
`mostenire/` ramane neatins.

---

## 2026-11-17 — Citirea bazelor ramane secventiala (confirmat pe date reale)

**Context.** Decizia „Citirea bazelor ramane secventiala, deocamdata" lasa
masuratoarea pe etapa 6.

**Masuratoare.** Doua baze CharismaERP de ~21.000 de obiecte fiecare, acelasi
server: Rust 19 s (secvential, doar citire); Python v3.4 29,6 s (4 conexiuni,
citire + comparatie).

**Motiv.** Rust nu e mai lent decat versiunea pe care o inlocuieste, deci
paralelismul n-ar rezolva o problema existenta si ar aduce anulare, erori
partiale si complexitate in `db`. Se redeschide doar daca un utilizator
compara multe baze odata si timpul devine o plangere.

---

## 2026-11-17 — Parola nu-si arata nici lungimea, iar instantaneul retine doar serverul

**Context.** `Redactat` afisa „(N caractere, ascuns)", ca utilizatorul sa
vada ca s-a citit parola potrivita. `gmotion instantaneu` scria in campul
`server` descrierea pentru jurnal, cu tot cu acest text. Primul fixture de pe
o baza reala a ajuns in repo cu lungimea parolei `sa`.

**Alternative.** (a) pastrat lungimea in jurnal, scos doar din instantaneu;
(b) scos de peste tot; (c) si rescrierea istoricului.

**Motiv.** (b). Jurnalele ajung lipite in conversatii si rapoarte de bug, ca
azi; lungimea scurteaza o cautare prin forta bruta si nu ajuta la depanare
mai mult decat „data / goala". Istoricul nu se rescrie: branch-ul e comun cu
Mihai si informatia e de risc mic; Mihai decide daca schimba parola.

**Consecinte.** `Redactat` spune „(data, ascunsa)" sau „(goala)", cu test
care cade pe orice cifra. Instantaneul primeste `ArgumenteSursa::eticheta_server`
(`SRV\INST` / `SRV,PORT`). Invariant in `rust/cli/CRATE.md`.

---

## 2026-11-17 — Istoricul se rescrie, totusi, pentru lungimea parolei

**Anuleaza** partea „istoricul nu se rescrie" din intrarea precedenta.

**Context.** Mihai a cerut explicit scoaterea informatiei din git.

**Ce s-a facut.** Rescris de la `58fbc06`; continut final identic; impins cu
`--force-with-lease`. Clona lui Mihai trebuie readusa la noul istoric
(`git fetch` + `git reset --hard origin/<branch>`), altfel un `pull` ar
reintroduce commit-urile vechi.

**Limita.** GitHub mai poate servi commit-urile vechi dupa SHA pana le curata
singur; stergerea definitiva o face doar suportul GitHub. Nu exista PR sau
fork care sa le tina in viata.

---

## 2026-11-17 — `Cargo.lock` intra in git

**Context.** Era in `.gitignore`. Auditul: fiecare compilare isi alegea singura
versiunile; pe Windows, Mihai a vazut „Locking 194 packages to highest
compatible versions", deci binarul lui si cel verificat aici puteau diferi.

**Motiv.** Pentru o aplicatie (nu o biblioteca), recomandarea Cargo e lock in
git: build reproductibil, si un aviz de securitate se poate verifica pe exact
versiunile livrate. Actualizarea dependentelor devine un commit vizibil
(`cargo update`), nu un efect secundar al unei compilari.

---

## 2026-11-17 — Normalizarea nu mai atinge string-urile; „identic" fara scor

**Context.** Auditul de la `f561bf9` a gasit modificari reale raportate
„identic" (deci absente si din lista si din deploy), toate mostenite din v3.4
si prezente si in motorul JS: regulile de normalizare mergeau pe tot textul,
deci `'--- x'` sau `'/*'` stergeau codul de dupa, `'Activ'` = `'ACTIV'`,
`[a b]` = `a b`, `Sales.dbo.Orders` = `Sales.Orders`; iar pe obiecte de
10.000+ token-uri scorul 99,995 se rotunjea la 100 si „scor 100 -> identic".

**Alternative.** (a) pastrat semantica JS/v3.4 (paritate perfecta, bug-ul
ramane); (b) reparat in Rust si listat explicit fiecare divergenta; (c)
reparat si regenerat fixture-ul JS.

**Motiv.** (b). Paritatea a dovedit ca portul e fidel; nu face un bug corect.
(c) e exact mecanismul interzis de regula 2 din `CLAUDE.md`: fixture-ul JS
descrie ce face JS, si JS are bug-ul.

**Ce s-a facut.** `core/src/lexer.rs` (granite cod / string / identificator /
comentariu, comentarii bloc imbricate); regulile de normalizare se aplica doar
pe cod; string-urile si identificatorii ne-simpli se pastreaza (identificatorii
in litere mici). `comparare`: hash diferit = diferit, scorul afisat al unui
obiect diferit e cel mult 99,99. `cheie_bloc`: 128 de biti de SHA-256 in loc de
32 de MD5 (coliziune gasita la audit in 0,1 s); dependenta `md-5` scoasa din
`core`.

**Consecinte.** Conformitatea cu JS: 4 divergente, toate in `norm` pe cazuri cu
string-uri, listate in `DIVERGENTE_DELIBERATE`. Paritatea cu v3.4:
`paritate.py` clasifica diferentele pe obiecte cu constructii tratate altfel ca
„de verificat", nu regresie; poarta ruleaza strict, cu `*.asteptari.json`.
Pe fixture-ul real: 4 scoruri schimbate, verificate manual (diferente doar in
string-uri; la `CaseM` v3.4 stergea cod dupa un `--` din string). Pe bazele
reale ale lui Mihai: numarul de obiecte „diferite" poate creste — acelea sunt
exact modificarile pe care v3.4 le ascundea.

---

## 2026-11-17 — Conexiunea: timeout-uri, SQL Browser propriu, certificat optional

**Context.** Auditul de la `f561bf9`: (1) certificatul serverului nu se
verifica niciodata — un server TDS fals a primit parola `sa` in clar;
(2) dupa TCP nimic nu avea timeout; (3) `connect_named` din `tiberius` dadea
panica pe un raspuns SQL Browser de 2 octeti si accepta raspunsul de la
oricine de pe LAN; (4) `Autentificare` avea `Debug` derivat.

**Alternative pentru certificat.** (a) validare implicita: sigur, dar cade pe
fiecare server intern cu certificat autosemnat — adica pe serverele reale de
azi, inclusiv `TS2409\MIHAIG`; (b) implicit ca in v3.4, validarea la cerere,
cu avertisment in jurnal la fiecare conexiune; (c) „trust on first use"
(amprenta retinuta) — cere stocare si un flux de confirmare.

**Motiv.** (b), deocamdata: (a) ar rupe toate instalarile existente fara ca
Mihai sa fi decis. Implicitul e decizia lui Mihai (in `STARE.md`). (c) e
candidatul bun pentru interfata.

**Ce s-a facut.** `Tinta::certificat` + `--certificat nevalidat|sistem|<ca>`;
timeout pe deschidere (TCP+TLS+login), pe interogari si pe SQL Browser;
conexiunea se arunca dupa orice eroare; `rezolva_port_instanta` propriu
(socket UDP conectat, parser validat, instanta verificata); `try_get` in loc de
`get`; erorile de interogare `GM-DB-004`, baza inaccesibila (4060) `GM-DB-005`;
`valideaza_baza` (`GM-DB-011`); obiectele criptate pastrate, categorie
`criptat` in modul.

---

## 2026-11-17 — Citirea bazelor devine paralela (anuleaza „ramane secventiala")

**Anuleaza** intrarea „Citirea bazelor ramane secventiala (confirmat pe date
reale)".

**Context.** A doua rulare a lui Mihai a fost pe alta retea (192.168.1.x, cu
latenta mai mare decat LAN-ul de la prima rulare): aceleasi doua baze
CharismaERP s-au citit in 48,6 s secvential, fata de 28,9 s in v3.4 (4
conexiuni, citire + comparatie). Pe LAN: 19 s fata de 29,6 s. Decizia
anterioara spunea sa se redeschida daca timpul devine o problema; pe o retea
lenta v4 era mai lent decat versiunea pe care o inlocuieste.

**Ce s-a facut.** `SursaSqlServer::obiecte_multe` citeste pana la 4 baze
deodata (ca v3.4), fiecare pe conexiunea ei, intr-un `JoinSet` pe runtime-ul
existent — fara dependinta noua. Ordinea rezultatului e cea ceruta, prima
eroare opreste tot, progresul porneste bazele in ordine. `compara` din CLI
citeste referinta si celelalte baze printr-un singur apel. Sursa din
instantaneu ramane pe implementarea implicita (secventiala, fara retea).

**Masurat** (a treia rulare, aceeasi retea): 12,3 s, fata de 48,6 s secvential si 29,3 s in v3.4.

---

## 2026-11-17 — Interfata nativa, cu Slint

**Context.** Mihai a ales (2026-11-17): interfata se rescrie **nativ**, fara
WebView2, „afisajul oarecum la fel" ca v3.4 dar poate fi si mai frumos; si se
incepe acum, inaintea modulului `upgrade`. Alternativa refuzata: refolosirea
HTML-ului v3.4 intr-un WebView.

**Alternative de toolkit.** Slint; egui (MIT, imediat, dar pe RDP fara GPU are
nevoie de wgpu/WARP, iar toate controalele se deseneaza de mana); iced; Qt
(licenta, C++).

**Motiv.** Slint: randare software nativa (RDP fara GPU), declarativ (layout ca
in CSS), componente standard, virtualizare prin `ListView`, si — decisiv pentru
lucrul fara ecran — randare in buffer, deci capturi PNG comparabile cu v3.4
(`referinta/captura_v34/`). Probat: compileaza si randeaza aici.

**Licenta.** Slint Royalty-free 2.0: gratuit pentru aplicatii desktop, cu
atribuire — fie widget-ul `AboutSlint` intr-un ecran „Despre" accesibil din
meniu, fie insigna „Made with Slint" pe o pagina publica. Nu e permis in
sisteme embedded. Se alege `AboutSlint` in „Despre".

**Consecinte.** Slint 1.19 cere Rust 1.95: doar `gmotion-fereastra` are
`rust-version = 1.95`, restul ramane pe 1.74. Dependente noi doar in
`fereastra` (`slint`, `slint-build`; `image` si `serde_json` doar pentru
exemplul de captura).

---

## 2026-11-17 — Designul interfetei: aprobat pe machete

**Context.** Dupa cercetarea de design (`cercetare/design-interfata.md`), o
simulare cu cinci ecrane. Prima varianta (paleta GitHub, insigne rotunjite,
texte explicative peste tot) a fost respinsa de Mihai: „sa nu para facut cu
AI-ul".

**Decizie.** Varianta a doua: unealta densa, fond cald, linii subtiri, IBM
Plex, starea prin litere si text colorat, mediul tintei ca banda sus. Fara
comutatoare de zgomot (Mihai: „asta trb deja filtrata asa") — ce motorul
considera zgomot nu se arata deloc. Detaliile si jetoanele:
`cercetare/design-aprobat.md`; machetele: `cercetare/machete/`.

**Consecinte.** Fonturile IBM Plex (OFL) se includ in binar, cu licenta.
Ecranele cer si lucru in motor: clasificarea „difera in" (prin `core::lexer`),
starea de revizuire si sesiunile (`platforma`), verificarea ca baza nu s-a
schimbat si scriptul de revenire la deploy.

---

## 2026-11-17 — Contrastul: doua jetoane intunecate fata de macheta

**Context.** Jetoanele aprobate au intrat in cod (`rust/fereastra/src/jetoane.rs`),
iar criteriul de contrast din `design-aprobat.md` (≥ 4,5:1 pentru text normal)
a fost scris ca test peste fiecare pereche text / fundal pe care o deseneaza
editorul. Testul a cazut pe doua culori: `text-tert` `#9c978b` (numere de
linie, schema) avea 2,9:1 pe fundalul de cod, iar comentariile `#8a857a`
aveau 3,7:1.

**Decizie (Mihai).** Se intuneca minim, restul designului nu se atinge:
`text-tert` → `#716c61`, comentarii → `#6a665b` (al doilea pas a fost nevoie
ca sa treaca si pe fundalul blocurilor sterse, `#f8e6e1`).

**Consecinta.** Numarul de linie **din interiorul unui bloc diferit** ia
culoarea blocului (`mod-text` / `add-text` / `del-text`), nu gri-ul tert: pe
fundalurile tinte, un gri destul de inchis cat sa treaca AA nu se mai
deosebea de `text-secundar`, adica se pierdea ierarhia.

**Abatere acceptata, notata in cod:** caracterele schimbate **dintr-un
comentariu** stau pe fundalul de in-linie (galben / verde / roz tare) si
raman la ~3,7:1. Acolo fundalul mai tare e semnal peste cel al blocului, nu
fundalul de referinta al textului; nu se poate ridica fara sa dispara chiar
evidentierea (la 4,5:1 fundalul de in-linie nu se mai distinge de cel al
blocului). Lista abaterilor e in `jetoane.rs` si are test propriu.

---

## 2026-11-17 — Sensul culorilor in editor: deploy, nu referinta

**Context.** Motorul numeste blocurile fata de referinta: `Sters` = e in
sursa si lipseste din baza. Machetele coloreaza invers: in `Editor.dc.html` o
linie care e doar in sursa (stanga) e **verde**, una care e doar in baza
(dreapta) e **rosie**.

**Decizie.** Macheta are dreptate pentru utilizator: el se uita la ce o sa
faca deploy-ul — ce e doar in sursa se **adauga** in baza, ce e doar in baza
se **scoate**. Incrucisarea se face intr-un singur loc, `cod_stare` din
`rust/fereastra/src/lib.rs`, cu test. Numele din motor nu se schimba.

---

## 2026-11-17 — Comentariul singur ramane zgomot filtrat

**Context.** Machetele arata un obiect care difera doar intr-un comentariu
(`rpt.usp_SoldParteneri`, „comentariu", +1 −1) si, in editor, „4 diferente,
una doar in comentariu". Motorul insa sterge comentariile la normalizare, ca
in v3.4: un asemenea obiect iese „identic" si nu ajunge nici in lista, nici in
editor. Alternativa era sa pastram comentariile in hash si in segmentare.

**Decizie (Mihai).** Ramane ca azi. Motorul nu se atinge; randul doar-comentariu
din macheta ramane nefolosit. Coloana „Difera in" arata „comentariu" doar cand
comentariul s-a schimbat intr-un bloc care difera si in cod („cod, comentariu").

**De ce conteaza.** A schimba regula ar fi insemnat obiecte noi in lista pe
baza reala (cate, nu se stie fara o rulare pe Windows), o abatere noua fata de
v3.4 in `*.asteptari.json`, si fixture-uri de regenerat. Testul
`comentariul_singur_ramane_zgomot_filtrat` din `core/src/clasificare.rs` tine
regula pe loc: daca cineva o schimba, testul cade si intrebarea se pune din nou.

---

## 2026-11-17 — Modul unificat: doua jgheaburi de numere

**Context.** Macheta editorului are tabul „Unificat", dar nu arata randarea.
Fara niciun semn, nu se vede care linie e din sursa si care din baza.

**Decizie (Mihai).** Doua coloane de numere (sursa | baza), ca in diff-urile
clasice: linia din sursa are numar doar in stanga, cea din baza doar in
dreapta, iar randurile egale au amandoua. Niciun element nou (litere, semne
`+` / `−`) in afara machetelor.

---

## 2026-11-17 — „Difera in" si „+N −M" se calculeaza la cerere

**Context.** Lista are nevoie, pentru fiecare obiect, de clasificarea
diferentei si de numarul de linii mutate. Amandoua cer alinierea completa a
obiectului (`diff_aliniat`), adica partea scumpa — pe comparari cu zeci de mii
de obiecte ar fi fost calculata pentru tot si aruncata aproape toata.

**Decizie.** Se calculeaza la cerere, ca si diff-ul: `detalii_obiect` in
`diff-obiecte`, chemat de lista doar pentru randurile de pe ecran
(`Lista::fara_detalii`) si de `cli` doar cu `compara --detalii`. Compararea
simpla ramane la fel de rapida ca pana acum (hash, apoi scor).

**Masurat:** pe 50.000 de obiecte, lista se construieste in 84 ms, un filtru ia
13 ms, o cautare 3 ms, iar un cadru ramane la ~8 ms.

---

## 2026-11-17 — Ecranul de conectare: cand se conecteaza, si ce nu stim inca

**Decizie.** Bazele se citesc **cand le ceri** (clic pe „Baza"), nu dupa
fiecare tasta. Starea „conectat" se scrie numai dupa ce s-a citit ceva de pe
server: altfel ar fi o promisiune, nu un fapt.

**Parola.** Iese din `Acreditari` intr-un singur loc (`pornire::deschide`), si
`Acreditari` n-are `Debug` derivat. Exista test ca nu apare nici in mesajul de
eroare al unei conectari esuate, nici in campul din fereastra (care arata doar
puncte).

**Ramase de decis cu Mihai** (notate si in `STARE.md`): selectorul de fisiere
pentru instantaneu (ar fi dependinta `rfd`), de unde se ia mediul PROD / TEST
/ DEV (acum se ghiceste din numele bazei), si daca e nevoie de un ecran de
progres cat dureaza compararea pe server real (acum fereastra sta).

---

## 2026-11-18 — Garda de deploy pe amprenta exacta, revenirea langa deploy

**Context.** Etapa 12: inainte de deploy trebuie stiut ca baza n-a mai fost
atinsa de la comparare, si trebuie salvat un script de revenire. Compararea
are deja hash-uri (`Rand::hash_referinta` / `hash_curent`), dar sunt pe forma
**normalizata**: nu vad spatiile si nici `ANSI_NULLS` / `QUOTED_IDENTIFIER`.

**Alternative.** (a) garda pe hash-ul compararii: gratis, dar o schimbare de
setari facuta intre timp pe tinta ar fi suprascrisa fara avertisment; (b)
amprenta exacta: SHA-256 peste tip, setari si definitia neatinsa
(`plan::amprenta_exacta`), calculata la cerere, doar pentru obiectele din plan.

**Decizie.** (b). Deploy-ul inlocuieste textul exact, deci garda se uita la
textul exact. Se verifica **ambele** parti: tinta (cineva a lucrat pe baza) si
referinta (codul deployat nu mai e cel revizuit). Obiect aparut sau disparut
opreste la fel ca unul modificat. Oprirea e `GM-MOD-012`, cu fiecare obiect pe
nume.

**Forma in `cli`.** `gmotion plan -o plan.json` scrie planul (pasii, cu
amprentele); `gmotion deploy --plan plan.json` reciteste, verifica, si abia
apoi scrie. Fara `--plan`, deploy-ul face planul pe loc din ce tocmai a citit.
Planul e JSON fiindca e si forma in care fereastra il va tine intre ecrane.

**Revenirea.** Se scrie **inainte** de deploy, in `<director>/revenire/`, nu
langa scripturile de deploy: cine ruleaza `*.sql` din director nu trebuie sa
ruleze si revenirea. Totul (deploy si revenire) se verifica inainte de primul
fisier: daca revenirea nu se poate scrie (o definitie actuala cu `GO`), nu se
scrie nici deploy-ul. Ordinea: intai se refac obiectele vechi (dupa
dependentele codului vechi), apoi se sterg cele create de deploy, in ordinea
**inversa** dependentelor codului nou — un view nou `WITH SCHEMABINDING` ar
bloca altfel stergerea functiei noi.

**Limita cunoscuta.** `DROP` taie `schema.nume` la primul punct (`Baza` nu
tine partile separat); o schema cu punct in nume ar iesi gresit.

---

## 2026-11-18 — Intai paritatea functionala cu v3.4, apoi aspectul

**Context.** Mihai a rulat `gmotion-ui` pe Windows: nu e multumit vizual si
simte ca s-au pierdut functii (exemplul lui: cautarea serverelor). Inventarul
(`cercetare/lipsuri-portare.md`) i-a dat dreptate: editarea tintei, modul
ghidat, cautarea serverelor, compararea cu mai multe baze, progresul, starea
„Omis", exportul din fereastra si altele au disparut odata cu machetele noi,
**fara nicio decizie scrisa**. In plus, 7 butoane din fereastra nu erau legate
la nimic, desi etapele 8-11 au fost declarate incheiate.

**Decizie (Mihai).** Intai toate functionalitatile, abia apoi aspectul
vizual, intr-o sesiune separata. Deocamdata un singur modul, „comparare
obiecte"; platforma cu mai multe module ramane in arhitectura, dar celelalte
module se decid mai tarziu. Ecranul de deploy din etapa 12 se opreste pana
cand Mihai stabileste ordinea lipsurilor.

**Consecinta pentru proces.** O functie din v3.4 nu se mai scoate tacit: sau
se porteaza, sau se scrie aici de ce nu.

---

## 2026-11-18 — Noua directie vizuala: Harta pentru lista, Panza pentru editor

**Context.** Designul aprobat pe 2026-11-17 (fond cald, linii subtiri) si
propunerea „Banda" au fost respinse de Mihai („pare vechi si anost"). Din trei
directii prototipate in HTML (`cercetare/redesign/Directii.html`), Mihai a ales
doua, cu conditia sa se poata face in Rust.

**Decizie (Mihai).** Lista obiectelor = **Harta**: intunecat, fiecare obiect
diferit e un patrat colorat, grupat pe schema si tip, cu panoul obiectului in
dreapta. Interiorul editorului = **Panza**: alb, codul pe tot ecranul, titlu
mare, comenzile in insule care plutesc, lista de obiecte in `Ctrl K`.
Inlocuieste `cercetare/design-aprobat.md`, dar **nu schimba ordinea**: intai
paritatea cu v3.4, apoi aspectul.

**Fezabilitate, dovedita.** `cercetare/schita-slint/` deseneaza ambele ecrane
cu Slint 1.19 si randare software, pe diferenta reala din motor: primul cadru
12–24 ms la 1440×900. Patratele hartii se picteaza in Rust intr-o imagine
(0,4 ms), nu ca sute de elemente Slint. Ce s-a adaptat ca sa se poata face si
ce ramane de dovedit (HiDPI, tastatura si cititorul de ecran pe harta, umbrele
prin RDP): `cercetare/schita-slint/README.md`.

**Consecinte.** O singura familie de litere, Geist + Geist Mono (OFL), in loc
de IBM Plex. Sora a cazut: ii lipsesc sagetile. Identicele nu se deseneaza ca
patrate, doar ca proportie sub fiecare grup. Contrastul jetoanelor noi trece
4,5:1 dupa intunecari minime, verificate la portare de testul din `jetoane.rs`.

---

## 2026-11-18 — Aspect nou, aceleasi functii: trei ecrane legate

**Context.** Dupa ce a ales Harta si Panza, Mihai a precizat: „vreau sa
pastrez functionalitatile, doar ca vreau sa le vad diferit". Prima schita a
hartii inlocuia tabelul din v3.4 si nu avea butoanele editorului.

**Decizie (Mihai).** (1) Ecranul de conectare intra in acelasi stil, iar cele
trei ecrane au continuitate intre ele. (2) Ecranul cu patrate **contine lista
din v3.4**: tabelul cu toate coloanele, filtrele, CSV si Deployer, iar harta
sta deasupra ca vedere de ansamblu, legata de tabel. (3) Editorul pastreaza
**toate butoanele din v3.4** (Aplica toate, Reset, navigarea, Mod ghidat,
Side-by-side / Inline, Ascunde diferentele, Re-sincronizeaza, Uneste
cursorul, Copiaza, Am ajuns la o concluzie, Omite, fereastra modului ghidat).

**Cum.** `cercetare/schita-slint/` deseneaza toate trei in Slint, cu motorul
adevarat in editor. `README.md` de acolo are tabelul „functie din v3.4 → unde
e acum", cu ce e desenat si ce are doar locul stabilit. Regula din intrarea
de mai sus ramane: o functie din v3.4 nu se scoate tacit.

---

## 2026-11-18 — Aceeasi paleta peste tot, in mod intunecat si luminos; incepe rescrierea

**Context.** Schita avea conectarea si lista pe fond inchis, editorul pe alb.
Mihai: „vreau sa fie paleta de culori asemanatoare la toate ecranele", iar la
alegerea intre intunecat, luminos sau amandoua: „integrat ca dark si light
mode". Si: „imi place cum arata, poti incepe sa rescrii designul".

**Decizie (Mihai).** Doua palete, `INTUNECAT` si `LUMINOS`, cu **aceleasi
nume de jetoane**, aplicate pe toate ecranele; modul se comuta. Rescrierea
ferestrelor incepe acum (etapa 13), inaintea paritatii cu v3.4 — schimbare
fata de intrarea „Intai paritatea functionala", la cererea lui Mihai. Etapa
12 se inchide cu ecranul de deploy mutat dupa etapa 13.

**Cum.** `jetoane::Paleta` e o singura structura; `aplica_tema(ui, Mod)` o
pune in `Tema` dintr-o lista verificata de compilator. Testul de contrast
ruleaza pe ambele palete (73 de perechi, abaterile comentariilor raman la
3,5). Geist si Geist Mono inlocuiesc IBM Plex (schita le-a dovedit, cu
diacritice). Implicitul ramane luminos pana sunt rescrise toate ecranele.

---

## 2026-11-18 — Fara diacritice nicaieri; textele vor trece in engleza

**Decizie (Mihai).** „Vreau sa dispara diacriticele de orice forma, o sa vreau
sa o fac in engleza." Fara diacritice in interfata, mesaje, comentarii si
documente. Regula 6 din `CLAUDE.md` s-a schimbat in acelasi commit, iar poarta
cade pe orice diacritica noua (`unelte/verifica.sh`, „fara diacritice").

**Exceptia, si de ce.** Datele de test care verifica intentionat nume cu
diacritice ale utilizatorului (o baza cu t-virgula in nume, doua fisiere de
deploy pe nume care difera doar prin a-caciula si a-breve, latimea unui tabel
pe caractere, nu octeti) raman, marcate
cu `diacritice-permise` pe aceeasi linie. Transliterate, doua teste ar fi
trecut verificand altceva. Aplicatia trebuie in continuare sa trateze corect
diacriticele din datele utilizatorului; doar textele noastre nu le mai au.

**Ramane de facut.** Trecerea in engleza. Azi textele sunt imprastiate in
`.slint`, `model_*` si `cli`; o traducere curata cere intai un singur loc
pentru texte. Nu s-a inceput.

---

## 2026-11-18 — Deploy-ul din fereastra: doar scripturi, garda obligatorie

**Context.** Mihai: „la deploy te las pe tine sa alegi cum arata".

**Decizii.** (1) Ecranul spune explicit ca **se scriu doar scripturi** si ca
pe server nu ruleaza nimic: asta face motorul (`deploy::scrie_cu_revenire`),
ca Deployer-ul din v3.4. (2) Scrierea e posibila **doar dupa garda** pe
obiectele recitite atunci, si se scrie din cele recitite, nu din cele de la
comparare. (3) Fara confirmarea prin tastarea numelui bazei din machetele
vechi: nimic nu se executa, iar garda opreste deja o baza atinsa. (4) Scrierea
merge in directorul de date al aplicatiei (`<date>/deploy/<referinta>_<ora>`),
fiindca fereastra n-are selector de fisiere (decizia pe `rfd`, inca deschisa).
(5) Ce e „in plan" nu se tine minte intre porniri; v3.4 tinea starea de
deploy. Ramas in `lipsuri-portare.md`.

**Modul implicit** devine intunecat (stilul hartii, ales primul), acum ca
toate ecranele sunt rescrise; butonul de tema il schimba si il tine minte.

## 2026-11-18 — Panoul de detalii in lista; impactul estimat si notele

Cerut de Mihai, dupa o captura de referinta: lista pe toata latimea, la clic
detaliile in dreapta (redimensionabile, inchise cu X sau al doilea clic),
dublu clic direct in editor. Lucrat intr-o sesiune paralela, pe baza etapei
14; la unire a intrat ca punctul G al etapei 15.

**Impactul estimat** e o estimare grosiera si o spune: fiecare nivel vine cu
motivele lui. Puncte: folosit de 1-4 obiecte din baza comparata +1, de 5+
+2; similar 70-95% +1, sub 70% +2; trigger +1. 0 Scazut, 1-2 Mediu, 3+
Ridicat. Obiect nou: schimbarea nu conteaza (nu inlocuieste nimic); doar in
baza sau criptat: Scazut (nu se deployeaza). Cine foloseste obiectul se ia
din cod, prin lexer, cu **aceeasi** legare nume -> obiect ca ordinea de deploy
(`deploy::referinte`, extrasa din `ordine_dupa_dependente`), nu din
`sys.sql_expression_dependencies`: merge si din instantanee, si nu e a doua
implementare. Respins: dependentele de tabele (nu le citim) si SQL dinamic
(nu se vede in cod) — limita stiuta, aceeasi ca la ordinea de deploy.

**Notele** se tin pe nume, nu pe amprenta: o nota e despre obiect („a ramas
aici"), nu despre versiunea lui; bifele raman pe amprenta. Stau in aceeasi
stare `Revizuire` din sesiune, deci `cli` si fereastra le vad la fel.

---

## 2026-11-18 — Harta din lista, refacuta dupa modelul lui Mihai

Harta veche avea grupuri fixe de 4 randuri, asezate pe o latime constanta
(1372 px): pe putine obiecte statea ingramadita la stanga, cu restul
cartusului gol. Mihai a dat modelul corect (o imagine): cate o coloana pe tip,
despartite prin linii, care umplu impreuna cartusul; titlul cu numarul la
dreapta; o bara cu proportia starilor; patrate pe blocuri de cate 5 randuri;
bula langa patrat, cu punctul starii.

Decis pe drum: (1) patratele stau **in ordinea din tabel**, nu sortate dupa
stare — bara de proportie da rezumatul, iar harta urmeaza sortarea listei.
(2) Toate coloanele de pe un rand primesc cel mai mic numar de randuri care
incape, apoi latimea ramasa se imparte pe masura lor si grila se lateste
cat coloana: banda ramane cat mai joasa deasupra tabelului. (3) Latimea e a
ferestrei, nu o constanta; la redimensionare harta se reaseaza. (4) Culori
proprii pentru harta (`harta_mod/add/del/gol`), mai stinse decat barele din
editor, ca sute de patrate alaturi sa nu orbeasca; patratele din tabel le
folosesc pe aceleasi, ca sa se potriveasca cu harta. (5) Zoom automat,
cerut de Mihai: cand obiectele nu intra in 260 px, patratele coboara pe
trepte fixe (14, 11, 8, 6, 4 px); o singura marime pe toata harta. Abia la
ultima treapta apare derularea. Treptele sunt fixe, nu continue, ca
patratele sa ramana pe pixeli intregi si clicul sa nimereasca exact.

---

## 2026-11-18 — Etapa 14: ce s-a decis pe drum

**Bifa nu re-aplica filtrul pe loc.** Cu filtrul „Nerevizuite" pornit, randul
bifat ramane pe ecran pana se atinge filtrul din nou. Asa face si v3.4
(`marcheazaRezolvat` nu cheama `renderLista`), si e si mai bine: altfel randul
dispare de sub cursor exact cand lucrezi pe el.

**Mai multe baze deodata.** Cheia unui rand devine `(baza, schema.nume)`:
acelasi obiect din doua baze sunt doua randuri, cu bife, plan si marcaj de
deploy separate. Banda de sus arata mediul cel mai riscant dintre tinte — cu o
baza PROD printre ele, ecranul n-are voie sa para DEV.

**Compararea pe alt fir.** Firul trimite **mereu** o veste finala (gata, esuata
sau anulata), ca ecranul sa nu ramana agatat pe „se compara" daca firul moare.
Anularea e un steag citit intre baze, nu o oprire fortata.

**Obiectele identice intra in lista.** Nu vin din comparare (n-au ce spune),
dar fara ele categoria „Identice" arata mereu 0, iar cautarea nu gaseste un
obiect care exista si e la fel. Le adauga `Aplicatie`, nu captura: captura
listei s-a mutat in `app` si trece prin `Aplicatie`, ca sa nu existe o a doua
constructie a listei (era deja divergenta — captura punea `scor: None`).

**Selectorul de fisiere: fara dependinta noua, deocamdata.** „Deschide un
instantaneu" arata `.json`-urile gasite langa aplicatie, in directorul de date
si in `referinta/instantanee`, plus o cale scrisa de mana. Alternativa era
`rfd` (dialogul nativ): o dependinta noua, care aduce GTK sau portalul XDG pe
Linux si **pe care n-o pot proba fara ecran** — adica exact un buton livrat
nedovedit. Ramane de decis de Mihai; daca raspunsul e „da", intra ca dependinta
proprie, cu intrarea ei aici.

**Unirea ciclului de cursor sta in `core`.** `aliniaza_cu` / `diff_aliniat_cu`
duc optiunea pana la `split_statements`, care o avea deja. Un al doilea loc
care decide granite de blocuri ar fi fost bug-ul reparat la etapa 7.

---

## 2026-11-18 — Fixture-ul de referinta, regenerat cu cazul lui Mihai

**Motiv.** Mihai a raportat „inconsistenta motorului" pe o comparare offline
(`WHile 1=1 / BEgin ...` fata de `IF 1=1 / While 1=1 / BEGIN ...`). Cazul a
intrat in `referinta/cazuri.json` ca `mihai_offline_while_begin`, deci
fixture-ul s-a regenerat explicit cu `unelte/regenereaza-fixture.sh`.
Diff-ul adauga **doar** cazul nou.

**Ce a aratat.** Rust da exact ce da motorul JS din v3.4: aceleasi patru
blocuri de fiecare parte, acelasi sir de diferente. Singura divergenta e cea
deja deliberata — continutul string-urilor nu se mai trece in litere mici
(`'Start END'` ramane asa), deci cazul a intrat si in
`DIVERGENTE_DELIBERATE`. Ce deranjeaza la privit tine de **afisare**, nu de
motor: doua blocuri complet diferite se arata ca sters + adaugat, nu
imperecheate.

## 2026-11-18 — Fara eticheta de mediu; antetul listei curge dupa fereastra

**Eticheta PROD / TEST / DEV scoasa de peste tot** (antet, editor, deploy,
conectare, recente), la cererea lui Mihai: mediul se ghicea din numele
bazei, iar GMotion nu are de unde sti la ce e folosita o baza. O eticheta
gresita pe exact baza care conteaza e mai rea decat niciuna. S-a scos si
logica din spate (`Mediu`, `mediu_dupa_nume`, jetoanele `mediu_*`), nu doar
desenul: altfel ramanea o a doua sursa de adevar nefolosita. Intrebarea
deschisa din etapa 11 („de unde se ia mediul") se inchide asa. Daca va fi
nevoie de el (de exemplu pentru garda de deploy), vine configurat explicit,
nu ghicit.

**Antetul listei pe doua niveluri:** pe primul rand doar semnul si bazele
(plus tema si limba); dedesubt, patru grupuri — starile, actiunile,
cautarea, filtrele, planul — care stau alaturi cand incap si trec pe randul
urmator cand nu. Slint n-are un layout care sa se rupa singur pe randuri,
deci pozitiile se calculeaza din `preferred-width` al fiecarui grup.

---

## 2026-11-18 — Editorul primeste taburi; lista din stanga primeste pin si ascundere

**Context.** Mihai a adus ca exemplu un ecran de code review (lista de
fisiere, taburi, comentarii pe linii) si a cerut ce se poate lua de acolo.

**Decizie (Mihai).** (1) Fara note / comentarii pe blocuri sau linii in
editor, nimic legat de ele. (Nota per obiect din panoul de detalii, etapa 15
G, e alt lucru si ramane.) (2) Lista de obiecte langa editor, cu pin, ascundere (`«`) si mutare pe
partea cealalta, ingusta, cu numele complet la hover. (3) Taburi: un tab de
previzualizare plus maxim 8 fixate, pastrand si `j` / `k`; ce vine la `j` /
`k` nu e niciodata un obiect deja deschis intr-un tab fixat.

**Alternative.** Taburi fara limita (4000 de obiecte → 4000 de taburi);
fara taburi deloc (lista + `j` / `k` acopera parcurgerea, dar nu saltul
intre 2-3 obiecte lucrate in paralel).

**Motiv.** Previzualizarea tine parcurgerea la un singur tab indiferent de
numarul de obiecte; limita de 8 tine bara lizibila. Fixarea se face prin
dublu clic si clic dreapta (alegerea asistentului, la cererea lui Mihai):
cele mai simple si fara ambiguitate; tragerea in bara de taburi se poate
adauga dupa, pe mecanismul de drag din etapa 14 F.

**Consecinte.** Etapa 16 (`etape/16-lista-si-taburi.md`), dupa 15, cu regulile
complete. Numele se taie pe mijloc, nu la capat: obiectele au prefixe lungi
comune si taiate la capat arata identic.

---

## 2026-11-18 — Auditul QA, H1: ce s-a decis pe siguranta deploy-ului

Noua constatari reparate (C1, C2, C5, C6, C7, C8, F-D1, F-D2, F-A5). Patru
decizii merita scrise, fiindca nu erau singura varianta posibila.

**1. Planul de deploy e legat de starea care l-a produs, nu de o lista de
nume.** C1 si C2 veneau amandoua din aceeasi cheie prea slaba: „ce e in
plan". Varianta minima ar fi fost `st.deploy = None` in `on_recompara` si
la fiecare comanda care schimba textul — adica o lista de locuri de care
cineva isi aminteste. Alegerea: o cheie explicita (`deploy::Cheie`) din ce e
in plan, amprenta textelor finale si `Aplicatie::id_comparare`, luat dintr-un
numarator la **construire**. O `Aplicatie` noua are mereu alt id, deci
„am uitat sa invalidez" nu se mai poate scrie. In plus `StareDeploy` nu mai
tine textele finale: le primeste la scriere, deci nu pot fi vechi.

**2. Afisarea nu mai atinge interiorul sirurilor — si asta schimba si
editorul, nu doar deploy-ul.** `pregateste_afisare` taia spatiile de la
capatul fiecarei linii fizice si unifica `\r\n` oriunde, inclusiv in
siruri; acelasi text e si ce vede omul in editor si ce trimite „Aplica
toate" in baza. Varianta „taie doar pentru afisare, trimite altceva in baza"
ar fi insemnat doua texte pentru acelasi obiect — exact clasa de bug de la
care am scapat la etapa 7. Alegerea: granitele vin din `lexer::segmente`, ca
orice regula pe text, iar un text final egal cu afisarea referintei nu mai e
socotit editare (se deployeaza `definitie`, octet cu octet).

**3. Setarile de creare conteaza: acelasi cod cu alt `QUOTED_IDENTIFIER` nu
mai e „identic" (C6).** Divergenta deliberata fata de v3.4. Alternativa ar
fi fost o categorie noua („doar setari"), care ar fi atins filtrele, culorile
si modelul listei; am ales un rand `Diferit` cu rezumatul „difera doar
setarile: ...", fara procent de similaritate — textul e acelasi, un procent
ar minti. Deploy-ul scria deja setarile corect, deci randul e deployabil fara
alta schimbare.

**4. Cautarea in baza tinta e acum case-insensitive, dar numai in plan,
garda si revenire (C8).** Colatia implicita la SQL Server nu deosebeste
majusculele, deci `CREATE OR ALTER PROCEDURE dbo.GetX` **modifica** un
`dbo.getx` existent; planul il credea inexistent si revenirea il stergea.
Varianta „uneste perechile lipsa/extra la comparare" ar fi schimbat
clasificarea si paritatea; am atins doar partea care scrie in baza, plus un
rezumat care spune varianta gasita. Pe o colatie case-sensitive (rara)
reparatia lasa in urma un obiect in plus la revenire, in loc sa stearga unul
care exista — partea recuperabila a greselii.

**Nefacut, deliberat:** F-D7 (oprirea intre obiecte, `IF @@ERROR <> 0 SET
NOEXEC ON` dupa fiecare obiect). Nu pot afla pe Linux ce vede `@@ERROR` dupa
un `GO`, si o garda care nu garanteaza nimic e mai rea decat lipsa ei.
Proba ceruta lui Mihai e in `STARE.md`.

---

## 2026-11-18 — Auditul QA, H2: ce s-a decis pe pierderea de date

Sase constatari reparate (C3, C4, F-B4, F-A1, F-A2, F-A3). Patru decizii de
scris.

**1. Curatarea e pe bazele compararii de acum, nu pe tot ce stie sesiunea.**
`curata(randuri)` stergea orice n-avea rand — iar o baza comparata alta data
n-are randuri. Alternativa ar fi fost sa nu curete nimic niciodata (sesiunea
ar creste la nesfarsit cu bife care nu mai spun nimic). Alegerea:
`curata(randuri, baze_comparate)`, plus `Sesiune::adauga_baze`, care adauga
bazele in loc sa le inlocuiasca. Semantica e acum „sesiunea tine munca facuta
pe toate bazele comparate vreodata cu referinta asta".

**2. Identitatea unei surse e un lucru separat de descrierea ei.**
Pentru F-B4 (serverul in cheia sesiunii) aveam nevoie de un sir care sa
insemne „acelasi server" si maine. `descriere()` nu e: contine felul
autentificarii, deci s-ar schimba cand omul trece de pe SQL pe Windows, si
sesiunea ar parea pierduta. Deci `SursaObiecte::identitate`: `host[:port]`
pentru un server, iar pentru un instantaneu **serverul declarat in fisier**,
nu calea — acelasi instantaneu exportat din nou e tot acelasi server. Cheia
veche (doar referinta) se migreaza la prima citire, nu se abandoneaza.
Pe drum: antetul listei arata acum serverul curat, adica jumatate din F-A13.

**3. Campurile din Slint se rescriu la schimbarea modelului — in afara de
parola.** `text: root.text` e o legatura care se rupe la prima tasta, deci
dupa „Inverseaza" campurile aratau vechile valori si comparai in directia
opusa celei de pe ecran (F-A2). Reparatia e `changed text`. Dar campul de
parola **nu** poate fi rescris din model: modelul ii da buline cat lungimea
parolei, si rescris cu ele prima tasta de dupa ar trimite bulinele ca parola
— ceea ce testul a si aratat. Acolo se goleste doar cand modelul spune ca nu
mai exista nicio parola. Ce ramane (dupa „Inverseaza" spre o parte care are
parola, campul tine ce s-a tastat) e notat in „Verdicte"; reparat de tot ar
cere ca parola sa nu mai fie reprezentata prin buline in model.

**4. Unde nu se poate testa, se pune in tipuri.** Blocarea tastaturii cat
ruleaza compararea (F-A3) sta in `main.rs`, care n-are teste. Un `if ruleaza
{ return }` copiat in nouasprezece callback-uri e exact felul de lucru care se
uita la al douazecilea. Deci `Stare::parte` intoarce `Option`, `None` cat
ruleaza: compilatorul cere tratat cazul la fiecare camp. Iar rezultatul
compararii isi poarta referinta cu el (`Comparata::referinta`), ca sa nu mai
depinda de formularul de acum.

---

## 2026-11-19 — Auditul QA, H3: ce s-a decis pe cadere si ecrane

**1. O constatare care nu se mai reproduce primeste tot un test.** Trei din
sase (C9 — caderea hartii, V1 si V2 — antetul listei) disparusera odata cu
refacerea hartii si a antetului de la etapa 15. Tentatia e sa le bifezi si sa
treci mai departe. Dar atunci urmatoarea refacere le poate aduce inapoi fara
ca cineva sa stie. Deci: `nicio_imagine_a_hartii_nu_trece_de_8192_px` (pe
50.000 de obiecte de un singur tip) si capturile la 1366x768 si 1024x768 intra
in setul standard.

**2. Un audit facut pe cod vechi arata simptomul, nu locul.** V9 („bifa unui
rand bifeaza alt obiect") era descrisa ca o problema de `.slint`. In codul de
acum `.slint` trimitea de mult indicele corect, iar legatura din `main.rs` il
ignora. Reparat acolo, cu `Comanda::ComutaRevizuitLa(usize)`. Morala pentru
restul auditului: reproduci intai, apoi citesti unde cade, nu inainte.

**3. Liniile lungi: derulare, nu impachetare.** Pentru V10 se putea si una si
alta. Impachetarea ar muta liniile una fata de alta, iar imperecherea
vizuala stanga-dreapta e tot rostul ecranului. Deci derulare pe orizontala,
**comuna celor doua panouri**, cu bara trasa cu mouse-ul si Shift + sageti de
la tastatura. Cat se poate derula vine din Rust (`latime_continut`): Slint nu
da latimea unui text fara sa-l deseneze.

**4. Insulele de jos trec pe doua randuri, nu intr-un meniu.** Auditul
propunea un meniu „…" sub o latime. Un buton ascuns intr-un meniu e un buton
pe care nu-l mai gaseste nimeni; doua randuri costa 58 px din inaltimea
codului si se vad toate. La 1440 raman pe un rand, ca pana acum.

---

## 2026-11-19 — Auditul QA, H4: ce s-a decis pe inghetari

**1. Un mecanism, nu patru reparatii.** P4 insemna patru locuri care tineau
fereastra (citirea bazelor, „Testeaza conexiunea", cautarea de servere, garda
de deploy). Fiecare mutata de mana pe un fir ar fi insemnat patru feluri de a
astepta. Deci `fir::Lucru<T>`: porneste o functie pe alt fir, se intreaba la
aceeasi bataie de ceas ca si compararea, si are o stare vizibila cat lucreaza
(`SeConecteaza` pe partea de conectare, `GardaDeploy::SeVerifica` pe deploy).
Garda a primit si `pornire::reciteste`: ii trebuie obiectele de acum, nu o
comparare intreaga.

**2. Ce nu se poate masura intr-un test se numara.** P1 (modelul editorului
refacut la fiecare desenare) nu se poate proba cu timpi: un test care
masoara secunde e instabil pe orice masina de CI. Deci `Aplicatie` numara de
cate ori construieste modelul (`refaceri_model`), iar testul se uita la
numarul ala. Cheia modelului e `(obiect, amprenta textului final, unirea
cursorului)` — restul (bifa, „in plan", filtrele) nu-l mai atinge.

**3. Al doilea lexer din `segmentare` a fost scos, nu carpit.** P3 era o
consecinta: scanarea proprie de caractere nu stia de `[...]`, `"..."` si `@`,
deci `SELECT [Case]` deschidea un `CASE` care nu se mai inchidea si tot
obiectul devenea un singur bloc. Se putea adauga `[` si `"` in scanarea aia;
atunci am fi avut doua lexere care trebuie tinute la fel. Linia „curatata"
vine acum din `lexer::segmente`, ca orice regula pe text (regula din
`STARE.md`), iar starea „linia asta incepe intr-un sir deschis mai sus" se
citeste tot din segmente. Divergenta fata de v3.4 si de JS e deliberata:
acolo bug-ul exista, iar paritatea pe fixture n-a cazut.

**4. Masuratorile intra in `bench`, nu raman in capul nostru.** P2 si P3 s-au
masurat pe obiecte construite anume (corpusul n-are obiecte de 20.000 de
instructiuni). Cazurile au ramas in `cargo run --release --example bench`:
2,12 s -> 1,6 ms pe `linii_start_blocuri`, 4,05 s -> 129 ms pe `aliniaza`.

---

## 2026-11-19 — Auditul QA, H5: ce se repara acum si ce se amana

**Regula de taiere.** Dupa H1-H4 ramaneau 60 de constatari. Le-am impartit
dupa un singur criteriu: **schimba ce ajunge in baza, sau ce crede omul ca e
adevarat?** Daca da si e ieftin, s-a facut acum (unsprezece). Daca nu, intra
in tabelul de verdicte cu motivul ei. Amanat fara motiv scris inseamna uitat.

**Ce a intrat, desi e „MIC".** `revizuire --marcheaza` care bifeaza doar
prima baza si `export` care scrie mereu „NU" la Rezolvat mint despre munca
facuta — omul crede ca a revizuit, si n-a revizuit. Ctrl+Z cu istoric global
schimba textul altui obiect fara sa se vada. Obiectele criptate deschise in
editor salvau un text final **gol**, care apoi s-ar fi deployat. Astea sunt
clasa „cod gresit in baza", oricat de mic le-ar fi eticheta.

**Ce s-a amanat, desi e „MEDIU".** F-M1, F-M4, F-M5, F-M6 ating motorul si
paritatea: fiecare cere un caz in `referinta/cazuri.json` si poate o intrare
in `DIVERGENTE_DELIBERATE`. Facute in graba, intre alte zece reparatii, ar
reintroduce exact felul de divergenta pe care fixture-ul il pazeste. Au
nevoie de un pachet propriu.

**MSRV-ul a devenit o verificare, nu o corectura.** `rust-version = 1.74` era
fals de mult (dependentele cereau 1.89, Slint 1.95), si nimic nu-l verifica.
Se putea scrie 1.89 si gata. Dar aceeasi minciuna se reface singura la
urmatoarea dependinta ridicata, deci poarta compara acum declaratia cu ce cer
dependentele, din `cargo metadata` — fara sa ceara un toolchain vechi
instalat. Vazuta cazand pe 1.74 si pe 1.80. Efect colateral: cu MSRV-ul real,
clippy porneste lint-uri pe care le tinea inchise (`is_none_or`).

---

## 2026-11-19 — „Martor" / „Modificata" in `cli`: doar textele, nu interfata

**Context.** Etapa 15 E cerea redenumirea si in `cli`; `CLAUDE.md` §6 spune ca
in cod `referinta` si `tinta` raman, „asa e si in `cli` si in plan".

**Decizie (Mihai, „fa daca este relevant").** Se schimba doar ce citeste
omul: ajutorul, rezumatul, progresul, erorile. Optiunile (`--referinta`,
`--baze`), cheile JSON, formatul planului si antetul scripturilor raman: sunt
interfata pe care o folosesc scripturile si planurile deja salvate, iar o
redenumire le-ar rupe fara castig. `--sursa` ramane: inseamna fisierul de
unde se citeste, nu una dintre parti.

---

## 2026-11-19 — Deciziile deschise din audit si din etapa 12, inchise

**Decizie (Mihai, recomandarile acceptate in bloc).**
- **F-M3, hinturile de blocare:** raman zgomot la comparare, dar un obiect
  care difera **doar** prin ele nu mai iese „identic": apare in lista ca
  „difera doar in hinturi", ca o reparatie de concurenta sa nu se piarda.
- **F-A18, ca in v3.4:** „Aplica toate" marcheaza obiectul revizuit; N din
  „Cate N obiecte per fisier" se schimba din ecran; „In plan" refuzat (obiect
  nedeployabil) spune de ce.
- **F-B5, setarile moarte:** `timeout_conectare_s` si `prag_similaritate` se
  leaga; `uneste_cursor` se scoate. **Corectat la implementare** (vezi mai
  jos).
- **`DROP`:** deploy-ul nu sterge obiecte; `extra` se sar, ca in v3.4.
- **„Ruleaza":** GMotion doar scrie `.sql`; rularea ramane in SSMS / sqlcmd.
- **Ordinea:** se incheie etapa 15, apoi design-ul nou al conectarii, apoi
  etapa 16.

---

## 2026-11-19 — Erorile si jurnalul raman in romana

**Context.** 15 E cerea toate textele facute in Rust si in engleza.

**Decizie.** Erorile (35 de mesaje cu cod `GM-*`) si jurnalul `tracing` nu se
traduc acum. Erorile ajung in fereastra ca `String` (`e.to_string()`), nu ca
tip; ca sa urmeze limba ar trebui duse tipate pana in ecran, prin `db`,
`platforma`, modul si `app` — o schimbare mare pentru texte care se citesc
rar si se cauta dupa cod. Codul ramane stabil, deci un mesaj in romana se
gaseste oricum. Jurnalul e pentru depanare, nu pentru utilizator.

---

## 2026-11-19 — F-B5 si F-M3, cum s-au facut

**F-B5, abatere de la decizie, cu motiv.** Configurarea are
`deny_unknown_fields`, iar butoanele de tema si limba rescriu fisierul cu toate
campurile, deci aproape orice `configurare.json` existent contine
`uneste_cursor` si `prag_similaritate`. Scos din structura, oricare din ele
ar fi facut fisierul „stricat" la prima pornire. Deci:
`uneste_cursor` **se leaga** (cum porneste comutatorul din editor la fiecare
comparare), iar `prag_similaritate` **ramane citit, dar fara efect si nu se
mai scrie** (`skip_serializing`): n-a avut corespondent in v3.4, deci n-avea
ce comportament sa reia. `timeout_conectare_s` merge in `cli` si in
fereastra.

**F-M3.** Doua parti. (1) Bug: hinturile se stergeau oriunde apareau ca
cuvant (`@nolock` -> `@`, `SET TRANSACTION ISOLATION LEVEL SERIALIZABLE`
disparea); acum doar in pozitie de hint (`WITH (...)`, `tabela (...)`).
Conformitatea cu JS nu s-a miscat: fixture-ul nu avea astfel de cazuri.
(2) Decizia: semnatura hinturilor (`core::hinturi`) se compara separat; un
obiect egal la normalizare dar cu alte hinturi iese `Diferit`, cu „difera in:
hinturi". In editor diferenta nu se vede ca bloc (normalizarea o uneste),
dar obiectul se poate pune in plan, si deploy-ul duce textul exact.
Paritatea cu v3.4 are o asteptare noua (`hint_lock_cosmetic`).

---

## 2026-11-19 — `serde_json` in `app`, pentru taburile din sesiune

**Context.** Etapa 16: taburile fixate supravietuiesc inchiderii, deci intra
in `Sesiune::date` (un `BTreeMap<String, serde_json::Value>`).

**Decizie.** `app` primeste `serde_json = "1"`. Nu e o dependinta noua in
proiect: `platforma`, `cli` si `diff-obiecte` o folosesc deja, deci nimic nou
in `Cargo.lock`. Alternativa — o functie de serializare in `platforma` —
ar fi mutat acolo o forma care e a aplicatiei, nu a platformei.

**Obiectul activ e mereu selectia listei.** Taburile nu aduc un al doilea
„obiect curent": activarea unui tab selecteaza obiectul in lista (golind
filtrul daca il ascunde), deci toate comenzile care lucreaza pe selectie
(revizuit, omite, in plan, aplica) raman valabile neschimbate.

---

## 2026-11-19 — Un ecran din macheta se bifeaza doar pus langa macheta

**Context.** Editorul din etapele 15 B si 16 a fost declarat gata, iar Mihai
a gasit-o „deloc ca pozele": criteriile cereau functii (ramane in stanga,
clic schimba obiectul), nu aspectul aratat in macheta.

**Decizie.** Cand o etapa porneste de la o macheta, criteriile cer o
captura la aceeasi rezolutie pusa langa macheta, diferentele ramase listate
cu motiv, si Mihai vede perechea inainte de bifa. Aplicat intai la etapa 18 (editorul ca in macheta), care reface aspectul
etapei 16.

**Alternative.** Test automat de asemanare pe pixeli: fragil si orb la ce
conteaza (asezarea), deci nu.

**Motiv.** Aceeasi clasa ca „o captura nu dovedeste ca un buton merge":
o bifa pe functii nu dovedeste ca ecranul arata cum s-a aratat.

---

## 2026-11-19 — Dublul clic se numara in Rust, nu in Slint

**Context.** Jurnalul de sesiune trimis de Mihai de pe Windows arata, in trei
locuri, doua clicuri simple pe aceeasi tinta, la sub o secunda, fara efect:
randul din lista (Deschide), randul din coloana editorului (tab nou), tabul.
Dupa fiecare, Mihai a folosit butonul. `double-clicked` din Slint nu ajunge
acolo; in backend-ul de test merge, deci nu se poate reproduce aici.

**Decizie.** In `.slint` nu se mai foloseste `double-clicked`. Fiecare clic
ajunge in Rust, iar `fereastra::dublu_clic::DubluClic` hotaraste: al doilea
clic pe aceeasi tinta in cel mult 500 ms (implicitul din Windows) e dublu.

**Alternative.** Sa aflam de ce Slint pierde evenimentul pe Windows: fara
masina Windows aici, ar fi fost ghicit. Dublul clic numarat in `.slint` cu
`animation-tick()`: acelasi ceas suspect si fara test.

**Motiv.** Un singur loc, testabil, acelasi pe orice platforma. Butoanele
(Deschide, „+", ◆) raman calea vizibila.

---

## 2026-11-19 — Spatiile din string-uri se strang din nou, ca in v3.4

**Context.** Prima proba pe bazele reale (GetsBet → CEAAS): Mihai a gasit
motorul „departe de precizia din Python". Captura arata blocuri de SQL
dinamic marcate modificat, cu indentarea evidentiata: in string-uri
(`'... W\n\t\tJOIN ...'`) se schimbasera doar taburi in spatii. Decizia din
2026-11-17 pastra string-urile exact, deci si spatiile lor.

**Decizie.** In `norm`, spatiile dintr-un string se strang intr-unul (ca
v3.4). Majusculele din string raman cum sunt (`'Activ'` ≠ `'ACTIV'`), iar
codul de dupa un `--` din string tot nu se mai sterge. In `diff_intra`,
spatii schimbate pe spatii intr-un string nu se evidentiaza; un spatiu
aparut sau disparut da.

**Alternative.** Pastrata regula exacta: corecta in teorie, dar codul Charisma
are SQL dinamic peste tot si fiecare reindentare devenea „modificat".
Inapoi complet la v3.4 (si majusculele): reintroduce ascunderea unor
schimbari reale de date; se discuta separat daca Mihai o cere.

**Consecinte.** Pe `testsimilitudine.json`, CaseG, CaseK si CaseN au acum
exact scorul din Python; asteptarile lor de divergenta s-au scos. CaseM:
85,07 (Python 85,95), diferenta ramasa e `--` din string.

## 2026-11-19 — Harta revine ca ecran separat, dupa macheta

Etapa 19 scosese harta din lista (arborele are nevoie de tot ecranul). Mihai
a cerut-o inapoi, exact ca in macheta lui, si a ales varianta „ecran separat
de ansamblu" dintre trei (deasupra arborelui; ecran separat; in panoul din
dreapta cand nu e nimic selectat). Se deschide cu `h` sau din bara listei,
se inchide cu Esc; clicul pe un patrat inchide harta si selecteaza obiectul
in arbore.

Decis pe drum: (1) latimile coloanelor cresc cu radacina a patra a numarului
de obiecte — macheta are coloane apropiate ca latime, desi tipurile difera
de 20 de ori; proportional, procedura ar fi luat 70 % din ecran. (2) Doua
trepte de zoom mai mari (17 si 20 px): harta are acum tot ecranul, iar cu
cateva sute de obiecte patratele de 14 px lasau jumatate din el gol.
(3) Bula sta in dreapta patratului, ca in macheta, nu deasupra lui, unde
acoperea titlul coloanei. (4) Bula se leaga de `changed mouse-x/y`, nu de
`moved`, care vine doar cu butonul apasat.

## 2026-11-19 — Conectarea noua: o baza de fiecare parte, Setari, scara unica

**Decizii (Mihai, pe macheta `cercetare/machete/conectare-noua/`).**
(1) **O singura baza la modificata**, aleasa cu cerc: compararea unei surse
cu mai multe baze deodata (din v3.4) nu mai e pe ecran. Modelul o mai stie
(`Parte::alese`, `baze_alese`), dar nimic din fereastra nu o mai umple.
(2) **Bifa „Aceeasi conexiune"** pe modificata, pusa implicit (in v3.4
singurul caz era un server). Modificata ramane o parte completa: conexiunea
martorului se copiaza in ea inainte de fiecare desenare (`sincronizeaza`),
deci restul aplicatiei nu stie de bifa. (3) **Certificatul serverului se
schimba din Setari**, nu de pe ecran. (4) **Fara etichete de mediu** si fara
banda de sus; fara butonul de inversare a partilor si fara „Ascunde" la
jurnal („lasam cum este macheta"). (5) **Scara unica:** ecranul gandit la 1440x900, marit sau
micsorat cu `min(latime/1440, inaltime/900)`, intre 0,85 si 1,3; cand
Windows e deja marit la 125%+ nu se mai micsoreaza.

**Cum s-a facut scara, si de ce asa.** Slint n-are zoom pe fereastra; are
factorul de scala, pe care il da sistemul. Se pune altul
(`WindowEvent::ScaleFactorChanged`, apoi `Resized` cu marimea logica noua),
recalculat la fiecare redimensionare (`scara::ScaraFereastra`). Un factor
care nu e cel pus de noi inseamna ca l-a schimbat sistemul (alt monitor):
de la el se recalculeaza. Alternativa, fiecare dimensiune din `.slint`
inmultita cu o proprietate, ar fi atins sute de linii si ar fi uitat
componentele comune. Doar ecranul de conectare are scara; restul ferestrelor
raman ca pana acum.

---

## 2026-11-19 — Object Explorer in coloana editorului

**Context.** Mihai a cerut lista „ca Object Explorer din SSMS, in forma
ecranului Side by Side". Am inteles ecranul listei; el voia arborele in
coloana din stanga a editorului, langa martor | modificata.

**Decizie.** Coloana editorului e acelasi arbore ca lista (baza › dosar pe
tip › obiect), din `model_arbore`, cu starea nodurilor in `Aplicatie`.
Grupurile pe stare din etapa 16 au iesit. Latimea coloanei: 320 px
implicit, intre 200 si 520 (era 244, intre 200 si 360): un arbore are
indentare si numele nu mai incapeau.

**Raspuns (Mihai, 2026-11-19).** Pe ecranul listei ramane cum era inainte:
tabelul, cu panoul de detalii. Arborele e doar in editor. Butonul „Open"
plutitor din randuri nu s-a mai pus inapoi (Mihai il gasise „super aiurea");
dublul clic merge acum, iar „Deschide" e in panou.

---

## 2026-11-19 — Profilul `proba` pentru compilarile de proba

**Context.** Mihai: „de ce dureaza building asa mult". `porneste.bat`
compila release cu `lto = true` si `codegen-units = 1`, iar Slint genereaza
~245.000 de linii de Rust din `.slint`; orice schimbare in fereastra le
recompila pe un singur nucleu, cu optimizarea intregului program.

**Decizie.** Profil `proba` (mosteneste release): `opt-level = 2`, fara LTO,
256 de unitati, incremental; dependentele raman la `opt-level = 3` (se
compileaza o data). `porneste.bat` / `.sh` il folosesc. Release ramane
neatins, pentru executabilul final; „vedem atunci" (Mihai).

---

## 2026-11-21 — Segmentarea da fiecarui BEGIN, END si fiecarei instructiuni blocul ei

**Context.** Mihai a vazut in editor un antet fara corp (`CREATE ... AS`, 7
linii) imperecheat „modificat" cu antetul din tinta, care avea si `BEGIN`.
Cauza era segmentarea, nu compararea: `BEGIN` nu pornea bloc, deci se lipea
de antet, iar `END` se lipea de ultima instructiune. „Aplica" pe un astfel de
bloc stergea sau dubla un `BEGIN`/`END` si strica obiectul. O sonda (o
instructiune adaugata in fiecare punct valid al unor proceduri tipice, apoi
fiecare bloc aplicat singur) a gasit 452 de aplicari care dezechilibrau
`BEGIN`/`END`. Din aceeasi clasa: `SET NOCOUNT ON`, `COMMIT`/`ROLLBACK`/
`BEGIN TRAN`, `BEGIN TRY`/`END CATCH`, `WITH` (CTE), `GOTO`/etichete,
`WAITFOR`, `ALTER` nu porneau bloc; invers, `MERGE` se rupea la
`WHEN ... THEN UPDATE`, `INSERT ... EXEC` inghitea instructiunile urmatoare,
`UPDATE t` + `SET @v = ...` se rupea in doua, iar `IF EXISTS (...)` pe mai
multe linii isi pierdea `BEGIN`-ul.

**Alternative.** (a) Antetul se inchide la `AS`, restul ramane ca in JS
(repara doar cazul vazut, nu `END`-ul lipit, care e mai frecvent);
(b) se repara la aplicare, in `compune`, mutand `BEGIN`/`END` inapoi
(a doua logica peste segmentare: exact ce interzice „un singur motor");
(c) fiecare instructiune, inclusiv `BEGIN` si `END`, isi are blocul, iar
instructiunile neterminate (`IF` fara corp, `INSERT` fara sursa, `UPDATE`
fara `SET`, `MERGE` fara `;`, CTE fara instructiunea lui) nu se rup.

**Motiv.** (c). Granita de bloc e unitatea pe care o aplica utilizatorul, deci
trebuie sa fie o instructiune intreaga si nimic in plus. Corpul unui `IF`
ramane cu `IF`-ul (si `BEGIN`-ul lui), ca inainte.

**Consecinte.** Divergenta deliberata fata de motorul JS din v3.4 pe 5 cazuri
din `referinta/cazuri.json` (`blocuri_*`, `tipuri`), listate in
`DIVERGENTE_DELIBERATE`; fixture-ul nu se regenereaza. Mai multe blocuri
(cam +20%). Plasarea nu se mai compara cu v3.4 pe
aceleasi 5 cazuri (`SEGMENTARE_DIFERITA` in `core/tests/plasare.rs`): pe alte
blocuri n-are cu ce. Invarianta `aplicarea_unui_bloc_nu_strica_structura`
aplica fiecare diferenta ca editorul (grup + `aplica_blocuri`) si a fost vazuta
cazand pe codul vechi (261 de aplicari stricate).

---

## Coduri de eroare — registru

Un cod alocat nu se refoloseste si nu se renumeroteaza, ca sa ramana
cautabil in jurnale vechi si in rapoarte de bug.

| Prefix | Zona |
|---|---|
| `GM-CORE-*` | motorul de comparare |
| `GM-DB-*` | conexiune, driver, citire obiecte — **alocate 001-017**, vezi `rust/db/CRATE.md` |
| `GM-PLAT-*` | configurare, sesiuni, rutare — **alocate 001-016** (012-015: actualizarea, 016: porturile), vezi `rust/platforma/CRATE.md` |
| `GM-MOD-*` | module — **diff-obiecte: 001-018**, vezi `rust/module/diff-obiecte/CRATE.md` |
| `GM-CLI-*` | linia de comanda — **alocate 001-010**, vezi `rust/cli/CRATE.md` |
| `GM-UI-*` | fereastra, randare |

`core` nu intoarce erori tipate: functiile lui sunt totale pe intrari valide
UTF-8.

`GM-DB-001` conectare · `002` autentificare · `003` auth integrata indisponibila
· `004` interogare · `005` baza lipsa · `006` descoperire · `007` citire
instantaneu · `008` scriere instantaneu · `009` versiune instantaneu · `010`
nume invalid · `011` nume de baza invalid · `012` fara drept VIEW DEFINITION.

`GM-MOD-014` numele din definitie · `015` cod fara `CREATE <tip>` · `016`
text final gol · `017` tip schimbat intre martor si modificata · `018`
decizie salvata cazuta.

---

## 2026-11-19 — Motorul inaintea interfetei: alinierea pe linii si plasarea

**Context.** Mihai a cerut o analiza a motorului de comparare, pe un caz real:
`uspLeasing2_GetTemplatesMultipleDocuments`, martor fata de versiunea
upgradata. Comparate trei iesiri pe acelasi caz: GMotion-rust, GMotion v3.4 si
Araxis Merge.

**Ce s-a masurat** (pe `d9346d7`):

- `aliniere.rs:131` imperecheaza liniile dintr-un bloc modificat **pe index**:
  `AS` ajunge langa `@UserId INT,`. Nici v3.4, nici Araxis nu fac asta.
- Cele doua `SELECT` au scor 24.00, sub pragul 44 din `perechi_replace`: ies
  „sters" + „adaugat". v3.4 le rateaza si el (prag 55), dar deseneaza unde ar
  veni blocul; noi nu desenam nimic.
- `scor_similaritate` creste cubic: 85 ms la 2.000 de linii, 38 s la 16.000,
  400 s la 32.000. Prototip cu automat de sufixe: potriviri **identice**
  (verificate pe 800 de perechi din corpus), 0,5 s la 16.000. E partea de
  motor din P7 al auditului.
- `rezumat_rapid` fata de `rezumat_diff`: F-M4 din audit, inca nereparat.
- v3.4 are un strat pe care portul Rust nu-l are deloc: `_sugereaza` /
  `_celMaiApropiat` / `_gapSugerat` — antetul potrivit direct fara scor (ca sa
  nu cada cand se adauga parametri), prag 55 la inlocuire, regula de
  ambiguitate sub 8 puncte cu preferinta pe pozitie, gol sugerat si
  rand-fantoma cand nu exista corespondent.

**Decizie.** Randurile ramase in `lipsuri-portare.md` §4 (drag & drop,
„Plaseaza aici", liniile de legatura, previzualizarea la hover) **nu sunt
blocate de Slint, ci de motor**: fara plasare nu ai cui cere unde cade blocul.
S-a scris `etape/20-motor-aliniere-plasare.md`, cu criteriile inainte de cod.
Lasata NEPORNITA: etapa 19 e activa si poarta cere exact una — Mihai alege
care merge prima.

Mihai, 2026-11-19: „fara motor nu poti merge mai departe" si „toate
functionalitatile alea trebuie implementate corect in noul format".

**Alternative.** (a) Doar imperecherea 1x1 reparata — ieftin, dar nu aduce
nici alinierea pe linii, nici plasarea, deci nu deblocheaza nimic din §4.
(b) Portat aspectul v3.4 — respins de Mihai: functiile trebuie implementate in
formatul nou, nu lipite. (c) Motorul intai, complet. Ales (c).

**De notat pentru oricine reia:** v3.4 se poate **rula** ca referinta de
comportament, fara server si fara Windows. `mostenire/ui.py` genereaza o
pagina intreaga, iar „comparare offline" face tot diff-ul in browser: se
incarca pagina intr-un browser fara cap, se umplu `offRef` / `offCur` si se
cheama `comparaOffline()`. Asa s-au obtinut iesirile cu care am comparat, in
loc sa le deducem din cod.

---

## 2026-11-19 — Lista numara ca editorul, nu ca v3.4 (F-M4)

**Context.** `rezumat_rapid` (lista) imperechea blocurile pozitional in
segmentele `replace`, `diff_aliniat` (editorul) pe scor. Pe acelasi obiect
ieseau numere diferite. Portat asa din JS, unde bug-ul exista: pe
`mihai_offline_while_begin`, fixture-ul JS are „2 modificate, 1 adaugate,
1 sterse" la `rezumat_rapid` si „1 modificate, 2 adaugate, 2 sterse" la
`rezumat_diff`, iar campul `tipuri` din acelasi fixture confirma a doua
varianta.

**Decizie.** Un singur loc decide imperecherea (`plan_blocuri` din `diff.rs`);
lista si editorul citesc amandoua de acolo. Numerele raman cele ale editorului
— cele care descriu randurile desenate.

**Consecinte.** Trei divergente noi fata de v3.4, inregistrate cu motivul lor:
`DIVERGENTE_DELIBERATE` in `core/tests/conformitate.rs` (fixture-ul JS),
`referinta/cazuri.asteptari.json` si
`referinta/instantanee/testsimilitudine.asteptari.json` (paritatea cu Python,
doua obiecte reale). `rezumat_rapid` nu mai e „de ordine de magnitudine mai
rapid": sare doar peste diferentele din interiorul blocurilor, nu si peste
imperechere. Partea scumpa ramane scorul — pachetul E al etapei.

---

## 2026-11-20 — Plasarea: cine raspunde unde cade blocul

**Context.** Dupa portarea stratului de plasare din v3.4, `gmotion diferente`
a tiparit, una sub alta, doua raspunsuri pentru acelasi bloc: diff-ul
imperechease cele doua `SELECT` (regula „un bloc fata de un singur bloc"),
iar plasarea, cu pragul 55 al lui v3.4, spunea „fara corespondent, se insereaza
inaintea liniei 11".

**Decizie.** Perechea aleasa de diff bate. `gmotion_core::plasare` ramane
portul fidel al lui v3.4 (si paritatea cu el se verifica mai departe), dar
`modul::plasari_obiect` il intreaba **doar pentru blocurile ramase fara
pereche**. Altfel „Aplica" ar scrie in alt loc decat arata editorul.

**Alternative.** (a) Sa coboram pragul plasarii la 44, ca al diff-ului — ar fi
rupt paritatea cu v3.4 fara sa rezolve cazurile unde pragurile oricum difera.
(b) Sa ridicam plasarea la rang de adevar unic si sa schimbam imperecherea
diff-ului dupa ea — ar fi mutat decizia departe de locul unde se vede
rezultatul. (c) Precedenta de mai sus. Ales (c).

**Consecinta.** Cele doua straturi raman separate si testabile separat:
`core/tests/plasare.rs` tine paritatea cu v3.4, iar `modul::plasari_obiect`
tine coerenta cu ce vede utilizatorul.

---

## 2026-11-20 — Umplutura dintr-un bloc se hasureaza

**Context.** In alaturat, cand o linie exista doar intr-o parte, cealalta
primeste un rand gol ca sa ramana `AS` langa `AS`. Randul acela nu primea
fundalul blocului, deci blocul aparea rupt in doua, iar golul semana cu o
linie pierduta. Prima intrebare a lui Mihai pe machetele etapei 21 a fost
exact asta: „de ce e gaura aia?".

**Alternative.** (a) hasura discreta in culoarea blocului, ca in v3.4 si
Araxis; (b) fundalul blocului continuu peste umplutura — nu s-ar mai vedea ca
acolo nu exista cod; (c) ramane gol.

**Decizie.** (a), aleasa de Mihai. Hasura spune doua lucruri deodata: randul
tine de bloc, dar nu e cod.

---

## 2026-11-20 — Aplicarea unui bloc trece prin plasare

**Context.** La tragere, ecranul aprindea locul dat de `plasari` („inlocuieste
blocul N din Modificata"), dar „Aplica" (sageata, lasarea, modul ghidat,
`cli`) compunea prin `core::compune`, care pune un bloc fara pereche la
pozitia lui din martor. Pe un bloc mutat in tinta (UPDATE-ul urcat inaintea
SELECT-urilor), rezultatul era blocul **dublat**: cel vechi ramanea, cel nou
se insera la sfarsit. Ecranul promitea altceva decat scria.

**Alternative.** (a) Ecranul sa aprinda pozitia din diff, ca `compune` — ar fi
aruncat stratul de plasare portat la etapa 20 exact unde conteaza. (b)
Compunerea sa urmeze plasarea, ca in v3.4 (`aplicaBlocDirect`): un bloc fara
pereche care seamana cu un bloc din tinta il inlocuieste; la inserarea in gol
vine cu tot grupul lui (`IF ... BEGIN` cu corpul). Ales (b).

**Decizie.** O singura functie in `core`, `aplica_blocuri(stanga, dreapta,
uneste_cursor, blocuri)`, prin care scriu editorul, tragerea, modul ghidat si
`cli`; editorul ia plasarea din `plasari_aliniere`, pe aceleasi blocuri.
`compune` ramane (fara plasare) pentru invarianta „nimic aplicat = dreapta" si
pentru cine vrea pozitia bruta. Previzualizarea la hover cheama aceeasi
functie, deci arata exact ce s-ar scrie.

**Consecinta.** „Aplica toate prin blocuri da forma normalizata a stangii" nu
mai e invarianta pentru `aplica_blocuri`: un bloc fara pereche poate inlocui
alt bloc. Fuzz-ul cere in schimb ca blocul aplicat sa ajunga intreg si ca din
dreapta sa nu se piarda mai mult decat blocul inlocuit. „Aplica toate"
ramane textul exact al sursei. Pe drum: aplicarea nu primea „uneste ciclul
cursor", deci cu optiunea pornita indicele arata alt bloc decat cel apasat.

---

## 2026-11-20 — Dependentele, in lista: calculate o data, in ambele sensuri

**Context.** Mihai vrea sa vada in lista cine foloseste fiecare procedura si
un criteriu de impact (etapa 22). Pana acum `impact::folosit_de` se calcula
lenes, la deschiderea panoului, si numai intr-un sens.

**Alternative.** (a) Coloana calculata lenes, pe alt fir, ca „Difera in" —
coloana ar fi aparut goala si apoi s-ar fi umplut, iar sortarea dupa ea ar fi
mintit pana la final. (b) O data, la construirea listei, pe fiecare baza.
Ales (b): costa ~0,4 s pe 5.000 de proceduri, fata de ~10,5 s cat tine
compararea.

**Decizie.** `impact::dependente(baza)` da ambele sensuri dintr-o singura
lexare (`deploy::referinte`, acelasi lexer ca ordinea de deploy). „Folosit de"
se ia din Modificata (acolo loveste deploy-ul); „Foloseste" din Martor, fiindca
acolo e codul care s-ar deploia — in afara de Extra, care exista doar in
Modificata. Litera lui Extra devine `E` (era `B`, de la „baza", denumire
scoasa din textele catre utilizator).

**Daca devine lent.** Pe baze cu zeci de mii de obiecte mari, calculul se
muta pe firul compararii, nu inapoi la lenes.

---

## 2026-11-20 — Scurtaturile cu litera cer Ctrl

**Context.** Mihai a scris in cautarea listei si s-au declansat scurtaturile
de o litera (`r` bifa, `i` in plan, `h` harta...). Litera ajungea si la
campul de text, si la `FocusScope`-ul ecranului.

**Alternative.** (a) Scurtaturile raman o litera, dar se ignora cat timp un
camp de text are focus — trebuia tinut minte in fiecare ecran care camp e
activ, si orice camp nou ar fi reintrodus bug-ul. (b) Toate cer Ctrl, ca in
cererea lui Mihai. Ales (b): un camp de text nu foloseste Ctrl+litera
(in afara de A / C / V / X / Z), deci nu se mai pot ciocni.

**Decizie.** Lista: Ctrl+J K, R, I, O, H, F. Editor: Ctrl+J K, N P, R, O, I,
G, E, U; wrap Ctrl+L (Ctrl+W ramane „inchide tabul"), coloana listei Ctrl+B.
Sagetile, PageUp / PageDown, F7, Enter, Esc si F1 / F11 raman simple.

---

## 2026-11-20 — Editorul: eticheta pe rand propriu, grupuri, tragere libera

**Context.** Sesizarile lui Mihai pe editor (etapa 23): eticheta blocului
acoperea codul si se repeta pe randurile rupte; instructiunile consecutive
doar in Martor apareau ca zeci de diferente; tragerea nu se vedea si nu se
putea lasa decat pe locul sugerat.

**Decizii.**
- Eticheta trece pe un rand al ei, deasupra blocului, in ambele panouri.
  Rastoarna decizia din etapa 21 („pastila peste cod, ca sa nu sara codul"):
  codul sare acum cu un rand, dar nu mai e acoperit. Ce conta pentru Mihai
  era sa se poata citi.
- Instructiunile consecutive fara pereche care merg in acelasi gol sunt o
  singura diferenta (`core::grupuri_diferente`), alegerea lui Mihai intre
  „un bloc" si „eticheta comuna". Sageata aplica tot grupul; tragerea ia o
  singura instructiune, ca sa ramana posibila alegerea fina.
- Tragerea se poate lasa oriunde: peste un bloc din Modificata il
  inlocuieste, intre blocuri se insereaza (`core::aplica_blocuri_la`), ca in
  v3.4 (`renderTargets`). Locul sugerat ramane aprins.
- Plierea liniilor identice e oprita implicit; comutatorul se tine in
  configurare, ca tema.

---

## 2026-11-22 — Etapa 24: oprirea deploy-ului, revenirea, starea aplicatiei

**1. F-D7 se face acum, inainte de proba pe SQL Server (Mihai).** Dupa
fiecare obiect, in deploy si in revenire: `GO`, `IF @@ERROR <> 0 BEGIN
RAISERROR(...); SET NOEXEC ON; END`, `GO`. Inlocuieste „Nefacut, deliberat"
din 2026-11-18. **Context:** un obiect care cade lasa un deploy partial.
**Alternative:** asteptarea probei (riscul ramane deschis pana atunci);
`SET XACT_ABORT ON` + o tranzactie pe tot scriptul (atomic, dar tine lacatele
pe tot deploy-ul). **Motiv:** tiparul e folosit de uneltele comerciale de
comparare, deci e foarte probabil corect; proba din `STARE.md` ramane ca
o confirmare. Daca proba spune „nu se vede", garda nu strica nimic, doar nu
opreste, si atunci decidem intre `sqlcmd -b` si o variabila de sesiune.

**2. Revenirea sterge intai, reface apoi (F-D8).** Codul vechi al unui obiect
existent nu poate depinde de unul creat de deploy, deci stergerea intai nu
rupe nimic, iar un view nou cu `SCHEMABINDING` nu mai blocheaza refacerea
functiei. Indecsii unui view si ordinea triggerelor nu sunt in definitie:
nu se pot reface din script, deci se spune (`deploy::Avertisment`), in `cli`
si in ecranul de deploy. Pentru view-uri e „poate avea indecsi": se avertizeaza
pentru orice view existent cu `SCHEMABINDING`.

**3. Logica din `main.rs` sta in `gmotion_app::stare`.** `main.rs` (2.300 de
linii, zero teste) pastreaza doar legaturile Slint si desenul; legaturile
simple se scriu cu `pe_stare!` / `pe_comanda!`, in forma `ui.on_x(...)`, ca
verificarea „fiecare buton are actiune" din poarta sa le gaseasca neschimbata.
`Sesiuni::in_director` exista ca testele starii sa nu schimbe mediul
procesului.

**4. Numele nu se imperecheaza fara majuscule la comparare: decizia C8 ramane
(Mihai).** Criteriul din planul etapei 24 a fost scos: pe o colatie
case-sensitive doua obiecte ar deveni unul, iar paritatea cu v3.4 s-ar strica.
Randul „lipsa" spune deja varianta gasita, iar planul, garda si revenirea
cauta fara majuscule.

**5. Un obiect dintr-o singura parte se deschide in editor (F-A9)**, cu
cealalta parte goala, ca in v3.4. Contrazice testul vechi „nu avem cu ce
compara", rescris. „Aplica toate" pe un obiect doar in Martor aduce exact
codul care se va crea.

---

## 2026-11-22 — Dialogul nativ de fisiere: `rfd` (inlocuieste „fara dependinta noua, deocamdata")

**Context.** „Deschide un instantaneu" arata doar `.json`-urile gasite pe disc,
iar deploy-ul din fereastra scria mereu in directorul de date; v3.4 lasa
alegerea folderului si il deschidea dupa scriere. Mihai a decis: da, cu
dialogul nativ.

**Alternative.** (a) `rfd`: dialogul sistemului, pe Windows prin COM
(`windows-sys`, deja in arbore), pe Linux prin portalul XDG. (b) un selector
desenat in Slint: inca un ecran de intretinut, fara aspectul cu care
utilizatorul e obisnuit si fara locurile recente ale sistemului. (c) nimic.

**Motiv.** (a): pe Windows aduce doar `rfd` si `pollster`; cu
`default-features = false, features = ["xdg-portal"]` nu aduce GTK si nici
stiva Wayland. Cere Rust 1.92, sub MSRV-ul lui `app` (1.95). Sta doar in `app`:
`fereastra` ramane fara el, deci capturile si testele de ecran nu-l ating.

**Consecinte.** Dialogul nu se poate proba pe Linux fara portal (pe masina
de dezvoltare `pick_file` intoarce `None`); proba e pe Windows. Lista de
fisiere gasite ramane in acelasi ecran, ca alternativa. „Deschide folderul"
cheama `explorer` / `xdg-open` / `open`, fara alta dependinta. Folderul ales
primeste un subfolder nou per deploy, ca regula „director gol" sa ramana.

---

## 2026-11-22 — Sintaxa cat scrii: randuri colorate desenate peste campul de editare

**Context.** In editarea de mana textul era simplu; culorile reveneau abia la
salvare. `TextInput` din Slint nu coloreaza pe bucati.

**Alternative.** (a) `StyledText` (Slint 1.19): primeste CommonMark, deci
spatiile de la inceput de linie si caracterele speciale din SQL ar trebui
scapate, iar tot ar fi doar afisare, fara cursor. (b) camp cu text transparent
si cursor desenat de noi: pozitia cursorului e expusa doar ca proprietate
interna, „pentru teste". (c) randuri colorate desenate **peste** campul
neschimbat: cursorul, selectia si tastatura raman ale lui.

**Motiv.** (c). Masurat pe fontul Geist Mono la 12,5 px: pasul liniilor e
fractionar (~16,23 px; 40 de linii = 650 px), deci se ia dintr-un text de 100
de linii, nu dintr-unul de o linie (17 px, rotunjit). Pozitia pe orizontala
se socoteste din caractere (~7,5 px) si taburi (~6,75 px: Slint n-are opriri
de tab, un tab e un glif de latime fixa), nu din latimile bucatilor de
dinainte, care sunt rotunjite si se adunau pe rand. Verificat pe captura.

**Consecinte.** Glifele sunt desenate de doua ori, deci textul pare cu o
idee mai gros. Peste 5.000 de linii nu se coloreaza (lexarea la fiecare
tasta). Daca se schimba fontul sau marimea campului, se schimba in ambele
locuri (`editor.slint`, `BucatiEditare`).

---

## 2026-11-22 — Locul de inserare: o banda rosie, mica, pe primul rand al golului

**Context.** In Modificata, locul unde intra blocurile doar in Martor era o
linie rosie subtire si un text; restul golului parea spatiu alb (Mihai: sa
se vada mai bine unde ar merge).

**Alternative.** Cutie punctata cat tot golul (verde, ca blocul din Martor);
un rand colorat; ce era. Propuse pe capturi
(`cercetare/machete/inserare-propunere/`).

**Motiv.** Ales de Mihai: randul colorat, dar mai mic, si rosu: „ca e gen o
lipsa". Banda de 16 px tine textul, bara din stanga si capatul legaturii din
canal; golul de sub ea ramane alb, cat blocul.

**Consecinte.** `Jumatate` nu mai deseneaza linia de inserare (proprietatea
`fantoma` a disparut din ea); banda e in `editor.slint`.

---

## 2026-11-22 — „Alege locul": clic pe bloc, chenarele locurilor in Modificata

**Context.** Mihai: daca locul sugerat (rosu) nu e bun, un clic pe blocul din
Martor sa imparta Modificata in chenare unde se poate pune.

**Ce s-a facut.** Aceleasi locuri ca la tragere (`loc` al fiecarui rand,
din `core::plasare`): fiecare bloc din Modificata e un chenar portocaliu
(„inlocuieste"), liniile dintre blocuri un chenar verde (se insereaza
inaintea liniei de sub mouse); locul sugerat isi pastreaza banda rosie si e
si el clicabil. Clic pe chenar = `plaseaza` (acelasi drum ca tragerea, deci
acelasi `core::aplica_blocuri_la`, Ctrl+Z). Esc sau al doilea clic pe bloc
renunta; un indiciu jos spune asta.

**Alternative.** Un meniu cu locurile, ca lista: fara sa vezi codul din jurul
locului. Doar tragerea: exista, dar cere sa stii ca blocul se poate trage.

---

## 2026-11-22 — Verificarea textului final: local (structura) si pe server (fara efecte)

**Context.** Mihai: „daca punem ceva gresit, sa ne zica ca procedura da
eroare". Ales: ambele niveluri.

**Local.** `core::structura` (fisier propriu: cauza lui de eroare e falsul
„nu se compileaza"): `BEGIN`/`END`, `TRY`/`CATCH`, `CASE`, paranteze, siruri,
identificatori si comentarii neinchise, `GO`. Nu e un parser; prinde exact ce
strica o plasare gresita. Se verifica doar textul final (baza neatinsa se
compila deja). Testul contra falselor pozitive: toate obiectele reale din
`testsimilitudine.json`, fara nicio problema.

**Pe server.** `SET PARSEONLY ON` (sintaxa), apoi `SET NOEXEC ON`
(compilarea), cu `ANSI_NULLS` / `QUOTED_IDENTIFIER` ale obiectului si in forma
de deploy (`CREATE OR ALTER`, numele din plan). Garda: dupa `SET ... ON`, un
`SELECT 1` trebuie sa nu intoarca nimic; altfel codul nu se trimite
(`GM-DB-013`). Conexiune proaspata, aruncata dupa. **Alternativa respinsa:**
`BEGIN TRAN` + `CREATE OR ALTER` + `ROLLBACK` — ar prinde mai mult, dar ia
lacate de schema pe un obiect din PROD si depinde de un `ROLLBACK` reusit.

**Neprobat:** cat compileaza `NOEXEC` dintr-un `CREATE OR ALTER PROCEDURE`
(proba in `STARE.md`).

---

## 2026-11-22 — Filtre in lista: data crearii / modificarii si CREATE / ALTER / DROP

Ales de Mihai: perioade gata facute (azi, 7 zile, 30 de zile, oricand), nu
interval de date; DROP doar ca filtru — decizia din 2026-11-19 („deploy-ul
nu sterge obiecte") ramane. Obiectele fara data (instantanee vechi, cod
lipit) nu trec de un filtru pe data activ: altfel „create azi" ar arata si ce
nu se stie. Data crearii vine din `sys.objects.create_date`, ca text, ca
`modify_date`: fara tip de data nou in model.

---

## 2026-11-22 — Tabelele: un `CREATE TABLE` sintetic, comparat de acelasi motor

**Context.** Mihai: tabelele care exista si care nu, si diferentele de
coloane si tipuri. Ales: doar comparare.

**Decizia.** Un tabel devine un `Obiect` de tip `U` cu definitia construita
din `sys.columns`: o coloana pe linie, in ordinea `column_id`, cu tipul scris
ca in DDL (`nvarchar(100)` din `max_length` 200, `decimal(18,2)`, `max`),
`IDENTITY`, `NULL` / `NOT NULL`. **Alternativa respinsa:** un al doilea
comparator, pe coloane — al doilea motor e exact bug-ul din v3.4. Asa, lista,
editorul, filtrele, instantaneul si „Folosit de" merg fara cod nou.

**Limite stiute.** Ordinea coloanelor conteaza (doua tabele cu aceleasi
coloane in alta ordine ies diferite: e o diferenta reala pentru `SELECT *`).
Nu intra inca: valori implicite, chei, indecsi, coloane calculate, colatie.
Deploy-ul le sare (`Plan::din_comparare`, `se_poate_deploia`).

## 2026-11-22 — Spatiile din string-uri: se strang doar cele care trec de rand

**Context.** Auditul din 2026-11-22 (C2): cu regula din 2026-11-19, `'a\tb'`
si `'a b'` ieseau identice, deci o schimbare reala de date (separator tab
schimbat in spatiu, `REPLACE(x, TAB, ';')`, `WHERE Cod = 'A  B'`) nu ajungea
niciodata in deploy.

**Decizie (Mihai, varianta 2 din trei).** In `norm` si in evidentierea din
editor, intr-un string se strange intr-un singur spatiu doar un sir de spatii
care contine un capat de rand: reindentarea SQL-ului dinamic ramane
cosmetica. Pe acelasi rand, tab fata de spatiu si doua spatii fata de unul
sunt diferente. Divergenta fata de v3.4.

**Alternative.** (1) regula de pana acum, ca v3.4: mai putine diferente
false, dar date schimbate ascunse. (3) string-urile exact: cel mai sigur, dar
fiecare reindentare de SQL dinamic redevine „modificat", problema din
2026-11-19.

**Fixture.** Nu s-a regenerat: niciun caz din `referinta/cazuri.json` nu are
spatii pe acelasi rand intr-un string, conformitatea trece neschimbata.
Regula e tinuta de testele din `normalizare.rs` si `diff.rs`.

---

## 2026-11-22 — Plasarea nu mai scrie peste blocuri imperecheate (A1)

**Context.** Auditul din 2026-11-22: `plasari` lua sugestia lui `sugereaza`
(cel mai apropiat bloc din **toata** tinta) ca loc de scriere. Un bloc din
Martor care semana cu unul deja egal in Modificata il inlocuia: „Aplica" pe
o diferenta, tragerea pe locul sugerat si `editare --aplica` stergeau cod
identic, iar textul ajungea in deploy. 31% din perechile generate nu
ajungeau la Martor aplicand diferentele una cate una.

**Decizie.** Un bloc fara pereche inlocuieste doar un bloc al tintei care e
si el fara pereche, si doar daca nu e identic (normalizat) — un bloc identic
pe alt loc e o mutare: se insereaza unde il vrea Martorul, iar copia din
tinta ramane diferenta ei. Altfel se insereaza in golul lui, cu grupul.
`sugereaza` ramane ca in v3.4 (paritatea din `tests/plasare.rs`); se schimba
doar ce face `plasari` cu raspunsul. Antetul (pozitia 0) se potriveste ca
inainte.

**Alternative.** Restrangerea candidatilor chiar in `sugereaza`: ar fi rupt
paritatea cu sugestiile v3.4 fara castig, fiindca doar `plasari` scrie.

---

## 2026-11-23 — Ce s-a schimbat in comportament la remedierea auditului 2026-11-22

Deciziile luate pe drum, fiecare cu testul ei (detaliile in
`cercetare/audit-qa-2026-11-22.md`, „Verdicte"):

- **`revizuire --goleste` sterge doar bifele** (revizuit, omis). Textele
  finale, notele si marcajele de deploy raman; nu se combina cu alte actiuni.
  Inainte stergea toata sesiunea, si textele scrise de mana cu ea.
- **O a doua scriere de deploy cere o noua verificare** a bazei (F-A10).
  Rastoarna testul `alta_impartire_permite_o_noua_scriere`, care cerea
  refolosirea garzii: intre doua scrieri baza se poate schimba.
- **Codul de deploy trebuie sa creeze obiectul din plan** (`GM-MOD-015`);
  tip schimbat intre martor si modificata e `GM-MOD-017`, obiect de deployat
  de mana. Un text final gol e `GM-MOD-016`.
- **Sesiune ilizibila**: cli se opreste (`deploy`, `plan`, `export`),
  fereastra o pune deoparte (`.corupt-<marcaj>.dat.bak`) si incepe alta.
- **Erorile proprii ale cli au coduri** `GM-CLI-001..008`; `GM-CLI-009`
  (scriptul de deploy fara obiecte) din etapa 36.
- **Machetele HTML fara diacritice**, ca regula sa fie „nicaieri" si pentru
  ele; poarta se uita acum si la `.html`, la fisierele noi si la orice litera
  cu semn, nu la o lista fixa.
- **Evidentierea**: un bloc modificat aprinde mereu ceva; cand tot ce difera
  e cosmetic (`a,b` / `a, b`), aprinde si cosmeticul (F-M1).

---

## 2026-11-23 — O decizie a omului care cade opreste deploy-ul

**Context.** Auditul independent din 2026-11-23 (N4, N5): o omitere sau un
text final facut pe o versiune care s-a schimbat de atunci (de exemplu un
hotfix in Modificata) disparea tacut: omisul intra inapoi in deploy si
suprascria hotfix-ul cu Martorul, textul final era inlocuit de Martor.
Curatarea sesiunii le si stergea de pe disc la prima salvare.

**Decizie.** Omiterile si textele finale raman in sesiune cat obiectul e in
comparare, chiar daca nu mai sunt valabile; `deploy`, `plan` si garda din
fereastra se opresc cu `GM-MOD-018` si le numesc. Omul decide din nou (omite
din nou, scoate omiterea, refa textul, Reset). Bifele „revizuit" cad ca
inainte: sunt despre ce ai citit, nu despre ce pleaca in baza.

**Alternative.** Avertisment si deploy totusi: tocmai „tacut" era problema,
iar un avertisment intr-un script se pierde. Pastrarea vechii decizii pe
obiectul nou: ar fi aplicat o decizie luata pe alt cod.

---

## 2026-11-24 — `GM-DB-012` ramane la `VerificareFaraServer`; `FaraDreptDefinitie` trece pe `GM-DB-014`

**Context.** Cele doua branch-uri de lucru au mers in paralel de la `4af36b1`
si au folosit amandoua `GM-DB-012`, pentru erori diferite: `clever-cerf`
pentru „verificarea pe server cere o conexiune" (etapa 26), `dreamy-ritchie`
pentru „utilizatorul n-are `VIEW DEFINITION`". La unire, un cod ar fi insemnat
doua lucruri.

**Alternative.** (a) `VerificareFaraServer` se muta pe un cod nou;
(b) `FaraDreptDefinitie` se muta; (c) amandoua se renumeroteaza.

**Motiv.** (b). Regula din `CLAUDE.md` §6 spune ca un cod nu se refoloseste si
nu se renumeroteaza, deci intrebarea e care dintre ele „detine" deja 012. Pe
branch-ul care continua (`clever-cerf`) codul era deja scris in teste, in
`stare.rs` si in `cli`, si fusese raportat lui Mihai ca atare. Cel de pe
dreamy n-a ajuns inca la el. (c) ar fi rupt si mai multe referinte.

**Consecinte.** `GM-DB-013` ramane `VerificareNeconfirmata`; `GM-DB-014` e
`FaraDreptDefinitie`. `GM-DB-012` nu se mai foloseste pentru altceva.

---

## 2026-11-24 — Un obiect dintr-o singura parte **se deschide** in editor (F-A9 bate B4)

**Context.** Tot la unire: `dreamy-ritchie` avea garda B4 („clicul in coloana
pe un obiect fara model nu muta selectia"), iar `clever-cerf` implementase
F-A9 („un obiect doar in Martor se deschide cu Enter, tot codul verde").
Testul lui B4 cadea pe codul lui F-A9.

**Alternative.** (a) B4 castiga: obiectele dintr-o singura parte nu se
deschid; (b) F-A9 castiga, cu garda B4 pastrata pentru obiectele fara niciun
text.

**Motiv.** (b). Grija lui B4 era ca „bifa si «In plan» ar lovi un obiect pe
care ecranul nu-l arata". Cu F-A9 ecranul **il arata**, deci grija dispare.
Garda ramane insa pentru obiectele criptate, care chiar n-au text.

**Consecinte.** Invarianta 4 din `rust/app/CRATE.md` spunea contrariul
codului si a fost corectata. Testul se numeste acum
`in_editor_un_obiect_dintr_o_singura_parte_se_deschide`.

---

## 2026-11-24 — Poarta verifica fixture-ul de referinta, nu il mai regenereaza

**Context.** Pasul „harness de referinta" rula `referinta/genereaza.py` si
`genereaza.mjs`, care **scriu** `rezultate_python.json` si `rezultate_js.json`.
Adica poarta isi rescria singura asteptarea pe care regula 2 o declara
intangibila: o schimbare in motorul de referinta dadea rosu o singura data,
iar a doua rulare era verde pe fixture-ul nou.

**Alternative.** (a) generatoarele primesc un `--verifica`; (b) poarta pune
fixture-ul la loc si compara; (c) pasul se scoate din poarta.

**Motiv.** (b). Nu atinge `referinta/`, care e zona sensibila, si pastreaza si
rostul initial al pasului (harness-ul chiar ruleaza). (a) ar fi cerut
schimbari in doua generatoare, (c) ar fi pierdut verificarea.

**Consecinte.** Cand regenerarea e intentionata, se trece prin
`unelte/regenereaza-fixture.sh`, ca pas propriu, cu motivul aici — adica exact
ce cerea regula 2. Mesajul portii spune asta.

---

## 2026-11-24 — Oprirea intre obiecte nu trece de marginea fisierului: se spune, nu se inventeaza

**Context.** `SET NOEXEC ON` pus de garda dupa un obiect cazut e stins de
`SET NOEXEC OFF` de la capatul fiecarui fisier. In `PerObiect` si `CateN`,
deci, un obiect cazut la mijloc lasa restul fisierelor sa ruleze — fix ce
trebuia sa previna F-D7.

**Alternative.** (a) un marcaj persistent intre fisiere (tabela sau
`SESSION_CONTEXT`) scris de fiecare fisier; (b) se spune in antetul
scripturilor impartite si se cere `sqlcmd -b`.

**Motiv.** (b), deocamdata. (a) cere decizii pe care nu le pot proba fara un
SQL Server: unde se tine marcajul, ce se intampla daca ramane de la o rulare
oprita, si daca `@@ERROR` supravietuieste lui `GO` (proba e in `STARE.md` si
tot nerulata). Un mecanism de oprire care n-a fost vazut oprind e mai rau
decat unul absent si declarat.

**Consecinte.** Scripturile impartite au in antet un `-- ATENTIE` care spune
limita si cere rulare cu oprire la eroare. Dupa proba lui Mihai se poate trece
la (a).

---

## 2026-11-25 — Un bloc reordonat se raporteaza „mutat", nu „sters" plus „adaugat"

**Context.** `TipDiferenta` avea patru feluri: egal, modificat, sters,
adaugat. Reordonarea instructiunilor — refactorul cel mai frecvent — nu intra
in niciunul. Mai rau: harness-ul nou de calitate a aratat ca doua blocuri
inversate ies drept **„2 modificate"** pe 23 din 25 de obiecte reale, adica
„instructiunile astea doua s-au schimbat" despre doua instructiuni neatinse.
Cauza: `SequenceMatcher` (Ratcliff-Obershelp) nu e un LCS exhaustiv, ci
recursiv pe cea mai lunga potrivire, deci un bloc care si-a schimbat locul
peste potrivirea aleasa nu mai e privit niciodata, si imperecherea pe scor il
lua drept pereche a vecinului.

**Alternative.** (a) un singur rand cu text pe amandoua partile, ca la
„modificat"; (b) doua randuri, fiecare cu partea lui, legate prin `mutat_cu`;
(c) nimic nou, doar un semn pe randurile „sters" / „adaugat" existente.

**Motiv.** (b). (a) ar fi spart ordinea pe care se sprijina tot restul —
randurile cu text in dreapta vin in ordinea blocurilor tintei, iar blocul
mutat e prin definitie in alta ordine; `aliniere` si `plasare::plasari` numara
blocurile tintei mergand prin randuri, deci ar fi scris in alt loc decat arata
ecranul. (c) n-ar fi reparat cauza: blocul tot ar fi fost luat de scor drept
pereche a altui bloc.

**Consecinte.** Imperecherea are acum trei straturi, in ordinea increderii:
ancorele lui `SequenceMatcher`, apoi blocurile identice ramase libere (ancore
daca se pot pastra in ordine, mutari daca s-au incrucisat), si abia la urma
scorul. „Mutat" cere text normalizat **identic**: un bloc mutat si schimbat
ramane „sters" plus „adaugat", fiindca altfel motorul ar afirma ceva ce nu poate
sustine. In editor, un bloc mutat pastreaza culoarea blocului fara pereche si
schimba doar vorba din pastila — un al cincilea cod de stare ar cere alta
macheta (CLAUDE.md §10), si vorba o confirma Mihai. Divergenta fata de
motorul JS e in `DIVERGENTE_DELIBERATE` (cazul `reordonare_blocuri`), nu in
fixture.

---

## 2026-11-25 — Comentariile primesc amprenta lor, ca hinturile

**Context.** Normalizarea sterge comentariile, deci doua versiuni care difera
doar intr-un comentariu au acelasi hash, sunt „identice" si nu ajung niciodata
in lista. Decizia era confirmata (2026-11-17), dar consecinta nu se vedea:
campul `clasificare.comentarii` nu se putea aprinde aproape niciodata, iar o
documentatie schimbata intr-o procedura era invizibila.

**Alternative.** (a) normalizarea sa pastreze comentariile — ar face
„modificat" orice reformatare si ar schimba toate scorurile; (b) o amprenta
separata, comparata ca diferenta ascunsa, exact mecanismul de la hinturi
(F-M3); (c) nimic, ramane invizibil.

**Motiv.** (b). Mecanismul exista deja si e probat: verdictul pe **cod** nu se
schimba, scorurile nu se schimba, fixture-ul de referinta nu se atinge, si
obiectul apare in lista cu „difera doar in: comentarii".

**Consecinte.** `gmotion_core::amprenta_comentarii`, comparata in
`diferente_ascunse` langa setari si hinturi. **Un obiect care difera doar
intr-un comentariu intra acum si in planul de deploy** — ca la hinturi. Daca
Mihai nu vrea asta, filtrul se pune in plan, nu in motor. Spatiile din
interiorul comentariului se strang (reindentarea nu conteaza), majusculele nu
(comentariul e text pentru om).

---

## 2026-11-25 — Pozitia unui bloc vine din segmentare, nu din cautare in text

**Context.** `linii_start_blocuri(cod, &[String])` cauta textul fiecarui bloc
inapoi in textul original. Blocurile unite (`UNION`, ciclu de cursor) nu sunt
subsir al originalului — liniile goale dintre parti se pierd — deci cautarea
dadea `None` si ramura de rezerva punea linia blocului **precedent**: 8 din
109 obiecte reale aveau un bloc asezat pe linia gresita, iar „Aplica" scria
peste alte linii (B-1, CRITIC). Reparatia de atunci a adaugat o a doua
cautare, linie cu linie.

**Alternative.** (a) a treia cautare, mai isteata; (b) segmentarea intoarce
si pozitiile, pe care oricum le stie cand taie.

**Motiv.** (b). Din texte **nu se poate** afla pozitia — de aia ghicea. Un
bloc e acum exact liniile lui din original (`Bloc::linii`, invarianta 4e),
deci pozitia e corecta prin constructie, nu prin potrivire.

**Consecinte.** API public schimbat: `segmenteaza` / `Bloc` / `Segmentare` /
`linii_start`, iar `linii_start_blocuri` si `cauta_pe_linii` au disparut. A
disparut si `aliniere::harta_linii`, care reconstruia a doua oara aceeasi
harta. `diff::compara` intoarce blocurile cu pozitii, deci o aliniere nu mai
segmenteaza de patru ori acelasi text: `aliniaza` a scazut de la 195 la 149 ms
pe corpus.

---

## 2026-11-25 — Masura calitatii alinierii, inainte de orice atins de prag

**Context.** Toate testele motorului apara **stabilitatea**: conformitatea
spune ca rezultatul nu s-a schimbat fata de motorul JS, invariantele ca nu se
pierde cod, garda de cost ca nu devine lent. Niciunul nu spune ca imperecherea
e **corecta**. Pragurile (44, 40, 55, 8, 40, 70, 80) sunt mostenite din v3.4
si nu se pot atinge fara un numar: n-ai cum sa arati ca o schimbare e o
imbunatatire.

**Alternative.** (a) un corpus adnotat de mana cu alinierea „corecta"; (b)
mutatii cunoscute aplicate obiectelor reale, si se cere motorului sa raporteze
exact mutatia.

**Motiv.** (b). (a) cere munca de adnotare care se invecheste la fiecare
schimbare de segmentare, si adnotarea ar fi facuta de acelasi cap care a scris
codul. La (b) raspunsul corect vine din **mutatie**, nu din judecata: daca
sterg un bloc, motorul trebuie sa spuna „1 sters", nimic altceva.

**Consecinte.** `rust/core/tests/calitate.rs`, cu plafon de jos pe rata de
recuperare, per mutatie. A prins imediat defectul reparat mai sus (doua
blocuri inversate ieseau „2 modificate"). Plafoanele nu sunt 100 si nu se
pretinde ca ar trebui: segmentarea e euristica, si pe cateva obiecte o
stergere muta granita blocului vecin. Rostul plafonului e sa prinda
**scaderea**.

---

## 2026-11-25 — Garzile de cost ale motorului, pe numere, nu pe timp

**Context.** O instructiune care nu se termina niciodata (`MERGE` fara `;`
final, `UPDATE` al carui `SET` nu vine) facea doua rele deodata: segmentarea
renormaliza instructiunea intreaga la fiecare linie, deci patratic (7,0 s pe
4.000 de linii), si obiectul intreg devenea un singur bloc, deci diff-ul nu
mai avea nicio valoare. Iar `plasare::plasari` tot n-avea plafonul cerut de
B-5.

**Alternative.** Pentru cost: (a) plafon pe timp; (b) plafon pe un numar
deterministic.

**Motiv.** (b), ca in restul fisierului `tests/cost.rs`: un test pe timpi
trece azi si cade aleator peste o luna. `Segmentare::normalizari` si
`RaportPlasare::comparatii` exista ca sa poata fi plafonate.

**Consecinte.** Starea instructiunii curente se tine incremental
(`StareInstructiune`), cu oracolul vechi pastrat in teste ca referinta de
echivalenta; plus un plafon de 500 de linii peste care instructiunea se
declara terminata cu forta, raportat prin `instructiuni_retezate` (invarianta
4d, exceptie deliberata la 4c). `UPDATE` fara `SET` pe 4.000 de linii: 7.020
ms -> 9,2 ms. `plasari` are plafon de 200.000 de comparatii, cu
`RaportPlasare::degradate`. Amandoua plafoanele au fost vazute **cazand**.
Nota: plafonul singur ar fi marginit costul, iar starea incrementala singura
l-ar fi facut liniar — amandoua sunt necesare, si de aia proba trebuie sa
strice amandoua ca sa vada testul rosu.

---

## 2026-11-25 — Scorul spune cat seamana; „schimbat" spune cat s-a schimbat

**Context.** `scor_similaritate` e Ratcliff-Obershelp pe tot obiectul: o
instructiune schimbata din patruzeci da ~98, orice ar fi schimbat in ea. Pe un
obiect reordonat, scorul spunea „78% similar" despre un text **neatins**.

**Alternative.** (a) se inlocuieste scorul; (b) un camp nou, langa el.

**Motiv.** (b). Scorul e in fixture-ul de referinta, in CSV, in filtrele
listei si in capul lui Mihai; inlocuit, ar fi schimbat in liniste ce vede
utilizatorul. `Masura::schimbat` e un numar nou, descompus pe feluri de bloc,
deci nu trebuie crezut pe cuvant.

**Consecinte.** `gmotion_core::masoara` / `rezumat_si_masura_rapide`,
`Rand::schimbat` in modul, coloanele `SCHIMBAT` si `NOTE` la
`gmotion compara --detalii`, si in `--json`. Un bloc mutat se socoteste
**neschimbat** la `schimbat` (textul e acelasi), si se vede in `mutate`. In
fereastra nu exista coloana noua: o coloana cere macheta, deci o decide Mihai.

---

## 2026-11-25 — Poarta nu se mai crede pe cuvant pe Windows

**Context.** Prima rulare a portii pe masina lui Mihai, dupa o clona noua.
Trei lucruri pe care containerul de dezvoltare nu putea vedea: (1)
`verifica.bat` rula generatoarele de referinta direct, deci **rescria**
fixture-ul pe care regula 2 il declara intangibil — iar `verifica.sh` fusese
reparat pe 2026-11-23 si cel de Windows rama in urma; (2) doua teste de `cli`
citeau fisierul de sesiune cu `read_to_string`, dar pe Windows e criptat cu
DPAPI; (3) clippy 1.100 are doua lint-uri pe care clippy 1.97 din container
nu le are.

**Alternative pentru fixture.** (a) `.bat` compara, ca `.sh`; (b) `.bat`
cheama `verifica.sh` prin Git Bash si nu mai exista a doua poarta.

**Motiv.** (a) acum, fiindca (b) ar face poarta de pe Windows sa depinda de
Git Bash instalat, exact ce nota „paritatea portii pe `cmd`" evita. Dar (b)
rama candidatul corect: doua porti sunt doua pareri, adica bug-ul v3.4 in
unelte. Pana atunci, o schimbare in pasii comuni se face in amandoua.

**Si o cauza pe care n-o banuiam.** Fixture-ul ieseai „schimbat" fara ca
motorul JS sa difere: `core.autocrlf` il scria cu CRLF la checkout,
generatorul cu LF, iar `git diff` nu arata nimic fiindca normalizeaza. De aici
`.gitattributes`, cu `referinta/` si `mostenire/` marcate `-text`. Fara el,
orice comparatie octet cu octet pe Windows e rosie pe veci, deci urmatoarea
reactie ar fi fost sa se regenereze fixture-ul „ca sa treaca poarta" — chiar
mecanismul din regula 2.

**Consecinte.** Capcanele din `STARE.md`: poarta de aici nu e poarta lui
Mihai (versiune de clippy, tinte lipsa), fixture-urile nu trec prin autocrlf,
un test nu citeste sesiunea ca text.

---

## 2026-11-25 — O singura fereastra; ecranele sunt in ea, generate de `build.rs`

**Context.** Fiecare ecran (conectare, lista, editor, deploy) era o fereastra
Slint separata; trecerea dintre ele arata una si o ascundea pe cealalta.
Pe Windows asta se vedea ca o fereastra care se inchide si se redeschide,
uneori pe alt monitor sau in alt loc (proba lui Mihai, 2026-11-25).

**Alternative.** (a) Ferestre separate, cu geometria copiata mai atent si
animatiile DWM oprite: tot doua ferestre, tot bara de activitati care clipeste.
(b) O fereastra cu ecranele ca elemente, si toate proprietatile ecranelor
mutate in globaluri: sute de randuri rescrise de mana in `.slint` si Rust.
(c) O fereastra `Aplicatie` generata: `build.rs` citeste declaratiile publice
de pe radacina fiecarui ecran si le leaga in shell (`lista-x <=> lista.x`),
plus cate un tip Rust per ecran (`FereastraLista`, ...) cu aceleasi metode
ca inainte.

**Motiv.** (c). Codul existent (5000+ randuri care cheama `set_*` / `on_*`
pe ecrane) ramane neatins; ecranele raman in fisierele lor, deci depanarea
ramane tintita pe ecran. Generatorul are teste (`build_shell.rs`, inclus si
in testele lui `lib.rs`).

**Consecinte.** Un ecran nu mai are `title` sau fonturi implicite (sunt ale
shell-ului); expune `titlu`. Un ecran care vrea alt focus la intrare decat
`forward-focus` declara `public function intra()`. Tema si limba sunt
globaluri comune, puse o data.

---

## 2026-11-25 — Fara scara proprie peste marirea sistemului

**Context.** Etapa 17 punea pe conectare o scara (`min(latime/1440,
inaltime/900)`) trimitand ferestrei un `ScaleFactorChanged` facut de noi. Pe
Windows, la mutarea intre monitoare cu alta marire, sistemul si scara noastra
isi schimbau factorul unul altuia; aplicatia a inghetat si Windows a omorat-o
(-805306369 = proces care nu raspunde).

**Alternative.** (a) O garda de reintrare pe scara; (b) scara facuta in
`.slint` (un multiplicator pe toate dimensiunile); (c) doar marirea sistemului.

**Motiv.** (c), varianta conservatoare: nimic din aplicatie nu mai schimba
factorul de scala. (b) ar insemna atins fiecare dimensiune din patru ecrane.

**Consecinte.** Pe un monitor mare la 100%, conectarea arata la marimea ei
de 1440x900, centrata (corpul era deja limitat la 1760 px). Testul
`schimbarea_de_marire_intre_monitoare_nu_intra_in_bucla` cere ca factorul sa
ramana al sistemului.

---

## 2026-11-25 — Pozitia la pornire prin Win32 direct, fara dependinta noua

**Context.** Fereastra pornea unde voia sistemul, la 1440x900 logici: pe un
laptop la 150% iesea din ecran (captura 1 din proba).

**Alternative.** (a) `windows-sys`; (b) API-ul `unstable-winit-030` din
Slint, legat de versiunea exacta; (c) patru functii `user32` / `shcore`
declarate de mana, ca DPAPI din `platforma`.

**Motiv.** (c): zero dependinte noi, totul intr-un fisier
(`app/src/monitor.rs`), iar decizia (unde, cat de mare) e o functie pura,
testata pe Linux. Locul se tine in configurare la inchidere si se reia doar
daca monitorul lui mai exista.

---

## 2026-11-25 — Alegerile facute fara intrebare la remedierile din proba lui Mihai

Cererea spunea sa nu se intrebe, ci sa se aleaga varianta conservatoare si sa
se noteze aici. Pe scurt, fiecare:

- **Lista porneste pe Modificate, Similar crescator** doar la o comparare noua;
  o recomparare isi pastreaza filtrele (`preia_vederea`), ca sa nu piarda ce a
  ales omul. Offline (doua texte lipite) porneste pe tot: un singur obiect
  identic ar fi lasat lista goala.
- **Coloana „Linii" s-a scos**; in locul ei, butonul „Deschide" pe rand,
  mereu vizibil. Dublul clic **nu** mai deschide obiectul in lista (in coloana
  editorului si pe taburi ramane, acolo fixeaza un tab).
- **Tipul prescurtat** e codul din `sys.objects` (`P`, `V`, `FN`, `IF`, `TF`,
  `TR`), cu exceptia tabelei: `TB`, nu `U`. Numele intreg e in sfat.
- **Impactul** e desenat ca trei bare (1 verde, 2 chihlimbar, 3 rosii);
  **deploy-ul** ca semn: cerc gol (neintrodus), cerc plin (in plan), bifa
  (trimis), punct in cerc (versiune noua), linie (omis), cerc taiat (Extra).
  Cuvantul si ce inseamna, in sfat.
- **Sfatul la hover** apare dupa 450 ms si pleaca singur dupa 7 s, la
  schimbarea ecranului si cand mouse-ul pleaca. Unul pe fereastra.
- **„Foloseste" / „Folosit de"** sunt text selectabil (Ctrl+C), toate numele;
  un clic nu mai deschide nimic. Comanda `SelecteazaDependenta` ramane in
  `rutare` (testata, accesibila din cod), doar fara buton.
- **Previzualizarea din panou** arata doar blocurile diferite, fara linii de
  context, la 11 px, rupte pe latimea panoului; partea de sus a panoului se
  deruleaza pe ecrane scunde, ca diferentele sa aiba mereu ~200 px.
- **Rezumatul de linii** numara pe linii (nu pe instructiuni), pe aceeasi
  aliniere ca editorul: adaugate, sterse, modificate (puse fata in fata, cu
  text diferit), mutate (o data, din Martor).
- **„Adu bazele de date"** e un buton explicit si pe instantaneu; „Testeaza"
  doar testeaza. Lista goala nu mai incarca nimic la clic.
- **Pe conectare se vede o singura sesiune**: a perechii alese, altfel a
  martorului ales, altfel cea mai noua; restul in tabul Sesiuni (legatura).
- **Cat ruleaza compararea**, restul ecranului e acoperit (nici tabul
  Sesiuni, nici setarile, nici tastele, in afara de Esc = Opreste).
- **Jurnalul din fereastra** arata doar tintele `gmotion`, fara campurile cu
  server, baza, utilizator, cai si argumentele actiunilor, si fara zgomotul
  fiecarui clic; fisierul de jurnal ramane complet. Avertismentul de
  certificat: o data pe sesiune; cel al lui `tiberius` (acelasi lucru, la
  fiecare conexiune) nu mai trece de filtru (`tiberius=error`).
- **Fundalul din harta**: instantaneul hartii, estompat, la 30% (intunecat) /
  22% (luminos), sub lista si sub editor. Pe putine obiecte abia se vede —
  harta insasi e mica atunci.
- **Panoul de detalii nu se anima la deschidere**: latimea lui reface
  rupturile liniilor din previzualizare, iar o animatie le-ar reface la
  fiecare cadru. Tranzitiile sunt intre ecrane (opacitate, 180 ms), pe
  sfaturi, pe randuri si pe bara de progres.
- **Python-xlib** s-a folosit doar in sesiune, ca sa se conduca aplicatia sub
  Xvfb pentru capturi; nu e dependinta a proiectului.

---

## 2026-11-25 — Nimic de ordinul listei pe firul ferestrei; dependentele pe firul compararii

**Context.** Ceasul de garda (adaugat in aceeasi zi) a prins, la prima proba
a lui Mihai pe 11.938 de obiecte, doua inghetari de peste 2 s dupa
comparare. Masurat local pe 12.000 de obiecte (`masura_ui`): sosirea
detaliilor tinea firul 7,6 s (fiecare detaliu reconstruia indexul peste toata
lista: O(n²)), iar primirea compararii 0,7 s (dependentele, plus o cautare
liniara in randuri pentru fiecare obiect identic).

**Alternative.** (a) Toate trei pe fire separate; (b) reparate pe loc:
detaliile intr-un singur lot pe bataie, cautarea printr-un set, dependentele
calculate pe firul compararii (care exista deja) si trimise cu rezultatul.

**Motiv.** (b): aceeasi logica, aceleasi rezultate (test de echivalenta),
fara un fir nou de sincronizat. Firul ferestrei sta acum ~70 ms o data la
deschiderea listei si sub 10 ms pe bataie cat sosesc detaliile.

**Completare, aceeasi zi.** A doua proba a lui Mihai: bifa „Revizuit" tinea
firul 2,4 s. Salvarea sesiunii preia starea tuturor randurilor, iar fiecare
rand cauta in toata lista si o resorta (`pune_stare_cheie`): 3,4 s la 12.000
de obiecte. Acum pe lot (`pune_stari_multe`), ~10 ms. Tot aici, `plan` cauta
liniar in obiectele din plan pentru fiecare rand (cu „Toate in plan", 144 de
milioane de comparatii); acum printr-un set. `masura_ui` acopera si bifa si
„Toate in plan".

---

## 2026-11-25 — Before / After in loc de Martor / Modificata

**Context.** A doua proba a lui Mihai: „Witness e un Before, Modified e un
After. Ideea e sa urmaresc un deploy, sa vad ce modificari s-au adus extra."
Explicatiile vechi („de unde vine codul bun" / „unde ajunge") induceau in
eroare.

**Alternative.** (a) „Inainte" / „Dupa" in romana si „Before" / „After" in
engleza; (b) „Before" / „After" in ambele limbi, ca nume proprii ale celor
doua parti.

**Motiv.** (b), cum a cerut: etichete scurte, aceleasi pe ecran si in ce
spune omul despre ele. Explicatia la hover pe orice eticheta de rol
(`sfat_before` / `sfat_after`). Regula din `CLAUDE.md` schimbata odata.
`cli` isi pastreaza deocamdata textele (alt registru, teste pe binar).

---

## 2026-11-25 — Alegerile facute fara intrebare la runda 2

Cererea spunea sa nu se intrebe; varianta conservatoare, aici pe scurt:

- **„Ecranul asta il vreau mereu pornit"** (captura 7, conturul rosu era pe
  panoul de detalii): panoul de detalii e mereu deschis cand e ceva selectat;
  X-ul, Esc si al doilea clic nu-l mai inchid. Lista ramane ecranul de dupa
  comparare, ca pana acum.
- **„Nu vreau sa mearga sa modifici acele campuri din lista"** (captura 3,
  bifa Revizuit): bifa si semnul de deploy din lista doar se afiseaza; clicul
  pe ele selecteaza randul. Se schimba din panou, din editor sau cu Ctrl+R /
  Ctrl+I, ca pana acum.
- **Impactul**: cerc verde (scazut), triunghi chihlimbar cu „!" (mediu),
  octogon rosu cu „!" (ridicat) — forma si culoarea cresc impreuna, ca la
  indicatoarele de risc; legenda la hover pe capul coloanei. Deploy-ul isi
  pastreaza semnele (cerc gol / plin / bifa / punct / linie / cerc taiat), cu
  legenda pe capul coloanei la fel; si Revizuit (bifa / punct).
- **„Reset filter"**: aceeasi vedere ca la o comparare noua (Modificate,
  Similar crescator, fara alte filtre), cu o selectie.
- **Panoul de detalii**: un rand de nume, un rand de context (tip ·
  similaritate · linii), trei pastile mici (stare, impact cu motivele la
  hover, deploy), butoanele, doua file pentru dependente (cinci randuri,
  derulare si bara proprii, numele rupte, nu taiate), nota pe un rand; codul
  ia restul. Codul previzualizarii la 12 px (intreg la 100/125/150%).
- **Editorul**: wrap pornit implicit (nu se tine minte intre porniri); textul
  editabil intr-o singura randare (campul nu-si mai deseneaza glifele peste
  randurile colorate, cursorul il desenam noi); editorul ramane la 12,5 px, ca
  sa nu se mute pasul liniilor de care depind suprapunerea si wrap-ul.
- **„Liniile rosii"** erau un bug: bara groasa a diferentei curente se desena
  si pe liniile ei deja identice (bloc aplicat), in rosu, culoarea implicita.
  Acum culoarea blocului sau accentul, cu sfat si intrare in legenda.
- **Blocul pus altundeva**: o banda chihlimbar sub cod spune ce bloc e pus in
  alt loc decat cel sugerat, de ce apar golurile hasurate si ca Ctrl+Z il ia
  inapoi. Alinierea insasi nu s-a schimbat (e a motorului).
- **Mesajele editorului** (verificarea pe server, structura, plasarea) stau
  intr-o banda proprie pe toata latimea, sub zona codului: harta din dreapta
  si legaturile nu mai trec pe sub ele.
- **Butonul ×** e o componenta comuna (`ButonInchide`): cruce desenata, nu
  glifa „×" (alt font pe Windows, mai jos, taiata de chenar).
- **Fundalul hartii** se face din toata compararea (nu din ce trece de
  filtre), la jumatate de rezolutie, opac si `pixelated`. Arata la fel
  (estompat), costa mult mai putin.

---

## 2026-11-25 — Fluiditatea: masurat, apoi reparat

**Context.** „Ecranele nu se simt fluide la scroll rapid" si
`redesenare lenta ms=137` pe un clic, la 11.938 de obiecte.

**Masura.** `masura_ui` extins: lista randata in pixeli la 1920x1080
(software-renderer, ca pe Windows), derulata cu rotita lent si rapid;
instantaneul de 12.000 din `unelte/genereaza-mare.py`. Container Linux,
profilul `proba`:

| | inainte | dupa |
|---|---|---|
| cadru de derulare, lent (medie / max) | 12,7 / 13,0 ms | 6,3 / 10,8 ms |
| cadru de derulare, rapid (medie / max) | 13,3 / 13,4 ms | 6,1 / 6,6 ms |
| redesenarea dupa bifa Revizuit, toata lista | 15-19 ms | 1 ms |
| planul de deploy cu toate (6.558 de pasi) | 1.148 ms | 34-42 ms |
| schimbarea filtrului pe toata lista | 47-60 ms | 11 ms |
| salvarea sesiunii | la fiecare clic | o data, dupa 1,2 s de liniste |

Cauzele: fundalul hartii (imagine cu transparenta scalata pe tot ecranul) era
~9 din cei ~13 ms ai unui cadru; bifa refacea toate randurile; planul cauta
fara majuscule parcurgand toata baza pentru fiecare obiect absent; fundalul se
refacea la fiecare filtru, citind 28.000 de randuri Slint de doua ori.

In aplicatia adevarata, sub Xvfb, cu monitorul de cadre (`--fps`), pe 12.000:
derularea rapida a listei 132-151 cadre/s, cel mai lung cadru 10-19 ms; a
arborelui din editor 130-150 cadre/s, cel mai lung 13-15 ms; nicio linie
„redesenare lenta" / „comanda lenta" in tot fluxul.

**Monitorul de cadre.** `set_rendering_notifier` intoarce `Unsupported` pe
software-renderer cu winit. Monitorul tine deci fereastra in desenare
continua cat e aprins (`animation-tick()`) si masoara intervalul dintre
cadre; ascuns, nu costa nimic. Alternativa (Slint `SLINT_DEBUG_PERFORMANCE`)
numara doar cadrele, fara durata lor.

---

## 2026-11-25 — Etapa 33: monitorul de cadre, taburile, pozitia, salvarea

**Monitorul de cadre din winit, nu din `animation-tick()`.** Monitorul vechi
tinea fereastra in desenare continua (~70 cadre/s in repaus, tot jurnalul lui
Mihai din 15:32 era al lui). Acum: filtrul de evenimente winit al ferestrei
(`on_winit_window_event`) vede fiecare eveniment si fiecare
`RedrawRequested`; durata unui cadru = lucrul evenimentelor de la cadrul
dinainte + desenarea. Cere functia `unstable-winit-030` a lui `slint` (nu o
dependinta noua: e acelasi crate, cu `winit` re-exportat), deci versiunea e
fixata `~1.19` in `app`. Alternative cantarite: `set_rendering_notifier`
(`Unsupported` pe software-renderer cu winit), alt renderer (femtovg / skia:
OpenGL / GPU pe masina lui Mihai, risc mai mare decat masura), o platforma
proprie peste winit (mult cod pentru o masuratoare). Raportul: cadre, p99,
cate peste 16,7 ms, maxim, o data pe secunda si doar daca s-a desenat ceva;
cadrul provocat de textul monitorului nu se numara.

**Object Explorer: un clic doar alege.** „Deschide" (tabul curent, ca pana
acum) si „+ Tab nou" stau pe randul ales / de sub mouse; dublu clic = tab
nou. Varianta conservatoare fata de „clic = deschide in previzualizare", care
pierdea tabul deschis din greseala. In lista: „+" langa „Deschide" (primul
care cedeaza locul pe ecrane inguste) si „+ Tab nou" in panou. „Tab nou" nu
mai trece prin previzualizare (`Comanda::DeschideInTabNou`), deci nu o mai
inlocuieste. Sesiunea tine si `taburi_previzualizare`, `taburi_activ`; o
sesiune veche (doar `taburi`) se citeste ca inainte.

**Pozitia in side-by-side.** Randurile refacute pe acelasi obiect
(transpunere, Aplica, Anuleaza, Plaseaza, wrap) pastreaza derularea
verticala (`derulare-y`, legata de `content-y`); diferenta curenta se
marcheaza fara derulare. Alt obiect porneste ca inainte, de la diferenta lui.

**Salvarea pe alt fir.** Cea amanata (1,2 s) citeste, uneste si scrie pe alt
fir (`Stare::salveaza_in_fundal`); cele explicite (deconectare, scripturi
scrise, inchidere) raman pe loc si asteapta una in curs. Rezultatul se uneste
in trei cai cu ce s-a schimbat intre timp in fereastra. Cauza cadrelor de
27-45 ms nu era scrierea, ci `preia_starea` chemat la fiecare salvare, care
arunca modelul editorului: acum doar cand discul aduce ceva nou (marcaje din
`cli`).

**Redesenarea pe ecranul editorului** nu mai reface ecranul listei (randuri,
previzualizare, panou de detalii) si nici toata coloana din stanga: amprente
pe rand si pe arbore, ca la lista. In container, pe 12.000: Rust-ul unui clic
in editor 15-25 ms -> 2-4 ms. Ramane desenarea editorului (software-renderer,
1920x1080): ~12 ms o pictare completa, ~22 ms la schimbarea obiectului; sub
16,7 ms cere alt renderer sau mai putine elemente pe rand. Se decide cu
cifrele monitorului de pe Windows.

**Cifre**, container Linux, profilul `proba`, instantaneul de 12.000
(`genereaza-mare.py`), aplicatia sub Xvfb la 1920x1080 cu acelasi flux
(Deschide, 5 obiecte din Object Explorer, tab nou, taburi), apoi `masura_ui`
fara fereastra:

| | inainte (`da2f02a`) | dupa |
|---|---|---|
| cadre in repaus, cu `--fps` | continuu (~70-130/s) | 0 in 31 s |
| Rust-ul unui clic in Object Explorer (`redesenare ms`) | 15-25 ms | 3-7 ms |
| din care coloana din stanga | 9-16 ms | 0,6-1,6 ms |
| din care ecranul listei, invizibil | 2-8 ms | 0 |
| `masura_ui`: Rust la schimbarea obiectului / tab / Ctrl+W | — | 2-4 ms |
| `masura_ui`: desenarea editorului, aceeasi schimbare | — | 21-27 ms |
| `masura_ui`: o pictare completa fara schimbari | — | 12-15 ms |
| `comuta_wrap` la pornire | 2 (+1 la redimensionare) | 0 |
| `WARN redesenare lenta` in flux | 0 aici, 3 la Mihai | 0 |

Pe masina lui Mihai, `redesenare lenta ms=119-121` era in proportie aceeasi
parte de Rust (coloana pe 28.405 de randuri + ecranul listei).

**`comuta_wrap` la pornire** era `changed coloane-wrap` (latimea panoului la
aranjare / maximizare), scris in jurnal ca actiune si cu randurile refacute de
fiecare data. Acum `latime-wrap-schimbata`: nu e actiune, se grupeaza la
120 ms si reface doar cu editorul pe ecran.

**Citirea mai lenta** (15:36: Before 14,0 s / After 10,3 s; 13:29: 9,3 / 6,5
s): intre build-ul de la 13:29 (`60ef8d9`) si `da2f02a` codul de citire e
neschimbat (`rust/db` neatins; in `app` doar numele etapelor). Cauza e la
server (cache rece, incarcare, cele doua citiri paralele pe aceeasi
instanta). Proba: doua comparari la rand; a doua, cu cache-ul cald, trebuie
sa revina la ~9 / ~6 s.

**Serverele gasite**: lista se filtreaza dupa textul din camp (fara
majuscule); campul gol sau exact un server gasit le arata pe toate (dupa
alegere poti alege altul); cel mult 5 randuri, cu derulare.

---

## 2026-11-25 — Alinierea: fara ancore pe `END`, antetele mereu pereche

**Context.** Proba lui Mihai (seara): pe BO_Reconcile, side-by-side arata
tot ce era in After doar in dreapta si tot ce era in Before doar in stanga,
cu goluri in fata fiecaruia — chiar si pe instructiuni identice (`set
@SessionId = newid()`, `select * from #BOSyncMaster`). Pe EUTransactionType
(vedere in Before, tabel in After) cele doua blocuri stateau unul sub altul.

**Cauza.** `SequenceMatcher` (ca `difflib` din v3.4) ia, intre potrivirile de
aceeasi lungime, pe cea mai din stanga. `END` are bloc propriu (2026-11-21),
deci `END`-ul unui `IF` din Before se lega de `END`-ul final din After si
taia obiectul in doua. Verificat: motorul Python din `mostenire/` aliniaza
identic, deci defectul e mostenit, nu al portului. Apoi, imperecherea
blocurilor identice era lacoma peste goluri: un `END` din mijloc lua singurul
`END` al tintei, iar cel final ramanea „sters".

**Decizia.** (1) Un bloc banal (doar `BEGIN`, `END`, `AS`, `GO`, `ELSE`,
`RETURN`, `TRY`, `CATCH`, `TRAN`, `COMMIT`...) nu e ancora in primul strat;
se imperecheaza in stratul 2, in golul lui, de la capat (ultimul cu ultimul).
(2) Blocurile identice se imperecheaza intai in acelasi gol, abia apoi peste
goluri (mutari). (3) Antetul obiectului (primul `CREATE` / `ALTER` din
fiecare text) e perechea antetului, oricat de diferit: stau alaturi, iar
„Aplica" inlocuieste antetul cu antetul. Alternative cantarite: patience diff
(ancore doar pe blocuri unice in ambele parti) — schimba alinierea pe tot
corpusul, nu doar unde e defectul; mutarea blocurilor alaturi doar in editor
— un rand ar fi apartinut la doua blocuri, iar „Aplica" si tragerea lucreaza
pe blocul randului. Paritatea cu v3.4 (`paritate.py`, `conformitate.rs`,
`calitate.rs`) nu s-a schimbat: nicio divergenta noua pe cazurile existente,
deci fixture-ul nu s-a regenerat. Cele doua obiecte reale au intrat ca
fixture in `rust/core/tests/date/`.

---

## 2026-11-25 — Cadrele de pe Windows: ce e Rust, ce e desenare, `--gpu`

**Masurat** (`masura_ui`, 1920x1080, randat in pixeli, 12.000 de obiecte):
Rust-ul e 3-8 ms pe orice actiune; desenarea face restul — editorul 24-27 ms
la orice schimbare de obiect / tab / Aplica (o pictare completa fara nicio
schimbare: ~14 ms), lista 11-24 ms. Pe masina lui Mihai desenarea e de 2-3
ori mai lenta decat aici, de unde cele 66-106 ms la `alege_randul` /
deschidere. `callgrind` pe desenarea editorului: ~2/3 text (modelarea cu
parley si rasterizarea glifelor), restul dreptunghiuri. Unirea bucatilor de
aceeasi culoare castiga 1-2 ms — o pastram, dar nu e solutia.

**Decizia.** Cu desenarea software, un editor plin de text la 1920x1080 nu
coboara sub 16,7 ms pe Windows. Se adauga desenarea pe placa video ca
**optiune**: `--gpu` / `GMOTION_GPU=1` (functia `renderer-femtovg` a lui
`slint`, nu un crate nou ales de noi; aduce `femtovg` si `glutin`). Implicitul
ramane software, fiindca merge si pe RDP fara placa video (decizia din
etapa 1); daca OpenGL nu porneste, aplicatia scrie in jurnal si deseneaza
software. Alternative cantarite: `renderer-skia` (mai greu de compilat pe
Windows, cere C++), `vello` (wgpu, prea nou), un editor cu mai putine elemente
pe rand (castig estimat sub 30%, nu de 5 ori). Daca pe masina lui Mihai
`--gpu` da cadre sub 16,7 ms, se discuta daca devine implicit cand exista
placa video.

**Si, in aceeasi trecere:** cat ruleaza compararea, bataia ceasului (8 pe
secunda) nu mai reface tot ecranul de conectare (listele de baze, jurnalul,
ajutorul, „Despre"), ci doar progresul: cadrele de ~26 ms din timpul
compararii erau ale ei. Jurnalul si etapele se pun pe loc, nu ca model nou.

---

## 2026-11-26 — Comentariile: ale instructiunii lipite de ele, perechi, la locul lor

**Context.** Stock_StockProcessDispatchAfterProcess_UpdateItemCost (Mihai):
„codul nu este impartit cum trebuie pe blocuri". Blocurile motorului erau
corecte; comentariile nu: (1) `-- detail --` / `-- header --` identice
dintr-un bloc modificat ieseau o data doar in stanga si o data doar in
dreapta; (2) `/* Situatia de lucrari interna */`, deasupra unui `UPDATE`
doar din Before, era un bloc doar de comentariu, aruncat, deci umplutura
aratata ca neschimbata — iar „Aplica" aducea `UPDATE`-ul fara el; (3) liniile
de umplutura dintre blocuri se puneau alaturi dupa pozitie.

**Decizia.** (1) In `perechi_linii`, o linie ignorata (comentariu, linie
goala) din dreapta isi ia geamanul din stanga de pe locul unde ar ajunge.
(2) In segmentare, comentariile lipite de o instructiune (fara linie goala
intre ele) intra in blocul ei — un comentariu dupa o linie goala si inainte
de una ramane umplutura, iar antetul obiectului ramane cum era. (3) Umplutura
se aliniaza cu `SequenceMatcher` pe liniile fara spatii la capete. Paritatea
(`conformitate.rs`, `paritate.py`, `calitate.rs`) nu s-a schimbat pe cazurile
existente; obiectul e fixture in `rust/core/tests/date/`.

---

## 2026-11-27 — Fundalul: undele si sigla, in locul hartii estompate

**Context.** Mihai nu voia harta estompata sub lista. Au fost probate doua
seturi de fundaluri procedurale (discrete, apoi mai vizibile), toate respinse,
apoi o imagine adusa de el: panglici de fire subtiri, de la portocaliu la
turcoaz, particule, si sigla „g•motion" in mijloc. Cererea: sa fie pe fundal,
sa nu blocheze vizual, zona de sus (antet, stari, filtre) neutra si delimitata.

**Decizia.** Fundalul listei si al editorului e o imagine fixa, generata o
data de `cercetare/fundal-unde/genereaza.py` (determinist) la 1920x900, cate
una pe tema, **stinsa** (undele la ~45-55%, sigla la 16-22%), opaca si amestecata
deja cu culoarea de fundal a temei. Se deseneaza la marimea ei, centrata si
taiata (`image-fit: preserve`), deci fara scalare si fara amestec la cadru —
mai ieftin decat harta (scalata `pixelated`). Marginile se topesc in fundal:
pe un ecran mai mare decat imaginea nu se vede cusatura (testul
`fundalul_cu_unde_se_decodeaza_si_se_topeste_in_tema`). Harta estompata
(`incarca_fundal_harta`, `harta::{instantaneu_estompat, amesteca_pe_fundal}`)
a iesit cu totul.

**Alternative cantarite.** (a) Undele generate in Rust, la rularea
aplicatiei, la marimea ferestrei: o rasterizare de fire subtiri si a siglei
(font) in `fereastra`, mult cod pentru un decor, si refacere la fiecare
redimensionare. (b) `@image-url` in `.slint`: fara dependinta, dar Slint
include imaginea **decodata** in binar pentru software-renderer (~5 MB pe
tema, fata de ~400 KB PNG). (c) Imagine mica, scalata cu netezire: firele
subtiri se rup sau costa la fiecare cadru.

**Dependinta.** `image` (doar `png`) trece din dev-dependencies in
dependencies la `fereastra`: decodeaza cele doua PNG-uri incluse. Era deja
compilata in spatiul de lucru (capturile), deci nu aduce cod nou in arbore.

**Pastrat pentru mai tarziu.** Ecranul de pornire cu animatia (undele se
deseneaza, apare sigla, apoi se stinge spre aplicatie) — proba in
`cercetare/fundal-unde/pornire.gif` si cadrul plin `pornire-1366x768.png`.
Mihai il pune intr-o alta sesiune; aici nu s-a facut nimic din el.

**A doua trecere, aceeasi zi.** „Arata putin cam sintetic": firele erau
linii PIL suprapuse (zimti, moire), particulele puncte egale, petele discuri
plate. Acum firele se deseneaza cu antialiere (puncte dese pe o grila de 3x3
ori mai fina) si se aduna ca lumina, cu luminozitate proprie pe fir si de-a
lungul lui; lumina difuza (bloom) pe trei raze si o curba moale in loc de
taiere; particule de marimi diferite, o parte defocalizate; sigla mai stinsa,
cu un halou slab. Generatorul nu mai cere decat numpy si Pillow.


---

## 2026-11-27 — Fara fundal decorativ: zone delimitate, cu margini si umbre

**Context.** Dupa harta estompata, doua seturi procedurale, undele cu sigla
(si varianta „mai naturala"), variante plate 2D si abstracte minimaliste,
Mihai: „renunt la orice ramane fundal, fa doar niste margini cu umbre si
delimitare per zona, ecrane".

**Decizia.** Fundalul cu unde iese cu totul (imaginile, `incarca_fundal`,
`pixeli_fundal`; `image` revine doar in dev-dependencies la `fereastra`).
Generatorul si imaginile pentru un viitor ecran de pornire raman in
`cercetare/fundal-unde/`. In loc: banda de sus a fiecarui ecran (`Antet`,
bara editorului) pe `suprafata`, cu linie si umbra scurta (`UmbraJos`); zonele
de continut (tabelul listei, panoul de detalii, cele doua carduri din deploy,
partile conectarii, sesiunile) delimitate: contur, colturi de 14 px, umbra
sub ele; bara de jos a editorului pe `suprafata`.

**Cum, si de ce asa.** Prima varianta (cardul obisnuit, cu `drop-shadow`)
ducea derularea listei de la ~4 la ~10 ms pe cadru (`masura_ui`, 12.000 de
obiecte, 1920x1080, desenare completa). Masurat pe rand: fondul rotunjit de
marimea listei ~+1,5 ms, umbra cu blur ~+2 ms, taierea in contur rotunjit
inca ceva; un fond drept si un contur rotunjit fara fond, aproape nimic.
`Zona` face deci fondul din doua dreptunghiuri drepte in cruce plus patru
colturi mici rotunjite, conturul ca chenar fara fond si umbra ca gradient:
derularea ~4,0-4,6 ms (fata de 3,5-4,1 ms fara zone; masuratorile variaza
cu ~1 ms intre rulari, s-a luat minimul din patru). Panoul de detalii ramane
`Card` (codul ajunge in colturile de jos, deci trebuie taiat in contur), cu
umbra-gradient sub el.


**Aceeasi zi, mai tarziu: „sculptat".** Mihai a cerut o schita „sa para ca e
sculptat in el", apoi „umbra centrata pe mijloc, nu dintr-o laterala", apoi
„asa sa fie peste tot, un pic mai deschis". Deci: ecranul intreg pe
`Tema.suprafata`, fara umbre peste benzi (doar o muchie fina); zonele
sapate — fond `Sapat.adanc`, umbra interioara facuta din cinci contururi
rotunjite concentrice, din ce in ce mai stinse (lumina din fata, colturile
umbrite la fel ca laturile), fara muchii de lumina. Derularea listei:
~4,5-5 ms pe cadru (fata de 3,5-4,1 ms fara zone); trei inele in loc de
cinci nu s-au deosebit masurabil, deci au ramas cinci.

---

## 2026-11-28 — Tema spatiala pe pornire si meniu; „fara fundal decorativ" se ingusteaza

**Context.** Mihai a facut intr-o alta sesiune o pagina de intrare `goMotion`:
cer cu praf stelar, sigla cu sfera hexagonala taiata in diagonala pe post de
litera „o", stea cazatoare care loveste sfera. I-a placut si a cerut sa
construim in jurul ei. Au urmat, in sesiunea asta: opt schite de idei, un
prototip rulabil al fluxului (intrare -> meniu -> ecran dedicat) si o
comparatie cap la cap a aceluiasi ecran in cele doua materiale. Toate in
`cercetare/machete/tema-spatiala/`.

**Decizia (Mihai, 2026-11-28): mergem pe tema spatiala, dar taiata.** Cerul cu
praf si suprafetele de sticla tin **pana apare prima data din baza**:

| Ecran | Material |
|---|---|
| pornire | spatial |
| meniu | spatial |
| conectare, lista, editor, deploy | sculptat, ca azi |

**Ce se schimba fata de 2026-11-27.** Decizia „fara fundal decorativ" nu se
anuleaza, se ingusteaza la **ecranele de lucru**. Motivul e acelasi cu cel de
atunci, masurat: un fond rotunjit de marimea listei costa ~1,5 ms pe cadru si
o umbra cu blur ~2 ms, la 1920x1080, in desenare completa; sticla peste un
fundal care se misca se repicteaza integral, la fiecare cadru, pe un ecran
care se si deruleaza. Meniul nu are nimic din toate astea: nicio data pe
ecran, nicio derulare, stai doua secunde si pleci. Acolo decorul nu
concureaza cu nimic, iar marca are singurul loc in care poate fi mare.

**Alternativele cantarite.** (1) Spatial peste tot — respins pe cost si
pentru ca pe lista cerul concureaza cu datele pentru atentie. (2) Sculptat
peste tot, inclusiv meniul — macheta exista (`cosmic-fata-de-sculptat.html`),
arata curat, dar sfera devine o iconita si ecranul de pornire nu mai spune
nimic despre produs. (3) Taietura de mai sus — aleasa.

**Tema luminoasa.** Pornirea si meniul raman intunecate intotdeauna, si nu
asculta de comutatorul de tema. Un cer pe fundal deschis ar fi a doua
specificatie de intretinut pentru doua ecrane pe care nu se lucreaza.
Comutatorul isi pastreaza efectul de la conectare incolo.

**Ce ramane de masurat inainte de a promite ceva.** Cat costa cerul animat in
Slint, cu `--fps` si `masura_ui`. Daca trece de cateva milisecunde pe cadru,
cerul devine imagine coapta si se misca doar sfera. Sfera insasi are doua
drumuri — cadre pregenerate (ieftin, fara mouse) sau rasterizare in Rust
intr-un `SharedPixelBuffer` (cu mouse, dependinta noua, intrare proprie in
jurnal). Nu e decis; se decide cu cifra pe masa, in etapa 34.

**Si o idee care tine toate animatiile legate de adevar.** Fiecare parametru
al sferei primeste un echivalent in date: fisura = cat de departe sunt bazele,
celulele aprinse = obiectele modificate, scannerul = procentul citit la
comparare, nucleul aprins = deploy scris, fragmentele = obiecte respinse de
garda, steaua = o lucrare terminata cat nu te uitai. Tabelul intreg e in
`schite-sfera.html`. Fara el, orice animatie urmatoare e decor si se discuta
la infinit.

---

## 2026-11-28 — Cat costa cerul, si cum se face sfera

**Context.** Primul criteriu al etapei 34 cerea o cifra inainte de orice cod
de desen. Masurata cu `cargo run --release -p gmotion-fereastra --example
masura_cer`, pe ecranul meniului, la 1920x1080, randare software:

| varianta | mediu | p95 | maxim |
|---|---|---|---|
| fara cer | 2,0 ms | 2,3 | 2,4 |
| cer ca imagine | 4,7 ms | 5,3 | 5,6 |
| cer refacut la fiecare cadru | 8,8 ms | 11,9 | 14,1 |

**Decizia.** Cerul e o imagine, facuta o data per marime de fereastra (~50 ms
la 1920x1080) si desenata ca fundal: **+2,7 ms pe cadru** fata de un fond
plin. Se plateste doar cand se schimba ceva pe ecran — meniul nu se deruleaza
si nu se redeseneaza in repaus. Un cer care se misca ar costa de trei ori
mai mult si nu intra; daca vrem miscare mai tarziu, se misca sfera, nu cerul.

Cifra confirma si cealalta jumatate a deciziei de dimineata: pe lista, unde
se deruleaza, aceiasi 2,7 ms s-ar plati la fiecare cadru de derulare, peste
cei 4-5 ms de acum.

**Sfera: a treia cale.** Nici cadre pregenerate (ar fi insemnat imagini in
binar), nici rasterizare pe fiecare cadru (ar fi cerut o dependinta noua si
cost permanent), ci **desenata in pixeli in Rust o singura data**, intr-un
`SharedPixelBuffer` (`fereastra::cer::sfera`). Fara dependinta noua: `Image`
si `SharedPixelBuffer` sunt din `slint`. Deterministe, deci doua capturi ale
aceluiasi ecran sunt comparabile. `fisura` e deja parametru, deci cand sfera
devine indicator de stare nu se rescrie nimic, doar se calculeaza valoarea.

**Paleta `Spatiu`.** Meniul si ecranul „in curand" nu asculta de comutatorul
de tema: fundalul lor e cerul, o imagine intunecata, iar paleta luminoasa ar
fi dat text alb pe alb. Culorile lor stau in `jetoane::SPATIU` si intr-un
global Slint separat, puse tot de `aplica_tema`. Comutatorul isi pastreaza
efectul de la conectare incolo. Probat de
`ecranele_spatiale_arata_la_fel_in_ambele_teme`.

## 2026-11-28 — Etapa 33 se inchide fara doua bifari

**Context.** Etapa 33 astepta de trei zile doua probe care se pot face doar
pe masina lui Mihai (repausul fara cadre, si cadrele sub 16,7 ms la clic in
Object Explorer, taburi si Ctrl+W, pe baza reala de 12.000 de obiecte). Tot
codul ei e scris si probat in container. Mihai: „termina ce e de terminat si
fa-mi main-ul".

**Decizia.** Etapa 33 se inchide, cu cele doua criterii **nebifate** si duse
mai departe in `STARE.md`, la ce astept de la Mihai. Nu se bifeaza ce n-a
fost verificat — regula ramane. Ce se schimba e ca o etapa nu mai sta
deschisa la nesfarsit pentru o proba care depinde de alta masina.

**Pentru data viitoare.** Un criteriu care are nevoie de o masina pe care n-o
am se scrie din start in doua: un prag masurat in container, care se poate
bifa aici, si o confirmare pe Windows, care traieste in `STARE.md` si nu
tine etapa deschisa.

---

## 2026-11-28 — Intrarea e o stare a meniului, nu un ecran

**Context.** Criteriul etapei 34 cerea un ecran nou, `pornire`. Macheta arata
insa marca plecand din mijlocul ecranului spre locul ei din meniu, nu doua
imagini care se sting una in alta.

**Decizia.** Intrarea e o stare a ecranului de meniu (`intrare`, `progres`,
`pas`, `sari`), nu un ecran separat. Doua ecrane din shell nu pot decat sa
treaca unul in altul prin opacitate: marca ar fi disparut din mijloc si ar fi
aparut, alta, in dreapta. Ca stare, e acelasi obiect si se muta
(`animate x, y, marime`, 620 ms). Costul: ecranul de meniu are acum doua
asezari in loc de una. Castigul: continuitatea pe care o cere macheta.

**Pasii de pornire sunt masurati, nu inventati.** `main.rs` cronometreaza
jurnalul, sesiunile, inregistrarea modulelor, configurarea si pornirea
interfetei, iar intrarea ii arata pe rand, cu durata fiecaruia. Daca pornirea
tine 12 ms, atat scrie. O bara care se umple singur, cat sa para ca se
intampla ceva, ar fi fost prima minciuna din interfata.

**Capcana gasita.** Intr-un harness fara bucla de evenimente (capturile,
masuratorile), ceasul animatiilor Slint nu bate singur: trebuie chemat
`slint::platform::update_timers_and_animations()` intre cadre. Pana sa aflu,
`captura_meniu` fotografia meniul cu marca inca in mijloc, adica primul cadru
al animatiei, si parea ca mutarea nu merge.

---

## 2026-12-04 — Meniul arata ecranul care se deschide, nu doar numele lui

**Context.** Meniul aprobat pe 2026-11-28 era o lista centrata pe cer: patru
optiuni, titlu si descriere. Mihai: nu se vede ce se deschide, si cele patru
randuri ocupa un ecran intreg ca sa spuna patru cuvinte.

**Alternative.** (a) se pastreaza lista centrata, cu o iconita per categorie;
(b) lista pe stanga si o schita a ecranului pe dreapta; (c) lista pe stanga si
**chiar ecranul** pe dreapta, micsorat, sub praful stelar.

**Motiv.** (c). O schita (b) e a doua macheta a aceluiasi ecran: diverge de el
in a doua saptamana si nimeni nu observa, exact mecanismul prin care au
divergat cele doua motoare din v3.4. Previzualizarea importa ecranul, deci nu
poate ramane in urma. Praful trece peste ea: se intelege ce se deschide, dar nu
se citeste, deci nu e un al doilea loc de lucru.

**Consecinte.** Previzualizarea costa cat o randare in plus a ecranului.
Pentru Slint inseamna ca ecranul de comparare trebuie sa poata fi desenat
intr-un dreptunghi dat, cu scara, nu doar pe toata fereastra. Daca asta se
dovedeste scump, se renunta la continutul viu, nu la regula: se pune o captura
generata la build din acelasi ecran, nu un desen facut de mana.

**Macheta.** `cercetare/machete/meniu-previzualizare/`.

---

## 2026-12-04 — O singura marca, si in meniu si in bara ecranelor

**Context.** Meniul are lockup-ul `<g(sfera)Motion/>`, cu sfera vie in locul
lui „o". Bara ecranelor de lucru avea alt semn, `g.motion`, text simplu cu un
punct colorat. Doua marci pentru aceeasi aplicatie.

**Decizia.** Lockup-ul din meniu devine singura marca, folosit si in bara
ecranelor, la 22 px. Semnul vechi dispare.

**Pe tema luminoasa marca nu poate fi aceeasi imagine.** Numele e scris cu un
gradient alb-albastru, bun pe cer, invizibil pe alb. Deci marca ia culorile din
tema, ca orice altceva: pe luminos numele e inchis si parantezele albastre.
Ecranele spatiale raman pe cer indiferent de tema (decizia din 2026-11-28),
deci acolo marca e mereu varianta de intuneric.

---

## 2026-12-04 — Actualizarea automata: exe publicat de GitHub, adus prin curl

**Context.** Mihai: „m-am plictisit sa-ti cer comenzile ca sa iau ultima
versiune". Singura cale era compilarea din sursa pe masina lui.

**Decizia** (Mihai a ales varianta si locul anuntului):
- GitHub Actions compileaza exe-urile la fiecare versiune si le pune in
  release-ul fix `ultima`, cu `versiune.json`. Repo-ul e public, deci
  compilarea pe Windows si gazduirea nu costa nimic. Fara certificat de
  semnare (200-400 USD/an): Windows avertizeaza la prima pornire.
  Alternativa respinsa: un lansator care compileaza local — tot cere Rust.
- Aplicatia verifica singura la pornire si anunta jos in meniu si in
  Despre. Randul din meniu e o abatere de la macheta, ceruta si aprobata
  inainte (2026-12-04).
- **Descarcarea prin `curl` al sistemului**, nu printr-o biblioteca HTTP
  (`ureq`, `reqwest`): zero dependente noi, iar pe Windows `curl.exe` (in
  `System32` din Windows 10 1803) foloseste Schannel, deci certificatele
  firmei din magazinul Windows. Pretul: pe Windows 7 nu exista (acolo nu se
  actualizeaza; `construieste-win7.bat` ramane calea), si curl nu citeste
  proxy-ul din setarile Windows, doar `HTTPS_PROXY`. Daca proxy-ul firmei
  il opreste, se reia decizia (WinHTTP are proxy-ul sistemului).
- **`sha2` intra in `platforma`** pentru amprenta exe-ului: e deja in arbore
  prin `core`, aceeasi versiune, nimic nou de compilat.
- Coduri noi: `GM-PLAT-012` (descarcare), `013` (manifest), `014` (exe
  altul decat cel publicat), `015` (inlocuire).

---

## 2026-12-04 — Animatii ambientale in meniu, dar numai cat meniul e pe ecran

**Context.** Mihai, dupa ce a vazut meniul nou in aplicatie: lipsesc
animatiile din macheta — praful care deriva, haloul sferei care respira,
steaua cazatoare. Cerul e o imagine facuta o data (decizia din 2026-11-28),
tocmai ca sa nu se deseneze decor la fiecare cadru.

**Alternative.** (a) nimic ambiental, meniul ramane fix; (b) decor desenat din
elemente, animat; (c) straturi randate o data in Rust, animate doar prin
pozitie si opacitate.

**Motiv.** (c). Costul pe cadru al unui strat randat e o compunere de imagine,
nu un desen: `praf_derivant` si `stea` se fac o data (praful per marime de
fereastra, ca si cerul), iar ecranul le muta. Praful e periodic pe orizontala,
deci doua copii cap la cap deriva fara cusatura — de aia `Panza::aduna_ciclic`.

**Consecinte.** Orice legatura la `animation-tick()` cere cadre continuu, iar
shell-ul tine toate ecranele in arbore: meniul ar fi desenat in fiecare cadru
si cat timp e deschis editorul, inclusiv pe RDP fara placa video. De-aia
ecranul primeste `in property <bool> activ`, pe care **generatorul shell-ului**
il leaga de ecranul vizibil, si straturile care se misca stau sub `if
root.activ`. Un ecran care nu declara `activ` nu primeste nimic. Regula
generala: animatie continua doar sub `activ`.

Steaua cazatoare merge deocamdata pe ceas (o traversare la 17 s). Pasul 7 al
etapei 34 o cerea legata de o lucrare terminata pe firul de fundal; in meniu
nu exista lucrari, deci legatura aia ramane pentru ecranele de lucru.

---

## 2026-12-04 — Meniul se face mic, iar categoriile raman intr-o bara laterala

**Context.** Mihai, dupa ce a vazut meniul cu previzualizare in aplicatie: „nu
mi place, vreau sa-l facem mic, renuntam la preview". Plus: randurile nu mai
trebuie sa se „porneasca" la trecerea mouse-ului, deschiderea doar cu butonul
sau Enter pe randul ales, iar din ecranele de lucru sa se poata intoarce in
meniu. „Odata intrat in aplicatie, poate sa se formeze ca un fel de toolbar
lateral cu acele categorii. Cum e la Opera."

**Alternative.** Pentru pastrarea categoriilor dupa intrare: (a) nimic, se
intra si gata, cu un buton „Meniu" in antet; (b) bara laterala ingusta cu
categoriile, ca in Opera; (c) meniul ca ecran peste care se revine cu o tasta.

**Motiv.** (b), ceruta explicit. Previzualizarea ecranului (si PNG-ul randat,
si `unelte/previzualizare-meniu.sh`) **se anuleaza** — anuleaza decizia de
mai devreme din aceeasi zi, „Meniul arata ecranul care se deschide". Motivul
practic: meniul trebuia sa fie mic, iar previzualizarea era tot ecranul.
Riscul de PNG invechit dispare odata cu ea.

**Consecinte.** `BaraLaterala` sta in `comune.slint` si e pusa **o singura
data, in shell** (`build_shell.rs`), nu in fiecare ecran: patru copii s-ar
certa pe cote. Shell-ul decide si cat de lat e ecranul (`bara-lat`), si o
ascunde pe meniu si pe „in curand" (`ULTIMUL_ECRAN_DE_LUCRU`), unde
categoriile sunt chiar continutul. `CategorieMeniuUi` s-a mutat din
`meniu.slint` in `comune.slint`, fiindca acum o folosesc amandoua. Lista vine
tot din `Registru`, pe acelasi drum: o a doua lista scrisa de mana ar diverge.

Clicul pe rand **alege**; deschide doar butonul sau Enter. Trecerea cu
mouse-ul nu mai schimba nimic.

---

## 2026-12-05 — Navigarea: zone pe o bara laterala, in locul meniului de pe cer

**Context.** Meniul pe tot ecranul (etapa 34) a fost aprobat, apoi refacut cu
previzualizare, apoi refacut din nou ca meniu mic. La a treia iteratie Mihai a
spus ca problema nu e asezarea, ci modelul: aplicatia are nevoie de conexiune
la baza, dar modulul de comparare trebuie sa mearga si offline, intre doua
texte. Un meniu care se arata o data si dispare nu poate tine starea
conexiunii, si nici nu lasa comutarea intre module fara a trece prin el.

**Alternative.** (a) inca o iteratie pe meniul de pe tot ecranul; (b) taburi
sus; (c) o bara laterala permanenta, cu zonele si starea conexiunii pe ea.

**Motiv.** (c). Bara e si navigare, si indicator de stare: sfera din capul ei
arata ce e conectat (emisfera chihlimbar = Before, turcoaz = After). Zona
`Conexiuni` tine perechea de baze pe care lucreaza toate modulele; `Comparare
obiecte` arata perechea si porneste procesul; `Comparare offline` nu are nevoie
de conexiune deloc. Meniul de pe cer dispare.

**Consecinte.** Pornirea ramane, dar devine un singur gest care se termina cu
lockup-ul aterizand in capul barii. Ecranul de comparare isi pierde antetul
propriu (marca, `Lista Esc`, tema, limba): toate sunt in bara. Macheta si
motivele detaliate: `cercetare/machete/zone/`. Criteriile ramase din etapa 34
care priveau meniul de pe cer se anuleaza; ce le ia locul se scrie in etapa.

---

## 2026-12-05 — Un singur fundal de intrare, dupa cinci incercari

**Context.** Fundalul de pornire era praf cosmic cu benzi de stele. Mihai:
„as renunta la praful ala si as face ceva vectorial, abstract", apoi a trimis
referinta cu panglicile parametrice.

**Alternative.** Incercate si vazute toate cinci, la 1440x900 si pe telefon:
praf (de pana acum), inele concentrice decalate pe diagonala sferei, maluri de
lumina taiate pe aceeasi diagonala, plasa de noduri, coloane de T-SQL care
curg.

**Motiv.** Panglicile parametrice: doua manunchiuri de cate 11 fire, sus si
jos, cu degrade chihlimbar -> verde -> turcoaz. Sunt exact referinta ceruta,
sunt vectoriale, si lasa centrul complet liber pentru marca si lista de pasi.
Coloanele de T-SQL intrau in concurenta cu lista; plasa semana cu orice fundal
de particule.

**Consecinte.** Celelalte patru s-au scos din cod — un singur motor de fundal,
ca peste tot in proiect. Comparatia ramane in `cercetare/machete/zone/README.md`
si in capturile `fundal-*.png`, ca sa nu se reia discutia de la zero.

---

## 2026-12-05 — Sfera se construieste in trei timpi: nucleu, rotatie, carcasa

**Context.** La pornire sfera venea dintr-o bucata: celulele se adunau din
departare si nucleul era acolo de la inceput. Mihai: „animatia sa porneasca de
la crearea nucleului, iar dupa sa inceapa sa se invarta, iar el sa isi formeze
restul globului".

**Motiv.** Progresul de asamblare se imparte in trei ferestre care se
suprapun: 0.01-0.30 se naste nucleul (reactorul-octaedru se deseneaza muchie cu
muchie, apoi se aprinde magma), 0.26-0.50 prinde sa se invarta si apar inelele
ecuatoriale, 0.38-1.00 se trage carcasa in jur. Asa pornirea spune ceva: intai
motorul, apoi ce il imbraca.

**Consecinte.** Haloul trebuie sa se stranga in jurul nucleului cat timp acesta
se naste, altfel e o ceata lata peste un cristal mic si nu se vede nimic
construindu-se. Cand asta ajunge in aplicatie, `cer`/`sfera` din `fereastra`
trebuie sa capete acelasi impartit, nu un al doilea motor de animatie.

---

## 2026-12-05 — La `cargo test` cazut, poarta arata esecul, nu jurnalul

**Context.** O poarta rosie pe `cargo test` nu s-a putut diagnosticat din
iesirea ei: filtrul era `grep -E '^(test |error|---- )' | head -40`, iar cele
sute de randuri `test ... ok` au umplut cele 40 de randuri inainte sa ajunga la
`---- ... stdout ----`. Diagnosticul a cerut rularea manuala a comenzii si apoi
o copie instrumentata a portii — exact munca pe care poarta trebuie sa o
scuteasca.

**Alternative.** (a) `head` mai mare; (b) `--no-fail-fast` plus `-q`; (c) filtru
care pastreaza doar randurile care explica esecul, cu coada iesirii ca plasa de
siguranta cand nimic nu seamana cu un esec de test.

**Motiv.** (c). (a) doar amana problema — la 872 de teste orice `head` se umple.
(b) schimba ce ruleaza poarta, nu ce raporteaza. (c) nu atinge rularea:
pastreaza `FAILED`, `panicked at`, `---- ... stdout ----`, numele testelor
cazute, `left:`/`right:` si `test result: FAILED`; daca niciunul nu apare,
atunci a cazut cargo insusi si motivul e la coada, deci se tipareste coada.

**Consecinte.** Verificarea a fost vazuta cazand: un `assert_eq!` stricat
deliberat in `core/src/normalizare.rs` da acum fisierul, linia si cele doua
valori, in sase randuri.

---

## 2026-12-05 — Un ajutor de test nu are voie sa indexeze continutul dupa marime

**Context.** `aplica_inlocuieste_exe_ul_si_ce_exista_langa_el` cadea aleator, o
rulare din cateva zeci, si numai in rularea intreaga a portii, niciodata singur.
Ajutorul `sha()` din `platforma/tests/actualizare.rs` scria octetii intr-un
fisier temporar numit dupa **lungimea** lor, in acelasi director pentru tot
procesul. `cargo test` ruleaza testele in paralel in acelasi proces, iar un alt
test foloseste intentionat `b"NOU-CLI"` — aceeasi marime ca `b"nou-cli"`, alt
continut. Cele doua scrieri se bateau pe acelasi fisier, deci amprenta pusa in
manifest era uneori a celuilalt test, si `aplica` refuza fisierul descarcat.

**Alternative.** (a) lacat global in `sha()`; (b) nume din amprenta
continutului; (c) contor atomic in nume.

**Motiv.** (c). (a) serializeaza fara motiv testele care nu se ating. (b) e
circular: numele ar veni din exact functia pe care o probam. (c) e o linie si
face fiecare apel propriul lui fisier.

**Consecinte.** 60 de rulari consecutive curate, fata de un esec la ~40 inainte.
Regula din `CLAUDE.md` 6 despre lacat la variabile de mediu are acum o sora:
orice stare partajata intre teste din acelasi proces — si un fisier temporar cu
nume previzibil e stare partajata — trebuie sa fie unica pe apel.

---

## 2026-12-05 — Intrarea in trei timpi se deseneaza pe cadru, nu se coace

**Context.** `cer::sfera_asamblare` adauga cei trei timpi ai machetei:
nucleul se aprinde, celulele vin din departare, carcasa se inchide peste ele.

**Alternative.** (a) se coc cateva zeci de cadre la pornire si ecranul le
arata pe rand; (b) fiecare cadru se deseneaza la bataia ceasului.

**Motiv.** (b), si cifra decide, nu parerea: `masura_cer` spune 0,8 ms pentru
o sfera de 160 px. La 25 de cadre pe secunda inseamna 2% dintr-un nucleu,
numai cat tine intrarea, si niciun octet tinut minte — fata de ~5 MB de cadre
coapte si o pornire mai lunga cu un sfert de secunda.

**Consecinte.** Un `Timer` de 40 ms, pornit doar cand sesiunea incepe cu
intrarea, se opreste singur cand asamblarea ajunge la 1; `sari` il opreste si
lasa marca intreaga.

---

## 2026-12-05 — Fundalul intrarii: panglici in locul prafului care deriva

**Context.** Macheta zonelor cere panglici — doua manunchiuri de fire, de la
chihlimbar (Before) la turcoaz (After) — nu praful care deriva de pana acum.

**Alternative.** (a) stratul deriva pe orizontala, ca praful; (b) sta pe loc
si se leagana cativa pixeli.

**Motiv.** (b). Degradeul pe latime spune care capat e Before si care After;
plimbarea lui ar sterge tocmai asta. Imaginea se face cu o margine de 9 px,
iar ecranul o misca pe doua perioade lungi, deci costul ramane o compunere,
nu un desen.

**Consecinte.** `cer::praf_derivant` s-a scos (nu mai avea cine sa-l ceara),
si cu el `Panza::aduna_ciclic`. Firele sunt cu 60% mai aprinse decat in
macheta: acolo cad pe un fond curat, aici peste cerul cu praf, si se pierdeau
in el.

---

## 2026-12-05 — Un `if` nu se vede intr-o componenta care mosteneste un layout

**Context.** `Marca` mostenea `HorizontalLayout` si tinea partile `<`, `g`,
`Motion`, `/>` sub `if !doar-sfera`. In capul barii late nu aparea niciuna:
se vedea sfera singura, restul lipsea cu totul, desi conditia era falsa.

**Motiv.** Acelasi `if` pus intr-un `HorizontalLayout` folosit **ca element**
merge. Deci `Marca` e un `Rectangle` cu un rand inauntru.

**Consecinte.** Regula de retinut pentru orice componenta viitoare care
mosteneste un layout: copiii conditionati se pun in layout-ul dinauntru.

---


## 2026-11-17 — Codul Python se inghetata in `mostenire/`, nu se sterge

**Context.** GMotion v3.4 e in productie in Python. Rescrierea in Rust porneste
de la aceleasi commit-uri.

**Alternative.** (a) Python-ul ramane in dezvoltare paralela; (b) se sterge
acum, raman doar in istoricul git; (c) se inghetata in repo.

**Motiv.** (c). Harness-ul de conformitate are nevoie de `motor.py` si `ui.py`
ca sa poata regenera fixture-urile, si etapa de paritate are nevoie de o
versiune care nu se misca. Dezvoltarea paralela ar face tinta de paritate
mobila; stergerea ar scoate plasa de siguranta.

**Consecinte.** `mostenire/` nu se modifica niciodata. Se sterge abia dupa ce
Rust-ul trece paritatea pe baze reale.

---

---

## 2026-12-05 — Ecranele de lucru n-au antet propriu: marca, bazele, tema si limba stau in bara

**Context.** Cu bara laterala permanenta, fiecare ecran isi mai purta inca o
data identitatea: semnul `g•motion` in antet, Before / After cu numele
bazelor, si cate un comutator de tema si de limba. Pe editor, numele bazelor
apareau de trei ori: in antet, in bara, si in capul fiecarui panou.

**Alternative.** (a) raman si in antet, ca sa se vada si cu bara stransa;
(b) un singur loc, bara.

**Motiv.** (b). Macheta zonelor nu are antet pe ecranele de lucru, iar patru
comutatoare de limba inseamna patru locuri unde se poate strica acelasi
lucru. `Semn` s-a sters cu totul: marca are o singura implementare, `Marca`,
in capul barii.

**Consecinte.** `Antet` pastreaza numele locului si comenzile ecranului;
ecranul listei nu mai are antet deloc. `limbi` / `limba-aleasa` /
`alege-tema` / `alege-limba` au urcat pe `Aplicatie` (shell), de unde le ia
bara. `AntetLista` a pierdut `sursa_baza` si `tinta_baza`. Ajutorul nu mai e
„in curand": nu e un ecran, se deschide peste cel de acum, deci
`Meniu::deschide_id` il refuza explicit. Trei teste de clic cautau butoane la
coordonate scrise de mana si au cazut: cauta acum, ca restul.

---

## 2026-12-05 — Compararea offline intra prin modul, si prin `cli`

**Context.** Panoul de comparare offline (doua texte lipite, fara conexiune)
isi facea singur obiectele si isi chema singur compararea, in `app`. Deci
exista doar in spatele unui buton: `cli` nu avea cum sa-l ruleze, si nimic
din el nu era reproductibil fara mouse. CLAUDE.md §3 spune pe doua voci ca
asta nu e in regula: **un singur motor**, si **orice face aplicatia se poate
actiona din `cli`**.

**Alternative.** (a) `cli` isi face si el obiectele, cu acelasi cod copiat;
(b) drumul comun urca in modul, si amandoi intra pe el.

**Motiv.** (b). (a) e exact mecanismul care a divergat cele doua motoare din
v3.4: doua pregatiri ale aceluiasi text pot da doua rezultate, si cel care
difera e descoperit tarziu, pe o baza reala.

**Consecinte.** `modul::compara_texte(before, after, nume_referinta,
nume_tinta)` e singurul loc unde un text lipit devine obiect; numele partilor
vin de la cine cheama, fiindca sunt text pentru om („Lipit" in fereastra,
„Before" / „After" in `cli`). `gmotion compara-texte --before A.sql --after
B.sql` da aceeasi lista ca `compara`, cu `--detalii` si `--json`. Zona
„Comparare offline" a trecut din `Grup::InCurand` in `Grup::Lucru`: exista.
Nu e un ecran, insa — panoul sta peste conectare — deci `deschide_id` o
refuza ca pe ajutor, iar `deseneaza` arata conectarea cat panoul e deschis,
chiar daca o comparare e deja incarcata.

---

## 2026-12-05 — Fisierul `.sql` se citeste cu regula instantaneului

**Context.** Panoul de comparare offline primeste acum si un fisier de pe
disc, nu doar text lipit, iar `cli` citea fisiere cu `read_to_string`. Asta
cade pe un `.sql` salvat de SSMS ca „Unicode” (UTF-16LE cu BOM) — un fisier
care chiar exista pe discul lui Mihai.

**Alternative.** (a) fiecare isi citeste fisierul cum stie; (b) un cititor
nou in `platforma`; (c) cel care exista deja in `db`.

**Motiv.** (c). Am scris intai (b) si era deja gresit: `db::text_din_octeti`
facea de mult exact asta, pentru instantaneele salvate din Notepad sau
PowerShell. Doua reguli de decodare inseamna ca acelasi fisier poate fi citit
in doua feluri — bug-ul din v3.4, la scara mica.

**Consecinte.** `db::citeste_text(cale)` = `std::fs::read` + `text_din_octeti`,
cu coduri noi `GM-DB-015` (nu se citeste) si `GM-DB-016` (nu e text).
Fereastra si `cli` intra amandoua pe el; `app::pornire::citeste_sql` ramane
doar invelisul care traduce mesajul in limba omului.

---

## 2026-12-05 — Panoul offline: trei surse pe fiecare parte, si tragerea fisierului

**Context.** Macheta zonelor pune trei file pe fiecare caseta a compararii
offline: `Text`, `Fisier .sql`, `Instantaneu`. Aplicatia avea doar text
lipit, si un singur buton de instantaneu, care ducea la compararea intreaga.

**Alternative.** (a) instantaneul ramane „compara tot", cum era; (b) din
instantaneu se alege **un** obiect, si textul lui intra in panou.

**Motiv.** (b), fiindca asta cere macheta si asta lipsea: compararea intreaga
exista deja („Deschide un instantaneu"), deci butonul vechi nu aducea nimic
nou in panou. Alegerea se face dintr-o lista `BAZA · schema.nume`, iar
textul ales intra in partea de unde s-a apasat.

**Consecinte.** `db::SursaFixture::toate_obiectele()` da perechile, intr-un
singur loc, pentru fereastra si pentru `cli`
(`--before fisier.json --before-obiect BAZA:schema.nume`; fara obiect,
mesajul listeaza primele 12 si cate mai sunt). In fereastra, lista si textele
stau intr-un singur tip (`ObiecteInstantaneu`), ca indicele ales sa nu poata
arata alt obiect decat cel apasat.

**Tragerea unui fisier peste fereastra.** Slint 1.19 nu are drop de fisiere,
dar evenimentul winit trece prin filtrul ferestrei
(`on_winit_window_event`), deci se poate prinde acolo. Doua lucruri de stiut:

1. **Filtrul e unul singur pe fereastra** — `on_winit_window_event` il
   inlocuieste pe cel dinainte. Monitorul de cadre il punea pe al lui; acum
   monitorul doar **intoarce** ce are de facut, si filtrul se pune o singura
   data, cu amandoua.
2. `DroppedFile` nu poarta pozitia cursorului, deci se tine minte ultima de
   la `CursorMoved`: partea in care cade fisierul e cea in care e cursorul
   (`pornire::fisier_tras`, cu teste). Un `.sql` tras cu panoul inchis il
   deschide, in Before — altfel tragerea n-ar face nimic si ar parea
   stricata.

Drop-ul nu se poate proba in containerul de Linux, fara ecran: logica
alegerii are teste, dar ca evenimentul chiar ajunge se vede numai pe Windows.

**Completare 2026-12-05.** Meniul de pe tot ecranul a disparut intre timp
(bara laterala cu zone), deci anuntul trece jos in bara, deasupra temei
(Mihai). Aplicatia nu anunta un binar compilat local (n-are commit) si nu
„actualizeaza" inapoi unul mai nou decat cel publicat; din `cli`, ambele
doar cu `--forteaza`. Dupa inlocuire, aplicatia se inchide pe drumul
obisnuit (locul ferestrei, sesiunea) si abia apoi porneste exe-ul nou.

---

## 2026-12-06 — `gmotion-ui.exe` devine aplicatie grafica

**Context.** La verificarea release-ului `ultima`: exe-ul era compilat ca
aplicatie de consola (subsistem 3). Pornit cu dublu clic, cum il porneste
acum Mihai, Windows deschidea o consola neagra langa fereastra. Din
`porneste.bat` nu se vedea, fiindca rula deja intr-un cmd.

**Decizia.** `windows_subsystem = "windows"` si, la pornire,
`AttachConsole(ATTACH_PARENT_PROCESS)` (`monitor::leaga_consola_parinte`):
din cmd, `--help`, argumentele gresite si erorile de pornire apar tot in
consola de acolo; la dublu clic nu apare nicio consola. Jurnalul in fisier
ramane ca inainte. Fara dependinta noua: un apel `kernel32`, ca restul
partii Win32 din `monitor.rs`.

**Alternativa respinsa:** subsistem grafic doar in release
(`cfg_attr(not(debug_assertions))`): `porneste.bat` compileaza profilul
`proba`, tot fara `debug_assertions`, deci ar fi pierdut consola fara
`AttachConsole` oricum.

---

## 2026-12-06 — Analiza scriptului de deploy (etapa 36)

**Context.** Mihai vrea sa incarce un `.sql` de deploy si sa vada, pentru
fiecare obiect pe care il atinge, ce s-ar schimba fata de o baza.

**Decizii.**

- **Acelasi motor.** Modulele din script se compara cu baza prin `compara`,
  cu scriptul ca martor; nu exista o a doua clasificare. Singura pregatire
  in plus e antetul adus la `CREATE <FEL>` pe ambele parti
  (`core::script::antet_create`): acelasi corp trimis cu `ALTER`, `CREATE
  OR ALTER` sau `PROC` nu e o modificare. Doar la comparare; textul afisat
  ramane cel original.
- **Extragerea e in `core`** (`core::script`), nu in modul: e logica pe text,
  fara I/O, iar editorul live (wasm) o poate folosi la fel.
- **Nu e parser.** Se recunosc `CREATE [OR ALTER] | ALTER <fel> nume` si
  `DROP <fel> [IF EXISTS] nume[, ...]`, doar pe cod (lexer). Dupa antetul
  unui modul restul batch-ului e corp. SQL-ul dinamic nu se vede.
- **Efectul final decide** (`DROP` + `CREATE` = `CREATE`); comenzile care ar
  cadea (`CREATE` pe obiect existent fara `DROP` inainte, `ALTER` pe obiect
  lipsa) sunt avertizari pe rand. Un `DROP` fara obiect nu se semnaleaza:
  garda (`IF EXISTS`, `if exists(select ...)`) nu se vede de aici.
- **Nume fara schema = `dbo`**, cu avertizare pe rand: schema implicita a
  celui care ruleaza nu se stie de aici.
- **Tabelele nu se compara**, doar existenta: definitia din baza e un
  `CREATE TABLE` sintetic din coloane (etapa 28), cea din script e scrisa de
  om; compararea lor ar da zgomot.
- Cod nou `GM-CLI-009`.

**Alternativa respinsa:** un parser T-SQL complet (crate extern): dependinta
grea in `core`, care trebuie sa ramana mic si sa compileze pe wasm, pentru
cateva forme de recunoscut.

**Completare 2026-12-06 (acoperire).** Corpus de 26 de scripturi in formele
din practica (`rust/module/diff-obiecte/tests/date/scripturi/`): 18 treceau.
Acum trec toate. Deciziile:

- **SQL dinamic se citeste** cand e sir literal dat lui `EXEC(...)` sau
  `sp_executesql` (stub-ul nou al SSMS si `IF ... EXEC('CREATE ...')`); un
  sir lipit din bucati sau o variabila devin avertizare, nu se ghicesc.
- **O comanda sub `IF` / `WHILE` nu se semnaleaza ca „cade"**: poate sa nu
  ruleze. Altfel stub-ul SSMS dadea avertizari false pe fiecare obiect.
- **Setarile `SET` din script intra in comparatie** ca setari ale
  obiectului, doar cele date explicit; cele nedate se iau din baza, ca sa nu
  se afirme o diferenta necunoscuta. Era singurul caz in care un obiect
  schimbat iesea „identic".
- **Numele fara schema se cauta intai in baza**: daca `dbo.x` lipseste si
  exista un singur `x`, in alta schema, e acela (cu avertizare).
- **Antetul se compara cu numele rescris** prin
  `deploy::aplica_create_or_alter`, acelasi cod ca la deploy: `p`, `dbo.p`,
  `[rap].[p]` nu sunt modificari.
- **Date, indecsi, drepturi, `sp_rename`** au starea „alta schimbare", fara
  comparatie: nu sunt definitia obiectului. `USE` catre alta baza: „alta
  baza".
- **Fixture-urile de scripturi sunt octeti neatinsi** (`.gitattributes`
  `-text`): CRLF si UTF-16, cum le salveaza SSMS.

Ramas neacoperit: coloana adaugata care exista deja (`ALTER TABLE ADD`),
fisierele `:r`.

**Completare 2026-12-06 (stres).** Analiza pusa intentionat in dificultate:
1.000.000 de scripturi aleatoare (fuzz), scripturi uriase (50k `INSERT`,
500k `GO`, linie de 5 MB, proceduri de 100k linii, 5k proceduri contra o
baza de 30k obiecte) si 26 de cazuri facute sa pacaleasca
(`tests/date/scripturi-grele/`). Ce a iesit si s-a reparat:

- **o panica**: `t[..2]` pe o linie care incepe cu BOM sau emoji (nu e
  granita de caracter). Acum `get(..2)`; test de regresie vazut cazand.
- **doua incetiniri patratice**: numarul liniei se cauta de la inceputul
  textului pentru fiecare jeton (minute pe un script mare; acum cautare
  binara pe pozitiile liniilor noi) si cautarea liniara in baza pentru fiecare
  instructiune (acum index pe nume). 5k proceduri contra 30k obiecte: 1,5 s.
- **forme care ieseau gresit**: `SELECT INTO` (tabel nou), `UPDATE f ...
  FROM dbo.Factura f` (tinta e tabelul, nu aliasul), numele unui CTE luat drept
  tabel, `ALTER SCHEMA ... TRANSFER`, `DISABLE / ENABLE TRIGGER`, `GO` in
  interiorul unui sir (acum avertizare ca textul nu se inchide), `DROP` +
  `CREATE PROC` fara `GO` intre ele (avertizare: SQL Server refuza batch-ul).
- **comenzile `sqlcmd` se golesc inainte de analiza** (aceeasi lungime,
  pozitiile raman): un `:r` pe linia dinaintea unui `CREATE PROC` nu mai pare
  o instructiune in fata lui.

**Completare 2026-12-06 (script amestecat).** Un deploy realist (date,
`ALTER TABLE`, tranzactie cu `TRY/CATCH`, tabel temporar, `EXEC`, index, FK,
cursor, `TYPE`, `GRANT`) iesea corect obiect cu obiect, dar la tabele spunea
doar „structura nu se compara". Acum `ALTER TABLE` e citit (`ADD COLUMN`,
`DROP COLUMN`, `ALTER COLUMN`, `ADD/DROP CONSTRAINT`) si coloanele se verifica
pe definitia tabelului din baza: `ADD` pe o coloana care exista sau `DROP` /
`ALTER` pe una lipsa e avertizare ca ar cadea, in afara de cele sub `IF`.
Starea tabelului ramane „necomparat": structura intreaga nu se compara.

**Decizie 2026-12-06 (Mihai): la analiza scriptului comentariile nu
conteaza.** Un obiect identic cu cel din baza, cu un comentariu-antet pus de
script, iesea „modificat, difera doar in comentarii". Tehnic e adevarat (SQL
Server pastreaza comentariul), dar in scripturile de deploy fiecare obiect are
un antet, deci totul ar fi iesit modificat. Analiza goleste amprenta
comentariilor pe ambele parti inainte de acelasi `compara`; lista
baza-contra-baza le numara in continuare (decizia din etapa 30 ramane acolo).

**Completare 2026-12-06 (fereastra Kit SQL).** Mihai: nu un ecran nou, ci
compararea obisnuita, tintita; bara laterala peste tot.

- **Kit SQL e un mod al ecranului de conectare** (`Conectare::kit`), pus din
  zona aleasa in bara, nu un ecran al lui: refoloseste lista bazelor Before,
  butonul Compara, progresul, Anuleaza si jurnalul. Alternativa (ecran nou in
  shell) ar fi dublat toate astea si drumul firului de comparare.
- **Acelasi fir, acelasi motor:** `pornire::compara_cu` ramifica pe `kit`,
  analizeaza scriptul pe baza citita si cheama `compara_cu_oprire` cu
  `AnalizaScript::{baza_obiecte, script}`. Testul
  `bazele_analizei_dau_in_compara_aceleasi_verdicte` tine verdictele listei
  egale cu ale `analizeaza-script`.
- **Cheia sesiunii** e `server = "<identitate> · <script>"`: sesiunile se tin
  pe (server, referinta), iar o comparare Kit pe aceeasi baza ar fi
  suprascris revizuirea celei obisnuite.
- **Deploy-ul e oprit** (`Aplicatie::fara_deploy`): After e un fisier, nu o
  baza; n-are unde scrie.
- **O comparare incarcata nu se pierde cand schimbi zona:** se arata
  formularul cand compararea e de alt fel decat zona (`arata_formularul`);
  Compara din celalalt fel o inlocuieste.
- **Banda „Din script"** deasupra listei, nu o coloana: tabelele, datele,
  drepturile si comenzile care ar cadea nu au text de comparat, deci n-au
  loc in randuri. Cel mult 6 randuri, restul numarat.
- **Textul lipit** se scrie in `scripturi-lipite/` din folderul de date si
  merge ca un fisier ales: un singur drum (Recompara il reciteste de acolo).
- **Inca nu:** citirea tintita din baza (doar obiectele amprentei). Acum se
  citeste toata baza; compararea e tintita, citirea nu.

## 2026-12-06 — Modulul `upgrade`: personalizarea se deduce din valuri si evenimente

**Context.** Specificatia modulului 2 a venit ca ghidul de upgrade CORE 1.2
si scripturile lui (analiza in `cercetare/upgrade-analiza.md`). Pasul care
cere cel mai mult timp e „comparatie baze de date": intervale de timp scrise
de mana ca sa separe obiectele instalate de cele personalizate, apoi
intersectia cu `InstallationDataDDLEvents` si Araxis. Mihai a ales pentru
prima etapa datele (A) si clasificarea (B).

**Decizii.**

- **Valurile de instalare se detecteaza, nu se scriu de mana:** cel putin 50
  de obiecte cu goluri sub 120 s, ambele parametri (`--val-min`,
  `--val-gol`) si afisate in raport. Alternativa: zilele cu cele mai multe
  modificari (ce facea scriptul) — o zi de upgrade contine si personalizarile
  facute in aceeasi zi, deci ar fi ascuns exact ce cautam.
- **Evenimentele DDL bat euristica, cat se poate fara date:** tabela nu are
  o coloana de data stiuta, deci se citesc doar perechile distincte obiect /
  program. Ele hotarasc daca un val e de instalare (majoritatea obiectelor cu
  deployer-ul) sau de personalizare (un pachet al consultantului), si scot
  din „custom" un obiect atins doar de deployer. Alternativa (ordonarea
  evenimentelor in timp) asteapta schema tabelei de pe o baza reala.
- **„Acelasi text" e normalizarea din `core`**, ca in lista modulului 1;
  nicio a doua comparare.
- **Evenimentele intra in instantaneu ca camp optional, fara versiune noua:**
  instantaneele vechi se citesc, cele noi le au. Ca `modificat` / `creat`.
- **Contractul de modul a cerut un singur lucru: `platforma::csv`.** Ambele
  module exporta pentru Excel; scaparea campurilor (cu neutralizarea
  formulelor) s-a mutat din `diff-obiecte` in platforma, in loc sa se
  copieze. Modulul `upgrade` nu se inregistreaza inca in fereastra (ar fi un
  buton fara ecran), doar in `cli`.
- **Fara coduri de eroare noi:** modulul nu face I/O, iar `cli` refoloseste
  `GM-CLI-001` (martor = upgrade, praguri 0), `005` (baza lipsa), `007`
  (CSV nescris), `008`.
- **Versiunea CORE din `InstallationDataProperties` ramane pe dinafara**
  pana se stie cheia (intrebare deschisa in analiza).

## 2026-12-06 — Verificarile de upgrade: ce e eroare si ce e avertizare

**Context.** Etapa 38: verificarile din ghidul de upgrade CORE, facute azi
de mana (colatia, triggerele reactivate, `11_trigger_order`, licenta,
porturile).

**Decizii.**

- **Eroare = de reparat inainte de productie:** colatia diferita de
  `SQL_Latin1_General_CP1_CS_AS` (server sau baza), un trigger ramas
  dezactivat pe `Document` / `DocumentDetail`, un trigger din
  `11_trigger_order` care exista dar nu e `First`, `LicensingServer` lipsa sau
  fara forma `host:port`. **Avertizare:** trigger din lista care nu exista
  (poate lipsi in versiunea asta), alt port de licenta decat 15151, port
  inchis (serverul de aplicatie si License Server-ul pot fi pe alta masina).
- **O verificare cazuta da cod de iesire nenul** (`GM-CLI-010`), dupa raport:
  comanda se poate pune intr-un script de upgrade si se opreste singura.
- **Lista din `11_trigger_order.sql` e in cod** (`ORDINE_PRIMUL`), fara
  repetitiile din script. Alternativa (citirea scriptului de pe disc) ar fi
  cerut un fisier pe care nu-l are oricine; lista se schimba cand se schimba
  scriptul, cu sursa notata.
- **Porturile se verifica TCP din `platforma::retea`**, cu `std::net`, fara
  dependinta noua; UDP 1434 ramane la `gmotion servere`. Un nume care nu se
  rezolva are cod propriu (`GM-PLAT-016`), ca sa nu para „port inchis".
- **Starea de upgrade intra in instantaneu** (`stari_upgrade`, optional), ca
  orice comanda sa mearga si cu `--sursa`. `gmotion instantaneu` reluat
  dintr-un instantaneu vechi sare peste ea (`GM-DB-017` nu opreste copia).

## 2026-12-06 — Pachetul de upgrade pentru productie

**Context.** Etapa 39: ghidul cere „salvam toate modificarile ca sa le refacem
repede pe productie". Pana acum ele ramaneau in Araxis si in scripturi
copiate de mana.

**Decizii.**

- **Un director, nu o arhiva**: pasii numerotati in ordinea din ghid
  (`02-dezactiveaza-triggere.sql` ... `10-scripturi-client/`), cu numere
  fixe, `00-CITESTE.txt` (lista de bifat, cu pasii manuali intre scripturi) si
  `manifest.json`. Omul lucreaza in SSMS cu fisiere; o arhiva ar fi inca un
  pas.
- **Obiectele refacute se scriu cu deploy-ul modulului 1**, nu cu unul nou
  (un singur motor): `cli` face planul din compararea Before = MARTOR, After =
  UPGRADE cu textele finale salvate, redenumeste tinta UPGRADE in productie si
  da totul lui `deploy::scrie_cu_revenire`. Revenirea reface versiunea noua
  (cea pe care o lasa deployer-ul si pe productie). Modulul `upgrade` nu
  importa `diff-obiecte`.
- **Ce intra la pasul 9:** doar personalizarile suprascrise cu text final
  valabil, altul decat versiunea noua. Text final = versiunea noua inseamna
  „pastrez upgrade-ul" si apare separat; fara text final, obiectul e
  **nerefacut**, se spune pe erori si in lista de bifat, dar pachetul se
  scrie (omul vede ce lipseste; nu e blocat).
- **Licenta** vine din `--licenta`, altfel din `LicensingServer` de pe
  UPGRADE (pus acolo de configurator); fara niciuna, pasul 6 lipseste si se
  spune.
- **Amprente SHA-256** in manifest, `gmotion upgrade verifica-pachet` le
  verifica (`GM-CLI-011`); pachetul e verificat si imediat dupa scriere,
  inainte de a fi mutat la locul lui. Dependinte noi in modul: `sha2` si
  `hex` (deja in `core` si `platforma`, aceleasi versiuni, deci nimic nou in
  arborele de build) si `serde_json` (pentru manifest; e in tot workspace-ul).
  Alternativa, amprenta din `core` (`calc_hash`), e pe text normalizat, nu pe
  octeti: un fisier schimbat doar la sfarsitul de rand ar fi trecut.
- **Scrierea e intreg-sau-deloc:** director de lucru unic pe proces
  (`.gmotion-lucru-<pid>-<n>`, ca la deploy), mutat la sfarsit; un director
  tinta negol se refuza.
- **Nu se ruleaza nimic.** Ramane decizia „Ruleaza": GMotion scrie, SSMS /
  `sqlcmd -b` executa.
- Cod nou `GM-CLI-011`.

## 2026-12-06 — Upgrade CORE in fereastra: aceeasi comparare, lista restransa

**Context.** Etapa 40. Kit SQL compara doar obiectele din script si isi tine
sesiunea separat (cheia poarta numele scriptului). Pentru upgrade, textele
finale facute in editor trebuie sa ajunga in `gmotion upgrade pachet`, care
le citeste din sesiunea compararii obisnuite (server + MARTOR).

**Decizii.**

- **Compararea din zona Upgrade e cea obisnuita**, cu toate randurile, pe
  aceeasi sesiune. Restrangerea la personalizarile care cer lucru e in lista
  (`Lista::restrange_la`), nu in comparare: o comparare restransa ar fi sters
  la salvare revizuirea celorlalte obiecte din sesiunea comuna
  (`Revizuire::curata` scoate ce nu e in comparare). Alternativa (sesiune
  separata, ca la Kit) ar fi rupt drumul editor -> pachet.
- **Restrangerea nu e un filtru al omului:** resetarea filtrelor n-o scoate;
  la prima afisare scoate filtrul pe stare, ca o personalizare stearsa
  (lipsa) sau pastrata (identica) sa se vada.
- **Deploy-ul ramane pornit** in zona Upgrade: scrie Before (sau textul
  final) peste UPGRADE, adica exact proba personalizarii refacute pe copie.
- **Banda ascunsa reapare la compararea urmatoare** (in Kit ramanea ascunsa
  pentru totdeauna): `Stare::comparari`.
- **Pachetul din fereastra asteapta raspunsul lui Mihai** pe macheta (dialog
  sau comanda precompletata); pana atunci banda arata comanda `cli`.

## 2026-12-07 — `main` arata mereu ultima forma

**Context.** Lucrul s-a impartit pe branch-uri `claude/<nume>`, cate unul pe
sesiune, iar `main` a ramas la baseline-ul v3.4 din 2026-11-17. Cine clona
repo-ul primea codul vechi, si pornirea unei sesiuni cerea
`unelte/ultima-versiune` ca sa afle unde e varful. S-a mai lucrat o zi
intreaga pe o versiune veche din cauza asta (2026-11-23).

**Decizie.** `main` nu mai e un branch pe care se lucreaza, e **oglinda
varfului**: workflow-ul `.github/workflows/main-la-zi.yml` il muta, la fiecare
push pe `claude/**`, pe commit-ul impins, daca acela e mai nou decat ce e pe
`main`. Aceeasi regula „cel mai nou commit castiga", comparata pe data
commit-ului, ca la `unelte/ultima-versiune` si la `ultima-versiune.yml`: un
push pe un branch vechi nu da `main` inapoi.

- **Mutarea e cu forta**, fiindca branch-urile de lucru au istorii rescrise
  (parolele scoase din istoric, 2026-11-17) si nu sunt descendente din
  `main`. Consecinta pe care o acceptam: un commit facut direct pe `main` se
  pierde la urmatoarea sincronizare. Pe `main` nu se lucreaza.
- Istoria veche a lui `main` (baseline-ul v3.4, varf `6749ec4`) nu se pierde:
  e in continuare stramosul lui `claude/gmotion-v4`, care ramane pe origin.
- Alternativa cantarita, `main` ca branch de integrare cu merge-uri
  adevarate: ar cere un merge de rezolvat la fiecare sesiune si doua locuri
  in care sa fie „ultima versiune". Scopul e fix invers — un singur loc.
- Workflow separat de `ultima-versiune.yml`, nu un pas in el: sincronizarea
  lui `main` dureaza secunde si n-are de ce sa astepte un build de Windows de
  90 de minute.

## 2026-12-07 — Starea `AMANATA` pentru o etapa pusa pe pauza

**Context.** Etapa 40 (Upgrade CORE in fereastra) are patru criterii nebifate
si asteapta doua raspunsuri de la Mihai. Lista de probleme din review a mutat
lucrul in alta parte. Poarta cere **exact** o etapa `ACTIVA`, iar vocabularul
avea doar `NEPORNITA`, `ACTIVA`, `INCHEIATA`, `ABANDONATA` — niciuna
adevarata: `INCHEIATA` ar fi minti ca e gata (fix lucrul impotriva caruia e
scrisa sectiunea 10 din `CLAUDE.md`), `ABANDONATA` ca nu se mai reia,
`NEPORNITA` ca n-a inceput.

**Decizie.** Stare noua `AMANATA`: etapa inceputa, neterminata, pusa pe pauza.
Cere o linie `**Amanata:** <de ce si ce o reporneste>` imediat sub stare —
poarta cade fara ea (probat: verificarea a fost vazuta cazand). Regula intra
in `CLAUDE.md` §0 si in `etape/SABLON.md`, in acelasi commit cu codul portii,
cum cere preambulul contractului.

Alternativa cantarita — sa tinem doua etape `ACTIVA` — pica pe motivul pentru
care verificarea exista: cu doua active nimeni nu mai stie unde suntem.

---

## 2026-12-07 — Bara de titlu proprie, fereastra fara rama de sistem

**Context.** Review-ul lui Mihai intreba unde sunt minimize / scale / close.
Erau acolo, dar in rama Windows: alta tema, alte proportii, alt comportament
decat restul ferestrei, si nimic din ele nu urma comutatorul de tema.

**Alternative.** (a) se lasa rama de sistem si se raspunde la intrebare;
(b) `no-frame` si bara de titlu a noastra, cu tot ce vine cu ea: tragere,
dublu-clic, snap si cele opt margini de redimensionare, scrise de mana.

**Motiv.** (b), ceruta explicit de Mihai dupa ce i-am spus ce se pierde.
Fereastra e singurul loc din aplicatie care nu tinea tema.

**Consecinte.** `monitor::geometrie_trasa` tine minimul de marime, fiindca
fara rama nu-l mai tine nimeni. Nimic din tragere, dublu-clic, snap si
margini nu se poate proba pe Linux fara manager de ferestre: raman pe lista
„de probat pe Windows" din `STARE.md`. `bara-titlu` e stinsa implicit, ca
harness-urile si capturile sa masoare ecranele fara ea.

---

## 2026-12-07 — Sesiunile stau in bara laterala, nu pe ecranul de conectare

**Context.** Lista comparatiilor recente era pe ecranul de conectare, in doua
forme (banda cu ultima sesiune si tabul „Sesiuni"), iar un clic pe o zona cu
sesiune pornita incepea o comparare noua in loc s-o reia.

**Alternative.** (a) se marcheaza in ecran sesiunile existente; (b) sesiunile
devin randuri in bara, stivuite sub zona lor, iar tabul din ecran dispare.

**Motiv.** (b). Bara e singurul loc vizibil de pe orice ecran, deci e locul
unde „unde am ramas" se vede fara sa te intorci la conectare. Doua liste cu
aceleasi date in doua ecrane era exact duplicarea pe care o cerea review-ul
scoasa.

**Consecinte.** Cheia unei sesiuni ramane (server, referinta), deci
redenumirea nu muta nimic si nu pierde progresul. Compararea offline isi
tine cele doua texte chiar in sesiune si are cheia data de amprenta lor:
altfel toate comparatiile offline ar fi fost o singura sesiune, care si-ar
fi sters singura progresul.

---

## 2026-12-07 — Culorile stau numai in paleta, cu tot cu transparenta

**Context.** Umbrele, voalurile si benzile de nivel erau scrise de mana in
`.slint`, de obicei ca `Tema.intunecat ? <una> : <alta>`. Nu le verifica
nimic, si diferenta dintre teme se pierdea la prima copiere.

**Alternative.** (a) se lasa, fiindca sunt „doar umbre"; (b) jetoane in
`Paleta`, cu un al doilea tip pentru culorile cu alfa; (c) jetoane in
`Paleta`, cu regula ca un jeton peste `0xffffff` poarta si octetul de
transparenta.

**Motiv.** (c). (b) cerea a doua lista de jetoane si a doua verificare, adica
exact lucrul de care ne ferim. Regula e intr-un singur loc (`culoare()`) si
testul care prinde un jeton uitat ramane acelasi.

**Consecinte.** Poarta cade daca mai apare o culoare scrisa in `.slint`
(verificarea a fost vazuta cazand). Testul „jeton uitat" nu mai cere alfa
255, ci doar diferit de 0.


---

## 2026-12-07 — Sesiunile pleaca din lista zonelor si capata zona lor

**Context.** De dimineata sesiunile se stivuiau sub „Comparare obiecte" in
bara. Mihai, dupa ce a vazut-o: la compararea offline vrea stiva (se uita la
mai multe comparari lipite deodata), la compararea de obiecte **nu** —
randul ei trebuie doar sa-l duca inapoi la compararea pornita acum, daca
exista o conexiune si o comparare activa. Sesiunile le ia „din zona de
sesiuni", care sa fie „o sub categorie la conectare cu ecranul ei".

**Alternative.** (a) un ecran nou, zona lui proprie in bara, langa
conexiuni; (b) un rand retras sub Conexiuni, cu ecranul lui; (c) inapoi in
ecranul de conectare, ca tabul de dinainte.

**Motiv.** (b), cum a cerut. (c) era chiar duplicarea scoasa pe 2026-12-07
dimineata. (a) ar fi facut din sesiuni o zona de acelasi rang cu modulele,
desi ele sunt „ce am deschis prin conexiuni".

**Consecinte.** `ZonaUi` are acum `editabil`: un rand retras poate fi o
sesiune (creion si cruce) sau o sub-categorie (randul „Sesiuni", fara ele).
Indicele din id-ul `sesiune:<i>` ramane cel din `Conectare::recente`, deci
randurile offline din bara si randurile din ecran trimit la acelasi loc, si
reluarea n-are a doua cheie. Ecranele de lucru sunt acum 0-6, intrarea 7.

---

## 2026-12-07 — Actualizarea arata pe unde a ajuns

**Context.** La „Versiune noua" se descarcau si se inlocuiau exe-urile cateva
secunde, fara nimic pe ecran in afara pastilei stinse din bara. Mihai: „sa
vad ca se intampla ceva".

**Alternative.** (a) doar un text „se descarca" si un rotitor; (b)
`platforma::actualizare::aplica` capata un apel de pas, iar fereastra arata
fisierul si bara de progres.

**Motiv.** (b). Numarul de fisiere il stie doar platforma, iar un text fix
nu deosebeste o descarcare lenta de o blocare. `aplica` ramane cum era si
cheama `aplica_cu_pasi` cu un apel gol, deci nimeni nu se schimba degeaba.

**Consecinte.** `PanouActualizare` se trage peste tot cat `instaleaza`, si
nu lasa nimic apasabil dedesubt: pana acum se putea apasa a doua oara pe
„Versiune noua" cat se descarca prima.

## 2026-12-07 — Upgrade CORE scos din cod

Mihai: „vreau sa scoatem Upgrade Core, nu o sa fie asa, ala se va face
diferit". Au iesit crate-ul `rust/module/upgrade` (analiza valurilor,
verificarile din ghid, pachetul pentru productie), comenzile `gmotion
upgrade analiza / verifica / pachet / verifica-pachet`, zona din bara si
modul ei din ecranul de conectare, banda ei din lista si textele.

Ce **nu** a iesit, si de ce: citirile din `db` (`evenimente_ddl`,
`stare_upgrade`, `StareUpgrade`, `GM-DB-017`) si restrangerea listei
(`Lista::restrange_la`). Sunt date brute si o capacitate generala, fara
nimic din logica scoasa; `gmotion instantaneu` le scrie mai departe, deci
instantaneele vechi si noi raman citibile si abordarea noua pleaca de la
aceleasi date, nu de la interogari rescrise.

Alternativa cantarita: sa ramana crate-ul in workspace, nefolosit. Refuzata
— un crate pe care nu-l cheama nimeni nu se mai verifica la fel si ajunge sa
spuna altceva decat ce face aplicatia; istoria git il tine oricum, iar etapele
37-40 spun ce facea.

## 2026-12-07 — Comparare obiecte fara conexiune: indrumare, nu inca un formular

Mihai: „Comparare obiecte ar trebui sa fie ceva in care sa iti spuna ca mai
intai trebuie sa faci conexiunea si dupa poti face in el". Pana acum zona
arata acelasi formular ca Conexiuni, deci acelasi lucru in doua locuri —
exact capcana pentru care s-au scos legaturile din antetul conectarii pe
2026-12-07.

Ecranul folosit e cel de la „in curand" (`FereastraCurand`), parametrizat:
titlu, explicatie, insigna optionala si acum un buton optional. Fara buton
ramane exact ce era (o directie viitoare nu are ce porni); cu buton, duce in
Conexiuni. Alternativa refuzata: un ecran nou doar pentru asta — al noualea
ecran in `build_shell.rs` pentru un titlu, un paragraf si un buton.

Conditia e stricta: nicio comparare incarcata, niciun instantaneu deschis si
nicio conexiune probata. Cu o comparare incarcata se vede lista, ca pana
acum.

## 2026-12-07 — Alegerea locului blocului: clicul in alta parte iese din mod

Mihai: „daca apas click in alta parte sa ma scoata din modul ala, iar mesajul
sa apara in alta parte, ca ma incurca". Doua schimbari in editor:

- o zona de clic cat toata fereastra, pusa **inaintea** continutului, deci
  sub el: chenarele din After si blocurile din Before isi iau clicul
  inaintea ei, iar un clic care nu nimereste nimic iese din mod;
- indiciul s-a mutat de jos (peste cod, chiar peste randurile pe care
  trebuia dat clic) sub antetul obiectului.

Testul care cauta un chenar dand clicuri din 4 in 4 pixeli a cazut la prima
rulare — corect: primul clic pe langa iesea acum din mod. Cauta chenarul cu
mouse-ul (`alege-sub-mouse`) si abia apoi da clic, si verifica si iesirea.

## 2026-12-07 — Jurnalul vede tot ce ruleaza in fundal

Mihai: „vreau sa adaugam in jurnal tot ce executa in spate, ca sunt unele
lucruri care nu merg cum trebuie si asa pot sa iti dau ce scrie in el".
Depanarea de pe alta masina incepe de la jurnalul copiat, deci un pas care
nu se scrie nicaieri nu se poate depana.

- panoul de jurnal din fereastra trece pe `gmotion=debug` (terminalul ramane
  la `info`); un `GMOTION_JURNAL` / `RUST_LOG` dat de om bate si aici;
- `fir::Lucru::porneste` primeste un nume si scrie inceputul, sfarsitul si
  durata fiecarui lucru din fundal: salvarea sesiunii, citirea bazelor,
  testarea conexiunii, cautarea serverelor, verificarea pe server, garda de
  deploy;
- `db` scrie fiecare interogare (prima linie a ei, numarul de randuri,
  durata) si fiecare citire paralela de obiecte si de coloane.

Parolele nu intra nicaieri: in jurnal merg numele interogarii, bazele si
cifrele, iar `Acreditari` n-are `Debug` derivat.

---

## 2026-12-07 — Memoria desenului se imparte, nu se copiaza (`memorie::Memorie`)

**Context.** Mihai: „daca dau sa se faca bara laterala mica, nu se face".
Butonul de latime chema `Meniu::comuta_latimea` corect — jurnalul il arata:
`bara: latimea aleasa de om lata=false` — dar imediat dupa venea
`bara: ecran schimbat` si `bara: asezata de regula lata=true`. Cauza:
`deseneaza` se cloneaza la fiecare legare de callback, iar memoria redesenarii
(`ecran_aratat`, `limba_textelor`, `progres_aratat`, `banda_vazuta`,
`cer_facut`, `sfera_barii`) erau `std::cell::Cell` captate in inchidere. Un
`Cell<T: Copy>` se **copiaza** cand inchiderea se cloneaza, deci fiecare
callback desena cu memoria lui, pornita de la zero: `ecran_aratat` era mereu
`None`, orice redesenare parea o schimbare de ecran, `ecran_schimbat()` stergea
`Bara::aleasa_de_om` si `aseaza_bara_pentru` lateste bara din nou.

**Alternative.** (a) `Rc<Cell<_>>` pe fiecare din cele sase; (b) un tip propriu
`memorie::Memorie<T>` cu `Clone` scris de mana; (c) mutat totul in `Stare`,
sub `RefCell`-ul care se tine oricum.

**Motiv.** (b). (a) rezolva simptomul, dar urmatoarea memorie adaugata de
cineva va fi iar un `Cell` gol si bug-ul se intoarce fara sa se vada in diff.
(c) amesteca ce s-a **aratat** cu ce **este**: starea aplicatiei nu trebuie sa
stie de desen, si `ecran_tinta()` s-ar compara cu sine. Tipul propriu pune
invariantul intr-un loc cu test: `clona_imparte_aceeasi_memorie` cade imediat
daca `Clone` copiaza celula (vazut cazand).

**Consecinte.** Toate memoriile desenului trec prin `Memorie`; `Cell` gol
captat in `deseneaza` e de acum un bug, nu un stil. Efect secundar: cerul si
sfera barii se refaceau la fiecare redesenare pe clonele de callback, nu o data
per marime de fereastra — exact ce voia sa evite optimizarea din 2026-11-28.

## 2026-12-07 — Tema GitHub (Primer) pentru ambele moduri

**Context.** Mihai a vrut o paleta mai buna pentru Dark si Light. S-au
masurat opt teme de editor consacrate, fiecare cu varianta Light si Dark
(GitHub, One Dark/Light, Catppuccin, Tokyo Night, Rose Pine, Solarized,
Gruvbox, Everforest), mapate pe jetoanele din `jetoane.rs` si trecute prin
aceleasi 82 de perechi ca testele de contrast. Perechi cazute, Light / Dark:
GitHub 4 / 6, Gruvbox 36 / 30, Catppuccin 57 / 18, One 47 / 40, Rose Pine
58 / 30, Tokyo Night 76 / 23, Everforest 69 / 37, Solarized 75 / 51.
Laboratorul (un HTML cu ecranele GMotion refacute) nu e in repo.

**Alternative.** (a) paletele de pana acum; (b) cinci palete propuse de
Mihai (Warm Paper, Soft Slate...), care cadeau la 10-16 perechi; (c) o tema
consacrata, ajustata doar cat sa treaca testele.

**Motiv.** (c), GitHub: singura facuta pentru citit diferente, nu pentru
scris cod; celelalte au sintaxa pastelata care nu se mai citeste pe
fondurile de diff (aceeasi problema raportata la GitLab si Gruvbox). E si
tema de editor cea mai instalata. Abaterile de la GitHub, toate ca sa treaca
perechile: Dark `apasat` 262c36, `selectie` 1f6feb, fondurile in-linie la
25%; Light `apasat` dce1e6, cuvintele cheie a40e26. `tine` („editabil") ia
movul GitHub (a371f7 / 6639ba), ca sa nu fie acelasi albastru cu After si
cu SET (Mihai).

**Consecinte.** Accentul trece de la chihlimbar la albastru. Before / After
devin galben / albastru deschis, dar sfera din marca e o imagine si ramane
chihlimbar / turcoaz. `SPATIU` (meniul pe cer) nu se schimba. Umbrele,
voalurile si butonul de inchidere raman; benzile de eroare / atentie iau
rosul si galbenul GitHub.

## 2026-12-09 — Ecranul de deploy arata ce scrie motorul, nu ce desena macheta

Macheta A a deploy-ului avea un antet de script inventat (`-- 4 / 5 ...`,
`SET XACT_ABORT ON`), fisiere `01_<baza>_revenire.sql` si un cip „Sterse".
Ecranul arata ce se scrie de fapt: blocul obiectului din
`diff-obiecte::deploy::text_pas`, numele din `nume_fisiere` (scrierea isi ia
numele si continutul din aceeasi functie, `fisiere_deploy`), iar „Sterse"
lipseste fiindca deploy-ul nu sterge obiecte (cele doar in baza sunt sarite).
Problemele pe pas vin din `problema`, aceeasi pe care o cheama scrierea.
Alternativa — texte calculate separat pentru ecran — ar fi fost a doua
implementare a aceleiasi logici, exact divergenta din v3.4.

## 2026-12-09 — Intro-ul D il deseneaza Rust, cadru cu cadru; Slint pune doar textele

Macheta `logo-d/intro.html` e un canvas 2D: globul care se desface, ploaia de
celule, trasee cu impulsuri, compunere aditiva, decupaje. Slint 1.19 cu
randare software nu are rotiri, scalare (`transform-scale`) si nici compunere
aditiva, deci o reconstructie in `.slint` n-ar fi semanat cu macheta. Portul e
`fereastra::intro`: aceleasi formule si aceleasi constante, pe `marca::Panza`
(f32, alfa premultiplicat, decupaj), iar nucleul si sfera noua sunt cele din
`marca` — un singur motor de desen al marcii, ca in bara.

- **Textele raman in Slint** (tagline, stare, „sari"), fiindca trec prin
  `Texte` in doua limbi; Rust da doar pozitia si opacitatea lor (`TexteIntro`).
- **Literele logo-ului** (`g`, `Motion`, cifrele) se deseneaza din masti
  pregatite din TTF-ul Geist Mono de `unelte/glife-intro.py` (PIL, doar pe
  masina de dezvoltare) si incluse in binar. Alternativa, un rasterizator de
  fonturi ca dependinta (`ab_glyph`, `fontdue`), aducea o dependinta noua
  pentru noua litere.
- **Iesirea in bara** e o imagine Rust peste dala (`iesire-marca`), crescand
  pana la marimea reala si stingandu-se in dala adevarata, fiindca Slint nu
  poate scala dala.
- **Costul**: ~23 ms imaginea + ~3 ms textele la 1920x1080, pe 4 nuclee, deci
  ~38 de cadre pe secunda; animatia merge pe ceas, nu pe cadre, deci nu
  incetineste, doar sare cadre pe masini slabe. Fondul (trasee, vinieta) se
  face o data pe marime de fereastra (~100 ms).

---

## 2026-12-10 — Eroarea de pornire se arata intr-o fereastra de sistem

**Context.** Mihai: exe-ul din release-ul `ultima` „nu se poate deschide".
Exe-ul publicat e intreg (PE grafic, amprenta din `versiune.json`), iar
aplicatia porneste pe Linux, si cu stiva de 1 MB a Windows-ului; intro-ul nu
cade la nicio marime sau DPI incercat. Dar `gmotion-ui.exe` e aplicatie
grafica: la dublu clic o eroare din `ruleaza` sau o cadere mergea pe o
consola care nu exista, si exe-ul disparea fara niciun semn.

**Decizia.** Pe Windows, eroarea de pornire si o cadere pe firul ferestrei
se arata cu `MessageBoxW` (un apel `user32`, ca restul partii Win32 din
`monitor.rs`), cu mesajul si calea jurnalului. Fara dependinta noua.

---

## 2026-12-10 — Ecranele se aseaza la orice marime; pragul barii vine din ecran

**Context.** Mihai: „sa fie pe orice dimensiune, sa nu mai fie ceva fix".
Pragul de 1200 px la care se strangea bara era unul singur pentru toate
ecranele si nu spunea nimic despre continut: Conexiunile ieseau din fereastra
la 900 px cu bara lata, Lista se taia cu panoul de detalii deschis, iar josul
barii (tema, limba) nu se mai vedea la 560 px.

**Decizia** (varianta „se aseaza", aleasa de Mihai; nimic nu se scaleaza):
- **Pragul vine din ecran.** `EcranAplicatie::latime_buna()` e latimea de la
  care ecranul incape fara sa taie nimic; bara se strange sub
  `latime_buna + BARA_LATA`. Rust il da ferestrei (`prag-ingust`), deci un
  singur loc. `min-width` raportat de Slint nu se foloseste: Lista spunea 760
  si iesea din fereastra la 836.
- **Coloanele care repeta panoul pleaca primele.** Cu detaliile deschise,
  liniile, Deploy si Revizuit se vad deja in panou; ele ies din tabel inainte
  ca numele obiectului sa scada sub 190 px. Filele de stare se strang la numar
  sub 900 px de lista, cu numele la hover.
- **Coloana din editor cedeaza**, nu diff-ul: latimea vazuta e cel mult cat
  lasa 640 px diff-ului; latimea aleasa de om ramane tinuta si revine cand
  fereastra creste.
- **Ce e mai inalt decat fereastra se defileaza**: zonele barii (randurile de
  jos raman prinse) si panoul „Inainte de scriere" din Deploy.
- **Butonul de latime pe fereastra ingusta** deschide bara peste continut,
  in loc sa o lateasca si sa taie ecranul.

Verificarea e o foaie: `unelte/capturi-marimi.sh` fotografiaza fiecare ecran
la 900x560 ... 2560x1440.

## 2026-12-10 — Compararea offline ramane pe cele doua panouri

**Context.** Mihai, pe lista offline cu un rand „dbo.cod_lipit": lista e o
chestie imensa pentru o pereche de texte, iar fiecare Compara pe un text
schimbat facea o sesiune noua in bara („ai doua sesiuni si nu intelegi
nimic"). A cerut sa ramana cele doua ecrane, side by side, cu un maxim, si
sa mearga sub incarcare.

**Decizia** (alegerile lui Mihai, etapa 45):
- **Fara lista.** Dupa Compara, cele doua panouri arata diferentele
  aliniate, colorate, cu o singura derulare; „Editeaza" intoarce textul,
  „Comparare noua" porneste o pereche goala. Randurile sunt cele ale
  editorului (`randuri_toate`, acelasi motor), doar nepliate.
- **O pereche = o sesiune.** Compara pe textul schimbat scrie in aceeasi
  sesiune; o sesiune din bara se redeschide pe diferente daca s-a comparat in
  rularea asta, altfel cu textele (diferentele nu se tin pe disc).
- **Cel mult 10 sesiuni offline, 2 MB pe text.** La a 11-a pleaca cea mai
  veche; un text mai mare e refuzat cu mesaj.
- **Numele din cod**: primul CREATE/ALTER de procedura, functie, view,
  trigger sau tabel (`obiect_din_cod`, lexerul din `core`), altfel
  „Sesiune N". Un nume pus de om ramane.
- **Nimic greu pe firul ferestrei.** Diferentele (2 MB: 0,6-2,3 s) se
  calculeaza pe un fir, cu generatie, ca un rezultat vechi sa nu suprascrie
  unul nou; scrierea sesiunii (criptare + curatarea celor peste 10: ~300 ms
  cu 10 sesiuni de 4 MB) pe un singur fir de scriere, deci in ordinea
  apasarilor; la inchidere, redenumire si stergere se asteapta scrierile.
  Randurile de afisat se fac pe fir (sunt modele Slint), dar o singura data
  pe generatie si latime, cu redimensionarea amanata 150 ms.
- **Cauza lentorii era patratica, nu volumul**: legaturile din canal cautau
  randul modelului pentru fiecare tinta (10 s pe 2 MB); acum un vector
  calculat o data (9 ms). Plus modele goale impartite si linia care incape
  nerupta caracter cu caracter: randurile pe 2 MB 313 -> 90-180 ms. Castiga
  si editorul.
- **Logo-ul se roteste incet, mereu**, 12 cadre/s, ~0,5 ms pe cadru (sub 1%
  dintr-un nucleu), si nu deseneaza cat fereastra e minimizata sau ascunsa.

**Alternative cantarite.** Lista pastrata, cu o singura sesiune per pereche:
respinsa de Mihai. Randurile construite pe alt fir: modelele Slint nu trec
intre fire; ar fi cerut o a doua forma a randurilor, adica doua drumuri
pentru acelasi lucru.

## 2026-12-10 — Perechile offline se lucreaza in editor, ca obiectele unei comparari

**Context.** Mihai, pe diferentele offline aratate pe doua panouri: „doar imi
arata vizual, nu ma lasa sa intervin". A cerut ca sesiunile offline sa apara
in Object Explorer-ul editorului si sa se deschida ca taburi.

**Decizia** (etapa 46; alegerile lui Mihai: Compara duce direct in editor,
iar ce se scrie se tine separat de After-ul original):
- **Spatiul offline**: toate sesiunile offline (cel mult 10) intr-o singura
  comparare, fiecare pereche un obiect al bazei „After"
  (`modul::compara_perechi`, acelasi motor ca `compara_texte`). Asa editorul,
  taburile, aducerea blocurilor si revizuirea merg fara cod nou.
- **Ce se scrie** sta in sesiunea spatiului (`offline-spatiu`, ascunsa din
  bara si din cele 10), cu salvarea obisnuita (unirea in trei cai, taburile,
  coloana). After-ul din sesiunea perechii ramane neatins.
- **Numele obiectului e stabil**: scris in sesiunea perechii la Compara, unic
  intre sesiunile offline (` (2)`), pastrat la redenumire si la un Compara nou.
  Textele scrise stau pe el; un nume luat din eticheta sesiunii le-ar fi
  pierdut la prima redenumire.
- **Firul offline** face, in ordine, scrierile si pregatirea spatiului (cu
  legaturile dintre obiecte), deci spatiul vede ce s-a scris. Doar spatiul
  cerut ultima data intra in editor.
- **Fara lista in drumul offline**: „inapoi" din editor duce la ecranul de
  lipit (butonul scrie „Texte"); diferentele pe doua panouri (etapa 45) s-au
  scos, editorul le face mai bine.
- **Deploy oprit** in spatiu (n-are server), ca la Kit.

**Alternative cantarite.** O aplicatie separata pe fiecare sesiune: taburile
n-ar fi putut trece de la o sesiune la alta. Textele scrise puse inapoi in
fiecare sesiune a perechii: ar fi cerut o a doua salvare, langa cea care
stie deja sa unifice in trei cai; o singura sesiune a spatiului e mai simpla
si nu pierde nimic, iar ce tine de o pereche stearsa cade la urmatoarea
curatare a editarilor.

## 2026-12-11 — Diagnosticul sughiturilor se face din bataia ceasului, mereu pornit

Mihai: „a sughitat undeva si dupa a revenit"; jurnalul nu spunea nimic,
fiindca singurele praguri erau ceasul de garda (2 s) si redesenarea peste
100 ms, iar cadrele se masurau doar cu `--fps`. Sursa aleasa pentru
opriri: intarzierea ceasului de 120 ms al ferestrei (care bate oricum),
nu durata cadrelor: o bataie intarziata prinde orice tine firul ferestrei
(redesenarea noastra, layout-ul Slint, o comanda, un lacat), iar cadrele
nu prind ce se intampla intre ele. Un episod (opriri la mai putin de 1 s)
se scrie o data, la revenire, cu cauza notata de redesenare / comanda doar
daca s-a terminat in oprire; altfel `necunoscuta`, ca sa nu minta. Peste
60 s e somn, nu sughit. Cadrele se masoara acum mereu pentru rezumat;
costul e un apel pe eveniment winit, acelasi ca la `--fps`. Fara dependinte
noi.

## 2026-12-11 — Sesiunile offline ies din bara; butoanele de deschidere apar la clic

Mihai, pe capturi: sesiunile offline apareau si in bara si in Object
Explorer, iar Deschide / + Tab nou apareau la hover, peste nume, pe doua
randuri deodata. Decizii: bara nu mai stivuieste sesiuni sub compararea
offline (zona poarta doar numarul; redenumirea si stergerea raman in
ecranul Sesiuni); butoanele de deschidere apar **doar pe obiectul ales cu
un clic** — in explorer sub nume, in lista pe randul ales — cu contur,
fara umplere. Hover-ul nu mai arata nimic: o lista prin care treci cu
mouse-ul nu trebuie sa-si schimbe forma. Intoarcerea la ecranul de lipit
pentru o pereche noua e „+ Nou" in antetul editorului spatiului.

## 2026-12-14 — Resize: tragere ancorata, aplicata o data pe bucla; histerezis la pragul barii

**Context.** Mihai: la resize sacadeaza; jurnalul arata 5 opriri de ~500 ms
in 3 s pe Conectare si bara schimbandu-si latimea de cateva ori pe secunda.
Bancul fara ecran (`masura_resize`) da 6-13 ms pe cadru, si la prag: nu
desenarea Slint costa.

**Alternative.** (a) tragerea pe Win32 direct (`SetWindowPos` o data, cu
pozitie si marime), cu o dependinta noua (`windows-sys`); (b) lasata pe
winit, dar ancorata la apasare, calculata absolut si aplicata o data pe
trecerea buclei; (c) bara schimbata doar la oprirea tragerii.

**Motiv.** (b), fara dependinta noua: elimina delta adunata (cauza
oscilatiei) si grupeaza evenimentele din coada; pozitia se pune doar cand
se schimba, deci dreapta / jos fac un singur apel. Pentru bara, histerezis de
24 px in locul lui (c): bara ramane la regula etapei 44 (sub prag nu incape
lata) si nu mai sare la fiecare pixel; (c) ar lasa ecranul iesit din
fereastra cat se trage.

**Consecinte.** Intre prag si prag + 24 px bara ramane cum era. Tragerea de
stanga / sus face inca doua apeluri (mutare, apoi marime); daca proba pe
Windows arata salt acolo, (a) e pasul urmator.

## 2026-12-14 — Redimensionarea o face sistemul (anuleaza tragerea de mana)

**Context.** Dupa tragerea ancorata (intrarea de mai sus), proba lui Mihai
arata aceleasi opriri: ~550 ms pe pas, 4 in 4 s, „cadru: evenimente +
desenarea Slint". Desenarea e 6-13 ms (`masura_resize`), deci costul e in
drumul mutare + redimensionare cerut de noi la fiecare miscare de mouse.

**Alternative.** (a) `SetWindowPos` direct, cu `windows-sys`; (b)
`resize-border-width` pe fereastra: Slint porneste el, la apasare,
redimensionarea sistemului (`drag_resize_window`), ca la o fereastra cu
rama, si nu lasa apasarea sa ajunga in interfata.

**Motiv.** (b): fara dependinta, fara cod al nostru pe drum, iar pe Windows
reasezarea si desenarea merg in bucla sistemului, cum merg la orice
fereastra cu rama. Anuleaza intrarea „Resize: tragere ancorata..." in partea
cu tragerea (histerezisul barii ramane) si consecinta din 2026-12-07 ca
`monitor::geometrie_trasa` tine minimul: il tine sistemul, din `min-width` /
`min-height` (logici, deci corect la orice scara).

**Consecinte.** `MargineFereastra`, `trage-marginea`, `geometrie_trasa`,
`TragereMargine` au fost scoase: un singur drum de redimensionare. Cat tine
tragerea, pe Windows bucla noastra sta; filtrul winit vede apasarea pe
margine (`monitor::pe_margine`) si spune diagnosticului, care o raporteaza ca
`Tragere`, nu ca sughit. Mutarea din bara de titlu e inca a noastra
(`trage-fereastra`); daca si ea sacadeaza, acelasi drum (`drag_window`).

## 2026-12-14 — Si mutarea din bara de titlu o face sistemul

**Context.** Mihai, dupa redimensionarea lasata sistemului: „fa si mutarea
din bara de titlu tot prin sistem". Mutarea era a noastra: `set_position` la
fiecare miscare de mouse (`trage-fereastra`), acelasi drum care sacada la
redimensionare.

**Alternative.** (a) apasarea ramane in Slint (`TouchArea` din `BaraTitlu`)
si cheama `drag_window`; (b) filtrul winit prinde apasarea pe bara, in
afara butoanelor, cheama `drag_window` si n-o mai da lui Slint.

**Motiv.** (b). Bucla de mutare a sistemului inghite eliberarea butonului:
in (a) zona din Slint ar ramane „apasata" si ar fura urmatorul clic. Asa face
si Slint pentru redimensionare. Dublu-clicul (marire / revenire) se numara
tot in filtru (`DubluClic`), fiindca nici el nu mai ajunge la Slint.

**Consecinte.** `trage-fereastra` si `TouchArea`-ul din `BaraTitlu` au fost
scoase. Zona care muta fereastra e data de shell (`titlu-h`,
`titlu-butoane`); un buton nou in bara de titlu trebuie sa mareasca
`titlu-butoane`, altfel o apasare pe el muta fereastra. Snap-ul si
dezlipirea unei ferestre marite le face sistemul.

## 2026-12-14 — Randarea software se alege explicit (aplicatia desena pe OpenGL)

**Context.** Si cu redimensionarea lasata sistemului, Mihai vedea ~500 ms pe
pas, iar YouTube-ul deschis alaturi sacada o data cu resize-ul. Un profil al
ferestrei reale (winit, sub Xvfb, `masura_resize_winit`) a aratat randarea
femtovg: cu `renderer-femtovg` si `renderer-software` compilate, Slint o ia
singur pe femtovg. `--gpu` alegea femtovg, iar fara el nu se alegea nimic,
deci implicitul **nu** era software, cum spune intrarea din 2026-11-25.

**Alternative.** (a) se scoate `renderer-femtovg` din build; (b) randarea se
alege mereu explicit: software, femtovg doar la `--gpu` / `GMOTION_GPU`.

**Motiv.** (b): pastreaza optiunea de placa video si readuce implicitul
hotarat. Sub Xvfb: software 3,5 ms pe cadru la resize, femtovg 31 ms.

**Consecinte.** Jurnalul sesiunii scrie la pornire `randarea ferestrei
randare=...`; un raport de performanta se citeste intai cu ea. Masuratorile
de pe Windows facute intre etapa 33 si acum (cadre, sughituri) au fost pe
OpenGL, nu pe software.

## 2026-12-14 — STARE.md sub 12 KB: intrarile vechi in etape, capcanele in CRATE.md

**Context.** `STARE.md` ajunsese la 82.908 octeti si 1397 de randuri, desi
antetul lui spune ca acolo sta doar ce git nu poate spune. Sub „Urmatorul pas
concret" erau intrarile datate ale etapelor 31-49, iar randurile 445-866
descriau **meniul de pe tot ecranul, anulat pe 2026-12-05**: un meniu care se
arata o data si dispare nu poate tine starea conexiunii (vezi intrarea din
acea zi, „Navigarea: zone pe o bara laterala").

**Alternative.** Capcanele valabile, ~95, faceau singure 31,5 KB: (a) raman in
`STARE.md`, peste tinta; (b) un fisier nou de capcane per crate; (c) in
`Erori tipice` din `CRATE.md`-ul crate-ului lor.

**Motiv.** (c), ales de Mihai: `CRATE.md` e deja locul unde se cauta „ce se
strica in crate-ul asta". In `STARE.md` raman doar capcanele transversale
(poarta, mediul, Windows).

**Consecinte.** Fiecare intrare datata e acum in jurnalul de lucru al etapei
ei, ca atare; meniul anulat e in `etape/34-tema-spatiala.md`. Capcanele
mutate stau sub `### Capcane` in `Erori tipice`. Sterse, ca expirate: dublul
clic pe randul listei prin `double-clicked` (lista il numara in Rust),
„intai fereastra noua, apoi se ascund celelalte" (fereastra e una singura din
etapa 31), `linii_start_blocuri` (nu mai exista). Sterse, ca dubluri: o etapa
ACTIVA, `mostenire/`, `core` fara I/O (toate in `CLAUDE.md`), conformitatea
care cade, tintele wasm / windows-msvc, discul plin (fiecare scrisa de doua
ori). `CRATE.md`-urile cresc: `app`, `core`, `fereastra` si `diff-obiecte`
erau deja peste 12 KB.

## 2026-12-14 — CLAUDE.md spart: AGENTS.md subtire, regulile pe activitati in docs/agenti/

**Context.** `CLAUDE.md` avea 262 de randuri (12,9 KB) si se incarca intreg
la fiecare sarcina, oricare ar fi ea; acelasi contract trebuie citit si de
alti agenti decat Claude.

**Alternative.** (a) `CLAUDE.md` ramane intreg; (b) un fisier radacina scurt
care trimite, pe declansatoare, la cate un document per activitate (modelul
din `larpcity/larp`).

**Motiv.** (b). `AGENTS.md` tine doar ce priveste orice sarcina: pornirea si
incheierea, cum raspunde asistentul, poarta, ce nu se atinge, arhitectura,
„gata". Restul sta in `docs/agenti/`, mutat fara reformulare. Ca `AGENTS.md`
sa intre sub 6 KB, cinci paragrafe din sectiunile pastrate au plecat si ele,
ca atare, in documentul activitatii lor: lista verificarilor portii si
„verificarea vazuta cazand" in `verificare.md`, `cli`-ul ca acces la tot in
`cod.md`, macheta si capturile in `fereastra.md`, regulile etapei in
`etape.md` (al optulea document, nepus in plan). In text s-a schimbat un
singur rand: „`CLAUDE.md` — asta" a devenit „`AGENTS.md` — asta".

**Consecinte.** `CLAUDE.md` si `GEMINI.md` sunt copii identice ale lui
`AGENTS.md`; se editeaza `AGENTS.md`. Referintele la sectiunile mutate
(„CLAUDE.md §6", „§10", „§3" pentru `cli`, „§0" pentru etapa ACTIVA) arata
acum spre documentul din `docs/agenti/`.

## 2026-12-14 — Bugetul de context, verificat de poarta

**Context.** STARE.md a ajuns la 82 KB desi regula impotriva era scrisa in
capul lui: o regula fara verificare nu tine.

**Alternative.** Pragurile (a) scrise in `verifica.sh`; (b) intr-un fisier
propriu, `praguri.toml`, citit de un singur script pe care il cheama ambele
porti (`verifica.sh`, `verifica.bat`).

**Motiv.** (b): o poarta pe Windows cu alta logica ar fi al doilea motor.
1 KB = 1024 octeti, ca `AGENTS.md` (6.083 octeti) sa intre sub 6 KB. Un
tipar care nu prinde niciun fisier cade, altfel un prag gresit scris ar
trece verde pe multimea goala.

**Consecinte.** La introducere erau peste 12 KB patru `CRATE.md`, nu doar
`fereastra` (cat se stia cand s-a cerut pasul): `fereastra`, `app`, `core`,
`diff-obiecte`, umflate si de capcanele mutate din STARE.md. Toate patru sunt
pe avertisment, dar cu plafon la marimea de azi: un avertisment fara plafon
e un prag dezactivat. Cand unul intra sub prag, poarta cere scoaterea lui de
pe lista.

## 2026-12-14 — CRATE.md tine contractul; detaliul unui element sta langa el, in cod

**Context.** `rust/fereastra/CRATE.md` avea 47,5 KB, peste pragul de 12 KB:
tabelul API avea randuri de proza, iar capcanele mutate din STARE.md adaugau
12,7 KB.

**Alternative.** (a) detaliul trece in cod, ca comentariu pe elementul lui;
(b) un fisier de referinta separat, in afara bugetului; (c) taiere.

**Motiv.** (a), ales de Mihai: comentariul de langa cod se vede cand codul se
schimba; un fisier separat se umfla din nou si ramane in urma. In cod a
intrat doar ce nu spunea deja; istoria (cine, cand, ce etapa) a ramas in
`git log`. Erorile tipice raman in CRATE.md ca „simptom | unde caut", iar
explicatia sta in comentariul din locul aratat.

**Consecinte.** Acelasi drum pentru `app`, `core`, `diff-obiecte`.

## 2026-12-14 — Lucrul trece in GMotion-Agents; `main` doar prin PR

**Context.** Pasul 4 din planul de trecere la agenti: un repo nou,
`QvBnM/GMotion-Agents`, in care agentii lucreaza prin PR-uri. In
`GMotion-rust`, `main` era oglinda varfului (2026-12-07), mutat cu forta de
`main-la-zi.yml` la fiecare push pe `claude/**`.

**Decizie (Mihai).** In `GMotion-Agents`, `main` e protejat: fara push
direct si fara `--force`, intra doar un PR. `main-la-zi.yml` iese (ar cadea
pe protectie si ar muta `main` pe langa PR-uri). PR-urile se unesc cu merge
commit, nu cu squash, ca branch-ul unit sa ramana stramos al lui `main`.
`unelte/ultima-versiune` ia si `main` in socoteala: dupa un merge, el e
ultima versiune, si lucrul porneste de pe el.

**Consecinte.** Regula din `docs/agenti/git.md` s-a inversat: `main` nu mai
e oglinda, e punctul de integrare. In `GMotion-rust` nu se mai lucreaza.

**Actualizarile (Mihai).** Aplicatia le ia din release-ul `ultima` al lui
`GMotion-Agents` (`URL_IMPLICIT`). Repo-ul e public, fiindca aplicatia
descarca fara autentificare; codul era deja public in `GMotion-rust`, cu
acelasi istoric. Alternativa cantarita: build in `GMotion-Agents`, publicat
in `GMotion-rust` cu un token separat. Ar fi tinut repo-ul privat, dar cu un
secret in plus si doua locuri de urmarit. Aplicatiile deja instalate cauta in
`GMotion-rust`: acolo se publica o ultima versiune, cu URL-ul nou, si de la
ea trec singure pe `GMotion-Agents`.

## 2026-12-14 — Actualizarea: doar de pe `main`, dupa teste, semnata, ordonata dupa numar

Auditul Kamikaze (rapoartele stau in afara repo-ului pana se repara
actualizarea; Mihai) a aratat ca actualizarea automata era cea mai slaba
veriga.

- Orice push pe `claude/**` publica direct in `ultima`, fara teste.
- „Mai nou" se hotara dupa data commit-ului, adica dupa ceasul celui care l-a
  facut.
- Nimic nu dovedea ca exe-urile vin de la noi: amprentele leaga exe-ul doar de
  manifest.
- Doua exe-uri se puteau inlocui pe jumatate.

**Ce s-a decis:**

- **Publicarea se face doar de pe `main`.** Pe `main` se ajunge doar prin PR
  (ruleset). Jobul care compileaza ruleaza intai `cargo test`, pe Windows (pana
  acum testele nu rulau niciodata pe Windows), si n-are nici drept de scriere,
  nici secrete. Publica un job separat, care nu compileaza nimic.
- **Ordinea versiunilor se ia dupa numar.** Numarul e cate commit-uri are
  `main` pe prima linie (`git rev-list --count --first-parent`). Nu poate
  scadea, pentru ca `main` nu accepta force-push. Data ramane doar de afisat;
  `data_valida` verifica si limitele (lasa sa treaca `9999-99-99...`).
- **Manifestul e semnat cu Ed25519, in formatul `ssh-keygen -Y sign`
  (SSHSIG).**
  - Cheia privata e secretul `GMOTION_CHEIE_SEMNARE`. A generat-o Mihai si nu
    a trecut prin sesiune.
  - Cheia publica e `rust/platforma/cheie-actualizare.pub`, compilata in
    aplicatie.
  - Alternative cantarite:
    - minisign / PEM cu openssl: Mihai ar fi trebuit sa instaleze unelte pe
      Windows; `ssh-keygen` e in Windows 10+.
    - Authenticode: certificat cu plata; ramane pe termen lung.
  - Verificarea foloseste `ed25519-compact` (autorul lui minisign), un
    singur crate nou, scris doar in Rust si fara dependinte (fara
    `default-features`).
  - Alternative cantarite:
    - `ring` e deja in arbore, dar doar pe Linux (`tiberius` -> `rustls`).
      Pe Windows ar fi adus compilare C si ar fi picat `cargo check` pe
      `windows-msvc` in poarta.
    - `ed25519-dalek` aducea 5 crate-uri noi.
  - Base64 si formatul SSH le scriem noi, in ~60 de linii.
  - Testele semneaza cu o cheie de proba. Aceasta trece prin
    `GMOTION_ACTUALIZARE_CHEIE`, pe care o citesc doar build-urile de
    depanare.
  - **Daca cheia privata se pierde**, aplicatiile instalate nu se mai
    actualizeaza singure. Atunci se publica o versiune cu o cheie noua, iar
    fiecare utilizator o descarca de mana.
- **Inlocuirea se face totul sau nimic.** Toate `.vechi`-urile se sterg
  inainte sa se atinga vreun exe, iar un esec pune inapoi ce s-a inlocuit deja.
- **`curl` se cheama cu `-q`, `--proto =https,file` si `--url`:** fara
  `.curlrc`, fara HTTP simplu, iar un URL care incepe cu `-` nu devine
  optiune.

**Trecerea:** aplicatiile instalate acum (70e9374) nu stiu de semnatura si
compara dupa data. Vor lua prima versiune publicata de pe `main`, care are
data mai noua, iar de la ea incolo cer semnatura si numar.

**Ramas, din audit:**

- Actiunile nu sunt prinse la SHA (K-LIVRARE-3). Nu le pot citi SHA-urile din
  aceasta sesiune. `dtolnay/rust-toolchain` a iesit; a ramas `rustup` direct.
- Un `build.rs` compromis ar produce un exe pe care jobul de publicare il
  semneaza. Semnatura protejeaza release-ul, nu lantul de aprovizionare.
- Workflow-ul din `GMotion-rust` publica inca de pe `claude/**`, pentru
  aplicatiile care n-au trecut pe `GMotion-Agents`.

**Dupa merge (Mihai):** cu actualizarea reparata, rapoartele auditului intra
in repo, in `cercetare/audit-kamikaze-2026-12-14/`, prin PR.

## 2026-12-15 — `--aplica N --la L` fara nimic de adus: refuz, nu stergere

K-CLI-01 din auditul Kamikaze. O diferenta care exista doar in modificata,
aplicata fara `--la`, se sterge. Cu `--la`, `core::aplica_blocuri_la` o
ignora (A2, 2026-11-22: tras peste alt bloc, nu-l sterge pe acela) si
intorcea textul neschimbat, care se salva ca text final.

**Decizia:** `aplica_blocuri_la` intoarce `None` cand niciun bloc n-are ce
aduce; `editare` refuza cu GM-CLI-001 si trimite la `--aplica N` fara `--la`.

**Alternativa respinsa:** ca `--la` sa stearga blocul pe locul lui, ca fara
`--la`. Ar schimba si tragerea din editor (un bloc tras ar disparea), iar
locul dat de om n-ar mai insemna nimic. Refuzul nu schimba editorul.

## 2026-12-15 — Un bloc lasat peste un bloc identic se insereaza, nu il inlocuieste

Restul din K-CLI-02. Editorul (din 2026-11-22, ca v3.4 `renderTargets`) si
`editare --la` inlocuiau orice bloc al Modificatei peste care se lasa
blocul, si unul identic in ambele texte: `--la 1` inlocuia antetul,
`--la` pe o instructiune neschimbata o stergea.

**Decizia (Mihai):** doar o diferenta se inlocuieste; pe un bloc identic
blocul se insereaza inaintea primei lui linii, si in `cli`, si in editor.
Regula sta intr-un singur loc, `core::loc_al_randului` (editorul o calcula
separat).

**Alternative respinse:** sa ramana „orice bloc", cu ajutorul corectat
(antetul stricat il prinde oricum `verifica_text_final`); sa fie protejat
doar antetul.

## 2026-12-15 — Scriptul de deploy verifica tinta la rulare si se opreste de tot

**Context.** K-DEPLOY-1: garda pe amprenta tintei (GM-MOD-012) ruleaza cand
se scrie fisierul; scriptul poate rula zile mai tarziu si suprascria un
hotfix fara semn, iar revenirea il pierdea si ea.

**Alternative.** La o tinta schimbata: (a) RAISERROR + `SET NOEXEC ON`,
nimic nu mai ruleaza; (b) se sare doar obiectul; (c) garda doar in deploy,
nu si in revenire.

**Motiv.** (a), alegerea lui Mihai: aceeasi forma ca celelalte garzi. Garda
accepta versiunea de la plan (sau lipsa, la un obiect nou) si pe cea
deployata, cu sau fara CRLF inainte de `GO`: scriptul se poate relua dupa o
oprire, iar revenirea merge si dupa un deploy partial. Amprenta e
`HASHBYTES('SHA2_256', OBJECT_DEFINITION(...))`, calculata in `core`
(`hashbytes_sha256`, UTF-16LE). **Neprobat pe SQL Server.**

## 2026-12-15 — `$(` in codul unui obiect: refuz la scriere (GM-MOD-020)

**Context.** K-DEPLOY-4: `sqlcmd` executa liniile de comanda (`:!!`, `:r`,
`EXIT`...) si inlocuieste `$(X)` oriunde, si in siruri.

**Alternative.** Pentru `$(`: (a) refuz; (b) antetul cere `sqlcmd -x`, iar
`$(` trece (SSMS in modul SQLCMD l-ar inlocui totusi).

**Motiv.** (a), alegerea lui Mihai: rar in T-SQL, iar un sir se rescrie
`'$' + '('`. Comenzile se refuza oricum. Regula e una, in
`core::lexer::linii_sqlcmd`, folosita si de `script::analizeaza`.
`GM-MOD-019` e comentariul bloc neinchis (K-DEPLOY-3).

## 2026-12-15 — `-o` egal cu intrarea: refuz; alt fisier se suprascrie ca pana acum

**Context.** K-CLI-04: `export`, `plan`, `instantaneu -o` scriau si peste
instantaneul de intrare.

**Alternative.** (a) refuz doar cand iesirea e intrarea (GM-CLI-010);
(b) refuz pe orice fisier existent, cu `--suprascrie`.

**Motiv.** (a), alegerea lui Mihai: comenzile folosite azi raman la fel.

## 2026-12-15 — Fisierele GMotion se scriu dintr-un singur loc

**Context.** K-CLI-03: `Instantaneu::scrie` (in `db`) avea propriul temporar
cu nume fix si `rename`, deci inlocuia linkuri si fisiere speciale.

**Alternative.** (a) `scrie_atomic` in `db`, cu `platforma` dependenta de
`db`; (b) `scrie_atomic` ramane in `platforma` (public), iar `db` da doar
textul (`Instantaneu::in_json`).

**Motiv.** (b): fara dependinta noua, iar `platforma` scria deja sesiunile
si configurarea asa. Refuza o tinta care exista si nu e fisier obisnuit.

## 2026-12-15 — Planul de deploy se leaga de aprobare prin amprenta (GM-MOD-021)

**Context.** K-DEPLOY-11: `plan.json` n-avea integritate; un pas adaugat
sau scos dupa aprobare trecea de garda, care vede doar amprentele din fisier.

**Alternative.** (a) `plan` arata o amprenta, `deploy --plan` o cere
(`--amprenta`); (b) amprenta aratata, `--amprenta` optional; (c) doar
avertisment.

**Motiv.** (a), alegerea lui Mihai. Rularea `deploy --plan` cere acum
argumentul nou. Mesajul de refuz nu spune amprenta planului de acum, ca sa
nu poata fi copiata peste aprobare.

## 2026-12-15 — Modulele semnate: avertisment, nu re-emitere

**Context.** K-DEPLOY-13: `CREATE OR ALTER` scoate semnatura (`ADD
SIGNATURE`), iar revenirea n-o reface.

**Alternative.** (a) avertisment precis, din `sys.crypt_properties`;
(b) `ADD SIGNATURE` re-emis in script (merge doar cu cheia protejata de
DMK; cu parola, scriptul cade); (c) refuz.

**Motiv.** (a), alegerea lui Mihai. `Obiect::semnat` e camp nou, optional
in instantaneu (`false` in cele vechi). Neprobat pe SQL Server.

## 2026-12-15 — Comentariul `--` se inchide si la CR singur

**Context.** K-CORE-8: lexerul inchidea `--` doar la `\n`, deci un `DROP`
dupa un CR singur era comentariu pentru `script::analizeaza`, dar cod pentru
`normalizeaza`.

**Alternative.** (a) `--` se inchide si la CR singur, NEL, U+2028, U+2029,
ca `GO` in `linii_go`; (b) lexerul ramane, `analizeaza` avertizeaza.

**Motiv.** (a), alegerea lui Mihai: un singur raspuns, in lexer. `\r\n`
ramane cum era (`\r` in comentariu), ca sa nu se schimbe nimic pe textele
obisnuite; fixture-ul de referinta e neschimbat. Neprobat pe SQL Server.

## 2026-12-15 — Evidentierea pe cuvinte are plafon; peste el, blocul intreg

**Context.** K-CORE-10: `SequenceMatcher` pe tokeni e patratic pe o linie
lunga cu tokeni repetati (un `IN (...)` mare tinea editorul zeci de secunde).

**Alternative.** (a) plafon de pasi, blocul marcat intreg, numarat in
`blocuri_fara_cuvinte`; (b) alt algoritm de diff, fara paritate cu v3.4.

**Motiv.** (a), alegerea lui Mihai: sub plafon rezultatul ramane al v3.4.
Plafonul (6 milioane de pasi) e pe pasi, nu pe produs: un bloc normal de
1600 de linii face ~4,7 milioane si isi pastreaza evidentierea.

## 2026-12-15 — „Verifica pe server" refuza codul care isi schimba modul

**Context.** K-PLATFORMA-19: codul ruleaza dupa `SET NOEXEC ON`; un `SET
NOEXEC OFF` in el ar rula restul pe server.

**Alternative.** (a) refuz inainte de trimitere (`GM-DB-018`, cod nou, nu
`013`: alt motiv); (b) totul intr-o tranzactie cu `ROLLBACK`.

**Motiv.** (a): ce recomanda auditul, si nu cere server ca sa fie sigur.
(b) nu acopera comenzile care nu se pot intoarce (`SHUTDOWN`, `xp_cmdshell`).

## 2026-12-16 — Restul auditului Kamikaze: coduri noi si alegeri de confirmat

**Context.** Gasirile MEDIU, MIC si COSMETIC ramase (PR #13-#17), reparate
fara Mihai de fata. Unde raportul lasa mai multe variante, s-a ales cea mai
conservatoare; fiecare e numita in PR-ul ei ca „decizie de confirmat".

**Coduri.** `GM-CLI-011` nou (scrierea pe stdout a esuat; K-CLI-07).
`GM-PLAT-017` nou (exe-ul are alt nume decat cel publicat; K-PLATFORMA-6).
`GM-PLAT-016` retras odata cu `retea::port_deschis` (K-PLATFORMA-25); nu se
refoloseste.

**Alegeri care schimba o decizie mai veche (de confirmat).**
- K-CORE-14 schimba C2 (2026-11-22): in siruri, capetele de rand conteaza la
  identitate; scorul nu le vede, deci paritatea ramane.
- K-LIVRARE-19: `cargo deny` intra in poarta, sarit cand lipseste; nu e in
  CI. E unealta noua (sectiunea 7): ramane de decis daca intra in CI si ce
  se face cu rustls 0.21 (prin tiberius), serde_json, url si crate-urile
  retrase pe care le raporteaza azi.
- K-LIVRARE-20: testele ruleaza si in profilul release in CI (15-30 min in
  plus). Testele care cer `file://` si cheia de proba ruleaza doar la
  depanare; in release, un test cere refuzul lor.

**Motiv.** Mihai a cerut toate gasirile reparate, in PR-uri pe care le
revizuieste el; alegerea conservatoare se poate intoarce fara pierdere de
date.

## 2026-12-16 — Echipa de PR-uri: tester, manager, unire fara Mihai

**Context.** Mihai verifica si proba de mana fiecare PR; probele pe SQL
Server le facea el. A cerut o echipa: un manager care verifica PR-urile si
cineva care le testeaza (etapa 50).

**Alternative.** (a) pe GitHub, automat la fiecare PR; (b) agenti porniti la
cerere intr-o sesiune. Pentru unire: (a) managerul doar recomanda; (b) se
uneste singur cand totul e verde.

**Decizie (Mihai).** Pe GitHub, automat (`.github/workflows/echipa.yml`);
testerul pe SQL Server real; unirea fara Mihai. Unirea o face un pas fix, nu
agentul: CI verde, probele fixe verzi, verdictul managerului „unire", PR-ul
al proprietarului si nemodificat de la testare. Mihai aproba la final, pe
forma finala; pana atunci echipa decide ce ajunge in release, iar deciziile
luate in locul lui (sectiunea „Decizii de confirmat" a PR-ului) le judeca
managerul si le strange in issue-ul „Decizii pentru revizuirea finala".
Managerul spune „asteapta" doar la ce nu se poate intoarce. Workflow-ul ruleaza pe `workflow_run`, deci mereu din `main`: un
PR nu-si poate schimba managerul sau conditiile.

**Consecinte.** Regulile de pe `main` nu cer CI verde; conditia e in pasul
de unire. O unire facuta cu tokenul jobului nu porneste alte workflow-uri,
deci pasul porneste publicarea explicit (`workflow_dispatch` pe `main`).
Agentii (testerul si managerul) consuma din abonamentul lui Mihai, prin
`CLAUDE_CODE_OAUTH_TOKEN`.
Probele pe care le facea Mihai pe SQL Server intra in `unelte/proba-sql.sh`;
ce cere Windows sau fereastra ramane la el.

## 2026-12-16 — Deploy pe forma de SQL Server 2008

**Context.** Mihai: compatibil de la SQL Server 2008 incoace, aceeasi forma de
script pe toate versiunile (etapa 51). Scriptul cerea 2016 SP1 (`CREATE OR
ALTER`), iar garda folosea `HASHBYTES('SHA2_256')` (din 2012, limitat la 8000
de octeti pana in 2016).

**Alternative.** Pentru garda: (a) hash pe bucati; (b) comparatia textului
pus in script; (c) forme diferite pe versiune. Pentru hash: SHA1 (`sha1`,
RustCrypto), MD5 (tot o dependinta), o implementare scrisa de mana.

**Decizie (echipa, de confirmat la final).** O singura forma: ciot creat prin
`EXEC` daca obiectul lipseste, apoi `ALTER`. Garda: `HASHBYTES('SHA1')` pe
bucati de 8000 de octeti din `varbinary` (colatia `_SC` nu le schimba),
hash-urile lipite. (b) ar fi pus codul in literale, unde sqlcmd interpreteaza
`$(..)` si `GO`, si ar fi facut scriptul de 3-4 ori mai mare. Dependinta noua
`sha1 = "0.10"` in `diff-obiecte` (aceeasi familie ca `sha2`), nu in `core`.
Ciotul e de acelasi fel ca obiectul (trigger pe acelasi parinte, cu acelasi
moment si evenimente); ciotul unei proceduri si al unui INSTEAD OF da eroare
daca e chemat, ca sa nu inghita scrieri; al unui AFTER e gol. Garda accepta
si amprenta ciotului, ca o rulare repetata si revenirea sa mearga dupa un
`ALTER` cazut. Garda de versiune refuza doar sub 10.0, scrisa sa opreasca si
pe 2000/2005. `core::hashbytes_sha256` scos.

**Consecinte.** SHA1 e aici amprenta, nu securitate: garda prinde o schimbare
facuta de mana, nu un atacator. Semnaturile se pierd tot la `ALTER`
(K-DEPLOY-13, avertismentul ramane). Un test refuza constructiile de dupa
2008 in tot ce trimitem serverului. 2008 / 2012 reale le probeaza Mihai cu
`unelte/proba-sql.sh`.

## 2026-12-16 — Exe pentru Windows 7; actualizarea descarca din program, nu prin curl.exe

**Context.** Mihai vrea aceleasi exe-uri de la Windows 7 / Server 2008 R2
pana la Windows 11, mai ales pe serverele vechi cu SQL Server (etapa 51).
Tinta `x86_64-pc-windows-msvc` cere Windows 10. `curl.exe` exista doar de la
Windows 10 1803 / Server 2019; pe 2008 R2 / 2012, SChannel are TLS 1.2 oprit
implicit si magazinul de certificate e vechi. `gmotion-ui.exe` lega static
`GetDpiForMonitor` (`shcore.dll`, Windows 8.1+) si nu pornea pe Windows 7.

**Alternative.** Pentru descarcare: WinHTTP / SChannel (zero dependinte, dar
acelasi TLS invechit); `ureq` implicit (aduce `aws-lc-rs`: cmake si NASM);
`rustls-rustcrypto` (0.1.0-pre, neauditat); `rustls-graviola` (cere AVX2,
lipsa pe procesoarele vechi); `reqwest` (tokio si hyper pentru un GET);
`ureq` + `rustls` cu `ring`.

**Decizie (echipa, de confirmat la final).** Exe-urile publicate se
construiesc pentru `x86_64-win7-windows-msvc`, cu nightly-ul prins in
`unelte/nightly-win7.txt`, `-Z build-std` si `crt-static`; testele raman pe
stable. CI-ul verifica importurile exe-ului (`unelte/importuri-win7.py`) si
il porneste. `GetDpiForMonitor` se cauta la rulare. In `platforma`,
`Https` (`ureq` 3 + `rustls` 0.23 cu `ring` + `webpki-roots`) inlocuieste
`Curl` sub acelasi `Descarcator`, cu aceleasi garantii (doar `https://`,
si la redirectionari; timeout-uri si reincercari ca la curl; plafon de
marime; semnatura, marimea si SHA-256 neschimbate). Dependinte noi: ureq,
ureq-proto, http, httparse, rustls, rustls-webpki, webpki-roots, ring,
untrusted, subtle, zeroize, utf8-zero. `ring` are cod C (`cl.exe` pe
Windows; poarta pe Linux il compileaza cu `clang-cl`, sau sare pasul si o
spune). Ales conservator: doar radacinile incluse (nu si magazinul Windows),
proxy doar din `HTTPS_PROXY` / `ALL_PROXY` / `HTTP_PROXY` (nu din setarile
Windows). `unelte/construieste-win7.bat` scos: CI-ul face acelasi lucru.
Inlocuieste, partial, decizia din 2026-12-04 (curl).

**Consecinte.** Radacinile se innoiesc doar odata cu exe-ul. Un proxy de
firma care intercepteaza HTTPS e refuzat, cu mesaj care spune asta.
Integritatea nu depinde de TLS: manifestul e semnat. `ring::default_provider`
e marcat depreciat in rustls (lipsa schimbului post-cuantic): `allow` cu
motivul in cod. Legarea win7 si importurile se vad doar in CI; pornirea pe
Windows 7 / Server 2008 R2 real o probeaza Mihai. README-ul ramane „Windows
10/11" pana atunci.

**Completare (aceeasi zi).** Primul CI pe win7 a aratat ca `gmotion-ui.exe`
importa `combase.dll` si `api-ms-win-core-winrt-error-l1-1-0.dll`, prin
`windows-core` 0.62 (adus de `fontique`, fonturile lui Slint). Alternative:
`--cfg windows_slim_errors` (scoate doar `RoOriginateErrorW`, si doar din
CI); fontique fara DirectWrite (nu exista optiunea); incarcare intarziata.
Ales: incarcare intarziata (`rust/app/build.rs`) plus
`__pfnDliFailureHook2` (`rust/app/src/win7.rs`), chemat doar cand incarcarea
cade: `combase.dll` -> `ole32.dll` (aceleasi functii pe 7),
`RoOriginateErrorW` -> o functie goala. Pe Windows 8+ nu se schimba nimic.
`importuri-win7.py` accepta doar aceste functii, doar intarziat.

## 2026-12-16 — CI: compilarile in paralel, iar documentatia nu compileaza

**Problema.** Un PR astepta ~54 de minute de runner Windows (masurat pe #20):
`cargo test --release` 36 min, win7 `build-std` 7,7 min, testele debug 7,4 min
— toate in serie, intr-un singur job, si la fel si pentru un PR care schimba
doua fisiere `.md` (#21). Mihai, 2026-12-16: timpul si costul se duc repede.

**Decizie.** Doua schimbari care nu scad acoperirea:

1. Un job `schimbari` compara caile schimbate (fata de baza PR-ului, sau de
   commit-ul dinainte pe `main`). Daca sunt doar `*.md`, `docs/`, `etape/`
   sau `cercetare/`, cele trei joburi de compilare se sar. Cand nu se stie
   fata de ce sa compare (`workflow_dispatch`, un `before` care lipseste),
   **se compileaza** — a sari din nesiguranta ar lasa cod netestat sa ajunga
   pe `main`.
2. Jobul `windows` se desparte in `teste`, `teste-release` si `exe-win7`, pe
   runnere separate, in paralel. Asteptarea devine cat cel mai lung dintre
   ele (~37 min); minutele consumate raman cam aceleasi. `publica` cere acum
   toate trei verzi.

**Consecinte.** Un PR sau un merge doar de documentatie nu mai publica: numarul
versiunii (commit-urile de pe prima linie a lui `main`) creste, dar release-ul
ramane cel de dinainte pana la urmatoarea schimbare de cod. Asta e si corect
— nu are ce sa se schimbe in exe. Profilul exact de livrare ramane probat la
fiecare PR (K-LIVRARE-20): a treia varianta propusa — profil cu `lto = "thin"`
pentru teste, sau profilul exact doar pe `main` — nu s-a facut; e singura
care ar fi scazut acoperirea, si ramane deschisa daca 37 de minute sunt inca
prea multe.

## 2026-12-16 — Viteza pe masini fara placa video: ce s-a taiat din ce se vede

**Problema.** Mihai, 2026-12-16: pe un Windows Server fara placa video
imaginea pare sacadata, si cu exe-ul 471 (randarea software aleasa explicit
din etapa 49). Auditul de viteza (51 de gasiri,
`cercetare/audit-viteza-2026-12-16/`) a aratat ca un cadru **plin** in
randarea software costa 12-38 ms chiar pe masina de dezvoltare, deci orice
lucru care cere cadre pline se vede ca sacadare.

**Decizii (Mihai, aceeasi zi).** Trei reparatii schimba ce se vede:

1. **Intro-ul de la pornire: scurtat.** Tinea 14,95 s, cu 23-26 ms pe cadru
   masurati inca din etapa 43. Povestea ramane intreaga, dar ceasul
   inmulteste timpul real cu `intro::VITEZA`, ca sa incapa in
   `intro::DURATA` = 3 s. Tempoul se schimba dintr-o singura constanta.
2. **Tranzitia dintre ecrane: taiata** (`DURATA_TRANZITIE_MS` = 0). Cat
   tinea, ambele ecrane erau vizibile si se desenau complet, cu alfa, la
   fiecare cadru.
3. **Rotirea marcii din bara: oprita cand fereastra nu e in fata.** Mergea
   la 12 cadre/s la nesfarsit, oprita doar de minimizare, deci aplicatia nu
   statea niciodata linistita, iar pe RDP trimitea cadre fara ca nimeni sa
   atinga nimic. Acum se uita si la `Focused` / `Occluded` din winit.

**Consecinte.** Repausul adevarat (0 cadre, etapa 33) se intoarce si cand
fereastra e doar acoperita sau in spate. Intrarea in editor nu mai costa un
cadru plin de tranzitie. Restul reparatiilor de viteza nu schimba nimic din
ce se vede.

## 2026-12-17 — Bara laterala porneste goala; designul isi ia etapa lui, in trei pasi

**Context.** Auditul de viteza (K-VIT-DATE-1) a aratat ca pornirea citeste si
parseaza **toate** sesiunile de pe disc pe firul ferestrei, inainte de primul
cadru: cu zece comparari mari inseamna sute de milisecunde in care nu exista
nicio fereastra. Partea mecanica (citirea fara copia in adanc a arborelui
sesiunii) s-a facut fara sa intrebe nimeni: nu schimba nimic din ce se vede.
Restul schimba.

**Alternative.** (a) se lasa ca acum: fereastra apare dupa ce e gata lista;
(b) lista se taie la primele N sesiuni; (c) bara laterala porneste goala si se
umple de pe un fir de lucru, dupa primul cadru.

**Motiv.** Mihai a ales (c). (b) ar fi ascuns comparari vechi fara sa
spuna, si contrazice decizia de la etapa 41 („toate, bara le stivuieste").
Celelalte locuri care refac lista (o sesiune salvata, una stearsa) raman pe
firul ferestrei: acolo exista deja o lista pe ecran si nu asteapta nimeni
primul cadru.

**Consecinte.** La pornire bara e goala cateva zeci de milisecunde. Daca
citirea cade, bara ramane goala si se scrie in jurnal: o comparare veche care
nu se poate citi nu opreste lucrul.

**In plus, acelasi mesaj.** Designul ferestrei isi ia etapa proprie
(`etape/54-design-fereastra.md`), cu trei roluri separate, in ordine: un
kamikaze dedicat numai designului, altcineva care repara gasirile, si o a
treia trecere care verifica daca reparatiile tin si daca n-au adus alte
probleme. Motivul lui Mihai: „sa fac totul bine si fara greseli". Separarea
rolurilor e aceeasi regula ca la echipa de PR-uri (etapa 50): cine a scris nu
e cine aproba.

---

## 2026-12-17 — `futures-util` dependinta directa in `rust/db`

**Context.** K-VIT-DATE-3: a doua interogare pe baza intoarce un rand pe
**coloana**, nu pe tabel — sute de mii de randuri pe o baza CharismaERP.
`into_first_result()` le strangea pe toate intr-un `Vec<Row>` inainte de
conversie, deci varful de memorie era „randuri brute + obiecte convertite" in
acelasi timp. Paginarea, nu procesorul, e cea care se simte ca sacadare.
Consumul rand cu rand cere `into_row_stream()`, al carui `BoxStream` nu poate
fi citit fara trasatura `Stream`.

**Alternative.** (a) `futures-util` ca dependinta directa; (b) doar
`futures-core` si un `poll_next` scris de mana; (c) fara flux, numai taierea
alocarilor.

**Motiv.** (a). Nu intra nicio cutie noua in arbore: `futures-util` era deja
acolo, ca dependinta a lui tiberius, deci nu creste nici suprafata de
aprovizionare, nici MSRV-ul. (b) ar fi insemnat cod nesigur de polling scris
de mana pentru acelasi rezultat. (c) lasa pe masa exact jumatatea care
conteaza: varful de memorie. Luata cu `default-features = false`, features
`["std"]`, adica doar `Stream` / `TryStreamExt`.

## 2026-12-17 — DATE-3: partea de SQL nu se face fara „da"-ul lui Mihai

**Context.** Auditul propunea, pe langa taierea alocarilor, scoaterea lui
`modify_date` / `create_date` din randul de coloana (unde se repeta de zeci de
ori pe tabel) intr-o a treia interogare mica pe baza.

**Alternative.** (a) numai partea Rust, SQL-ul neatins; (b) si SQL-ul, in
acelasi pas; (c) amandoua, dar SQL-ul pe un branch separat.

**Motiv.** (a). Doua motive, nu unul. Primul e regula: o reparatie care
schimba ce se citeste de pe server se intreaba, nu se decide singura. Al
doilea e tehnic si trage in aceeasi directie: DATE-2 tocmai a facut citirea
bazelor in paralel, deci un dus-intors in plus **pe fiecare baza** se
inmulteste cu numarul de baze, iar castigul e numai de retea si nu se poate
masura in container, fara SQL Server. Ordinea corecta e deci invers decat
pare: intai se probeaza pe serverul lui Mihai daca a doua interogare domina,
si abia apoi se schimba forma ei.

**Consecinte.** Partea Rust (cea masurabila aici) e facuta si masurata: 149 ->
23,9 ms, 3.168.351 -> 430.017 alocari, 97 -> 13 MB pe 200.000 de randuri de
coloana. Ce ramane de probat la Mihai e in jurnalul etapei 52.

## 2026-12-17 — Verificarile de documente nu vad rezultatul unei uniri

**Context.** La pornirea sesiunii, poarta era rosie pe `main` fara ca vreun
PR sa fie vinovat: `STARE.md` avea 12.674 octeti fata de pragul de 12.288. #27
a marit sectiunea „Urmatorul pas", #28 a adaugat o capcana peste, si niciunul
n-a vazut suma — gata lui #28 a rulat pe `main`-ul de dinainte de #27, iar pe
`main` jobul `teste` (care tine `verifica.sh`, deci si verificarea bugetului
de context) e **sarit** cand schimbarea e doar documentatie.

**Alternative.** (a) se ridica pragul; (b) se scurteaza documentele; (c) se
schimba CI-ul, ca `verifica.sh` sa ruleze si pe un merge doar de documentatie.

**Motiv.** (b) acum, fiindca pragul exista tocmai ca documentele sa nu se
umfle, iar ridicarea lui ar fi fost reparatia care anuleaza verificarea. Din
`STARE.md` a iesit paragraful de istoric — incalca chiar regula scrisa in
capul fisierului („istoricul a ceea ce s-a facut e in `git log`") — si
recapitularea lui #27 s-a redus la o linie. `rust/db/CRATE.md` era la
**exact** 12.288 din 12.288, deci orice adaugare il rupea: detaliul lui
`verifica_cod` a trecut in antetul functiei din `sqlserver.rs`, unde ii era
locul oricum.

**Consecinte.** (c) ramane nefacut si e decizia lui Mihai: capcana
documentata „un PR doar de documentatie nu compileaza si nu publica" are o a
doua fata, nescrisa pana acum — nici verificarile de documente nu ruleaza pe
rezultatul unirii, deci doua PR-uri fiecare verde pot da un `main` rosu. Cat
timp ramane asa, cine porneste o sesiune trebuie sa ruleze poarta inainte de
orice, exact cum cere sectiunea 0.

## 2026-12-17 — Corectie: poarta nu ruleaza deloc in CI (anuleaza intrarea de mai sus)

**Context.** Intrarea „Verificarile de documente nu vad rezultatul unei uniri",
scrisa cu cateva ore mai devreme in aceeasi zi, explica gresit de ce `main`
ajunsese peste pragul de context fara ca CI-ul sa prinda. Spunea ca jobul
`teste` „tine `verifica.sh`" si ca e sarit la o schimbare doar de
documentatie. Ambele jumatati sunt false, verificate acum in workflow si in
jurnalele rularilor:

1. **`unelte/verifica.sh` nu apare in niciun workflow.** CI ruleaza
   `cargo test` in debug si in release, build-ul pentru Windows 7 cu
   `importuri-win7.py`, si publicarea. Atat. Deci bugetul de context,
   diacriticele, sincronizarea `CRATE.md` / api-hash, directia dependentelor,
   MSRV-ul, verificarile pe `.slint`, paritatea cu motoarele Python si JS si
   „`mostenire/` nemodificat" **nu se verifica nicaieri in afara masinii pe
   care cineva ruleaza poarta cu mana**. Asta e adevarata cauza, si e mult mai
   larga decat ce scria: nu e vorba de un job sarit, ci de verificari care nu
   sunt in CI deloc.
2. **Unirea lui #28, desi doar documentatie, a compilat si a publicat** —
   numarul 476. Nu prin jobul `schimbari`, ci pentru ca managerul porneste
   workflow-ul cu `workflow_dispatch` (un push facut de bot nu porneste
   workflow-uri, vezi etapa 50), iar pornirea manuala intra pe ramura „nu stiu
   fata de ce sa compar: compilez". Deci capcana „un PR doar de documentatie
   nu compileaza si nu publica" **nu se aplica unirilor facute de echipa**.

**Alternative.** (a) se adauga `verifica.sh` in CI, ca job propriu; (b) ramane
cum e, cu poarta rulata de mana inainte de fiecare commit; (c) se muta in CI
doar verificarile ieftine (buget, diacritice, api-hash), restul raman locale.

**Motiv.** Deocamdata (b), fiindca Mihai a spus „nu acum" la schimbarea CI-ului
cand intrebarea era pusa gresit, ca o gaura ingusta despre documentatie. Acum
intrebarea e alta si merita pusa din nou: nu „sa ruleze poarta si la un merge
de documentatie", ci „sa ruleze poarta in CI, macar o data". Pana atunci,
sectiunea 0 din `AGENTS.md` — ruleaza poarta inainte de orice — nu e o
formalitate, e singura plasa.

**Consecinte.** Afirmatia din descrierea PR #29 si din commit-ul lui despre
„jobul `teste` e sarit" ramane in istoric, gresita; asta o anuleaza. Numarul
publicat corect e 476, nu 475: 475 a fost doar starea de dupa unirea lui #27,
vazuta inainte ca rularea pentru #28 sa se termine.

## 2026-12-17 — Notele release-ului, din sectiunile „Pentru utilizator"

**Context.** Mihai, 2026-12-17: „la fiecare release sa trecem ce am
imbunatatit". Pana acum notele erau un text fix — numarul, commit-ul, data si
cum se descarca — identic la fiecare publicare. Cererea nu fusese scrisa
niciodata nicaieri, de asta se pierduse.

**Alternative.** (a) titlurile commit-urilor de la publicarea trecuta incoace;
(b) sectiunea „Pentru utilizator" a PR-urilor unite; (c) un fisier de noutati
scris de mana.

**Motiv.** (b), alegerea lui Mihai, si cea cu raportul cel mai bun: textul
exista deja, e scris pentru utilizator si nu pentru programator, si trece
oricum prin revizuirea echipei inainte de unire. (a) ar da zgomot („fmt",
„repara testul"); (c) ar fi inca un document de tinut la zi, adica inca un
document care ramane in urma.

**Consecinte.** Formatarea sta in `unelte/note-release.py`, nu in YAML, ca sa
poata fi probata fara GitHub: unealta primeste PR-urile ca JSON si scrie
markdown, iar workflow-ul face partea cu reteaua (ce PR-uri intra, de unde se
iau). Are probe proprii (`--probe`), rulate de poarta la „notele de release" —
codul asta ruleaza o singura data, in publicare, unde o greseala se vede
tarziu. Un PR fara sectiunea „Pentru utilizator" intra cu titlul lui: mai bine
o linie seaca decat o gaura in lista. Daca aflarea PR-urilor cade, notele ies
fara lista de schimbari si publicarea merge mai departe — un changelog nu
opreste un release. Si corpul PR-ului ajunge in note **prin fisier**
(`--notes-file`, `-F body=@...`), nu printr-o variabila de shell: e text
liber, iar intr-un sir cu ghilimele duble un `$(...)` s-ar executa pe runner.

---

## 2026-12-17 — Trei carlige din kitul de tokeni, restul respins

**Context.** Mihai a trimis `cc-token-kit`, un set de setari de optimizare
pentru Claude Code: un `CLAUDE.md` de disciplina a contextului, `.claudeignore`,
cinci carlige, trei subagenti (`scout`, `test-writer`, `reviewer`) si delegare
catre un model extern ieftin (`gemini` / `ollama`).

**Alternative.** (a) se instaleaza ca atare; (b) nu se ia nimic, regulile
noastre acopera deja subiectul; (c) se iau doar piesele care impun mecanic o
regula pe care proiectul o are deja scrisa.

**Motiv.** (c). Partea de text a kitului e deja la noi, si mai strans:
citirea pe intervale prin `HARTA-COD.md`, raspunsul minimalist, bugetul de
context. Diferenta e ca al nostru e **verificat** (`praguri.toml` +
`unelte/buget.py` in poarta), nu doar cerut; „keep this file under 120 lines"
scris in capul unui fisier e exact cum a ajuns `STARE.md` la 82 KB. In schimb
doua reguli ale noastre se respectau numai din memorie, iar memoria unei
sesiuni porneste de la zero: pasul 0 de pornire (o zi de lucru pe versiune
veche, 2026-11-23) si citirea pe intervale. Alea doua au devenit carlige.

Respinse, cu motiv: `CLAUDE.md`-ul kitului (e copie octet cu octet a lui
`AGENTS.md`, impusa de poarta — ar fi facut-o rosie); `.claudeignore`
(`permissions.deny` e mecanismul care chiar blocheaza, restul se suprapune cu
`.gitignore`); carligul `Stop` cu „ruleaza /clear" (contrazice incheierea de
sesiune: `stare.sh`, `STARE.md`, jurnalul etapei, push); `post-edit.sh` (e
`npm run lint:fix`, iar `cargo fmt` il prinde poarta); `test-writer` si
`reviewer` (teste scrise de un model ieftin intr-un proiect a carui dovada de
corectitudine e paritatea cu `mostenire/`); `delegate.sh` — generare mecanica pe
un model extern e fix mecanismul prin care au divergat cele doua motoare din
v3.4, plus ca ar trimite cod in afara. `scout` ramane nedecis: `HARTA-COD.md`
plus `grep` acopera aproape tot „unde e X".

**Consecinte.** `.claude/settings.json` intra in repo (setarile locale, nu:
`.claude/settings.local.json` e in `.gitignore`). Un carlig nu da verde si nu da
rosu — nu inlocuieste poarta; cand se schimba, se incalca o data dinadins,
ca orice verificare (`docs/agenti/verificare.md`).

---

## 2026-12-17 — Un release pe versiune, cu numarul cu punct (`v4.78`)

**Context.** Mihai, vazand pagina release-ului `ultima` de pe telefon: „sa nu
mai fie toate asset-urile la gramada". Erau opt asset-uri intr-o lista — doua
exe sub nume fixe, doua perechi numerotate (versiunea de acum si cea de
dinainte), manifestul si semnatura — plus doua arhive de cod puse de GitHub.
Nu cresteau (perechea veche se stergea la fiecare publicare), dar se citeau ca
o gramada. Intrebarea statea deschisa in `etape/53-un-singur-exe.md`.

**Alternative.** (a) un release pe versiune, cu nume fixe; (b) acelasi release
`ultima`, dar fara perechea numerotata a versiunii dinainte (sase asset-uri);
(c) doar scris regula si un pas de curatare, fara schimbare vizibila.

**Motiv.** (a), alegerea lui Mihai. Numele cu numar existau ca sa nu se
inlocuiasca niciodata un asset la care se uita un manifest publicat
(K-LIVRARE-21). Cu un release pe versiune problema dispare din alt capat:
URL-ul e deja unic, release-ul se naste ciorna cu toate cele patru fisiere in
el si se publica dintr-o bucata, deci nu exista clipa in care manifestul nou
sa arate spre un exe care inca nu e acolo. Raman patru asset-uri cu nume
fixe. (b) ar fi lasat sase si tot o lista; (c) nu schimba nimic din ce vede
omul.

**Numarul cu punct** (Mihai, in aceeasi conversatie): 478 se scrie `4.78` —
tag `v4.78`, titlu „GMotion 4.78". Continua numerotarea v3.4 a Python-ului
din `mostenire/`. Formatarea sta intr-un singur loc,
`unelte/note-release.py --doar-versiune`, cu probe; manifestul si comparatia
raman pe intregul `numar`, punctul e doar pentru ochi.

**Consecinte.** `URL_IMPLICIT` trece pe
`releases/latest/download` — link stabil spre release-ul marcat „Latest", cu
nume fixe. Aplicatiile de pana la 4.78 au compilat in ele
`releases/download/ultima/`, deci release-ul `ultima` ramane ca **punte**: la
fiecare publicare primeste aceleasi patru fisiere, fara „Latest", si se
sterge cand nu mai e nicio instalare veche. Manifestul nu mai scrie campul
`descarca` (codul il citeste mai departe, pentru manifestele vechi). La prima
publicare dupa schimbare, asset-urile numerotate din `ultima` se sterg: o
aplicatie care tocmai atunci era la jumatatea descarcarii unuia ia o eroare si
reincearca mai tarziu — nu instaleaza nimic gresit (GM-PLAT-014). Regula, cu
lista exacta de asset-uri, in `docs/agenti/git.md`, sectiunea 8b.

---

## 2026-12-17 — `scout` intra, pragul de 600 de linii ramane

**Context.** Cele doua lucruri lasate nehotarate la intrarea carligelor
(intrarea de mai sus): subagentul `scout` din kit si pragul la care carligul de
citire blocheaza fisierul intreg.

**Motiv.** Mihai, 2026-12-17: pragul ramane 600, `scout` se adauga. Teama era
ca `scout` devine a doua cale pentru aceeasi treaba, langa `HARTA-COD.md` —
asa ca nu e o cale paralela: fisierul lui ii impune aceeasi ordine ca
sectiunea 0 (harta, `HARTA.md` pentru un simptom, `CRATE.md`, si abia apoi
`grep`), citire pe intervale, si un format de raspuns cu referinte
fisier:linie, fara blocuri de cod. Nu editeaza si nu propune reparatii.

**Consecinte.** `.claude/agents/scout.md`, pe `haiku`, cu `Read`, `Grep`,
`Glob`, `Bash`. Carligul de citire se aplica si in contextul lui, fiindca
`PreToolUse` nu tine de cine cere. Cand raspunsurile lui ies pe langa — alt
format, fisiere intregi, propuneri — se scurteaza fisierul agentului, nu se
adauga reguli in `AGENTS.md`.

---

## 2026-12-18 — Jurnalul tamponat, si o singura linie pe baza pentru obiectele criptate

**Context.** K-VIT-DATE-4 (etapa 52): fisierul de jurnal se scria nebufferat,
cate un apel de sistem pe eveniment `gmotion=debug`, iar fiecare eveniment se
formata de doua ori — o data pentru fisier, o data pentru panoul de jurnal din
fereastra, chiar daca panoul nu se deschide niciodata. In plus, `rust/db` dadea
cate un `warn!` pe fiecare obiect criptat, in mijlocul citirii.

**Alternative.** (a) tampon mare si lenes pe fisier; (b) `BufWriter` golit des,
de mana; (c) `StratTampon` pornit abia la prima deschidere a panoului, ca a
doua formatare sa dispara de tot.

**Motiv.** (b). Jurnalul e proba pe care o trimite Mihai cand ceva cade, deci
trebuie sa supravietuiasca unei caderi: un tampon care asteapta sa se umple ar
pierde exact ultimele linii, cele care intereseaza. Tamponul e 8 KiB (~45 de
linii) si se goleste la bataia de 120 ms a ferestrei, in carligul de panica si
la iesire. Carligul conteaza: release-ul e `panic = abort`, deci nu se ruleaza
nimic la iesire dupa o cadere.

(c) **nu** s-a facut, si nu se face fara raspunsul lui Mihai: ar scoate complet
a doua formatare, dar panoul ar porni fara ce s-a intamplat inainte de
deschiderea lui — pe 2026-12-07 Mihai a cerut tocmai ca panoul sa vada tot, ca
„un pas care nu s-a scris nicaieri nu se poate depana de pe alta masina". Deci
a doua formatare ramane, doar ca ieftina: o lipire in loc de trei, si nicio
copie in plus cand linia n-are nimic de scapat.

**Decizie luata in locul lui** (se confirma la revizuirea finala): cele cate un
`warn!` pe obiect criptat devin **unul pe baza**, cu numarul si primele cinci
nume — aceeasi forma pe care o are deja eroarea `GM-DB-014`. Informatia ramane
(cate si care), dar o baza de furnizor cu mii de obiecte criptate nu mai
inseamna mii de perechi formatare+scriere in mijlocul citirii. Ce se pierde: la
peste cinci obiecte criptate, numele de la al saselea incolo nu mai apar in
jurnal.

**Consecinte.** `gmotion_platforma::jurnal::goleste_fisierul()` e API public
nou: cine porneste jurnalul cu fisier raspunde de golirea lui. `cli` nu
porneste jurnalul cu fisier, deci nu-l cheama. Masuratorile (banc in afara
repo-ului, `--release`): 3,01 -> 2,19 us pe eveniment si 20.001 -> 446 apeluri
`write` la 20.000 de evenimente; cifrele intregi, in jurnalul etapei 52.

---

## 2026-12-18 — Panoul de jurnal ramane pornit de la inceput

**Context.** Intrebarea lasata deschisa de intrarea de mai sus (K-VIT-DATE-4):
`StratTampon` sa porneasca abia dupa prima deschidere a panoului de jurnal, ca
a doua formatare pe eveniment sa dispara de tot.

**Motiv.** Mihai, 2026-12-18: „Lasa panoul cum e." Deci ramane cum a cerut pe
2026-12-07 — panoul vede tot ce a facut aplicatia de la pornire, nu doar de
cand a fost deschis. Castigul de viteza nu merita un panou care porneste fara
istoric: el e primul loc din care se copiaza o proba cand ceva merge prost.

**Consecinte.** A doua formatare pe eveniment ramane, ieftinita (o lipire in
loc de trei, nicio copie in plus cand linia n-are nimic de scapat). Nu se mai
propune. Daca viteza jurnalului mai conteaza candva, ce a ramas nefacut e doar
asta, si raspunsul e deja dat aici.

---

## 2026-12-18 — Etapa 52 se inchide cu trei lucruri neterminate, ca sa porneasca 54

**Context.** Etapa 54 (design de fereastra) cere trei pasi facuti de agenti
diferiti: audit, reparare, verificare dupa reparatii. Poarta nu lasa decat o
singura etapa ACTIVA. Etapa 52 (viteza) mai avea in criterii: K-VIT-DATE-5
(doua conexiuni TLS pornite inaintea primului cadru), K-VIT-UI-5 (memorarea
ecranului de deploy intre redesenari), PR #36 deschis, si proba lui Mihai pe
serverul fara placa video.

**Alternative.** (a) 52 trece pe AMANATA, cu ce o reporneste scris in linia
`**Amanata:**` — asa cere `docs/agenti/etape.md` pentru o etapa cu criterii
nebifate; (b) 52 se inchide, cu ce a ramas scris in „Ce a iesit altfel decat
planul"; (c) auditul se face fara sa se deschida etapa 54, lasand 52 activa.

**Motiv.** (b), alegerea lui Mihai, intrebat inainte. Lucrul pe viteza s-a
mutat; ce a ramas din el sunt gasiri din `cercetare/audit-viteza-2026-12-16/`,
care nu dispar odata cu etapa si se pot relua oricand dintr-o etapa noua. O
etapa AMANATA ar fi asteptat ceva anume; aici nu asteapta nimic, doar nu s-a
facut tot.

**Consecinte.** `etape/52-viteza-fara-placa-video.md` e `INCHEIATA`, cu cele
trei lucruri neterminate numite in „Ce a iesit altfel decat planul", nu
ascunse. PR #36 ramane deschis si il uneste Mihai (regula: asistentul nu
uneste si nu aproba PR-uri). Pragul de 8 KB pe `etape/<activa>.md` nu-l mai
atinge, fiindca se uita doar la etapa ACTIVA — si asta e de stiut inainte de a
muta ceva din ea „ca sa incapa".

## 2026-12-18 — Auditul de design scrie gasirile, nu le repara

**Context.** Pasul 1 al etapei 54. 32 de gasiri (CRITIC 0, MARE 6, MEDIU 18,
MIC 8) in `cercetare/audit-design-2026-12-18/`.

**Motiv.** Mihai a cerut explicit trei pasi cu agenti diferiti, ca sa nu
auditeze si sa repare acelasi. Un auditor care repara pe loc inceteaza sa mai
caute: prima reparatie ii fixeaza atentia, si restul ecranului ramane necitit.

**Consecinte.** Nimic din `rust/` nu e atins de sesiunea auditului.
Douasprezece dintre gasiri schimba ce se vede si asteapta alegerea lui Mihai
inainte de pasul 2 — tabelul lor e in `README.md`-ul auditului, la fel cum
etapa 52 a strans alegerile ei (intro, tranzitie, marca).

**De retinut, din ce a iesit la numarat.** Verificarea „niciun text pentru om
scris direct in .slint" (`unelte/verifica.sh:593`) cere doua litere la rand,
deci lasa sa treaca 81 de siruri pentru om: separatori, sageti, semne de
punctuatie si nume de taste. De acolo vin trei dintre gasiri, intre care
tastele scrise „ctrl j k" in lista si „Ctrl J K" in editor. Verificarea nu s-a
schimbat in sesiunea asta: e tot o gasire (K-DESIGN-07), de reparat la pasul 2.

## 2026-12-19 — Pe designul ferestrei se repara mic, nu se redeseneaza

**Context.** Cele 12 gasiri ale auditului de design care schimba ce se vede
(`cercetare/audit-design-2026-12-18/README.md`). Fiecare a fost pusa in fata
lui Mihai cu doua sau trei variante: una mica, tintita, si una ampla, care ar
fi reasezat ecranul.

**Motiv.** A ales varianta mica de 10 ori din 11. Bara laterala **ramane
neagra in ambele teme** — „cerul" cu marca pe el e voit; se muta doar
comutatoarele si sfaturile de pe ea, care azi trag din `Tema` si ies pastile
albe pe negru in modul luminos. Razele si spatiile **nu intra pe o scara**: se
rotunjesc doar valorile pe care nimeni nu le-a ales intentionat (7,1 / 7,75 /
6,5 / 3,8 px, spatierile sub pixel), si nimic nu trebuie sa arate schimbat.
Pictogramele-caractere **nu devin toate** forme desenate: doar cele care stau
langa forme desenate si nu seamana cu ele.

**Singura exceptie: scara tipografica**, luata intreaga. 19 marimi cu trepte de
0,5 px, din care 12 px si 12,5 px in acelasi rol de cate ~85 de ori, nu se
repara pe bucati: fara sase trepte declarate, urmatorul ecran adauga a 20-a
marime.

**Consecinte.** Pasul 2 are 13 reparatii: cele 11 alese aici, plus K-DESIGN-21
(harta diferentelor, marcajele asezate fata de inaltimea continutului) si
K-DESIGN-02 (paleta `SPATIU` intra in testele de contrast), care n-au cerut
nicio alegere. **Cele trei variante ample refuzate — bara deschisa in tema
luminoasa, scara de raze, setul complet de pictograme — nu se reiau.**
K-DESIGN-01 si K-DESIGN-02 se intalnesc: jetoanele noi cerute de `SPATIU`
(contur de focus, apasat, fundal de sfat) intra direct cu testele lor.
