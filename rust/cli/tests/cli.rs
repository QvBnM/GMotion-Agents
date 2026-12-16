//! Teste pe binarul adevarat, nu pe functii interne.
//!
//! Rostul: ce am verificat o data de mana sa ramana verificat. Probele manuale
//! care nu devin teste se pierd, si atunci urmatoarea regresie se descopera la
//! utilizator.
//!
//! Acoperite anume:
//! - `--json` scoate **numai** JSON la iesirea standard (jurnalul si progresul
//!   la erori). Prima versiune a jurnalului scria la stdout si facea iesirea
//!   neparsabila;
//! - codul de iesire e nenul la esec, altfel o rulare programata ar raporta
//!   succes;
//! - parola nu se accepta ca argument de linie de comanda.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_gmotion");

fn dir(eticheta: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gmotion-cli-{eticheta}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn ruleaza(args: &[&str]) -> Output {
    ruleaza_in(args, None)
}

/// Ca `ruleaza`, dar cu directorul de date al aplicatiei intr-un loc al
/// testului: sesiunile salvate nu au voie sa ajunga in cel real.
fn ruleaza_in(args: &[&str], dir_date: Option<&Path>) -> Output {
    let mut c = Command::new(EXE);
    if let Some(d) = dir_date {
        c.env("GMOTION_DIR_DATE", d);
    }
    c.args(args)
        // Fara jurnal in teste: nu schimba iesirea standard, dar face
        // diagnosticarea unui esec mai curata.
        .env("GMOTION_JURNAL", "error")
        .env_remove("GMOTION_PAROLA")
        .output()
        .expect("binarul gmotion exista")
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

/// Amprenta pe care o arata `gmotion plan` (K-DEPLOY-11), ceruta de
/// `deploy --plan`.
fn amprenta(o: &Output) -> String {
    let text = format!("{}{}", out(o), err(o));
    text.lines()
        .find_map(|l| l.trim().strip_prefix("Amprenta planului: "))
        .unwrap_or_else(|| panic!("plan nu spune amprenta: {text}"))
        .to_string()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

/// Instantaneu cu: un obiect modificat, unul lipsa, unul doar in tinta, si unul
/// cu diferenta pur cosmetica (care nu trebuie raportat).
fn scrie_instantaneu(cale: &Path) {
    let json = r#"{
      "versiune": 1,
      "server": "SRV-TEST",
      "creat": "2026-11-17T10:00:00Z",
      "nota": "",
      "baze": {
        "Referinta": [
          {"schema":"dbo","nume":"pClienti","tip":"P","definitie":"CREATE PROCEDURE dbo.pClienti AS\nSELECT nume FROM Clienti WHERE activ = 1"},
          {"schema":"dbo","nume":"vFacturi","tip":"V","definitie":"CREATE VIEW dbo.vFacturi AS\nSELECT id FROM Facturi"},
          {"schema":"dbo","nume":"pStoc","tip":"P","definitie":"CREATE PROCEDURE dbo.pStoc AS\nSELECT * FROM Stoc"}
        ],
        "Client1": [
          {"schema":"dbo","nume":"pClienti","tip":"P","definitie":"CREATE PROCEDURE dbo.pClienti AS\nSELECT nume FROM Clienti WHERE activ = 0"},
          {"schema":"dbo","nume":"vFacturi","tip":"V","definitie":"CREATE VIEW dbo.vFacturi AS\n   SELECT id FROM Facturi   "},
          {"schema":"dbo","nume":"pLocal","tip":"P","definitie":"CREATE PROCEDURE dbo.pLocal AS\nSELECT 1"}
        ]
      }
    }"#;
    std::fs::write(cale, json).unwrap();
}

#[test]
fn diagnostic_merge_fara_nimic_configurat() {
    let o = ruleaza(&["diagnostic"]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(t.contains("GMotion"));
    assert!(t.contains("Tipuri comparate"));
    // tipurile vin din core: un singur loc de adevar
    for tip in gmotion_core::TIPURI_OBIECTE {
        assert!(t.contains(tip), "lipseste tipul {tip} din diagnostic:\n{t}");
    }
}

#[test]
fn diagnostic_json_e_parsabil() {
    let o = ruleaza(&["diagnostic", "--json"]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert!(v["versiune"].is_string());
    assert!(v["configurare_activa"]["timeout_conectare_s"].is_number());
}

#[test]
fn fluxul_complet_pe_instantaneu() {
    let d = dir("flux");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();

    // --- baze ---
    let o = ruleaza(&["baze", "--sursa", i]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(
        out(&o).lines().collect::<Vec<_>>(),
        ["Client1", "Referinta"]
    );

    // --- compara, text ---
    let o = ruleaza(&["compara", "--sursa", i, "--referinta", "Referinta"]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(t.contains("dbo.pClienti"), "{t}");
    assert!(t.contains("dbo.pStoc"), "{t}");
    assert!(t.contains("dbo.pLocal"), "{t}");
    assert!(
        !t.contains("dbo.vFacturi"),
        "diferenta cosmetica nu trebuie raportata:\n{t}"
    );

    // --- compara, JSON: numai JSON la iesirea standard ---
    let o = ruleaza(&[
        "compara",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o))
        .unwrap_or_else(|e| panic!("iesirea standard nu e JSON curat ({e}):\n{}", out(&o)));
    assert_eq!(v["referinta"], "Referinta");
    assert_eq!(v["diferite"], 1);
    assert_eq!(v["lipsa"], 1);
    assert_eq!(v["extra"], 1);
    // O singura baza comparata (Client1) si 3 obiecte in referinta:
    // pClienti diferit, vFacturi identic (diferenta cosmetica), pStoc lipsa.
    assert_eq!(v["identice"], 1);
    let categorii: Vec<&str> = v["randuri"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["categorie"].as_str().unwrap())
        .collect();
    assert_eq!(categorii, ["diferit", "lipsa", "extra"]);

    // --- diferente pe un obiect ---
    let o = ruleaza(&[
        "diferente",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--baza",
        "Client1",
        "--obiect",
        "dbo.pClienti",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    // un bloc modificat apare cu ambele versiuni si cu bucata schimbata marcata
    assert!(
        t.lines().any(|l| l.contains(" - ") && l.contains("[-1-]")),
        "lipseste versiunea veche marcata:\n{t}"
    );
    assert!(
        t.lines().any(|l| l.contains(" + ") && l.contains("{+0+}")),
        "lipseste versiunea noua marcata:\n{t}"
    );
    // plasarea: unde ajunge blocul daca apesi Aplica. Fara ea, drag & drop si
    // randul-fantoma din editor n-au ce intreba, si nimic nu se poate depana
    // din linia de comanda (`docs/agenti/cod.md`).
    assert!(
        t.contains("Plasarea blocurilor din martor"),
        "lipseste plasarea:\n{t}"
    );
    assert!(
        t.lines()
            .any(|l| l.contains("-> inlocuieste blocul") && l.contains("potrivire")),
        "plasarea nu spune unde cade blocul:\n{t}"
    );

    // --- deploy ---
    let dep = d.join("dep");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "-d",
        dep.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(dep.join("Client1.sql")).unwrap();
    assert!(sql.contains("USE [Client1];"));
    assert_eq!(sql.matches("\r\nALTER PROCEDURE").count(), 2, "{sql}");
    assert!(!sql.contains("CREATE OR ALTER"), "{sql}");
    // codul vine din REFERINTA, nu din tinta
    assert!(
        sql.contains("activ = 1"),
        "s-a deployat codul din tinta:\n{sql}"
    );
    assert!(!sql.contains("activ = 0"));
    // obiectul care exista doar in tinta nu se deploiaza
    assert!(!sql.contains("dbo.pLocal"), "{sql}");
    // In mod text progresul merge la iesirea standard; doar pe --json se muta
    // la erori, ca sa nu strice JSON-ul.
    assert!(out(&o).contains("1 sarite"), "{}", out(&o));

    // --- export ---
    let csv = d.join("e.csv");
    let o = ruleaza(&[
        "export",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "-o",
        csv.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let brut = std::fs::read(&csv).unwrap();
    assert!(
        brut.starts_with(&[0xEF, 0xBB, 0xBF]),
        "lipseste BOM-ul UTF-8"
    );
    let text = String::from_utf8(brut[3..].to_vec()).unwrap();
    assert!(
        text.contains("93,75") || text.contains(";diferit;"),
        "{text}"
    );
    assert!(text.contains("\r\n"));

    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn modurile_de_impartire_a_deploy_ului() {
    let d = dir("moduri");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();

    for (mod_arg, asteptat) in [("unul", 1usize), ("per-baza", 1), ("per-obiect", 2)] {
        let out_dir = d.join(mod_arg);
        let o = ruleaza(&[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            out_dir.to_str().unwrap(),
            "--mod-fisiere",
            mod_arg,
        ]);
        assert!(o.status.success(), "{mod_arg}: {}", err(&o));
        // Doar fisierele: `revenire/` e subdirector, separat de deploy.
        let n = std::fs::read_dir(&out_dir)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().is_file())
            .count();
        assert_eq!(n, asteptat, "modul {mod_arg} a scris {n} fisiere");
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn doar_anumite_obiecte() {
    let d = dir("doar");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let dep = d.join("dep");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-d",
        dep.to_str().unwrap(),
        "--doar",
        "dbo.pStoc",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(dep.join("Client1.sql")).unwrap();
    assert!(sql.contains("dbo.pStoc"));
    assert!(!sql.contains("dbo.pClienti"), "{sql}");

    // F-C4: majusculele nu conteaza, iar un nume necunoscut e eroare
    let dep2 = d.join("dep2");
    let i = inst.to_str().unwrap();
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "-d",
        dep2.to_str().unwrap(),
        "--doar",
        "DBO.PSTOC",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "-d",
        d.join("dep3").to_str().unwrap(),
        "--doar",
        "dbo.pStoc,dbo.NuExista",
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("dbo.NuExista"), "{}", err(&o));
    assert!(err(&o).contains("[GM-CLI-005]"), "cod stabil: {}", err(&o));
    assert!(!d.join("dep3").exists());
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn instantaneu_scris_de_cli_se_poate_relua() {
    let d = dir("dus-intors");
    let primul = d.join("unu.json");
    scrie_instantaneu(&primul);
    let al_doilea = d.join("doi.json");

    // Un instantaneu citit dintr-un instantaneu: fluxul e acelasi, deci se
    // poate verifica fara server.
    let o = ruleaza(&[
        "instantaneu",
        "--sursa",
        primul.to_str().unwrap(),
        "-o",
        al_doilea.to_str().unwrap(),
        "--nota",
        "proba",
    ]);
    assert!(o.status.success(), "{}", err(&o));

    let o = ruleaza(&[
        "compara",
        "--sursa",
        al_doilea.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["diferite"], 1);
    assert_eq!(v["lipsa"], 1);

    let text = std::fs::read_to_string(&al_doilea).unwrap();
    assert!(
        text.contains("\"nota\": \"proba\""),
        "nota trebuie pastrata"
    );
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-03 (auditul Kamikaze): `instantaneu -o` pe un link simbolic il
/// inlocuia cu un fisier; un temporar cu nume fix pus ca link era urmat,
/// deci se scria in fisierul altcuiva.
#[cfg(unix)]
#[test]
fn instantaneu_nu_inlocuieste_un_link_si_nu_scrie_prin_temporar() {
    let d = dir("k-cli-03");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let victima = d.join("victima.txt");
    std::fs::write(&victima, "neatins").unwrap();
    let link = d.join("link.json");
    std::os::unix::fs::symlink(&victima, &link).unwrap();
    let i = inst.to_str().unwrap();
    let o = ruleaza(&["instantaneu", "--sursa", i, "-o", link.to_str().unwrap()]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("GM-CLI-007"), "{}", err(&o));
    assert!(std::fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    let iesire = d.join("out.json");
    std::os::unix::fs::symlink(&victima, d.join("out.tmp-gmotion")).unwrap();
    let o = ruleaza(&["instantaneu", "--sursa", i, "-o", iesire.to_str().unwrap()]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(std::fs::read_to_string(&victima).unwrap(), "neatins");
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-04 (auditul Kamikaze): `-o` egal cu `--sursa` distrugea
/// instantaneul, adesea singura copie a unui bug de pe productie.
#[test]
fn iesirea_nu_poate_fi_chiar_instantaneul_de_intrare() {
    let d = dir("k-cli-04");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let original = std::fs::read(&inst).unwrap();
    let i = inst.to_str().unwrap();
    // aceeasi cale, scrisa altfel
    let altfel = d.join(".").join("inst.json");
    let a = altfel.to_str().unwrap();
    for args in [
        vec!["export", "--sursa", i, "--referinta", "Referinta", "-o", a],
        vec!["plan", "--sursa", i, "--referinta", "Referinta", "-o", i],
        vec!["instantaneu", "--sursa", i, "-o", a],
    ] {
        let o = ruleaza_in(&args, Some(&d));
        assert!(!o.status.success(), "{args:?}: {}", out(&o));
        assert!(err(&o).contains("GM-CLI-010"), "{args:?}: {}", err(&o));
        assert_eq!(std::fs::read(&inst).unwrap(), original, "{args:?}");
    }
    // alt fisier existent se suprascrie, ca pana acum (alegerea lui Mihai)
    let alt = d.join("alt.csv");
    std::fs::write(&alt, "vechi").unwrap();
    let o = ruleaza_in(
        &[
            "export",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            alt.to_str().unwrap(),
        ],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn esecurile_dau_cod_nenul_si_scriu_pe_erori() {
    let d = dir("esecuri");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();

    let cazuri: Vec<(Vec<&str>, &str)> = vec![
        (
            vec!["baze", "--sursa", "/cale/inexistenta.json"],
            "GM-DB-007",
        ),
        (
            vec!["compara", "--sursa", i, "--referinta", "Inexistenta"],
            "nu exista in sursa",
        ),
        (vec!["baze"], "--sursa"),
        (
            vec!["baze", "--server", "SRV01", "--utilizator", "sa"],
            "GMOTION_PAROLA",
        ),
    ];
    for (args, asteptat) in cazuri {
        let o = ruleaza(&args);
        assert!(
            !o.status.success(),
            "{args:?} ar trebui sa esueze, dar a iesit cu 0"
        );
        assert!(
            err(&o).contains(asteptat),
            "{args:?}: lipseste {asteptat:?} din mesaj:\n{}",
            err(&o)
        );
        assert!(
            out(&o).is_empty(),
            "{args:?}: eroarea nu are ce cauta la iesirea standard:\n{}",
            out(&o)
        );
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn parola_nu_se_accepta_ca_argument() {
    // Daca cineva adauga vreodata `--parola`, testul asta trebuie sa-l
    // opreasca: un argument ajunge in istoricul shell-ului si in lista de
    // procese.
    let o = ruleaza(&[
        "baze",
        "--server",
        "SRV01",
        "--utilizator",
        "sa",
        "--parola",
        "x",
    ]);
    assert!(!o.status.success());
    let e = err(&o);
    assert!(
        e.contains("unexpected argument") || e.contains("--parola"),
        "`--parola` nu trebuie sa existe:\n{e}"
    );
}

#[test]
fn server_si_sursa_nu_se_pot_da_impreuna() {
    let o = ruleaza(&["baze", "--server", "SRV01", "--sursa", "x.json"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("cannot be used with"), "{}", err(&o));
}

#[test]
fn ajutorul_spune_de_ce_nu_exista_parola_ca_argument() {
    let o = ruleaza(&["--help"]);
    assert!(o.status.success());
    let t = out(&o);
    assert!(t.contains("GMOTION_PAROLA"), "{t}");
    assert!(t.contains("istoricul"), "{t}");
    assert!(
        t.contains("--sursa"),
        "ajutorul trebuie sa arate fluxul cu instantaneu:\n{t}"
    );
}

/// Jurnalul nu pune coduri de culoare cand nu scrie pe un terminal. La prima
/// rulare pe Windows, `etapa6-rezultat.txt` era plin de `[2m...[0m`.
#[test]
fn jurnalul_redirectat_nu_are_coduri_de_culoare() {
    let d = dir("culori");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let o = Command::new(EXE)
        .args(["baze", "--sursa", inst.to_str().unwrap()])
        .env("GMOTION_JURNAL", "info")
        .env_remove("NO_COLOR")
        .output()
        .expect("binarul gmotion exista");
    assert!(o.status.success(), "{}", err(&o));
    let e = err(&o);
    assert!(
        e.contains("INFO"),
        "testul are nevoie de jurnal pe erori:\n{e}"
    );
    assert!(
        !e.contains('\u{1b}'),
        "coduri ANSI in iesire redirectata:\n{e:?}"
    );
}

/// Deploy-ul scrie definitia exacta din baza, nu textul de afisare. Inainte
/// (si in v3.4), spatiile de la capat de linie si `\r\n` se schimbau si in
/// interiorul string-urilor, deci procedurile care construiesc text de latime
/// fixa sau SQL dinamic se schimbau tacut in productie. Gasit la audit.
#[test]
fn deploy_scrie_definitia_originala_octet_cu_octet() {
    let d = dir("deploy-brut");
    let inst = d.join("inst.json");
    let definitie = "CREATE PROCEDURE dbo.pSpatii AS\r\nSELECT 'linia1   \r\nlinia2' AS x   \r\n";
    let json = serde_json::json!({
        "versiune": 1, "server": "S", "creat": "t", "nota": "",
        "baze": {
            "Ref": [{"schema": "dbo", "nume": "pSpatii", "tip": "P", "definitie": definitie}],
            "T": []
        }
    });
    std::fs::write(&inst, json.to_string()).unwrap();
    let iesire = d.join("out");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Ref",
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    // Numit explicit: in director sta si `revenire/`, iar ordinea din
    // `read_dir` nu e garantata.
    let text = std::fs::read_to_string(iesire.join("T.sql")).unwrap();
    let asteptat = definitie.replacen("CREATE PROCEDURE", "ALTER PROCEDURE", 1);
    assert!(
        text.contains(&asteptat),
        "definitia s-a schimbat:\n{text:?}"
    );
}

/// `--detalii` pe binarul adevarat: in ce difera obiectul, nu doar cat de
/// mult. Pe instantaneul de proba, `pClienti` difera intr-o cifra din cod
/// (`activ = 1` fata de `activ = 0`).
#[test]
fn compara_cu_detalii_spune_in_ce_difera_obiectul() {
    let d = dir("detalii");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();

    let o = ruleaza(&[
        "compara",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--detalii",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(t.contains("DIFERA IN"), "lipseste coloana:\n{t}");
    assert!(t.contains("cod"), "pClienti difera in cod:\n{t}");

    // JSON: detaliile sunt legate de rand prin id, si numai cu --detalii
    let o = ruleaza(&[
        "compara",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--detalii",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o))
        .unwrap_or_else(|e| panic!("iesirea standard nu e JSON curat ({e}):\n{}", out(&o)));
    let det = v["detalii"].as_array().expect("campul detalii");
    assert_eq!(det.len(), 1, "doar obiectul diferit are detalii: {det:?}");
    assert_eq!(det[0]["obiect"], "dbo.pClienti");
    assert_eq!(det[0]["difera_in"], "cod");
    assert_eq!(det[0]["linii_plus"], 1);
    assert_eq!(det[0]["linii_minus"], 1);
    let id = det[0]["id"].as_u64().unwrap();
    let rand = v["randuri"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"].as_u64() == Some(id))
        .expect("id-ul din detalii exista intre randuri");
    assert_eq!(rand["obiect"], "dbo.pClienti");

    // fara --detalii, nici campul, nici coloana
    let o = ruleaza(&[
        "compara",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--json",
    ]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert!(v.get("detalii").is_none(), "{v}");
}

/// Bifa de revizuit, pe binarul adevarat: se salveaza, se reia, si **cade
/// singura** cand obiectul s-a schimbat pe server. Ultima parte e tot rostul
/// amprentei, deci se probeaza, nu se presupune.
#[test]
fn revizuirea_se_tine_minte_si_cade_cand_obiectul_se_schimba() {
    let d = dir("revizuire");
    let date = d.join("date");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let args = |extra: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = vec![
            "revizuire".into(),
            "--sursa".into(),
            i.to_string(),
            "--referinta".into(),
            "Referinta".into(),
        ];
        v.extend(extra.iter().map(|x| x.to_string()));
        v
    };
    let ruleaza_rev = |extra: &[&str]| -> Output {
        let v = args(extra);
        let refs: Vec<&str> = v.iter().map(String::as_str).collect();
        ruleaza_in(&refs, Some(&date))
    };

    // la inceput, nimic bifat
    let o = ruleaza_rev(&["--json"]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert_eq!(v["revizuite"], 0);
    assert_eq!(v["cazute"], 0);

    // marcam obiectul modificat
    let o = ruleaza_rev(&["--marcheaza", "dbo.pClienti"]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ruleaza_rev(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], 1, "bifa trebuie sa se fi salvat: {v}");
    assert_eq!(v["obiecte"][0]["obiect"], "dbo.pClienti");
    assert_eq!(v["obiecte"][0]["baza"], "Client1");

    // acelasi obiect, alta definitie in baza comparata: bifa cade
    let schimbat = d.join("schimbat.json");
    let text = std::fs::read_to_string(&inst).unwrap();
    std::fs::write(
        &schimbat,
        text.replace("WHERE activ = 0", "WHERE activ = 0 AND sters = 0"),
    )
    .unwrap();
    let o = ruleaza_in(
        &[
            "revizuire",
            "--sursa",
            schimbat.to_str().unwrap(),
            "--referinta",
            "Referinta",
            "--json",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(
        v["revizuite"], 0,
        "obiectul s-a schimbat, bifa nu mai e valabila"
    );
    assert_eq!(v["cazute"], 1);
    assert_eq!(v["obiecte"].as_array().unwrap().len(), 0);

    // un obiect care nu e in comparare: eroare clara, nu bifa tacuta
    let o = ruleaza_rev(&["--marcheaza", "dbo.nuExista"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("dbo.nuExista"), "{}", err(&o));

    // scoaterea si golirea
    let o = ruleaza_rev(&["--scoate", "dbo.pClienti"]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ruleaza_rev(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], 0);
    let o = ruleaza_rev(&["--goleste"]);
    assert!(o.status.success(), "{}", err(&o));
}

/// Garda „baza n-a mai fost atinsa", pe binar: planul tine amprentele de la
/// comparare; daca tinta s-a schimbat intre timp, deploy-ul se opreste cu
/// `GM-MOD-012`, spune obiectul pe nume si nu scrie nimic.
#[test]
fn deploy_cu_plan_se_opreste_daca_baza_s_a_schimbat() {
    let d = dir("plan-garda");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let plan = d.join("plan.json");
    let o = ruleaza(&[
        "plan",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-o",
        plan.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let amp = amprenta(&o);
    let p: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&plan).unwrap()).unwrap();
    assert_eq!(
        p["pasi"].as_array().unwrap().len(),
        2,
        "pClienti si pStoc: {p}"
    );
    assert_eq!(p["sarite"], 1, "pLocal exista doar in tinta");

    // Intre plan si deploy, cineva schimba pClienti pe Client1.
    let text = std::fs::read_to_string(&inst).unwrap();
    let schimbat = d.join("schimbat.json");
    std::fs::write(
        &schimbat,
        text.replace("WHERE activ = 0", "WHERE activ = 2"),
    )
    .unwrap();
    let iesire = d.join("out");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        schimbat.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "--plan",
        plan.to_str().unwrap(),
        "--amprenta",
        &amp,
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(!o.status.success(), "garda trebuia sa opreasca");
    let e = err(&o);
    assert!(e.contains("GM-MOD-012"), "{e}");
    assert!(e.contains("Client1: dbo.pClienti a fost modificat"), "{e}");
    assert!(!iesire.exists(), "nu trebuia scris nimic");

    // Pe baza neatinsa, acelasi plan trece si scrie si revenirea.
    let o = ruleaza(&[
        "--json",
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "--plan",
        plan.to_str().unwrap(),
        "--amprenta",
        &amp,
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let r: serde_json::Value = serde_json::from_str(&out(&o)).expect("--json scoate numai JSON");
    assert_eq!(r["obiecte"], 2);
    assert_eq!(r["revenire"].as_array().unwrap().len(), 1, "{r}");
}

/// Scriptul de revenire se scrie din definitiile actuale ale tintei: ce
/// exista se reface cum e acum, ce deploy-ul creeaza se sterge.
#[test]
fn deploy_scrie_revenirea_din_tinta() {
    let d = dir("revenire");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let iesire = d.join("out");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let rev = std::fs::read_to_string(iesire.join("revenire").join("Client1.sql")).unwrap();
    assert!(rev.contains("USE [Client1];"));
    assert!(rev.contains("WHERE activ = 0"), "codul din tinta:\n{rev}");
    assert!(
        !rev.contains("WHERE activ = 1"),
        "nu codul din referinta:\n{rev}"
    );
    assert!(
        rev.contains("IF OBJECT_ID(N'[dbo].[pStoc]') IS NOT NULL DROP PROCEDURE [dbo].[pStoc];"),
        "{rev}"
    );
    assert!(
        !rev.contains("pLocal"),
        "extra nu e in deploy, deci nici in revenire"
    );
}

/// F-D7 si F-D8, pe binarul adevarat: scriptul se opreste dupa un obiect care
/// cade, iar un trigger existent primeste avertisment, si in text, si in JSON.
#[test]
fn deploy_opreste_dupa_obiectul_cazut_si_avertizeaza_pentru_triggere() {
    let d = dir("deploy-avertisment");
    let inst = d.join("inst.json");
    let json = r#"{
      "versiune": 1, "server": "SRV-TEST", "creat": "2026-11-17T10:00:00Z", "nota": "",
      "baze": {
        "Referinta": [
          {"schema":"dbo","nume":"trAudit","tip":"TR","definitie":"CREATE TRIGGER dbo.trAudit ON dbo.t AFTER INSERT AS\nSELECT 2"}
        ],
        "Client1": [
          {"schema":"dbo","nume":"trAudit","tip":"TR","definitie":"CREATE TRIGGER dbo.trAudit ON dbo.t AFTER INSERT AS\nSELECT 1"}
        ]
      }
    }"#;
    std::fs::write(&inst, json).unwrap();
    let iesire = d.join("out");
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        out(&o).contains("Atentie: Client1: dbo.trAudit"),
        "{}",
        out(&o)
    );
    let sql = std::fs::read_to_string(iesire.join("Client1.sql")).unwrap();
    assert!(sql.contains("IF @@ERROR <> 0"), "{sql}");

    let iesire = d.join("out-json");
    let o = ruleaza(&[
        "--json",
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("doar JSON");
    assert_eq!(
        v["avertismente"].as_array().map(|a| a.len()),
        Some(1),
        "{v}"
    );
    std::fs::remove_dir_all(&d).ok();
}

/// F-A9: un obiect dintr-o singura parte se poate citi si din linia de
/// comanda, cu toata partea lui ca diferenta; unul inexistent e refuzat.
#[test]
fn diferente_pe_un_obiect_dintr_o_singura_parte() {
    let d = dir("diferente-unilateral");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let dif = |obiect: &str| {
        ruleaza(&[
            "--json",
            "diferente",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            obiect,
        ])
    };
    for obiect in ["dbo.pStoc", "dbo.pLocal"] {
        let o = dif(obiect);
        assert!(o.status.success(), "{obiect}: {}", err(&o));
        let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("doar JSON");
        assert!(
            !v["randuri"].as_array().unwrap().is_empty(),
            "{obiect}: tot codul e o diferenta: {v}"
        );
    }
    let o = dif("dbo.pNicaieri");
    assert!(!o.status.success());
    assert!(err(&o).contains("nu exista in niciuna"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-DEPLOY-11: `plan` spune amprenta planului, iar `deploy --plan` o cere
/// (`--amprenta`). Un plan schimbat dupa aprobare (un pas scos sau adaugat,
/// alt text final) sau dat fara amprenta se refuza cu `GM-MOD-021`, nimic
/// scris. Pana la audit, garda vedea doar amprentele din fisier.
#[test]
fn deploy_cu_plan_cere_amprenta_aprobata() {
    let d = dir("plan-amprenta");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let plan = d.join("plan.json");
    let o = ruleaza(&[
        "plan",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-o",
        plan.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let text = out(&o);
    let amprenta = amprenta(&o);
    assert!(text.contains(&format!("--amprenta {amprenta}")), "{text}");

    let deploy = |plan: &std::path::Path, amprenta: Option<&str>, iesire: &str| {
        let iesire = d.join(iesire);
        let mut a = vec![
            "deploy",
            "--sursa",
            inst.to_str().unwrap(),
            "--referinta",
            "Referinta",
            "--plan",
            plan.to_str().unwrap(),
            "-d",
            iesire.to_str().unwrap(),
        ];
        if let Some(x) = amprenta {
            a.extend(["--amprenta", x]);
        }
        (ruleaza(&a), iesire)
    };

    // fara amprenta: refuzat
    let (o, iesire) = deploy(&plan, None, "fara");
    assert!(!o.status.success(), "fara --amprenta trebuia refuzat");
    assert!(err(&o).contains("GM-MOD-021"), "{}", err(&o));
    assert!(!iesire.exists(), "nu trebuia scris nimic");

    // un pas scos din plan dupa aprobare: refuzat
    let mut p: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&plan).unwrap()).unwrap();
    p["pasi"].as_array_mut().unwrap().pop();
    let schimbat = d.join("schimbat.json");
    std::fs::write(&schimbat, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let (o, iesire) = deploy(&schimbat, Some(&amprenta), "schimbat");
    assert!(!o.status.success(), "planul schimbat trebuia refuzat");
    assert!(err(&o).contains("GM-MOD-021"), "{}", err(&o));
    assert!(!iesire.exists(), "nu trebuia scris nimic");

    // planul aprobat, cu amprenta lui: trece (si cu majuscule)
    let (o, iesire) = deploy(&plan, Some(&amprenta.to_uppercase()), "bun");
    assert!(o.status.success(), "{}", err(&o));
    assert!(iesire.exists());
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn planul_altei_referinte_e_refuzat() {
    let d = dir("plan-ref");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let plan = d.join("plan.json");
    let o = ruleaza(&[
        "plan",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-o",
        plan.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let amp = amprenta(&o);
    let o = ruleaza(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Client1",
        "--plan",
        plan.to_str().unwrap(),
        "--amprenta",
        &amp,
        "-d",
        d.join("out").to_str().unwrap(),
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("martorul"), "{}", err(&o));
}

/// Etapa 26, pe binar: un text final care nu se mai inchide se spune la
/// `editare` (text si JSON) si la `deploy` (avertisment), fara server.
#[test]
fn textul_final_stricat_se_spune_la_editare_si_la_deploy() {
    let d = dir("structura");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let stricat = d.join("stricat.sql");
    std::fs::write(
        &stricat,
        "CREATE PROCEDURE dbo.pClienti AS\nBEGIN\nSELECT nume FROM Clienti WHERE activ = 1",
    )
    .unwrap();
    let editare = |json: bool, extra: &[&str]| {
        let mut a: Vec<&str> = if json { vec!["--json"] } else { vec![] };
        a.extend([
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
        ]);
        a.extend(extra);
        ruleaza_in(&a, Some(&date))
    };
    let o = editare(false, &["--din-fisier", stricat.to_str().unwrap()]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        out(&o).contains("Atentie: textul final nu se mai compileaza: linia 2: BEGIN fara END."),
        "{}",
        out(&o)
    );
    let o = editare(true, &[]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("doar JSON");
    assert_eq!(v["probleme"][0]["linie"], 2, "{v}");

    let iesire = d.join("out");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        out(&o).contains("codul lui dbo.pClienti nu se inchide (linia 2)"),
        "{}",
        out(&o)
    );

    // pe server: un instantaneu nu e server, deci refuz clar, cu codul lui
    let o = editare(false, &["--pe-server"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-DB-012"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// „Aplica", „Omite" si deploy-ul cu textul final, fara fereastra
/// (`docs/agenti/cod.md`), pe binar: textul final se salveaza in sesiune si ajunge
/// in deploy; obiectul omis nu.
#[test]
fn editarea_si_omiterea_ajung_in_deploy() {
    let d = dir("editare");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let baza = [
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--baza",
        "Client1",
        "--obiect",
    ];

    // pClienti difera (activ = 1 / 0): o diferenta, numerotata 1
    let mut a: Vec<&str> = vec!["--json", "editare"];
    a.extend(baza);
    a.push("dbo.pClienti");
    let o = ruleaza_in(&a, Some(&date));
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["editat"], false);
    assert_eq!(v["diferente"].as_array().unwrap().len(), 1, "{v}");

    // numar inexistent: eroare, cod nenul
    let mut a: Vec<&str> = vec!["editare"];
    a.extend(baza);
    a.extend(["dbo.pClienti", "--aplica", "7"]);
    let o = ruleaza_in(&a, Some(&date));
    assert!(!o.status.success());
    assert!(err(&o).contains("nu exista diferenta 7"), "{}", err(&o));

    // un text scris de mana
    let manual = d.join("manual.sql");
    std::fs::write(
        &manual,
        "CREATE PROCEDURE dbo.pClienti AS\nSELECT nume FROM Clienti WHERE activ = 42",
    )
    .unwrap();
    let mut a: Vec<&str> = vec!["--json", "editare"];
    a.extend(baza);
    a.extend(["dbo.pClienti", "--din-fisier", manual.to_str().unwrap()]);
    let o = ruleaza_in(&a, Some(&date));
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(
        (v["editat"].as_bool(), v["manual"].as_bool()),
        (Some(true), Some(true))
    );

    // pStoc se omite
    let o = ruleaza_in(
        &[
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--omite",
            "dbo.pStoc",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));

    let iesire = d.join("out");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(iesire.join("Client1.sql")).unwrap();
    assert!(sql.contains("WHERE activ = 42"), "textul final:\n{sql}");
    assert!(!sql.contains("WHERE activ = 1"), "nu codul din referinta");
    assert!(!sql.contains("pStoc"), "pStoc e omis:\n{sql}");

    // reset: inapoi la codul din referinta
    let mut a: Vec<&str> = vec!["editare"];
    a.extend(baza);
    a.extend(["dbo.pClienti", "--reset"]);
    assert!(ruleaza_in(&a, Some(&date)).status.success());
    let iesire2 = d.join("out2");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire2.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(iesire2.join("Client1.sql")).unwrap();
    assert!(
        sql.contains("WHERE activ = 1") && !sql.contains("activ = 42"),
        "{sql}"
    );
}

/// Deploy-ul scris din `cli` tine minte obiectele ca „deployate", cu amprenta
/// lor: coloana Deploy din fereastra se umple si cand deploy-ul s-a facut din
/// linia de comanda. Fara asta, cele doua jumatati ale aplicatiei ar tine
/// evidente separate — exact divergenta din v3.4.
#[test]
fn deploy_ul_din_cli_tine_minte_obiectele_deployate() {
    let d = dir("deploy-marcaj");
    let date = d.join("date");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            inst.to_str().unwrap(),
            "--referinta",
            "Referinta",
            "-d",
            d.join("dep").to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));

    let sesiune = cauta_sesiunea(&date);
    let v: serde_json::Value = serde_json::from_str(&sesiune).expect("sesiune JSON valida");
    let deployate = &v["date"]["revizuire"]["deployate"]["Client1"];
    assert!(
        deployate["dbo.pClienti"].is_object() && deployate["dbo.pStoc"].is_object(),
        "obiectele deployate lipsesc din sesiune: {v}"
    );
    assert!(
        deployate["dbo.pLocal"].is_null(),
        "ce exista doar in tinta nu s-a deployat, deci nu se marcheaza: {v}"
    );
    assert!(
        deployate["dbo.vFacturi"].is_null(),
        "obiectul cu diferenta cosmetica nu intra in deploy: {v}"
    );
    assert!(
        deployate["dbo.pStoc"]["curent"].is_null(),
        "pStoc nu exista in tinta: n-are amprenta acolo: {v}"
    );
    // marcajul e pe amprenta, nu pe nume
    assert!(
        deployate["dbo.pClienti"]["referinta"].is_string(),
        "fara amprenta, marcajul n-ar cadea cand obiectul se schimba: {v}"
    );
}

/// Calea singurului fisier de sesiune din directorul de date al testului.
fn cale_sesiune(date: &Path) -> PathBuf {
    fn cauta(dir: &Path, gasite: &mut Vec<PathBuf>) {
        let Ok(intrari) = std::fs::read_dir(dir) else {
            return;
        };
        for e in intrari.flatten() {
            let cale = e.path();
            if cale.is_dir() {
                cauta(&cale, gasite);
            } else if cale.extension().is_some_and(|x| x == "dat") {
                gasite.push(cale);
            }
        }
    }
    let mut gasite = Vec::new();
    cauta(date, &mut gasite);
    assert_eq!(gasite.len(), 1, "o singura sesiune salvata: {gasite:?}");
    gasite.remove(0)
}

/// Sesiunea testului ca JSON. Pe Windows fisierul e criptat cu DPAPI, deci
/// **nu** se poate citi ca text: se trece prin `protejare`, la fel ca
/// aplicatia. Un `read_to_string` aici cade pe Windows cu „stream did not
/// contain valid UTF-8", si cade in test, nu in produs.
fn cauta_sesiunea(date: &Path) -> String {
    let cale = cale_sesiune(date);
    let brut = std::fs::read(&cale).unwrap();
    if !gmotion_platforma::protejare::e_criptat() {
        assert!(
            brut.starts_with(gmotion_platforma::protejare::MARCAJ_CLAR),
            "fara criptare, fisierul trebuie sa spuna in clar ca e in clar"
        );
    }
    let clar = gmotion_platforma::protejare::deprotejeaza(&brut)
        .expect("sesiunea scrisa de acest binar se poate citi pe aceeasi masina");
    String::from_utf8(clar).expect("sesiunea e JSON UTF-8")
}

/// `impact` pe binarul adevarat: cine foloseste obiectul vine din codul bazei
/// comparate, iar JSON-ul are nivelul si motivele.
#[test]
fn impactul_arata_cine_foloseste_obiectul() {
    let d = dir("impact");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let text = std::fs::read_to_string(&inst).unwrap();
    std::fs::write(
        &inst,
        text.replace(
            "dbo.pLocal AS\\nSELECT 1",
            "dbo.pLocal AS\\nEXEC dbo.pClienti -- dbo.vFacturi",
        ),
    )
    .unwrap();
    let i = inst.to_str().unwrap();
    let o = ruleaza(&[
        "impact",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--obiect",
        "dbo.pClienti",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    let x = &v["obiecte"][0];
    assert_eq!(x["obiect"], "dbo.pClienti");
    assert_eq!(x["folosit_de"], 1);
    assert_eq!(x["cine_il_foloseste"][0], "dbo.pLocal");
    assert!(x["nivel"].is_string());

    // si invers: pLocal (Extra, doar in Client1) foloseste pClienti, luat
    // din Client1, singurul loc unde exista pLocal
    let o = ruleaza(&[
        "impact",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--obiect",
        "dbo.pLocal",
        "--json",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert_eq!(v["obiecte"][0]["foloseste"][0], "dbo.pClienti", "{v}");
    let o = ruleaza(&[
        "impact",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--obiect",
        "dbo.pLocal",
    ]);
    assert!(out(&o).contains("foloseste  dbo.pClienti"), "{}", out(&o));

    // vFacturi e doar in comentariu: nu e folosit
    let o = ruleaza(&["impact", "--sursa", i, "--referinta", "Referinta"]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(
        t.contains("dbo.pClienti") && t.contains("folosit de 1 obiect"),
        "{t}"
    );

    let o = ruleaza(&[
        "impact",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "--obiect",
        "dbo.nuExista",
    ]);
    assert!(!o.status.success());
}

/// Nota pusa din `cli` se salveaza in sesiune, se arata, si se sterge cu
/// text gol.
#[test]
fn nota_se_pune_si_se_sterge_din_cli() {
    let d = dir("nota");
    let date = d.join("date");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let rev = |extra: &[&str]| -> Output {
        let mut v = vec!["revizuire", "--sursa", i, "--referinta", "Referinta"];
        v.extend_from_slice(extra);
        ruleaza_in(&v, Some(&date))
    };
    let o = rev(&["--nota", "dbo.pClienti", "--text", "a ramas aici"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("a ramas aici"), "{}", out(&o));
    let o = rev(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["note"][0]["obiect"], "dbo.pClienti");
    assert_eq!(v["note"][0]["text"], "a ramas aici");
    let o = rev(&["--nota", "dbo.pClienti", "--text", ""]);
    assert!(o.status.success(), "{}", err(&o));
    let o = rev(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["note"].as_array().map(Vec::len), Some(0));
    // fara --text, clap refuza
    assert!(!rev(&["--nota", "dbo.pClienti"]).status.success());
}

/// C3 / C4 din `cercetare/audit-qa-2026-11-18.md`: `revizuire --baze T2` sau
/// `editare --baza T2` stergeau munca facuta pe T1, fiindca T1 n-avea randuri
/// in compararea de acum. Un „omis" pierdut inseamna obiect ajuns inapoi in
/// deploy.
#[test]
fn munca_unei_baze_nu_se_pierde_cand_compari_cu_alta() {
    let d = dir("doua-baze");
    let date = d.join("date");
    let inst = d.join("inst.json");
    std::fs::write(
        &inst,
        r#"{"versiune":1,"server":"SRV","creat":"2026-11-18T10:00:00Z","nota":"","baze":{
          "Ref":[
            {"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 1"},
            {"schema":"dbo","nume":"pCom","tip":"P","definitie":"CREATE PROC dbo.pCom AS SELECT 2"}],
          "T1":[
            {"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 11"},
            {"schema":"dbo","nume":"pCom","tip":"P","definitie":"CREATE PROC dbo.pCom AS SELECT 12"}],
          "T2":[
            {"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 21"},
            {"schema":"dbo","nume":"pCom","tip":"P","definitie":"CREATE PROC dbo.pCom AS SELECT 22"}]}}"#,
    )
    .unwrap();
    let i = inst.to_str().unwrap();
    let rev = |baza: &str, extra: &[&str]| -> Output {
        let mut v = vec![
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Ref",
            "--baze",
            baza,
        ];
        v.extend_from_slice(extra);
        ruleaza_in(&v, Some(&date))
    };

    // ziua 1: bifa pe T1
    let o = rev("T1", &["--marcheaza", "dbo.pDiff"]);
    assert!(o.status.success(), "{}", err(&o));
    // ziua 2: alta baza, alta treaba
    let o = rev("T2", &["--omite", "dbo.pCom"]);
    assert!(o.status.success(), "{}", err(&o));

    // bifa de pe T1 e intacta
    let o = rev("T1", &["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(
        v["obiecte"].as_array().map(Vec::len),
        Some(1),
        "bifa din T1 trebuie sa fie intacta: {}",
        out(&o)
    );
    // si omisiunea de pe T2
    let o = rev("T2", &["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(
        v["omise"].as_array().map(Vec::len),
        Some(1),
        "omisiunea din T2 trebuie sa fie intacta: {}",
        out(&o)
    );

    // textul final al unei baze nu se pierde cand se editeaza alta
    let ed = |baza: &str, extra: &[&str]| -> Output {
        let mut v = vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Ref",
            "--baza",
            baza,
            "--obiect",
            "dbo.pDiff",
        ];
        v.extend_from_slice(extra);
        ruleaza_in(&v, Some(&date))
    };
    let fisier = d.join("scris.sql");
    std::fs::write(&fisier, "CREATE PROC dbo.pDiff AS SELECT 999").unwrap();
    let o = ed("T1", &["--din-fisier", fisier.to_str().unwrap()]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ed("T2", &["--aplica-toate"]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ed("T1", &["--arata-final"]);
    assert!(
        out(&o).contains("SELECT 999"),
        "textul final al lui T1 trebuie sa fie intact:\n{}",
        out(&o)
    );
    std::fs::remove_dir_all(&d).ok();
}

/// F-C1, F-C2 si F-C3 din `cercetare/audit-qa-2026-11-18.md`:
/// `revizuire --marcheaza` bifa doar **prima** baza (tacut), `export` scria
/// mereu „NU" la Rezolvat si Omis, iar `editare --arata-final` amesteca
/// progresul in iesirea standard, deci fisierul redirectat incepea cu
/// „Citesc referinta...".
#[test]
fn cli_marcheaza_pe_toate_bazele_exporta_starea_si_nu_amesteca_progresul() {
    let d = dir("cli-fc");
    let date = d.join("date");
    let inst = d.join("inst.json");
    std::fs::write(
        &inst,
        r#"{"versiune":1,"server":"SRV","creat":"2026-11-19T10:00:00Z","nota":"","baze":{
          "Ref":[{"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 1"}],
          "T1":[{"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 11"}],
          "T2":[{"schema":"dbo","nume":"pDiff","tip":"P","definitie":"CREATE PROC dbo.pDiff AS SELECT 21"}]}}"#,
    )
    .unwrap();
    let i = inst.to_str().unwrap();

    // F-C1: o singura chemare bifeaza obiectul in ambele baze comparate
    let o = ruleaza_in(
        &[
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Ref",
            "--marcheaza",
            "dbo.pDiff",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let o = ruleaza_in(
        &["revizuire", "--sursa", i, "--referinta", "Ref", "--json"],
        Some(&date),
    );
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(
        v["revizuite"],
        2,
        "bifa merge pe toate bazele comparate: {}",
        out(&o)
    );

    // F-C2: exportul spune ce s-a revizuit, nu „NU" peste tot
    let csv = d.join("export.csv");
    let o = ruleaza_in(
        &[
            "export",
            "--sursa",
            i,
            "--referinta",
            "Ref",
            "--iesire",
            csv.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(
        text.lines().skip(1).all(|l| l.contains(";DA")),
        "starea de revizuire ajunge in CSV:\n{text}"
    );

    // F-C3: cu --arata-final, iesirea standard e numai textul
    let o = ruleaza_in(
        &[
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Ref",
            "--baza",
            "T1",
            "--obiect",
            "dbo.pDiff",
            "--arata-final",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        out(&o).starts_with("CREATE PROC"),
        "nimic inaintea textului:\n{}",
        out(&o)
    );
    std::fs::remove_dir_all(&d).ok();
}

/// `editare` numara diferentele ca editorul (instructiunile consecutive care
/// merg in acelasi loc sunt una) si lasa o diferenta unde spune omul
/// (`--la`), ca tragerea in editor (etapa 23). Pe binarul adevarat.
#[test]
fn editarea_numara_pe_grupuri_si_lasa_unde_ii_spui() {
    let d = dir("editare-la");
    let inst = d.join("inst.json");
    let ob = |t: &str| serde_json::json!([{"schema":"dbo","nume":"rptInventar_Situatie","tip":"P","definitie":t}]);
    let v = serde_json::json!({
        "versiune": 1, "server": "srv", "creat": "", "nota": "",
        "baze": {
            "Martor": ob(include_str!("../../../cercetare/machete/editor-lizibil/martor.sql")),
            "Modificata": ob(include_str!("../../../cercetare/machete/editor-lizibil/modificata.sql")),
        }
    });
    std::fs::write(&inst, v.to_string()).unwrap();
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let baza = [
        "editare",
        "--sursa",
        i,
        "--referinta",
        "Martor",
        "--baza",
        "Modificata",
        "--obiect",
        "dbo.rptInventar_Situatie",
    ];
    let cu = |extra: &[&str], json: bool| {
        let mut a: Vec<&str> = if json { vec!["--json"] } else { vec![] };
        a.extend(baza);
        a.extend_from_slice(extra);
        ruleaza_in(&a, Some(&date))
    };

    let o = cu(&[], true);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    let dif = v["diferente"].as_array().unwrap();
    assert_eq!(dif.len(), 3, "antet, grupul declare/set/select, @SQL: {v}");
    assert_eq!(dif[1]["instructiuni"], 4, "{v}");

    // --la cere o singura diferenta
    let o = cu(&["--aplica", "1,2", "--la", "3"], false);
    assert!(!o.status.success());
    assert!(err(&o).contains("o singura diferenta"), "{}", err(&o));

    // grupul lasat inaintea liniei 24 (linia goala de dupa `join`)
    let o = cu(&["--aplica", "2", "--la", "24"], false);
    assert!(o.status.success(), "{}", err(&o));
    let o = cu(&["--arata-final"], false);
    let t = out(&o);
    let linii: Vec<&str> = t.lines().collect();
    assert!(linii[22].starts_with("join #Person"), "{t}");
    assert!(
        linii[23].starts_with("declare  @InventoryCommissionName"),
        "{t}"
    );
    assert!(
        linii[26].starts_with("select @InventoryCommissionName = left("),
        "{t}"
    );
    assert_eq!(linii[27], "", "linia goala ramane dupa grup");
}

/// B1 din `cercetare/audit-qa-2026-11-22.md`: o sesiune care exista dar nu se
/// poate citi opreste deploy-ul, planul si exportul. Inainte, deploy-ul iesea
/// cu 0 si scria si obiectele omise.
#[test]
fn sesiunea_care_nu_se_citeste_opreste_deploy_ul() {
    let d = dir("sesiune-stricata");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let o = ruleaza_in(
        &[
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--omite",
            "dbo.pStoc",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let cale = cale_sesiune(&date);
    let text = std::fs::read(&cale).unwrap();
    std::fs::write(&cale, &text[..text.len() / 2]).unwrap();

    let iesire = d.join("out");
    let iesire_s = iesire.to_str().unwrap();
    let csv = d.join("e.csv");
    let plan = d.join("plan.json");
    for args in [
        vec![
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire_s,
        ],
        vec![
            "plan",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            plan.to_str().unwrap(),
        ],
        vec![
            "export",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            csv.to_str().unwrap(),
        ],
    ] {
        let o = ruleaza_in(&args, Some(&date));
        assert!(
            !o.status.success(),
            "{}: trebuia sa cada pe sesiunea stricata\n{}",
            args[0],
            err(&o)
        );
        assert!(err(&o).contains("GM-PLAT-"), "{}: {}", args[0], err(&o));
    }
    assert!(!iesire.exists(), "niciun script scris");
    assert!(!plan.exists() && !csv.exists());
}

/// F-D5 din `cercetare/audit-qa-2026-11-22.md`: un text final schimbat dupa
/// `plan` opreste `deploy --plan`; inainte, mesajul spunea „n-a mai fost
/// atinsa" si scriptul avea textul nou.
#[test]
fn deploy_cu_plan_se_opreste_daca_textul_final_s_a_schimbat() {
    let d = dir("plan-text-final");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let plan = d.join("plan.json");
    let text = |nume: &str, corp: &str| {
        let f = d.join(nume);
        std::fs::write(&f, format!("CREATE PROCEDURE dbo.pClienti AS\n{corp}")).unwrap();
        f
    };
    let editeaza = |f: &Path| {
        let o = ruleaza_in(
            &[
                "editare",
                "--sursa",
                i,
                "--referinta",
                "Referinta",
                "--baza",
                "Client1",
                "--obiect",
                "dbo.pClienti",
                "--din-fisier",
                f.to_str().unwrap(),
            ],
            Some(&date),
        );
        assert!(o.status.success(), "{}", err(&o));
    };
    editeaza(&text("unu.sql", "SELECT 1 AS aprobat"));
    let o = ruleaza_in(
        &[
            "plan",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            plan.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let amp = amprenta(&o);
    let deploy = |dest: &str| {
        let iesire = d.join(dest);
        let o = ruleaza_in(
            &[
                "deploy",
                "--sursa",
                i,
                "--referinta",
                "Referinta",
                "--plan",
                plan.to_str().unwrap(),
                "--amprenta",
                &amp,
                "-d",
                iesire.to_str().unwrap(),
            ],
            Some(&date),
        );
        (o, iesire)
    };
    let (o, iesire) = deploy("bun");
    assert!(o.status.success(), "neschimbat, trece: {}", err(&o));
    assert!(std::fs::read_to_string(iesire.join("Client1.sql"))
        .unwrap()
        .contains("aprobat"));

    editeaza(&text("doi.sql", "SELECT 666 AS scris_dupa_plan"));
    let (o, iesire) = deploy("rau");
    assert!(!o.status.success(), "textul s-a schimbat dupa plan");
    assert!(err(&o).contains("GM-MOD-012"), "{}", err(&o));
    assert!(
        err(&o).contains("textul final al lui dbo.pClienti"),
        "{}",
        err(&o)
    );
    assert!(!iesire.exists());
}

/// C9 din `cercetare/audit-qa-2026-11-22.md`: `editare` taie blocurile ca
/// fereastra, dupa `uneste_cursor` din configurare. Cu ciclul cursorului unit,
/// doua schimbari in el sunt o singura diferenta.
#[test]
fn editarea_tine_cont_de_uneste_cursor_din_configurare() {
    let d = dir("uneste-cursor");
    let m = "CREATE PROCEDURE dbo.pCur AS\\nDECLARE c CURSOR FOR SELECT id FROM t\\nOPEN c\\nFETCH NEXT FROM c INTO @id\\nWHILE @@FETCH_STATUS = 0\\nBEGIN\\nUPDATE t SET a = 1 WHERE id = @id\\nFETCH NEXT FROM c INTO @id\\nEND\\nCLOSE c\\nDEALLOCATE c";
    let t = m
        .replace("FOR SELECT id FROM t", "FOR SELECT id FROM t WHERE x = 1")
        .replace("SET a = 1", "SET a = 2");
    let inst = d.join("inst.json");
    std::fs::write(
        &inst,
        format!(
            r#"{{"versiune":1,"server":"SRV-TEST","creat":"2026-11-17T10:00:00Z","nota":"","baze":{{
            "Referinta":[{{"schema":"dbo","nume":"pCur","tip":"P","definitie":"{m}"}}],
            "Client1":[{{"schema":"dbo","nume":"pCur","tip":"P","definitie":"{t}"}}]}}}}"#
        ),
    )
    .unwrap();
    let date = d.join("date");
    std::fs::create_dir_all(&date).unwrap();
    let numara = || {
        let o = ruleaza_in(
            &[
                "--json",
                "editare",
                "--sursa",
                inst.to_str().unwrap(),
                "--referinta",
                "Referinta",
                "--baza",
                "Client1",
                "--obiect",
                "dbo.pCur",
            ],
            Some(&date),
        );
        assert!(o.status.success(), "{}", err(&o));
        let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
        v["diferente"].as_array().unwrap().len()
    };
    assert_eq!(numara(), 2, "implicit: blocuri separate");
    std::fs::write(date.join("configurare.json"), r#"{"uneste_cursor": true}"#).unwrap();
    assert_eq!(numara(), 1, "cu ciclul cursorului unit");
}

/// C10 din `cercetare/audit-qa-2026-11-22.md`: `revizuire --goleste` sterge
/// doar bifele; textul final scris de mana ramane si ajunge in deploy. Nu se
/// combina cu `--marcheaza` (inainte, `--marcheaza` era ignorat tacut).
#[test]
fn golirea_pastreaza_textele_finale_si_refuza_alte_actiuni() {
    let d = dir("goleste");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let manual = d.join("m.sql");
    std::fs::write(
        &manual,
        "CREATE PROCEDURE dbo.pClienti AS\nSELECT 42 AS pastrat",
    )
    .unwrap();
    let rev = |extra: &[&str]| {
        let mut a = vec!["revizuire", "--sursa", i, "--referinta", "Referinta"];
        a.extend_from_slice(extra);
        ruleaza_in(&a, Some(&date))
    };
    assert!(rev(&["--marcheaza", "dbo.pClienti"]).status.success());
    let o = ruleaza_in(
        &[
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
            "--din-fisier",
            manual.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));

    let o = rev(&["--goleste", "--marcheaza", "dbo.pStoc"]);
    assert!(!o.status.success(), "combinatia se refuza");
    let o = rev(&["--goleste"]);
    assert!(o.status.success(), "{}", err(&o));
    let o = rev(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], 0, "bifa s-a sters");

    let iesire = d.join("out");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(iesire.join("Client1.sql")).unwrap();
    assert!(
        sql.contains("SELECT 42 AS pastrat"),
        "textul final a ramas:\n{sql}"
    );
}

/// `testeaza` (butonul „Testeaza conexiunea", din cli): pe un instantaneu
/// spune ca n-are ce testa; fara server, cod nenul si mesaj pe erori.
#[test]
fn testeaza_cere_server() {
    let d = dir("testeaza");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let o = ruleaza(&["testeaza", "--sursa", inst.to_str().unwrap()]);
    assert!(!o.status.success());
    assert!(err(&o).contains("[GM-CLI-001]"), "{}", err(&o));
    assert!(err(&o).contains("--server"), "{}", err(&o));
    assert!(out(&o).is_empty());
}

/// O teava inchisa de cititor (`gmotion compara | head -1`) nu e o eroare:
/// inainte, `println!` dadea panica si comanda iesea cu 134.
#[test]
fn teava_inchisa_nu_e_panica() {
    use std::process::{Command, Stdio};
    let d = dir("teava");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let mut c = Command::new(env!("CARGO_BIN_EXE_gmotion"))
        .args([
            "compara",
            "--sursa",
            inst.to_str().unwrap(),
            "--referinta",
            "Referinta",
        ])
        .env("GMOTION_DIR_DATE", d.join("date"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(c.stdout.take());
    let o = c.wait_with_output().unwrap();
    let erori = String::from_utf8_lossy(&o.stderr);
    assert!(!erori.contains("panicked"), "{erori}");
    assert_eq!(o.status.code(), Some(0), "{erori}");
}

/// Un text final salvat din Notepad (cu BOM) nu duce BOM-ul in mijlocul
/// scriptului de deploy.
#[test]
fn bom_ul_din_textul_final_nu_ajunge_in_script() {
    let d = dir("bom-text-final");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let f = d.join("t.sql");
    std::fs::write(&f, "\u{feff}CREATE PROCEDURE dbo.pClienti AS\nSELECT 5").unwrap();
    let o = ruleaza_in(
        &[
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
            "--din-fisier",
            f.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let iesire = d.join("out");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-d",
            iesire.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(iesire.join("Client1.sql")).unwrap();
    assert!(sql.contains("SELECT 5"));
    assert_eq!(
        sql.matches('\u{feff}').count(),
        1,
        "doar BOM-ul de la inceputul fisierului"
    );
}

/// F-C5: `export` si `instantaneu` pe `--json` spun pe iesirea standard ce
/// au scris (inainte, nimic).
#[test]
fn export_si_instantaneu_scriu_json() {
    let d = dir("json-fisiere");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let csv = d.join("e.csv");
    let o = ruleaza(&[
        "--json",
        "export",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
        "-o",
        csv.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON");
    assert!(v["randuri"].as_u64().unwrap() > 0, "{v}");
    let copie = d.join("copie.json");
    let o = ruleaza(&[
        "--json",
        "instantaneu",
        "--sursa",
        i,
        "-o",
        copie.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON");
    assert_eq!(v["baze"], 2, "{v}");
}

/// F-C7: `diagnostic` pe o configurare stricata spune totusi restul, apoi
/// iese cu eroarea; `--cate 0` si `--cate` fara `cate-n` sunt refuzate.
#[test]
fn diagnostic_pe_configurare_stricata_si_cate_invalid() {
    let d = dir("diag-stricat");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("configurare.json"), "{ stricat").unwrap();
    let o = ruleaza_in(&["diagnostic"], Some(&d));
    assert!(!o.status.success());
    assert!(
        out(&o).contains("Director de date"),
        "restul se spune: {}",
        out(&o)
    );
    assert!(err(&o).contains("GM-PLAT"), "{}", err(&o));

    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    for extra in [
        vec!["--cate", "0", "--mod-fisiere", "cate-n"],
        vec!["--cate", "5"],
    ] {
        let mut a = vec!["deploy", "--sursa", i, "--referinta", "Referinta", "-d"];
        let dest = d.join("out");
        let dest_s = dest.to_str().unwrap().to_string();
        a.push(&dest_s);
        a.extend(extra.iter().copied());
        let o = ruleaza(&a);
        assert!(!o.status.success(), "{extra:?}");
        assert!(!dest.exists());
    }
}

/// N4, N5 si omiterea dupa plan (auditul 2026-11-23): o decizie salvata care
/// nu mai e valabila opreste deploy-ul (GM-MOD-018), nu dispare tacut.
#[test]
fn deciziile_cazute_opresc_deploy_ul() {
    let d = dir("decizii-cazute");
    let date = d.join("date");
    let inst = |nume: &str, tinta: &str| {
        let f = d.join(nume);
        std::fs::write(
            &f,
            format!(
                r#"{{"versiune":1,"server":"SRV","creat":"2026-11-23T10:00:00Z","nota":"","baze":{{
                "M":[{{"schema":"dbo","nume":"x","tip":"P","definitie":"CREATE PROCEDURE dbo.x AS SELECT 'martor'"}}],
                "T":[{{"schema":"dbo","nume":"x","tip":"P","definitie":"{tinta}"}}]}}}}"#
            ),
        )
        .unwrap();
        f.to_str().unwrap().to_string()
    };
    let o1 = inst("o1.json", "CREATE PROCEDURE dbo.x AS SELECT 'client'");
    let o2 = inst(
        "o2.json",
        "CREATE PROCEDURE dbo.x AS SELECT 'client' -- hotfix\\nSELECT 'urgent'",
    );
    let rul = |a: &[&str]| ruleaza_in(a, Some(&date));
    let deploy = |sursa: &str, dest: &str, extra: &[&str]| {
        let iesire = d.join(dest);
        let mut a = vec!["deploy", "--sursa", sursa, "--referinta", "M", "-d"];
        let s = iesire.to_str().unwrap().to_string();
        a.push(&s);
        a.extend_from_slice(extra);
        (rul(&a), iesire)
    };

    // 1. omis, apoi schimbat in Modificata
    assert!(rul(&[
        "revizuire",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "--omite",
        "dbo.x"
    ])
    .status
    .success());
    let (o, iesire) = deploy(&o2, "d1", &[]);
    assert!(!o.status.success(), "omis apoi schimbat");
    assert!(err(&o).contains("GM-MOD-018"), "{}", err(&o));
    assert!(!iesire.exists());
    assert!(rul(&[
        "revizuire",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "--scoate",
        "dbo.x"
    ])
    .status
    .success());

    // 2. text final facut pe versiunea veche
    let f = d.join("t.sql");
    std::fs::write(&f, "CREATE PROCEDURE dbo.x AS SELECT 'pastrat'").unwrap();
    assert!(rul(&[
        "editare",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "--baza",
        "T",
        "--obiect",
        "dbo.x",
        "--din-fisier",
        f.to_str().unwrap(),
    ])
    .status
    .success());
    let (o, _) = deploy(&o2, "d2", &[]);
    assert!(!o.status.success(), "text final cazut");
    assert!(err(&o).contains("GM-MOD-018"), "{}", err(&o));
    assert!(rul(&[
        "editare",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "--baza",
        "T",
        "--obiect",
        "dbo.x",
        "--reset"
    ])
    .status
    .success());

    // 3. omis dupa plan
    let plan = d.join("plan.json");
    let o = rul(&[
        "plan",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "-o",
        plan.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let amp = amprenta(&o);
    assert!(rul(&[
        "revizuire",
        "--sursa",
        &o1,
        "--referinta",
        "M",
        "--omite",
        "dbo.x"
    ])
    .status
    .success());
    let (o, _) = deploy(
        &o1,
        "d3",
        &["--plan", plan.to_str().unwrap(), "--amprenta", &amp],
    );
    assert!(!o.status.success(), "omis dupa plan");
    assert!(err(&o).contains("GM-MOD-018"), "{}", err(&o));
}

/// N8 din auditul 2026-11-23: cu iesirea standard inchisa, `deploy` isi face
/// totusi treaba (progresul nu e rezultatul comenzii); inainte iesea cu 0 fara
/// sa scrie nimic. Si tabelul lui `compara` (N7) nu mai da panica.
#[test]
fn teava_inchisa_nu_opreste_o_comanda_cu_efect() {
    use std::process::{Command, Stdio};
    let d = dir("teava-efect");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let ruleaza_inchis = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_gmotion"))
            .args(args)
            .env("GMOTION_DIR_DATE", d.join("date"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(c.stdout.take());
        c.wait_with_output().unwrap()
    };
    let iesire = d.join("out");
    let o = ruleaza_inchis(&[
        "deploy",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
        "-d",
        iesire.to_str().unwrap(),
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(iesire.join("Client1.sql").exists(), "deploy-ul s-a scris");
    let o = ruleaza_inchis(&[
        "compara",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Referinta",
    ]);
    let erori = String::from_utf8_lossy(&o.stderr);
    assert!(!erori.contains("panicked"), "{erori}");
    assert_eq!(o.status.code(), Some(0), "{erori}");
}

/// `editare --aplica ""` (variabila goala intr-un script) e eroare, nu un
/// text final egal cu Modificata salvat tacut (auditul 2026-11-23).
#[test]
fn aplica_gol_e_eroare() {
    let d = dir("aplica-gol");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    for gol in ["", ","] {
        let o = ruleaza_in(
            &[
                "editare",
                "--sursa",
                inst.to_str().unwrap(),
                "--referinta",
                "Referinta",
                "--baza",
                "Client1",
                "--obiect",
                "dbo.pClienti",
                "--aplica",
                gol,
            ],
            Some(&d.join("date")),
        );
        assert!(!o.status.success(), "{gol:?}");
        assert!(err(&o).contains("GM-CLI-001"), "{}", err(&o));
    }
}

/// Instantaneu pentru K-CLI-01 / K-CLI-02 (auditul Kamikaze 2026-12-14):
/// in `dbo.p`, diferenta 1 e modificata (`SELECT 2` / `SELECT 3`), diferenta
/// 2 exista doar in Modificata (`DELETE`); `dbo.q` difera si el, ca deploy-ul
/// sa aiba ce scrie si cand `dbo.p` lipseste.
fn scrie_instantaneu_editare(cale: &Path) {
    let json = r#"{"versiune":1,"server":"S","creat":"","nota":"","baze":{
      "R":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROCEDURE dbo.p AS\nBEGIN\n  SELECT 1;\n  SELECT 2;\nEND"},
           {"schema":"dbo","nume":"q","tip":"P","definitie":"CREATE PROCEDURE dbo.q AS\nSELECT 10"}],
      "C":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROCEDURE dbo.p AS\nBEGIN\n  SELECT 1;\n  SELECT 3;\n  DELETE FROM t WHERE x = 1;\nEND"},
           {"schema":"dbo","nume":"q","tip":"P","definitie":"CREATE PROCEDURE dbo.q AS\nSELECT 11"}]}}"#;
    std::fs::write(cale, json).unwrap();
}

/// K-CLI-01: `--aplica N --la L` pe o diferenta care exista doar in
/// Modificata n-are nimic de adus din martor. Inainte salva textul Modificatei
/// ca text final, cu iesire 0, iar `deploy` scotea apoi obiectul din script
/// fara niciun semn.
#[test]
fn aplica_la_pe_o_diferenta_doar_in_modificata_e_eroare() {
    let d = dir("aplica-la-adaugat");
    let inst = d.join("inst.json");
    scrie_instantaneu_editare(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let ed = |extra: &[&str]| {
        let mut a = vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "R",
            "--baza",
            "C",
            "--obiect",
            "dbo.p",
        ];
        a.extend_from_slice(extra);
        ruleaza_in(&a, Some(&date))
    };
    for la in ["2", "5"] {
        let o = ed(&["--aplica", "2", "--la", la]);
        assert!(!o.status.success(), "--la {la}: {}", err(&o));
        assert!(err(&o).contains("GM-CLI-001"), "--la {la}: {}", err(&o));
    }
    // nimic salvat: textul final nu exista
    let mut a = vec!["--json"];
    let o = {
        a.extend([
            "editare",
            "--sursa",
            i,
            "--referinta",
            "R",
            "--baza",
            "C",
            "--obiect",
            "dbo.p",
        ]);
        ruleaza_in(&a, Some(&date))
    };
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["editat"], false, "{v}");

    // deploy-ul il scrie pe dbo.p cu codul din martor
    let iesire = d.join("out");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "R",
            "-d",
            iesire.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let sql = std::fs::read_to_string(iesire.join("C.sql")).unwrap();
    assert!(sql.contains("dbo.p"), "dbo.p lipseste din deploy:\n{sql}");
    assert!(sql.contains("SELECT 2;"), "{sql}");

    // fara `--la`, aceeasi diferenta sterge `DELETE` (neschimbat)
    let o = ed(&["--aplica", "2", "--arata-final"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(!out(&o).contains("DELETE"), "{}", out(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-02: textul iesit din `--aplica` trece prin aceeasi
/// `verifica_text_final` ca `--din-fisier`. `--aplica 1 --la 1` inlocuia
/// antetul `CREATE PROCEDURE`, salva textul cu iesire 0, iar deploy-ul cadea
/// apoi intreg cu GM-MOD-015.
#[test]
fn aplica_care_strica_antetul_e_refuzata_pe_loc() {
    let d = dir("aplica-antet");
    let inst = d.join("inst.json");
    scrie_instantaneu_editare(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let ed = |extra: &[&str]| {
        let mut a = vec![
            "--json",
            "editare",
            "--sursa",
            i,
            "--referinta",
            "R",
            "--baza",
            "C",
            "--obiect",
            "dbo.p",
        ];
        a.extend_from_slice(extra);
        ruleaza_in(&a, Some(&date))
    };
    let o = ed(&["--aplica", "1", "--la", "1"]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("GM-MOD-015"), "{}", err(&o));
    // nimic salvat
    let o = ed(&[]);
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["editat"], false, "{v}");
    // o aplicare buna trece in continuare
    let o = ed(&["--aplica", "1"]);
    assert!(o.status.success(), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// Restul din K-CLI-02: `--la` pe o instructiune identica in ambele texte nu o
/// inlocuieste, ci insereaza diferenta inaintea ei, cum spune ajutorul.
/// Inainte, `--aplica 1 --la 3` stergea `SELECT 1;`.
#[test]
fn la_pe_o_instructiune_identica_insereaza() {
    let d = dir("la-identic");
    let inst = d.join("inst.json");
    scrie_instantaneu_editare(&inst);
    let date = d.join("date");
    let i = inst.to_str().unwrap();
    let ed = |extra: &[&str]| {
        let mut a = vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "R",
            "--baza",
            "C",
            "--obiect",
            "dbo.p",
        ];
        a.extend_from_slice(extra);
        ruleaza_in(&a, Some(&date))
    };
    // linia 3 din Modificata: `  SELECT 1;`, identica in martor
    let o = ed(&["--aplica", "1", "--la", "3"]);
    assert!(o.status.success(), "{}", err(&o));
    let o = ed(&["--arata-final"]);
    assert_eq!(
        out(&o).trim_end(),
        "CREATE PROCEDURE dbo.p AS\nBEGIN\n  SELECT 2;\n  SELECT 1;\n  SELECT 3;\n  DELETE FROM t WHERE x = 1;\nEND"
    );
    std::fs::remove_dir_all(&d).ok();
}

/// Auditul 2026-11-23: argumentele de server cu `--sursa` sunt eroare, nu
/// ignorate; un text final in UTF-16 (PowerShell) se citeste; `--goleste
/// --json` spune ce a facut; un instantaneu facut din alt instantaneu tine
/// serverul declarat, nu calea locala.
#[test]
fn mici_din_auditul_cli() {
    let d = dir("mici-cli");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let date = d.join("date");
    for extra in [
        vec!["--port", "5"],
        vec!["--certificat", "sistem"],
        vec!["--utilizator", "sa"],
    ] {
        let mut a = vec!["baze", "--sursa", i];
        a.extend(extra.iter().copied());
        let o = ruleaza(&a);
        assert!(!o.status.success(), "{extra:?}");
        assert!(err(&o).contains("GM-CLI-001"), "{}", err(&o));
    }
    let f = d.join("t16.sql");
    let mut octeti = vec![0xFF, 0xFE];
    octeti.extend(
        "CREATE PROCEDURE dbo.pClienti AS\nSELECT 16"
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    std::fs::write(&f, octeti).unwrap();
    let o = ruleaza_in(
        &[
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
            "--din-fisier",
            f.to_str().unwrap(),
        ],
        Some(&date),
    );
    assert!(o.status.success(), "UTF-16: {}", err(&o));
    let o = ruleaza_in(
        &[
            "--json",
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--goleste",
        ],
        Some(&date),
    );
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON");
    assert!(v["bife_sterse"].is_number());
    let copie = d.join("copie.json");
    assert!(
        ruleaza(&["instantaneu", "--sursa", i, "-o", copie.to_str().unwrap()])
            .status
            .success()
    );
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&copie).unwrap()).unwrap();
    assert_eq!(
        v["server"], "SRV-TEST",
        "serverul declarat, nu calea: {}",
        v["server"]
    );
}

/// O baza comparata fara niciun obiect (drepturi lipsa, sau baza noua) se
/// semnaleaza pe erori, fara sa strice iesirea JSON (auditul 2026-11-23).
#[test]
fn baza_goala_se_semnaleaza() {
    let d = dir("baza-goala");
    let inst = d.join("inst.json");
    std::fs::write(
        &inst,
        r#"{"versiune":1,"server":"S","creat":"x","nota":"","baze":{
        "M":[{"schema":"dbo","nume":"p","tip":"P","definitie":"CREATE PROCEDURE dbo.p AS SELECT 1"}],
        "G":[]}}"#,
    )
    .unwrap();
    let o = ruleaza(&[
        "--json",
        "compara",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "M",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(
        err(&o).contains("nu are niciun obiect vizibil"),
        "{}",
        err(&o)
    );
    serde_json::from_str::<serde_json::Value>(&out(&o)).expect("stdout ramane JSON");
}

/// D-4 din auditul 2026-11-23: cu `--json`, eroarea era doar text romanesc pe
/// stderr, iar stdout ramanea gol — cine citea cu `jq` primea o eroare de
/// parsare in loc de cod si mesaj. Acum eroarea e tot JSON, pe stderr (pe
/// stdout ramane numai rezultatul cerut).
#[test]
fn json_da_json_si_cand_cade() {
    let o = ruleaza(&["--json", "baze", "--sursa", "/nu/exista.json"]);
    assert!(!o.status.success());
    assert_eq!(out(&o), "", "stdout ramane curat");
    let v: serde_json::Value = serde_json::from_str(&err(&o)).expect("stderr e JSON");
    assert_eq!(v["eroare"]["cod"], "GM-DB-007");
    assert!(
        v["eroare"]["mesaj"]
            .as_str()
            .expect("mesaj")
            .contains("nu poate fi citit"),
        "{v}"
    );

    // o eroare fara cod stabil are `cod: null`, nu lipseste campul
    let o = ruleaza(&[
        "--json",
        "compara",
        "--sursa",
        "/nu/exista.json",
        "--referinta",
        "X",
    ]);
    assert!(!o.status.success());
    let v: serde_json::Value = serde_json::from_str(&err(&o)).expect("stderr e JSON");
    assert!(v["eroare"].get("cod").is_some(), "{v}");

    // fara `--json`, mesajul ramane ca pana acum
    let o = ruleaza(&["baze", "--sursa", "/nu/exista.json"]);
    assert!(err(&o).starts_with("Eroare: "), "{}", err(&o));
}

/// `docs/agenti/cod.md`: tot ce face fereastra se poate actiona si din `cli`.
/// Compararea offline (lipeste Before / After si apasa Compara) intra pe
/// `modul::compara_texte`, acelasi drum, deci `compara-texte` trebuie sa dea
/// acelasi rand fara server si fara instantaneu.
#[test]
fn compara_texte_merge_fara_server_si_fara_instantaneu() {
    let d = dir("compara-texte");
    let before = d.join("before.sql");
    let after = d.join("after.sql");
    std::fs::write(&before, "CREATE PROC dbo.p AS\nSELECT 1\n").unwrap();
    std::fs::write(&after, "CREATE PROC dbo.p AS\nSELECT 2\n").unwrap();
    let (b, a) = (
        before.to_str().unwrap().to_string(),
        after.to_str().unwrap().to_string(),
    );

    let o = ruleaza(&["compara-texte", "--before", &b, "--after", &a]);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    // numele vine din cod (etapa 45); `dbo.cod_lipit` doar cand codul nu
    // numeste niciun obiect
    assert!(t.contains("dbo.p "), "{t}");
    assert!(t.contains("Martor: Before"), "{t}");
    assert!(t.contains("diferit"), "{t}");

    // `--json --detalii`: iesirea trebuie sa se parseze si sa spuna in ce difera
    let o = ruleaza(&[
        "--json",
        "compara-texte",
        "--before",
        &b,
        "--after",
        &a,
        "--detalii",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let j: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert_eq!(j["referinta"], "Before");
    assert_eq!(j["diferite"], 1);
    assert_eq!(j["detalii"][0]["difera_in"], "cod");

    // cod identic: niciun rand, dar cod de iesire 0
    let o = ruleaza(&["compara-texte", "--before", &b, "--after", &b]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(!out(&o).contains("dbo.p "), "{}", out(&o));

    // cod fara CREATE: numele implicit
    let s1 = d.join("s1.sql");
    let s2 = d.join("s2.sql");
    std::fs::write(&s1, "SELECT 1\n").unwrap();
    std::fs::write(&s2, "SELECT 2\n").unwrap();
    let o = ruleaza(&[
        "compara-texte",
        "--before",
        s1.to_str().unwrap(),
        "--after",
        s2.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("dbo.cod_lipit"), "{}", out(&o));

    // fisier gol si fisier lipsa: cod nenul si mesaj cu cod stabil pe erori
    let gol = d.join("gol.sql");
    std::fs::write(&gol, "   \n").unwrap();
    let o = ruleaza(&[
        "compara-texte",
        "--before",
        gol.to_str().unwrap(),
        "--after",
        &a,
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-CLI-006"), "{}", err(&o));

    let o = ruleaza(&[
        "compara-texte",
        "--before",
        d.join("nu-exista.sql").to_str().unwrap(),
        "--after",
        &a,
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-DB-015"), "{}", err(&o));

    // UTF-16LE cu BOM (asa salveaza SSMS „Unicode"): acelasi cititor ca in
    // fereastra, deci acelasi rezultat. Cu `read_to_string` ar fi cazut.
    let u16 = d.join("before-u16.sql");
    let mut octeti = vec![0xFF, 0xFE];
    for u in "CREATE PROC dbo.p AS\nSELECT 1\n".encode_utf16() {
        octeti.extend_from_slice(&u.to_le_bytes());
    }
    std::fs::write(&u16, &octeti).unwrap();
    let o = ruleaza(&[
        "compara-texte",
        "--before",
        u16.to_str().unwrap(),
        "--after",
        &a,
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("dbo.p "), "{}", out(&o));
}

/// Instantaneul ca sursa a unei singure parti, ca in panoul offline din
/// fereastra: `--before fisier.json --before-obiect BAZA:schema.nume`.
#[test]
fn compara_texte_ia_un_obiect_dintr_un_instantaneu() {
    let d = dir("compara-texte-instantaneu");
    let snap = d.join("snap.json");
    scrie_instantaneu(&snap);
    let s = snap.to_str().unwrap().to_string();

    // fara --before-obiect, un .json nu se ghiceste: mesajul listeaza ce are
    let o = ruleaza(&["compara-texte", "--before", &s, "--after", &s]);
    assert!(!o.status.success());
    let e = err(&o);
    assert!(e.contains("--before-obiect"), "{e}");
    assert!(e.contains("Referinta:dbo.pClienti"), "{e}");

    // un obiect care nu e acolo: tot cu lista, nu doar „nu exista"
    let o = ruleaza(&[
        "compara-texte",
        "--before",
        &s,
        "--before-obiect",
        "Referinta:dbo.nuExista",
        "--after",
        &s,
        "--after-obiect",
        "Client1:dbo.pClienti",
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-CLI-005"), "{}", err(&o));

    // acelasi obiect din doua baze: exact compararea din panoul offline
    let o = ruleaza(&[
        "--json",
        "compara-texte",
        "--before",
        &s,
        "--before-obiect",
        "Referinta:dbo.pClienti",
        "--after",
        &s,
        "--after-obiect",
        "Client1:dbo.pClienti",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let j: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert_eq!(j["diferite"], 1);

    // acelasi text pe amandoua partile: nicio diferenta
    let o = ruleaza(&[
        "--json",
        "compara-texte",
        "--before",
        &s,
        "--before-obiect",
        "Referinta:dbo.pStoc",
        "--after",
        &s,
        "--after-obiect",
        "Referinta:dbo.pStoc",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let j: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid");
    assert_eq!(j["diferite"], 0);

    // --before-obiect pe un .sql: argumente care nu merg impreuna
    let sql = d.join("x.sql");
    std::fs::write(&sql, "SELECT 1").unwrap();
    let o = ruleaza(&[
        "compara-texte",
        "--before",
        sql.to_str().unwrap(),
        "--before-obiect",
        "A:dbo.p",
        "--after",
        sql.to_str().unwrap(),
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-CLI-001"), "{}", err(&o));
}

/// Un release fals pe disc, pentru `gmotion actualizare` prin `file://`.
/// `continut` e ce se serveste; `publicat` e ce declara manifestul.
fn release_fals(eticheta: &str, continut: &[u8], publicat: &[u8]) -> (PathBuf, PathBuf) {
    let d = dir(eticheta);
    let publ = d.join("publicat");
    let app = d.join("app");
    std::fs::create_dir_all(&publ).unwrap();
    std::fs::create_dir_all(&app).unwrap();
    let nume = Path::new(EXE)
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    std::fs::write(publ.join(&nume), continut).unwrap();
    std::fs::write(d.join("referinta"), publicat).unwrap();
    let sha = gmotion_platforma::actualizare::amprenta(&d.join("referinta")).unwrap();
    let manifest = serde_json::json!({
        "format": 1,
        "commit": "b".repeat(40),
        "branch": "main",
        "data": "2026-12-05T10:00:00Z",
        "mesaj": "proba",
        "fisiere": { nume.clone(): { "marime": publicat.len(), "sha256": sha } }
    });
    scrie_manifest_semnat(&publ, &manifest.to_string());
    std::fs::write(app.join(&nume), b"vechi").unwrap();
    (publ, app.join(nume))
}

/// Cheia de proba cu care se semneaza release-urile locale; binarul de test
/// (build de depanare) o primeste prin `GMOTION_ACTUALIZARE_CHEIE`.
const SAMANTA_PROBA: [u8; 32] = [7; 32];

fn scrie_manifest_semnat(publ: &Path, text: &str) {
    use gmotion_platforma::semnatura::{semneaza, SPATIU};
    let (_, semn) = semneaza(text.as_bytes(), &SAMANTA_PROBA, SPATIU);
    std::fs::write(publ.join("versiune.json"), text).unwrap();
    std::fs::write(publ.join("versiune.json.sig"), semn).unwrap();
}

fn actualizare(publ: &Path, args: &[&str]) -> Output {
    Command::new(EXE)
        .arg("actualizare")
        .args(args)
        .env(
            "GMOTION_ACTUALIZARE_URL",
            format!("file://{}", publ.display()),
        )
        .env(
            "GMOTION_ACTUALIZARE_CHEIE",
            gmotion_platforma::semnatura::semneaza(b"", &SAMANTA_PROBA, "").0,
        )
        .env("GMOTION_JURNAL", "error")
        .output()
        .expect("binarul gmotion exista")
}

// release-ul de proba e servit prin `file://` si semnat cu cheia de proba:
// doar build-ul de depanare le accepta (in release vezi
// `actualizare_in_release_refuza_file_si_cheia_de_proba`)
#[cfg(debug_assertions)]
#[test]
fn actualizare_verifica_nu_schimba_nimic() {
    let (publ, exe) = release_fals("act-verifica", b"nou", b"nou");
    let dir_app = exe.parent().unwrap().to_str().unwrap().to_string();
    for args in [
        vec!["--verifica", "--director", &dir_app],
        vec!["--director", &dir_app],
    ] {
        let o = actualizare(&publ, &args);
        assert!(o.status.success(), "{}", err(&o));
        // binarul de test e compilat local: fara --forteaza nu se inlocuieste
        assert!(out(&o).contains("compilat local"), "{}", out(&o));
        assert_eq!(std::fs::read(&exe).unwrap(), b"vechi");
    }
}

// release-ul de proba e servit prin `file://` si semnat cu cheia de proba:
// doar build-ul de depanare le accepta (in release vezi
// `actualizare_in_release_refuza_file_si_cheia_de_proba`)
#[cfg(debug_assertions)]
#[test]
fn actualizare_forteaza_inlocuieste_si_json_e_curat() {
    let (publ, exe) = release_fals("act-forteaza", b"nou", b"nou");
    let dir_app = exe.parent().unwrap().to_str().unwrap().to_string();
    let o = actualizare(&publ, &["--forteaza", "--director", &dir_app, "--json"]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("doar JSON la stdout");
    assert_eq!(v["verdict"], "local");
    assert_eq!(v["inlocuite"].as_array().unwrap().len(), 1);
    assert_eq!(std::fs::read(&exe).unwrap(), b"nou");
}

// release-ul de proba e servit prin `file://` si semnat cu cheia de proba:
// doar build-ul de depanare le accepta (in release vezi
// `actualizare_in_release_refuza_file_si_cheia_de_proba`)
#[cfg(debug_assertions)]
#[test]
fn actualizare_cu_exe_altul_decat_cel_publicat_nu_atinge_nimic() {
    let (publ, exe) = release_fals("act-sha", b"NOU", b"nou");
    let dir_app = exe.parent().unwrap().to_str().unwrap().to_string();
    let o = actualizare(&publ, &["--forteaza", "--director", &dir_app]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-PLAT-014"), "{}", err(&o));
    assert_eq!(std::fs::read(&exe).unwrap(), b"vechi");
    // langa exe ramane doar lacatul actualizarii, gol (K-PLATFORMA-7)
    let ramase: Vec<_> = std::fs::read_dir(exe.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .filter(|n| n != ".gmotion-actualizare.lacat")
        .collect();
    assert_eq!(ramase.len(), 1, "{ramase:?}");
}

// release-ul de proba e servit prin `file://` si semnat cu cheia de proba:
// doar build-ul de depanare le accepta (in release vezi
// `actualizare_in_release_refuza_file_si_cheia_de_proba`)
#[cfg(debug_assertions)]
#[test]
fn actualizare_cu_manifest_stricat_sau_lipsa_iese_cu_eroare() {
    let (publ, exe) = release_fals("act-manifest", b"nou", b"nou");
    let dir_app = exe.parent().unwrap().to_str().unwrap().to_string();
    scrie_manifest_semnat(&publ, "<html>nu e json</html>");
    let o = actualizare(&publ, &["--verifica", "--director", &dir_app]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-PLAT-013"), "{}", err(&o));
    // schimbat dupa semnare: nici nu se mai citeste
    std::fs::write(publ.join("versiune.json"), "{}").unwrap();
    let o = actualizare(&publ, &["--verifica", "--director", &dir_app]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-PLAT-014"), "{}", err(&o));
    std::fs::remove_file(publ.join("versiune.json")).unwrap();
    let o = actualizare(&publ, &["--verifica"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-PLAT-012"), "{}", err(&o));
    assert_eq!(std::fs::read(&exe).unwrap(), b"vechi");
}

/// In profilul release (cel publicat) `file://` si cheia de proba din mediu
/// nu se accepta: binarul refuza si nu atinge nimic (K-LIVRARE-20 ruleaza
/// testele si in release).
#[cfg(not(debug_assertions))]
#[test]
fn actualizare_in_release_refuza_file_si_cheia_de_proba() {
    let (publ, exe) = release_fals("act-release", b"nou", b"nou");
    let dir_app = exe.parent().unwrap().to_str().unwrap().to_string();
    let o = actualizare(&publ, &["--forteaza", "--director", &dir_app]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-PLAT-012"), "{}", err(&o));
    assert!(err(&o).contains("https://"), "{}", err(&o));
    assert_eq!(std::fs::read(&exe).unwrap(), b"vechi");
}

/// Scriptul de deploy al etapei 36: procedura modificata (`DROP` pazit +
/// `CREATE`), view-ul identic trimis cu `ALTER`, o procedura noua si un
/// `DROP` pe ceva ce baza nu are. Contra bazei `Client1` din
/// `scrie_instantaneu`.
fn scrie_script_deploy(cale: &Path) {
    let script = "if exists(select * from sysobjects where id = object_id('dbo.pClienti'))\r\n  drop procedure dbo.pClienti\r\nGO\r\n\
create procedure dbo.pClienti AS\r\nSELECT nume FROM Clienti WHERE activ = 1\r\nGO\r\n\
ALTER VIEW dbo.vFacturi AS\r\nSELECT id FROM Facturi\r\nGO\r\n\
-- CREATE PROCEDURE dbo.dinComentariu\r\n\
CREATE PROCEDURE dbo.pNoua AS\r\nCREATE TABLE #t (a int)\r\nGO\r\n\
DROP PROCEDURE IF EXISTS dbo.pLipsa\r\nGO\r\n";
    std::fs::write(cale, script).unwrap();
}

#[test]
fn analizeaza_script_spune_ce_ar_face_pe_baza() {
    let d = dir("analiza-script");
    let inst = d.join("inst.json");
    let script = d.join("deploy.sql");
    scrie_instantaneu(&inst);
    scrie_script_deploy(&script);
    let args = [
        "analizeaza-script",
        "--sursa",
        inst.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--baza",
        "Client1",
    ];
    let o = ruleaza(&args);
    assert!(o.status.success(), "{}", err(&o));
    let t = out(&o);
    assert!(t.contains("4 obiecte in script"), "{t}");
    for asteptat in [
        "dbo.pClienti",
        "DROP + CREATE",
        "modificat",
        "dbo.vFacturi",
        "identic",
        "dbo.pNoua",
        "nou",
        "dbo.pLipsa",
        "stergere fara efect",
    ] {
        assert!(t.contains(asteptat), "lipseste {asteptat:?}:\n{t}");
    }
    assert!(!t.contains("dinComentariu") && !t.contains("#t"), "{t}");

    let mut cu_json = args.to_vec();
    cu_json.push("--json");
    let o = ruleaza(&cu_json);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).expect("JSON valid, si numai JSON");
    let stari: Vec<(&str, &str)> = v["randuri"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["obiect"].as_str().unwrap(), r["stare"].as_str().unwrap()))
        .collect();
    assert_eq!(
        stari,
        vec![
            ("dbo.pClienti", "modificat"),
            ("dbo.vFacturi", "identic"),
            ("dbo.pNoua", "nou"),
            ("dbo.pLipsa", "stergere_fara_efect"),
        ]
    );
    assert_eq!(v["numaratoare"]["identic"], 1);
    assert!(v["randuri"][0]["scor"].is_number());
}

#[test]
fn analizeaza_script_fara_obiecte_sau_pe_baza_lipsa_iese_cu_eroare() {
    let d = dir("analiza-script-erori");
    let inst = d.join("inst.json");
    let gol = d.join("gol.sql");
    let script = d.join("deploy.sql");
    scrie_instantaneu(&inst);
    scrie_script_deploy(&script);
    std::fs::write(
        &gol,
        "-- CREATE PROCEDURE dbo.x\nSELECT 'DROP VIEW v'\nGO\n",
    )
    .unwrap();
    let o = ruleaza(&[
        "analizeaza-script",
        "--sursa",
        inst.to_str().unwrap(),
        "--script",
        gol.to_str().unwrap(),
        "--baza",
        "Client1",
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-CLI-009"), "{}", err(&o));
    let o = ruleaza(&[
        "analizeaza-script",
        "--sursa",
        inst.to_str().unwrap(),
        "--script",
        script.to_str().unwrap(),
        "--baza",
        "NuExista",
    ]);
    assert!(!o.status.success());
    assert!(err(&o).contains("GM-CLI-005"), "{}", err(&o));
}

/// Doua baze intr-un instantaneu, cu evenimente DDL pe a doua: cinci
/// obiecte standard, o personalizare rescrisa de deployer, un obiect nou.
fn scrie_instantaneu_ddl(cale: &Path) {
    let ob = |n: &str, corp: &str, modificat: &str| {
        serde_json::json!({
            "schema": "dbo", "nume": n, "tip": "P",
            "definitie": format!("CREATE PROCEDURE dbo.{n} AS\n{corp}"),
            "modificat": modificat,
        })
    };
    let mut martor: Vec<serde_json::Value> = (0..5)
        .map(|i| {
            ob(
                &format!("pStd{i}"),
                "SELECT 1",
                &format!("2023-03-29 11:32:0{i}"),
            )
        })
        .collect();
    martor.push(ob(
        "pClient",
        "SELECT 'personalizat'",
        "2024-06-11 09:15:00",
    ));
    martor.push(ob("pPastrat", "SELECT 'al meu'", "2024-07-01 10:00:00"));
    let mut upgrade = martor.clone();
    upgrade[5] = ob("pClient", "SELECT 'versiunea noua'", "2026-12-01 10:00:00");
    upgrade.push(ob("pNou", "SELECT 9", "2026-12-01 10:00:01"));
    let inst = serde_json::json!({
        "versiune": 1,
        "server": "SRV-TEST",
        "creat": "2026-12-06T10:00:00Z",
        "baze": {"MARTOR_X": martor, "UPGRADE_X": upgrade},
        "evenimente": {"UPGRADE_X": [
            {"obiect": "pClient", "program": "CharismaDatabaseDeployer"}
        ]},
    });
    std::fs::write(cale, serde_json::to_string_pretty(&inst).unwrap()).unwrap();
}

/// `gmotion instantaneu` scrie si evenimentele DDL, iar reluarea lor din
/// instantaneu da aceeasi analiza.
#[test]
fn instantaneul_pastreaza_evenimentele_ddl() {
    let d = dir("upgrade-inst");
    let inst = d.join("inst.json");
    scrie_instantaneu_ddl(&inst);
    let copie = d.join("copie.json");
    let o = ruleaza(&[
        "instantaneu",
        "--sursa",
        inst.to_str().unwrap(),
        "-o",
        copie.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&copie).unwrap()).unwrap();
    assert_eq!(
        v["evenimente"]["UPGRADE_X"][0]["program"],
        "CharismaDatabaseDeployer"
    );
    assert!(v["evenimente"].get("MARTOR_X").is_none());
    std::fs::remove_dir_all(&d).ok();
}

/// Ruleaza binarul, dar il opreste dupa `secunde`: o comanda care atarna
/// (un FIFO ca intrare) face testul sa cada, nu sa astepte la nesfarsit.
/// `None` = n-a terminat la timp.
fn ruleaza_cu_timeout(args: &[&str], dir_date: Option<&Path>, secunde: u64) -> Option<Output> {
    let mut c = Command::new(EXE);
    if let Some(d) = dir_date {
        c.env("GMOTION_DIR_DATE", d);
    }
    let mut copil = c
        .args(args)
        .env("GMOTION_JURNAL", "error")
        .env_remove("GMOTION_PAROLA")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("binarul gmotion exista");
    let limita = std::time::Instant::now() + std::time::Duration::from_secs(secunde);
    while std::time::Instant::now() < limita {
        if copil.try_wait().expect("try_wait").is_some() {
            return Some(copil.wait_with_output().expect("iesirea"));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    copil.kill().ok();
    copil.wait().ok();
    None
}

/// K-CLI-05 (auditul Kamikaze): un FIFO sau un dispozitiv ca fisier de
/// intrare atarna sau umple memoria; un fisier de parola urias se citea tot.
#[cfg(unix)]
#[test]
fn intrarile_care_nu_sunt_fisiere_obisnuite_se_refuza() {
    let d = dir("k-cli-05");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let fifo = d.join("fifo");
    let st = Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(st.success());
    let f = fifo.to_str().unwrap();
    let cazuri: Vec<(Vec<&str>, &str)> = vec![
        (vec!["baze", "--sursa", f], "GM-DB-007"),
        (
            vec!["compara-texte", "--before", f, "--after", i],
            "GM-DB-015",
        ),
        (
            vec![
                "baze",
                "--server",
                "127.0.0.1",
                "--port",
                "1",
                "--utilizator",
                "sa",
                "--parola-fisier",
                f,
            ],
            "GM-CLI-002",
        ),
        (
            vec![
                "editare",
                "--sursa",
                i,
                "--referinta",
                "Referinta",
                "--baza",
                "Client1",
                "--obiect",
                "dbo.pClienti",
                "--din-fisier",
                f,
            ],
            "GM-CLI-003",
        ),
        (
            vec![
                "deploy",
                "--sursa",
                i,
                "--referinta",
                "Referinta",
                "--plan",
                f,
                "--amprenta",
                "00",
            ],
            "GM-CLI-003",
        ),
    ];
    for (args, cod) in &cazuri {
        let o = ruleaza_cu_timeout(args, Some(&d), 10)
            .unwrap_or_else(|| panic!("{args:?}: atarna pe un FIFO"));
        assert!(!o.status.success(), "{args:?}: {}", out(&o));
        assert!(err(&o).contains(cod), "{args:?}: {}", err(&o));
    }
    // o parola de 8 KiB nu e o parola
    let mare = d.join("parola.txt");
    std::fs::write(&mare, "x".repeat(8 * 1024)).unwrap();
    let o = ruleaza_cu_timeout(
        &[
            "baze",
            "--server",
            "127.0.0.1",
            "--port",
            "1",
            "--utilizator",
            "sa",
            "--parola-fisier",
            mare.to_str().unwrap(),
        ],
        Some(&d),
        30,
    )
    .expect("nu atarna");
    assert!(err(&o).contains("GM-CLI-002"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-06 (auditul Kamikaze): rulari `revizuire` in paralel pe aceeasi
/// sesiune: fiecare citea, bifa si scria peste celelalte. Din 20 de bife
/// ramaneau 9, toate cu iesire 0.
#[test]
fn revizuirile_in_paralel_nu_se_pierd() {
    let d = dir("k-cli-06");
    let inst = d.join("inst.json");
    let n = 12;
    let ob = |i: usize, corp: &str| {
        serde_json::json!({
            "schema": "dbo", "nume": format!("p{i}"), "tip": "P",
            "definitie": format!("CREATE PROCEDURE dbo.p{i} AS\nSELECT {corp}"),
        })
    };
    let r: Vec<_> = (0..n).map(|i| ob(i, "1")).collect();
    let c: Vec<_> = (0..n).map(|i| ob(i, "2")).collect();
    let v = serde_json::json!({
        "versiune": 1, "server": "SRV-TEST", "creat": "2026-12-15T10:00:00Z",
        "baze": {"R": r, "C": c},
    });
    std::fs::write(&inst, v.to_string()).unwrap();
    let i = inst.to_str().unwrap();
    let copii: Vec<_> = (0..n)
        .map(|k| {
            Command::new(EXE)
                .env("GMOTION_DIR_DATE", &d)
                .env("GMOTION_JURNAL", "error")
                .args([
                    "revizuire",
                    "--sursa",
                    i,
                    "--referinta",
                    "R",
                    "--marcheaza",
                    &format!("dbo.p{k}"),
                ])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut c in copii {
        assert!(c.wait().unwrap().success());
    }
    let o = ruleaza_in(
        &["--json", "revizuire", "--sursa", i, "--referinta", "R"],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], n, "{v}");
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-07 (auditul Kamikaze): o scriere esuata pe iesirea standard (disc
/// plin la redirectare) dadea cod 0: o rulare programata raporta succes cu un
/// fisier gol. Iesirea inchisa (`>&-`) nu se poate prinde: Rust o redeschide
/// pe `/dev/null` la pornire, deci e totuna cu `> /dev/null`.
#[cfg(target_os = "linux")]
#[test]
fn iesirea_care_nu_se_poate_scrie_da_cod_nenul() {
    let d = dir("k-cli-07");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    for json in [false, true] {
        let mut args = vec!["compara", "--sursa", i, "--referinta", "Referinta"];
        if json {
            args.insert(0, "--json");
        }
        let plin = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let o = Command::new(EXE)
            .args(&args)
            .env("GMOTION_JURNAL", "error")
            .stdout(plin)
            .output()
            .unwrap();
        assert!(!o.status.success(), "json={json}: {}", err(&o));
        assert!(err(&o).contains("GM-CLI-011"), "json={json}: {}", err(&o));
    }
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-08 (auditul Kamikaze): `eprintln!` da panica (101) cand iesirea de
/// erori nu se poate scrie: o comanda reusita cu progresul pe un disc plin,
/// sau o eroare cu `2>&1 | head`, ieseau cu 101 in loc de 0 / 1.
#[cfg(target_os = "linux")]
#[test]
fn iesirea_de_erori_care_nu_se_scrie_nu_da_panica() {
    let d = dir("k-cli-08");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let ruleaza_plin = |args: &[&str]| {
        let plin = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        Command::new(EXE)
            .args(args)
            .env("GMOTION_JURNAL", "error")
            .stderr(plin)
            .output()
            .unwrap()
    };
    let o = ruleaza_plin(&[
        "--json",
        "compara",
        "--sursa",
        i,
        "--referinta",
        "Referinta",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let o = ruleaza_plin(&["compara", "--sursa", i, "--referinta", "Inexistenta"]);
    assert_eq!(o.status.code(), Some(1));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-08: `println!` / `eprintln!` dau panica pe o teava inchisa sau pe
/// un disc plin. Iesirea trece prin `scrie!`, erorile prin `eroare!`.
#[test]
fn sursele_cli_nu_folosesc_println() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for f in std::fs::read_dir(&src).unwrap() {
        let cale = f.unwrap().path();
        let text = std::fs::read_to_string(&cale).unwrap();
        for (nr, l) in text.lines().enumerate() {
            let cod = l.split("//").next().unwrap_or("");
            for m in ["println!", "print!(", "eprint!(", "eprintln!"] {
                assert!(
                    !cod.contains(m),
                    "{}:{}: {m} poate da panica: {l}",
                    cale.display(),
                    nr + 1
                );
            }
        }
    }
}

/// K-CLI-10 (auditul Kamikaze): fisierul de parola scris de PowerShell 5.1
/// cu `>` (UTF-16LE cu BOM) era refuzat cu „not valid UTF-8", iar UTF-16
/// fara BOM trecea ca parola cu NUL-uri si dadea „login refuzat".
#[test]
fn parola_din_fisier_utf16_se_citeste_si_nul_urile_se_refuza() {
    let d = dir("k-cli-10");
    let baze = |f: &Path| {
        ruleaza_cu_timeout(
            &[
                "baze",
                "--server",
                "127.0.0.1",
                "--port",
                "1",
                "--utilizator",
                "sa",
                "--parola-fisier",
                f.to_str().unwrap(),
            ],
            Some(&d),
            60,
        )
        .expect("nu atarna")
    };
    let mut bom = vec![0xFF, 0xFE];
    bom.extend("Sec\r\n".encode_utf16().flat_map(u16::to_le_bytes));
    let f = d.join("pw16bom.txt");
    std::fs::write(&f, &bom).unwrap();
    let o = baze(&f);
    // parola s-a citit: comanda ajunge la conectare (portul 1 nu raspunde)
    assert!(!err(&o).contains("GM-CLI-002"), "{}", err(&o));
    let f = d.join("pw16.txt");
    std::fs::write(&f, b"S\0e\0c\0\n\0").unwrap();
    let o = baze(&f);
    assert!(err(&o).contains("GM-CLI-002"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-11 (auditul Kamikaze): un plan salvat din PowerShell sau Notepad
/// (UTF-8 cu BOM, UTF-16) era refuzat, desi instantaneul le accepta.
#[test]
fn planul_cu_bom_sau_utf16_se_citeste() {
    let d = dir("k-cli-11");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let p = d.join("p.json");
    let o = ruleaza_in(
        &[
            "plan",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            p.to_str().unwrap(),
        ],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    let a = amprenta(&o);
    let text = std::fs::read_to_string(&p).unwrap();
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend(text.as_bytes());
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    for (nume, octeti) in [("bom", bom), ("utf16", utf16)] {
        let cale = d.join(format!("p-{nume}.json"));
        std::fs::write(&cale, octeti).unwrap();
        let dep = d.join(format!("dep-{nume}"));
        let o = ruleaza_in(
            &[
                "deploy",
                "--sursa",
                i,
                "--referinta",
                "Referinta",
                "--plan",
                cale.to_str().unwrap(),
                "--amprenta",
                &a,
                "-d",
                dep.to_str().unwrap(),
            ],
            Some(&d),
        );
        assert!(o.status.success(), "{nume}: {}", err(&o));
    }
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-12 (auditul Kamikaze): erorile de argumente (lipsa, necunoscute,
/// valori gresite) veneau direct de la clap: fara cod GM si fara JSON sub
/// `--json`.
#[test]
fn erorile_de_argumente_au_cod_si_json() {
    for args in [
        vec!["--json", "compara", "--sursa", "x.json"],
        vec!["--json", "nu-exista"],
        vec!["--json", "editare", "--aplica", "-1"],
        vec!["--json"],
    ] {
        let o = ruleaza(&args);
        assert!(!o.status.success(), "{args:?}");
        assert!(out(&o).is_empty(), "{args:?}: {}", out(&o));
        let v: serde_json::Value =
            serde_json::from_str(&err(&o)).unwrap_or_else(|e| panic!("{args:?}: {e}: {}", err(&o)));
        assert_eq!(v["eroare"]["cod"], "GM-CLI-001", "{args:?}: {v}");
    }
    let o = ruleaza(&["compara", "--sursa", "x.json"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(err(&o).starts_with("Eroare: [GM-CLI-001]"), "{}", err(&o));
    assert!(err(&o).contains("--referinta"), "{}", err(&o));
    // ajutorul si versiunea raman pe iesirea standard, cu 0
    for args in [vec!["--help"], vec!["--version"], vec!["compara", "--help"]] {
        let o = ruleaza(&args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        assert!(!out(&o).is_empty(), "{args:?}");
    }
}

/// K-CLI-13 (auditul Kamikaze): argumente contradictorii sau goale erau
/// acceptate tacut, sau refuzate abia dupa citirea tuturor bazelor.
#[test]
fn argumentele_contradictorii_sau_goale_se_refuza() {
    let d = dir("k-cli-13");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let rev = |a: &'static str, b: &'static str| {
        vec![
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            a,
            "dbo.pClienti",
            b,
            "DBO.PCLIENTI",
        ]
    };
    let cazuri: Vec<Vec<&str>> = vec![
        rev("--marcheaza", "--omite"),
        rev("--marcheaza", "--scoate"),
        rev("--omite", "--scoate"),
        vec!["baze", "--server", "SRV", "--utilizator", ""],
        vec!["baze", "--server", "SRV", "--port", "0"],
        vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
            "--pe-server",
        ],
        vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Referinta",
            "--obiect",
            "dbo.pClienti",
        ],
    ];
    for args in &cazuri {
        let o = ruleaza_in(args, Some(&d));
        assert!(!o.status.success(), "{args:?}: {}", out(&o));
        // `--pe-server` pe instantaneu pastreaza codul de dinainte
        let cod = if args.contains(&"--pe-server") {
            "GM-DB-012"
        } else {
            "GM-CLI-001"
        };
        assert!(err(&o).contains(cod), "{args:?}: {}", err(&o));
        // refuzat inainte de citire: progresul nu apare
        assert!(!out(&o).contains("Citesc"), "{args:?}: {}", out(&o));
    }
    // nimic nu s-a salvat din revizuirile refuzate
    let o = ruleaza_in(
        &[
            "--json",
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
        ],
        Some(&d),
    );
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], 0, "{v}");
    assert_eq!(v["omise"].as_array().unwrap().len(), 0, "{v}");
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-14 (auditul Kamikaze): caracterele bidi si de latime zero din
/// numele venite dintr-un instantaneu ajungeau brute in terminal: un
/// U+202E intorcea vizual restul randului, iar coloanele se decalau.
#[test]
fn caracterele_bidi_si_invizibile_nu_ajung_in_terminal() {
    let d = dir("k-cli-14");
    let inst = d.join("inst.json");
    let ob = |nume: &str, corp: &str| {
        serde_json::json!({
            "schema": "dbo", "nume": nume, "tip": "P",
            "definitie": format!("CREATE PROCEDURE dbo.x AS\nSELECT {corp}"),
        })
    };
    let v = serde_json::json!({
        "versiune": 1, "server": "SRV-TEST", "creat": "2026-12-15T10:00:00Z",
        "baze": {
            "Ref": [ob("p\u{202E}gnp.exe", "1"), ob("zw\u{200B}sp", "1")],
            "C": [ob("p\u{202E}gnp.exe", "2"), ob("zw\u{200B}sp", "2")],
        },
    });
    std::fs::write(&inst, v.to_string()).unwrap();
    let o = ruleaza(&[
        "compara",
        "--sursa",
        inst.to_str().unwrap(),
        "--referinta",
        "Ref",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    for c in ['\u{202E}', '\u{200B}'] {
        assert!(!out(&o).contains(c), "{:?}: {}", c, out(&o));
    }
    assert!(out(&o).contains("dbo.p?gnp.exe"), "{}", out(&o));
    // o baza cu nume bidi e refuzata la citirea instantaneului
    let v = serde_json::json!({
        "versiune": 1, "server": "SRV-TEST", "creat": "2026-12-15T10:00:00Z",
        "baze": {"Ref\u{202E}": [ob("p", "1")], "C": [ob("p", "2")]},
    });
    std::fs::write(&inst, v.to_string()).unwrap();
    let o = ruleaza(&["baze", "--sursa", inst.to_str().unwrap()]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(err(&o).contains("GM-DB-007"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-15 (auditul Kamikaze): `--obiect DBO.PCLIENTI` mergea, dar
/// `--referinta referinta`, `--baze client1` si `--before-obiect` cu alte
/// majuscule nu; `[dbo].[pClienti]` (copiat din SSMS) nu era gasit; iar
/// `impact` spunea „nu difera" despre un obiect care nu exista.
#[test]
fn numele_se_potrivesc_la_fel_in_toate_comenzile() {
    let d = dir("k-cli-15");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();
    let o = ruleaza_in(
        &[
            "--json",
            "compara",
            "--sursa",
            i,
            "--referinta",
            "referinta",
            "--baze",
            "client1",
        ],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["referinta"], "Referinta");
    assert_eq!(v["baze"][0], "Client1");
    // bifa pusa cu alte majuscule e aceeasi sesiune cu cea cu numele exact
    let o = ruleaza_in(
        &[
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "REFERINTA",
            "--marcheaza",
            "[dbo].[pClienti]",
        ],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    let o = ruleaza_in(
        &[
            "--json",
            "revizuire",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
        ],
        Some(&d),
    );
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["revizuite"], 1, "{v}");
    let script = d.join("x.sql");
    std::fs::write(&script, "CREATE PROCEDURE dbo.pClienti AS\nSELECT 1\n").unwrap();
    let script = script.to_str().unwrap().to_string();
    for args in [
        vec![
            "diferente",
            "--sursa",
            i,
            "--referinta",
            "referinta",
            "--baza",
            "CLIENT1",
            "--obiect",
            "[dbo].[pClienti]",
        ],
        vec![
            "impact",
            "--sursa",
            i,
            "--referinta",
            "referinta",
            "--obiect",
            "[DBO].[PCLIENTI]",
        ],
        vec![
            "editare",
            "--sursa",
            i,
            "--referinta",
            "referinta",
            "--baza",
            "client1",
            "--obiect",
            "[dbo].[pClienti]",
        ],
        vec![
            "analizeaza-script",
            "--sursa",
            i,
            "--baza",
            "client1",
            "--script",
            &script,
        ],
        vec![
            "compara-texte",
            "--before",
            i,
            "--before-obiect",
            "referinta:[DBO].[PCLIENTI]",
            "--after",
            i,
            "--after-obiect",
            "CLIENT1:dbo.pclienti",
        ],
    ] {
        let o = ruleaza_in(&args, Some(&d));
        assert!(o.status.success(), "{args:?}: {}", err(&o));
    }
    let o = ruleaza_in(
        &[
            "impact",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--obiect",
            "dbo.nope",
        ],
        Some(&d),
    );
    assert!(err(&o).contains("nu exista"), "{}", err(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// JSON-ul compact al unui JSON formatat de serde (`to_string_pretty`):
/// spatiile din afara sirurilor dispar, ordinea cheilor ramane.
fn compact(json: &str) -> String {
    let mut out = String::new();
    let (mut in_sir, mut scapat) = (false, false);
    for c in json.chars() {
        if in_sir {
            out.push(c);
            match (scapat, c) {
                (true, _) => scapat = false,
                (false, '\\') => scapat = true,
                (false, '"') => in_sir = false,
                _ => {}
            }
        } else if c == '"' {
            in_sir = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// K-CLI-17 (auditul Kamikaze): mesaje care spun altceva decat se intampla.
#[test]
fn mesajele_spun_ce_se_intampla() {
    let d = dir("k-cli-17");
    let inst = d.join("inst.json");
    scrie_instantaneu(&inst);
    let i = inst.to_str().unwrap();

    // progresul cu termenii CLI-ului, nu Before / After
    let o = ruleaza_in(
        &["compara", "--sursa", i, "--referinta", "Referinta"],
        Some(&d),
    );
    assert!(!out(&o).contains("Before"), "{}", out(&o));
    assert!(out(&o).contains("in martor"), "{}", out(&o));

    // `compara --detalii`: fara spatii la capatul randului
    let o = ruleaza_in(
        &[
            "compara",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--detalii",
        ],
        Some(&d),
    );
    for l in out(&o).lines() {
        assert_eq!(l, l.trim_end(), "spatii la capat: {l:?}");
    }

    // instantaneu din instantaneu: nu „de pe server", si data capturii ramane
    let copie = d.join("copie.json");
    let o = ruleaza_in(
        &["instantaneu", "--sursa", i, "-o", copie.to_str().unwrap()],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(!out(&o).contains("de pe server"), "{}", out(&o));
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&copie).unwrap()).unwrap();
    assert_eq!(v["creat"], "2026-11-17T10:00:00Z");

    // `--la` peste margine: fara sintaxa Rust
    let o = ruleaza_in(
        &[
            "editare",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--baza",
            "Client1",
            "--obiect",
            "dbo.pClienti",
            "--aplica",
            "1",
            "--la",
            "99",
        ],
        Some(&d),
    );
    assert!(err(&o).contains("GM-CLI-001"), "{}", err(&o));
    assert!(!err(&o).contains("..="), "{}", err(&o));

    // `deploy --plan` nu spune „n-a mai fost atinsa" inainte de un refuz
    let p = d.join("p.json");
    let o = ruleaza_in(
        &[
            "plan",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "-o",
            p.to_str().unwrap(),
        ],
        Some(&d),
    );
    assert!(o.status.success(), "{}", err(&o));
    let text = std::fs::read_to_string(&p).unwrap();
    let (inainte, rest) = text.split_once("\"pasi\": [").unwrap();
    let (pas, dupa) = rest.split_once("}").unwrap();
    let dublat = format!("{inainte}\"pasi\": [{pas}}},{pas}}}{dupa}");
    let compactat = compact(&dublat);
    std::fs::write(&p, &compactat).unwrap();
    let a = gmotion_core::calc_hash(&compactat);
    let dep = d.join("dep");
    let o = ruleaza_in(
        &[
            "deploy",
            "--sursa",
            i,
            "--referinta",
            "Referinta",
            "--plan",
            p.to_str().unwrap(),
            "--amprenta",
            &a,
            "-d",
            dep.to_str().unwrap(),
        ],
        Some(&d),
    );
    assert!(err(&o).contains("GM-MOD-013"), "{}", err(&o));
    assert!(!out(&o).contains("n-a mai fost atinsa"), "{}", out(&o));
    std::fs::remove_dir_all(&d).ok();
}

/// K-CLI-17: `compara-texte --before-obiect` arata obiectul ales, nu numele
/// din textul lui (dupa `sp_rename`, textul pastreaza numele vechi).
#[test]
fn compara_texte_arata_obiectul_ales() {
    let d = dir("k-cli-17-texte");
    let inst = d.join("inst.json");
    let v = serde_json::json!({
        "versiune": 1, "server": "SRV-TEST", "creat": "2026-12-15T10:00:00Z",
        "baze": {
            "R": [{"schema": "dbo", "nume": "pNou", "tip": "P",
                   "definitie": "CREATE PROCEDURE dbo.pVechi AS\nSELECT 1"}],
            "C": [{"schema": "dbo", "nume": "pNou", "tip": "P",
                   "definitie": "CREATE PROCEDURE dbo.pVechi AS\nSELECT 2"}],
        },
    });
    std::fs::write(&inst, v.to_string()).unwrap();
    let i = inst.to_str().unwrap();
    let o = ruleaza(&[
        "--json",
        "compara-texte",
        "--before",
        i,
        "--before-obiect",
        "R:dbo.pNou",
        "--after",
        i,
        "--after-obiect",
        "C:dbo.pNou",
        "--detalii",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(v["randuri"][0]["obiect"], "dbo.pNou", "{v}");
    assert_eq!(v["detalii"][0]["obiect"], "dbo.pNou", "{v}");
    std::fs::remove_dir_all(&d).ok();
}
