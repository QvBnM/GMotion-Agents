# gmotion-app

<!-- api-hash: 9d1b667a2fe7eb4a -->

## Rol

Binarul cu interfata (`gmotion-ui`): porneste ferestrele din
`gmotion-fereastra`, le leaga de motor si tine starea aplicatiei — ce ecran e
activ, ce obiect e deschis, ce s-a revizuit.

Starea si rutarea stau in `rutare.rs` si `stare.rs`, **fara Slint**, si se
testeaza acolo. Binarul (`main.rs`) doar deseneaza si trimite comenzi.

Detaliul fiecarui element sta in comentariul lui din cod; aici e doar
contractul.

## Nu face

- Nu compara si nu clasifica nimic: tot ce tine de motor vine din
  `gmotion-modul-diff-obiecte` si `gmotion-core`.
- Nu tine secrete si nu salveaza acreditari: progresul merge prin sesiunile
  din `gmotion-platforma`, care nu au camp de parola.
- Nu deschide singur fisiere si nu alege foldere: dialogul nativ e `rfd`,
  chemat din `main.rs`; aici se primeste doar calea aleasa.

## API public

**Starea unei comparari (`rutare`), fara fereastra.**

| Element | Ce face |
|---|---|
| `Aplicatie::{noua, noua_cu}`, `Ecran` | starea initiala, din randurile unei comparari, pe una sau mai multe baze |
| `Comanda`, `Aplicatie::comanda -> bool` | tot ce poate cere omul din oricare ecran; `true` = de salvat |
| `Aplicatie::{cu_editari, editari, texte_finale, stare_text_final, se_poate_anula, ghidat, plasat_altundeva, probleme_text_final, ...}` | editarea: textul final, Aplica, Ctrl+Z, modul ghidat |
| `Aplicatie::{model_editor, refaceri_model, previzualizare, calcule_previzualizare, texte_obiect, id_obiect}` | ce ii trebuie desenului editorului, tinut minte pe o cheie |
| `Aplicatie::{panou_detalii, impact_obiect, dependente_obiect, nota_obiect}`, `PanouDetalii` | panoul de detalii din lista |
| `Aplicatie::{taburi, arbore, cu_taburi, mesaj_tab}`, `MesajTab`, `StareColoana`, `taburi_in_sesiune`, `taburi_din_sesiune` | taburile, arborele si coloana din editor |
| `Aplicatie::{lucrari_detalii, pune_detalii, pune_detalii_multe}`, `LucruDetalii` | detaliile calculate pe alt fir, dupa cheie; `LucruDetalii` tine bazele in `Arc`, nu copii ale textelor |
| `Aplicatie::texte_curente` | textul sursei si cel curent din dreapta, imprumutate (`&str`), nu copiate |
| `Aplicatie::bazele` | sursa si tintele, de impartit fara copie (firul de detalii, ecranul de deploy) |
| `Aplicatie::{cu_vederea, cu_vederea_implicita, cu_ecranul, cu_restrangerea, preia_starea, deschide_cheia, pozitia_cheii, revizuire_de_salvat}` | recomparare, unirea cu sesiunea, deschiderea unui obiect; randul de acum al obiectului clicat |
| `Aplicatie::{plan, decizii_cazute, marcheaza_deployate, id_comparare, amprenta_texte_finale, refuzat_in_plan, randuri_vizibile, exporta_csv, tinte}` | planul de deploy si exportul |
| `Aplicatie::{fara_deploy, deploy_oprit}` | After e un script (Kit SQL): deploy-ul nu se deschide |

**Binarul (`stare`, `deploy`, `pornire`, `offline`).**

| Element | Ce face |
|---|---|
| `stare::Stare` | starea binarului fara Slint: formularul, compararea pe fir, sesiunea, deploy-ul, exportul |
| `Stare::{porneste_recente, recente_fir}` | compararile salvate, citite pe alt fir: bara laterala porneste goala si se umple la o bataie urmatoare (K-VIT-DATE-1) |
| `stare::{EcranAplicatie, BARA_LATA, CONTINUT_MINIM, AUTH_*}`, `Stare::ecran_tinta` | **singurul loc unde se decide ce ecran se arata**, si cand se strange bara |
| `stare::{SalvareAmanata, AMANARE_SALVARE, CheieVerificare, rezumat_verificare, AmprentaScript, ObiectKit, comenzi_pe_scurt}` | salvarea grupata, „Verifica pe server", Kit SQL |
| `deploy::{StareDeploy, Cheie, Deschis, asigura_planul, ecran, Garda, PasAfisat, EroareScriere, ...}` | ecranul de deploy: garda pe obiecte recitite, scrierea cu revenirea |
| `pornire::{deschide, testeaza, testeaza_in_ambele, citeste_bazele, compara, compara_cu, citeste, reciteste, Comparata, ...}` | sursa din formular, compararea si citirea pe fir, anulabile |
| `pornire::{citeste_sql, obiecte_din_instantaneu, fisier_tras, instantanee_gasite}` | sursele panoului offline |
| `pornire::sursa_afisata` | sursa din bara listei in limba ferestrei; identitatea ramane cheia sesiunii |
| `offline::{Offline, Spatiu, Sosite, pregateste_spatiul, MAX_SESIUNI, MAX_OCTETI, ...}` | compararea offline: perechile si spatiul lor, pe un singur fir |
| `fir::{Rulare, Lucru}` | lucrurile lungi pe alt fir, cu nume, durata si progres |

**Fereastra si sistemul.**

