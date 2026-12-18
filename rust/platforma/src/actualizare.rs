//! Actualizarea: afla daca exista o versiune publicata mai noua, o descarca si
//! inlocuieste executabilele din directorul aplicatiei.
//!
//! **Se strica astfel:** exe-ul descarcat e trunchiat sau altul decat cel
//! publicat si inlocuieste unul bun; inlocuirea se opreste la jumatate si
//! lasa directorul fara exe; sau o versiune mai veche e luata drept „noua".
//! De-aia: manifestul e semnat ([`crate::semnatura`]), totul se descarca si
//! se verifica (semnatura, marime, SHA-256) inainte sa se atinga ceva, iar
//! inlocuirea are drum de intoarcere.
//!
//! Versiunile se publica de `.github/workflows/ultima-versiune.yml`, un
//! release pe versiune (tag `v4.78`): executabilele plus `versiune.json`
//! ([`Manifest`]) si semnatura lui, sub nume fixe.
//! Descarcarea e in program ([`Https`]: rustls cu radacinile Mozilla
//! incluse), ca sa mearga si pe Windows 7 / Server 2008 R2; pana la
//! 2026-12-16 trecea prin `curl.exe` al sistemului, care acolo lipseste.
//! Motivele: `JURNAL.md`, 2026-12-04 si 2026-12-16.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::eroare::{Eroare, Rezultat};

const TINTA: &str = "gmotion::platforma";

/// Unde sunt publicate versiunile, implicit: **ultimul release** al repo-ului
/// in care se lucreaza (`ultima-versiune.yml` publica in propriul repo, un
/// release pe versiune, cu tag `v4.78`). `releases/latest/download/<nume>` e
/// un link care arata mereu spre release-ul marcat „Latest", deci numele
/// fisierelor sunt fixe si nu mai au numar in ele.
///
/// Aplicatiile de pana la 4.78 au compilat in ele vechiul URL,
/// `releases/download/ultima/`; acolo workflow-ul tine mai departe aceleasi
/// patru fisiere, ca punte, pana cand nu mai e nicio instalare veche.
///
/// Trebuie sa fie public: aplicatia descarca fara autentificare.
pub const URL_IMPLICIT: &str = "https://github.com/QvBnM/GMotion-Agents/releases/latest/download";

/// Variabila care inlocuieste [`URL_IMPLICIT`]: pentru probe pe o sursa
/// locala (`file:///...`), fara GitHub.
pub const VAR_URL: &str = "GMOTION_ACTUALIZARE_URL";

/// Numele manifestului din release.
pub const MANIFEST: &str = "versiune.json";

/// Variabila care inlocuieste cheia publica a aplicatiei, ca testele sa poata
/// publica un release local semnat cu o cheie de proba. **Doar in build-urile
/// de depanare**: binarele publicate o ignora, altfel oricine ar putea pune
/// variabila ar ocoli semnatura.
pub const VAR_CHEIE: &str = "GMOTION_ACTUALIZARE_CHEIE";

/// Semnatura manifestului ([`crate::semnatura`]), langa el in release.
pub const SEMNATURA: &str = "versiune.json.sig";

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
    /// Data commit-ului, UTC, `2026-12-04T10:15:00Z`. Doar de afisat cand
    /// exista [`Manifest::numar`]: data o pune ceasul celui care face commit-ul,
    /// deci un singur commit cu data in viitor ar fi ingheatat actualizarile
    /// (audit Kamikaze, K-LIVRARE-2).
    pub data: String,
    /// Numarul versiunii: cate commit-uri are `main` pe prima linie (`git
    /// rev-list --count --first-parent`). Creste la fiecare PR unit si nu
    /// poate scadea, pentru ca `main` nu accepta force-push. Lipseste in
    /// manifestele publicate inainte de 2026-12-14.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numar: Option<u64>,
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
    /// Numele asset-ului de descarcat, daca difera de cheie
    /// (`gmotion-ui-612.exe`). **Manifestele de la 4.79 incolo nu-l mai pun**
    /// (un release pe versiune: asset-ul are chiar numele din manifest);
    /// ramane citit pentru manifestele de dinainte.
    /// Un nume cu numarul versiunii nu se inlocuieste
    /// niciodata, deci un manifest arata mereu spre fisiere care exista si se
    /// potrivesc; cu numele fix, cine actualiza in secundele publicarii lua
    /// exe nou cu manifest vechi si „amprenta nu se potriveste" (audit
    /// Kamikaze, K-LIVRARE-21). Lipseste in manifestele mai vechi: atunci
    /// se descarca dupa cheie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descarca: Option<String>,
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
            if let Some(d) = f.descarca.as_deref().filter(|d| !nume_valid(d)) {
                return Err(eroare_manifest(format!(
                    "nume de descarcare invalid pentru {nume}: {d:?}"
                )));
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

    /// Versiunea publicata, pentru om: `4.79`. Manifestele de dinainte de
    /// `numar` n-au ce arata, si atunci ramane commit-ul scurt.
    pub fn afisata(&self) -> String {
        self.numar
            .map_or_else(|| self.commit_scurt().to_string(), afisare)
    }
}

