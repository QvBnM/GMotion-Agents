//! Actualizarea fara retea: un descarcator fals care serveste fisiere din
//! memorie. Bug-urile pe care le prinde: un exe trunchiat sau altul decat cel
//! publicat ajunge in locul celui bun; o versiune mai veche e luata drept
//! noua; un manifest cu `..` in nume scrie in afara directorului.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gmotion_platforma::actualizare::{
    aplica, aplica_cu_pasi, citeste_manifest, citeste_manifest_semnat, compara, curata,
    FisierPublicat, Manifest, PasActualizare, Verdict, Versiune,
};
use gmotion_platforma::{Eroare, Rezultat};

const BAZA: &str = "https://exemplu.invalid/ultima";
const COMMIT_NOU: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const COMMIT_VECHI: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Serveste URL-uri din memorie si tine minte ce s-a cerut.
#[derive(Default)]
struct Fals {
    continut: BTreeMap<String, Vec<u8>>,
    cerute: RefCell<Vec<String>>,
}

impl Fals {
    fn cu(mut self, nume: &str, octeti: &[u8]) -> Self {
        self.continut
            .insert(format!("{BAZA}/{nume}"), octeti.to_vec());
        self
    }
    fn ia(&self, url: &str) -> Rezultat<Vec<u8>> {
        self.cerute.borrow_mut().push(url.to_string());
        self.continut
            .get(url)
            .cloned()
            .ok_or_else(|| Eroare::ActualizareDescarcare {
                url: url.into(),
                detaliu: "404".into(),
            })
    }
}

impl gmotion_platforma::actualizare::Descarcator for Fals {
    fn text(&self, url: &str) -> Rezultat<String> {
        Ok(String::from_utf8(self.ia(url)?).unwrap())
    }
    fn fisier(&self, url: &str, tinta: &Path) -> Rezultat<()> {
        std::fs::write(tinta, self.ia(url)?).unwrap();
        Ok(())
    }
}

