# Etapa 36 — Analiza unui script de deploy: ce obiecte atinge si ce schimba

**Stare:** INCHEIATA
**Branch:** claude/hopeful-dirac-1uw8en (adus la zi cu `claude/clever-cerf-hjk2qh`)
**Deschisa:** 2026-12-06 · **Incheiata:** 2026-12-06

## Scop

Mihai da un fisier `.sql` de deploy (mai multe batch-uri, `GO`, `IF EXISTS
... DROP`, `CREATE` / `ALTER`) si o baza; GMotion spune, pentru fiecare
obiect pe care il atinge scriptul, ce s-ar intampla: nou, identic cu ce e in
baza, modificat (si cat), de sters, sau o comanda care ar cadea. Azi trebuie
deschis scriptul de mana si comparat obiect cu obiect.

## Criterii de terminare

- [x] `core::script`: din textul scriptului, lista instructiunilor care
      creeaza / modifica / sterg obiecte (procedura, functie, view, trigger,
      tabel, altele), cu schema, nume, linia si, pentru module, textul
      batch-ului. Nu se pacaleste cu `CREATE` din comentarii, string-uri sau
      din corpul unei proceduri (`CREATE TABLE #t`), si nici cu tabele
      temporare. Teste pe fiecare caz si pe scriptul real
      `uspD406_ComputeData_AssetData.sql` (`IF EXISTS ... DROP` + `CREATE`).
- [x] Antetul se compara fara sa conteze `CREATE` / `ALTER` / `CREATE OR
      ALTER` si `PROC` / `PROCEDURE`: acelasi corp nu iese „modificat" doar
      din cauza lor.
- [x] `diff-obiecte::analiza_script`: scriptul contra obiectelor unei baze,
      **prin acelasi `compara`** ca lista (un singur motor). Stari: nou,
      identic, modificat (cu rezumat si scor), de sters, stergere fara
      obiect, criptat, doar existenta (tabele si altele, necomparate).
      Avertizari: `ALTER` pe un obiect care nu exista, `CREATE` pe unul care
      exista fara `DROP` inainte. `DROP` urmat de `CREATE` = efectul final.
- [x] `cli`: `gmotion analizeaza-script --script X.sql --baza B` cu sursa
      server sau instantaneu, text si `--json`; probat **pe binarul
      adevarat** (teste in `cli/tests/cli.rs`).
- [x] Coduri de eroare noi in `JURNAL.md` si `CRATE.md`; `CRATE.md`-urile
      atinse la zi.
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

Fereastra (Mihai, 2026-12-06: „da", pe pasii din
`cercetare/machete/etapa-36/`; criterii scrise inainte de cod):

