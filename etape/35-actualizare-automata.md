# Etapa 35 — Actualizarea automata: exe-ul gata facut si butonul care il aduce

**Stare:** INCHEIATA
**Branch:** claude/clever-cerf-hjk2qh (adus la zi cu `claude/admiring-mccarthy-o6s86e`)
**Deschisa:** 2026-12-05 · **Incheiata:** 2026-12-06

## Scop

Mihai ia ultima versiune fara git, fara Rust si fara sa ceara comenzi:
GitHub compileaza `gmotion-ui.exe` si `gmotion.exe` la fiecare versiune noua
si le pune la un link fix, iar aplicatia afla singura ca exista o versiune
noua, o descarca, se inlocuieste si reporneste. Azi singura cale e
compilarea din sursa pe masina lui.

Decizia (varianta, costul, unde apare anuntul): `JURNAL.md`, 2026-12-04.

## Criterii de terminare

- [x] **Workflow** `.github/workflows/ultima-versiune.yml`: la push pe
      `main` sau `claude/**` compileaza pe Windows (release, `crt-static`, ca
      sa nu ceara Visual C++ Redistributable) si publica in release-ul
      `ultima`: `gmotion-ui.exe`, `gmotion.exe`, `versiune.json` (commit,
      branch, data commit-ului, marimea si SHA-256 ale fiecarui exe). Un
      push pe un branch mai vechi decat ce e publicat **nu** inlocuieste
      versiunea publicata (aceeasi regula ca `unelte/ultima-versiune`).
- [x] **Rularea vazuta verde pe GitHub**, si `versiune.json` din release
      descarcat si citit de `gmotion actualizare --verifica` din container.
- [x] `platforma::actualizare`: citeste manifestul, compara cu commit-ul
      cu care a fost compilat binarul (`GMOTION_COMMIT`, pus de workflow),
      descarca, verifica marimea si SHA-256, inlocuieste exe-ul care ruleaza
      (redenumire, cu revenire daca pasul al doilea cade) si curata ce a
      ramas de la actualizarea trecuta. Teste pe fiecare ramura, fara retea.
- [x] Erori cu cod nou `GM-PLAT-*`, inregistrate in `JURNAL.md` si
      `rust/platforma/CRATE.md`.
- [x] `cli`: `gmotion actualizare --verifica` si `gmotion actualizare`,
      probate **pe binarul adevarat** cu o sursa locala
      (`GMOTION_ACTUALIZARE_URL=file://...`): versiune noua, aceeasi
      versiune, manifest stricat, exe cu SHA gresit (nu se inlocuieste
      nimic).
- [ ] Fereastra: verificarea porneste singura la pornire, pe alt fir, si nu
      intarzie intrarea. Daca exista versiune noua, **jos in bara laterala**,
      langa tema si limba, apare un buton discret care actualizeaza (vizibil
      doar atunci); acelasi lucru in Despre, unde se poate si cauta de mana.
      Dupa actualizare aplicatia reporneste singura. Fara retea sau fara
      GitHub: nimic in bara, motivul in jurnal si in Despre.
- [x] Textele noi trec prin `fereastra::texte`, in romana si engleza; fara
      diacritice.
- [ ] **Captura barii cu butonul**, in ambele teme, langa captura barii
      din `cercetare/machete/zone/aplicatie/`, si „da"-ul lui Mihai
      (abaterea de la macheta a fost ceruta inainte si aprobata: in meniu pe
      2026-12-04, mutata in bara pe 2026-12-05, cand meniul a disparut).
- [ ] Proba pe Windows a lui Mihai, in `STARE.md` (nu tine etapa deschisa):
      descarca `gmotion-ui.exe` de la link, il porneste, iar la versiunea
      urmatoare aplicatia se actualizeaza singura.
- [ ] poarta verde: `unelte/verifica.sh` (inclusiv windows-msvc)
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat

## Pasi

1. `platforma::actualizare` cu teste.
2. `gmotion actualizare` in `cli`, probat pe binar.
3. Workflow-ul; push; rularea urmarita pana la verde.
4. Fereastra: globalul `Actualizare`, Despre, butonul din bara, repornirea.
5. Documentele, poarta, push.

## Jurnal de lucru

- **2026-12-04** Criteriile scrise; etapa NEPORNITA. Etapa 34 ramane
  ACTIVA pana spune Mihai ca a terminat meniul principal. Inceput
  `platforma::actualizare` (necommis, in lucru).

