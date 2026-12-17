#!/usr/bin/env bash
# Poarta. Nimic nu se commiteaza daca asta nu e verde.
#
# Ruleaza toate verificarile, apoi raporteaza. NU se opreste la prima eroare:
# vrei sa vezi tot ce e rupt intr-o singura rulare, nu sa reporneasca de zece
# ori. Verificarile care nu pot rula (lipseste `node`, lipseste tinta wasm) sunt
# raportate explicit ca SARIT — citeste iesirea, nu doar codul de retur.
#
#   unelte/verifica.sh            tot
#   unelte/verifica.sh rapid      fara wasm si fara conformitatea Python/JS
set -uo pipefail

RADACINA="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$RADACINA"
MOD="${1:-tot}"

ROSU=$'\033[31m'; VERDE=$'\033[32m'; GALBEN=$'\033[33m'; GRI=$'\033[90m'; ZERO=$'\033[0m'
if [ ! -t 1 ]; then ROSU=; VERDE=; GALBEN=; GRI=; ZERO=; fi

ESECURI=(); SARITE=()

pas()    { printf '%s  ok    %s%s\n'   "$VERDE"  "$1" "$ZERO"; }
cade()   { printf '%s  CADE  %s%s\n'   "$ROSU"   "$1" "$ZERO"; ESECURI+=("$1"); }
sare()   { printf '%s  sarit %s — %s%s\n' "$GALBEN" "$1" "$2" "$ZERO"; SARITE+=("$1: $2"); }
titlu()  { printf '\n%s== %s%s\n' "$GRI" "$1" "$ZERO"; }

# Ruleaza o comanda; la esec arata iesirea.
ruleaza() {
  local nume="$1"; shift
  local ies
  if ies="$("$@" 2>&1)"; then pas "$nume"; else cade "$nume"; printf '%s\n' "$ies" | sed 's/^/      /'; fi
}

# `--locked` pe fiecare comanda cargo care rezolva dependentele, ca in CI: un
# Cargo.toml schimbat fara Cargo.lock trecea poarta (cargo rescria lock-ul
# local) si cadea abia in CI (audit Kamikaze, K-LIVRARE-20).

# ---------------------------------------------------------------- 1. format
titlu "format"
if command -v cargo >/dev/null; then
  ruleaza "cargo fmt --check" cargo fmt --manifest-path rust/Cargo.toml --all -- --check
else
  sare "cargo fmt" "cargo nu e instalat"
fi

# ---------------------------------------------------------------- 2. clippy
titlu "clippy"
if command -v cargo >/dev/null; then
  ruleaza "clippy -D warnings" cargo clippy --locked --manifest-path rust/Cargo.toml --all-targets --all-features -- -D warnings
else
  sare "clippy" "cargo nu e instalat"
fi

# Avertismentele compilatorului Slint (`.slint`) nu le vede clippy: apar
# doar cand build.rs al ferestrei ruleaza din nou, ca `warning: gmotion-
# fereastra@...`. Un fisier `.slint` atins il face sa ruleze; orice
# avertisment pica poarta (o proprietate depreciata a ajuns asa la Mihai,
# 2026-11-19, iar o bucla de layout „poate cadea la rulare").
avertismente_slint() {
  # `touch` pe un fisier urmarit: nu-i schimba continutul, doar mtime-ul, ca
  # `build.rs` sa reruleze. Doua rulari in paralel pe acelasi repo isi
  # reconstruiesc deci reciproc `gmotion-fereastra` (D-13, auditul
  # 2026-11-23); nu se poate altfel fara sa ocolim cache-ul cargo.
  touch rust/fereastra/ui/fereastra.slint
  local ies
  ies="$(cargo build --locked --manifest-path rust/Cargo.toml -p gmotion-fereastra 2>&1)" || { printf '%s\n' "$ies"; return 1; }
  if printf '%s\n' "$ies" | grep -q "^warning: gmotion-fereastra@"; then
    printf '%s\n' "$ies" | grep "^warning: gmotion-fereastra@" | head -20
    return 1
  fi
}
if command -v cargo >/dev/null; then
  ruleaza "fara avertismente Slint" avertismente_slint
else
  sare "avertismente Slint" "cargo nu e instalat"
fi

# ---------------------------------------------------------------- 3. teste
titlu "teste"
if command -v cargo >/dev/null; then
  # RUST_BACKTRACE=0: un backtrace are 20+ randuri si ar impinge afara
  # celelalte teste cazute. Cine vrea urma reruleaza testul de mana.
  ies="$(RUST_BACKTRACE=0 cargo test --locked --manifest-path rust/Cargo.toml --all 2>&1)"
  if [ $? -eq 0 ]; then
    # Din rezumatele `test result:`, nu din randurile `test ... ok`: jurnalul
    # testelor se poate intercala pe acelasi rand si numaratoarea ar varia.
    pas "cargo test ($(printf '%s' "$ies" | sed -nE 's/^test result: ok\. ([0-9]+) passed.*/\1/p' | awk '{s+=$1} END {print s+0}') teste)"
  else
    # Se scot randurile care nu explica nimic (`test ... ok`, `running N
    # tests`, rezumatele verzi), si se tipareste restul. Invers — un filtru
    # care alege ce sa pastreze — a lasat afara exact mesajul erorii: cele
    # sute de `test ... ok` au umplut `head -40` inainte de `---- ... stdout`,
    # si o poarta rosie nu s-a putut diagnostica din iesirea ei (2026-12-05).
    cade "cargo test"
    printf '%s\n' "$ies" \
      | grep -vE '^(test [^ ]+ \.\.\. ok|running [0-9]+ tests?| +(Compiling|Finished|Running|Doc-tests) |$|test result: ok\.|note: run with )' \
      | sed 's/^/      /' | head -60
  fi
