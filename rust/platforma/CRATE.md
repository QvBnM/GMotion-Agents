# gmotion-platforma

<!-- api-hash: e1f212c203b9ac20 -->

## Rol

Ce e comun tuturor uneltelor: unde stau datele, sesiuni, configurare, jurnal,
contractul de modul si rutarea.

Regula de impartire: ce foloseste mai mult de un modul sta aici; ce e specific
unei unelte sta in crate-ul uneltei.

## Nu face

- **Nu compara nimic** si nu stie ce e un obiect SQL dincolo de ce-i da `db`.
- **Nu deseneaza nimic.** Partea de ecrane e doar declarativa.
- **Nu tine acreditari.** Parola se cere la fiecare pornire si nu se salveaza
  niciodata — nici criptata.
- **Nu interpreteaza starea unui modul.** `Sesiune::date` e opac pentru
  platforma.

## API public

| Zona | Ce ofera |
|---|---|
| `cai` | `director_date`, `director_sesiuni(modul)`, `cale_configurare`, `director_jurnale`; `scrie_atomic` (singurul loc care scrie fisierele GMotion: temporar exclusiv, refuz pe link sau fisier special, K-CLI-03) |
| `protejare` | `protejeaza`, `deprotejeaza`, `e_criptat` |
| `sesiune` | `Sesiune` (`adauga_baze` — bazele comparate se adauga, nu se inlocuiesc), `Sesiuni::pentru_modul(m)` (si `in_director(m, dir)`, pentru teste fara variabile de mediu) cu `salveaza`, `incarca(server, referinta)`, `sterge(server, referinta)`, `redenumeste(server, referinta, nume)` (numele dat de om nu intra in cheie: redenumirea nu muta sesiunea si nu pierde progresul), `pune_deoparte(server, referinta)` (o sesiune ilizibila se muta in `.corupt-<marcaj>.dat.bak`, nu se scrie peste ea, F-A15), `lista`, `blocheaza(server, referinta)` (lacat intre procese, K-CLI-06); `slug`, `slug_sesiune(server, referinta)`, `server_normalizat` (`SRV`, `srv`, `SRV,1433` = acelasi server, `.` = `localhost`, dar `SRV\INST,1433` nu e `SRV\INST`; o sesiune sub forma exacta veche se muta singura) |
| `configurare` | `Configurare::citeste/scrie`, cu implicite in cod; `tema` tine modul ferestrei ales cu butonul (`intunecat` / `luminos` / gol); `pliaza_identicul` tine comutatorul din editor (implicit oprit: se vede tot codul); `fereastra` (`[x, y, latime, inaltime]` fizici) si `fereastra_maximizata` tin locul ferestrei la inchidere |
| `csv` | `camp(v)` (ghilimele doar la nevoie, formulele Excel neutralizate cu `'`), `BOM`, `SEPARATOR` `;`: comune exporturilor modulelor |
| `timp` | `acum()` („2026-11-18 14:52"), `acum_compact()` („20261118_1452"), `ceas()` („14:52:07", ora unei linii de jurnal), `iso_lizibil` scrie un marcaj ISO pentru om: 2026-12-06 17:40 (ce nu arata a ISO se intoarce neatins): marcajul de timp, acelasi in `cli` si in fereastra |
| `jurnal` | `porneste_cu_fisier(director)` (jurnalul sesiunii si intr-un fisier `gmotion-<moment>.log`, `gmotion` la debug; se pastreaza `PASTRATE` = 10), `porneste`, `linii(de_la)` (forma unei linii: `[NIVEL] ora tinta mesaj camp=valoare`; panoul de jurnal din fereastra o taie pe coloane), `adauga_linie`, `goleste` (Sterge log: uita liniile fara sa dea indexul inapoi) |
| `semnatura` | `verifica` (formatul `ssh-keygen -Y sign`, Ed25519, prin `ed25519-compact`), `CHEIE_PUBLICA` (`cheie-actualizare.pub`), `SPATIU`, `semneaza` (doar pentru probe) |
| `modul` | `Modul`, `CerinteBaze`, `Ecran`, `Registru`, `Ruta`, `METODE_PLATFORMA` |
| `actualizare` | `Manifest` (`versiune.json` din release-ul `ultima`, `din_json` valideaza), `versiune_curenta` (`GMOTION_*` puse de workflow), `compara` -> `Verdict` (dupa `numar`, nu dupa data) (`LaZi`, `Noua`, `MaiNouaDecatPublicata`, `Local`), `Descarcator` + `Https` (descarcarea din program: rustls cu radacinile Mozilla incluse, TLS 1.2/1.3, doar `https://` si la redirectionari, `file://` pentru probe; `PLAFON_TEXT`, `PLAFON_FISIER`), `url_baza` (`GMOTION_ACTUALIZARE_URL` sau `URL_IMPLICIT`; doar `https://`, `file://` doar la depanare), `citeste_manifest` (cere `versiune.json.sig` valid; `citeste_manifest_semnat` cu alta cheie, `VAR_CHEIE` doar la depanare), `aplica` (descarca si verifica tot, apoi inlocuieste totul sau nimic; ia `descarca`, numele cu numar, cand exista), `aplica_cu_pasi` + `PasActualizare` (acelasi drum, cu progres), `curata` (`*.vechi` / `*.nou` ramase), `amprenta` (SHA-256) |

### Contractul de modul

**Platforma ofera:** conexiunea deja stabilita (modulul nu reintreaba
utilizatorul), un spatiu de nume propriu pentru sesiuni, jurnalul, configurarea,
si metodele comune din `METODE_PLATFORMA` — scrise o singura data.

**Modulul declara:** `nume` (identificator strict), `titlu`, `iconita`,
`cerinte`, `ecrane` cu `ecran_intrare`, si `metode` fara prefix. Platforma le
publica drept `<nume>/<metoda>`.

## Invariante

1. **Sesiunile au spatiu de nume per modul:** `<date>/sesiuni/<modul>/<slug>.dat`.
   Doua module pe aceeasi baza de referinta **nu** se suprascriu. In versiunea
   Python cheia era doar `<slug>.dat`, deci coliziunea era garantata de la al
   doilea modul.
2. **O sesiune nu contine secrete.** Nu e o conventie, e o proprietate a
   tipului: `Sesiune` nu are camp de parola, iar `gmotion_db::Autentificare` nu
   implementeaza `Serialize`. Asta face acceptabil ca pe non-Windows fisierul sa
   nu fie criptat. **Daca vreodata trebuie salvat un secret, calea de
   non-Windows din `protejare.rs` trebuie sa refuze, nu sa scrie in clar.**
3. **Un identificator nu poate iesi din directorul de date.** Doar litere mici,
   cifre, cratima — fiindca devine nume de director. `slug()` reduce orice nume
   de baza la ceva care nu contine `/`, `\` sau `..`.
3b. **Doua nume de baza diferite nu impart niciodata un fisier de sesiune:**
   `slug()` se termina cu 48 de biti de SHA-256 pe numele exact (pana la audit,
   lungimea numelui — `Prod.2024` si `Prod_2024` coliziau). `incarca` verifica
   si ca sesiunea citita e a bazei cerute.
3c. **Cheia unei sesiuni e perechea (server, referinta)** (`slug_sesiune`), si
   `incarca` verifica amandoua. Pana la auditul QA era doar referinta, deci
   `PROD\Ref` si `TEST\Ref` isi suprascriau progresul si `incarca` intorcea
   sesiunea celuilalt server (F-B4). O sesiune scrisa sub numele vechi se muta
   singura pe numele nou la prima citire.
3d. **O sesiune ilizibila nu se suprascrie.** Cine nu o poate citi o pune
   deoparte (`pune_deoparte`) inainte sa scrie alta (F-A15); `salveaza` o face
   singur (K-PLATFORMA-9). Copiile din acelasi minut primesc un contor.
4. **Doua module pot avea metode cu acelasi nume.** Rutarea e cu prefix.
5. **Un modul nu poate calca o metoda comuna.** Inregistrarea o refuza: altfel
   comportamentul ar depinde de modulul activ.
6. **Un fisier de configurare stricat e eroare, nu implicite in silenta.** Un
   fisier lipsa, in schimb, da implicitele. Un camp scris gresit e eroare
   (`deny_unknown_fields`): altfel utilizatorul crede ca a schimbat o setare.
7. **O sesiune ilizibila e sarita la listare, cu avertisment.** Un singur fisier
   stricat nu ascunde celelalte.
8. **Jurnalul nu creste nemarginit:** 2000 de linii in memorie, cele mai vechi
   se arunca, si fiecare linie are cel mult 4096 de caractere. Liniile pastreaza
   campurile evenimentului (`server=... baza=...`), iar caracterele de control
   si invizibile devin secvente vizibile (`\n`, `\u{1b}`), si in fisier si pe
   terminal (K-PLATFORMA-12). Fisierul de jurnal e 0600.
9. **Configurarea si sesiunile se scriu atomic** (temporar + redenumire), iar
   `Configurare::scrie` refuza ce `citeste` n-ar accepta. BOM-ul de la inceputul
   configurarii e acceptat.
10a. **Actualizarea nu atinge nimic pana nu e totul descarcat si verificat**
   (semnatura manifestului, marime si SHA-256). Inlocuirea e totul sau
   nimic: un fisier care cade pune inapoi toate cele inlocuite. Un lacat
   pe director opreste a doua actualizare simultana (K-PLATFORMA-7). Un binar compilat local
   (`Verdict::Local`) nu se anunta ca avand actualizare; unul mai nou decat
   ce e publicat nu se „actualizeaza" inapoi.
10b. **Descarcarea nu depinde de sistem** (`Https`): TLS si radacinile de
   certificate sunt in exe, fara `curl.exe`, SChannel sau magazinul de
   certificate al Windows-ului, ca sa mearga si pe Windows 7 / Server 2008 R2
   (JURNAL 2026-12-16). Pretul: radacinile se innoiesc doar odata cu
   exe-ul, iar un proxy care intercepteaza TLS cu certificatul firmei e
   refuzat (GM-PLAT-012).
10. **Caile din mediu trebuie sa fie absolute** (`GMOTION_DIR_DATE`, `APPDATA`);
   un `XDG_DATA_HOME` relativ se ignora.

## Erori tipice

| Cod | Simptom | Unde caut |
|---|---|---|
| `GM-PLAT-001` | nu gaseste directorul de date (serviciu, cont fara profil) | `src/cai.rs` |
| `GM-PLAT-002/003` | sesiunea nu se scrie / nu se citeste: drepturi, disc | `src/sesiune.rs` |
| `GM-PLAT-004` | sesiunea nu se decripteaza — **corect** daca fisierul e al altui cont Windows; si dupa parola resetata de admin | `src/protejare.rs` |
| `GM-PLAT-005` | sesiune de alta versiune | `src/sesiune.rs` |
| `GM-PLAT-006` | identificator de modul sau ecran invalid | `src/eroare.rs` |
| `GM-PLAT-007/008` | modul necunoscut / deja inregistrat | `src/modul.rs` |
| `GM-PLAT-009` | ruta invalida, sau un modul calca o metoda comuna | `src/modul.rs` |
| `GM-PLAT-010` | selectia de baze nu satisface cerintele modulului | `src/modul.rs` |
| `GM-PLAT-011` | configurare stricata sau cu valori absurde | `src/configurare.rs` |
| `GM-PLAT-012` | actualizarea nu descarca: fara retea, DNS, proxy (doar din `HTTPS_PROXY` / `ALL_PROXY`, nu din setarile Windows), un proxy care intercepteaza TLS (certificatul lui nu e intre radacinile incluse), raspuns peste plafon | `src/actualizare.rs` (`Https`), cauza e in eroare |
| `GM-PLAT-013` | `versiune.json` stricat, alt format, sau fara exe-ul care ruleaza | release-ul `ultima` pe GitHub |
| `GM-PLAT-014` | exe cu alta marime / amprenta, sau `versiune.json` cu semnatura care nu se verifica: nu s-a inlocuit nimic | descarcare intrerupta, proxy; semnatura: secretul `GMOTION_CHEIE_SEMNARE` vs `cheie-actualizare.pub` |
| `GM-PLAT-015` | exe-ul nu poate fi inlocuit: drepturi pe director, `.vechi` inca in folosinta | directorul aplicatiei |
| `GM-PLAT-017` | exe-ul are alt nume decat cel publicat (`gmotion-ui (1).exe`) | numele fisierului |

### Capcane (mutate din `STARE.md` pe 2026-12-14, ca atare)

- **Un fisier temporar de test cu nume previzibil pica poarta aleator.**
  `tests/actualizare.rs` cadea o rulare din cateva zeci (nume dupa marimea
  datelor); reparat cu un contor atomic (2026-12-05). Un esec „imposibil"
  care nu se reproduce izolat: caut-o aici intai.
- **Un test care citeste un fisier de sesiune nu-l citeste ca text.** Pe
  Windows e criptat cu DPAPI, deci `read_to_string` cade cu „stream did not
  contain valid UTF-8" — in test, pe o cale care in produs merge. Se trece
  prin `protejare::deprotejeaza`, ca aplicatia (`cauta_sesiunea` din
  `cli/tests/cli.rs`).
- **`curata` nu atinge bazele din afara compararii de acum.** Fara filtrul pe
  baze, bifele, omisiunile si textele finale ale unei baze comparate alta data
  se sterg toate (C3/C4). `Sesiune::adauga_baze` adauga, nu inlocuieste.
- **Cheia unei sesiuni e (sursa, referinta)**, iar identitatea sursei vine din
  `SursaObiecte::identitate`, nu din `descriere()` (care se schimba cand se
  schimba autentificarea) si nu din calea instantaneului.
- **Un test care umbla la variabile de mediu trebuie serializat cu un lacat.**
  `cargo test` ruleaza in paralel in acelasi proces. Vezi
  `rust/platforma/tests/sesiuni.rs`.
- **Nu doar mediul e stare globala intre teste.** Tamponul de jurnal din
  `platforma` si abonatul `tracing` (instalat de primul test care cheama
  `porneste`) sunt partajate de tot procesul. Un test care presupune ca nu
  scrie nimeni altcineva acolo cade ~1 data din 100. Logica se testeaza pe o
  instanta locala.

## Testare

```
cd rust && cargo test -p gmotion-platforma        # 99 teste
```

Acopera: slug-uri care nu pot iesi din director, coliziunea de sesiuni intre
module (testul care dovedeste ca bug-ul din versiunea Python nu mai e posibil),
nume de baze cu spatii, slash, diacritice si `..`, configurare lipsa / stricata
/ partiala / cu valori absurde, rutare cu prefix si refuzul metodelor comune,
tamponul de jurnal; actualizarea (`tests/actualizare.rs`): manifest stricat,
verdictul, exe trunchiat sau altul (nu se inlocuieste nimic), revenirea,
`Https` pe `file://`, refuzul a orice nu e https, plafonul, un server fara
TLS (fara reincercari).

**Nu acopera, si nu poate acoperi aici:** DPAPI real. Pe Linux
`protejare.rs` doar pune un marcaj in clar. Calea de Windows e **verificata la
compilare** de poarta (`cargo check --target x86_64-pc-windows-msvc`), dar
netestata functional — vezi `etape/03-platforma.md`.

## Depanare

```
GMOTION_JURNAL=gmotion::platforma=debug cargo run ...
GMOTION_DIR_DATE=/tmp/gmotion-test cargo run ...     # directorul de date, pentru teste
```

`GMOTION_DIR_DATE` e globala in proces: testele care o schimba trebuie
serializate cu un lacat. Vezi `tests/sesiuni.rs` — altfel poarta cade aleator.
