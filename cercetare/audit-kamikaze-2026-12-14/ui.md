# Kamikaze UI (rust/fereastra, rust/app)

Branch: claude/agents-pas4. Capturi in /tmp/claude-0/s/404502656501/scratchpad/kamikaze/capturi/,
date de test in /tmp/claude-0/s/404502656501/scratchpad/kamikaze/date/ (mare.json: 3000 obiecte,
nume de 180+ caractere, diacritice, baza After cu nume de ~80 caractere; gol.json; identic.json).
Binarele: rust/target/debug/examples/captura_* (debug).

Ce a tinut: un fuzzer de 3x(40-60) secvente x 200-400 comenzi `Comanda` aleatoare (indici in afara
listei, filtre NaN, Plaseaza, ghidat, taburi) pe `Aplicatie` (testsimilitudine, lista goala, lista
identica) n-a dat nicio panica si nicio selectie >= numarul de vizibile. Lista goala si cea
identica se deseneaza fara panica.

### K-UI-1: Cu un nume lung de baza, panoul din dreapta al ecranului Deploy iese din fereastra si butonul „Alege..." dispare
- Gravitate: MARE
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/deploy.slint:688 (`width: root.lat ? 400px : 340px`) + textele din panou fara `overflow: elide` / `min-width: 0` (numele bazei in „Revenirea se scrie intai" si in numele fisierelor)
- Ce se intampla: numele bazei (un cuvant fara spatii) da textului o latime minima mai mare decat panoul; layout-ul impinge cardul dincolo de marginea ferestrei. La 1366x768 marginea din dreapta a cardului nu se mai vede, textele se taie fara elipsa, iar butonul „Alege..." (alegerea directorului) nu mai e pe ecran. Cu un nume obisnuit (CharismaERP_GetsBet_Copy), acelasi ecran e intreg. Un nume de baza SQL Server are pana la 128 de caractere.
- Reproducere: `captura_deploy mare.json BazaA "<baza de ~80 caractere>" deploy-1366-ro.png --latime 1366 --inaltime 768 --cate 2000` -> capturi/deploy-1366-ro.png (fara „Alege...", cardul taiat), fata de capturi/deploy-1366-scurt.png (testsimilitudine, intreg). La 900x560 EN: capturi/deploy-900-en.png, si eticheta „Script..." din antet e taiata.
- Ce ar trebui: `min-width: 0px` + `overflow: elide` (sau wrap pe caracter) pe textele cu nume de baza si cale; cardul limitat la latimea lui.

### K-UI-2: Ctrl+R / Ctrl+I / Enter lucreaza pe lista de sub „Despre" si „Configurare"
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint:1281-1302 (doar `intreaba-deconectarea` si `arata-ajutorul` sunt tratate ca modale; `arata-despre`, `arata-setarile` doar la Esc, dupa ce Enter/Ctrl+R/I/O au trecut deja)
- Ce se intampla: cu voalul „Despre" sau „Configurare" deschis, Enter deschide obiectul in editor, Ctrl+I il pune in plan, Ctrl+R il bifeaza revizuit — orbeste, sub dialog. Exact clasa reparata in auditul 2026-11-23 pentru deconectare/ajutor; „Despre" (deschis din Ajutor) si „Configurare" (bara laterala) au ramas pe dinafara.
- Reproducere: test temporar `rust/fereastra/tests/kamikaze_ui_taste.rs` (sters): `set_arata_despre(true)`, Enter, Ctrl+I, Ctrl+R -> `SUB DESPRE: deschide=1 plan=1 revizuit=1`; la fel `SUB SETARI: deschide=2 plan=2 revizuit=2`.
- Ce ar trebui: acelasi bloc modal ca pentru ajutor: `if (root.arata-despre || root.arata-setarile) { if Esc inchide; return accept; }` inaintea scurtaturilor.
- Reparat: `16d975b` (Despre si Configurare au blocul modal al ajutorului: doar Esc trece).

### K-UI-3: „Ajutor" si „Configurare" din bara laterala nu fac nimic in Editor, Deploy, Offline, Sesiuni, „In curand"; dialogul apare apoi din senin pe Conectare
- Gravitate: MEDIU
- Stare: SUSPECTAT (urmarire de cod; callback-urile sunt in main.rs, nelegate in niciun exemplu/test)
- Unde: rust/app/src/main.rs:2674-2681 si 2717-2731
- Ce se intampla: `pe_lista` e adevarat doar pe ecranul Lista; altfel flagul se pune pe `c_ui` (ecranul de conectare). Bara laterala e vizibila pe ecranele 0-6 (`ULTIMUL_ECRAN_DE_LUCRU = 6`, build_shell.rs:27), dar `ecran_tinta` (stare.rs:1468) nu schimba ecranul pentru ajutor/configurare (`peste`), deci ecranul de conectare ramane ascuns (`visible: opacity > 0`). Clicul nu are efect vizibil; panoul ramane deschis pe conectare si sare in fata cand utilizatorul ajunge acolo (deconectare, zona Kit). Diferit de C-D3 (F1 in editor): aici e butonul din bara, adaugat dupa audit.
- Reproducere: n-am putut porni binarul fara ecran; drumul e linear in cod.
- Ce ar trebui: panourile de ajutor/setari in shell (ca jurnalul), sau trimise ecranului vizibil.
- Reparat: `1047064` (pe ecranele fara panouri proprii, Ajutor / Configurare / Despre vin din shell, globalul `Dialoguri`, modale; schimbarea ecranului le inchide).

### K-UI-4: In engleza, previzualizarea din lista spune „difera in cod" (romana)
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/src/lib.rs:2353 (`clasificare::propozitie(...)`, care e mereu `Limba::Romana`), desi `limba` e calculata la 2329 si exista `propozitie_in`
- Ce se intampla: panoul de detalii, sub nota, scrie „difera in cod" / „fara diferente" in romana cand limba e EN. Mai mult, pentru un obiect doar in Before scrie „difera in cod" in loc de ceva despre obiect nou.
- Reproducere: `captura_lista mare.json BazaA <B> lista-900x560-en.png --toate --latime 900 --inaltime 560 --limba en` -> „difera in cod" sub campul de nota (si in lista-1280x720-en.png).
- Ce ar trebui: `propozitie_in(text_sursa, text_baza, setari, limba)` (si limba in cheia de cache, deja exista).
- Reparat: `ee06004` (`propozitie_in` cu limba ferestrei; obiectul dintr-o parte spune „doar in Before / After").

### K-UI-5: Numele obiectului e taiat de doua ori: pe mijloc in Rust si apoi la capat in Slint; randurile devin identice
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/fereastra/src/lib.rs:1922 (`caractere_pe(latime-nume)`), lista.slint:1191 (`latime-nume`), lista.slint:505-513 (`overflow: elide` pe acelasi text)
- Ce se intampla: bugetul de caractere calculat din `latime-nume` e mai mare decat celula reala, deci textul deja taiat pe mijloc („Procedura_…na_Niciodata_obj00050") e taiat si la capat de Slint: „Procedura_…na_Niciodata_obj00…". Exact sufixul care deosebea obiectele (comentariul din cod: „capatul unei proceduri spune mai mult") se pierde; zeci de randuri arata la fel. Se vede la 1366, 1280, 900 si 640.
- Reproducere: capturi/lista-1366x768-ro.png (toate randurile „Procedura_…na_Niciodata_obj00…"), lista-900x560-en.png („Procedur…ciodata_obj00…").
- Ce ar trebui: bugetul calculat pe latimea reala a textului (scazute cercul, litera, butoanele „Deschide +" de pe randul activ) sau fara elide la capat.
- Reparat: `73c3a95` (latimea calculata a tabelului scade chenarul zonei si manerul panoului; testul o compara cu cea din layout).

### K-UI-6: Bara de unelte a listei nu se rupe si nu se deruleaza: „Filtre", „Harta", „Recompara", „..." ies din fereastra la rezolutii obisnuite
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint (randul cautare + cipuri de tip + Filtre/Harta/Recompara), min-width 760 / shell 900
- Ce se intampla: cipurile de tip au latime fixa; cu 5 tipuri, la 1366x768 (bara lata) „Recompara" apare ca „Re" si „..." lipseste; la 1280x720 (1920x1080 la 150%) lipsesc Harta, Recompara, „..." si Filtre e pe jumatate; la 900x560 (minimul ferestrei) lipsesc toate patru. Recompara/Harta raman accesibile doar pe tastatura (Ctrl+H) sau deloc (Recompara, meniul „..." cu export CSV). La 640/320 si „Deploy (0" e taiat.
- Reproducere: capturi/lista-1366x768-ro.png, lista-1280x720-en.png, lista-900x560-en.png.
- Ce ar trebui: cipurile de tip se strang (sau trec in meniu) inaintea butoanelor de actiune; butoanele din dreapta au prioritate.
- Reparat: `63b83bc`, `aca803c` (tipurile trec intr-un meniu „Toate tipurile" cand cipurile nu incap; butoanele de actiune raman pe ecran).

### K-UI-7: Bara de scurtaturi de jos e taiata si calea instantaneului se suprapune
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint:2013-2024 (randul de jos, `servere` cu `max-width: 420px`)
- Ce se intampla: la 1440 EN ultima scurtatura apare ca „c" orfan, la 1366 RO „ct", la 1280 „ctrl" fara tasta; textul serverului/caii incepe imediat dupa.
- Reproducere: capturi/lista-identic-en.png (jos: „ctrl h map  c  instantaneu /tmp/..."), lista-1366x768-ro.png.
- Ce ar trebui: scurtaturile intregi sau ascunse intregi; separator intre ele si cale.
- Reparat: `e3caf7a` (o scurtatura care nu incape intreaga nu se arata; linie intre scurtaturi si cale).

### K-UI-8: Starea goala spune „Sterge cautarea sau alege alt filtru" cand nu exista nici cautare, nici filtru
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint (mesajul listei goale), rutare/captura: compararea goala sau numai identice
- Ce se intampla: compararea cu 0 obiecte (gol.json) si compararea cu un singur obiect identic (filtrul implicit „Modificate") arata „Niciun obiect nu se potriveste. Sterge cautarea sau alege alt filtru." / „No object matches...". Pentru „totul e identic" utilizatorul nu afla ca nu are nimic de facut; pentru 0 obiecte, sfatul e fals. Mesajul sta lipit de marginea de jos a unui panou gol de 700 px.
- Reproducere: capturi/lista-gol-ro.png, capturi/lista-identic-en.png.
- Ce ar trebui: mesaje separate: „Bazele sunt identice" / „Nimic de comparat" / „Filtrul ascunde N obiecte — Reset".
- Reparat: `820e22d` (trei mesaje: nimic de comparat, Before si After identice, filtrele ascund tot; centrat in zona).

### K-UI-9: Harta nu are derulare orizontala; categoriile din dreapta (triggere) sunt taiate
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint (harta, coloane pe categorie)
- Ce se intampla: la 1440x900 cu 3000 de obiecte, coloana „trigger" (600 de obiecte) e taiata dupa ~4 patratele pe rand; restul nu se poate vedea sau apasa.
- Reproducere: `captura_lista mare.json BazaA <B> lista-harta-en.png --toate --harta --limba en` -> capturi/lista-harta-en.png.
- Ce ar trebui: coloanele se rup pe randuri sau harta se deruleaza orizontal.
- Reparat: `d3a8bbe` (harta se aseaza pe ecranul listei, nu pe fereastra: bara laterala ii lua 252 px).

### K-UI-10: „Despre" la inaltimea minima taie atribuirea Slint
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/comune.slint:2405 (`Despre`, fara derulare), lista.slint:2329
- Ce se intampla: la 900x560 logo-ul `AboutSlint` iese din card (jumatate vizibil), fara derulare. Licenta Slint Royalty-free cere atribuirea vizibila; la DPI mare (fereastra mica in pixeli logici) e taiata.
- Reproducere: `captura_lista ... --despre --latime 900 --inaltime 560` -> capturi/lista-despre-900-en.png.
- Ce ar trebui: continutul din Despre intr-un `Flickable`, sau logo-ul sus.
- Reparat: `bfebc64` (sigla `AboutSlint` sub titlu, in afara derularii).

### K-UI-11: Erorile de deploy (GM-MOD-*) si descrierea instantaneului raman in romana in interfata engleza
- Gravitate: MIC
- Stare: CONFIRMAT
- Unde: rust/module/diff-obiecte/src/eroare.rs:62 (mesajele `#[error]` doar RO) afisate de fereastra/src/model_deploy.rs; rust/db/src/fixture.rs:208-218 (`descriere`: „instantaneu ... (server ...)") folosit in bara listei si in app/src/pornire.rs:193-198 (EN: „snapshot · instantaneu /cale (server X) · 2 databases")
- Ce se intampla: in EN, fiecare rand cu problema din Deploy spune „codul de deploy al lui dbo.p nu incepe cu `CREATE FUNCTION`..."; bara de jos a listei spune „instantaneu /tmp/...".
- Reproducere: capturi/deploy-900-en.png, lista-1280x720-en.png (jos, dreapta).
- Ce ar trebui: mesaj tradus dupa cod (GM-MOD-015 -> text EN) in fereastra; `descriere` fara cuvinte romanesti sau tradusa in app.
- Reparat: `40721bc` (`Eroare::mesaj_in` da GM-MOD-* si in engleza; `sursa_afisata` traduce „instantaneu" la afisare; GM-MOD-006/007 poarta inca mesajul altui crate in romana).

### K-UI-12: Ajutorul (F1) foloseste inca „martor" / „baze modificate" / „witness" si descrie un buton care nu mai exista
- Gravitate: MIC
- Stare: CONFIRMAT (citire de cod + captura de conectare)
- Unde: rust/fereastra/src/lib.rs:199-244 (AJUTOR), 246-289 (AJUTOR_EN)
- Ce se intampla: regula din docs/agenti/fereastra.md (Before/After in ambele limbi, nu „martor") e incalcata in textul de ajutor: „baza martor", „baze modificate", „witness database", „modified databases". Ajutorul descrie „Testeaza conexiunea" / „Test connection", buton care nu apare pe ecranul de conectare (capturi/con-900-en.png: Reconnect/Disconnect), si „Comparare offline" ca parte a conectarii (acum e zona din bara). Tastele ecranului Deploy (Esc, Space, sus/jos, Ctrl+F) lipsesc din ajutor.
- Reproducere: `sed -n 199,289p rust/fereastra/src/lib.rs`.
- Ce ar trebui: textul rescris cu Before/After si cu tastele Deploy.
- Reparat: `7fcbcff` (ajutorul rescris cu Before / After, Conecteaza, Ctrl+Enter, offline din bara si tastele Deploy).

### K-UI-13: Panoul de detalii nu creste pe ecrane mari: la 4K previzualizarea codului e o coloana de ~16 caractere
- Gravitate: COSMETIC
- Stare: CONFIRMAT
- Unde: rust/fereastra/ui/lista.slint (latimea panoului de detalii)
- Ce se intampla: la 3840x2160 (100%) lista ocupa ~2050 px, iar panoul ramane ~300 px; codul se rupe la 16 caractere pe rand, cu 2/3 din panou gol in dreapta (jumatatea After).
- Reproducere: capturi/lista-3840x2160-en.png.
- Ce ar trebui: panoul proportional cu fereastra (sau previzualizarea pe toata latimea panoului cand o parte lipseste).
- Reparat: `aa14147` (panoul ia 32% din ecranul listei pana e tras cu manerul; sub ~1440 ramane 460 px).

### K-UI-14: In lista sortata dupa „Linii" / „Difera in", randurile se reordoneaza sub mouse cat sosesc detaliile
- Gravitate: MIC
- Stare: SUSPECTAT
- Unde: rust/fereastra/src/model_lista.rs:778-782 (`detalii_sosite` -> `recalculeaza`), clicurile trimit pozitia (`ClicPeRand(usize)`, `alege-randul(n.pozitie)`)
- Ce se intampla: pe o comparare mare, detaliile vin pe loturi de pe fir; fiecare lot resorteaza lista. Selectia urmeaza cheia (bine), dar un clic dat intre resortare si redesenare loveste pozitia veche, adica alt obiect; vizual, randurile sar cat utilizatorul citeste. N-am putut reproduce cursa fara bucla de evenimente.
- Ce ar trebui: clicul sa poarte cheia obiectului, nu pozitia (cum face deja `PuneNota`).
- Reparat: `78b08ad` (clicul, Deschide si + cauta obiectul de pe randul aratat, `pozitia_cheii`).

### K-UI-15: Exportul CSV e patratic (cautare liniara a randului pentru fiecare obiect vizibil)
- Gravitate: MIC
- Stare: SUSPECTAT
- Unde: rust/app/src/rutare.rs:813-817 (`rand` = `iter().find`), 1529-1535 (`randuri_vizibile`, chemata de `exporta_csv` la 1540), 1765-1777 (`chei_editate`)
- Ce se intampla: n vizibile x n randuri comparatii de siruri, pe firul interfetei. Pe 3000 e neglijabil; pe 21.000 de obiecte (marimea citata in comentarii) sunt ~2*10^8 comparatii, deci secunde de fereastra inghetata la „Exporta CSV". `plan()` a fost deja reparat cu un HashSet (comentariul de la 1610), `randuri_vizibile` nu.
- Ce ar trebui: un index `(baza, obiect) -> pozitie`, ca in `plan`.
- Reparat: `25c1a0b` (index `(baza, schema.nume)` in `randuri_vizibile`).

### K-UI-16: Starea conexiunii ramane in limba de la conectare
- Gravitate: COSMETIC
- Stare: SUSPECTAT
- Unde: rust/app/src/pornire.rs:230-247 (`descrie_serverul` primeste limba o data), stare.rs:1125 (`StareConexiune::Conectat(t)` tine textul gata facut)
- Ce se intampla: conectat in RO, apoi comutat pe EN: „SQL Server 2019 · pornit de 3 zile · 14 baze" ramane in romana pana la reconectare.
- Ce ar trebui: textul construit la desenare din `InfoServer`, nu tinut ca sir.
- Reparat: `19c8611` (starea „conectat" tine textul in ambele limbi, `TextConexiune`).

## SUSPECTAT, nu se poate proba pe Linux
- DPI Windows 125-175%: la 1366x768 cu 150% fereastra logica e 910x512, sub `min-height: 560px` (build_shell.rs) — ce face Windows cu min-size mai mare decat ecranul nu se poate proba aici; captura cu `--sistem 1.5` (capturi/con-1366-s15.png) taie lista de baze si „starea de ...".
- Rama proprie (`no-frame`, `resize-border-width` 5 px) si dublu clic pe bara de titlu: neprobate.