else
  sare "cargo test" "cargo nu e instalat"
fi

# ---------------------------------------------------------------- 4. wasm
# `core` trebuie sa mearga pe wasm. Daca nu merge, backendul si editorul live
# nu mai pot folosi acelasi motor — adica exact bug-ul din v3.4, reintrodus.
titlu "tinta wasm (core nu are I/O)"
if [ "$MOD" = rapid ]; then
  sare "wasm32" "mod rapid"
elif ! command -v cargo >/dev/null; then
  sare "wasm32" "cargo nu e instalat"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  sare "wasm32" "tinta lipseste: rustup target add wasm32-unknown-unknown"
else
  ruleaza "core compileaza pe wasm32" cargo build --locked --manifest-path rust/Cargo.toml -p gmotion-core --target wasm32-unknown-unknown
fi

# Compilarea pe wasm32 **nu** dovedeste „fara I/O": `std::fs`, `std::net` si
# `std::process` exista si acolo, ca stub-uri care cad abia la rulare, deci un
# `std::fs::read_to_string` in `core` trecea verde (auditul 2026-11-23).
# Regula sta in `rust/core/clippy.toml` (disallowed-methods/types/macros) si
# o aplica pasul clippy de mai sus, pe cod, nu pe text: regex-ul de dinainte
# scapa `use std::{fs, io}`, `use std::*`, `extern crate std as s` si orice
# linie cu `//` intr-un sir (audit Kamikaze, K-LIVRARE-9). Aici se probeaza
# ca regulile chiar prind formele astea, pe un crate de proba, si ca `core`
# nu le opreste cu un `allow`.
core_fara_io() {
  local proba="$RADACINA/rust/target/proba-core-fara-io"
  mkdir -p "$proba/src"
  printf '[package]\nname = "proba-core-fara-io"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n' > "$proba/Cargo.toml"
  # o forma pe linie; fiecare linie de dupa `use`-uri trebuie prinsa
  cat > "$proba/src/lib.rs" <<'RS'
#![allow(unused_imports)]
extern crate std as s;
use std::{fs, io::Read};
use std::*;
pub fn a() { let _ = fs::read("x"); }
pub fn b() { let _u = "http://x"; let _ = s::fs::read_to_string("y"); }
pub fn c() -> Option<std::fs::File> { None }
pub fn d() -> &'static str { include_str!("lib.rs") }
pub fn e() { let _ = env::var("A"); }
pub fn f() { let _ = time::SystemTime::now(); }
pub fn g() { println!("x"); }
pub fn h() { let _ = process::Command::new("x"); }
pub fn i() { let _ = net::TcpStream::connect("a:1"); }
RS
  local ies lipsa=""
  ies="$(CLIPPY_CONF_DIR="$RADACINA/rust/core" CARGO_TARGET_DIR="$proba/target" \
    cargo clippy --quiet --manifest-path "$proba/Cargo.toml" --message-format=short -- -D warnings 2>&1)"
  for n in 5 6 7 8 9 10 11 12 13; do
    printf '%s\n' "$ies" | grep -qE "^src/lib\.rs:$n:[0-9]+: error: use of a disallowed" || lipsa="$lipsa $n"
  done
  if [ -n "$lipsa" ]; then
    printf 'rust/core/clippy.toml nu prinde liniile%s din proba:\n' "$lipsa"
    printf '%s\n' "$ies" | head -20
    return 1
  fi
  # un `allow` in core (sau in [lints]) ar opri regula in tacere
  if grep -rnE '(allow|expect)[[:space:]]*\(.*clippy::(all|style|disallowed_)' rust/core/src \
     || grep -nE 'disallowed_|^[[:space:]]*(all|style)[[:space:]]*=' rust/core/Cargo.toml rust/Cargo.toml; then
    printf 'regulile din rust/core/clippy.toml sunt oprite mai sus; `core` nu are voie cu I/O (AGENTS.md 3)\n'
    return 1
  fi
}
if command -v cargo >/dev/null; then
  ruleaza "core nu atinge I/O (clippy.toml prinde formele ocolite)" core_fara_io
else
  sare "core nu atinge I/O" "cargo nu e instalat"
fi

# ---------------------------------------------------------------- 5. tinta Windows
# Tinta reala de rulare e Windows, dar dezvoltarea se face pe Linux. Codul
# `#[cfg(windows)]` — DPAPI, auth integrata, apeluri Win32 — nu e nici compilat
# nici vazut de clippy aici, deci s-ar strica fara sa se observe pana la build
# pe Windows. `cargo check` pe tinta nu cere linker, doar biblioteca standard.
#
# `ring` (TLS-ul actualizarii, JURNAL 2026-12-16) are cod C, compilat de
# build.rs si la `cargo check`. Pe Linux nu exista `cl.exe` si nici headerele
# Windows: il compilam cu `clang-cl` in modul fara biblioteca C a lui ring
# (`RING_CORE_NOSTDLIBINC`), plus un `stdlib.h` de o linie pentru
# `_byteswap_ulong`. Obiectele astea nu se leaga niciodata (check nu
# linkeaza); exe-urile adevarate le compileaza CI-ul cu MSVC.
cc_pentru_msvc() {
  local cl lib d
  cl="$(command -v clang-cl || ls /usr/lib/llvm-*/bin/clang-cl 2>/dev/null | sort -V | tail -1)"
  lib="$(command -v llvm-lib || ls /usr/lib/llvm-*/bin/llvm-lib 2>/dev/null | sort -V | tail -1)"
  [ -n "$cl" ] && [ -n "$lib" ] || return 1
  # cale fixa, nu `mktemp`: CFLAGS face parte din amprenta lui ring, deci
  # o cale noua la fiecare rulare l-ar recompila de fiecare data
  d="$RADACINA/rust/target/msvc-fara-crt"
  mkdir -p "$d"
  printf 'unsigned long _byteswap_ulong(unsigned long);\n' > "$d/stdlib.h"
  local t
  for t in x86_64_pc_windows_msvc x86_64_win7_windows_msvc; do
    export "CC_$t=$cl" "AR_$t=$lib" "CFLAGS_$t=-DRING_CORE_NOSTDLIBINC=1 -I$d"
  done
}
titlu "tinta Windows (codul cfg(windows))"
if [ "$MOD" = rapid ]; then
  sare "windows-msvc" "mod rapid"
