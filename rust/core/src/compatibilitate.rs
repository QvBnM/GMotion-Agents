//! Constructiile T-SQL mai noi decat SQL Server 2008: ce n-ar trebui sa
//! apara in nimic din ce trimite GMotion la un server (scripturile de deploy
//! si de revenire, interogarile de citire), fiindca GMotion merge de la 2008
//! pana azi cu acelasi text (Mihai, 2026-12-16).
//!
//! **Se strica astfel:** o constructie noua scapa nevazuta (scriptul cade cu
//! eroare de sintaxa pe un 2008/2012 abia la client), sau una veche e luata
//! drept noua (`FETCH NEXT FROM cursor` nu e `OFFSET ... FETCH`). Lista e
//! scrisa din documentatia Microsoft; o constructie noua se adauga aici, cu
//! versiunea ei, si testul o vede cazand.
//!
//! Se uita doar la cod (jetoanele din `script`, granitele din `lexer`): un
//! `CONCAT(` dintr-un comentariu sau dintr-un sir nu conteaza.

use crate::script::{jetoane, linia, randuri_noi, FelJeton, Jeton};

/// O constructie mai noua de SQL Server 2008, gasita in text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstructieNoua {
    /// Linia (de la 1) unde incepe.
    pub linie: usize,
    /// Constructia, cum o scrie documentatia: `CREATE OR ALTER`, `CONCAT(`.
    pub constructie: &'static str,
    /// Prima versiune care o are: `SQL Server 2016 SP1`.
    pub versiune: &'static str,
}

/// Functii aparute dupa 2008, cu versiunea; se cauta ca `NUME(`.
const FUNCTII: &[(&str, &str)] = &[
    ("CONCAT(", "SQL Server 2012"),
    ("IIF(", "SQL Server 2012"),
    ("CHOOSE(", "SQL Server 2012"),
    ("TRY_CONVERT(", "SQL Server 2012"),
    ("TRY_CAST(", "SQL Server 2012"),
    ("TRY_PARSE(", "SQL Server 2012"),
    ("PARSE(", "SQL Server 2012"),
    ("FORMAT(", "SQL Server 2012"),
    ("EOMONTH(", "SQL Server 2012"),
    ("DATEFROMPARTS(", "SQL Server 2012"),
    ("DATETIMEFROMPARTS(", "SQL Server 2012"),
    ("DATETIME2FROMPARTS(", "SQL Server 2012"),
    ("DATETIMEOFFSETFROMPARTS(", "SQL Server 2012"),
    ("SMALLDATETIMEFROMPARTS(", "SQL Server 2012"),
    ("TIMEFROMPARTS(", "SQL Server 2012"),
    ("LAG(", "SQL Server 2012"),
    ("LEAD(", "SQL Server 2012"),
    ("FIRST_VALUE(", "SQL Server 2012"),
    ("LAST_VALUE(", "SQL Server 2012"),
    ("PERCENT_RANK(", "SQL Server 2012"),
    ("CUME_DIST(", "SQL Server 2012"),
    ("PERCENTILE_CONT(", "SQL Server 2012"),
    ("PERCENTILE_DISC(", "SQL Server 2012"),
    ("STRING_SPLIT(", "SQL Server 2016"),
    ("STRING_ESCAPE(", "SQL Server 2016"),
    ("COMPRESS(", "SQL Server 2016"),
    ("DECOMPRESS(", "SQL Server 2016"),
    ("SESSION_CONTEXT(", "SQL Server 2016"),
    ("DATEDIFF_BIG(", "SQL Server 2016"),
    ("JSON_VALUE(", "SQL Server 2016"),
    ("JSON_QUERY(", "SQL Server 2016"),
    ("JSON_MODIFY(", "SQL Server 2016"),
    ("ISJSON(", "SQL Server 2016"),
    ("OPENJSON(", "SQL Server 2016"),
    ("STRING_AGG(", "SQL Server 2017"),
    ("CONCAT_WS(", "SQL Server 2017"),
    ("TRIM(", "SQL Server 2017"),
    ("TRANSLATE(", "SQL Server 2017"),
    ("APPROX_COUNT_DISTINCT(", "SQL Server 2019"),
    ("GREATEST(", "SQL Server 2022"),
    ("LEAST(", "SQL Server 2022"),
    ("DATE_BUCKET(", "SQL Server 2022"),
    ("DATETRUNC(", "SQL Server 2022"),
    ("GENERATE_SERIES(", "SQL Server 2022"),
    ("JSON_OBJECT(", "SQL Server 2022"),
    ("JSON_ARRAY(", "SQL Server 2022"),
];

