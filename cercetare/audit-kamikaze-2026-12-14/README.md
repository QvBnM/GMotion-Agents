# Audit Kamikaze 2026-12-14 — sumar

115 gasiri in 6 zone: CRITIC 2, MARE 17, MEDIU 38, MIC 52, COSMETIC 6.
Fiecare zona are raportul ei complet in acest director (core, deploy, platforma, cli, ui, livrare).
Le-au scris 6 agenti in paralel, fiecare cu reproducere pentru ce marcheaza CONFIRMAT.
Liniile `Unde:` arata codul de la 70e9374.

| Zona | CRITIC | MARE | MEDIU | MIC | COSMETIC |
|---|---|---|---|---|---|
| core | 0 | 3 | 8 | 9 | 0 |
| deploy | 0 | 6 | 6 | 3 | 0 |
| platforma (db, platforma) | 0 | 2 | 6 | 15 | 2 |
| cli | 1 | 3 | 4 | 8 | 1 |
| ui (fereastra, app) | 0 | 1 | 4 | 9 | 2 |
| livrare (CI, release, unelte) | 1 | 2 | 10 | 8 | 1 |

## Ce s-a reparat deja

PR #2 (`claude/actualizare-sigura`, 2026-12-14; JURNAL.md, aceeasi data)
a reparat actualizarea:

- K-LIVRARE-1, -2, -4, -5, -6, -7;
- K-PLATFORMA-1 si -2;
- partea `curl` din K-PLATFORMA (`.curlrc`, URL care incepe cu `-`,
  `http://`);
- din K-LIVRARE-3, jobul de build fara token si fara secrete.

Raman din livrare: datele
clientului din repo (K-LIVRARE-13, decizia lui Mihai).

Branch-ul `claude/zen-lamport-4q28r7` (2026-12-15):

- K-CLI-01, commit `def5f1f`: `core::aplica_blocuri_la` intoarce `None`
  cand n-are ce aduce; `editare --aplica N --la L` refuza cu GM-CLI-001,
  nimic salvat.
- K-CLI-02, commit `ae31b65`: textul din `--aplica` trece prin
  `verifica_text_final`; commit `c703ae7`: doar o diferenta se inlocuieste,
  pe un bloc identic se insereaza inaintea lui (`core::loc_al_randului`,
  aceeasi regula in `cli` si in editor; alegerea lui Mihai, JURNAL
  2026-12-15).

Branch-ul `claude/kamikaze-mare-deploy` (2026-12-15), toate MARE cerute:

- K-DEPLOY-3 `9036620`, K-DEPLOY-4 `b0c8a69`, K-DEPLOY-5 `aaa0d0a`,
  K-DEPLOY-2 `ebaaff8`, K-DEPLOY-1 `184aee5`, K-DEPLOY-10 `cf97f51`;
- K-CORE-1 `7098887`, K-CORE-3 `d1f57d5`, K-CORE-2 `b467014`;
- K-CLI-03 `c9f3caa`, K-CLI-04 `38564ca`;
- K-UI-1 `34b6a00`;
- K-LIVRARE-3 `17fb508` (actiunile prinse la SHA);
- MEDIU, aceeasi cauza: K-DEPLOY-7 `8ddf06a`, K-PLATFORMA-8 `399c844`,
  K-PLATFORMA-9 `2566c61`.

Nu mai e nicio gasire CRITIC sau MARE nereparata (in afara de
K-LIVRARE-13, decizia lui Mihai). Urmeaza cele MEDIU.

Branch-ul `claude/kamikaze-mediu-deploy` (2026-12-15), MEDIU din deploy:

- K-DEPLOY-6 `c6b1a50`, K-DEPLOY-9 `7cd15d0`, K-DEPLOY-8 `6fd428d`;
- K-DEPLOY-11 `72e4f07` (`deploy --plan --amprenta`, GM-MOD-021; alegerea
  lui Mihai);
- K-DEPLOY-13 `d0c4769` (avertisment pentru modulele semnate, din
  `sys.crypt_properties`; alegerea lui Mihai; neprobat pe SQL Server).

Toate gasirile MEDIU din deploy sunt reparate.

Branch-ul `claude/kamikaze-mediu-core` (2026-12-15), MEDIU din core:

- K-CORE-11 `14f51b6`, K-CORE-5 `bd8c32d`, K-CORE-6 `6d1e8f2`,
  K-CORE-7 `13aa4be`, K-CORE-4 `3749224`;
- K-CORE-8 `b2b54ca` (`--` se inchide si la CR singur; alegerea lui Mihai);
- K-CORE-10 `3cebf34` (plafon de pasi, blocul marcat intreg; alegerea lui
  Mihai);
- K-CORE-9 `92ac929` (Aplica pe un bloc mutat il scoate si din locul vechi).

Toate gasirile MEDIU din core sunt reparate.

Branch-ul `claude/kamikaze-mediu-platforma` (2026-12-15), MEDIU din platforma:

