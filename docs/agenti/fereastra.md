# Fereastra

Cand atingi `rust/fereastra`, un `.slint`, un text din interfata sau un ecran facut dupa o macheta.

## Din sectiunea 6 (Cod)

- **Niciun text pentru om scris direct in `.slint`.** Toate trec prin
  `fereastra::texte`, care le tine in romana si engleza; `.slint` citeste din
  globalul `Texte`. Un text nou se adauga in ambele limbi, altfel nu
  compileaza. Comutatorul de limba din fereastra le schimba pe toate si tine
  minte alegerea (Mihai, 2026-11-18).
- **Denumirile celor doua parti sunt „Before" si „After"**, in ambele limbi
  (Mihai, 2026-11-25; inainte „Martor" / „Modificata", care induceau in
  eroare): Before e starea de dinainte (de exemplu baza inainte de deploy),
  After e starea de dupa, in care se vede ce s-a adus in plus. Orice eticheta
  de rol are la hover explicatia (`Texte.sfat-before` / `sfat-after`). Nu
  „sursa" / „baza" / „tinta" / „martor" in textele catre utilizator din
  fereastra; in cod, `referinta` / `tinta` / `martor` raman (asa e si in
  `cli` si in plan), iar `cli` isi pastreaza deocamdata textele lui.

## Din sectiunea 10 (Ce inseamna „gata")

**Un ecran facut dupa o macheta trebuie sa arate ca macheta.** Macheta e
tinta, nu inspiratie. Criteriile etapei descriu aspectul, nu doar functiile,
iar bifa cere captura la aceeasi rezolutie pusa langa macheta si „da"-ul lui
Mihai pe pereche. O diferenta fata de macheta se cere inainte, nu se
explica dupa (etapa 16 a fost bifata pe functii si nu semana deloc).

**Capturi doar la cerere** (Mihai, 2026-12-11: „nu mai face capturi daca
nu ti le cer; sunt relevante cand nu sunt la calculator"). Implicit, un
criteriu de aspect se bifeaza pe proba lui Mihai in aplicatie, nu pe o
captura facuta din oficiu. Capturile se fac cand le cere el.