/// Siruri de cuvinte consecutive (doar cod, comentariile sarite).
const SECVENTE: &[(&[&str], &str, &str)] = &[
    (
        &["create", "or", "alter"],
        "CREATE OR ALTER",
        "SQL Server 2016 SP1",
    ),
    (
        &["create", "sequence"],
        "CREATE SEQUENCE",
        "SQL Server 2012",
    ),
    (
        &["next", "value", "for"],
        "NEXT VALUE FOR",
        "SQL Server 2012",
    ),
    (
        &["with", "result", "sets"],
        "WITH RESULT SETS",
        "SQL Server 2012",
    ),
    (&["rows", "between"], "ROWS BETWEEN", "SQL Server 2012"),
    (&["range", "between"], "RANGE BETWEEN", "SQL Server 2012"),
    (&["at", "time", "zone"], "AT TIME ZONE", "SQL Server 2016"),
    (&["for", "json"], "FOR JSON", "SQL Server 2016"),
    (
        &["is", "distinct", "from"],
        "IS DISTINCT FROM",
        "SQL Server 2022",
    ),
    (
        &["not", "distinct", "from"],
        "IS NOT DISTINCT FROM",
        "SQL Server 2022",
    ),
];

/// Proprietati `SERVERPROPERTY` aparute dupa 2008: pe 2008 dau `NULL`, deci
/// o garda de versiune construita pe ele nu opreste nimic.
const PROPRIETATI: &[&str] = &[
    "ProductMajorVersion",
    "ProductMinorVersion",
    "ProductBuild",
    "ProductBuildType",
    "ProductUpdateLevel",
    "ProductUpdateReference",
];

fn e_cuvant(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Cuvant && j.text.eq_ignore_ascii_case(c))
}

fn e_semn(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Semn && j.text == c)
}

/// Constructiile mai noi decat SQL Server 2008 din `text`, in ordinea
/// aparitiei. Gol: textul merge pe 2008, cat poate spune o lista. Nu prinde
/// ce depinde de date (`HASHBYTES` peste 8000 de octeti inainte de 2016) si
/// nici coloanele noi din vederile de sistem.
pub fn constructii_dupa_2008(text: &str) -> Vec<ConstructieNoua> {
    let j = jetoane(text);
    let randuri = randuri_noi(text);
    let mut rez = Vec::new();
    let mut pune = |i: usize, constructie, versiune| {
        rez.push(ConstructieNoua {
            linie: linia(&randuri, j[i].start),
            constructie,
            versiune,
        })
    };
    for i in 0..j.len() {
        let t = &j[i];
        // `x.FORMAT(` sau `hierarchyid::Parse(` sunt metode, nu functiile
        let metoda = i
            .checked_sub(1)
            .is_some_and(|p| e_semn(j.get(p), ".") || e_semn(j.get(p), ":"));
        if t.fel == FelJeton::Cuvant && e_semn(j.get(i + 1), "(") && !metoda {
            if let Some((f, v)) = FUNCTII.iter().find(|(f, _)| {
                f.strip_suffix('(')
                    .is_some_and(|f| t.text.eq_ignore_ascii_case(f))
            }) {
                pune(i, f, v);
            }
        }
        for (cuvinte, c, v) in SECVENTE {
            if cuvinte
                .iter()
                .enumerate()
                .all(|(k, w)| e_cuvant(j.get(i + k), w))
            {
                pune(i, c, v);
            }
        }
        if e_cuvant(Some(t), "drop")
            && j.get(i + 1).is_some_and(|x| x.fel == FelJeton::Cuvant)
            && e_cuvant(j.get(i + 2), "if")
            && e_cuvant(j.get(i + 3), "exists")
        {
            pune(i, "DROP ... IF EXISTS", "SQL Server 2016");
        }
        if e_cuvant(Some(t), "throw") {
            pune(i, "THROW", "SQL Server 2012");
        }
        // `OFFSET n ROWS`; `FETCH NEXT FROM cursor` e de la 2005 si nu intra
        if e_cuvant(Some(t), "offset")
            && (1..=4).any(|k| e_cuvant(j.get(i + k), "rows") || e_cuvant(j.get(i + k), "row"))
        {
            pune(i, "OFFSET ... FETCH", "SQL Server 2012");
        }
        if t.fel == FelJeton::Sir {
            if t.text.to_ascii_uppercase().starts_with("SHA2_")
                && i >= 2
                && e_cuvant(j.get(i - 2), "hashbytes")
            {
                pune(i, "HASHBYTES('SHA2_...')", "SQL Server 2012");
            }
            if PROPRIETATI.iter().any(|p| t.text.eq_ignore_ascii_case(p))
                && i >= 2
                && e_cuvant(j.get(i - 2), "serverproperty")
            {
                pune(i, "SERVERPROPERTY('Product...')", "SQL Server 2012");
            }
        }
    }
    rez
}

