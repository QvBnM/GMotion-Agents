//! Actualizarea: afla daca exista o versiune publicata mai noua, o descarca si
//! inlocuieste executabilele din directorul aplicatiei.
//!
//! **Se strica astfel:** exe-ul descarcat e trunchiat sau altul decat cel
//! publicat si inlocuieste unul bun; inlocuirea se opreste la jumatate si
//! lasa directorul fara exe; sau o versiune mai veche e luata drept „noua".
//! De-aia: totul se descarca si se verifica (marime, SHA-256) inainte sa se
//! atinga ceva, iar inlocuirea are drum de intoarcere.
//!
//! Versiunile se publica de `.github/workflows/ultima-versiune.yml` in
//! release-ul `ultima`: executabilele plus `versiune.json` ([`Manifest`]).
//! Descarcarea trece prin `curl` al sistemului (pe Windows 10+ e in
//! `System32`), nu printr-o biblioteca HTTP: motivul e in `JURNAL.md`,
//! 2026-12-04.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::eroare::{Eroare, Rezultat};

const TINTA: &str = "gmotion::platforma";

/// Unde sunt publicate versiunile, implicit: release-ul `ultima` din repo-ul in
/// care se lucreaza (`ultima-versiune.yml` publica in propriul repo). Trebuie
/// sa fie public: aplicatia descarca fara autentificare.
pub const URL_IMPLICIT: &str = "https://github.com/QvBnM/GMotion-Agents/releases/download/ultima";

/// Variabila care inlocuieste [`URL_IMPLICIT`]: pentru probe pe o sursa
/// locala (`file:///...`), fara GitHub.
pub const VAR_URL: &str = "GMOTION_ACTUALIZARE_URL";

/// Numele manifestului din release.
pub const MANIFEST: &str = "versiune.json";

/// Formatul de manifest pe care il intelege aceasta versiune.
pub const FORMAT_MANIFEST: u32 = 1;

/// Sufixul fisierului descarcat, inainte de inlocuire.
const SUFIX_NOU: &str = "nou";
/// Sufixul exe-ului inlocuit: pe Windows exe-ul care ruleaza nu se poate
/// sterge, doar redenumi. Se sterge la pornirea urmatoare ([`curata`]).
const SUFIX_VECHI: &str = "vechi";

/// Ce e publicat: `versiune.json` din release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// Commit-ul complet din care s-au compilat executabilele.
    pub commit: String,
    pub branch: String,
    /// Data commit-ului, UTC, `2026-12-04T10:15:00Z`: compara lexicografic.
    pub data: String,
    /// Prima linie a mesajului de commit.
    #[serde(default)]
    pub mesaj: String,
    /// Numele fisierului (`gmotion-ui.exe`) -> marime si amprenta.
    pub fisiere: BTreeMap<String, FisierPublicat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FisierPublicat {
    pub marime: u64,
    /// SHA-256, hex cu litere mici.
    pub sha256: String,
}

impl Manifest {
    /// Citeste si valideaza manifestul. Un manifest de alt format, cu nume de
    /// fisier care ar iesi din director sau cu amprente stricate e refuzat.
    pub fn din_json(text: &str) -> Rezultat<Self> {
        let m: Manifest = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| eroare_manifest(format!("nu e JSON valid: {e}")))?;
        if m.format != FORMAT_MANIFEST {
            return Err(eroare_manifest(format!(
                "format {} necunoscut (aceasta versiune citeste {FORMAT_MANIFEST}); descarca de mana ultima versiune",
                m.format
            )));
        }
        if m.commit.len() < 7 || !m.commit.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(eroare_manifest(format!("commit invalid: {:?}", m.commit)));
        }
        if !data_valida(&m.data) {
            return Err(eroare_manifest(format!("data invalida: {:?}", m.data)));
        }
        if m.fisiere.is_empty() {
            return Err(eroare_manifest("nu contine niciun fisier".into()));
        }
        for (nume, f) in &m.fisiere {
            if !nume_valid(nume) {
                return Err(eroare_manifest(format!("nume de fisier invalid: {nume:?}")));
            }
            if f.sha256.len() != 64
                || !f
                    .sha256
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
            {
                return Err(eroare_manifest(format!("amprenta invalida pentru {nume}")));
            }
        }
        Ok(m)
    }

    /// Commit-ul scurt, pentru afisare.
    pub fn commit_scurt(&self) -> &str {
        scurt(&self.commit)
    }
}

