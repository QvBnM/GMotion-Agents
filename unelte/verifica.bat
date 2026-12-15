@echo off
REM Poarta, pe Windows. Vezi unelte/verifica.sh pentru varianta completa:
REM asta ruleaza doar partea de Rust plus harness-ul, fara verificarile scrise
REM in bash (directia dependentelor, sincronizarea CRATE.md).
REM Pentru poarta completa pe Windows: bash unelte/verifica.sh (Git Bash / WSL).
setlocal
cd /d "%~dp0.."
set RC=0

echo == format
cargo fmt --manifest-path rust\Cargo.toml --all -- --check || set RC=1

echo == clippy
cargo clippy --manifest-path rust\Cargo.toml --all-targets --all-features -- -D warnings || set RC=1

echo == teste
cargo test --manifest-path rust\Cargo.toml --all || set RC=1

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
if "%RC%"=="0" (echo POARTA VERDE) else (echo POARTA ROSIE)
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
