# Care e ultima versiune a proiectului (Windows / PowerShell). Vezi
# unelte/ultima-versiune.sh pentru motiv.
#
# `main` intra in socoteala: e punctul de integrare (doar prin PR, cu
# merge commit; JURNAL.md, 2026-12-14).
#
# Remote-ul e cel care arata spre GMotion-Agents, nu neaparat `origin` (intr-un
# checkout vechi `origin` e GMotion-rust); fara unul, `origin`. Iese cu 2 la
# lucru paralel, ca varianta bash: pasul 0 din AGENTS.md se bazeaza pe asta
# (audit Kamikaze, K-LIVRARE-11).
#
#   .\unelte\ultima-versiune.ps1
Set-Location (Join-Path $PSScriptRoot "..")
$R = git remote -v | ForEach-Object { $p = $_ -split '\s+'; if ($p[1] -match '(?i)gmotion-agents(\.git)?/?$') { $p[0] } } |
  Select-Object -First 1
if (-not $R) { $R = 'origin' }
Write-Host "Remote: $R ($(git remote get-url $R))"
git fetch --prune --quiet $R
if ($LASTEXITCODE -ne 0) { Write-Host "ATENTIE: git fetch a esuat; lista poate fi veche." }

$curent = git rev-parse --abbrev-ref HEAD
Write-Host "Branch-uri pe $R, cel mai nou primul:"
git for-each-ref --sort=-committerdate --count=9 `
  --format='  %(committerdate:short) %(committerdate:relative)  %(refname:short)  %(subject)' `
  "refs/remotes/$R" | Where-Object { $_ -notmatch (' ' + [regex]::Escape($R) + '/HEAD(\s|$)') } | Select-Object -First 8

$celNou = git for-each-ref --sort=-committerdate --format='%(refname:short)' "refs/remotes/$R" |
  Where-Object { $_ -ne "$R/HEAD" -and $_ -ne $R } | Select-Object -First 1
$numeNou = $celNou.Substring($R.Length + 1)
Write-Host ""
Write-Host "Ultima versiune: $numeNou"
Write-Host "Branch curent:   $curent"
if ($curent -eq $numeNou) {
  $inUrma = git rev-list --count "HEAD..$celNou"
  if ([int]$inUrma -gt 0) { Write-Host "ATENTIE: esti cu $inUrma commit-uri in urma: git pull $R $curent" }
  else { Write-Host "Esti pe branch-ul cel mai nou dupa data." }
} else {
  $lipsesc = git rev-list --count "HEAD..$celNou"
  $inPlus = git rev-list --count "$celNou..HEAD"
  if ([int]$lipsesc -eq 0 -and [int]$inPlus -eq 0) {
    Write-Host "Acelasi commit ca $numeNou, doar sub alt nume. Esti pe varf."
  } else {
    Write-Host "ATENTIE: NU lucrezi pe ultima versiune. $numeNou are $lipsesc commit-uri care nu sunt aici."
    Write-Host "Ca sa treci pe ea:  git checkout $numeNou ; git pull $R $numeNou"
  }
}

# lucru paralel: alte branch-uri cu commit-uri care nu sunt in cel mai nou
$paralel = $false
foreach ($b in (git for-each-ref --format='%(refname:short)' "refs/remotes/$R" | Where-Object { $_ -ne "$R/HEAD" -and $_ -ne $R -and $_ -ne $celNou })) {
  $baza = git merge-base $celNou $b 2>$null
  $n = git rev-list --count "$celNou..$b"
  if ($baza -and [int]$n -gt 0) {
    Write-Host "LUCRU PARALEL: $($b.Substring($R.Length + 1)) are $n commit-uri care nu sunt in $numeNou."
    $paralel = $true
  }
}
if ($paralel) {
  Write-Host ""
  Write-Host "ATENTIE: munca e impartita pe mai multe branch-uri neunite; cel mai nou dupa data NU le contine pe toate."
  Write-Host "Spune-i utilizatorului si cere-i sa aleaga: se unesc intai, sau se lucreaza pe unul anume."
  exit 2
}
exit 0
