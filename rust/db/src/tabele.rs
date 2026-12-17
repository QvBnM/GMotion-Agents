//! Tabelele, ca obiecte comparabile: o definitie construita din coloane.
//!
//! **Se strica astfel:** doua tabele la fel ies „diferite" (un tip formatat
//! altfel: `nvarchar(100)` din `max_length` 200) sau doua diferite ies la fel
//! (o lungime sau un `NULL` uitat din definitie). Un tabel devine un
//! `Obiect` de tip `U` cu un `CREATE TABLE` sintetic (etapa 28), o coloana pe linie, ca
//! sa-l compare acelasi motor ca pe proceduri.

use crate::model::Obiect;

/// Tipul `sys.objects.type` al tabelelor utilizatorului.
pub const TIP_TABEL: &str = "U";

/// Coloanele tabelelor utilizatorului, in ordinea din tabel, cu ce trebuie
/// ca sa se scrie tipul: lungime, precizie, scala, NULL, IDENTITY. Plus
/// datele tabelului (ultima modificare, creare), ca la celelalte obiecte.
pub const INTEROGARE_TABELE: &str = "SELECT s.name, t.name, c.name, ty.name, \
     CAST(c.max_length AS INT), CAST(c.precision AS INT), CAST(c.scale AS INT), \
     c.is_nullable, c.is_identity, \
     CONVERT(nvarchar(19), t.modify_date, 120), CONVERT(nvarchar(19), t.create_date, 120) \
     FROM sys.tables t \
     JOIN sys.schemas s ON s.schema_id = t.schema_id \
     JOIN sys.columns c ON c.object_id = t.object_id \
     JOIN sys.types ty ON ty.user_type_id = c.user_type_id \
     WHERE t.is_ms_shipped = 0 \
     ORDER BY s.name, t.name, c.column_id";

/// O coloana, cum vine din `sys.columns` / `sys.types`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coloana {
    pub nume: String,
    /// `sys.types.name`: `varchar`, `decimal`...
    pub tip: String,
    /// `max_length`, in octeti; -1 = `max`.
    pub lungime: i32,
    pub precizie: i32,
    pub scala: i32,
    pub null: bool,
    pub identitate: bool,
}

/// Numele unui obiect in paranteze drepte, scris direct in `out`: `[nume]`,
/// cu `]` dublat. Scrie pe loc, ca sa nu alocam doua siruri (un `replace` si
/// un `format!`) pe fiecare coloana (K-VIT-DATE-3).
fn scrie_paranteze(out: &mut String, s: &str) {
    out.push('[');
    for c in s.chars() {
        if c == ']' {
            out.push(']');
        }
        out.push(c);
    }
    out.push(']');
}

/// Tipul coloanei, scris direct in `out`. Vezi `tip_coloana` pentru forma.
fn scrie_tip(out: &mut String, c: &Coloana) {
    use std::fmt::Write as _;
    // numele tipului, cu litere mici, fara un `String` intermediar
    let mic = |out: &mut String| out.extend(c.tip.chars().map(|x| x.to_ascii_lowercase()));
    let este = |n: &str| c.tip.eq_ignore_ascii_case(n);
    // lungimea e in octeti; `imparte` = octeti pe caracter; -1 = `max`
    let lungime = |out: &mut String, imparte: i32| {
        if c.lungime < 0 {
            out.push_str("max");
        } else {
            let _ = write!(out, "{}", c.lungime / imparte);
        }
    };
    if este("varchar") || este("char") || este("varbinary") || este("binary") {
        mic(out);
        out.push('(');
        lungime(out, 1);
        out.push(')');
    } else if este("nvarchar") || este("nchar") {
        mic(out);
        out.push('(');
        lungime(out, 2);
        out.push(')');
    } else if este("decimal") || este("numeric") {
        mic(out);
        let _ = write!(out, "({},{})", c.precizie, c.scala);
    } else if este("datetime2") || este("time") || este("datetimeoffset") {
        mic(out);
        let _ = write!(out, "({})", c.scala);
    } else if este("float") && c.precizie != 53 {
        // `float(53)` e implicitul; altfel se spune
        let _ = write!(out, "float({})", c.precizie);
    } else {
        mic(out);
    }
}

/// Tipul coloanei cum s-ar scrie intr-un `CREATE TABLE`: `varchar(50)`,
/// `nvarchar(max)`, `decimal(18,2)`, `datetime2(3)`, `int`.
pub fn tip_coloana(c: &Coloana) -> String {
    let mut s = String::new();
    scrie_tip(&mut s, c);
    s
}

/// Cat rezervam pentru definitia unui tabel, ca sa nu creasca `String`-ul din
/// aproape in aproape: antetul, plus o linie pe coloana.
fn capacitate(schema: &str, nume: &str, coloane: &[Coloana]) -> usize {
    let antet = "CREATE TABLE [].[] (\n".len() + schema.len() + nume.len();
    let pe_coloana = coloane
        .iter()
        .map(|c| c.nume.len() + c.tip.len() + 24)
        .sum::<usize>();
    antet + pe_coloana + 2
}

