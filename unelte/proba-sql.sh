#!/usr/bin/env bash
# Probele pe SQL Server real: ce ii cereai lui Mihai sa ruleze de mana
# (garda deploy-ului, procedura semnata, numele bazelor fara majuscule,
# sqlcmd -b pe scriptul scris de GMotion). Le ruleaza testerul din CI
# (`.github/workflows/echipa.yml`) pe un SQL Server din container, si oricine
# local, pe orice server de proba.
#
#   GMOTION_PAROLA=... unelte/proba-sql.sh --server localhost --utilizator sa
#
# `--port` (optional) e portul pe care il vede gmotion; sqlcmd primeste doar
# `--server`, fiindca in CI ruleaza in containerul serverului, pe portul lui.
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

SERVER=""; UTILIZATOR=""; PORT=""
while [ $# -gt 0 ]; do
  case "$1" in
    --server) SERVER="$2"; shift 2 ;;
    --utilizator) UTILIZATOR="$2"; shift 2 ;;
    --port) PORT="$2"; shift 2 ;;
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
gm() { "$GMOTION" "$@" --server "$SERVER" ${PORT:+--port "$PORT"} --utilizator "$UTILIZATOR"; }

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

proba_deploy_trece
proba_garda
proba_crlf
proba_semnata
proba_majuscule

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
