# Etapa 40 — Modulul `upgrade`: ecranul din fereastra

**Stare:** AMANATA

**Scoasa pe 2026-12-07:** Upgrade CORE a iesit din cod (Mihai: se va face
diferit). Fisierul ramane ca istorie; nu se reporneste de aici.

**Amanata:** 2026-12-07 — asteapta doua raspunsuri de la Mihai (coloana
„Clasa" in lista, si pachetul din dialog sau din banda) si „da"-ul pe
perechile captura-macheta; intre timp lucrul s-a mutat pe etapa 41 (lista de
probleme din review). Se reporneste cand vin raspunsurile: ramane de facut
dialogul pachetului si testul „acelasi pachet din `app` si din `cli`".
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-12-06 · **Incheiata:** —

## Scop

Upgrade-ul se face din fereastra, nu doar din `cli`: zona „Upgrade" din bara
laterala, cu MARTOR ca Before si UPGRADE ca After pe acelasi server, Compara,
apoi lista modulului 1 restransa la personalizarile atinse de upgrade, cu o
banda care spune clasele si verificarile, si pachetul pentru productie scris
din fereastra. Merge-ul ramane editorul existent (un singur editor).

## Criterii de terminare

- [x] macheta in `cercetare/machete/etapa-40/` (HTML + PNG la 1440x900):
      conectarea in modul Upgrade, lista cu banda, dialogul pachetului;
      aceleasi componente ca Kit SQL (etapa 36), in tema existenta.
- [x] zona `upgrade` in bara (modul inregistrat in `app`), texte in ambele
      limbi, cu explicatie; Before = MARTOR si After = UPGRADE alese din
      bazele aceluiasi server, cu sfaturile de hover ale rolurilor.
- [ ] Compara in modul Upgrade: aceeasi rulare ca in `cli` (analiza din
      modulul `upgrade`, compararea din modulul 1), pe fir, cu progres;
      lista contine doar obiectele cu clasa care cere lucru (conflictele
      intai), fiecare cu clasa vizibila; schimbarea de mod nu amesteca
      rezultatele (ca la Kit SQL).
- [x] banda: numaratoarea pe clase, verificarile cazute pe UPGRADE (daca
      sursa are starea bazei), cate conflicte au text final; se reafiseaza la
      o comparare noua (in Kit SQL banda ascunsa ramanea ascunsa).
- [ ] „Pachet": numele bazei de productie, gazda licentei (precompletata din
      UPGRADE), directorul scripturilor clientului; scrie acelasi pachet ca
      `gmotion upgrade pachet` (o singura functie, apelata din amandoua) si
      spune unde, cate refacute / nerefacute.
- [ ] teste: modelul (lista restransa, banda, mod), pachetul din `app`
      identic octet cu octet cu cel din `cli` pe acelasi instantaneu, ignorand
      momentul.
- [ ] capturi la 1440x900 langa macheta, in `cercetare/machete/etapa-40/capturi/`,
      si „da"-ul lui Mihai pe fiecare pereche (CLAUDE.md §10).
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. macheta (dupa Kit SQL: `cercetare/machete/etapa-36/`);
2. scrierea pachetului mutata din `cli` intr-un loc chemat si de `app`;
3. zona, conectarea, compararea, lista restransa, banda;
4. dialogul pachetului;
5. capturile, cu exemplul de captura ca la Kit SQL.

## Jurnal de lucru

- **2026-12-06** Deschisa dupa etapa 39, criteriile scrise inainte de cod.
  Harta Kit SQL (de unde se copiaza modul): zona in `app/src/meniu.rs`,
  `Conectare::kit` recalculat in `deseneaza`, `pornire::compara_script`,
  banda `Stare::banda_script` -> `incarca_banda_script`.

- **2026-12-06** Macheta (`p1`-`p3`). Facut, fara „da"-ul pe macheta (Mihai
  fara acces): zona Upgrade CORE (modulul inregistrat), conectarea cu antetul
  si butonul ei si o singura baza After, compararea `pornire::compara_upgrade`
  (toate randurile, aceeasi sesiune, plus analiza, evenimentele si
  verificarile UPGRADE), lista restransa (`Lista::restrange_la`), banda
  (`Stare::banda_upgrade`), banda ascunsa reafisata la compararea urmatoare,
  exemplul `captura_upgrade` si capturile. Gasit pe drum: analiza compara
  textele fara comentarii / hinturi, iar lista cu ele; aliniat (o singura
  regula). Ramase: dialogul pachetului si coloana clasei (decizii in
  `cercetare/machete/etapa-40/README.md`), textele verificarilor in engleza.
- **2026-12-07** Verificarile in limba ferestrei (`verifica_in`); starea
  UPGRADE se tine in `RezultatUpgrade`, verificarile se fac la afisare, ca
  schimbarea limbii sa le traduca. Capturile refacute.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-07 — Upgrade CORE scos** (Mihai: „nu o sa fie asa, se va face
diferit"). Au iesit din cod: crate-ul `rust/module/upgrade`, comenzile
`gmotion upgrade *`, zona si ecranul din fereastra, textele lor. Raman, ca
date brute pentru abordarea viitoare, citirile din `db`: `evenimente_ddl` si
`stare_upgrade`, scrise mai departe de `gmotion instantaneu`. Ce a fost e in
istoria git si in `etape/37..40`.

## Ce a iesit altfel decat planul
