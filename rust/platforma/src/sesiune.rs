//! Sesiuni: progresul salvat al unui modul pe o baza de referinta.
//!
//! **Se strica astfel:** progresul se pierde, sau — mai rau — un modul
//! suprascrie sesiunea altuia. Al doilea era un bug garantat in versiunea
//! Python, unde cheia era doar numele bazei (`<slug>.dat`): modulul Upgrade
//! salvand progres pe aceeasi baza ar fi sters sesiunea modulului de diff.
//! Aici cheia e `<modul>/<slug>.dat` din start.
//!
//! **O sesiune nu contine niciodata secrete.** Nu e o conventie, e o
//! proprietate a tipului: [`Sesiune`] nu are camp de parola, iar
//! `gmotion_db::Autentificare` nu implementeaza `Serialize`. Asta face
//! acceptabil ca pe non-Windows fisierul sa nu fie criptat. Daca vreodata
//! trebuie salvat un secret, calea de non-Windows din `protejare.rs` trebuie
//! sa refuze, nu sa scrie in clar.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::cai::director_sesiuni;
use crate::eroare::{valideaza_identificator, Eroare, Rezultat};
use crate::protejare::{deprotejeaza, protejeaza};

pub const VERSIUNE_SESIUNE: u32 = 1;

/// Progresul salvat. `date` e opac pentru platforma: fiecare modul pune acolo
/// ce are nevoie, fara ca platforma sa trebuiasca sa stie structura.
///
/// Platforma impune doar ce e comun: versiunea, ce server si ce baze, si cand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sesiune {
    pub versiune: u32,
    /// Numele serverului. **Niciodata** parola sau textul de conexiune.
    pub server: String,
    /// Eticheta de autentificare: `SQL` sau `Windows`. Nu acreditarile.
    pub auth: String,
    /// Utilizatorul SQL, cand e cazul. Util la reluare; nu e un secret.
    #[serde(default)]
    pub utilizator: String,
    pub referinta: String,
    /// Numele pe care l-a dat omul sesiunii, in bara laterala. Gol = se
    /// arata referinta. Nu intra in cheia fisierului: redenumirea nu muta
    /// sesiunea si nu pierde progresul (etapa 41).
    #[serde(default)]
    pub nume: String,
    /// Calea instantaneului comparat, cand sursa a fost un fisier. Cheia
    /// sesiunii ramane serverul **declarat in instantaneu** (acelasi server
    /// exportat de doua ori e tot o sesiune, F-B4); calea e in plus, ca
    /// bara laterala sa poata redeschide sesiunea fara dialog (etapa 41).
    #[serde(default)]
    pub instantaneu: String,
    pub baze: Vec<String>,
    /// ISO 8601.
    pub salvata: String,
    /// Starea proprie a modulului. Platforma nu o interpreteaza.
    #[serde(default)]
    pub date: BTreeMap<String, serde_json::Value>,
}

impl Sesiune {
    pub fn noua(
        server: impl Into<String>,
        auth: impl Into<String>,
        referinta: impl Into<String>,
        salvata: impl Into<String>,
    ) -> Self {
        Sesiune {
            versiune: VERSIUNE_SESIUNE,
            server: server.into(),
            auth: auth.into(),
            utilizator: String::new(),
            referinta: referinta.into(),
            nume: String::new(),
            instantaneu: String::new(),
            baze: Vec::new(),
            salvata: salvata.into(),
            date: BTreeMap::new(),
        }
    }

    /// Cum se cheama sesiunea pentru om: numele dat de el, altfel referinta.
    pub fn eticheta(&self) -> &str {
        if self.nume.trim().is_empty() {
            &self.referinta
        } else {
            &self.nume
        }
    }

    /// Adauga bazele comparate acum la cele de care sesiunea stie deja.
    ///
    /// **Nu le inlocuieste.** O sesiune tine munca facuta pe toate bazele
    /// comparate vreodata cu aceeasi referinta; scrisa peste, lista spunea
    /// doar ce s-a comparat ultima data, iar urmatoarea curatare stergea
    /// restul (C3/C4 din auditul QA).
    pub fn adauga_baze(&mut self, baze: &[String]) {
        for b in baze {
            if !self.baze.contains(b) {
                self.baze.push(b.clone());
            }
        }
    }
}

