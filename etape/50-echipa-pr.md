# Etapa 50 — Echipa care se ocupa de PR-uri

**Stare:** AMANATA
**Amanata:** asteapta ca Mihai sa uneasca PR #18 (echipa porneste doar de pe `main`); lucrul s-a mutat pe etapa 51
**Branch:** claude/echipa-pr
**Deschisa:** 2026-12-16 · **Incheiata:** —

## Scop

Mihai (2026-12-16): sa nu mai verifice si sa nu mai probeze el fiecare PR. La
final, fiecare PR spre `main` e probat pe SQL Server real si revizuit de un
manager, cu verdictul scris pe PR; un PR verde se uneste si se publica fara
Mihai, care aproba la final, pe forma finala, cu deciziile echipei stranse
intr-un issue.

## Criterii de terminare

- [x] probele de pe SQL Server pe care le facea Mihai de mana sunt un script
      (`unelte/proba-sql.sh`), fiecare cu efect verificat pe server, vazute
      cazand pe un binar dinainte de reparatii (2, 4, 5)
- [ ] workflow-ul `echipa.yml` ruleaza pe un PR real: probele, testerul,
      managerul, comentariul pe PR
- [ ] un PR verde e unit de echipa si publicarea porneste; deciziile lui
      apar in issue-ul „Decizii pentru revizuirea finala"
- [ ] un PR cu o proba cazuta sau cu verdictul „asteapta" NU e unit
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [x] `JURNAL.md` completat

## Pasi

1. Probele fixe pe un SQL Server din container (`proba-sql.sh`), incercate
   local pe acelasi container.
2. `echipa.yml`: tester (probele fixe + Claude pe „De probat"), manager
   (Claude, verdict structurat), unire (pas fix, conditii verificate aici).
3. Dupa unire pe `main` (`workflow_run` ruleaza doar fisierul de pe `main`):
   primul PR real, apoi un PR cu o proba cazuta, ca proba a refuzului.

## Jurnal de lucru

- **2026-12-16** Probele 1-5 trec pe SQL Server 2022 din container; pe un
  binar de dinainte de K-DEPLOY-1 cad 2, 4 si 5. Prima data cand garda
  K-DEPLOY-1 e vazuta lucrand pe un server: opreste obiectul schimbat de
  mana; obiectele dinaintea lui in script se aplica (garda e per obiect,
  alegerea din 2026-12-15). Codul creat cu CRLF trece de garda. `sqlcmd`
  (mssql-tools18) NU taie batch-ul la un `GO` dintr-un comentariu bloc: refuzul
  din K-CORE-19 e mai strict decat trebuie pentru sqlcmd; SSMS ramane neprobat.
  Scripturile GMotion incep cu BOM: `sqlcmd -i` il recunoaste, intrarea
  standard nu (doar proba il scoate).

## Ce a iesit altfel decat planul

