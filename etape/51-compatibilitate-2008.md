# Etapa 51 — Compatibilitate de la 2008

**Stare:** AMANATA
**Amanata:** asteapta probele lui Mihai pe SQL Server 2008 / 2008 R2 si pe Windows 7 / Server 2008 R2 (restul criteriilor sunt bifate); lucrul s-a mutat pe etapa 52
**Branch:** claude/compat-sql2008 (deploy), claude/compat-win7 (exe)
**Deschisa:** 2026-12-16 · **Incheiata:** —

## Scop

Mihai (2026-12-16): aplicatia sa mearga pe cat mai multe PC-uri low-mid, mai
ales pe serverele care gazduiesc SQL Server, de la 2008 incoace. La final,
scriptul de deploy si cel de revenire au o singura forma care merge pe SQL
Server 2008+, iar exe-urile publicate pornesc si se actualizeaza pe Windows
7 / Server 2008 R2 si mai nou.

## Criterii de terminare

- [x] deploy si revenire fara constructii de dupa 2008 (test in core si diff-obiecte)
- [x] interogarile din `rust/db` fara constructii de dupa 2008 (test)
- [x] `unelte/proba-sql.sh` 11/11 pe SQL Server 2017 si 2022
- [ ] `proba-sql.sh` 11/11 pe un SQL Server 2008 / 2008 R2 real (Mihai)
- [x] exe-urile publicate construite pentru Windows 7 (`x86_64-win7-windows-msvc`)
- [x] actualizarea nu mai cere `curl.exe`, cu aceleasi garantii
- [ ] exe-ul porneste si se actualizeaza pe Windows 7 / Server 2008 R2 (Mihai)
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat

## Pasi

1. Deploy: ciot + `ALTER` in loc de `CREATE OR ALTER`; garda fara SHA2_256 si
   fara limita de 8000 de octeti; garda de versiune doar sub 10.0.
2. Lista constructiilor noi in `core`, cu test pe tot ce trimitem serverului.
3. Probe noi in `proba-sql.sh`; testerul echipei le ruleaza pe 2017 si 2022.
4. Exe: tinta win7 pe nightly fixat cu `build-std`; descarcarea fara curl.
5. Mihai: proba pe 2008 / 2008 R2 si pe Windows 7 / Server 2008 R2.

## Jurnal de lucru

- **2026-12-16** Deploy-ul pe forma de 2008 (branch `claude/compat-sql2008`).
  Imagini Docker sub 2017 nu exista: 2008 si 2012 raman la Mihai. Probat pe
  2017 si 2022: dupa `ALTER`, `OBJECT_DEFINITION` pastreaza textul trimis cu
  `ALTER` schimbat in `CREATE`; sub `SET NOEXEC ON`, `EXEC(N'CREATE ...')` nu
  ruleaza; `ALTER FUNCTION` nu schimba felul functiei (eroarea 2010).
  Pe 2008 fara actualizarile TLS 1.2, conectarea poate cadea la handshake:
  e TLS, nu SQL.
- **2026-12-16** Exe-ul pentru Windows 7 (branch `claude/compat-win7`):
  `gmotion-ui` lega static `GetDpiForMonitor` (8.1+) si nu pornea pe 7;
  acum se cauta la rulare. Aici doar `cargo check` pe win7: legarea, lista
  importurilor si TLS-ul real cu GitHub le vede doar CI-ul.

- **2026-12-16** #19 si #20 unite pe `main` (de Mihai, manual) si publicate:
  numarul 469 are exe-urile construite pe `x86_64-win7-windows-msvc`, cu
  `importuri-win7.py --toate` verde in CI, deci legarea cu `__pfnDliFailureHook2`
  si incarcarea intarziata a `combase.dll` tin. Raman doar probele reale ale lui
  Mihai (SQL Server 2008 / 2008 R2, Windows 7 / Server 2008 R2).

- **2026-12-17** Gaura, scrisa explicit ca sa n-o mai descopere cineva a doua
  oara: cele doua criterii nebifate de mai sus nu sunt doar „neprobate inca",
  ci **neprobabile in CI**. Sub SQL Server 2017 nu exista imagini de
  container, deci 2008 si 2008 R2 nu se pot pune in `echipa.yml` niciodata;
  iar `exe-win7` ruleaza pe `windows-latest`, deci nu porneste nimic pe
  Windows 7 — compileaza pentru `x86_64-win7-windows-msvc` si verifica static
  antetul PE (`unelte/importuri-win7.py`: subsistem <= 6.1 si importuri
  despre care stim ca lipsesc pe 7). Verificarea statica e utila — prinde o
  dependinta noua care trage un API post-7 — dar lista ei e a ce stim ca
  lipseste, nu a tot ce exista pe 7: o functie noua din afara listei trece.
  Consecinta pentru oricine citeste CI-ul: **verde nu inseamna „merge pe
  2008/7"**. Pana la probele lui Mihai, afirmatia ramane nesustinuta, si asta
  e singurul lucru care tine etapa deschisa. Capcana e pusa si in `STARE.md`.

## Ce a iesit altfel decat planul
