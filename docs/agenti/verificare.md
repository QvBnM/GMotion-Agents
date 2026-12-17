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

## Carligele din `.claude/settings.json`

Doua reguli din `AGENTS.md` se respectau pana acum din memorie, iar memoria
unei sesiuni porneste de la zero. Acum le impune mediul:

- **`SessionStart` -> `unelte/carlig-pornire.sh`** ruleaza pasii 0 si 4 din
  sectiunea 0 (`ultima-versiune.sh` si `harta-cod.py`) si tipareste doar
  verdictul. Nu inlocuieste pasii 2, 3 si 5 (`STARE.md`, etapa activa, poarta):
  pe acelea le spune la sfarsit, ca sa nu fie sarite.
- **`PreToolUse` pe `Read` -> `unelte/carlig-citire.py`** blocheaza citirea unui
  fisier intreg peste 600 de linii, a fisierelor binare, a directoarelor
  generate si a lockfile-urilor. O citire pe interval (`offset`/`limit`, adica
  `sed -n 'A,Bp'`) trece intotdeauna — ea e exact ce cere regula „cauti in
  harta, apoi citesti doar intervalul". Pragul lasa intregi documentele citite
  la pornire: cel mai lung dintre ele are 207 de linii.

Un carlig nu e poarta: nu da verde si nu da rosu, doar opreste o greseala
inainte s-o faci. Si lui i se aplica regula de la sectiunea 10 — cand il
schimbi, il incalci o data dinadins si te uiti daca chiar blocheaza:

```
printf '{"tool_input":{"file_path":"HARTA-COD.md"}}' | python3 -I unelte/carlig-citire.py; echo $?
```

`permissions` din acelasi fisier taie intrebarile de permisiune pe comenzile
care doar citesc (poarta, `git status`, `cargo`) si le cere explicit pe cele
care ating `mostenire/` sau fixture-ul de referinta (regula 2).

## `unelte/api-hash.sh`, nereparat

Sterge tot ce e intre un `/*` si urmatorul `*/` — si cand `/*` e intr-un sir
sau intr-un comentariu `///`. API-ul de dupa nu mai intra in hash, deci nu
scrie `/*` in documentatia unui element public. Scoate doar elementele marcate
`#[cfg(test)]`, deci un `pub` din `mod teste` nu cere hash nou.
