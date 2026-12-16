#!/usr/bin/env python3
"""Verifica ca un exe Windows porneste pe Windows 7 / Server 2008 R2.

Citeste direct antetul PE (fara dumpbin, fara pachete): versiunea de
subsistem si tabelele de importuri (si cele cu incarcare intarziata). Cade
daca exe-ul cere o versiune de Windows mai noua decat 6.1 sau importa o
biblioteca ori o functie care pe Windows 7 nu exista: acolo exe-ul nu
porneste deloc („shcore.dll lipseste", „punctul de intrare ... nu a fost
gasit"), inainte de orice linie din `main`.

Lista de mai jos e a ce stim ca lipseste, nu a tot ce exista pe Windows 7:
o functie noua care nu e aici trece. De-aia se tipareste si lista intreaga
a importurilor, sa poata fi citita in jurnalul CI-ului.

    python3 -I unelte/importuri-win7.py gmotion.exe gmotion-ui.exe [--toate]

Decizia: JURNAL.md, 2026-12-16 (exe-urile publicate pornesc de la
Windows 7 / Server 2008 R2).
"""

import struct
import sys

# Windows 7 / Server 2008 R2 = 6.1
VERSIUNE_MAXIMA = (6, 1)

# Biblioteci care nu exista pe Windows 7 (nume cu litere mici). Seturile
# `api-ms-win-*` si `ext-ms-*` sunt redirectionari spre DLL-uri reale; pe 7
# exista doar o parte din ele, iar cu `crt-static` exe-ul nu are de ce sa le
# ceara: oricare apare, se citeste de mana.
DLL_LIPSA = {"shcore.dll", "combase.dll", "dcomp.dll", "coremessaging.dll"}
PREFIXE_LIPSA = ("api-ms-win-", "ext-ms-")

# Incarcate intarziat de `gmotion-ui` (rust/app/build.rs), cu inlocuitor pe 7
# in `rust/app/src/win7.rs`: acceptate doar intarziat si doar cu functiile
# astea. Altele, sau aceleasi importate direct, raman refuzate.
INTARZIATE_ACOPERITE = {
    "combase.dll": {"CoCreateFreeThreadedMarshaler", "CoTaskMemFree", "CoTaskMemAlloc"},
    "api-ms-win-core-winrt-error-l1-1-0.dll": {"RoOriginateErrorW"},
}

# Functii din biblioteci care exista pe 7, dar au aparut mai tarziu.
FUNCTII_LIPSA = {
    # kernel32 / kernelbase, Windows 8+
    "WaitOnAddress", "WakeByAddressSingle", "WakeByAddressAll",
    "GetSystemTimePreciseAsFileTime", "CreateFile2", "CopyFile2",
    "GetCurrentThreadStackLimits", "GetOverlappedResultEx",
    "PrefetchVirtualMemory", "DiscardVirtualMemory", "VirtualAlloc2",
    "MapViewOfFile3", "SetThreadDescription", "GetThreadDescription",
    "GetFileInformationByName",
    "GetPackageFamilyName", "GetCurrentPackageFullName",
    # bcryptprimitives, Windows 10
    "ProcessPrng",
    # user32, DPI pe monitor (8.1 / 10)
    "GetDpiForWindow", "GetDpiForSystem", "SetProcessDpiAwarenessContext",
    "SetThreadDpiAwarenessContext", "AdjustWindowRectExForDpi",
    "EnableNonClientDpiScaling", "GetSystemMetricsForDpi",
    "SystemParametersInfoForDpi", "GetDpiForMonitor", "SetProcessDpiAwareness",
    # WinRT, Windows 8+
    "RoInitialize", "RoGetActivationFactory", "WindowsCreateString",
    "CoIncrementMTAUsage",
}


def rva_la_pozitie(sectiuni, rva):
    for va, marime_virtuala, pozitie, marime_bruta in sectiuni:
        if va <= rva < va + max(marime_virtuala, marime_bruta):
            return pozitie + (rva - va)
    raise ValueError(f"RVA 0x{rva:x} nu e in nicio sectiune")


def sir(date, pozitie):
    sfarsit = date.index(b"\0", pozitie)
    return date[pozitie:sfarsit].decode("ascii", "replace")


