# gmotion-modul-diff-obiecte

<!-- api-hash: efab7de30e2eb4d9 -->

## Rol

Modulul 1: compara obiectele SQL ale mai multor baze fata de o baza de
referinta si genereaza scripturi de deploy. Toata orchestrarea, **ca
biblioteca**, fara nicio interfata.

Detaliul fiecarui element sta in comentariul lui din cod; aici e doar
contractul.

## Nu face

- **Nu citeste din baza.** Primeste obiecte prin `gmotion_db::SursaObiecte`,
  deci nu stie daca vin de pe un server sau din instantaneu.
- **Nu compara texte.** Normalizarea, segmentarea si diff-ul sunt
  `gmotion-core`. Un al doilea motor aici ar fi exact bug-ul din v3.4.
- **Nu deseneaza si nu deschide dialoguri.** Caile de iesire vin ca argument.
- **Nu depinde de alt modul.** Daca ar avea nevoie, acel ceva apartine
  platformei.
- **Nu citeste ceasul.** Marcajul de timp din scripturi se da din afara,
  altfel rezultatul n-ar fi testabil.

## API public

| Modul | Elemente | Ce face |
|---|---|---|
| `comparare` | `pregateste`, `Baza`, `compara`, `compara_cu_oprire`, `Comparare`, `Rand`, `Categorie`, `Numaratoare`, `Progres` | compararea bazelor fata de martor, obiect cu obiect; oprirea cel mult dupa un obiect |
| | `compara_texte`, `compara_perechi`, `PerecheTexte`, `TexteComparate`, `NUME_TEXT_LIPIT`, `obiect_din_cod` | aceeasi comparare pe texte, fara server: panoul offline, sesiunile offline, `gmotion compara-texte` |
| | `setari_diferite`, `diferente_ascunse`, `ObiectPregatit` | ce difera in afara codului: setari, hinturi, comentarii |
| `analiza_script` | `analizeaza_script`, `AnalizaScript`, `RandScript`, `StareScript` | ce ar face un script de deploy pe o baza, obiect cu obiect, prin **acelasi `compara`** (scriptul e martorul) |
| `diferente` | `diferente_obiect`, `detalii_obiect`, `Detalii`, `Fel`, `Bucata`, `Marcaj` | diferentele unui obiect si semnele de degradare |
| | `plasari_obiect` | unde ajunge fiecare bloc la „Aplica"; perechea din diff bate `core::plasare` |
| `plan` | `Plan`, `Pas`, `Schimbare`, `Parte`, `FelSchimbare`, `amprenta_exacta` | ce se deployeaza, cu amprentele care il pazesc pana la scriere |
| `deploy` | `scrie`, `scrie_cu_revenire`, `DeDeployat`, `PasRevenire`, `ModImpartire`, `Raport` | scripturile de deploy si de revenire |
| | `problema`, `verifica_text_final`, `aplica_alter` | ce ar opri un obiect la scriere; aceleasi reguli la salvarea textului final; codul adus la `ALTER <TIP>` cu numele din plan |
| | `text_pas`, `text_pas_revenire`, `TextPas`, `nume_fisiere` | blocul exact si numele de fisier, aratate inainte de scriere |
| | `ordine_dupa_dependente`, `refacute` | ordinea obiectelor in script, cu codul de pe server cand ruleaza; obiectele din tinta |
| | `avertismente`, `avertismente_structura`, `Avertisment` | ce pierde `ALTER` (indecsii unui view legat, ordinea triggerelor, semnatura unui modul semnat); cod deployat care nu se inchide |
| `editare` | `Editari`, `TextFinal` | textul final per obiect, legat de amprenta, salvat in sesiune |
| `revizuire` | `Revizuire`, `Amprenta` | revizuit / omis / deployat pe amprenta, note pe nume, unire in trei cai |
| `impact` | `dependente`, `folosit_de`, `Dependente`, `estimeaza`, `Impact`, `Nivel`, `Motiv` | cine foloseste ce, si impactul estimat (motive ca date, nu text) |
| `export` | `scrie_csv`, `Stare` | lista in CSV pentru Excel |
| `eroare` | `Eroare`, `Rezultat`, `Eroare::mesaj_in` | codurile `GM-MOD-*`; mesajul si in engleza, pentru fereastra |
| `modul` | `ModulDiffObiecte` | declaratia catre `Registru` |
| radacina | `NUME` | `"diff-obiecte"` |

## Invariante

Numerele sunt citate din cod si teste; nu se renumeroteaza.

**Comparare**

1. **Ordinea de clasificare:** lipsa -> criptat -> hash egal -> diferit. Hash
   egal e identic doar fara diferente ascunse (setari, hinturi, comentarii);
   cu ele e diferit, fara scor.