/// Numele de fisier pentru o baza de referinta.
///
/// Numele de baze pot contine orice; fisierele nu. Se reduce la litere, cifre
/// si cratima, pentru lizibilitate, plus 48 de biti din SHA-256 pe numele
/// **exact**, ca doua nume diferite sa nu ajunga niciodata in acelasi fisier.
/// Pana la audit discriminantul era lungimea numelui, deci `Prod.2024` si
/// `Prod_2024` (doua baze distincte) aveau acelasi fisier, iar o sesiune o
/// suprascria tacut pe cealalta.
pub fn slug(nume: &str) -> String {
    let h = gmotion_core::calc_hash(nume);
    format!("{}-{}", nume_lizibil(nume), &h[..12])
}

/// Partea lizibila a unui nume de fisier: litere, cifre si cratima, cel mult
/// 48 de caractere. Nu e unica singura — de-aia peste ea vine un hash.
fn nume_lizibil(nume: &str) -> String {
    let mut s: String = nume
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_string();
    let baza = if s.is_empty() { "baza".to_string() } else { s };
    baza.chars().take(48).collect()
}

/// Numele de fisier al unei sesiuni: baza de referinta **si serverul**.
///
/// `PROD\\Ref` si `TEST\\Ref` sunt doua sesiuni diferite. Pana la auditul QA
/// cheia era doar referinta, deci isi suprascriau una alteia progresul si
/// `incarca` intorcea sesiunea celuilalt server (F-B4). Partea lizibila
/// ramane numele bazei; discriminantul e hash-ul perechii exacte.
pub fn slug_sesiune(server: &str, referinta: &str) -> String {
    let server = server_normalizat(server);
    let h = gmotion_core::calc_hash(&format!("{server}\0{referinta}"));
    format!("{}-{}", nume_lizibil(referinta), &h[..12])
}

/// Acelasi server, oricum ar fi scris: `SRV`, `srv`, `SRV,1433` si
/// `SRV:1433` (portul implicit) sunt unul singur. Altfel omiterile si
/// textele finale facute sub o forma nu se vedeau sub alta, iar deploy-ul le
/// ignora tacut (auditul 2026-11-23).
///
/// `:1433` se taie doar fara `\\instanta`: portul dat bate instanta
/// (`db::port_tinta`), deci `SRV\\INST,1433` e instanta de pe 1433, iar
/// `SRV\\INST` cea gasita prin SQL Browser - doua servere, nu unul. `.` si
/// `(local)` sunt `localhost` (K-PLATFORMA-10).
pub fn server_normalizat(server: &str) -> String {
    let s = server.trim().to_lowercase().replace(',', ":");
    let s = match s.split_once('\\') {
        Some((gazda, instanta)) => format!("{}\\{instanta}", gazda_locala(gazda)),
        None => {
            let (gazda, port) = match s.split_once(':') {
                Some((g, p)) => (g, Some(p)),
                None => (s.as_str(), None),
            };
            match port.filter(|p| *p != "1433") {
                Some(p) => format!("{}:{p}", gazda_locala(gazda)),
                None => gazda_locala(gazda).to_string(),
            }
        }
    };
    s
}

/// `.` si `(local)` sunt calculatorul acesta, ca `localhost`.
fn gazda_locala(g: &str) -> &str {
    match g {
        "." | "(local)" => "localhost",
        g => g,
    }
}

/// Normalizarea de dinainte de K-PLATFORMA-10 (`:1433` taiat si dupa o
/// instanta, `.` neatins): o sesiune scrisa sub ea se muta pe cheia noua.
fn server_normalizat_v1(server: &str) -> String {
    let s = server.trim().to_lowercase().replace(',', ":");
    s.strip_suffix(":1433").unwrap_or(&s).to_string()
}

