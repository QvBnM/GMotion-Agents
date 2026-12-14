# Etapa 45 — Compararea offline ramane pe cele doua panouri (2026-12-10)

**Stare:** AMANATA
**Amanata:** Mihai a cerut (2026-12-10) ca perechile offline sa se lucreze in editor, cu taburi; lucrul s-a mutat pe etapa 46. Capturile cu diferentele pe doua panouri nu mai sunt tinta; se reia doar pentru „da"-ul pe logo.
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-10 · **Incheiata:** —

## Scop

Mihai, pe o captura cu lista offline („dbo.cod_lipit", un rand): lista te
baga in ceata pentru o pereche de texte, iar fiecare Compara pe un text
schimbat facea o sesiune noua in bara („ai doua sesiuni si nu intelegi
nimic"). La final, compararea offline ramane pe ecranul ei: cele doua
panouri, Before si After, cu diferentele colorate pe ele, una langa alta.
Alegerile lui Mihai: aceleasi doua panouri; cel mult 10 sesiuni offline;
numele din cod, altfel „Sesiune N"; logo-ul din bara se roteste incet,
mereu, fara sa consume. Gandit la incarcare mare: texte de 2 MB, 10
sesiuni, reveniri repetate.

## Criterii de terminare

- [x] dupa Compara se ramane pe ecranul offline: cele doua panouri arata
      diferentele colorate, aliniate, cu o singura derulare; lista nu mai
      apare pentru o comparare offline.
- [x] „Editeaza" intoarce panourile la text; Compara reface diferentele in
      **aceeasi** sesiune (textul schimbat nu mai face sesiune noua). „Noua"
      porneste o pereche goala.
- [x] o sesiune din bara, cat aplicatia e deschisa si a fost comparata,
      se redeschide exact pe diferente; dupa repornire se redeschide cu
      textele in panouri si se reapasa Compara.
- [x] cel mult 10 sesiuni offline: a 11-a o sterge pe cea mai veche; un
      text peste 2 MB e refuzat cu mesaj, nu blocheaza fereastra. Teste pe
      amandoua.
- [x] numele perechii (titlul ecranului si randul din bara) e obiectul din
      cod (`dbo.uspFactura`), altfel „Sesiune N"; „cod_lipit" nu se mai
      vede in fereastra.
- [x] incarcare: doua texte de 2 MB se compara si se afiseaza fara sa
      inghete fereastra (calculul nu pe firul ferestrei, sau sub 200 ms);
      timpul masurat e notat aici.
- [x] logo-ul din bara se roteste incet (cel mult 12 cadre/s), doar pe
      dala lui; se opreste cand fereastra e minimizata sau ascunsa; costul
      masurat e notat aici.
- [ ] capturi ale ecranului offline (editare, diferente, 900x560 si
      1440x900) si „da"-ul lui Mihai pe ele.
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. numele din cod (modul) si limitele (marime, numar de sesiuni);
2. starea offline in `app` (sesiune stabila, diferente, redeschidere);
3. ecranul: panourile cu diferente, Editeaza / Noua;
4. masurare pe 2 MB, mutat de pe firul ferestrei daca trebuie;
5. logo-ul;
6. capturi, poarta, „da"-ul.

## Jurnal de lucru

- **2026-12-10** Deschisa. Etapa 44 trecuta pe AMANATA (asteapta „da").
  Masurat pe 2 MB (25.000 de linii, 575 diferente): modelul editorului
  2,3 s, randurile de afisat 10 s — patratic; se cauta cauza.
- **2026-12-10** Cauza: `model_al_randului` cautat pentru fiecare tinta
  (T x R x M); acum un vector facut o data. Randurile pe 2 MB (25.000 de
  linii, 39.500 de randuri afisate): 313 ms, apoi 90 ms pe panou lat si
  180 ms pe 80 de coloane, dupa ce modelele goale se impart si linia care
  incape nu se mai rupe caracter cu caracter. Se fac o data pe comparare si
  latime. Diferentele (0,6-2,3 s) si scrierea sesiunii (~300 ms cu 10
  sesiuni de 4 MB) pe fire separate. Logo-ul: 0,53 ms pe cadru la 12
  cadre/s (~0,6% dintr-un nucleu); pe Windows se cere o privire in Task
  Manager.
- **2026-12-10** Capturi: `offline-text.png` / `offline-diferente.png` la
  1440x900 si 900x560, trimise lui Mihai. Asteapta „da".

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-10 — etapa 45 (compararea offline pe cele doua panouri).** Dupa
Compara se ramane pe Before / After cu diferentele; o pereche = o sesiune;
cel mult 10 sesiuni, 2 MB pe text; numele din cod, altfel „Sesiune N";
logo-ul se roteste incet. **Astept de la Mihai:** „da" pe capturile offline
(text si diferente, 1440x900 si 900x560) si, pe Windows: doua texte mari
lipite si comparate (fereastra nu trebuie sa inghete), si o privire in Task
Manager cu aplicatia lasata deschisa (logo-ul: sub 1% CPU). **Urmatorul
pas:** dupa „da", etapa 45 se inchide si se reia 44 (tot un „da").
**Capcane:** scrierea sesiunii offline e pe un fir; orice cod care
redenumeste sau sterge sesiuni cheama intai `perechea.termina_scrierile()`,
altfel o scriere intarziata o readuce. `incarca_offline` tine minte
`(generatie, limba, coloane)`: daca se schimba altceva in randuri, cheia
trebuie sa-l cuprinda. Pe randul-fantoma al editorului textul „aici vin
blocurile" nu ajungea pe ecran nici inainte (`pune` rescria `dr`); codul
mort a fost scos, comportamentul e acelasi.

## Ce a iesit altfel decat planul
