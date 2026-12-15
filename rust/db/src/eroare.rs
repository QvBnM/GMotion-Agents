//! Erorile stratului de acces la date, cu coduri stabile.
//!
//! **Se strica astfel:** un utilizator raporteaza „nu merge" fara nimic de
//! care sa te prinzi. De-aia fiecare eroare are un cod (`GM-DB-003`) care apare
//! si in jurnal si in mesajul de pe ecran: din raportul utilizatorului ajungi
//! direct la varianta de aici. Un cod alocat nu se refoloseste si nu se
//! renumeroteaza — vezi registrul din `JURNAL.md`.

use std::fmt;

/// Rezultatul oricarei operatii de acces la date.
pub type Rezultat<T> = Result<T, Eroare>;

#[derive(Debug, thiserror::Error)]
pub enum Eroare {
    #[error("[GM-DB-001] nu pot deschide conexiunea catre {server}: {detaliu}")]
    Conectare { server: String, detaliu: String },

    #[error("[GM-DB-002] autentificarea a fost refuzata pe {server}: {detaliu}")]
    Autentificare { server: String, detaliu: String },

    #[error("[GM-DB-003] autentificarea integrata Windows nu e disponibila pe acest sistem")]
    AuthIntegrataIndisponibila,

    #[error("[GM-DB-004] interogarea a esuat pe baza {baza}: {detaliu}")]
    Interogare { baza: String, detaliu: String },

    #[error("[GM-DB-005] baza {baza} nu exista pe {server} sau nu e accesibila")]
    BazaLipsa { server: String, baza: String },

    #[error("[GM-DB-006] descoperirea instantelor a esuat: {detaliu}")]
    Descoperire { detaliu: String },

    #[error("[GM-DB-007] instantaneul {cale} nu poate fi citit: {detaliu}")]
    CitireInstantaneu { cale: String, detaliu: String },

    #[error("[GM-DB-008] instantaneul {cale} nu poate fi scris: {detaliu}")]
    ScriereInstantaneu { cale: String, detaliu: String },

    #[error("[GM-DB-009] instantaneul {cale} are versiunea {gasita}, dar aceasta versiune de GMotion citeste {asteptata}")]
    VersiuneInstantaneu {
        cale: String,
        gasita: u32,
        asteptata: u32,
    },

    #[error("[GM-DB-010] nume invalid: {0:?}. Sunt permise doar litere, cifre, _ , - , . si \\")]
    NumeInvalid(String),

    #[error("[GM-DB-011] numele de baza {0:?} e gol, prea lung (peste 128 de caractere) sau contine caractere de control")]
    BazaInvalida(String),

    #[error(
        "[GM-DB-012] verificarea pe server cere o conexiune la SQL Server; {sursa} nu e un server"
    )]
    VerificareFaraServer { sursa: String },

    #[error("[GM-DB-013] pe {baza}, serverul nu a confirmat modul fara efecte ({mod_}); codul nu s-a trimis")]
    VerificareNeconfirmata { baza: String, mod_: String },

    /// K-PLATFORMA-19: codul ruleaza dupa `SET NOEXEC ON`; un `SET NOEXEC
    /// OFF` in el ar reactiva executia la jumatatea batch-ului.
    #[error("[GM-DB-018] codul schimba modul fara efecte ({comanda}); pe server ar rula de-adevaratelea, deci nu se trimite la verificare")]
    VerificareCuModSchimbat { comanda: String },

    // GM-DB-014, nu 012: cele doua branch-uri au folosit 012 in paralel pentru
    // lucruri diferite, iar un cod nu se refoloseste (`docs/agenti/erori.md`). Vezi
    // `JURNAL.md`, 2026-11-23.
    #[error("[GM-DB-014] pe baza {baza}, {numar} obiecte n-au definitie si nu sunt criptate ({exemple}): utilizatorul n-are dreptul VIEW DEFINITION. Fara el codul nu se poate compara; cere dreptul (GRANT VIEW DEFINITION) sau foloseste alt utilizator")]
    FaraDreptDefinitie {
        baza: String,
        numar: usize,
        exemple: String,
    },

    #[error("[GM-DB-015] nu pot citi {cale}: {detaliu}")]
    CitireFisier { cale: String, detaliu: String },

    #[error("[GM-DB-016] {cale} nu e text (nici UTF-8, nici UTF-16): {detaliu}")]
    FisierNuEText { cale: String, detaliu: String },

    #[error("[GM-DB-017] {sursa} nu are starea de upgrade a bazei {baza} (colatii, triggere, licenta); refa instantaneul cu aceasta versiune sau citeste de pe server")]
    StareUpgradeLipsa { sursa: String, baza: String },
}