/// Cheia de dinainte de normalizarea serverului: se citeste o data, ca sa
/// mute sesiunea pe cheia noua.
fn slug_sesiune_exact(server: &str, referinta: &str) -> String {
    let h = gmotion_core::calc_hash(&format!("{server}\0{referinta}"));
    format!("{}-{}", nume_lizibil(referinta), &h[..12])
}

/// Lacatul unei sesiuni (`Sesiuni::blocheaza`); se elibereaza la `drop`.
#[derive(Debug)]
pub struct LacatSesiune {
    _fisier: std::fs::File,
}

/// Sesiunile unui modul. Un `Sesiuni` e legat de **un** modul: platforma da
/// fiecarui modul instanta lui, deci un modul nu poate ajunge la sesiunile
/// altuia nici din greseala.
#[derive(Debug, Clone)]
pub struct Sesiuni {
    modul: String,
    director: PathBuf,
}

impl Sesiuni {
    pub fn pentru_modul(modul: &str) -> Rezultat<Self> {
        valideaza_identificator(modul)?;
        Ok(Sesiuni {
            modul: modul.to_string(),
            director: director_sesiuni(modul)?,
        })
    }

    /// Sesiunile unui modul intr-un director dat, nu in cel de date al
    /// aplicatiei. Pentru teste: fara el, un test al starii aplicatiei ar
    /// trebui sa schimbe `GMOTION_DIR_DATE`, adica mediul procesului comun.
    pub fn in_director(modul: &str, director: PathBuf) -> Rezultat<Self> {
        valideaza_identificator(modul)?;
        Ok(Sesiuni {
            modul: modul.to_string(),
            director,
        })
    }

    pub fn modul(&self) -> &str {
        &self.modul
    }

    pub fn director(&self) -> &PathBuf {
        &self.director
    }

    fn cale(&self, server: &str, referinta: &str) -> PathBuf {
        self.director
            .join(format!("{}.dat", slug_sesiune(server, referinta)))
    }

    /// Calea de dinainte de auditul QA: numai pe referinta. Se citeste o
    /// singura data, ca sa mute sesiunea pe numele nou.
    fn cale_veche(&self, referinta: &str) -> PathBuf {
        self.director.join(format!("{}.dat", slug(referinta)))
    }

    /// Muta o sesiune scrisa sub numele vechi (doar pe referinta) pe numele
    /// nou, care tine si serverul. Intoarce `true` daca a mutat ceva.
    ///
    /// Se cheama la `incarca`: altfel progresul de pana acum ar aparea
    /// pierdut la prima pornire cu versiunea noua.
    fn migreaza(&self, referinta: &str) -> bool {
        let vechi = self.cale_veche(referinta);
        let Ok(date) = std::fs::read(&vechi) else {
            return false;
        };
        let Some(s) = deprotejeaza(&date)
            .and_then(|clar| serde_json::from_slice::<Sesiune>(&clar).ok())
            .filter(|s| s.referinta == referinta)
        else {
            return false;
        };
        let nou = self.cale(&s.server, referinta);
        if nou.exists() {
            return false;
        }
        match std::fs::rename(&vechi, &nou) {
            Ok(()) => {
                tracing::info!(
                    target: "gmotion::platforma",
                    de_la = %vechi.display(), la = %nou.display(),
                    "sesiune mutata pe numele care tine si serverul"
                );
                true
            }
            Err(e) => {
                tracing::warn!(
                    target: "gmotion::platforma", eroare = %e,
                    cale = %vechi.display(), "sesiunea veche nu s-a putut muta"
                );
                false
            }
        }
    }

