# Sesiune

Cand pornesti sau incheii o sesiune. Pasii sunt in `AGENTS.md` sectiunea 0;
aici e de ce fiecare, si ce a costat cand a fost sarit.

## De ce starea sta in repo

Asistentul porneste de la zero la fiecare sesiune, iar utilizatorul poate intra
de pe alt cont sau de pe alta masina. Nimic din ce stie o sesiune nu ajunge la
urmatoarea: singura memorie a proiectului e ce e scris si impins.

## Pasul 0 — care e ultima versiune

O zi intreaga de lucru si un audit s-au facut pe o versiune veche (2026-11-23),
fiindca `STARE.md` numea alt branch decat cel pe care era munca. De aia pasul 0
nu e „uita-te pe branch", ci o unealta care compara cu remote-ul si care, cand
munca e impartita pe branch-uri neunite, **iese cu 2**: atunci nu exista o
singura „ultima versiune", ci doua jumatati de munca, si alegerea nu e a
asistentului.

A doua fata a aceleiasi greseli: doua sesiuni au reparat in paralel aceeasi
gasire (2026-12-15, PR #5 unit, PR #6 inchis). Inainte de o gasire dintr-un
audit se citesc si PR-urile deschise.

## Pasul 4 — harta, nu fisierele

`HARTA-COD.md` se regenereaza la pornire tocmai ca sa nu poata fi invechit, si
nu intra in git. Rostul lui e sa ajungi direct la interval; un fisier intreg de
3000 de linii in context inseamna o sesiune care nu mai are loc pentru lucrul
propriu-zis. Carligul care impune asta: `docs/agenti/verificare.md`.

Cand harta nu ajunge — „pe unde trece X", „ce fisiere ating Y" — intrebarea
merge la subagentul `scout` (`.claude/agents/scout.md`), care cauta in
contextul lui si intoarce raspunsul plus referinte fisier:linie, nu fisiere.
El cauta in aceeasi ordine: harta, `HARTA.md` pentru un simptom, `CRATE.md`,
si abia apoi `grep`. Nu editeaza nimic si nu propune reparatii: daca s-a aflat
unde e, lucrul se face in sesiunea principala.

## Pasul 5 — de pe verde

Daca poarta e rosie inainte sa atingi ceva, nu stii daca ai stricat tu sau era
stricat. De aia e prima treaba, si de aia se spune utilizatorului: poate fi
munca altcuiva, neterminata.

## La incheiere

`unelte/stare.sh` da faptele mecanice (commit, branch, numar de teste, cat de
veche e starea) ca sa nu fie scrise din memorie, care greseste.

In jurnalul etapei, **„Ce a iesit altfel decat planul" e partea cea mai utila
din tot fisierul**: planul se poate reciti oricand, dar motivul pentru care n-a
tinut nu se afla de nicaieri altundeva.

Iar o stare care n-a fost impinsa nu exista pentru sesiunea urmatoare — nu
„aproape exista": containerul se sterge.