| Element | Ce face |
|---|---|
| `meniu::{Meniu, Zona, Grup, Bara, Pornire, ID_*, zone_ui, ...}` | zonele aplicatiei (din modulele inregistrate) si starea barii laterale |
| `marca_bara::MarcaBara` | logo-ul din capul barii; se misca doar la hover |
| `monitor::*` | unde porneste fereastra; partea Win32; bara de titlu si marginile; eroarea de pornire |
| `actualizare::*` | verificarea si aplicarea versiunii noi; `retine_calea` (la pornire: dupa inlocuire, pe Linux `current_exe` arata `.vechi`) |
| `cadre::*`, `diagnostic::*` | cadrele, randarea aleasa explicit, sughiturile in jurnal |
| `memorie::Memorie` | ce s-a aratat ultima data; clona imparte celula |

## Invariante

1. **Un singur obiect „curent".** Ce e selectat in lista e si ce se deschide in
   editor, si in tabul activ; `j` / `k` din editor **muta selectia**.
2. **Bifa de revizuit trece prin `Revizuire`,** nu doar prin lista.
3. **Detaliile („Difera in", `+N −M`) se calculeaza doar pentru randurile
   cerute.**
4. **Un obiect care exista doar intr-o parte se deschide in editor** (F-A9),
   verde; nu se deschide doar ce n-are niciun text (criptatele).
5. **Parola iese din `Acreditari` intr-un singur loc:** `pornire::deschide`.
   Nu ajunge in starea afisata, in sesiuni sau in mesaje — exista test.
6. **Nota se pune pe obiectul primit in comanda (`PuneNota(baza, id, text)`), nu pe
   selectie.**
7. **Cheia unui rand e `(baza, schema.nume)`.** Cu mai multe baze, acelasi
   obiect apare o data pe baza.
8. **Nimic lung pe firul ferestrei.** Server, baza mare, scriere: `fir::Lucru`.
9. **`gmotion-ui.exe` porneste pe Windows 7.** Ce cere `windows-core` din
   `combase.dll` si `api-ms-win-core-winrt-error` se incarca intarziat
   (`build.rs`); pe 7, `win7.rs` da `ole32.dll` si un `RoOriginateErrorW`
   gol. CI-ul refuza orice alt import lipsa (`unelte/importuri-win7.py`).

## Erori tipice

Explicatia fiecarui rand sta in comentariul din locul aratat.

| Simptom | Unde caut |
|---|---|
| Bifa din editor nu se vede in lista | `comuta_revizuit` din `rutare.rs` |
| `j` / `k` gresesc obiectul | `treci` (lista) si `pas_tab` (editor) din `rutare.rs` |
| Panoul de detalii nu arata obiectul clicat | `Comanda::ClicPeRand`; `clic-rand` in `lista.slint` |
| Nota apare pe alt obiect | `nota-id` din `lista.slint`, `incarca_detalii` |
| Editorul arata ceva vechi | `CheieModel`: o stare noua de care depinde modelul |
| Deploy cu text vechi sau garda straina | `deploy::Cheie`: o stare noua de care depinde planul |
| Lista ramane in urma pe ecranul editorului | drumul care schimba ecranul trebuie sa treaca printr-o comanda |
| Bara laterala nu se strange / memoria desenului se pierde | un `Cell` in `deseneaza`, in loc de `memorie::Memorie` |
| Panica `already borrowed` | un `Ref` al modelului tinut peste un `borrow_mut` (`main.rs`, `drop(model)`); callback din `changed width` |
| Aplicatia arata alt ecran decat cel cerut | `Stare::ecran_tinta` si ceasul de 120 ms din `main.rs` |
| Fereastra ingheata | ceva lung pe firul ferestrei: `fir::Lucru` |
| Monitorul de cadre tace | al doilea `on_winit_window_event` il inlocuieste |
| Un buton nou din bara de titlu muta fereastra | `titlu-butoane`; se proba pe Windows |
| Lista pierde „Identice" | o lista construita pe langa `Aplicatie` |
| „Folosit de" / „Foloseste" din baza gresita | `dependente_obiect`: unul din After, celalalt din Before |
| Fereastra nu porneste pe un server fara GPU | backend-ul Slint: `winit` + `software` |
| Progresul nu se salveaza | sesiunile din `gmotion-platforma`, `GMOTION_DIR_DATE` |
| „A sughitat si si-a revenit" | jurnalul: `gmotion::diagnostic` (`sughit`, `rezumat`); `diagnostic.rs` |

## Testare

```
cargo test -p gmotion-app
cargo run --release -p gmotion-app --example captura_flux -- \
    ../referinta/instantanee/testsimilitudine.json \
    CharismaERP_GetsBet CharismaERP_GetsBet_Copy lista.png editor.png [schema.obiect]
```

`captura_flux` trece chiar prin `Comanda::Deschide`, deci fotografiaza drumul
adevarat din lista in editor. `tests/flux.rs` face acelasi drum fara
fereastra, de la conectare pana in editor.

O captura nu dovedeste ca un buton merge: se proba prin `on_*` din `main.rs`
si un test care il apasa. Ciclul de viata (pornire, inchidere, bara de titlu)
se vede doar rulat pe Windows. `masura_ui` masoara desenarea separat de Rust.

## Depanare

```
GMOTION_JURNAL=gmotion::app=debug,gmotion::platforma=debug gmotion-ui --sursa f.json --referinta R --baza B
GMOTION_DIR_DATE=/tmp/date-de-proba gmotion-ui ...   # sesiuni intr-un loc separat
SLINT_DEBUG_PERFORMANCE=refresh_lazy,console gmotion-ui ...
```

Jurnalul sesiunii e in `%APPDATA%\GMotion\jurnale\` (ultimele 10); fiecare
actiune are o linie. Un buton fara linie in jurnal nu e legat.
