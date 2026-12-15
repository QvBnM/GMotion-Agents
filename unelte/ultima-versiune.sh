#!/usr/bin/env bash
# Care e ultima versiune a proiectului: branch-ul de pe remote cu cel mai nou
# commit, si unde e branch-ul curent fata de el.
#
# Cauza de eroare proprie: doua sesiuni au lucrat in paralel pe branch-uri
# pornite din acelasi punct, iar una a lucrat (si a auditat) pe o versiune
# veche fara sa stie (2026-11-23). Primul pas la pornire, inainte de orice.
#
#   unelte/ultima-versiune.sh
#
# `origin/main` intra in socoteala: e punctul de integrare (doar prin PR, cu
# merge commit; JURNAL.md, 2026-12-14). Dupa un merge el e ultima versiune,
# iar branch-ul unit ii e stramos, deci nu apare ca lucru paralel.
#
# Remote-ul e cel care arata spre GMotion-Agents, nu neaparat `origin`: intr-un
# checkout vechi `origin` e GMotion-rust (parasit), iar lucrul paralel din
# GMotion-Agents era invizibil, cu „Esti pe varf" (audit Kamikaze,
# K-LIVRARE-11). Fara un asemenea remote, `origin`.
set -uo pipefail
cd "$(dirname "$0")/.."

R="$(git remote -v | awk 'tolower($2) ~ /gmotion-agents(\.git)?\/?$/ {print $1; exit}')"
R="${R:-origin}"
echo "Remote: $R ($(git remote get-url "$R" 2>/dev/null))"

if ! git fetch --prune --quiet "$R" 2>/dev/null; then
  echo "ATENTIE: git fetch a esuat; lista de mai jos poate fi veche."
fi

curent="$(git rev-parse --abbrev-ref HEAD)"
echo "Branch-uri pe $R, cel mai nou primul:"
git for-each-ref --sort=-committerdate \
  --format='  %(committerdate:short) %(committerdate:relative)  %(refname:short)  %(subject)' \
  "refs/remotes/$R" | grep -Ev " $R/HEAD(\$|  )" | head -8

cel_nou="$(git for-each-ref --sort=-committerdate --format='%(refname:short)' "refs/remotes/$R" \
  | grep -Fvx -e "$R/HEAD" -e "$R" | head -1)"
echo
echo "Ultima versiune: ${cel_nou#"$R"/}"
echo "Branch curent:   $curent"

if [ "$R/$curent" = "$cel_nou" ] || [ "$curent" = "${cel_nou#"$R"/}" ]; then
  in_urma="$(git rev-list --count "HEAD..$cel_nou")"
  if [ "$in_urma" -gt 0 ]; then
    echo "ATENTIE: esti cu $in_urma commit-uri in urma: git pull $R $curent"
  else
    echo "Esti pe branch-ul cel mai nou dupa data."
  fi
else
  lipsesc="$(git rev-list --count "HEAD..$cel_nou")"
  in_plus="$(git rev-list --count "$cel_nou..HEAD")"
  if [ "$lipsesc" = 0 ] && [ "$in_plus" = 0 ]; then
    # acelasi commit sub alt nume: branch-ul curent a fost dus pe varf
    echo "Acelasi commit ca ${cel_nou#"$R"/}, doar sub alt nume. Esti pe varf."
  else
    echo "ATENTIE: NU lucrezi pe ultima versiune."
    echo "  ${cel_nou#"$R"/} are $lipsesc commit-uri care nu sunt aici;"
    echo "  aici sunt $in_plus commit-uri care nu sunt acolo."
    echo "  Spune-i utilizatorului inainte de orice lucru: de unde se porneste,"
    echo "  si daca branch-urile trebuie unite."
  fi
fi

# alte branch-uri cu munca neadusa in ultima versiune (lucru in paralel):
# atunci nu exista o singura „ultima versiune", ci doua jumatati de munca
paralel=0
for b in $(git for-each-ref --format='%(refname:short)' "refs/remotes/$R" | grep -Fvx -e "$R/HEAD" -e "$R"); do
  [ "$b" = "$cel_nou" ] && continue
  n="$(git rev-list --count "$cel_nou..$b")"
  baza="$(git merge-base "$cel_nou" "$b" 2>/dev/null)"
  # branch-urile fara istoric comun (fork-uri vechi) nu sunt lucru paralel
  if [ -n "$baza" ] && [ "$n" -gt 0 ]; then
    echo "LUCRU PARALEL: ${b#"$R"/} are $n commit-uri care nu sunt in ${cel_nou#"$R"/}."
    paralel=1
  fi
done
if [ "$paralel" = 1 ]; then
  echo
  echo "ATENTIE: munca e impartita pe mai multe branch-uri neunite; cel mai nou"
  echo "dupa data NU le contine pe toate. Spune-i utilizatorului si cere-i sa"
  echo "aleaga: se unesc intai, sau se lucreaza pe unul anume. Nu porni de pe"
  echo "unul la intamplare."
  exit 2
fi
