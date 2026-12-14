# gmotion-fereastra

<!-- api-hash: 0eb4ffe8cafec0e2 -->

## Rol

Interfata nativa a GMotion, desenata cu Slint (randare software: merge si prin
RDP pe servere fara GPU). Contine ferestrele si componentele, si modelele lor
in Rust (ce se deseneaza pe fiecare rand), testabile fara fereastra.

Aspectul e cel din schita aprobata (`cercetare/schita-slint/`, etapa 13):
conectarea, lista (tabel, harta pe `h`), editorul cu arborele ca Object Explorer in stanga cu doua panouri si planul de deploy,
aceleasi pe ambele moduri; capturile sunt in `cercetare/capturi/`. Jetoanele, in doua palete cu aceleasi nume
(`INTUNECAT`, `LUMINOS`), si fonturile (Geist si Geist Mono, incorporate in
binar) stau in `src/jetoane.rs` — in `.slint` nu se scrie nicio culoare.

Stare: **in folosinta** — conectarea, lista cu harta si panou de detalii,
editorul cu doua panouri si deploy-ul, in doua teme si doua limbi. Ultima
etapa care a atins-o: 28 (tabelele in comparare).

## Nu face

- Nu compara si nu decide nimic: blocurile, imperecherea si bucatile schimbate
  vin din `gmotion_core::diff_aliniat`. Aici doar se aseaza pe ecran.
- Nu acceseaza baze de date si nu scrie fisiere.

## API public