/// Numarul de build asa cum se scrie pentru om: 478 -> `4.78` (Mihai,
/// 2026-12-17). Continua numerotarea v3.4 a Python-ului din `mostenire/`.
/// Acelasi calcul ca `unelte/note-release.py --doar-versiune`, care numeste
/// release-ul: daca se schimba unul, se schimba amandoua. Comparatia
/// versiunilor ramane pe intregul [`Manifest::numar`]; punctul e doar pentru
/// ochi.
pub fn afisare(numar: u64) -> String {
    format!("{}.{:02}", numar / 100, numar % 100)
}

/// Versiunea binarului care ruleaza. `commit` si `data` le pune workflow-ul
/// la compilare (`GMOTION_COMMIT`, `GMOTION_DATA`); un binar compilat local
/// nu le are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versiune {
    pub pachet: &'static str,
    pub commit: Option<&'static str>,
    pub data: Option<&'static str>,
    /// [`Manifest::numar`] al versiunii care ruleaza (`GMOTION_NUMAR`).
    pub numar: Option<u64>,
}

impl Versiune {
    /// Numarul asa cum il vede omul: `4.78`. Un binar compilat local n-are
    /// numar (`GMOTION_NUMAR` il pune workflow-ul), si atunci ramane
    /// versiunea pachetului, `0.1.0`.
    pub fn afisata(&self) -> String {
        self.numar.map_or_else(|| self.pachet.to_string(), afisare)
    }

    /// Textul scurt: `4.78 a1b2c3d (2026-12-04)` sau `0.1.0` la un binar local.
    pub fn text(&self) -> String {
        let v = self.afisata();
        match (self.commit, self.data) {
            (Some(c), Some(d)) => format!("{v} {} ({})", scurt(c), d.get(..10).unwrap_or(d)),
            (Some(c), None) => format!("{v} {}", scurt(c)),
            _ => v,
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
        numar: option_env!("GMOTION_NUMAR").and_then(|n| n.parse().ok()),
    }
}

/// Ce s-a aflat comparand binarul cu ce e publicat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Ruleaza exact versiunea publicata.
    LaZi,
    /// Ruleaza o versiune mai noua decat cea publicata (workflow-ul n-a
    /// terminat inca). Nu se „actualizeaza" inapoi.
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
    // numarul, cand il au amandoua; data doar pentru binarele si manifestele
    // de dinainte de numar
    let mai_noua = match (curenta.numar, m.numar) {
        (Some(c), Some(p)) => c >= p,
        (Some(_), None) => true,
        (None, _) => curenta.data.is_some_and(|d| d >= m.data.as_str()),
    };
    if mai_noua {
        Verdict::MaiNouaDecatPublicata(m.clone())
    } else {
        Verdict::Noua(m.clone())
    }
}

/// Cum se aduce un URL. In program: [`Https`]; in teste, un fals din memorie.
pub trait Descarcator {
    /// Continutul URL-ului, ca text.
    fn text(&self, url: &str) -> Rezultat<String>;
    /// Scrie continutul URL-ului in `tinta`.
    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()>;
}

/// Plafonul unui text descarcat (manifestul si semnatura lui): cateva sute de
/// octeti in mod normal. Un raspuns mai mare nu e manifestul nostru.
pub const PLAFON_TEXT: u64 = 1 << 20;

/// Plafonul unui exe descarcat. Exe-urile publicate au zeci de MiB; un
/// raspuns care nu se mai termina nu umple discul (marimea exacta o
/// verifica apoi manifestul).
pub const PLAFON_FISIER: u64 = 512 << 20;

