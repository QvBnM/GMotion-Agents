//! De unde vin obiectele: ce alege utilizatorul in ecranul de conectare se
//! transforma aici in surse adevarate si intr-o comparare.
//!
//! **Se strica astfel:** parola ajunge intr-un mesaj de eroare sau intr-o
//! sesiune salvata, sau ecranul spune „conectat" cand nu e. De-aia construirea
//! sursei sta intr-un singur loc, si ce se arata vine din ce chiar s-a
//! intamplat (bazele citite), nu din ce s-a cerut.

use gmotion_core::Limba;
use gmotion_db::{Autentificare, Certificat, SursaFixture, SursaObiecte, SursaSqlServer, Tinta};
use gmotion_fereastra::model_conectare::{Conectare, Parte, StareConexiune, TextConexiune};
use gmotion_modul_diff_obiecte as modul;

/// Deschide sursa unei parti, dupa ce s-a ales din ecran.
///
/// Parola se ia din `Acreditari` chiar aici si nu mai iese: nici in jurnal,
/// nici in starea afisata.
///
/// E singurul loc din crate unde parola iese din `Acreditari`; nici in
/// sesiuni, nici in mesajele de eroare
/// (`parola_nu_apare_in_eroarea_de_conectare`).
pub fn deschide(c: &Conectare, p: &Parte) -> Result<Box<dyn SursaObiecte>, String> {
    if let Some(cale) = &c.instantaneu {
        return SursaFixture::din_fisier(cale)
            .map(|s| Box::new(s) as Box<dyn SursaObiecte>)
            .map_err(|e| e.to_string());
    }
    let auth = if p.auth_windows {
        Autentificare::Integrata
    } else {
        Autentificare::Sql {
            utilizator: p.acreditari.utilizator.clone(),
            parola: p.acreditari.parola().to_string(),
        }
    };
    let (server, port) = imparte_portul(&p.server);
    SursaSqlServer::nou(
        Tinta {
            server,
            port,
            certificat: certificat(c),
        },
        auth,
    )
    .map(|s| Box::new(cu_timeout(c, s)) as Box<dyn SursaObiecte>)
    .map_err(|e| e.to_string())
}

/// Setarile din configurare care ating conexiunea: `timeout_conectare_s`
/// (F-B5) si `paralelism_citire` (K-VIT-DATE-2).
fn cu_timeout(c: &Conectare, s: SursaSqlServer) -> SursaSqlServer {
    let s = match c.timeout_conectare_s {
        Some(n) => s.cu_timeout_conectare(std::time::Duration::from_secs(n)),
        None => s,
    };
    match c.paralelism_citire {
        Some(n) if n > 0 => s.cu_paralelism(n),
        _ => s,
    }
}

/// Ce alege ecranul ajunge in conexiune. Pana la 2026-11-18 aici era mereu
/// `Nevalidat`, desi ecranul putea spune „se verifica".
fn certificat(c: &Conectare) -> Certificat {
    if c.verifica_certificatul {
        Certificat::Sistem
    } else {
        Certificat::Nevalidat
    }
}

/// `srv.domeniu.local,1433` -> (`srv.domeniu.local`, 1433). Forma cu virgula e
/// cea pe care o scrie lumea (si cea din macheta), nu una inventata aici.
fn imparte_portul(server: &str) -> (String, Option<u16>) {
    match server.rsplit_once(',') {
        Some((s, p)) => match p.trim().parse::<u16>() {
            Ok(port) => (s.trim().to_string(), Some(port)),
            Err(_) => (server.trim().to_string(), None),
        },
        None => (server.trim().to_string(), None),
    }
}

/// Citeste bazele unei parti si intoarce starea de afisat.
///
/// Nu spune „conectat" decat daca chiar a citit ceva: asta e singurul lucru
/// care dovedeste conexiunea.
pub fn citeste_bazele(c: &Conectare, p: &Parte) -> (Vec<String>, StareConexiune) {
    let mut sursa = match deschide(c, p) {
        Ok(s) => s,
        Err(e) => return (Vec::new(), StareConexiune::Eroare(e)),
    };
    match sursa.baze() {
        Ok(baze) => {
            // in ambele limbi: comutatorul de limba o schimba si dupa
            // conectare (K-UI-16)
            let stare = StareConexiune::Conectat(TextConexiune::din(|l| {
                format!(
                    "{} · {}",
                    l.alege("conectat", "connected"),
                    l.numar(baze.len(), ("baza", "baze"), ("database", "databases"))
                )
            }));
            (baze, stare)
        }
        Err(e) => (Vec::new(), StareConexiune::Eroare(e.to_string())),
    }
}

/// Un `.json` e propus doar daca incepe ca un instantaneu: obiect cu cheia
/// `versiune` la inceput. Altfel apareau si `*.asteptari.json` (liste) sau
/// configurarea, iar alegerea lor dadea GM-DB-007 (Mihai, 2026-11-19).
fn pare_instantaneu(cale: &std::path::Path) -> bool {
    use std::io::Read;
    let mut inceput = [0u8; 512];
    let n = std::fs::File::open(cale)
        .and_then(|mut f| f.read(&mut inceput))
        .unwrap_or(0);
    let t = String::from_utf8_lossy(&inceput[..n]);
    let t = t.trim_start_matches('\u{feff}').trim_start();
    t.starts_with('{') && t.contains("\"versiune\"")
}