elif ! command -v cargo >/dev/null; then
  sare "windows-msvc" "cargo nu e instalat"
elif ! rustup target list --installed 2>/dev/null | grep -qx x86_64-pc-windows-msvc; then
  sare "windows-msvc" "tinta lipseste: rustup target add x86_64-pc-windows-msvc"
elif ! cc_pentru_msvc; then
  sare "windows-msvc" "lipseste clang-cl sau llvm-lib (ring are cod C): apt install clang llvm"
else
  # clippy, nu doar check, si cu -D warnings: codul `cfg(windows)` nu e
  # vazut de nimic altceva pe masina de dezvoltare (auditul 2026-11-23)
  ruleaza "clippy pe windows-msvc" cargo clippy --locked --manifest-path rust/Cargo.toml --all-targets --target x86_64-pc-windows-msvc -- -D warnings
fi

# Exe-urile publicate sunt compilate pentru `x86_64-win7-windows-msvc`
# (Windows 7 / Server 2008 R2 si mai noi, JURNAL 2026-12-16), cu nightly-ul
# prins in `unelte/nightly-win7.txt` si biblioteca standard compilata din
# surse. O dependinta noua care nu merge acolo cadea abia in CI. Doar
# `check`: ce importa exe-ul legat verifica CI-ul (`unelte/importuri-win7.py`).
NIGHTLY_WIN7="$(tr -d '[:space:]' < unelte/nightly-win7.txt 2>/dev/null)"
titlu "tinta Windows 7 ($NIGHTLY_WIN7)"
if [ "$MOD" = rapid ]; then
  sare "win7-windows-msvc" "mod rapid"
elif ! command -v cargo >/dev/null; then
  sare "win7-windows-msvc" "cargo nu e instalat"
elif [ -z "$NIGHTLY_WIN7" ]; then
  cade "unelte/nightly-win7.txt lipseste sau e gol"
elif ! rustup run "$NIGHTLY_WIN7" rustc --print sysroot >/dev/null 2>&1 \
  || [ ! -d "$(rustup run "$NIGHTLY_WIN7" rustc --print sysroot)/lib/rustlib/src/rust/library" ]; then
  sare "win7-windows-msvc" "lipseste $NIGHTLY_WIN7 cu rust-src: rustup toolchain install $NIGHTLY_WIN7 --profile minimal --component rust-src"
elif ! cc_pentru_msvc; then
  sare "win7-windows-msvc" "lipseste clang-cl sau llvm-lib (ring are cod C): apt install clang llvm"
else
  # alt director: build-std n-are ce imparti cu tinta stable, si nu-i
  # invalideaza cache-ul
  ruleaza "check pe win7-windows-msvc (gmotion, gmotion-ui)" \
    env CARGO_TARGET_DIR=rust/target/win7 cargo "+$NIGHTLY_WIN7" check --locked -Z build-std \
      --manifest-path rust/Cargo.toml --target x86_64-win7-windows-msvc -p gmotion-cli -p gmotion-app
fi

# ---------------------------------------------------------------- 6. dependente
# Directia e: core <- db <- platforma <- module/* <- fereastra, cli <- app.
# Nimic nu depinde la dreapta, si niciun modul nu depinde de alt modul.
# `app` e deasupra tuturor: el compune ferestrele cu modulele.
titlu "directia dependentelor"
# Din `cargo metadata`, adica dupa ce citeste Cargo, nu dupa text: regex-urile
# de dinainte scapau o cheie intre ghilimele (`"gmotion-app" = ...`), una
# indentata, `package = 'gmotion-app'` cu apostrof si
# `[dependencies."gmotion-app"]` (audit Kamikaze, K-LIVRARE-10; dupa D-6).
# `dependencies[].name` e numele pachetului si la o redenumire; intra toate
# felurile (normale, dev, build) si toate tintele.
dep_json="$(mktemp)"; dep_err="$(mktemp)"
if ! command -v cargo >/dev/null; then
  sare "directia dependentelor" "cargo nu e instalat"
elif ! cargo metadata --manifest-path rust/Cargo.toml --format-version 1 --no-deps --locked \
       > "$dep_json" 2> "$dep_err"; then
  cade "directia dependentelor: cargo metadata a cazut"
  sed 's/^/      /' "$dep_err" | head -10
else
python3 - "$dep_json" <<'PY'
import json, os, sys

NIVEL = {"gmotion-core": 0, "gmotion-db": 1, "gmotion-platforma": 2,
         "gmotion-cli": 4, "gmotion-fereastra": 4, "gmotion-app": 5}
probleme = []

