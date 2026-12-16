#!/usr/bin/env bash
# Probele pe SQL Server real: ce ii cereai lui Mihai sa ruleze de mana
# (garda deploy-ului, procedura semnata, numele bazelor fara majuscule,
# sqlcmd -b pe scriptul scris de GMotion). Le ruleaza testerul din CI
# (`.github/workflows/echipa.yml`) pe un SQL Server din container, si oricine
# local, pe orice server de proba.
#
#   GMOTION_PAROLA=... unelte/proba-sql.sh --server localhost --utilizator sa [--port 14333]
#
# `--port` (optional) ajunge doar la gmotion: cand sqlcmd ruleaza in
# containerul serverului (`docker exec`), el vede serverul pe portul lui
# intern, iar gmotion, de pe masina, pe portul publicat.
#
# `SQLCMD` e comanda sqlcmd (implicit `sqlcmd -C`); in CI e
# `docker exec -i <container> /opt/mssql-tools18/bin/sqlcmd -C`. Scripturile
# i se dau pe intrarea standard, deci merge si cand sqlcmd ruleaza in alt
# container decat fisierele. `GMOTION` e binarul (implicit cel din
# rust/target/debug). `RAPORT` (optional): fisier markdown cu rezultatul,
# pentru comentariul de pe PR.
#
# Fiecare proba isi face bazele ei (`gmproba_<n>_*`), le sterge la inceput si
# nu atinge nimic altceva pe server. NU rula pe un server de productie.
#
# Se strica astfel: o proba care trece fara sa verifice nimic. Fiecare cere
# un efect vazut pe server (definitia obiectului, codul de iesire al lui
# sqlcmd, mesajul), nu doar iesirea lui gmotion.

set -uo pipefail

SERVER=""; UTILIZATOR=""; PORT=()
while [ $# -gt 0 ]; do
  case "$1" in
    --server) SERVER="$2"; shift 2 ;;
    --port) PORT=(--port "$2"); shift 2 ;;
    --utilizator) UTILIZATOR="$2"; shift 2 ;;
    *) echo "argument necunoscut: $1" >&2; exit 2 ;;
  esac
done
[ -n "$SERVER" ] && [ -n "$UTILIZATOR" ] || { echo "folosire: GMOTION_PAROLA=... $0 --server S --utilizator U" >&2; exit 2; }
[ -n "${GMOTION_PAROLA:-}" ] || { echo "GMOTION_PAROLA lipseste" >&2; exit 2; }

RADACINA=$(cd "$(dirname "$0")/.." && pwd)
GMOTION=${GMOTION:-$RADACINA/rust/target/debug/gmotion}
read -r -a SQLCMD <<< "${SQLCMD:-sqlcmd -C}"
LUCRU=$(mktemp -d "${TMPDIR:-/tmp}/gmotion-proba-sql.XXXXXX")
trap 'rm -rf "$LUCRU"' EXIT
export GMOTION_JURNAL=error
# sesiunile probelor nu se amesteca cu ale utilizatorului
export GMOTION_DIR_DATE="$LUCRU/date"

[ -x "$GMOTION" ] || { echo "nu gasesc binarul gmotion: $GMOTION" >&2; exit 2; }

TRECUTE=0; CAZUTE=0; LINII=()

# sqlcmd cu scriptul pe intrarea standard; -b: se opreste la prima eroare
sql() { "${SQLCMD[@]}" -S "$SERVER" -U "$UTILIZATOR" -P "$GMOTION_PAROLA" -b "$@"; }
# un fisier scris de GMotion: incepe cu BOM, pe care sqlcmd il recunoaste la
# `-i fisier` (cum il ruleaza omul), dar nu pe intrarea standard
sql_fisier() { sed '1s/^\xEF\xBB\xBF//' "$1" | sql; }
gm() { "$GMOTION" "$@" --server "$SERVER" "${PORT[@]}" --utilizator "$UTILIZATOR"; }

