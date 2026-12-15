# gmotion-cli

<!-- api-hash: b6004db9daa65208 -->

## Rol

Binarul `gmotion`: tot ce face aplicatia, fara interfata grafica. Exista
**inaintea** interfetei, si ramane dupa ea ca mod de depanare permanent.

Doua lucruri trebuie sa ramana adevarate:

1. **tot ce face aplicatia se poate actiona de aici** — altfel un bug in spatele
   unui buton nu poate fi depanat decat pe masina utilizatorului;
2. **fiecare comanda care citeste obiecte merge si cu `--sursa <instantaneu>`**,
   nu doar cu `--server`. Daca apare una care cere server, asta e bug-ul.

## Nu face

- **Nu compara si nu genereaza nimic singur.** Toata logica e in
  `gmotion-modul-diff-obiecte`. CLI-ul e argumente, iesire si coduri de eroare.
- **Nu accepta parola ca argument.** Vezi invarianta 2.
- **Nu scrie nimic pe iesirea standard in afara de rezultat**, cand e `--json`.

## API public

Binarul `gmotion` n-are API de biblioteca: interfata lui publica sunt
comenzile de mai jos, cu argumentele si codurile lor de iesire.

### Comenzi

| Comanda | Ce face |
|---|---|
| `diagnostic` | ce vede GMotion: versiune (cu commit-ul si data la un binar publicat), cai, configurare, ce e disponibil. Prima comanda cand ceva nu merge |
| `actualizare` | ce ruleaza fata de ce e publicat in release-ul `ultima` (`--verifica` nu schimba nimic); fara `--verifica` descarca, verifica si inlocuieste executabilele din directorul programului (sau `--director`). Un binar local sau mai nou decat cel publicat se inlocuieste doar cu `--forteaza`. Sursa: `GMOTION_ACTUALIZARE_URL` (si `file://`), altfel GitHub. Totul e in `platforma::actualizare` |
| `servere` | descoperire prin SQL Browser (UDP 1434) |
| `baze` | bazele disponibile |
| `testeaza` | testul de conexiune, ca butonul din fereastra: editia, versiunea, de cand merge, cate baze; doar pe server |
| `instantaneu` | obiectele brute intr-un fisier, pentru reluare offline; si evenimentele DDL CharismaERP (cine a scris ultima oara fiecare obiect) |
| `compara` | lista de diferente (`--detalii`: in ce difera fiecare obiect, cate linii se misca, coloana `SCHIMBAT` — cat la suta din obiect e atins, ponderat pe marimea blocurilor — si `NOTE`: blocuri mutate, segmente imperecheate pozitional, instructiuni retezate) |
| `compara-texte` | compararea a doua fisiere cu cod (`--before` / `--after`), fara server si fara instantaneu: acelasi drum pe care intra panoul de comparare offline din fereastra (`modul::compara_texte`). Accepta `--detalii` si `--json`, ca `compara`; fisierele se citesc cu `db::citeste_text` (UTF-8 sau UTF-16 cu BOM, ca la instantaneu). O parte poate fi si un instantaneu: `--before fisier.json --before-obiect BAZA:schema.nume`; fara obiect, mesajul listeaza ce are inauntru |
| `analizeaza-script` | ce ar face un script de deploy (`--script X.sql`) pe o baza (`--baza B`, de pe server sau din `--sursa`): pentru fiecare obiect atins, comenzile din script, linia, starea (nou / identic / modificat cu scor / de sters / alta schimbare / alta baza / stergere fara efect / necomparat), comenzile care ar cadea si ce nu se poate urmari (`:r`, `$(...)`). `--json`. Logica e `modul::analizeaza_script` (etapa 36) |
| `revizuire` | ce s-a marcat ca revizuit sau omis (`--omite`); bifa cade cand obiectul s-a schimbat; note (`--nota X --text T`, text gol = sterge); `--goleste` sterge doar bifele (textele finale, notele si marcajele de deploy raman) |
| `impact` | impactul estimat al deploy-ului fiecarui obiect care difera; cu `--obiect`, si cine il foloseste |
| `editare` | textul final al unui obiect: diferentele numerotate, `--aplica 1,3`, `--aplica-toate`, `--reset`, `--la N` (lasa diferenta pe linia N, ca tragerea), `--din-fisier` (scris de mana; un text care n-ar trece de deploy se refuza pe loc), `--arata-final` (textul final pe iesirea standard); aceeasi sesiune si acelasi `uneste_cursor` (din configurare) ca fereastra |
| `diferente` | diff-ul unui singur obiect, linie cu linie |
| `plan` | ce intra in deploy, cu amprentele de acum, intr-un `.json` |
| `deploy` | scripturile, cu codul din referinta (sau textul final din editor, daca e valabil; fara cele omise), si revenirea in `revenire/`. Cu `--plan`, cere `--amprenta` (cea aratata de `plan`; alt plan: `GM-MOD-021`), apoi verifica ca baza n-a mai fost atinsa (`GM-MOD-012`) |
| `export` | CSV pentru Excel |

Argumente comune: `--server`/`--port`/`--certificat` sau `--sursa`,
`--utilizator`, `--parola-fisier`/`--parola-stdin`, `--json`.
`--certificat`: `nevalidat` (implicit, ca in v3.4), `sistem`, sau calea unei
autoritati de certificare.

## Invariante

1. **Esecul da cod de iesire nenul, si mesajul merge la iesirea de erori.**
   Altfel o rulare programata ar raporta succes. Codul original
   (`GM-DB-001`, ...) se pastreaza in mesaj.