// Numele fisierului are un contor, nu doar marimea octetilor: `cargo test`
// ruleaza testele in paralel in acelasi proces, iar `b"nou-cli"` si
// `b"NOU-CLI"` (acelasi numar de octeti, alt continut) se bateau pe acelasi
// fisier. Amprenta din manifest era a altui test, si `aplica` cadea
// aleator, o rulare din cateva zeci.
fn sha(octeti: &[u8]) -> String {
    static CONTOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CONTOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("gm-act-sha-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join(format!("{}-{n}", octeti.len()));
    std::fs::write(&f, octeti).unwrap();
    gmotion_platforma::actualizare::amprenta(&f).unwrap()
}

fn manifest(fisiere: &[(&str, &[u8])]) -> Manifest {
    Manifest {
        format: 1,
        commit: COMMIT_NOU.into(),
        branch: "main".into(),
        data: "2026-12-04T10:00:00Z".into(),
        numar: None,
        mesaj: "proba".into(),
        fisiere: fisiere
            .iter()
            .map(|(n, o)| {
                (
                    n.to_string(),
                    FisierPublicat {
                        marime: o.len() as u64,
                        sha256: sha(o),
                        descarca: None,
                    },
                )
            })
            .collect(),
    }
}

fn director(eticheta: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gmotion-act-{eticheta}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn versiune(commit: Option<&'static str>, data: Option<&'static str>) -> Versiune {
    Versiune {
        pachet: "0.1.0",
        commit,
        data,
        numar: None,
    }
}

#[test]
fn numarul_se_scrie_cu_punct() {
    use gmotion_platforma::actualizare::afisare;
    // acelasi calcul ca `unelte/note-release.py --doar-versiune`, care
    // numeste release-ul: daca se schimba unul, se schimba amandoua
    assert_eq!(afisare(478), "4.78");
    assert_eq!(afisare(500), "5.00");
    assert_eq!(afisare(4), "0.04");

    // un binar publicat arata numarul, unul compilat local versiunea pachetului
    let mut v = versiune(Some("a1b2c3d4e5"), Some("2026-12-17T10:00:00Z"));
    assert_eq!(v.afisata(), "0.1.0");
    assert_eq!(v.text(), "0.1.0 a1b2c3d (2026-12-17)");
    v.numar = Some(478);
    assert_eq!(v.afisata(), "4.78");
    assert_eq!(v.text(), "4.78 a1b2c3d (2026-12-17)");
}

#[test]
fn amprenta_e_sha256_cunoscut() {
    // SHA-256("abc"), din FIPS 180-2
    assert_eq!(
        sha(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

// Pereche de proba (`ssh-keygen -t ed25519`; cheia privata nu e pastrata):
// MANIFEST_SEMNAT semnat cu `ssh-keygen -Y sign -n gmotion-actualizare`.
const CHEIE_PROBA: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBU137kMOotutcxDqZ0eJfx9+9GsLkeOXdYiZr64EkRO proba";
const MANIFEST_SEMNAT: &str = r#"{
  "format": 1,
  "commit": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
  "branch": "main",
  "data": "2026-12-14T10:00:00Z",
  "numar": 600,
  "mesaj": "proba",
  "fisiere": {
    "gmotion-ui.exe": {
      "marime": 3,
      "sha256": "d89d557fdf6330ffa41b722f7359660f988d541996df52bbdd8c3c6c2f8f3ce8"
    }
  }
}
"#;
const SEMNATURA: &str = "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgFTXfuQw6i261zEOpnR4l/H370a\nwuR45d1iJmvrgSRE4AAAATZ21vdGlvbi1hY3R1YWxpemFyZQAAAAAAAAAGc2hhNTEyAAAA\nUwAAAAtzc2gtZWQyNTUxOQAAAECe9CkeLUXoSzDhxwlMkXIwxN+aSyACa2GkBuBGtjtx9o\n6a2uXUI4OIhotSAkHw/vbxxCzmWdA3RsFi0dMNYT8J\n-----END SSH SIGNATURE-----\n";

#[test]
fn manifestul_se_citeste_si_se_valideaza() {
    let fals = Fals::default()
        .cu("versiune.json", MANIFEST_SEMNAT.as_bytes())
        .cu("versiune.json.sig", SEMNATURA.as_bytes());
    let m = citeste_manifest_semnat(&fals, BAZA, CHEIE_PROBA).unwrap();
    assert_eq!(m.commit_scurt(), "bbbbbbb");
    assert_eq!(m.numar, Some(600));
    assert_eq!(m.fisiere["gmotion-ui.exe"].sha256, sha(b"nou"));
    // BOM-ul de la inceput nu strica nimic
    let json = serde_json::to_string(&m).unwrap();
    assert_eq!(Manifest::din_json(&format!("\u{feff}{json}")).unwrap(), m);
}

/// Cine poate scrie in release (un token scapat, un push pe orice branch)
/// publica exe-uri cu amprente potrivite in manifest; doar semnatura il
/// opreste (audit Kamikaze, K-LIVRARE-4, K-PLATFORMA-2).
#[test]
fn manifestul_nesemnat_sau_schimbat_e_refuzat() {
    // un octet schimbat in manifest, dupa semnare
    let schimbat = MANIFEST_SEMNAT.replace("\"numar\": 600", "\"numar\": 999");
    let fals = Fals::default()
        .cu("versiune.json", schimbat.as_bytes())
        .cu("versiune.json.sig", SEMNATURA.as_bytes());
    let e = citeste_manifest_semnat(&fals, BAZA, CHEIE_PROBA).unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-014");
    // semnatura buna, dar aplicatia are alta cheie (cea reala)
    let fals = Fals::default()
        .cu("versiune.json", MANIFEST_SEMNAT.as_bytes())
        .cu("versiune.json.sig", SEMNATURA.as_bytes());
    assert_eq!(
        citeste_manifest(&fals, BAZA).unwrap_err().cod(),
        "GM-PLAT-014"
    );
    // fara semnatura (release-urile de dinainte de 2026-12-14)
    let fals = Fals::default().cu("versiune.json", MANIFEST_SEMNAT.as_bytes());
    assert_eq!(
        citeste_manifest_semnat(&fals, BAZA, CHEIE_PROBA)
            .unwrap_err()
            .cod(),
        "GM-PLAT-012"
    );
}

#[test]
fn manifestul_stricat_e_refuzat_cu_cod() {
    let bun = manifest(&[("gmotion-ui.exe", b"nou")]);
    let mut cazuri: Vec<Manifest> = Vec::new();
    let mut m = bun.clone();
    m.format = 2;
    cazuri.push(m);
    let mut m = bun.clone();
    m.commit = "xyz".into();
    cazuri.push(m);
    for data in [
        "4 dec 2026",
        "9999-99-99T99:99:99Z",
        "2026-13-01T00:00:00Z",
        "2026-12-04T24:00:00Z",
    ] {
        let mut m = bun.clone();
        m.data = data.into();
        cazuri.push(m);
    }
    let mut m = bun.clone();
    m.fisiere.clear();
    cazuri.push(m);
    for nume in ["../gmotion-ui.exe", "a/b.exe", "a\\b.exe", ".ascuns", ""] {
        let mut m = bun.clone();
        let f = m.fisiere.remove("gmotion-ui.exe").unwrap();
        m.fisiere.insert(nume.into(), f);
        cazuri.push(m);
    }
    let mut m = bun.clone();
    m.fisiere.get_mut("gmotion-ui.exe").unwrap().sha256 = "AB".repeat(32);
    cazuri.push(m);
    // numele de descarcare trece prin aceeasi validare ca numele fisierului
    for descarca in ["../gmotion-ui-7.exe", "a/b.exe", ".ascuns", ""] {
        let mut m = bun.clone();
        m.fisiere.get_mut("gmotion-ui.exe").unwrap().descarca = Some(descarca.into());
        cazuri.push(m);
    }
    for m in cazuri {
        let e = Manifest::din_json(&serde_json::to_string(&m).unwrap()).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-013", "{m:?}");
    }
    assert_eq!(
        Manifest::din_json("<html>").unwrap_err().cod(),
        "GM-PLAT-013"
    );
}

#[test]
fn verdictul_compara_commit_si_data() {
    let m = manifest(&[("gmotion-ui.exe", b"nou")]);
    assert_eq!(
        compara(&versiune(Some(COMMIT_NOU), None), &m),
        Verdict::LaZi
    );
    assert_eq!(
        compara(
            &versiune(Some(COMMIT_VECHI), Some("2026-12-01T00:00:00Z")),
            &m
        ),
        Verdict::Noua(m.clone())
    );
    // fara data: alt commit = mai nou
    assert_eq!(
        compara(&versiune(Some(COMMIT_VECHI), None), &m),
        Verdict::Noua(m.clone())
    );
    // un binar mai nou decat ce e publicat nu se „actualizeaza" inapoi
    assert_eq!(
        compara(
            &versiune(Some(COMMIT_VECHI), Some("2026-12-05T00:00:00Z")),
            &m
        ),
        Verdict::MaiNouaDecatPublicata(m.clone())
    );
    assert_eq!(
        compara(&versiune(None, None), &m),
        Verdict::Local(m.clone())
    );
}

#[test]
fn textul_versiunii() {
    assert_eq!(versiune(None, None).text(), "0.1.0");
    assert!(!versiune(None, None).publicata());
    let v = versiune(Some(COMMIT_NOU), Some("2026-12-04T10:00:00Z"));
    assert_eq!(v.text(), "0.1.0 bbbbbbb (2026-12-04)");
    assert!(v.publicata());
    assert_eq!(versiune(Some(COMMIT_NOU), None).text(), "0.1.0 bbbbbbb");
    // binarul de test e compilat local
    assert_eq!(
        gmotion_platforma::actualizare::versiune_curenta().publicata(),
        option_env!("GMOTION_COMMIT").is_some_and(|c| !c.is_empty())
    );
}

#[test]
fn aplica_inlocuieste_exe_ul_si_ce_exista_langa_el() {
    let d = director("aplica");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    let fals = Fals::default()
        .cu("gmotion-ui.exe", b"nou-ui")
        .cu("gmotion.exe", b"nou-cli");
    let r = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(r.fisiere, vec![d.join("gmotion-ui.exe")]);
    assert_eq!(std::fs::read(d.join("gmotion-ui.exe")).unwrap(), b"nou-ui");
    // `gmotion.exe` nu era in director: nu se aduce ce n-a cerut nimeni
    assert!(!d.join("gmotion.exe").exists());
    assert_eq!(fals.cerute.borrow().len(), 1);
    // vechiul ramane langa, pana la `curata`
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe.vechi")).unwrap(),
        b"vechi-ui"
    );
    assert_eq!(curata(&d, &["gmotion-ui.exe", "gmotion.exe"]), 1);
    assert!(!d.join("gmotion-ui.exe.vechi").exists());
    assert_eq!(curata(&d, &["gmotion-ui.exe"]), 0);

    // a doua oara, cu ambele in director: se inlocuiesc amandoua
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    std::fs::write(d.join("gmotion-ui.exe.vechi"), b"ramas").unwrap();
    let r = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(r.fisiere.len(), 2);
    assert_eq!(std::fs::read(d.join("gmotion.exe")).unwrap(), b"nou-cli");
}

/// Exe-urile se publica si sub un nume cu numarul versiunii, iar manifestul
/// le numeste pe acelea: un nume cu numar nu se inlocuieste, deci un manifest
/// arata mereu spre fisierele lui, oricand ar citi aplicatia in timpul
/// publicarii (audit Kamikaze, K-LIVRARE-21). Fisierul local pastreaza numele
/// fix (cheia).
#[test]
fn se_descarca_numele_cu_numar_cand_manifestul_il_da() {
    let d = director("descarca");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let mut m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    m.fisiere.get_mut("gmotion-ui.exe").unwrap().descarca = Some("gmotion-ui-612.exe".into());
    // sub numele fix e inca exe-ul altei versiuni: nu trebuie atins
    let fals = Fals::default()
        .cu("gmotion-ui-612.exe", b"nou-ui")
        .cu("gmotion-ui.exe", b"altul");
    let json = serde_json::to_string(&m).unwrap();
    assert!(
        json.contains("\"descarca\":\"gmotion-ui-612.exe\""),
        "{json}"
    );
    let m = Manifest::din_json(&json).unwrap();
    aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(std::fs::read(d.join("gmotion-ui.exe")).unwrap(), b"nou-ui");
    assert_eq!(
        *fals.cerute.borrow(),
        vec![format!("{BAZA}/gmotion-ui-612.exe")]
    );
    // fara camp (manifestele de dinainte), se descarca dupa cheie
    assert!(
        !serde_json::to_string(&manifest(&[("gmotion-ui.exe", b"x")]))
            .unwrap()
            .contains("descarca")
    );
}

/// Fereastra arata progresul din pasii astia: fara ei sta cateva secunde
/// fara nicio urma ca face ceva (Mihai, 2026-12-07).
#[test]
fn pasii_spun_ce_se_descarca_si_ce_se_inlocuieste() {
    let d = director("pasi");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    let fals = Fals::default()
        .cu("gmotion-ui.exe", b"nou-ui")
        .cu("gmotion.exe", b"nou-cli");
    let pasi = RefCell::new(Vec::new());
    aplica_cu_pasi(&fals, BAZA, &m, &d, "gmotion-ui.exe", &|p| {
        pasi.borrow_mut().push(match p {
            PasActualizare::Descarc { nume, facute, din } => {
                format!("descarc {nume} {facute}/{din}")
            }
            PasActualizare::Inlocuiesc { nume, facute, din } => {
                format!("inlocuiesc {nume} {facute}/{din}")
            }
            PasActualizare::Gata { din } => format!("gata {din}"),
        });
    })
    .unwrap();
    let pasi = pasi.into_inner();
    // doua fisiere: doua descarcari, doua inlocuiri, apoi gata
    assert_eq!(pasi.len(), 5, "{pasi:?}");
    assert!(pasi[0].starts_with("descarc gmotion"), "{pasi:?}");
    assert!(pasi[1].ends_with("1/2"), "{pasi:?}");
    assert!(pasi[2].starts_with("inlocuiesc"), "{pasi:?}");
    assert_eq!(pasi[4], "gata 2");
    // niciun pas de inlocuire daca descarcarea cade: nu s-a atins nimic
    let fals = Fals::default().cu("gmotion-ui.exe", b"altceva");
    let pasi = RefCell::new(Vec::new());
    assert!(aplica_cu_pasi(&fals, BAZA, &m, &d, "gmotion-ui.exe", &|p| {
        pasi.borrow_mut()
            .push(matches!(p, PasActualizare::Descarc { .. }));
    })
    .is_err());
    assert!(
        pasi.borrow().iter().all(|descarc| *descarc),
        "s-a inlocuit ceva desi descarcarea a cazut: {:?}",
        pasi.borrow()
    );
}

#[test]
fn un_exe_trunchiat_sau_altul_nu_inlocuieste_nimic() {
    let d = director("verifica");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    for (ui, cli) in [
        (&b"nou-ui"[..], &b"nou-c"[..]),   // trunchiat: marime gresita
        (&b"nou-ui"[..], &b"NOU-CLI"[..]), // aceeasi marime, alt continut
    ] {
        let fals = Fals::default()
            .cu("gmotion-ui.exe", ui)
            .cu("gmotion.exe", cli);
        let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-014");
        assert_eq!(
            std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
            b"vechi-ui"
        );
        assert_eq!(std::fs::read(d.join("gmotion.exe")).unwrap(), b"vechi-cli");
        let ramase: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            // lacatul actualizarii ramane, gol (K-PLATFORMA-7)
            .filter(|n| n != ".gmotion-actualizare.lacat")
            .collect();
        assert_eq!(ramase.len(), 2, "fara .nou ramase: {ramase:?}");
    }
}

#[test]
fn descarcarea_cazuta_nu_atinge_nimic() {
    let d = director("descarcare");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let e = aplica(&Fals::default(), BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
        b"vechi-ui"
    );
}

#[test]
fn exe_ul_care_ruleaza_trebuie_sa_fie_publicat() {
    let d = director("lipsa");
    let m = manifest(&[("gmotion.exe", b"nou-cli")]);
    let e = aplica(&Fals::default(), BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-013");
}

/// K-PLATFORMA-6: un exe redenumit de browser (`gmotion-ui (1).exe`) nu e
/// in manifest; mesajul spune ca numele e de vina, nu release-ul.
#[test]
fn exe_ul_redenumit_spune_ca_numele_e_de_vina() {
    let d = director("redenumit");
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let fals = Fals::default().cu("gmotion-ui.exe", b"nou-ui");
    std::fs::write(d.join("gmotion-ui (1).exe"), b"vechi-ui").unwrap();
    let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui (1).exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-017", "{e}");
    assert!(fals.cerute.borrow().is_empty(), "nu se descarca nimic");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui (1).exe")).unwrap(),
        b"vechi-ui"
    );
}

/// K-PLATFORMA-7: doua instante care actualizeaza deodata scriau in
/// acelasi `<exe>.nou`. Actualizarea tine un lacat pe director; a doua se
/// opreste fara sa atinga nimic, iar `curata` nu sterge `.nou`-ul primei.
#[test]
fn a_doua_actualizare_simultana_se_opreste() {
    let d = director("simultan");
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let fals = Fals::default().cu("gmotion-ui.exe", b"nou-ui");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion-ui.exe.nou"), b"al-primei").unwrap();
    let lacat = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(d.join(".gmotion-actualizare.lacat"))
        .unwrap();
    lacat.try_lock().unwrap();
    let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-015", "{e}");
    assert!(fals.cerute.borrow().is_empty(), "nu se descarca nimic");
    assert_eq!(curata(&d, &["gmotion-ui.exe"]), 0);
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe.nou")).unwrap(),
        b"al-primei"
    );
    drop(lacat);
    std::fs::remove_file(d.join("gmotion-ui.exe.nou")).unwrap();
    aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap();
    assert_eq!(std::fs::read(d.join("gmotion-ui.exe")).unwrap(), b"nou-ui");
}

#[test]
fn vechiul_care_nu_se_poate_sterge_opreste_inlocuirea() {
    let d = director("inlocuire");
    // un `.vechi` care nu se poate sterge (pe Windows: exe-ul de data trecuta
    // inca ruleaza); aici, un director nevid
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui")]);
    let fals = Fals::default().cu("gmotion-ui.exe", b"nou-ui");
    std::fs::create_dir_all(d.join("gmotion-ui.exe.vechi").join("plin")).unwrap();
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-015");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
        b"vechi-ui"
    );
    assert!(!d.join("gmotion-ui.exe.nou").exists());
}

#[test]
fn url_ul_de_baza_vine_din_mediu() {
    // singurul test din fisier care umbla la mediu: nu are nevoie de lacat
    // fata de celelalte, dar il ia ca sa ramana corect daca apar altele
    static LACAT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _l = LACAT.lock().unwrap_or_else(|e| e.into_inner());
    use gmotion_platforma::actualizare::{url_baza, URL_IMPLICIT, VAR_URL};
    std::env::set_var(VAR_URL, "file:///tmp/rel/ ");
    if cfg!(debug_assertions) {
        assert_eq!(url_baza().unwrap(), "file:///tmp/rel");
    } else {
        // profilul release (cel publicat): `file://` se refuza
        let e = url_baza().unwrap_err().to_string();
        assert!(e.contains("https"), "{e}");
    }
    std::env::set_var(VAR_URL, "https://oglinda.example/rel");
    assert_eq!(url_baza().unwrap(), "https://oglinda.example/rel");
    std::env::set_var(VAR_URL, "");
    assert_eq!(url_baza().unwrap(), URL_IMPLICIT);
    // K-PLATFORMA-3: alta schema decat https (si `file` la depanare) se
    // refuza pe nume, nu trece pana la descarcare
    for rau in ["http://exemplu.invalid/x", "ftp://x/y", "HTTP://x", "x/y"] {
        std::env::set_var(VAR_URL, rau);
        let e = url_baza().unwrap_err().to_string();
        assert!(e.contains("https"), "{rau:?}: {e}");
    }
    std::env::remove_var(VAR_URL);
    assert_eq!(url_baza().unwrap(), URL_IMPLICIT);
}

/// Descarcatorul din program, fara retea: `file://` pentru probe, refuzul
/// a orice nu e https, plafonul de marime si un server care nu vorbeste TLS.
#[test]
fn https_aduce_text_si_fisier_si_spune_cand_nu_poate() {
    use gmotion_platforma::actualizare::{Descarcator, Https, PLAFON_TEXT};
    let d = director("https");
    std::fs::write(d.join("versiune.json"), b"{\"a\":1}").unwrap();
    let url = format!("file://{}", d.join("versiune.json").display());
    assert_eq!(Https.text(&url).unwrap(), "{\"a\":1}");
    Https.fisier(&url, &d.join("copie")).unwrap();
    assert_eq!(std::fs::read(d.join("copie")).unwrap(), b"{\"a\":1}");
    let e = Https
        .text(&format!("file://{}", d.join("lipsa").display()))
        .unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012");
    // doar HTTPS (si `file` pentru probe): HTTP simplu e refuzat inainte de
    // orice conexiune, iar un URL care incepe cu `-` nu e o adresa
    for url in [
        "http://127.0.0.1:9/versiune.json",
        "-o/tmp/gm-kamikaze",
        "ftp://x/y",
    ] {
        let e = Https.text(url).unwrap_err();
        assert_eq!(e.cod(), "GM-PLAT-012");
        assert!(e.to_string().contains("https://"), "{url}: {e}");
    }
    // un raspuns mai mare decat plafonul nu e manifestul nostru
    std::fs::write(d.join("mare"), vec![b'a'; PLAFON_TEXT as usize + 1]).unwrap();
    let e = Https
        .text(&format!("file://{}", d.join("mare").display()))
        .unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012");
    assert!(e.to_string().contains("depaseste"), "{e}");
}

/// Un server care raspunde, dar nu cu TLS (un proxy care intercepteaza, un
/// port gresit): eroare cu cod, pe loc, fara reincercari si fara fisier
/// lasat in urma.
#[test]
fn https_spre_un_server_fara_tls_cade_curat() {
    use gmotion_platforma::actualizare::{Descarcator, Https};
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let (gata, asteapta) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        // raspunde o singura data, dar tine portul deschis pana la final: o
        // reincercare s-ar conecta si ar astepta raspunsul pana la timpul
        // expirat, deci testul ar cadea pe durata
        if let Ok((mut c, _)) = l.accept() {
            let mut buf = [0u8; 512];
            let _ = c.read(&mut buf);
            let _ = c.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
        }
        let _ = asteapta.recv();
        drop(l);
    });
    let d = director("fara-tls");
    let tinta = d.join("gmotion-ui.exe.nou");
    let inceput = std::time::Instant::now();
    let e = Https
        .fisier(&format!("https://127.0.0.1:{port}/gmotion-ui.exe"), &tinta)
        .unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-012", "{e}");
    assert!(!tinta.exists());
    assert!(
        inceput.elapsed() < std::time::Duration::from_secs(30),
        "{e}"
    );
    gata.send(()).unwrap();
    server.join().unwrap();
}