- [x] Zona „Kit SQL pe baza" e in grupul de lucru (nu „in curand") si
      deschide ecranul din `pas5-script-incarcat.png`: in stanga Before,
      lista bazelor de pe conexiunea Before; in dreapta After, scriptul
      (tras cu mouse-ul sau „Alege fisier .sql"), cu amprenta lui (obiect,
      comanda, linia) si avertizarile; jos „Compara N obiecte" si jurnalul.
      Captura la 1440x900 langa macheta si „da"-ul lui Mihai pe pereche.
      **Bifat provizoriu** (Mihai, 2026-12-06: „daca spui ca e bine, da
      verde, revin ulterior"): pe evaluarea asistentului, nu pe privirea lui
      Mihai. Daca la revenire nu seamana, se redeschide aici.
- [x] „Compara" trece prin **acelasi fir** ca o comparare obisnuita
      (progres, Anuleaza, Recompara care reciteste scriptul de pe disc) si
      deschide lista obisnuita: Before = baza, After = scriptul, doar
      obiectele din script. Verdictele sunt cele din `analizeaza-script`
      (acelasi `compara`, comentariile nu conteaza).
- [x] Ce nu intra in compararea pe text (tabele, date, drepturi, comenzi
      care ar cadea) apare intr-o banda deasupra listei.
- [x] Deploy-ul e oprit cand After e un script (n-are unde scrie).
- [x] Bara laterala si marca pe toate ecranele de lucru, editorul inclus;
      capturile o arata (unealta de captura a editorului o punea lipsa).
- [x] Texte in romana si engleza; teste pe calea din `pornire` (instantaneu
      + script) si pe `ce_lipseste`; `CRATE.md` la zi; poarta verde.

## Pasi

1. `core::script` cu teste.
2. `diff-obiecte::analiza_script` cu teste.
3. `gmotion analizeaza-script`, teste pe binar.
4. Documente, poarta, push.

## Jurnal de lucru

- **2026-12-06** Criteriile scrise. Mihai: compararea e contra unei baze de
  pe server (in fereastra, din conexiunea facuta in ecranul de conectare);
  `cli` intai, fereastra dupa.
- **2026-12-06** `core::script`, `diff-obiecte::analiza_script`,
  `gmotion analizeaza-script` (probat pe binar pe scriptul real, contra unui
  instantaneu cu procedura identica / cu o linie lipsa / fara procedura).
  Poarta verde; wasm32 si windows-msvc sarite (tintele lipsesc in
  container). Ramane proba lui Mihai pe un server real (`STARE.md`).
- **2026-12-06** Acoperirea, la cererea lui Mihai: corpus de 26 de scripturi
  (SSMS, stub `sp_executesql`, `EXEC('...')`, `USE`, `SET`, date, indecsi,
  drepturi, `sp_rename`, `sqlcmd`, UTF-16). Initial 18/26; acum 26/26, ca
  test (`diff-obiecte/tests/scripturi.rs`), vazut cazand cu o asteptare
  stricata. Cel mai grav gasit: `SET QUOTED_IDENTIFIER OFF` dat de script
  iesea „identic".
- **2026-12-06** Stres, la cererea lui Mihai: fuzz 1M, scripturi uriase,
  26 de cazuri grele (`tests/date/scripturi-grele/`, test separat). O panica,
  doua incetiniri patratice si sapte forme gresite gasite si reparate
  (`JURNAL.md`). Ramas: `ALTER TABLE ADD` pe coloana existenta, continutul
  fisierelor `:r`.
- **2026-12-06** Script amestecat (cazul 27): obiect cu obiect corect, dar
  tabelele fara detalii. `ALTER TABLE` citit si verificat pe coloanele din
  baza (cazul 28, test vazut cazand).
- **2026-12-06** Mihai: comentariile nu conteaza la analiza scriptului.
  Cazurile 23, 27 (view) si `s_comentariu_imbricat` trec pe „identic".

- **2026-12-06** Fereastra Kit SQL: un mod al ecranului de conectare
  (`Conectare::kit`), ales din zona barii; Before = lista bazelor pe
  conexiunea de la Conexiuni, After = cardul scriptului (tras, ales sau
  lipit). Compara pe acelasi fir, cu acelasi motor; banda de deasupra listei;
  deploy oprit. Bara laterala si in capturile editorului, deploy-ului si
  detaliilor. Capturi in `cercetare/machete/etapa-36/capturi/`; primul
  criteriu asteapta „da"-ul lui Mihai pe pereche (pas2/pas5 cu
  `kit-gol.png` / `kit-script-incarcat.png`). Diferente fata de macheta:
  cardurile sunt cat cele de pe Conexiuni (macheta le avea mai scunde),
  zona Kit sta in „Lucru", nu in „In curand".
- **2026-12-06** Inchisa la cererea lui Mihai, cu „da"-ul pe capturi inca
  de dat, ca sa inceapa modulul `upgrade` (etapa 37).

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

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

## Ce a iesit altfel decat planul

- Planul era `cli` si atat; etapa a crescut cu fereastra, fiindca Mihai a
  vrut-o tot aici, ca o comparare obisnuita tintita, nu ca ecran nou.
- Acoperirea, stresul si scripturile amestecate au dus la cele mai multe
  reparatii (sqlcmd, `SET QUOTED_IDENTIFIER`, `ALTER TABLE`), nu codul initial.
- Compararea e tintita, citirea nu: din baza se citeste tot. Ramane pentru o
  etapa viitoare, de cerut.
- „Da"-ul pe captura e delegat; proba pe un server real si in fereastra pe
  Windows n-a fost facuta. Etapa s-a inchis asa (Mihai, 2026-12-06), ca sa
  se poata deschide etapa 37 (modulul `upgrade`); perechile de capturi
  raman de vazut, iar daca nu seamana se deschide o etapa de reparatii.
