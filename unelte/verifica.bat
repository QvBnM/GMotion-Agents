@echo off
REM Poarta, pe Windows, PARTIALA. Vezi unelte/verifica.sh pentru varianta
REM completa: asta ruleaza doar partea de Rust, harness-ul si bugetul. Ce sare
REM se tipareste la final, si nu scrie niciodata "POARTA VERDE": scria, dupa
REM ce sarise majoritatea verificarilor fara sa le numeasca (audit Kamikaze,
REM K-LIVRARE-12). Pentru poarta completa: bash unelte/verifica.sh (Git Bash
REM sau WSL).
setlocal
cd /d "%~dp0.."
set RC=0

echo == format
cargo fmt --manifest-path rust\Cargo.toml --all -- --check || set RC=1

REM --locked, ca in CI: un Cargo.toml fara Cargo.lock actualizat cade aici,
REM nu abia in CI (audit Kamikaze, K-LIVRARE-20).
echo == clippy
cargo clippy --locked --manifest-path rust\Cargo.toml --all-targets --all-features -- -D warnings || set RC=1

echo == teste
cargo test --locked --manifest-path rust\Cargo.toml --all || set RC=1

REM Generatoarele **scriu** fixture-ul, deci rulate direct isi rescriu singure
REM asteptarea pe care regula 2 din CLAUDE.md o declara intangibila (poarta de
REM pe Linux a fost reparata la auditul din 2026-11-23; asta a rams cu
REM comportamentul vechi pana pe 2026-11-25). Aici regenerarea merge intr-un
REM fisier temporar care se **compara** cu fixture-ul: o regenerare care l-ar
REM schimba face poarta rosie.
echo == harness de referinta
REM Fara `&&` / `||` aici: un harness cazut ar arata ca "sarit: lipseste".
where node >nul 2>&1
if errorlevel 1 (echo   sarit: node lipseste) else (call :harness referinta\rezultate_js.json node referinta\genereaza.mjs)
where python >nul 2>&1
if errorlevel 1 (echo   sarit: python lipseste) else (call :harness referinta\rezultate_python.json python -I referinta\genereaza.py)

REM Bugetul de context: pragurile din praguri.toml si copiile lui AGENTS.md.
REM Acelasi script ca in verifica.sh, ca cele doua porti sa nu poata diverge.
echo == bugetul de context
where python >nul 2>&1
if errorlevel 1 (echo   sarit: python lipseste) else (python -I unelte\buget.py || set RC=1)

echo.
echo Sarit aici (sunt doar in unelte/verifica.sh, din Git Bash sau WSL):
echo   - avertismente Slint, core compileaza pe wasm32
echo   - core nu atinge I/O, directia dependentelor, MSRV
echo   - CRATE.md sincronizat cu API-ul public, stare si etape
echo   - fara diacritice, fiecare buton are actiune, texte si culori in .slint
echo   - actiunile din workflow prinse la SHA, mostenire/ nemodificat
echo   - paritate Python v3.4 / gmotion
echo.
if "%RC%"=="0" (echo POARTA PARTIALA: verde doar pe ce a rulat, nu e poarta completa) else (echo POARTA ROSIE)
exit /b %RC%

:harness
REM Generatorul scrie intr-un fisier temporar, care se compara cu fixture-ul;
REM fixture-ul nu se atinge. Cu copie si "pune la loc", o poarta oprita
REM (Ctrl-C) cat rula generatorul lasa fixture-ul regenerat si `.copie` in
REM referinta\ (audit Kamikaze, K-LIVRARE-8).
set "FIXTURE=%~1"
set "NOU=%TEMP%\gmotion-harness-%RANDOM%-%RANDOM%.json"
shift
%1 %2 %3 %4 %5 %6 "%NOU%"
if errorlevel 1 (
  del "%NOU%" 2>nul
  set RC=1
  goto :eof
)
fc /b "%FIXTURE%" "%NOU%" >nul
if errorlevel 1 (
  echo   regenerarea ar schimba %FIXTURE%. Daca e intentionat, ruleaza
  echo   unelte/regenereaza-fixture.sh ca pas propriu si noteaza motivul in JURNAL.md
  set RC=1
) else (
  echo   ok    %FIXTURE% neschimbat
)
del "%NOU%"
goto :eof
