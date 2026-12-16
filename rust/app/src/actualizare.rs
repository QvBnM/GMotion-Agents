//! Actualizarea din fereastra (etapa 35): verificarea la pornire, pe alt fir,
//! textul din „Despre" si repornirea dupa inlocuire.
//!
//! **Se strica astfel:** verificarea tine firul ferestrei (pornirea asteapta
//! reteaua), aplicatia anunta o versiune noua cand nu e (binar local, binar
//! mai nou decat cel publicat), sau dupa inlocuire porneste fara argumentele
//! cu care a fost pornita. Descarcarea si inlocuirea propriu-zise sunt in
//! `platforma::actualizare`, aceleasi ca in `gmotion actualizare`.

use gmotion_fereastra::StareActualizare;
use gmotion_platforma::actualizare as act;

/// Variabila care opreste verificarea de la pornire (probe, capturi, fara
/// retea). Butonul din „Despre" merge si atunci.
pub const VAR_FARA_VERIFICARE: &str = "GMOTION_FARA_ACTUALIZARE";

/// Ce s-a aflat: verdictul, sau eroarea cu codul ei.
pub type Rezultat = Result<act::Verdict, String>;

/// Aduce manifestul publicat si il compara cu acest binar. Blocheaza: se
/// cheama de pe alt fir.
pub fn verifica() -> Rezultat {
    let m = act::citeste_manifest(&act::Curl, &act::url_baza().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let v = act::compara(&act::versiune_curenta(), &m);
    tracing::info!(target: "gmotion::app", verdict = ?verdict_scurt(&v), publicata = m.commit_scurt(), "actualizare verificata");
    Ok(v)
}

fn verdict_scurt(v: &act::Verdict) -> &'static str {
    match v {
        act::Verdict::LaZi => "la_zi",
        act::Verdict::Noua(_) => "noua",
        act::Verdict::MaiNouaDecatPublicata(_) => "mai_noua",
        act::Verdict::Local(_) => "local",
    }
}

/// Ce se arata: starea din „Despre", si manifestul de aplicat daca exista o
/// versiune noua (atunci apare butonul din bara). Doar `Noua` se anunta: un
/// binar compilat local se inlocuieste din `gmotion actualizare --forteaza`.
pub fn ce_arat(r: &Rezultat) -> (StareActualizare, Option<act::Manifest>) {
    match r {
        Err(e) => (StareActualizare::Eroare(e.clone()), None),
        Ok(act::Verdict::LaZi) => (StareActualizare::LaZi, None),
        Ok(act::Verdict::Noua(m)) => (
            StareActualizare::Noua {
                commit: m.commit_scurt().to_string(),
                data: m.data.clone(),
                mesaj: m.mesaj.clone(),
            },
            Some(m.clone()),
        ),
        Ok(act::Verdict::MaiNouaDecatPublicata(m)) => (
            StareActualizare::MaiNoua {
                commit: m.commit_scurt().to_string(),
            },
            None,
        ),
        Ok(act::Verdict::Local(m)) => (
            StareActualizare::Local {
                commit: m.commit_scurt().to_string(),
                data: m.data.clone(),
            },
            None,
        ),
    }
}

/// Descarca si pune versiunea noua in locul executabilelor din directorul
/// acestui program. Blocheaza: se cheama de pe alt fir.
pub fn aplica(m: &act::Manifest) -> Result<(), String> {
    aplica_cu_pasi(m, &|_| {})
}

