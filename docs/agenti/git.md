# Git

Cand faci un commit, un branch sau un push.

## 8. Commit-uri

- Mici, un singur subiect. Mesaj in romana: **ce** se schimba si **de ce**.
- Prima linie sub 72 de caractere, la imperativ sau substantival, fara punct.
- Nu amesteca mutari de fisiere cu schimbari de logica. Mutarea e un commit,
  logica e altul — altfel diff-ul e ilizibil si nu se poate verifica nimic.
- Branch de lucru: `claude/<nume>`. Nu se impinge pe alt branch fara cerere
  explicita.
- **`main` e oglinda varfului, nu un branch de lucru.** La fiecare push pe
  `claude/**`, `.github/workflows/main-la-zi.yml` il muta pe commit-ul impins
  daca acela e mai nou (`JURNAL.md`, 2026-12-07). Deci: nu se commiteaza pe
  `main` (se pierde la urmatoarea sincronizare), nu se porneste lucrul de pe
  `main`, si `unelte/ultima-versiune` il sare cand alege ultima versiune.
