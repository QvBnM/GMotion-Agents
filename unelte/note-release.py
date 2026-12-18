#!/usr/bin/env python3
"""Notele unui release, din sectiunile „Pentru utilizator" ale PR-urilor unite.

Pana la 2026-12-17 notele erau un text fix: numarul, commit-ul, data si cum se
descarca. Nu spuneau nimic despre ce s-a schimbat, desi fiecare PR al echipei
are deja o sectiune scrisa pentru om, nu pentru programator (Mihai,
2026-12-17: „la fiecare release sa trecem ce am imbunatatit").

Unealta e pura: primeste PR-urile ca JSON si scrie markdown. Reteaua (ce PR-uri
intra, de unde se iau) e treaba workflow-ului, ca formatarea sa poata fi
probata fara GitHub.

    python3 -I unelte/note-release.py --numar 476 --commit abc1234 \
        --data 2026-12-17T11:41:34Z --pr-uri pr.json > note.md
    python3 -I unelte/note-release.py --probe    # probele proprii

`--pr-uri` e o lista de `{"numar": 27, "titlu": "...", "corp": "<corpul PR>"}`,
in ordinea in care s-au unit. Un PR fara sectiunea „Pentru utilizator" intra cu
titlul lui: mai bine o linie seaca decat o gaura in lista.
"""

import argparse
import json
import re
import sys

# Textul fix de la coada notelor. Era in `ultima-versiune.yml`; a venit aici ca
# sa stea langa restul formatarii si sa intre in probe.
DESCARCARE = """\
Descarca gmotion-ui.exe, pune-l intr-un folder al tau si porneste-l.
**gmotion-ui.exe e aplicatia cu fereastra.** gmotion.exe e aceeasi logica
pe linia de comanda: cu dublu-clic isi scrie ajutorul si se inchide pe loc
(nu are fereastra), si se foloseste dintr-un terminal: gmotion --help.
De acolo inainte aplicatia se actualizeaza singura (butonul din bara laterala).
Windows poate avertiza la prima pornire (exe nesemnat): More info -> Run anyway."""

# `## Pentru utilizator`, cu oricate diezuri si cu sau fara doua puncte.
ANTET_SECTIUNE = re.compile(r"^(#{2,6})\s*pentru\s+utilizator\s*:?\s*$", re.I)
ANTET_ORICARE = re.compile(r"^(#{1,6})\s+\S")


def versiune(numar):
    """Numarul de build asa cum il vede omul: 478 -> „4.78" (Mihai,
    2026-12-17). Continua numerotarea v3.4 a Python-ului din `mostenire/`.
    Manifestul si comparatia raman pe intregul `numar`: punctul e doar
    pentru ochi (titlul release-ului, tag-ul `v4.78`, notele)."""
    n = int(numar)
    return f"{n // 100}.{n % 100:02d}"


def sectiunea_pentru_utilizator(corp):
    """Textul de sub `## Pentru utilizator`, pana la urmatorul antet de acelasi
    nivel sau mai mare. `None` daca PR-ul n-are sectiunea."""
    if not corp:
        return None
    linii = corp.replace("\r\n", "\n").split("\n")
    for i, linie in enumerate(linii):
        gasit = ANTET_SECTIUNE.match(linie.strip())
        if not gasit:
            continue
        nivel = len(gasit.group(1))
        out = []
        for urmatoare in linii[i + 1 :]:
            alt = ANTET_ORICARE.match(urmatoare.strip())
            if alt and len(alt.group(1)) <= nivel:
                break
            out.append(urmatoare)
        text = "\n".join(out).strip()
        return text or None
    return None


def note(numar, commit, data, pr_uri):
    """Notele intregi: antetul, ce s-a imbunatatit, apoi cum se descarca."""
    bucati = [f"**GMotion {versiune(numar)}** — {commit[:7]}, {data}."]
    imbunatatiri = []
    for pr in pr_uri:
        text = sectiunea_pentru_utilizator(pr.get("corp"))
        titlu = (pr.get("titlu") or "").strip() or f"PR #{pr['numar']}"
        if text:
            imbunatatiri.append(f"### {titlu} (#{pr['numar']})\n\n{text}")
        else:
            imbunatatiri.append(f"### {titlu} (#{pr['numar']})\n\n_Fara descriere pentru utilizator._")
    if imbunatatiri:
        bucati.append("## Ce s-a imbunatatit\n\n" + "\n\n".join(imbunatatiri))
    bucati.append("## Cum se instaleaza\n\n" + DESCARCARE)
    return "\n\n".join(bucati) + "\n"


