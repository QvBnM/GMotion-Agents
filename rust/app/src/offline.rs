//! Compararea offline: doua texte lipite, scrise intr-o sesiune a lor (cel
//! mult 10). Toate sesiunile offline formeaza **spatiul offline**, o singura
//! comparare in care fiecare pereche e un obiect: asa se lucreaza in editor,
//! cu taburi, ca orice obiect (etapa 46). Spatiul se pregateste pe firul de
//! scriere, dupa scrieri, ca sa le vada.
//!
//! Categoria de bug: sesiuni care se inmultesc sau se aduna fara capat,
//! texte pierdute la redeschidere, o pereche uriasa care ingheata fereastra,
//! un obiect din spatiu care isi schimba numele si pierde ce s-a scris pe el.

use std::sync::mpsc;

use gmotion_core::Limba;
use gmotion_fereastra::model_conectare::Recenta;
use gmotion_modul_diff_obiecte as modul;
use gmotion_platforma::{Sesiune, Sesiuni};

/// Cate sesiuni offline se tin. A 11-a o sterge pe cea mai veche (Mihai,
/// 2026-12-10).
pub const MAX_SESIUNI: usize = 10;

/// Cel mai lung text primit intr-un panou. Peste, compararea se refuza cu
/// mesaj: o pereche de 2 MB se compara inca in timp rezonabil, una mai mare
/// ar tine fereastra ocupata.
pub const MAX_OCTETI: usize = 2 * 1024 * 1024;

/// Serverul sub care se scriu sesiunile offline, acelasi in orice limba.
/// Cele de dinainte de etapa 45 au serverul in limba de atunci; se citesc
/// tot din randul lor (server + referinta), deci raman deschizibile.
pub const SERVER: &str = "offline";

/// Cheia sesiunii spatiului offline: acolo stau revizuirea, textele scrise
/// in editor si taburile lui. Nu apare in bara si nu intra in cele 10.
pub const SERVER_SPATIU: &str = "offline-spatiu";
pub const REFERINTA_SPATIU: &str = "offline";

/// Numele celor doua parti ale spatiului, ca in restul ferestrei.
pub const NUME_BEFORE: &str = "Before";
pub const NUME_AFTER: &str = "After";

/// Unde stau in sesiune textele, numele dat automat, ordinea si obiectul.
const CHEIE: &str = "offline";

/// Perechea de pe ecranul offline si spatiul cerut. Ecranul e doar pentru
/// lipit: ce iese din Compara se vede in editor, pe spatiu.
#[derive(Debug, Default)]
pub struct Offline {
    /// Sesiunea in care scrie perechea: `(server, referinta)`. `None` =
    /// pereche noua, nescrisa inca. Compara pe un text schimbat scrie tot
    /// aici, nu face alta sesiune.
    pub cheie: Option<(String, String)>,
    /// Titlul perechii: obiectul din cod, numele dat de om sau „Sesiune N".
    pub nume: String,
    /// Mesajul pentru om, cand compararea s-a refuzat.
    pub eroare: String,
    /// Textele de pus in panouri la urmatoarea desenare. Fereastra tine ce
    /// scrie omul; Rust le schimba doar la deschiderea unei sesiuni sau la o
    /// pereche noua, altfel ar sterge ce se tasteaza.
    pub de_pus: Option<(String, String)>,
    /// Numele dat automat perechii de acum: daca omul n-a redenumit-o, un
    /// Compara nou il poate schimba (alt obiect in cod).
    nume_auto: String,
    /// Sesiunea de deschis in editor cand soseste spatiul.
    de_deschis: Option<(String, String)>,
    /// Creste la fiecare spatiu cerut: unul vechi, sosit dupa altul cerut, se
    /// arunca.
    generatie: u64,
    /// Generatia asteptata inca, daca e vreuna.
    asteptat: Option<u64>,
    /// Spatiul sosit cat se asteptau scrierile (`termina_scrierile`), de dat
    /// mai departe la urmatorul `verifica`.
    sosit: Option<Box<Spatiu>>,
    /// Firul care scrie sesiunile si pregateste spatiul, pornit la prima
    /// cerere.
    scriitor: Option<Scriitor>,
}

