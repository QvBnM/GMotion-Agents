//! Lexer T-SQL minimal: unde e cod, unde e string, comentariu sau identificator.
//!
//! **Se strica astfel:** o regula menita codului (stergerea comentariilor,
//! litere mici, `CREATE` -> `CREATE OR ALTER`) loveste in interiorul unui
//! string sau al unui comentariu. Simptome reale gasite la audit: `'--- x'`
//! facea normalizarea sa stearga tot codul de dupa (modificari raportate
//! „identic"), iar un `CREATE` dintr-un comentariu era rescris in locul celui
//! adevarat.
//!
//! E **singurul** loc unde se decide granita cod / string / comentariu. O regula
//! noua pe text (in motor sau in `script`) care nu trece pe aici reintroduce
//! clasa asta de bug-uri.
//!
//! Nu e un parser: recunoaste doar granitele. Pozitiile sunt offset-uri in
//! octeti in textul original, mereu pe granita de caracter.

/// Ce fel de bucata de text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fel {
    /// Cod obisnuit: cuvinte cheie, nume simple, operatori, spatii.
    Cod,
    /// `'...'`, cu `''` ca apostrof in interior. Prefixul `N` ramane in cod.
    Sir,
    /// `[...]`, cu `]]` ca `]` in interior.
    IdentificatorParanteze,
    /// `"..."`, cu `""` in interior. Identificator sau string, dupa
    /// `QUOTED_IDENTIFIER`; oricum, interiorul nu e cod.
    IdentificatorGhilimele,
    /// `-- ...` pana la sfarsitul liniei, fara `\n`.
    ComentariuLinie,
    /// `/* ... */`, cu imbricare, ca in T-SQL.
    ComentariuBloc,
}

/// O bucata: felul si intervalul `[start, sfarsit)` in octeti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub fel: Fel,
    pub start: usize,
    pub sfarsit: usize,
    /// Sirul, identificatorul sau comentariul bloc are delimitatorul de
    /// inchidere (codul si comentariul `--` sunt mereu inchise). Spus de
    /// lexer, nu ghicit din ultimul caracter: `'abc''` se termina in `'` si
    /// totusi nu se inchide (K-CORE-12).
    pub inchis: bool,
}

/// La `b[j]` incepe un capat de linie fara `\n`: CR singur, NEL (U+0085),
/// U+2028 sau U+2029.
fn capat_fara_lf(b: &[u8], j: usize) -> bool {
    match b[j] {
        b'\r' => b.get(j + 1) != Some(&b'\n'),
        0xC2 => b.get(j + 1) == Some(&0x85),
        0xE2 => b.get(j + 1) == Some(&0x80) && matches!(b.get(j + 2), Some(0xA8 | 0xA9)),
        _ => false,
    }
}

/// Imparte textul in segmente consecutive care il acopera complet.
///
/// Un string, identificator sau comentariu neinchis se intinde pana la final —
/// textul e oricum invalid, si asa nu se trateaza ca cod ce nu e cod.
pub fn segmente(text: &str) -> Vec<Segment> {
    let b = text.as_bytes();
    let n = b.len();
    let mut rez: Vec<Segment> = Vec::new();
    let mut cod_start = 0usize;
    let mut i = 0usize;

    fn inchide_cod(rez: &mut Vec<Segment>, pana_la: usize, cod_start: usize) {
        if pana_la > cod_start {
            rez.push(Segment {
                fel: Fel::Cod,
                start: cod_start,
                sfarsit: pana_la,
                inchis: true,
            });
        }
    }

    // Toate delimitatorii sunt ASCII, deci cautarea pe octeti e sigura:
    // un octet ASCII nu poate aparea in interiorul unui caracter UTF-8.
    while i < n {
        let (fel, (sfarsit, inchis)) = match b[i] {
            b'-' if i + 1 < n && b[i + 1] == b'-' => {
                // si la capetele de linie fara `\n` (CR singur, NEL, U+2028,
                // U+2029), ca `GO` in `linii_go`: inchis doar la `\n`,
                // comentariul ascundea codul de dupa un CR singur (K-CORE-8).
                // `\r\n` ramane cum era: `\r` intra in comentariu.
                let mut j = i + 2;
                while j < n && b[j] != b'\n' && !capat_fara_lf(b, j) {
                    j += 1;
                }
                (Fel::ComentariuLinie, (j, true))
            }
            b'/' if i + 1 < n && b[i + 1] == b'*' => {
                (Fel::ComentariuBloc, sfarsit_comentariu_bloc(b, i))
            }
            b'\'' => (Fel::Sir, pana_la_inchidere(b, i + 1, b'\'')),
            b'[' => (
                Fel::IdentificatorParanteze,
                pana_la_inchidere(b, i + 1, b']'),
            ),
            b'"' => (
                Fel::IdentificatorGhilimele,
                pana_la_inchidere(b, i + 1, b'"'),
            ),
            _ => {
                i += 1;
                continue;
            }
        };
        inchide_cod(&mut rez, i, cod_start);
        rez.push(Segment {
            fel,
            start: i,
            sfarsit,
            inchis,
        });
        i = sfarsit;
        cod_start = sfarsit;
    }
    inchide_cod(&mut rez, n, cod_start);
    rez
}

