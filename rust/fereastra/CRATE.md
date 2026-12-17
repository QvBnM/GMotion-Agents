# gmotion-fereastra

<!-- api-hash: e07df1a65bb432cc -->

## Rol

Interfata nativa a GMotion, desenata cu Slint (randare software: merge si prin
RDP pe servere fara GPU). Contine ecranele si componentele, si modelele lor in
Rust (ce se deseneaza pe fiecare rand), testabile fara fereastra. Jetoanele (doua
palete cu aceleasi nume) si fonturile (Geist, Geist Mono, incorporate) stau in
`src/jetoane.rs`.

Detaliul fiecarui element sta in comentariul lui din cod (`///` in `src/`,
`//` deasupra componentei in `ui/`); aici e doar contractul.

Stare: **in folosinta** — conectarea, lista cu harta si detalii, editorul cu
doua panouri, deploy-ul, offline, sesiunile; doua teme, doua limbi.

## Nu face

- Nu compara si nu decide nimic: blocurile, imperecherea si bucatile schimbate
  vin din `gmotion_core::diff_aliniat`. Aici doar se aseaza pe ecran.
- Nu acceseaza baze de date si nu scrie fisiere.

## API public

**Ecrane (Slint).** `Aplicatie` (generata de `build.rs` din `build_shell.rs`) e
fereastra unica; `ecran` spune ce se vede. Ecranele sunt tipuri Rust generate cu
metodele unei componente Slint, `din(&aplicatie)`, `new()` si `ECRAN`.

| Element | Ce face |
|---|---|
| `Aplicatie`, `AreAplicatie` | shell-ul: ecranele, bara laterala (`ZonaUi`), bara de titlu (`BaraTitlu`), monitorul de cadre (`Cadre`), tema si limba |
| globalul `Dialoguri` | Ajutorul, Configurarea si Despre din shell, pe ecranele fara panouri proprii (editor, deploy, offline, sesiuni) |
| `FereastraConectare`, `incarca_conectare`, `pune_etape` | conectarea: doua carduri (Before, After), bazele, recentele; etapele compararii in panoul de progres |
| `FereastraLista`, `incarca_lista`, `AntetLista` | lista: file de stare, cautare, filtre, coloane care pleaca la latime mica |
| `EditorDiferente`, `incarca_editor`, `AntetEditor` | editorul cu doua panouri, coloana / arborele, taburile |
| `FereastraDeploy`, `incarca_deploy`, `umple_deploy` | planul de deploy: pasii, scriptul si revenirea pasului ales |
| `FereastraOffline`, `FereastraSesiuni`, `SesiuneUi`, `sesiuni_ui` | doua texte comparate fara server; sesiunile salvate |
| `FereastraCurand`, `FereastraIntrare` | zona care nu exista inca; intrarea (intro-ul D) |
| `incarca_detalii`, `PanouDetalii` | panoul de detalii din lista |
| `incarca_previzualizare`, `goleste_previzualizarea`, `randuri_doar_diferente` | previzualizarea obiectului selectat |
| `previzualizare_ui`, `loc_ui`, `loc_din_ui` | previzualizarea la hover din editor; locul unui bloc tras, dus si adus din Slint (`core::Loc`) |
| `StareEditare` | ce faci cu obiectul deschis (textul final, ghidat), separat de `AntetEditor` |
| `incarca_harta`, `rand_din_harta`, `leaga_harta` | harta in fereastra; calculul e in `harta` |
| `incarca_coloana_lista`, `taburi_ui`, `incarca_taburi`, `TabUi` | coloana din editor, taburile |
| `incarca_editarea`, `leaga_editarea`, `linii_editare_ui` | editarea de mana, cu sintaxa cat scrii |
| `incarca_kit`, `KitAfisat`, `incarca_banda_script` | Kit SQL: cardul After si banda de deasupra listei |
| `incarca_jurnal`, `linie_jurnal`, `linie_jurnal_vizibila`, `text_jurnal`, `LinieJurnal`, `LINII_JURNAL` | panoul de jurnal din bara |
| `Sfat`, `BaraDerulare`, `Rotitor`, `EticRol`, `Antet`, `Zona`, `Interior`, `Sapat`, `CampText` (in `comune.slint`) | componentele comune |
| globalul `Actualizare`, `PanouActualizare`, `StareActualizare`, `text_actualizare` | actualizarea: butonul din bara, panoul de instalare |

**Modele, fara fereastra.**

