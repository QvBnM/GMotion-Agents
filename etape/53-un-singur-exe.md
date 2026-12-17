# Etapa 53 — Un singur executabil

**Stare:** NEPORNITA
**Branch:** —
**Deschisa:** — · **Incheiata:** —

## Scop

Mihai (2026-12-16): la release vrea **un singur executabil**, care le cuprinde
pe toate, nu o lista de fisiere. La final, release-ul are un `gmotion.exe` —
dublu-clic deschide fereastra, acelasi fisier pornit dintr-un terminal cu
argumente face ce face azi `gmotion.exe` pe linia de comanda — plus
`versiune.json` si semnatura lui.

## Ce trebuie hotarat inainte

- **Subsistemul Windows.** Un exe de fereastra (`/SUBSYSTEM:WINDOWS`) nu
  scrie nimic intr-un terminal; unul de consola deschide o fereastra neagra
  la dublu-clic. Solutia obisnuita: exe de fereastra plus
  `AttachConsole(ATTACH_PARENT_PROCESS)` cand are argumente, ca sa scrie in
  terminalul din care a fost pornit. De probat pe Windows 7 si pe Windows 11,
  si din `cmd`, din PowerShell si din Git Bash.
- **Cum se alege modul:** fara argumente = fereastra; cu argumente =
  linia de comanda. `gmotion --ajutor` scrie si se inchide, ca acum.
- **Marimea:** azi `gmotion-ui.exe` are ~25 MB si `gmotion.exe` ~6 MB;
  unul singur nu e suma lor (codul comun se leaga o data), dar creste fata de
  cel mic.
- **Actualizarea:** `versiune.json` ajunge sa aiba un singur fisier.
  Aplicatiile instalate pana acum cer **doua** fisiere din manifest — trebuie
  o punte, ca la schimbarea release-urilor: manifestul vechi ramane valid
  pana cand nu mai e nicio instalare veche.
- **Numele vechi:** `gmotion-ui.exe` din release raman o vreme ca punte
  (linkul din README si scurtaturile existente).

- **Un release pe versiune, sau unul singur?** (Mihai, 2026-12-17, vazand
  cele 10 asset-uri din `ultima`.) Azi exista **un singur** release, cu tag
  `ultima`, rescris la fiecare publicare. Cele 10 fisiere nu sunt o gramada
  care creste: sunt starea stabila. `gmotion-<numar>.exe` si
  `gmotion-ui-<numar>.exe` sunt numele spre care arata `descarca` din
  manifest (K-LIVRARE-21); `gmotion.exe` si `gmotion-ui.exe` sunt aceiasi
  octeti sub nume fixe, pentru linkul din README si pentru aplicatiile de
  dinainte de campul `descarca`; se pastreaza si perechea numerotata a
  versiunii **dinainte**, fiindca o aplicatie poate fi chiar atunci la
  jumatatea descarcarii ei; plus `versiune.json`, semnatura, si cele doua
  arhive de cod pe care GitHub le adauga singur. La publicarea urmatoare,
  perechea 474 se sterge. **Pretul schimbarii:** actualizarea automata citeste
  manifestul de la un URL fix (`releases/tags/ultima`). Un release pe versiune
  muta acel URL la fiecare publicare, deci cere alt mecanism de descoperire
  (`releases/latest`) si o punte pentru instalarile vechi, care stiu doar
  `ultima`. De hotarat impreuna cu „un singur exe": amandoua ating acelasi
  manifest si aceeasi punte.
- **Ce s-a imbunatatit, in notele fiecarui release.** (Mihai, 2026-12-17.)
  Azi notele sunt un text fix — numarul, commit-ul, data si instructiunile de
  descarcare — fara nimic despre ce s-a schimbat. Cererea n-a fost scrisa
  nicaieri pana acum, deci s-a pierdut. De hotarat de unde vin randurile:
  titlurile commit-urilor de la publicarea trecuta incoace (automat, dar
  zgomotos), descrierile PR-urilor unite (sectiunea „Pentru utilizator" e deja
  scrisa pentru om), sau un fisier scris de mana. Varianta cu cel mai bun
  raport e a doua: textul exista deja si e scris pentru utilizator, nu pentru
  programator.

## Criterii de terminare

- [ ] un singur `gmotion.exe` in release, care face si fereastra si linia de comanda
- [ ] pornit prin dublu-clic: fereastra, fara fereastra neagra de consola
- [ ] pornit din terminal cu argumente: scrie in acel terminal si intoarce codul de iesire
- [ ] actualizarea merge si pentru aplicatiile instalate inainte de schimbare
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat, `JURNAL.md` completat
- [ ] Mihai: proba pe Windows (dublu-clic, `cmd`, PowerShell) si pe serverul vechi

## Pasi

1. Hotararile de mai sus (consola, nume, punte).
2. Un singur binar in `rust/app`, cu `gmotion-cli` ca biblioteca.
3. CI: un singur exe de construit si de pus in manifest.
4. Puntea pentru instalarile vechi.

## Jurnal de lucru

- **2026-12-16** Cerinta lui Mihai, notata. Nepornita: se deschide dupa
  etapa 52 (viteza), sau inaintea ei daca Mihai zice.

## Ce a iesit altfel decat planul