d = json.load(open(sys.argv[1], encoding="utf-8"))
membri = set(d["workspace_members"])
pachete = [p for p in d["packages"] if p["id"] in membri]
module = {p["name"] for p in pachete
          if os.sep + "module" + os.sep in p["manifest_path"] or "/module/" in p["manifest_path"]}

def nivel(nume):
    return 3 if nume in module else NIVEL.get(nume)

for p in pachete:
    nume = p["name"]
    if nivel(nume) is None:
        probleme.append(f"{nume}: crate necunoscut, adauga-l in unelte/verifica.sh si in ARHITECTURA.md")
        continue
    for dep in sorted({x["name"] for x in p["dependencies"] if x["name"].startswith("gmotion-")}):
        nivel_dep = nivel(dep)
        if nivel_dep is None:
            probleme.append(f"{nume} -> {dep}: crate necunoscut")
            continue
        if nivel_dep >= nivel(nume):
            probleme.append(f"{nume} -> {dep}: dependinta la dreapta sau laterala")
        if nume in module and dep in module:
            probleme.append(f"{nume} -> {dep}: un modul nu depinde de alt modul; muta in platforma")

if probleme:
    print("\n".join(probleme)); sys.exit(1)
PY
  if [ $? -eq 0 ]; then pas "directia dependentelor"; else cade "directia dependentelor"; fi
fi
rm -f "$dep_json" "$dep_err"

# ---------------------------------------------------------------- 6b. MSRV
# `rust-version` spunea 1.74, iar dependentele cereau de mult mai mult: `db` si
# `platforma` nici nu se construiau pe 1.74. O versiune minima falsa e o
# promisiune pe care o descopera abia cine incearca (F-B1 din auditul QA).
# Nu se instaleaza un toolchain vechi: se compara ce declaram cu ce cer
# dependentele, din `cargo metadata`.
titlu "versiunea minima de Rust (MSRV)"
if ! command -v cargo >/dev/null; then
  sare "MSRV" "cargo nu e instalat"
elif [ "$MOD" = rapid ]; then
  sare "MSRV" "mod rapid"
else
  cargo metadata --locked --manifest-path rust/Cargo.toml --format-version 1 --all-features 2>/dev/null > "$RADACINA/.msrv.json"
  python3 - "$RADACINA/.msrv.json" <<'PY'
import json, sys

d = json.load(open(sys.argv[1], encoding="utf-8"))
pk = {p["id"]: p for p in d["packages"]}
noduri = {n["id"]: n for n in d["resolve"]["nodes"]}
nostru = [p for p in d["packages"] if p["name"].startswith("gmotion-")]

def ver(v):
    # „1.89" si „1.89.0" sunt aceeasi versiune
    p = [int(x) for x in v.split(".")]
    return (p + [0, 0, 0])[:3]

def toate_dependentele(id_):
    vazut, de_vazut = set(), [id_]
    while de_vazut:
        i = de_vazut.pop()
        if i in vazut:
            continue
        vazut.add(i)
        de_vazut.extend(dep["pkg"] for dep in noduri[i]["deps"])
    return vazut

probleme = []
for p in nostru:
    declarat = p.get("rust_version")
    if not declarat:
        probleme.append(p["name"] + ": fara rust-version")
        continue
    maxim = ("0.0.0", "")
    for i in toate_dependentele(p["id"]):
        rv = pk[i].get("rust_version")
        if rv and ver(rv) > ver(maxim[0]):
            maxim = (rv, pk[i]["name"])
    if ver(maxim[0]) > ver(declarat):
        probleme.append(
            "{}: rust-version = {}, dar {} cere {}".format(
                p["name"], declarat, maxim[1], maxim[0]
            )
        )

if probleme:
    print("\n".join(probleme))
    sys.exit(1)
PY
  if [ $? -eq 0 ]; then pas "MSRV acopera dependentele"; else cade "MSRV"; fi
  rm -f "$RADACINA/.msrv.json"
fi

# ---------------------------------------------------------------- 6c. RustSec
# Nimeni nu verifica dependintele contra vulnerabilitatilor cunoscute (audit
# Kamikaze, K-LIVRARE-19). Regulile in `rust/deny.toml` (cargo deny il ia
# din directorul manifestului); fara unealta se sare
# explicit. Cere retea (baza RustSec); o baza care nu se poate aduce face
# poarta rosie, nu verde.
titlu "vulnerabilitati in dependinte (RustSec)"
if [ "$MOD" = rapid ]; then
  sare "cargo deny" "mod rapid"
elif ! command -v cargo >/dev/null; then
  sare "cargo deny" "cargo nu e instalat"
elif ! cargo deny --version >/dev/null 2>&1; then
  sare "cargo deny" "unealta lipseste: cargo install --locked cargo-deny"
else
  ruleaza "cargo deny check advisories" \
    cargo deny --manifest-path rust/Cargo.toml --locked check advisories
fi