def importuri(date):
    """(versiune_os, versiune_subsistem, {dll: [functii]})."""
    if date[:2] != b"MZ":
        raise ValueError("nu e un exe (lipseste MZ)")
    pe = struct.unpack_from("<I", date, 0x3C)[0]
    if date[pe:pe + 4] != b"PE\0\0":
        raise ValueError("nu e un exe PE")
    coff = pe + 4
    nr_sectiuni = struct.unpack_from("<H", date, coff + 2)[0]
    marime_optional = struct.unpack_from("<H", date, coff + 16)[0]
    opt = coff + 20
    magic = struct.unpack_from("<H", date, opt)[0]
    if magic != 0x20B:
        raise ValueError(f"nu e PE32+ (x64): magic 0x{magic:x}")
    os_ver = struct.unpack_from("<HH", date, opt + 40)
    sub_ver = struct.unpack_from("<HH", date, opt + 48)
    nr_directoare = struct.unpack_from("<I", date, opt + 108)[0]
    directoare = [struct.unpack_from("<II", date, opt + 112 + 8 * i) for i in range(nr_directoare)]
    sectiuni = []
    s = opt + marime_optional
    for i in range(nr_sectiuni):
        marime_virtuala, va, marime_bruta, pozitie = struct.unpack_from("<IIII", date, s + 40 * i + 8)
        sectiuni.append((va, marime_virtuala, pozitie, marime_bruta))

    rezultat = {}

    def thunk_uri(rva_nume, dll):
        functii = rezultat.setdefault(dll, [])
        p = rva_la_pozitie(sectiuni, rva_nume)
        while True:
            t = struct.unpack_from("<Q", date, p)[0]
            if t == 0:
                break
            if t & (1 << 63):
                functii.append(f"#{t & 0xFFFF}")
            else:
                functii.append(sir(date, rva_la_pozitie(sectiuni, t & 0x7FFFFFFF) + 2))
            p += 8

    # 1 = importuri, 13 = importuri cu incarcare intarziata
    if nr_directoare > 1 and directoare[1][0]:
        p = rva_la_pozitie(sectiuni, directoare[1][0])
        while True:
            orig, _, _, nume, first = struct.unpack_from("<IIIII", date, p)
            if not (orig or nume or first):
                break
            thunk_uri(orig or first, sir(date, rva_la_pozitie(sectiuni, nume)).lower())
            p += 20
    if nr_directoare > 13 and directoare[13][0]:
        p = rva_la_pozitie(sectiuni, directoare[13][0])
        while True:
            atribute, nume, _, _, int_rva, _, _, _ = struct.unpack_from("<IIIIIIII", date, p)
            if not (nume or int_rva):
                break
            if not atribute & 1:
                raise ValueError("import intarziat in formatul vechi (VA, nu RVA)")
            thunk_uri(int_rva, sir(date, rva_la_pozitie(sectiuni, nume)).lower() + " (intarziat)")
            p += 32
    return os_ver, sub_ver, rezultat


def verifica(cale, toate):
    with open(cale, "rb") as f:
        date = f.read()
    os_ver, sub_ver, imp = importuri(date)
    probleme = []
    for ce, v in (("sistemul de operare", os_ver), ("subsistemul", sub_ver)):
        if tuple(v) > VERSIUNE_MAXIMA:
            probleme.append(f"cere {ce} {v[0]}.{v[1]} (Windows 7 e 6.1)")
    for dll, functii in sorted(imp.items()):
        baza = dll.replace(" (intarziat)", "")
        acoperite = INTARZIATE_ACOPERITE.get(baza) if dll.endswith(" (intarziat)") else None
        if acoperite is not None:
            for fn in functii:
                if fn not in acoperite:
                    probleme.append(f"importa {fn} din {dll}, fara inlocuitor pe Windows 7")
            continue
        if baza in DLL_LIPSA or baza.startswith(PREFIXE_LIPSA):
            probleme.append(f"importa {dll}, care nu exista pe Windows 7")
        for fn in functii:
            if fn in FUNCTII_LIPSA:
                probleme.append(f"importa {fn} din {dll}, care nu exista pe Windows 7")
    print(f"{cale}: sistem {os_ver[0]}.{os_ver[1]}, subsistem {sub_ver[0]}.{sub_ver[1]}, "
          f"{sum(len(f) for f in imp.values())} importuri din {len(imp)} biblioteci")
    for dll, functii in sorted(imp.items()):
        if toate:
            print(f"  {dll}: {' '.join(sorted(functii))}")
        else:
            print(f"  {dll}: {len(functii)}")
    for p in probleme:
        print(f"  NU MERGE PE WINDOWS 7: {p}")
    return not probleme


def main(argumente):
    toate = "--toate" in argumente
    cai = [a for a in argumente if a != "--toate"]
    if not cai:
        print(__doc__)
        return 2
    bune = True
    for c in cai:
        try:
            bune = verifica(c, toate) and bune
        except (OSError, ValueError, struct.error) as e:
            print(f"{c}: nu pot citi importurile: {e}")
            bune = False
    return 0 if bune else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
