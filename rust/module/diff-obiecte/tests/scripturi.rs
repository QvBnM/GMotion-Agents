//! `analizeaza_script` pe scripturi de deploy in formele care apar in
//! practica: SSMS „DROP and CREATE", stub-ul nou al SSMS (`sp_executesql` +
//! `ALTER`), `EXEC('...')`, `CREATE OR ALTER`, `USE`, `SET QUOTED_IDENTIFIER`,
//! date de configurare, `sp_rename`, indecsi, drepturi, `sqlcmd`, UTF-16.
//! Fiecare script e un fisier in `tests/date/scripturi/`, contra bazei `B` din
//! `inst.json`; starea asteptata a fiecarui obiect e in `asteptat.json`.
//!
//! `tests/date/scripturi-grele/`, cu baza ei, are cazurile facute sa-l
//! pacaleasca: `GO` intr-un sir, alias in `UPDATE ... FROM`, CTE, `SELECT
//! INTO`, `ALTER SCHEMA TRANSFER`, `DROP` + `CREATE PROC` fara `GO`, nume cu
//! punct, paranteze dublate, diacritice.
//!
//! Un caz nou: fisierul `.sql` si randul lui in `asteptat.json`. Un caz care
//! cade aici e un obiect pe care analiza l-ar arata gresit omului care
//! revizuieste scriptul.

use std::path::Path;

use gmotion_db::{SursaFixture, SursaObiecte};
use gmotion_modul_diff_obiecte::analizeaza_script;

fn director() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/date/scripturi"))
}

fn grele() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/date/scripturi-grele"
    ))
}

#[test]
fn fiecare_script_da_starile_asteptate() {
    verifica_director(director());
}

#[test]
fn fiecare_script_greu_da_starile_asteptate() {
    verifica_director(grele());
}

fn verifica_director(director: &Path) {
    let mut sursa = SursaFixture::din_fisier(director.join("inst.json")).unwrap();
    let obiecte = sursa.obiecte("B").unwrap();
    let asteptat: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(director.join("asteptat.json")).unwrap())
            .unwrap();
    let cazuri = asteptat.as_object().unwrap();
    let mut gresite = Vec::new();
    for (nume, caz) in cazuri {
        let text = gmotion_db::citeste_text(&director.join(format!("{nume}.sql"))).unwrap();
        let a = analizeaza_script(&text, "B", &obiecte);
        let iese: Vec<(String, String)> = a
            .randuri
            .iter()
            .map(|r| (r.obiect.clone(), r.stare.eticheta().to_string()))
            .collect();
        let vrea: Vec<(String, String)> = caz["asteptat"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p[0].as_str().unwrap().to_string(),
                    p[1].as_str().unwrap().to_string(),
                )
            })
            .collect();
        if iese != vrea {
            gresite.push(format!("{nume}: asteptat {vrea:?}, iese {iese:?}"));
        }
    }
    assert!(cazuri.len() >= 26, "lipsesc cazuri: {}", cazuri.len());
    assert!(gresite.is_empty(), "\n{}", gresite.join("\n"));
}

#[test]
fn fiecare_fisier_sql_are_asteptarea_lui() {
    for director in [director(), grele()] {
        fisierele_au_asteptari(director);
    }
}

fn fisierele_au_asteptari(director: &Path) {
    let asteptat: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(director.join("asteptat.json")).unwrap())
            .unwrap();
    for f in std::fs::read_dir(director).unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_some_and(|e| e == "sql") {
            let nume = p.file_stem().unwrap().to_string_lossy().to_string();
            assert!(
                asteptat.get(&nume).is_some(),
                "{nume}.sql n-are rand in asteptat.json: nu e verificat de nimic"
            );
        }
    }
}

