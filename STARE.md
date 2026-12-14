# Stare

> **Primul fisier de citit la pornirea unei sesiuni.** Spune unde suntem si ce
> urmeaza. Istoricul a ceea ce s-a facut e in `git log`; aici sta doar ce git nu
> poate spune: ce urmeaza, ce e blocat, si ce te-ar face sa gresesti acum.
>
> Ordinea de pornire e in `CLAUDE.md`, sectiunea 0.

**Actualizat:** 2026-12-14 · etapa 49 ACTIVA (`etape/49-resize-fluid.md`), sacadarea la resize; etapa 48 AMANATA (asteapta proba lui Mihai); etapa 47 (jurnalul de diagnostic) INCHEIATA; etapa 46 AMANATA (asteapta proba lui Mihai); etapele 45 si 44 AMANATE (asteapta „da"); etapa 41 AMANATA; etapele 42 si 43 INCHEIATE · branch `claude/gmotion-ultima-2026-12-14`
(acelasi commit ca `claude/friendly-darwin-c20mql`, adus pe varf pe 2026-12-07; etapa 40 AMANATA, asteapta raspunsurile lui Mihai)
**Poarta:** verde, 1020 teste, wasm32 si windows-msvc incluse (tintele se instaleaza cu `rustup target add`; altfel poarta le sare si o spune).

> **`main` e oglinda varfului, nu un branch de lucru.** De pe 2026-12-07,
> `.github/workflows/main-la-zi.yml` il muta pe commit-ul impins la fiecare
> push pe `claude/**`, daca acela e mai nou. Deci cine cloneaza repo-ul ia
> ultima forma. Pe `main` nu se commiteaza si nu se porneste lucrul;
> `unelte/ultima-versiune` il sare cand alege ultima versiune.
---

## Unde suntem

Etapele 0-7 incheiate. **Exista o aplicatie completa si utilizabila**, fara
interfata grafica: binarul `gmotion`.

| Crate | Stare |
|---|---|
| `rust/core` | gata, 166 teste, fuzz pe invariante, harness de calitate (mutatii pe obiecte reale), lexer T-SQL |
| `rust/db` | gata, verificat pe SQL Server real (auth SQL si Windows), citire paralela, 57 teste |
| `rust/platforma` | gata, DPAPI verificat pe Windows, 55 teste |
| `rust/module/diff-obiecte` | gata, 147 teste; planul de deploy cu garda si revenirea (etapa 12) |
| `rust/cli` | gata, 65 teste, din care 42 pe binarul adevarat; `plan`, `deploy --plan` |
| `rust/fereastra` | aspectul nou (etapa 13): conectarea, lista cu harta, editorul cu doua panouri, planul de deploy; doua moduri (intunecat / luminos) cu butonul de tema. Lista are acum coloanele Similar si Deploy, filtre pe stare si pe scor, sortare pe fiecare coloana, Export CSV, Ctrl+F |
| `rust/app` | `gmotion-ui`: conectare → lista ↔ editor → deploy (garda, revenirea, scrierea); **la paritate cu v3.4**, in afara randurilor ramase in `cercetare/lipsuri-portare.md` |

```
cd rust && cargo build --release -p gmotion-cli
./rust/target/release/gmotion --help
```

## Urmatorul pas concret

**2026-12-14 — etapa 49 (resize fluid).** Jurnalul lui Mihai: opriri de
~550 ms pe pas la tragerea marginii, si dupa prima runda (tragere ancorata).
Masurat (`app/examples/masura_resize.rs`): desenarea Slint e 6-13 ms pe pas,
deci costul era drumul nostru (mutare + redimensionare din Rust la fiecare
miscare de mouse). Acum redimensionarea o face sistemul: `resize-border-width`
pe fereastra (Slint porneste `drag_resize_window`), marginile noastre si
`geometrie_trasa` au fost scoase. Raman: histerezis de 24 px la pragul barii;
lista ascunsa nu mai cere redesenarea aplicatiei la fiecare pixel.
Mutarea din bara de titlu o face tot sistemul (`drag_window`, din filtrul
winit), cu dublu-clicul numarat acolo. **Astept de la Mihai:** pe Windows,
fereastra trasa de margine (dreapta, stanga, un colt) peste pragul barii, pe
Conectare si pe Lista; mutata din bara de titlu, si marita (trebuie sa se
dezlipeasca), dublu-clic pe bara; dupa mutare, primul clic intr-un buton
trebuie sa mearga. Daca mai sacadeaza, liniile `gmotion::diagnostic` din
timpul tragerii. **Urmatorul pas:** dupa raspuns, etapa se inchide. **Capcane:** cat sistemul trage
fereastra, pe Windows bucla noastra sta: diagnosticul o scrie ca
`Tragere` (debug), nu ca sughit, doar daca filtrul winit a vazut apasarea pe
margine (`monitor::pe_margine`, grosimea din `margine-redimensionare`).
`ingusta` din shell are memorie (`ingusta-inainte`): intre prag si
prag + 24 px depinde de unde vii; capturile care calculeaza bara cu
`w < prag` nu stiu asta.

**2026-12-11 — etapa 48 (bara si explorer).** Sesiunile offline nu mai
au randuri in bara (zona offline poarta doar numarul si ramane aprinsa in
editorul spatiului; un clic pe ea duce in editorul spatiului, unde
sesiunile sunt obiectele din explorer, sau pe ecranul de lipit cand nu
exista sesiuni); „+ Nou" in antetul editorului spatiului duce pe
ecranul de lipit cu o pereche goala; Deschide / + Tab nou apar doar la clic,
sub obiect in explorer (pe randul ales in lista), cu contur; tabul activ are
contur si dunga de accent; pastila din bara stransa sta pe coltul
pictogramei. Josul barii: „Cauta actualizari", comutatoarele Soare / Luna
si RO / EN, randuri mai joase. **Astept de la Mihai:** proba in aplicatie si
„da". **Capcane:**
randul ales din explorer are 58 px, restul 28; derularea la randul selectat
presupune inca 28 px pe rand (poate fi decalata cu 30 px sub randul ales).
Redenumirea / stergerea unei sesiuni offline se face acum din ecranul
Sesiuni, nu din bara.

**2026-12-11 — etapa 47 (jurnalul de diagnostic).** Jurnalul sesiunii are
acum, fara `--fps`: `sughit` (warn, o data pe episod, cand interfata si-a
revenit: cat, de cate ori, ce ecran, dupa ce actiune, ce redesenare sau
comanda a tinut-o), `rezumat` (info, o data pe minut, doar cu activitate:
cadre, p99, sughituri, timp blocat, conflicte de imprumut, discrepante de
ecran, lucrari lungi), „interfata raspunde din nou" cu `ms_blocat`.
**Astept de la Mihai:** jurnalul unei sesiuni in care a sughitat (fisierul
`gmotion-<moment>.log` din directorul de jurnale, sau liniile cu
`gmotion::diagnostic` si cele din jurul lor). **Urmatorul pas:** dupa
jurnal, cauta `sughit` si urmeaza `cauza=`; daca e `necunoscuta`, oprirea
n-a fost nici in redesenarea noastra, nici intr-o comanda (Slint insusi,
sistemul, alt fir care tine lacatul). **Capcane:** cadrele se masoara acum
mereu (filtrul de evenimente winit cheama monitorul la fiecare eveniment);
o tragere a ferestrei pe Windows (bucla modala) poate aparea ca sughit cu
`dupa=...trage`; nu e bug al aplicatiei.

**2026-12-10 — etapa 46 (sesiunile offline in editor).** Compara pe
ecranul offline duce in editor, pe tabul perechii; toate sesiunile offline
sunt obiecte in Object Explorer; o sesiune din bara deschide tabul ei; ce
scrii in After ramane (in sesiunea spatiului), After-ul original nu se
atinge; „inapoi" din editor duce la ecranul de lipit. **Astept de la
Mihai:** o proba pe
Windows (capturile nu se mai fac decat la cerere, CLAUDE.md §10): doua perechi comparate, un bloc adus intr-una, aplicatia inchisa si
redeschisa, tabul redeschis din bara cu blocul inca adus. **Urmatorul pas:**
dupa „da", etapa 46 se inchide; apoi 45 (doar logo-ul) si 44.
**Capcane:** spatiul e o comparare ca oricare (server `offline-spatiu`,
referinta `offline`); `primeste_compararea` inchide spatiul cand vine o
comparare pe server si invers, dupa ce salveaza. Numele obiectului din spatiu
se scrie o data in sesiunea perechii (`offline.obiect`); nu-l deriva din
eticheta, altfel textele scrise se pierd la redenumire. Un obiect de 2 MB
inca ingheata editorul ~0,9 s la prima desenare (modelul se face pe firul
ferestrei, ca la orice obiect mare; P1 din audit).

**2026-12-10 — etapa 45 (compararea offline pe cele doua panouri).** Dupa
Compara se ramane pe Before / After cu diferentele; o pereche = o sesiune;
cel mult 10 sesiuni, 2 MB pe text; numele din cod, altfel „Sesiune N";
logo-ul se roteste incet. **Astept de la Mihai:** „da" pe capturile offline
(text si diferente, 1440x900 si 900x560) si, pe Windows: doua texte mari
lipite si comparate (fereastra nu trebuie sa inghete), si o privire in Task
Manager cu aplicatia lasata deschisa (logo-ul: sub 1% CPU). **Urmatorul
pas:** dupa „da", etapa 45 se inchide si se reia 44 (tot un „da").
**Capcane:** scrierea sesiunii offline e pe un fir; orice cod care
redenumeste sau sterge sesiuni cheama intai `perechea.termina_scrierile()`,
altfel o scriere intarziata o readuce. `incarca_offline` tine minte
`(generatie, limba, coloane)`: daca se schimba altceva in randuri, cheia
trebuie sa-l cuprinda. Pe randul-fantoma al editorului textul „aici vin
blocurile" nu ajungea pe ecran nici inainte (`pune` rescria `dr`); codul
mort a fost scos, comportamentul e acelasi.

**2026-12-10 — etapa 44 (orice marime de fereastra).** Toate ecranele se
aseaza de la 900x560 la 2560x1440; foaia e in `cercetare/machete/marimi/`
si se reface cu `unelte/capturi-marimi.sh <director>`. **Astept de la
Mihai:** „da" pe foaie si o proba pe Windows: fereastra trasa de la minim la
ecran plin, pe Conexiuni, Lista cu detalii si Deploy. **Urmatorul pas:**
dupa „da", etapa 44 se inchide si se reia 41.
**Capcane:** pragul barii e `EcranAplicatie::prag_bara_lata()` (Rust) dat
ferestrei in `prag-ingust`; un ecran nou isi spune `latime_buna()`. Nu se
foloseste `min-width` raportat de Slint (Lista spunea 760, iesea la 836).
Capturile care arata bara trebuie sa aplice aceeasi regula
(`bara_stransa(w < prag_bara_lata())`), altfel foaia minte.

**2026-12-10 — etapa 43 (logo-ul D) INCHEIATA**, cu „da"-ul lui Mihai pe
toate perechile. Etapa 41 (lista din review) e din nou ACTIVA, de unde
ramasese. **Astept de la Mihai:** proba pe Windows din etapa 41 (prima
apasare pe Compara, bara de titlu, masuratoarea) si, in aceeasi pornire, o
privire pe intro-ul viu (`unelte\porneste.bat`): curge, se sare cu o tasta,
logo-ul intra in bara fara salt? **Urmatorul pas:** criteriile ramase din
etapa 41, dupa raspuns.
**Release-ul „nu se poate deschide" (Mihai, 2026-12-10), rezolvat:**
fereastra de eroare noua a aratat `RefCell already borrowed`: o fereastra
repusa sub 1200 px declansa `ingustare-schimbata` din `show`, cat
`deseneaza` tinea starea. Pe Linux/X11 latimea vine dupa `show`, deci aici
nu se vede. **Capcana:** un callback chemat dintr-un `changed width` /
`changed height` nu ia starea pe loc (`pe_stare!`), ci pe bataia urmatoare
(`Timer::single_shot(ZERO)`), ca `latime-nume-schimbata`.
Capcane intro: capturile lui se fac cu `captura_intrare ... --t 1.0,13.4`
(timpi de la pornire, cu `DL` inclus); macheta se randeaza in Chromium
setand `#tl` in `cercetare/machete/logo-d/intro.html`. Costul e ~26
ms/cadru la 1920x1080 software: daca pe Windows sacadeaza, de acolo se
incepe (fondul se face o data, restul pe fiecare cadru).
`cer::{sfera, panglici, stea, sfera_asamblare}` au ramas fara folosire in
aplicatie (erau intro-ul vechi); se pot scoate intr-un commit separat.
Capcanele redesign-ului, valabile mai departe:
Deploy: scriptul si numele fisierelor de pe ecran vin din acelasi cod ca
scrierea (`diff-obiecte::deploy::{text_pas, nume_fisiere, problema}`); o
problema pe un pas stinge butonul. Capturile deploy-ului: `captura_deploy
... --cate N --ales K --filtru F --deschis`, BAZA poate fi `A,B`; pentru
planul lung trebuie un instantaneu cu >= 12 obiecte deployabile (cel de
previzualizare are prea putine).
Capcane: in conectare bara de jos are inaltime explicita (fara ea listele
lungi o impingeau afara din ecran); in editor Ctrl P cauta obiectul, iar
diferenta anterioara e pe Ctrl Shift N; perechile conectarii se fac cu
`captura_conectare --scara K` la latimea ecranului fara bara laterala.