impl Eroare {
    /// Codul stabil, fara paranteze drepte. Pentru jurnal si pentru rapoarte.
    pub fn cod(&self) -> &'static str {
        match self {
            Eroare::Conectare { .. } => "GM-DB-001",
            Eroare::Autentificare { .. } => "GM-DB-002",
            Eroare::AuthIntegrataIndisponibila => "GM-DB-003",
            Eroare::Interogare { .. } => "GM-DB-004",
            Eroare::BazaLipsa { .. } => "GM-DB-005",
            Eroare::Descoperire { .. } => "GM-DB-006",
            Eroare::CitireInstantaneu { .. } => "GM-DB-007",
            Eroare::ScriereInstantaneu { .. } => "GM-DB-008",
            Eroare::VersiuneInstantaneu { .. } => "GM-DB-009",
            Eroare::NumeInvalid(_) => "GM-DB-010",
            Eroare::BazaInvalida(_) => "GM-DB-011",
            Eroare::VerificareFaraServer { .. } => "GM-DB-012",
            Eroare::VerificareNeconfirmata { .. } => "GM-DB-013",
            Eroare::VerificareCuModSchimbat { .. } => "GM-DB-018",
            Eroare::FaraDreptDefinitie { .. } => "GM-DB-014",
            Eroare::CitireFisier { .. } => "GM-DB-015",
            Eroare::FisierNuEText { .. } => "GM-DB-016",
            Eroare::StareUpgradeLipsa { .. } => "GM-DB-017",
        }
    }

    /// Mai are rost sa reincerci? Un timeout de retea, da; o parola gresita, nu.
    pub fn merita_reincercat(&self) -> bool {
        matches!(self, Eroare::Conectare { .. } | Eroare::Descoperire { .. })
    }
}

/// Numele de **server**: ajunge in campurile de configurare si in rezolvarea
/// DNS, deci forma e stricta.
///
/// Permis: litere, cifre, `_`, `-`, `.`, `\` (instanta), `,` (port). Orice
/// altceva — ghilimele, `;`, spatiu, `--` — e refuzat.
pub fn valideaza_nume(n: &str) -> Rezultat<()> {
    if n.is_empty() || n.len() > 256 {
        return Err(Eroare::NumeInvalid(n.to_string()));
    }
    let ok = n
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '\\' | ','));
    if ok {
        Ok(())
    } else {
        Err(Eroare::NumeInvalid(n.to_string()))
    }
}

/// Numele unei **baze de date**: ajunge doar in campul de login TDS (UTF-16),
/// niciodata in text SQL, deci orice nume valid in SQL Server e acceptat —
/// spatii, diacritice, `]`. Pana la audit trecea prin regula de server, deci
/// `Contabilitate 2024` era refuzat si oprea o comparatie pe tot serverul.
/// Refuzate raman doar caracterele de control (nu exista in nume reale si ar
/// strica jurnalele si scripturile) si numele peste limita SQL Server.
///
/// Refuzate si caracterele bidi (`U+202E`...): intorc vizual numele in
/// terminal si in fereastra, deci o baza poate parea alta (K-CLI-14). La fel
/// orice caracter invizibil (Unicode Cf: latime zero, BOM), separatorii de
/// rand `U+2028`/`U+2029` si numele doar din spatii: ajungeau in jurnal, in
/// antetul scripturilor si in lista de baze aratand altceva (K-PLATFORMA-16).
/// Limita de 128 e in unitati UTF-16, cum numara SQL Server `sysname`.
pub fn valideaza_baza(n: &str) -> Rezultat<()> {
    if n.trim().is_empty() || n.encode_utf16().count() > 128 || n.chars().any(caracter_ascuns) {
        return Err(Eroare::BazaInvalida(n.to_string()));
    }
    Ok(())
}