/// Un `gmotion.exe.vechi` care nu se poate sterge (CLI-ul de data trecuta
/// inca ruleaza intr-un terminal) oprea actualizarea dupa ce
/// `gmotion-ui.exe` era deja inlocuit: UI nou, CLI vechi, si fereastra
/// spunea ca actualizarea a cazut (audit Kamikaze, K-LIVRARE-7).
#[test]
fn un_vechi_blocat_la_al_doilea_nu_lasa_versiuni_amestecate() {
    let d = director("amestecate");
    std::fs::write(d.join("gmotion-ui.exe"), b"vechi-ui").unwrap();
    std::fs::write(d.join("gmotion.exe"), b"vechi-cli").unwrap();
    std::fs::create_dir_all(d.join("gmotion.exe.vechi").join("plin")).unwrap();
    let m = manifest(&[("gmotion-ui.exe", b"nou-ui"), ("gmotion.exe", b"nou-cli")]);
    let fals = Fals::default()
        .cu("gmotion-ui.exe", b"nou-ui")
        .cu("gmotion.exe", b"nou-cli");
    let e = aplica(&fals, BAZA, &m, &d, "gmotion-ui.exe").unwrap_err();
    assert_eq!(e.cod(), "GM-PLAT-015");
    assert_eq!(
        std::fs::read(d.join("gmotion-ui.exe")).unwrap(),
        b"vechi-ui"
    );
    assert_eq!(std::fs::read(d.join("gmotion.exe")).unwrap(), b"vechi-cli");
    assert!(!d.join("gmotion-ui.exe.nou").exists());
    assert!(!d.join("gmotion.exe.nou").exists());
}