/// Cate incercari are o cerere care cade pe retea (conexiune, timp expirat,
/// 5xx). Ca `curl --retry 2` de dinainte.
const INCERCARI: u32 = 3;

/// Descarcarea din program: HTTPS cu TLS propriu (`rustls`, TLS 1.2 si 1.3)
/// si radacinile Mozilla incluse in exe (`webpki-roots`). Nu depinde de
/// SChannel-ul, de magazinul de certificate sau de `curl.exe` ale sistemului,
/// deci merge si pe Windows 7 / Server 2008 R2, unde niciunul nu ajunge
/// pana la GitHub (JURNAL.md, 2026-12-16).
///
/// Doar `https://`, si redirectionarile tot `https://` (GitHub trimite
/// exe-urile pe alt domeniu); `file://` se citeste de pe disc, pentru
/// probele locale (pe care [`url_baza`] le lasa doar la depanare). Proxy-ul
/// se ia din `ALL_PROXY` / `HTTPS_PROXY` / `HTTP_PROXY` (si `NO_PROXY`), ca
/// la curl; nu din setarile Windows.
#[derive(Debug, Clone, Copy, Default)]
pub struct Https;

impl Https {
    fn agent() -> ureq::Agent {
        use std::time::Duration;
        let tls = ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::Rustls)
            .root_certs(ureq::tls::RootCerts::WebPki)
            // `ring`, ales explicit: implicitul lui ureq e `aws-lc-rs`, care
            // cere cmake si NASM la compilare. rustls il marcheaza depreciat
            // doar pentru ca nu are schimb de chei post-cuantic; aici nu e
            // nimic secret (release public), iar ce se instaleaza e legat de
            // semnatura manifestului, nu de TLS.
            .unversioned_rustls_crypto_provider(std::sync::Arc::new({
                #[allow(deprecated)]
                let p = rustls::crypto::ring::default_provider();
                p
            }))
            .build();
        ureq::Agent::config_builder()
            .tls_config(tls)
            // si la fiecare redirectionare: un `Location: http://` se refuza
            .https_only(true)
            .max_redirects(5)
            .timeout_connect(Some(Duration::from_secs(15)))
            // fara date 60 de secunde: conexiunea e moarta, nu inceata
            .timeout_recv_response(Some(Duration::from_secs(60)))
            .timeout_per_read(Some(Duration::from_secs(60)))
            .timeout_global(Some(Duration::from_secs(900)))
            .user_agent(concat!("gmotion/", env!("CARGO_PKG_VERSION")))
            .build()
            .new_agent()
    }

    /// Aduce `url` si da corpul raspunsului, cel mult `plafon` octeti, lui
    /// `scrie`. Reincearca pe erorile de retea, nu si pe 4xx.
    fn ia(
        &self,
        url: &str,
        plafon: u64,
        scrie: &mut dyn FnMut(&mut dyn std::io::Read) -> std::io::Result<()>,
    ) -> Rezultat<()> {
        let gresit = |detaliu: String| Eroare::ActualizareDescarcare {
            url: url.to_string(),
            detaliu,
        };
        if let Some(rest) = schema(url, "file://") {
            let cale = cale_din_file(rest);
            let f = std::fs::File::open(&cale)
                .map_err(|e| gresit(format!("{}: {e}", cale.display())))?;
            return scrie(&mut std::io::Read::take(f, plafon + 1))
                .map_err(|e| gresit(e.to_string()));
        }
        if schema(url, "https://").is_none() {
            return Err(gresit(
                "doar adrese https:// (file:// doar pentru probe)".into(),
            ));
        }
        let agent = Self::agent();
        let mut ultima = String::new();
        for incercare in 1..=INCERCARI {
            if incercare > 1 {
                tracing::info!(target: TINTA, %url, incercare, eroare = %ultima, "reincerc descarcarea");
                std::thread::sleep(std::time::Duration::from_secs(u64::from(incercare)));
            }
            let e = match agent.get(url).call() {
                Ok(raspuns) => {
                    let mut corp = raspuns
                        .into_body()
                        .into_with_config()
                        .limit(plafon)
                        .reader();
                    match scrie(&mut corp) {
                        Ok(()) => return Ok(()),
                        Err(e) => ureq::Error::from(e),
                    }
                }
                Err(e) => e,
            };
            ultima = descrie(&e);
            if !trecatoare(&e) {
                return Err(gresit(ultima));
            }
        }
        Err(gresit(ultima))
    }
}

