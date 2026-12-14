# Etapa 41 — Lista de probleme din review (2026-12-07)

**Stare:** AMANATA
**Amanata:** 2026-12-10, lucrul s-a mutat pe etapa 44 (aplicatia pe orice marime de fereastra), cerere a lui Mihai; asteapta si proba lui pe Windows (prima apasare pe Compara, bara de titlu, masuratoarea). Se reia dupa etapa 44.
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-12-07 · **Incheiata:** —

## Scop

Lista de probleme stransa de Mihai dupa o sesiune de folosire a aplicatiei
(`Probleme_noi.docx`): bug-uri, UX, vizual si performanta. La final: prima
apasare pe Compara intra in ecran, o sesiune deja pornita nu se mai dubleaza,
compararea offline e un ecran cu sesiunile ei in bara, log-ul se vede si se
filtreaza din bara, tema Light are paleta ei, iar bara de titlu e a noastra.

## Criterii de terminare

Grupate ca in plan: bug-uri blocante, UX, diagnostic, vizual, performanta.

**Bug-uri**

- [ ] prima apasare pe „Compara" intra in ecranul de rezultate. **Nu s-a
      reprodus** in container, nici din teste, nici conducand fereastra pe
      X: de-aia criteriul ramane nebifat — nu exista testul care sa cada pe
      codul vechi. Ce s-a facut e structural: `Stare::ecran_tinta` e acum
      singurul loc care decide ce ecran se vede, iar o reconciliere la
      120 ms repara o divergenta si o scrie in jurnal, deci daca mai apare,
      se vede in panoul de jurnal, cu ora ei.
- [x] niciun buton taiat sau acoperit la 1366x768, 1440x900 si 1920x1080,
      pe conectare, lista si editor, in amandoua temele: fereastra condusa
      pe X la fiecare marime, cu captura (`cercetare/capturi/etapa-31/`).
      Asa s-a vazut si ca hasura golurilor ramane intunecata daca schimbi
      tema cu editorul deschis.
- [x] o zona care are deja o sesiune pornita e marcata in bara, iar clicul pe
      ea intra in sesiunea existenta; nu porneste alta.

**UX**

- [x] compararea offline e un ecran al ei (`EcranShell` propriu), nu un panou
      peste conectare.
- [x] o comparare offline se salveaza ca sesiune, se redenumeste din bara, si
      compararile offline se stivuiesc sub zona lor.
- [x] sesiunile au **zona lor**, sub-categorie a conexiunilor, cu ecranul ei:
      toate compararile salvate, cu reluare, redenumire si uitare. Compararea
      de obiecte nu mai arata sesiuni: randul ei duce la compararea pornita
      acum (Mihai, 2026-12-07, dupa ce a vazut prima forma).
