//! `core::script` pe un script de deploy real (Mihai, 2026-12-06): `IF EXISTS
//! ... DROP PROCEDURE`, apoi `CREATE PROCEDURE` cu `CREATE TABLE #...` si
//! `DELETE` / `INSERT` / `EXEC` in corp. Se strica daca un `CREATE TABLE #t`
//! din corp sau numele din `object_id('...')` ajung in lista.

// I/O are voie aici (fixture-uri, ceas); `rust/core/clippy.toml` e pentru biblioteca.
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use gmotion_core::script::{antet_create, instructiuni, Actiune, FelObiect};

const SCRIPT: &str = include_str!("date/deploy_uspD406_ComputeData_AssetData.sql");

#[test]
fn scriptul_real_are_drop_si_create_pe_aceeasi_procedura() {
    let r = instructiuni(SCRIPT);
    let scurt: Vec<_> = r
        .iter()
        .map(|i| {
            (
                i.actiune,
                i.fel.clone(),
                i.schema.clone(),
                i.nume.as_str(),
                i.linie,
            )
        })
        .collect();
    assert_eq!(
        scurt,
        vec![
            (
                Actiune::Stergere,
                FelObiect::Procedura,
                None,
                "uspD406_ComputeData_AssetData",
                2
            ),
            (
                Actiune::Creare,
                FelObiect::Procedura,
                None,
                "uspD406_ComputeData_AssetData",
                4
            ),
        ]
    );
    let text = r[1].text.as_deref().unwrap_or_default();
    assert!(text.starts_with("create procedure uspD406_ComputeData_AssetData"));
    assert!(text.trim_end().ends_with("end"));
    assert!(text.contains("exec uspD406_ComputeData_ProcessAssetImportedData"));
    assert!(antet_create(text).starts_with("CREATE PROCEDURE uspD406_ComputeData_AssetData"));
}
