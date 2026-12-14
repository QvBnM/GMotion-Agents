# Cod

Cand scrii sau muti cod Rust, despici un fisier sau atingi un `CRATE.md`.

## 4. Un fisier se separa doar daca are o cauza de eroare proprie

Nu despicam fisiere ca sa bifam module. `core` are `normalizare` /
`segmentare` / `diff` separat fiindca se strica fiecare altfel: fals
„modificat", blocuri taiate prost, blocuri imperecheate gresit. Partea de Win32
va fi un singur fisier: DPI, monitoare, DWM si handle-uri sunt aceeasi
categorie de bug.

Fiecare fisier incepe cu un antet de 3-5 linii: ce rol are si **ce categorie
de bug ii apartine**.

## 5. Fiecare crate are un `CRATE.md`

Sabloane identice peste tot, ca sa fie clar unde se cauta. Sectiuni fixe:
`Rol`, `Nu face`, `API public`, `Invariante`, `Erori tipice`, `Testare`,
`Depanare`. Vezi `rust/core/CRATE.md`.

`CRATE.md` contine o linie `<!-- api-hash: ... -->`. Daca schimbi API-ul public
si nu actualizezi `CRATE.md`, poarta cade. Hash-ul nou se ia din iesirea portii
sau din `unelte/api-hash.sh <crate>`.

## Din sectiunea 3 (Arhitectura)

- Logica se poate actiona fara interfata. Orice lucru pe care-l face aplicatia
  trebuie sa fie accesibil din `cli`. Daca o functie exista doar in spatele unui
  buton, nu poate fi depanata.

## Din sectiunea 6 (Cod)

- Fara `unwrap()` / `expect()` / `panic!` pe cale care vede date de la
  utilizator sau din baza de date. In teste si la invariante imposibile, da.
- **Fara diacritice, nicaieri**: nici in interfata, nici in mesaje,
  comentarii sau documente. Poarta verifica. Exceptia: date de test care
  verifica intentionat nume cu diacritice ale utilizatorului, marcate pe
  aceeasi linie cu `diacritice-permise`. Identificatorii din cod in romana,
  consecvent cu ce exista deja.
- `cargo clippy --all-targets -- -D warnings` trebuie sa taca.
- **Cod in spatele unui `cfg` pentru alta tinta nu e verificat de nimic pe
  masina de dezvoltare** — nici `build`, nici `clippy`, nici testele se uita la
  el. Poarta ruleaza `cargo check` si pe `x86_64-pc-windows-msvc` tocmai pentru
  asta. Cand scrii `#[cfg(windows)]`, rulezi poarta inainte sa spui ca merge.
- **Un tip care tine acreditari nu are `Debug` derivat.** Ar tipari parola la
  primul `dbg!` sau in orice mesaj de panica. Se scrie de mana, cu redactare.
