# gmotion-app

<!-- api-hash: debb3f71da53a341 -->

## Rol

Binarul cu interfata (`gmotion-ui`): porneste ferestrele din
`gmotion-fereastra`, le leaga de motor si tine starea aplicatiei — ce ecran e
activ, ce obiect e deschis, ce s-a revizuit.

Starea si rutarea stau in `rutare.rs`, **fara Slint**, si se testeaza acolo.
Binarul (`main.rs`) doar deseneaza si trimite comenzi.

## Nu face

- Nu compara si nu clasifica nimic: tot ce tine de motor vine din
  `gmotion-modul-diff-obiecte` si `gmotion-core`.
- Nu tine secrete si nu salveaza acreditari: progresul merge prin sesiunile
  din `gmotion-platforma`, care nu au camp de parola.
- Nu deschide singur fisiere si nu alege foldere: dialogul nativ e `rfd`,
  chemat din `main.rs`; aici se primeste doar calea aleasa.

## API public

| Element | Ce face |
|---|---|
| `Aplicatie::noua(randuri, sursa, tinte, revizuire)` | starea initiala, din randurile unei comparari; `tinte` sunt bazele comparate, una sau mai multe |
| `Aplicatie::{uneste_cursorul, are_cursor}` | starea comutatorului de unire a ciclului de cursor, si daca obiectul curent are cursor |
| `Aplicatie::baze()`, `tinte()` | bazele comparate si obiectele lor pregatite |
| `Aplicatie::comanda(Comanda) -> bool` | executa o comanda; `true` = revizuirea sau textul final s-au schimbat (de salvat) |
| `Aplicatie::cu_editari`, `editari`, `editari_de_salvat`, `texte_finale`, `texte_curente`, `stare_text_final`, `se_poate_anula`, `diferenta_curenta`, `ghidat` | editarea in editor: textul final (Aplica, Aplica toate, Reset, Ctrl+Z, scris de mana), modul ghidat (`Ghidat`), salvate in sesiune |
| `Comanda` | tot ce poate cere utilizatorul din oricare ecran; `SalveazaText { id, text }` duce si cheia obiectului si se refuza daca nu e cel deschis (F-A1) |
| `Aplicatie::previzualizare(k) -> Option<Vec<LiniePrevizualizare>>` | previzualizarea la hover a diferentei `k`: ce ar scrie „Aplica" (aceeasi `gmotion_core::aplica_blocuri`), fara sa schimbe nimic (etapa 21); tinuta minte pe model, deci a doua trecere peste aceeasi sageata nu mai realiniaza obiectul (C5) |
| `Aplicatie::calcule_previzualizare()` | de cate ori s-a calculat o previzualizare: proba ca hover-ul repetat vine din cache |
| `Aplicatie::id_obiect()` | cheia obiectului deschis, `baza/schema.nume`: pleaca spre fereastra si se intoarce cu textul scris de mana |
| `Ecran` | `Lista`, `Editor` sau `Deploy` |
| `meniu::{Meniu, Zona, Grup, Bara, Pornire, ID_AJUTOR, ID_OFFLINE, ID_CONFIGURARE, ID_JURNAL, ID_DIFF, ID_SESIUNE, ID_SESIUNI, indice_sesiune, zone_ui, nume_conexiune, stare_buna}` | zonele aplicatiei si starea barii laterale. Zonele pleaca de la numele modulelor inregistrate la platforma (`Meniu::nou`), ca un modul nou sa apara fara sa se atinga lista; directiile care inca nu sunt module sunt declarate intr-un singur loc. `Meniu::direct_in_conectare` e `--fara-meniu`. `Pornire::Intrare` e intrarea, care ruleaza o data pe sesiune: `bate(pasi)` o avanseaza cu un pas, `sari_intrarea()` o taie; dupa ea se intra direct intr-o zona (`deschide_id`). `Bara` tine cele trei stari (`lata`, `deschisa`), schimbate cu `comuta_latimea`, `comuta_latimea_cat_incape(incape_lata)` (butonul de latime: daca bara lata nu mai lasa loc ecranului, o deschide peste continut in loc sa o lateasca), `deschide_bara`, `inchide_bara`. `zone_ui(meniu, limba, sesiuni)` face cele doua liste pentru bara, ca fereastra si capturile sa plece de pe acelasi drum; compararile **offline** se stivuiesc sub `ID_OFFLINE`, cu id `sesiune:<indice>` (`indice_sesiune` il citeste inapoi, indicele fiind cel din `Conectare::recente`) si cu numarul lor in pastila zonei; sub conexiuni sta randul `ID_SESIUNI`, care duce la ecranul cu toate sesiunile. Compararea de obiecte **nu** mai arata sesiuni: randul ei duce la compararea pornita acum (Mihai, 2026-12-07). `ID_AJUTOR`, `ID_OFFLINE`, `ID_CONFIGURARE` si `ID_JURNAL` nu sunt ecrane: `deschide_id` le refuza (doar inchide bara), fiindca ajutorul, panoul de comparare offline, setarile si jurnalul se arata **peste** ecranul de acum. `Bara::aleasa_de_om` + `aseaza_bara_pentru(ecran_stramt)` + `ecran_schimbat()`: bara se strange singura in Editor si Deploy (si in Lista pe fereastra ingusta, `EcranAplicatie::bara_stransa`) si se lateste in rest, pana cand omul apasa butonul de latime — alegerea lui tine pana la urmatoarea schimbare de ecran (Mihai, 2026-12-07) |
| `marca_bara::{MarcaBara, LATURA_NUCLEU, LATURA_SFERA}` | marca din capul barii (logo-ul D, etapa 43): `noua(pune_nucleu, pune_sfera)` pune o data imaginile de repaus; `conexiuni(before, after)` redeseneaza doar la schimbare; `scara(f)` le reface la marimea fizica a ferestrei (desenate mai mari si micsorate ies granulate); `hover(true)` porneste ceasul nucleului (~30 cadre/s), `hover(false)` il opreste si lasa nucleul in poza la care a ajuns, deci urmatorul hover nu sare. `se_misca()`: ceasul merge — **numai cat e mouse-ul pe dala**, ca in repaus aplicatia sa nu redeseneze. In afara hover-ului, `porneste_rotirea(vizibila)` (etapa 45) roteste nucleul lent, la 12 cadre/s (~0,5 ms pe cadru, sub 1% dintr-un nucleu), si sare cadrul cat `vizibila()` e fals (fereastra minimizata sau ascunsa); `se_roteste()` spune daca merge |
| `monitor::{alege_geometria, pe_margine, pe_bara_titlu, citeste_sistemul, arata_eroare_pornire, mesaj_eroare_pornire, Dreptunghi, Monitor, MARIME_GANDITA, CEL_MULT}` | unde porneste fereastra: unde a fost lasata data trecuta daca monitorul mai exista, altfel centrata pe monitorul cursorului, cel mult 92% din zona de lucru; `citeste_sistemul` e singura parte Win32 (monitoare, DPI, cursor), goala pe alte sisteme. `pe_bara_titlu` spune daca o apasare cade pe bara de titlu in afara butoanelor (acolo fereastra o muta sistemul, `drag_window`); `pe_margine` spune daca o apasare cade pe marginea de redimensionare: redimensionarea o face sistemul (Slint, `resize-border-width` din shell), iar diagnosticul trebuie sa stie ca bucla care urmeaza e a sistemului, nu un sughit (2026-12-14; pana atunci marginile erau trase de mana, cu ~500 ms pe pas pe Windows). `leaga_consola_parinte`: `gmotion-ui.exe` e aplicatie grafica (fara consola la dublu clic); pornita din cmd se leaga de consola de acolo, ca `--help` si erorile de pornire sa se vada. La dublu clic nu e consola, deci o eroare de pornire sau o cadere pe firul ferestrei se arata intr-o fereastra de sistem (`arata_eroare_pornire`, `MessageBoxW`), cu eroarea si calea jurnalului (`mesaj_eroare_pornire`); inainte exe-ul se inchidea fara niciun semn |
| `actualizare::{verifica, ce_arat, aplica, aplica_cu_pasi, curata_la_pornire, reporneste, argumente_repornire, VAR_FARA_VERIFICARE}` | actualizarea din fereastra (etapa 35): `verifica` (blocheaza, se cheama pe alt fir) aduce `versiune.json` si da verdictul; `ce_arat` il face text pentru „Despre" si spune daca se anunta (doar `Noua`; un binar local sau mai nou nu); `aplica` inlocuieste exe-urile din directorul programului (`platforma::actualizare::aplica`), iar `aplica_cu_pasi` spune si pe unde a ajuns, ca `PanouActualizare` sa arate progresul; dupa inchiderea obisnuita, `reporneste` porneste exe-ul nou cu aceleasi argumente. `GMOTION_FARA_ACTUALIZARE` opreste verificarea de la pornire |
| `Aplicatie::model_editor()`, `texte_obiect()`, `asigura_detalii(de_la, pana_la)` | ce are nevoie desenul; `model_editor` da un `Ref` la modelul tinut minte pe `(obiect, amprenta textului final, unirea cursorului)`, nu-l reface la fiecare desenare (P1) |
| `Aplicatie::refaceri_model()` | de cate ori s-a construit modelul editorului: masura inghetarilor, si singurul fel in care se poate proba ca desenarea nu-l reface; fereastra il da ca `AntetEditor::generatie` |
| `Aplicatie::detalii_deschise()`, `panou_detalii() -> PanouDetalii` (`pentru_fereastra`), `impact_obiect()`, `dependente_obiect()`, `nota_obiect()` | panoul de detalii din lista: **mereu deschis** cand e ceva selectat (2026-11-25; `InchideDetalii` nu mai exista); impactul, „Folosit de" (in Modificata) si „Foloseste" (in Martor; la Extra, in Modificata), si nota (`PuneNota`). Dependentele se calculeaza **o data, la construire**, pe fiecare baza: lista le arata pe fiecare rand (etapa 22) |
| comanda `Plaseaza { bloc, loc }` | un bloc tras si lasat in editor: pe locul sugerat (`loc` `None`, ca „Aplica" dar doar blocul tras) sau unde l-a lasat omul; cu Ctrl+Z (etapa 23) |
| comenzile `FiltreazaImpact`, `SelecteazaDependenta(schema.nume)` | filtrul pe impact; clic pe un nume din panou il selecteaza in lista (goleste filtrele daca il ascund; daca nu e in lista, selectia ramane) |
| `Aplicatie::revizuire_de_salvat()` | starea curatata, gata de pus in sesiune |
| `Aplicatie::plan(referinta, facut_la)`, `sursa()` | planul de deploy din ce e „in plan" (`Comanda::ComutaInPlan`), cu amprentele compararii; acopera toate bazele comparate |
| `StareColoana` (`in_sesiune`, `din_sesiune`) | latimea, pinul, partea si banda coloanei din editor, in sesiune (etapa 16) |
| `Aplicatie::{taburi, mesaj_tab, cu_taburi, are_text_final}`, `MesajTab`, `taburi_in_sesiune`, `taburi_din_sesiune`; comenzile `FixeazaSelectia`, `FixeazaPrevizualizarea`, `ActiveazaTab`, `InchideTab`, `InchideTabActiv`, `DeschideInTabNou(Option<usize>)` | taburile editorului (etapa 16): obiectul din tabul activ e mereu selectia listei; `j` / `k` sar peste fixate. „Tab nou" (etapa 33) nu atinge tabul deschis si nu dubleaza un obiect deschis; sesiunea tine ordinea, previzualizarea si tabul activ (`taburi_previzualizare`, `taburi_activ`) |
| `Aplicatie::arbore()`; comenzile `ComutaNod`, `CautaInArbore` | arborele din coloana editorului (etapa 19); selectia isi deschide singura dosarul; `j` / `k` din editor merg in ordinea lui |
| `Aplicatie::{lucrari_detalii, pune_detalii, pune_detalii_multe}`, `LucruDetalii::calculeaza` | „Difera in" si `+N −M` calculate pe alt fir dupa comparare (intai obiectele vizibile); rezultatele vin dupa cheie |
| `Aplicatie::cu_vederea` | la recomparare, lista noua preia filtrul, ordinea, selectia si „In plan” celei vechi |
| `Aplicatie::decizii_cazute(plan)`, `StareDeploy::decizii_cazute` | omiterile si textele finale ale obiectelor din plan care nu mai sunt valabile; garda le arata ca schimbari si nu lasa scrierea (N4, N5) |
| `deploy::EroareScriere` | de ce n-a iesit scrierea, ca date: textul se face la desenare, in limba ferestrei |
| `rutare::PanouDetalii::pentru_fereastra(limba)` | motivele impactului se scriu aici, cu `impact::text_motive`: `fereastra` nu depinde de modul |
| `deploy::Deschis::director`, `deploy::ecran(st, sursa, tinte, texte_finale, director, cate, limba)` | directorul de deploy se alege o data, la deschiderea planului: ecranul arata exact unde se scrie; fiecare pas cu `+N -M`, starea (garda / `GM-MOD-*`), scriptul si revenirea din motorul de scriere, fisierele care se vor scrie; textele in limba interfetei |
| `Aplicatie::preia_starea(revizuire, editari)` | starea unita la salvare cu ce a scris cli in sesiune (`Revizuire::uneste`); lista se actualizeaza |
| `Aplicatie::cu_ecranul(e)` | la recomparare, ramai pe ecranul de dinainte daca mai are ce arata (editorul cu model, deploy-ul cu ceva in plan); altfel lista (C7) |
| `Aplicatie::probleme_text_final()` | ce nu se inchide in textul final al obiectului curent (gol fara text final); editorul il arata (etapa 26) |
| `stare::Stare::{verifica_pe_server, text_verificare}`, `CheieVerificare` | „Verifica pe server" din editor (etapa 26): textul final in forma de deploy, la baza modificata, pe alt fir; raspunsul se arata doar pentru obiectul si codul trimise |
| `rutare::Aplicatie::deschide_cheia(c)` | deschide intr-un tab obiectul `(baza, schema.nume)`, si daca filtrul il ascunde: asa intra in editor o sesiune offline aleasa din bara. `ComutaUnireaCursorului` cu aceeasi valoare nu mai face nimic (refacea modelul primului obiect la fiecare comparare primita) |
| `stare::{EcranAplicatie, EcranAplicatie::bara_stransa, EcranAplicatie::latime_buna, EcranAplicatie::prag_bara_lata, BARA_LATA, CONTINUT_MINIM, Stare::ecran_tinta(), Stare::offline, Stare::lista_sesiuni, AUTH_OFFLINE, AUTH_INSTANTANEU}` | **singurul loc unde se decide ce ecran se arata**: intrare, „in curand", conectare, offline, sesiuni, lista, editor, deploy. `Stare::offline` e zona de comparare offline aleasa din bara, `Stare::lista_sesiuni` zona de sesiuni (sub conexiuni); `AUTH_*` sunt ce scrie in sesiune in locul autentificarii cand compararea n-are server. `bara_stransa(fereastra_ingusta)` spune daca bara laterala se strange singura: mereu in Editor si Deploy, in rest doar cand fereastra e sub `prag_bara_lata()` = `latime_buna()` (latimea de la care ecranul incape fara sa taie nimic: 948 px Lista, `CONTINUT_MINIM` 836 px restul) + `BARA_LATA` 252 px. Pragul vine din ecran, nu e un 1200 fix (etapa 44); fereastra il primeste in `prag-ingust`. Desenarea il foloseste ca sa aleaga ramura, iar ceasul de 120 ms ca sa verifice ca ecranul aratat chiar e asta si sa-l reaseze daca nu — pana pe 2026-12-07 decizia traia doar in bucla de desenare, iar o redesenare pierduta (`try_borrow_mut` ocupat) lasa aplicatia pe formular dupa o comparare reusita |
| `stare::Stare` | starea binarului `gmotion-ui`, fara Slint (etapa 24): formularul de conectare (`server_schimbat`, `cere_bazele`, `deconecteaza_partea`, `testeaza`, `cauta_servere`, `alege_instantaneul`, `reia`, `ignora_recenta`, `redenumeste_sesiunea`, `intra_in_sesiune`...), compararea pe fir (`compara`, `anuleaza`, `verifica_compararea -> Progres`, `primeste_compararea` (un spatiu offline si o comparare pe server nu se amesteca: cea veche se salveaza si se inchide), `compara_offline` prin `perechea`, spatiul offline (`e_spatiul`, `primeste_spatiul`, `deschide_in_spatiu`, `sesiune_offline_activa`, `inchide_offline`, `pereche_noua_offline` (+ Nou din editor: ecranul de lipit, pereche goala, spatiul ramane), `intra_in_offline` (zona offline din bara: editorul spatiului pe tabul perechii, sau ecranul de lipit fara sesiuni), campurile `in_spatiu` si `spatiu_obiecte`; sesiunea lui are `AUTH_SPATIU` si nu intra in `recente`), `porneste_previzualizarea`), celelalte fire (`verifica_lucrarile`), sesiunea (`salveaza` pe loc, `salveaza_in_fundal` + `verifica_salvarea` / `salvare_in_curs` / `termina_salvarea` pe alt fir, etapa 33; `deconecteaza`; una necitibila se pune deoparte si se spune, F-A15), mesajele (`conectare.eroare_comparare` langa Compara, F-A12; `mesaj_lista` / `text_bara_lista` pe lista, F-A8; `progres_recomparare` pentru bara listei cat ruleaza Recompara, etapa 25), deploy-ul (`porneste_garda`, `scrie_deploy`, `folder_deploy` ales cu dialogul nativ, `director_deploy_curent`, `director_scris`), exportul (`exporta_csv`), textele (`text_pozitie`, `text_salvat`, `text_refuz_in_plan`); plus `recente`, `porneste_detalii`, `director_deploy`, `director_deploy_in(ales, referinta)`, `deschide_in_explorer`, `cale_csv`, `cale_previzualizare`, `citeste_configurarea`, `salveaza_in_configurare`. In `main.rs` raman doar legaturile Slint si desenul |
| comanda `ResetFiltre` | „Reset filter": filtrele, ordinea si sensul unei comparari noi (Modificate, Similar crescator), cu o selectie |
| `Aplicatie::plasat_altundeva() -> Option<usize>` | blocul lasat de mana in alt loc decat cel sugerat, cat timp e ultima editare a obiectului deschis; editorul spune asta si ca Ctrl+Z il ia inapoi |
| `cadre::{StatisticaCadre, RaportCadre, PRAG_CADRU, Bucati, ia_ultimele_bucati, cerut, gpu_cerut, randarea}` | monitorul de cadre (masoara mereu; se arata cu `--fps` / `GMOTION_FPS=1`): cadrele vin din winit (evenimente + `RedrawRequested`), nu dintr-o desenare continua; pe ferestre de o secunda: cadre, p99, cate peste 16,7 ms, maxim, media; nimic in repaus (etapa 33). `Bucati`: timpii redesenarii pe bucati, la `debug`; `ia_ultimele_bucati()` da bucatile ultimei redesenari (cauza unui sughit); `gpu_cerut`: `--gpu` / `GMOTION_GPU=1`, desenarea pe placa video (femtovg), cu intoarcere la cea software; `randarea(gpu)` e randarea aleasa **mereu explicit** la pornire (software implicit): lasat singur, Slint ia femtovg cand e compilat (2026-12-14) |
| `diagnostic::{Diagnostic, Raport, Sughit, Rezumat, Contoare, Contor, CONTOARE, numara, PRAG_SUGHIT, LINISTE, PRAG_SOMN, PERIOADA_REZUMAT, PRAG_LUCRARE}` | jurnalul de diagnostic (etapa 47), mereu pornit: `Diagnostic::bataie(acum, contoare, context)` la fiecare bataie a ceasului ferestrei; o bataie intarziata cu >= 50 ms e o oprire; opririle la mai putin de 1 s una de alta fac un episod, raportat **o data**, cand interfata si-a revenit (`Raport::Sughit`: inceput, durata, opriri, cea mai lunga, timp blocat, ecran si actiune, cauza notata cu `noteaza_cauza` — redesenare, comanda — sau, in lipsa, cu `noteaza_cadru`: cadrul Slint lung); peste 60 s e `Somn`, nu sughit; o data pe minut `Rezumat`, doar daca s-a intamplat ceva. `numara(Contor)` de oriunde, si de pe alte fire: conflicte de imprumut, discrepante de ecran, redesenari / comenzi lente, lucrari lungi in fundal |
| `stare::{SalvareAmanata, AMANARE_SALVARE}` | salvarea sesiunii grupata: o comanda doar o cere, se scrie o data dupa `AMANARE_SALVARE` de liniste; deconectarea, scripturile scrise si iesirea o fac imediat (2026-11-25) |
| `stare::rezumat_verificare(r) -> (cod_valid, eroare)` | „Verifica pe server" pentru jurnal: valid doar daca serverul n-a dat eroare nici la sintaxa, nici la compilare |
| `Aplicatie::refuzat_in_plan()` | ultimul „In plan" a fost refuzat (obiect fara cod de deploiat); ecranul spune de ce (F-A18) |
| `Aplicatie::marcheaza_deployate(plan)` | dupa o scriere reusita: obiectele din plan devin „deployate", cu amprenta lor |
| `Aplicatie::randuri_vizibile()`, `exporta_csv(cale)` | lista **filtrata**, si exportul ei CSV (acelasi fisier ca `gmotion export`) |
| `deploy::StareDeploy` (`nou`, `pasi_in_ordine`, `aplica_verificarea(referinta, tinte, la)`, `verificare_esuata`, `poate_scrie`, `scrie(director, acum, texte_finale)`, `alege_impartirea`, `de_scris(sursa, texte_finale)`, `revenirea()`, `schimbate`) | ecranul de deploy: garda pe obiectele recitite, scrierea cu revenirea inainte, aceleasi functii ca `gmotion deploy --plan`; textele finale se dau **la scriere** |
| `deploy::{Cheie, Deschis, asigura_planul(deschis, app, referinta, acum)}` | planul deschis e legat de ce e „in plan", de textele finale si de `Aplicatie::id_comparare`; cand una se schimba, planul se reface fara garda |
| `Aplicatie::id_comparare()`, `amprenta_texte_finale()` | identitatea compararii si a textelor finale: din ele se face `deploy::Cheie` |
| `deploy::{ecran, impartire_din, pozitia_impartirii}`, `Garda`, `PasAfisat` | ce se deseneaza pe ecranul de deploy |
| `pornire::deschide(c, parte)` | sursa adevarata (server sau instantaneu) din ce s-a ales pe ecran |
| `pornire::citeste_bazele(c, parte)` | bazele si starea de afisat — „conectat" doar daca chiar a citit |
| `fir::Rulare` (`porneste`, `verifica`, `anuleaza`, `text`, `timp`, `fractie`, `etape`), `fir::{nume_etapa, durata}` | compararea pe alt fir, cu progres si Anuleaza; `etape` = citirea martorului, a fiecarei modificate si compararea, fiecare cu durata ei, pe roluri (fara nume de baze) |
| `Aplicatie::noua_cu(..., dependente)`, `pornire::DependenteCalculate`, `Comparata::dependente` | legaturile dintre obiecte se calculeaza pe firul compararii, nu pe al ferestrei (pe 12.000 de obiecte o inghetau); `noua` le calculeaza singura, pentru teste si offline |
| `Aplicatie::cu_vederea_implicita()` | o comparare noua porneste pe modificate, cele mai diferite primele |
| `fir::Lucru<T>` (`porneste(f)`, `verifica`, `asteapta`, `timp`) | orice alt lucru lung pe alt fir: citirea bazelor, „Testeaza conexiunea", cautarea de servere, garda de deploy (P4) |
| `memorie::Memorie<T>` (`noua`, `ia`, `pune`, `s_a_schimbat`) | ce s-a aratat ultima data pe ecran (ecranul, limba textelor, cerul, banda). **Clona imparte celula, nu o copiaza**: `deseneaza` se cloneaza la fiecare legare de callback, si cu un `Cell` gol fiecare buton desena cu memoria lui, pornita de la zero — orice redesenare parea o schimbare de ecran, deci bara laterala se asaza din nou dupa regula imediat dupa ce omul apasase butonul de latime (Mihai, 2026-12-07) |
| `pornire::testeaza(c, parte)` | Testeaza conexiunea: ce raspunde serverul, fara parola in mesaj |
| `pornire::instantanee_gasite()` | fisierele .json de ales in „Deschide un instantaneu", fara dialog nativ |
| `offline::{Offline, Spatiu, Sosite, texte, pregateste_spatiul, MAX_SESIUNI, MAX_OCTETI, SERVER, SERVER_SPATIU, REFERINTA_SPATIU, NUME_BEFORE, NUME_AFTER}` | compararea offline (etapele 45-46). Ecranul ei e doar pentru lipit; Compara scrie perechea in sesiunea ei (aceeasi la un text schimbat; cel mult `MAX_SESIUNI` = 10, a 11-a o sterge pe cea mai veche; `MAX_OCTETI` = 2 MB pe text) si cere **spatiul offline**: toate sesiunile offline intr-o singura comparare (`pregateste_spatiul`, prin `modul::compara_perechi`), fiecare pereche un obiect al bazei „After", cu legaturile calculate tot acolo. Scrierile si spatiul merg pe **un singur fir**, in ordinea cererilor; `verifica() -> Sosite` pe ceasul ferestrei (doar spatiul cerut ultima data trece), `termina_scrierile` la inchidere si inainte de redenumire sau stergere. Obiectul unei sesiuni (`schema.nume`, din cod, altfel „Sesiune N") se scrie in sesiune, unic intre sesiunile offline (` (2)`), si ramane acelasi la redenumire si la un Compara nou: pe el stau textele scrise in editor. `compara`, `cere_spatiul(sesiuni, deschide)`, `se_pregateste`, `ia_de_deschis`, `deschide` (textele in panouri), `pereche_noua`, `text_adus`, `sesiune_schimbata` |
| `pornire::citeste_sql(cale, limba)` | textul unui `.sql` adus in panoul offline: citirea e a lui `db` (si UTF-16 cu BOM, ca la instantaneu), aici ramane mesajul in limba omului |
| `pornire::{obiecte_din_instantaneu, ObiecteInstantaneu}` | obiectele unui instantaneu pentru panoul offline: `linii` (ce se vede) si `texte` (ce intra in panou), pe acelasi indice |
| `pornire::{fisier_tras, FisierTras}` | unde cade un fisier tras cu mouse-ul: in panoul Before sau After (dupa jumatatea in care e cursorul), sau pe drumul obisnuit al instantaneului daca panoul e inchis |
| `pornire::citeste(c, progres) -> Citit`, `reciteste(c)` | doar citirea obiectelor, fara comparare: atat ii trebuie garzii de deploy (P4) |
| `pornire::compara_cu` cu `Conectare::kit`, `Comparata::script`, `Aplicatie::{fara_deploy, deploy_oprit}`, `stare::{AmprentaScript, ObiectKit, comenzi_pe_scurt}`, `Stare::{alege_script, lipeste_script, kit_afisat, banda_script, arata_formularul}`, `meniu::ID_KIT` | compararea tintita din zona Kit SQL (etapa 36): Before = baza aleasa, After = scriptul .sql, recitit la fiecare Compara; se citesc si se compara doar obiectele atinse de script, cu acelasi motor; `AmprentaScript` e ce se arata imediat dupa alegerea fisierului (fara baza), `kit_afisat` cardul After, `banda_script` banda de deasupra listei (comenzile care ar cadea, tabelele, datele); `arata_formularul`: compararea incarcata ramane in memorie cat zona aleasa e de alt fel; deploy-ul e oprit pe o asemenea comparare, fiindca After nu e o baza |
| `pornire::compara(c) -> Comparata`, `compara_cu(c, progres, continua)`, `Pas`, `ANULAT` | citeste referinta si fiecare baza bifata si compara; `compara_cu` da progresul si se poate anula si in timpul citirii (`progres` intoarce `false`), si in timpul compararii (`continua`, P8). `Comparata::referinta` e baza **cu care a rulat**, nu ce scrie in formular la final (F-A3) |
| `Stare::cere_conexiune`, `meniu::ID_DIFF` | zona „Comparare obiecte" fara comparare incarcata, fara instantaneu si fara conexiune probata: ecranul spune ce se face intai (`EcranAplicatie::Curand` cu butonul spre Conexiuni), nu inca o data formularul |
| `fir::Lucru::porneste(nume, f)` | orice lucru din fundal poarta un nume si isi scrie in jurnal inceputul, sfarsitul si durata (depanare din jurnalul copiat) |

