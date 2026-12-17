#!/usr/bin/env bash
# Carlig `SessionStart`: ruleaza pasii 0 si 4 din AGENTS.md (care e ultima
# versiune, si harta codului), in loc sa-i reaminteasca. Iesirea lui intra in
# contextul sesiunii, deci e scurta dinadins: doar verdictul.
#
# Categoria de bug: un pas de pornire sarit. S-a lucrat si s-a auditat o zi
# intreaga pe o versiune veche (2026-11-23) fiindca pasul 0 nu s-a facut.
set -uo pipefail
cd "$(dirname "$0")/.."

echo "== Pornire GMotion (carlig; AGENTS.md sectiunea 0, pasii 0 si 4)"

if command -v python3 >/dev/null 2>&1; then
  python3 -I unelte/harta-cod.py 2>&1 | tail -1
else
  echo "HARTA-COD.md: NEGENERAT (python3 lipseste) — pasul 4 ramane de facut cu mana."
fi

ies="$(bash unelte/ultima-versiune.sh 2>&1)"; cod=$?
# verdictul, fara blocul lung de la final: ce e de facut se spune mai jos.
printf '%s\n' "$ies" | grep -E '^(Ultima versiune|Branch curent|Esti pe|Acelasi commit|LUCRU PARALEL)|^ATENTIE: (NU lucrezi|esti cu|git fetch)|^  .*commit-uri'
if [ "$cod" = 2 ]; then
  echo "Pasul 0 cere o alegere: spune-i utilizatorului INAINTE de orice lucru"
  echo "de unde se porneste si daca branch-urile trebuie unite."
fi

echo "Mai ramane: STARE.md, etapa activa din etape/, apoi unelte/verifica.sh."
exit 0