| Element | Ce face |
|---|---|
| `model_conectare::{Conectare, Parte, Acreditari, Auth, StareConexiune, TextConexiune, Recenta, ServerGasit, MAX_RECENTE}` | campuri, validari, bazele, „Aceeasi conexiune", recentele, modul Kit; starea „conectat" in ambele limbi; `timeout_conectare_s` si `paralelism_citire` din configurare |
| `model_lista::{Lista, Obiect, Stare, Detalii, Ordine, Filtru, Deploy, FiltruRevizuire, Impact, Perioada, Operatie, zile_inainte}` | lista: filtre, cautare, sortare, selectie, plan, detalii pe lot |
| `model_editor::{construieste, construieste_cu, ModelEditor, Rand, Parte, Bucata, Sintaxa, Stare, RandAfisat, plieaza, previzualizare, marcheaza_textul_final, Marcaj, FelBloc, Eticheta, rezumat_linii, diferenta_fiecarui_rand, linii_sintaxa}` | randurile editorului; plasarea o intreaba de la `core` |
| `model_arbore::{Arbore, Nod, Fel, Dosar}`, `NodUi` | arborele ca Object Explorer |
| `model_taburi::{Taburi, Activ, Pas, Refuz, Cheie, SesiuneTaburi, MAX_FIXATE, taie_pe_mijloc}` | taburile editorului |
| `model_deploy::{EcranDeploy, PasDeploy, StarePas, GardaDeploy, RezultatDeploy, Filtru, ...}` | ce spune ecranul de deploy |
| `harta::{aseaza, picteaza, picteaza_la, indice_la, Scara, SCARI, ...}` | harta: asezarea, pictarea la pixeli fizici, patratul de sub mouse |
| `dublu_clic::DubluClic` | dublul clic numarat in Rust |
| `nume_afisat`, `tip_scurt`, `data_scurta`, `caractere_pe`, `amprenta_randuri`, `amprente_randuri`, `amprenta_noduri`, `ordine_din_cod`, `latime_autofit` | ajutoarele listei |

**Tema, texte, desen.**

| Element | Ce face |
|---|---|
| `jetoane::{Paleta, INTUNECAT, LUMINOS, contrast, Mod, Spatiu, SPATIU}`, `Tema`, `aplica_tema`, `mod_curent`, `tigla_hasura` | paletele si punerea lor in Slint |
| `texte::{Limba, Texte, RO, EN, texte, categorie, pas_pornire, ...}`, `aplica_limba`, `limba_curenta`, `cu_textele!` | toate textele, in romana si engleza |
| `ajutor`, `AJUTOR`, `AJUTOR_EN`, `text_despre`, `text_probleme`, `text_plasat_altundeva` | textele facute in Rust |
| `cer::*`, `marca::*`, `intro::*`, `glife::*` | cerul, logo-ul D, intro-ul si literele lui, desenate in pixeli |
| `intro::{DURATA, VITEZA, timpul_machetei}` | cat tine intro-ul pe ceas: povestea e in timpul machetei, ceasul o joaca in `DURATA` secunde |
| `model_lista::Lista::pune_deploy_multe` | starea de deploy pentru un lot, cu un index construit o data (dupa un deploy de 12.000 de pasi) |
| `model_lista::Obiect::{cheie_cmp, e_cheia}` | aceeasi ordine si aceeasi egalitate ca `cheie()`, fara sa aloce (sortarea si cautarile din lista) |
| `scara::*`, `leaga_scara` | scara doar pentru capturi; peste sistem nu se pune niciuna |

`randuri_ui_pentru_test` (ascunsa din documentatie) da randurile asa cum ajung
in Slint, pentru exemple si probe.

## Invariante

1. **Un singur motor.** Modelul vine din `diff_aliniat`, plasarea din
   `core::plasare`; nicio logica de comparare aici. O a doua parere ar face
   „Aplica" sa scrie in alt loc decat arata ecranul.
2. **Blocurile ocupa aceeasi inaltime in ambele panouri** (umplutura pe partea
   mai scurta), ca in v3.4.
3. **Numerele de linie sunt cele reale** (`linii_start` din `core`), iar
   liniile pe care segmentarea le arunca (goale, doar-comentariu) apar ca context.
4. **Ambele panouri sunt pe acelasi rand al unui singur `ListView`:**
   derularea e sincronizata fara cod si virtualizata (obiecte uriase).
5. **Sintaxa se coloreaza pe tot blocul**, nu pe linie: string-urile si
   comentariile pe mai multe linii raman colorate corect.
6. **Nicio culoare in `.slint`.** Jetoanele vin din `jetoane.rs`, unde testul
   de contrast le vede, pe ambele palete. `aplica_tema` le pune pe toate,
   dintr-o singura lista (`cu_jetoanele!`); un jeton nou intra in trei locuri
   (`Paleta`, `Tema`, `cu_jetoanele!`).
7. **Cele doua palete au aceleasi nume de jetoane.** Un ecran nu stie in ce
   mod e; daca are nevoie de altceva decat o culoare, citeste `Tema.intunecat`.
8. **Starile se arata in sensul deploy-ului:** ce e doar in sursa se va adauga
   in baza (verde), ce e doar in baza se va scoate (rosu). Motorul le numeste
   invers; incrucisarea se face intr-un singur loc, `cod_stare` din `lib.rs`.
