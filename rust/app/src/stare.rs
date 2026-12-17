//! Starea binarului cu interfata, fara Slint: ce s-a conectat, ce ruleaza pe
//! alte fire, ce se salveaza in sesiune.
//!
//! **Se strica astfel:** dupa o comparare, o recomparare sau o deconectare,
//! ecranul arata o stare care nu mai e cea adevarata (revizuirea pierduta,
//! eroarea pusa pe alt camp, ceva ramas de la conexiunea de dinainte). Statea
//! in `main.rs`, in inchideri legate de ferestre, deci fara teste; aici se
//! testeaza fara fereastra.

use gmotion_fereastra::model_conectare::{Conectare, Recenta, StareConexiune};
use gmotion_modul_diff_obiecte as modul;

use crate::fir::Lucru;
use crate::pornire;
use crate::rutare::{Aplicatie, Comanda, StareColoana};

/// Bazele unui server si ce s-a aflat despre el incercand sa le citeasca.
pub type BazeCitite = (Vec<String>, StareConexiune);

/// Ce trimite firul de detalii: cheia obiectului si detaliile lui.
pub type DetaliiCalculate = ((String, String), gmotion_fereastra::model_lista::Detalii);

/// Amprenta unui script de deploy, pentru panoul After din Kit: ce obiecte
/// atinge, fara baza. Vine din aceeasi analiza ca restul
/// (`analizeaza_script` pe o baza goala), deci nu poate spune altceva decat
/// compararea.
#[derive(Debug, Clone, PartialEq)]
pub struct AmprentaScript {
    pub nume: String,
    pub linii: usize,
    pub batch_uri: usize,
    pub obiecte: Vec<ObiectKit>,
    pub avertizari: Vec<String>,
}

/// Un obiect din amprenta: ce e, ce comenzi il ating, unde, si culoarea
/// punctului din ecran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObiectKit {
    pub obiect: String,
    /// `PROCEDURE`, `TABLE`, ...
    pub fel: String,
    pub actiuni: Vec<String>,
    pub linie: usize,
    /// 0 schimba definitia, 1 tabel / tip (doar existenta), 2 sterge,
    /// 3 doar CREATE (obiect nou), 4 alta schimbare (date, drepturi,
    /// trigger pornit / oprit)
    pub culoare: i32,
}