/// Versiunea binarului care ruleaza. `commit` si `data` le pune workflow-ul
/// la compilare (`GMOTION_COMMIT`, `GMOTION_DATA`); un binar compilat local
/// nu le are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versiune {
    pub pachet: &'static str,
    pub commit: Option<&'static str>,
    pub data: Option<&'static str>,
}

impl Versiune {
    /// Textul scurt: `0.1.0 a1b2c3d (2026-12-04)` sau `0.1.0` la un binar local.
    pub fn text(&self) -> String {
        match (self.commit, self.data) {
            (Some(c), Some(d)) => format!(
                "{} {} ({})",
                self.pachet,
                scurt(c),
                d.get(..10).unwrap_or(d)
            ),
            (Some(c), None) => format!("{} {}", self.pachet, scurt(c)),
            _ => self.pachet.to_string(),
        }
    }

    /// `true` pentru un binar publicat de workflow (stie din ce commit vine).
    pub fn publicata(&self) -> bool {
        self.commit.is_some()
    }
}

/// Versiunea acestui binar.
pub fn versiune_curenta() -> Versiune {
    Versiune {
        pachet: env!("CARGO_PKG_VERSION"),
        commit: option_env!("GMOTION_COMMIT").filter(|c| !c.is_empty()),
        data: option_env!("GMOTION_DATA").filter(|d| !d.is_empty()),
    }
}

/// Ce s-a aflat comparand binarul cu ce e publicat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Ruleaza exact versiunea publicata.
    LaZi,
    /// Ruleaza o versiune mai noua decat cea publicata (workflow-ul n-a
    /// terminat inca, sau un binar publicat de pe alt branch). Nu se
    /// „actualizeaza" inapoi.
    MaiNouaDecatPublicata(Manifest),
    /// Exista o versiune publicata mai noua.
    Noua(Manifest),
    /// Binar compilat local: nu se stie din ce commit. Se poate actualiza,
    /// dar doar la cerere explicita, nu la anunt.
    Local(Manifest),
}

/// Compara versiunea care ruleaza cu manifestul publicat.
pub fn compara(curenta: &Versiune, m: &Manifest) -> Verdict {
    let Some(commit) = curenta.commit else {
        return Verdict::Local(m.clone());
    };
    if commit.eq_ignore_ascii_case(&m.commit) {
        return Verdict::LaZi;
    }
    match curenta.data {
        Some(d) if d >= m.data.as_str() => Verdict::MaiNouaDecatPublicata(m.clone()),
        _ => Verdict::Noua(m.clone()),
    }
}

/// Cum se aduce un URL. In program: [`Curl`]; in teste, un fals din memorie.
pub trait Descarcator {
    /// Continutul URL-ului, ca text.
    fn text(&self, url: &str) -> Rezultat<String>;
    /// Scrie continutul URL-ului in `tinta`.
    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()>;
}

/// Descarcarea prin `curl` al sistemului.
#[derive(Debug, Clone, Copy, Default)]
pub struct Curl;

impl Curl {
    fn comanda(&self) -> std::process::Command {
        // Pe Windows, calea completa: `Command::new("curl")` cauta intai in
        // directorul aplicatiei, deci un `curl.exe` pus langa exe ar rula in
        // locul celui din sistem.
        #[cfg(windows)]
        let mut c = {
            let sistem = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            let cale = PathBuf::from(sistem).join("System32").join("curl.exe");
            let mut c = std::process::Command::new(cale);
            // fara fereastra de consola care clipeste din aplicatia grafica
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000);
            c
        };
        #[cfg(not(windows))]
        let mut c = std::process::Command::new("curl");
        c.args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--retry",
            "2",
            "--connect-timeout",
            "15",
            "--max-time",
            "900",
        ]);
        c.stdin(std::process::Stdio::null());
        c
    }

    fn ruleaza(&self, url: &str, mut c: std::process::Command) -> Rezultat<Vec<u8>> {
        let iesire = c.output().map_err(|e| Eroare::ActualizareDescarcare {
            url: url.to_string(),
            detaliu: format!("nu pot porni curl: {e}"),
        })?;
        if !iesire.status.success() {
            let err = String::from_utf8_lossy(&iesire.stderr);
            return Err(Eroare::ActualizareDescarcare {
                url: url.to_string(),
                detaliu: format!(
                    "curl a iesit cu {}: {}",
                    iesire
                        .status
                        .code()
                        .map_or("semnal".to_string(), |c| c.to_string()),
                    err.trim()
                ),
            });
        }
        Ok(iesire.stdout)
    }
}