9. **In modul unificat, numerele spun din ce parte vine linia:** doua
   jgheaburi (sursa | baza), fara vreun semn nou.
10. **Fereastra nu depinde de niciun modul.** `diff-obiecte` apare doar ca
   dependinta de dezvoltare, in exemplele care fac capturi.
11. **Indicii diferentelor sunt in coordonatele listei afisate**, nu ale
   modelului: plierea scoate randuri, iar navigarea deruleaza lista.
12. **Factorul de scala al ferestrei e doar al sistemului.** Pazit de
   `schimbarea_de_marire_intre_monitoare_nu_intra_in_bucla`.
13. **Cu „Aceeasi conexiune", After nu are conexiune a ei**: e o copie a lui
   Before, refacuta de `sincronizeaza` inainte de fiecare desenare.

## Erori tipice

Explicatia fiecarui rand sta in comentariul din locul aratat.

| Simptom | Unde caut |
|---|---|
| Panourile nu mai sunt aliniate | `model_editor::construieste` |
| O bucata schimbata nemarcata | `schimbat_pe_caractere` din `model_editor`, `diff_intra` din `core` |
| Un rand / nod / coloana ramane vechi pe ecran | amprentele: `amprente_randuri`, `amprenta_noduri`, `AMPRENTE_COLOANA` |
| Wrap-ul sau derularea orizontala gresesc | `CARACTER_MONO`, `rupe_linia`, `latime_continut` si `coloane-wrap` din `.slint` |
| Dublu clicul nu face nimic | `dublu_clic.rs`; in `.slint` nu se foloseste `double-clicked` pe randuri |
| O culoare iese transparenta | proprietate in `Tema` uitata in `Paleta` / `cu_jetoanele!` |
| Hasura sau alt desen Rust ramane in tema veche | `tigla_hasura`: se repicteaza la comutare |
| O proprietate noua a unui ecran nu ajunge in Rust („no method named") | `build_shell.rs`: doar declaratii cu exact 4 spatii |
| Copiii unui `if` lipsesc fara eroare | componenta care mosteneste un layout: se face `Rectangle` cu layout inauntru |
| „Recursion detected" la rulare | `width: parent.width / N` sau latime citita din layout (vezi `Coloane`, `latime-fereastra`) |
| Clicul pe harta nimereste alt patrat | masurile hartii scrise si in `lista.slint` (`harta::CAP`, `Y_BARA`) |
| Harta la jumatate / dubla pe ecran scalat | `picteaza_la(.., factor)` si `factor-harta` |
| O litera scrisa in cautare bifeaza randul | scurtaturile cu litera cer Ctrl (`editor.slint`, `lista.slint`) |
| Campul de parola trimite bulinele | `Camp` din `conectare.slint`, exceptia parolei |
| Elementul de la hover dispare cand ajungi pe el | sesiunile din bara: se sting cu `opacity`, nu cu `if` |
| Cadrul de derulare scump | decor pe tot ecranul, fond rotunjit, `drop-shadow`: `Zona` din `comune.slint`, masurat cu `masura_ui` |
| Un test cu mouse-ul nu gaseste nimic | `MinimalSoftwareWindow` porneste 0x0: `set_size` intai |
| Captura arata bine, butonul nu merge | captura porneste ecranul direct; se proba prin `on_*` si un test |
| Fereastra nu se deseneaza pe un server fara GPU | backend-ul: `winit` + `software` |

## Testare

`cargo test -p gmotion-fereastra` — modelul, jetoanele (contrast, pe ambele
moduri) si fereastra fara ecran (jetoanele puse, randurile, plierea, unificatul).
Tastele se probeaza cu testele headless (`dispatch_event`): sub Xvfb, XTest nu
ajunge in aplicatie.

Vizual: exemplul `captura` randeaza editorul fara ecran intr-un PNG:

```
cargo run --release -p gmotion-fereastra --example captura -- \
    referinta/instantanee/testsimilitudine.json CharismaERP_GetsBet CharismaERP_GetsBet_Copy \
    dbo.TESTSIMILITUDINE_AnalizaVanzari iesire.png [--unificat] [--fara-pliere]
```

Alte capturi: `captura_conectare`, `captura_actualizare`, iar lista din `app`
(`-p gmotion-app --example captura_lista`), ca sa nu existe o a doua constructie
a ei. Capturile se fac la 1440x900, 1366x768 si 1024x768, si nu arata bara de
titlu (`bara-titlu` stinsa). Masuratori: `--example masura` (obiecte uriase,
pliat si nepliat), `--example masura_lista` (liste uriase). Referinta v3.4:
`referinta/captura_v34/`.

## Depanare

`SLINT_DEBUG_PERFORMANCE=refresh_lazy,console` arata timpii de randare (opreste
randarea partiala cat masoara).
