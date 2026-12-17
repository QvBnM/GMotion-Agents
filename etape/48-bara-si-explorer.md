# Etapa 48 — Bara fara sesiuni offline, butoanele din explorer sub obiect

**Stare:** AMANATA
**Amanata:** asteapta proba lui Mihai in aplicatie si „da"-ul lui; lucrul s-a mutat pe etapa 49 (sacadarea la resize). O reporneste raspunsul lui.
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-11 · **Incheiata:** —

## Scop

Mihai (2026-12-11, capturi): sesiunile offline apar si in bara si in
Object Explorer; nu exista un drum din editor inapoi la ecranul de lipit
pentru o pereche noua; Deschide / + Tab nou apar la hover peste nume si pe
doua randuri deodata; tabul nou are un contur prost; bara stransa are
pastila cu numarul scoasa din axa pictogramelor. La final, toate astea
sunt reparate.

## Criterii de terminare

- [x] bara nu mai are randuri de sesiuni offline; zona offline poarta
      doar numarul si ramane aprinsa in editorul spatiului si cand se reia
      o sesiune offline (test)
- [x] in editorul spatiului, „+ Nou" duce pe ecranul de lipit cu o
      pereche goala; spatiul ramane incarcat (test)
- [x] in Object Explorer, Deschide si + Tab nou apar doar pe obiectul ales
      cu un clic, sub numele lui, cu contur; la hover nu apar
- [x] in lista de obiecte, Deschide / + apar doar pe randul ales si nu se
      apasa pe celelalte
- [x] tabul activ are contur sus si pe laturi, deschis spre panouri, cu
      dunga de accent
- [x] bara stransa: pastila cu numarul sta pe coltul pictogramei, toate
      pictogramele pe aceeasi axa
- [x] zona offline din bara duce in editorul spatiului, cu sesiunile ca
      obiecte, pe tabul perechii de acum; fara sesiuni, pe ecranul de lipit;
      Inchide de pe ecranul offline aprinde la loc conexiunile (test)
- [x] josul barii (Mihai, 2026-12-11): buton dedicat „Cauta actualizari"
      (cat cauta: „Caut actualizari…"; cu versiune noua, in locul lui
      butonul de instalare), comutator Soare / Luna pentru tema si RO / EN
      pentru limba, pe un rand; randurile de jos mai joase (32 px)
- [ ] proba lui Mihai in aplicatie si „da"-ul lui; in editor, dublu clic pe
      un obiect din arbore deschide tab nou (`DubluClic`)
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. `meniu.rs`: fara randuri de sesiune; `stare.rs`: `pereche_noua_offline`,
   zona offline la reluarea unei sesiuni.
2. `editor.slint`: „+ Nou", `ButonContur` sub obiect, conturul tabului.
3. `lista.slint`: butoanele doar pe randul ales. `comune.slint`: pastila
   pe colt in bara stransa.

## Jurnal de lucru

- **2026-12-11** Deschisa; tot ce e in cod e facut si verificat (teste in
  `meniu.rs` si `stare.rs`; aspectul vazut pe o captura facuta doar pentru
  verificare, netrimisa). Ramane proba lui Mihai.
- **2026-12-11** Prima proba a lui Mihai: fara randuri in bara, sesiunile
  nu se mai puteau alege — zona offline ducea la ecranul de lipit. Acum duce
  in editor (`intra_in_offline`). Tot atunci: Inchide de pe ecranul offline
  lasa zona offline aprinsa peste conexiuni; reparat. Ajutorul, setarile si
  jurnalul nu mai scot din editorul spatiului.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-11 — etapa 48 (bara si explorer).** Sesiunile offline nu mai
au randuri in bara (zona offline poarta doar numarul si ramane aprinsa in
editorul spatiului; un clic pe ea duce in editorul spatiului, unde
sesiunile sunt obiectele din explorer, sau pe ecranul de lipit cand nu
exista sesiuni); „+ Nou" in antetul editorului spatiului duce pe
ecranul de lipit cu o pereche goala; Deschide / + Tab nou apar doar la clic,
sub obiect in explorer (pe randul ales in lista), cu contur; tabul activ are
contur si dunga de accent; pastila din bara stransa sta pe coltul
pictogramei. Josul barii: „Cauta actualizari", comutatoarele Soare / Luna
si RO / EN, randuri mai joase. **Astept de la Mihai:** proba in aplicatie si
„da". **Capcane:**
randul ales din explorer are 58 px, restul 28; derularea la randul selectat
presupune inca 28 px pe rand (poate fi decalata cu 30 px sub randul ales).
Redenumirea / stergerea unei sesiuni offline se face acum din ecranul
Sesiuni, nu din bara.

## Ce a iesit altfel decat planul