/// Definitia sintetica a unui tabel: `CREATE TABLE [schema].[nume] (`, o
/// coloana pe linie, `)`. O linie pe coloana, ca o coloana lipsa sau
/// schimbata sa fie exact o linie diferita in editor.
///
/// Scrie intr-un singur `String` cu capacitate rezervata: inainte erau un
/// `Vec<String>` cu cate un `format!` pe coloana si un `join` la final, adica
/// ordinul a cinci alocari pe coloana (K-VIT-DATE-3).
pub fn definitie_tabel(schema: &str, nume: &str, coloane: &[Coloana]) -> String {
    let mut s = String::with_capacity(capacitate(schema, nume, coloane));
    scrie_definitie_tabel(&mut s, schema, nume, coloane);
    s
}

/// Ca `definitie_tabel`, dar intr-un tampon dat (reutilizat intre tabele).
fn scrie_definitie_tabel(s: &mut String, schema: &str, nume: &str, coloane: &[Coloana]) {
    s.push_str("CREATE TABLE ");
    scrie_paranteze(s, schema);
    s.push('.');
    scrie_paranteze(s, nume);
    s.push_str(" (\n");
    let n = coloane.len();
    for (i, c) in coloane.iter().enumerate() {
        s.push_str("    ");
        scrie_paranteze(s, &c.nume);
        s.push(' ');
        scrie_tip(s, c);
        if c.identitate {
            s.push_str(" IDENTITY");
        }
        s.push(' ');
        s.push_str(if c.null { "NULL" } else { "NOT NULL" });
        if i + 1 < n {
            s.push(',');
        }
        s.push('\n');
    }
    s.push(')');
}

/// Strange randurile de coloana (sortate pe tabel, apoi pe coloana) in
/// `Obiect`-e, rand cu rand.
///
/// Exista ca sa nu mai treaca randurile printr-un `Vec` intermediar de
/// tupluri cu cate patru `String` si doua `Option<String>` pe **fiecare**
/// rand de coloana (K-VIT-DATE-3): schema, numele tabelului si datele lui
/// sunt aceleasi pe tot tabelul, deci se aloca o data pe tabel, cand se
/// schimba tabelul, nu o data pe coloana. Pe o baza cu 200.000 de coloane
/// asta scoate ordinul a doua milioane de alocari.
#[derive(Default)]
pub struct StrangeTabele {
    out: Vec<Obiect>,
    coloane: Vec<Coloana>,
    curent: Option<(String, String, Option<String>, Option<String>)>,
}

impl StrangeTabele {
    pub fn nou() -> Self {
        Self::default()
    }

    /// Un rand de coloana. `schema` si `nume` se compara ca `&str`: nu se
    /// aloca nimic cat timp randurile vin din acelasi tabel.
    pub fn adauga(
        &mut self,
        schema: &str,
        nume: &str,
        coloana: Coloana,
        modificat: Option<&str>,
        creat: Option<&str>,
    ) {
        let acelasi = self
            .curent
            .as_ref()
            .is_some_and(|(s, n, _, _)| s == schema && n == nume);
        if !acelasi {
            self.inchide();
            self.curent = Some((
                schema.to_string(),
                nume.to_string(),
                modificat.map(str::to_string),
                creat.map(str::to_string),
            ));
        }
        self.coloane.push(coloana);
    }

    fn inchide(&mut self) {
        if let Some((schema, nume, modificat, creat)) = self.curent.take() {
            let mut definitie = String::with_capacity(capacitate(&schema, &nume, &self.coloane));
            scrie_definitie_tabel(&mut definitie, &schema, &nume, &self.coloane);
            self.out.push(Obiect {
                definitie,
                schema,
                nume,
                tip: TIP_TABEL.to_string(),
                setari: None,
                modificat,
                creat,
                semnat: false,
            });
        }
        self.coloane.clear();
    }

    /// Tabelele stranse pana acum; inchide si tabelul in lucru.
    pub fn termina(mut self) -> Vec<Obiect> {
        self.inchide();
        self.out
    }
}

/// Tabelele, din randurile coloanelor (sortate pe tabel, apoi pe coloana):
/// un `Obiect` de tip `U` pe tabel.
pub fn tabele_din_coloane(
    randuri: impl IntoIterator<Item = (String, String, Coloana, Option<String>, Option<String>)>,
) -> Vec<Obiect> {
    let mut s = StrangeTabele::nou();
    for (schema, nume, c, modificat, creat) in randuri {
        s.adauga(&schema, &nume, c, modificat.as_deref(), creat.as_deref());
    }
    s.termina()
}

#[cfg(test)]
mod teste {
    use super::*;

    fn col(nume: &str, tip: &str, lungime: i32, precizie: i32, scala: i32, null: bool) -> Coloana {
        Coloana {
            nume: nume.into(),
            tip: tip.into(),
            lungime,
            precizie,
            scala,
            null,
            identitate: false,
        }
    }