def probe():
    """O verificare care n-a fost vazuta cazand nu e o verificare."""
    cazuri = 0

    def egal(primit, asteptat, ce):
        nonlocal cazuri
        cazuri += 1
        if primit != asteptat:
            print(f"CAZUT: {ce}\n  primit:   {primit!r}\n  asteptat: {asteptat!r}")
            sys.exit(1)

    egal(
        sectiunea_pentru_utilizator("## Pentru utilizator\n\nMerge mai repede.\n"),
        "Merge mai repede.",
        "sectiunea simpla",
    )
    egal(
        sectiunea_pentru_utilizator(
            "## Pentru utilizator\n\nA.\n\n## Decizii luate in locul tau\n\nB.\n"
        ),
        "A.",
        "se opreste la urmatorul antet de acelasi nivel",
    )
    egal(
        sectiunea_pentru_utilizator("## Pentru utilizator\n\nA.\n\n### Detaliu\n\nB.\n"),
        "A.\n\n### Detaliu\n\nB.",
        "un antet mai mic ramane inauntru",
    )
    egal(
        sectiunea_pentru_utilizator("# Pentru utilizator\n\nA.\n"),
        None,
        "un singur diez nu e sectiunea",
    )
    egal(
        sectiunea_pentru_utilizator("## pentru utilizator:\n\nA.\n"),
        "A.",
        "litere mici si doua puncte",
    )
    egal(sectiunea_pentru_utilizator(None), None, "corp lipsa")
    egal(sectiunea_pentru_utilizator("Fara antete."), None, "fara sectiune")
    egal(
        sectiunea_pentru_utilizator("## Pentru utilizator\n\n## Altceva\n"),
        None,
        "sectiune goala = ca si cum n-ar fi",
    )
    egal(
        sectiunea_pentru_utilizator("## Pentru utilizator\r\n\r\nA.\r\n"),
        "A.",
        "terminatoare CRLF",
    )

    egal(versiune(478), "4.78", "numarul cu punct")
    egal(versiune("476"), "4.76", "si dintr-un sir")
    egal(versiune(500), "5.00", "trecerea peste suta")
    egal(versiune(4), "0.04", "numar mic, doua zecimale")

    n = note("476", "abc1234def", "2026-12-17T11:41:34Z", [])
    egal(n.splitlines()[0], "**GMotion 4.76** — abc1234, 2026-12-17T11:41:34Z.", "antetul")
    egal("## Ce s-a imbunatatit" in n, False, "fara PR-uri, fara sectiunea de schimbari")
    egal("## Cum se instaleaza" in n, True, "instructiunile raman mereu")

    n = note(
        "476",
        "abc1234def",
        "2026-12-17",
        [
            {"numar": 29, "titlu": "Coloanele in flux", "corp": "## Pentru utilizator\n\nMai repede.\n"},
            {"numar": 30, "titlu": "Ceva", "corp": "Fara sectiune."},
        ],
    )
    egal("### Coloanele in flux (#29)" in n, True, "antet pe PR")
    egal("Mai repede." in n, True, "textul PR-ului")
    egal("### Ceva (#30)" in n, True, "PR fara sectiune intra cu titlul")
    egal("_Fara descriere pentru utilizator._" in n, True, "semnul pentru PR fara sectiune")

    print(f"note-release: {cazuri} probe trecute")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--numar")
    p.add_argument("--commit")
    p.add_argument("--data")
    p.add_argument("--pr-uri", help="fisier JSON cu PR-urile unite; lipsa = niciunul")
    p.add_argument("--probe", action="store_true", help="ruleaza probele proprii")
    p.add_argument(
        "--doar-versiune",
        action="store_true",
        help="scrie doar numarul cu punct (478 -> 4.78) si iese; cere --numar",
    )
    a = p.parse_args()
    if a.probe:
        probe()
        return
    if a.doar_versiune:
        if not a.numar:
            p.error("--numar e obligatoriu")
        print(versiune(a.numar))
        return
    for nume in ("numar", "commit", "data"):
        if not getattr(a, nume):
            p.error(f"--{nume} e obligatoriu")
    pr_uri = []
    if a.pr_uri:
        with open(a.pr_uri, encoding="utf-8") as f:
            pr_uri = json.load(f)
    sys.stdout.write(note(a.numar, a.commit, a.data, pr_uri))


if __name__ == "__main__":
    main()