/// Sfarsitul comentariului bloc care incepe la `i`, cu imbricare, si
/// daca se inchide inainte de capatul textului.
fn sfarsit_comentariu_bloc(b: &[u8], i: usize) -> (usize, bool) {
    let n = b.len();
    let mut adancime = 1usize;
    let mut j = i + 2;
    while j < n && adancime > 0 {
        if b[j] == b'/' && j + 1 < n && b[j + 1] == b'*' {
            adancime += 1;
            j += 2;
        } else if b[j] == b'*' && j + 1 < n && b[j + 1] == b'/' {
            adancime -= 1;
            j += 2;
        } else {
            j += 1;
        }
    }
    (j, adancime == 0)
}

/// Linia (de la 1) pe care incepe un comentariu bloc care nu se mai inchide,
/// sau `None`. Daca `sqlcmd` si SSMS nu taie batch-ul pe un `GO` din
/// comentariu, un comentariu bloc neinchis intr-un obiect inghite tot ce
/// urmeaza: `GO`-ul lui, garzile, obiectele de dupa (K-DEPLOY-3); daca taie
/// (neverificat, K-CORE-19), batch-ul se rupe in mijlocul comentariului.
/// Refuzat oricum.
pub fn comentariu_neinchis(text: &str) -> Option<usize> {
    let ultim = segmente(text).pop()?;
    if ultim.fel != Fel::ComentariuBloc || ultim.inchis {
        return None;
    }
    Some(text[..ultim.start].matches('\n').count() + 1)
}

/// Pozitia de dupa delimitatorul de inchidere, si daca s-a gasit;
/// delimitatorul dublat e caracter in interior (`''`, `]]`, `""`).
fn pana_la_inchidere(b: &[u8], mut j: usize, inchidere: u8) -> (usize, bool) {
    while j < b.len() {
        if b[j] == inchidere {
            if j + 1 < b.len() && b[j + 1] == inchidere {
                j += 2;
                continue;
            }
            return (j + 1, true);
        }
        j += 1;
    }
    (b.len(), false)
}

/// Liniile care contin doar separatorul de batch `GO` (optional cu un numar si
/// un comentariu: `GO -- gata`), oriunde ar fi. Atentie: `sqlcmd` taie pe
/// `GO` **si in interiorul unui string** care se intinde pe mai multe linii.
/// Si intr-un comentariu bloc, SSMS si `sqlcmd` pot sa taie („Missing end
/// comment mark", neverificat): garzile care folosesc lista asta (deploy-ul,
/// `structura`) aleg partea sigura si il raporteaza si acolo (K-CORE-19).
/// Batch-urile din `script` se taie in continuare doar in afara
/// comentariilor bloc ([`bucati_go`]). Numerele de linie sunt 1-based.
pub fn linii_go(text: &str) -> Vec<usize> {
    let mut rez: Vec<usize> = bucati_cu(text, e_linie_go, false)
        .into_iter()
        .map(|(_, _, linie)| linie)
        .collect();
    rez.dedup();
    rez
}