/// Comenzile unui obiect, pe scurt, ca in macheta: aceeasi comanda o data,
/// cu `xN`; INSERT / UPDATE / DELETE / MERGE / TRUNCATE sunt „date"; felul
/// obiectului dupa ultima comanda de definitie („DROP + CREATE PROCEDURE").
pub fn comenzi_pe_scurt(o: &ObiectKit, l: gmotion_core::Limba) -> String {
    const DATE: &str = "\u{0}date";
    let mut unice: Vec<(&str, usize)> = Vec::new();
    for a in &o.actiuni {
        let a = match a.as_str() {
            "INSERT" | "UPDATE" | "DELETE" | "MERGE" | "TRUNCATE" => DATE,
            x => x,
        };
        match unice.iter_mut().find(|(x, _)| *x == a) {
            Some((_, n)) => *n += 1,
            None => unice.push((a, 1)),
        }
    }
    let definitie = unice
        .iter()
        .rposition(|(a, _)| matches!(*a, "CREATE" | "ALTER" | "CREATE OR ALTER" | "DROP"));
    unice
        .iter()
        .enumerate()
        .map(|(i, (a, n))| {
            let mut t = if *a == DATE {
                l.alege("date", "data").to_string()
            } else {
                a.to_string()
            };
            if Some(i) == definitie && !o.fel.is_empty() {
                t = format!("{t} {}", o.fel);
            }
            if *n > 1 {
                t = format!("{t} x{n}");
            }
            t
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

impl AmprentaScript {
    pub fn din(nume: &str, text: &str) -> Self {
        let a = modul::analizeaza_script(text, "", &[]);
        let obiecte = a
            .randuri
            .iter()
            .map(|r| {
                let doar_create = r.actiuni.iter().any(|x| x == "CREATE")
                    && !r
                        .actiuni
                        .iter()
                        .any(|x| matches!(x.as_str(), "ALTER" | "CREATE OR ALTER" | "DROP"));
                let culoare = match r.stare {
                    modul::StareScript::StergereFaraEfect | modul::StareScript::DeSters => 2,
                    _ if doar_create => 3,
                    modul::StareScript::AltaSchimbare => 4,
                    // un tabel nu are text de comparat: doar daca exista
                    _ if r.fel == "TABLE" || r.stare == modul::StareScript::Necomparat => 1,
                    _ => 0,
                };
                ObiectKit {
                    obiect: r.obiect.clone(),
                    fel: r.fel.clone(),
                    actiuni: r.actiuni.clone(),
                    linie: r.linie,
                    culoare,
                }
            })
            .collect();
        let mut avertizari = a.avertizari.clone();
        for r in &a.randuri {
            // pe o baza goala, „nu exista in baza" e adevarat pentru tot:
            // raman doar avertizarile despre script
            for w in &r.avertizari {
                if w.contains("nu e prima") || w.contains("nu se inchide") {
                    avertizari.push(format!("{}: {w}", r.obiect));
                }
            }
        }
        AmprentaScript {
            nume: nume.to_string(),
            linii: text.lines().count(),
            batch_uri: batch_uri(text),
            obiecte,
            avertizari,
        }
    }
}

/// Cate batch-uri are un script: cele dintre `GO`-uri care au cod.
fn batch_uri(text: &str) -> usize {
    let go: std::collections::BTreeSet<usize> =
        gmotion_core::lexer::linii_go(text).into_iter().collect();
    let mut n = 0;
    let mut are_cod = false;
    for (i, l) in text.lines().enumerate() {
        if go.contains(&(i + 1)) {
            n += usize::from(are_cod);
            are_cod = false;
        } else if !l.trim().is_empty() {
            are_cod = true;
        }
    }
    n + usize::from(are_cod)
}

/// Ce stie aplicatia in orice moment.
pub struct Stare {
    pub conectare: Conectare,
    /// Unde suntem inainte de prima comparare: meniul, un ecran „in curand",
    /// sau conectarea. Dupa prima comparare conteaza `app.ecran()`.
    pub meniu: crate::meniu::Meniu,
    /// Lipseste pana la prima comparare.
    pub app: Option<Aplicatie>,
    pub sesiuni: gmotion_platforma::Sesiuni,
    /// Ce scrie pe ecran despre sursa (server sau cale de instantaneu).
    pub server: String,
    /// Baza de referinta **cu care a rulat compararea**, nu ce scrie in
    /// formular acum. Formularul se poate schimba cat ruleaza (si se poate
    /// schimba de mana oricand dupa): sesiunea, deploy-ul si antetul se
    /// sprijina pe asta (F-A3 din auditul QA).
    pub referinta: String,
    /// Planul de deploy deschis, cu cheia lui: cand se schimba ce e „in
    /// plan", textele finale sau compararea, planul se reface de la zero —
    /// deci si fara garda. Decizia e in `deploy::asigura_planul`, nu aici.
    pub deploy: Option<crate::deploy::Deschis>,
    /// Compararea care ruleaza acum, pe alt fir.
    pub rulare: Option<crate::fir::Rulare>,
    /// Celelalte lucruri lungi, si ele pe alt fir: citirea bazelor, testul de
    /// conexiune, cautarea de servere si garda de deploy. Pe firul ferestrei,
    /// un server inaccesibil tinea aplicatia „Not responding" pana la timeout
    /// (P4 din auditul QA). `bool` = pentru care parte a ecranului.
    pub baze_cerute: Option<(bool, Lucru<BazeCitite>)>,
    pub testare: Option<(bool, Lucru<StareConexiune>)>,
    pub cautare_servere: Option<(
        bool,
        Lucru<Vec<gmotion_fereastra::model_conectare::ServerGasit>>,
    )>,
    /// Starea coloanei din editor citita din sesiune, de pus in fereastra la
    /// urmatoarea desenare (etapa 16).
    pub coloana_noua: Option<StareColoana>,
    pub garda: Option<Lucru<pornire::Citit>>,
    /// Lista de comparari salvate, citita pe alt fir. La pornire bara
    /// laterala e goala si se umple dupa primul cadru: citirea tuturor
    /// sesiunilor de pe disc tinea fereastra inchisa inainte sa apara ceva
    /// (audit viteza 2026-12-16, K-VIT-DATE-1; ales de Mihai 2026-12-17).
    pub recente_fir: Option<Lucru<Vec<Recenta>>>,
    /// „Difera in" si `+N −M` pentru toate obiectele modificate, calculate pe
    /// alt fir dupa comparare (etapa 19). Un receptor nou opreste firul vechi.
    pub detalii: Option<std::sync::mpsc::Receiver<DetaliiCalculate>>,
    /// Cand s-a salvat ultima data progresul (revizuirea, textele finale):
    /// „salvat la 14:52" din editor.
    pub salvat_la: String,
    /// „Uneste ciclul cursor" din configurare: cu el porneste fiecare
    /// comparare (F-B5).
    pub uneste_implicit: bool,
    /// Bara de mesaje a listei: exportul CSV, o recomparare esuata sau
    /// anulata. Pe ecranul listei, o eroare pusa pe formularul de conectare
    /// nu se vedea deloc (F-A8).
    pub mesaj_lista: String,
    /// Kit SQL (etapa 36): amprenta scriptului ales, citita pe loc, fara
    /// baza: ce obiecte atinge, cu comanda si linia. `Err` = mesajul pentru
    /// om (fisier gol, nu e text).
    pub kit_amprenta: Option<Result<AmprentaScript, String>>,
    /// Analiza scriptului din compararea incarcata acum, cand After e un
    /// script; de aici vine banda listei. `None` = o comparare obisnuita.
    pub script: Option<modul::AnalizaScript>,
    /// Cate comparari s-au primit: fereastra reafiseaza banda ascunsa cand
    /// numarul se schimba.
    pub comparari: u64,
    /// Ecranul de comparare offline e deschis (doua texte lipite, fara
    /// server). Sta aici, nu in fereastra: `ecran_tinta` il citeste, si tot
    /// el decide ce se vede (etapa 41 — pana atunci era o fereastra care
    /// plutea peste conectare).
    pub offline: bool,
    /// Perechea de pe ecranul offline: textele, sesiunea ei, diferentele
    /// (etapa 45 — compararea offline nu mai trece prin lista).
    pub perechea: crate::offline::Offline,
    /// Omul lucreaza in spatiul offline (editorul cu sesiunile offline, etapa
    /// 46). Ca `offline`, sta aici fiindca `ecran_tinta` decide ecranul.
    pub in_spatiu: bool,
    /// A cui sesiune e fiecare obiect din spatiul incarcat: `(server,
    /// referinta)` -> `schema.nume`.
    pub spatiu_obiecte: Vec<((String, String), String)>,
    /// Zona de sesiuni e deschisa: ecranul cu toate compararile salvate
    /// (Mihai, 2026-12-07 — sub-categorie a conexiunilor). Ca `offline`, sta
    /// aici fiindca `ecran_tinta` e singurul loc unde se decide ecranul.
    pub lista_sesiuni: bool,
    /// Revizuirea si textele finale de la ultima citire / salvare: baza
    /// unirii in trei cai cu ce a scris intre timp `gmotion` din linia de
    /// comanda. Fara ea, prima autosalvare a ferestrei stergea marcajele
    /// facute din `cli` (A-5 din auditul 2026-11-23).
    salvate_ultima: (modul::Revizuire, modul::Editari),
    /// Folderul ales cu dialogul nativ pentru deploy (etapa 25); `None` =
    /// directorul de date. Deploy-ul merge intr-un subfolder nou al lui, cu
    /// referinta si momentul in nume, ca un folder plin sa nu fie refuzat.
    pub folder_deploy: Option<std::path::PathBuf>,
    /// „Verifica pe server" (etapa 26), pe alt fir: pentru ce cheie de obiect
    /// si ce cod s-a trimis.
    pub verificare: Option<(CheieVerificare, Lucru<gmotion_db::VerificareServer>)>,
    /// Salvarea sesiunii care ruleaza pe alt fir (etapa 33: pe firul
    /// ferestrei fiecare salvare dadea un cadru de 27-45 ms), cu ce s-a
    /// trimis, ca rezultatul sa se uneasca cu ce s-a schimbat intre timp.
    salvare: Option<(DateSalvare, Lucru<SesiuneScrisa>)>,
    /// S-a cerut o salvare cat alta era in curs: se face dupa ea.
    salvare_din_nou: Option<Option<StareColoana>>,
    /// Ultimul raspuns al serverului; se arata cat timp obiectul si codul
    /// sunt aceleasi.
    pub rezultat_verificare: Option<(
        CheieVerificare,
        Result<gmotion_db::VerificareServer, String>,
    )>,
}

/// Tot ce trebuie ca sesiunea sa se scrie pe alt fir, luat de pe firul
/// ferestrei intr-o clipa (clone).
#[derive(Clone)]
pub struct DateSalvare {
    sesiuni: gmotion_platforma::Sesiuni,
    server: String,
    referinta: String,
    auth: &'static str,
    /// calea instantaneului, cand sursa e un fisier
    instantaneu: String,
    baze: Vec<String>,
    revizuire: modul::Revizuire,
    editari: modul::Editari,
    /// `salvate_ultima`: baza unirii in trei cai cu ce e pe disc.
    baza: (modul::Revizuire, modul::Editari),
    taburi: gmotion_fereastra::model_taburi::Taburi,
    coloana: Option<StareColoana>,
}

/// Ce scrie in sesiune in locul autentificarii, cand compararea e offline:
/// n-are nici server, nici utilizator.
pub const AUTH_OFFLINE: &str = "offline";

/// Idem, pentru o comparare facuta pe un instantaneu.
pub const AUTH_INSTANTANEU: &str = "instantaneu";

/// Idem, pentru sesiunea spatiului offline (etapa 46): nu apare in bara.
pub const AUTH_SPATIU: &str = "offline-spatiu";

/// Ce a ajuns pe disc: revizuirea si textele unite, si cand.
pub struct SesiuneScrisa {
    revizuire: modul::Revizuire,
    editari: modul::Editari,
    acum: String,
}

/// Citeste sesiunea de pe disc, o uneste in trei cai cu ce e in fereastra si
/// o scrie. Fara Slint si fara `Stare`: ruleaza si pe alt fir.
fn scrie_sesiunea(d: DateSalvare) -> Result<SesiuneScrisa, String> {
    let mut sesiune = d
        .sesiuni
        .incarca(&d.server, &d.referinta)
        .ok()
        .flatten()
        .unwrap_or_else(|| {
            gmotion_platforma::Sesiune::noua(
                d.server.clone(),
                d.auth,
                d.referinta.clone(),
                String::new(),
            )
        });
    // unire in trei cai cu ce e acum pe disc: ce a scris `gmotion` din
    // linia de comanda cat fereastra era deschisa nu se pierde (A-5)
    let (baza_rev, baza_ed) = &d.baza;
    // o parte de pe disc care nu se citeste nu se inlocuieste tacut: sesiunea
    // se pune deoparte (`.corupt`), iar starea ferestrei se scrie intreaga,
    // fara unire cu o stare goala (K-DEPLOY-10)
    let disc_rev = modul::Revizuire::din_sesiune_verificat(&sesiune);
    let disc_ed = modul::Editari::din_sesiune_verificat(&sesiune);
    if let Some(e) = disc_rev.as_ref().err().or(disc_ed.as_ref().err()) {
        tracing::warn!(target: "gmotion::app", eroare = %e, "sesiunea de pe disc se pune deoparte");
        d.sesiuni
            .pune_deoparte(&d.server, &d.referinta)
            .map_err(|e| e.to_string())?;
    }
    let revizuire = match disc_rev {
        Ok(disc) => modul::Revizuire::uneste(baza_rev, &d.revizuire, &disc),
        Err(_) => d.revizuire.clone(),
    };
    let editari = match disc_ed {
        Ok(disc) => modul::Editari::uneste(baza_ed, &d.editari, &disc),
        Err(_) => d.editari.clone(),
    };
    revizuire.in_sesiune(&mut sesiune);
    editari.in_sesiune(&mut sesiune);
    crate::rutare::taburi_in_sesiune(&d.taburi, &mut sesiune);
    if let Some(c) = d.coloana {
        c.in_sesiune(&mut sesiune);
    }
    // calea instantaneului: se rescrie la fiecare salvare, ca sesiunea sa
    // arate spre fisierul folosit acum
    if !d.instantaneu.is_empty() {
        sesiune.instantaneu = d.instantaneu.clone();
    }
    // se adauga, nu se inlocuiesc: sesiunea tine munca facuta pe toate
    // bazele comparate vreodata cu referinta asta (C3)
    sesiune.adauga_baze(&d.baze);
    // „Compararile salvate" sorteaza si afiseaza dupa campul asta, iar
    // fereastra nu-l scria niciodata (A-6 din auditul 2026-11-23)
    let acum = gmotion_platforma::timp::acum();
    sesiune.salvata = acum.clone();
    d.sesiuni.salveaza(&sesiune).map_err(|e| e.to_string())?;
    Ok(SesiuneScrisa {
        revizuire,
        editari,
        acum,
    })
}

/// Ce s-a verificat pe server: obiectul (`baza`, `schema.nume`) si codul trimis.
pub type CheieVerificare = ((String, String), String);

/// Ecranul care i se cuvine starii. Mapat la numarul din shell in `main.rs`
/// (`Aplicatie::set_ecran`); aici e fara nimic din Slint, ca decizia sa se
/// poata testa fara fereastra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcranAplicatie {
    /// marca si pasii de pornire, o data pe sesiune
    Intrare,
    /// o zona declarata, inca neimplementata
    Curand,
    /// formularul de conectare (sau al Kit SQL)
    Conectare,
    /// compararea a doua texte lipite, fara server
    Offline,
    /// toate sesiunile salvate, cu progresul lor
    Sesiuni,
    Lista,
    Editor,
    Deploy,
}

/// Latimea barii laterale late, in pixeli logici (`BaraLaterala`).
pub const BARA_LATA: f32 = 252.0;
/// Latimea in care trebuie sa incapa orice ecran de lucru: fereastra minima
/// (900 px, `build_shell.rs`) fara bara stransa (64 px). Sub ea nu se poate
/// micsora fereastra, deci nimic nu are voie sa ceara mai mult (etapa 44).
pub const CONTINUT_MINIM: f32 = 836.0;

impl EcranAplicatie {
    /// Cat cere ecranul, in latime, ca sa stea bine langa bara lata. Lista
    /// cere mai mult: tabelul si panoul de detalii alaturi (redesign-ul A, la
    /// 1024 n-aveau loc langa bara lata); restul, doar cat sa incapa.
    pub fn latime_buna(self) -> f32 {
        match self {
            EcranAplicatie::Lista => 948.0,
            _ => CONTINUT_MINIM,
        }
    }

    /// Fereastra sub care bara lata nu mai lasa loc ecranului: de aici in
    /// jos bara se strange (`bara_stransa`). Shell-ul o primeste ca
    /// `prag-ingust` si anunta trecerea ei (`ingusta`).
    pub fn prag_bara_lata(self) -> f32 {
        self.latime_buna() + BARA_LATA
    }

    /// Bara laterala se strange singura pe ecranul asta? Mereu in Editor si
    /// Deploy (doua panouri de cod, planul); in rest, cand fereastra e sub
    /// `prag_bara_lata` (etapa 44: pana atunci doar lista, la 1200 fix, iar
    /// Conexiuni iesea din fereastra la 904 px).
    pub fn bara_stransa(self, fereastra_ingusta: bool) -> bool {
        match self {
            EcranAplicatie::Editor | EcranAplicatie::Deploy => true,
            _ => fereastra_ingusta,
        }
    }
}

/// Ce s-a intamplat cu compararea care rula, la o bataie de ceas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progres {
    /// Nu ruleaza nicio comparare.
    Nimic,
    /// Inca ruleaza: se redeseneaza doar bara.
    InCurs,
    /// S-a terminat (bine, anulata sau cu eroare); starea e deja pusa.
    Terminata,
}

impl Stare {
    /// Starea de pornire: doar formularul de conectare si sesiunile.
    pub fn noua(conectare: Conectare, sesiuni: gmotion_platforma::Sesiuni) -> Stare {
        Stare {
            conectare,
            meniu: crate::meniu::Meniu::nou(&[gmotion_modul_diff_obiecte::NUME]),
            app: None,
            sesiuni,
            server: String::new(),
            referinta: String::new(),
            deploy: None,
            rulare: None,
            baze_cerute: None,
            testare: None,
            cautare_servere: None,
            coloana_noua: None,
            garda: None,
            recente_fir: None,
            detalii: None,
            salvat_la: String::new(),
            uneste_implicit: false,
            mesaj_lista: String::new(),
            kit_amprenta: None,
            script: None,
            comparari: 0,
            offline: false,
            perechea: crate::offline::Offline::noua(),
            in_spatiu: false,
            spatiu_obiecte: Vec::new(),
            lista_sesiuni: false,
            salvate_ultima: Default::default(),
            folder_deploy: None,
            verificare: None,
            rezultat_verificare: None,
            salvare: None,
            salvare_din_nou: None,
        }
    }

    /// Partea aleasa, ca sa nu se repete `if sursa { ... } else { ... }` la
    /// fiecare camp din ecranul de conectare.
    ///
    /// `None` cat ruleaza o comparare: formularul e desenat blocat, dar
    /// primeste tastatura, si o tasta in campul bazei schimba sub noi
    /// referinta cu care s-a pornit (F-A3 din auditul QA). Intoarce `Option`
    /// tocmai ca sa nu se poata uita: compilatorul cere tratat cazul la
    /// fiecare camp.
    pub fn parte(&mut self, sursa: bool) -> Option<&mut gmotion_fereastra::model_conectare::Parte> {
        if self.rulare.is_some() {
            return None;
        }
        Some(if sursa {
            &mut self.conectare.sursa
        } else {
            &mut self.conectare.baza
        })
    }

    /// Bazele comparate chiar acum, toate; inainte de prima comparare, cea
    /// din formular.
    pub fn baze(&self) -> Vec<String> {
        self.app
            .as_ref()
            .map(|a| a.baze())
            .unwrap_or_else(|| vec![self.conectare.baza.baza.clone()])
    }

    /// Salveaza progresul (revizuirea, textele finale, taburile, coloana) in
    /// sesiunea referintei. Nimic de salvat inainte de prima comparare.
    pub fn salveaza(&mut self, coloana: Option<StareColoana>) {
        // una in curs pe alt fir: intai ea, ca doua scrieri sa nu se
        // suprapuna pe acelasi fisier
        if let Some((trimis, l)) = self.salvare.take() {
            let r = l.asteapta(self.conectare.limba);
            self.primeste_salvarea(trimis, r);
        }
        self.salvare_din_nou = None;
        let Some(date) = self.date_salvare(coloana) else {
            return;
        };
        let r = scrie_sesiunea(date.clone());
        self.primeste_salvarea(date, r);
    }

    /// Ca [`Stare::salveaza`], dar citirea, unirea si scrierea fisierului se
    /// fac pe alt fir; rezultatul il aduce [`Stare::verifica_salvarea`]. O
    /// cerere venita cat alta e in curs se face dupa ea, o singura data.
    pub fn salveaza_in_fundal(&mut self, coloana: Option<StareColoana>) {
        if self.salvare.is_some() {
            self.salvare_din_nou = Some(coloana);
            return;
        }
        let Some(date) = self.date_salvare(coloana) else {
            return;
        };
        let trimis = date.clone();
        self.salvare = Some((
            trimis,
            Lucru::porneste("salvez sesiunea", move || scrie_sesiunea(date)),
        ));
    }

    /// Salvarea din fundal s-a terminat? `true` daca s-a schimbat ceva de
    /// desenat (ora salvarii, sau marcaje venite din linia de comanda).
    pub fn verifica_salvarea(&mut self) -> bool {
        let limba = self.conectare.limba;
        let Some(r) = self.salvare.as_mut().and_then(|(_, l)| l.verifica(limba)) else {
            return false;
        };
        let Some((trimis, _)) = self.salvare.take() else {
            return false;
        };
        self.primeste_salvarea(trimis, r);
        if let Some(c) = self.salvare_din_nou.take() {
            self.salveaza_in_fundal(c);
        }
        true
    }

    /// O salvare ruleaza acum pe alt fir.
    pub fn salvare_in_curs(&self) -> bool {
        self.salvare.is_some()
    }

    /// La inchidere: salvarea din fundal se asteapta (altfel firul ar muri
    /// cu procesul), iar una ceruta intre timp se face pe loc.
    pub fn termina_salvarea(&mut self) {
        self.perechea.termina_scrierile();
        if let Some((trimis, l)) = self.salvare.take() {
            let r = l.asteapta(self.conectare.limba);
            self.primeste_salvarea(trimis, r);
        }
        if let Some(c) = self.salvare_din_nou.take() {
            self.salveaza(c);
        }
    }

    /// Ce trebuie salvat, luat de pe firul ferestrei. `None` fara comparare.
    fn date_salvare(&mut self, coloana: Option<StareColoana>) -> Option<DateSalvare> {
        let auth = if self.server == crate::offline::SERVER_SPATIU {
            AUTH_SPATIU
        } else if self.conectare.instantaneu.is_some() {
            "instantaneu"
        } else if self.conectare.sursa.auth_windows {
            "Windows"
        } else {
            "SQL"
        };
        let baze = self.baze();
        let app = self.app.as_mut()?;
        let revizuire = app.revizuire_de_salvat().clone();
        let editari = app.editari_de_salvat().clone();
        Some(DateSalvare {
            sesiuni: self.sesiuni.clone(),
            server: self.server.clone(),
            referinta: self.referinta.clone(),
            auth,
            instantaneu: self.conectare.instantaneu.clone().unwrap_or_default(),
            baze,
            revizuire,
            editari,
            baza: self.salvate_ultima.clone(),
            taburi: app.taburi().clone(),
            coloana,
        })
    }

    /// Rezultatul unei salvari (pe loc sau din fundal). Unirea cu discul se
    /// pune in aplicatie doar daca aduce ceva nou (marcaje scrise din linia
    /// de comanda): pana pe 2026-11-25 se punea mereu, iar asta arunca
    /// modelul editorului la fiecare salvare. Ce s-a schimbat in fereastra
    /// cat a rulat salvarea nu se pierde: unirea se face in trei cai, cu ce
    /// s-a trimis ca baza.
    fn primeste_salvarea(&mut self, trimis: DateSalvare, r: Result<SesiuneScrisa, String>) {
        match r {
            Ok(scrisa) => {
                if let Some(a) = self.app.as_mut() {
                    let disc_nou =
                        scrisa.revizuire != trimis.revizuire || scrisa.editari != trimis.editari;
                    if disc_nou {
                        let rev = modul::Revizuire::uneste(
                            &trimis.revizuire,
                            &a.revizuire_de_salvat().clone(),
                            &scrisa.revizuire,
                        );
                        let ed = modul::Editari::uneste(
                            &trimis.editari,
                            &a.editari_de_salvat().clone(),
                            &scrisa.editari,
                        );
                        a.preia_starea(rev, ed);
                    }
                }
                // ora, nu data: „ultima data la 14:52". Ceasul din
                // `platforma::timp` e UTC, si se spune (A-16)
                self.salvat_la = format!(
                    "{} UTC",
                    scrisa.acum.split(' ').nth(1).unwrap_or(&scrisa.acum)
                );
                self.salvate_ultima = (scrisa.revizuire, scrisa.editari);
            }
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "progresul nu s-a salvat");
            }
        }
    }

    /// Inapoi la ecranul de conectare. Progresul se salveaza **inainte**, de
    /// cine cheama: altfel „Deconecteaza" ar insemna „pierde ce ai revizuit".
    pub fn deconecteaza(&mut self) {
        self.app = None;
        self.in_spatiu = false;
        self.spatiu_obiecte.clear();
        self.detalii = None;
        self.deploy = None;
        self.rulare = None;
        self.referinta = String::new();
        // nimic de la conexiunea de dinainte nu ramane pe ecran (F-A16)
        self.salvat_la = String::new();
        self.mesaj_lista = String::new();
        self.conectare.eroare_comparare = None;
        // baza unirii in trei cai e a sesiunii de dinainte: pastrata, ar face
        // urmatoarea salvare sa creada ca a sters ea ce nu mai e acolo
        self.salvate_ultima = Default::default();
        let l = self.conectare.limba;
        self.conectare.recente = recente(&self.sesiuni, l);
        tracing::info!(target: "gmotion::app", "deconectat");
    }

    /// O comparare facuta (pe server, din instantaneu sau offline) devine
    /// aplicatia curenta.
    ///
    /// La recomparare pastram ce s-a revizuit deja si vederea listei; la
    /// prima comparare, ce s-a salvat in sesiune.
    pub fn primeste_compararea(&mut self, mut r: pornire::Comparata) {
        // spatiul offline si o comparare pe server nu se amesteca: cea de
        // acum se salveaza si se inchide, cealalta porneste din sesiunea ei
        let spatiu = r.server == crate::offline::SERVER_SPATIU;
        if self.app.is_some() && self.e_spatiul() != spatiu {
            self.salveaza(None);
            self.app = None;
            self.deploy = None;
            self.salvate_ultima = Default::default();
        }
        if !spatiu {
            self.in_spatiu = false;
            self.spatiu_obiecte.clear();
        }
        let recomparare = self.app.is_some();
        let script = r.script.take();
        let diferite = r.randuri.len();
        let referinta = r.referinta.clone();
        let vederea = self.app.as_ref().map(|a| a.lista().clone());
        let (revizuire, editari, taburi) = match self.app.as_mut() {
            Some(a) => (
                a.revizuire_de_salvat().clone(),
                a.editari().clone(),
                a.taburi().clone(),
            ),
            None => {
                // cheia sesiunii tine si serverul
                let salvata = self.sesiune_salvata(&r.server, &referinta);
                // taburile fixate si coloana supravietuiesc inchiderii (etapa 16)
                self.coloana_noua = salvata.as_ref().and_then(StareColoana::din_sesiune);
                (
                    salvata
                        .as_ref()
                        .map(modul::Revizuire::din_sesiune)
                        .unwrap_or_default(),
                    salvata
                        .as_ref()
                        .map(modul::Editari::din_sesiune)
                        .unwrap_or_default(),
                    salvata
                        .as_ref()
                        .map(crate::rutare::taburi_din_sesiune)
                        .unwrap_or_default(),
                )
            }
        };
        self.server = r.server;
        self.referinta = referinta;
        let mut app = Aplicatie::noua_cu(r.randuri, r.sursa, r.tinte, revizuire, r.dependente)
            .cu_editari(editari)
            .cu_taburi(taburi);
        app = match &vederea {
            Some(v) => app.cu_vederea(v),
            // o comparare noua: modificatele, cele mai diferite primele
            None => app.cu_vederea_implicita(),
        };
        // ca la offline: comutatorul porneste din configurare
        app.comanda(Comanda::ComutaUnireaCursorului(self.uneste_implicit));
        // After e un script: n-are unde scrie
        if script.is_some() {
            app = app.fara_deploy();
        }
        self.script = script;
        self.comparari += 1;
        // `diferite` = randurile compararii (modificate, lipsa, extra,
        // criptate); lista mai tine si identicele, ca sa le numere si sa le
        // gaseasca la cautare. Pana pe 2026-11-25 jurnalul scria doar
        // `obiecte=<diferite>`, iar `vizibile=<toata lista>` parea mai mare
        // decat numarul de obiecte.
        tracing::info!(
            target: "gmotion::app",
            diferite,
            in_lista = app.lista().obiecte().len(),
            recomparare,
            "compararea s-a terminat"
        );
        self.detalii = Some(porneste_detalii(&app));
        self.app = Some(app);
    }

    /// Sesiunea salvata pentru `server` / `referinta`. Una care nu se poate
    /// citi nu se mai inlocuieste tacut la prima salvare: se pune deoparte
    /// (`.corupt`) si se spune pe lista (F-A15).
    fn sesiune_salvata(
        &mut self,
        server: &str,
        referinta: &str,
    ) -> Option<gmotion_platforma::Sesiune> {
        // si o parte a ei (revizuirea, textele finale) care nu se citeste: ar
        // fi devenit stare goala, iar prima salvare o stergea (K-DEPLOY-10)
        let citita = match self.sesiuni.incarca(server, referinta) {
            Ok(Some(s)) => modul::Revizuire::din_sesiune_verificat(&s)
                .map(|_| ())
                .and_then(|()| modul::Editari::din_sesiune_verificat(&s).map(|_| ()))
                .map(|()| Some(s))
                .map_err(|e| e.to_string()),
            Ok(None) => Ok(None),
            Err(e) => Err(e.to_string()),
        };
        match citita {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "sesiunea salvata nu se poate citi");
                let l = self.conectare.limba;
                let unde = match self.sesiuni.pune_deoparte(server, referinta) {
                    Ok(Some(c)) => format!(
                        " {} {}.",
                        l.alege("Copia ei e in", "A copy is in"),
                        c.display()
                    ),
                    _ => String::new(),
                };
                self.mesaj_lista = format!(
                    "{}: {e}.{unde}",
                    l.alege(
                        "Progresul salvat nu s-a putut citi, revizuirea porneste de la zero",
                        "The saved progress could not be read, the review starts over"
                    )
                );
                None
            }
        }
    }

    /// Compararea de pe celalalt fir, la o bataie de ceas.
    pub fn verifica_compararea(&mut self) -> Progres {
        let gata = match self.rulare.as_mut() {
            Some(r) => r.verifica(),
            None => return Progres::Nimic,
        };
        let Some(rezultat) = gata else {
            return Progres::InCurs;
        };
        let l = self.conectare.limba;
        // etapele, cu durata, in jurnal: in fereastra se vede ce a durat cat.
        // Jurnalul e in romana oricare ar fi limba interfetei: un singur
        // registru (pana pe 2026-11-25 aparea „Reading Witness" in engleza)
        if let Some(r) = self.rulare.take() {
            for (nume, durata, stare) in r.etape(gmotion_core::Limba::Romana) {
                if stare == 2 {
                    tracing::info!(target: "gmotion::app", "{nume}: {durata}");
                }
            }
        }
        // o recomparare se face de pe lista: acolo se spune ce s-a intamplat,
        // iar lista veche ramane (F-A8). Prima comparare, langa buton (F-A12).
        // Spatiul offline nu e o comparare de pe server: nu se „recompara".
        let recomparare = self.app.is_some() && !self.e_spatiul();
        let mesaj = match rezultat {
            Ok(r) => {
                self.conectare.eroare_comparare = None;
                self.mesaj_lista = String::new();
                self.primeste_compararea(*r);
                return Progres::Terminata;
            }
            Err(e) if e == pornire::ANULAT => {
                tracing::info!(target: "gmotion::app", recomparare, "compararea a fost anulata");
                if recomparare {
                    l.alege(
                        "Recompararea a fost anulata; lista e cea de dinainte.",
                        "The comparison was cancelled; the list is the previous one.",
                    )
                    .to_string()
                } else {
                    l.alege("Comparare anulata.", "Comparison cancelled.")
                        .to_string()
                }
            }
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, recomparare, "compararea a esuat");
                if recomparare {
                    format!(
                        "{}: {e}",
                        l.alege(
                            "Recompararea a esuat; lista e cea de dinainte",
                            "The comparison failed; the list is the previous one"
                        )
                    )
                } else {
                    format!(
                        "{}: {e}",
                        l.alege("Compararea a esuat", "The comparison failed")
                    )
                }
            }
        };
        if recomparare {
            self.mesaj_lista = mesaj;
        } else {
            self.conectare.eroare_comparare = Some(mesaj);
        }
        Progres::Terminata
    }

    /// Celelalte lucruri de pe alte fire: bazele, testul, serverele, garda,
    /// detaliile listei. Fiecare isi pune rezultatul in model si isi goleste
    /// slotul (P4). `true` daca s-a schimbat ceva de desenat.
    ///
    /// Un lucru lung nou (un apel care atinge serverul sau o baza mare) merge
    /// la fel: `fir::Lucru<T>`, un slot in `Stare` si o bucata aici, chemata
    /// de ceasul ferestrei. Facut pe firul ferestrei, fereastra ingheata iar.
    pub fn verifica_lucrarile(&mut self) -> bool {
        // firul offline: sesiunile scrise (bara le arata) si spatiul offline
        // pregatit (intra in editor, etapa 46)
        let mut s_a_schimbat = false;
        let limba = self.conectare.limba;
        let sosite = self.perechea.verifica();
        if sosite.scrise {
            self.conectare.recente = recente(&self.sesiuni, limba);
            self.perechea.sesiune_schimbata(&self.sesiuni);
            s_a_schimbat = true;
        }
        if let Some(sp) = sosite.spatiu {
            self.primeste_spatiul(*sp);
            s_a_schimbat = true;
        }
        if let Some((sursa, l)) = self.baze_cerute.as_mut() {
            let (sursa, gata) = (*sursa, l.verifica(limba));
            if let Some(r) = gata {
                self.baze_cerute = None;
                s_a_schimbat = true;
                let (baze, stare_noua) = match r {
                    Ok(x) => x,
                    Err(e) => (Vec::new(), StareConexiune::Eroare(e)),
                };
                tracing::info!(target: "gmotion::app", sursa, baze = baze.len(), stare = ?stare_noua, "baze citite");
                if let Some(p) = self.parte(sursa) {
                    p.baze = baze;
                    p.stare = stare_noua;
                }
            }
        }
        if let Some((sursa, l)) = self.testare.as_mut() {
            let (sursa, gata) = (*sursa, l.verifica(limba));
            if let Some(r) = gata {
                self.testare = None;
                s_a_schimbat = true;
                let stare_noua = r.unwrap_or_else(StareConexiune::Eroare);
                tracing::info!(target: "gmotion::app", sursa, stare = ?stare_noua, "testul conexiunii s-a terminat");
                if let Some(p) = self.parte(sursa) {
                    p.stare = stare_noua;
                }
            }
        }
        let limba = self.conectare.limba;
        if let Some((sursa, l)) = self.cautare_servere.as_mut() {
            let (sursa, gata) = (*sursa, l.verifica(limba));
            if let Some(r) = gata {
                self.cautare_servere = None;
                s_a_schimbat = true;
                match r {
                    Ok(v) if v.is_empty() => {
                        tracing::info!(target: "gmotion::app", "niciun server gasit in retea");
                        if let Some(p) = self.parte(sursa) {
                            p.servere_gasite.clear();
                            p.stare = StareConexiune::Eroare(
                                limba
                                    .alege(
                                        "niciun server nu a raspuns in retea; scrie-l de mana",
                                        "no server answered on the network; type it in",
                                    )
                                    .into(),
                            );
                        }
                    }
                    Ok(v) => {
                        tracing::info!(target: "gmotion::app", gasite = v.len(), "servere gasite");
                        if let Some(p) = self.parte(sursa) {
                            p.servere_gasite = v;
                            p.stare = StareConexiune::Neincercat;
                        }
                    }
                    Err(e) => {
                        tracing::warn!(target: "gmotion::app", eroare = %e, "cautarea serverelor a esuat");
                        if let Some(p) = self.parte(sursa) {
                            p.servere_gasite.clear();
                            p.stare = StareConexiune::Eroare(e);
                        }
                    }
                }
            }
        }
        if let Some((_, l)) = self.verificare.as_mut() {
            if let Some(r) = l.verifica(limba) {
                if let Some((cheie, _)) = self.verificare.take() {
                    let (cod_valid, eroare) = rezumat_verificare(&r);
                    if cod_valid {
                        tracing::info!(target: "gmotion::app", cod_valid, "verificarea pe server s-a terminat");
                    } else {
                        tracing::warn!(target: "gmotion::app", cod_valid, eroare = %eroare.unwrap_or_default(), "verificarea pe server s-a terminat");
                    }
                    self.rezultat_verificare = Some((cheie, r));
                    s_a_schimbat = true;
                }
            }
        }
        if let Some(l) = self.recente_fir.as_mut() {
            if let Some(r) = l.verifica(limba) {
                self.recente_fir = None;
                match r {
                    Ok(v) => {
                        tracing::debug!(target: "gmotion::app", sesiuni = v.len(), "comparari salvate citite");
                        self.conectare.recente = v;
                        s_a_schimbat = true;
                    }
                    // bara ramane goala: comparari vechi lipsa nu opresc
                    // lucrul, iar o comparare noua reface lista oricum
                    Err(e) => {
                        tracing::warn!(target: "gmotion::app", eroare = %e, "compararile salvate nu s-au putut citi")
                    }
                }
            }
        }
        if let Some(l) = self.garda.as_mut() {
            if let Some(r) = l.verifica(limba) {
                self.garda = None;
                s_a_schimbat = true;
                let acum = gmotion_platforma::timp::acum();
                tracing::info!(target: "gmotion::app", reusita = r.is_ok(), "verificarea de garda s-a terminat");
                if let Some(dep) = self.deploy.as_mut().map(|d| &mut d.stare) {
                    match r {
                        Ok(x) => dep.aplica_verificarea(x.sursa, x.tinte, &acum),
                        Err(e) => dep.verificare_esuata(e),
                    }
                }
            }
        }
        // detaliile de pe alt fir: cate au venit, pe obiectul lor
        if let (Some(rx), Some(app)) = (self.detalii.as_ref(), self.app.as_mut()) {
            // un singur lot pe bataie: pus cate unul, fiecare reconstruia
            // indexul peste toata lista (O(n²): 7,6 s pe firul ferestrei la
            // 12.000 de obiecte, „interfata nu raspunde", Mihai 2026-11-25)
            let mut lot = Vec::new();
            let mut gata = false;
            loop {
                match rx.try_recv() {
                    Ok(x) => lot.push(x),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        gata = true;
                        break;
                    }
                }
            }
            if gata {
                tracing::debug!(target: "gmotion::app", "detaliile listei sunt calculate");
                self.detalii = None;
            }
            if !lot.is_empty() {
                app.pune_detalii_multe(lot);
                app.detalii_sosite();
                s_a_schimbat = true;
            }
        }
        s_a_schimbat
    }

    // --- ecranul de conectare: fiecare camp si buton, fara fereastra

    /// Serverul scris de mana: ce stiam despre cel vechi nu mai e valabil.
    pub fn server_schimbat(&mut self, sursa: bool, text: &str) {
        let Some(p) = self.parte(sursa) else { return };
        p.server = text.to_string();
        p.baze.clear();
        p.baza.clear();
        p.stare = StareConexiune::Neincercat;
    }

    /// Serverul ales din lista celor gasite in retea.
    pub fn server_ales(&mut self, sursa: bool, server: &str) {
        let Some(p) = self.parte(sursa) else { return };
        p.server = server.to_string();
        p.servere_gasite.clear();
        p.baze.clear();
        p.baza.clear();
        p.stare = StareConexiune::Neincercat;
    }

    pub fn auth_schimbat(&mut self, sursa: bool, windows: bool) {
        let Some(p) = self.parte(sursa) else { return };
        p.auth_windows = windows;
        p.baze.clear();
        p.stare = StareConexiune::Neincercat;
    }

    pub fn utilizator_schimbat(&mut self, sursa: bool, text: &str) {
        if let Some(p) = self.parte(sursa) {
            p.acreditari.utilizator = text.to_string();
        }
    }

    pub fn parola_schimbata(&mut self, sursa: bool, text: &str) {
        if let Some(p) = self.parte(sursa) {
            p.acreditari.pune_parola(text.to_string());
        }
    }

    pub fn baza_schimbata(&mut self, sursa: bool, text: &str) {
        if self.parte(sursa).is_none() {
            return;
        }
        if sursa {
            self.conectare.sursa.baza = text.to_string();
        } else {
            // o singura baza si la modificata (etapa 17)
            self.conectare.alege_baza_modificata(text);
        }
    }

    pub fn comuta_aceeasi_conexiune(&mut self) {
        if self.rulare.is_some() {
            return;
        }
        let da = !self.conectare.aceeasi_conexiune;
        self.conectare.pune_aceeasi_conexiune(da);
    }

    /// Doua stari, ca in v3.4: nevalidat (implicit) sau depozitul sistemului.
    /// Calea unei autoritati se da din linia de comanda.
    pub fn comuta_certificatul(&mut self) {
        self.conectare.verifica_certificatul = !self.conectare.verifica_certificatul;
    }

    /// Instantaneul ales: bazele vin din fisier, iar daca nu se citeste, se
    /// spune pe loc si instantaneul nu ramane ales. `true` daca s-a citit.
    pub fn alege_instantaneul(&mut self, cale: &str) -> bool {
        let cale = cale.trim();
        if cale.is_empty() {
            return false;
        }
        self.conectare.instantaneu = Some(cale.to_string());
        let c = self.conectare.clone();
        let (baze, stare_noua) = pornire::citeste_bazele(&c, &c.sursa);
        let reusit = stare_noua.e_conectat();
        self.conectare.sursa.baze.clone_from(&baze);
        self.conectare.baza.baze = baze;
        self.conectare.sursa.stare = stare_noua.clone();
        self.conectare.baza.stare = stare_noua;
        if !reusit {
            self.conectare.instantaneu = None;
        } else {
            self.conectare.sursa.baza = String::new();
            self.conectare.baza.alese.clear();
            self.conectare.baza.baza = String::new();
        }
        reusit
    }

    /// Bazele serverului, pe alt fir: un server care nu raspunde ar tine
    /// fereastra pana la timeout (30 s), fara sa se poata apasa nimic (P4).
    pub fn cere_bazele(&mut self, sursa: bool) {
        let c = self.conectare.clone();
        if let Some(ce) = c.ce_lipseste_pentru_baze(sursa) {
            if let Some(tinta) = self.parte(sursa) {
                tinta.baze = Vec::new();
                tinta.stare = StareConexiune::Eroare(
                    gmotion_fereastra::model_conectare::completeaza(ce, c.limba),
                );
            }
            return;
        }
        if self.baze_cerute.is_some() {
            return;
        }
        if let Some(tinta) = self.parte(sursa) {
            tinta.stare = StareConexiune::SeConecteaza;
        }
        self.baze_cerute = Some((
            sursa,
            Lucru::porneste("citesc bazele", move || {
                let p = if sursa { &c.sursa } else { &c.baza };
                Ok(pornire::citeste_bazele(&c, p))
            }),
        ));
    }

    /// „Deconecteaza" de pe o parte: lista bazelor se goleste, serverul si
    /// alegerea raman. Cu „Aceeasi conexiune", After urmeaza la desenare.
    pub fn deconecteaza_partea(&mut self, sursa: bool) {
        tracing::info!(target: "gmotion::app", sursa, "deconectez");
        if let Some(p) = self.parte(sursa) {
            p.deconecteaza();
        }
        self.conectare.sincronizeaza();
    }

    /// „Testeaza conexiunea", pe alt fir.
    pub fn testeaza(&mut self, sursa: bool) {
        let c = self.conectare.clone();
        tracing::info!(target: "gmotion::app", sursa, "testez conexiunea");
        if self.testare.is_some() {
            return;
        }
        if let Some(p) = self.parte(sursa) {
            p.stare = StareConexiune::SeConecteaza;
        }
        self.testare = Some((
            sursa,
            Lucru::porneste("testez conexiunea", move || {
                let p = if sursa { &c.sursa } else { &c.baza };
                Ok(match pornire::testeaza_in_ambele(&c, p) {
                    Ok(t) => StareConexiune::Conectat(t),
                    Err(e) => StareConexiune::Eroare(e),
                })
            }),
        ));
    }

    /// Serverele din retea (SQL Browser), ca `gmotion servere`, pe alt fir.
    pub fn cauta_servere(&mut self, sursa: bool, timeout: std::time::Duration) {
        tracing::info!(target: "gmotion::app", "caut servere in retea");
        if self.cautare_servere.is_some() {
            return;
        }
        if let Some(p) = self.parte(sursa) {
            p.stare = StareConexiune::SeCauta;
        }
        self.cautare_servere = Some((
            sursa,
            Lucru::porneste("caut servere", move || {
                gmotion_db::cauta_instante(timeout)
                    .map(|v| {
                        v.into_iter()
                            .map(|i| gmotion_fereastra::model_conectare::ServerGasit {
                                nume: i.server,
                                implicita: i.implicita,
                                cluster: i.cluster,
                            })
                            .collect()
                    })
                    .map_err(|e| e.to_string())
            }),
        ));
    }

    /// Porneste compararea (si recompararea) pe alt fir, cu progres. O
    /// recomparare pastreaza revizuirea: vezi `primeste_compararea`.
    pub fn compara(&mut self) {
        // din Kit spre o comparare obisnuita (sau invers) nu e o recomparare:
        // revizuirea si vederea uneia n-au ce cauta peste cealalta
        if self.app.is_some() && !self.acelasi_fel() {
            self.app = None;
            self.detalii = None;
            self.deploy = None;
            self.script = None;
        }
        tracing::info!(target: "gmotion::app", recomparare = self.app.is_some(), "pornesc compararea");
        self.conectare.eroare_comparare = None;
        self.rulare = Some(crate::fir::Rulare::porneste(self.conectare.clone()));
    }

    pub fn anuleaza(&mut self) {
        if let Some(r) = self.rulare.as_mut() {
            r.anuleaza();
        }
    }

    /// O comparare recenta pune bazele ei in formular.
    pub fn reia(&mut self, i: i32) {
        if let Some(r) = self
            .conectare
            .recente
            .get(usize::try_from(i).unwrap_or(0))
            .cloned()
        {
            self.conectare.sursa.baza = r.sursa;
            self.conectare.baza.baza = r.baza;
        }
    }

    /// Intra in sesiunea `i` din bara laterala: pune in formular tot ce stie
    /// sesiunea (server, autentificare, utilizator, referinta, bazele) si,
    /// daca atat ajunge, porneste compararea pe loc.
    ///
    /// **Nu porneste o sesiune noua**: cheia sesiunii e server + referinta,
    /// deci compararea o gaseste pe cea veche si continua in ea. Un
    /// instantaneu n-are nevoie de parola, deci se intra direct in lista; pe
    /// un server, formularul ramane deschis cu totul completat, numai parola
    /// lipsa (Mihai, 2026-12-07: „la click redirectioneaza in sesiunea
    /// existenta, nu porni una noua").
    ///
    /// Intoarce `true` daca compararea a pornit.
    pub fn intra_in_sesiune(&mut self, i: i32) -> bool {
        let Some(r) = self
            .conectare
            .recente
            .get(usize::try_from(i).unwrap_or(0))
            .cloned()
        else {
            return false;
        };
        // o comparare offline nu are server: textele ei se pun in panourile
        // ecranului offline (etapa 45)
        // o sesiune offline se deschide in editor, ca tab al spatiului offline
        // (etapa 46); textele ei intra si in panourile de lipit
        if r.auth == AUTH_OFFLINE {
            if !self.perechea.deschide(&self.sesiuni, &r.server, &r.sursa) {
                return false;
            }
            // bara aprinde zona offline: sesiunile n-au randuri ale lor
            self.meniu.deschide_id(crate::meniu::ID_OFFLINE);
            let cheie = (r.server.clone(), r.sursa.clone());
            if self.deschide_in_spatiu(&cheie) {
                self.offline = false;
                self.in_spatiu = true;
                return true;
            }
            // spatiul nu e incarcat (sau e vechi): se pregateste, iar pana
            // atunci se vede ecranul de lipit, cu perechea
            self.offline = true;
            self.perechea.cere_spatiul(&self.sesiuni, Some(cheie));
            return true;
        }
        // bazele comparate atunci; prima e referinta, restul sunt tintele
        let tinte: Vec<String> = r.baze.iter().filter(|b| **b != r.sursa).cloned().collect();
        if r.auth == AUTH_INSTANTANEU {
            if r.instantaneu.is_empty() || !self.alege_instantaneul(&r.instantaneu) {
                tracing::info!(
                    target: "gmotion::app",
                    "sesiunea e de pe un instantaneu care nu se mai citeste"
                );
                return false;
            }
        } else {
            self.conectare.instantaneu = None;
            self.conectare.sursa.server = r.server.clone();
            self.conectare.sursa.auth_windows = r.auth == "Windows";
            self.conectare.sursa.acreditari.utilizator = r.utilizator.clone();
            self.conectare.aceeasi_conexiune = true;
        }
        self.conectare.sursa.baza = r.sursa.clone();
        self.conectare.baza.baza = tinte.first().cloned().unwrap_or(r.baza.clone());
        self.conectare.baza.alese = tinte;
        self.conectare.sincronizeaza();
        if self.conectare.poate_compara() {
            self.compara();
            return true;
        }
        tracing::info!(
            target: "gmotion::app",
            "sesiunea e in formular; mai lipseste ceva pentru comparare"
        );
        false
    }

    /// Numele dat de om unei sesiuni din bara. Gol = inapoi la numele bazei.
    pub fn redenumeste_sesiunea(&mut self, i: i32, nume: &str) {
        // o scriere offline inca pe drum ar scrie peste numele nou
        self.perechea.termina_scrierile();
        let Some(r) = self
            .conectare
            .recente
            .get(usize::try_from(i).unwrap_or(0))
            .cloned()
        else {
            return;
        };
        match self.sesiuni.redenumeste(&r.server, &r.sursa, nume) {
            Ok(true) => {
                tracing::info!(target: "gmotion::app", referinta = %r.sursa, "sesiune redenumita")
            }
            Ok(false) => {
                tracing::warn!(target: "gmotion::app", referinta = %r.sursa, "sesiunea nu mai exista")
            }
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot redenumi sesiunea")
            }
        }
        let l = self.conectare.limba;
        self.conectare.recente = recente(&self.sesiuni, l);
        self.perechea.sesiune_schimbata(&self.sesiuni);
    }

    /// O comparare recenta, uitata: sesiunea ei se sterge.
    pub fn ignora_recenta(&mut self, i: i32) {
        // o scriere offline inca pe drum ar readuce sesiunea stearsa
        self.perechea.termina_scrierile();
        let Some(r) = self
            .conectare
            .recente
            .get(usize::try_from(i).unwrap_or(0))
            .cloned()
        else {
            return;
        };
        match self.sesiuni.sterge(&r.server, &r.sursa) {
            Ok(_) => {
                tracing::info!(target: "gmotion::app", referinta = %r.sursa, "comparare ignorata")
            }
            Err(e) => tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot sterge sesiunea"),
        }
        let l = self.conectare.limba;
        self.conectare.recente = recente(&self.sesiuni, l);
        self.perechea.sesiune_schimbata(&self.sesiuni);
        // o sesiune offline stearsa iese si din editor
        if r.auth == AUTH_OFFLINE && self.e_spatiul() {
            self.perechea.cere_spatiul(&self.sesiuni, None);
        }
    }

    /// Kit SQL: scriptul ales de pe disc. Se citeste pe loc si se arata
    /// amprenta lui; compararea il reciteste.
    pub fn alege_script(&mut self, cale: &std::path::Path) {
        let l = self.conectare.limba;
        self.kit_amprenta = Some(pornire::citeste_sql(cale, l).map(|text| {
            let nume = cale
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            AmprentaScript::din(&nume, &text)
        }));
        self.conectare.script = match &self.kit_amprenta {
            Some(Ok(_)) => Some(cale.to_string_lossy().into_owned()),
            _ => None,
        };
        tracing::info!(target: "gmotion::app", ok = self.conectare.script.is_some(), "script ales");
    }

    /// Kit SQL: scriptul lipit in ecran. Se scrie in `dir` (folderul de
    /// date, `scripturi-lipite/`) si merge mai departe ca un fisier ales:
    /// compararea il reciteste de acolo, la fel ca pe un `.sql` de pe disc.
    pub fn lipeste_script(&mut self, text: &str, dir: &std::path::Path) {
        let cale = dir.join(format!(
            "lipit_{}.sql",
            gmotion_platforma::timp::acum_compact()
        ));
        let scris = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&cale, text));
        match scris {
            Ok(()) => self.alege_script(&cale),
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot scrie scriptul lipit");
                self.kit_amprenta = Some(Err(format!("{}: {e}", cale.display())));
                self.conectare.script = None;
            }
        }
    }

    /// Cardul After din Kit SQL, din scriptul ales. Cu mai multe avertizari
    /// se arata prima si cate mai sunt: lista intreaga apare in banda de
    /// deasupra listei, dupa Compara.
    pub fn kit_afisat(&self, l: gmotion_core::Limba) -> gmotion_fereastra::KitAfisat {
        use gmotion_fereastra::texte;
        let mut k = gmotion_fereastra::KitAfisat::default();
        match &self.kit_amprenta {
            None => {}
            Some(Err(e)) => k.eroare = e.clone(),
            Some(Ok(a)) => {
                k.script = a.nume.clone();
                k.info = texte::kit_info(l, a.linii, a.batch_uri);
                k.amprenta = texte::kit_amprenta(l, a.obiecte.len());
                k.obiecte = a
                    .obiecte
                    .iter()
                    .map(|o| {
                        (
                            o.obiect.clone(),
                            comenzi_pe_scurt(o, l),
                            o.linie.to_string(),
                            o.culoare,
                        )
                    })
                    .collect();
                k.avertizare = match a.avertizari.as_slice() {
                    [] => String::new(),
                    [w] => format!("! {w}"),
                    [w, rest @ ..] => format!("! {w} (+{})", rest.len()),
                };
                if !a.obiecte.is_empty() {
                    k.buton = texte::kit_compara(l, a.obiecte.len());
                }
            }
        }
        k
    }

    /// Banda de deasupra listei, dupa o comparare din Kit SQL: ce face
    /// scriptul si nu se vede in compararea de text. Intai comenzile care ar
    /// cadea si presupunerile analizei (fel 1), apoi tabelele, datele si
    /// drepturile (fel 0). Cel mult `MAX_BANDA` randuri; restul se numara.
    pub fn banda_script(&self, l: gmotion_core::Limba) -> Vec<(String, i32)> {
        const MAX_BANDA: usize = 6;
        let Some(a) = &self.script else {
            return Vec::new();
        };
        let mut v: Vec<(String, i32)> =
            a.avertizari.iter().map(|w| (format!("! {w}"), 1)).collect();
        for r in &a.randuri {
            v.extend(
                r.avertizari
                    .iter()
                    .map(|w| (format!("! {}: {w}", r.obiect), 1)),
            );
        }
        for r in &a.randuri {
            if matches!(
                r.stare,
                modul::StareScript::AltaSchimbare | modul::StareScript::Necomparat
            ) {
                v.push((format!("{} ({}): {}", r.obiect, r.fel, r.rezumat), 0));
            }
        }
        if v.len() > MAX_BANDA {
            let rest = v.len() - (MAX_BANDA - 1);
            v.truncate(MAX_BANDA - 1);
            v.push((format!("{} {rest}", l.alege("... si inca", "... and")), 0));
        }
        v
    }

    /// Zona „Comparare obiecte", fara nimic de aratat: nu exista o comparare
    /// incarcata si nici o conexiune probata sau un instantaneu deschis.
    /// Atunci ecranul spune ce se face intai (Mihai, 2026-12-07: „sa iti
    /// spuna ca mai intai trebuie sa faci conexiunea si dupa poti face in
    /// el"), in loc sa arate inca o data formularul din Conexiuni.
    /// Ecranul e `EcranAplicatie::Curand`, cu butonul spre Conexiuni.
    pub fn cere_conexiune(&self) -> bool {
        self.app.is_none()
            && self.meniu.zona().id == crate::meniu::ID_DIFF
            && self.conectare.instantaneu.is_none()
            && !self.conectare.sursa.stare.e_conectat()
    }

    /// Se arata formularul de conectare (sau al Kit SQL), nu compararea:
    /// cand nu e nicio comparare, sau cand cea incarcata e de alt fel decat
    /// zona aleasa (o comparare obisnuita in zona Kit, sau invers). Asa
    /// compararea obisnuita ramane in memorie cat te uiti la Kit.
    pub fn arata_formularul(&self) -> bool {
        // spatiul offline n-are formular: in afara lui, conectarea
        self.app.is_none() || !self.acelasi_fel() || self.e_spatiul()
    }

    /// Compararea incarcata e de felul zonei alese: Kit sau obisnuita.
    fn acelasi_fel(&self) -> bool {
        self.script.is_some() == self.conectare.kit
    }

    /// Ce ecran i se cuvine starii de acum. **Singurul loc unde se decide**:
    /// desenarea il foloseste ca sa arate ecranul, iar ceasul de 120 ms ca sa
    /// verifice ca ecranul aratat chiar e asta. Pana pe 2026-12-07 decizia
    /// traia doar in bucla de desenare, deci o redesenare pierduta lasa
    /// aplicatia pe formular dupa o comparare reusita, si trebuia apasat
    /// Compara a doua oara (raportat de Mihai; nereprodus pe instantaneu).
    /// O redesenare se pierde cand `deseneaza` gaseste starea imprumutata
    /// (`try_borrow_mut` ocupat) si renunta.
    pub fn ecran_tinta(&self) -> EcranAplicatie {
        if self.app.is_none() && self.meniu.unde == crate::meniu::Pornire::Intrare {
            return EcranAplicatie::Intrare;
        }
        if self.app.is_none() && self.meniu.in_curand().is_some() {
            return EcranAplicatie::Curand;
        }
        // acelasi ecran, alt rost: zona cere intai o conexiune
        if self.cere_conexiune() {
            return EcranAplicatie::Curand;
        }
        if self.lista_sesiuni {
            return EcranAplicatie::Sesiuni;
        }
        if self.offline {
            return EcranAplicatie::Offline;
        }
        // in spatiul offline nu exista lista: „inapoi" din editor duce la
        // ecranul de lipit (Mihai, 2026-12-10)
        if self.in_spatiu && self.e_spatiul() {
            return match self.app.as_ref().map(|a| a.ecran()) {
                Some(crate::rutare::Ecran::Editor) => EcranAplicatie::Editor,
                _ => EcranAplicatie::Offline,
            };
        }
        if self.arata_formularul() {
            return EcranAplicatie::Conectare;
        }
        match self.app.as_ref().map(|a| a.ecran()) {
            Some(crate::rutare::Ecran::Editor) => EcranAplicatie::Editor,
            Some(crate::rutare::Ecran::Deploy) => EcranAplicatie::Deploy,
            // `app` e `Some` aici: `arata_formularul` a intors `false`
            _ => EcranAplicatie::Lista,
        }
    }

    /// Compararea a doua texte lipite (offline), pe ecranul lor. `Err` cu
    /// mesajul pentru om. Bara se reface: perechea poate fi o sesiune noua.
    pub fn compara_offline(&mut self, a: &str, b: &str) -> Result<(), String> {
        let l = self.conectare.limba;
        // bara se reface cand sesiunea ajunge pe disc (`verifica_lucrarile`)
        self.perechea
            .compara(&self.sesiuni, &self.conectare.recente, a, b, l)
    }

    /// Aplicatia incarcata e spatiul offline.
    pub fn e_spatiul(&self) -> bool {
        self.app.is_some() && self.server == crate::offline::SERVER_SPATIU
    }

    /// Spatiul offline pregatit pe firul offline devine aplicatia curenta
    /// (sau o inlocuieste pe cea veche, cu ce s-a lucrat pe ea), deschisa pe
    /// sesiunea ceruta. Ce s-a revizuit si scris vine din sesiunea spatiului.
    pub fn primeste_spatiul(&mut self, sp: crate::offline::Spatiu) {
        let prima = !self.e_spatiul();
        let c = sp.comparare;
        self.primeste_compararea(pornire::Comparata {
            randuri: c.comparare.randuri,
            sursa: c.referinta,
            tinte: c.tinte,
            server: crate::offline::SERVER_SPATIU.to_string(),
            referinta: crate::offline::REFERINTA_SPATIU.to_string(),
            dependente: Some(sp.dependente),
            script: None,
        });
        self.spatiu_obiecte = sp.obiecte;
        if let Some(mut app) = self.app.take() {
            // toate perechile se vad in explorer, si cele identice
            if prima {
                app.comanda(Comanda::Filtreaza(None));
            }
            self.app = Some(app.fara_deploy());
        }
        if let Some(cheie) = self.perechea.ia_de_deschis() {
            if self.deschide_in_spatiu(&cheie) {
                self.offline = false;
                self.in_spatiu = true;
            }
        }
    }

    /// Deschide in editor, ca tab, obiectul sesiunii offline `cheie`. `false`
    /// daca spatiul nu e incarcat sau nu o are (inca).
    pub fn deschide_in_spatiu(&mut self, cheie: &(String, String)) -> bool {
        if !self.e_spatiul() {
            return false;
        }
        let Some((_, obiect)) = self.spatiu_obiecte.iter().find(|(k, _)| k == cheie) else {
            return false;
        };
        let c = (crate::offline::NUME_AFTER.to_string(), obiect.clone());
        self.app.as_mut().is_some_and(|a| a.deschide_cheia(&c))
    }

    /// „+ Nou" din editorul spatiului offline: inapoi pe ecranul de lipit,
    /// cu o pereche goala (urmatorul Compara face o sesiune noua). Spatiul
    /// ramane incarcat: tabul se poate redeschide din editor.
    pub fn pereche_noua_offline(&mut self) {
        self.perechea.pereche_noua();
        self.in_spatiu = false;
        self.lista_sesiuni = false;
        self.offline = true;
        self.meniu.deschide_id(crate::meniu::ID_OFFLINE);
    }

    /// Sesiunea offline de pe ecran: perechea de pe ecranul de lipit, sau
    /// tabul activ din spatiu. Bara o aprinde.
    pub fn sesiune_offline_activa(&self) -> Option<(String, String)> {
        if self.offline {
            return self.perechea.cheie.clone();
        }
        if !(self.in_spatiu && self.e_spatiul()) {
            return None;
        }
        let (_, obiect) = self.app.as_ref()?.taburi().cheie_activa()?;
        self.spatiu_obiecte
            .iter()
            .find(|(_, o)| o == obiect)
            .map(|(k, _)| k.clone())
    }

    /// „Inchide" pe ecranul offline: iesirea din drumul offline.
    pub fn inchide_offline(&mut self) {
        self.offline = false;
        self.in_spatiu = false;
        // bara aprinde zona ecranului pe care ajungi, nu offline-ul parasit
        self.meniu.deschide_id("conexiuni");
    }

    /// Zona „Offline comparison" din bara. Cu sesiuni offline salvate,
    /// duce in editorul spatiului, pe tabul perechii de acum (sau al primei
    /// sesiuni): acolo sunt toate, ca obiecte (etapa 48; Mihai, 2026-12-11:
    /// „nu le poti alege"). Fara sesiuni, ecranul de lipit.
    pub fn intra_in_offline(&mut self) {
        self.lista_sesiuni = false;
        self.meniu.deschide_id(crate::meniu::ID_OFFLINE);
        let offline = |r: &&gmotion_fereastra::model_conectare::Recenta| r.auth == AUTH_OFFLINE;
        let recente = &self.conectare.recente;
        let a_perechii = self.perechea.cheie.as_ref().and_then(|(server, sursa)| {
            recente
                .iter()
                .position(|r| r.auth == AUTH_OFFLINE && &r.server == server && &r.sursa == sursa)
        });
        let i = a_perechii.or_else(|| recente.iter().position(|r| offline(&r)));
        match i.and_then(|i| i32::try_from(i).ok()) {
            Some(i) if self.intra_in_sesiune(i) => {}
            _ => {
                self.in_spatiu = false;
                self.offline = true;
                self.perechea.eroare = String::new();
            }
        }
    }

    /// Exportul CSV al listei vizibile, in directorul de date; ce s-a
    /// intamplat ajunge in bara listei. Nimic inainte de prima comparare.
    pub fn exporta_csv(&mut self) {
        let Some(app) = self.app.as_ref() else {
            return;
        };
        let cale = cale_csv(&self.referinta);
        self.mesaj_lista = match cale.parent().map(std::fs::create_dir_all) {
            Some(Err(e)) => format!(
                "{}: {e}",
                self.conectare.limba.alege("nu pot scrie", "cannot write")
            ),
            _ => match app.exporta_csv(&cale) {
                Ok(n) => {
                    tracing::info!(target: "gmotion::app", cale = %cale.display(), randuri = n, "CSV scris");
                    format!(
                        "{n} {} {}",
                        self.conectare.limba.alege("randuri in", "rows in"),
                        cale.display()
                    )
                }
                Err(e) => e,
            },
        };
    }

    /// Recompararea care ruleaza, pentru bara listei: textul pasului (cu
    /// timpul) si cat s-a facut. `None` cand nu ruleaza nimic sau cand e prima
    /// comparare (aceea se vede pe ecranul de conectare).
    pub fn progres_recomparare(&self, limba: gmotion_core::Limba) -> Option<(String, f32)> {
        self.app.as_ref()?;
        let r = self.rulare.as_ref()?;
        Some((format!("{} · {}", r.text_in(limba), r.timp()), r.fractie()))
    }

    /// Unde se va scrie deploy-ul acum: in folderul ales, daca s-a ales.
    pub fn director_deploy_curent(&self) -> std::path::PathBuf {
        director_deploy_in(self.folder_deploy.as_deref(), &self.referinta)
    }

    /// Directorul in care s-a scris ultimul deploy reusit, pentru „Deschide
    /// folderul".
    pub fn director_scris(&self) -> Option<std::path::PathBuf> {
        match self.deploy.as_ref()?.stare.rezultat.as_ref()? {
            Ok(r) => Some(r.director.clone()),
            Err(_) => None,
        }
    }

    /// Ce s-ar trimite la verificarea pe server pentru obiectul deschis:
    /// cheia, codul in forma care se deployeaza (`ALTER`, numele
    /// din plan) si setarile lui de creare. `None` fara obiect deschis.
    fn de_verificat(&self) -> Option<(CheieVerificare, Option<gmotion_db::Setari>)> {
        let app = self.app.as_ref()?;
        let cheie = app.obiect()?.cheie();
        let (_, final_) = app.texte_curente()?;
        let cod = modul::aplica_alter(final_, &cheie.1);
        let setari = app.sursa().get(&cheie.1).and_then(|o| o.setari);
        Some(((cheie, cod), setari))
    }

    /// „Verifica pe server": textul final (sau al bazei) al obiectului
    /// deschis, trimis fara efecte la baza modificata, pe alt fir.
    pub fn verifica_pe_server(&mut self) {
        if self.verificare.is_some() {
            return;
        }
        let Some((cheie, setari)) = self.de_verificat() else {
            return;
        };
        let c = self.conectare.clone();
        let (baza, cod) = (cheie.0 .0.clone(), cheie.1.clone());
        tracing::info!(target: "gmotion::app", %baza, obiect = %cheie.0 .1, "verific pe server");
        self.verificare = Some((
            cheie,
            Lucru::porneste("verific pe server", move || {
                let mut s = pornire::deschide(&c, &c.baza)?;
                s.verifica_cod(&baza, &cod, setari)
                    .map_err(|e| e.to_string())
            }),
        ));
    }

    /// Ce spune editorul despre verificarea pe server: textul si daca e de
    /// bine. `None` cand nu e nimic de spus pentru obiectul si codul de acum
    /// (un raspuns vechi nu mai e al lor).
    pub fn text_verificare(&self, limba: gmotion_core::Limba) -> Option<(String, bool)> {
        let (cheie, _) = self.de_verificat()?;
        if self.verificare.as_ref().is_some_and(|(k, _)| *k == cheie) {
            return Some((
                limba
                    .alege("Se verifica pe server…", "Checking on the server…")
                    .to_string(),
                true,
            ));
        }
        let (k, r) = self.rezultat_verificare.as_ref()?;
        if *k != cheie {
            return None;
        }
        Some(match r {
            Err(e) => (
                format!(
                    "{}: {e}",
                    limba.alege("Nu s-a putut verifica", "Could not check")
                ),
                false,
            ),
            Ok(v) => match v.sintaxa.as_ref().or(v.compilare.as_ref()) {
                None => (
                    limba
                        .alege(
                            "Serverul accepta textul final (sintaxa si compilarea)",
                            "The server accepts the final text (syntax and compilation)",
                        )
                        .to_string(),
                    true,
                ),
                Some(m) => (
                    format!(
                        "{} {} {} {}: {}",
                        limba.alege("Serverul: eroarea", "Server: error"),
                        m.numar,
                        limba.alege("la linia", "at line"),
                        m.linie,
                        m.mesaj
                    ),
                    false,
                ),
            },
        })
    }

    /// Ce scrie in bara listei: un „In plan" refuzat bate mesajul tinut.
    pub fn text_bara_lista(&self, limba: gmotion_core::Limba) -> String {
        self.app
            .as_ref()
            .and_then(|a| text_refuz_in_plan(a, limba))
            .map(str::to_string)
            .unwrap_or_else(|| self.mesaj_lista.clone())
    }

    // --- planul de deploy

    /// Garda: se recitesc ambele baze, pe alt fir. `reciteste`, nu `compara`:
    /// garzii ii trebuie doar obiectele de acum, iar compararea intreaga tinea
    /// minute pe o baza mare (P4).
    /// Citeste compararile salvate pe alt fir. Chemat o data, la pornire:
    /// pana la primul raspuns bara laterala e goala. Celelalte locuri care
    /// refac lista (o sesiune salvata, una stearsa) o fac tot pe firul
    /// ferestrei — acolo exista deja o lista pe ecran si nu asteapta nimeni
    /// primul cadru.
    pub fn porneste_recente(&mut self) {
        if self.recente_fir.is_some() {
            return;
        }
        let (sesiuni, limba) = (self.sesiuni.clone(), self.conectare.limba);
        self.recente_fir = Some(Lucru::porneste("comparari salvate", move || {
            Ok(recente(&sesiuni, limba))
        }));
    }

    pub fn porneste_garda(&mut self) {
        if self.garda.is_some() {
            return;
        }
        tracing::info!(target: "gmotion::app", "garda: recitesc bazele");
        if let Some(dep) = self.deploy.as_mut().map(|d| &mut d.stare) {
            dep.verificarea_a_pornit();
        }
        let c = self.conectare.clone();
        self.garda = Some(Lucru::porneste("garda: recitesc bazele", move || {
            pornire::reciteste(&c)
        }));
    }

    /// Scrie scripturile planului deschis in `director`. `true` daca s-au
    /// scris si obiectele au fost marcate „deployate" (atunci se salveaza
    /// sesiunea); dupa o incercare esuata, nimic nu se marcheaza.
    pub fn scrie_deploy(&mut self, director: &std::path::Path) -> bool {
        // textele finale se iau acum, din aplicatie, nu dintr-un instantaneu
        // luat la deschiderea planului (C1 din auditul QA)
        let texte = self
            .app
            .as_ref()
            .map(|a| a.texte_finale())
            .unwrap_or_default();
        let mut scris = None;
        if let Some(dep) = self.deploy.as_mut().map(|d| &mut d.stare) {
            dep.scrie(director, &gmotion_platforma::timp::acum(), &texte);
            if let Some(Ok(r)) = &dep.rezultat {
                tracing::info!(target: "gmotion::app", director = %r.director.display(), fisiere = r.fisiere.len(), "deploy scris");
                scris = Some(dep.plan.clone());
            }
        }
        match (scris, self.app.as_mut()) {
            (Some(plan), Some(app)) => app.marcheaza_deployate(&plan),
            _ => false,
        }
    }

    /// Antetul editorului: „obiectul 3 din 12", plus ce s-a intamplat cu
    /// ultima comanda pe taburi (etapa 16). Gol inainte de prima comparare.
    pub fn text_pozitie(&self, limba: gmotion_core::Limba) -> String {
        let Some(app) = self.app.as_ref() else {
            return String::new();
        };
        let mut pozitie = format!(
            "{} {} {} {}",
            limba.alege("obiectul", "object"),
            app.lista().selectat().map_or(0, |p| p + 1),
            limba.alege("din", "of"),
            app.lista().vizibile().len()
        );
        match app.mesaj_tab() {
            Some(crate::rutare::MesajTab::Capat) => pozitie.push_str(limba.alege(
                " · niciun alt obiect nefixat in directia asta",
                " · no other unpinned object in this direction",
            )),
            Some(crate::rutare::MesajTab::FaraEditor) => pozitie.push_str(limba.alege(
                " · obiectul ales exista doar intr-o parte sau e criptat: nu se deschide in editor",
                " · the chosen object exists on one side only or is encrypted: it does not open in the editor",
            )),
            Some(crate::rutare::MesajTab::ToateEditate) => pozitie.push_str(limba.alege(
                " · 8 taburi fixate, toate editate: inchide unul intai",
                " · 8 pinned tabs, all edited: close one first",
            )),
            None => {}
        }
        pozitie
    }

    /// `--previzualizare`: se intra direct in lista, cu toate bazele
    /// instantaneului bifate; referinta e prima baza.
    pub fn porneste_previzualizarea(&mut self) {
        let c = self.conectare.clone();
        let (baze, stare_citire) = pornire::citeste_bazele(&c, &c.sursa);
        self.conectare.sursa.baze.clone_from(&baze);
        self.conectare.baza.baze.clone_from(&baze);
        self.conectare.sursa.stare = stare_citire.clone();
        self.conectare.baza.stare = stare_citire;
        if let Some((prima, restul)) = baze.split_first() {
            self.conectare.sursa.baza = prima.clone();
            for b in restul {
                self.conectare.baza.comuta_baza(b);
            }
        }
        if self.conectare.poate_compara() {
            tracing::info!(target: "gmotion::app", "previzualizare: compar instantaneul sintetic");
            self.compara();
        } else {
            tracing::warn!(target: "gmotion::app", "previzualizarea nu poate porni: {:?}", self.conectare.ce_lipseste());
        }
    }

    /// „Modificarile se salveaza singure, ultima data la 14:52"; gol inainte
    /// de prima salvare.
    pub fn text_salvat(&self, limba: gmotion_core::Limba) -> String {
        if self.salvat_la.is_empty() {
            String::new()
        } else {
            format!(
                "{} {}",
                limba.alege(
                    "Modificarile se salveaza singure, ultima data la",
                    "Changes are saved automatically, last at"
                ),
                self.salvat_la
            )
        }
    }
}