2. **Hash diferit inseamna diferit, si scorul afisat e cel mult 99,99.** Scorul
   e rotunjit; ce e cosmetic e deja prins de hash.
3. **`Diferenta::id` NU e pozitia in lista**, e id-ul stabil din `gmotion_core`:
   prin el supravietuiesc deciziile omului unei recalculari.

**Ce se scrie in script**

4. **Obiectele `extra` nu se pot deploia.** Daca tot ce e marcat e extra:
   `GM-MOD-002`, nu un director gol.
5. **Codul deployat e `definitie`, exact cum e in baza**, nu textul de afisare.
   Un text final egal cu afisarea referintei nu e o editare.
6. **Scripturile merg de la SQL Server 2008, acelasi text pe orice versiune**
   (Mihai, 2026-12-16). Primul `CREATE [OR ALTER]`/`ALTER <tip>` din cod
   devine `ALTER <TIP>`, cautat doar in cod (prin `lexer`); `CREATE TABLE` nu
   se atinge. Inainte de cod, un batch `IF OBJECT_ID(..) IS NULL EXEC(N'CREATE
   ..')` creeaza un **ciot de acelasi fel** (`P`, `V`, `FN`/`IF`/`TF`, trigger
   pe acelasi parinte cu aceleasi evenimente), fiindca `ALTER FUNCTION` nu
   schimba felul. Ciotul procedurii si al unui `INSTEAD OF` da eroare daca e
   chemat. `ALTER` pastreaza drepturile (`GRANT`). Nicio constructie mai noua
   de 2008 in ce scrie GMotion: `tests/compatibilitate.rs`, lista in
   `gmotion_core::compatibilitate`.
6a. **Numele din definitie se rescrie la `[schema].[nume]` din plan**; un cod
   care tot creeaza altceva e `GM-MOD-014`.
6b. **Nimic nu se scrie daca ceva e periculos**: verificarea (`problema`) ruleaza
   inainte de orice fisier; aceleasi reguli le da `verifica_text_final`.
6c. **Fiecare obiect isi reface setarile de creare** (`ANSI_NULLS`,
   `QUOTED_IDENTIFIER`) din referinta; necunoscute -> `ON`/`ON`.
6c'. **Dupa fiecare obiect, scriptul se opreste daca acela a cazut**, si in
   deploy, si in revenire. **Neprobat inca pe SQL Server.**
6c''. **Inainte de fiecare obiect, scriptul verifica tinta la rulare**
   (`HASHBYTES('SHA1')` pe bucati de 8000 de octeti din `OBJECT_DEFINITION`,
   lipite; merge de la 2008 si pe obiecte oricat de mari): versiunea de la
   plan, lipsa (sau ciotul) daca e nou, sau cea deployata, in forma pe care o
   pastreaza serverul (`ALTER` devine `CREATE`); altfel se opreste
   (K-DEPLOY-1). La fel revenirea. Amprenta tintei e
   `DeDeployat::amprenta_server`. Probat pe 2017 si 2022 (`unelte/proba-sql.sh`).
6d. **Obiectele unei baze se scriu dupa dependente**; ciclurile nu pierd obiecte.
   Si dupa codul de pe server cand ruleaza (tinta la deploy, deployatul la
   revenire): un obiect legat acolo cu `SCHEMABINDING` se schimba inaintea
   celui de care e legat (K-DEPLOY-2).
6e. **Fiecare fisier incepe cu garda de versiune** (refuza sub SQL Server
   2008, scrisa sa se compileze si pe 2000/2005) si se termina cu
   `SET NOEXEC OFF`. Revenirea sterge cu `IF OBJECT_ID(..) IS NOT NULL DROP`,
   nu `DROP ... IF EXISTS` (2016).
7. **Fiecare baza isi aduce propriul `USE [...]`**, urmat de verificarea
   `DB_NAME()`, inclusiv in modul „tot intr-un fisier".
7b. **BOM UTF-8; liniile scrise de GMotion au `\r\n`; codul obiectului se
   lipeste neatins.**
7c. **Deploy-ul se scrie in `<director>.tmp` si se muta la final.**
8. **Un nume de baza sau obiect nu poate forma o cale**; directorul de iesire e
   nou sau gol (`GM-MOD-010`).

**Garzi intre plan si deploy**

8a. **Planul aprobat are o amprenta** (`Plan::amprenta`, SHA-256 peste tot
   planul); `deploy --plan` o cere (`Plan::verifica_amprenta`), deci un plan
   schimbat dupa aprobare se refuza (`GM-MOD-021`, K-DEPLOY-11).
8b. **Garda „baza n-a mai fost atinsa" e pe amprenta exacta**, pe tinta si pe
   referinta, cu obiecte **recitite** (`GM-MOD-012`). Textele finale sunt
   pazite la fel.
