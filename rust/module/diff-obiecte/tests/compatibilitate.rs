//! Scripturile de deploy si de revenire merg de la SQL Server 2008 pana azi,
//! cu acelasi text (Mihai, 2026-12-16): niciuna din constructiile mai noi
//! (`CREATE OR ALTER`, `HASHBYTES('SHA2_256')`, `DROP ... IF EXISTS`,
//! `THROW`, `CONCAT(`...) nu apare in ce scrie GMotion. Lista e
//! `gmotion_core::compatibilitate`.
//!
//! Se strica astfel: o garda sau o rescriere noua in `deploy.rs` foloseste
//! o constructie de 2012+, iar scriptul cade cu eroare de sintaxa abia pe
//! serverul vechi al unui client. Obiectele de aici n-au nimic nou in cod,
//! deci orice gasire e a liniilor scrise de GMotion.

use std::collections::BTreeMap;

use gmotion_core::compatibilitate::constructii_dupa_2008;
use gmotion_modul_diff_obiecte as modul;
use modul::{DeDeployat, ModImpartire, PasRevenire};

fn dd(obiect: &str, tip: &str, cod: &str, amprenta: Option<&str>) -> DeDeployat {
    DeDeployat {
        obiect: obiect.into(),
        tip: tip.into(),
        cod: cod.into(),
        setari: None,
        amprenta_server: amprenta.map(str::to_string),
        semnat: false,
    }
}

/// Un obiect de fiecare fel; cele vechi (`CREATE OR ALTER`, `create proc`)
/// trebuie si ele sa iasa in forma de 2008.
fn obiecte() -> Vec<DeDeployat> {
    vec![
        dd("dbo.p", "P", "CREATE OR ALTER PROCEDURE dbo.p AS SELECT 1", None),
        dd("dbo.v", "V", "create view dbo.v as select 1 as a", None),
        dd(
            "dbo.fn",
            "FN",
            "CREATE FUNCTION dbo.fn() RETURNS INT AS BEGIN RETURN 1 END",
            None,
        ),
        dd(
            "dbo.fi",
            "IF",
            "CREATE FUNCTION dbo.fi() RETURNS TABLE AS RETURN SELECT 1 AS a",
            None,
        ),
        dd(
            "dbo.ft",
            "TF",
            "CREATE FUNCTION dbo.ft() RETURNS @t TABLE (a INT) AS BEGIN INSERT @t VALUES (1) RETURN END",
            None,
        ),
        dd(
            "dbo.tr",
            "TR",
            "CREATE TRIGGER dbo.tr ON dbo.T AFTER INSERT AS SET NOCOUNT ON",
            None,
        ),
        dd(
            "dbo.ti",
            "TR",
            "CREATE TRIGGER dbo.ti ON dbo.vT INSTEAD OF INSERT AS SET NOCOUNT ON",
            None,
        ),
    ]
}

fn dir(eticheta: &str) -> std::path::PathBuf {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!(
        "gmotion-compat-{eticheta}-{}-{n}",
        std::process::id()
    ));
    std::fs::remove_dir_all(&d).ok();
    d
}

fn verifica(text: &str, unde: &str) {
    let gasite = constructii_dupa_2008(text);
    assert!(
        gasite.is_empty(),
        "{unde}: constructii mai noi de SQL Server 2008: {gasite:?}\n{text}"
    );
}

#[test]
fn deploy_si_revenire_sunt_de_sql_server_2008() {
    let deploy = BTreeMap::from([("Client1".to_string(), obiecte())]);
    // jumatate exista in tinta (garda pe versiunea de la plan, refacere),
    // jumatate lipsesc (garda pe lipsa si pe ciot, stergere)
    let revenire = BTreeMap::from([(
        "Client1".to_string(),
        obiecte()
            .into_iter()
            .enumerate()
            .map(|(i, mut o)| {
                if i % 2 == 0 {
                    o.amprenta_server = Some("0123ABCD".into());
                    PasRevenire::Reface(o)
                } else {
                    PasRevenire::Sterge(o)
                }
            })
            .collect::<Vec<_>>(),
    )]);
    for mod_ in [
        ModImpartire::Unul,
        ModImpartire::PerBaza,
        ModImpartire::PerObiect,
        ModImpartire::CateN(3),
    ] {
        let d = dir("deploy");
        let r = modul::deploy::scrie_cu_revenire(&d, "Ref", &deploy, &revenire, mod_, 0, "t")
            .expect("scriere");
        assert!(!r.fisiere.is_empty() && !r.revenire.is_empty());
        for f in r.fisiere.iter().chain(&r.revenire) {
            let text = std::fs::read_to_string(f).expect("citire");
            verifica(&text, &f.display().to_string());
            // ce cere Mihai, pe nume: forma noua nu mai e acolo deloc
            for vechi in ["OR ALTER", "SHA2_256", "IF EXISTS"] {
                assert!(!text.contains(vechi), "{vechi} in {}:\n{text}", f.display());
            }
        }
        std::fs::remove_dir_all(&d).ok();
    }
    // si fara revenire (fara garzi pe server)
    let d = dir("fara-revenire");
    let r = modul::deploy::scrie(&d, "Ref", &deploy, ModImpartire::Unul, 0, "t").expect("scriere");
    verifica(
        &std::fs::read_to_string(&r.fisiere[0]).expect("citire"),
        "fara revenire",
    );
    std::fs::remove_dir_all(&d).ok();
}

/// Blocul aratat inainte de scriere e acelasi text, deci aceeasi regula.
#[test]
fn blocul_aratat_e_de_sql_server_2008() {
    for o in obiecte() {
        verifica(&modul::deploy::text_pas(&o).text, &o.obiect);
        verifica(
            &modul::deploy::text_pas_revenire(&PasRevenire::Sterge(o.clone())),
            &o.obiect,
        );
    }
}

/// Verificarea insasi cade pe ce scria GMotion inainte de 2026-12-16.
#[test]
fn verificarea_prinde_forma_veche_a_scriptului() {
    let vechi = "\
DECLARE @gmotion_versiune NVARCHAR(128) = CAST(SERVERPROPERTY('ProductVersion') AS NVARCHAR(128));
GO
IF ISNULL(HASHBYTES('SHA2_256', OBJECT_DEFINITION(OBJECT_ID(N'[dbo].[p]'))), 0x) NOT IN (0x)
    SET NOEXEC ON;
GO
CREATE OR ALTER PROCEDURE dbo.p AS SELECT 1
GO
DROP PROCEDURE IF EXISTS [dbo].[p];
GO
";
    let gasite: Vec<&str> = constructii_dupa_2008(vechi)
        .into_iter()
        .map(|c| c.constructie)
        .collect();
    assert_eq!(
        gasite,
        [
            "HASHBYTES('SHA2_...')",
            "CREATE OR ALTER",
            "DROP ... IF EXISTS"
        ]
    );
}