/// Cat se asteapta dupa ultima schimbare pana se scrie sesiunea pe disc.
pub const AMANARE_SALVARE: std::time::Duration = std::time::Duration::from_millis(1200);

/// Salvarea sesiunii, grupata: altfel fiecare clic pe bifa „Revizuit" ar
/// scrie fisierul (zeci de scrieri in cateva secunde). O schimbare doar
/// *cere* salvarea; ea se face o data, cand au trecut `AMANARE_SALVARE` de
/// la ultima cerere, sau imediat la deconectare, la scrierea scripturilor si
/// la inchidere (`salveaza_acum` din `main.rs`, care cheama `facuta`).
#[derive(Debug, Default, Clone, Copy)]
pub struct SalvareAmanata {
    ultima_cerere: Option<std::time::Instant>,
}

impl SalvareAmanata {
    /// O schimbare de salvat; muta termenul mai departe.
    pub fn cere(&mut self, acum: std::time::Instant) {
        self.ultima_cerere = Some(acum);
    }

    /// E ceva de salvat inca nescris?
    pub fn in_asteptare(&self) -> bool {
        self.ultima_cerere.is_some()
    }

    /// A venit momentul: ceva cerut si nimic nou de `amanare` incoace.
    pub fn e_timpul(&self, acum: std::time::Instant, amanare: std::time::Duration) -> bool {
        self.ultima_cerere
            .is_some_and(|t| acum.saturating_duration_since(t) >= amanare)
    }

