# Verificare

Cand spui ca ceva merge sau e gata, adaugi o verificare in poarta, sau ceva nu merge pe o masina pe care n-o ai.

## Din sectiunea 1 (Poarta)

Ruleaza: format, clippy fara avertismente, toate testele, conformitatea cu
motorul de referinta, directia dependentelor, sincronizarea `CRATE.md`.

## Din sectiunea 6 (Cod)

- **Un binar se probeaza rulandu-l.** Compilarea si testele de unitate nu spun
  nimic despre ce ajunge pe iesirea standard, pe cea de erori, sau in codul de
  iesire. `--json` a fost rupt o data exact asa.

## Din sectiunea 10 (Ce inseamna „gata")

Si pentru verificari: **o verificare care n-a fost vazuta cazand nu e o
verificare.** Cand adaugi una in poarta, incalc-o deliberat o data si uita-te
daca poarta se face rosie.

## 9. Cand ceva nu merge pe o masina pe care nu o am

Mediul meu e Linux, fara SQL Server si fara fereastra. Deci:

- Bug-ul se transforma in fixture. `gmotion instantaneu` scrie obiectele brute
  intr-un `.json`; aceluia se da drumul prin `gmotion compara --sursa fisier`
  si devine test de regresie. Un bug raportat fara instantaneu e un bug pe care
  nu-l pot reproduce.
- Cand cer o rulare pe Windows, dau comanda exacta si spun ce iesire imi
  trebuie. Nu cer „incearca si spune-mi".
