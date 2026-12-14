# Etapa 42 — Redesign-ul A, ecran cu ecran (2026-12-08)

**Stare:** INCHEIATA
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-08 · **Incheiata:** 2026-12-09

## Scop

Cele patru ecrane principale (lista, conectarea, editorul, deploy-ul) arata ca
machetele A alese de Mihai pe 2026-12-08. Machetele sunt in afara repo-ului
(artefacte), facute din capturile de acum si din paleta `jetoane.rs`; ce s-a
ales e scris mai jos, ca sa nu depinda nimic de ele. Se face pe rand, incepand
cu lista.

## Criterii de terminare

Pentru fiecare ecran: captura la aceeasi rezolutie langa macheta si „da"-ul lui
Mihai pe pereche (CLAUDE.md, sectiunea 10). Functiile raman toate; se muta, nu
se scot.

**Lista (macheta A)**

- [x] randul 1: starile ca file cu numarul in ele, fila activa subliniata;
      progresul intr-un singur loc (inel + „1/8 revizuite · 0 in plan");
      Deploy (N) singurul buton albastru, dreapta sus.
- [x] randul 2: cautarea (Ctrl F), baza (doar cu mai multe baze), tipurile,
      butonul „Filtre" cu numarul filtrelor active, pastilele filtrelor
      active cu ×, apoi la dreapta Harta (Ctrl H), Recompara si „...".
- [x] panoul „Filtre": stare, impact, operatie, creat, modificat, similar,
      resetarea si „N din M obiecte"; fara filtre active butonul e simplu.
- [x] meniul „...": toate vizibilele in plan (cu / fara cele deja
      deployate), Export CSV, Ajutor F1, Deconecteaza.
- [x] Recompara care ruleaza se inlocuieste pe loc cu textul, numarul,
      bara si Opreste, pe randul 2.
- [x] Deschide / + apar pe randul selectat sau sub mouse, nu pe fiecare rand.
- [x] la 1366: cautarea 260 px, Harta fara „Ctrl H"; la 1024: bara laterala
      stransa singura (regula de la Editor / Deploy, extinsa la lista sub
      1200 px), Harta si Recompara ca iconite, fara pastilele active.