# ---------------------------------------------------------------- 7. CRATE.md
# Cauza de eroare proprie: documentatia ramasa in urma codului. Singurul fel de
# bug pe care nu-l prinde niciun test.
titlu "CRATE.md sincronizat cu API-ul public"
# Intai amprenta insasi: un `pub fn` aflat dupa un `#[cfg(test)]` care nu e
# modulul de teste (un `use`, un ajutor) trebuie sa schimbe hash-ul, iar unul
# din `mod teste` nu. Pana pe 2026-12-15 scriptul taia fisierul la primul
# `#[cfg(test)]`, si API-ul din `core/aliniere.rs` nu intra deloc.
proba_api="$(mktemp -d)"
mkdir -p "$proba_api/a/src" "$proba_api/b/src" "$proba_api/c/src"
cap='#[cfg(test)]
use std::fmt;
const S: &str = "{";
pub fn unu() {}
'
coada='#[cfg(test)]
mod teste {
    pub fn ajutor() { let _ = "}"; }
}
'
printf '%s%s' "$cap" "$coada" > "$proba_api/a/src/lib.rs"
printf '%spub fn doi() {}\n%s' "$cap" "$coada" > "$proba_api/b/src/lib.rs"
printf '%s%s' "$cap" "${coada/ajutor/altul}" > "$proba_api/c/src/lib.rs"
ha="$("$RADACINA/unelte/api-hash.sh" "$proba_api/a")"
hb="$("$RADACINA/unelte/api-hash.sh" "$proba_api/b")"
hc="$("$RADACINA/unelte/api-hash.sh" "$proba_api/c")"
rm -rf "$proba_api"
if [ "$ha" = "$hb" ]; then
  cade "api-hash nu vede un pub fn aflat dupa un #[cfg(test)] use"
elif [ "$ha" != "$hc" ]; then
  cade "api-hash numara un pub fn din mod teste"
else
  pas "api-hash vede API-ul de dupa un #[cfg(test)], nu si modulul de teste"
fi
for crate in rust/*/ rust/module/*/; do
  [ -f "$crate/Cargo.toml" ] || continue
  nume="$(basename "$crate")"
  if [ ! -f "$crate/CRATE.md" ]; then cade "$nume: lipseste CRATE.md"; continue; fi
  acum="$("$RADACINA/unelte/api-hash.sh" "$crate")"
  notat="$(grep -oE 'api-hash: [0-9a-f]+' "$crate/CRATE.md" | head -1 | cut -d' ' -f2)"
  if [ -z "$notat" ]; then
    cade "$nume: CRATE.md nu are linia <!-- api-hash: $acum -->"
  elif [ "$acum" != "$notat" ]; then
    cade "$nume: API-ul public s-a schimbat, CRATE.md nu. Actualizeaza-l si pune: <!-- api-hash: $acum -->"
  else
    pas "$nume/CRATE.md"
  fi
done

# ---------------------------------------------------------------- 8. stare
# Cauza de eroare proprie: sesiunea care nu stie de unde sa continue. Un
# asistent porneste de la zero la fiecare sesiune, iar utilizatorul poate intra
# de pe alt cont — daca STARE.md minte sau doua etape se cred active, se reia
# munca gresita. Verificat deci, nu doar cerut.
titlu "stare si etape"
python3 - <<'PY_STARE'
import glob, os, re, sys

probleme, avertismente = [], []
# AMANATA (2026-12-07): etapa inceputa, neterminata, pusa pe pauza fiindca
# asteapta un raspuns sau fiindca lucrul s-a mutat in alta parte. Fara ea,
# o etapa in lucru trebuia mintita INCHEIATA ca sa se poata deschide alta.
STARI = {"NEPORNITA", "ACTIVA", "AMANATA", "INCHEIATA", "ABANDONATA"}

if not os.path.exists("STARE.md"):
    probleme.append("lipseste STARE.md — vezi sectiunea 0 din CLAUDE.md")

active = []
for cale in sorted(glob.glob("etape/*.md")):
    if os.path.basename(cale) == "SABLON.md":
        continue
    txt = open(cale, encoding="utf-8").read()
    m = re.search(r"^\*\*Stare:\*\* (\w+)", txt, re.M)
    if not m:
        probleme.append(f"{cale}: lipseste linia **Stare:** (una din {', '.join(sorted(STARI))})")
        continue
    if m.group(1) not in STARI:
        probleme.append(f"{cale}: stare necunoscuta {m.group(1)!r}")
    elif m.group(1) == "ACTIVA":
        active.append(cale)
    if m.group(1) == "AMANATA" and not re.search(r"^\*\*Amanata:\*\* \S", txt, re.M):
        probleme.append(
            f"{cale}: AMANATA fara linia **Amanata:** <de ce si ce o reporneste>"
        )
    if m.group(1) == "INCHEIATA" and "(se completeaza la incheiere)" in txt:
        avertismente.append(f"{cale}: incheiata, dar 'Ce a iesit altfel decat planul' e necompletat")

# „Exact o etapa poate fi ACTIVA" (`docs/agenti/etape.md`). Pana la auditul din
# 2026-11-23 se verifica doar „nu mai multe": zero etape active trecea verde,
# desi atunci nimeni nu stie ce se lucreaza.
if len(active) > 1:
    probleme.append("mai multe etape ACTIVA: " + ", ".join(active) + " — nu se poate sti unde suntem")
elif not active:
    probleme.append(
        "nicio etapa ACTIVA — deschide una noua din etape/SABLON.md "
        "si numeste-o in STARE.md (`docs/agenti/etape.md`)"
    )

# STARE.md trebuie sa numeasca etapa activa, altfel trimite in alta parte.
if os.path.exists("STARE.md") and active:
    stare = open("STARE.md", encoding="utf-8").read()
    if os.path.basename(active[0]) not in stare:
        probleme.append(f"STARE.md nu numeste etapa activa ({active[0]})")

for a in avertismente:
    print("avertisment: " + a)
if probleme:
    print("\n".join(probleme))
    sys.exit(1)
PY_STARE
if [ $? -eq 0 ]; then pas "stare si etape"; else cade "stare si etape"; fi

