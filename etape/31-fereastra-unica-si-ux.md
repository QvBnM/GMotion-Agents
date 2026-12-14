# Etapa 31 — fereastra unica si remedierile de interfata din proba lui Mihai

**Stare:** INCHEIATA
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-11-25 · **Incheiata:** 2026-11-25

## Scop

Proba lui Mihai din 2026-11-25 (`Analiza_GMotion_RUST.docx`, cererea
`PROMPT-GMotion-UX.md`): aplicatia ingheata la mutare si se inchide cu
-805306369, fiecare ecran e o fereastra care se inchide si se redeschide
in alt loc, iar lista, panoul de detalii si conectarea au zeci de lucruri
care incurca. La final: o singura fereastra, pe monitorul potrivit, fara
inghetari, cu ecranele trecand unul in altul, si toate punctele A-H din
cerere rezolvate sau lasate cu motiv in `cercetare/lipsuri-portare.md`.

## Criterii de terminare

- [x] **A1** porneste pe monitorul cursorului, centrata, cel mult cat zona de
      lucru; reia locul de data trecuta daca monitorul mai exista (test pe
      `monitor::alege_geometria`)
- [ ] **A2** mutarea intre monitoare cu alta marire nu mai intra in bucla
      (fara scara proprie peste sistem; test cu zece factori pe fiecare ecran);
      ceas de garda care scrie in jurnal daca interfata nu raspunde.
      *Testul headless trece (10 factori x 5 ecrane); bifa cere proba lui
      Mihai pe doua monitoare reale, 10 mutari, fara inghetare.*
- [x] **A3** fantoma de tragere, previzualizarea la hover si textul de hover
      din coloana editorului pleaca odata cu mouse-ul (test cu mouse-ul iesit
      din fereastra)
- [x] **A4** clic pe rand fara „redesenare lenta" pe previzualizare
- [x] **B** conectare: lupa curata; animatie cat se cauta / se citesc bazele;
      buton explicit „Adu bazele"; bara de derulare mereu vizibila; doar
      ultima sesiune + legatura spre Sesiuni; Martor / Modificata pe ambele
      panouri si mai departe (lista, editor, deploy)
- [x] **C** o singura fereastra (`Aplicatie`), ecranele cu tranzitie; cat
      ruleaza compararea, restul e blocat, cu progres pe etape
- [x] **D** lista: implicit Modificate + Similar crescator; fara coloana
      Linii; buton Deschide pe rand, fara dublu clic; nume fara `dbo.`, taiat
      pe mijloc, intreg la hover; tip prescurtat; data fara ora; Impact si
      Deploy ca puncte colorate cu text la hover (si celelalte pastile);
      fundalul hartii, estompat, sub lista
- [x] **E** panoul de detalii: doar blocurile diferite, rupte pe latime si
      mai mici; rezumatul de linii (adaugate / sterse / modificate / mutate);
      „Foloseste" / „Folosit de" ca text selectabil, fara navigare
- [x] **F** jurnal: etapele compararii cu durata; fara server / baza /
      utilizator in jurnalul din fereastra; certificatul neverificat o data pe
      sesiune
- [x] **G** `cercetare/lipsuri-portare.md` la zi
- [x] capturi in `cercetare/capturi/` pentru fiecare ecran atins, ambele
      teme, 1366x768 si 1920x1080
- [x] poarta verde: `unelte/verifica.sh` (cu windows-msvc)
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat cu deciziile

## Pasi

1. Fereastra unica (shell generat), apoi pozitia la pornire, DPI, garda.
2. Componentele comune: bara de derulare, sfatul la hover, rotitorul.
3. Conectarea, lista, panoul de detalii, jurnalul.
4. Capturi, documente, poarta, impins.

## Jurnal de lucru