## Invariante

1. **Un singur obiect „curent".** Ce e selectat in lista e si ce se deschide in
   editor; `j` / `k` din editor **muta selectia**, ca intoarcerea in lista sa
   cada unde trebuie.
2. **Bifa de revizuit trece prin `Revizuire`,** nu doar prin lista: altfel ar
   arata bifat ceva ce nu s-a salvat.
3. **Detaliile („Difera in", `+N −M`) se calculeaza doar pentru randurile
   cerute.** Pe comparari mari, calculul pentru tot ar fi aruncat aproape
   integral.
4. **Un obiect care exista doar intr-o parte se deschide in editor** (F-A9):
   tot codul apare verde, ca „adus din Martor". Nu se deschide doar ce n-are
   niciun text: obiectele criptate. Pana la auditul 2026-11-23 invarianta de
   aici spunea contrariul, desi codul facea deja asa
   (`rutare::executa`, `Comanda::Selecteaza`).
5. **Parola iese din `Acreditari` intr-un singur loc:** `pornire::deschide`.
   Nu ajunge in starea afisata, in sesiuni sau in mesajele de eroare — exista
   test.
6. **Nota se pune pe obiectul primit in comanda (`PuneNota(id, text)`), nu pe
   selectie.** Campul de nota poate pierde focul dupa ce selectia s-a mutat
   deja pe alt rand; legata de selectie, nota ar ajunge pe obiectul gresit.

## Erori tipice

| Simptom | Unde caut |
|---|---|
| Bifa din editor nu se vede in lista | `comuta_revizuit` din `rutare.rs` |
| `j` / `k` te intorc in lista | `treci` din `rutare.rs` |
| Panoul de detalii nu arata obiectul clicat | `Comanda::ClicPeRand` din `rutare.rs`; in `lista.slint`, `clic-rand` |
| Un dosar din arborele editorului se deschide / inchide singur | `Comanda::ComutaNod` din `rutare.rs`; `model_arbore` din `fereastra` |
| Nota apare pe alt obiect | `nota-id` din `lista.slint` si `incarca_detalii` in `gmotion-fereastra` |
| Obiectul deschis se schimba dupa un filtru | `Lista::recalculeaza` in `gmotion-fereastra` |
| Fereastra nu porneste pe un server fara GPU | backend-ul Slint: `winit` + `software` |
| Progresul nu se salveaza | sesiunile din `gmotion-platforma`, `GMOTION_DIR_DATE` |
| „A sughitat si si-a revenit" | jurnalul sesiunii: `gmotion::diagnostic` (`sughit`, `rezumat`), apoi `redesenare lenta` / `comanda lenta` din jurul momentului; calculul in `diagnostic.rs` |

### Capcane (mutate din `STARE.md` pe 2026-12-14, ca atare)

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
- **Monitorul de cadre sta pe filtrul de evenimente winit** al ferestrei
  (`on_winit_window_event`, functia `unstable-winit-030`, deci `slint` e
  fixat `~1.19` in `app`). Filtrul e unul singur pe fereastra: un al doilea
  `on_winit_window_event` il inlocuieste pe al monitorului.
- **Pe ecranul editorului, redesenarea nu reface ecranul listei** (randuri,
  previzualizare, panou). Orice drum care schimba ecranul trebuie sa treaca
  printr-o comanda (deci printr-o redesenare), altfel lista ramane in urma.
- **Salvarea amanata ruleaza pe alt fir.** Una explicita (`salveaza`) o
  asteapta pe cea in curs; la iesire `termina_salvarea`. Doua scrieri
  simultane pe acelasi fisier nu au voie sa existe.
- **Desenarea editorului e partea care ramane** (~12 ms o pictare completa,
  ~22 ms la schimbarea obiectului, 1920x1080, in container). `masura_ui` o
  masoara separat de Rust.
- **`set_rendering_notifier` nu merge** cu software-renderer pe winit
  (`Unsupported`). Monitorul de cadre (`--fps`) masoara intervalul dintre
  cadre intr-o desenare continua; cu el aprins, CPU-ul nu mai sta in repaus —
  e unealta de proba, nu se lasa pornit.
- **„Folosit de" si „Foloseste" nu vin din aceeasi baza.** Primul din
  Modificata (unde loveste deploy-ul), al doilea din Martor (codul care s-ar
  deploia), in afara de Extra. Un test care le asteapta din aceeasi baza e
  gresit, nu codul. Panoul le ia din `dependente_obiect`, nu din impact:
  obiectele identice n-au impact, dar pot fi folosite.
- **Jurnalul de sesiune** e in `%APPDATA%\GMotion\jurnale\` (ultimele 10).
  Fiecare actiune are o linie; ce ruleaza pe alt fir (test, baze, comparare)
  isi scrie si rezultatul. Un buton fara linie in jurnal nu e legat.
- **Obiectul din tabul activ e mereu selectia listei** (`Lista::selecteaza_cheie`).
  O comanda noua pe „obiectul curent" lucreaza pe selectie, ca toate celelalte;
  nu tine un al doilea „curent" in taburi.
- **Un obiect care „difera doar in hinturi" n-are blocuri in editor**:
  normalizarea uneste hinturile, deci editorul arata 0 diferente, desi lista
  il da modificat. E deliberat (F-M3): se pune in plan, iar deploy-ul duce
  textul exact. Nu e un bug de aliniere.
- **Modelul editorului se tine minte pe o cheie** (obiect + amprenta textului
  final + unirea cursorului), si `model_editor()` da un `Ref`, nu o copie. Daca
  adaugi o stare noua de care depinde modelul si n-o pui in `CheieModel`,
  editorul arata ceva vechi. `refaceri_model()` spune de cate ori s-a
  construit: asa se probeaza ca desenarea nu-l reface.
- **Un `Ref` tinut peste o chemare `&mut self` da panica.** De-aia desenarea
  din `main.rs` ia `salvat` inainte si face `drop(model)` dupa `incarca_editor`.
- **Lucrurile lungi nu se mai fac pe firul ferestrei.** `fir::Lucru<T>` plus un
  slot in `Stare` si o bucata in ceas. Un apel nou care atinge serverul (sau o
  baza mare) merge la fel, altfel fereastra ingheata iar.
- **Ce se vede pe ecran nu e ce a rulat.** Compararea merge pe alt fir, iar
  formularul primeste tastatura cat ruleaza. De-aia `Comparata::referinta` si
  `Stare::referinta` exista, si de-aia `Stare::parte` intoarce `Option`
  (`None` cat ruleaza): compilatorul cere tratat cazul la fiecare camp (F-A3).
- **Planul de deploy nu se refoloseste pe o cheie incompleta.**
  `deploy::Cheie` = ce e in plan + amprenta textelor finale +
  `Aplicatie::id_comparare`. Daca adaugi o stare noua de care depinde planul
  si n-o pui in cheie, se intoarce C1/C2: scriere cu text vechi sau cu garda
  mostenita de la alta comparare.
- **Impactul lexeaza toata baza comparata la prima deschidere a panoului**
  (`OnceCell` in `Aplicatie`). Pe baze mari, primul clic poate dura; nu
  muta calculul in `deseneaza` fara panou deschis.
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
- **O captura nu dovedeste ca un buton merge.** Uneltele de captura pornesc
  ecranul direct in starea ceruta; un comutator nelegat arata perfect in
  captura. Asa s-au declarat „gata" etapele 8-11 cu 7 butoane moarte. Un
  buton se probeaza prin handler-ul lui (`on_*` in `app/src/main.rs`) si
  printr-un test care il apasa.
- **Doua teste care folosesc acelasi director temporar se strica unul pe
  altul.** `cargo test` ruleaza in paralel; un test care sterge directorul la
  final il sterge de sub celalalt. Numele directorului primeste si o eticheta
  a testului, nu doar PID-ul. Pacalit o data la `app/tests/flux.rs`.

## Testare

```
cargo test -p gmotion-app
cargo run --release -p gmotion-app --example captura_flux -- \
    ../referinta/instantanee/testsimilitudine.json \
    CharismaERP_GetsBet CharismaERP_GetsBet_Copy lista.png editor.png [schema.obiect]
```

`captura_flux` trece chiar prin `Comanda::Deschide`, deci fotografiaza drumul
adevarat din lista in editor, nu un editor deschis de mana.

`tests/flux.rs` face acelasi drum fara fereastra, de la ecranul de conectare
pana in editor: acolo se prinde cand bucatile merg separat, dar nu si legate.

## Depanare

```
GMOTION_JURNAL=gmotion::app=debug,gmotion::platforma=debug gmotion-ui --sursa f.json --referinta R --baza B
GMOTION_DIR_DATE=/tmp/date-de-proba gmotion-ui ...   # sesiuni intr-un loc separat
SLINT_DEBUG_PERFORMANCE=refresh_lazy,console gmotion-ui ...
```