- [x] zona de sus ~100 px la 1440x900 (acum ~235).
- [x] captura 1440 / 1366 / 1024, amandoua temele, langa macheta; „da"
      de la Mihai (2026-12-09, pe perechile 1440 / 1366 / 1024 / Light 1440;
      meniul „..." vazut in captura cu `--meniu-mai`).

**Conectarea (macheta A, fara „Deschide un instantaneu")**

- [x] antetul: „Conexiuni · ce se compara cu ce"; legatura instantaneului
      doar cand unul e incarcat (cu numele lui). Deschiderea ramane, in
      lista goala a lui Before („sau deschide un instantaneu").
- [x] eticheta bazei langa rol, in culoarea rolului (Before / After);
      „nealeasa", cenusie, fara baza.
- [x] conexiunea pe doua randuri; „Conecteaza" (albastru cat nu e conectat)
      face proba si aduce bazele dintr-o data; conectat devine
      „Reconecteaza", iar sub el starea cu „Deconecteaza". Fara „Testeaza".
- [x] „Aceeasi conexiune": After intr-un singur rand, cu „Alta conexiune".
- [x] lista bazelor: filtru cu numarul lor, RECENTE (cel mult 3, din
      sesiuni) apoi TOATE, randuri de 30 px; goala: cei trei pasi, cel de
      acum aprins, cei facuti verzi.
- [x] bara de jos: drumul Before -> After (cu serverele, „Se citeste, nu se
      scrie nimic" sau ce lipseste), sesiunea anterioara cu Continua /
      Ignora, Compara cu „Ctrl+Enter"; eroarea compararii si nota de instanta
      tot acolo.
- [x] perechile gata 1440 / gol 1440 / doua servere 1366 / eroare 1024
      (Light) langa macheta; „da" de la Mihai. Diferente de aprobat: fara
      bara mica de progres la sesiune (textul progresului in locul ei),
      parola nu se inroseste la eroare (eroarea nu spune ca e parola),
      „Reconecteaza" ramane cu text la 1024, pasul 2 nu-si schimba textul
      la eroare.

**Editorul (macheta A, cu Ctrl P)**

- [x] un singur antet (52 px) peste cod: ← Lista, ‹ ›, `schema.nume`, tipul,
      +/-, ↑ n/N ↓, Alaturat / Unificat, Revizuit, In plan, „...". Fara
      randul separat cu progresul si Deploy; progresul ramane jos
      („obiectul 16 din 20 · 8 nerevizuite").
- [x] meniul „..." pe grupe: Editare (Editeaza After Ctrl E, Aplica toate,
      Anuleaza Ctrl Z, Reset), Verificare (Verifica pe server, Mod ghidat,
      Omite obiectul Ctrl O), Vizualizare (Ascunde identicul, Rupe liniile,
      restul comutatoarelor, Fixeaza tabul); Deploy (N) si legenda tot aici.
- [x] coloana obiectelor pe toata inaltimea, cu capul ei la nivelul
      antetului: „Obiecte N" + „Ctrl B"; cautarea dedesubt; grupele ca
      titluri mici (PROCEDURI 11), fara nodul bazei cand e una singura;
      fiecare obiect cu patratelul in culoarea starii.
- [x] randul de taburi doar cand exista un tab fixat sau mai multe.
- [x] Ctrl P = cauta obiect: arata coloana (si din banda / ascunsa) si pune
      cursorul in cautare. Diferenta anterioara trece pe Ctrl+Shift+N (si
      Shift+F7, ca pana acum): macheta avea Ctrl P pe amandoua.
- [x] linia de jos: Ctrl J K obiect, Ctrl N ⇧N diferenta, Ctrl R revizuit,
      Ctrl I in plan, Ctrl B lista, Ctrl P cauta obiect; dreapta pozitia.
- [x] perechi 1440 (normal, Light editat), 1366 (meniul), 1024 (taburi)
      langa macheta; „da" de la Mihai.

**Deploy (macheta A, cu lista lunga si butonul Cauta)**

- [x] antetul: ← Lista, „Deploy spre" + cipul tintei (numele bazei sau
      „N baze"); dreapta punctul verde si „Se scriu doar scripturi; pe
      server nu se ruleaza nimic" (scurtat sub 1200 px).
- [x] stanga, cardul „Planul": rezumatul („5 obiecte: 4 modificate, 1 nou"),
      „in ordinea din script"; tabel cu #, Operatie (ALTER / CREATE),
      Obiect, Tip, Linii (+N -M), Stare (punct + „neschimbat" /
      „neverificat" / „schimbat" / codul problemei). Tip si Stare cedeaza
      sub 1200 px. Cu mai multe baze, randuri-titlu „Baza · N pasi".
- [x] randul ales: bara de accent in stanga, fundal, × de scos din plan
      (si la hover). Clic pe rand il alege.
- [x] sub tabel: „Pasul n / N · obiect", Scriptul / Revenirea, codul
      colorat cu numere de linie; liniile cu problema pe fundal rosu.
      Scriptul e textul din fisier (acelasi motor ca scrierea), revenirea
      la fel; inainte de garda, revenirea spune ca se citeste la verificare.
- [x] de la 12 pasi: campul de cautare (Ctrl F) cu butonul fizic „Cauta",
      cipurile Toate / Modificate / Noi / Probleme cu numarul lor, randuri
      joase, scriptul strans intr-o bara „Pasul n / N · obiect … Arata
      scriptul [Space] ▲" care il deschide.
- [x] o problema (`GM-MOD-*` pe obiect, din aceleasi verificari ca
      scrierea): randul se deschide cu mesajul in rosu; dreapta caseta rosie
      „Nu s-a scris nimic. GM-MOD-009 la obiect (pasul n).", butonul stins
      si „Scoate pasul n din plan sau repara-l, apoi scrie".
- [x] dreapta, „Inainte de scriere": garda cu „Verifica din nou" ca
      legatura; „Revenirea se scrie intai"; „Fisierele": campul cu calea +
      „Alege...", alegerea impartirii ca lista derulanta, lista numelor de
      fisiere care se vor scrie (din acelasi cod care le scrie); butonul
      mare „Scrie N fisiere" + „Nimic nu se ruleaza; fisierele le rulezi tu".
- [x] dupa scriere: caseta verde „Scrise N fisiere in …" si butonul mare
      devine „Deschide folderul".
- [x] perechi 1440 (5 pasi, 42 de pasi, 2 baze, Light), 1366 (problema),
      1024 (42 de pasi, scris) langa macheta; „da" de la Mihai.
      Abateri anuntate: fara cipul „Sterse" (deploy-ul nu sterge obiecte,
      cele doar in baza sunt sarite); numele fisierelor sunt cele reale
      (`revenire/<baza>.sql`, `<baza>.sql`), nu `01_..._revenire.sql`;
      scriptul pasului e blocul real (`-- ═══ obiect ═══`, setarile), nu
      antetul inventat din macheta.

**Comune**

- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. lista: randurile de sus, panoul de filtre, meniul „...", bara stransa;
2. conectarea; 3. editorul; 4. deploy-ul.

## Jurnal de lucru

- **2026-12-08** Deschisa. Machetele A alese de Mihai: lista (doua randuri,
  filtrele intr-un panou, bara stransa la 1024), conectarea (bara de actiune
  jos, fara instantaneu), editorul (un singur antet, Ctrl P), deploy-ul
  (planul ca tabel cu scriptul pasului ales; de la 12 pasi: randuri joase,
  cautare cu buton, filtre, scriptul strans).
- **2026-12-08** Lista: antetul pe doua randuri, panoul „Filtre" (strat peste
  ecran, nu `PopupWindow`: meniurile din el sunt deja popup-uri), meniul
  „...", Deschide / + doar pe randul ales sau sub mouse, bara stransa sub
  1200 px (`EcranAplicatie::bara_stransa`, anuntat din shell prin
  `ingusta` / `ingustare-schimbata` doar la trecerea pragului). Pragurile
  antetului se iau pe latimea ecranului fara bara (1150 / 1000 px). Testul
  nou s-a vazut cazand pe un rand prea lat si pe un clic fara efect.

- **2026-12-09** Conectarea: `ListaBaze` si `PanouParte` rescrise,
  `Conectare::baze_ordonate` (recentele primele, doar baze de pe server),
  `Parte::deconecteaza` + `Stare::deconecteaza_partea` pentru legatura din
  macheta. Bara de jos a primit inaltime explicita: fara ea listele lungi o
  impingeau afara din ecran. `captura_conectare` are `--scara` si
  `--situatie gol|eroare`, ca perechea sa fie zona ecranului din aplicatie
  la scara ei (0.85 la 768 px inaltime). Testul butonului Compara cauta acum
  pe o linie la 100 px de marginea dreapta.

- **2026-12-09** Editorul: antetul unic (bara de sus si randul obiectului
  unite), meniul „..." pe grupe cu Deploy si legenda, coloana pe toata
  inaltimea cu capul la nivelul antetului, arborele fara nodul bazei unice
  (`fara_baza_unica`), dosarele ca titluri, patratelul starii, taburile doar
  cand exista unul fixat sau mai multe. Ctrl P cauta obiectul (si din banda
  sau coloana ascunsa); diferenta anterioara pe Ctrl Shift N. `captura_flux`
  are `--taburi`, `--meniu`, `--fara-lista` si strange bara laterala, ca
  aplicatia. Sub 1000 px de antet, „Lista" ramane sageata, iar tipul si
  Alaturat / Unificat trec in „...".

- **2026-12-09** Deploy-ul: planul ca tabel, scriptul / revenirea pasului
  ales, de la 12 pasi cautare (Ctrl F, Enter sau butonul Cauta), cipuri,
  randuri joase si scriptul strans (Space). Motorul ramane unul:
  `diff-obiecte::deploy` a primit `problema` (scoasa din
  `verifica_inainte`, care o cheama), `text_pas` / `text_pas_revenire`
  (blocul din fisier) si `nume_fisiere` (scrierea isi ia acum numele si
  continutul din `fisiere_deploy`, aceeasi functie). `app::deploy::ecran`
  primeste tintele si textele finale: `+N -M`, starea fiecarui pas, butonul
  stins cand un pas are problema. Randul ales se deruleaza in vedere
  (`ales-y`). La 1024 cipurile trec pe randul al doilea, ca in macheta.
  Testele noi s-au vazut cazand pe stricari deliberate (nume de revenire
  sarite, problema ignorata, linia `GO` fara deplasare, revenire inversata,
  filtru fara cautare, linie de problema decalata, inaltimea mesajului).

- **2026-12-09** „Da"-ul lui Mihai pe toate perechile (conectare, editor,
  deploy), cu abaterile anuntate. Incheiata.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-08 — butonul „Compara" pus la loc pe conectare.** Lipsea din