impl Descarcator for Curl {
    fn text(&self, url: &str) -> Rezultat<String> {
        let mut c = self.comanda();
        c.arg(url);
        let octeti = self.ruleaza(url, c)?;
        String::from_utf8(octeti).map_err(|_| eroare_manifest("nu e text UTF-8".into()))
    }

    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()> {
        let mut c = self.comanda();
        c.arg("--output").arg(tinta).arg(url);
        self.ruleaza(url, c).map(|_| ())
    }
}

/// URL-ul de baza: [`VAR_URL`] daca e pus, altfel [`URL_IMPLICIT`].
pub fn url_baza() -> String {
    std::env::var(VAR_URL)
        .ok()
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| URL_IMPLICIT.to_string())
}

/// Aduce si valideaza manifestul publicat.
pub fn citeste_manifest(d: &dyn Descarcator, baza: &str) -> Rezultat<Manifest> {
    let url = format!("{baza}/{MANIFEST}");
    let text = d.text(&url)?;
    let m = Manifest::din_json(&text)?;
    tracing::info!(target: TINTA, commit = m.commit_scurt(), branch = %m.branch, data = %m.data, "versiunea publicata");
    Ok(m)
}

/// Ce s-a inlocuit la o actualizare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inlocuite {
    pub fisiere: Vec<PathBuf>,
}

/// Descarca si pune in `director` versiunea din manifest.
///
/// `exe` e numele executabilului care ruleaza (`gmotion-ui.exe`): trebuie sa
/// fie in manifest. Celelalte fisiere din manifest se inlocuiesc doar daca
/// exista deja in director — nu se aduce ce n-a cerut nimeni.
///
/// Ordinea: toate se descarca si se verifica intai; daca unul cade, nu se
/// atinge nimic. Apoi, pe rand: vechiul se redenumeste `.vechi`, noul ii ia
/// locul; daca a doua redenumire cade, vechiul se pune inapoi.
pub fn aplica(
    d: &dyn Descarcator,
    baza: &str,
    m: &Manifest,
    director: &Path,
    exe: &str,
) -> Rezultat<Inlocuite> {
    aplica_cu_pasi(d, baza, m, director, exe, &|_| {})
}

/// Un pas al actualizarii, pentru cine arata progresul. `din` e cate fisiere
/// are de luat cu totul, `facute` cate s-au terminat inainte de pasul asta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasActualizare<'a> {
    Descarc {
        nume: &'a str,
        facute: usize,
        din: usize,
    },
    Inlocuiesc {
        nume: &'a str,
        facute: usize,
        din: usize,
    },
    Gata {
        din: usize,
    },
}