**2026-12-08 — logo-ul D (etapa 43).** Mihai a ales logo-ul D dupa o zi de
machete: `cercetare/machete/logo-d/` (intro-ul si capul barii, cu masurile in
README). Ordinea: (1) capul barii — dala bleumarin cu nucleul viu si
`g◉Motion`, doar nucleul cand bara e stransa, aceeasi dala in ambele teme,
nucleul se misca **doar la hover**; (2) intro-ul D, terminat cu implozia si
iesirea logo-ului in cadranul barii, ecranul aplicatiei fara tranzitie.
Desenul nucleului si al sferei noi: `fereastra::marca`, un singur motor
pentru bara si intro. Nucleul tine si indicatorul de conexiune (jumatatea
neconectata isi pierde culoarea), ca sfera veche.
**Facut: pasul 1 (capul barii).** Urmeaza „da"-ul lui Mihai pe perechea
macheta / aplicatie (`unelte` nu le pune automat: `captura_intrare` scrie
`bara-lata.png` si `bara-stransa.png`), apoi pasul 2, intro-ul. Capcana:
cu bara stransa, zona care o deschide acopera dala, deci hover-ul se citeste
prin ea (`peste` in `BaraLaterala`); o zona noua pusa deasupra il rupe.

**2026-12-08 — redesign-ul A, lista facuta.** Antetul listei are doua
randuri ca in macheta A (file pentru stari, progres, Deploy; cautare, tipuri,
„Filtre" cu panou, Harta, Recompara, „..."), iar bara laterala se strange
singura in lista sub 1200 px. **Urmatorul pas:** „da"-ul lui Mihai pe
perechile macheta / aplicatie, apoi conectarea (macheta A, fara „Deschide un
instantaneu"), editorul (A, Ctrl P), deploy-ul (A, cu lista lunga si butonul
Cauta). Machetele sunt artefacte in afara repo-ului; ce s-a ales e scris in
etapa 42. Capcane: panoul „Filtre" e un strat peste ecran, nu `PopupWindow`
(meniurile din el sunt ele insele popup-uri); ce adaugi pe randul 2 trebuie
sa incapa la 1024 — `antetul_listei_incape_si_filtrele_se_deschid_cu_mouse_ul`
cade altfel. Diferente ramase fata de macheta: panoul de detalii are latimea
de dinainte (macheta: 400 px la 1366, 340 la 1024), deci la 1366 coloana
Similar se ascunde.

**2026-12-08 — butonul „Compara" pus la loc pe conectare.** Lipsea din
3d12861 (scos odata cu tabul Sesiuni, impreuna cu „ce lipseste", eroarea
compararii si nota instantei); ramasese doar Ctrl+Enter. Il pazeste
`butonul_compara_exista_si_porneste_compararea`, vazut cazand fara buton.
Capcana: cand stergi un bloc conditionat de un tab, uita-te ce mai era in
acelasi `if`. Redesign-ul ecranelor (lista, apoi conectarea) se face separat,
in machete in afara repo-ului, pana spune Mihai altfel.

**2026-12-07, noaptea — tema GitHub.** `INTUNECAT` si `LUMINOS` sunt acum
GitHub Dark / Light, cu abaterile notate in `JURNAL.md`. Asteapta „da"-ul lui
Mihai pe capturi. Capcana: accentul e albastru, dar sfera din marca si
`SPATIU` (meniul pe cer) au ramas chihlimbar / turcoaz — daca se vrea si ele
in GitHub, e o decizie separata.

**2026-12-07, etapa 41 — review-ul lui Mihai.** Facut si impins: paleta
luminoasa proprie, marca lizibila pe fond deschis, intrarea care sta cel
putin 1,1 s, jurnalul ca sertar in bara (cu filtru, copiere si export),
compararea offline ca ecran al ei, sesiunile stivuite in bara (clic = reia
sesiunea, creion = redenumeste, cruce = uita), bara laterala care se strange
singura in Editor si Deploy, bara de titlu proprie si culorile din `.slint`
mutate in paleta (cu verificare in poarta).

Seara, dupa ce Mihai a vazut sesiunile in bara, s-au mutat inca o data:
**zona de sesiuni** e acum o sub-categorie a conexiunilor, cu ecranul ei
(toate sesiunile, cu reluare / redenumire / uitare); in bara raman stivuite
doar compararile offline, sub zona lor; compararea de obiecte nu mai arata
sesiuni, randul ei duce la compararea pornita acum. Tot atunci:
**actualizarea arata ce face** — un panou peste tot, cu fisierul de acum si
bara de progres, cat se descarca si se inlocuiesc exe-urile.

Tarziu, din jurnalul copiat din aplicatie: **butonul de latime al barii nu
strangea bara**. Nu `Meniu` era de vina, ci desenul — memoria redesenarii era
un `Cell` captat in inchidere, iar `deseneaza` se cloneaza la fiecare legare de
callback, deci se copia: fiecare redesenare parea o schimbare de ecran si
regula lateste bara inapoi. Acum toate memoriile desenului trec prin
`gmotion_app::memorie::Memorie`, al carui `Clone` imparte celula (test:
`clona_imparte_aceeasi_memorie`). Probat si pe binarul real, condus pe X.

**Ce astept de la Mihai, ca sa se poata inchide etapa:**

1. **Bara de titlu, pe Windows.** Tragerea de bara, dublu-clicul care
   mareste, dezlipirea cand tragi o fereastra marita, snap-ul la margini si
   redimensionarea din cele opt margini. Nimic din astea nu se poate proba
   pe Linux fara manager de ferestre; daca ceva nu merge, scrie care din ele.
2. **Primul clic pe „Compara".** Nu s-a reprodus aici. Daca mai apare, uita-te
   in panoul de jurnal: o divergenta intre ecranul cerut si cel aratat se
   repara singura in 120 ms si lasa o linie de atentie cu ora. Linia aia imi
   spune unde sa caut.
3. **Cadrele, pe baza reala** (`unelte\porneste.bat --fps`, apoi iar cu
   `--gpu`): `peste_16_7` la derularea listei si la clicul din editor. Aici,
   pe 12.000 de obiecte, derularea sta sub 16 ms, dar desenarea **software** a
   ecranului plin la 1920x1080 tine singura 17-25 ms, deci clicul din editor
   trece de prag. Cifra ta decide daca mai e de lucru sau doar de pornit pe
   placa video.


**2026-12-07, dupa review** — trei lucruri cerute de Mihai pe langa
scoaterea Upgrade CORE: zona „Comparare obiecte" fara conexiune arata acum
ce se face intai (si butonul spre Conexiuni), in editor clicul in afara
chenarelor iese din „alege unde merge blocul" iar indiciul s-a mutat sus, si
panoul de jurnal prinde tot ce ruleaza in fundal (fiecare lucru pe fir cu
durata lui, fiecare interogare catre server). **De aici incolo, un bug
raportat vine cu jurnalul copiat din panou.**

