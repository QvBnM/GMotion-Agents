# Etapa 46 — Perechile offline se lucreaza in editor, ca taburi (2026-12-10)

**Stare:** AMANATA
**Amanata:** asteapta proba lui Mihai in aplicatie (doua perechi, un bloc adus, repornire, tabul redeschis din bara cu blocul inca acolo) si „da"-ul lui; o reporneste raspunsul lui.
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-10 · **Incheiata:** —

## Scop

Mihai, pe ecranul offline cu diferentele: „doar imi arata vizual, nu ma
lasa sa intervin". La final, sesiunile offline sunt obiecte in Object
Explorer-ul editorului si se deschid ca taburi, cu tot ce face editorul
(adus blocuri, scris in After, revizuit). Alegerile lui Mihai: Compara duce
direct in editor, pe tabul perechii; ecranul cu doua panouri ramane doar
pentru lipit; ce scrii se tine separat de After-ul original, care ramane
neatins.

## Criterii de terminare

- [x] Compara pe ecranul offline duce in editor, pe tabul perechii; lista nu
      apare in drumul offline (nici la „inapoi" din editor, care duce la
      ecranul de lipit).
- [x] Object Explorer-ul arata toate sesiunile offline (cel mult 10), fiecare
      un obiect; un clic o deschide, „tab nou" o fixeaza.
- [x] o sesiune offline aleasa din bara deschide editorul pe tabul ei.
- [x] textul scris sau adus in After se pastreaza dupa repornire, iar
      After-ul original al sesiunii ramane neatins (test).
- [x] numele unui obiect din explorer e stabil: redenumirea sesiunii din bara
      nu pierde ce s-a scris (test); doua sesiuni cu acelasi obiect din cod
      au nume diferite.
- [x] sesiunea spatiului offline nu apare in bara si nu intra in cele 10.
- [x] incarcare: 10 sesiuni de 2 MB se pregatesc pe alt fir; fereastra nu
      ingheata; timpul notat aici. (Ramane ~0,9 s la prima desenare a unui
      obiect de 2 MB in editor, comun cu orice comparare; notat in STARE.)
- [x] deploy-ul e oprit in spatiul offline (n-are server).
- [ ] proba lui Mihai in aplicatie: doua perechi, un bloc adus, repornire,
      tabul redeschis din bara cu blocul inca adus; „da"-ul lui. (Capturile
      nu se mai cer, CLAUDE.md §10, 2026-12-11.)
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. modul: compararea a N perechi intr-o singura comparare (`compara_perechi`);
2. app: spatiul offline (o aplicatie din toate sesiunile offline), construit
   pe firul de scriere, salvat intr-o sesiune a lui;
3. drumurile: Compara, bara, inapoi din editor, stergerea unei sesiuni;
4. scoate modul cu diferente de pe ecranul offline (ramane doar lipitul);
5. poarta, proba lui Mihai, „da".

## Jurnal de lucru

- **2026-12-10** Deschisa. Etapa 45 trecuta pe AMANATA.
- **2026-12-10** Facut tot drumul. Masurat cu 10 sesiuni de 2 MB: Compara pe
  firul ferestrei 2-3 ms; spatiul pe firul offline 7-8 s; primirea lui pe
  firul ferestrei 1,9 s -> 7 ms, dupa ce legaturile dintre obiecte s-au mutat
  pe firul offline (1,1 s) si `ComutaUnireaCursorului` cu aceeasi valoare nu
  mai reface modelul primului obiect (0,8 s; castiga si compararea pe
  server). Ramane modelul editorului pentru obiectul deschis: ~0,9 s pe 2 MB,
  la prima desenare, ca la orice obiect mare.
- **2026-12-11** Jurnalul primei probe a lui Mihai (4 sesiuni): spatiul in
  52 ms, Compara -> editor fara oprire, salvarile in 2-4 ms, nicio eroare.
  Ramane proba de repornire.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-10 — etapa 46 (sesiunile offline in editor).** Compara pe
ecranul offline duce in editor, pe tabul perechii; toate sesiunile offline
sunt obiecte in Object Explorer; o sesiune din bara deschide tabul ei; ce
scrii in After ramane (in sesiunea spatiului), After-ul original nu se
atinge; „inapoi" din editor duce la ecranul de lipit. **Astept de la
Mihai:** o proba pe
Windows (capturile nu se mai fac decat la cerere, CLAUDE.md §10): doua perechi comparate, un bloc adus intr-una, aplicatia inchisa si
redeschisa, tabul redeschis din bara cu blocul inca adus. **Urmatorul pas:**
dupa „da", etapa 46 se inchide; apoi 45 (doar logo-ul) si 44.
**Capcane:** spatiul e o comparare ca oricare (server `offline-spatiu`,
referinta `offline`); `primeste_compararea` inchide spatiul cand vine o
comparare pe server si invers, dupa ce salveaza. Numele obiectului din spatiu
se scrie o data in sesiunea perechii (`offline.obiect`); nu-l deriva din
eticheta, altfel textele scrise se pierd la redenumire. Un obiect de 2 MB
inca ingheata editorul ~0,9 s la prima desenare (modelul se face pe firul
ferestrei, ca la orice obiect mare; P1 din audit).

## Ce a iesit altfel decat planul
