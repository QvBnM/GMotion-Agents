//! Unde stau datele aplicatiei pe disc.
//!
//! **Se strica astfel:** sesiuni care se scriu unde nu trebuie, sau nu se mai
//! gasesc dupa o actualizare. Pe Windows, `%APPDATA%` e locul corect; daca
//! lipseste (serviciu, cont fara profil), nu inventam o cale ci raportam
//! `GM-PLAT-001`.
//!
//! Fara dependinta de un crate de directoare: doua variabile de mediu si o
//! regula simpla sunt mai putin decat costul unei dependinte in plus.

use std::path::PathBuf;

use crate::eroare::{Eroare, Rezultat};

/// Numele directorului aplicatiei, sub directorul de date al utilizatorului.
const NUME_APP: &str = "GMotion";

/// Radacina datelor aplicatiei.
///
/// Windows: `%APPDATA%\GMotion`.
/// Altundeva (dezvoltare): `$XDG_DATA_HOME/gmotion` sau `$HOME/.local/share/gmotion`.
///
/// O cale relativa din mediu e refuzata (`GMOTION_DIR_DATE`, `APPDATA`) sau
/// ignorata (`XDG_DATA_HOME`, cum cere specificatia XDG): altfel datele ar
/// depinde de directorul din care e pornit programul. Gasit la audit.
pub fn director_date() -> Rezultat<PathBuf> {
    let absoluta = |v: String| {
        let p = PathBuf::from(v);
        if p.is_absolute() {
            Ok(p)
        } else {
            Err(Eroare::DirectorDate)
        }
    };
    if let Ok(suprascris) = std::env::var("GMOTION_DIR_DATE") {
        if !suprascris.is_empty() {
            return absoluta(suprascris);
        }
    }
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").map_err(|_| Eroare::DirectorDate)?;
        if appdata.is_empty() {
            return Err(Eroare::DirectorDate);
        }
        Ok(absoluta(appdata)?.join(NUME_APP))
    }
    #[cfg(not(windows))]
    {
        let _ = NUME_APP;
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() && PathBuf::from(&xdg).is_absolute() {
                return Ok(PathBuf::from(xdg).join("gmotion"));
            }
        }
        let home = std::env::var("HOME").map_err(|_| Eroare::DirectorDate)?;
        if home.is_empty() {
            return Err(Eroare::DirectorDate);
        }
        Ok(absoluta(home)?.join(".local/share/gmotion"))
    }
}

/// Scrie un fisier atomic: intai alaturi, apoi redenumit peste. O cadere la
/// jumatatea scrierii lasa fisierul vechi intreg, nu unul trunchiat (care, la
/// configurare, ar bloca orice comanda). Gasit la audit.
///
/// Numele temporar e unic pe proces si pe apel: doua scrieri simultane (cli si
/// fereastra pe aceeasi sesiune) nu-si mai calca fisierul temporar. Datele se
/// duc pe disc (`sync_all`) inainte de redenumire, altfel o cadere de curent
/// putea lasa fisierul nou gol. Pe Unix fisierul e doar al utilizatorului
/// (0600): sesiunea e in clar acolo (F-B7).
///
/// Tinta existenta trebuie sa fie fisier obisnuit: `rename` inlocuia orice,
/// deci un link simbolic devenea fisier, iar `/dev/null` (ca root) devenea
/// fisier obisnuit pentru tot sistemul. Temporarul se creeaza exclusiv
/// (`create_new`, care nu urmeaza un link pus dinainte) (K-CLI-03).
pub fn scrie_atomic(cale: &std::path::Path, date: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Ok(m) = std::fs::symlink_metadata(cale) {
        if !m.file_type().is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "tinta exista si nu e fisier obisnuit (link, director sau fisier special); \
                 alege alta cale",
            ));
        }
    }
    static CONTOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CONTOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temporar = cale.with_extension(format!("tmp-gmotion-{}-{n}", std::process::id()));
    let scrie = || -> std::io::Result<()> {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.open(&temporar)?;
        f.write_all(date)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&temporar, cale)
    };
    scrie().inspect_err(|_e| {
        let _ = std::fs::remove_file(&temporar);
    })
}

