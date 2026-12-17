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
  Puntea ceruta aici exista deja, din hotararea de mai jos: `ultima` serveste
  instalarile vechi, iar `releases/latest/download` pe cele noi.
  Aplicatiile instalate pana acum cer **doua** fisiere din manifest — trebuie
  o punte, ca la schimbarea release-urilor: manifestul vechi ramane valid
  pana cand nu mai e nicio instalare veche.
- **Numele vechi:** `gmotion-ui.exe` din release raman o vreme ca punte
  (linkul din README si scurtaturile existente).

- ~~**Un release pe versiune, sau unul singur?**~~ **HOTARAT 2026-12-17:
  un release pe versiune**, tag `v4.78`, patru asset-uri cu nume fixe;
  `ultima` ramane doar punte pentru instalarile de pana la 4.78, iar
  `URL_IMPLICIT` trece pe `releases/latest/download`. Facut inaintea
  „unui singur exe", desi ating acelasi manifest: schimbarea e doar in
  workflow si intr-o constanta, iar puntea de care are nevoie si etapa asta
  exista acum. Motivele: `JURNAL.md`, 2026-12-17; regula:
  `docs/agenti/git.md`, 8b.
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
- **2026-12-17** Jumatatea de release a etapei, facuta inainte de deschiderea
  ei (etapa ramane NEPORNITA pentru partea de exe): un release pe versiune,
  numarul cu punct, puntea `ultima`. Ce ramane aici e exe-ul unic si
  subsistemul Windows.

## Ce a iesit altfel decat planul