/// Liniile (de la 1) pe care `sqlcmd` le-ar lua drept comanda (`:r`, `:!!`,
/// `:setvar`, `!!`, `EXIT`, `QUIT`, `ED`, `RESET`), in afara comentariilor
/// bloc, ca la `GO`, plus orice linie cu `$(`: `sqlcmd` inlocuieste variabila
/// oriunde, si in siruri si comentarii. Intr-un obiect de deployat, prima
/// ar rula pe masina omului, a doua ar schimba codul in tacere (K-DEPLOY-4).
pub fn linii_sqlcmd(text: &str) -> Vec<usize> {
    let mut rez = linii_unde(text, e_comanda_sqlcmd);
    for (nr, linie) in text.split('\n').enumerate() {
        if linie.contains("$(") {
            rez.push(nr + 1);
        }
    }
    rez.sort_unstable();
    rez.dedup();
    rez
}

/// O linie (fara capete de linie) pe care `sqlcmd` o executa ca si comanda:
/// `:` urmat de o litera sau `!`, `!!`, ori `ED` / `RESET` / `QUIT` / `EXIT`
/// ca prim cuvant (la acestea `:` e optional).
pub(crate) fn e_comanda_sqlcmd(linie: &str) -> bool {
    let t = linie.trim_start();
    if let Some(rest) = t.strip_prefix(':') {
        return rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '!');
    }
    if t.starts_with("!!") {
        return true;
    }
    let cuvant: String = t.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let dupa = t[cuvant.len()..].chars().next();
    ["ed", "reset", "quit", "exit"]
        .iter()
        .any(|c| cuvant.eq_ignore_ascii_case(c))
        && dupa.is_none_or(|c| c.is_whitespace() || c == '(')
}

/// Liniile (de la 1) cu o bucata care satisface `potrivire`, in afara
/// comentariilor bloc: ce citeste `sqlcmd` ca separator sau comanda.
fn linii_unde(text: &str, potrivire: fn(&str) -> bool) -> Vec<usize> {
    let mut rez: Vec<usize> = bucati_unde(text, potrivire)
        .into_iter()
        .map(|(_, _, linie)| linie)
        .collect();
    rez.dedup();
    rez
}

/// Bucatile `GO` ca intervale `[start, sfarsit)` in octeti, in ordine: o
/// bucata e o linie taiata si pe CR singur, NEL, U+2028 / U+2029, ca in
/// [`linii_go`], dar fara cele din comentariile bloc (K-CORE-19). `script` taie batch-urile pe ele, nu pe linia
/// fizica: altfel tot ce era pe linie langa un `GO` despartit cu CR disparea
/// din analiza (K-CORE-3).
pub(crate) fn bucati_go(text: &str) -> Vec<(usize, usize)> {
    bucati_unde(text, e_linie_go)
        .into_iter()
        .map(|(st, sf, _)| (st, sf))
        .collect()
}

/// Bucatile care satisfac `potrivire`, in afara comentariilor bloc:
/// `(start, sfarsit, linie)`, cu linia (de la 1) numarata pe `\n`.
fn bucati_unde(text: &str, potrivire: fn(&str) -> bool) -> Vec<(usize, usize, usize)> {
    bucati_cu(text, potrivire, true)
}

