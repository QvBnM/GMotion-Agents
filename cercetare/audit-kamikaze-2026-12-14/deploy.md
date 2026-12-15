# Kamikaze DEPLOY — rust/module/diff-obiecte

Reproducerile au rulat dintr-un test temporar
`rust/module/diff-obiecte/tests/kamikaze_deploy_1.rs` (debug, target comun), sters
la final. Iesirile de mai jos sunt copiate din rularea lui.

Ce n-am mai raportat fiindca e reparat si am verificat: `]` dublat in USE,
caractere de control in nume, GO in cod (inclusiv dupa CR singur / U+2028 in cod),
CREATE din comentariu sau string, Windows CON/NUL, `..`, nume plafonate la 100,
coliziuni pe majuscule in numele de fisiere, directorul `.tmp` strain, pasi repetati,
`dbo.p;1` ca nume de obiect, formula la inceputul campului CSV.

---

### K-DEPLOY-1: Scriptul se poate rula mult dupa garda; nimic din el nu verifica tinta la rulare
- Gravitate: MARE
- Stare: CONFIRMAT (ca scriptul nu contine nicio verificare); efectul pe server SUSPECTAT
- Unde: rust/module/diff-obiecte/src/deploy.rs:843 (`bloc`), :824 (`antet`)
- Ce se intampla: garda pe amprenta exacta (GM-MOD-012) ruleaza cand se SCRIE fisierul.
  Scrierea propriu-zisa in baza e rularea scriptului, care poate fi ore sau zile mai
  tarziu (aprobare, fereastra de mentenanta). Intre timp un hotfix pe tinta e suprascris
  fara semn, iar revenirea (scrisa tot la generare) reface versiunea de dinainte de
  hotfix, deci il pierde si ea. Scriptul nu compara nimic cu starea de la plan.
- Reproducere: deploy cu un obiect; in fisier: `object_definition/modify_date/hashbytes:
  false false false`.
- Ce ar trebui: per obiect, inainte de CREATE OR ALTER, un batch care compara
  `HASHBYTES('SHA2_256', OBJECT_DEFINITION(OBJECT_ID(N'...')))` (sau `modify_date`) cu
  valoarea din plan si face RAISERROR + SET NOEXEC ON daca difera / obiectul a aparut.
  La fel in revenire (refacerea peste ceva schimbat dupa deploy).

