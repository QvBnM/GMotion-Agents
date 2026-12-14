"""Bugetul de context: documentele citite de agenti raman sub pragurile din
`praguri.toml`, iar copiile lui `AGENTS.md` raman identice cu el.

Categoria de bug: un document care se umfla pana nu mai e citit (STARE.md a
ajuns la 82 KB), sau o copie a contractului care spune altceva decat
originalul. Rulat de `unelte/verifica.sh` si `unelte\\verifica.bat`.
"""

import glob
import os
import re
import sys

try:
    import tomllib
except ImportError:  # Python sub 3.11
    print("bugetul de context cere Python 3.11+ (tomllib)")
    sys.exit(1)

RADACINA = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def kb(n):
    return f"{n / 1024:.1f} KB ({n} octeti)"


def etapa_activa():
    active = []
    for cale in sorted(glob.glob("etape/*.md")):
        with open(cale, encoding="utf-8") as f:
            if re.search(r"^\*\*Stare:\*\* ACTIVA\b", f.read(), re.M):
                active.append(cale)
    # cate etape sunt active verifica grupa „stare si etape"; aici trebuie una
    return active[0] if len(active) == 1 else None


def main():
    os.chdir(RADACINA)
    with open("praguri.toml", "rb") as f:
        cfg = tomllib.load(f)
    avertisment = cfg.get("avertisment", {})
    probleme, avertismente, limite = [], [], {}

    for prag in cfg["prag"]:
        tipar, limita, mutare = prag["fisiere"], int(prag["kb"] * 1024), prag["mutare"]
        if "<activa>" in tipar:
            activa = etapa_activa()
            if activa is None:
                probleme.append(f"{tipar}: nu exista exact o etapa ACTIVA, pragul nu are pe ce se aplica")
                continue
            fisiere = [activa]
        else:
            fisiere = sorted(glob.glob(tipar))
        if not fisiere:
            probleme.append(f"{tipar}: tiparul nu prinde niciun fisier (un prag pe multimea goala nu verifica nimic)")
            continue
        for cale in fisiere:
            cale = cale.replace("\\", "/")
            limite[cale] = limita
            marime = os.path.getsize(cale)
            if marime <= limita:
                continue
            mesaj = f"{cale}: {kb(marime)}, pragul e {kb(limita)} — muta ce prisoseste: {mutare}"
            plafon = avertisment.get(cale)
            if plafon is None:
                probleme.append(mesaj)
            elif marime > plafon:
                probleme.append(
                    f"{cale}: {kb(marime)}, a crescut peste plafonul avertismentului "
                    f"({kb(plafon)}; pragul e {kb(limita)}) — muta ce prisoseste: {mutare}"
                )
            else:
                avertismente.append(mesaj)

    for cale in avertisment:
        if cale not in limite:
            probleme.append(f"[avertisment] {cale}: nu e prins de niciun prag")
        elif os.path.getsize(cale) <= limite[cale]:
            probleme.append(f"[avertisment] {cale}: e acum sub prag — sterge-i linia din praguri.toml")

    ident = cfg.get("identice")
    if ident:
        with open(ident["original"], "rb") as f:
            original = f.read()
        for copie in ident["copii"]:
            if not os.path.exists(copie):
                probleme.append(f"{copie}: lipseste; e copia lui {ident['original']}")
                continue
            with open(copie, "rb") as f:
                if f.read() != original:
                    probleme.append(
                        f"{copie}: difera de {ident['original']} — se editeaza {ident['original']}, "
                        f"apoi se copiaza peste {copie}"
                    )

    for a in avertismente:
        print("avertisment: " + a)
    if probleme:
        print("\n".join(probleme))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