    /// Salvarea s-a facut (amanata sau fortata).
    pub fn facuta(&mut self) {
        self.ultima_cerere = None;
    }
}

/// Rezultatul unei verificari pe server, pentru jurnal: `true` doar daca
/// serverul a acceptat codul in ambele moduri (sintaxa si compilarea). O
/// conexiune reusita cu o eroare 102 de la server NU e cod valid; pana pe
/// 2026-11-25 jurnalul scria `reusita=true` si atunci. Al doilea camp:
/// eroarea, cu numarul, linia si mesajul.
pub fn rezumat_verificare(
    r: &Result<gmotion_db::VerificareServer, String>,
) -> (bool, Option<String>) {
    match r {
        Err(e) => (false, Some(e.clone())),
        Ok(v) => match v.sintaxa.as_ref().or(v.compilare.as_ref()) {
            None => (true, None),
            Some(m) => (
                false,
                Some(format!(
                    "eroarea {} la linia {}: {}",
                    m.numar, m.linie, m.mesaj
                )),
            ),
        },
    }
}

/// Bara listei, dupa un „In plan" refuzat; `None` daca nu s-a refuzat nimic.
pub fn text_refuz_in_plan(app: &Aplicatie, limba: gmotion_core::Limba) -> Option<&'static str> {
    app.refuzat_in_plan().then(|| {
        limba.alege(
            "Nu intra in plan: obiectul n-are cod de deploiat (exista doar in baza After, e criptat sau e tabel; tabelele doar se compara).",
            "Not added to the plan: the object has no code to deploy (it exists only in the modified database, is encrypted or is a table; tables are only compared).",
        )
    })
}