### K-DEPLOY-2: Revenirea reface obiectele existente in ordinea codului VECHI; cu SCHEMABINDING nou, revenirea cade
- Gravitate: MARE (calea de intoarcere nu merge exact cand e nevoie de ea)
- Stare: CONFIRMAT (ordinea din fisier); eroarea SQL (3729 „Cannot ALTER ... referenced by") SUSPECTAT, fara SQL Server
- Unde: deploy.rs:1347-1371 (`text_revenire`: `ordine_dupa_dependente(&reface)` pe codul tintei)
- Ce se intampla: F si V exista amandoua in tinta; V vechi nu e legat de F. Deploy-ul face
  V nou `WITH SCHEMABINDING` peste F. Revenirea reface F intai (rang functie, codul vechi
  nu leaga nimic) cat V nou inca e legat de F, deci ALTER FUNCTION cade si NOEXEC opreste
  restul revenirii. Invers in deploy: V vechi legat de F, V nou nu mai foloseste F ->
  deploy-ul schimba F inaintea lui V (ordinea vine doar din codul nou) si cade la fel.
  F-D8 a reparat doar cazul „obiect NOU legat de unul existent" (Sterge).
- Reproducere: `revenire: F la 919, V la 1268 => F refacut INAINTEA lui V`;
  `deploy2: F la 786, V la 1135` (V vechi legat, avertisment doar ViewPosibilIndexat).
- Ce ar trebui: ordinea sa tina cont de dependentele din AMBELE versiuni (in revenire:
  intai obiectele care in codul nou leaga ce se reface; in deploy: intai cele care in
  codul vechi leaga ce se schimba), sau cel putin avertisment cand un cod nou/vechi are
  SCHEMABINDING pe un obiect din acelasi deploy.

### K-DEPLOY-3: Comentariu bloc neinchis in cod inghite restul scriptului (GO-uri, garzi, alte obiecte, SET NOEXEC OFF)
- Gravitate: MARE
- Stare: CONFIRMAT (cu lexerul proiectului); comportamentul SSMS/sqlcmd (GO in /* */ nu taie) e cel pe care il presupune si `linii_go`
- Unde: deploy.rs:611 (`problema` nu refuza), :97 (`avertismente_structura` doar avertizeaza, dupa scriere)
- Ce se intampla: un text final / o definitie care se termina in `/* de terminat` trece de
  toate garzile. In fisier, tot ce urmeaza (GO-ul obiectului, garda @@ERROR, obiectul
  urmator, SET NOEXEC OFF) e in comentariu: un singur batch, obiectele de dupa nu se
  deployeaza, iar oprirea nu se executa. In modul „Unul", si toate bazele urmatoare.
  Raportul spune ca s-au scris N obiecte; avertismentul apare doar dupa scriere.
- Reproducere: obiecte `dbo.a` = `CREATE PROCEDURE dbo.a AS SELECT 1 /* de terminat`,
  `dbo.b` normal. Iesire: `GO total=11, dupa obiectul a=7, linii_go vede=4`;
  `ultimul segment: ComentariuBloc ... contine CREATE ... dbo.b si SET NOEXEC OFF: true`.
- Ce ar trebui: `problema` / `verifica_text_final` refuza cod cu comentariu bloc (si
  identificator `[`/`"`) neinchis — e acelasi lexer; StructuraStricata ramane avertisment
  doar pentru BEGIN/END.

### K-DEPLOY-4: Comenzile si variabilele sqlcmd din cod trec de garzi (`:!!`, `:r`, `:EXIT`, `$(...)`)
- Gravitate: MARE
- Stare: CONFIRMAT (trec de `problema` si `verifica_text_final`); efectul in sqlcmd SUSPECTAT (n-am sqlcmd aici)
- Unde: deploy.rs:580, :611; contrast cu rust/core/src/script.rs:451, :650 care STIU de ele
- Ce se intampla: scriptul e facut pentru `sqlcmd -b` (antetul o cere). sqlcmd executa o
  linie care incepe cu `:` ca si comanda (`:!! del ...` ruleaza in shell-ul omului, `:r`
  include un fisier, `:EXIT` opreste) si inlocuieste `$(X)` peste tot, si in stringuri,
  cu variabile sqlcmd sau de MEDIU (`$(USERNAME)`, `$(PATH)`). Un `$(document).ready()`
  dintr-un string legitim da eroare fatala; un `$(USERNAME)` se deployeaza CU ALTA
  VALOARE decat in referinta, in tacere. Toate patru au iesit `problema=None
  text_final=None`.
- Reproducere: vezi testul k4; ex. `CREATE PROCEDURE dbo.p AS\n:!! del /q C:\date\*\nSELECT 1`
  -> `problema=None`.
- Ce ar trebui: refuz (cod nou GM-MOD-*) pentru linii care incep cu `:` dupa spatii si
  pentru `$(` oriunde, ca la GO; sau antetul sa ceara `sqlcmd -x` si SSMS fara SQLCMD mode,
  plus verificarea `:` care tot ramane necesara.

### K-DEPLOY-5: GM-MOD-014 ocolit: numele cu spatii, `[`, `"` sau U+2028 sunt egalate cu alt obiect
- Gravitate: MARE (deploy pe alt obiect decat cel din plan; revenirea sterge/reface altceva)
- Stare: CONFIRMAT
- Unde: deploy.rs:356 (`parti_nume` arunca spatiile si parantezele din NUMELE DIN PLAN),
  :1274 (`acelasi_nume`), :649 (`problema`)
- Ce se intampla: `parti_nume` e aplicat pe `o.obiect` ca si cum ar fi SQL. Obiectul
  `dbo.my proc` e luat drept `dbo.myproc`; `dbo.[x]` (nume literal `[x]`) si `dbo."x"`
  drept `dbo.x`. Codul (dupa un sp_rename, definitia pastreaza numele vechi) nu se rescrie
  si trece de garda: deploy-ul suprascrie `dbo.myproc` / `dbo.x`, alt obiect, care nu e in
  revenire; revenirea face `DROP ... [dbo].[my proc]` sau reface ce nu s-a atins.
- Reproducere: `"dbo.my proc": rescris="CREATE OR ALTER PROCEDURE dbo.myproc ..." problema=None`;
  `"dbo.[x]": rescris="... dbo.x ..." problema=None`; idem `dbo."x"`; in k1, obiectul
  `dbo.p<U+2028>GO<U+2028>x` cu codul `CREATE PROCEDURE dbo.pGOx` trece.
- Ce ar trebui: numele din plan desfacut doar pe `.` (sau pastrat ca (schema, nume)
  separat din `sys.objects`), comparat exact (cu colatia CI cel mult), fara lexer.

### K-DEPLOY-6: Schema cu punct + definitie redenumita -> alt obiect, fara GM-MOD-014
- Gravitate: MEDIU
- Stare: CONFIRMAT — nereparat partial (auditul 2026-11-23, „schema cu punct rescrisa in alt obiect")
- Unde: deploy.rs:1303 (`nume_calificat` taie la primul punct), folosit la rescriere in :485
- Ce se intampla: obiectul `my.s.x` (schema `my.s`) cu definitia `CREATE PROCEDURE
  [my.s].[vechi]` se rescrie in `[my].[s.x]`, iar `problema` compara textul `my.s.x` cu
  `my.s.x` si da None. Reparatia din 11-23 acopera doar definitia care numeste deja obiectul.
- Reproducere: `rescris="CREATE OR ALTER PROCEDURE [my].[s.x] AS SELECT 1" problema=None`.
- Ce ar trebui: schema si numele tinute separat in `DeDeployat`/`Pas`; pana atunci,
  refuz pentru obiect cu mai mult de un punct cand definitia nu-l numeste exact.

### K-DEPLOY-7: Nume cu U+2028/U+2029 trec de `verifica_nume`; in script devin linii GO dupa regula proiectului
- Gravitate: MEDIU (CRITIC daca SSMS chiar taie pe U+2028, cum presupune `linii_go`)
- Stare: CONFIRMAT (scriptul se scrie); taierea in SSMS SUSPECTAT
- Unde: deploy.rs:505 (`verifica_nume`: doar `char::is_control`); rust/core/src/lexer.rs:160-165
- Ce se intampla: `linii_go` considera U+2028/U+2029 capat de linie „pentru SSMS" si
  refuza un GO asa in COD, dar numele bazei/obiectului ajung in `USE [..]`,
  `IF DB_NAME() <> N'..'`, `RAISERROR(..., N'..')` si in `-- ═══ .. ═══` neverificate. Daca
  SSMS taie acolo, garda DB_NAME() (F-D1) se rupe in bucati invalide, NOEXEC nu se mai
  pune, iar obiectele ruleaza pe baza curenta.
- Reproducere: baza `B<U+2028>GO<U+2028>x`, obiect `dbo.p<U+2028>GO<U+2028>x`:
  `scrie: Ok(1)`; `linii GO scrise de GMotion: 8; linii_go ... pe tot fisierul: 14`.
- Ce ar trebui: `verifica_nume` refuza si U+2028, U+2029 (si orice nu e grafic/spatiu
  simplu), sau verifica `linii_go` pe antet + blocuri inainte de scriere.

### K-DEPLOY-8: CSV: injectie de formula prin virgula (Excel cu separator `,`, adica interfata engleza)
- Gravitate: MEDIU
- Stare: CONFIRMAT (continutul fisierului); deschiderea in Excel en-US SUSPECTAT, dar e comportamentul standard
- Unde: rust/platforma/src/csv.rs:23 (`camp`), folosit de module/diff-obiecte/src/export.rs:67
- Ce se intampla: neutralizarea se uita doar la primul caracter al campului si pune
  ghilimele doar pentru `;`. Pe un Windows cu separator de lista `,` (en-US — aplicatia are
  interfata engleza), Excel imparte pe virgula: `x,=HYPERLINK(...)` sau
  `B,+cmd|' /C calc'!A0` dau o celula care incepe cu `=`/`+`.
- Reproducere: linia scrisa: `"dbo.x,=HYPERLINK(""http://rau.example"",""clic"")";B,+cmd|' /C calc'!A0;P;...`
  (campul Baza nici macar nu e intre ghilimele).
- Ce ar trebui: ghilimele si pentru `,` si tab; neutralizare si dupa fiecare `,`/tab din
  camp (sau prefix `'` pentru orice camp care contine `=+-@` dupa un separator posibil);
  optional linia `sep=;` la inceput.

### K-DEPLOY-9: Un nume scurt dintr-un alias de coloana face ciclu fals si inverseaza ordinea de deploy
- Gravitate: MEDIU
- Stare: CONFIRMAT
- Unde: deploy.rs:960 (`referinte`: orice cuvant egal cu numele scurt unic al unui obiect e dependenta), :1052 (ciclu -> ordinea primita)
- Ce se intampla: `dbo.Raport` foloseste `dbo.Baza_v`; `dbo.Baza_v` are `SELECT 1 AS
  Raport`. Aliasul devine dependenta, iese un ciclu, iar ciclul se rezolva pe ordinea
  primita: `Raport` inaintea lui `Baza_v`, deci view-ul cade pe o baza unde lipsesc
  amandoua. Coloanele, aliasurile si parametrii cu nume de obiecte sunt frecvente.
- Reproducere: `ordine: ["dbo.Raport", "dbo.Baza_v"] (corect: Baza_v inaintea lui Raport)`.
- Ce ar trebui: numele scurt doar in pozitie de obiect (dupa FROM/JOIN/EXEC/APPLY, sau
  urmat de `(`), sau la ciclu sa se rupa intai muchiile pe nume scurt si sa se pastreze
  cele calificate.

### K-DEPLOY-10: Sub-cheie de sesiune ilizibila: fereastra o trateaza ca goala si o STERGE la salvare
- Gravitate: MARE (pierdere de date: texte finale / omiteri; deploy din fereastra scrie Martorul)
- Stare: CONFIRMAT pe API-ul modulului; drumul prin fereastra urmarit in cod — nereparat (auditul 2026-11-23 il da reparat „in cli si in garda din fereastra"; commit 3287e8b a schimbat doar cli)
- Unde: module/diff-obiecte/src/editare.rs:257 (`din_sesiune` -> default tacut), :264
  (`in_sesiune` scoate cheia cand e goala); rust/app/src/stare.rs:318-323 (salvare),
  :685-690 (incarcare). La fel `Revizuire::din_sesiune`.
- Ce se intampla: o sub-cheie `editari` care nu se deserializeaza (alta versiune, editare
  de mana) devine stare goala in fereastra: textele finale si omiterile dispar fara mesaj,
  deploy-ul din fereastra scrie codul referintei, iar prima salvare sterge cheia de pe disc.
- Reproducere: `verificat: Some("[GM-MOD-007] textele finale din sesiune nu se pot citi ...")`;
  `din_sesiune (folosit de fereastra) numar=0`; `dupa salvare cheia 'editari' mai exista: false`.
- Ce ar trebui: fereastra foloseste `din_sesiune_verificat` (ca cli) si pune deoparte
  sesiunea ca la F-A15; `din_sesiune` tacut scos din API sau redenumit explicit.

### K-DEPLOY-11: Planul (`plan.json`) nu are nicio integritate; „ce a aprobat omul" se poate rescrie
- Gravitate: MEDIU
- Stare: SUSPECTAT (urmarire de cod; depinde de fluxul de aprobare)
- Unde: plan.rs:42-75 (`Pas`, `Plan`), rust/cli/src/comenzi.rs:1493-1509
- Ce se intampla: amprentele sunt `calc_hash` pe date pe care le poate citi oricine are
  acces la baze; un pas adaugat in `plan.json` cu amprentele de acum trece de garda, iar
  `text_final` se poate pune pe hash-ul unui text scris in sesiune dupa aprobare. Codul
  vorbeste de „cine a aprobat planul" (comenzi.rs:1535), dar nimic nu leaga planul de
  ce s-a vazut. `facut_la` si `sarite` din JSON se afiseaza neverificate.
- Reproducere: nereprodus capat-la-capat (cere server); din cod, `verifica` nu are alt
  reper decat campurile din fisier.
- Ce ar trebui: rezumatul planului (hash peste pasi + texte finale) aratat la aprobare si
  cerut la `deploy --plan --amprenta <hash>`; sau macar avertisment ca planul nu e semnat.

### K-DEPLOY-12: Garda DB_NAME() compara cu colatia bazei curente
- Gravitate: MIC
- Stare: SUSPECTAT (cere un server cu colatie case-sensitive)
- Unde: deploy.rs:794-807 (`du_te_in_baza`)
- Ce se intampla: pe un server CS cu bazele `PROD` (lipsa/offline) si `prod`, in modul
  „Unul" dupa ce scriptul a intrat in `prod`, `USE [PROD]` cade, iar `DB_NAME() <>
  N'PROD'` se evalueaza in colatia lui `prod` (poate CI) -> egal, garda tace, obiectele
  pentru PROD ajung in prod.
- Ce ar trebui: `DB_NAME() COLLATE Latin1_General_BIN2 <> N'...'` sau `DB_ID(N'...') <> DB_ID()`.
- Reparat: 616184a, 54629af (`DB_NAME() COLLATE Latin1_General_BIN2 <> N'...'`; neprobat pe SQL Server).

### K-DEPLOY-13: CREATE OR ALTER pierde semnaturile de modul; nici avertisment, nici revenire
- Gravitate: MEDIU
- Stare: SUSPECTAT (comportament documentat SQL Server: ALTER pe un modul semnat scoate semnatura; neprobat aici)
- Unde: deploy.rs:76-93 (`Avertisment` are view indexat si ordinea triggerelor, nu semnaturi)
- Ce se intampla: procedurile semnate cu certificat (`ADD SIGNATURE`, folosite pentru
  drepturi intre baze) raman nesemnate dupa deploy, iar revenirea reface codul dar nu
  semnatura: aplicatia cade pe drepturi, desi codul e „cel vechi".
- Ce ar trebui: avertisment ca la OrdineTrigger (citit din `sys.crypt_properties`) sau
  re-emiterea semnaturii in revenire.

### K-DEPLOY-14: „Pastreaza tinta" nu se recunoaste cand numele difera doar prin majuscule
- Gravitate: MIC
- Stare: SUSPECTAT (urmarire de cod)
- Unde: plan.rs:396-401 (`baza.get(&p.obiect)` exact), fata de `Cautare::gaseste` folosit in rest
- Ce se intampla: martor `dbo.GetX`, tinta `dbo.getx`, text final = textul tintei: filtrul
  A-4 nu gaseste obiectul, deci scriptul rescrie obiectul (alte capete de linie, fara
  spatiile de la capat) si garda il opreste la urmatorul plan — exact A-4, pe varianta CI.
- Ce ar trebui: aceeasi cautare `cautari`/`gaseste` ca in `revenire` si `verifica`.
- Reparat: 7f1878b (`de_deployat_cu_tinte` cauta tinta prin `Cautare::gaseste`, ca `revenire` si `verifica`).

### K-DEPLOY-15: Procedura numerotata in COD (`CREATE PROC dbo.p;2`) trece de garzi
- Gravitate: MIC
- Stare: SUSPECTAT (urmarire de cod: `span_nume` se opreste la `;`, deci `numele_creat` = `dbo.p`)
- Unde: deploy.rs:296, :611
- Ce se intampla: F-D10 refuza doar `;` in numele din plan. Un text final
  `CREATE PROCEDURE dbo.p;2 AS ...` devine `CREATE OR ALTER PROCEDURE dbo.p;2`, care cade
  la rulare (NOEXEC opreste restul), in loc sa fie refuzat la editare.
- Ce ar trebui: `verifica_capul` refuza `;<cifre>` imediat dupa nume.
- Reparat: c70dae6 (`verifica_capul` refuza `;<cifre>` dupa nume cu GM-MOD-008).

---

Sumar: MARE 6 (1, 2, 3, 4, 5, 10), MEDIU 6 (6, 7, 8, 9, 11, 13), MIC 3 (12, 14, 15).