/// Erorile dupa care merita reincercat, ca la `curl --retry`: timp expirat,
/// conexiune rupta la jumatate, 408 / 429 / 5xx. Un nume care nu se rezolva,
/// o conexiune refuzata, un certificat respins sau un 404 nu se repara
/// asteptand.
fn trecatoare(e: &ureq::Error) -> bool {
    match e {
        ureq::Error::Timeout(_) => true,
        // doar o conexiune rupta la jumatate; un refuz sau un raspuns care
        // nu e TLS (`InvalidData`) ar da acelasi lucru si a doua oara
        ureq::Error::Io(e) => matches!(
            e.kind(),
            std::io::ErrorKind::TimedOut
                | std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::BrokenPipe
                | std::io::ErrorKind::UnexpectedEof
                | std::io::ErrorKind::Interrupted
        ),
        ureq::Error::StatusCode(c) => *c == 408 || *c == 429 || *c >= 500,
        _ => false,
    }
}

/// Textul unei erori ureq, cu ce poate face omul despre ea.
fn descrie(e: &ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(c) => format!("serverul a raspuns HTTP {c}"),
        ureq::Error::RequireHttpsOnly(u) => {
            format!("refuz adresa care nu e https:// ({u})")
        }
        ureq::Error::HostNotFound => "numele serverului nu se rezolva (fara retea sau DNS)".into(),
        ureq::Error::Timeout(t) => format!("timp expirat ({t})"),
        ureq::Error::TooManyRedirects => "prea multe redirectionari".into(),
        ureq::Error::BodyExceedsLimit(n) => format!("raspunsul depaseste {n} octeti"),
        alta => {
            let t = alta.to_string();
            if t.contains("peer certificate") {
                // radacinile sunt in exe: un proxy al firmei care
                // intercepteaza HTTPS cu certificatul lui ajunge aici
                format!("{t} (certificatul serverului nu e semnat de o autoritate cunoscuta: un proxy care intercepteaza HTTPS?)")
            } else {
                t
            }
        }
    }
}

/// Restul URL-ului dupa schema, daca o are (fara majuscule: `HTTPS://`).
fn schema<'a>(url: &'a str, s: &str) -> Option<&'a str> {
    url.get(..s.len())
        .filter(|p| p.eq_ignore_ascii_case(s))
        .map(|_| &url[s.len()..])
}

/// Calea dintr-un `file://`: `file:///tmp/x`, `file://localhost/tmp/x`,
/// `file:///C:/x` si `file://C:\x` (ce scriu testele pe Windows); `%20` si
/// celelalte escape-uri se decodeaza.
fn cale_din_file(rest: &str) -> PathBuf {
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let b = rest.as_bytes();
    // `/C:/...`: litera de disc dupa slash
    let rest = if b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' {
        &rest[1..]
    } else {
        rest
    };
    let b = rest.as_bytes();
    let mut octeti = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                octeti.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        octeti.push(b[i]);
        i += 1;
    }
    PathBuf::from(String::from_utf8_lossy(&octeti).into_owned())
}

impl Descarcator for Https {
    fn text(&self, url: &str) -> Rezultat<String> {
        let mut octeti = Vec::new();
        self.ia(url, PLAFON_TEXT, &mut |r| {
            octeti.clear();
            r.read_to_end(&mut octeti).map(|_| ())
        })?;
        if octeti.len() as u64 > PLAFON_TEXT {
            return Err(Eroare::ActualizareDescarcare {
                url: url.to_string(),
                detaliu: format!("raspunsul depaseste {PLAFON_TEXT} octeti"),
            });
        }
        String::from_utf8(octeti).map_err(|_| eroare_manifest("nu e text UTF-8".into()))
    }

    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()> {
        let mut scris = 0u64;
        let r = self.ia(url, PLAFON_FISIER, &mut |r| {
            // de la zero la fiecare incercare: o descarcare intrerupta nu
            // lasa jumatate de fisier in fata urmatoarei
            let mut f = std::fs::File::create(tinta)?;
            scris = std::io::copy(r, &mut f)?;
            f.sync_all()
        });
        if r.is_ok() && scris > PLAFON_FISIER {
            let _ = std::fs::remove_file(tinta);
            return Err(Eroare::ActualizareDescarcare {
                url: url.to_string(),
                detaliu: format!("raspunsul depaseste {PLAFON_FISIER} octeti"),
            });
        }
        if r.is_err() {
            let _ = std::fs::remove_file(tinta);
        }
        r
    }
}