# Nu cade pe asta: ar invita la actualizari formale, de bifa. Doar impinge.
if git rev-parse --git-dir >/dev/null 2>&1 && [ -f STARE.md ]; then
  ultim="$(git log -1 --format=%H -- STARE.md 2>/dev/null || true)"
  if [ -n "$ultim" ]; then
    n="$(git rev-list --count "$ultim..HEAD" 2>/dev/null || echo 0)"
    if [ "$n" -ge 3 ]; then
      printf '%s  nota  STARE.md nu a fost atins de %s commit-uri — ruleaza unelte/stare.sh%s\n' "$GALBEN" "$n" "$ZERO"
    fi
  fi
fi

# ---------------------------------------------------------------- 8b. buget
# Cauza de eroare proprie: documentele citite de agenti se umfla pana nu mai
# sunt citite (STARE.md a ajuns la 82 KB cu regula impotriva scrisa in capul
# lui), sau o copie a contractului (CLAUDE.md, GEMINI.md) spune altceva decat
# AGENTS.md. Pragurile stau in praguri.toml, nu aici.
titlu "bugetul de context"
if python3 -I unelte/buget.py; then pas "bugetul de context"; else cade "bugetul de context"; fi

# ------------------------------------------------------- 8c. notele release
# Notele release-ului se compun din sectiunile „Pentru utilizator" ale
# PR-urilor unite. Codul ala ruleaza o singura data, in publicare, unde o
# greseala strica exact lucrul pe care nu-l vede nimeni pana e tarziu: de aia
# probele lui se ruleaza aici, nu doar in CI.
titlu "notele de release"
if python3 -I unelte/note-release.py --probe >/dev/null; then pas "notele de release"; else cade "notele de release"; fi

# ---------------------------------------------------------------- 9. mostenire
# ---------------------------------------------------------------------------
# Fara diacritice nicaieri (Mihai, 2026-11-18): textele vor trece in engleza,
# iar pana atunci se scriu fara diacritice — in interfata, in mesaje, in
# comentarii si in documente. Exceptie: datele de test care verifica
# intentionat nume cu diacritice ale utilizatorului, marcate pe linie cu
# `diacritice-permise`. mostenire/ si fixture-urile din referinta/ nu se ating.
titlu "fara diacritice"
python3 - <<'PY_DIACRITICE'
import re, subprocess, sys
import unicodedata
# si fisierele noi, inca neadaugate: altfel trec pana la commit (auditul 2026-11-22)
fisiere = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"], capture_output=True, text=True).stdout.split("\n")
class _Diacritic:
    """Orice litera latina cu semn (a cu caciula, s cu virgula, dar si a cu
    caron U+01CE, e accentuat, I cu punct): o lista fixa scapa semnele
    asemanatoare, cum a scapat U+01CE din chiar acest fisier."""
    def search(self, l):
        for c in l:
            if ord(c) > 127 and c.isalpha():
                d = unicodedata.normalize("NFD", c)
                if len(d) > 1 and d[0].isascii() and unicodedata.combining(d[1]):
                    return True
        return False
r = _Diacritic()
gasite = []
for f in fisiere:
    if not f or f.startswith("mostenire/") or (f.startswith("referinta/") and f != "referinta/README.md"):
        continue
    if not re.search(r"\.(rs|slint|md|sh|bat|ps1|py|toml|html|js|css|sql|txt)$", f) or "LICENSE" in f:
        continue
    try:
        linii = open(f, encoding="utf-8").read().split("\n")
    except (OSError, UnicodeDecodeError):
        continue
    for i, l in enumerate(linii, 1):
        if r.search(l) and "diacritice-permise" not in l:
            gasite.append(f"{f}:{i}: {l.strip()[:70]}")
if gasite:
    print("\n".join(gasite[:20]))
    if len(gasite) > 20:
        print(f"... inca {len(gasite) - 20}")
    sys.exit(1)
PY_DIACRITICE
if [ $? -eq 0 ]; then pas "fara diacritice"; else cade "fara diacritice"; fi

# ---------------------------------------------------------------------------
# Niciun buton fara actiune (etapa 14): fiecare `callback` declarat la nivelul
# unei ferestre exportate din rust/fereastra/ui trebuie sa aiba un handler
# `on_<nume>` in codul Rust care o foloseste. Asa au trecut neobservate 7
# butoane moarte prin etapele 8-11: arata perfect in captura, nu fac nimic.
titlu "fiecare buton are actiune"
python3 - <<'PY_BUTOANE'
import glob, re, sys
cod = ""
for f in glob.glob("rust/app/src/**/*.rs", recursive=True) + glob.glob("rust/fereastra/src/**/*.rs", recursive=True):
    cod += open(f, encoding="utf-8").read()
lipsa = []
for f in sorted(glob.glob("rust/fereastra/ui/*.slint")):
    text = open(f, encoding="utf-8").read()
    for m in re.finditer(r"^export component (\w+) inherits Window \{", text, re.M):
        corp = text[m.end():]
        # pana la acolada care inchide componenta (prima linie "}" fara indentare)
        sfarsit = re.search(r"^\}", corp, re.M)
        corp = corp[: sfarsit.start() if sfarsit else len(corp)]
        # `_` in nume, `pure callback` si alta indentare treceau neobservate,
        # iar potrivirea pe `\bon_x\(` gasea si un `on_x(` dintr-un comentariu
        # sau dintr-un nume mai lung: `compara_tot` se taia la `compara` si
        # gasea `on_compara` (auditul 2026-11-23). Se cere `.on_x(`.
        for c in re.finditer(r"^[ \t]+(?:pure\s+)?callback\s+([A-Za-z0-9_-]+)", corp, re.M):
            nume = "on_" + c.group(1).replace("-", "_")
            if not re.search(r"\." + nume + r"\s*\(", cod):
                lipsa.append(f"{f}: {m.group(1)}.{c.group(1)} n-are {nume}")