/// Porneste calculul detaliilor pe alt fir, pentru toate obiectele modificate
/// (intai cele vizibile). Firul se opreste singur cand receptorul e aruncat
/// (o comparare noua, deconectarea).
pub fn porneste_detalii(app: &Aplicatie) -> std::sync::mpsc::Receiver<DetaliiCalculate> {
    let lucrari = app.lucrari_detalii();
    let (tx, rx) = std::sync::mpsc::channel();
    tracing::debug!(target: "gmotion::app", obiecte = lucrari.len(), "calculez detaliile listei pe alt fir");
    std::thread::spawn(move || {
        for l in lucrari {
            if tx.send((l.cheie.clone(), l.calculeaza())).is_err() {
                break;
            }
        }
    });
    rx
}

/// Compararile salvate, cele mai noi intai. **Toate**: bara laterala le
/// stivuieste sub zona lor, deci nu se mai taie la opt (pana la etapa 41 se
/// vedeau doar in banda de jos a conectarii).
pub fn recente(sesiuni: &gmotion_platforma::Sesiuni, limba: gmotion_core::Limba) -> Vec<Recenta> {
    let mut s = sesiuni.lista().unwrap_or_default();
    // spatiul offline e al editorului, nu o comparare de redeschis
    s.retain(|s| s.auth != AUTH_SPATIU);
    s.sort_by(|a, b| b.salvata.cmp(&a.salvata));
    s.into_iter()
        .map(|s| {
            let baza = s.baze.first().cloned().unwrap_or_default();
            let revizuire = modul::Revizuire::din_sesiune(&s);
            let editate = modul::Editari::din_sesiune(&s).numar();
            // ca in v3.4: cat s-a lucrat pe ea (revizuite, omise, texte
            // editate), nu doar revizuitele
            let parti = [
                (revizuire.numar(), limba.alege("revizuite", "reviewed")),
                (revizuire.numar_omise(), limba.alege("omise", "skipped")),
                (editate, limba.alege("editate", "edited")),
            ];
            let progres = parti
                .iter()
                .filter(|(n, _)| *n > 0)
                .map(|(n, t)| format!("{n} {t}"))
                .collect::<Vec<_>>()
                .join(" · ");
            let cand = gmotion_platforma::timp::iso_lizibil(&s.salvata);
            // sesiunea e a noastra, deci campurile se muta, nu se copiaza:
            // pe o lista lunga erau cateva alocari pe sesiune degeaba
            Recenta {
                progres,
                cand,
                sursa: s.referinta,
                nume: s.nume,
                auth: s.auth,
                instantaneu: s.instantaneu,
                utilizator: s.utilizator,
                baze: s.baze,
                server: s.server,
                baza,
            }
        })
        .collect()
}

