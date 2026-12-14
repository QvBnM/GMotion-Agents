# Erori si jurnal

Cand adaugi o eroare, un cod de eroare sau un mesaj de jurnal.

## Din sectiunea 6 (Cod)

- Erori cu `thiserror`, fiecare cu **cod stabil** (`GM-DB-003`). Codul apare si
  in jurnal si in mesajul catre utilizator. Un cod nu se refoloseste si nu se
  renumeroteaza; vezi `JURNAL.md`.
- Jurnal cu `tracing`, o tinta per crate (`gmotion::db`, `gmotion::core`), ca sa
  se poata filtra la depanare.
