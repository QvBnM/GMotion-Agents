# Reguli de lucru pe GMotion

Acest fisier e contractul. Daca o regula de aici intra in conflict cu o idee
care pare mai buna pe moment, regula castiga; ideea se discuta si, daca e
corecta, se schimba regula aici, in acelasi commit.

Fiecare document raspunde la o singura intrebare, ca sa nu se dubleze:

| Intrebare | Unde |
|---|---|
| Unde suntem acum, ce urmeaza, ce e blocat | `STARE.md` |
| Ce ne-am propus la etapa asta si cand e gata | `etape/NN-nume.md` |
| De ce am decis ce am decis | `JURNAL.md` |
| Ce s-a facut, exact | `git log` — **nu se dubleaza in fisiere** |
| Harta crate-urilor, directia dependentelor | `ARHITECTURA.md` |
| Simptom -> fisierul vinovat | `HARTA.md` |
| Unde e o functie / componenta, la ce linie | `HARTA-COD.md` (generat, nu e in git) |
| Contractul unui crate | `<crate>/CRATE.md` |

---

## 0. Pornire si incheiere de sesiune

Sesiunea porneste de la zero, si de pe alt cont: starea e in repo, nu in
memoria ei. De ce fiecare pas, si ce a costat sarirea lui:
`docs/agenti/sesiune.md`.

**La pornire, in ordinea asta:**

0. `unelte/ultima-versiune.sh` (pe Windows `.ps1`) — daca nu esti pe ultima
   versiune, sau iese cu 2 (**lucru paralel neunit**), **spui utilizatorului
   inainte de orice** si ceri sa aleaga de unde se porneste.
1. `AGENTS.md` — asta. Regulile.
2. `STARE.md` — unde suntem, urmatorul pas concret, capcanele active.
3. etapa activa din `etape/` — scopul si criteriile de terminare.
4. `python3 -I unelte/harta-cod.py` -> `HARTA-COD.md`: **cauti in harta, apoi
   citesti doar intervalul** (`sed -n 'A,Bp'`), nu fisiere intregi.
5. `unelte/verifica.sh` — pornesti de pe verde; daca e rosie inainte sa atingi
   ceva, **asta** e prima treaba, si se spune utilizatorului.

Nu te apuci de cod inainte de 2 si 3. Daca `STARE.md` contrazice ce crezi ca
stii, `STARE.md` castiga — sau e invechit, si atunci se spune, nu se ghiceste.

**La incheiere, inainte de ultimul commit:**

1. `unelte/stare.sh` — faptele mecanice.
2. `STARE.md`: unde s-a ajuns, **urmatorul pas concret**, ce astepti de la
   utilizator, capcane noi — doar ce `git log` nu poate spune, fara rezumate
   de commit-uri.
3. jurnalul etapei active; daca etapa s-a incheiat: `Stare: INCHEIATA`, data,
   „Ce a iesit altfel decat planul".
4. decizie luata? intra in `JURNAL.md`.
5. **impinge pe branch.** O stare neimpinsa nu exista pentru sesiunea urmatoare.

---

## 0b. Cum raspunde asistentul

Minimalist: fara introduceri, fara rezumate ale cererii, fara recapitulari ale
pasilor, fara oferte de ajutor. Cand lucreaza: doar ce a facut, in 1-2
propozitii. Exceptia: o decizie reala sau o ambiguitate — atunci contextul
strict necesar ca utilizatorul sa aleaga. Detalii doar la cerere explicita;
dupa aceea, inapoi la minimalism.

---

## 1. Poarta

```
unelte/verifica.sh        # Linux / WSL
unelte\verifica.bat       # Windows
```

**Nimic nu se commiteaza daca poarta nu e verde.** Nu se raporteaza „gata"
inainte de a o rula. Daca o verificare e sarita (lipseste o tinta, lipseste
`node`), poarta spune explicit ce a sarit — citeste iesirea, nu doar codul de
retur.

## 2. Ce nu se atinge

- **`mostenire/`** — Python-ul v3.4, inghetat: dovada contra careia validam
  paritatea. Nu se modifica, nu se formateaza, nu se „curata". Niciodata.
- **`referinta/rezultate_js.json`** — fixture-ul de referinta. Se regenereaza
  **doar** prin `unelte/regenereaza-fixture.sh`, ca pas propriu, cu motivul in
  `JURNAL.md`. Cand un test de conformitate cade, intai presupui ca portul Rust
  e gresit (de ce: `docs/agenti/teste.md`).

## 3. Arhitectura

**Dependentele curg intr-o singura directie** (harta si motivele:
`ARHITECTURA.md`):

```
core  <-  db  <-  platforma  <-  module/*  <-  fereastra, cli  <-  app
```

- Niciun crate nu depinde de unul aflat la dreapta lui.
- **Niciun modul nu depinde de alt modul.** Ce-i trebuie modulului 2 din
  modulul 1 apartine platformei.
- `core` nu are I/O (nici `std::fs`, nici retea, nici baza de date, nimic de
  interfata) si compileaza pe `wasm32-unknown-unknown`: de aia exista, ca sa fie
  UN SINGUR motor in backend si in editorul live.
- **Un singur motor.** A doua implementare a aceleiasi logici nu e o
  optimizare, e bug-ul din v3.4 reintrodus.

## 10. Ce inseamna „gata"

O componenta e **gata** doar cand are teste, `CRATE.md` si poarta verde. Pana
atunci e „in lucru", oricat de complet ar arata codul. Tabelul din `README.md`
nu se actualizeaza inainte ca asta sa fie adevarat.

## Citeste inainte sa faci

In `docs/agenti/`, cand atingi:

- cod Rust, un fisier nou sau despicat, un `CRATE.md` -> `cod.md`
- o eroare, un cod de eroare, un mesaj de jurnal -> `erori.md`
- un test -> `teste.md`
- `rust/fereastra`, `.slint`, texte, o macheta, capturi -> `fereastra.md`
- commit, branch, push -> `git.md`
- pornirea sau incheierea unei sesiuni -> `sesiune.md`
- un „merge" sau „gata", o verificare sau un carlig nou, o masina pe care n-o ai -> `verificare.md`
- o etapa: deschisa, amanata, inchisa -> `etape.md`
- o dependinta noua -> `dependente.md`

## Instructiunile raman subtiri

O regula noua adauga o linie aici; explicatia merge in documentul
activitatii, niciodata intr-un fisier nou. Un document nou in `docs/agenti/`
isi adauga linia de declansator mai sus. `CLAUDE.md` si `GEMINI.md` sunt
copii identice ale lui `AGENTS.md`: se editeaza `AGENTS.md`.