/// Unde se scrie deploy-ul: in directorul de date al aplicatiei, cu
/// referinta si momentul in nume; langa binar, daca acela nu se poate afla.
pub fn director_deploy(referinta: &str) -> std::path::PathBuf {
    director_deploy_in(None, referinta)
}

/// Ca [`director_deploy`], dar intr-un folder ales; `None` = cel implicit.
pub fn director_deploy_in(ales: Option<&std::path::Path>, referinta: &str) -> std::path::PathBuf {
    let nume = format!(
        "{}_{}",
        referinta.replace(|c: char| !c.is_ascii_alphanumeric(), "_"),
        gmotion_platforma::timp::acum_compact()
    );
    if let Some(d) = ales {
        return d.join(&nume);
    }
    gmotion_platforma::cai::director_date()
        .map(|d| d.join("deploy").join(&nume))
        .unwrap_or_else(|_| std::path::PathBuf::from(format!("deploy_{nume}")))
}

/// Deschide un folder in explorerul sistemului. Fara dependinta: comanda
/// fiecarui sistem.
pub fn deschide_in_explorer(cale: &std::path::Path) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(cale)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{program}: {e}"))
}

/// Unde se scrie exportul CSV: in directorul de date, langa deploy-uri.
/// Ca la deploy, numele are momentul in el, ca doua exporturi sa nu se calce.
pub fn cale_csv(referinta: &str) -> std::path::PathBuf {
    let nume = format!(
        "{}_{}.csv",
        referinta.replace(|c: char| !c.is_ascii_alphanumeric(), "_"),
        gmotion_platforma::timp::acum_compact()
    );
    gmotion_platforma::cai::director_date()
        .map(|d| d.join("export").join(&nume))
        .unwrap_or_else(|_| std::path::PathBuf::from(nume))
}

/// Schimba un camp din configurare si o scrie la loc. Se reciteste inainte:
/// altfel ar suprascrie ce s-a schimbat de mana intre timp. O configurare
/// stricata nu se suprascrie; se spune in jurnal.
pub fn salveaza_in_configurare(
    cale: &std::path::Path,
    ce: &str,
    schimba: impl FnOnce(&mut gmotion_platforma::Configurare),
) {
    match gmotion_platforma::Configurare::citeste(cale) {
        Ok(mut c) => {
            schimba(&mut c);
            if let Err(e) = c.scrie(cale) {
                tracing::warn!(target: "gmotion::app", eroare = %e, ce, "nu s-a salvat in configurare");
            }
        }
        Err(e) => {
            tracing::warn!(target: "gmotion::app", eroare = %e, ce, "nu s-a salvat: configurarea e stricata");
        }
    }
}

/// Modul de previzualizare: instantaneul sintetic cu obiecte de toate
/// felurile, ca Mihai sa probeze functiile fara baza de date.
///
/// Se cauta langa binar si in radacina proiectului, in ordinea asta: o
/// instalare are fisierul langa `gmotion-ui.exe`, iar in dezvoltare el sta in
/// `referinta/instantanee/`.
pub fn cale_previzualizare() -> Option<std::path::PathBuf> {
    const NUME: &str = "previzualizare.json";
    let mut locuri: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            locuri.push(d.join(NUME));
            locuri.push(d.join("instantanee").join(NUME));
        }
    }
    for sus in ["", "../", "../../", "../../../"] {
        locuri.push(std::path::PathBuf::from(format!("{sus}referinta/instantanee")).join(NUME));
    }
    locuri.into_iter().find(|c| c.is_file())
}

/// Configurarea de la `cale`: un fisier stricat nu opreste fereastra, dar se
/// spune in jurnal si se folosesc implicitele.
pub fn citeste_configurarea(cale: Option<&std::path::Path>) -> gmotion_platforma::Configurare {
    match cale.map(gmotion_platforma::Configurare::citeste) {
        Some(Ok(c)) => c,
        Some(Err(e)) => {
            tracing::warn!(target: "gmotion::app", eroare = %e, "configurarea nu se citeste; folosesc implicitele");
            gmotion_platforma::Configurare::default()
        }
        None => gmotion_platforma::Configurare::default(),
    }
}

#[cfg(test)]
mod teste {
    use super::*;
    use crate::rutare::Ecran;
    use std::path::PathBuf;

    /// Douazeci de clicuri in doua secunde = o singura scriere, dupa ultimul.
    #[test]
    fn bara_se_strange_in_lista_doar_pe_fereastra_ingusta() {
        use EcranAplicatie::*;
        assert!(Editor.bara_stransa(false) && Deploy.bara_stransa(false));
        assert!(!Lista.bara_stransa(false), "lista lata: bara lata");
        assert!(Lista.bara_stransa(true), "lista la 1024: bara stransa");
        assert!(
            Conectare.bara_stransa(true),
            "conectarea se strange si ea cand nu mai incape (Mihai, 904 px)"
        );
        assert!(!Conectare.bara_stransa(false));
    }

    #[test]
    fn pragul_barii_vine_din_ecran_si_lasa_loc_continutului() {
        use EcranAplicatie::*;
        // lista pastreaza pragul de 1200 px cerut la redesign
        assert_eq!(Lista.prag_bara_lata(), 1200.0);
        // oricare ecran incape la fereastra minima cu bara stransa
        for e in [
            Intrare, Curand, Conectare, Offline, Sesiuni, Lista, Editor, Deploy,
        ] {
            assert!(e.latime_buna() >= CONTINUT_MINIM);
            assert_eq!(e.prag_bara_lata(), e.latime_buna() + BARA_LATA);
        }
        // fereastra lui Mihai, 904 px: Conexiuni nu mai are loc de bara lata
        assert!(904.0 < Conectare.prag_bara_lata());
        assert!(1100.0 >= Conectare.prag_bara_lata());
    }

    #[test]
    fn salvarea_amanata_grupeaza_clicurile_rapide() {
        use std::time::{Duration, Instant};
        let t0 = Instant::now();
        let mut s = SalvareAmanata::default();
        assert!(!s.in_asteptare());
        assert!(!s.e_timpul(t0 + Duration::from_secs(60), AMANARE_SALVARE));
        let mut scrieri = 0;
        for i in 0..20u64 {
            let acum = t0 + Duration::from_millis(100 * i);
            s.cere(acum);
            if s.e_timpul(acum, AMANARE_SALVARE) {
                scrieri += 1;
                s.facuta();
            }
        }
        assert_eq!(scrieri, 0, "cat timp se tot apasa, nu se scrie");
        let ultima = t0 + Duration::from_millis(1900);
        assert!(!s.e_timpul(ultima + Duration::from_millis(1000), AMANARE_SALVARE));
        assert!(s.e_timpul(ultima + AMANARE_SALVARE, AMANARE_SALVARE));
        s.facuta();
        assert!(!s.in_asteptare());
    }

    #[test]
    fn verificarea_cu_eroare_de_server_nu_e_cod_valid() {
        use gmotion_db::{MesajServer, VerificareServer};
        let eroare = MesajServer {
            numar: 102,
            mesaj: "Incorrect syntax near '@SiteId'.".into(),
            linie: 65,
        };
        let cu_eroare = Ok(VerificareServer {
            sintaxa: Some(eroare.clone()),
            compilare: Some(eroare),
        });
        let (valid, text) = rezumat_verificare(&cu_eroare);
        assert!(!valid, "eroarea 102 inseamna cod invalid");
        let text = text.expect("eroarea se spune");
        assert!(text.contains("102") && text.contains("65") && text.contains("@SiteId"));
        assert_eq!(
            rezumat_verificare(&Ok(VerificareServer::default())),
            (true, None)
        );
        assert!(!rezumat_verificare(&Err("fara retea".into())).0);
    }