    /// Muta pe `cale` sesiunea scrisa sub normalizarea veche a serverului.
    /// Cheia veche era comuna lui `SRV\\INST,1433` si `SRV\\INST`, deci
    /// sesiunea se muta doar la serverul care a scris-o ultima data (campul
    /// `server` din ea); celalalt incepe gol, nu cu munca altui server.
    fn migreaza_v1(&self, server: &str, referinta: &str, cale: &std::path::Path) {
        let h = gmotion_core::calc_hash(&format!("{}\0{referinta}", server_normalizat_v1(server)));
        let veche = self
            .director
            .join(format!("{}-{}.dat", nume_lizibil(referinta), &h[..12]));
        if veche == cale {
            return;
        }
        let Ok(date) = std::fs::read(&veche) else {
            return;
        };
        let a_lui = deprotejeaza(&date)
            .and_then(|clar| serde_json::from_slice::<Sesiune>(&clar).ok())
            .is_some_and(|s| {
                s.referinta == referinta
                    && server_normalizat(&s.server) == server_normalizat(server)
            });
        if a_lui && std::fs::rename(&veche, cale).is_ok() {
            tracing::info!(
                target: "gmotion::platforma",
                de_la = %veche.display(), la = %cale.display(),
                "sesiune mutata pe cheia noua a serverului"
            );
        }
    }