/// Coada firului offline. Un singur fir: spatiul se pregateste dupa
/// scrierile cerute inaintea lui, deci le vede.
#[derive(Debug)]
struct Scriitor {
    coada: mpsc::Sender<Lucrare>,
    gata: mpsc::Receiver<Rezultat>,
    /// cate lucrari au plecat si nu s-au terminat
    in_zbor: usize,
    /// scrieri asteptate de `termina_scrierile`, inca nespuse barei
    terminate: bool,
}

#[derive(Debug)]
enum Lucrare {
    Scrie(Box<Sesiune>),
    Pregateste(u64),
}

#[derive(Debug)]
enum Rezultat {
    Scris,
    Spatiu(Box<Spatiu>),
}

/// Spatiul offline pregatit: comparatia tuturor perechilor si a cui e
/// fiecare obiect.
pub struct Spatiu {
    pub generatie: u64,
    pub comparare: modul::TexteComparate,
    /// `(server, referinta)` al sesiunii -> obiectul ei (`schema.nume`).
    pub obiecte: Vec<((String, String), String)>,
    /// Legaturile dintre obiecte, calculate tot aici: pe 10 perechi de 2 MB
    /// costa peste o secunda, iar pe firul ferestrei ar ingheta-o.
    pub dependente: crate::pornire::DependenteCalculate,
}

impl std::fmt::Debug for Spatiu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Spatiu")
            .field("generatie", &self.generatie)
            .field("obiecte", &self.obiecte)
            .finish_non_exhaustive()
    }
}

/// Ce a adus firul offline la o bataie de ceas.
#[derive(Debug, Default)]
pub struct Sosite {
    /// S-a scris (sau sters) ceva pe disc: bara se reface.
    pub scrise: bool,
    /// Spatiul cerut ultima data.
    pub spatiu: Option<Box<Spatiu>>,
}

impl Offline {
    pub fn noua() -> Self {
        Self::default()
    }

    /// O pereche goala, fara sesiune: urmatorul Compara face una noua.
    pub fn pereche_noua(&mut self) {
        self.cheie = None;
        self.nume = String::new();
        self.nume_auto = String::new();
        self.eroare = String::new();
        self.de_pus = Some(Default::default());
    }

    /// Un text a intrat intr-un panou din fisier sau instantaneu, sau nu s-a
    /// putut citi.
    pub fn text_adus(&mut self, r: Result<(), String>) {
        self.eroare = match r {
            Ok(()) => String::new(),
            Err(e) => e,
        };
    }