/// Un caracter care face un nume sa arate altceva decat contine: control
/// (rand nou, ESC), invizibil (Unicode Cf) sau separator de rand
/// (`U+2028`/`U+2029`). Aceeasi regula pentru baze si serverul declarat.
pub(crate) fn caracter_ascuns(c: char) -> bool {
    c.is_control() || caracter_invizibil(c) || matches!(c, '\u{2028}' | '\u{2029}')
}

/// Caracterele de directie (bidi): schimba ordinea in care se afiseaza
/// textul din jur. Intr-un nume, `p<U+202E>gnp.exe` se vede `pexe.png`.
pub fn caracter_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

/// Caracterele care nu se vad (format, categoria Unicode Cf): bidi, latime
/// zero (`U+200B`), BOM in mijlocul textului, cratima discretionara, etichete.
/// Intr-un nume afisat, `zw<U+200B>sp` arata ca `zwsp` si decaleaza
/// coloanele (K-CLI-14). Lista e cea din Unicode 15 pentru Cf.
pub fn caracter_invizibil(c: char) -> bool {
    caracter_bidi(c)
        || matches!(
            c,
            '\u{00AD}'
                | '\u{0600}'..='\u{0605}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{0890}'..='\u{0891}'
                | '\u{08E2}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2060}'..='\u{2064}'
                | '\u{206A}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{110BD}'
                | '\u{110CD}'
                | '\u{13430}'..='\u{1343F}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0001}'
                | '\u{E0020}'..='\u{E007F}'
        )
}

/// Pentru jurnal: niciodata parola, nici lungimea ei, niciodata textul de
/// conexiune intreg. Spune doar daca exista — atat ajuta la depanare. Lungimea
/// a ajuns o data intr-un instantaneu commitat; vezi `JURNAL.md`.
pub(crate) struct Redactat<'a>(pub &'a str);