if lipsa:
    print("\n".join(lipsa))
    sys.exit(1)
PY_BUTOANE
if [ $? -eq 0 ]; then pas "fiecare buton are actiune"; else cade "fiecare buton are actiune"; fi

titlu "niciun text pentru om scris direct in .slint"
# `docs/agenti/fereastra.md`: textele trec prin `fereastra::texte` (romana si
# engleza). Se cauta un sir cu litere dat lui `text`, `t`, `gol` sau `title`;
# marca si cuvintele SQL se marcheaza pe aceeasi linie cu `text-permis`.
python3 - <<'PY_TEXTE'
import glob, re, sys
LITERAL = re.compile(r'"(?:[^"\\]|\\.)*"')
# numele tastelor (`Ctrl J K`, `Shift F7`) nu se traduc
TASTE = re.compile(r'^(?:(?:ctrl|shift|alt|esc|enter|tab|f\d{1,2}|[a-z])\b\s*)+$', re.I)
gasite = []
for f in sorted(glob.glob("rust/fereastra/ui/*.slint")):
    for nr, linie in enumerate(open(f, encoding="utf-8"), 1):
        if "text-permis" in linie or linie.lstrip().startswith(("//", "import")):
            continue
        if not re.search(r"\b(?:text|t|gol|title)\s*:", linie):
            continue
        for m in LITERAL.finditer(linie):
            continut = m.group(0)[1:-1]
            if re.search(r"[A-Za-z]{2,}", continut) and not TASTE.match(continut.strip()):
                gasite.append(f"{f}:{nr}: {continut}")
if gasite:
    print("\n".join(gasite))
    sys.exit(1)
PY_TEXTE
if [ $? -eq 0 ]; then pas "niciun text pentru om scris direct in .slint"; else cade "text scris direct in .slint: pune-l in fereastra::texte"; fi

titlu "nicio culoare scrisa de mana in .slint"
# CLAUDE.md, sectiunea 3 si etapa 41: culorile stau in `fereastra::jetoane`,
# in amandoua paletele, ca sa le verifice testul de contrast. O culoare
# scrisa in `.slint` nu e verificata de nimeni si divergeaza de paleta.
# Comentariile nu conteaza: acolo o culoare e o explicatie.
python3 - <<'PY_CULORI'
import glob, re, sys
CULOARE = re.compile(r"#[0-9a-fA-F]{3,8}\b")
gasite = []
for f in sorted(glob.glob("rust/fereastra/ui/*.slint")):
    for nr, linie in enumerate(open(f, encoding="utf-8"), 1):
        cod = linie.split("//")[0]
        for m in CULOARE.finditer(cod):
            gasite.append(f"{f}:{nr}: {m.group(0)}")
if gasite:
    print("\n".join(gasite))
    sys.exit(1)
PY_CULORI
if [ $? -eq 0 ]; then pas "nicio culoare scrisa de mana in .slint"; else cade "culoare scrisa de mana in .slint: pune-o in fereastra::jetoane, in amandoua paletele"; fi

titlu "actiunile din workflow prinse la SHA"
# Un tag (`@v4`) sau un branch se poate muta: o actiune compromisa ar rula in
# jobul care publica actualizarea (K-LIVRARE-3; precedentul tj-actions,
# martie 2025). Fiecare `uses:` cere SHA-ul complet, cu tag-ul in comentariu.
neprinse="$(grep -nE '^[[:space:]-]*uses:' .github/workflows/*.yml 2>/dev/null \
  | grep -vE 'uses:[[:space:]]*[^@[:space:]]+@[0-9a-f]{40}([[:space:]]|$)' || true)"
if [ -n "$neprinse" ]; then
  cade "actiuni neprinse la SHA (pune SHA-ul complet, tag-ul in comentariu)"
  printf '%s\n' "$neprinse" | sed 's/^/      /'
else
  pas "actiunile din workflow prinse la SHA"
fi

titlu "mostenire/ nemodificat"
# Arborele lui mostenire/ e fixat aici: o stergere, o modificare deja commitata
# sau un fisier nou schimba hash-ul. Varianta pe `git diff --diff-filter=M`
# nu vedea nici stergerile, nici ce s-a commitat deja (auditul 2026-11-23).
# Se schimba doar odata cu regula 2 din CLAUDE.md, explicit.
ARBORE_MOSTENIRE=f7f1455dd4054a2bb310c1a971fe027f8c63dcc8
if git rev-parse --git-dir >/dev/null 2>&1; then
  actual="$(git rev-parse HEAD:mostenire 2>/dev/null || echo lipsa)"
  local_schimbat="$(git status --porcelain -- mostenire/ 2>/dev/null)"
  if [ "$actual" != "$ARBORE_MOSTENIRE" ]; then
    cade "mostenire/ s-a schimbat in commit-uri (arbore $actual) — vezi regula 2 din CLAUDE.md"
  elif [ -n "$local_schimbat" ]; then
    cade "mostenire/ e modificat local — vezi regula 2 din CLAUDE.md"
    printf '%s\n' "$local_schimbat" | sed 's/^/      /'
  else
    pas "mostenire/ nemodificat"
  fi
else
  sare "mostenire/" "nu e repo git"
fi