/// URL-ul de baza: [`VAR_URL`] daca e pus, altfel [`URL_IMPLICIT`].
///
/// Doar `https://` (si `file://` in build-ul de depanare, pentru probe
/// locale); alta schema se refuza pe nume. Inainte, un `http://` trecea
/// tacut pana la descarcare (K-PLATFORMA-3).
pub fn url_baza() -> Rezultat<String> {
    let Some(u) = std::env::var(VAR_URL)
        .ok()
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty())
    else {
        return Ok(URL_IMPLICIT.to_string());
    };
    let are = |schema: &str| u.get(..schema.len()) == Some(schema);
    if are("https://") || (cfg!(debug_assertions) && are("file://")) {
        Ok(u)
    } else {
        Err(Eroare::ActualizareDescarcare {
            url: u,
            detaliu: format!("{VAR_URL} accepta doar adrese https://"),
        })
    }
}

/// Aduce manifestul publicat, ii verifica semnatura cu cheia aplicatiei
/// ([`crate::semnatura::CHEIE_PUBLICA`]) si il valideaza.
pub fn citeste_manifest(d: &dyn Descarcator, baza: &str) -> Rezultat<Manifest> {
    #[cfg(debug_assertions)]
    if let Some(cheie) = std::env::var(VAR_CHEIE)
        .ok()
        .filter(|k| !k.trim().is_empty())
    {
        return citeste_manifest_semnat(d, baza, &cheie);
    }
    citeste_manifest_semnat(d, baza, crate::semnatura::CHEIE_PUBLICA)
}

/// Ca [`citeste_manifest`], cu alta cheie publica (in teste). Fara
/// semnatura, amprentele din manifest leaga exe-ul doar de manifest: cine
/// poate scrie in release (un token scapat, un branch oarecare) publica orice
/// (audit Kamikaze, K-LIVRARE-4).
pub fn citeste_manifest_semnat(
    d: &dyn Descarcator,
    baza: &str,
    cheie_publica: &str,
) -> Rezultat<Manifest> {
    let text = d.text(&format!("{baza}/{MANIFEST}"))?;
    let semnatura = d.text(&format!("{baza}/{SEMNATURA}"))?;
    crate::semnatura::verifica(
        text.as_bytes(),
        &semnatura,
        cheie_publica,
        crate::semnatura::SPATIU,
    )
    .map_err(|detaliu| Eroare::ActualizareVerificare {
        fisier: MANIFEST.to_string(),
        detaliu: format!("semnatura nu se verifica ({detaliu})"),
    })?;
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
/// atinge nimic. Apoi se sterg `.vechi`-urile ramase de data trecuta, pentru
/// toate. Apoi, pe rand: vechiul se redenumeste `.vechi`, noul ii ia locul;
/// daca un fisier cade, toate cele inlocuite deja se pun inapoi.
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
    let exe = cheie_exe(m, exe, cfg!(windows))?;
    let _lacat = lacat_director(director)?;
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
            let publicat = &m.fisiere[nume.as_str()];
            let url = format!("{baza}/{}", publicat.descarca.as_deref().unwrap_or(nume));
            tracing::info!(target: TINTA, %url, "descarc");
            d.fisier(&url, &nou)?;
            verifica_fisier(&nou, nume, publicat)?;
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

    // 2. ce a ramas de data trecuta (`.vechi`) se sterge pentru toate
    // fisierele inainte sa se inlocuiasca vreunul: un `gmotion.exe.vechi`
    // care inca ruleaza intr-un terminal oprea actualizarea dupa ce
    // `gmotion-ui.exe` era deja nou (audit Kamikaze, K-LIVRARE-7)
    let sterge_noi = |noi: &[(PathBuf, PathBuf)]| {
        for (nou, _) in noi {
            let _ = std::fs::remove_file(nou);
        }
    };
    for (_, tinta) in &noi {
        let vechi = cu_sufix(tinta, SUFIX_VECHI);
        if vechi.exists() {
            if let Err(e) = std::fs::remove_file(&vechi) {
                sterge_noi(&noi);
                tracing::warn!(target: TINTA, cale = %vechi.display(), eroare = %e, "actualizarea oprita inainte de inlocuire");
                return Err(Eroare::ActualizareInlocuire {
                    cale: vechi.display().to_string(),
                    detaliu: e.to_string(),
                });
            }
        }
    }

    // 3. inlocuire; daca una cade, cele deja inlocuite se pun inapoi, ca sa
    // nu ramana versiuni amestecate
    let mut fisiere: Vec<PathBuf> = Vec::new();
    for (i, (nou, tinta)) in noi.iter().enumerate() {
        pe_pas(PasActualizare::Inlocuiesc {
            nume: tinta
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default(),
            facute: i,
            din,
        });
        if let Err(e) = inlocuieste(nou, tinta) {
            for t in fisiere.iter().rev() {
                pune_inapoi(t);
            }
            sterge_noi(&noi[i + 1..]);
            tracing::warn!(target: TINTA, eroare = %e, "actualizarea intoarsa: vechile executabile sunt la loc");
            return Err(e);
        }
        tracing::info!(target: TINTA, cale = %tinta.display(), "inlocuit");
        fisiere.push(tinta.clone());
    }
    pe_pas(PasActualizare::Gata { din });
    Ok(Inlocuite { fisiere })
}

