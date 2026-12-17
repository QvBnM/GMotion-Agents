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

Asistentul porneste de la zero la fiecare sesiune, iar utilizatorul poate intra
de pe alt cont. Deci starea trebuie sa fie in repo, nu in memoria sesiunii.

**La pornire, in ordinea asta:**

0. `unelte/ultima-versiune.sh` (pe Windows `.\unelte\ultima-versiune.ps1`) —
   care e cel mai nou branch si daca exista **lucru paralel neunit**. Daca
   branch-ul curent nu e ultima versiune, sau scriptul iese cu 2 (munca
   impartita pe branch-uri neunite), **se spune utilizatorului inainte de
   orice** si se cere sa aleaga de unde se porneste. S-a lucrat si s-a auditat
   o data o zi intreaga pe o versiune veche, pentru ca `STARE.md` numea alt
   branch (2026-11-23).
1. `AGENTS.md` — asta. Regulile.
2. `STARE.md` — unde suntem, urmatorul pas concret, capcanele active.
3. etapa activa din `etape/` — scopul si criteriile de terminare.
4. `python3 -I unelte/harta-cod.py` — genereaza `HARTA-COD.md`: fiecare
   fisier, rolul lui si functiile cu numarul de linie. **Cauti in harta, apoi
   citesti doar intervalul** (`sed -n 'A,Bp'`), nu fisiere intregi.
5. `unelte/verifica.sh` — confirma ca pornesti de pe verde. Daca poarta e rosie
   inainte sa atingi ceva, **asta** e prima treaba, si se spune utilizatorului.

Nu te apuci de cod inainte de pasii 2 si 3. Daca `STARE.md` contrazice ce
crezi ca stii despre proiect, `STARE.md` castiga — sau e invechit, si atunci se
spune, nu se ghiceste.

**La incheiere, inainte de ultimul commit:**

1. `unelte/stare.sh` — da faptele mecanice (commit, branch, numar de teste, cat
   de veche e starea).
2. actualizeaza `STARE.md`: unde s-a ajuns, **urmatorul pas concret**, ce
   astepti de la utilizator, capcane noi.
3. actualizeaza jurnalul de lucru al etapei active. Daca etapa s-a incheiat:
   `Stare: INCHEIATA`, data, si completeaza „Ce a iesit altfel decat planul" —
   e partea cea mai utila din tot fisierul.
4. decizie luata? intra in `JURNAL.md`.
5. **impinge pe branch.** O stare care n-a fost impinsa nu exista pentru
   sesiunea urmatoare.

Scrie in `STARE.md` doar ce `git log` nu poate spune: intentii, blocaje, capcane.
Nu rezuma commit-uri acolo.

---

## 0b. Cum raspunde asistentul

Minimalist. Fara introduceri, fara rezumate ale cererii, fara recapitulari ale
pasilor, fara oferte de ajutor suplimentar.

Cand lucreaza: doar ce a facut, in 1-2 propozitii.

Exceptia: daca apare o decizie reala sau o ambiguitate, da contextul strict
necesar ca utilizatorul sa aleaga (cateva randuri).

Detalii suplimentare doar daca sunt cerute explicit; dupa aceea, inapoi la
minimalism.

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

- **`mostenire/`** — Python-ul v3.4, inghetat. E dovada contra careia validam
  paritatea. Nu se modifica, nu se formateaza, nu se „curata". Niciodata.
- **`referinta/rezultate_js.json`** — fixture-ul de referinta. Se regenereaza
  **doar** prin `unelte/regenereaza-fixture.sh`, explicit, ca pas propriu, cu
  motivul notat in `JURNAL.md`. Un fixture regenerat ca sa treaca un test e
  exact mecanismul prin care au divergat cele doua motoare din v3.4. Daca un
  test de conformitate cade, intai presupui ca portul Rust e gresit.

## 3. Arhitectura

**Dependentele curg intr-o singura directie:**

```
core  <-  db  <-  platforma  <-  module/*  <-  fereastra, cli  <-  app
```

- Niciun crate nu depinde de unul aflat la dreapta lui.
- **Niciun modul nu depinde de alt modul.** Daca modulul 2 are nevoie de ceva
  din modulul 1, acel ceva apartine platformei.
- `core` nu are I/O: fara `std::fs`, fara retea, fara baza de date, fara nimic
  specific unei interfete. Trebuie sa compileze pe `wasm32-unknown-unknown` —
  de aia exista, ca sa fie UN SINGUR motor in backend si in editorul live.
- **Un singur motor.** Daca apare a doua implementare a aceleiasi logici, aia
  nu e o optimizare, e bug-ul din v3.4 reintrodus.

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
- un „merge" sau „gata", o verificare sau un carlig nou, o masina pe care n-o ai -> `verificare.md`
- o etapa: deschisa, amanata, inchisa -> `etape.md`
- o dependinta noua -> `dependente.md`

## Instructiunile raman subtiri

O regula noua adauga o linie aici; explicatia merge in documentul
activitatii, niciodata intr-un fisier nou. Un document nou in `docs/agenti/`
isi adauga linia de declansator mai sus. `CLAUDE.md` si `GEMINI.md` sunt
copii identice ale lui `AGENTS.md`: se editeaza `AGENTS.md`.