/// Ca [`bucati_unde`]; cu `sari_comentarii = false`, si cele din
/// comentariile bloc.
fn bucati_cu(
    text: &str,
    potrivire: fn(&str) -> bool,
    sari_comentarii: bool,
) -> Vec<(usize, usize, usize)> {
    // comentariile bloc, in ordine: pozitiile liniilor cresc, deci un cursor
    // le parcurge o singura data (inainte, `any` pe toate la fiecare linie:
    // 1,1 s pe 50.000 de linii, P7 din auditul QA)
    let blocuri: Vec<(usize, usize)> = segmente(text)
        .into_iter()
        .filter(|s| s.fel == Fel::ComentariuBloc)
        .map(|s| (s.start, s.sfarsit))
        .collect();
    let mut cursor = 0usize;
    let mut in_comentariu_bloc = |poz: usize| {
        while blocuri.get(cursor).is_some_and(|&(_, sf)| sf <= poz) {
            cursor += 1;
        }
        blocuri
            .get(cursor)
            .is_some_and(|&(st, sf)| st < poz && poz < sf)
    };
    let mut rez = Vec::new();
    let mut poz = 0usize;
    for (nr, linie) in text.split('\n').enumerate() {
        // si CR singur, NEL, U+2028 / U+2029 pot fi capat de linie pentru un
        // editor sau pentru SSMS: un `GO` despartit asa trecea de garda
        // (auditul 2026-11-23). Se cauta pe fiecare bucata, cu linia ei `\n`.
        let mut poz_bucata = poz;
        for (k, bucata) in linie
            .split(['\r', '\u{85}', '\u{2028}', '\u{2029}'])
            .enumerate()
        {
            if k > 0 {
                // terminatorul dinaintea bucatii: 1 octet (CR) sau mai multi
                let dinainte = linie[poz_bucata - poz..]
                    .chars()
                    .next()
                    .map_or(1, char::len_utf8);
                poz_bucata += dinainte;
            }
            if potrivire(bucata) && !(sari_comentarii && in_comentariu_bloc(poz_bucata)) {
                rez.push((poz_bucata, poz_bucata + bucata.len(), nr + 1));
            }
            poz_bucata += bucata.len();
        }
        poz += linie.len() + 1;
    }
    rez
}