/// Ca [`aplica`], dar spune pe unde a ajuns, ca fereastra sa arate progresul
/// in loc sa para blocata. `pe_pas` e chemat pe firul care actualizeaza.
pub fn aplica_cu_pasi(
    m: &act::Manifest,
    pe_pas: &dyn Fn(act::PasActualizare<'_>),
) -> Result<(), String> {
    let (director, nume) = unde_sunt().map_err(|e| e.to_string())?;
    let baza = act::url_baza().map_err(|e| e.to_string())?;
    act::aplica_cu_pasi(&act::Curl, &baza, m, &director, &nume, pe_pas)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Sterge ce a ramas de la actualizarea trecuta (`*.vechi`). La pornire.
pub fn curata_la_pornire() {
    if let Ok((director, nume)) = unde_sunt() {
        let n = act::curata(&director, &[nume.as_str(), "gmotion.exe", "gmotion"]);
        if n > 0 {
            tracing::info!(target: "gmotion::app", sterse = n, "curatat dupa actualizare");
        }
    }
}

/// Porneste din nou programul (exe-ul nou, acum la acelasi drum), cu
/// aceleasi argumente. Se cheama dupa inchiderea obisnuita a ferestrei, dupa
/// ce salvarile s-au terminat, nu in locul ei.
pub fn reporneste() -> std::io::Result<()> {
    let exe = calea_exe()?;
    std::process::Command::new(exe)
        .args(argumente_repornire(std::env::args()))
        .spawn()
        .map(|_| ())
}

/// Argumentele cu care repornesc: aceleasi, fara numele programului.
pub fn argumente_repornire(toate: impl Iterator<Item = String>) -> Vec<String> {
    toate.skip(1).collect()
}

/// Calea exe-ului, retinuta la prima cerere (`retine_calea`, la pornire).
static CALEA_EXE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Retine calea exe-ului cat inca e cea adevarata. Pe Linux `current_exe`
/// citeste `/proc/self/exe`, care dupa redenumirea din actualizare arata
/// `gmotion-ui.vechi`: repornirea pornea versiunea veche, iar `curata` din
/// ea cauta `*.vechi.vechi` (K-PLATFORMA-7). Se cheama primul lucru in `main`.
pub fn retine_calea() {
    let _ = calea_exe();
}

fn calea_exe() -> std::io::Result<std::path::PathBuf> {
    if let Some(c) = CALEA_EXE.get() {
        return Ok(c.clone());
    }
    let c = fara_vechi(std::env::current_exe()?);
    Ok(CALEA_EXE.get_or_init(|| c).clone())
}

/// Calea fara sufixul pus de actualizare (`.vechi`) si fara ` (deleted)`,
/// cum arata Linux un exe sters dupa pornire: oricare ar fi momentul in care
/// s-a cerut, se intoarce drumul la care sta exe-ul curent.
pub fn fara_vechi(cale: std::path::PathBuf) -> std::path::PathBuf {
    let Some(nume) = cale.file_name().and_then(|n| n.to_str()) else {
        return cale;
    };
    let curat = nume.strip_suffix(" (deleted)").unwrap_or(nume);
    // sufixul pus de `platforma::actualizare` vechiului exe
    let curat = curat.strip_suffix(".vechi").unwrap_or(curat);
    if curat == nume {
        return cale;
    }
    cale.with_file_name(curat)
}

fn unde_sunt() -> std::io::Result<(std::path::PathBuf, String)> {
    let exe = calea_exe()?;
    let nume = exe
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string)
        .ok_or_else(|| std::io::Error::other("numele programului nu e text"))?;
    let director = exe
        .parent()
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| std::io::Error::other("programul nu are director"))?;
    Ok((director, nume))
}

#[cfg(test)]
mod teste {
    use super::*;

    fn manifest() -> act::Manifest {
        act::Manifest {
            format: 1,
            commit: "b".repeat(40),
            branch: "main".into(),
            data: "2026-12-05T10:00:00Z".into(),
            numar: None,
            mesaj: "Bara".into(),
            fisiere: Default::default(),
        }
    }

    #[test]
    fn doar_o_versiune_noua_se_anunta() {
        let m = manifest();
        let (s, de_aplicat) = ce_arat(&Ok(act::Verdict::Noua(m.clone())));
        assert_eq!(de_aplicat, Some(m.clone()));
        assert!(matches!(s, StareActualizare::Noua { ref commit, .. } if commit == "bbbbbbb"));
        for v in [
            act::Verdict::LaZi,
            act::Verdict::Local(m.clone()),
            act::Verdict::MaiNouaDecatPublicata(m.clone()),
        ] {
            assert_eq!(ce_arat(&Ok(v)).1, None);
        }
        let (s, de_aplicat) = ce_arat(&Err("[GM-PLAT-012] fara retea".into()));
        assert_eq!(
            s,
            StareActualizare::Eroare("[GM-PLAT-012] fara retea".into())
        );
        assert_eq!(de_aplicat, None);
    }

    /// K-PLATFORMA-7: dupa redenumire, Linux arata exe-ul ca `.vechi`.
    #[test]
    fn calea_exe_nu_e_cea_veche() {
        use std::path::PathBuf;
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(
            fara_vechi(p("/opt/gm/gmotion-ui.vechi")),
            p("/opt/gm/gmotion-ui")
        );
        assert_eq!(
            fara_vechi(p("/opt/gm/gmotion-ui.vechi (deleted)")),
            p("/opt/gm/gmotion-ui")
        );
        assert_eq!(
            fara_vechi(p("C:\\GM\\gmotion-ui.exe")),
            p("C:\\GM\\gmotion-ui.exe")
        );
        assert_eq!(fara_vechi(p("/opt/gm/gmotion-ui")), p("/opt/gm/gmotion-ui"));
    }

    #[test]
    fn repornirea_pastreaza_argumentele() {
        let a = ["gmotion-ui.exe", "--tema", "luminos", "--fps"].map(String::from);
        assert_eq!(
            argumente_repornire(a.into_iter()),
            vec!["--tema", "luminos", "--fps"]
        );
    }

    #[test]
    fn verificarea_spune_eroarea_cu_cod_fara_retea() {
        // sursa locala inexistenta: fara retea, fara GitHub
        static LACAT: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _l = LACAT.lock().unwrap_or_else(|e| e.into_inner());
        std::env::set_var(act::VAR_URL, "file:///nu/exista/gmotion");
        let r = verifica();
        std::env::remove_var(act::VAR_URL);
        if std::process::Command::new("curl")
            .arg("--version")
            .output()
            .is_ok()
        {
            assert!(r.unwrap_err().contains("GM-PLAT-012"));
        }
    }
}