/// Ca [`aplica`], dar spune pe unde a ajuns: fara asta, fereastra sta cu un
/// text fix cat se descarca si pare blocata (Mihai, 2026-12-07: „sa vad ca se
/// intampla ceva"). `pe_pas` e chemat pe firul care actualizeaza, nu pe cel
/// al ferestrei.
pub fn aplica_cu_pasi(
    d: &dyn Descarcator,
    baza: &str,
    m: &Manifest,
    director: &Path,
    exe: &str,
    pe_pas: &dyn Fn(PasActualizare<'_>),
) -> Rezultat<Inlocuite> {
    if !m.fisiere.contains_key(exe) {
        return Err(eroare_manifest(format!(
            "versiunea publicata nu contine {exe}"
        )));
    }
    let de_luat: Vec<&String> = m
        .fisiere
        .keys()
        .filter(|n| n.as_str() == exe || director.join(n).exists())
        .collect();

    // 1. descarcare si verificare, fara sa se atinga nimic
    let mut noi: Vec<(PathBuf, PathBuf)> = Vec::new();
    let din = de_luat.len();
    let rezultat = (|| {
        for (i, nume) in de_luat.iter().enumerate() {
            pe_pas(PasActualizare::Descarc {
                nume,
                facute: i,
                din,
            });
            let tinta = director.join(nume);
            let nou = cu_sufix(&tinta, SUFIX_NOU);
            noi.push((nou.clone(), tinta));
            let url = format!("{baza}/{nume}");
            tracing::info!(target: TINTA, %url, "descarc");
            d.fisier(&url, &nou)?;
            verifica_fisier(&nou, nume, &m.fisiere[nume.as_str()])?;
        }
        Ok(())
    })();
    if let Err(e) = rezultat {
        for (nou, _) in &noi {
            let _ = std::fs::remove_file(nou);
        }
        tracing::warn!(target: TINTA, eroare = %e, "actualizarea oprita inainte de inlocuire");
        return Err(e);
    }

    // 2. inlocuire
    let mut fisiere = Vec::new();
    for (i, (nou, tinta)) in noi.into_iter().enumerate() {
        pe_pas(PasActualizare::Inlocuiesc {
            nume: tinta
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default(),
            facute: i,
            din,
        });
        inlocuieste(&nou, &tinta)?;
        tracing::info!(target: TINTA, cale = %tinta.display(), "inlocuit");
        fisiere.push(tinta);
    }
    pe_pas(PasActualizare::Gata { din });
    Ok(Inlocuite { fisiere })
}

/// Sterge ce a ramas de la o actualizare trecuta (`*.vechi`, `*.nou`) pentru
/// fisierele din `nume`. Erorile se ignora: un `.vechi` care inca ruleaza se
/// sterge data viitoare. Intoarce cate s-au sters.
pub fn curata(director: &Path, nume: &[&str]) -> usize {
    let mut sterse = 0;
    for n in nume {
        for sufix in [SUFIX_VECHI, SUFIX_NOU] {
            let c = cu_sufix(&director.join(n), sufix);
            if c.exists() && std::fs::remove_file(&c).is_ok() {
                tracing::debug!(target: TINTA, cale = %c.display(), "sters dupa actualizare");
                sterse += 1;
            }
        }
    }
    sterse
}

/// SHA-256 al unui fisier, hex cu litere mici.
pub fn amprenta(cale: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(cale)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn verifica_fisier(cale: &Path, nume: &str, asteptat: &FisierPublicat) -> Rezultat<()> {
    let gresit = |detaliu: String| Eroare::ActualizareVerificare {
        fisier: nume.to_string(),
        detaliu,
    };
    let marime = std::fs::metadata(cale)
        .map_err(|e| gresit(format!("nu pot citi ce s-a descarcat: {e}")))?
        .len();
    if marime != asteptat.marime {
        return Err(gresit(format!(
            "are {marime} octeti, publicat {} (descarcare intrerupta?)",
            asteptat.marime
        )));
    }
    let sha = amprenta(cale).map_err(|e| gresit(format!("nu pot citi ce s-a descarcat: {e}")))?;
    if sha != asteptat.sha256 {
        return Err(gresit(
            "amprenta SHA-256 nu se potriveste cu cea publicata".into(),
        ));
    }
    Ok(())
}

fn inlocuieste(nou: &Path, tinta: &Path) -> Rezultat<()> {
    let gresit = |e: std::io::Error| Eroare::ActualizareInlocuire {
        cale: tinta.display().to_string(),
        detaliu: e.to_string(),
    };
    let vechi = cu_sufix(tinta, SUFIX_VECHI);
    if vechi.exists() {
        // ramas de data trecuta; daca inca ruleaza, nu se poate sterge
        if let Err(e) = std::fs::remove_file(&vechi) {
            let _ = std::fs::remove_file(nou);
            return Err(gresit(e));
        }
    }
    let avea_vechi = tinta.exists();
    if avea_vechi {
        if let Err(e) = std::fs::rename(tinta, &vechi) {
            let _ = std::fs::remove_file(nou);
            return Err(gresit(e));
        }
    }
    if let Err(e) = std::fs::rename(nou, tinta) {
        if avea_vechi {
            let _ = std::fs::rename(&vechi, tinta);
        }
        let _ = std::fs::remove_file(nou);
        return Err(gresit(e));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(tinta, std::fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

fn cu_sufix(cale: &Path, sufix: &str) -> PathBuf {
    let mut s = cale.as_os_str().to_owned();
    s.push(".");
    s.push(sufix);
    PathBuf::from(s)
}

fn scurt(commit: &str) -> &str {
    &commit[..commit.len().min(7)]
}

/// Nume de fisier simplu: fara separatori de cale, fara `..`, fara spatii.
fn nume_valid(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && !n.starts_with('.')
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

/// `AAAA-LL-ZZTHH:MM:SSZ`, ca sa se poata compara lexicografic.
fn data_valida(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

fn eroare_manifest(detaliu: String) -> Eroare {
    Eroare::ActualizareManifest { detaliu }
}