/// Fisierul de lacat din directorul aplicatiei, tinut cat dureaza o
/// actualizare (si o curatare).
const LACAT: &str = ".gmotion-actualizare.lacat";

/// Lacatul exclusiv al directorului aplicatiei. Doua instante care
/// actualizau deodata scriau in acelasi `<exe>.nou`: pe Linux una putea
/// redenumi in loc un fisier pe care cealalta inca il scria (K-PLATFORMA-7).
/// A doua se opreste cu `GM-PLAT-015`, fara sa astepte si fara sa atinga
/// nimic. Lacatul e al sistemului: cade singur cand procesul moare.
fn lacat_director(director: &Path) -> Rezultat<std::fs::File> {
    let cale = director.join(LACAT);
    let gresit = |detaliu: String| Eroare::ActualizareInlocuire {
        cale: cale.display().to_string(),
        detaliu,
    };
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&cale)
        .map_err(|e| gresit(e.to_string()))?;
    match f.try_lock() {
        Ok(()) => Ok(f),
        Err(std::fs::TryLockError::WouldBlock) => Err(gresit(
            "alt GMotion actualizeaza acum acest director; incearca dupa ce termina".into(),
        )),
        Err(std::fs::TryLockError::Error(e)) => Err(gresit(e.to_string())),
    }
}

/// Numele exe-ului care ruleaza, asa cum e cheia lui in manifest.
///
/// Pe Windows (`fara_majuscule`) `GMotion-UI.exe` e acelasi fisier cu
/// `gmotion-ui.exe`, deci se potriveste fara majuscule. Un exe redenumit
/// (`gmotion-ui (1).exe`, al doilea download din browser) nu se ghiceste:
/// `GM-PLAT-017` spune ca numele e de vina, nu release-ul (K-PLATFORMA-6).
/// Un nume publicat de obicei care lipseste din manifest ramane `GM-PLAT-013`.
fn cheie_exe<'a>(m: &'a Manifest, exe: &str, fara_majuscule: bool) -> Rezultat<&'a str> {
    let potrivit = m
        .fisiere
        .keys()
        .find(|n| n.as_str() == exe || (fara_majuscule && n.eq_ignore_ascii_case(exe)));
    if let Some(n) = potrivit {
        return Ok(n.as_str());
    }
    let obisnuit = ["gmotion-ui.exe", "gmotion.exe", "gmotion-ui", "gmotion"]
        .iter()
        .any(|n| *n == exe || (fara_majuscule && n.eq_ignore_ascii_case(exe)));
    if obisnuit {
        return Err(eroare_manifest(format!(
            "versiunea publicata nu contine {exe}"
        )));
    }
    Err(Eroare::ActualizareNumeExe {
        nume: exe.to_string(),
        publicate: m.fisiere.keys().cloned().collect::<Vec<_>>().join(", "),
    })
}