impl fmt::Display for Redactat<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            write!(f, "(goala)")
        } else {
            write!(f, "(data, ascunsa)")
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    #[test]
    fn nume_valide() {
        for n in [
            "SRV01",
            "SRV01\\SQLEXPRESS",
            "srv.domeniu.local,1433",
            "Baza_1-test",
        ] {
            assert!(valideaza_nume(n).is_ok(), "{n} ar trebui valid");
        }
    }

    #[test]
    fn baze_cu_nume_obisnuite_sunt_acceptate() {
        let nume = ["Contabilitate 2024", "My DB", "Facturare_ț", "X]y", "a'b"]; // diacritice-permise: date de test
        for n in nume {
            assert!(valideaza_baza(n).is_ok(), "{n:?} ar trebui acceptat");
        }
        for n in ["", "a\nb", "a\u{1b}[2J", &"x".repeat(129)] {
            assert_eq!(valideaza_baza(n).unwrap_err().cod(), "GM-DB-011", "{n:?}");
        }
    }

    #[test]
    fn nume_invalide() {
        for n in ["", "a b", "x;DROP", "y'--", "baza\"x", "a\nb"] {
            assert!(valideaza_nume(n).is_err(), "{n:?} ar trebui invalid");
        }
    }

    #[test]
    fn parola_nu_apare_in_jurnal() {
        let t = format!("{}", Redactat("parola-secreta"));
        assert!(!t.contains("secreta"));
        assert!(!t.contains("14"), "nici lungimea nu se spune: {t}");
        assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
        assert_ne!(
            t,
            format!("{}", Redactat("")),
            "goala se deosebeste de data"
        );
    }

    #[test]
    fn fiecare_eroare_are_cod_unic() {
        let toate = [
            Eroare::Conectare {
                server: "s".into(),
                detaliu: "d".into(),
            },
            Eroare::Autentificare {
                server: "s".into(),
                detaliu: "d".into(),
            },
            Eroare::AuthIntegrataIndisponibila,
            Eroare::Interogare {
                baza: "b".into(),
                detaliu: "d".into(),
            },
            Eroare::BazaLipsa {
                server: "s".into(),
                baza: "b".into(),
            },
            Eroare::Descoperire {
                detaliu: "d".into(),
            },
            Eroare::CitireInstantaneu {
                cale: "c".into(),
                detaliu: "d".into(),
            },
            Eroare::ScriereInstantaneu {
                cale: "c".into(),
                detaliu: "d".into(),
            },
            Eroare::VersiuneInstantaneu {
                cale: "c".into(),
                gasita: 1,
                asteptata: 2,
            },
            Eroare::NumeInvalid("n".into()),
            Eroare::BazaInvalida("b".into()),
            Eroare::FaraDreptDefinitie {
                baza: "b".into(),
                numar: 1,
                exemple: "dbo.p".into(),
            },
            Eroare::StareUpgradeLipsa {
                sursa: "s".into(),
                baza: "b".into(),
            },
        ];
        // fiecare varianta e in lista: un cod nou uitat aici nu era verificat
        assert_eq!(
            toate.len(),
            13,
            "o varianta noua de Eroare trebuie adaugata aici"
        );
        let mut coduri: Vec<&str> = toate.iter().map(|e| e.cod()).collect();
        coduri.sort_unstable();
        let n = coduri.len();
        coduri.dedup();
        assert_eq!(coduri.len(), n, "coduri duplicate");
        // codul din mesaj trebuie sa fie acelasi cu cel din cod()
        for e in &toate {
            assert!(
                e.to_string().contains(e.cod()),
                "mesajul lui {} nu contine codul",
                e.cod()
            );
        }
    }

    #[test]
    fn bidi_se_refuza_in_numele_de_baza_si_invizibilele_se_recunosc() {
        assert!(valideaza_baza("Ref\u{202E}").is_err());
        assert!(valideaza_baza("Contabilitate 2024").is_ok());
        assert!(caracter_invizibil('\u{200B}') && caracter_invizibil('\u{FEFF}'));
        assert!(caracter_bidi('\u{2067}') && !caracter_bidi('a'));
        assert!(
            !caracter_invizibil('\u{0219}'),
            "diacriticele nu sunt invizibile"
        );
    }

    /// K-PLATFORMA-16: trec doar numele care se vad cum sunt. Separatorii de
    /// rand (`U+2028`), latimea zero, BOM-ul si numele doar din spatii se
    /// refuza; limita de 128 e in unitati UTF-16, ca la SQL Server.
    #[test]
    fn numele_de_baza_care_nu_se_vad_cum_sunt_se_refuza() {
        let emoji = "\u{1F600}".repeat(65);
        for n in [
            "a\u{2028}b",
            "a\u{2029}b",
            "a\u{200b}b",
            "\u{feff}Prod",
            "Ba\u{200B}za",
            " ",
            "   ",
            "\u{3000}",
            emoji.as_str(),
        ] {
            assert_eq!(
                valideaza_baza(n).map_err(|e| e.cod()),
                Err("GM-DB-011"),
                "{n:?}"
            );
        }
        let la_limita = "\u{1F600}".repeat(64);
        for n in ["Prod ", " Prod", la_limita.as_str(), &"x".repeat(128)] {
            assert!(valideaza_baza(n).is_ok(), "{n:?}");
        }
    }
}