**2026-12-07 — Upgrade CORE scos** (Mihai: „nu o sa fie asa, se va face
diferit"). Au iesit din cod: crate-ul `rust/module/upgrade`, comenzile
`gmotion upgrade *`, zona si ecranul din fereastra, textele lor. Raman, ca
date brute pentru abordarea viitoare, citirile din `db`: `evenimente_ddl` si
`stare_upgrade`, scrise mai departe de `gmotion instantaneu`. Ce a fost e in
istoria git si in `etape/37..40`.

**2026-12-06, etapa 36 — analiza scriptului de deploy, criterii bifate, asteapta revenirea lui Mihai.** `cli` e
facut: `gmotion analizeaza-script --script X.sql --baza B` (server sau
`--sursa instantaneu.json`, `--json`). Pentru fiecare obiect atins de
script: comenzile (`DROP + CREATE`), linia, starea (nou / identic /
modificat cu scor / de sters / stergere fara efect / necomparat) si
comenzile care ar cadea.

Acoperirea: corpus de 26 de scripturi in formele din practica, toate trec
(`rust/module/diff-obiecte/tests/date/scripturi/`, un `.sql` + un rand in
`asteptat.json` pe caz), plus 26 de cazuri facute sa-l pacaleasca
(`scripturi-grele/`). Stres: fuzz 1M fara panica, 5k proceduri contra 30k
obiecte in 1,5 s. `ALTER TABLE` e citit si verificat pe coloanele din baza. Neacoperit
inca: continutul fisierelor `:r`, structura completa a tabelelor.

**Capcana:** un caz nou in `scripturi*/` cere randul lui in `asteptat.json`
(testul cade altfel) si octetii neatinsi (`.gitattributes` `-text`).

**Ce astept de la tine (Mihai):** pe un server real, cu scriptul tau:

```
gmotion analizeaza-script --server SRV --utilizator U --script uspD406_ComputeData_AssetData.sql --baza BAZA
```

Imi trebuie iesirea. Daca scrie „modificat" la o procedura despre care stii
ca e identica, trimite si `gmotion instantaneu --baze BAZA -o b.json`: asa
devine test.

**Fereastra Kit SQL e facuta** (zona „Kit SQL pe baza", in Lucru): Before =
o baza de pe conexiunea de la Conexiuni, After = scriptul (tras, „Alege
fisier .sql" sau „Lipeste textul"), amprenta pe loc, „Compara N obiecte" pe
acelasi fir ca o comparare obisnuita, lista cu banda „Din script" deasupra
(comenzi care ar cadea, tabele, date, drepturi), deploy oprit. Bara
laterala apare acum si in capturile editorului, deploy-ului si detaliilor.

**Etapa 36 are toate criteriile bifate, „da"-ul pe captura delegat**
(Mihai, 2026-12-06: revine ulterior). Ramane ACTIVA pana atunci (poarta cere
exact o etapa activa). La revenire: „da" sau ce nu seamana
pe perechile `cercetare/machete/etapa-36/pas2-kit-gol.png` /
`capturi/kit-gol.png` si `pas5-script-incarcat.png` /
`capturi/kit-script-incarcat.png` (lista: `capturi/kit-lista-cu-banda.png`).
Diferente stiute: cardurile au inaltimea celor de pe Conexiuni, zona Kit e
in „Lucru". Apoi o proba reala: `unelte\porneste.bat`, zona Kit SQL, o baza
si scriptul tau, Compara; imi trebuie captura listei si ce scrie in banda.

**Urmatorul pas concret:** la revenirea lui Mihai, incheierea etapei 36
(daca perechile seamana) sau reparatiile cerute; apoi o etapa noua. Ramas pe dinafara (etapa noua, de cerut): citirea din baza doar a
obiectelor din amprenta (acum se citeste toata baza si se compara doar ce e
in script; pe 12.000 de obiecte dureaza cat o comparare obisnuita).

**Capcana:** sesiunea Kit are cheia `server = "<identitate> · <script>"`,
ca sa nu suprascrie revizuirea compararii obisnuite pe aceeasi baza.

**Ramase din etapa 35 (inchisa fara proba):** clicul real pe butonul de
actualizare din bara, descarcarea si repornirea pe Windows; „da"-ul pe
`cercetare/machete/zone/aplicatie/bara-lata-actualizare-1440x900.png`
(si `-stransa-`, `-luminos`). Detaliile, mai jos.


**2026-12-05, etapa 35 — actualizarea automata (inchisa 2026-12-06). Codul e gata; ramane
proba ta pe Windows si „da"-ul pe captura barii.**

Exe-ul se compileaza pe GitHub la fiecare push (`.github/workflows/
ultima-versiune.yml`, ~20 min) si sta mereu la acelasi link. Release-ul
`ultima` exista deja (commit `1d4ce75`); urmatorul push il inlocuieste cu
versiunea care are si butonul din bara.

**Ce astept de la tine:**

1. Dupa ce se termina build-ul acestui push (pagina Actions pe GitHub,
   „ultima-versiune" verde), descarca o data, cu browserul:
   `https://github.com/QvBnM/GMotion-rust/releases/download/ultima/gmotion-ui.exe`
   intr-un folder al tau (nu `Program Files`) si porneste-l. Ajutor (F1) ->
   Despre trebuie sa scrie `Versiunea: 0.1.0 <commit> (<data>)` si
   „Rulezi ultima versiune publicata."
2. La urmatorul meu push, dupa build, porneste-l din nou: jos in bara apare
   „Versiune noua". Clic: se descarca, se inchide si porneste singur pe
   versiunea noua. Daca nu, trimite-mi jurnalul (Despre arata calea) si
   cauta in el `gmotion::platforma` si `actualizare`.
3. „Da" pe captura barii cu butonul:
   `cercetare/machete/zone/aplicatie/bara-lata-actualizare-1440x900.png`
   (si `-stransa-`, si `-luminos`).

**Capcane:** curl din Windows nu ia proxy-ul din setarile Windows; daca
reteaua firmei cere proxy, Despre arata `GM-PLAT-012` cu mesajul lui curl
(atunci se trece pe WinHTTP, `JURNAL.md` 2026-12-04). Un exe pornit din
`unelte\porneste.bat` (compilat local) nu anunta niciodata versiune noua:
nu stie din ce commit e. `GMOTION_FARA_ACTUALIZARE=1` opreste verificarea.

**Etapa 34 (inchisa 2026-12-05), ce era aici inainte** — intrebarile 2-3 de
mai jos raman deschise pentru Mihai:


**„Da"-ul lui Mihai pe perechile captura-macheta.** E singurul lucru care mai
tine etapa 34 deschisa. Capturile din aplicatie sunt in
`cercetare/machete/zone/aplicatie/`, la 1440x900, cu tabelul perechilor si
cele trei diferente fata de macheta in README-ul de acolo.

Meniul de pe tot ecranul nu mai exista. Navigarea e o bara laterala
permanenta cu zone (lata 252 px / stransa 64 px / deschisa peste continut),
pusa o singura data in shell (`rust/fereastra/build_shell.rs`); marca si
sfera-indicator de conexiune stau in capul ei, tema si limba in josul ei.
Ecranele de lucru n-au antet propriu.

**Ce astept de la tine:**

1. perechile captura-macheta, una cate una: „da" sau ce difera;
2. **compararea offline** — macheta o deseneaza ca ecran al ei, in aplicatie
   e un panou peste conectare. Ramane asa, sau o facem ecran?
3. intrarea in trei timpi: e ce voiai? (pe 2026-12-04 spuneai ca „nu face ce
   trebuie", dar nu stiam ce anume).

**Pasul 5 e intreg:** text lipit, fisier `.sql` (si UTF-16 cu BOM, cum
salveaza SSMS) si instantaneu `.json`, din fereastra si din `cli`
(`gmotion compara-texte --before A.sql --after B.sql`, cu `--detalii` si
`--json`). Citirea fisierului sta in `platforma::fisiere`, ca amandoua
drumurile sa citeasca la fel. Fiecare parte are
doua surse langa eticheta ei: „Fisier .sql" si „Instantaneu .json" (din
instantaneu se alege un obiect dintr-o lista). In `cli`:
`--before fisier.json --before-obiect BAZA:schema.nume`.

**De probat pe Windows** (nu se poate aici, container fara ecran):
tragerea unui fisier peste fereastra. Comanda:

```
unelte\porneste.bat
```

Deschide „Comparare offline" din bara, trage un `.sql` peste jumatatea
stanga, apoi un `.json` peste jumatatea dreapta. Astept: primul intra ca
text in Before, al doilea deschide lista de obiecte si cel ales intra in
After. Daca nu se intampla nimic la tragere, spune-mi — atunci winit nu
trimite evenimentul si se scoate butonul din planuri.

**Capcana activa (platita azi):** in Slint, **un `if` nu se vede intr-o
componenta care mosteneste un layout** (`inherits HorizontalLayout`). Nicio
eroare, nicio avertizare: copiii conditionati pur si simplu lipsesc. `Marca`
desena doar sfera din acest motiv. Componenta se face `Rectangle` cu layout
inauntru.

**A doua capcana:** ce arata bine in macheta cade peste alt fundal in
aplicatie. Panglicile, calculate cu aceleasi formule, erau aproape invizibile
peste cerul cu stele (macheta le deseneaza pe fond curat). Te uiti la
captura, nu la cod.

**Etapa activa (istoric):** `etape/33-taburi-pozitie-cadre.md` — rularea lui Mihai
din 2026-11-25 15:32-15:39: tab nou din Object Explorer fara sa se piarda cel
deschis, pozitia pastrata la transpunere, monitorul de cadre care nu mai
deseneaza el insusi, salvarea pe alt fir, serverele filtrabile. Etapa 32 s-a
inchis; A2 (doua monitoare) si proba fluxului au trecut in 33.

**Ce s-a schimbat la etapa 31**, ca sa stii unde sa te uiti:

- **O singura fereastra.** Ecranele (conectare, lista, editor, deploy) sunt
  in `Aplicatie`, generata de `rust/fereastra/build.rs` din declaratiile lor
  (`build_shell.rs`). Un ecran nu mai e o fereastra: `FereastraLista` & co
  sunt tipuri Rust generate cu aceleasi metode. Un `title` / `default-font`
  pe un ecran nu mai compileaza — sunt ale shell-ului.
- **Fara scara proprie** peste marirea sistemului (cauza probabila a
  inghetarii la mutarea intre monitoare). Pozitia la pornire: `app/src/monitor.rs`.
- **Ceas de garda**: daca firul interfetei nu bate 2 s, jurnalul scrie
  `interfata nu raspunde ms=… dupa=<ultima actiune>`. O inghetare noua lasa
  acum urma.
- Lista, panoul de detalii, conectarea, jurnalul: vezi jurnalul etapei.

```
unelte\porneste.bat                  # Windows: compileaza, ecranul de conectare
unelte/porneste.sh                   # Linux / WSL (cere ecran)
unelte\porneste.bat --tema luminos
unelte\porneste.bat --previzualizare # instantaneul sintetic, fara server
```

---

## Meniul de pe tot ecranul (anulat 2026-12-05, vezi mai sus)

**2026-12-04, seara, etapa 34 — meniul s-a facut mic, iar categoriile au
ramas la indemana.** Macheta cu previzualizare (`cercetare/machete/
meniu-previzualizare/`) **e abandonata**; decizia noua e in `JURNAL.md`.

Meniul e acum o singura coloana ingusta pe mijloc (330-430 px): marca sus cu
animatia ei, tagline mono dedesubt, apoi categoriile. Aspectul e de unealta,
nu de pagina (Mihai: „sa aduca mai mult a zona de IT, ERP, SQL"): colturi de
3 px, dunga de accent in stanga randului ales ca in jgheabul unui editor,
titluri si insigne in mono, descrierea scrisa ca un comentariu `--`, antet de
panou `MODULE ──── [4]`. Clicul pe rand **alege**; deschide doar butonul
„Deschide" sau Enter pe randul ales — trecerea cu mouse-ul nu mai porneste
nimic. Previzualizarea, PNG-ul randat si `unelte/previzualizare-meniu.sh` au
fost sterse.

Pe ecranele de lucru e o **bara laterala** ingusta cu aceleasi categorii (ca
in Opera), cu marca sus care duce inapoi in meniu. E pusa **o singura data, in
shell** (`rust/fereastra/build_shell.rs`), care si ingusteaza ecranele cu
`bara-lat` si o ascunde pe meniu si pe „in curand"
(`ULTIMUL_ECRAN_DE_LUCRU`). `BaraLaterala` e in `comune.slint`, langa
`CategorieMeniuUi`, mutata acolo fiindca o folosesc si meniul si bara.

**Animatiile ambientale sunt in meniu** (cerute de Mihai pe 2026-12-04):
praful care deriva (un tur in 150 s), haloul sferei care respira (5,2 s),
steaua cazatoare (o traversare la 17 s, prin banda marcii), si randurile
listei care se aprind pe rand cand se iese din intrare. **Toate exista numai
cat meniul e pe ecran**: ecranul are `in property <bool> activ`, legat de
generatorul shell-ului, fiindca o legatura la `animation-tick()` cere cadre
continuu, pe orice ecran. Regula, pentru orice animatie continua de aici
inainte: sub `activ`, altfel aplicatia deseneaza non-stop si pe RDP.

Se probeaza cu `cargo run --release -p gmotion-app --example captura_meniu --
<dir> --film 10`: cate un cadru la 500 ms. O captura singura nu spune nimic
despre o animatie. Steaua are perioada ca proprietate (`stea-la`), fiindca
filmul scurt o rateaza la 17 s.

**Urmatorul pas concret:** „da"-ul lui Mihai pe meniul mic si pe bara
laterala (capturi noi, la 1440x900 si 1024x768). Apoi: marca unica si in
antetul ecranelor de lucru (acolo e inca `g.motion`), cu culorile din tema.

**Ce astept de la tine:** parerea pe meniul mic si pe bara laterala, si pe
intrare: Mihai spune ca „nu face ce trebuie" si ca nu-i prea place, dar nu
stiu inca ce anume sa schimb la ea.

**Capcana, platita o data azi:** sesiunea a pornit pe `claude/clever-cerf-hjk2qh`,
cu trei commit-uri in urma, si am lucrat o vreme dupa o macheta veche a
ecranului de comparare. Pasul 0 din `CLAUDE.md` (`unelte/ultima-versiune.sh`)
exista exact pentru asta.

---


**2026-11-28, etapa 34 — tema spatiala. Codul e gata; ramane „da"-ul tau.**
Etapa 33 s-a inchis (cele doua probe de Windows raman mai jos, nebifate), si
34 e acum ACTIVA. Mihai a
aprobat: pornirea si meniul pe tema spatiala (cer cu praf stelar, sfera
hexagonala taiata in diagonala pe post de litera „o"), iar de la conectare
incolo materialul sculptat de azi. Machetele si prototipul rulabil sunt in
`cercetare/machete/tema-spatiala/`; decizia, cu alternativele cantarite, in
`JURNAL.md` la 2026-11-28; criteriile, in `etape/34-tema-spatiala.md`.

**Primul pas al etapei e o masuratoare, nu cod de desen:** `masura_ui` da
costul pe cadru al cerului in trei variante (imagine coapta statica, imagine
coapta cu deriva, desenat integral), si cifra decide varianta. Al doilea
lucru nedecis e sfera: cadre pregenerate (ieftin, fara mouse) sau
rasterizare in Rust intr-un `SharedPixelBuffer` (cu mouse, dependinta noua).

**Ce exista acum in aplicatie** (`cargo run -p gmotion-app`, sau
`unelte/porneste.sh`):

- aplicatia porneste cu **intrarea**: marca mare in mijloc, bara cu pasii
  adevarati de pornire si durata fiecaruia (masurati, nu inventati). Orice
  tasta sau clic sare peste. La final, aceeasi marca se muta spre dreapta si
  apare **meniul**: patru directii stanga, marca pe cer dreapta. `1`-`4` si sagetile aleg, Enter deschide, Esc inchide.
- „Comparare obiecte" duce in conectare, ca pana acum. Celelalte trei isi
  deschid **ecranul lor** „in curand", cu explicatia a ce vor face; Esc sau
  butonul „Meniu" intorc.
- `gmotion-ui --fara-meniu` porneste direct in conectare.
- cerul si sfera se deseneaza in pixeli in `fereastra::cer`, o data per
  marime de fereastra. Capturile: `cargo run --release -p gmotion-app
  --example captura_meniu -- <director>`.
- meniul **nu asculta de comutatorul de tema** (ar fi alb pe alb pe cer);
  de la conectare incolo, comutatorul face ce facea.

**Masurat** (`--example masura_cer`, 1920x1080, randare software): cerul ca
imagine costa +2,7 ms pe cadru fata de un fond plin, si doar cand se schimba
ceva pe ecran. Cifrele intregi sunt in `JURNAL.md`.

**Urmatorul pas concret: „da"-ul lui Mihai pe capturi.** E singurul criteriu
nebifat al etapei 34. Capturile aplicatiei sunt in
`cercetare/machete/tema-spatiala/aplicatie-*.png` (intrare, meniu, „in
curand", si meniul cu tema pe luminos), la 1440x900, langa machetele HTML la
aceeasi rezolutie. Daca ceva nu seamana cu macheta, se spune inainte, nu se
explica dupa.

Dupa bifa, ce urmeaza din foaia de idei (`schite-sfera.html`): sfera din
antetul ecranelor de lucru, cu fisura legata de cate obiecte difera.

**2026-11-27, aspectul, in continuare valabil pe ecranele de lucru.** Fara
fundal decorativ acolo. Stilul e „sculptat": tot ecranul e un singur
material, iar zonele de continut sunt sapate in el, cu umbra interioara egala
pe toate laturile (`Zona` / `Card` in `comune.slint`). De la Mihai: „da" pe
capturi in aplicatia lui. Materialul vechi cu unde ramane in
`cercetare/fundal-unde/`; ecranul de pornire se face acum din macheta
spatiala, nu din el.

**2026-11-25, etapa 33 — de probat de Mihai pe Windows**
(`unelte\porneste.bat --fps`, baza reala de ~12.000):

1. Deschide un obiect. In Object Explorer (stanga) da un clic pe alt obiect:
   randul se alege, nu se deschide; apar „Deschide" si „+ Tab nou". „+ Tab
   nou" il deschide in tab nou, iar tabul de dinainte ramane. Dublu clic =
   tab nou. Acelasi obiect inca o data: se activeaza tabul lui, nu apare al
   doilea.
2. In lista: „+" langa „Deschide" pe fiecare rand (pe ecrane inguste doar
   „+ Tab nou" din panou). Inchide aplicatia si reporneste: taburile, ordinea
   lor si tabul activ revin.
3. Side-by-side: deruleaza la mijloc, transpune un bloc (sageata), Aplica,
   Ctrl+Z, trage un bloc: vederea nu mai sare in capul paginii.
4. Lasa aplicatia 30 s fara sa atingi nimic (fara focus in vreun camp de
   text): in jurnal nu trebuie sa apara nicio linie `gmotion::cadre`. Cand
   lucrezi, linia spune `cadre`, `p99_ms`, `peste_16_7`, `cel_mai_lung_ms`.
   Trimite-mi jurnalul: cifrele `peste_16_7` la clic in Object Explorer, pe
   taburi si la Ctrl+W decid daca mai e nevoie de lucru pe desenarea
   editorului.
5. „Cauta servere": 15 servere intr-o lista de 5 randuri, cu derulare;
   scrie in camp si lista se filtreaza.
6. Compara de doua ori la rand: daca a doua citire revine la ~9 / ~6 s,
   incetinirea era cache-ul serverului (codul de citire n-a mai fost atins).
7. A2: mutarea intre monitoare, fara inghetare.
8. Cadrele, cu placa video: acelasi flux (deschidere, clicuri in Object
   Explorer, taburi, inchiderea ultimului tab) o data cu
   `unelte\porneste.bat --fps` si o data cu `unelte\porneste.bat --fps --gpu`.
   In jurnal: `desenez pe placa video` (sau `placa video nu porneste`), si
   `peste_16_7` pe fiecare. Trimite-mi ambele jurnale: ele decid daca `--gpu`
   devine implicit.


**2026-11-25, etapa 32 — de probat de Mihai pe Windows** (`unelte\porneste.bat`,
pe baza reala de ~12.000 de obiecte; cu monitorul de cadre:
`unelte\porneste.bat --fps`):

1. Conectare: panourile se cheama **Before** / **After**; hover pe titlu
   spune care e starea de dinainte si care cea de dupa. La fel pe eticheta
   din antet (lista, editor, deploy) si pe capetele panourilor din editor.
2. Compara → lista: Modificate, Similar crescator; **panoul de detalii e
   deschis** pe primul obiect si ramane deschis (clic pe alt rand il muta).
   Clic pe bifa „Revizuit" sau pe cercul „Deploy" din lista: doar selecteaza
   randul. „Reset filter" (dupa ce schimbi filtre) readuce Modificate /
   Similar crescator, cu numarul actualizat.
3. Impactul: cerc verde / triunghi chihlimbar / octogon rosu; hover pe capul
   coloanelor Impact, Revizuit, Deploy = legenda. Meniul „Any operation" are
   toate optiunile in cadru.
4. Panoul: codul are restul inaltimii; „Used by" / „Uses" sunt file, lista
   aleasa intreaga (cinci randuri, bara de derulare, nume rupte, nu taiate).
5. Editor: „Wrap lines ✓" de la inceput; „editable" → textul e la fel de
   clar ca la vizualizare (fara dublura); „Actions → Check on the server" pe
   un text gresit: eroarea, linia si mesajul intr-o banda **sub** cod, care
   nu acopera nimic; jurnalul scrie `cod_valid=false` cu eroarea.
6. Trage un bloc din Before intr-un loc ales de tine: banda chihlimbar spune
   ca e pus altundeva si ca Ctrl+Z il ia inapoi. Bara groasa din stanga =
   diferenta curenta (hover), nu mai e rosie pe liniile identice.
7. × (mesaje, taburi, planul de deploy): hover = fundal, apasat = mai inchis.
8. Derulare rapida pe lista si in editor cu `--fps`: cifra din monitor
   (cadre/s, cel mai lung cadru). In jurnal, cautam `redesenare lenta` si
   `comanda lenta`: nu trebuie sa apara. Bifa „Revizuit" de 20 de ori
   repede: o singura linie `sesiune salvata`, dupa ~1 s. Trimite-mi
   fisierul de jurnal (Ajutor → Despre arata calea).
9. A2 din etapa 31, neschimbat: mutarea intre monitoare, fara inghetare.

**2026-11-25, etapa 31 — de probat de Mihai pe Windows** (`unelte\porneste.bat`):

1. Porneste: fereastra apare pe monitorul cu cursorul, centrata, intreaga.
   Inchide-o pe al doilea monitor si reporneste: trebuie sa revina acolo.
2. Muta fereastra intre monitoare (cu mariri diferite) de 10 ori, si pe
   conectare, si pe lista, si in editor: nu ingheata. Daca ingheata, in
   jurnal trebuie sa apara `interfata nu raspunde ... dupa=...`: trimite-mi
   fisierul.
3. Conectare: lupa (fara suprapunere, puncte care pulseaza cat cauta),
   „Adu bazele de date" pe ambele parti, bara de derulare vizibila, eticheta
   cu baza aleasa langa Martor / Modificata, o singura sesiune + „Toate
   sesiunile".
4. Compara: totul acoperit, cu etapele si durata lor; la final lista apare in
   aceeasi fereastra, fara inchis / redeschis.
5. Lista: Modificate, Similar crescator; „Deschide" pe rand (dublu clic nu mai
   deschide); nume fara `dbo.`, taiat pe mijloc, intreg la hover; Tip scurt;
   data fara ora; Impact / Deploy ca semne, cu explicatia la hover.
6. Panoul de detalii: Linii (+ − ~ ⇅, cu hover), Foloseste / Folosit de ca
   text de copiat (clic nu mai sare nicaieri), jos doar diferentele.
7. Jurnalul de pe conectare: fara server / baza / utilizator, fara fiecare
   clic, certificatul o singura data.


**2026-11-25, dupa prima rulare a portii pe masina lui Mihai.** Instalarea
locala (clona noua, `rustup component add rustfmt clippy`) a scos trei lucruri
pe care containerul nu le putea vedea, toate reparate in aceeasi zi: poarta de
pe Windows isi rescria fixture-ul in loc sa-l compare, doua teste de `cli`
citeau sesiunea criptata ca text, si doua lint-uri de clippy 1.100. Vezi
„Capcane active". **Probat:** pe masina lui Mihai poarta iese acum POARTA VERDE, cu
amandoua fixture-urile „neschimbat". Verificarea noua s-a vazut cazand pe date
adevarate, nu pe o stricare artificiala: a dat ROSIE intai pe fixture-ul JS
(autocrlf), apoi pe cel Python (modul text din Python), si a trecut pe verde
abia dupa ce cauza a fost reparata — de fiecare data cu mesajul „regenerarea ar
schimba ...".

Cine mai are o clona facuta inainte de `.gitattributes` o renormalizeaza o
data, altfel fixture-urile ii rama cu CRLF pe disc:

```
git rm -r --cached .
git reset --hard
```

**2026-11-25, de la tine (Mihai), pe etapa 30 (motorul):**

1. **Vorba din pastila blocului mutat**: „MUTAT, din Martor" /
   „MUTAT, in Modificata". Daca vrei altceva, sau vrei si o culoare proprie
   (atunci e macheta noua), spune.
2. **Comentariile in deploy.** Un obiect care difera doar intr-un comentariu
   intra acum in plan. E ce vrei, sau il filtram la plan?
3. **Coloana „Schimbat" in lista** din fereastra: o vrei? Daca da, e macheta
   noua, pe care o desenez si o pui langa captura.
4. De probat, cand ajungi la o baza reala: un obiect cu instructiuni
   reordonate trebuie sa arate „N mutate" in lista, iar in editor blocul mutat
   pe amandoua partile. Pe Linux am probat-o doar pe instantanee.

**Tot ce urmeaza mai jos a ramas de la etapa 29 si inainte, neschimbat.**

**2026-11-24, de la tine (Mihai), ca sa se poata incheia etapa 29:**

1. **Capturile noi**, pereche cu macheta: `cercetare/capturi/lista-*.png`,
   `editor-*.png` (refacute azi) si cele la 1024x768. Intrebarea concreta:
   la 1024, lista ascunde pe rand coloanele secundare („Ultima modificare",
   „Impact", „Folosit de"...) ca sa incapa numele obiectului. E bine asa, sau
   preferi sa ramana toate coloanele si lista sa se deruleze pe orizontala?
2. **Proba de SQL pentru F-D7** (mai jos, neschimbata). Pana la ea,
   scripturile impartite in mai multe fisiere spun in antet ca oprirea dupa
   un obiect cazut tine doar pana la capatul fisierului, si cer `sqlcmd -b`.
3. **Proba noua, D-17 din audit**: „Verifica pe server" promite ca nu are
   efecte, dar un text final care contine `SET NOEXEC OFF;` ar putea anula
   garda. Pe o baza de test:

```sql
SET NOEXEC ON;
GO
CREATE TABLE dbo.gmotion_proba_noexec (x INT);
SET NOEXEC OFF;
CREATE TABLE dbo.gmotion_proba_noexec2 (x INT);
GO
SET NOEXEC OFF;
SELECT name FROM sys.tables WHERE name LIKE 'gmotion_proba_noexec%';
```

Daca apare `gmotion_proba_noexec2`, `verifica_cod` trebuie sa refuze textele
care contin `NOEXEC` / `PARSEONLY` inainte de a le trimite.

**Ramase, cu motiv** (din auditul 2026-11-23, dupa remediere): configurarea
si stergerea jurnalului de sesiune se pot face doar din fereastra, nu si din
`cli` (CLAUDE.md §3 le-ar vrea in amandoua — e o decizie, nu o scapare);
paleta de comenzi Ctrl+K si banda de mediu DEV/TEST/PROD din
`cercetare/design-aprobat.md` nu exista inca; bula hartii acopera patratele
de langa ea.


**2026-11-22, etapele 27-28, de probat de Mihai pe un server:** compararea
cu tabele (interogarea pe `sys.tables` / `sys.columns` e noua): tabelele apar
in lista, filtrul „Tabele", in editor coloanele diferite. Si filtrele pe data
(`create_date` e citita acum). **De decis:** coloana „Linii" numara pe
instructiune (un tabel cu o coloana lipsa arata `+6 −5`); vrei numarare pe
linii, pentru toate obiectele?

**2026-11-22, etapa 26, de probat de Mihai pe un SQL Server (baza de test):**
in editor, pe un obiect, „Actiuni -> Verifica pe server". (1) Fara nicio
schimbare: trebuie verde, „serverul accepta textul final". (2) Cu un text
stricat (Ctrl+E, sterge un `END`, Salveaza): trebuie rosu, cu linia. (3) Cu o
coloana inexistenta dintr-o tabela care exista (`SELECT coloana_care_nu_exista
FROM dbo.TabelaReala`): imi trebuie daca iese rosu (NOEXEC compileaza corpul)
sau verde. Din linie de comanda, acelasi lucru: `gmotion editare --server ...
--referinta ... --baza ... --obiect ... --pe-server`. Nimic nu se creeaza pe
server; daca totusi obiectul apare modificat, opreste si spune-mi.

**2026-11-22:** locul de inserare e acum o banda rosie mica pe primul rand
al golului (ales de Mihai, capturile in `cercetare/machete/inserare-propunere/`).

**2026-11-22, etapa 25, de vazut si probat de Mihai:**

1. Capturile din `cercetare/machete/etapa-25/` (lista in recomparare cu
   coloana „Ultima modificare", „Despre", editarea colorata): „da" sau ce
   schimb.
2. Pe Windows: „Deschide un instantaneu" -> „Alege fisierul…"; la deploy,
   „Alege folderul…" si „Deschide folderul" dupa scriere. Dialogul nativ nu
   se poate proba pe Linux.
3. Pe un server real: coloana „Ultima modificare" vine din
   `sys.objects.modify_date` (interogarea e noua, neprobata pe SQL Server).
4. In editare (`e`): scrisul, selectia si cursorul raman normale, iar
   culorile urmeaza textul fara intarziere.

**2026-11-22, de probat de Mihai pe Windows** (etapa 24, nimic din asta nu se
poate vedea pe Linux):

1. **Proba de SQL pentru F-D7** (mai jos, neschimbata). Garda e deja in
   scripturi; proba spune daca chiar opreste. Apoi, pe o baza de test, un
   deploy cu un obiect stricat la mijloc: scriptul trebuie sa se opreasca cu
   „GMotion: <obiect> a cazut; restul scriptului nu se mai executa."
2. In `gmotion-ui`: un obiect doar in Martor se deschide cu Enter (tot codul
   verde); „Anuleaza" in timpul unei comparari lungi elibereaza procesorul;
   o recomparare pe o baza oprita spune pe lista ca a esuat si lasa lista.

Candidatii pentru etapa urmatoare (alege Mihai): evidentierea de sintaxa in
timp ce scrii; deciziile vechi (selectorul de fisiere, `DROP` la deploy,
„Ruleaza" din aplicatie); proba pe Windows vechi.

**Capcana noua:** `target` creste repede peste discul sesiunii (35 GB). Pe
Linux, poarta se ruleaza cu `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0`; un „Bus error" la linker inseamna disc plin.

**2026-11-23, audit independent: `cercetare/audit-qa-2026-11-23.md` (nota
6/10 la pornire), remediat in aceeasi zi** — vezi „Verdicte" la final.
**Urmatorul pas:** un audit nou, independent, pe codul de acum, ca sa existe
o nota masurata; apoi probele pe SQL Server de mai jos si deciziile lui Mihai.

**2026-11-22/23, audit nou: `cercetare/audit-qa-2026-11-22.md` (nota 6/10
la pornire).** Mihai: varianta 2 la C2, apoi „rezolva toate problemele".
Facute: toate criticele si marile (A1-A3, B1-B4), toate mediile (C1-C12) si
aproape tot din D si din itemii vechi — vezi „Verdicte" si „Ramase, cu
motiv" la finalul auditului. **Urmatorul pas:** raspunsurile lui Mihai la
deciziile de mai jos, apoi „da"-ul pe capturile etapei 23.

**Decizii de la Mihai** (blocheaza doar punctele lor): PageUp/PageDown in
editor (obiect sau derulare); `a=1` / `a = 1` sa fie identice (divergenta
noua fata de v3.4); schimbarile de aspect din V5/V11/V14/V17 si F-A9
(obiect dintr-o singura parte in editor), care cer macheta.

**De probat de Mihai pe SQL Server real** (C11, F-B2, F-B3, F-B6, scrise
fara server): cu un utilizator fara `VIEW DEFINITION` pe o baza si fara
`VIEW SERVER STATE`:

```
gmotion testeaza --server SRV --utilizator u_limitat --parola-stdin
gmotion baze --server SRV --utilizator u_limitat --parola-stdin
gmotion compara --server SRV --utilizator u_limitat --parola-stdin --referinta Martor
```

Astept: `testeaza` merge (fara eroare pe `dm_os_sys_info`); `baze` nu
listeaza bazele fara acces; `compara` se opreste cu `GM-DB-012` si numele
primelor obiecte, nu le arata „criptate". Imi trebuie iesirea celor trei.

**2026-11-21, de probat de Mihai:** segmentarea nu mai lipeste `BEGIN` /
`END` de vecini (vezi `JURNAL.md`). In `gmotion-ui`, pe
`uspMnfg_WizOnJobLevelBeforeSave` (`CharismaERP_CEAAS` -> `CharismaERP_GetsBet_Copy`):
antetul trebuie sa fie acum „egal", iar `BEGIN`-ul si corpul diferente
separate; „Aplica" pe oricare nu mai strica obiectul. Si pe cateva proceduri
reale cu `IF ... BEGIN ... END`: o instructiune adaugata la capatul unui
`BEGIN` trebuie sa fie o diferenta singura, fara `END`-ul.


**Proba pe Windows vechi (cerut de Mihai, 2026-11-20), in asteptare.** Din
Rust 1.78 executabilul obisnuit cere Windows 10 / Server 2016+; `JURNAL.md`
(„tinta e si un Server 2012 curat") e deci depasit pana la proba. Varianta
`x86_64-win7-windows-*` (nightly, `-Z build-std`) compileaza tot workspace-ul
fara schimbari. Importurile, verificate pe build-ul GNU facut aici:
`gmotion.exe` n-are nimic peste Windows 7; `gmotion-ui.exe` cere
`combase.dll` si `api-ms-win-core-winrt-error` (Windows 8+, din `windows-core`,
adus de `fontique` / Slint), deci fereastra nu porneste pe 2008 R2. Mihai
construieste cu `unelte\construieste-win7.bat` si ruleaza pe server
`gmotion.exe --help`, `gmotion.exe compara ...`, `gmotion-ui.exe
--previzualizare`; imi trebuie versiunea de Windows si ce se intampla la
fiecare. Dupa proba: etapa cu scriptul in poarta si verificarea importurilor.

De cerut pe Windows, cand are timp: cat dureaza deschiderea listei dupa
comparare pe baza lui (dependentele se calculeaza acum acolo); tragerea unui
bloc se simte natural; previzualizarea la hover apare fara intarziere.

**Tot pe „da"-ul lui Mihai, mai vechi:** capturile hartii
(`cercetare/capturi/harta-*.png`) si perechile conectarii
(`cercetare/machete/conectare-noua/capturi/pereche-*.png`).

Fara etapa inca: evidentierea de sintaxa **in timp ce scrii** in editare
(`cercetare/lipsuri-portare.md`). De probat intai daca se poate in Slint
(`TextInput` nu are culori pe bucati).

La pornire: `python3 -I unelte/harta-cod.py`, apoi cauti in `HARTA-COD.md`
si citesti doar intervalul (CLAUDE.md §0).

- **Platforma cu module:** deocamdata ramane un singur modul, „comparare
  obiecte" (`diff-obiecte`).

**Rulare pe Windows, de cerut lui Mihai cand are timp** (ce n-am putut proba
pe Linux):

```
gmotion-ui --previzualizare
gmotion-ui --tema luminos --previzualizare
```

si, pe un server real, o comparare cu **doua-trei baze bifate**. Ce vreau sa
stiu: (1) daca umbrele insulelor din editor se misca greu prin RDP (daca da,
se scot umbrele, nu insulele); (2) cat tine bara de progres pe bazele lui si
daca „Anuleaza" raspunde pe loc; (3) daca tragerea unui bloc peste panoul din
dreapta se simte natural sau e prea sensibila.

**Si o proba de SQL, pentru F-D7** (oprirea deploy-ului intre obiecte). Nu pot
afla pe Linux ce vede `@@ERROR` **dupa un `GO`**, iar fara asta n-am ce scrie
in script. Pe o baza de test, in SSMS sau `sqlcmd`:

```
CREATE OR ALTER PROCEDURE dbo.pTestEroare AS SELECT * FROM dbo.TabelaCareNuExista;
GO
IF @@ERROR <> 0 PRINT 'eroarea se vede dupa GO'; ELSE PRINT 'nu se vede';
GO
```

Imi trebuie exact ce tipareste al doilea batch. Daca iese „nu se vede",
oprirea intre obiecte se face altfel (`sqlcmd -b`, sau o variabila de
sesiune scrisa de fiecare batch), si atunci e o decizie, nu o reparatie.

Ramase deschise, documentate: performanta patratica pe obiecte uriase (se
vede si in editor: ~3,1 s pentru un obiect de 20.000 de linii, o singura data,
la deschidere), nume case-insensitive intre baze, divergentele Unicode fata de
JS (in afara de BOM), serverul in cheia sesiunii, nume rezervate Windows ca
nume de modul, dependentele prin SQL dinamic sau sinonime.

## Ce a adus etapa 20 (motorul), pe scurt

Nu e in `git log` doar ca lista de commit-uri, ci ca schimbare de capabilitati:

- **alinierea coboara la linie** in interiorul unui bloc imperecheat: `AS` sta
  langa `AS`, nu langa `@UserId INT,`. Liniile goale si comentariile ies din
  imperechere (normalizarea oricum le ignora) si sunt marcate `ignorata`;
- **stratul de plasare exista** (`core::plasare`, port 1:1 din v3.4, cu
  pragurile 55 / 8 / 40 / 70): fara el nu se puteau scrie drag & drop,
  „Plaseaza aici", randul-fantoma si modul ghidat corect;
- **lista si editorul numara la fel** (F-M4 inchis);
- **scorul nu mai e patratic**: 16.000 de linii in 0,53 s in loc de 38 s, cu
  acelasi rezultat;
- `gmotion diferente` arata si alinierea pe linii, si plasarea.

Masuratori curente: `cd rust && cargo run --release --example masura_scor`.

**Urmatorul pas concret:** etapa 21 — maparea bloc -> loc in canal, randul
fantoma „aici vin blocurile ... din Martor", eticheta pe bloc, drag & drop,
previzualizarea la hover. Toate au acum pe cine intreba:
`modul::plasari_obiect`. Tinta: `cercetare/machete/editor-functii/`.

## Ce astept de la Mihai

**Doua probe ramase din etapa 33** (etapa s-a inchis fara ele, vezi
`JURNAL.md` 2026-11-28; se pot face oricand, nu blocheaza etapa 34).
`unelte\porneste.bat --fps`, pe baza reala de ~12.000:

1. Lasa aplicatia 30 s fara s-o atingi: in jurnal nu trebuie sa apara nicio
   linie `gmotion::cadre`.
2. Clic in Object Explorer, schimbat de taburi, Ctrl+W: cifra `peste_16_7`
   din jurnal. Ea decide daca mai e nevoie de lucru pe desenarea editorului.

**Si o privire pe meniul nou** (`cargo run -p gmotion-app`, sau
`unelte\porneste.bat`): arata ca macheta? Capturile din container sunt in
`cercetare/machete/tema-spatiala/aplicatie-*.png`.

**Decizii inca deschise** (nu blocheaza nimic): dialogul nativ de fisiere
(`rfd`); textul ecranului „Despre" (cerut de licenta Slint); implicitul pentru
`--certificat`; specificatia modulului `upgrade`; repo-ul public; paritatea
portii pe `cmd` (acum cere Git Bash sau WSL).

Deciziile din audit (F-M3, F-A18, F-B5) si din etapa 12 (`DROP`, „Ruleaza")
au primit raspuns pe 2026-11-19: vezi `JURNAL.md`.

## Capcane active

Lucruri care te-ar face sa gresesti chiar acum, daca nu le stii:

- **Un `Cell` captat in `deseneaza` se copiaza, nu se imparte.** `deseneaza`
  se cloneaza la fiecare legare de callback (`pe_stare!`), si un
  `Cell<T: Copy>` captat pleaca in clona ca **copie**: fiecare buton deseneaza
  cu memoria lui, pornita de la zero. Simptomul a fost o bara laterala care
  nu se strangea (2026-12-07). Orice memorie a redesenarii se pune in
  `gmotion_app::memorie::Memorie`, nu intr-un `Cell`.

- **Fereastra n-are rama de sistem** (etapa 41). Mutarea si redimensionarea
  le face sistemul (2026-12-14): `resize-border-width` si `drag_window` din
  filtrul winit, pe zona `titlu-h` x (latime - `titlu-butoane`). Un buton nou
  in bara de titlu mareste `titlu-butoane`, altfel apasarea pe el muta
  fereastra. Nimic din ele nu se vede cazand pe Linux fara
  manager de ferestre, deci o schimbare acolo se cere probata pe Windows,
  nu „pare in regula".
- **Un element care apare doar la hover nu poate avea zona lui de atingere**
  daca e tinut de `if alta-zona.has-hover`: cursorul ajunge pe el, zona de
  dedesubt pierde hover-ul, elementul dispare si apasarea cade pe rand.
  Creionul si crucea sesiunilor exista mereu si doar se sting (`opacity`).
- **Hasura golurilor e o imagine pictata in Rust**, nu o culoare din tema: la
  comutarea temei trebuie repictata explicit, altfel ramane a modului vechi.
  Orice altceva desenat in Rust din paleta are aceeasi problema.
- **Culorile nu se mai scriu in `.slint`.** Poarta cade. Un jeton peste
  `0xffffff` poarta si octetul de transparenta (`0xAARRGGBB`): asa stau
  umbrele si voalurile.
- **Capturile si harness-urile nu arata bara de titlu** (`bara-titlu` e
  stinsa implicit, binarul o aprinde). Daca masori cote pe un ecran, masori
  fara ea; in aplicatie totul coboara cu 30 px.

- **Un fisier temporar de test cu nume previzibil pica poarta aleator.**
  `platforma/tests/actualizare.rs` numea fisierul dupa lungimea octetilor, iar
  doua teste paralele cu date de aceeasi marime isi suprascriau datele; poarta
  cadea o rulare din cateva zeci, niciodata cand rulai testul singur. Reparat
  cu un contor atomic in nume (2026-12-05). Daca mai vezi un esec „imposibil"
  care nu se reproduce izolat, caut-o aici intai.
- **Un fond rotunjit mare sau un `drop-shadow` pe o zona care se deruleaza
  costa la fiecare cadru** (software-renderer, desenare completa): ~1,5 ms
  fondul rotunjit de marimea listei, ~2 ms umbra cu blur, la 1920x1080. Zonele
  se fac cu `Zona` din `comune.slint` (dreptunghiuri drepte, colturi mici,
  gradienti); orice decor nou se masoara cu `masura_ui` inainte si dupa.
- **Monitorul de cadre sta pe filtrul de evenimente winit** al ferestrei
  (`on_winit_window_event`, functia `unstable-winit-030`, deci `slint` e
  fixat `~1.19` in `app`). Filtrul e unul singur pe fereastra: un al doilea
  `on_winit_window_event` il inlocuieste pe al monitorului.
- **Pe ecranul editorului, redesenarea nu reface ecranul listei** (randuri,
  previzualizare, panou). Orice drum care schimba ecranul trebuie sa treaca
  printr-o comanda (deci printr-o redesenare), altfel lista ramane in urma.
- **Coloana din editor si nodurile arborelui** se refac dupa amprente
  (`AMPRENTE_COLOANA`), ca lista: un camp nou pe rand sau pe nod trebuie sa
  intre in `amprente_randuri` / `amprenta_noduri`.
- **Salvarea amanata ruleaza pe alt fir.** Una explicita (`salveaza`) o
  asteapta pe cea in curs; la iesire `termina_salvarea`. Doua scrieri
  simultane pe acelasi fisier nu au voie sa existe.
- **Desenarea editorului e partea care ramane** (~12 ms o pictare completa,
  ~22 ms la schimbarea obiectului, 1920x1080, in container). `masura_ui` o
  masoara separat de Rust.

- **Ecranele nu mai sunt ferestre** (etapa 31). O proprietate sau un
  callback nou pe radacina unui ecran ajunge in Rust prin generatorul din
  `rust/fereastra/build_shell.rs`, care citeste doar declaratiile cu exact 4
  spatii de indentare (`in property`, `out property`, `in-out property`,
  `callback`, `public function`). Pe alt format nu se vede in Rust si
  compilarea cade la apel, cu „no method named ...".
- **Sub Xvfb, tastele trimise cu XTest nu ajung in aplicatie** (nici in
  campul de cautare). Clicurile si mutarile de mouse da. Tastele se probeaza
  cu testele headless din `fereastra` (`dispatch_event`), nu cu capturi.
- **Randurile listei se refac doar cand se schimba amprenta lor**
  (`amprente_randuri`, una pe rand, din 2026-11-25). Un camp nou pe
  `RandListaUi` care se poate schimba fara sa se schimbe obiectul trebuie pus
  si in amprenta, altfel ramane vechi pe ecran.
- **`set_rendering_notifier` nu merge** cu software-renderer pe winit
  (`Unsupported`). Monitorul de cadre (`--fps`) masoara intervalul dintre
  cadre intr-o desenare continua; cu el aprins, CPU-ul nu mai sta in repaus —
  e unealta de proba, nu se lasa pornit.
- **Un decor pe tot ecranul se plateste la fiecare cadru.** O imagine cu
  transparenta scalata sub lista costa ~9 ms din ~13 pe cadru de derulare.
  Ce se pune sub zone care se deruleaza: opac, amestecat dinainte, si masurat
  cu `masura_ui` (care randeaza in pixeli; inainte de 2026-11-25 nu randa).
- **Tintele wasm32 / windows-msvc** lipsesc dintr-un container nou:
  `rustup target add wasm32-unknown-unknown x86_64-pc-windows-msvc`, altfel
  poarta le sare (si o spune). Pentru capturi sub Xvfb mai trebuie
  `libxkbcommon-x11-0` si `pip install python-xlib`.

- **Poarta de aici nu e poarta lui Mihai.** Containerul are clippy 1.97,
  masina lui 1.100: doua lint-uri cadeau doar la el, pe cod care trecea aici.
  Cand vrei sa stii ce vede el, `cargo +1.100 clippy --all-targets`, si fara
  `-D warnings` la prima rulare, altfel primul crate cazut ascunde restul.
  Tintele `wasm32` si `windows-msvc` lipsesc si ele aici: poarta le sare si o
  spune in iesire — se citeste, nu se presupune verde.
- **Fixture-urile nu trec prin autocrlf (din 2026-11-25).** `referinta/` si
  `mostenire/` sunt `-text` in `.gitattributes`, fiindca poarta le compara
  octet cu octet. Fara asta, pe Windows poarta e rosie pe veci, iar
  `git diff` nu arata nimic, fiindca normalizeaza terminatoarele. Daca cineva
  pune o regula noua in `.gitattributes`, ultima linie care se potriveste
  castiga: exceptiile stau la sfarsit, nu la inceput. Si un generator de
  fixture scrie LF explicit (`newline=""` in Python, octeti in JS): in modul
  text, pe Windows, Python traduce `\n` in `\r\n` si fixture-ul iese altul
  decat pe Linux.
- **Un test care citeste un fisier de sesiune nu-l citeste ca text.** Pe
  Windows e criptat cu DPAPI, deci `read_to_string` cade cu „stream did not
  contain valid UTF-8" — in test, pe o cale care in produs merge. Se trece
  prin `protejare::deprotejeaza`, ca aplicatia (`cauta_sesiunea` din
  `cli/tests/cli.rs`).

- **Latimea tabelului nu se citeste din layout.** O proprietate care citeste
  latimea propriului parinte face bucla de legaturi in Slint („Recursion
  detected" la rulare, nu la compilare). Coloanele listei se decid din
  `root.latime-fereastra` minus panoul, pe fereastra. Si `latime-fereastra`
  **nu** se leaga de `root.width`, din acelasi motiv: se actualizeaza din
  `changed width`.
- **Coloanele listei dispar pe rand cand nu incape numele.** Regula e in
  `Coloane` din `lista.slint`, iar testul
  `numele_obiectului_are_loc_la_toate_rezolutiile` o pazeste. Daca adaugi o
  coloana, pune-o in cascada; nu cobori pragul din test.
- **Poarta nu mai regenereaza fixture-urile de referinta, le compara.** Daca
  pasul „harness" cade cu „regenerarea ar schimba ...", intai presupui ca
  portul Rust e gresit (regula 2). Regenerarea intentionata trece prin
  `unelte/regenereaza-fixture.sh`, cu motivul in `JURNAL.md`.
- **Poarta cere exact o etapa ACTIVA**, deci si zero o face rosie. Intre
  etape se deschide una noua din `etape/SABLON.md`.
- **Amprenta unei bife poarta si forma exacta a obiectului.** `Amprenta` are
  acum `exacta`, comparata doar cand o au amandoua partile: sesiunile de
  dinainte de 2026-11-24 n-au, si raman valabile. Nu compara amprente cu
  `==`; foloseste `se_potriveste`.
- **Un text final egal cu afisarea tintei nu intra in script.** E decizia
  „pastreaza tinta": obiectul se pastreaza in sesiune, dar deploy-ul n-are ce
  scrie pe el (`de_deployat_cu_tinte`). Un test care numara pasi dupa ce a pus
  texte finale egale cu tinta va numara mai putin.
- **Etichetele blocurilor din editor sunt date, nu text.** `Rand::eticheta` e
  un `Eticheta`; textul se face la desenare, cu `text_eticheta(..., limba)`.
  La fel motivele impactului (`impact::Motiv`, scrise de `app`).
- **Oprirea deploy-ului intre obiecte nu trece de marginea fisierului.**
  Scripturile impartite o spun in antet si cer `sqlcmd -b`. Pana la proba lui
  Mihai, nu promite altceva in interfata.

- **`BEGIN` si `END` au blocuri proprii (din 2026-11-21).** Un test sau o
  asteptare care lipeste `BEGIN` de antet sau `END` de ultima instructiune e
  scris pe segmentarea veche. Exceptia: `BEGIN`-ul care e corpul unui `IF` /
  `WHILE` / `ELSE` ramane cu acesta (`asteapta_corp`). Divergenta fata de
  v3.4 e listata in trei locuri: `DIVERGENTE_DELIBERATE`
  (`conformitate.rs`), `SEGMENTARE_DIFERITA` (`plasare.rs`) si
  `testsimilitudine.asteptari.json`.

- **O diferenta din editor poate fi mai multe blocuri ale motorului**
  (`ModelEditor::grupuri`, din `core::grupuri_diferente`). Ce aplica o
  diferenta se ia din `grupuri[k]`, nu din `blocuri[k]` (acela e doar primul).
  `gmotion editare` numara la fel; un test care numara blocuri ca diferente
  e gresit.
- **Nu mai exista rand-fantoma separat.** Locul unde vin blocurile fara
  corespondent e chiar partea din dreapta a randurilor lor (`Rand::inserare`,
  primul cu `fantoma` si textul). Un test care cauta un rand fara linie in
  stanga, ca loc de inserare, e scris pe desenul vechi.
- **Randurile afisate au trei feluri**: 0 cod, 1 pliere, 2 eticheta (deasupra
  blocului, `diferenta: -1`). O socoteala pe randuri afisate care uita de
  eticheta greseste cu unu (s-a intamplat de doua ori in etapa 23).

- **Scurtaturile cu litera cer Ctrl, pe ambele ecrane** (Mihai, 2026-11-20):
  o litera singura, scrisa in cautare, ajungea si la `FocusScope` si bifa sau
  punea in plan. O scurtatura noua se scrie `e.modifiers.control && (e.text
  == "x" || e.text == "X")`; Ctrl+W e „inchide tabul", deci wrap-ul e Ctrl+L
  si „ascunde lista" Ctrl+B. Sagetile, Enter, Esc, F-urile raman simple.
- **Un camp de text pe un rand se scrie cu `CampText`** (`comune.slint`), nu
  cu `TextInput` gol: acela nu se deruleaza dupa cursor si iese din chenar.

- **„Folosit de" si „Foloseste" nu vin din aceeasi baza.** Primul din
  Modificata (unde loveste deploy-ul), al doilea din Martor (codul care s-ar
  deploia), in afara de Extra. Un test care le asteapta din aceeasi baza e
  gresit, nu codul. Panoul le ia din `dependente_obiect`, nu din impact:
  obiectele identice n-au impact, dar pot fi folosite.

- **Un bloc se scrie doar prin `gmotion_core::aplica_blocuri`.** Editorul
  intreaba plasarea prin `plasari_aliniere`, pe aceleasi blocuri; `compune`
  pune blocul la pozitia din diff, fara plasare. Un al treilea drum ar face
  ecranul sa promita alt loc decat cel in care scrie (bug-ul din etapa 21:
  blocul mutat iesea dublat). Si `uneste_cursor` trebuie dat la fel peste tot.
- **Locul aprins la tragere e pe diferenta, nu pe rand** (`tinte-de-la` /
  `tinte-pana-la`): mai multe blocuri pot cadea pe acelasi rand-fantoma.
- **Discul containerului se umple din `target/debug/incremental`** (~8 GB
  dupa o zi). Simptomul e „ld terminated with signal 7 [Bus error]", nu
  „no space". Se sterge `target/debug/incremental` si `target/debug/examples`;
  `CARGO_INCREMENTAL=0` il tine mic.

- **Imperecherea blocurilor se decide intr-un singur loc:** `plan_blocuri` din
  `core/src/diff.rs`. Si `diff_aliniat`, si `rezumat_rapid` citesc de acolo.
  Daca numeri diferentele altundeva, lista si editorul redevin doua pareri
  (F-M4).
- **Plasarea are doua surse, cu precedenta clara.** Cand diff-ul a imperecheat
  deja blocul (rand `modificat`), aia e plasarea; `core::plasare` raspunde doar
  pentru blocurile fara pereche. Vezi `modul::plasari_obiect`. Daca inversezi
  precedenta, „Aplica" scrie in alt loc decat arata ecranul.
- **`RandAliniat` are cate o pozitie in bloc pe fiecare parte.** Liniile nu mai
  sunt imperecheate pe index, deci un singur `linie_in_bloc` ar fi gresit pe
  una din parti.
- **Fixture-ul de plasare se regenereaza ruland pagina v3.4**, nu extragand
  cod: `unelte/regenereaza-fixture-plasare.sh` (cere `node` si `playwright`;
  regenerarea e numai de acolo, explicit, cu motivul in `JURNAL.md`: poarta
  n-are niciun pas de plasare, si fixture-ul nu se atinge la rulare).
- **Garda de cost (`core/tests/cost.rs`) e pe numarul de pasi, nu pe timp.**
  Daca o schimbi in masuratoare de timp, devine instabila pe o masina
  incarcata, si prima oara cand cade nimeni n-o sa o creada.

- **Fara `width: parent.width / N` pe copiii unui layout.** Layout-ul isi ia
  marimea din copii: in 1.19 da „Recursion detected" la rulare (testele o
  prind, compilarea nu). Impartirea egala: `horizontal-stretch: 1` si
  `preferred-width: 1px` pe fiecare.
- **Wrap-ul se calculeaza in Rust** (`rupe_linia`, randuri de continuare),
  la latimea din `coloane-wrap` (Slint). Latimea caracterului e aceeasi in
  ambele locuri (`CARACTER_MONO`, 7,52 px); daca se schimba fontul, se
  schimba in amandoua.
- **Fara `double-clicked` in `.slint`.** Pe Windows nu ajungea (jurnalul
  din 2026-11-19). Dublul clic se numara in Rust, cu `dublu_clic::DubluClic`,
  in handlerul clicului simplu. Daca il pui si in Slint, se deschide de doua ori.
- **Jurnalul de sesiune** e in `%APPDATA%\GMotion\jurnale\` (ultimele 10).
  Fiecare actiune are o linie; ce ruleaza pe alt fir (test, baze, comparare)
  isi scrie si rezultatul. Un buton fara linie in jurnal nu e legat.
- **Obiectul din tabul activ e mereu selectia listei** (`Lista::selecteaza_cheie`).
  O comanda noua pe „obiectul curent" lucreaza pe selectie, ca toate celelalte;
  nu tine un al doilea „curent" in taburi.
- **Pozitia editorului vine din `ocupat` / `stanga`** in `editor.slint`, nu
  din `latime-lista`: coloana poate fi fara pin (peste editor), banda sau pe
  dreapta. Un element nou asezat cu `latime-lista` iese sub coloana.
- **Mediul cloud: `~/.cargo/config.toml` fara debuginfo si incremental.**
  Altfel `target` creste la ~30 GB si linkerul cade cu „Bus error" (disc plin).

- **Harta se picteaza la pixelii fizici** (`picteaza_la(.., factor)`), iar in
  `lista.slint` imaginea are `width = source.width / factor-harta`. O imagine
  noua pictata cu `picteaza` (1x) si pusa acolo iese pe jumatate pe un ecran
  scalat 2x — sau, invers, uitata latimea, iese dubla.
- **Un obiect care „difera doar in hinturi" n-are blocuri in editor**:
  normalizarea uneste hinturile, deci editorul arata 0 diferente, desi lista
  il da modificat. E deliberat (F-M3): se pune in plan, iar deploy-ul duce
  textul exact. Nu e un bug de aliniere.
- **`Limba` sta in `core`**; fiecare ecran o afla cu `limba_curenta(ui)` din
  globalul `Texte`. Un text nou facut in Rust pentru om trece prin
  `limba.alege(ro, en)` sau `limba.numar(..)`, altfel ramane in romana cand
  fereastra e in engleza.

- **Modelul editorului se tine minte pe o cheie** (obiect + amprenta textului
  final + unirea cursorului), si `model_editor()` da un `Ref`, nu o copie. Daca
  adaugi o stare noua de care depinde modelul si n-o pui in `CheieModel`,
  editorul arata ceva vechi. `refaceri_model()` spune de cate ori s-a
  construit: asa se probeaza ca desenarea nu-l reface.
- **Un `Ref` tinut peste o chemare `&mut self` da panica.** De-aia desenarea
  din `main.rs` ia `salvat` inainte si face `drop(model)` dupa `incarca_editor`.
- **Nu mai exista al doilea lexer in `segmentare`.** Linia curatata vine din
  `lexer::segmente`. Daca scrii acolo inca o scanare de caractere, intorci
  P3: `[Case]` inghite tot obiectul.
- **Lucrurile lungi nu se mai fac pe firul ferestrei.** `fir::Lucru<T>` plus un
  slot in `Stare` si o bucata in ceas. Un apel nou care atinge serverul (sau o
  baza mare) merge la fel, altfel fereastra ingheata iar.
- **Spatiul pe disc al containerului se termina.** `rust/target` creste peste
  30 GB, mai ales `debug/incremental` si `debug/examples`. Daca un `cargo`
  cade cu „No space left on device": sterge-le, se refac singure.

- **Capturile se fac si la 1366x768 si la 1024x768**, nu doar la 1440x900.
  Toate erau la 1440 pana la auditul QA, si de aceea butoane iesite din ecran
  (V1-V3) n-au fost vazute niciodata. Comenzile: `cercetare/capturi/README.md`.
- **Intr-un `HorizontalLayout` cu `alignment: start` nimic nu se intinde.**
  `horizontal-stretch` e ignorat acolo; o bucata care trebuie sa ia restul
  latimii primeste `width` calculat (vezi `Jumatate` din `comune.slint`).
  Pus gresit, codul din editor dispare cu totul si raman doar numerele.
- **Cat se poate derula codul pe orizontala se afla din Rust**
  (`latime_continut`: cea mai lunga linie × latimea unui caracter mono).
  Slint nu da latimea unui text fara sa-l deseneze. Daca se schimba fontul sau
  marimea din editor, se schimba si constanta.

- **Un camp din Slint nu mai urmeaza modelul dupa prima tasta.** `text:
  root.text` e o legatura care se rupe la editare. De-aia `Camp` din
  `conectare.slint` rescrie textul pe `changed text` (F-A2). **Campul de
  parola face exceptie**: modelul ii da doar buline cat lungimea parolei, deci
  rescris cu ele prima tasta de dupa ar trimite bulinele **ca parola**. Daca
  scoti exceptia, testul `campurile_din_conectare_...` cade.
- **Fereastra de test n-are dimensiune.** `MinimalSoftwareWindow` porneste la
  0x0 si aranjarea iese degenerata: clicurile nu gasesc nimic din al doilea
  card. Un test cu mouse-ul cheama `window().set_size(...)` intai.
- **Ce se vede pe ecran nu e ce a rulat.** Compararea merge pe alt fir, iar
  formularul primeste tastatura cat ruleaza. De-aia `Comparata::referinta` si
  `Stare::referinta` exista, si de-aia `Stare::parte` intoarce `Option`
  (`None` cat ruleaza): compilatorul cere tratat cazul la fiecare camp (F-A3).
- **`curata` nu atinge bazele din afara compararii de acum.** Fara filtrul pe
  baze, bifele, omisiunile si textele finale ale unei baze comparate alta data
  se sterg toate (C3/C4). `Sesiune::adauga_baze` adauga, nu inlocuieste.
- **Cheia unei sesiuni e (sursa, referinta)**, iar identitatea sursei vine din
  `SursaObiecte::identitate`, nu din `descriere()` (care se schimba cand se
  schimba autentificarea) si nu din calea instantaneului.

- **Textul de afisare e si textul care pleaca in baza.** `pregateste_afisare`
  da si ce vede editorul, si ce trimite „Aplica toate". De-aia nu mai atinge
  interiorul sirurilor (C5): granitele vin din `lexer::segmente`. O regula
  noua pe text acolo schimba datele produse de proceduri in PROD.
- **Un text final egal cu textul bazei NU e lipsa de editare**, e decizia
  „pastreaza tinta" (modul ghidat, „din tinta" la tot). De-aia `Editari::pune`
  nu-l mai sterge; doar „Reset" sterge decizia. Daca il stergi iar, deploy-ul
  scrie toata sursa peste ce a ales omul sa pastreze (F-A5).
- **Planul de deploy nu se refoloseste pe o cheie incompleta.**
  `deploy::Cheie` = ce e in plan + amprenta textelor finale +
  `Aplicatie::id_comparare`. Daca adaugi o stare noua de care depinde planul
  si n-o pui in cheie, se intoarce C1/C2: scriere cu text vechi sau cu garda
  mostenita de la alta comparare.
- **Liniile scrise de GMotion in scripturi au `\r\n`, codul obiectului nu se
  atinge.** `crlf()` nu se cheama niciodata pe un text care contine `o.cod`
  (F-D2 si C5 sunt aceeasi regula din doua parti).

- **Dublu clicul pe rand trimite intai doua clicuri.** Slint cheama
  `clicked` de doua ori, apoi `double-clicked`: panoul se deschide, se
  inchide, apoi `Deschide` il redeschide. Un test care asteapta doar
  „deschide" la dublu clic e gresit.
- **Nota nu se rescrie din Rust cat scrii.** `incarca_detalii` pune `nota`
  doar cand se schimba `nota-id`; altfel fiecare tasta ar muta cursorul si ar
  taia spatiul de la capat. Nota se salveaza pe `nota-id`, nu pe selectie.
- **Impactul lexeaza toata baza comparata la prima deschidere a panoului**
  (`OnceCell` in `Aplicatie`). Pe baze mari, primul clic poate dura; nu
  muta calculul in `deseneaza` fara panou deschis.
- **Intre doua ecrane se arata intai fereastra noua, apoi se ascund
  celelalte.** `slint::run_event_loop()` se opreste cand nu mai e **nicio**
  fereastra vizibila, deci „ascunde tot, apoi arata" inchide aplicatia pe loc
  — exact la trecerea de pe conectare pe lista. Gasit de Mihai pe Windows,
  2026-11-18; trecerea sta acum intr-un singur loc, `main::arata`.
- **Nicio fereastra nu se probeaza pe Linux-ul meu.** Capturile randeaza
  ecranul direct, fara bucla de evenimente, deci nu spun nimic despre
  pornire, inchidere sau trecerea intre ecrane. Un bug de ciclu de viata se
  vede doar rulat pe Windows.

- **Cheia unui rand e `(baza, schema.nume)`, nu `schema.nume`.** De cand o
  referinta se compara cu mai multe baze, acelasi obiect apare o data pentru
  fiecare baza. Orice cautare dupa nume singur loveste randul gresit:
  `Lista::{pune_deploy, scoate_din_plan, in_plan}` si `Aplicatie::rand` cer
  amandoua partile.
- **Obiectele identice sunt puse in lista de `Aplicatie`, nu de comparare.**
  Randurile lor nu exista in `Comparare::randuri`. Cine construieste o lista
  pe langa `Aplicatie` pierde categoria „Identice" — si asta a fost exact
  bug-ul din captura.

- **Bifa nu re-aplica filtrul pe loc, si asta e deliberat** (ca in v3.4:
  `marcheazaRezolvat` nu cheama `renderLista`). Cu filtrul „Nerevizuite"
  activ, randul bifat ramane pe ecran pana se atinge filtrul din nou. Un test
  care asteapta sa dispara pe loc e gresit, nu codul.
- **Codurile coloanelor sortabile stau in doua locuri:** `global Sortare` din
  `lista.slint` si `model_lista::Ordine` (prin `cod_ordine` /
  `ordine_din_cod`). Daca una se muta si cealalta nu, clicul pe „Tip" ar
  sorta dupa linii fara ca nimic sa cada; de-aia exista
  `codurile_de_sortare_se_potrivesc`.
- **Un cap de coloana care se intinde primeste `min-width`, nu `width`.**
  Cu `width: 0px` coloana „Obiect" se strivea la zero si titlul disparea,
  desi `horizontal-stretch` era pus.

- **Un buton din schita nu se deseneaza pana nu are logica.** Schita
  (`cercetare/schita-slint/`) are butoane pe care aplicatia inca nu le are
  (Aplica toate, Mod ghidat...). Cand le portezi, adaugi logica si butonul
  in acelasi pas, cu test.
- **Harta e acum un ecran separat** (Ctrl+H sau butonul din bara listei),
  desenat peste lista in `lista.slint` (`arata-harta`). Ce patrat e sub
  mouse se decide doar in `harta::indice_la`; Slint trimite coordonatele.
- **`moved` dintr-un `TouchArea` vine doar cu butonul apasat.** Pentru
  hover se asculta `changed mouse-x` / `mouse-y`. Bula hartii vechi nu
  aparea deloc la simpla trecere a mouse-ului; capturile o aratau doar
  fiindca o chemau cu `invoke_`.
- **Antetul listei curge dupa latimea ferestrei in `lista.slint`** (`bara`:
  grupuri pozitionate din `preferred-width`). Un buton nou intra intr-un
  grup existent, nu ca element separat, altfel nu mai e luat in calcul la
  trecerea pe randul urmator. Sub 760 px fereastra nu se mai strange.
- **Cateva masuri ale hartii sunt scrise de doua ori:** `harta::CAP` (44),
  `Y_BARA` (28), `SPATIU_X / 2` (linia la -20 px) si marginile ecranului
  hartii (`loc_harta` in `lib.rs`) apar si in `lista.slint`.
  Treapta de zoom ajunge in fereastra doar ca latura (`patrat`); clicul o
  reface prin `Scara::cu_latura`, deci doua trepte cu aceeasi latura ar
  strica clicul.
  Daca muti una doar intr-o parte, clicul nimereste patratul de sub cel
  aratat. Testele din `harta.rs` nu vad `.slint`.
- **Fara diacritice nicaieri** (poarta cade). Datele de test care verifica
  nume cu diacritice raman, marcate cu `diacritice-permise` pe aceeasi linie;
  `cargo fmt` poate muta comentariul pe randul urmator, si atunci poarta cade.
- **Un jeton nou se adauga in trei locuri:** campul in `jetoane::Paleta` (cu
  valoare in ambele palete), proprietatea in `Tema` din `comune.slint`, si
  linia din `cu_jetoanele!` in `lib.rs`. Compilatorul prinde campul lipsa din
  lista si linia fara proprietate in `Tema`. **Nu prinde** o proprietate pusa
  in `Tema` si uitata in rest: ramane transparenta, iar ecranul o deseneaza
  invizibil.

- **`cercetare/schita-slint/` nu e in workspace si nu trece prin poarta.**
  E schita de fezabilitate a noii directii vizuale. Se construieste cu
  `CARGO_TARGET_DIR=../../rust/target`, ca sa refoloseasca Slint deja compilat.
  Culorile din `ui/schita.slint` se muta in `jetoane.rs` la portare.

- **Paritatea cu v3.4 nu mai e totala, deliberat.** Normalizarea nu mai atinge
  string-urile, „identic" nu mai foloseste scorul, criptatele au categorie
  proprie, iar de la auditul QA acelasi cod cu alt `QUOTED_IDENTIFIER` nu mai
  e „identic" (C6). Orice diferenta noua fata de v3.4 intra in `*.asteptari.json` cu
  motivul ei — niciodata „ca sa treaca poarta". Divergentele fata de JS stau
  in `DIVERGENTE_DELIBERATE` din `core/tests/conformitate.rs`.
- **Granitele cod / string / comentariu se decid intr-un singur loc:**
  `core/src/lexer.rs`. O regula noua pe text (in motor sau in deploy) care nu
  trece prin el reintroduce clasa de bug-uri reparata la etapa 7.
- **Testul de conformitate care cade nu inseamna fixture gresit.** Presupunerea
  implicita e ca portul Rust e gresit. Fixture-ul se regenereaza doar explicit,
  prin `unelte/regenereaza-fixture.sh`, cu motivul in `JURNAL.md`.
- **Un container nou nu are tintele wasm32 si windows-msvc.** Poarta le sare
  si iese tot „verde". Citeste lista de verificari sarite; instaleaza-le cu
  `rustup target add wasm32-unknown-unknown x86_64-pc-windows-msvc`.
- **`paritate.py` ruleaza binarul pe care i-l dai, nu sursa.** Dupa o
  modificare in Rust, reconstruieste inainte de a citi raportul — altfel
  masori binarul vechi. (Poarta il reconstruieste singura.)
- **Nu da comenzi cu parola scrisa in ele, nici in PowerShell.**
  `$env:GMOTION_PAROLA = "..."` ajunge in istoricul PSReadLine, pe disc. Parola
  se ia prin `Get-Credential`.
- **Pe Windows ruleaza cu 2 teste mai putin decat pe Linux, si e corect**
  (`auth_integrata_e_refuzata_devreme_pe_linux`, `pe_linux_marcajul_...`). Pe
  Windows in schimb ruleaza `pe_windows_datele_nu_apar_in_clar`.
- **`mostenire/` nu se atinge.** Poarta cade pe orice modificare de continut
  acolo. Daca ai nevoie de o schimbare in Python, discuta intai: probabil
  insemna ca trebuie regenerate fixture-urile.
- **Versiunea Rust NU e identica cu `mostenire/motor.py`, si asta e corect.**
  Diferentele sunt corecturi de bug — portul urmeaza semantica motorului JS.
  Nu „repara" Rust-ul ca sa semene cu `motor.py`.
- **`rust/core` nu primeste I/O.** Un singur `std::fs` acolo rupe tinta wasm si
  readuce exact problema celor doua motoare divergente.
- **`referinta/corpus_bench.json` nu e in git.** Daca `cargo run --example bench`
  se plange, ruleaza `python3 -I referinta/genereaza_corpus.py`.
- **Un bloc returnat de `split_statements` nu e garantat subsir al textului
  original** (blocurile unite se lipesc cu un singur `\n`). De-aia
  `linii_start_blocuri` are o ramura de rezerva. Conteaza la etapa de editor:
  ancorele de scroll degradeaza silentios acolo. Vezi
  `etape/01-core-consolidat.md`.
- **Codul in spatele unui `cfg` pe alta tinta nu e verificat de nimic local.**
  Nici `build`, nici `clippy`, nici testele se uita la el. Poarta ruleaza
  `cargo check` si pe windows-msvc, dar verificarea e **sarita in modul
  `rapid`** — deci inainte de a declara gata cod `cfg(windows)`, rulezi poarta
  completa.
- **Un test care umbla la variabile de mediu trebuie serializat cu un lacat.**
  `cargo test` ruleaza in paralel in acelasi proces. Vezi
  `rust/platforma/tests/sesiuni.rs`.
- **Nu doar mediul e stare globala intre teste.** Tamponul de jurnal din
  `platforma` si abonatul `tracing` (instalat de primul test care cheama
  `porneste`) sunt partajate de tot procesul. Un test care presupune ca nu
  scrie nimeni altcineva acolo cade ~1 data din 100. Logica se testeaza pe o
  instanta locala.
- **Un tip care tine acreditari nu are `Debug` derivat.** Ar tipari parola la
  primul `dbg!` sau in orice mesaj de panica. Se scrie de mana, cu redactare.
  Vezi `rust/db/src/sqlserver.rs`.
- **O conectare care merge pe Linux nu dovedeste nimic despre Windows.**
  Furnizorul de TLS difera intre tinte (`rustls` vs SChannel), si auth integrata
  nu exista pe Linux deloc.
- **O masuratoare de virtualizare cu plierea pornita nu masoara nimic.**
  `pliaza-identicul` lasa in lista ~160 de randuri dintr-un obiect de 30.000:
  timpul pe cadru iese plat si cu `ListView`, si fara el. `--example masura`
  ruleaza de-aia si nepliat; acolo se vede diferenta (12 ms fata de 711 ms).
- **In `.slint` nu se scrie nicio culoare.** Jetoanele stau in
  `rust/fereastra/src/jetoane.rs`, unde testul de contrast le vede; `Tema` din
  Slint n-are valori implicite, tocmai ca o culoare uitata sa iasa
  transparenta si sa cada testul, nu sa semene cu ceva.
- **Editorul arata culorile in sensul deploy-ului, motorul in sensul
  referintei.** Verde = doar in sursa (se va adauga in baza) = `Stare::Sters`
  in model. Incrucisarea e doar in `cod_stare` din `fereastra/src/lib.rs`.
  Daca o muti sau o dublezi, culorile se inverseaza fara ca vreun test de
  motor sa cada.
- **Poarta verifica acum ca fiecare `callback` al unei ferestre are
  `on_...` in Rust** („fiecare buton are actiune"). Un callback intern (al
  unei componente, nu al ferestrei) nu e prins: acolo raspunde testul care
  apasa tastele (`tastele_editorului_cheama_actiunile`).
- **Editorul arata sursa fata de textul FINAL, nu fata de baza.** Dupa
  „Aplica", diferenta dispare din editor; liniile schimbate fata de baza sunt
  marcate (adus / scris de tine) de `marcheaza_textul_final`. Textul final e
  legat de amprenta: daca obiectul se schimba pe server, editarea cade
  singura (`modul::Editari`).
- **O captura nu dovedeste ca un buton merge.** Uneltele de captura pornesc
  ecranul direct in starea ceruta; un comutator nelegat arata perfect in
  captura. Asa s-au declarat „gata" etapele 8-11 cu 7 butoane moarte. Un
  buton se probeaza prin handler-ul lui (`on_*` in `app/src/main.rs`) si
  printr-un test care il apasa.
- **Directorul de deploy are acum si subdirectorul `revenire/`.** Un test sau
  un script care ia „primul fisier" sau numara intrarile din director
  greseste. Revenirea sta separat tocmai ca `*.sql` din director sa nu o
  includa.
- **Garda de deploy primeste obiecte recitite.** Data cu cele de la comparare,
  compara un lucru cu el insusi si trece mereu.
- **Doua teste care folosesc acelasi director temporar se strica unul pe
  altul.** `cargo test` ruleaza in paralel; un test care sterge directorul la
  final il sterge de sub celalalt. Numele directorului primeste si o eticheta
  a testului, nu doar PID-ul. Pacalit o data la `app/tests/flux.rs`.
- **Un fuzz care trece nu e un fuzz care functioneaza.** Cand adaugi un test de
  invariante, strica deliberat codul si uita-te daca il prinde. Prima versiune a
  fuzz-ului de segmentare trecea si cu urmarirea literalelor scoasa complet.