/// O linie (fara capete de linie) care e separator de batch: `GO`, `GO 5`,
/// eventual urmat de comentariu.
fn e_linie_go(linie: &str) -> bool {
    {
        let l = linie.trim();
        // `GO -- gata` si `GO /* gata */` sunt tot separatoare de batch
        // pentru sqlcmd si SSMS (C7 din auditul QA): se taie de la primul
        // inceput de comentariu si se cantareste ce ramane. O linie cu cod
        // dupa comentariu („GO /*x*/ SELECT 1") iese tot GO — si asa
        // deploy-ul o refuza, adica partea sigura.
        let pana_la = [l.find("--"), l.find("/*")]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(l.len());
        let l = l[..pana_la].trim();
        let mut cuv = l.split_whitespace();
        let e_go = cuv.next().is_some_and(|c| c.eq_ignore_ascii_case("go"))
            && match cuv.next() {
                None => true,
                Some(c) => c.chars().all(|ch| ch.is_ascii_digit()) && cuv.next().is_none(),
            };
        e_go
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    /// K-CORE-8: comentariul `--` se inchide si la CR singur (si la NEL,
    /// U+2028, U+2029), ca `GO` in `linii_go`. Inchis doar la `\n`, ascundea
    /// de `script::analizeaza` un `DROP` pe care `normalizeaza` il vedea.
    #[test]
    fn comentariul_de_linie_se_inchide_si_la_cr_singur() {
        for capat in ["\r", "\u{85}", "\u{2028}", "\u{2029}"] {
            let text = format!("SELECT 1 -- nimic{capat}DROP TABLE dbo.Clienti");
            let s = segmente(&text);
            let com = s.iter().find(|x| x.fel == Fel::ComentariuLinie).unwrap();
            assert_eq!(&text[com.start..com.sfarsit], "-- nimic", "{capat:?}");
            let r = crate::script::analizeaza(&text);
            assert_eq!(r.instructiuni.len(), 1, "{capat:?}");
        }
        // CRLF ramane cum era: `\r` e in comentariu, se opreste la `\n`
        let text = "-- x\r\nSELECT 1";
        let s = segmente(text);
        assert_eq!(&text[s[0].start..s[0].sfarsit], "-- x\r");
    }

    fn feluri(t: &str) -> Vec<(Fel, &str)> {
        segmente(t)
            .into_iter()
            .map(|s| (s.fel, &t[s.start..s.sfarsit]))
            .collect()
    }

    #[test]
    fn go_despartit_cu_cr_sau_separator_unicode_e_tot_go() {
        for t in [
            "SELECT 1\rGO\rDROP TABLE t",
            "SELECT 1\u{85}GO\u{85}DROP TABLE t",
            "SELECT 1\u{2028}GO\u{2028}DROP TABLE t",
        ] {
            assert_eq!(linii_go(t), [1], "{t:?}");
        }
        // si intr-un sir: sqlcmd taie batch-ul oriunde (vezi GM-MOD-009)
        assert_eq!(linii_go("SELECT 'a\rGO\rb'"), [1]);
        assert_eq!(linii_go("SELECT 1\r\nGO\r\nSELECT 2"), [2]);
    }

    #[test]
    fn segmentele_acopera_tot_textul_fara_suprapuneri() {
        for t in [
            "",
            "SELECT 1",
            "a 'b' [c] \"d\" -- e\n/* f */ g",
            "'neinchis",
            "/* /* imbricat */ inca */ x",
            "ăîș 'ț' [ș]", // diacritice-permise: date de test
        ] {
            let s = segmente(t);
            let mut poz = 0;
            for x in &s {
                assert_eq!(x.start, poz, "{t:?}");
                assert!(x.sfarsit > x.start, "{t:?}");
                assert!(t.is_char_boundary(x.start) && t.is_char_boundary(x.sfarsit));
                poz = x.sfarsit;
            }
            assert_eq!(poz, t.len(), "{t:?}");
        }
    }

    #[test]
    fn comentariile_din_string_nu_sunt_comentarii() {
        assert_eq!(
            feluri("PRINT '--- start'; DELETE FROM t"),
            vec![
                (Fel::Cod, "PRINT "),
                (Fel::Sir, "'--- start'"),
                (Fel::Cod, "; DELETE FROM t"),
            ]
        );
        assert_eq!(
            feluri("x = '/*' -- c\ny"),
            vec![
                (Fel::Cod, "x = "),
                (Fel::Sir, "'/*'"),
                (Fel::Cod, " "),
                (Fel::ComentariuLinie, "-- c"),
                (Fel::Cod, "\ny"),
            ]
        );
    }

    #[test]
    fn delimitatorii_dublati_raman_in_interior() {
        assert_eq!(feluri("'a''b'")[0], (Fel::Sir, "'a''b'"));
        assert_eq!(feluri("[a]]b]")[0], (Fel::IdentificatorParanteze, "[a]]b]"));
        assert_eq!(
            feluri("\"a\"\"b\"")[0],
            (Fel::IdentificatorGhilimele, "\"a\"\"b\"")
        );
    }

    #[test]
    fn comenzile_si_variabilele_sqlcmd_se_vad_cu_linia() {
        let t =
            "SELECT 1\n:r a.sql\n  :!! dir\n!!dir\nEXIT(SELECT 1)\nquit\nSELECT '$(X)'\nSELECT 2";
        assert_eq!(linii_sqlcmd(t), vec![2, 3, 4, 5, 6, 7]);
        // in comentariu bloc comanda nu e comanda; variabila se inlocuieste oricum
        assert_eq!(linii_sqlcmd("/*\n:r a.sql\nExit cand\n$(X) */"), vec![4]);
        for t in [
            "SELECT * FROM ::fn_x()",
            "SELECT 1 AS exitcode",
            "EXITS",
            "SELECT '$' + '('",
            "SELECT 1 -- :r",
        ] {
            assert!(linii_sqlcmd(t).is_empty(), "{t:?}");
        }
        // CR singur sau U+2028 e capat de linie si pentru comenzi
        assert_eq!(linii_sqlcmd("SELECT 1\r:!! dir"), vec![1]);
    }

    #[test]
    fn segmentul_spune_daca_s_a_inchis() {
        // K-CORE-12: delimitatorul final dublat nu inchide
        let inchis = |t: &str| segmente(t).last().map(|s| (s.fel, s.inchis));
        assert_eq!(inchis("'abc''"), Some((Fel::Sir, false)));
        assert_eq!(inchis("'abc'''"), Some((Fel::Sir, true)));
        assert_eq!(inchis("[a]]"), Some((Fel::IdentificatorParanteze, false)));
        assert_eq!(
            inchis("\"a\"\""),
            Some((Fel::IdentificatorGhilimele, false))
        );
        assert_eq!(inchis("/* a /* b */"), Some((Fel::ComentariuBloc, false)));
        assert_eq!(inchis("/* a /* b */ */"), Some((Fel::ComentariuBloc, true)));
        assert_eq!(inchis("-- x"), Some((Fel::ComentariuLinie, true)));
        assert_eq!(inchis("SELECT 1"), Some((Fel::Cod, true)));
    }

    #[test]
    fn comentariul_bloc_neinchis_se_vede_cu_linia() {
        assert_eq!(comentariu_neinchis("SELECT 1\n/* x"), Some(2));
        assert_eq!(comentariu_neinchis("/* a /* b */\nGO"), Some(1));
        assert_eq!(comentariu_neinchis("/* a /* b */ */"), None);
        assert_eq!(comentariu_neinchis("SELECT '/*'"), None);
        assert_eq!(comentariu_neinchis("SELECT 1 -- /*"), None);
        assert_eq!(comentariu_neinchis(""), None);
    }

    #[test]
    fn comentariile_bloc_se_imbrica() {
        assert_eq!(
            feluri("/* a /* b */ SELECT 1 */ SELECT 2"),
            vec![
                (Fel::ComentariuBloc, "/* a /* b */ SELECT 1 */"),
                (Fel::Cod, " SELECT 2"),
            ]
        );
    }

    #[test]
    fn go_pe_linie_proprie_inclusiv_in_string() {
        let t = "SELECT 'a\nGO\nb'\n  go 5 \r\n/* \nGO\n */\nGOTO x\nGO";
        // K-CORE-19: si `GO`-ul din comentariul bloc (linia 6)
        assert_eq!(linii_go(t), vec![2, 4, 6, 9]);
    }

    /// K-CORE-19: daca SSMS / `sqlcmd` taie pe un `GO` dintr-un comentariu
    /// bloc (neverificat; din memorie, „Missing end comment mark"), un
    /// `DROP` din comentariu ar rula ca batch separat. Partea sigura: garda
    /// il vede, deci deploy-ul refuza (GM-MOD-009).
    #[test]
    fn go_din_comentariu_bloc_e_raportat() {
        assert_eq!(linii_go("/*\nGO\nDROP TABLE dbo.A\nGO\n*/"), vec![2, 4]);
        assert_eq!(linii_go("/* \rGO\r */ SELECT 1"), vec![1]);
    }

    /// C7 din `cercetare/audit-qa-2026-11-18.md`: `GO` urmat de un comentariu
    /// e tot separator de batch pentru `sqlcmd` si SSMS. Nerecunoscut, textul
    /// final trecea de garda GM-MOD-009 si procedura se taia in doua la
    /// rulare: restul codului ajungea batch separat, direct pe baza tinta.
    #[test]
    fn go_urmat_de_comentariu_e_tot_go() {
        assert_eq!(linii_go("SELECT 42\nGO -- gata\nSELECT 43"), vec![2]);
        assert_eq!(linii_go("SELECT 42\nGO /* gata */\nSELECT 43"), vec![2]);
        assert_eq!(linii_go("SELECT 42\ngo 3 --x\nSELECT 43"), vec![2]);
        assert_eq!(linii_go("SELECT 42\n  GO\t/*x*/  \nSELECT 43"), vec![2]);
        // ce nu e separator ramane asa: GO cu cod dupa comentariu e oricum
        // refuzat, dar GOTO nu e GO; GO dintr-un comentariu bloc se
        // raporteaza (K-CORE-19)
        assert!(linii_go("GOTO x -- GO").is_empty());
        assert_eq!(linii_go("/*\nGO -- x\n*/"), vec![2]);
    }
}