    #[test]
    fn tipurile_se_scriu_ca_intr_un_create_table() {
        assert_eq!(
            tip_coloana(&col("a", "varchar", 50, 0, 0, true)),
            "varchar(50)"
        );
        assert_eq!(
            tip_coloana(&col("a", "nvarchar", 200, 0, 0, true)),
            "nvarchar(100)"
        );
        assert_eq!(
            tip_coloana(&col("a", "nvarchar", -1, 0, 0, true)),
            "nvarchar(max)"
        );
        assert_eq!(
            tip_coloana(&col("a", "decimal", 9, 18, 2, true)),
            "decimal(18,2)"
        );
        assert_eq!(
            tip_coloana(&col("a", "datetime2", 8, 27, 3, true)),
            "datetime2(3)"
        );
        assert_eq!(tip_coloana(&col("a", "INT", 4, 10, 0, true)), "int");
        assert_eq!(tip_coloana(&col("a", "float", 8, 53, 0, true)), "float");
        assert_eq!(tip_coloana(&col("a", "float", 4, 24, 0, true)), "float(24)");
    }

    #[test]
    fn definitia_are_o_coloana_pe_linie() {
        let mut id = col("Id", "int", 4, 10, 0, false);
        id.identitate = true;
        let d = definitie_tabel(
            "dbo",
            "Clienti",
            &[id, col("Nume", "nvarchar", 200, 0, 0, true)],
        );
        assert_eq!(
            d,
            "CREATE TABLE [dbo].[Clienti] (\n    [Id] int IDENTITY NOT NULL,\n    [Nume] nvarchar(100) NULL\n)"
        );
    }

    #[test]
    fn coloanele_se_strang_pe_tabele() {
        let r = |t: &str, c: &str| {
            (
                "dbo".to_string(),
                t.to_string(),
                col(c, "int", 4, 10, 0, false),
                Some("2026-11-22 10:00:00".to_string()),
                None,
            )
        };
        let t = tabele_din_coloane(vec![r("A", "x"), r("A", "y"), r("B", "z")]);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].nume.as_str(), t[0].tip.as_str()), ("A", "U"));
        assert_eq!(t[0].definitie.lines().count(), 4);
        assert_eq!(t[1].definitie.lines().count(), 3);
        assert_eq!(t[0].modificat.as_deref(), Some("2026-11-22 10:00:00"));
        assert!(tabele_din_coloane(Vec::new()).is_empty());
    }

    /// `scrie_paranteze` dubleaza `]`, ca inainte `replace(']', "]]")`. Un nume
    /// cu paranteza in el e rar, dar daca evadarea se strica iese un
    /// `CREATE TABLE` nevalid si tabelul pare diferit la fiecare comparare.
    #[test]
    fn parantezele_din_nume_se_dubleaza() {
        let d = definitie_tabel("sch]ema", "ta]bel", &[col("co]l", "int", 4, 10, 0, false)]);
        assert_eq!(
            d,
            "CREATE TABLE [sch]]ema].[ta]]bel] (\n    [co]]l] int NOT NULL\n)"
        );
    }

    /// Acumulatorul compara schema **si** numele: acelasi nume de tabel in
    /// doua scheme sunt doua tabele, nu unul cu coloanele lipite.
    #[test]
    fn acelasi_nume_in_doua_scheme_da_doua_tabele() {
        let mut s = StrangeTabele::nou();
        s.adauga(
            "dbo",
            "T",
            col("a", "int", 4, 10, 0, false),
            Some("d1"),
            None,
        );
        s.adauga(
            "alt",
            "T",
            col("b", "int", 4, 10, 0, false),
            Some("d2"),
            None,
        );
        let t = s.termina();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].schema.as_str(), t[1].schema.as_str()), ("dbo", "alt"));
        // tamponul de coloane se goleste intre tabele: o coloana fiecare
        assert_eq!(t[0].definitie.lines().count(), 3);
        assert_eq!(t[1].definitie.lines().count(), 3);
        assert_eq!(t[1].modificat.as_deref(), Some("d2"));
    }

    /// `tabele_din_coloane` e doar un ambalaj peste acumulator: aceleasi
    /// randuri trebuie sa dea exact aceleasi obiecte pe ambele drumuri.
    #[test]
    fn ambalajul_da_acelasi_rezultat_ca_acumulatorul() {
        let randuri = [("dbo", "A", "x"), ("dbo", "A", "y"), ("dbo", "B", "z")];
        let prin_ambalaj = tabele_din_coloane(randuri.iter().map(|(s, t, c)| {
            (
                s.to_string(),
                t.to_string(),
                col(c, "int", 4, 10, 0, false),
                Some("2026-12-17 09:00:00".to_string()),
                None,
            )
        }));
        let mut acc = StrangeTabele::nou();
        for (s, t, c) in randuri {
            acc.adauga(
                s,
                t,
                col(c, "int", 4, 10, 0, false),
                Some("2026-12-17 09:00:00"),
                None,
            );
        }
        let prin_acumulator = acc.termina();
        assert_eq!(prin_ambalaj.len(), prin_acumulator.len());
        for (a, b) in prin_ambalaj.iter().zip(prin_acumulator.iter()) {
            assert_eq!(a.definitie, b.definitie);
            assert_eq!(
                (&a.schema, &a.nume, &a.modificat),
                (&b.schema, &b.nume, &b.modificat)
            );
        }
    }
}
