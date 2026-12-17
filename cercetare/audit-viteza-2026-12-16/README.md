# Audit viteza 2026-12-16 — sumar

Audit ostil numai pe viteza, pornit fiindca pe un Windows Server fara placa
video imaginea pare sacadata, si asta si cu exe-ul 471 (randare software
aleasa explicit din etapa 49). Patru agenti in paralel, fiecare cu raportul
lui in acest director. Etapa: `etape/52-viteza-fara-placa-video.md`.

**51 de gasiri: CRITIC 6, MARE 12, MEDIU 22, MIC 11.**

| Zona | Raport | CRITIC | MARE | MEDIU | MIC |
|---|---|---|---|---|---|
| interfata cu date multe | `interfata.md` | 5 | 5 | 6 | 2 |
| randare si fereastra | `randare.md` | 1 | 2 | 7 | 1 |
| date si pornire | `date-si-pornire.md` | 0 | 3 | 6 | 3 |
| motor (core, diff-obiecte) | `motor.md` | 0 | 2 | 3 | 5 |

## Ce costa cel mai mult, in ordine

1. **Intro-ul de la pornire** (K-VIT-RANDARE-1, CRITIC). Picteaza toata
   fereastra in Rust la 16 ms, timp de 14,95 s la fiecare pornire: 23-26
   ms/cadru masurat in etapa 43, panza f32 de 33 MB, `SharedPixelBuffer` nou
   si doua `thread::scope` pe cadru. Primele 15 secunde ale fiecarei porniri
   sunt sacadate prin constructie. **Schimba ce se vede: alegerea lui Mihai.**
2. **Sortarea listei** (K-VIT-UI-1, CRITIC). Departajarea aloca doua `String`
   la fiecare comparatie: 26,5 ms pentru 12.000 de randuri, fata de 2,3 ms
   fara alocare — la fiecare tasta din cautare, fiecare filtru, fiecare clic
   pe antet. Pe server, estimat 70-120 ms pe tasta. Reparatie fara nicio
   schimbare vizibila.
3. **Copia de la terminarea compararii** (K-VIT-UI-2, CRITIC). Textul ambelor
   parti se cloneaza pentru fiecare obiect, pe firul ferestrei, inainte de
   prima desenare: zeci de MB. Explica „prima apasare pe Compara" (etapa 41).
   Reparatie: `Arc`, fara schimbare vizibila.
4. **Ecranul de deploy** (K-VIT-UI-3 si -5, CRITIC). Planul, scriptul fiecarui
   pas si un diff complet per pas se refac la **fiecare redesenare**, plus
   SHA-256 peste tot textul, de doua ori.
5. **„Scrie scripturile"** (K-VIT-UI-4, CRITIC). Bucla patratica cu `format!`
   inauntru: 5,5 s masurati pentru 12.000 de pasi.
6. **Tranzitia de 180 ms intre ecrane** (K-VIT-RANDARE-2, MARE): ambele
   ecrane se deseneaza complet, cu alfa, pe fiecare cadru al tranzitiei.
   **Schimba ce se vede.**
7. **Rotirea marcii din bara** (K-VIT-RANDARE-3, MARE): 12 cadre/s la
   nesfarsit, oprita doar de minimizare — aplicatia nu sta niciodata in
   repaus, iar pe RDP asta inseamna trafic constant. **Schimba ce se vede.**
8. **Comparatia face lucrul de doua ori** (K-VIT-MOTOR-1 si -2, MARE): 0,52
   ms/obiect masurat pentru doua treceri peste acelasi text, si acelasi bloc
   normalizat de 3-4 ori (~35% din faza de comparare). Pe 12.000 de obiecte
   diferite, peste 20 s pe un procesor slab.
9. **Pornirea pana la primul cadru** (K-VIT-DATE-1, MARE): toate sesiunile
   citite, decriptate si parsate pe firul ferestrei, inainte de prima
   fereastra, doar ca sa se afle trei numere pe sesiune.
10. **Conectarea secventiala** (K-VIT-DATE-2, MARE): fereastra nu foloseste
    drumul paralel al CLI-ului; cate o conexiune si un runtime nou pe baza.
    Pretul din codul `db`: 48,6 s fata de 28,9 s.

## Confruntarea cu baze reale

Auditul a fost facut fara SQL Server, deci costurile lui sunt citite din cod si
estimate. `masuratori-client-2026-12-17.md` tine prima confruntare cu baze
adevarate, din jurnalele lui Mihai: rastoarna partea de SQL a lui
K-VIT-DATE-3 (coloanele sunt 6% din citire, nu gatuirea), arata ca adevaratul
cost e `m.definition` din interogarea de obiecte — care nu are nicio gasire in
audit — si masoara un blocaj de 163 ms la clic pe un rand.

## Ce nu e de vina

Fiecare raport are o sectiune „Ce NU e de vina", ca sa nu se mai caute acolo.
Pe scurt: arhitectura de fire e corecta (niciun SQL si nicio cerere de retea
pe firul ferestrei), randarea partiala merge si pe Windows, ecranele ascunse
nu se parcurg, listele sunt virtualizate, amprentele randurilor costa 0,5 ms
pe 12.000, glifele sunt in cache, iar `seqmatch` si plafoanele din motor sunt
in regula.

## Decizii pentru Mihai

Trei reparatii schimba ce se vede si asteapta alegerea lui: intro-ul de la
pornire (sarit, scurtat sau mai ieftin), tranzitia dintre ecrane (mai scurta
sau deloc) si rotirea marcii (mai rara, sau oprita cand fereastra nu e
activa). Restul se repara fara nicio schimbare vizibila, in afara de umbrele
mari din randarea software (K-VIT-RANDARE-8).