#[test]
fn avertizarile_care_conteaza_apar() {
    let mut sursa = SursaFixture::din_fisier(director().join("inst.json")).unwrap();
    let obiecte = sursa.obiecte("B").unwrap();
    let citeste = |n: &str| gmotion_db::citeste_text(&director().join(format!("{n}.sql"))).unwrap();

    // stub-ul SSMS e sub IF: ALTER-ul de dupa nu cade, deci nicio avertizare
    let a = analizeaza_script(&citeste("02_ssms_stub_alter"), "B", &obiecte);
    assert!(
        a.randuri[0].avertizari.is_empty(),
        "{:?}",
        a.randuri[0].avertizari
    );

    // aceeasi procedura, alta setare: se spune, si CREATE-ul ar cadea
    let a = analizeaza_script(&citeste("19_setari_diferite"), "B", &obiecte);
    assert!(a.randuri[0].rezumat.contains("QUOTED_IDENTIFIER"));
    assert!(a.randuri[0]
        .avertizari
        .iter()
        .any(|w| w.contains("CREATE pe un obiect")));

    // :r si $(...) sunt pe script, nu pe un obiect
    let a = analizeaza_script(&citeste("20_sqlcmd"), "B", &obiecte);
    assert_eq!(a.avertizari.len(), 2, "{:?}", a.avertizari);

    // schema dedusa din baza, spusa pe rand
    let a = analizeaza_script(&citeste("10_fara_schema_alta_schema"), "B", &obiecte);
    assert!(a.randuri[0].avertizari[0].contains("doar rap.pRaport"));

    // ALTER TABLE pe coloanele din baza: ce ar cadea, si doar aia
    let a = analizeaza_script(&citeste("28_alter_table_care_cade"), "B", &obiecte);
    let w = &a.randuri[0].avertizari;
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].contains("ADD COLUMN Total: coloana exista deja"));
    assert!(w[1].contains("DROP COLUMN Nimic: coloana nu exista"));
    let a = analizeaza_script(&citeste("27_deploy_amestecat"), "B", &obiecte);
    let factura = a
        .randuri
        .iter()
        .find(|r| r.obiect == "dbo.Factura")
        .unwrap();
    assert!(
        factura.rezumat.contains("ADD COLUMN Moneda"),
        "{}",
        factura.rezumat
    );
    assert!(factura.avertizari.is_empty(), "{:?}", factura.avertizari);

    // cazurile grele: avertizarile care spun ca scriptul e stricat
    let mut sursa = SursaFixture::din_fisier(grele().join("inst.json")).unwrap();
    let obiecte = sursa.obiecte("B").unwrap();
    let citeste = |n: &str| gmotion_db::citeste_text(&grele().join(format!("{n}.sql"))).unwrap();
    let a = analizeaza_script(&citeste("a_go_in_sir"), "B", &obiecte);
    assert!(a.randuri[0]
        .avertizari
        .iter()
        .any(|w| w.contains("nu se inchide")));
    let a = analizeaza_script(&citeste("u_drop_apoi_create_fara_go"), "B", &obiecte);
    assert!(a
        .avertizari
        .iter()
        .any(|w| w.contains("nu e prima instructiune")));
}

/// Fereastra compara `baza_obiecte` (Before) cu `script` (After) prin
/// `compara`, ca o lista obisnuita: trebuie sa iasa aceleasi verdicte ca in
/// analiza. Altfel lista din fereastra si `analizeaza-script` ar spune
/// lucruri diferite despre acelasi script.
#[test]
fn bazele_analizei_dau_in_compara_aceleasi_verdicte() {
    use gmotion_modul_diff_obiecte::comparare::{compara, Categorie};
    let mut sursa = SursaFixture::din_fisier(director().join("inst.json")).unwrap();
    let obiecte = sursa.obiecte("B").unwrap();
    let text = gmotion_db::citeste_text(&director().join("27_deploy_amestecat.sql")).unwrap();
    let a = analizeaza_script(&text, "B", &obiecte);
    let c = compara(
        "B",
        &a.baza_obiecte,
        &[("deploy.sql".to_string(), a.script.clone())],
        |_| {},
    );
    let mut iese: Vec<(String, Categorie)> = c
        .randuri
        .iter()
        .map(|r| (r.obiect.clone(), r.categorie))
        .collect();
    iese.sort_by(|x, y| x.0.cmp(&y.0));
    assert_eq!(
        iese,
        vec![
            // sters de script: doar in Before
            ("dbo.fTotal".to_string(), Categorie::Lipsa),
            // creat de script: doar in After
            ("dbo.fTotalCuTva".to_string(), Categorie::Extra),
            ("dbo.pFactura".to_string(), Categorie::Diferit),
        ]
    );
    // identicul (vClient, cu antet de comentariu in script) e in ambele, dar
    // nu e rand de diferenta
    assert!(a.script.contains_key("dbo.vClient") && a.baza_obiecte.contains_key("dbo.vClient"));
}
