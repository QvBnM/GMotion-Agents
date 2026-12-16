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
  compileaza, semneaza si publica in release-ul `ultima`. Pe un PR,
  `ultima-versiune.yml` doar testeaza si compileaza pe Windows (check-ul
  `windows`). Un push pe `claude/**` nu publica nimic.
- **Echipa de PR-uri** (`.github/workflows/echipa.yml`, JURNAL 2026-12-16):
  dupa CI, un tester proba PR-ul pe SQL Server si un manager il revizuieste;
  un PR verde se uneste si se publica singur. Mihai aproba la final, pe
  forma finala: ce ar fi decis el sta sub `## Decizii de confirmat`, cu
  varianta aleasa; managerul le judeca si le strange in issue-ul „Decizii
  pentru revizuirea finala". Probele pe SQL Server se scriu sub „De probat"
  (le face testerul); o proba care se repeta intra in `unelte/proba-sql.sh`.