- K-PLATFORMA-3 `f281137` (`GMOTION_ACTUALIZARE_URL` doar https);
- K-PLATFORMA-11 `2f24545` (jurnalul cu `create_new`; rotatia poate inca
  sterge jurnalul activ al altei instante dupa 10 porniri, pe Linux);
- K-PLATFORMA-19 `5810ea8` (`GM-DB-018`);
- K-PLATFORMA-5: reparat deja de K-LIVRARE-7 (PR #2), cu test.

Toate gasirile MEDIU din platforma sunt reparate.

2026-12-15/16, restul gasirilor, in cinci PR-uri care se unesc in ordine
(fiecare branch il contine pe cel dinainte). Commit-ul fiecarei gasiri e
notat sub ea, in raportul zonei (`- Reparat: ...`):

- PR #13 `claude/kamikaze-livrare-rest`: K-LIVRARE-8..22 (fara -13; -15 si
  -18 erau deja reparate);
- PR #14 `claude/kamikaze-cli-rest`: K-CLI-05..17 (-09 deja reparat);
- PR #15 `claude/kamikaze-deploy-platforma-rest`: K-DEPLOY-12, -14, -15 si
  K-PLATFORMA-6, -7, -10, -12, -13, -15..18, -20..22, -24, -25 (-4 si -14
  deja acoperite);
- PR #16 `claude/kamikaze-ui-rest`: K-UI-2..16;
- PR #17 `claude/kamikaze-core-mic`: K-CORE-12..20.

Raman nereparate: K-LIVRARE-13 (decizia lui Mihai), K-PLATFORMA-23 (ora
locala / UTC, `zeroize`: decizie de produs), K-CLI-16 (supraliniar in
`seqmatch::blocuri`, motorul de paritate; masurat in release: 50.000 de
linii in 10 s), partea `>&-` din K-CLI-07 (Rust redeschide stdout inchis pe
`/dev/null`). Partial: K-CORE-19 (doar refuzul; comportamentul SSMS /
sqlcmd e de probat), K-CORE-20 (`aliniaza` ~1 s in release pe 100.000 de
linii).

## Teme care apar in mai multe zone (aceeasi cauza, raportata de mai multi agenti)

1. **Actualizarea automata nu e protejata**: K-LIVRARE-1, -3, -4, K-PLATFORMA-1, -2.
   - Orice push pe `claude/**` publica in `ultima`, fara poarta si fara PR.
   - Nu exista semnatura; SHA-ul vine din acelasi manifest ca exe-ul.
   - Data commit-ului decide „mai nou", deci un commit cu data in viitor blocheaza actualizarile, iar unul vechi cu data falsa produce un downgrade.
   - Actualizarea poate ramane pe jumatate: UI nou, CLI vechi.
2. **Scrieri neatomice si nume temporare fixe**: K-CLI-03/04, K-PLATFORMA (instantaneu, jurnal, pune_deoparte), revizuire in paralel.
3. **O sesiune ilizibila e suprascrisa tacut**: K-DEPLOY-10 si K-PLATFORMA-9. E aceeasi cauza, iar auditul din 2026-11-23 a reparat doar cli.
4. **Garzile deploy-ului au gauri**:
   - `/*` neinchis inghite restul scriptului (K-DEPLOY-3);
   - comenzile sqlcmd `:!!` / `$(...)` trec (K-DEPLOY-4);
   - GM-MOD-014 se ocoleste (K-DEPLOY-5);
   - textul final din `editare` nu trece prin `verifica_text_final` (K-CLI-02).
5. **Previzualizarea scriptului (`script::analizeaza`) nu vede comenzi distructive**: dupa `SET ... ON`, baza din numele pe 3 parti, `GO` cu CR, SQL dinamic, `DROP DATABASE` (K-CORE-1..3 si urmatoarele).

## CRITIC

- **K-CLI-01**: `editare --aplica` pe o diferenta care exista doar in modificata salveaza textul gresit cu iesire 0. Deploy-ul scoate apoi obiectul fara niciun semn.
- **K-LIVRARE-1**: orice push pe `claude/**` ajunge direct la aplicatiile instalate.

## Decizii care tin de Mihai

- **K-LIVRARE-13**: repo-ul public contine numele instantei SQL interne, numele bazelor clientului si proceduri de productie cu autorii lor in `rust/core/tests/date/*.sql`. Raman in istoricul git.
- Actualizarea are nevoie de un release public. Daca repo-ul devine privat, release-ul trebuie mutat altundeva.

## Incidente in timpul auditului

- `/dev/null` si `/dev/full` au fost inlocuite cateva secunde de proba K-CLI; au fost refacute si verificate.
- `--sursa /dev/zero` a declansat OOM killer-ul.
- Discul s-a umplut; am sters `target/debug/incremental` vechi (cache).
- Nu a ramas niciun fisier temporar in repo (`git status` curat).