| Element | Ce face |
|---|---|
| `Aplicatie` (Slint, generata de `build.rs` din `build_shell.rs`), `AreAplicatie` | **fereastra unica** (2026-11-25): toate ecranele stau in ea, iar `ecran` (0 conectare, 1 lista, 2 editor, 3 deploy, 4 „in curand", 5 offline, 6 sesiuni, 7 intrare) spune care se vede; trecerea dintre ecrane e o tranzitie de opacitate (`durata-tranzitie`), nu o fereastra noua. `AreAplicatie` e ce iau `aplica_tema`, `aplica_limba`, `limba_curenta`, `mod_curent` |
| `FereastraConectare`, `FereastraLista`, `EditorDiferente`, `FereastraDeploy`, `FereastraCurand`, `FereastraOffline`, `FereastraSesiuni`, `FereastraIntrare` (generate) | cate un ecran din `Aplicatie`, cu aceleasi metode ca o componenta Slint (`set_*`, `get_*`, `on_*`, `invoke_*`, `as_weak`, `window`, `show`, `hide`, `global`); `din(&aplicatie)` il ia din fereastra comuna, `new()` face o fereastra noua cu doar el vizibil (teste, capturi), `ECRAN` e numarul lui; `hide` pe un ecran care nu se vede nu face nimic |
| `FereastraIntrare` (`cadru`, `scara`, `x0`, `y0`, `alfa`, `tagline`, `stare`, `c-before`, `c-after`, `c-tert`, `sari`) | intrarea aplicatiei, animatia D (etapa 43): imaginea intreaga vine din `intro::cadru`, Slint pune peste ea doar textele (tagline-ul in trei culori, starea, „orice tasta sare peste"), asezate dupa `TexteIntro`. Se arata o data pe sesiune; orice tasta sau clic o sare (`sari`) direct la iesirea in bara |
| `ZonaUi`, bara laterala din `Aplicatie` (`zone-bara`, `zone-bara-jos`, `zona-activa`, `bara-lata`, `bara-deschisa`, `before-nume`, `after-nume`, `before-ok`, `after-ok`, `alege-zona`, `deschide-bara`, `inchide-bara`, `comuta-latimea-barii`, `redenumeste-sesiunea`, `uita-sesiunea`) | bara de stare permanenta cu zonele aplicatiei, in trei stari: lata 252 px, stransa 64 px, si stransa-dar-deschisa peste continut. Zonele vin ca date, nu scrise in `.slint`: lista lor pleaca din registrul de module, in `app`. Un rand cu `sub` e retras sub zona lui: o **sesiune offline** stivuita sub compararea offline, sau randul „Sesiuni" de sub conexiuni (`editabil` fals, deci fara creion si fara cruce): titlu, `detaliu` (progres si cand), creion pentru redenumire pe loc si cruce care o uita; `sesiuni` pune numarul lor in pastila zonei. Cu bara stransa, o apasare oriunde pe ea o deschide; abia a doua alege o zona. Capul barii poarta logo-ul D (etapa 43): dala bleumarin, aceeasi in ambele teme, cu nucleul (`nucleu-bara`) si, lata, `g`, sfera noua (`sfera-noua-bara`) si `Motion`; stransa, doar nucleul, in acelasi loc. Imaginile vin din `marca`, iar nucleul e si indicatorul celor doua conexiuni. `marca-hover(bool)` anunta mouse-ul pe dala (cu bara stransa, citit prin zona care o deschide): numai atunci se misca nucleul |
| `FereastraOffline` | compararea a doua texte lipite, fara server. **Ecran**, nu o fereastra care pluteste peste conectare (Mihai, 2026-12-07); `PanouCod` si `Eticheta` au trecut in `comune.slint` fiindca le folosesc amandoua ecranele. Doar pentru lipit (etapa 46): Compara duce in editor, pe tabul perechii; `se-calculeaza` arata ca editorul se pregateste si stinge Compara; `nume` sub titlu; `noua` porneste o pereche goala. In editor, `inapoi-la-texte` schimba „Lista" in „Texte" (inapoi la ecranul de lipit) si arata + Nou (`pereche-noua`). Deschide / + Tab nou (`ButonContur`) apar doar pe obiectul ales cu un clic: in explorer sub nume, in lista pe randul ales (etapa 48) |
| `FereastraSesiuni`, `SesiuneUi`, `sesiuni_ui(recente, texte)` | zona de sesiuni (2026-12-07): toate compararile salvate, cu numele dat de om, unde, cand, progresul si felul lor; reluare pe rand (`reia(i)`), redenumire pe loc (`redenumeste(i, nume)`), uitare (`uita(i)`). Indicele randului e indicele din `Conectare::recente`. **Sub-categorie a conexiunilor**: randul din bara e retras sub ele, iar sesiunile nu mai stau sub compararea de obiecte (Mihai) |
| `FereastraCurand` | ecranul unei zone care nu exista inca: titlul, explicatia si insigna, cu intoarcere in prima zona (buton sau Esc). Unul singur, parametrizat |
| `jetoane::{Spatiu, SPATIU}`, globalul `Spatiu` | paleta ecranelor spatiale, **aceeasi in ambele teme**: pe cer, paleta luminoasa ar fi text alb pe alb. O pune tot `aplica_tema` |
| `cer::{cer, sfera, sfera_stare, sfera_asamblare, panglici, stea}` | cerul, panglicile si sfera marcii, desenate in pixeli intr-un `SharedPixelBuffer` si date ecranelor ca `Image`. Cerul si panglicile se fac **o data per marime de fereastra**, nu pe cadru: la 1440x900 cerul tine ~26 ms si panglicile ~6 ms, iar desenarea imaginii costa ~0,8 ms pe cadru fata de un fond plin (`masura_cer`). Deterministe: aceeasi captura la fiecare rulare. Nicio dependinta noua. `panglici` e fundalul machetei (doua manunchiuri de fire, de la chihlimbar la turcoaz); **nu deriva**, fiindca degradeul spune care capat e Before si care After — ecranul o leagana cativa pixeli. `sfera_stare` e acelasi motor cu starea conexiunilor: cupola de sus e Before, cea de jos After, iar una neconectata isi pierde culoarea, nu sfera. `sfera_asamblare` adauga cei trei timpi ai intrarii (nucleu, celule, carcasa) si se deseneaza **pe cadru**: una de 160 px tine 0,8 ms, deci nu merita coapta dinainte; `sfera` e asamblarea terminata, cu amandoua cupolele aprinse |
| `marca::{nucleu, sfera_noua, Poza, T_REPAUS}` | logo-ul D in pixeli, **un singur motor** pentru bara si intro: `nucleu(latura, poza, before, after)` e cristalul octaedric cu cei trei electroni (jumatatea neconectata isi pierde culoarea), `sfera_noua(latura, rotire)` icosfera cu un inel (o subdiviziune mai putin cand e mica). `Poza::la(t)` citeste miscarea vie (rotiri, rasturnari, acalmii), integrata o data cu pas fix: acelasi `t`, aceeasi imagine. Un nucleu de 114 px tine ~0,5 ms (`captura_marca`) |
| `intro::{cadru, Cadru, TexteIntro, iesire_in_bara, logo_iesind, CULORI, DL, T_APLICATIE, T_GATA, IESIRE_LAT, IESIRE_INALT}` | intro-ul D portat din `cercetare/machete/logo-d/intro.html`: `cadru(t, latime, inaltime, dpi)` deseneaza in Rust tot ecranul la secunda `t` (fundal cu trasee, atomul, globul care se desface, nucleul, ploaia de celule, logo-ul, bara de progres) si da pozitia textelor. Determinist: acelasi `t`, acelasi cadru. La `T_APLICATIE` apare aplicatia; pana la `T_GATA`, `logo_iesind` da logo-ul crescand din dala barii (`iesire-marca` pe shell), fiindca randarea software a Slint nu scaleaza. Nucleul si sfera noua vin din `marca` (un singur motor). Cost la 1920x1080, 4 nuclee: ~23 ms imaginea + ~3 ms textele, primul cadru ~100 ms (`masura_cer`) |
| `glife::{scrie, avans, are}` | literele logo-ului din intro (`01gmMotin`, Geist Mono 500), ca masti alfa pregatite din TTF de `unelte/glife-intro.py` si incluse in binar; `scrie` le pune la orice marime, cu niveluri de micsorare si esantionare biliniara |
| `texte::pas_pornire(id, limba)` | numele pasilor de pornire aratati in intrare; duratele sunt cele adevarate, masurate in `app` |
| `texte::{categorie, insigna_categorie, TexteCategorie}` | textele zonelor din bara, in romana si engleza. Nu stau in `Texte` fiindca nu se pun intr-un global Slint: ecranul le primeste ca date |
| `model_conectare::Conectare` | ecranul de conectare: campuri, validari (`ce_lipseste`, `ce_lipseste_pentru_baze`), stari, comparari recente; `verifica_certificatul` e alegerea care ajunge in conexiune, `text_certificat()` doar o descrie; `aceeasi_instanta()` (15 F) recunoaste acelasi server sub alte nume; `StareConexiune::SeCauta` = cautarea in retea ruleaza |
| `model_conectare::{Parte, Acreditari, Auth, StareConexiune, Recenta, ServerGasit}` | modelul lui; `Acreditari` **nu are `Debug` derivat**; `Parte::{comuta_baza, baze_alese, e_aleasa}` tin bifele cand se compara mai multe baze; `Parte::servere_filtrate` = serverele gasite care se potrivesc cu campul (etapa 33); `Parte::deconecteaza` uita bazele citite si starea, pastreaza serverul, contul si baza aleasa (legatura „Deconecteaza", redesign-ul A); `Recenta::server` nu se deseneaza, dar e jumatatea cheii de sesiune; `Recenta::{nume, auth, instantaneu, baze, utilizator}` sunt ce-i trebuie barii laterale ca sa reia sesiunea fara dialog |
| `FereastraConectare` (Slint), `incarca_conectare(ui, c)` | ecranul de conectare (redesign-ul A, 2026-12-09): doua carduri simetrice (Before, After), fiecare cu conexiunea pe doua randuri („Conecteaza" = proba + bazele; conectat, „Reconecteaza" si „Deconecteaza", callback `deconecteaza(sursa)`) si lista bazelor cu filtru, RECENTE / TOATE si pasii cand e goala; bifa „Aceeasi conexiune" strange After intr-un rand; jos bara cu drumul Before -> After, sesiunea anterioara si Compara (Ctrl+Enter); Setari (certificatul). Peste el se deschide panoul de comparare offline (`offline`, `offline-sursa`, `offline-tinta`, `offline-eroare`, `compara-offline`, `incarca-sql-offline(after)` si `incarca-instantaneu-offline(after)` pentru cele doua surse ale fiecarei parti, plus `offline-obiecte` / `offline-alege-obiect` / `alege-obiect-offline(i)` / `inchide-alegerea-offline()` pentru lista de obiecte a instantaneului) |
| `model_conectare::Conectare::{aceeasi_conexiune, pune_aceeasi_conexiune, sincronizeaza, alege_baza_modificata, e_baza_martorului, reia}` | bifa „Aceeasi conexiune": `sincronizeaza` copiaza conexiunea martorului in modificata (se cheama inainte de fiecare desenare; nu goleste alegerea cat bazele nu sunt citite); `reia(recenta)` pune serverul si ambele baze ale unei comparari recente; la modificata se alege **o singura** baza, iar baza martorului nu, cand conexiunea e aceeasi |
| `scara::{scara, REFERINTA, MINIM, MAXIM, SISTEM_MARIT}`, `leaga_scara(ui)` | `scara` ramane doar pentru capturi; `leaga_scara` pune `scund` (conectarea se strange sub 820 px logici). **Nu se mai pune nicio scara peste cea a sistemului** (2026-11-25: se batea cu marirea monitorului si fereastra ingheta la mutare) |
| `incarca_jurnal(jurnal, linii)`, `linie_jurnal(l) -> LinieJurnal`, `linie_jurnal_vizibila(l)`, `text_jurnal(linii)`, `LINII_JURNAL` | panoul de jurnal din bara laterala (globalul Slint `Jurnal`): ultimele linii pe coloane (`nivel`, `cand`, `sursa`, `text`), filtrate dupa pragul de nivel ales in panou; `linie_jurnal_vizibila` scoate zgomotul (fiecare clic, fiecare desenare) si campurile cu server / baza / utilizator / cale (raman in fisier); `text_jurnal` da acelasi text si pentru „Copiaza" si pentru „Exporta" |
| `model_lista::Lista` | lista: filtre (stare, baza, tip, revizuire, scor), cautare, sortare pe orice coloana, contoare, selectie, detalii la cerere; `vederea_implicita()`: modificatele, similaritatea crescator (cum porneste o comparare noua); `pune_stari_multe` / `pune_detalii_multe`: pe lot, cu index si o singura resortare (cate unul era O(n²): secunde pe firul ferestrei la 12.000 de obiecte) |
| `nume_afisat`, `tip_scurt`, `data_scurta`, `caractere_pe`, `amprenta_randuri`, `amprente_randuri`, `amprenta_noduri` | lista (2026-11-25): numele fara `dbo.` si taiat pe mijloc pe latimea coloanei, tipul ca cod (`P`, `V`, `FN`, `TB`), data fara ora; randurile se refac doar cand se schimba amprenta lor (un clic pe rand nu le mai reface); la fel coloana din editor si nodurile arborelui (etapa 33) |
| `Sfat`, `SfatAfisat`, `ZonaSfat`, `BaraDerulare`, `Rotitor`, `EticRol` (Slint, `comune.slint`) | sfatul la hover, unul pe fereastra (sters la schimbarea ecranului, pleaca singur dupa 7 s); bara de derulare mereu vizibila peste un `ListView`; trei puncte „lucrez"; eticheta Martor / Modificata |
| `Marca` (Slint, `comune.slint`) | lockup-ul marcii, `<g(sfera)Motion/>`: `marime` da tot restul, `bila` cat de mare e sfera fata de el, `doar-sfera` o lasa singura (bara stransa), `la-stanga` o lipeste de margine, `puls` aprinde haloul care respira, `aparitie` aprinde partile pe rand, in cei trei timpi ai intrarii. Ramane doar in intrare, pana se porteaza intro-ul D (etapa 43); capul barii are logo-ul D |
| `Antet` (Slint, `comune.slint`), `limbi` / `limba-aleasa` / `alege-tema` / `alege-limba` pe `Aplicatie` | antetul unui ecran de lucru: numele locului si comenzile lui. **Fara marca si fara numele bazelor** — le poarta bara laterala. Comutatorul de tema si cel de limba au plecat din antetul fiecarui ecran in josul barii, deci stau pe shell, nu pe cele patru ecrane: era acelasi comutator in patru locuri. De la etapa 48 sunt comutatoare pe un rand (`ButonTema`: soare / luna; `ButonLimba`: numele scurte venite din Rust, RO / EN), un clic trece pe cealalta valoare; deasupra lor, `ButonVerifica` cheama `Actualizare.cauta` (sau `ButonActualizare`, cand exista o versiune noua) |
| `Zona`, `Interior`, globalul `Sapat` (Slint, `comune.slint`) | stilul „sculptat" (2026-11-27): tot ecranul e un singur material (`Tema.suprafata`), benzile de sus despartite printr-o muchie fina; zonele de continut (tabelul si detaliile listei, deploy, partile conectarii, jurnalul) sapate in el: fond mai adanc (`Sapat.adanc`), umbra interioara egala pe toate laturile (inele rotunjite din ce in ce mai stinse). **Fara `drop-shadow` si fara fond rotunjit mare**: in software-renderer costa ~1,5-2 ms fiecare la fiecare cadru de derulare (`masura_ui`); `Zona` le face din dreptunghiuri drepte, colturi mici si contururi fara fond |
| `text_plasat_altundeva(bloc, limba)` | mesajul din editor dupa un bloc lasat in alt loc decat cel sugerat, cu Ctrl+Z |
| jetoane cu transparenta: `umbra_mica`, `umbra_mare`, `voal`, `fundal_monitor`, `banda_eroare`, `banda_atentie` (plus `inchidere`, `inchidere_apasat`, `pe_inchidere`, `cadre_bune`, `cadre_lente`, `pat_sigla`) | umbrele si voalurile stau in paleta, nu scrise de mana in `.slint` (poarta verifica): un jeton peste `0xffffff` poarta si octetul de transparenta, `0xAARRGGBB` |
| `BaraTitlu`, `ButonFereastra` (in shell, pe `bara-titlu`) | bara de titlu proprie: fereastra e `no-frame`, deci micsoreaza / mareste / inchide sunt ale noastre si tin tema (Mihai, etapa 41). Callback-urile urca in Rust (`micsoreaza`, `comuta-marirea`, `inchide-fereastra`). Mutarea si dublu-clicul pe bara nu sunt in Slint: filtrul winit din `app` prinde apasarea in afara butoanelor (`titlu-h`, `titlu-butoane`) si o da sistemului (`drag_window`). Redimensionarea o face sistemul: `resize-border-width` (= `margine-redimensionare`, 5 px) cat bara de titlu e aprinsa (2026-12-14). `bara-titlu` e stinsa implicit: harness-urile si capturile masoara ecranele fara ea; binarul o aprinde. **Nimic din ea nu se poate proba pe Linux fara manager de ferestre** |
| globalul `Cadre`, `MonitorCadre` (in shell) | monitorul de cadre, ascuns implicit; textul il scrie `gmotion_app::cadre` |
| `model_lista::{Obiect, Stare, Detalii, Ordine, Filtru, Deploy, FiltruRevizuire, Impact}` | modelul listei; cheia unui rand e `(baza, schema.nume)`; `Obiect::{folosit_de, impact}` vin din `diff-obiecte::impact` (fereastra doar le arata, sorteaza si filtreaza: `Ordine::{FolositDe, Impact}`, `Lista::filtreaza_impact`); `Obiect::modificat` si `Ordine::Modificat`: coloana „Ultima modificare", recentele intai (etapa 25) |
| `model_lista::{Perioada, Operatie, zile_inainte}`, `Obiect::{creat, operatie}`, `Lista::{filtreaza_creat, filtreaza_modificat, filtreaza_operatie}` | filtrele din etapa 27: creat / modificat azi, in 7 sau 30 de zile (fara data nu trece), si CREATE / ALTER / DROP (ce ar face deploy-ul; DROP doar filtru) |
| `incarca_coloana_lista(ui, lista)` | coloana ingusta din editor: aceleasi randuri ca lista intreaga, construite intr-un singur loc |
| `ajutor(limba)`, `AJUTOR`, `AJUTOR_EN` | textul ferestrei de ajutor (F1), acelasi pe toate ecranele |
| `text_despre(limba, versiune, jurnal, date)` | textul ecranului „Despre" (din Ajutor, etapa 25): versiunea, licentele componentelor terte, caile jurnalului si datelor; sub el, `AboutSlint` (atribuirea ceruta de licenta Slint) |
| `StareActualizare`, `text_actualizare(limba, ruleaza, stare)`; globalul Slint `Actualizare` (`stare`, `disponibila`, `versiune-noua`, `lucreaza`, `instaleaza`, `pas`, `progres`, `cauta()`, `aplica()`), `PanouActualizare` | actualizarea (etapa 35): textul din „Despre" (ce ruleaza, ce e publicat, eroarea cu cod) si butonul „Versiune noua" din josul barii laterale, aratat doar cand `disponibila`. Cat `instaleaza`, `PanouActualizare` se trage peste tot, cu pasul si bara de progres: altfel aplicatia pare blocata si se apasa a doua oara (Mihai, 2026-12-07). Fereastra nu verifica nimic: starea o pune aplicatia |
| `text_probleme(probleme, limba)`, `StareEditare::probleme` | mesajul „textul final nu se mai compileaza: linia N: ..." din editor, in limba aleasa (etapa 26); `RezultatDeploy::Scris::stricate` |
| „Alege locul" (in `editor.slint`, `alege-*`) | un clic pe un bloc din Martor imparte Modificata in chenarele locurilor (din `loc` al randurilor, ca la tragere); un clic pe chenar cheama `plaseaza`; Esc renunta. Textele `alege_*` in `texte` |
| `leaga_editarea(ui)`, `linii_editare_ui(text)`, `model_editor::{linii_sintaxa, LINII_SINTAXA_LA_SCRIERE}` | sintaxa cat scrii in campul de editare (etapa 25): randuri colorate desenate peste `TextInput`, pozitionate pe caractere si taburi; peste 5.000 de linii, text simplu |
| `limba_curenta(ui)` | limba pusa de ultimul `aplica_limba`; textele facute in Rust o urmeaza (`model_deploy`, editorul, lista, conectarea) |
| `texte::{Limba, Texte, RO, EN, texte}`, `aplica_limba(ui, limba)`, `cu_textele!` | toate textele interfetei, in romana si engleza; `.slint` nu contine text pentru om |
| `FereastraLista` (Slint), `incarca_lista(ui, antet, lista)`, `AntetLista` | ecranul principal. `AntetLista` nu mai poarta numele bazelor: de cand exista bara laterala, ea le arata, iar ecranul nu mai are antet propriu. Antetul ei are doua randuri (redesign-ul A, 2026-12-08): sus starile ca file, progresul si Deploy; dedesubt cautarea, baza, tipurile, „Filtre” (`arata-filtre`, `filtre-active`, `numar-filtrate` = „6 din 20 obiecte”) si actiunile; ce se foloseste o data pe sesiune (toate in plan, Export CSV, Ajutor, Deconecteaza) sta in meniul „...”. `capat-antet`, `x-filtre`, `y-filtre` sunt doar pentru teste. Pe `Aplicatie`, `ingusta` (sub `prag-ingust`, pragul ecranului de acum, dat din `app`) si `ingustare-schimbata` anunta trecerea pragului, ca bara sa se reaseze. Sub 900 px de lista filele de stare se strang la numar (`compacta`), iar cu panoul de detalii deschis coloanele care repeta ce spune deja panoul (linii, Deploy, Revizuit) pleaca, in ordinea asta, cat numele are sub 190 px (etapa 44) |
| `model_lista::Lista::{selecteaza_cheie, chei_vizibile}` | selectia dupa cheie (tabul activat; goleste filtrul daca il ascunde) si ordinea curenta pentru `j` / `k` |
| `RandUi::{continuare, st_lipsa, dr_lipsa}`; in `.slint`, `impacheteaza` si `coloane-wrap` (editor) | wrap: linia lunga continua pe randuri fara numar, rupta la cuvant; partea mai scurta primeste randuri goale, deci stanga si dreapta raman aliniate |
| `model_arbore::{Arbore, Nod, Fel, Dosar}`, `incarca_coloana_lista(ui, lista, arbore)`, `NodUi` | arborele ca Object Explorer, in coloana din stanga editorului: baza › dosar pe tip › obiect, din obiectele vizibile; nodurile inchise raman inchise intre redesenari; `Arbore::cauta` filtreaza doar arborele (cautarea din coloana), cu toate nodurile deschise cat se cauta |
| `harta::{aseaza, aseaza_la, picteaza, picteaza_la, picteaza_bara, picteaza_bara_la, proportii, indice_la, celula_la, coltul_in_grila, pozitie_randului, latime_titlu, Scara, SCARI, INALTIME_MAXIMA}` | harta (`h` din lista, ecran separat): o coloana pe tip, latimi apropiate (`n^0,25`), bara de proportie, patrate pe blocuri de 5 randuri pictate la pixelii fizici, zoom pe trepte ca sa intre in ecran; clic → rand |
| `incarca_harta(ui, selectat)`, `rand_din_harta(ui, grup, x, y)`, `leaga_harta(ui)` | harta in fereastra: deschiderea, reasezarea la redimensionare, bula; calculul patratului e doar in `harta::indice_la` |
| `model_lista::Lista::pune_stare_cheie` (revizuit / omis / deploy dupa cheie, dupa o unire cu sesiunea), `model_lista::Lista::{pune_detalii_cheie, pune_detalii_multe, chei_fara_detalii, detalii_sosite}` | detaliile calculate pe alt fir, puse dupa cheie (filtrul se poate schimba intre timp), un lot printr-un index; `detalii_sosite` resorteaza o lista sortata dupa „Linii” sau „Difera in” (F-A6) |
| `ordine_din_cod(cod)`, `latime_autofit(lista, coloana)` | sortarea pe capul de coloana si latimea ceruta la dublu clic pe marginea lui |
| `model_lista::Lista::preia_vederea` | filtrul, ordinea, selectia si ce e in plan (daca se mai poate deploia) ale altei liste: recomparare (F-A8) |
| `dublu_clic::DubluClic` | dublul clic numarat in Rust din doua clicuri simple pe aceeasi tinta (500 ms); `double-clicked` din Slint nu ajungea pe Windows |
| `taburi_ui(taburi, editat)`, `incarca_taburi(ui, taburi, editat)`, `TabUi` | bara de taburi a editorului: fixatele, apoi previzualizarea (inclinata); punctul pe cele editate; `+N` cand nu incap |
| `model_taburi::{Taburi, Activ, Pas, Refuz, Cheie, SesiuneTaburi, MAX_FIXATE, taie_pe_mijloc}` | taburile editorului (etapa 16): previzualizare + cel mult 8 fixate, `j` / `k` care sar peste fixate, `Ctrl+W` spre vecinul din stanga; numele taiat pe mijloc; `de_salvat_complet` / `din_sesiune_complet`: ordinea, previzualizarea si tabul activ (etapa 33) |
| `FereastraDeploy` (Slint), `incarca_deploy(ui, ecran)`, `umple_deploy(ui, pasi)` | planul de deploy (macheta A): tabelul pasilor, scriptul / revenirea pasului ales, de la 12 pasi cautare cu buton si filtre; `umple_deploy` reface randurile si codul din `ales` / `fila` / `filtru` / `cautare` (callback-ul `reimprospateaza`) |
| `model_deploy::{EcranDeploy, PasDeploy, StarePas, GardaDeploy, RezultatDeploy, Filtru, PRAG_LISTA_LUNGA, lista_lunga, filtreaza, numara, prima_problema, text_stare, text_problema, text_buton, titlu_baza, rezumat, text_garda, text_rezultat}` | ce spune ecranul de deploy, fara fereastra; `GardaDeploy::SeVerifica` = recitirea ruleaza pe alt fir (P4) |
| `model_lista::Obiect::{in_plan, se_poate_deploia}`, `Lista::{comuta_in_plan, scoate_din_plan, in_plan}` | ce e pus in planul de deploy |
| `incarca_previzualizare(ui, sursa, baza, setari)`, `goleste_previzualizarea(ui)`, `randuri_doar_diferente`, `model_editor::{rezumat_linii, RezumatLinii}` | previzualizarea obiectului selectat: **doar blocurile diferite**, fara context, rupte pe latimea panoului, la 11 px; rezumatul de linii (adaugate / sterse / modificate / mutate) pe aceeasi aliniere ca editorul |
| `incarca_detalii(ui, panou)`, `PanouDetalii` | panoul de detalii din lista (deschis, impact, „Folosit de" / „Foloseste" ca **text selectabil**, toate numele, fara navigare —, nota); nota se rescrie doar cand se schimba obiectul |
| `KitAfisat`, `incarca_kit(ui, k)`, `incarca_banda_script(lista, linii)`, `texte::{kit_amprenta, kit_compara, kit_info}` | Kit SQL in ecran: cardul After (scriptul, amprenta, obiectele colorate dupa efect, avertizarea, lipirea textului) si banda de deasupra listei; in modul `kit` ecranul de conectare arata Before doar cu lista bazelor, fara campurile conexiunii |
| `model_conectare::Conectare::{kit, script}` | modul Kit SQL al conectarii: `ce_lipseste` cere atunci doar Before (conexiune si baza) si scriptul .sql ales |
| `model_lista::Lista::{restrange_la, restransa}` | lista restransa la numele date, peste filtrele omului (resetarea lor nu o scoate, o recomparare o preia) |
| `model_conectare::Conectare::recenta_potrivita()` | sesiunea aratata pe conectare: a perechii alese, altfel a martorului, altfel cea mai noua |
| `model_conectare::{Conectare::baze_ordonate, MAX_RECENTE}` | ordinea din lista bazelor (redesign-ul A): intai cele folosite la ultimele comparari (cel mult `MAX_RECENTE`, doar baze care exista pe server, fara dubluri), apoi restul in ordinea serverului; intoarce si cate sunt recente, pentru titlurile RECENTE / TOATE |
| `model_editor::construieste_cu(ref, tinta, uneste_cursor)` | acelasi model, cu ciclul de cursor luat intr-un singur bloc |
| `model_editor::{FelBloc, Eticheta}` | ce scrie pastila de pe primul rand al unui bloc. Un bloc **mutat** (`gmotion_core::TipDiferenta::Mutat`) pastreaza culoarea blocului fara pereche si schimba doar vorba din pastila (`MUTAT, din Martor` / `MUTAT, in Modificata`): un al cincilea cod de stare ar cere alta macheta (CLAUDE.md §10) |
| `model_editor::construieste(ref, tinta) -> ModelEditor` | randurile editorului: aliniate (prin `gmotion_core::aliniaza`, aceeasi aliniere ca „Aplica"), numerotate, colorate; `blocuri` = blocul motorului al fiecarei diferente; `tinte` = randul catre care se duce fiecare diferenta |

**Unde ajunge un bloc nu se decide aici.** Modelul intreaba
`gmotion_core::plasare::plasari` si doar aseaza raspunsul pe ecran: pastila de
pe bloc (`Rand::eticheta`), randul-fantoma (`Rand::fantoma`) si legatura din
canal (`ModelEditor::tinte`). O a doua parere in fereastra ar insemna ca
„Aplica" scrie in alt loc decat arata ecranul. Cat timp se trage un bloc, se
aprinde **locul calculat de motor**, nu randurile blocului tras: pana la etapa
21 zona de plasare se aprindea acolo unde ar fi cazut blocul pe pozitie. Locul
se tine **pe diferenta** (`tinte-de-la` / `tinte-pana-la`, randuri afisate), nu
pe rand: doua blocuri pot cadea pe acelasi rand-fantoma, iar un singur numar
pe rand il pastra doar pe ultimul.

Locul unde vin blocurile fara corespondent e partea din dreapta a randurilor
lor (`Rand::inserare`; primul are `fantoma` si textul), fara rand separat.
`ModelEditor::grupuri` tine, pentru fiecare diferenta, blocurile motorului pe
care le aplica (`core::grupuri_diferente`); eticheta unui bloc sta pe un rand
al ei (`RandUi::fel == 2`), deasupra blocului, iar legaturile curbe din canal
se deseneaza in Slint din `start-diferente` si `tinte-de-la` / `tinte-pana-la`.

Tragerea (etapa 23): fiecare rand afisat poarta `loc` — ce se intampla cu un
bloc lasat pe el, codificat de `loc_ui` / `loc_din_ui` — si `bloc`, blocul
motorului lui; fereastra cheama `plaseaza(bloc, loc)`, cu `loc` -1 pe locul
sugerat. Fantoma care urmeaza mouse-ul si conturul locului de sub mouse sunt
doar desen; decizia e in `core::aplica_blocuri_la`.

`randuri_ui_pentru_test` (ascunsa din documentatie) da randurile asa cum ajung
in Slint, pentru exemple si probe.
| `model_editor::previzualizare(curent, rezultat, context, max_aduse) -> Vec<LiniePrevizualizare>`, `previzualizare_ui(linii)` | previzualizarea la hover pe sageata din canal: liniile aduse, cu context; `rezultat` vine din `gmotion_core::aplica_blocuri`, deci arata exact ce s-ar scrie. Fereastra cheama `previzualizeaza(k)`, aplicatia pune `previzualizare-linii` |
| `model_editor::plieaza(model, context, limba) -> Vec<RandAfisat>` | sirurile lungi de linii identice, pliate |
| `model_lista`: `Deploy`, `FiltruRevizuire`, `filtreaza_revizuire`, `filtreaza_scor`, `pune_vizibilele_in_plan`, `pune_deploy`, `progres_deploy`; `Ordine` pe orice coloana, sensul in `descrescator()` | lista la paritate cu v3.4 (etapa 14, C — modelul; ecranul inca nu) |
| `model_editor::marcheaza_textul_final(model, baza, final, manual)`, `Marcaj` | liniile din baza aduse din sursa sau scrise de tine |
| `incarca_editarea(ui, &StareEditare)` | starea editarii in editor: omis, text final, Ctrl+Z, modul ghidat, ce copiaza „Copiaza" |
| `model_editor::diferenta_fiecarui_rand(model)` | a cata diferenta e fiecare rand (bara mai lata pe cea curenta) |
| `ModelEditor`, `Rand`, `Parte`, `Bucata`, `Sintaxa`, `Stare`, `RandAfisat` | modelul |
| `jetoane::{Paleta, INTUNECAT, LUMINOS, contrast}` | cele doua palete, cu aceleasi jetoane, si contrastul WCAG. `apasat` (randul in timpul clicului), `contur_focus`, `sapat_adanc` si `sapat_muchie` sunt jetoane ca oricare altul: pana pe 2026-12-07 erau scrise de mana in `.slint` si divergeau de paleta |
| `Mod` (`jetoane::Mod`) | intunecat / luminos; `paleta()`, `din_nume("intunecat")`, `nume()`; implicit intunecat |
| `EditorDiferente` (Slint) | fereastra editorului (redesign-ul A, 2026-12-09): un singur antet cu obiectul, diferentele, Alaturat / Unificat, Revizuit, In plan si meniul „..." (`x-mai` / `y-mai` = mijlocul butonului, pentru capturi si teste); coloana obiectelor pe toata inaltimea, fara nodul bazei cand e una singura; taburile doar cu un tab fixat sau mai multe; Ctrl P cauta obiectul, Ctrl Shift N diferenta anterioara |
| `Tema` (global Slint) | culorile si fonturile, puse din Rust |
| `aplica_tema(ui, mod)` | pune paleta modului in `Tema` (la pornire si la fiecare comutare) |
| `mod_curent(ui)` | modul pus ultima data in `Tema` |
| `tigla_hasura(mod)` | tigla hasurii de pe partea fara linii, in culorile modului |
| `incarca_editor(ui, antet, model)`, `AntetEditor` (cu `id`, `in_plan` si `generatie`) | umple editorul; cand `id` (`baza/schema.nume`) se schimba, **inchide editarea de mana** — altfel campul ramanea cu textul obiectului dinainte (F-A1). Cu aceeasi `generatie` a modelului si aceleasi optiuni de afisare, randurile si derularea raman (doar antetul se schimba): o bifa nu mai arunca vederea (C6) |

## Invariante

1. **Un singur motor.** Modelul vine din `diff_aliniat`; nicio logica de
   comparare aici.
2. **Blocurile ocupa aceeasi inaltime in ambele panouri** (umplutura pe partea
   mai scurta), ca in v3.4.
3. **Numerele de linie sunt cele reale** (`linii_start_blocuri`), iar liniile
   pe care segmentarea le arunca (goale, doar-comentariu) apar ca context.
4. **Ambele panouri sunt pe acelasi rand al unui singur `ListView`:**
   derularea e sincronizata fara cod si virtualizata (obiecte uriase).
5. **Sintaxa se coloreaza pe tot blocul**, nu pe linie: string-urile si
   comentariile pe mai multe linii raman colorate corect.
6. **Nicio culoare in `.slint`.** Jetoanele vin din `jetoane.rs`, unde testul
   de contrast le vede, pe ambele palete. `aplica_tema` le pune pe toate,
   dintr-o singura lista (`cu_jetoanele!`): un camp din `Paleta` lipsa din
   lista nu compileaza, iar unul pus gresit face sa cada
   `aplica_tema_pune_fiecare_jeton_in_slint_in_ambele_moduri`.
7. **Cele doua palete au aceleasi nume de jetoane.** Un ecran nu stie in ce
   mod e; daca are nevoie de altceva decat o culoare (ex. umbra), citeste
   `Tema.intunecat`.
8. **Starile se arata in sensul deploy-ului:** ce e doar in sursa se va adauga
   in baza (verde), ce e doar in baza se va scoate (rosu). Motorul le numeste
   invers (fata de referinta); incrucisarea se face intr-un singur loc,
   `cod_stare` din `lib.rs`.
9. **In modul unificat, numerele spun din ce parte vine linia:** doua
   jgheaburi (sursa | baza), fara vreun semn nou — decizia lui Mihai,
   2026-11-17.
10. **Fereastra nu depinde de niciun modul.** Modelul listei primeste randuri
   gata clasificate; `diff-obiecte` apare doar ca dependinta de dezvoltare, in
   exemplele care fac capturi dintr-o comparare adevarata.
11. **Indicii diferentelor sunt in coordonatele listei afisate**, nu ale
   modelului: plierea scoate randuri, iar navigarea deruleaza lista.
12. **Factorul de scala al ferestrei e doar al sistemului.** Nimic din
   fereastra nu trimite `ScaleFactorChanged`; testul
   `schimbarea_de_marire_intre_monitoare_nu_intra_in_bucla` muta fereastra
   prin zece factori pe fiecare ecran si cere sa se linisteasca.
13. **Cu „Aceeasi conexiune", modificata nu are conexiune a ei.** Ce se vede
   e o copie a martorului, refacuta de `sincronizeaza` inainte de fiecare
   desenare; restul aplicatiei vede tot doua parti complete.

## Erori tipice

| Simptom | Unde caut |
|---|---|
| Panourile nu mai sunt aliniate | `src/model_editor.rs`, `construieste` |
| Numere de linie gresite | `linii_start_blocuri` in `core`, capcana despre blocuri unite |
| O bucata schimbata nemarcata | `schimbat_pe_caractere` si `diff_intra` din `core` |
| Fereastra nu se deseneaza pe un server fara GPU | backend-ul: `winit` + `software` |
| Wrap-ul rupe prea devreme / prea tarziu | `CARACTER_MONO` din `lib.rs` si `coloane-wrap` din `.slint` (aceeasi latime de caracter) |
| Dublu clicul nu face nimic (deschide, tab nou, autofit) | `src/dublu_clic.rs` si handlerul din `app/src/main.rs`; in `.slint` nu se foloseste `double-clicked` |

## Testare

`cargo test -p gmotion-fereastra` — modelul, jetoanele (contrast, pe ambele moduri) si fereastra
fara ecran (jetoanele puse, randurile, plierea, unificatul).

Vizual: exemplul `captura` randeaza editorul fara ecran intr-un PNG:

```
cargo run --release -p gmotion-fereastra --example captura -- \
    referinta/instantanee/testsimilitudine.json CharismaERP_GetsBet CharismaERP_GetsBet_Copy \
    dbo.TESTSIMILITUDINE_AnalizaVanzari iesire.png [--unificat] [--fara-pliere]
```

Cu `--font-mono UnNumeInexistent` iese alt PNG: asa se vede ca fonturile
incorporate chiar se folosesc, nu rezerva de sistem.

Conectarea: `--example captura_conectare`. Panoul de instalare a versiunii
noi: `--example captura_actualizare` (globalul `Actualizare` pus de mana —
altfel s-ar vedea doar la o actualizare adevarata). Ecranul listei se fotografiaza din
`app` (`-p gmotion-app --example captura_lista`): captura trece prin
`Aplicatie`, ca sa nu existe o a doua constructie a listei.

Pe obiecte uriase: `cargo run --release -p gmotion-fereastra --example masura`
(implicit 200 / 2.000 / 20.000 de linii, pliat si nepliat); pe liste uriase:
`--example masura_lista` (1.000 / 10.000 / 50.000 de obiecte). Capturi si cifre:
`cercetare/machete/capturi/`, `etape/08-prototip-editor.md`.

Referinta v3.4 (continut, nu aspect): `referinta/captura_v34/`.

## Depanare

`SLINT_DEBUG_PERFORMANCE=refresh_lazy,console` arata timpii de randare (opreste
randarea partiala cat masoara).
