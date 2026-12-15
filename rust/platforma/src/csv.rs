//! Campurile CSV pentru Excel, comune tuturor modulelor care exporta.
//!
//! **Se strica astfel:** o celula devine formula in Excel, sau un camp cu `;`
//! rupe randul. Sta aici de cand exporta doua module (lista din
//! `diff-obiecte`, analiza din `upgrade`): un al doilea fel de a scapa
//! campurile ar fi uitat neutralizarea formulelor.

/// Byte Order Mark UTF-8. Fara el, Excel citeste fisierul ca ANSI si strica
/// diacriticele.
pub const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Separatorul pe care il asteapta Excel in setarile romanesti.
pub const SEPARATOR: &str = ";";

/// Caracterele cu care Excel incepe o formula.
const FORMULA: [char; 4] = ['=', '+', '-', '@'];

/// Un camp CSV: se pun ghilimele doar daca e nevoie, iar ghilimelele din
/// continut se dubleaza.
///
/// Un camp care incepe cu `=`, `+`, `-`, `@`, tab sau CR e luat de Excel drept
/// formula (`=HYPERLINK(...)`, `@SUM(...)`); numele de baze si obiecte vin din
/// baze sau din instantanee, deci nu sunt de incredere. Primeste un apostrof
/// in fata, cum recomanda OWASP. Gasit la audit.
///
/// Excel cu separatorul de lista `,` (interfata engleza) imparte randul si pe
/// virgula, deci o celula poate incepe si dupa o `,` sau un tab din camp:
/// acolo, daca urmeaza (dupa spatii si ghilimele) un caracter de formula, se
/// pune tot un apostrof. Campul cu `,` sau tab intra intre ghilimele
/// (K-DEPLOY-8).
pub fn camp(v: &str) -> String {
    let mut text = String::with_capacity(v.len() + 2);
    if v.starts_with(FORMULA) || v.starts_with(['\t', '\r']) {
        text.push('\'');
    }
    for (i, c) in v.char_indices() {
        text.push(c);
        if matches!(c, ',' | '\t')
            && v[i + c.len_utf8()..]
                .trim_start_matches([' ', '"'])
                .starts_with(FORMULA)
        {
            text.push('\'');
        }
    }
    if text.contains([';', '"', '\n', '\r', ',', '\t']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Regresie din audit: `@SUM(1+1)` ajungea brut intr-o celula.
    #[test]
    fn formulele_nu_ajung_in_excel() {
        for v in ["=HYPERLINK(\"http://x\")", "@SUM(1+1)", "+1", "-2", "\tx"] {
            assert!(
                camp(v).trim_start_matches('"').starts_with('\''),
                "{v:?} -> {:?}",
                camp(v)
            );
        }
        assert_eq!(camp("dbo.pNormal"), "dbo.pNormal");
    }

    /// K-DEPLOY-8: Excel cu separatorul de lista `,` (interfata engleza)
    /// imparte randul si pe virgula, deci o celula noua poate incepe in
    /// mijlocul unui camp: `B,+cmd|' /C calc'!A0` dadea o formula.
    #[test]
    fn formula_dupa_virgula_sau_tab_nu_ajunge_in_excel() {
        for v in [
            "B,+cmd|' /C calc'!A0",
            "dbo.x,=HYPERLINK(\"http://rau.example\",\"clic\")",
            "a\t@SUM(1+1)",
            "a, -2",
            "a,\"=1+1\"",
        ] {
            let c = camp(v);
            assert!(c.starts_with('"'), "{v:?} -> {c:?}: fara ghilimele");
            // impartit ca Excel en-US (pe virgula si tab), nicio bucata nu
            // incepe, dupa spatii si ghilimele, cu un caracter de formula
            for bucata in c.split([',', '\t']).skip(1) {
                let inceput = bucata.trim_start_matches([' ', '"']);
                assert!(
                    !inceput.starts_with(['=', '+', '-', '@']),
                    "{v:?} -> {c:?}: bucata {bucata:?}"
                );
            }
        }
        // textul obisnuit ramane cum e, doar intre ghilimele
        assert_eq!(camp("a, b"), "\"a, b\"");
        assert_eq!(camp("dbo.pNormal"), "dbo.pNormal");
    }

    #[test]
    fn separatorul_si_ghilimelele_sunt_protejate() {
        assert_eq!(camp("a;b"), "\"a;b\"");
        assert_eq!(camp("x \"y\""), "\"x \"\"y\"\"\"");
        assert_eq!(camp("l1\nl2"), "\"l1\nl2\"");
        assert_eq!(BOM.len(), 3);
        assert_eq!(SEPARATOR, ";");
    }
}