    /// Compara cele doua texte: le scrie in sesiunea perechii (una noua,
    /// daca perechea n-are) si cere spatiul, deschis pe perechea asta.
    /// `recente` e lista din bara: din ea se iau numele, fara sa se citeasca
    /// discul. Scrierea si pregatirea merg pe firul offline; fereastra nu
    /// asteapta (`verifica`). `Err` cu mesajul pentru om; atunci nu se scrie
    /// nimic.
    pub fn compara(
        &mut self,
        sesiuni: &Sesiuni,
        recente: &[Recenta],
        a: &str,
        b: &str,
        l: Limba,
    ) -> Result<(), String> {
        if a.trim().is_empty() || b.trim().is_empty() {
            return Err(self.refuza(l.alege(
                "lipeste cod in ambele panouri",
                "paste code into both panels",
            )));
        }
        if a.len() > MAX_OCTETI || b.len() > MAX_OCTETI {
            return Err(self.refuza(&format!(
                "{} {} MB",
                l.alege(
                    "textul e prea mare pentru compararea offline; cel mult",
                    "the text is too large for an offline comparison; at most"
                ),
                MAX_OCTETI / (1024 * 1024)
            )));
        }
        let offline: Vec<&Recenta> = recente
            .iter()
            .filter(|r| r.auth == crate::stare::AUTH_OFFLINE)
            .collect();
        let (server, referinta) = match &self.cheie {
            Some(c) => c.clone(),
            None => (SERVER.to_string(), referinta_noua(&offline)),
        };
        // numele automat: obiectul din cod, altfel „Sesiune N" (pastrat la
        // urmatoarele Compara ale aceleiasi perechi). Un nume dat de om
        // (redenumirea din bara) ramane.
        let sesiune_n = |n: &str| n.starts_with("Sesiune ") || n.starts_with("Session ");
        let din_cod = modul::obiect_din_cod(&[inceput(b), inceput(a)]);
        let auto = match &din_cod {
            Some((schema, nume, _)) => format!("{schema}.{nume}"),
            None if self.cheie.is_some() && sesiune_n(&self.nume_auto) => self.nume_auto.clone(),
            None => format!("{} {}", l.alege("Sesiune", "Session"), numar_nou(&offline)),
        };
        let actual = offline
            .iter()
            .find(|r| r.server == server && r.sursa == referinta)
            .map(|r| r.nume.clone())
            .unwrap_or_default();
        let nume = if actual.trim().is_empty() || actual == self.nume_auto {
            auto.clone()
        } else {
            actual
        };
        // obiectul din spatiu: din cod, altfel numele automat; firul de
        // scriere il face unic si il tine de la o comparare la alta
        let (schema, obiect, tip) =
            din_cod.unwrap_or_else(|| ("dbo".into(), auto.clone(), "P".into()));
        let mut s = Sesiune::noua(
            server.clone(),
            crate::stare::AUTH_OFFLINE,
            referinta.clone(),
            gmotion_platforma::timp::acum(),
        );
        s.nume = nume.clone();
        s.date.insert(
            CHEIE.to_string(),
            serde_json::json!({
                "sursa": a,
                "tinta": b,
                "nume": auto,
                "ordine": ordine_acum(),
                "obiect": { "schema": schema, "nume": obiect, "tip": tip },
            }),
        );
        self.trimite(sesiuni, Lucrare::Scrie(Box::new(s)));
        let cheie = (server, referinta);
        self.nume = nume;
        self.nume_auto = auto;
        self.eroare = String::new();
        self.cheie = Some(cheie.clone());
        self.cere_spatiul(sesiuni, Some(cheie));
        tracing::info!(
            target: "gmotion::app",
            octeti = a.len() + b.len(),
            nume = %self.nume,
            "comparare offline"
        );
        Ok(())
    }

    /// Cere spatiul offline din nou (dupa o comparare, o stergere, sau ca sa
    /// deschida o sesiune din bara). `deschide`: sesiunea de deschis in
    /// editor cand soseste; `None` pastreaza ce era cerut.
    pub fn cere_spatiul(&mut self, sesiuni: &Sesiuni, deschide: Option<(String, String)>) {
        if deschide.is_some() {
            self.de_deschis = deschide;
        }
        self.generatie += 1;
        self.asteptat = Some(self.generatie);
        self.trimite(sesiuni, Lucrare::Pregateste(self.generatie));
    }

    /// Spatiul cerut inca nu a sosit: ecranul offline arata ca se pregateste.
    pub fn se_pregateste(&self) -> bool {
        self.asteptat.is_some()
    }

    /// Sesiunea de deschis in editor, o singura data.
    pub fn ia_de_deschis(&mut self) -> Option<(String, String)> {
        self.de_deschis.take()
    }