/// Instantaneele gasite pe disc, pentru „Deschide un instantaneu": in
/// directorul de date al aplicatiei, langa binar, in directorul curent si in
/// `referinta/instantanee` (in dezvoltare). Fara dialog nativ, deci fara o
/// dependinta noua — vezi `JURNAL.md`.
///
/// Se intorc doar fisiere `.json` care chiar exista, fara duplicate, cele mai
/// noi intai: cine tocmai a facut un instantaneu il gaseste primul.
pub fn instantanee_gasite() -> Vec<std::path::PathBuf> {
    let mut locuri: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(d) = gmotion_platforma::cai::director_date() {
        locuri.push(d.join("instantanee"));
        locuri.push(d);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            locuri.push(d.to_path_buf());
        }
    }
    if let Ok(d) = std::env::current_dir() {
        locuri.push(d.clone());
        // in dezvoltare, instantaneele stau in `referinta/instantanee`, iar
        // comenzile se dau din radacina sau din `rust/<crate>`
        for sus in ["", "../", "../../", "../../../"] {
            locuri.push(d.join(format!("{sus}referinta/instantanee")));
        }
    }

    let mut gasite: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
    for loc in locuri {
        let Ok(intrari) = std::fs::read_dir(&loc) else {
            continue;
        };
        for e in intrari.flatten() {
            let cale = e.path();
            if !cale.is_file()
                || cale.extension().is_none_or(|x| x != "json")
                || !pare_instantaneu(&cale)
            {
                continue;
            }
            let cale = cale.canonicalize().map(fara_prefix_extins).unwrap_or(cale);
            if gasite.iter().any(|(_, c)| *c == cale) {
                continue;
            }
            let cand = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            gasite.push((cand, cale));
        }
    }
    gasite.sort_by_key(|g| std::cmp::Reverse(g.0));
    gasite.into_iter().map(|(_, c)| c).take(40).collect()
}

/// Pe Windows, `canonicalize` intoarce `\\?\C:\...`: se vedea asa in
/// lista de instantanee si in jurnal. Prefixul se scoate; o cale de retea
/// (`\\?\UNC\srv\x`) redevine `\\srv\x`.
fn fara_prefix_extins(cale: std::path::PathBuf) -> std::path::PathBuf {
    let s = cale.to_string_lossy();
    let curata = if let Some(r) = s.strip_prefix(r"\\?\UNC\") {
        Some(format!(r"\\{r}"))
    } else {
        s.strip_prefix(r"\\?\").map(str::to_string)
    };
    curata.map_or(cale, std::path::PathBuf::from)
}

/// Verifica o conexiune si intoarce ce a raspuns serverul: editia, sistemul,
/// de cat timp merge si cate baze are. Pe instantaneu nu exista server, deci
/// se spune de unde s-au luat obiectele.
///
/// Nu arunca parola in mesaj, ca peste tot aici.
pub fn testeaza(c: &Conectare, p: &Parte) -> Result<String, String> {
    testeaza_in_ambele(c, p).map(|t| t.in_limba(c.limba).to_string())
}

/// `testeaza`, cu raspunsul in ambele limbi: starea „conectat" il tine asa,
/// ca limba schimbata dupa conectare sa se vada si pe el (K-UI-16). Erorile
/// raman in limba de la apel.
pub fn testeaza_in_ambele(c: &Conectare, p: &Parte) -> Result<TextConexiune, String> {
    if let Some(cale) = &c.instantaneu {
        let mut s = SursaFixture::din_fisier(cale).map_err(|e| e.to_string())?;
        let baze = s.baze().map_err(|e| e.to_string())?;
        // nu `descriere()`: aceea e pentru jurnal, in romana (K-UI-11)
        let identitate = s.identitate();
        let server = identitate
            .strip_prefix("instantaneu ")
            .unwrap_or(&identitate);
        return Ok(TextConexiune::din(|l| {
            format!(
                "{} · {cale} (server {server}) · {}",
                l.alege("instantaneu", "snapshot"),
                l.numar(baze.len(), ("baza", "baze"), ("database", "databases"))
            )
        }));
    }
    if let Some(ce) = p.ce_lipseste() {
        return Err(gmotion_fereastra::model_conectare::completeaza(ce, c.limba));
    }
    let (server, port) = imparte_portul(&p.server);
    let auth = if p.auth_windows {
        Autentificare::Integrata
    } else {
        Autentificare::Sql {
            utilizator: p.acreditari.utilizator.clone(),
            parola: p.acreditari.parola().to_string(),
        }
    };
    let mut s = SursaSqlServer::nou(
        Tinta {
            server,
            port,
            certificat: certificat(c),
        },
        auth,
    )
    .map(|s| cu_timeout(c, s))
    .map_err(|e| e.to_string())?;
    // `master` exista pe orice server si nu cere drepturi pe bazele
    // utilizatorului: altfel „Testeaza" ar cadea acolo unde conectarea merge
    let info = s.verifica("master").map_err(|e| e.to_string())?;
    Ok(TextConexiune::din(|l| descrie_serverul(&info, l)))
}

/// Sursa compararii asa cum se scrie in bara listei, in limba ferestrei.
/// Identitatea unui instantaneu („instantaneu SRV") e si cheia sesiunii,
/// deci nu se schimba; doar cuvantul din fata se traduce la afisare
/// (K-UI-11).
pub fn sursa_afisata(sursa: &str, l: Limba) -> String {
    match sursa.strip_prefix("instantaneu ") {
        Some(rest) => format!("{} {rest}", l.alege("instantaneu", "snapshot")),
        None => sursa.to_string(),
    }
}

/// Propozitia din ecran, din ce a raspuns serverul.
fn descrie_serverul(i: &gmotion_db::InfoServer, l: Limba) -> String {
    let mut parti = vec![i.editie.clone(), i.sistem.clone()];
    if let Some(s) = i.pornit_de_secunde {
        parti.push(format!(
            "{} {}",
            l.alege("pornit de", "up for"),
            durata_scurta(s, l)
        ));
    }
    if let Some(n) = i.nr_baze {
        parti.push(l.numar(
            usize::try_from(n).unwrap_or(0),
            ("baza", "baze"),
            ("database", "databases"),
        ));
    }
    parti.retain(|p| !p.trim().is_empty());
    parti.join(" · ")
}

/// „3 zile", „5 ore", „12 minute": destul pentru ecran, fara dependinte.
/// Singularul si pluralul se scriu amandoua — „1 zile" se vede.
fn durata_scurta(secunde: i64, l: Limba) -> String {
    let s = secunde.max(0);
    let (n, ro, en) = match s {
        0..=119 => (s, ("secunda", "secunde"), ("second", "seconds")),
        120..=7199 => (s / 60, ("minut", "minute"), ("minute", "minutes")),
        7200..=86_399 => (s / 3600, ("ora", "ore"), ("hour", "hours")),
        _ => (s / 86_400, ("zi", "zile"), ("day", "days")),
    };
    l.numar(usize::try_from(n).unwrap_or(0), ro, en)
}

/// Textul unui fisier `.sql` adus in panoul de comparare offline. Citirea e
/// a lui `db` (`citeste_text`, aceeasi regula ca la instantaneu), ca `cli`
/// sa citeasca acelasi fisier la fel; aici ramane doar mesajul pentru om.
/// Primeste si UTF-16 cu BOM (`fisierul_sql_se_citeste_si_in_utf16`).
pub fn citeste_sql(cale: &std::path::Path, l: Limba) -> Result<String, String> {
    let text = gmotion_db::citeste_text(cale).map_err(|e| {
        let ce = match e {
            gmotion_db::Eroare::FisierNuEText { .. } => l.alege(
                "fisierul nu e text (nici UTF-8, nici UTF-16)",
                "the file is not text (neither UTF-8 nor UTF-16)",
            ),
            _ => l.alege("fisierul nu se citeste", "the file cannot be read"),
        };
        format!("[{}] {ce}", e.cod())
    })?;
    if text.trim().is_empty() {
        return Err(format!(
            "[GM-DB-015] {}",
            l.alege("fisierul e gol", "the file is empty")
        ));
    }
    Ok(text)
}

/// Obiectele unui instantaneu, pregatite pentru alegerea dintr-un panou de
/// comparare offline: `linii` e ce se vede („BAZA · dbo.p"), `texte` e
/// definitia fiecaruia, pe acelasi indice.
///
/// **Se strica astfel:** cele doua liste se desincronizeaza si omul alege un
/// rand, dar in panou intra alt obiect. De aia stau intr-un singur tip, si
/// se construiesc intr-un singur loc.
#[derive(Debug)]
pub struct ObiecteInstantaneu {
    pub linii: Vec<String>,
    pub texte: Vec<String>,
}

impl ObiecteInstantaneu {
    pub fn text(&self, i: usize) -> Option<&str> {
        self.texte.get(i).map(|x| x.as_str())
    }
}

/// Ce obiecte are instantaneul din `cale`. Mesajul de eroare e pentru om,
/// deci in limba lui.
pub fn obiecte_din_instantaneu(
    cale: &std::path::Path,
    l: Limba,
) -> Result<ObiecteInstantaneu, String> {
    let sursa = gmotion_db::SursaFixture::din_fisier(cale).map_err(|e| {
        format!(
            "[{}] {}",
            e.cod(),
            l.alege("instantaneul nu se citeste", "the snapshot cannot be read")
        )
    })?;
    let toate = sursa.toate_obiectele();
    if toate.is_empty() {
        return Err(format!(
            "[GM-DB-007] {}",
            l.alege(
                "instantaneul nu are niciun obiect cu cod",
                "the snapshot has no object with code",
            )
        ));
    }
    Ok(ObiecteInstantaneu {
        linii: toate
            .iter()
            .map(|(baza, id, _)| format!("{baza} · {id}"))
            .collect(),
        texte: toate.into_iter().map(|(_, _, def)| def).collect(),
    })
}

/// Ce se intampla cu un fisier tras cu mouse-ul peste fereastra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FisierTras {
    /// text intr-unul din panourile de comparare offline (`true` = After)
    Text(bool),
    /// instantaneu din care se alege un obiect pentru un panou
    ObiectDinInstantaneu(bool),
    /// instantaneu intreg, pe drumul obisnuit (panoul nu e deschis)
    Instantaneu,
    Nimic,
}