3d12861 (scos odata cu tabul Sesiuni, impreuna cu „ce lipseste", eroarea
compararii si nota instantei); ramasese doar Ctrl+Enter. Il pazeste
`butonul_compara_exista_si_porneste_compararea`, vazut cazand fara buton.
Capcana: cand stergi un bloc conditionat de un tab, uita-te ce mai era in
acelasi `if`. Redesign-ul ecranelor (lista, apoi conectarea) se face separat,
in machete in afara repo-ului, pana spune Mihai altfel.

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

## Ce a iesit altfel decat planul

- **Ecranele nu se puteau desena doar dupa macheta.** Fiecare a cerut
  ceva in motor sau in model: conectarea `baze_ordonate` si `deconecteaza`,
  editorul `fara_baza_unica`, deploy-ul functii noi in `diff-obiecte::deploy`
  (`problema`, `text_pas`, `nume_fisiere`), ca ecranul sa arate ce se scrie
  si nu ce desena macheta. Planul spunea „ecran cu ecran", nu „ecran si
  motor".
- **Machetele aveau date inventate** (antetul scriptului, numele
  fisierelor, cipul „Sterse"); s-au anuntat ca abateri inainte de pereche,
  nu explicate dupa.
- **Capturile au cerut unelte noi** la fiecare ecran (`--scara`,
  `--situatie`, `--taburi`, `--meniu`, `--cate`, `--ales`, `--deschis`) si
  un instantaneu sintetic de 42 de pasi: cel de previzualizare era prea mic
  pentru planul lung.
- **Ctrl P din macheta era pe doua actiuni** in editor; s-a rezolvat cu
  Ctrl Shift N pentru diferenta anterioara, intrebat inainte.