#[cfg(test)]
mod teste {
    use super::*;

    fn gasite(text: &str) -> Vec<&'static str> {
        constructii_dupa_2008(text)
            .into_iter()
            .map(|c| c.constructie)
            .collect()
    }

    #[test]
    fn prinde_constructiile_noi() {
        for (text, asteptat) in [
            (
                "CREATE OR ALTER PROCEDURE dbo.p AS SELECT 1",
                "CREATE OR ALTER",
            ),
            (
                "create\n  or /* x */ alter view v as select 1",
                "CREATE OR ALTER",
            ),
            ("DROP PROCEDURE IF EXISTS dbo.p", "DROP ... IF EXISTS"),
            (
                "SELECT HASHBYTES('SHA2_256', N'a')",
                "HASHBYTES('SHA2_...')",
            ),
            (
                "SELECT HASHBYTES ( 'sha2_512' , x)",
                "HASHBYTES('SHA2_...')",
            ),
            ("BEGIN CATCH THROW; END CATCH", "THROW"),
            ("SELECT CONCAT(a, b)", "CONCAT("),
            ("SELECT IIF(a = 1, 2, 3)", "IIF("),
            ("SELECT TRY_CONVERT(INT, x)", "TRY_CONVERT("),
            ("SELECT FORMAT (GETDATE(), 'd')", "FORMAT("),
            ("SELECT STRING_AGG(x, ',') FROM t", "STRING_AGG("),
            (
                "SELECT a FROM t ORDER BY a OFFSET 10 ROWS FETCH NEXT 5 ROWS ONLY",
                "OFFSET ... FETCH",
            ),
            ("SELECT NEXT VALUE FOR dbo.s", "NEXT VALUE FOR"),
            (
                "SELECT SERVERPROPERTY('ProductMajorVersion')",
                "SERVERPROPERTY('Product...')",
            ),
            ("SELECT x FROM t FOR JSON PATH", "FOR JSON"),
        ] {
            let g = gasite(text);
            assert!(g.contains(&asteptat), "{text:?}: {g:?}");
        }
    }

    #[test]
    fn nu_prinde_ce_e_de_la_2008_sau_nu_e_cod() {
        for text in [
            "-- CREATE OR ALTER PROCEDURE, CONCAT(a, b)\nSELECT 1",
            "SELECT 'DROP PROCEDURE IF EXISTS x; THROW;'",
            "SELECT [concat](1)",
            "FETCH NEXT FROM c INTO @x",
            "DECLARE @x INT = 1; SET @x += 1;",
            "SELECT HASHBYTES('SHA1', N'a'), SERVERPROPERTY('ProductVersion')",
            "IF OBJECT_ID(N'dbo.p') IS NOT NULL DROP PROCEDURE dbo.p",
            "SELECT h.Parse('/1/') FROM t; SELECT x.format(1)",
            "MERGE t USING s ON t.a = s.a WHEN MATCHED THEN DELETE;",
            "SELECT format FROM t",
        ] {
            assert_eq!(gasite(text), Vec::<&str>::new(), "{text:?}");
        }
    }

    #[test]
    fn linia_si_versiunea() {
        let c = constructii_dupa_2008("SELECT 1\nGO\nSELECT\n  IIF(1 = 1, 1, 0)");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].linie, 4);
        assert_eq!(c[0].versiune, "SQL Server 2012");
    }
}