/// Unde cade un fisier tras peste fereastra: in panoul Before sau After daca
/// panoul de comparare offline e deschis (dupa jumatatea in care e cursorul),
/// altfel pe drumul obisnuit al instantaneului.
///
/// **Se strica astfel:** fisierul ajunge in panoul in care omul nu se uita.
/// De aia partea se alege dupa cursor, nu dupa „ultimul panou atins".
/// Un `.sql` tras cu panoul inchis **deschide** panoul, in Before: altfel
/// tragerea n-ar face nimic si ar parea stricata.
pub fn fisier_tras(cale: &std::path::Path, panou_deschis: bool, x: f32, latime: f32) -> FisierTras {
    let json = cale
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));
    let after = latime > 0.0 && x > latime / 2.0;
    match (json, panou_deschis) {
        (true, true) => FisierTras::ObiectDinInstantaneu(after),
        (true, false) => FisierTras::Instantaneu,
        (false, true) => FisierTras::Text(after),
        (false, false) => FisierTras::Text(false),
    }
}

/// Rezultatul unei comparari pornite din ecranul de conectare.
pub struct Comparata {
    pub randuri: Vec<modul::Rand>,
    pub sursa: modul::Baza,
    /// Bazele comparate, in ordinea bifata. Una singura e cazul obisnuit.
    pub tinte: Vec<(String, modul::Baza)>,
    pub server: String,
    /// Baza de referinta **cu care a rulat**, nu ce scrie in formular acum.
    ///
    /// Compararea ruleaza pe alt fir, iar formularul primea tastatura cat
    /// rula: o tasta in campul bazei si rezultatul se incarca sub referinta
    /// "", sesiunea se salveaza sub cheia "", directorul de deploy devine
    /// „_<data>" (F-A3 din auditul QA).
    pub referinta: String,
    /// Legaturile dintre obiecte, calculate pe firul compararii; `None` =
    /// le calculeaza `Aplicatie` (offline: un singur obiect).
    pub dependente: Option<DependenteCalculate>,
    /// Analiza scriptului, cand After e un script (Kit): ce nu intra in
    /// compararea pe text (tabele, date, drepturi, comenzi care ar cadea)
    /// ajunge din ea in banda listei.
    pub script: Option<modul::AnalizaScript>,
}