# ---------------------------------------------------------------- 10. conformitate Python/JS
# Nu valideaza Rust-ul (asta o face cargo test), ci verifica faptul ca harness-ul
# de referinta inca ruleaza — plasa de siguranta pentru tot ce urmeaza.
titlu "harness de referinta"
# Cele doua `genereaza.*` **scriu** fixture-urile. Pana la auditul din
# 2026-11-23 poarta le rula direct, deci isi rescria singura asteptarea pe
# care regula 2 din CLAUDE.md o declara intangibila: o schimbare in motorul de
# referinta dadea rosu o singura data, iar a doua rulare era verde pe fixture-ul
# nou — exact mecanismul prin care au divergat cele doua motoare din v3.4, pus
# in poarta. Acum generatorul scrie intr-un fisier temporar, care se
# **compara** cu fixture-ul: daca regenerarea l-ar schimba, poarta cade si
# spune sa se treaca prin `unelte/regenereaza-fixture.sh`, cu motivul in
# `JURNAL.md`. Fixture-ul nu se atinge deloc: varianta cu copie si „pune la
# loc" lasa fixture-ul regenerat pe disc daca poarta era oprita (Ctrl-C)
# cat rula generatorul, iar doua porti in paralel isi salvau una alteia
# fixture-ul rescris drept „original" (audit Kamikaze, K-LIVRARE-8).
# O oprire la jumatate lasa cel mult un fisier in /tmp.
harness() {
  local fixture="$1"; shift
  local nou; nou="$(mktemp)"
  local ies
  if ! ies="$("$@" "$nou" 2>&1)"; then
    rm -f "$nou"; printf '%s\n' "$ies"; return 1
  fi
  if ! cmp -s "$fixture" "$nou"; then
    diff -u "$fixture" "$nou" | head -20
    rm -f "$nou"
    printf 'regenerarea ar schimba %s. Daca e intentionat, ruleaza\n' "$fixture"
    printf 'unelte/regenereaza-fixture.sh ca pas propriu si noteaza motivul in JURNAL.md\n'
    return 1
  fi
  rm -f "$nou"
}
if [ "$MOD" = rapid ]; then
  sare "harness" "mod rapid"
else
  if command -v python3 >/dev/null; then
    ruleaza "motorul Python da acelasi fixture" \
      harness referinta/rezultate_python.json python3 -I referinta/genereaza.py
  else
    sare "harness Python" "python3 nu e instalat"
  fi
  if command -v node >/dev/null; then
    ruleaza "motorul JS da acelasi fixture" \
      harness referinta/rezultate_js.json node referinta/genereaza.mjs
  else
    sare "harness JS" "node nu e instalat"
  fi
fi

# ---------------------------------------------------------------- 11. paritate
# Python v3.4 (mostenire/app.py, neatins) si binarul gmotion pe acelasi
# instantaneu sintetic. node e arbitrul pentru rezumatele care difera; fara el,
# orice corectura ar arata ca regresie, deci se sare explicit.
titlu "paritate Python v3.4 / gmotion"
# Calea binarului o spune cargo (`executable` din --message-format=json), nu
# `rust/target/debug/gmotion` scris aici: cu `CARGO_TARGET_DIR` sau
# `build.target-dir` mutat, paritatea rula un binar ramas de la o compilare
# veche, verde pe cod vechi (audit Kamikaze, K-LIVRARE-16).
binar_gmotion() {
  cargo build --locked --manifest-path rust/Cargo.toml -p gmotion-cli --bin gmotion --message-format=json 2>/dev/null \
    | python3 -I -c '
import json, sys
cai = [json.loads(l).get("executable") for l in sys.stdin if l.startswith("{")]
cai = [c for c in cai if c]
print(cai[-1] if cai else "")
'
}
if [ "$MOD" = rapid ]; then
  sare "paritate" "mod rapid"
elif ! command -v python3 >/dev/null || ! command -v node >/dev/null; then
  sare "paritate" "cere python3 si node"
elif ! gm="$(binar_gmotion)" || [ -z "$gm" ]; then
  cade "paritate: binarul gmotion nu se construieste"
else
  # --strict: si diferentele „de verificat" cad. Diferentele deliberate fata
  # de v3.4 stau in <fixture>.asteptari.json, fiecare cu motivul ei, si
  # fiecare trebuie sa apara (o asteptare care nu mai apare cade si ea).
  ruleaza "paritate pe instantaneul din cazuri" \
    python3 -I referinta/paritate.py --din-cazuri --strict --gmotion "$gm"
  # Fixture-uri extrase de pe baze reale (referinta/extrage.py). Fiecare cu
  # baza lui de referinta: instantaneul nu o retine.
  while read -r fisier referinta; do
    asteptari=()
    [ -f "${fisier%.json}.asteptari.json" ] && asteptari=(--asteptari "${fisier%.json}.asteptari.json")
    ruleaza "paritate pe $(basename "$fisier")" \
      python3 -I referinta/paritate.py "$fisier" --referinta "$referinta" --strict "${asteptari[@]}" --gmotion "$gm"
  done <<'FIXTURI'
referinta/instantanee/testsimilitudine.json CharismaERP_GetsBet
FIXTURI
fi

# ---------------------------------------------------------------- raport
printf '\n'
if [ ${#SARITE[@]} -gt 0 ]; then
  printf '%ssarit %d verificari:%s\n' "$GALBEN" "${#SARITE[@]}" "$ZERO"
  for s in "${SARITE[@]}"; do printf '  - %s\n' "$s"; done
fi
if [ ${#ESECURI[@]} -gt 0 ]; then
  printf '\n%sPOARTA ROSIE — %d probleme:%s\n' "$ROSU" "${#ESECURI[@]}" "$ZERO"
  for e in "${ESECURI[@]}"; do printf '  - %s\n' "$e"; done
  exit 1
fi
printf '%sPOARTA VERDE%s\n' "$VERDE" "$ZERO"