    /// Un director propriu fiecarui test: testele ruleaza in paralel.
    fn director(eticheta: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("gmotion-stare-{eticheta}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn instantaneu(d: &std::path::Path) -> PathBuf {
        let cale = d.join("inst.json");
        std::fs::write(
            &cale,
            r#"{"versiune":1,"server":"SRV-TEST","creat":"2026-11-17T10:00:00Z","nota":"","baze":{
              "Ref":[
                {"schema":"dbo","nume":"pA","tip":"P","definitie":"CREATE PROC dbo.pA AS\nSELECT 1"},
                {"schema":"dbo","nume":"pB","tip":"P","definitie":"CREATE PROC dbo.pB AS\nSELECT 2"},
                {"schema":"dbo","nume":"pNou","tip":"P","definitie":"CREATE PROC dbo.pNou AS\nSELECT 3"}],
              "Client":[
                {"schema":"dbo","nume":"pA","tip":"P","definitie":"CREATE PROC dbo.pA AS\nSELECT 10"},
                {"schema":"dbo","nume":"pB","tip":"P","definitie":"CREATE PROC dbo.pB AS\nSELECT 20"}]}}"#,
        )
        .unwrap();
        cale
    }

    /// O stare cu instantaneul ales si bazele bifate, gata de comparat.
    fn stare(eticheta: &str) -> (Stare, PathBuf) {
        let d = director(eticheta);
        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut c = Conectare::noua();
        c.instantaneu = Some(instantaneu(&d).display().to_string());
        c.sursa.baza = "Ref".into();
        c.baza.baza = "Client".into();
        (Stare::noua(c, sesiuni), d)
    }

    fn comparata(s: &Stare) -> pornire::Comparata {
        pornire::compara(&s.conectare).expect("compararea merge")
    }

    /// Asteapta compararea de pe celalalt fir, cum face ceasul ferestrei.
    fn asteapta(s: &mut Stare) {
        for _ in 0..500 {
            if s.verifica_compararea() == Progres::Terminata {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("compararea nu s-a terminat");
    }

    /// Asteapta firul offline si ia ce a adus, ca ceasul ferestrei.
    fn asteapta_offline(s: &mut Stare) {
        s.perechea.termina_scrierile();
        s.verifica_lucrarile();
    }

    /// Etapa 46: Compara offline duce in editor, pe tabul perechii; fiecare
    /// sesiune offline e un obiect al spatiului; lista nu apare (inapoi din
    /// editor = ecranul de lipit); deploy-ul e oprit; spatiul nu e in bara.
    #[test]
    fn compararea_offline_deschide_editorul_pe_tabul_perechii() {
        let (mut s, d) = stare("offline-editor");
        s.meniu.sari_intrarea();
        s.offline = true;
        assert!(s.compara_offline("", "").is_err());
        s.compara_offline("CREATE PROC p AS SELECT 1", "CREATE PROC p AS SELECT 2")
            .expect("compara");
        assert!(s.app.is_none(), "editorul se pregateste pe alt fir");
        assert!(s.perechea.se_pregateste());
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Offline);
        asteapta_offline(&mut s);
        assert!(s.e_spatiul() && s.in_spatiu && !s.offline);
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Editor);
        let activ = |s: &Stare| s.app.as_ref().unwrap().taburi().cheie_activa().cloned();
        assert_eq!(activ(&s), Some(("After".into(), "dbo.p".into())));
        assert!(s.app.as_ref().unwrap().deploy_oprit());
        assert_eq!(s.conectare.recente.len(), 1, "doar perechea, nu spatiul");
        assert_eq!(s.sesiune_offline_activa(), s.perechea.cheie.clone());

        // „+ Nou" din editor: inapoi pe ecranul de lipit, cu panourile goale
        let pereche = s.perechea.cheie.clone();
        s.pereche_noua_offline();
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Offline);
        assert!(
            s.perechea.cheie.is_none(),
            "pereche noua, nu cea de dinainte"
        );
        assert!(s.e_spatiul(), "spatiul ramane incarcat");
        assert_eq!(s.meniu.zona().id, crate::meniu::ID_OFFLINE);
        assert!(pereche.is_some());

        // a doua pereche: alt tab, acelasi spatiu, ambele in explorer
        s.offline = true;
        s.perechea.pereche_noua();
        s.compara_offline("CREATE PROC q AS SELECT 1", "CREATE PROC q AS SELECT 2")
            .expect("compara");
        asteapta_offline(&mut s);
        assert_eq!(activ(&s), Some(("After".into(), "dbo.q".into())));
        assert_eq!(s.app.as_ref().unwrap().lista().obiecte().len(), 2);
        assert_eq!(s.app.as_ref().unwrap().taburi().fixate().len(), 2);

        // inapoi din editor: ecranul de lipit, nu lista
        s.app.as_mut().unwrap().comanda(Comanda::InapoiLaLista);
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Offline);
        // Inchide pe ecranul de lipit: iesirea din drumul offline
        s.inchide_offline();
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Conectare);
        assert_eq!(s.meniu.zona().id, "conexiuni", "bara nu ramane pe offline");
        // zona offline din bara: editorul, cu sesiunile ca obiecte, pe
        // tabul perechii de acum (Mihai, 2026-12-11: „nu le poti alege")
        s.intra_in_offline();
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Editor);
        assert_eq!(s.meniu.zona().id, crate::meniu::ID_OFFLINE);
        assert_eq!(activ(&s), Some(("After".into(), "dbo.q".into())));
        assert_eq!(s.app.as_ref().unwrap().lista().obiecte().len(), 2);
        std::fs::remove_dir_all(&d).ok();
    }

    /// Fara nicio sesiune offline, zona offline e ecranul de lipit.
    #[test]
    fn zona_offline_fara_sesiuni_e_ecranul_de_lipit() {
        let (mut s, d) = stare("offline-gol");
        s.meniu.sari_intrarea();
        s.intra_in_offline();
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Offline);
        assert_eq!(s.meniu.zona().id, crate::meniu::ID_OFFLINE);
        std::fs::remove_dir_all(&d).ok();
    }

    /// K-VIT-DATE-1: bara laterala porneste goala, iar lista vine de pe
    /// firul ei, la o bataie urmatoare.
    #[test]
    fn compararile_salvate_vin_de_pe_firul_lor() {
        let (mut s, d) = stare("recente-fir");
        s.meniu.sari_intrarea();
        s.compara_offline("CREATE PROC q AS SELECT 1", "CREATE PROC q AS SELECT 2")
            .expect("compara");
        asteapta_offline(&mut s);
        s.salveaza(None);
        s.termina_salvarea();

        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut s2 = Stare::noua(Conectare::noua(), sesiuni);
        s2.porneste_recente();
        assert!(s2.conectare.recente.is_empty(), "porneste goala");
        // firul raspunde la o bataie urmatoare, nu pe loc
        for _ in 0..200 {
            s2.verifica_lucrarile();
            if s2.recente_fir.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(s2.recente_fir.is_none(), "firul a raspuns");
        assert_eq!(
            s2.conectare.recente.len(),
            recente(&s2.sesiuni, gmotion_core::Limba::Romana).len(),
            "aceeasi lista ca citirea pe firul ferestrei"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// Etapa 46: ce se scrie in editor pe o sesiune offline ramane dupa
    /// repornire, After-ul ei ramane neatins, iar redenumirea sesiunii nu
    /// pierde textul. Sesiunea aleasa din bara deschide editorul pe tabul ei.
    #[test]
    fn textul_scris_in_spatiu_ramane_iar_after_ramane_neatins() {
        let (mut s, d) = stare("offline-text");
        s.meniu.sari_intrarea();
        let after = "CREATE PROC q AS SELECT 2";
        s.compara_offline("CREATE PROC q AS SELECT 1", after)
            .expect("compara");
        asteapta_offline(&mut s);
        let app = s.app.as_mut().unwrap();
        let id = app.id_obiect().expect("obiectul deschis");
        assert!(app.comanda(Comanda::SalveazaText {
            id,
            text: "CREATE PROC q AS SELECT 99".into(),
        }));
        s.salveaza(None);
        s.termina_salvarea();

        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut s2 = Stare::noua(Conectare::noua(), sesiuni);
        s2.meniu.sari_intrarea();
        s2.conectare.recente = recente(&s2.sesiuni, gmotion_core::Limba::Romana);
        assert_eq!(s2.conectare.recente.len(), 1);
        assert_eq!(s2.conectare.recente[0].auth, AUTH_OFFLINE);
        s2.redenumeste_sesiunea(0, "a mea");
        assert!(s2.intra_in_sesiune(0));
        assert!(s2.offline && s2.perechea.se_pregateste(), "se pregateste");
        asteapta_offline(&mut s2);
        assert_eq!(s2.ecran_tinta(), EcranAplicatie::Editor);
        let finale = s2.app.as_ref().unwrap().texte_finale();
        assert_eq!(
            finale
                .get(&("After".to_string(), "dbo.q".to_string()))
                .map(String::as_str),
            Some("CREATE PROC q AS SELECT 99"),
            "textul scris a ramas, si dupa redenumire"
        );
        let sesiune = s2
            .sesiuni
            .lista()
            .unwrap()
            .into_iter()
            .find(|x| x.auth == AUTH_OFFLINE)
            .unwrap();
        assert_eq!(
            crate::offline::texte(&sesiune).unwrap().1,
            after,
            "After neatins"
        );

        // a doua intrare din bara, cu spatiul incarcat: direct in editor
        s2.in_spatiu = false;
        assert!(s2.intra_in_sesiune(0));
        assert!(s2.in_spatiu && !s2.offline);
        assert_eq!(s2.ecran_tinta(), EcranAplicatie::Editor);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn intrarea_intr_o_sesiune_reia_progresul_ei() {
        let (mut s, d) = stare("intra-sesiune");
        s.compara();
        asteapta(&mut s);
        // ceva de regasit: un obiect revizuit, salvat in sesiune
        s.app
            .as_mut()
            .expect("aplicatia")
            .comanda(crate::rutare::Comanda::ComutaRevizuit);
        assert_eq!(
            s.app.as_mut().unwrap().revizuire_de_salvat().numar(),
            1,
            "un obiect revizuit"
        );
        s.salveaza(None);
        for _ in 0..500 {
            if !s.salvare_in_curs() {
                break;
            }
            s.verifica_salvarea();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // se pleaca de la zero, cu acelasi director de sesiuni
        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut s2 = Stare::noua(Conectare::noua(), sesiuni);
        s2.conectare.recente = recente(&s2.sesiuni, gmotion_core::Limba::Romana);
        assert_eq!(s2.conectare.recente.len(), 1, "sesiunea salvata se vede");
        assert_eq!(s2.conectare.recente[0].auth, "instantaneu");

        assert!(s2.intra_in_sesiune(0), "intrarea porneste compararea");
        asteapta(&mut s2);
        let app = s2.app.as_mut().expect("aplicatia");
        assert_eq!(app.ecran(), Ecran::Lista);
        assert_eq!(
            app.revizuire_de_salvat().numar(),
            1,
            "sesiunea veche se continua, nu se porneste una goala"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn compararea_de_pe_fir_ajunge_in_aplicatie() {
        let (mut s, d) = stare("fir");
        assert_eq!(s.verifica_compararea(), Progres::Nimic);
        s.compara();
        assert!(s.parte(true).is_none(), "formularul e blocat cat ruleaza");
        asteapta(&mut s);
        let app = s.app.as_ref().expect("aplicatia");
        assert_eq!(app.ecran(), Ecran::Lista);
        assert_eq!(s.referinta, "Ref");
        assert!(s.detalii.is_some(), "detaliile pornesc pe alt fir");
        assert!(s.rulare.is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    /// Bug-ul lui Mihai, 2026-12-07: „cand dau prima oara comparatie, nu ma
    /// baga in ecran". Decizia ecranului nu mai sta in bucla de desenare, ci
    /// aici, deci se poate verifica tot drumul: formular -> rulare ->
    /// lista, din prima, fara a doua apasare.
    #[test]
    fn dupa_prima_comparare_ecranul_cerut_e_lista() {
        let (mut s, d) = stare("ecran-tinta");
        // intrarea s-a terminat (ca dupa pasii de pornire)
        s.meniu.sari_intrarea();
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Conectare);
        s.compara();
        assert_eq!(
            s.ecran_tinta(),
            EcranAplicatie::Conectare,
            "cat ruleaza, formularul cu progresul"
        );
        asteapta(&mut s);
        assert_eq!(
            s.ecran_tinta(),
            EcranAplicatie::Lista,
            "o singura apasare pe Compara duce in lista"
        );
        // ecranul de comparare offline castiga, oricate comparari ar fi
        // incarcate: omul a cerut zona lui din bara
        s.offline = true;
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Offline);
        s.offline = false;
        std::fs::remove_dir_all(&d).ok();
    }

    /// Celelalte ecrane cerute de stare, ca mapa din `main.rs` sa aiba ce
    /// acoperi: intrare, „in curand", editor, deploy.
    #[test]
    fn ecranul_cerut_urmeaza_starea() {
        let (mut s, d) = stare("ecran-tinta-restul");
        assert_eq!(
            s.ecran_tinta(),
            EcranAplicatie::Intrare,
            "pana nu se termina pasii de pornire"
        );
        s.meniu.sari_intrarea();
        // o zona declarata, inca neimplementata
        s.meniu.deschide_id("analiza-initiala");
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Curand);
        s.meniu.deschide_id("conexiuni");
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Conectare);
        let r = comparata(&s);
        s.primeste_compararea(r);
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Lista);
        s.app.as_mut().unwrap().comanda(Comanda::Deschide);
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Editor);
        s.app.as_mut().unwrap().comanda(Comanda::InapoiLaLista);
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Lista);
        std::fs::remove_dir_all(&d).ok();
    }

    /// Zona „Comparare obiecte" fara conexiune: ecranul care spune ce se
    /// face intai, nu inca o data formularul (Mihai, 2026-12-07). Cu un
    /// instantaneu deschis, sau dupa o conexiune probata, dispare.
    #[test]
    fn compararea_obiectelor_cere_intai_conexiunea() {
        let (mut s, d) = stare("cere-conexiune");
        s.meniu.sari_intrarea();
        let cale = s.conectare.instantaneu.take().expect("instantaneu in test");
        s.meniu.deschide_id(crate::meniu::ID_DIFF);
        assert!(s.cere_conexiune());
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Curand);
        // in Conexiuni se arata formularul, acolo se face conexiunea
        s.meniu.deschide_id("conexiuni");
        assert!(!s.cere_conexiune());
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Conectare);
        // un instantaneu deschis tine loc de conexiune
        s.meniu.deschide_id(crate::meniu::ID_DIFF);
        s.conectare.instantaneu = Some(cale.clone());
        assert!(!s.cere_conexiune());
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Conectare);
        // la fel, o conexiune probata
        s.conectare.instantaneu = None;
        s.conectare.sursa.stare = StareConexiune::Conectat("ok".into());
        assert!(!s.cere_conexiune());
        // iar cu o comparare incarcata se vede lista, nu indrumarea
        s.conectare.sursa.stare = StareConexiune::Neincercat;
        s.conectare.instantaneu = Some(cale);
        let r = comparata(&s);
        s.conectare.instantaneu = None;
        s.primeste_compararea(r);
        assert!(!s.cere_conexiune());
        assert_eq!(s.ecran_tinta(), EcranAplicatie::Lista);
        std::fs::remove_dir_all(&d).ok();
    }

    /// Etapa 33, D: salvarea amanata se scrie pe alt fir. Ce se schimba in
    /// fereastra cat ruleaza nu se pierde; o cerere venita intre timp se face
    /// dupa, o data; inchiderea asteapta firul.
    #[test]
    fn salvarea_din_fundal_nu_pierde_ce_s_a_facut_intre_timp() {
        let (mut s, d) = stare("fundal");
        let r = comparata(&s);
        s.primeste_compararea(r);
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(0));
        app.comanda(Comanda::ComutaRevizuit);
        s.salveaza_in_fundal(None);
        assert!(s.salvare_in_curs());
        // intre timp, alt obiect revizuit si inca o cerere
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(1));
        app.comanda(Comanda::ComutaRevizuit);
        s.salveaza_in_fundal(None);
        let mut runde = 0;
        while s.salvare_in_curs() || s.salvare_din_nou.is_some() {
            s.verifica_salvarea();
            std::thread::sleep(std::time::Duration::from_millis(5));
            runde += 1;
            assert!(runde < 2000, "salvarea nu s-a terminat");
        }
        assert!(!s.salvat_la.is_empty(), "salvarea spune ora");
        let app = s.app.as_ref().unwrap();
        let revizuite = |a: &Aplicatie| {
            (0..2)
                .filter(|&p| a.lista().obiect(p).is_some_and(|o| o.revizuit))
                .count()
        };
        assert_eq!(revizuite(app), 2, "nimic pierdut in fereastra");
        // pe disc: amandoua (a doua cerere s-a facut dupa prima)
        let r = comparata(&s);
        s.app = None;
        s.primeste_compararea(r);
        assert_eq!(revizuite(s.app.as_ref().unwrap()), 2, "amandoua pe disc");
        // inchiderea cu una in curs: o asteapta
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(0));
        app.comanda(Comanda::ComutaRevizuit);
        s.salveaza_in_fundal(None);
        s.termina_salvarea();
        assert!(!s.salvare_in_curs());
        let r = comparata(&s);
        s.app = None;
        s.primeste_compararea(r);
        assert_eq!(revizuite(s.app.as_ref().unwrap()), 1);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn revizuirea_salvata_revine_la_compararea_urmatoare() {
        let (mut s, d) = stare("sesiune");
        let r = comparata(&s);
        s.primeste_compararea(r);
        assert!(s.text_salvat(gmotion_core::Limba::Romana).is_empty());
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(0));
        app.comanda(Comanda::ComutaRevizuit);
        s.salveaza(None);
        assert!(!s.salvat_la.is_empty(), "salvarea spune ora");
        assert!(s
            .text_salvat(gmotion_core::Limba::Romana)
            .contains("ultima data la"));

        // alta pornire a aplicatiei, aceleasi sesiuni
        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut alta = Stare::noua(s.conectare.clone(), sesiuni);
        let r = comparata(&alta);
        alta.primeste_compararea(r);
        assert_eq!(alta.app.as_ref().unwrap().revizuire().numar(), 1);
        let r = recente(&alta.sesiuni, gmotion_core::Limba::Romana);
        assert_eq!(r.len(), 1);
        // ca in v3.4: cat s-a lucrat si pe ce server (2026-11-25)
        assert_eq!(r[0].progres, "1 revizuite");
        assert!(!r[0].server.is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn recompararea_pastreaza_revizuirea_si_vederea() {
        let (mut s, d) = stare("recomparare");
        let r = comparata(&s);
        s.primeste_compararea(r);
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(1));
        app.comanda(Comanda::ComutaRevizuit);
        app.comanda(Comanda::Cauta("pB".into()));
        let r = comparata(&s);
        s.primeste_compararea(r);
        let app = s.app.as_ref().unwrap();
        assert_eq!(app.revizuire().numar(), 1);
        assert_eq!(app.lista().vizibile().len(), 1, "cautarea ramane");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn deconectarea_arunca_tot_ce_tine_de_conexiune() {
        let (mut s, d) = stare("deconectare");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.salveaza(None);
        s.deconecteaza();
        assert!(s.app.is_none() && s.detalii.is_none() && s.deploy.is_none());
        assert!(s.referinta.is_empty());
        assert_eq!(s.conectare.recente.len(), 1, "compararea apare la recente");
        // si se poate reveni la ea
        s.conectare.sursa.baza.clear();
        s.reia(0);
        assert_eq!(s.conectare.sursa.baza, "Ref");
        s.ignora_recenta(0);
        assert!(s.conectare.recente.is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn campurile_conectarii_uita_ce_stiau_despre_serverul_vechi() {
        let (mut s, d) = stare("campuri");
        s.conectare.sursa.baze = vec!["X".into()];
        s.conectare.sursa.stare = StareConexiune::Conectat("ok".into());
        s.server_schimbat(true, "SRV2");
        assert_eq!(s.conectare.sursa.server, "SRV2");
        assert!(s.conectare.sursa.baze.is_empty());
        assert_eq!(s.conectare.sursa.stare, StareConexiune::Neincercat);
        s.utilizator_schimbat(false, "ion");
        assert_eq!(s.conectare.baza.acreditari.utilizator, "ion");
        s.auth_schimbat(false, true);
        assert!(s.conectare.baza.auth_windows);
        s.server_ales(false, "SRV3");
        assert_eq!(s.conectare.baza.server, "SRV3");
        let cert = s.conectare.verifica_certificatul;
        s.comuta_certificatul();
        assert_ne!(s.conectare.verifica_certificatul, cert);
        s.baza_schimbata(true, "Alta");
        assert_eq!(s.conectare.sursa.baza, "Alta");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn un_instantaneu_care_nu_se_citeste_nu_ramane_ales() {
        let (mut s, d) = stare("instantaneu");
        assert!(!s.alege_instantaneul("  "));
        assert!(!s.alege_instantaneul(&d.join("nu-exista.json").display().to_string()));
        assert!(s.conectare.instantaneu.is_none());
        assert!(matches!(s.conectare.sursa.stare, StareConexiune::Eroare(_)));
        assert!(s.alege_instantaneul(&d.join("inst.json").display().to_string()));
        assert_eq!(s.conectare.sursa.baze, ["Client", "Ref"]);
        assert!(s.conectare.sursa.baza.is_empty(), "baza se alege din nou");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn pozitia_din_editor_numara_vizibilele() {
        let (mut s, d) = stare("pozitie");
        assert!(s.text_pozitie(gmotion_core::Limba::Romana).is_empty());
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.app.as_mut().unwrap().comanda(Comanda::Selecteaza(1));
        let t = s.text_pozitie(gmotion_core::Limba::Romana);
        assert!(t.starts_with("obiectul 2 din "), "{t}");
        std::fs::remove_dir_all(&d).ok();
    }

    /// Kit: scriptul ales se citeste pe loc; amprenta spune ce obiecte
    /// atinge, cu comanda si linia. Un fisier gol nu ajunge in conectare.
    #[test]
    fn scriptul_ales_da_amprenta_si_ajunge_in_conectare() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let (mut s, d) = stare("kit");
        let cale = d.join(format!("deploy{}.sql", N.fetch_add(1, Ordering::Relaxed)));
        std::fs::write(
            &cale,
            "DROP PROC IF EXISTS dbo.p\nGO\nCREATE PROC dbo.p AS SELECT 1\nGO\nINSERT INTO dbo.T VALUES (1)\nGO\nDROP FUNCTION dbo.f\n",
        )
        .unwrap();
        s.alege_script(&cale);
        let a = s.kit_amprenta.clone().unwrap().unwrap();
        assert_eq!(a.linii, 7);
        assert_eq!(a.batch_uri, 4);
        let pe_scurt: Vec<(String, String, usize, i32)> = a
            .obiecte
            .iter()
            .map(|o| {
                (
                    o.obiect.clone(),
                    comenzi_pe_scurt(o, gmotion_core::Limba::Romana),
                    o.linie,
                    o.culoare,
                )
            })
            .collect();
        assert_eq!(
            pe_scurt,
            vec![
                (
                    "dbo.p".to_string(),
                    "DROP + CREATE PROCEDURE".to_string(),
                    3,
                    0
                ),
                ("dbo.T".to_string(), "date".to_string(), 5, 4),
                ("dbo.f".to_string(), "DROP FUNCTION".to_string(), 7, 2),
            ]
        );
        assert_eq!(
            s.conectare.script.as_deref(),
            Some(cale.to_string_lossy().as_ref())
        );
        let k = s.kit_afisat(gmotion_core::Limba::Romana);
        assert_eq!(k.buton, "Compara 3 obiecte");
        assert_eq!(k.amprenta, "Amprenta scriptului: 3 obiecte");
        assert_eq!(
            k.obiecte[2],
            ("dbo.f".into(), "DROP FUNCTION".into(), "7".into(), 2)
        );
        assert!(k.eroare.is_empty());

        std::fs::write(&cale, "  \n").unwrap();
        s.alege_script(&cale);
        assert!(matches!(s.kit_amprenta, Some(Err(_))));
        let k = s.kit_afisat(gmotion_core::Limba::Romana);
        assert!(!k.eroare.is_empty() && k.script.is_empty() && k.buton.is_empty());
        assert_eq!(s.conectare.script, None);
    }

    /// Compararea din Kit: lista are deploy-ul oprit si analiza scriptului
    /// pentru banda; o comparare obisnuita pornita dupa ea nu e recomparare.
    #[test]
    fn compararea_din_kit_opreste_deploy_ul_si_nu_se_amesteca() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let (mut s, d) = stare("kit-comparare");
        let cale = d.join(format!("k{}.sql", N.fetch_add(1, Ordering::Relaxed)));
        std::fs::write(&cale, "CREATE PROC dbo.pNou AS SELECT 1\n").unwrap();
        s.conectare.kit = true;
        s.alege_script(&cale);
        let r = comparata(&s);
        s.primeste_compararea(r);
        assert!(s.script.is_some());
        assert!(s.app.as_ref().is_some_and(|a| a.deploy_oprit()));
        assert!(!s.arata_formularul(), "in zona Kit se vede compararea Kit");
        s.conectare.kit = false;
        assert!(s.arata_formularul(), "in alta zona, formularul obisnuit");
        s.conectare.kit = true;
        // inapoi la compararea obisnuita: lista Kit-ului nu ramane sub ea
        s.conectare.kit = false;
        s.compara();
        assert!(s.app.is_none() && s.script.is_none());
        s.anuleaza();
    }

    #[test]
    fn comenzile_pe_scurt_numara_si_strang_datele() {
        let o = ObiectKit {
            obiect: "dbo.Factura".into(),
            fel: "TABLE".into(),
            actiuni: ["ALTER", "INSERT", "ALTER", "UPDATE", "ALTER", "GRANT"]
                .map(String::from)
                .to_vec(),
            linie: 9,
            culoare: 1,
        };
        assert_eq!(
            comenzi_pe_scurt(&o, gmotion_core::Limba::Romana),
            "ALTER TABLE x3 + date x2 + GRANT"
        );
        assert_eq!(
            comenzi_pe_scurt(&o, gmotion_core::Limba::Engleza),
            "ALTER TABLE x3 + data x2 + GRANT"
        );
        let nou = ObiectKit {
            actiuni: vec!["CREATE".into()],
            fel: String::new(),
            ..o
        };
        assert_eq!(
            comenzi_pe_scurt(&nou, gmotion_core::Limba::Romana),
            "CREATE"
        );
    }

    #[test]
    fn banda_spune_ce_nu_se_vede_in_compararea_de_text() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let (mut s, d) = stare("kit-banda");
        assert!(s.banda_script(gmotion_core::Limba::Romana).is_empty());
        let cale = d.join(format!("b{}.sql", N.fetch_add(1, Ordering::Relaxed)));
        let mut text = String::from("CREATE PROC dbo.pNou AS SELECT 1\nGO\n");
        for i in 0..8 {
            text.push_str(&format!("INSERT INTO dbo.T{i} VALUES (1)\nGO\n"));
        }
        std::fs::write(&cale, text).unwrap();
        s.conectare.kit = true;
        s.alege_script(&cale);
        let r = comparata(&s);
        s.primeste_compararea(r);
        let b = s.banda_script(gmotion_core::Limba::Romana);
        assert_eq!(b.len(), 6, "{b:?}");
        // intai ce ar cadea: 1 CREATE + 8 INSERT pe tabele lipsa, apoi cele 8
        // tabele; 17 in total, se vad 5 si restul numarat
        assert!(
            b[..5].iter().all(|(t, f)| *f == 1 && t.starts_with("! ")),
            "{b:?}"
        );
        assert_eq!(b[5].0, "... si inca 12");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn scriptul_lipit_ajunge_ca_un_fisier_ales() {
        let (mut s, d) = stare("kit-lipit");
        s.lipeste_script("DROP PROC dbo.p\nGO\n", &d.join("lipite"));
        let a = s.kit_amprenta.clone().unwrap().unwrap();
        assert_eq!(a.obiecte.len(), 1);
        assert!(a.nume.starts_with("lipit_") && a.nume.ends_with(".sql"));
        let cale = s.conectare.script.clone().unwrap();
        assert!(std::path::Path::new(&cale).starts_with(d.join("lipite")));
        // un folder in care nu se poate scrie: eroarea ajunge in ecran
        let fisier = d.join("ocupat");
        std::fs::write(&fisier, "x").unwrap();
        s.lipeste_script("SELECT 1", &fisier);
        assert!(s.kit_amprenta.as_ref().unwrap().is_err());
        assert!(s.conectare.script.is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn folderul_ales_e_folosit_la_deploy() {
        let (mut s, d) = stare("folder-ales");
        s.referinta = "Ref".into();
        assert!(!s.director_deploy_curent().starts_with(&d));
        s.folder_deploy = Some(d.clone());
        assert!(s.director_deploy_curent().starts_with(&d));
        assert!(s.director_scris().is_none(), "nimic scris inca");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn fara_plan_deschis_nu_se_scrie_si_nu_se_marcheaza_nimic() {
        let (mut s, d) = stare("deploy");
        let r = comparata(&s);
        s.primeste_compararea(r);
        assert!(!s.scrie_deploy(&d.join("out")));
        assert!(!d.join("out").exists());
        s.porneste_garda();
        assert!(s.garda.is_some(), "garda porneste si fara plan");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn configurarea_stricata_nu_se_suprascrie() {
        let d = director("configurare");
        let cale = d.join("configurare.json");
        assert_eq!(
            citeste_configurarea(Some(&cale)).tema,
            gmotion_platforma::Configurare::default().tema
        );
        gmotion_platforma::Configurare::default()
            .scrie(&cale)
            .unwrap();
        salveaza_in_configurare(&cale, "tema", |c| c.tema = "luminos".into());
        assert_eq!(citeste_configurarea(Some(&cale)).tema, "luminos");
        std::fs::write(&cale, "{ stricat").unwrap();
        salveaza_in_configurare(&cale, "tema", |c| c.tema = "intunecat".into());
        assert_eq!(std::fs::read_to_string(&cale).unwrap(), "{ stricat");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn deconectarea_goleste_bazele_si_after_urmeaza_cu_aceeasi_conexiune() {
        let (mut s, d) = stare("deconecteaza");
        // pe un server, nu pe instantaneu: acolo „Aceeasi conexiune" n-are rost
        s.conectare.instantaneu = None;
        s.conectare.sursa.baze = vec!["Client".into(), "Ref".into()];
        s.conectare.sursa.stare = StareConexiune::Conectat("conectat".into());
        s.conectare.pune_aceeasi_conexiune(true);
        assert_eq!(s.conectare.baza.baze.len(), 2);
        s.deconecteaza_partea(true);
        assert!(s.conectare.sursa.baze.is_empty() && s.conectare.baza.baze.is_empty());
        assert_eq!(s.conectare.baza.stare, StareConexiune::Neincercat);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn bazele_cerute_vin_de_pe_fir_la_bataia_ceasului() {
        let (mut s, d) = stare("baze");
        s.cere_bazele(true);
        assert!(s.baze_cerute.is_some());
        assert_eq!(s.conectare.sursa.stare, StareConexiune::SeConecteaza);
        let mut gata = false;
        for _ in 0..500 {
            if s.verifica_lucrarile() {
                gata = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(gata && s.baze_cerute.is_none());
        assert_eq!(s.conectare.sursa.baze, ["Client", "Ref"]);
        // fara server si fara instantaneu: se spune ce lipseste, nimic pe fir
        let sesiuni =
            gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).unwrap();
        let mut goala = Stare::noua(Conectare::noua(), sesiuni);
        goala.cere_bazele(true);
        assert!(goala.baze_cerute.is_none());
        assert!(matches!(
            goala.conectare.sursa.stare,
            StareConexiune::Eroare(_)
        ));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn previzualizarea_bifeaza_toate_bazele_si_compara() {
        let (mut s, d) = stare("previzualizare");
        s.conectare.sursa.baza.clear();
        s.conectare.baza.baza.clear();
        s.porneste_previzualizarea();
        assert_eq!(s.conectare.sursa.baza, "Client", "prima baza e referinta");
        assert!(s.rulare.is_some());
        asteapta(&mut s);
        assert!(s.app.is_some());
        std::fs::remove_dir_all(&d).ok();
    }

    /// F-A12: o comparare esuata se spune langa buton, nu pe martor.
    #[test]
    fn prima_comparare_esuata_se_spune_langa_buton() {
        let (mut s, d) = stare("esuata");
        s.conectare.baza.baza = "NuExista".into();
        s.compara();
        asteapta(&mut s);
        assert!(s.app.is_none());
        let e = s.conectare.eroare_comparare.clone().expect("eroarea");
        assert!(e.contains("NuExista"), "{e}");
        assert!(
            !matches!(s.conectare.sursa.stare, StareConexiune::Eroare(_)),
            "martorul n-are nicio vina"
        );
        // o comparare noua sterge eroarea veche
        s.conectare.baza.baza = "Client".into();
        s.compara();
        assert!(s.conectare.eroare_comparare.is_none());
        asteapta(&mut s);
        assert!(s.app.is_some());
        std::fs::remove_dir_all(&d).ok();
    }

    /// F-A8: o recomparare esuata se spune pe lista, iar lista ramane.
    #[test]
    fn recompararea_esuata_lasa_lista_si_spune_pe_ea() {
        let (mut s, d) = stare("recomparare-esuata");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.app.as_mut().unwrap().comanda(Comanda::ComutaInPlan);
        s.conectare.baza.baza = "NuExista".into();
        s.compara();
        asteapta(&mut s);
        assert!(s.conectare.eroare_comparare.is_none());
        let bara = s.text_bara_lista(gmotion_core::Limba::Romana);
        assert!(bara.starts_with("Recompararea a esuat"), "{bara}");
        assert_eq!(
            s.app.as_ref().unwrap().lista().in_plan().len(),
            1,
            "lista veche"
        );
        // dupa o recomparare reusita, mesajul pleaca, iar planul ramane
        s.conectare.baza.baza = "Client".into();
        s.compara();
        asteapta(&mut s);
        assert!(s.mesaj_lista.is_empty());
        assert_eq!(s.app.as_ref().unwrap().lista().in_plan().len(), 1);
        std::fs::remove_dir_all(&d).ok();
    }

    /// Etapa 25: recompararea isi arata progresul pe lista, iar Anuleaza o
    /// opreste si lasa lista veche.
    #[test]
    fn recompararea_are_progres_pe_lista_si_se_poate_anula() {
        let (mut s, d) = stare("progres-recomparare");
        s.compara();
        assert!(
            s.progres_recomparare(gmotion_core::Limba::Romana).is_none(),
            "prima comparare se vede pe conectare"
        );
        asteapta(&mut s);
        assert!(s.progres_recomparare(gmotion_core::Limba::Romana).is_none());
        s.compara();
        let (text, fractie) = s
            .progres_recomparare(gmotion_core::Limba::Romana)
            .expect("ruleaza");
        assert!(!text.is_empty() && (0.0..=1.0).contains(&fractie), "{text}");
        s.anuleaza();
        assert!(s
            .progres_recomparare(gmotion_core::Limba::Romana)
            .unwrap()
            .0
            .starts_with("se opreste"));
        asteapta(&mut s);
        assert!(s.app.is_some(), "lista ramane, oricum s-ar fi terminat");
        assert!(s.progres_recomparare(gmotion_core::Limba::Romana).is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    /// F-A15: o sesiune care nu se citeste nu se suprascrie tacut.
    #[test]
    fn sesiunea_stricata_se_pune_deoparte_si_se_spune() {
        let (mut s, d) = stare("corupta");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.salveaza(None);
        let fisier = std::fs::read_dir(d.join("sesiuni"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        std::fs::write(&fisier, b"stricat").unwrap();
        s.deconecteaza();
        s.compara();
        asteapta(&mut s);
        let bara = s.text_bara_lista(gmotion_core::Limba::Romana);
        assert!(
            bara.contains("nu s-a putut citi") && bara.contains(".corupt"),
            "{bara}"
        );
        // numele are un marcaj de timp: o a doua sesiune ilizibila nu o
        // inlocuieste pe prima (`<nume>.corupt-<marcaj>.dat.bak`)
        let puse_deoparte: Vec<std::path::PathBuf> = std::fs::read_dir(d.join("sesiuni"))
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.to_string_lossy().contains(".corupt-"))
            .collect();
        assert_eq!(puse_deoparte.len(), 1, "{puse_deoparte:?}");
        assert_eq!(std::fs::read(&puse_deoparte[0]).unwrap(), b"stricat");
        assert!(!fisier.exists(), "sesiunea ilizibila a fost mutata");
        std::fs::remove_dir_all(&d).ok();
    }

    /// K-DEPLOY-10 (auditul Kamikaze): o sub-cheie de sesiune care nu se
    /// citeste (alta versiune, editare de mana) devenea stare goala in
    /// fereastra: textele finale disparea fara mesaj, deploy-ul scria codul
    /// referintei, iar prima salvare stergea cheia de pe disc.
    #[test]
    fn sub_cheia_ilizibila_se_pune_deoparte_nu_se_sterge() {
        let (mut s, d) = stare("sub-cheie");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.salveaza(None);
        let (server, referinta) = (s.server.clone(), s.referinta.clone());
        let strica = |s: &Stare| {
            let mut sesiune = s.sesiuni.incarca(&server, &referinta).unwrap().unwrap();
            sesiune
                .date
                .insert("editari".to_string(), serde_json::json!("stricat"));
            s.sesiuni.salveaza(&sesiune).unwrap();
        };
        let puse_deoparte = || {
            std::fs::read_dir(d.join("sesiuni"))
                .unwrap()
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.to_string_lossy().contains(".corupt-"))
                .count()
        };

        // la salvare, cu fereastra deschisa: cheia stricata nu dispare tacut
        strica(&s);
        s.salveaza(None);
        assert_eq!(puse_deoparte(), 1, "copia sesiunii cu cheia ilizibila");

        // la incarcare: se spune pe lista, iar sesiunea se pune deoparte
        strica(&s);
        s.deconecteaza();
        s.compara();
        asteapta(&mut s);
        let bara = s.text_bara_lista(gmotion_core::Limba::Romana);
        assert!(
            bara.contains("nu s-a putut citi") && bara.contains(".corupt"),
            "{bara}"
        );
        assert_eq!(puse_deoparte(), 2);
        std::fs::remove_dir_all(&d).ok();
    }

    /// A-5 din auditul 2026-11-23: fereastra inlocuia in sesiune tot ce
    /// scrisese `gmotion` din linia de comanda intre timp. Acum se uneste in
    /// trei cai: ce a schimbat fereastra castiga, restul vine de pe disc.
    ///
    /// A-6: `salvata` nu era scrisa niciodata de fereastra, deci „Compararile
    /// salvate" arata data goala si sorta gresit.
    #[test]
    fn salvarea_nu_calca_peste_ce_a_scris_cli_si_pune_data() {
        let (mut s, d) = stare("unire-cli");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.salveaza(None);

        // `gmotion` marcheaza intre timp un obiect ca deployat, in sesiune
        let (server, referinta) = (s.server.clone(), s.referinta.clone());
        let mut sesiune = s
            .sesiuni
            .incarca(&server, &referinta)
            .expect("sesiunea se citeste")
            .expect("exista");
        let mut din_cli = modul::Revizuire::din_sesiune(&sesiune);
        let rand = s
            .app
            .as_ref()
            .expect("aplicatie")
            .randuri_vizibile()
            .first()
            .cloned()
            .expect("cel putin un rand");
        din_cli.marcheaza_deployat(&rand);
        din_cli.in_sesiune(&mut sesiune);
        s.sesiuni.salveaza(&sesiune).expect("scrisa");

        // fereastra autosalveaza: marcajul din cli trebuie sa supravietuiasca
        s.salveaza(None);
        let dupa = s
            .sesiuni
            .incarca(&server, &referinta)
            .expect("se citeste")
            .expect("exista");
        assert!(
            modul::Revizuire::din_sesiune(&dupa).a_fost_deployat(&rand),
            "marcajul scris de cli s-a pierdut la autosalvare"
        );
        assert!(!dupa.salvata.is_empty(), "campul `salvata` nu a fost scris");
        assert!(s.salvat_la.ends_with(" UTC"), "{}", s.salvat_la);
        std::fs::remove_dir_all(&d).ok();
    }

    /// F-A16: dupa deconectare nu ramane nimic de la conexiunea veche.
    #[test]
    fn deconectarea_goleste_mesajele() {
        let (mut s, d) = stare("goleste");
        let r = comparata(&s);
        s.primeste_compararea(r);
        s.salveaza(None);
        s.mesaj_lista = "ceva".into();
        s.conectare.eroare_comparare = Some("veche".into());
        s.deconecteaza();
        assert!(s.salvat_la.is_empty() && s.mesaj_lista.is_empty());
        assert!(s.conectare.eroare_comparare.is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    /// Etapa 26: verificarea pe server, pe un instantaneu, se termina cu
    /// refuzul lui (GM-DB-012) aratat in editor; alt obiect nu-l mosteneste.
    #[test]
    fn verificarea_pe_server_pe_instantaneu_spune_ca_nu_se_poate() {
        let (mut s, d) = stare("verificare");
        let r = comparata(&s);
        s.primeste_compararea(r);
        let app = s.app.as_mut().unwrap();
        app.comanda(Comanda::Selecteaza(0));
        app.comanda(Comanda::Deschide);
        assert!(s.text_verificare(gmotion_core::Limba::Romana).is_none());
        s.verifica_pe_server();
        let (t, _) = s
            .text_verificare(gmotion_core::Limba::Romana)
            .expect("in curs");
        assert!(t.starts_with("Se verifica"), "{t}");
        for _ in 0..500 {
            if s.verifica_lucrarile() && s.verificare.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let (t, bine) = s
            .text_verificare(gmotion_core::Limba::Romana)
            .expect("raspuns");
        assert!(!bine && t.contains("GM-DB-012"), "{t}");
        s.app.as_mut().unwrap().comanda(Comanda::Selecteaza(1));
        assert!(
            s.text_verificare(gmotion_core::Limba::Romana).is_none(),
            "raspunsul era pentru alt obiect"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn caile_de_iesire_poarta_referinta_curatata() {
        let c = cale_csv("Ref/1");
        let nume = c.file_name().unwrap().to_string_lossy();
        assert!(
            nume.starts_with("Ref_1_") && nume.ends_with(".csv"),
            "{nume}"
        );
        let d = director_deploy("Ref 1");
        let ales = director_deploy_in(Some(std::path::Path::new("/x/y")), "Ref 1");
        assert!(ales.starts_with("/x/y"), "{}", ales.display());
        assert!(ales
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Ref_1_"));
        assert!(d
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Ref_1_"));
    }
}