    /// Lacatul exclusiv al unei sesiuni, tinut de la citire pana dupa
    /// salvare. Doua procese care citesc aceeasi sesiune, o schimba si o
    /// scriu isi pierd una alteia munca: 20 de `revizuire --marcheaza` in
    /// paralel lasau 9 bife (K-CLI-06). Lacatul e al sistemului
    /// (`File::try_lock`), deci cade singur cand procesul moare; fisierul
    /// `.lacat` ramane, gol, ca sa nu se intreaca nimeni la stergerea lui.
    pub fn blocheaza(&self, server: &str, referinta: &str) -> Rezultat<LacatSesiune> {
        let cale = self
            .director
            .join(format!("{}.lacat", slug_sesiune(server, referinta)));
        let eroare = |detaliu: String| Eroare::ScriereSesiune {
            cale: cale.display().to_string(),
            detaliu,
        };
        std::fs::create_dir_all(&self.director).map_err(|e| eroare(e.to_string()))?;
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&cale)
            .map_err(|e| eroare(e.to_string()))?;
        // cine tine lacatul il tine cat citeste si scrie o sesiune: o
        // fractiune de secunda. Un minut fara el e un proces agatat.
        let limita = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            match f.try_lock() {
                Ok(()) => return Ok(LacatSesiune { _fisier: f }),
                Err(std::fs::TryLockError::WouldBlock) if std::time::Instant::now() < limita => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(std::fs::TryLockError::WouldBlock) => {
                    return Err(eroare(
                        "sesiunea e tinuta de alt proces GMotion de peste un minut".into(),
                    ))
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(eroare(e.to_string())),
            }
        }
    }

    pub fn salveaza(&self, sesiune: &Sesiune) -> Rezultat<PathBuf> {
        let cale = self.cale(&sesiune.server, &sesiune.referinta);
        // un fisier existent care nu se poate citi (alta versiune, alt
        // utilizator, DPAPI dupa resetarea parolei) nu se suprascrie: munca
        // din el ar disparea fara urma; se pune intai deoparte (K-PLATFORMA-9)
        if cale.exists() && self.incarca(&sesiune.server, &sesiune.referinta).is_err() {
            self.pune_deoparte(&sesiune.server, &sesiune.referinta)?;
        }
        std::fs::create_dir_all(&self.director).map_err(|e| Eroare::ScriereSesiune {
            cale: self.director.display().to_string(),
            detaliu: e.to_string(),
        })?;
        let text = serde_json::to_vec(sesiune).map_err(|e| Eroare::ScriereSesiune {
            cale: cale.display().to_string(),
            detaliu: e.to_string(),
        })?;
        let protejat = protejeaza(&text).ok_or_else(|| Eroare::ScriereSesiune {
            cale: cale.display().to_string(),
            detaliu: "sistemul a refuzat protejarea datelor".into(),
        })?;
        crate::cai::scrie_atomic(&cale, &protejat).map_err(|e| Eroare::ScriereSesiune {
            cale: cale.display().to_string(),
            detaliu: e.to_string(),
        })?;
        tracing::info!(
            target: "gmotion::platforma",
            modul = %self.modul, referinta = %sesiune.referinta,
            cale = %cale.display(), "sesiune salvata"
        );
        Ok(cale)
    }

    /// Schimba numele unei sesiuni, pastrandu-i tot restul. Numele nu e in
    /// cheia fisierului, deci redenumirea nu muta sesiunea si nu pierde
    /// progresul. `Ok(false)` = nu exista sesiunea.
    pub fn redenumeste(&self, server: &str, referinta: &str, nume: &str) -> Rezultat<bool> {
        let Some(mut s) = self.incarca(server, referinta)? else {
            return Ok(false);
        };
        s.nume = nume.trim().to_string();
        self.salveaza(&s)?;
        Ok(true)
    }

    /// `Ok(None)` cand nu exista sesiune — nu e o eroare.
    ///
    /// `server` face parte din cheie: sesiunea lui `PROD` nu se intoarce cand
    /// se cere a lui `TEST` (F-B4). O sesiune scrisa sub numele vechi (doar pe
    /// referinta) se muta pe numele nou la prima citire.
    pub fn incarca(&self, server: &str, referinta: &str) -> Rezultat<Option<Sesiune>> {
        let mut cale = self.cale(server, referinta);
        if !cale.exists() {
            // sesiune scrisa cu forma exacta a serverului (inainte de
            // normalizare): se muta pe cheia noua
            let exacta = self
                .director
                .join(format!("{}.dat", slug_sesiune_exact(server, referinta)));
            if exacta != cale && exacta.exists() {
                let _ = std::fs::rename(&exacta, &cale);
            }
        }
        if !cale.exists() {
            self.migreaza_v1(server, referinta, &cale);
        }
        if !cale.exists() && self.migreaza(referinta) {
            cale = self.cale(server, referinta);
        }
        let protejat = match std::fs::read(&cale) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(Eroare::CitireSesiune {
                    cale: cale.display().to_string(),
                    detaliu: e.to_string(),
                })
            }
        };
        let clar = deprotejeaza(&protejat).ok_or_else(|| Eroare::DecriptareSesiune {
            cale: cale.display().to_string(),
        })?;
        let s: Sesiune = serde_json::from_slice(&clar).map_err(|e| Eroare::CitireSesiune {
            cale: cale.display().to_string(),
            detaliu: e.to_string(),
        })?;
        if s.versiune != VERSIUNE_SESIUNE {
            return Err(Eroare::VersiuneSesiune {
                cale: cale.display().to_string(),
                gasita: s.versiune,
                asteptata: VERSIUNE_SESIUNE,
            });
        }
        // Un fisier mutat sau redenumit de mana nu are voie sa devina sesiunea
        // altei baze.
        if s.referinta != referinta {
            return Err(Eroare::CitireSesiune {
                cale: cale.display().to_string(),
                detaliu: format!(
                    "fisierul e sesiunea bazei {:?}, nu a lui {:?}",
                    s.referinta, referinta
                ),
            });
        }
        if server_normalizat(&s.server) != server_normalizat(server) {
            // cheia veche era comuna lui `SRV\\INST,1433` si `SRV\\INST`: fisierul
            // e al celuilalt server si se muta pe cheia lui; aici nu e nimic
            let a_lui = self.cale(&s.server, referinta);
            if server_normalizat_v1(&s.server) == server_normalizat_v1(server)
                && !a_lui.exists()
                && std::fs::rename(&cale, &a_lui).is_ok()
            {
                return Ok(None);
            }
            return Err(Eroare::CitireSesiune {
                cale: cale.display().to_string(),
                detaliu: format!(
                    "fisierul e sesiunea serverului {:?}, nu a lui {:?}",
                    s.server, server
                ),
            });
        }
        Ok(Some(s))
    }

    /// Muta deoparte o sesiune care nu se mai poate citi (`<nume>.dat` ->
    /// `<nume>.corupt-<marcaj>.dat.bak`), ca urmatoarea salvare sa nu scrie
    /// peste ea. Intoarce calea noua, sau `None` daca nu exista sesiune.
    ///
    /// Fereastra suprascria tacut o sesiune ilizibila la prima bifa, deci
    /// munca de pe toate bazele se pierdea fara urma (F-A15).
    pub fn pune_deoparte(&self, server: &str, referinta: &str) -> Rezultat<Option<PathBuf>> {
        let cale = self.cale(server, referinta);
        if !cale.exists() {
            return Ok(None);
        }
        let marcaj: String = crate::timp::acum()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        let nume = cale
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // marcajul are rezolutie de minut: a doua copie din acelasi minut
        // primeste un contor, altfel `rename` o inlocuia tacut pe prima, care
        // e singura urma a muncii (K-PLATFORMA-8)
        let noua = (1..)
            .map(|k: u32| {
                let contor = if k == 1 {
                    String::new()
                } else {
                    format!("-{k}")
                };
                self.director
                    .join(format!("{nume}.corupt-{marcaj}{contor}.dat.bak"))
            })
            .find(|c| !c.exists())
            .expect("un contor liber exista mereu");
        std::fs::rename(&cale, &noua).map_err(|e| Eroare::ScriereSesiune {
            cale: cale.display().to_string(),
            detaliu: e.to_string(),
        })?;
        tracing::warn!(
            target: "gmotion::platforma",
            cale = %noua.display(),
            "sesiune ilizibila pusa deoparte"
        );
        Ok(Some(noua))
    }

    pub fn sterge(&self, server: &str, referinta: &str) -> Rezultat<bool> {
        self.migreaza(referinta);
        let cale = self.cale(server, referinta);
        match std::fs::remove_file(&cale) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(Eroare::ScriereSesiune {
                cale: cale.display().to_string(),
                detaliu: e.to_string(),
            }),
        }
    }

    /// Sesiunile existente ale acestui modul, sortate dupa referinta.
    ///
    /// O sesiune care nu se poate decripta sau parsa e **sarita cu
    /// avertisment**, nu face listarea sa cada: altfel un singur fisier stricat
    /// ar ascunde toate celelalte.
    pub fn lista(&self) -> Rezultat<Vec<Sesiune>> {
        let citire = match std::fs::read_dir(&self.director) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => {
                return Err(Eroare::CitireSesiune {
                    cale: self.director.display().to_string(),
                    detaliu: e.to_string(),
                })
            }
        };
        let mut out = Vec::new();
        for intrare in citire.flatten() {
            let cale = intrare.path();
            if cale.extension().and_then(|e| e.to_str()) != Some("dat") {
                continue;
            }
            match std::fs::read(&cale)
                .ok()
                .and_then(|d| deprotejeaza(&d))
                .and_then(|c| serde_json::from_slice::<Sesiune>(&c).ok())
            {
                Some(s) if s.versiune == VERSIUNE_SESIUNE => out.push(s),
                _ => tracing::warn!(
                    target: "gmotion::platforma",
                    cale = %cale.display(),
                    "sesiune ilizibila, sarita la listare"
                ),
            }
        }
        out.sort_by(|a, b| a.referinta.cmp(&b.referinta));
        Ok(out)
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    /// K-CLI-06: al doilea lacat pe aceeasi sesiune asteapta pana cade
    /// primul; pe alta sesiune nu asteapta.
    #[test]
    fn lacatul_sesiunii_e_exclusiv() {
        let d = std::env::temp_dir().join(format!("gmotion-lacat-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        let primul = s.blocheaza("SRV", "Ref").unwrap();
        let _altul = s.blocheaza("SRV", "Alta").unwrap();
        let luat = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (s2, luat2) = (s.clone(), luat.clone());
        let fir = std::thread::spawn(move || {
            let _l = s2.blocheaza("SRV", "Ref").unwrap();
            luat2.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!luat.load(std::sync::atomic::Ordering::SeqCst));
        drop(primul);
        fir.join().unwrap();
        assert!(luat.load(std::sync::atomic::Ordering::SeqCst));
        std::fs::remove_dir_all(&d).ok();
    }

    /// K-PLATFORMA-10: o sesiune scrisa sub cheia veche (comuna pentru
    /// `SRV\\INST,1433` si `SRV\\INST`) se muta doar la serverul care a scris-o.
    #[test]
    fn sesiunea_de_sub_cheia_veche_merge_la_serverul_ei() {
        let d = std::env::temp_dir().join(format!("gmotion-cheie-v1-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        let server = "SRV\\INST:1433";
        let noua = s
            .salveaza(&Sesiune::noua(server, "SQL", "Ref", ""))
            .unwrap();
        let h = gmotion_core::calc_hash(&format!("{}\0Ref", server_normalizat_v1(server)));
        let veche = d.join(format!("{}-{}.dat", nume_lizibil("Ref"), &h[..12]));
        assert_ne!(veche, noua);
        std::fs::rename(&noua, &veche).unwrap();
        assert!(
            s.incarca("SRV\\INST", "Ref").unwrap().is_none(),
            "alt server"
        );
        assert!(noua.exists(), "s-a mutat la serverul care a scris-o");
        assert!(s.incarca("SRV\\INST,1433", "Ref").unwrap().is_some());
        // si invers: intai serverul ei
        std::fs::rename(&noua, &veche).unwrap();
        assert!(s.incarca("SRV\\INST,1433", "Ref").unwrap().is_some());
        assert!(!veche.exists() && noua.exists());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn sesiunile_dintr_un_director_dat_se_salveaza_acolo() {
        let d = std::env::temp_dir().join(format!("gmotion-in-director-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        assert_eq!(s.director(), &d);
        let cale = s.salveaza(&Sesiune::noua("SRV", "SQL", "Ref", "")).unwrap();
        assert!(cale.starts_with(&d), "{}", cale.display());
        assert!(s.incarca("SRV", "Ref").unwrap().is_some());
        assert!(Sesiuni::in_director("../afara", d.clone()).is_err());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn redenumirea_pastreaza_progresul_si_cheia() {
        let d = std::env::temp_dir().join(format!("gmotion-redenumire-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        let mut x = Sesiune::noua("SRV", "SQL", "Ref", "2026-12-07T10:00:00Z");
        x.date
            .insert("revizuite".into(), serde_json::json!(["dbo.p"]));
        let cale = s.salveaza(&x).unwrap();
        assert_eq!(x.eticheta(), "Ref", "fara nume, se arata referinta");

        assert!(s
            .redenumeste("SRV", "Ref", "  Productie decembrie  ")
            .unwrap());
        let dupa = s.incarca("SRV", "Ref").unwrap().expect("sesiunea exista");
        assert_eq!(dupa.nume, "Productie decembrie", "numele se taie la capete");
        assert_eq!(dupa.eticheta(), "Productie decembrie");
        assert_eq!(dupa.date, x.date, "progresul ramane");
        assert_eq!(
            s.cale("SRV", "Ref"),
            cale,
            "numele nu e in cheie: fisierul nu se muta"
        );

        assert!(
            !s.redenumeste("SRV", "Nu-exista", "x").unwrap(),
            "o sesiune care nu exista nu se redenumeste"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// K-PLATFORMA-9 (auditul Kamikaze): `salveaza` scria peste un fisier
    /// care nu se poate citi (alta versiune, DPAPI dupa resetarea parolei),
    /// deci munca din el disparea fara urma. Acum il pune intai deoparte.
    #[test]
    fn salvarea_peste_o_sesiune_ilizibila_o_pune_deoparte() {
        let d = std::env::temp_dir().join(format!("gmotion-peste-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        let cale = s.salveaza(&Sesiune::noua("SRV", "SQL", "Ref", "")).unwrap();
        std::fs::write(&cale, b"MUNCA-DE-ALTA-VERSIUNE").unwrap();
        s.salveaza(&Sesiune::noua("SRV", "SQL", "Ref", "")).unwrap();
        assert!(
            s.incarca("SRV", "Ref").unwrap().is_some(),
            "cea noua e scrisa"
        );
        let copii: Vec<PathBuf> = std::fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.to_string_lossy().contains(".corupt-"))
            .collect();
        assert_eq!(copii.len(), 1, "{copii:?}");
        assert_eq!(std::fs::read(&copii[0]).unwrap(), b"MUNCA-DE-ALTA-VERSIUNE");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn o_sesiune_stricata_se_pune_deoparte_nu_se_suprascrie() {
        let d = std::env::temp_dir().join(format!("gmotion-corupt-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let s = Sesiuni::in_director("diff-obiecte", d.clone()).unwrap();
        assert_eq!(
            s.pune_deoparte("SRV", "Ref").unwrap(),
            None,
            "nimic de mutat"
        );
        let cale = s.salveaza(&Sesiune::noua("SRV", "SQL", "Ref", "")).unwrap();
        std::fs::write(&cale, b"stricat").unwrap();
        assert!(s.incarca("SRV", "Ref").is_err());
        let deoparte = s.pune_deoparte("SRV", "Ref").unwrap().expect("mutata");
        assert_eq!(std::fs::read(&deoparte).unwrap(), b"stricat");
        // marcaj de timp in nume: a doua sesiune ilizibila n-o acopera pe prima
        let nume = deoparte.to_string_lossy().into_owned();
        assert!(
            nume.contains(".corupt-") && nume.ends_with(".dat.bak"),
            "{nume}"
        );
        assert!(s.incarca("SRV", "Ref").unwrap().is_none(), "locul e liber");
        // K-PLATFORMA-8: a doua, in acelasi minut, nu o inlocuieste pe prima
        let cale = s.salveaza(&Sesiune::noua("SRV", "SQL", "Ref", "")).unwrap();
        std::fs::write(&cale, b"a doua").unwrap();
        let a_doua = s.pune_deoparte("SRV", "Ref").unwrap().expect("mutata");
        assert_ne!(a_doua, deoparte);
        assert_eq!(std::fs::read(&deoparte).unwrap(), b"stricat");
        assert_eq!(std::fs::read(&a_doua).unwrap(), b"a doua");
        // si nu apare in lista sesiunilor
        assert!(s.lista().unwrap().is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn slug_curata_si_e_stabil() {
        assert!(slug("Baza Mea").starts_with("baza-mea-"));
        assert!(slug("a/b\\c").starts_with("a-b-c-"));
        assert!(slug("---").starts_with("baza-"));
        assert!(slug("ÎmiPlace").starts_with("miplace-")); // diacritice-permise: date de test
                                                           // acelasi nume da mereu acelasi slug
        assert_eq!(slug("Baza1"), slug("Baza1"));
    }

    /// Regresie din audit: discriminantul era lungimea, deci perechile astea
    /// (nume distincte, aceeasi lungime) dadeau acelasi fisier.
    #[test]
    fn nume_diferite_nu_ajung_in_acelasi_fisier() {
        for (a, b) in [
            ("a/b", "a//b"),
            ("Prod.2024", "Prod_2024"),
            ("Baza_A", "baza-a"),
            ("Ăla", "Îla"), // diacritice-permise: date de test
        ] {
            assert_ne!(slug(a), slug(b), "{a:?} / {b:?}");
        }
    }

    #[test]
    fn slugul_nu_poate_iesi_din_director() {
        for n in ["../../etc/passwd", "..", "./..", "C:\\Windows"] {
            let s = slug(n);
            assert!(
                !s.contains('/') && !s.contains('\\') && !s.contains(".."),
                "{s}"
            );
        }
    }

    #[test]
    fn sesiunea_nu_are_loc_pentru_parola() {
        // Documentatie executabila: daca cineva adauga un camp de parola,
        // testul asta trebuie sa-l faca sa se opreasca si sa se intrebe de ce.
        let s = Sesiune::noua("SRV", "SQL", "Ref", "2026-11-17T00:00:00Z");
        let text = serde_json::to_string(&s).unwrap();
        for cuvant in ["parola", "password", "pwd", "secret"] {
            assert!(!text.contains(cuvant), "{cuvant} apare in sesiune: {text}");
        }
    }
}