/// Legaturile dintre obiecte („Folosit de", impactul), pe fiecare baza
/// comparata si pe martor. Pe 12.000 de obiecte costa ~0,5 s (mai mult pe
/// o masina mai inceata): calculate pe firul ferestrei, o inghetau la
/// deschiderea listei (Mihai, 2026-11-25). Se calculeaza pe firul compararii.
pub struct DependenteCalculate {
    pub tinte: std::collections::BTreeMap<String, modul::Dependente>,
    pub martor: modul::Dependente,
}

impl DependenteCalculate {
    pub fn calculeaza(sursa: &modul::Baza, tinte: &[(String, modul::Baza)]) -> Self {
        DependenteCalculate {
            tinte: tinte
                .iter()
                .map(|(n, b)| (n.clone(), modul::impact::dependente(b)))
                .collect(),
            martor: modul::impact::dependente(sursa),
        }
    }
}

impl Comparata {
    /// Prima tinta: ecranele care arata o singura baza (antetul, deploy-ul
    /// pe o baza) au nevoie de un nume de aratat.
    pub fn prima_tinta(&self) -> &str {
        self.tinte.first().map_or("", |(n, _)| n.as_str())
    }
}

/// Obiectele citite de pe server (sau din instantaneu), **fara comparare**.
///
/// Garda de deploy are nevoie doar de atat: obiectele recitite, ca sa le
/// compare amprentele cu cele din plan. Pana la auditul QA chema `compara`,
/// adica refacea toata compararea doar ca sa reciteasca — minute, pe o baza
/// mare (P4).
pub struct Citit {
    pub sursa: modul::Baza,
    pub tinte: Vec<(String, modul::Baza)>,
    pub server: String,
    pub referinta: String,
}

/// Citeste sursa si fiecare baza bifata. `progres` primeste pasii pe rand
/// (ce baza se citeste, a cata din cate) si intoarce `false` daca
/// utilizatorul a apasat „Anuleaza".
pub fn citeste(c: &Conectare, mut progres: impl FnMut(Pas) -> bool) -> Result<Citit, String> {
    let baze = c.baza.baze_alese();
    if baze.is_empty() {
        return Err(c
            .limba
            .alege("nicio baza de comparat", "no database to compare")
            .to_string());
    }
    let mut sursa_db = deschide(c, &c.sursa)?;
    // identitatea, nu descrierea: intra in cheia sesiunii si in antet, deci
    // trebuie sa insemne „acelasi server" si maine, fara felul autentificarii
    let server = sursa_db.identitate();
    if !progres(Pas {
        baza: c.sursa.baza.clone(),
        facut: 0,
        din: baze.len() + 1,
    }) {
        return Err(ANULAT.to_string());
    }
    let obiecte_sursa = sursa_db.obiecte(&c.sursa.baza).map_err(|e| e.to_string())?;
    let sursa = modul::pregateste(&obiecte_sursa);

    // Bazele bifate, pe conexiuni paralele: `obiecte_multe` le ia cate
    // `paralelism_citire` deodata. Pana la 2026-12-17 fereastra deschidea o
    // conexiune noua pe baza, in bucla — pe VPN, zeci de secunde in plus fata
    // de `gmotion compara`, care foloseste de mult acelasi drum
    // (K-VIT-DATE-2). Pe instantaneu toate bazele vin din acelasi fisier,
    // deci se citesc din sursa deja deschisa, una cate una, ca inainte.
    let total = baze.len() + 1;
    let mut raporteaza = |i: usize, _n: usize, baza: &str| {
        baza.is_empty()
            || progres(Pas {
                baza: baza.to_string(),
                facut: i + 1,
                din: total,
            })
    };
    let citite = if c.instantaneu.is_some() {
        sursa_db.obiecte_multe(&baze, &mut raporteaza)
    } else {
        deschide(c, &c.baza)?.obiecte_multe(&baze, &mut raporteaza)
    }
    .map_err(|e| e.to_string())?;
    // oprita la „Anuleaza": vin mai putine baze decat s-au cerut. Citirile deja
    // pornite se duc pana la capat (o citire rupta la jumatate ar lasa
    // conexiunea nesigura), dar nu se compara nimic.
    if citite.len() < baze.len() {
        return Err(ANULAT.to_string());
    }
    let tinte: Vec<(String, modul::Baza)> = citite
        .iter()
        .map(|(nume, obiecte)| (nume.clone(), modul::pregateste(obiecte)))
        .collect();

    Ok(Citit {
        sursa,
        tinte,
        server,
        referinta: c.sursa.baza.clone(),
    })
}

/// Citeste si compara. Vezi [`citeste`] pentru partea de citire.
pub fn compara_cu(
    c: &Conectare,
    progres: impl FnMut(Pas) -> bool,
    continua: impl FnMut() -> bool,
) -> Result<Comparata, String> {
    let mut progres = progres;
    if c.kit {
        return compara_script(c, progres, continua);
    }
    let x = citeste(c, &mut progres)?;
    // ultima etapa: compararea propriu-zisa (dupa citiri), ca progresul sa
    // spuna si ea cat a durat
    let din = x.tinte.len() + 1;
    if !progres(Pas {
        baza: String::new(),
        facut: din,
        din,
    }) {
        return Err(ANULAT.to_string());
    }
    // „Anuleaza" opreste si compararea, nu doar citirea: altfel firul ardea
    // CPU pana la capat (P8)
    let comparare = modul::compara_cu_oprire(&x.referinta, &x.sursa, &x.tinte, |_| {}, continua)
        .ok_or_else(|| ANULAT.to_string())?;
    // tot pe firul asta, nu pe al ferestrei
    let dependente = Some(DependenteCalculate::calculeaza(&x.sursa, &x.tinte));
    Ok(Comparata {
        randuri: comparare.randuri,
        sursa: x.sursa,
        tinte: x.tinte,
        server: x.server,
        referinta: x.referinta,
        dependente,
        script: None,
    })
}