rezultat() { # nume, ok|CADE, detaliu
  if [ "$2" = ok ]; then TRECUTE=$((TRECUTE + 1)); else CAZUTE=$((CAZUTE + 1)); fi
  echo "  $2    $1${3:+ — $3}"
  LINII+=("| $1 | $2 | ${3:-} |")
}

# baze noi, goale; vechile cu acelasi nume se sterg
baze_noi() {
  local b
  for b in "$@"; do
    sql <<EOF >/dev/null || return 1
IF DB_ID(N'$b') IS NOT NULL BEGIN ALTER DATABASE [$b] SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE [$b]; END
GO
CREATE DATABASE [$b];
GO
EOF
  done
}

# OBJECT_DEFINITION citeste din baza curenta: altfel un id din alta baza da NULL
definitia() { sql -d "$1" -h -1 -W -Q "SET NOCOUNT ON; SELECT OBJECT_DEFINITION(OBJECT_ID(N'$2'))" | tr -d '\r' | sed '/^$/d' | tr '\n' ' '; }

# o valoare dintr-o interogare (primul rand, spatiile de la capete scoase)
valoare() { sql -d "$1" -h -1 -W -Q "SET NOCOUNT ON; $2" | tr -d '\r' | sed '/^$/d' | head -1; }

echo "== probe pe $SERVER ($("$GMOTION" --version 2>/dev/null))"