- [x] actualizarea la o versiune noua arata ce se intampla: panou peste tot,
      cu fisierul de acum si bara de progres, si nimic apasabil dedesubt
      (Mihai: „sa vad ca se intampla ceva").
- [x] bara laterala porneste stransa in Editor si Deploy, lata in rest;
      alegerea manuala pe un ecran se tine minte cat tine sesiunea.
- [x] butonul de latime **chiar strange bara**: memoria desenului se imparte
      intre clonele lui `deseneaza` (`memorie::Memorie`), altfel fiecare
      redesenare parea o schimbare de ecran si regula lateste bara inapoi
      (Mihai, 2026-12-07: „daca dau sa se faca bara laterala mica, nu se
      face"). Probat pe binarul real, condus pe X: dupa clic bara e de 64 px.
- [~] randul de legaturi din dreapta-sus: „Comparare offline", „Setari" si
      „Ajutor" au plecat (erau si in bara). A ramas „Deschide un
      instantaneu", care nu e o zona si n-are unde merge in bara fara sa
      devina una; se lasa asa pana spune Mihai altfel.

**Diagnostic**

- [x] panou de log in bara: nivel (info / atentie / eroare), ora, sursa,
      mesaj; filtru pe nivel, copiere si export intr-un fisier.
- [x] log-ul de jos de pe ecranul de conectare s-a scos (nu in doua locuri).

**Vizual**

- [x] paleta `LUMINOS` refacuta ca paleta proprie, nu inversul celei
      intunecate: contrast verificat pe toate perechile text/fundal, stari
      hover / activ / apasat si contururi distincte; testul de contrast
      existent trece pe valorile noi.
- [x] culorile scrise de mana in `.slint` (umbre, voaluri, `Sapat`) mutate in
      paleta; verificare in poarta ca `.slint` nu mai contine culori literale.
- [x] globul din marca se distinge la 24 px si la 160 px, in amandoua temele.
- [x] ecranul de incarcare se vede cel putin 900 ms, oricat de repede ar
      porni aplicatia; se sare in continuare cu o tasta sau un clic.
- [~] bara de titlu proprie, in tema, cu minimize / maximize / close; probata
      pe Windows de Mihai (tragere, dublu clic, snap, redimensionare).

**Performanta**

- [~] masuratoare cu `masura_ui` pe instantaneul de 12.000 de obiecte
      (`proba`, 1920x1080, randare software): derulare lenta medie 5,8 ms /
      p95 8,2 / max 10,6; derulare rapida medie 6,4 / p95 7,1 / max 8,0 —
      **sub 16 ms**. In editor, partea de Rust e 2-4 ms (8 ms la prima
      deschidere), dar **desenarea software** a ecranului plin tine
      17-25 ms, deci totalul unui clic trece de 16 ms. Nu e lucru facut pe
      firul ferestrei: e costul randarii software la 1920x1080, pe care
      `--gpu` il scoate din discutie. Criteriul ramane nebifat pana la o
      masuratoare pe Windows, de Mihai, in amandoua modurile.
- [x] Upgrade CORE scos din cod (crate, comenzi `cli`, zona si ecranul):
      workspace-ul nu-l mai contine, poarta verde fara el.
- [x] „Comparare obiecte" fara conexiune arata ce se face intai, cu buton
      spre Conexiuni, in loc sa repete formularul.
- [x] in „alege unde merge blocul": clicul in afara chenarelor iese din mod,
      iar indiciul s-a mutat sus, sub antetul obiectului.
- [x] jurnalul din fereastra prinde tot ce ruleaza in fundal (lucrurile pe
      fir, cu durata, si interogarile catre SQL Server), ca sa se poata
      copia si trimite.

**Comune**

- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. bug-urile blocante (prima apasare, butoane, sesiune existenta);
2. UX: ecranul offline cu sesiunile lui, bara laterala, duplicatele;
3. panoul de log;
4. vizual: paleta Light, globul, incarcarea, bara de titlu;
5. performanta, masurata la capat (pasii de mai sus schimba ce se deseneaza).

## Jurnal de lucru

- **2026-12-07** Deschisa. Inainte: branch-ul sesiunii era cu 45 de commit-uri
  in urma varfului; adus pe varf si pus `main` ca oglinda automata a lui
  (`main-la-zi.yml`), ca sa nu se mai lucreze pe o versiune veche. Etapa 40
  amanata (asteapta raspunsurile lui Mihai), si starea `AMANATA` adaugata in
  poarta pentru cazul asta.
  Raspunsurile lui Mihai la deschidere: bara stransa doar in Editor si Deploy;
  log-ul ca sertar in bara, cel vechi dispare; bara de titlu proprie;
  `gmotion.exe` ramane cum e, doar se explica.

  Lucrul propriu-zis, in ordinea commit-urilor: paleta luminoasa proprie,
  marca pe fond deschis, jurnalul ca sertar + bara care se strange singura +
  intrarea care se vede, compararea offline ca ecran, sesiunile in bara,
  gmotion.exe explicat, bara de titlu proprie, culorile din `.slint` in
  paleta.
  Masuratoarea de performanta la capat, pe instantaneul de 12.000 de obiecte
  (vezi criteriul): derularea e sub 16 ms, clicul din editor nu, din cauza
  randarii software a ecranului plin.

- **2026-12-07, seara** Mihai, dupa ce a vazut sesiunile in bara: stiva o
  vrea la compararea offline, nu la compararea de obiecte, iar sesiunile sa
  se ia „din zona de sesiuni" — „o sub categorie la conectare cu ecranul ei".
  Facut: randul „Sesiuni" sub Conexiuni, ecran nou cu toate sesiunile
  (reia / redenumeste / uita), si sesiunile scoase de sub compararea de
  obiecte. Pe langa: actualizarea arata un panou cu progresul, cat se
  descarca si se inlocuiesc exe-urile.

- **2026-12-07, tarziu** Mihai, din jurnalul copiat din aplicatie: butonul de
  latime nu strangea bara. Cauza n-a fost in `Meniu`, ci in desen: memoria
  redesenarii era un `Cell` captat, iar `deseneaza` se cloneaza per callback,
  deci se copia. Vezi `JURNAL.md`. Jurnalul cerut cu o ora inainte e exact ce
  a aratat unde e: trei linii puse azi in `meniu.rs` au dat ordinea
  apasare -> „ecran schimbat" -> „asezata de regula".

- **2026-12-07, noaptea** Paleta: tema GitHub (Primer) pentru ambele moduri,
  aleasa de Mihai dupa un laborator HTML cu opt teme consacrate masurate pe
  testele de contrast (`JURNAL.md`). Ajustata doar cat sa treaca toate
  perechile; „editabil" in movul GitHub. Asteapta „da"-ul lui Mihai pe
  capturile din aplicatie.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**2026-12-07, dupa review** — trei lucruri cerute de Mihai pe langa
scoaterea Upgrade CORE: zona „Comparare obiecte" fara conexiune arata acum
ce se face intai (si butonul spre Conexiuni), in editor clicul in afara
chenarelor iese din „alege unde merge blocul" iar indiciul s-a mutat sus, si
panoul de jurnal prinde tot ce ruleaza in fundal (fiecare lucru pe fir cu
durata lui, fiecare interogare catre server). **De aici incolo, un bug
raportat vine cu jurnalul copiat din panou.**

**2026-12-07, etapa 41 — review-ul lui Mihai.** Facut si impins: paleta
luminoasa proprie, marca lizibila pe fond deschis, intrarea care sta cel
putin 1,1 s, jurnalul ca sertar in bara (cu filtru, copiere si export),
compararea offline ca ecran al ei, sesiunile stivuite in bara (clic = reia
sesiunea, creion = redenumeste, cruce = uita), bara laterala care se strange
singura in Editor si Deploy, bara de titlu proprie si culorile din `.slint`
mutate in paleta (cu verificare in poarta).

Seara, dupa ce Mihai a vazut sesiunile in bara, s-au mutat inca o data:
**zona de sesiuni** e acum o sub-categorie a conexiunilor, cu ecranul ei
(toate sesiunile, cu reluare / redenumire / uitare); in bara raman stivuite
doar compararile offline, sub zona lor; compararea de obiecte nu mai arata
sesiuni, randul ei duce la compararea pornita acum. Tot atunci:
**actualizarea arata ce face** — un panou peste tot, cu fisierul de acum si
bara de progres, cat se descarca si se inlocuiesc exe-urile.

Tarziu, din jurnalul copiat din aplicatie: **butonul de latime al barii nu
strangea bara**. Nu `Meniu` era de vina, ci desenul — memoria redesenarii era
un `Cell` captat in inchidere, iar `deseneaza` se cloneaza la fiecare legare de
callback, deci se copia: fiecare redesenare parea o schimbare de ecran si
regula lateste bara inapoi. Acum toate memoriile desenului trec prin
`gmotion_app::memorie::Memorie`, al carui `Clone` imparte celula (test:
`clona_imparte_aceeasi_memorie`). Probat si pe binarul real, condus pe X.

**Ce astept de la Mihai, ca sa se poata inchide etapa:**

1. **Bara de titlu, pe Windows.** Tragerea de bara, dublu-clicul care
   mareste, dezlipirea cand tragi o fereastra marita, snap-ul la margini si
   redimensionarea din cele opt margini. Nimic din astea nu se poate proba
   pe Linux fara manager de ferestre; daca ceva nu merge, scrie care din ele.
2. **Primul clic pe „Compara".** Nu s-a reprodus aici. Daca mai apare, uita-te
   in panoul de jurnal: o divergenta intre ecranul cerut si cel aratat se
   repara singura in 120 ms si lasa o linie de atentie cu ora. Linia aia imi
   spune unde sa caut.
3. **Cadrele, pe baza reala** (`unelte\porneste.bat --fps`, apoi iar cu
   `--gpu`): `peste_16_7` la derularea listei si la clicul din editor. Aici,
   pe 12.000 de obiecte, derularea sta sub 16 ms, dar desenarea **software** a
   ecranului plin la 1920x1080 tine singura 17-25 ms, deci clicul din editor
   trece de prag. Cifra ta decide daca mai e de lucru sau doar de pornit pe
   placa video.

**2026-12-07, noaptea — tema GitHub.** `INTUNECAT` si `LUMINOS` sunt acum
GitHub Dark / Light, cu abaterile notate in `JURNAL.md`. Asteapta „da"-ul lui
Mihai pe capturi. Capcana: accentul e albastru, dar sfera din marca si
`SPATIU` (meniul pe cer) au ramas chihlimbar / turcoaz — daca se vrea si ele
in GitHub, e o decizie separata.

## Ce a iesit altfel decat planul

- **Primul clic pe "Compara" nu s-a reprodus.** Nici din teste, nici
  conducand fereastra pe X. Criteriul cerea un test care cade pe codul vechi;
  acela nu exista, deci criteriul ramane nebifat, desi drumul a fost facut
  mai greu de stricat (`ecran_tinta` ca unic loc de decizie, plus o
  reconciliere care se plange in jurnal). De bifat dupa ce Mihai spune daca
  mai apare, si cu ce scrie jurnalul atunci.
- **Butoanele ferestrei nu lipseau: erau cele native.** Intrebarea din review
  ("unde sunt minimize / scale / close?") avea alt raspuns decat parea: erau
  acolo, dar in rama Windows, straine de restul. Acum sunt ale noastre, si
  odata cu ele am mostenit tragerea, dublu-clicul si redimensionarea —
  niciuna nu se poate proba aici, deci toate asteapta Windows.
- **Jumatate din bug-urile vizuale le-am gasit abia conducand fereastra**, nu
  citind codul: creionul de redenumire care disparea exact cand ajungeai cu
  cursorul pe el (un `if hover` peste o alta zona de atingere), si hasura
  golurilor care ramanea intunecata dupa schimbarea temei. Niciunul nu s-ar
  fi vazut intr-o captura facuta din cod.
- **Tabul "Sesiuni" de pe conectare a disparut cu totul**, nu doar s-a
  marcat: odata ce sesiunile stau in bara, lista din ecran era a doua copie a
  aceleiasi liste. A ramas doar banda cu sesiunea potrivita alegerii curente.
  Pana la capatul zilei s-a mai mutat o data: lista intreaga are acum ecranul
  ei, sub Conexiuni, iar in bara stau doar compararile offline. Prima forma
  (toate sesiunile stivuite sub compararea de obiecte) a trait o jumatate de
  zi — vazuta pe ecran, nu era ce voia Mihai.
- **`gmotion.exe` n-a fost un bug.** E binarul de linie de comanda; se
  inchidea pe loc la dublu-clic fiindca isi scrie ajutorul. Reparatia a fost
  o explicatie in README si in notele de release.
- **Butonul „Compara" a disparut odata cu tabul Sesiuni** (3d12861) si nu l-a
  prins nimic: niciun test nu apasa butonul, iar capturile s-au uitat la
  carduri. Pus la loc pe 2026-12-08, cu test care il cauta si il apasa la
  1440x900, 1366x768 si 1024x768.
