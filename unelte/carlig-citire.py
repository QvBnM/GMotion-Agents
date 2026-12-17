#!/usr/bin/env python3
"""Carlig `PreToolUse` pe `Read`: opreste citirea unui fisier intreg inainte sa
intre in context. Regula exista de mult in AGENTS.md sectiunea 0 („cauti in
harta, apoi citesti doar intervalul"), dar pana acum se respecta din memorie.

Categoria de bug: contextul umplut cu octeti care nu spun nimic — un PNG din
`cercetare/`, un `Cargo.lock`, `HARTA-COD.md` intreg (3300 de linii) — dupa care
sesiunea nu mai are loc pentru lucrul propriu-zis.

Citeste pe intrarea standard JSON-ul carligului; iese cu 2 ca sa blocheze
apelul, cu mesajul pe iesirea de erori. O citire pe interval (`offset`/`limit`,
adica `sed -n 'A,Bp'`) trece intotdeauna: ea e exact ce cere regula.
"""

import json
import os
import sys

# Peste atatea linii, un fisier se citeste pe intervale, nu intreg. Pragul e
# ales ca sa lase intregi documentele citite la pornire (AGENTS.md, STARE.md,
# etapa activa, un CRATE.md) si sa prinda fisierele mari de cod si jurnalele.
PRAG_LINII = 600

# Extensii fara text util pentru un agent: ori binare, ori generate.
BINARE = (
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".bmp", ".pdf",
    ".zip", ".gz", ".mp4", ".woff", ".woff2", ".ttf", ".otf",
    ".exe", ".dll", ".pdb", ".dat", ".sqlite", ".db",
)

# Directoare generate: nu se citeste nimic de acolo.
GENERATE = ("/target/", "/pkg/", "/__pycache__/", "/.venv/", "/node_modules/")


def blocheaza(cale, motiv, ce_faci):
    print(f"BLOCAT: {cale} — {motiv}. {ce_faci}", file=sys.stderr)
    sys.exit(2)


def main():
    try:
        date = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        sys.exit(0)  # carligul nu e un al doilea loc in care sesiunea cade

    intrare = date.get("tool_input") or {}
    cale = intrare.get("file_path") or ""
    if not cale:
        sys.exit(0)

    # Citirea pe interval e ce cere regula: trece fara verificare.
    if intrare.get("offset") or intrare.get("limit"):
        sys.exit(0)

    normala = cale.replace("\\", "/")
    scurta = os.path.basename(normala)

    if normala.lower().endswith(BINARE):
        blocheaza(cale, "fisier binar sau asset",
                  "Nu-l citi; daca ai nevoie de ce arata, cere o descriere.")
    if any(d in normala + "/" for d in GENERATE):
        blocheaza(cale, "director generat",
                  "Se regenereaza din surse; citeste sursa, nu iesirea.")
    if scurta in ("Cargo.lock", "package-lock.json", "poetry.lock", "yarn.lock"):
        blocheaza(cale, "lockfile",
                  "Pentru o versiune anume: `grep -A2 '^name = \"<crate>\"' " + cale + "`.")

    if not os.path.isfile(cale):
        sys.exit(0)

    try:
        with open(cale, "rb") as f:
            linii = sum(1 for _ in f)
    except OSError:
        sys.exit(0)

    if linii > PRAG_LINII:
        blocheaza(
            cale, f"{linii} linii, peste pragul de {PRAG_LINII}",
            "Cauta locul in HARTA-COD.md (sau cu grep -n), apoi citeste doar "
            f"intervalul: `sed -n 'A,Bp' {cale}`, sau Read cu offset/limit.",
        )
    sys.exit(0)


if __name__ == "__main__":
    main()
