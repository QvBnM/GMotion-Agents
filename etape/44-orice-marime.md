# Etapa 44 — Aplicatia pe orice marime de fereastra (2026-12-10)

**Stare:** AMANATA
**Amanata:** asteapta "da"-ul lui Mihai pe foaia de marimi si proba pe Windows; lucrul s-a mutat pe etapa 45. Se reia la raspuns.
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-10 · **Incheiata:** —

## Scop

Mihai: „sa fie pe orice dimensiune, sa nu mai fie ceva fix". Azi, sub ~1000 px
latime cu bara lata, ecranul Conexiuni iese din fereastra (al doilea panou si
Compara taiate), la 560 px inaltime josul barii laterale dispare, iar bara se
strange la un prag fix de 1200 px. La final, la orice marime de la minimul
ferestrei (900 x 560) in sus, fiecare ecran se aseaza in fereastra. Varianta
aleasa de Mihai: **se aseaza** — marimile componentelor raman cele de acum,
nu se mareste nimic, nu e design nou.

## Criterii de terminare

- [x] pe fiecare ecran (Conexiuni, Comparare offline, Sesiuni, lista, lista cu
      panoul de detalii, editorul, deploy-ul, Kit SQL, „in curand", intrarea)
      nimic nu iese din fereastra si nimic nu se suprapune, la 900 x 560,
      1024 x 768, 1280 x 720, 1440 x 900, 1920 x 1080 si 2560 x 1440; butonul
      principal al ecranului (Compara, Conecteaza, Deploy) se vede intreg.
- [x] bara se strange cand continutul ecranului de acum nu mai incape langa
      bara lata, nu la un prag fix; pragul vine din ecran, nu e scris de mana.
      Un test il pazeste.
- [x] josul barii laterale (Configurare, Jurnal, Ajutor, tema, limba) ramane
      la indemana la 560 px inaltime.
- [x] o unealta face, dintr-o comanda, foaia cu toate ecranele la toate
      marimile de mai sus; foaia e in `cercetare/machete/marimi/`.
- [x] fara design nou: aceleasi componente, aceleasi marimi la 1440 x 900
      (capturile de acolo raman ca inainte).
- [ ] „da"-ul lui Mihai pe foaia de marimi.
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. unealta de capturi pe marimi si foaia de pornire (ce iese din fereastra azi);
2. bara: pragul din ecran, josul derulabil;
3. ecranele, pe rand, de la cele care ies cel mai mult;
4. foaia finala, poarta, „da"-ul.

## Jurnal de lucru

- **2026-12-10** Deschisa. Etapa 41 trecuta pe AMANATA. Minimul ferestrei e
  900 x 560 (`build_shell.rs`); fereastra lui Mihai porneste la 904 x 560.
- **2026-12-10** Foaia la 6 marimi, 12 ecrane. Pragul barii din ecran
  (Lista 1200, restul 1088), zonele barii derulabile cu josul prins; lista:
  file compacte sub 900 px, coloanele repetate de panou pleaca, „Tab nou"
  devine „+"; editorul: coloana cedeaza diff-ului; deploy: opririle se
  deruleaza, butonul de scriere sta prins jos; Kit: pastila scriptului
  cedeaza butonului. La 1440x900 capturile sunt identice pixel cu pixel cu
  cele de la 72d14af (lista, detalii, editor, deploy, kit, bara, in curand).

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-10 — etapa 44 (orice marime de fereastra).** Toate ecranele se
aseaza de la 900x560 la 2560x1440; foaia e in `cercetare/machete/marimi/`
si se reface cu `unelte/capturi-marimi.sh <director>`. **Astept de la
Mihai:** „da" pe foaie si o proba pe Windows: fereastra trasa de la minim la
ecran plin, pe Conexiuni, Lista cu detalii si Deploy. **Urmatorul pas:**
dupa „da", etapa 44 se inchide si se reia 41.
**Capcane:** pragul barii e `EcranAplicatie::prag_bara_lata()` (Rust) dat
ferestrei in `prag-ingust`; un ecran nou isi spune `latime_buna()`. Nu se
foloseste `min-width` raportat de Slint (Lista spunea 760, iesea la 836).
Capturile care arata bara trebuie sa aplice aceeasi regula
(`bara_stransa(w < prag_bara_lata())`), altfel foaia minte.

## Ce a iesit altfel decat planul