/// „Kit SQL pe baza" (etapa 36): Before = baza aleasa pe conexiunea Before,
/// After = scriptul de deploy. Scriptul se citeste de pe disc acum (deci si
/// la Recompara), se analizeaza cu `analizeaza_script`, iar compararea e
/// acelasi `compara` ca a unei liste obisnuite, pe bazele pregatite de
/// analiza: doar obiectele din script.
///
/// **Se strica astfel:** sesiunea salvata a Kit-ului ar inlocui-o pe a
/// compararii obisnuite a aceleiasi baze (aceeasi cheie server + referinta),
/// si revizuirea de acolo s-ar pierde. De-aia `server` poarta si numele
/// scriptului.
fn compara_script(
    c: &Conectare,
    mut progres: impl FnMut(Pas) -> bool,
    continua: impl FnMut() -> bool,
) -> Result<Comparata, String> {
    let l = c.limba;
    let Some(cale) = c.script.as_deref() else {
        return Err(l
            .alege("alege scriptul .sql", "choose the .sql script")
            .to_string());
    };
    let cale = std::path::Path::new(cale);
    let text = citeste_sql(cale, l)?;
    let nume = cale
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "script.sql".to_string());
    let baza = c.sursa.baza.clone();
    if !progres(Pas {
        baza: baza.clone(),
        facut: 0,
        din: 2,
    }) {
        return Err(ANULAT.to_string());
    }
    let mut db = deschide(c, &c.sursa)?;
    let server = format!("{} \u{00b7} {nume}", db.identitate());
    let obiecte = db.obiecte(&baza).map_err(|e| e.to_string())?;
    let analiza = modul::analizeaza_script(&text, &baza, &obiecte);
    if !progres(Pas {
        baza: nume.clone(),
        facut: 1,
        din: 2,
    }) {
        return Err(ANULAT.to_string());
    }
    let tinte = vec![(nume, analiza.script.clone())];
    let comparare =
        modul::compara_cu_oprire(&baza, &analiza.baza_obiecte, &tinte, |_| {}, continua)
            .ok_or_else(|| ANULAT.to_string())?;
    let dependente = Some(DependenteCalculate::calculeaza(
        &analiza.baza_obiecte,
        &tinte,
    ));
    tracing::info!(
        target: "gmotion::app",
        obiecte = analiza.randuri.len(),
        diferite = comparare.randuri.len(),
        "script comparat"
    );
    Ok(Comparata {
        randuri: comparare.randuri,
        sursa: analiza.baza_obiecte.clone(),
        tinte,
        server,
        referinta: baza,
        dependente,
        script: Some(analiza),
    })
}

/// Recitirea pentru garda de deploy: fara comparare, fara progres.
pub fn reciteste(c: &Conectare) -> Result<Citit, String> {
    citeste(c, |_| true)
}

/// Unde a ajuns compararea: ce baza se citeste acum, a cata din cate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pas {
    pub baza: String,
    pub facut: usize,
    pub din: usize,
}

/// Mesajul cu care se incheie o comparare oprita de utilizator. Se recunoaste
/// dupa text in fereastra, ca sa nu se arate ca eroare.
pub const ANULAT: &str = "comparare anulata";

/// Compararea fara progres si fara anulare.
pub fn compara(c: &Conectare) -> Result<Comparata, String> {
    compara_cu(c, |_| true, || true)
}

#[cfg(test)]
mod teste {
    use super::*;
    use gmotion_fereastra::model_conectare::Acreditari;

    #[test]
    fn caile_de_instantaneu_nu_mai_au_prefixul_extins() {
        use std::path::PathBuf;
        assert_eq!(
            fara_prefix_extins(PathBuf::from(r"\\?\C:\GMotion\a.json")),
            PathBuf::from(r"C:\GMotion\a.json")
        );
        assert_eq!(
            fara_prefix_extins(PathBuf::from(r"\\?\UNC\srv\x\a.json")),
            PathBuf::from(r"\\srv\x\a.json")
        );
        assert_eq!(
            fara_prefix_extins(PathBuf::from("/home/a.json")),
            PathBuf::from("/home/a.json")
        );
    }

    #[test]
    fn alegerea_certificatului_ajunge_in_conexiune() {
        let mut c = Conectare::noua();
        assert_eq!(certificat(&c), Certificat::Nevalidat);
        c.verifica_certificatul = true;
        assert_eq!(certificat(&c), Certificat::Sistem);
    }

    #[test]
    fn portul_se_desparte_de_server_ca_in_machete() {
        assert_eq!(
            imparte_portul("srv-prod.firma.local,1433"),
            ("srv-prod.firma.local".to_string(), Some(1433))
        );
        assert_eq!(
            imparte_portul("SRV-DEV\\SQL2019"),
            ("SRV-DEV\\SQL2019".to_string(), None)
        );
        // o virgula care nu e port ramane in numele serverului
        assert_eq!(
            imparte_portul("srv,instanta"),
            ("srv,instanta".to_string(), None)
        );
        assert_eq!(
            imparte_portul("  srv , 1433 "),
            ("srv".to_string(), Some(1433))
        );
    }

    fn instantaneu(cale: &std::path::Path) {
        std::fs::write(
            cale,
            r#"{"versiune":1,"server":"SRV","creat":"2026-11-17T10:00:00Z","nota":"","baze":{
                "A":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROC dbo.p AS\nSELECT 1"}],
                "B":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROC dbo.p AS\nSELECT 2"}]}}"#,
        )
        .unwrap();
    }

