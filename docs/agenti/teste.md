# Teste

Cand scrii, repari sau citesti un test care cade.

## Din sectiunea 6 (Cod)

- Nicio functie publica fara test.
- **Un test care umbla la variabile de mediu trebuie serializat cu un lacat.**
  `cargo test` ruleaza in paralel in acelasi proces. Fara lacat, testul trece
  azi si cade aleator peste o luna.
- **Un fisier temporar al unui test are nume unic pe apel.** Acelasi proces,
  aceleasi teste in paralel: un nume previzibil (marimea datelor, eticheta
  testului) e stare partajata, si doua teste isi suprascriu datele unul altuia.
  Contor atomic sau pid plus contor, nu altceva (2026-12-05: un ajutor `sha()`
  numit dupa lungimea octetilor pica poarta o rulare din cateva zeci).
- **Cand un test cade pe un numar, prima ipoteza e ca numarul din test e
  gresit.** Intr-un test cu date construite de mana, cifra asteptata e cel putin
  la fel de usor de gresit ca si codul. S-a intamplat de trei ori la etapele 4-5.
  Numara din nou inainte sa „repari" codul.

## De ce fixture-ul de referinta nu se regenereaza (regula 2)

Un fixture regenerat ca sa treaca un test e exact mecanismul prin care au
divergat cele doua motoare din v3.4: fiecare „reparatie" muta tinta cu cat era
greseala, si dupa cateva runde nu mai exista nimic cu care sa compari. De aia
`referinta/rezultate_js.json` se schimba doar prin
`unelte/regenereaza-fixture.sh`, ca pas propriu, cu motivul in `JURNAL.md`, iar
cand un test de conformitate cade prima ipoteza e ca portul Rust e gresit.