# --- 1. deploy-ul scris de GMotion trece cu sqlcmd -b si aduce codul martorului
proba_deploy_trece() {
  baze_noi gmproba_1_ref gmproba_1_c || { rezultat "1 deploy cu sqlcmd -b" CADE "nu pot crea bazele"; return; }
  sql <<'EOF' >/dev/null
USE gmproba_1_ref;
GO
CREATE PROCEDURE dbo.p AS BEGIN SELECT 1 AS martor; END
GO
USE gmproba_1_c;
GO
CREATE PROCEDURE dbo.p AS BEGIN SELECT 2 AS vechi; END
GO
EOF
  gm deploy --referinta gmproba_1_ref --baze gmproba_1_c --mod-fisiere unul -d "$LUCRU/d1" >"$LUCRU/d1.log" 2>&1 \
    || { rezultat "1 deploy cu sqlcmd -b" CADE "gmotion deploy: $(tail -1 "$LUCRU/d1.log")"; return; }
  local f; f=$(ls "$LUCRU"/d1/*.sql | head -1)
  if ! sql_fisier "$f" >"$LUCRU/d1.sql.log" 2>&1; then
    rezultat "1 deploy cu sqlcmd -b" CADE "sqlcmd: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d1.sql.log")"; return
  fi
  case "$(definitia gmproba_1_c dbo.p)" in
    *"SELECT 1 AS martor"*) rezultat "1 deploy cu sqlcmd -b" ok ;;
    *) rezultat "1 deploy cu sqlcmd -b" CADE "dbo.p nu are codul martorului dupa deploy" ;;
  esac
}

# --- 2. garda K-DEPLOY-1: obiect schimbat de mana intre plan si rulare
proba_garda() {
  baze_noi gmproba_2_ref gmproba_2_c || { rezultat "2 garda (schimbat de la plan)" CADE "nu pot crea bazele"; return; }
  sql <<'EOF' >/dev/null
USE gmproba_2_ref;
GO
CREATE PROCEDURE dbo.p AS BEGIN SELECT 1 AS martor; END
GO
CREATE VIEW dbo.v AS SELECT 1 AS martor
GO
USE gmproba_2_c;
GO
CREATE PROCEDURE dbo.p AS BEGIN SELECT 2 AS vechi; END
GO
CREATE VIEW dbo.v AS SELECT 2 AS vechi
GO
EOF
  gm deploy --referinta gmproba_2_ref --baze gmproba_2_c --mod-fisiere unul -d "$LUCRU/d2" >"$LUCRU/d2.log" 2>&1 \
    || { rezultat "2 garda (schimbat de la plan)" CADE "gmotion deploy: $(tail -1 "$LUCRU/d2.log")"; return; }
  # cineva schimba procedura pe server dupa ce s-a scris scriptul
  sql -d gmproba_2_c -Q "ALTER PROCEDURE dbo.p AS BEGIN SELECT 3 AS de_mana; END" >/dev/null
  local f; f=$(ls "$LUCRU"/d2/*.sql | head -1)
  if sql_fisier "$f" >"$LUCRU/d2.sql.log" 2>&1; then
    rezultat "2 garda (schimbat de la plan)" CADE "sqlcmd -b a iesit cu 0 pe un obiect schimbat"; return
  fi
  if ! grep -q "s-a schimbat pe server de la plan" "$LUCRU/d2.sql.log"; then
    rezultat "2 garda (schimbat de la plan)" CADE "alt mesaj: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d2.sql.log")"; return
  fi
  # garda e per obiect (JURNAL, 2026-12-15): ce sta inaintea lui `p` in
  # script se aplica, `p` ramane cum l-a lasat omul, si nimic dupa el
  local p; p=$(definitia gmproba_2_c dbo.p)
  case "$p" in
    *"de_mana"*) rezultat "2 garda (schimbat de la plan)" ok "oprit la dbo.p, hotfix-ul pastrat" ;;
    *) rezultat "2 garda (schimbat de la plan)" CADE "dbo.p suprascris: [$p]" ;;
  esac
}

# --- 3. obiect creat cu CRLF (cum il scrie SSMS pe Windows): garda il recunoaste
proba_crlf() {
  baze_noi gmproba_3_ref gmproba_3_c || { rezultat "3 garda pe cod cu CRLF" CADE "nu pot crea bazele"; return; }
  sql <<'EOF' >/dev/null
USE gmproba_3_ref;
GO
CREATE PROCEDURE dbo.p AS BEGIN SELECT 1 AS martor; END
GO
EOF
  printf 'USE gmproba_3_c;\r\nGO\r\nCREATE PROCEDURE dbo.p AS\r\nBEGIN\r\n  SELECT 2 AS vechi;\r\nEND\r\nGO\r\n' | sql >/dev/null
  gm deploy --referinta gmproba_3_ref --baze gmproba_3_c --mod-fisiere unul -d "$LUCRU/d3" >"$LUCRU/d3.log" 2>&1 \
    || { rezultat "3 garda pe cod cu CRLF" CADE "gmotion deploy: $(tail -1 "$LUCRU/d3.log")"; return; }
  local f; f=$(ls "$LUCRU"/d3/*.sql | head -1)
  if ! sql_fisier "$f" >"$LUCRU/d3.sql.log" 2>&1; then
    rezultat "3 garda pe cod cu CRLF" CADE "sqlcmd: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d3.sql.log")"; return
  fi
  case "$(definitia gmproba_3_c dbo.p)" in
    *"SELECT 1 AS martor"*) rezultat "3 garda pe cod cu CRLF" ok ;;
    *) rezultat "3 garda pe cod cu CRLF" CADE "dbo.p nu are codul martorului" ;;
  esac
}

# --- 4. procedura semnata in tinta apare in avertismente (K-DEPLOY-13)
proba_semnata() {
  baze_noi gmproba_4_ref gmproba_4_c || { rezultat "4 procedura semnata" CADE "nu pot crea bazele"; return; }
  sql <<'EOF' >/dev/null
USE gmproba_4_ref;
GO
CREATE PROCEDURE dbo.p AS SELECT 1 AS martor
GO
USE gmproba_4_c;
GO
CREATE PROCEDURE dbo.p AS SELECT 2 AS vechi
GO
CREATE CERTIFICATE gmproba_cert ENCRYPTION BY PASSWORD = 'Gm-Proba-Cert-1' WITH SUBJECT = 'gmotion proba';
GO
ADD SIGNATURE TO dbo.p BY CERTIFICATE gmproba_cert WITH PASSWORD = 'Gm-Proba-Cert-1';
GO
EOF
  gm deploy --referinta gmproba_4_ref --baze gmproba_4_c -d "$LUCRU/d4" >"$LUCRU/d4.log" 2>&1 \
    || { rezultat "4 procedura semnata" CADE "gmotion deploy: $(tail -1 "$LUCRU/d4.log")"; return; }
  if grep -q "dbo.p e semnat" "$LUCRU/d4.log"; then
    rezultat "4 procedura semnata" ok "avertisment dat"
  else
    rezultat "4 procedura semnata" CADE "niciun avertisment pentru dbo.p semnat"
  fi
}

# --- 5. numele bazelor fara majuscule (K-CLI-15)
proba_majuscule() {
  baze_noi gmproba_5_Ref gmproba_5_Client || { rezultat "5 baze fara majuscule" CADE "nu pot crea bazele"; return; }
  sql <<'EOF' >/dev/null
USE gmproba_5_Ref;
GO
CREATE PROCEDURE dbo.p AS SELECT 1 AS martor
GO
USE gmproba_5_Client;
GO
CREATE PROCEDURE dbo.p AS SELECT 2 AS vechi
GO
EOF
  if gm compara --referinta gmproba_5_ref --baze GMPROBA_5_CLIENT >"$LUCRU/d5.log" 2>&1 \
     && grep -q "dbo.p" "$LUCRU/d5.log"; then
    rezultat "5 baze fara majuscule" ok
  else
    rezultat "5 baze fara majuscule" CADE "$(grep -m1 'GM-' "$LUCRU/d5.log" || tail -1 "$LUCRU/d5.log")"
  fi
}

# --- 6. obiect nou de fiecare fel: ciotul (IF OBJECT_ID ... EXEC) si ALTER
# merg pe orice versiune (forma de 2008, Mihai 2026-12-16); scriptul rulat a
# doua oara trece (garda recunoaste ce a deployat)
proba_obiecte_noi() {
  local n="6 obiect nou de fiecare fel"
  baze_noi gmproba_6_ref gmproba_6_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  local tabele='CREATE TABLE dbo.T (a INT);
GO
CREATE VIEW dbo.vT AS SELECT a FROM dbo.T;
GO'
  sql <<SQL >/dev/null
USE gmproba_6_ref;
GO
$tabele
CREATE PROCEDURE dbo.p AS SELECT 1 AS martor_p
GO
CREATE VIEW dbo.v AS SELECT 1 AS martor_v
GO
CREATE FUNCTION dbo.fn() RETURNS INT AS BEGIN RETURN 1 /* martor_fn */ END
GO
CREATE FUNCTION dbo.fi(@x INT) RETURNS TABLE AS RETURN SELECT @x AS martor_fi
GO
CREATE FUNCTION dbo.ft() RETURNS @t TABLE (martor_ft INT) AS BEGIN INSERT @t VALUES (1) RETURN END
GO
CREATE TRIGGER dbo.tr ON dbo.T AFTER INSERT, DELETE AS SET NOCOUNT ON /* martor_tr */
GO
CREATE TRIGGER dbo.ti ON dbo.vT INSTEAD OF INSERT AS INSERT dbo.T SELECT a FROM inserted /* martor_ti */
GO
USE gmproba_6_c;
GO
$tabele
SQL
  gm deploy --referinta gmproba_6_ref --baze gmproba_6_c --mod-fisiere unul -d "$LUCRU/d6" >"$LUCRU/d6.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d6.log")"; return; }
  local f; f=$(ls "$LUCRU"/d6/*.sql | head -1)
  if grep -qi "OR ALTER\|SHA2_256" "$f"; then rezultat "$n" CADE "scriptul are CREATE OR ALTER / SHA2_256"; return; fi
  local i
  for i in 1 2; do
    if ! sql_fisier "$f" >"$LUCRU/d6.sql.$i.log" 2>&1; then
      rezultat "$n" CADE "rularea $i: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d6.sql.$i.log")"; return
    fi
  done
  local o tip asteptat def
  for o in p:P v:V fn:FN fi:IF ft:TF tr:TR ti:TR; do
    asteptat=${o#*:}; o=${o%%:*}
    tip=$(valoare gmproba_6_c "SELECT RTRIM(type) FROM sys.objects WHERE object_id = OBJECT_ID(N'dbo.$o')")
    def=$(definitia gmproba_6_c "dbo.$o")
    if [ "$tip" != "$asteptat" ]; then rezultat "$n" CADE "dbo.$o are tipul [$tip], nu $asteptat"; return; fi
    case "$def" in
      *"martor_$o"*) ;;
      *) rezultat "$n" CADE "dbo.$o nu are codul martorului: [$def]"; return ;;
    esac
  done
  # triggerele chiar lucreaza: INSTEAD OF pe view scrie in tabel
  sql -d gmproba_6_c -Q "INSERT dbo.vT VALUES (7)" >/dev/null 2>&1
  if [ "$(valoare gmproba_6_c "SELECT COUNT(*) FROM dbo.T WHERE a = 7")" != 1 ]; then
    rezultat "$n" CADE "triggerul INSTEAD OF nu a scris in dbo.T"; return
  fi
  rezultat "$n" ok "P, V, FN, IF, TF, TR (AFTER, INSTEAD OF); rulat de doua ori"
}

# --- 7. drepturile date pe un obiect existent raman dupa deploy (ALTER, nu DROP)
proba_drepturi() {
  local n="7 drepturile (GRANT) raman"
  baze_noi gmproba_7_ref gmproba_7_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  sql <<'SQL' >/dev/null
USE gmproba_7_ref;
GO
CREATE PROCEDURE dbo.p AS SELECT 1 AS martor
GO
USE gmproba_7_c;
GO
CREATE PROCEDURE dbo.p AS SELECT 2 AS vechi
GO
CREATE USER gmproba_u WITHOUT LOGIN;
GRANT EXECUTE ON dbo.p TO gmproba_u;
GO
SQL
  gm deploy --referinta gmproba_7_ref --baze gmproba_7_c --mod-fisiere unul -d "$LUCRU/d7" >"$LUCRU/d7.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d7.log")"; return; }
  local f; f=$(ls "$LUCRU"/d7/*.sql | head -1)
  if ! sql_fisier "$f" >"$LUCRU/d7.sql.log" 2>&1; then
    rezultat "$n" CADE "sqlcmd: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d7.sql.log")"; return
  fi
  case "$(definitia gmproba_7_c dbo.p)" in
    *"SELECT 1 AS martor"*) ;;
    *) rezultat "$n" CADE "dbo.p nu are codul martorului"; return ;;
  esac
  local drept
  drept=$(valoare gmproba_7_c "SELECT COUNT(*) FROM sys.database_permissions WHERE major_id = OBJECT_ID(N'dbo.p') AND permission_name = 'EXECUTE' AND state = 'G' AND grantee_principal_id = USER_ID(N'gmproba_u')")
  if [ "$drept" = 1 ]; then rezultat "$n" ok "GRANT EXECUTE pastrat"
  else rezultat "$n" CADE "GRANT EXECUTE pierdut ($drept)"; fi
}

# --- 8. revenirea: obiectul existent revine la codul vechi, cel nou dispare
proba_revenire() {
  local n="8 revenirea reface si sterge"
  baze_noi gmproba_8_ref gmproba_8_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  sql <<'SQL' >/dev/null
USE gmproba_8_ref;
GO
CREATE PROCEDURE dbo.p AS SELECT 1 AS martor
GO
CREATE FUNCTION dbo.f() RETURNS TABLE AS RETURN SELECT 1 AS nou
GO
USE gmproba_8_c;
GO
CREATE PROCEDURE dbo.p AS SELECT 2 AS vechi
GO
SQL
  gm deploy --referinta gmproba_8_ref --baze gmproba_8_c --mod-fisiere unul -d "$LUCRU/d8" >"$LUCRU/d8.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d8.log")"; return; }
  local f r; f=$(ls "$LUCRU"/d8/*.sql | head -1); r=$(ls "$LUCRU"/d8/revenire/*.sql | head -1)
  if ! sql_fisier "$f" >"$LUCRU/d8.sql.log" 2>&1; then
    rezultat "$n" CADE "deploy: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d8.sql.log")"; return
  fi
  if [ "$(valoare gmproba_8_c "SELECT OBJECT_ID(N'dbo.f')")" = NULL ]; then
    rezultat "$n" CADE "deploy-ul n-a creat dbo.f"; return
  fi
  if ! sql_fisier "$r" >"$LUCRU/d8.rev.log" 2>&1; then
    rezultat "$n" CADE "revenire: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d8.rev.log")"; return
  fi
  case "$(definitia gmproba_8_c dbo.p)" in
    *"SELECT 2 AS vechi"*) ;;
    *) rezultat "$n" CADE "dbo.p nu are codul vechi dupa revenire"; return ;;
  esac
  if [ "$(valoare gmproba_8_c "SELECT OBJECT_ID(N'dbo.f')")" != NULL ]; then
    rezultat "$n" CADE "dbo.f a ramas dupa revenire"; return
  fi
  rezultat "$n" ok "dbo.p refacut, dbo.f sters"
}

# --- 9. obiect peste 8000 de octeti: garda (HASHBYTES pe bucati) il recunoaste
proba_obiect_mare() {
  local n="9 obiect mai mare de 8000 de octeti"
  baze_noi gmproba_9_ref gmproba_9_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  local umplutura; umplutura=$(printf -- '-- %0100d\n' $(seq 1 90))
  { echo "USE gmproba_9_ref;"; echo "GO"
    echo "CREATE PROCEDURE dbo.p AS"; echo "$umplutura"; echo "SELECT 1 AS martor"; echo "GO"
    echo "USE gmproba_9_c;"; echo "GO"
    echo "CREATE PROCEDURE dbo.p AS"; echo "$umplutura"; echo "SELECT 2 AS vechi"; echo "GO"
  } | sql >/dev/null
  local marime; marime=$(valoare gmproba_9_c "SELECT DATALENGTH(OBJECT_DEFINITION(OBJECT_ID(N'dbo.p')))")
  [ "${marime:-0}" -gt 8000 ] || { rezultat "$n" CADE "obiectul are doar $marime octeti"; return; }
  gm deploy --referinta gmproba_9_ref --baze gmproba_9_c --mod-fisiere unul -d "$LUCRU/d9" >"$LUCRU/d9.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d9.log")"; return; }
  local f i; f=$(ls "$LUCRU"/d9/*.sql | head -1)
  for i in 1 2; do
    if ! sql_fisier "$f" >"$LUCRU/d9.sql.$i.log" 2>&1; then
      rezultat "$n" CADE "rularea $i: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d9.sql.$i.log")"; return
    fi
  done
  # sqlcmd taie la afisare textele lungi: comparatia se face pe server
  if [ "$(valoare gmproba_9_c "SELECT CASE WHEN OBJECT_DEFINITION(OBJECT_ID(N'dbo.p')) LIKE N'%SELECT 1 AS martor%' THEN 1 ELSE 0 END")" = 1 ]; then
    rezultat "$n" ok "$marime octeti; trecut de garda de doua ori"
  else
    rezultat "$n" CADE "dbo.p nu are codul martorului"
  fi
}

# --- 10. garda declansata opreste si ciotul (EXEC sub SET NOEXEC ON nu ruleaza)
proba_garda_opreste_ciotul() {
  local n="10 garda opreste si ciotul"
  baze_noi gmproba_10_ref gmproba_10_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  sql <<'SQL' >/dev/null
USE gmproba_10_ref;
GO
CREATE PROCEDURE dbo.a AS SELECT 1 AS martor
GO
CREATE PROCEDURE dbo.z AS EXEC dbo.a
GO
USE gmproba_10_c;
GO
CREATE PROCEDURE dbo.a AS SELECT 2 AS vechi
GO
SQL
  gm deploy --referinta gmproba_10_ref --baze gmproba_10_c --mod-fisiere unul -d "$LUCRU/d10" >"$LUCRU/d10.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d10.log")"; return; }
  sql -d gmproba_10_c -Q "ALTER PROCEDURE dbo.a AS SELECT 3 AS de_mana" >/dev/null
  local f; f=$(ls "$LUCRU"/d10/*.sql | head -1)
  if sql_fisier "$f" >"$LUCRU/d10.sql.log" 2>&1; then
    rezultat "$n" CADE "sqlcmd -b a iesit cu 0"; return
  fi
  if [ "$(valoare gmproba_10_c "SELECT OBJECT_ID(N'dbo.z')")" != NULL ]; then
    rezultat "$n" CADE "dbo.z (ciot sau cod) a aparut dupa garda"; return
  fi
  rezultat "$n" ok "oprit la dbo.a, dbo.z necreat"
}

# --- 11. ciot ramas (ALTER cazut): deploy-ul se opreste, revenirea il sterge
proba_ciot_ramas() {
  local n="11 ciot ramas, sters de revenire"
  baze_noi gmproba_11_ref gmproba_11_c || { rezultat "$n" CADE "nu pot crea bazele"; return; }
  sql <<'SQL' >/dev/null
USE gmproba_11_ref;
GO
CREATE TABLE dbo.T2 (a INT);
GO
CREATE VIEW dbo.v AS SELECT a AS martor FROM dbo.T2
GO
SQL
  gm deploy --referinta gmproba_11_ref --baze gmproba_11_c --mod-fisiere unul -d "$LUCRU/d11" >"$LUCRU/d11.log" 2>&1 \
    || { rezultat "$n" CADE "gmotion deploy: $(tail -1 "$LUCRU/d11.log")"; return; }
  local f r; f=$(ls "$LUCRU"/d11/*.sql | head -1); r=$(ls "$LUCRU"/d11/revenire/*.sql | head -1)
  if sql_fisier "$f" >"$LUCRU/d11.sql.log" 2>&1; then
    rezultat "$n" CADE "deploy-ul a trecut fara dbo.T2"; return
  fi
  case "$(definitia gmproba_11_c dbo.v)" in
    *gmotion_ciot*) ;;
    *) rezultat "$n" CADE "nu a ramas ciotul: [$(definitia gmproba_11_c dbo.v)]"; return ;;
  esac
  if ! sql_fisier "$r" >"$LUCRU/d11.rev.log" 2>&1; then
    rezultat "$n" CADE "revenire: $(grep -m1 -i 'msg\|GMotion' "$LUCRU/d11.rev.log")"; return
  fi
  if [ "$(valoare gmproba_11_c "SELECT OBJECT_ID(N'dbo.v')")" != NULL ]; then
    rezultat "$n" CADE "ciotul a ramas dupa revenire"; return
  fi
  rezultat "$n" ok "deploy oprit, ciotul sters de revenire"
}

proba_deploy_trece
proba_garda
proba_crlf
proba_semnata
proba_majuscule
proba_obiecte_noi
proba_drepturi
proba_revenire
proba_obiect_mare
proba_garda_opreste_ciotul
proba_ciot_ramas

echo "== $TRECUTE trecute, $CAZUTE cazute"
if [ -n "${RAPORT:-}" ]; then
  {
    echo "### Probe pe SQL Server real"
    echo
    echo "$TRECUTE trecute, $CAZUTE cazute ($("$GMOTION" --version 2>/dev/null))."
    echo
    echo "| Proba | Rezultat | Detaliu |"
    echo "|---|---|---|"
    printf '%s\n' "${LINII[@]}"
  } > "$RAPORT"
fi
[ "$CAZUTE" -eq 0 ]