    #[test]
    fn dintr_un_instantaneu_se_citesc_bazele_si_se_compara() {
        let d = std::env::temp_dir().join(format!("gmotion-pornire-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        instantaneu(&cale);

        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        let (baze, stare) = citeste_bazele(&c, &c.sursa);
        assert_eq!(baze, ["A", "B"]);
        assert!(stare.e_conectat(), "{stare:?}");
        assert_eq!(stare.text(), "conectat · 2 baze");

        c.sursa.baza = "A".into();
        c.baza.baza = "B".into();
        let r = compara(&c).expect("compararea merge");
        assert_eq!(r.randuri.len(), 1);
        assert_eq!(r.randuri[0].obiect, "dbo.p");
        assert_eq!(r.prima_tinta(), "B");
        std::fs::remove_dir_all(&d).ok();
    }

    /// Kit (etapa 36): Before = baza din instantaneu, After = scriptul de pe
    /// disc; in lista intra doar obiectele din script, cu verdictele
    /// analizei. Scriptul se reciteste la fiecare comparare.
    #[test]
    fn in_kit_scriptul_e_after_si_se_reciteste() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!(
            "gmotion-kit-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&d).unwrap();
        let inst = d.join("inst.json");
        instantaneu(&inst);
        let script = d.join("deploy.sql");
        std::fs::write(
            &script,
            "-- antet\nALTER PROC dbo.p AS\nSELECT 1\nGO\nCREATE PROC dbo.nou AS SELECT 3\nGO\n",
        )
        .unwrap();

        let mut c = Conectare::noua();
        c.instantaneu = Some(inst.to_string_lossy().to_string());
        c.kit = true;
        c.sursa.baza = "A".into();
        c.script = Some(script.to_string_lossy().to_string());
        let r = compara(&c).expect("compararea merge");
        // dbo.p e identic (ALTER si comentariul nu conteaza), dbo.nou e doar
        // in After
        let randuri: Vec<_> = r
            .randuri
            .iter()
            .map(|x| (x.obiect.as_str(), x.categorie))
            .collect();
        assert_eq!(randuri, vec![("dbo.nou", modul::Categorie::Extra)]);
        assert_eq!(r.prima_tinta(), "deploy.sql");
        assert_eq!(r.referinta, "A");
        assert!(r.server.ends_with("deploy.sql"), "{}", r.server);
        assert_eq!(r.script.as_ref().map(|a| a.randuri.len()), Some(2));

        // scriptul schimbat pe disc: Recompara il vede
        std::fs::write(&script, "ALTER PROC dbo.p AS\nSELECT 9\n").unwrap();
        let r = compara(&c).expect("recompararea merge");
        assert_eq!(r.randuri.len(), 1);
        assert_eq!(r.randuri[0].categorie, modul::Categorie::Diferit);

        // fara script: mesajul spune ce lipseste
        c.script = Some(d.join("lipsa.sql").to_string_lossy().to_string());
        assert!(compara(&c).is_err());
        std::fs::remove_dir_all(&d).ok();
    }

    /// F-A3 din `cercetare/audit-qa-2026-11-18.md`: compararea ruleaza pe alt
    /// fir, iar formularul primeste tastatura cat ruleaza (e desenat blocat,
    /// dar nu e). Rezultatul se folosea de formularul **de acum**: o tasta in
    /// campul bazei si rezultatul se incarca sub referinta "", sesiunea se
    /// salveaza sub cheia "", iar directorul de deploy devine „_<data>".
    #[test]
    fn rezultatul_spune_cu_ce_referinta_a_rulat() {
        let d = std::env::temp_dir().join(format!("gmotion-fa3-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        instantaneu(&cale);
        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        c.sursa.baza = "A".into();
        c.baza.baza = "B".into();

        let r = compara(&c).expect("compararea merge");
        assert_eq!(r.referinta, "A");
        // formularul se goleste dupa ce compararea a pornit (o tasta in camp,
        // sau Deconecteaza): rezultatul tot despre „A" vorbeste
        c.sursa.baza = String::new();
        assert_eq!(
            r.referinta, "A",
            "rezultatul nu are voie sa depinda de formularul de acum"
        );
        assert!(!r.referinta.is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn o_referinta_se_compara_cu_mai_multe_baze_deodata() {
        let d = std::env::temp_dir().join(format!("gmotion-multi-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        std::fs::write(
            &cale,
            r#"{"versiune":1,"server":"SRV","creat":"2026-11-17T10:00:00Z","nota":"","baze":{
                "Ref":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROC dbo.p AS\nSELECT 1"}],
                "C1":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROC dbo.p AS\nSELECT 2"}],
                "C2":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROC dbo.p AS\nSELECT 3"}],
                "C3":[]}}"#,
        )
        .unwrap();
        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        c.sursa.baza = "Ref".into();
        c.baza.comuta_baza("C1");
        c.baza.comuta_baza("C2");

        let pasi = std::cell::RefCell::new(Vec::new());
        let r = compara_cu(
            &c,
            |p| {
                pasi.borrow_mut().push(p.baza.clone());
                true
            },
            || true,
        )
        .expect("compararea merge");
        // ultimul pas e compararea propriu-zisa, fara baza (2026-11-25)
        assert_eq!(
            *pasi.borrow(),
            ["Ref", "C1", "C2", ""],
            "progresul spune ce baza se citeste, referinta intai, apoi compara"
        );
        assert_eq!(r.tinte.len(), 2);
        assert_eq!(r.prima_tinta(), "C1");
        // acelasi obiect apare o data pentru fiecare baza
        let baze: Vec<&str> = r.randuri.iter().map(|x| x.baza.as_str()).collect();
        assert_eq!(baze, ["C1", "C2"]);

        // „Anuleaza" opreste fara sa citeasca restul
        let citite = std::cell::Cell::new(0);
        let e = compara_cu(
            &c,
            |_| {
                citite.set(citite.get() + 1);
                citite.get() < 2
            },
            || true,
        )
        .map(|_| ())
        .expect_err("anulata");
        assert_eq!(e, ANULAT);
        assert_eq!(citite.get(), 2, "s-a oprit la a doua intrebare");
        // P8: si dupa citire, compararea insasi se opreste
        let e = compara_cu(&c, |_| true, || false)
            .map(|_| ())
            .expect_err("anulata in comparare");
        assert_eq!(e, ANULAT);

        // si dupa citire, in mijlocul compararii (P8)
        let intrebari = std::cell::Cell::new(0);
        let e = compara_cu(
            &c,
            |_| true,
            || {
                intrebari.set(intrebari.get() + 1);
                false
            },
        )
        .map(|_| ())
        .expect_err("anulata in comparare");
        assert_eq!(e, ANULAT);
        assert_eq!(intrebari.get(), 1, "la primul obiect");

        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn instantaneele_gasite_sunt_json_uri_reale_fara_duplicate() {
        // directorul curent al testelor e crate-ul, deci `referinta/` se vede
        // prin „..": exact una din caile cautate
        let gasite = instantanee_gasite();
        assert!(
            gasite.iter().all(|c| c.is_file()),
            "s-a propus ceva ce nu e fisier: {gasite:?}"
        );
        assert!(
            gasite
                .iter()
                .all(|c| c.extension().is_some_and(|x| x == "json")),
            "doar .json: {gasite:?}"
        );
        let mut unice = gasite.clone();
        unice.sort();
        unice.dedup();
        assert_eq!(unice.len(), gasite.len(), "fara duplicate: {gasite:?}");
        assert!(gasite.len() <= 40, "lista nu creste la nesfarsit");
        // fisierele de asteptari (liste JSON) nu sunt instantanee (GM-DB-007)
        assert!(
            !gasite
                .iter()
                .any(|c| c.to_string_lossy().ends_with(".asteptari.json")),
            "{gasite:?}"
        );
        // in repo exista cel putin instantaneul de previzualizare
        assert!(
            gasite.iter().any(|c| c.ends_with("previzualizare.json")),
            "instantaneul de previzualizare ar trebui gasit: {gasite:?}"
        );
    }

    /// `citeste_sql`: ce intra in panoul de comparare offline de pe disc.
    /// Numele fisierului are un contor propriu — testele ruleaza in paralel
    /// in acelasi proces, si un nume previzibil e stare partajata.
    #[test]
    fn fisierul_sql_se_citeste_si_in_utf16() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("gmotion-sql-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = |ce: &[u8]| {
            let c = d.join(format!("x{}.sql", N.fetch_add(1, Ordering::Relaxed)));
            std::fs::write(&c, ce).unwrap();
            c
        };

        let c = cale(b"SELECT 1\n");
        assert_eq!(citeste_sql(&c, Limba::Romana).unwrap(), "SELECT 1\n");

        // UTF-16LE cu BOM: asa salveaza SSMS cand se alege „Unicode"
        let mut u16le = vec![0xFF, 0xFE];
        for u in "SELECT 2".encode_utf16() {
            u16le.extend_from_slice(&u.to_le_bytes());
        }
        let c = cale(&u16le);
        assert_eq!(citeste_sql(&c, Limba::Romana).unwrap(), "SELECT 2");

        // UTF-16BE cu BOM
        let mut u16be = vec![0xFE, 0xFF];
        for u in "SELECT 3".encode_utf16() {
            u16be.extend_from_slice(&u.to_be_bytes());
        }
        let c = cale(&u16be);
        assert_eq!(citeste_sql(&c, Limba::Romana).unwrap(), "SELECT 3");

        // gol, ilizibil, inexistent: fiecare spune de ce, cu cod stabil
        let c = cale(b"   \n ");
        let e = citeste_sql(&c, Limba::Romana).unwrap_err();
        assert!(e.contains("gol"), "{e}");

        let c = cale(&[0x00, 0xFF, 0xFE, 0x9F]);
        let e = citeste_sql(&c, Limba::Engleza).unwrap_err();
        assert!(e.contains("not text"), "{e}");

        let e = citeste_sql(&d.join("nu-exista.sql"), Limba::Romana).unwrap_err();
        assert!(e.starts_with("[GM-DB-015]"), "{e}");
        std::fs::remove_dir_all(&d).ok();
    }

    /// `obiecte_din_instantaneu`: lista pe care o arata panoul offline, si
    /// textul care intra in panou pe indicele ales. Cele doua trebuie sa
    /// ramana pe acelasi indice.
    #[test]
    fn obiectele_unui_instantaneu_se_aleg_dupa_indice() {
        let cale = std::path::Path::new("../../referinta/instantanee/previzualizare.json");
        let o = obiecte_din_instantaneu(cale, Limba::Romana).expect("instantaneul de referinta");
        assert_eq!(o.linii.len(), o.texte.len());
        let i = o
            .linii
            .iter()
            .position(|l| l == "CharismaERP_Referinta · dbo.uspFactura")
            .expect("obiectul e in instantaneu");
        assert!(
            o.text(i).unwrap().contains("uspFactura"),
            "textul de pe indicele ales e al obiectului ales"
        );
        assert!(o.text(o.linii.len()).is_none());

        let e = obiecte_din_instantaneu(
            std::path::Path::new("../../referinta/nu-exista.json"),
            Limba::Romana,
        )
        .unwrap_err();
        assert!(e.contains("GM-DB-"), "{e}");
    }

    #[test]
    fn un_fisier_tras_cade_in_panoul_in_care_e_cursorul() {
        use std::path::Path;
        let sql = Path::new("/x/cod.sql");
        let json = Path::new("/x/snap.JSON");
        // panoul deschis: jumatatea stanga e Before, dreapta After
        assert_eq!(
            fisier_tras(sql, true, 100.0, 1000.0),
            FisierTras::Text(false)
        );
        assert_eq!(
            fisier_tras(sql, true, 900.0, 1000.0),
            FisierTras::Text(true)
        );
        assert_eq!(
            fisier_tras(json, true, 900.0, 1000.0),
            FisierTras::ObiectDinInstantaneu(true)
        );
        // panoul inchis: un instantaneu intreg intra pe drumul lui, iar un
        // .sql deschide panoul in Before (altfel tragerea n-ar face nimic)
        assert_eq!(
            fisier_tras(json, false, 900.0, 1000.0),
            FisierTras::Instantaneu
        );
        assert_eq!(
            fisier_tras(sql, false, 900.0, 1000.0),
            FisierTras::Text(false)
        );
        // fereastra fara latime (inainte de primul cadru): nu ghiceste After
        assert_eq!(fisier_tras(sql, true, 900.0, 0.0), FisierTras::Text(false));
    }

    #[test]
    fn durata_se_scrie_in_unitatea_potrivita() {
        assert_eq!(durata_scurta(-5, Limba::Romana), "0 secunde");
        assert_eq!(durata_scurta(1, Limba::Romana), "1 secunda");
        assert_eq!(durata_scurta(119, Limba::Romana), "119 secunde");
        assert_eq!(durata_scurta(120, Limba::Romana), "2 minute");
        assert_eq!(durata_scurta(3600, Limba::Romana), "60 de minute");
        assert_eq!(durata_scurta(7200, Limba::Romana), "2 ore");
        assert_eq!(durata_scurta(86_399, Limba::Romana), "23 de ore");
        assert_eq!(durata_scurta(86_400, Limba::Romana), "1 zi");
        assert_eq!(durata_scurta(172_800, Limba::Romana), "2 zile");
    }

    #[test]
    fn descrierea_serverului_sare_campurile_lipsa() {
        use gmotion_db::InfoServer;
        let i = InfoServer {
            editie: "SQL Server 2019 Standard".into(),
            sistem: "Windows Server 2019".into(),
            pornit_de_secunde: Some(90_000),
            nr_baze: Some(42),
        };
        assert_eq!(
            descrie_serverul(&i, Limba::Romana),
            "SQL Server 2019 Standard · Windows Server 2019 · pornit de 1 zi · 42 de baze"
        );
        let gol = InfoServer {
            editie: "SQL Server".into(),
            sistem: String::new(),
            pornit_de_secunde: None,
            nr_baze: None,
        };
        assert_eq!(descrie_serverul(&gol, Limba::Romana), "SQL Server");
    }

    #[test]
    fn testarea_pe_instantaneu_spune_de_unde_vin_obiectele() {
        let d = std::env::temp_dir().join(format!("gmotion-test-con-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        instantaneu(&cale);
        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        let t = testeaza(&c, &c.sursa).expect("instantaneul se citeste");
        assert!(t.starts_with("instantaneu · "), "{t}");
        assert!(t.ends_with("2 baze"), "{t}");
        std::fs::remove_dir_all(&d).ok();
    }

    /// Starea conexiunii urmeaza limba ferestrei si dupa conectare:
    /// conectat in romana, comutat pe engleza, nu mai ramane „conectat · 2
    /// baze" (K-UI-16, auditul Kamikaze 2026-12-14).
    #[test]
    fn starea_conexiunii_se_schimba_cu_limba() {
        let d = std::env::temp_dir().join(format!("gmotion-test-limba-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        instantaneu(&cale);
        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        c.limba = Limba::Romana;
        let (_, stare) = citeste_bazele(&c, &c.sursa);
        assert_eq!(stare.text_in(Limba::Romana), "conectat · 2 baze");
        assert_eq!(stare.text_in(Limba::Engleza), "connected · 2 databases");
        std::fs::remove_dir_all(&d).ok();
    }

    /// In engleza, descrierea instantaneului si sursa din bara listei nu au
    /// cuvinte romanesti: „snapshot · instantaneu /cale (server X)" (K-UI-11,
    /// auditul Kamikaze 2026-12-14). Identitatea ramane cum e: e cheia
    /// sesiunii.
    #[test]
    fn instantaneul_se_descrie_in_limba_ferestrei() {
        let d = std::env::temp_dir().join(format!("gmotion-test-snap-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("inst.json");
        instantaneu(&cale);
        let mut c = Conectare::noua();
        c.instantaneu = Some(cale.to_string_lossy().to_string());
        c.limba = Limba::Engleza;
        let t = testeaza(&c, &c.sursa).expect("instantaneul se citeste");
        assert!(t.starts_with("snapshot · "), "{t}");
        assert!(!t.contains("instantaneu"), "{t}");
        assert!(t.ends_with("2 databases"), "{t}");
        assert_eq!(
            sursa_afisata("instantaneu SRV", Limba::Engleza),
            "snapshot SRV"
        );
        assert_eq!(
            sursa_afisata("instantaneu SRV · Kit", Limba::Romana),
            "instantaneu SRV · Kit"
        );
        assert_eq!(sursa_afisata("srv-dev", Limba::Engleza), "srv-dev");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn testarea_fara_server_spune_ce_lipseste_nu_incearca_sa_se_conecteze() {
        let c = Conectare::noua();
        assert_eq!(
            testeaza(&c, &c.sursa).expect_err("lipseste serverul"),
            "completeaza serverul"
        );
    }

    #[test]
    fn fara_nicio_baza_bifata_nu_e_nimic_de_comparat() {
        let mut c = Conectare::noua();
        c.instantaneu = Some("/nu/conteaza.json".into());
        c.sursa.baza = "Ref".into();
        assert_eq!(
            compara(&c).map(|_| ()).expect_err("nimic de comparat"),
            "nicio baza de comparat"
        );
    }

    #[test]
    fn un_instantaneu_inexistent_da_eroare_nu_conectat() {
        let mut c = Conectare::noua();
        c.instantaneu = Some("/nu/exista/inst.json".into());
        let (baze, stare) = citeste_bazele(&c, &c.sursa);
        assert!(baze.is_empty());
        assert!(!stare.e_conectat(), "{stare:?}");
        assert!(stare.text().contains("GM-DB-007"), "{}", stare.text());
    }

    #[test]
    fn parola_nu_apare_in_eroarea_de_conectare() {
        let mut c = Conectare::noua();
        c.sursa.server = "server.care.nu.exista.invalid".into();
        c.sursa.auth_windows = false;
        c.sursa.acreditari = Acreditari::noi("deploy_ro", "parola-secreta");
        let (_, stare) = citeste_bazele(&c, &c.sursa);
        assert!(!stare.e_conectat());
        assert!(
            !stare.text().contains("parola-secreta"),
            "parola in mesajul de eroare: {}",
            stare.text()
        );
    }
}