8c. **Revenirea se scrie inainte de deploy, in `<director>/revenire/`.** Daca
   nu se poate scrie, nu se scrie nici deploy-ul.
8d. **Textul final e legat de amprenta exacta a obiectului.** Un text final
   egal cu afisarea tintei **se pastreaza** (decizia „pastreaza tinta"; doar
   `reset` o sterge), dar nu intra in script (`de_deployat_cu_tinte`). Un bloc se scrie doar prin
   `gmotion_core::aplica_blocuri`, cu acelasi `uneste_cursor` ca editorul.
   `aplica_blocuri_la` nu pune nimic (`None`) cand blocul n-are ce aduce din
   sursa: decizia „pastreaza tinta" n-o ia o aplicare (K-CLI-01).
8e. **Un obiect e ori revizuit, ori omis.**

**Iesiri si sesiune**

9. **CSV-ul are BOM UTF-8, separator `;`, CRLF si virgula zecimala**; coloanele
   noi se adauga la sfarsit.
10. **Un nume din cod se leaga de un obiect intr-un singur loc**
   (`deploy::referinte`), pentru ordinea de deploy si pentru impact.
11. **Notele se tin pe nume, bifele pe amprenta.**
12. **Curatarea atinge doar bazele din compararea de acum**
   (`curata(randuri, baze_comparate)`).

## Erori tipice

| Cod / simptom | Unde caut |
|---|---|
| `GM-MOD-001` rezultate cerute fara comparare; `004` id de rand inexistent | `eroare.rs` |
| `GM-MOD-002` tot ce e marcat e `extra` | `deploy.rs` |
| `GM-MOD-003` scripturile nu se scriu (drepturi, disc); `010` director negol | `deploy.rs` |
| `GM-MOD-005` exportul CSV | `export.rs` |
| `GM-MOD-006/007` eroare de la platforma / date; codul original ramane in text | `eroare.rs` |
| `GM-MOD-008/009/011/013..017/019/020` obiectul nu se poate scrie in siguranta | `deploy.rs` (`problema`) |
| `GM-MOD-012` baza sau referinta s-a schimbat de la plan | `plan.rs` |
| `GM-MOD-021` planul fara amprenta sau schimbat dupa aprobare | `plan.rs` (`Plan::verifica_amprenta`) |
| `GM-MOD-018` decizie salvata cazuta | `Editari::cazute`, `Revizuire::omise_cazute`; ridicata din `cli` |
| Obiect „modificat" care se deschide identic | `core/src/segmentare.rs`: lista si editorul cheama acelasi motor |
| „Aplica" scrie in alt loc decat arata ecranul | `plasari_obiect`, `core::aplica_blocuri` |
| Munca de pe o baza necomparata acum a disparut | `curata` (invarianta 12) |

### Capcane

- **Nu compara amprente cu `==`**; foloseste `se_potriveste` (sesiunile vechi
  n-au forma exacta).
- **Un test care numara pasi dupa texte finale egale cu tinta numara mai
  putin**: „pastreaza tinta" nu intra in script.
- **Oprirea deploy-ului intre obiecte nu trece de marginea fisierului.**
  Scripturile impartite cer `sqlcmd -b`. Pana la proba pe SQL Server, interfata
  nu promite altceva.
- **`crlf()` nu se cheama niciodata pe un text care contine codul obiectului.**
- **Directorul de deploy are si `revenire/`**: un test care ia „primul fisier"
  greseste.
- **Garda de deploy primeste obiecte recitite**; cu cele de la comparare trece
  mereu.

## Testare

```
cd rust && cargo test -p gmotion-modul-diff-obiecte
```

- `tests/flux_complet.rs`: tot lantul pe un instantaneu (citire -> comparare ->
  diff -> deploy -> CSV), fara baza si fara interfata. Un bug de pe o baza
  reala devine test schimband doar instantaneul.
- `tests/compatibilitate.rs`: scripturile de deploy si revenire, in toate
  modurile, n-au nicio constructie mai noua de SQL Server 2008.
- `tests/scripturi.rs`: corpusul `tests/date/scripturi/` (un `.sql` si un rand
  in `asteptat.json` pe caz).
- `deploy.rs` are cele mai multe teste: e singura parte unde o greseala se vede
  dupa ce a rulat pe o baza.

## Depanare

```
GMOTION_JURNAL=gmotion::modul=debug gmotion compara --sursa instantaneu.json
gmotion diferente ...      # plasarea blocurilor unui obiect
```

Pentru un bug de clasificare: compara `hash_referinta` si `hash_curent` din
`Rand`. Egale si totusi diferit = diferenta ascunsa (`diferente_ascunse`).