- **2026-11-25** Pornit de pe `claude/clever-cerf-hjk2qh` (cel mai nou).
  Poarta verde la pornire (cu wasm32 si windows-msvc instalate in container).
  Fereastra unica: `build.rs` genereaza `Aplicatie` din declaratiile de pe
  radacina celor patru ecrane, si cate un tip Rust per ecran cu aceleasi
  metode, ca restul codului sa nu se schimbe. Blocajul: ultima actiune din
  jurnalul lui Mihai e `plaseaza(0,-1)` in editor; pe Linux, sub Xvfb, aceeasi
  tragere nu ingheata. Cauza cea mai probabila e scara proprie a conectarii
  (trimitea `ScaleFactorChanged` peste cel al sistemului si se batea cu el la
  schimbarea monitorului); scoasa. Ceas de garda adaugat, ca o inghetare
  viitoare sa lase urma in jurnal.

- **2026-11-25 (2)** Lista, panoul de detalii, conectarea, jurnalul, dupa
  cerere; deciziile luate fara intrebare sunt in `JURNAL.md` (o intrare cu
  toate). Probat cap-coada in aplicatia adevarata, sub Xvfb, condusa cu
  mouse-ul: conectare → Adu bazele → Compara (acoperit, cu etape) → lista →
  detalii → sfaturi → Deschide → editor → In plan → Deploy, intr-o singura
  fereastra; capturile in `cercetare/capturi/etapa-31/`. Poarta verde, 800+
  teste. Ramane deschisa pentru proba lui Mihai pe Windows (A2) si „da"-ul
  pe capturi.

- **2026-11-25 (3)** Prima proba a lui Mihai pe noul cod: ceasul de garda a
  prins doua inghetari de peste 2 s dupa comparare (11.938 de obiecte).
  Reproduse cu `masura_ui` pe 12.000 sintetice: detaliile O(n²) (7,6 s) si
  dependentele pe firul ferestrei (0,7 s). Reparate; vezi `JURNAL.md`.

*Mutat din `STARE.md` pe 2026-12-14, ca atare:*

**Ce s-a schimbat la etapa 31**, ca sa stii unde sa te uiti:

- **O singura fereastra.** Ecranele (conectare, lista, editor, deploy) sunt
  in `Aplicatie`, generata de `rust/fereastra/build.rs` din declaratiile lor
  (`build_shell.rs`). Un ecran nu mai e o fereastra: `FereastraLista` & co
  sunt tipuri Rust generate cu aceleasi metode. Un `title` / `default-font`
  pe un ecran nu mai compileaza — sunt ale shell-ului.
- **Fara scara proprie** peste marirea sistemului (cauza probabila a
  inghetarii la mutarea intre monitoare). Pozitia la pornire: `app/src/monitor.rs`.
- **Ceas de garda**: daca firul interfetei nu bate 2 s, jurnalul scrie
  `interfata nu raspunde ms=… dupa=<ultima actiune>`. O inghetare noua lasa
  acum urma.
- Lista, panoul de detalii, conectarea, jurnalul: vezi jurnalul etapei.

```
unelte\porneste.bat                  # Windows: compileaza, ecranul de conectare
unelte/porneste.sh                   # Linux / WSL (cere ecran)
unelte\porneste.bat --tema luminos
unelte\porneste.bat --previzualizare # instantaneul sintetic, fara server
```

## Ce a iesit altfel decat planul

- **Blocajul nu s-a putut reproduce aici.** Pe Linux, sub Xvfb, aceeasi
  tragere de bloc si schimbarile de marire nu ingheata. Reparatia e pe cauza
  cea mai probabila (scara proprie peste a sistemului), iar ceasul de garda
  face ca o inghetare viitoare sa lase urma in jurnal.
- **Punctul E era panoul listei, nu editorul.** „Codul in partea de jos",
  „Uses" si rezumatul de linii sunt toate in panoul de detalii al listei
  (captura 11 din proba); editorul a primit doar etichetele de rol, fundalul
  si bara de derulare a arborelui.
- **Inchisa fara A2.** A doua proba a lui Mihai a adus o runda noua de
  remedieri (etapa 32); A2 (proba pe doua monitoare) trece acolo, neschimbat.
- **Tastele nu ajung prin XTest sub Xvfb**, deci capturile s-au facut doar
  cu clicuri; tastele raman pe testele headless.