/// Directorul sesiunilor unui modul: `<date>/sesiuni/<modul>`.
///
/// Spatiul de nume per modul e deliberat si e **o corectura** fata de versiunea
/// Python, unde cheia de sesiune era doar numele bazei de referinta
/// (`<slug>.dat`). Cu patru module, doua care lucreaza pe aceeasi baza isi
/// suprascriau reciproc progresul.
pub fn director_sesiuni(modul: &str) -> Rezultat<PathBuf> {
    crate::eroare::valideaza_identificator(modul)?;
    Ok(director_date()?.join("sesiuni").join(modul))
}

/// Fisierul de configurare: `<date>/configurare.json`.
pub fn cale_configurare() -> Rezultat<PathBuf> {
    Ok(director_date()?.join("configurare.json"))
}

/// Directorul de jurnale: `<date>/jurnale`.
pub fn director_jurnale() -> Rezultat<PathBuf> {
    Ok(director_date()?.join("jurnale"))
}

#[cfg(test)]
mod teste {
    use super::*;

    /// K-CLI-03 (auditul Kamikaze): `instantaneu -o` scria prin temporar cu
    /// nume fix + `rename`, deci inlocuia orice tinta (un link devenea fisier,
    /// `/dev/null` ca root devenea fisier obisnuit), iar un temporar pus
    /// dinainte ca link era urmat. Acum tot ce scrie GMotion trece pe aici.
    #[cfg(unix)]
    #[test]
    fn scrierea_atomica_nu_inlocuieste_un_link_si_nu_scrie_prin_temporar() {
        let d = std::env::temp_dir().join(format!("gmotion-k-cli-03-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).unwrap();
        let victima = d.join("victima.txt");
        std::fs::write(&victima, "neatins").unwrap();
        // tinta e un link: se refuza, linkul si tinta lui raman
        let link = d.join("link.json");
        std::os::unix::fs::symlink(&victima, &link).unwrap();
        assert!(scrie_atomic(&link, b"x").is_err());
        assert!(std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(std::fs::read_to_string(&victima).unwrap(), "neatins");
        // un director nu e nici el o tinta
        assert!(scrie_atomic(&d, b"x").is_err());
        // un temporar cu nume fix, pus dinainte ca link, nu se urmeaza
        let iesire = d.join("out.json");
        std::os::unix::fs::symlink(&victima, d.join("out.tmp-gmotion")).unwrap();
        scrie_atomic(&iesire, b"nou").unwrap();
        assert_eq!(std::fs::read_to_string(&victima).unwrap(), "neatins");
        assert!(std::fs::symlink_metadata(&iesire)
            .unwrap()
            .file_type()
            .is_file());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn scrierea_atomica_lasa_doar_fisierul_final() {
        let d = std::env::temp_dir().join(format!("gmotion-atomic-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("x.json");
        scrie_atomic(&cale, b"unu").unwrap();
        scrie_atomic(&cale, b"doi").unwrap();
        assert_eq!(std::fs::read(&cale).unwrap(), b"doi");
        let ramase: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().collect();
        assert_eq!(ramase.len(), 1, "niciun fisier temporar ramas");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mod_ = std::fs::metadata(&cale).unwrap().permissions().mode() & 0o777;
            assert_eq!(mod_, 0o600);
        }
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn suprascrierea_din_mediu_are_prioritate() {
        // Testele ruleaza in paralel in acelasi proces, deci nu se umbla la
        // variabile globale de mediu aici; se verifica doar forma rezultatului.
        let d = director_date().expect("HOME sau APPDATA exista la rulare");
        assert!(d.is_absolute(), "{d:?} ar trebui absolut");
    }

    #[test]
    fn sesiunile_sunt_separate_per_modul() {
        let a = director_sesiuni("diff-obiecte").unwrap();
        let b = director_sesiuni("upgrade").unwrap();
        assert_ne!(a, b);
        assert!(a.ends_with("sesiuni/diff-obiecte") || a.ends_with("sesiuni\\diff-obiecte"));
    }

    #[test]
    fn modul_cu_nume_ostil_nu_poate_iesi_din_director() {
        for m in ["../../etc", "..", "a/b"] {
            assert!(director_sesiuni(m).is_err(), "{m:?} ar trebui refuzat");
        }
    }
}
