# Etapa 54 — Design de fereastra: audit, reparare, verificare

**Stare:** ACTIVA
**Branch:** claude/audit-design-2026-12-18
**Deschisa:** 2026-12-18 · **Incheiata:** —

## Scop

Mihai (2026-12-17): dupa ce se termina optimizarea, o sesiune dedicata **numai
designului ferestrei** — `rust/fereastra`, machetele `.slint`, textele si
capturile — cu trei roluri separate, in ordinea asta:

1. **Kamikaze pe design.** Audit ostil, dedicat, pe o singura intrebare: ce e
   gresit sau urat in interfata. Nu atinge codul; scrie gasirile, fiecare cu
   locul ei, o captura si o gravitate, ca auditul de viteza
   (`cercetare/audit-viteza-2026-12-16/`).
2. **Cine repara.** Altcineva decat cel care a auditat, pornit pe gasiri de
   sus in jos, cu `docs/agenti/fereastra.md` citit inainte. O reparatie care
   schimba ce se vede se intreaba, nu se decide singura (ca intro-ul si
   tranzitia din etapa 52).
3. **Cine verifica dupa reparatii.** Al treilea pas, cerut explicit: se uita
   daca ce s-a reparat **chiar e reparat** si daca **modificarile n-au adus
   alte probleme** — randuri mutate, texte taiate, contrast pierdut, ecrane
   care nu se mai string la latime mica (etapa 49). Capturi inainte si dupa,
   pe aceleasi ecrane.

## Criterii de terminare

- [x] Raportul kamikaze in `cercetare/audit-design-2026-12-18/`, cu gasirile
      numerotate si cu gravitati.
- [ ] Gasirile CRITIC si MARE reparate, sau notate de ce nu.
- [ ] Trecerea de verificare incheiata, cu verdict pe fiecare reparatie:
      „merge", „nu merge", „a adus altceva".
- [ ] Poarta verde si capturi noi in `capturi/`.
- [ ] `STARE.md`, jurnalul etapei si `JURNAL.md` la zi.

## Pasi

1. Se deschide etapa (nu inainte sa se inchida partea de viteza).
2. Kamikaze dedicat pe design.
3. Reparatiile, de sus in jos.
4. Trecerea de verificare dupa reparatii.
5. Probele lui Mihai pe masina lui.

## Jurnal de lucru

- **2026-12-17** Scrisa, la cererea lui Mihai, ca sa nu se piarda fluxul in
  trei pasi (audit -> reparare -> verificare dupa reparatii). Nepornita:
  asteapta sfarsitul etapei 52.
- **2026-12-18** Deschisa, pe pasul 1 (kamikaze). Mihai a ales sa inchida
  etapa 52 cu DATE-5, K-VIT-UI-5 si proba lui pe serverul fara placa video
  neterminate (poarta nu lasa doua etape ACTIVE). PR #36 al etapei 52 ramane
  deschis si il uneste el.

- **2026-12-18** **Pasul 1 gata: 32 de gasiri (CRITIC 0, MARE 6, MEDIU 18,
  MIC 8)**, in `cercetare/audit-design-2026-12-18/README.md`, pe patru zone
  (culori si teme, texte, asezare, consecventa). Niciun fisier din `rust/`
  atins. Ce doare cel mai tare: harta diferentelor pune marcajele cu pana la
  34 de puncte procentuale langa diferenta adevarata; in engleza „Not sent"
  numeste si starea „nu e in plan" si, prin sfatul ei, pe cea opusa; bara
  laterala ramane neagra in tema luminoasa si scoate pastile albe pe ea.
  **Douasprezece gasiri schimba ce se vede si asteapta alegerea lui Mihai**,
  stranse intr-un tabel in `README.md`.

  Doua lucruri s-au dovedit **solide** si nu trebuie reatacate la pasul 2:
  contrastele paletei `Tema` (toate cele 252 de perechi text/fundal din
  `.slint`, recalculate, trec de 4,5:1) si stransul de la etapa 49 (pana la
  800 px nimic nu iese din fereastra).

- **2026-12-19** Mihai a raspuns la **toate cele 12 gasiri care schimba ce se
  vede**; alegerile, fiecare cu ce inseamna concret, sunt in tabelul din
  `cercetare/audit-design-2026-12-18/README.md`. De fiecare data a ales
  varianta mica, nu pe cea ampla: bara laterala ramane neagra (se muta doar ce
  sta pe ea), razele nu intra pe o scara (se rotunjesc doar valorile pe care
  nimeni nu le-a ales intentionat), si doar pictogramele care bat la ochi
  devin forme desenate. Singura exceptie e scara tipografica, luata intreaga.
  **Pasul 2 nu reia cele trei variante ample refuzate.**

  Cu asta, pasul 1 e incheiat: raportul si alegerile sunt scrise. Pasul 2
  (reparatiile) porneste intr-o sesiune proprie, pe 13 reparatii — cele 11 de
  mai sus plus K-DESIGN-21 si K-DESIGN-02, care n-au cerut nicio alegere.

## Ce a iesit altfel decat planul

—
