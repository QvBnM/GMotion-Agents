# Git

Cand faci un commit, un branch sau un push.

## 8. Commit-uri

- Mici, un singur subiect. Mesaj in romana: **ce** se schimba si **de ce**.
- Prima linie sub 72 de caractere, la imperativ sau substantival, fara punct.
- Nu amesteca mutari de fisiere cu schimbari de logica. Mutarea e un commit,
  logica e altul — altfel diff-ul e ilizibil si nu se poate verifica nimic.
- Branch de lucru: `claude/<nume>`. Nu se impinge pe alt branch fara cerere
  explicita.
- **`main` e protejat: intra pe el doar un PR.** Fara push direct, fara
  `--force` (`JURNAL.md`, 2026-12-14). Lucrul porneste de pe `main` intr-un
  branch `claude/<nume>`, care se impinge si se deschide ca PR spre `main`.
  PR-ul se uneste cu „Create a merge commit", nu cu squash: asa branch-ul
  unit ramane stramos al lui `main`, si `unelte/ultima-versiune` nu-l mai
  vede ca lucru paralel.
- **Doar `main` ajunge la utilizatori.** Un merge pe `main` testeaza,
  compileaza, semneaza si publica un release al versiunii. Pe un PR,
  `ultima-versiune.yml` doar testeaza si compileaza pe Windows (check-ul
  `windows`). Un push pe `claude/**` nu publica nimic.
- **Echipa de PR-uri** (`.github/workflows/echipa.yml`, JURNAL 2026-12-16):
  dupa CI, un tester proba PR-ul pe SQL Server si un manager il revizuieste;
  un PR verde se uneste si se publica singur. Mihai aproba la final, pe
  forma finala: ce ar fi decis el sta sub `## Decizii de confirmat`, cu
  varianta aleasa; managerul le judeca si le strange in issue-ul „Decizii
  pentru revizuirea finala". Probele pe SQL Server se scriu sub „De probat"
  (le face testerul); o proba care se repeta intra in `unelte/proba-sql.sh`.

## 8b. Release-uri si asset-uri

Regula, de la 2026-12-17 (Mihai: „sa nu mai fie toate asset-urile la
gramada"; `JURNAL.md`):

- **Un release pe versiune**, tag `v<versiune>` — numarul de build cu punct:
  478 -> `v4.78`, titlul „GMotion 4.78". Formatarea sta intr-un singur loc,
  `unelte/note-release.py` (`--doar-versiune`), ca sa nu se scrie in doua
  feluri. Manifestul si comparatia raman pe intregul `numar`.
- **Patru asset-uri, nume fixe, nimic altceva:** `gmotion-ui.exe`,
  `gmotion.exe`, `versiune.json`, `versiune.json.sig`. Fara nume cu numar in
  ele (`gmotion-478.exe`): URL-ul e deja unic pe release. Arhivele de cod le
  adauga GitHub singur si nu se pot scoate.
- **Un asset nou nu se adauga fara linia lui aici** — si atunci se adauga si
  in lista pe care pasul de publicare o pastreaza in puntea `ultima`; ce nu e
  in lista, pasul sterge.
- **Release-ul se naste ciorna, cu tot in el, si se publica dintr-o bucata.**
  Nu se urca nimic intr-un release deja publicat: asa nicio aplicatie nu
  vede manifest nou cu exe lipsa (K-LIVRARE-21).
- **`ultima` e doar punte** pentru aplicatiile de pana la 4.78, care au
  compilat in ele `releases/download/ultima/`. Aceleasi patru fisiere,
  rescrise la fiecare publicare, fara „Latest". Se sterge cand nu mai e
  nicio instalare veche — si atunci se scoate si pasul din workflow.
- Linkul pentru oameni si pentru aplicatiile de la 4.79 incolo:
  `releases/latest/download/gmotion-ui.exe`.