/// „Mai nou" se hotara dupa data commit-ului, adica dupa ceasul celui care
/// l-a facut: un commit cu data in viitor ingheta actualizarile, iar unul
/// vechi cu data falsificata ajungea „nou" (audit Kamikaze, K-LIVRARE-2,
/// K-PLATFORMA-1). Cu numar, data nu mai conteaza.
#[test]
fn numarul_hotaraste_nu_data() {
    let mut m = manifest(&[("gmotion-ui.exe", b"nou")]);
    m.numar = Some(600);
    let ruleaza = |numar, data| Versiune {
        numar: Some(numar),
        ..versiune(Some(COMMIT_VECHI), Some(data))
    };
    // binarul are o data in viitor, dar numar mai mic: se actualizeaza
    assert_eq!(
        compara(&ruleaza(599, "2099-01-01T00:00:00Z"), &m),
        Verdict::Noua(m.clone())
    );
    // manifestul are data mai noua, dar numar mai mic: nu e downgrade
    m.data = "2099-01-01T00:00:00Z".into();
    assert_eq!(
        compara(&ruleaza(601, "2026-01-01T00:00:00Z"), &m),
        Verdict::MaiNouaDecatPublicata(m.clone())
    );
    // un manifest de dinainte de numar nu e mai nou decat un binar cu numar
    m.numar = None;
    assert_eq!(
        compara(&ruleaza(1, "2020-01-01T00:00:00Z"), &m),
        Verdict::MaiNouaDecatPublicata(m.clone())
    );
    // numarul trece prin JSON; lipsa lui e acceptata
    m.numar = Some(600);
    let json = serde_json::to_string(&m).unwrap();
    assert_eq!(Manifest::din_json(&json).unwrap().numar, Some(600));
    m.numar = None;
    let json = serde_json::to_string(&m).unwrap();
    assert!(!json.contains("numar"));
    assert_eq!(Manifest::din_json(&json).unwrap(), m);
}