/// Sterge ce a ramas de la o actualizare trecuta (`*.vechi`, `*.nou`) pentru
/// fisierele din `nume`. Erorile se ignora: un `.vechi` care inca ruleaza se
/// sterge data viitoare. Intoarce cate s-au sters.
pub fn curata(director: &Path, nume: &[&str]) -> usize {
    // alta instanta actualizeaza acum: `.nou`-ul ei nu e un rest
    let Ok(_lacat) = lacat_director(director) else {
        return 0;
    };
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

/// Intoarce o inlocuire facuta: `.vechi` la loc, iar daca n-a existat unul
/// (fisierul era nou), fisierul adus se sterge.
fn pune_inapoi(tinta: &Path) {
    let vechi = cu_sufix(tinta, SUFIX_VECHI);
    if vechi.exists() {
        let _ = std::fs::remove_file(tinta);
        if let Err(e) = std::fs::rename(&vechi, tinta) {
            tracing::error!(target: TINTA, cale = %tinta.display(), eroare = %e, "nu pot pune inapoi executabilul vechi");
        }
    } else {
        let _ = std::fs::remove_file(tinta);
    }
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

/// `AAAA-LL-ZZTHH:MM:SSZ`, cu luna, ziua si ora in limite: forma singura
/// lasa sa treaca `9999-99-99T99:99:99Z`.
fn data_valida(d: &str) -> bool {
    let b = d.as_bytes();
    let forma = b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        });
    let nr = |de: usize, la: usize| d[de..la].parse::<u32>().unwrap_or(u32::MAX);
    forma
        && (1..=12).contains(&nr(5, 7))
        && (1..=31).contains(&nr(8, 10))
        && nr(11, 13) < 24
        && nr(14, 16) < 60
        && nr(17, 19) < 60
}

fn eroare_manifest(detaliu: String) -> Eroare {
    Eroare::ActualizareManifest { detaliu }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn manifest(nume: &[&str]) -> Manifest {
        Manifest {
            format: 1,
            commit: "b".repeat(40),
            branch: "main".into(),
            data: "2026-12-15T10:00:00Z".into(),
            numar: None,
            mesaj: String::new(),
            fisiere: nume
                .iter()
                .map(|n| {
                    (
                        n.to_string(),
                        FisierPublicat {
                            marime: 1,
                            sha256: "0".repeat(64),
                            descarca: None,
                        },
                    )
                })
                .collect(),
        }
    }

    /// Formele de `file://` pe care le scriu testele si oamenii, pe Linux si
    /// pe Windows; `%20` se decodeaza, un `%` fara cifre ramane.
    #[test]
    fn calea_din_file_url() {
        for (rest, cale) in [
            ("/tmp/rel/x.json", "/tmp/rel/x.json"),
            ("localhost/tmp/x", "/tmp/x"),
            ("/C:/Users/m/x.exe", "C:/Users/m/x.exe"),
            ("C:\\Users\\m\\x.exe", "C:\\Users\\m\\x.exe"),
            ("/tmp/cu%20spatiu/x", "/tmp/cu spatiu/x"),
            ("/tmp/100%/x%2", "/tmp/100%/x%2"),
        ] {
            assert_eq!(cale_din_file(rest), PathBuf::from(cale), "{rest}");
        }
        assert_eq!(schema("HTTPS://x", "https://"), Some("x"));
        assert_eq!(schema("http://x", "https://"), None);
    }

    /// K-PLATFORMA-6: pe Windows `GMotion-UI.exe` e acelasi fisier cu
    /// `gmotion-ui.exe`; un nume redenumit spune ca numele e de vina.
    #[test]
    fn numele_exe_se_potriveste_fara_majuscule_pe_windows() {
        let m = manifest(&["gmotion-ui.exe", "gmotion.exe"]);
        assert_eq!(
            cheie_exe(&m, "GMotion-UI.exe", true).ok(),
            Some("gmotion-ui.exe")
        );
        assert_eq!(
            cheie_exe(&m, "gmotion.exe", false).ok(),
            Some("gmotion.exe")
        );
        let e = cheie_exe(&m, "GMotion-UI.exe", false).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-017");
        let e = cheie_exe(&m, "gmotion-ui (1).exe", true).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-017");
        assert!(e.to_string().contains("gmotion-ui (1).exe"), "{e}");
        assert!(e.to_string().contains("gmotion-ui.exe, gmotion.exe"), "{e}");
        // un nume publicat de obicei, lipsa din manifest: vina e a release-ului
        let e = cheie_exe(&manifest(&["gmotion.exe"]), "gmotion-ui.exe", true).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-013");
    }
}
