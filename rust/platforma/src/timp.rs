//! Marcajul de timp pentru nume de fisiere, antete de script si sesiuni.
//!
//! **Se strica astfel:** doua binare scriu date diferite pentru acelasi
//! moment (de-aia e un singur loc, folosit de `cli` si de fereastra), sau
//! conversia zilelor in data greseste anii bisecti.

/// Marcajul de timp pentru nume de fisiere si antete. Secundele de la epoca,
/// fara dependinta de un crate de date: nu avem nevoie de calendar, doar de
/// ceva monoton si lizibil.
pub fn acum() -> String {
    acum_din(secunde())
}

/// Secundele de la epoca, citite o singura data pe marcaj.
fn secunde() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn acum_din(s: u64) -> String {
    // Conversie minima la data: suficient pentru un antet de script.
    let zile = s / 86_400;
    let ora = (s % 86_400) / 3600;
    let minut = (s % 3600) / 60;
    let (an, luna, zi) = din_zile(zile);
    format!("{an:04}-{luna:02}-{zi:02} {ora:02}:{minut:02}")
}

/// Zile de la 1970-01-01 -> (an, luna, zi). Algoritmul civil de la Howard
/// Hinnant, forma pentru ere de 400 de ani.
fn din_zile(zile: u64) -> (i64, u32, u32) {
    let z = zile as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// Ora, pentru o linie de jurnal: `10:30:45`. Fara data — jurnalul din
/// fereastra arata ce s-a intamplat in sesiunea de acum, iar data se vede o
/// data, in numele fisierului de jurnal.
pub fn ceas() -> String {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!(
        "{:02}:{:02}:{:02}",
        (s % 86_400) / 3600,
        (s % 3600) / 60,
        s % 60
    )
}

/// Un marcaj ISO 8601 (`2026-12-06T17:40:00Z`), scris pentru om:
/// `2026-12-06 17:40`. Ce nu arata a ISO se intoarce neatins — un marcaj
/// venit dintr-o sesiune veche se vede asa cum e, nu taiat gresit.
pub fn iso_lizibil(iso: &str) -> String {
    let b = iso.as_bytes();
    let forma = b.len() >= 16
        && b[4] == b'-'
        && b[7] == b'-'
        && (b[10] == b'T' || b[10] == b' ')
        && b[13] == b':'
        && b[..16]
            .iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 4 | 7 | 10 | 13) || c.is_ascii_digit());
    if !forma {
        return iso.to_string();
    }
    format!("{} {}", &iso[..10], &iso[11..16])
}

/// Marcaj compact pentru nume de fisiere: `20261117_103045`.
///
/// **Cu secunde.** Cu rezolutie de un minut, doua exporturi CSV in acelasi
/// minut se suprascriau, iar un al doilea deploy in acelasi minut cadea cu
/// `GM-MOD-010` („directorul nu e gol") si un mesaj care nu spunea de ce
/// (F-A10 si F-A11 din auditul QA).
///
/// Ceasul se citeste **o data**: minutul venea din `acum()` si secunda din
/// a doua citire, deci la 14:52:59.9999 iesea `..._145200`, cu ~60 s in urma
/// (nume de jurnal sortate gresit, director de deploy refolosit; K-PLATFORMA-20).
pub fn acum_compact() -> String {
    compact_din(secunde())
}

fn compact_din(s: u64) -> String {
    format!(
        "{}{:02}",
        acum_din(s).replace(['-', ':'], "").replace(' ', "_"),
        s % 60
    )
}

#[cfg(test)]
mod teste {
    use super::*;

    #[test]
    fn ceasul_are_forma_de_ora() {
        let c = ceas();
        assert_eq!(c.len(), 8, "ora are opt caractere: {c}");
        let p: Vec<&str> = c.split(':').collect();
        assert_eq!(p.len(), 3, "ora are trei parti: {c}");
        let n: Vec<u32> = p.iter().map(|x| x.parse().expect("cifre")).collect();
        assert!(
            n[0] < 24 && n[1] < 60 && n[2] < 60,
            "ora iese din scala: {c}"
        );
    }

    #[test]
    fn marcajul_iso_se_scrie_pentru_om() {
        assert_eq!(iso_lizibil("2026-12-06T17:40:00Z"), "2026-12-06 17:40");
        assert_eq!(iso_lizibil("2026-12-06 17:40:00"), "2026-12-06 17:40");
        // ce nu e ISO ramane neatins, nu taiat la 16 caractere
        assert_eq!(iso_lizibil("ieri"), "ieri");
        assert_eq!(iso_lizibil("2026/12/06T17:40:00Z"), "2026/12/06T17:40:00Z");
        assert_eq!(iso_lizibil(""), "");
    }

    #[test]
    fn conversia_de_zile_e_corecta_pe_repere_cunoscute() {
        assert_eq!(din_zile(0), (1970, 1, 1));
        assert_eq!(din_zile(1), (1970, 1, 2));
        assert_eq!(din_zile(365), (1971, 1, 1));
        // 2000 a fost an bisect (divizibil cu 400)
        assert_eq!(din_zile(10_957), (2000, 1, 1));
        assert_eq!(din_zile(11_016), (2000, 2, 29));
        assert_eq!(din_zile(20_819), (2027, 1, 1));
    }

    /// K-PLATFORMA-20: minutul si secunda vin din aceeasi citire.
    #[test]
    fn marcajul_compact_e_dintr_o_singura_citire() {
        // 2026-11-17 10:30:59 si secunda urmatoare
        let s = 20_774 * 86_400 + 10 * 3600 + 30 * 60 + 59;
        assert_eq!(compact_din(s), "20261117_103059");
        assert_eq!(compact_din(s + 1), "20261117_103100");
        assert!(compact_din(s) < compact_din(s + 1));
    }

    #[test]
    fn marcajul_de_timp_are_forma_asteptata() {
        let a = acum();
        assert_eq!(a.len(), 16, "{a}");
        assert_eq!(a.as_bytes()[4], b'-');
        assert_eq!(a.as_bytes()[10], b' ');
        assert_eq!(a.as_bytes()[13], b':');
        let c = acum_compact();
        assert_eq!(c.len(), 15, "{c}");
        assert!(c.contains('_'));
        assert!(!c.contains('-') && !c.contains(':') && !c.contains(' '));
    }
}