    /// Pe ceasul ferestrei: ce a terminat firul offline.
    pub fn verifica(&mut self) -> Sosite {
        let mut sos = Sosite {
            spatiu: self.sosit.take(),
            ..Default::default()
        };
        if let Some(w) = self.scriitor.as_mut() {
            sos.scrise = std::mem::take(&mut w.terminate);
            loop {
                match w.gata.try_recv() {
                    Ok(r) => {
                        w.in_zbor = w.in_zbor.saturating_sub(1);
                        match r {
                            Rezultat::Scris => sos.scrise = true,
                            Rezultat::Spatiu(sp) => sos.spatiu = Some(sp),
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        // firul a cazut: nu ramanem cu „se pregateste" pe ecran
                        tracing::warn!(target: "gmotion::app", "firul offline s-a oprit");
                        self.scriitor = None;
                        self.asteptat = None;
                        break;
                    }
                }
            }
        }
        // doar cel cerut ultima data; unul vechi s-ar suprapune peste el
        if let Some(sp) = sos.spatiu.take() {
            if self.asteptat == Some(sp.generatie) {
                self.asteptat = None;
                sos.spatiu = Some(sp);
            }
        }
        sos
    }

    /// Asteapta lucrarile pornite: la inchidere (altfel firul moare cu
    /// procesul) si inainte de a sterge sau redenumi o sesiune din bara
    /// (altfel o scriere intarziata ar readuce-o). Ce soseste intre timp se
    /// da mai departe la urmatorul `verifica`.
    pub fn termina_scrierile(&mut self) {
        let Some(w) = self.scriitor.as_mut() else {
            return;
        };
        while w.in_zbor > 0 {
            let Ok(r) = w.gata.recv() else {
                break;
            };
            w.in_zbor -= 1;
            match r {
                Rezultat::Scris => w.terminate = true,
                Rezultat::Spatiu(sp) => self.sosit = Some(sp),
            }
        }
    }

    /// Pune o lucrare in coada firului offline (pornit la prima lucrare). Un
    /// singur fir, deci lucrarile se fac in ordinea apasarilor.
    fn trimite(&mut self, sesiuni: &Sesiuni, l: Lucrare) {
        if self.scriitor.is_none() {
            let (tx, rx) = mpsc::channel::<Lucrare>();
            let (tx_gata, gata) = mpsc::channel::<Rezultat>();
            let copie = sesiuni.clone();
            let pornit = std::thread::Builder::new()
                .name("gmotion-offline".into())
                .spawn(move || {
                    for l in rx {
                        let r = lucreaza(&copie, l);
                        if tx_gata.send(r).is_err() {
                            break;
                        }
                    }
                });
            match pornit {
                Ok(_) => {
                    self.scriitor = Some(Scriitor {
                        coada: tx,
                        gata,
                        in_zbor: 0,
                        terminate: false,
                    })
                }
                Err(e) => {
                    tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot porni firul offline; lucrez pe loc");
                    match lucreaza(sesiuni, l) {
                        Rezultat::Spatiu(sp) => self.sosit = Some(sp),
                        Rezultat::Scris => {}
                    }
                    return;
                }
            }
        }
        if let Some(w) = self.scriitor.as_mut() {
            if w.coada.send(l).is_ok() {
                w.in_zbor += 1;
            }
        }
    }

    /// Deschide sesiunea `(server, referinta)` din bara: textele ei ajung in
    /// panouri. `false` daca sesiunea nu mai are textele.
    pub fn deschide(&mut self, sesiuni: &Sesiuni, server: &str, referinta: &str) -> bool {
        let Some(s) = sesiuni.incarca(server, referinta).ok().flatten() else {
            return false;
        };
        let Some((a, b)) = texte(&s) else {
            tracing::warn!(target: "gmotion::app", "sesiunea offline nu mai are textele ei");
            return false;
        };
        self.nume = s.eticheta().to_string();
        self.nume_auto = s
            .date
            .get(CHEIE)
            .and_then(|d| d.get("nume"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        self.de_pus = Some((a, b));
        self.eroare = String::new();
        self.cheie = Some((server.to_string(), referinta.to_string()));
        true
    }

    /// O sesiune a fost stearsa sau redenumita din bara: perechea de acum
    /// isi ia numele din nou, sau ramane fara sesiune.
    pub fn sesiune_schimbata(&mut self, sesiuni: &Sesiuni) {
        let Some((server, referinta)) = self.cheie.clone() else {
            return;
        };
        match sesiuni.incarca(&server, &referinta).ok().flatten() {
            Some(s) => self.nume = s.eticheta().to_string(),
            None => self.cheie = None,
        }
    }

    fn refuza(&mut self, mesaj: &str) -> String {
        self.eroare = mesaj.to_string();
        mesaj.to_string()
    }
}

/// O lucrare a firului offline.
fn lucreaza(sesiuni: &Sesiuni, l: Lucrare) -> Rezultat {
    match l {
        Lucrare::Scrie(mut s) => {
            numeste_obiectul(sesiuni, &mut s);
            if let Err(e) = sesiuni.salveaza(&s) {
                // lipseste doar randul din bara si obiectul din spatiu
                tracing::warn!(target: "gmotion::app", eroare = %e, "sesiunea offline nu s-a scris");
            }
            curata(sesiuni, &(s.server.clone(), s.referinta.clone()));
            Rezultat::Scris
        }
        Lucrare::Pregateste(generatie) => {
            let t = std::time::Instant::now();
            let sp = pregateste_spatiul(sesiuni, generatie);
            tracing::info!(
                target: "gmotion::app",
                ms = t.elapsed().as_millis() as u64,
                obiecte = sp.obiecte.len(),
                "spatiul offline pregatit"
            );
            Rezultat::Spatiu(Box::new(sp))
        }
    }
}

/// Cele doua texte ale unei sesiuni offline.
pub fn texte(s: &Sesiune) -> Option<(String, String)> {
    let d = s.date.get(CHEIE)?;
    let text = |c: &str| d.get(c).and_then(|v| v.as_str()).map(str::to_string);
    Some((text("sursa")?, text("tinta")?))
}

/// Obiectul sub care intra sesiunea in spatiu: `(schema, nume, tip)`,
/// scris la Compara. Sesiunile de dinainte de etapa 46 nu-l au.
fn obiect_scris(s: &Sesiune) -> Option<(String, String, String)> {
    let o = s.date.get(CHEIE)?.get("obiect")?;
    let c = |k: &str| o.get(k).and_then(|v| v.as_str()).map(str::to_string);
    Some((c("schema")?, c("nume")?, c("tip")?))
}

/// `schema.nume`, fara majuscule: asa se ciocnesc doua obiecte in comparare.
fn cheie_obiect(schema: &str, nume: &str) -> String {
    format!("{schema}.{nume}").to_lowercase()
}

/// Numele fara sufixul de unicitate (` (2)`).
fn fara_sufix(nume: &str) -> &str {
    match nume.rfind(" (") {
        Some(i) if nume.ends_with(')') && nume[i + 2..nume.len() - 1].parse::<u32>().is_ok() => {
            &nume[..i]
        }
        _ => nume,
    }
}

/// Obiectul sesiunii devine unic intre sesiunile offline si ramane acelasi
/// de la o comparare la alta a perechii: textele scrise in editor stau pe
/// numele lui, deci un nume care se schimba le-ar pierde.
fn numeste_obiectul(sesiuni: &Sesiuni, s: &mut Sesiune) {
    let Some((schema, nume, tip)) = obiect_scris(s) else {
        return;
    };
    let celelalte = sesiuni_offline(sesiuni);
    let de_dinainte = celelalte
        .iter()
        .find(|x| x.server == s.server && x.referinta == s.referinta)
        .and_then(obiect_scris);
    // acelasi obiect ca la compararea de dinainte: ramane numele de atunci
    if let Some((sch, n, _)) = &de_dinainte {
        if sch.eq_ignore_ascii_case(&schema) && fara_sufix(n).eq_ignore_ascii_case(&nume) {
            pune_obiectul(s, sch, n, &tip);
            return;
        }
    }
    let ocupate: std::collections::HashSet<String> = celelalte
        .iter()
        .filter(|x| !(x.server == s.server && x.referinta == s.referinta))
        .filter_map(obiect_scris)
        .map(|(sch, n, _)| cheie_obiect(&sch, &n))
        .collect();
    let mut ales = nume.clone();
    let mut k = 1;
    while ocupate.contains(&cheie_obiect(&schema, &ales)) {
        k += 1;
        ales = format!("{nume} ({k})");
    }
    pune_obiectul(s, &schema, &ales, &tip);
}

fn pune_obiectul(s: &mut Sesiune, schema: &str, nume: &str, tip: &str) {
    if let Some(d) = s.date.get_mut(CHEIE).and_then(|d| d.as_object_mut()) {
        d.insert(
            "obiect".into(),
            serde_json::json!({ "schema": schema, "nume": nume, "tip": tip }),
        );
    }
}

/// Toate sesiunile offline intr-o singura comparare: Before-urile sunt
/// martorul, After-urile baza „After", fiecare pereche un obiect. Sesiunile
/// vechi, fara obiect scris, primesc unul aici (din cod sau din nume), unic.
pub fn pregateste_spatiul(sesiuni: &Sesiuni, generatie: u64) -> Spatiu {
    let mut toate = sesiuni_offline(sesiuni);
    // cele mai vechi primele: la o ciocnire, cea mai veche pastreaza numele
    toate.reverse();
    let mut ocupate: std::collections::HashSet<String> = toate
        .iter()
        .filter_map(obiect_scris)
        .map(|(sch, n, _)| cheie_obiect(&sch, &n))
        .collect();
    let mut perechi = Vec::new();
    let mut obiecte = Vec::new();
    for s in &toate {
        let Some((before, after)) = texte(s) else {
            continue;
        };
        let (schema, nume, tip) = match obiect_scris(s) {
            Some(o) => o,
            None => {
                let (schema, nume, tip) =
                    modul::obiect_din_cod(&[inceput(&after), inceput(&before)])
                        .unwrap_or_else(|| ("dbo".into(), s.eticheta().to_string(), "P".into()));
                let mut ales = nume.clone();
                let mut k = 1;
                while ocupate.contains(&cheie_obiect(&schema, &ales)) {
                    k += 1;
                    ales = format!("{nume} ({k})");
                }
                ocupate.insert(cheie_obiect(&schema, &ales));
                (schema, ales, tip)
            }
        };
        obiecte.push((
            (s.server.clone(), s.referinta.clone()),
            format!("{schema}.{nume}"),
        ));
        perechi.push(modul::PerecheTexte {
            schema,
            nume,
            tip,
            before,
            after,
        });
    }
    let comparare = modul::compara_perechi(&perechi, NUME_BEFORE, NUME_AFTER);
    let dependente =
        crate::pornire::DependenteCalculate::calculeaza(&comparare.referinta, &comparare.tinte);
    Spatiu {
        generatie,
        comparare,
        obiecte,
        dependente,
    }
}

/// Sesiunile offline de pe disc, cele mai noi primele.
fn sesiuni_offline(sesiuni: &Sesiuni) -> Vec<Sesiune> {
    let mut v: Vec<Sesiune> = sesiuni
        .lista()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s.auth == crate::stare::AUTH_OFFLINE)
        .collect();
    // `salvata` are minute; doua comparari in acelasi minut se ordoneaza
    // dupa `ordine` (nanosecunde)
    v.sort_by_key(|s| std::cmp::Reverse((s.salvata.clone(), ordine(s))));
    v
}

/// Peste [`MAX_SESIUNI`], cele mai vechi se sterg. Cea de acum nu, chiar
/// daca ceasul ar spune altfel.
fn curata(sesiuni: &Sesiuni, pastrata: &(String, String)) {
    let toate = sesiuni_offline(sesiuni);
    let mut tinute = 0;
    for s in &toate {
        let e_pastrata = s.server == pastrata.0 && s.referinta == pastrata.1;
        if e_pastrata || tinute < MAX_SESIUNI - 1 {
            tinute += usize::from(!e_pastrata);
            continue;
        }
        match sesiuni.sterge(&s.server, &s.referinta) {
            Ok(_) => tracing::info!(
                target: "gmotion::app",
                referinta = %s.referinta,
                "sesiune offline veche stearsa (peste {MAX_SESIUNI})"
            ),
            Err(e) => {
                tracing::warn!(target: "gmotion::app", eroare = %e, "nu pot sterge sesiunea offline")
            }
        }
    }
}

fn ordine(s: &Sesiune) -> u64 {
    s.date
        .get(CHEIE)
        .and_then(|d| d.get("ordine"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

fn ordine_acum() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Inceputul unui text, pana la 64 KB: antetul `CREATE` e sus, iar pe 2 MB
/// lexerul ar costa degeaba pe firul ferestrei.
fn inceput(t: &str) -> &str {
    let mut n = t.len().min(64 * 1024);
    while !t.is_char_boundary(n) {
        n -= 1;
    }
    &t[..n]
}

/// O referinta care nu exista inca: cheia fisierului, nu se vede in bara.
fn referinta_noua(existente: &[&Recenta]) -> String {
    let baza = format!("offline-{}", ordine_acum());
    let mut r = baza.clone();
    let mut k = 1;
    while existente.iter().any(|s| s.sursa == r) {
        k += 1;
        r = format!("{baza}-{k}");
    }
    r
}

/// Urmatorul N din „Sesiune N": unul peste cel mai mare folosit, ca un
/// numar sa nu revina cat sesiunea lui inca exista.
fn numar_nou(existente: &[&Recenta]) -> u32 {
    existente
        .iter()
        .filter_map(|s| {
            s.nume
                .strip_prefix("Sesiune ")
                .or_else(|| s.nume.strip_prefix("Session "))
                .and_then(|n| n.trim().parse::<u32>().ok())
        })
        .max()
        .unwrap_or(0)
        + 1
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Compara cum o face aplicatia: cu lista din bara de acum, apoi
    /// asteapta scrierea (testul citeste discul imediat).
    fn compara(o: &mut Offline, s: &Sesiuni, a: &str, b: &str) -> Result<(), String> {
        let r = o.compara(
            s,
            &crate::stare::recente(s, Limba::Romana),
            a,
            b,
            Limba::Romana,
        );
        o.termina_scrierile();
        r
    }

    fn sesiuni(eticheta: &str) -> (Sesiuni, std::path::PathBuf) {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!(
            "gmotion-offline-{eticheta}-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let s = Sesiuni::in_director(modul::NUME, d.join("sesiuni")).expect("sesiunile");
        (s, d)
    }

    /// Compara pe un text schimbat scrie in aceeasi sesiune: pana la etapa
    /// 45 fiecare text facea alta sesiune („ai doua sesiuni si nu intelegi
    /// nimic").
    #[test]
    fn textul_schimbat_ramane_in_aceeasi_sesiune() {
        let (s, d) = sesiuni("aceeasi");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        let cheie = o.cheie.clone().expect("sesiune");
        compara(&mut o, &s, "SELECT 1", "SELECT 3").expect("compara");
        assert_eq!(o.cheie.as_ref(), Some(&cheie));
        let toate = sesiuni_offline(&s);
        assert_eq!(toate.len(), 1);
        assert_eq!(texte(&toate[0]).expect("texte").1, "SELECT 3");

        o.pereche_noua();
        assert!(o.cheie.is_none());
        assert_eq!(o.de_pus, Some((String::new(), String::new())));
        compara(&mut o, &s, "SELECT 1", "SELECT 4").expect("compara");
        assert_eq!(sesiuni_offline(&s).len(), 2);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Numele: obiectul din cod, altfel „Sesiune N", crescator; un nume
    /// dat de om nu se rescrie la urmatorul Compara.
    #[test]
    fn numele_vine_din_cod_altfel_sesiune_n() {
        let (s, d) = sesiuni("nume");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        assert_eq!(o.nume, "Sesiune 1");
        o.pereche_noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        assert_eq!(o.nume, "Sesiune 2");
        o.pereche_noua();
        compara(
            &mut o,
            &s,
            "CREATE PROC dbo.uspA AS SELECT 1",
            "ALTER PROC dbo.uspA AS SELECT 2",
        )
        .expect("compara");
        assert_eq!(o.nume, "dbo.uspA");
        let (server, referinta) = o.cheie.clone().expect("sesiune");
        s.redenumeste(&server, &referinta, "a mea")
            .expect("redenumita");
        o.sesiune_schimbata(&s);
        assert_eq!(o.nume, "a mea");
        compara(&mut o, &s, "CREATE PROC dbo.uspB AS SELECT 1", "SELECT 3").expect("compara");
        assert_eq!(o.nume, "a mea", "numele dat de om ramane");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Cel mult [`MAX_SESIUNI`]: a 11-a o sterge pe cea mai veche, nu pe cea
    /// de acum; un text peste [`MAX_OCTETI`] se refuza fara sa scrie nimic.
    #[test]
    fn limitele_tin_sub_incarcare() {
        let (s, d) = sesiuni("limite");
        let mut o = Offline::noua();
        let mut prima = None;
        for i in 0..(MAX_SESIUNI + 3) {
            o.pereche_noua();
            compara(&mut o, &s, "SELECT 1", &format!("SELECT {i}")).expect("compara");
            prima.get_or_insert(o.cheie.clone());
        }
        let ramase = sesiuni_offline(&s);
        assert_eq!(ramase.len(), MAX_SESIUNI);
        let prima = prima.flatten().expect("prima");
        assert!(
            !ramase.iter().any(|x| x.referinta == prima.1),
            "cea mai veche a plecat"
        );
        assert!(ramase
            .iter()
            .any(|x| Some((x.server.clone(), x.referinta.clone())) == o.cheie));

        let mare = "x".repeat(MAX_OCTETI + 1);
        o.pereche_noua();
        let e = compara(&mut o, &s, &mare, "SELECT 1").expect_err("prea mare");
        assert!(e.contains("2 MB"), "{e}");
        assert_eq!(o.eroare, e);
        assert!(o.cheie.is_none());
        assert_eq!(sesiuni_offline(&s).len(), MAX_SESIUNI);
        assert!(compara(&mut o, &s, " ", "SELECT 1").is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    /// Spatiul: fiecare sesiune e un obiect, cu nume unic si stabil. Doua
    /// perechi cu acelasi obiect din cod nu se suprapun; redenumirea
    /// sesiunii si un Compara nou pe aceeasi pereche nu schimba numele
    /// obiectului (textele scrise in editor stau pe el).
    #[test]
    fn spatiul_are_toate_perechile_cu_nume_stabile() {
        let (s, d) = sesiuni("spatiu");
        let mut o = Offline::noua();
        let a = "CREATE PROC dbo.uspA AS SELECT 1";
        compara(&mut o, &s, a, "CREATE PROC dbo.uspA AS SELECT 2").expect("compara");
        let prima = o.cheie.clone().expect("sesiune");
        o.pereche_noua();
        compara(&mut o, &s, a, "CREATE PROC dbo.uspA AS SELECT 3").expect("compara");
        let a_doua = o.cheie.clone().expect("sesiune");
        o.pereche_noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 1").expect("compara");

        let sos = o.verifica();
        assert!(sos.scrise);
        let sp = sos.spatiu.expect("spatiul cerut la Compara");
        assert!(!o.se_pregateste());
        let nume = |sp: &Spatiu, c: &(String, String)| {
            sp.obiecte
                .iter()
                .find(|(k, _)| k == c)
                .map(|(_, n)| n.clone())
        };
        assert_eq!(nume(&sp, &prima).as_deref(), Some("dbo.uspA"));
        assert_eq!(nume(&sp, &a_doua).as_deref(), Some("dbo.uspA (2)"));
        assert_eq!(sp.obiecte.len(), 3);
        assert_eq!(sp.comparare.referinta.len(), 3, "toate perechile");
        // identica nu e rand, dar e obiect (se poate deschide)
        assert_eq!(sp.comparare.comparare.randuri.len(), 2);
        assert_eq!(o.ia_de_deschis(), o.cheie.clone());

        // a doua pereche: redenumita, apoi comparata pe alt text
        s.redenumeste(&a_doua.0, &a_doua.1, "a mea")
            .expect("redenumita");
        assert!(o.deschide(&s, &a_doua.0, &a_doua.1));
        assert_eq!(
            o.de_pus.as_ref().map(|t| t.1.as_str()),
            Some("CREATE PROC dbo.uspA AS SELECT 3")
        );
        compara(&mut o, &s, a, "CREATE PROC dbo.uspA AS SELECT 4").expect("compara");
        let sp = pregateste_spatiul(&s, 0);
        assert_eq!(
            nume(&sp, &a_doua).as_deref(),
            Some("dbo.uspA (2)"),
            "acelasi obiect"
        );
        assert_eq!(nume(&sp, &prima).as_deref(), Some("dbo.uspA"));

        // o sesiune stearsa iese din spatiu; perechea ei ramane fara sesiune
        s.sterge(&a_doua.0, &a_doua.1).expect("stearsa");
        o.sesiune_schimbata(&s);
        assert!(o.cheie.is_none());
        assert!(!o.deschide(&s, &a_doua.0, &a_doua.1));
        assert_eq!(pregateste_spatiul(&s, 0).obiecte.len(), 2);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Doar spatiul cerut ultima data ajunge in editor: unul vechi, sosit
    /// dupa o cerere noua, s-ar pune peste el.
    #[test]
    fn un_spatiu_vechi_se_arunca() {
        let (s, d) = sesiuni("vechi");
        let mut o = Offline::noua();
        compara(&mut o, &s, "SELECT 1", "SELECT 2").expect("compara");
        o.cere_spatiul(&s, None);
        o.termina_scrierile();
        let sp = o.verifica().spatiu.expect("ultimul");
        assert_eq!(sp.generatie, 2);
        assert!(o.verifica().spatiu.is_none());
        let _ = std::fs::remove_dir_all(d);
    }
}
