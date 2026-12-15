#!/usr/bin/env bash
# Amprenta API-ului public al unui crate. Serveste la o singura verificare:
# daca API-ul s-a schimbat, `CRATE.md` trebuie actualizat in acelasi commit.
#
# Cauza de eroare proprie: documentatia care ramane in urma codului. E singurul
# fel de bug pe care nu-l prinde niciun test.
#
#   unelte/api-hash.sh rust/core
#
# Ce intra (auditul 2026-11-23: varianta pe linii `pub` scapa trei feluri de
# schimbari):
# - fiecare declaratie `pub`, cu semnatura intreaga chiar daca e pe mai multe
#   linii (pana la `{` sau `;`);
# - variantele unui `pub enum` si metodele unui `pub trait`;
# - pentru un binar cu `enum Comanda` (cli), subcomenzile si argumentele.
# Comentariile nu intra si spatiile se normalizeaza.
#
# **Ce e sub `#[cfg(test)]` nu intra**: se scoate doar elementul marcat (un
# `mod teste { ... }` cu tot corpul, un `use`, o `fn`), restul fisierului ramane.
# Un ajutor de test `pub` nu cere deci hash nou. Pana pe 2026-12-15 fisierul se
# taia la *primul* `#[cfg(test)]`: unul pus pe un `use` de la linia 14 a scos din
# hash tot API-ul din `core/src/aliniere.rs`, si `aplica_blocuri_la` si-a
# schimbat tipul de retur nevazut. Comentariul de dinainte spunea ca `mod teste`
# intra; codul il scotea (era mereu dupa taietura). Poarta probeaza ambele pe un crate
# de jucarie, la pasul 7.
set -euo pipefail

crate="${1:?folosire: unelte/api-hash.sh <cale-crate>}"
src="$crate/src"

[ -d "$src" ] || { echo "nu exista $src" >&2; exit 1; }

python3 -I - "$src" <<'PY' | sha256sum | cut -c1-16
import os, re, sys
src = sys.argv[1]
linii_out = []

def fara_comentarii(t):
    t = re.sub(r"/\*.*?\*/", " ", t, flags=re.S)
    return "\n".join(re.sub(r"//.*$", "", l) for l in t.split("\n"))

def masca(t):
    """Acelasi text, aceeasi lungime, cu comentariile si literalii (siruri,
    caractere) inlocuiti cu spatii: pe el se numara acoladele si `;`."""
    o, i, n = list(t), 0, len(t)
    def sterge(a, b):
        for k in range(a, min(b, n)):
            if o[k] != "\n":
                o[k] = " "
    while i < n:
        c = t[i]
        if t.startswith("//", i):
            j = t.find("\n", i)
            j = n if j < 0 else j
            sterge(i, j); i = j
        elif t.startswith("/*", i):
            d, j = 0, i
            while j < n:
                if t.startswith("/*", j):
                    d += 1; j += 2
                elif t.startswith("*/", j):
                    d -= 1; j += 2
                    if d == 0:
                        break
                else:
                    j += 1
            sterge(i, j); i = j
        elif (m := re.match(r'b?r(#*)"', t[i:i + 300])) and (i == 0 or not (t[i - 1].isalnum() or t[i - 1] == "_")):
            fin = '"' + m.group(1)
            j = t.find(fin, i + m.end())
            j = n if j < 0 else j + len(fin)
            sterge(i, j); i = j
        elif c == '"':
            j = i + 1
            while j < n and t[j] != '"':
                j += 2 if t[j] == "\\" else 1
            sterge(i, j + 1); i = j + 1
        elif c == "'" and (m := re.match(r"'(\\u\{[0-9a-fA-F]+\}|\\.|[^\\'])'", t[i:i + 16])):
            sterge(i, i + m.end()); i += m.end()
        else:
            i += 1
    return "".join(o)

def fara_test(text):
    """Scoate fiecare element marcat `#[cfg(test)]` (un `mod` cu corpul lui,
    un `use`, o `fn`, un `impl`...), nu restul fisierului."""
    msc = masca(text)
    taieturi, poz = [], 0
    for m in re.finditer(r"#\[cfg\(test\)\]", msc):
        if m.start() < poz:
            continue  # inauntrul unui element deja scos
        j = m.end()
        while True:  # alte atribute si spatii pana la element
            while j < len(msc) and msc[j].isspace():
                j += 1
            if not msc.startswith("#[", j):
                break
            d = 0
            while j < len(msc):
                d += msc[j] == "["
                d -= msc[j] == "]"
                j += 1
                if d == 0:
                    break
        pana_la_punct = re.match(r"(pub(\([^)]*\))?\s+)?(use|const|static|type|let|extern\s+crate)\b", msc[j:])
        d = 0
        while j < len(msc):
            ch = msc[j]
            j += 1
            if ch in "{([":
                d += 1
            elif ch in "})]":
                d -= 1
                if d == 0 and ch == "}" and not pana_la_punct:
                    break
            elif ch == ";" and d == 0:
                break
        taieturi.append((m.start(), j))
        poz = j
    for a, b in reversed(taieturi):
        text = text[:a] + text[b:]
    return text

def bloc(text, start):
    """Corpul dintre acolada de la `start` si perechea ei."""
    i = text.index("{", start)
    d = 0
    for j in range(i, len(text)):
        if text[j] == "{":
            d += 1
        elif text[j] == "}":
            d -= 1
            if d == 0:
                return text[i + 1:j]
    return text[i + 1:]

def la_adancime_zero(corp):
    """Bucatile de la nivelul de sus al unui corp, despartite de `,` sau `;`/`}`."""
    out, d, cur = [], 0, ""
    for c in corp:
        if c in "{([<":
            d += 1
        elif c in "})]>":
            d -= 1
        if d == 0 and c in ",;":
            out.append(cur); cur = ""
            continue
        cur += c
        if d == 0 and c == "}":
            out.append(cur); cur = ""
    out.append(cur)
    return [re.sub(r"\s+", " ", x).strip() for x in out if x.strip()]

for radacina, _, fisiere in os.walk(src):
    for f in sorted(fisiere):
        if not f.endswith(".rs"):
            continue
        text = open(os.path.join(radacina, f), encoding="utf-8").read()
        text = fara_comentarii(fara_test(text))
        for m in re.finditer(r"^[ \t]*pub(\s|\()", text, re.M):
            rest = text[m.start():]
            k = min([p for p in (rest.find("{"), rest.find(";")) if p >= 0] or [len(rest)])
            sig = re.sub(r"\s+", " ", rest[:k]).strip()
            linii_out.append(sig)
            if re.match(r"pub(\(\w+\))?\s+(enum|trait)\b", sig) and rest[k:k + 1] == "{":
                corp = bloc(text, m.start() + k)
                for p in la_adancime_zero(corp):
                    if re.match(r"pub(\(\w+\))?\s+(enum)\b", sig) or p.startswith("fn ") or " fn " in p:
                        linii_out.append(sig + " :: " + re.sub(r"\{.*$", "", p).strip())
        if f == "main.rs":
            m = re.search(r"^enum Comanda \{", text, re.M)
            if m:
                for p in la_adancime_zero(bloc(text, m.start())):
                    linii_out.append("Comanda :: " + p)
for l in sorted(linii_out):
    print(l)
PY