2. **Parola nu se da ca argument de linie de comanda.** Ar ajunge in istoricul
   shell-ului si ar fi vizibila in lista de procese pentru orice utilizator de
   pe masina. Caile acceptate: `GMOTION_PAROLA`, `--parola-fisier`,
   `--parola-stdin`. Exista un test care cade daca cineva adauga `--parola`.
3. **Pe `--json`, la iesirea standard iese numai JSON.** Jurnalul si progresul
   merg la erori. In mod text, progresul merge la iesirea standard.
4. **Cerintele modulului se verifica inainte de a citi ceva** — altfel s-ar citi
   degeaba, posibil minute.
5. **O sesiune care exista dar nu se poate citi opreste `deploy`, `plan` si
   `export`.** Fara ea, omisele ar ajunge in deploy si textele finale s-ar
   pierde fara semn (B1, audit 2026-11-22). Lipsa sesiunii nu e eroare.
6. **Autentificarea se rezolva o singura data pe rulare** (`ArgumenteAuth::
   rezolva`): sursa se deschide de mai multe ori, iar `--parola-stdin` se
   poate citi o singura data (B3).
7. **Marcajul de timp se da catre modul, nu se citeste din ceas acolo**, ca
   generatorul de deploy sa ramana testabil.
8. **Un instantaneu retine doar numele serverului** (`SRV\INST` sau
   `SRV,PORT`, din `ArgumenteSursa::eticheta_server`), nu descrierea pentru
   jurnal. Instantaneele ajung in repo ca fixture; o data a ajuns acolo
   lungimea parolei pe calea asta.
9. **Cheia sesiunii e perechea (sursa, referinta)**, iar identitatea sursei
   vine din sursa deschisa (`ArgumenteSursa::identitate` ->
   `SursaObiecte::identitate`), nu ghicita din argumente: pentru un
   instantaneu e serverul declarat in fisier, nu calea lui (F-B4).

## Erori tipice

| Simptom | Cauza | Unde caut |
|---|---|---|
| `GM-CLI-001` | argumente lipsa sau care nu merg impreuna („da ori --server, ori --sursa", `--la` fara o singura diferenta); si erorile lui clap (argument necunoscut, lipsa, valoare gresita), cu textul lui clap in engleza si codul de iesire 2 (`argumente_gresite`, K-CLI-12) | `src/main.rs`, `src/sursa.rs` |
| `GM-CLI-002` | parola: lipsa (`GMOTION_PAROLA` nesetata), goala, fisier sau intrare standard ilizibile | `src/acreditari.rs` |
| `GM-PLAT-012..015` | `actualizare`: descarcare, manifest, exe altul decat cel publicat, inlocuire | `rust/platforma/CRATE.md` |
| `GM-CLI-003` | un fisier de intrare (text final, plan) nu se citeste | `src/comenzi.rs` |
| `GM-CLI-004` | planul nu e JSON valid sau e facut cu alt martor | `src/comenzi.rs`, `deploy` |
| `GM-CLI-005` | un nume (baza, obiect, `--doar`) nu e in comparare; mesajul listeaza ce exista | `src/comenzi.rs` |
| `GM-CLI-006` | nimic de facut (nicio baza, nimic de exportat) | `src/comenzi.rs` |
| `GM-CLI-007` | un fisier de iesire nu se scrie | `src/comenzi.rs` |
| `GM-CLI-008` | martorul nu s-a putut citi | `src/comenzi.rs` |
| `GM-CLI-009` | scriptul dat la `analizeaza-script` nu creeaza, nu modifica si nu sterge niciun obiect | `src/comenzi.rs` |
| `GM-CLI-010` | fisierul de iesire (`-o`) e chiar instantaneul de intrare | `src/comenzi.rs` (`nu_e_intrarea`) |
| `GM-CLI-011` | rezultatul nu s-a putut scrie pe iesirea standard (disc plin la redirectare); comanda a mers, dar ce a scris s-a pierdut (K-CLI-07) | `src/afisare.rs` (`esec_iesire`), `src/main.rs` |
| `GM-DB-007` | instantaneul nu se citeste | `gmotion-db`, `src/fixture.rs` |
| `--json` da iesire neparsabila | ceva scrie la iesirea standard in afara de JSON | `src/afisare.rs`, `platforma/src/jurnal.rs` |
| `GM-MOD-002` | tot ce e marcat exista doar in baza comparata | `gmotion-modul-diff-obiecte` |

### Capcane (mutate din `STARE.md` pe 2026-12-14, ca atare)

- **`paritate.py` ruleaza binarul pe care i-l dai, nu sursa.** Dupa o
  modificare in Rust, reconstruieste inainte de a citi raportul — altfel
  masori binarul vechi. (Poarta il reconstruieste singura.)

## Testare

```
cd rust && cargo test -p gmotion-cli       # 61 teste
```

`tests/cli.rs` ruleaza **binarul adevarat**, nu functii interne, si acopera
anume lucrurile pe care o proba manuala le-ar rata la urmatoarea regresie:
`--json` curat, coduri de iesire nenule, `--parola` inexistent, `--server` si
`--sursa` incompatibile, cele patru moduri de impartire a deploy-ului, si
fluxul complet instantaneu -> comparare -> diff -> deploy -> CSV.

**Nu acopera:** conectarea la un SQL Server real si descoperirea in retea. Vezi
`etape/02-db.md`.

## Depanare

```
gmotion diagnostic
GMOTION_JURNAL=gmotion::cli=debug,gmotion::db=debug gmotion compara --sursa f.json --referinta R
gmotion compara --sursa f.json --referinta R --json | python3 -m json.tool
```

Pentru un bug de pe o baza reala:

```
gmotion instantaneu --server SRV01 --baze A,B -o bug.json --nota "ce se vede gresit"
gmotion compara --sursa bug.json --referinta A
```
