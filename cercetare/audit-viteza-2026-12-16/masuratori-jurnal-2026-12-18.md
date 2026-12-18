# K-VIT-DATE-4 — masuratori pe jurnal, inainte si dupa

**Data:** 2026-12-18 · **Etapa:** 52 · **Gasirea:** `date-si-pornire.md`,
K-VIT-DATE-4 · **Decizia:** `JURNAL.md`, 2026-12-18.

## Cum s-a masurat

Banc in afara repo-ului (scratchpad), nu in `rust/`: un binar care porneste
jurnalul cu fisier, exact ca aplicatia cu fereastra (`porneste_cu_fisier`), si
scrie `n` evenimente pe tinta `gmotion::db`, cu doua campuri si un mesaj de
lungimea celui real („obiect fara definitie (criptat)..."). Profilul e acelasi
cu al exe-ului livrat: `opt-level = 3`, `lto = true`, `codegen-units = 1`.

Doua feluri de evenimente, ca straturile sa se poata despleti:

- `debug` — exact drumul din gasire: stratul de fisier (filtru `gmotion=debug`)
  plus `StratTampon` (panoul de jurnal). Stratul de terminal are filtrul `info`,
  deci nu se atinge de el.
- `warn` — ce se intampla la un obiect criptat: pe langa cele doua, si stderr
  (aruncat in `/dev/null`, ca sa nu masuram terminalul).

Binarul „inainte" si cel „dupa" s-au construit amandoua si s-au rulat
**intercalat**, pe acelasi nucleu (`taskset -c 0`), 12 rulari de 20.000 de
evenimente fiecare: masina asta are zgomot de 1,7x intre rulari, iar
intercalarea il pune pe amandoua la fel. Se da mediana, si minimul langa ea.

Alocarile s-au numarat separat, cu un alocator global care numara (incetineste,
deci nu se amesteca cu masurarea timpului).

## Timp pe eveniment

| Drum | Inainte (mediana / min) | Dupa (mediana / min) | Mediana |
|---|---|---|---|
| `debug` — fisier + panou | 3,01 / 2,92 us | 2,19 / 2,15 us | **-27%** |
| `warn` — si stderr | 4,77 / 4,36 us | 3,79 / 3,48 us | **-21%** |

## Alocari pe eveniment

| Drum | Inainte | Dupa | |
|---|---|---|---|
| `debug` — alocari | 28,0 | 21,0 | -25% |
| `debug` — octeti alocati | 1465 | 917 | **-37%** |
| `warn` — alocari | 43,0 | 35,0 | -19% |
| `warn` — octeti alocati | 2153 | 1428 | -34% |

## Apeluri `write` catre sistem

Numarate cu `strace -f -c -e trace=write`, la 20.000 de evenimente `debug`:

| | Inainte | Dupa |
|---|---|---|
| apeluri `write` | 20.001 | **446** |

De 45 de ori mai putine. **Asta e cifra care conteaza pe masina lui Mihai, nu
microsecundele.** Aici un `write` a costat 8 us, pe un disc de container; pe un
Windows Server cu antivirus care se uita la fiecare scriere in
`%APPDATA%\GMotion\jurnale` costa mult mai mult, si nu se poate masura de aici.
Microsecundele de mai sus sunt deci marginea de jos a castigului, nu toata.

## Obiectele criptate

Gasirea spune: un `warn!` pe **fiecare** obiect criptat, in mijlocul citirii.
Pe o baza de furnizor cu 5.000 de obiecte criptate, inainte: 5.000 de
evenimente x 4,77 us = **~24 ms** si ~5.000 de apeluri de sistem in plus, chiar
pe drumul citirii. Dupa: **un singur eveniment pe baza**.

Nemasurat pe o baza adevarata: aici nu exista SQL Server. Cifra de mai sus e
costul masurat al unui eveniment inmultit cu numarul de obiecte, nu o rulare.

## Ce n-a intrat in masuratoare

- Panoul de jurnal deschis: el citeste `linii(0)` la fiecare redesenare, adica
  toate cele 2.000 de linii din tampon. Alta gasire, nu asta.
- Stratul de terminal cand `GMOTION_JURNAL` / `RUST_LOG` e dat de om: atunci
  filtrul lui bate, si poate cobori sub `info`.