- **2026-12-05** Etapa pornita: Mihai a inchis etapa 34. Meniul nu mai
  exista (bara laterala cu zone), deci anuntul trece jos in bara (Mihai).

- **2026-12-05** `gmotion actualizare` (probat pe binar: release fals prin
  `file://`, si un binar compilat cu `GMOTION_COMMIT` vechi, care a gasit si
  a pus versiunea noua). Workflow-ul: prima rulare verde (~20 min),
  release-ul `ultima` are `gmotion-ui.exe` (20,7 MB), `gmotion.exe`,
  `versiune.json`; exe-ul descarcat de la link are SHA-ul din manifest, iar
  `gmotion actualizare --verifica` din container citeste release-ul real.
  Fereastra: globalul `Actualizare`, butonul din josul barii, Despre,
  repornirea dupa inchiderea obisnuita. Capturile in
  `cercetare/machete/zone/aplicatie/bara-*-actualizare*.png`.
  **Neprobat aici:** clicul real, descarcarea si repornirea in fereastra
  (fara ecran); asta e proba lui Mihai.

- **2026-12-06** Verificarea release-ului: ambele exe au marimea si SHA-ul
  din manifest, au commit-ul si data compilate in ele, runtime-ul C e legat
  static (nu importa `vcruntime140.dll`). Gasit: `gmotion-ui.exe` era
  aplicatie de consola, deci la dublu clic deschidea si o consola neagra.
  Reparat (`JURNAL.md` 2026-12-06).

- **2026-12-06** Inchisa la cererea lui Mihai, ca sa se deschida etapa 36
  (analiza scriptului de deploy). Raman neverificate, mutate in `STARE.md`:
  clicul real pe butonul din bara si repornirea (proba pe Windows) si
  „da"-ul pe captura barii. Criteriile nebifate raman nebifate.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-05, etapa 35 — actualizarea automata (inchisa 2026-12-06). Codul e gata; ramane
proba ta pe Windows si „da"-ul pe captura barii.**

Exe-ul se compileaza pe GitHub la fiecare push (`.github/workflows/
ultima-versiune.yml`, ~20 min) si sta mereu la acelasi link. Release-ul
`ultima` exista deja (commit `1d4ce75`); urmatorul push il inlocuieste cu
versiunea care are si butonul din bara.

**Ce astept de la tine:**

1. Dupa ce se termina build-ul acestui push (pagina Actions pe GitHub,
   „ultima-versiune" verde), descarca o data, cu browserul:
   `https://github.com/QvBnM/GMotion-rust/releases/download/ultima/gmotion-ui.exe`
   intr-un folder al tau (nu `Program Files`) si porneste-l. Ajutor (F1) ->
   Despre trebuie sa scrie `Versiunea: 0.1.0 <commit> (<data>)` si
   „Rulezi ultima versiune publicata."
2. La urmatorul meu push, dupa build, porneste-l din nou: jos in bara apare
   „Versiune noua". Clic: se descarca, se inchide si porneste singur pe
   versiunea noua. Daca nu, trimite-mi jurnalul (Despre arata calea) si
   cauta in el `gmotion::platforma` si `actualizare`.
3. „Da" pe captura barii cu butonul:
   `cercetare/machete/zone/aplicatie/bara-lata-actualizare-1440x900.png`
   (si `-stransa-`, si `-luminos`).

**Capcane:** curl din Windows nu ia proxy-ul din setarile Windows; daca
reteaua firmei cere proxy, Despre arata `GM-PLAT-012` cu mesajul lui curl
(atunci se trece pe WinHTTP, `JURNAL.md` 2026-12-04). Un exe pornit din
`unelte\porneste.bat` (compilat local) nu anunta niciodata versiune noua:
nu stie din ce commit e. `GMOTION_FARA_ACTUALIZARE=1` opreste verificarea.

## Ce a iesit altfel decat planul

- Etapa s-a inchis inainte de proba pe Windows: codul si release-ul sunt
  facute, dar clicul real, descarcarea din fereastra si repornirea n-au
  fost vazute de nimeni. Sunt in `STARE.md`, nu aici, ca sa nu se piarda.
- `gmotion-ui.exe` iesea aplicatie de consola; s-a vazut abia la
  verificarea exe-ului descarcat, nu la compilare.
