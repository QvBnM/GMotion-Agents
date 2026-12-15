//! Ce arata ecranul de deploy, fara fereastra: propozitia de rezumat, pasii
//! numerotati, starea garzii si a scrierii.
//!
//! **Se strica astfel:** propozitia spune alt numar decat pasii de dedesubt,
//! garda pare trecuta cand nu e, sau butonul de scriere pare activ cand nu
//! se poate scrie. Decizia „se poate scrie" vine din `app` (unde e garda);
//! aici doar se spune pe ecran, fara sa o refaca.

use gmotion_core::Limba;

/// Un pas din plan, in ordinea din script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasDeploy {
    /// `true` = obiectul nu exista in baza; deploy-ul il creeaza.
    pub creeaza: bool,
    /// Baza in care se scrie.
    pub baza: String,
    /// `schema.nume`.
    pub obiect: String,
    /// Codul tipului (`P`, `V`...); numele pentru om il pune fereastra, in
    /// limba aleasa (`gmotion_core::nume_tip_in`).
    pub tip: String,
    /// `+N -M` fata de ce e acum in tinta, ca in lista.
    pub linii_plus: usize,
    pub linii_minus: usize,
    pub stare: StarePas,
    /// Blocul pasului, exact cum intra in fisier.
    pub script: String,
    /// Liniile din `script` (de la 1) care ar taia batch-ul.
    pub linii_problema: Vec<usize>,
    /// Ce scrie revenirea pentru pas; `None` cat timp tinta n-a fost
    /// recitita (revenirea se scrie din ce e in baza la verificare).
    pub revenire: Option<String>,
}

/// Cum sta un pas: fata de garda, si fata de verificarile scrierii.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StarePas {
    /// Garda n-a rulat inca.
    Neverificat,
    /// Garda a trecut: obiectul e cum l-ai comparat.
    Neschimbat,
    /// Garda a gasit obiectul schimbat de la comparare.
    Schimbat,
    /// Scrierea l-ar refuza: codul `GM-MOD-*` si mesajul, fara cod.
    Problema { cod: String, mesaj: String },
}

/// De la cati pasi planul trece pe randuri joase, cu cautare, filtre si
/// scriptul strans (macheta A, „lista lunga").
pub const PRAG_LISTA_LUNGA: usize = 12;

/// Planul e lung: randuri joase, cautare, filtre, scriptul strans.
pub fn lista_lunga(pasi: usize) -> bool {
    pasi >= PRAG_LISTA_LUNGA
}

/// Cipurile de deasupra planului lung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filtru {
    #[default]
    Toate,
    Modificate,
    Noi,
    Probleme,
}

impl Filtru {
    /// Pozitia cipului din ecran: 0 toate, 1 modificate, 2 noi, 3 probleme.
    pub fn din(i: i32) -> Filtru {
        match i {
            1 => Filtru::Modificate,
            2 => Filtru::Noi,
            3 => Filtru::Probleme,
            _ => Filtru::Toate,
        }
    }

    fn lasa(self, p: &PasDeploy) -> bool {
        match self {
            Filtru::Toate => true,
            Filtru::Modificate => !p.creeaza,
            Filtru::Noi => p.creeaza,
            Filtru::Probleme => matches!(p.stare, StarePas::Problema { .. }),
        }
    }
}

/// Pozitiile pasilor care trec de filtru si contin `cautare` in nume (fara
/// majuscule; gol = toti), in ordinea din script.
pub fn filtreaza(pasi: &[PasDeploy], f: Filtru, cautare: &str) -> Vec<usize> {
    let c = cautare.trim().to_lowercase();
    pasi.iter()
        .enumerate()
        .filter(|(_, p)| f.lasa(p) && (c.is_empty() || p.obiect.to_lowercase().contains(&c)))
        .map(|(i, _)| i)
        .collect()
}

/// Cati pasi are fiecare cip: toate, modificate, noi, probleme.
pub fn numara(pasi: &[PasDeploy]) -> [usize; 4] {
    [
        Filtru::Toate,
        Filtru::Modificate,
        Filtru::Noi,
        Filtru::Probleme,
    ]
    .map(|f| pasi.iter().filter(|p| f.lasa(p)).count())
}

/// Primul pas cu problema: pozitia lui.
pub fn prima_problema(pasi: &[PasDeploy]) -> Option<usize> {
    pasi.iter()
        .position(|p| matches!(p.stare, StarePas::Problema { .. }))
}

/// Ce scrie in coloana Stare.
pub fn text_stare(s: &StarePas, l: Limba) -> String {
    match s {
        StarePas::Neverificat => l.alege("neverificat", "not checked").to_string(),
        StarePas::Neschimbat => l.alege("neschimbat", "unchanged").to_string(),
        StarePas::Schimbat => l.alege("schimbat", "changed").to_string(),
        StarePas::Problema { cod, .. } => cod.clone(),
    }
}

/// Caseta rosie si indemnul de sub buton, pentru prima problema: „Nu s-a
/// scris nimic. GM-MOD-009 la dbo.p (pasul 4)." si „Scoate pasul 4 din plan
/// sau repara-l, apoi scrie". Goale cand nu e nicio problema.
pub fn text_problema(pasi: &[PasDeploy], l: Limba) -> (String, String) {
    let Some(i) = prima_problema(pasi) else {
        return (String::new(), String::new());
    };
    let p = &pasi[i];
    let cod = text_stare(&p.stare, l);
    let n = i + 1;
    match l {
        Limba::Engleza => (
            format!("Nothing was written. {cod} at {} (step {n}).", p.obiect),
            format!("Take step {n} out of the plan or fix it, then write"),
        ),
        Limba::Romana => (
            format!("Nu s-a scris nimic. {cod} la {} (pasul {n}).", p.obiect),
            format!("Scoate pasul {n} din plan sau repara-l, apoi scrie"),
        ),
    }
}

/// Textul butonului mare: „Scrie 2 fisiere".
pub fn text_buton(fisiere: usize, l: Limba) -> String {
    format!(
        "{} {}",
        l.alege("Scrie", "Write"),
        l.numar(fisiere, ("fisier", "fisiere"), ("file", "files"))
    )
}

/// Titlul grupului unei baze, cand planul are mai multe: „Client1 · 5 pasi".
pub fn titlu_baza(baza: &str, pasi: usize, l: Limba) -> String {
    format!(
        "{baza} · {}",
        l.numar(pasi, ("pas", "pasi"), ("step", "steps"))
    )
}

/// Ce a spus garda „baza n-a mai fost atinsa".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GardaDeploy {
    Neverificata,
    /// Recitirea ruleaza acum, pe alt fir. Pe o baza mare tine minute, si
    /// pana la auditul QA tinea fereastra blocata (P4).
    SeVerifica,
    Ok {
        la: String,
    },
    Schimbata(Vec<String>),
    Eroare(String),
}

/// Cum a iesit scrierea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RezultatDeploy {
    Nescris,
    Scris {
        director: String,
        fisiere: usize,
        revenire: usize,
        /// `baza: obiect` pentru view-urile cu `SCHEMABINDING` din tinta,
        /// care pot avea indecsi pierduti la deploy (F-D8).
        views_legate: Vec<String>,
        /// `baza: obiect` pentru triggerele din tinta, care pierd ordinea.
        triggere: Vec<String>,
        /// `baza: obiect` pentru modulele semnate din tinta, care isi pierd
        /// semnatura (K-DEPLOY-13).
        semnate: Vec<String>,
        /// `baza: obiect (linia)` pentru codul care nu se inchide (etapa 26).
        stricate: Vec<String>,
    },
    Eroare(String),
}

/// Tot ecranul de deploy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcranDeploy {
    pub referinta: String,
    /// Bazele tinta, scrise pentru om: „Client1" sau „3 baze".
    pub tinta: String,
    /// Numele fiecarei baze tinta; randurile le arata cand sunt mai multe.
    pub baze: Vec<String>,
    pub pasi: Vec<PasDeploy>,
    /// Alese dar nedeployabile (exista doar in baza sau sunt criptate).
    pub sarite: usize,
    pub garda: GardaDeploy,
    /// 0 un fisier per baza (implicit), 1 un singur fisier, 2 per obiect,
    /// 3 cate N obiecte.
    pub impartire: i32,
    /// Cate obiecte per fisier, la impartirea 3.
    pub cate: usize,
    pub poate_scrie: bool,
    /// Unde se scrie, inainte de scriere.
    pub director: String,
    /// Fisierele care se vor scrie, relativ la director, din acelasi calcul
    /// ca scrierea (`diff-obiecte::deploy::nume_fisiere`).
    pub fisiere: Vec<String>,
    pub rezultat: RezultatDeploy,
}

/// „3 obiecte: 2 modificate, 1 nou" — din pasi, ca sa nu poata minti.
pub fn rezumat(pasi: &[PasDeploy], l: Limba) -> String {
    if pasi.is_empty() {
        return l.alege("Planul e gol.", "The plan is empty.").to_string();
    }
    let noi = pasi.iter().filter(|p| p.creeaza).count();
    let modificate = pasi.len() - noi;
    let mut parti = Vec::new();
    if modificate > 0 {
        parti.push(l.numar(
            modificate,
            ("modificat", "modificate"),
            ("changed", "changed"),
        ));
    }
    if noi > 0 {
        parti.push(l.numar(noi, ("nou", "noi"), ("new", "new")));
    }
    format!(
        "{}: {}",
        l.numar(pasi.len(), ("obiect", "obiecte"), ("object", "objects")),
        parti.join(", ")
    )
}

/// Ce spune garda, intr-o propozitie.
pub fn text_garda(g: &GardaDeploy, tinta: &str, l: Limba) -> String {
    let en = l == Limba::Engleza;
    match g {
        GardaDeploy::Neverificata if en => format!(
            "Before writing, the objects in {tinta} are read again and compared with what you reviewed."
        ),
        GardaDeploy::Neverificata => format!(
            "Inainte de scriere se recitesc obiectele din {tinta} si se compara cu ce ai revizuit."
        ),
        GardaDeploy::SeVerifica => l
            .alege(
                "Se recitesc obiectele din baza, ca sa fie comparate cu ce ai revizuit...",
                "Reading the objects again, to compare them with what you reviewed...",
            )
            .to_string(),
        GardaDeploy::Ok { la } if en => {
            format!("Checked at {la}: the objects in the plan are exactly as you compared them.")
        }
        GardaDeploy::Ok { la } => {
            format!("Verificat la {la}: obiectele din plan sunt exact cum le-ai comparat.")
        }
        GardaDeploy::Schimbata(v) if en => format!(
            "{} since the comparison. Compare again and review again.",
            if v.len() == 1 {
                "One object has changed".to_string()
            } else {
                format!("{} objects have changed", v.len())
            }
        ),
        GardaDeploy::Schimbata(v) => format!(
            "{} de la comparare. Recompara si revizuieste din nou.",
            if v.len() == 1 {
                "Un obiect s-a schimbat".to_string()
            } else {
                format!("{} s-au schimbat", l.numar(v.len(), ("obiect", "obiecte"), ("", "")))
            }
        ),
        GardaDeploy::Eroare(e) => format!("{}: {e}", l.alege("Nu s-a putut verifica", "Could not check")),
    }
}

/// Ce spune rezultatul scrierii, intr-o propozitie.
pub fn text_rezultat(r: &RezultatDeploy, l: Limba) -> String {
    match r {
        RezultatDeploy::Nescris => String::new(),
        RezultatDeploy::Scris {
            director,
            fisiere,
            revenire,
            views_legate,
            triggere,
            semnate,
            stricate,
        } => {
            let mut text = format!(
                "{} {director}. {}: {}.",
                l.numar(
                    *fisiere,
                    ("fisier scris in", "fisiere scrise in"),
                    ("file written to", "files written to")
                ),
                l.alege("Revenirea, salvata inainte", "Rollback, saved first"),
                l.numar(*revenire, ("fisier", "fisiere"), ("file", "files"))
            );
            if !views_legate.is_empty() {
                text.push_str(&format!(
                    " {}: {}.",
                    l.alege(
                        "Atentie, view-uri cu SCHEMABINDING; daca au indecsi, deploy-ul ii sterge",
                        "Warning, views with SCHEMABINDING; if they have indexes, the deploy drops them"
                    ),
                    views_legate.join(", ")
                ));
            }
            if !stricate.is_empty() {
                text.push_str(&format!(
                    " {}: {}.",
                    l.alege(
                        "Atentie, codul nu se inchide (BEGIN/END, paranteze) si va cadea pe server",
                        "Warning, the code does not close (BEGIN/END, parentheses) and will fail on the server"
                    ),
                    stricate.join(", ")
                ));
            }
            if !triggere.is_empty() {
                text.push_str(&format!(
                    " {}: {}.",
                    l.alege(
                        "Atentie, triggere existente; ordinea din sp_settriggerorder se pierde",
                        "Warning, existing triggers; the sp_settriggerorder order is lost"
                    ),
                    triggere.join(", ")
                ));
            }
            if !semnate.is_empty() {
                text.push_str(&format!(
                    " {}: {}.",
                    l.alege(
                        "Atentie, obiecte semnate (ADD SIGNATURE); deploy-ul le scoate semnatura, iar revenirea nu o reface",
                        "Warning, signed objects (ADD SIGNATURE); the deploy removes the signature and the rollback does not restore it"
                    ),
                    semnate.join(", ")
                ));
            }
            text
        }
        RezultatDeploy::Eroare(e) => {
            format!(
                "{}: {e}",
                l.alege("Nu s-a scris nimic", "Nothing was written")
            )
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;
    const R: Limba = Limba::Romana;

    fn pas(creeaza: bool, obiect: &str) -> PasDeploy {
        PasDeploy {
            creeaza,
            baza: "Client1".into(),
            obiect: obiect.into(),
            tip: "procedura".into(),
            linii_plus: 0,
            linii_minus: 0,
            stare: StarePas::Neschimbat,
            script: String::new(),
            linii_problema: vec![],
            revenire: None,
        }
    }

    fn cu_problema(mut p: PasDeploy) -> PasDeploy {
        p.stare = StarePas::Problema {
            cod: "GM-MOD-009".into(),
            mesaj: "GO in definitie".into(),
        };
        p
    }

    #[test]
    fn lista_lunga_de_la_doisprezece_pasi() {
        assert!(!lista_lunga(11));
        assert!(lista_lunga(12));
        assert!(lista_lunga(42));
    }

    #[test]
    fn filtrul_si_cautarea_aleg_pasii() {
        let pasi = vec![
            pas(false, "dbo.uspFactura"),
            pas(true, "dbo.uspNou"),
            cu_problema(pas(false, "dbo.uspMutaStoc")),
            pas(false, "dbo.fnSold"),
        ];
        assert_eq!(filtreaza(&pasi, Filtru::Toate, ""), vec![0, 1, 2, 3]);
        assert_eq!(filtreaza(&pasi, Filtru::Modificate, ""), vec![0, 2, 3]);
        assert_eq!(filtreaza(&pasi, Filtru::Noi, ""), vec![1]);
        assert_eq!(filtreaza(&pasi, Filtru::Probleme, ""), vec![2]);
        assert_eq!(filtreaza(&pasi, Filtru::Toate, " USP "), vec![0, 1, 2]);
        assert_eq!(filtreaza(&pasi, Filtru::Modificate, "usp"), vec![0, 2]);
        assert_eq!(filtreaza(&pasi, Filtru::Noi, "fn"), Vec::<usize>::new());
        assert_eq!(numara(&pasi), [4, 3, 1, 1]);
        assert_eq!(Filtru::din(3), Filtru::Probleme);
        assert_eq!(Filtru::din(9), Filtru::Toate);
    }

    #[test]
    fn problema_spune_pasul_si_codul() {
        let mut pasi: Vec<PasDeploy> = (0..5).map(|i| pas(false, &format!("dbo.p{i}"))).collect();
        assert_eq!(text_problema(&pasi, R), (String::new(), String::new()));
        assert_eq!(prima_problema(&pasi), None);
        pasi[3] = cu_problema(pasi[3].clone());
        assert_eq!(prima_problema(&pasi), Some(3));
        assert_eq!(
            text_problema(&pasi, R),
            (
                "Nu s-a scris nimic. GM-MOD-009 la dbo.p3 (pasul 4).".to_string(),
                "Scoate pasul 4 din plan sau repara-l, apoi scrie".to_string()
            )
        );
        assert!(text_problema(&pasi, Limba::Engleza).0.contains("(step 4)"));
        assert_eq!(text_stare(&pasi[3].stare, R), "GM-MOD-009");
        assert_eq!(text_stare(&StarePas::Neschimbat, R), "neschimbat");
        assert_eq!(
            text_stare(&StarePas::Neverificat, Limba::Engleza),
            "not checked"
        );
        assert_eq!(text_stare(&StarePas::Schimbat, R), "schimbat");
    }

    #[test]
    fn butonul_si_grupul_numara() {
        assert_eq!(text_buton(1, R), "Scrie 1 fisier");
        assert_eq!(text_buton(2, R), "Scrie 2 fisiere");
        assert_eq!(text_buton(4, Limba::Engleza), "Write 4 files");
        assert_eq!(titlu_baza("Client1", 5, R), "Client1 · 5 pasi");
        assert_eq!(titlu_baza("Client1", 1, Limba::Engleza), "Client1 · 1 step");
    }

    #[test]
    fn rezumatul_numara_din_pasi() {
        assert_eq!(rezumat(&[], R), "Planul e gol.");
        assert_eq!(rezumat(&[pas(false, "dbo.a")], R), "1 obiect: 1 modificat");
        assert_eq!(rezumat(&[pas(true, "dbo.a")], R), "1 obiect: 1 nou");
        assert_eq!(
            rezumat(
                &[pas(false, "dbo.a"), pas(false, "dbo.b"), pas(true, "dbo.c")],
                R
            ),
            "3 obiecte: 2 modificate, 1 nou"
        );
        let multe: Vec<PasDeploy> = (0..21)
            .map(|i| pas(i % 3 == 0, &format!("dbo.p{i}")))
            .collect();
        assert_eq!(rezumat(&multe, R), "21 de obiecte: 14 modificate, 7 noi");
    }

    #[test]
    fn garda_spune_ce_s_a_intamplat() {
        assert!(text_garda(&GardaDeploy::Neverificata, "Prod", R).contains("Prod"));
        assert_eq!(
            text_garda(&GardaDeploy::Ok { la: "14:05".into() }, "Prod", R),
            "Verificat la 14:05: obiectele din plan sunt exact cum le-ai comparat."
        );
        assert!(
            text_garda(&GardaDeploy::Schimbata(vec!["x".into()]), "Prod", R)
                .starts_with("Un obiect")
        );
        assert!(text_garda(
            &GardaDeploy::Schimbata(vec!["x".into(), "y".into()]),
            "Prod",
            R
        )
        .starts_with("2 obiecte"));
        assert!(text_garda(&GardaDeploy::Eroare("timeout".into()), "Prod", R).contains("timeout"));
    }

    #[test]
    fn rezultatul_spune_unde_si_cate() {
        assert_eq!(text_rezultat(&RezultatDeploy::Nescris, R), "");
        assert_eq!(
            text_rezultat(
                &RezultatDeploy::Scris {
                    director: "C:\\deploy".into(),
                    fisiere: 1,
                    revenire: 1,
                    views_legate: vec![],
                    triggere: vec![],
                    stricate: vec![],
                    semnate: vec![],
                },
                R
            ),
            "1 fisier scris in C:\\deploy. Revenirea, salvata inainte: 1 fisier."
        );
        assert!(
            text_rezultat(&RezultatDeploy::Eroare("disc plin".into()), R).contains("disc plin")
        );
    }

    #[test]
    fn in_engleza_aceleasi_cifre() {
        let e = Limba::Engleza;
        assert_eq!(rezumat(&[], e), "The plan is empty.");
        assert_eq!(
            rezumat(
                &[pas(false, "dbo.a"), pas(true, "dbo.b"), pas(true, "dbo.c")],
                e
            ),
            "3 objects: 1 changed, 2 new"
        );
        assert!(
            text_garda(&GardaDeploy::Ok { la: "14:05".into() }, "Prod", e)
                .starts_with("Checked at 14:05")
        );
        assert_eq!(
            text_rezultat(
                &RezultatDeploy::Scris {
                    director: "C:\\deploy".into(),
                    fisiere: 2,
                    revenire: 1,
                    views_legate: vec![],
                    triggere: vec![],
                    stricate: vec![],
                    semnate: vec![],
                },
                e
            ),
            "2 files written to C:\\deploy. Rollback, saved first: 1 file."
        );
    }

    #[test]
    fn rezultatul_spune_ce_se_poate_pierde() {
        let r = RezultatDeploy::Scris {
            director: "C:\\d".into(),
            fisiere: 1,
            revenire: 1,
            views_legate: vec!["C1: dbo.v".into()],
            triggere: vec!["C1: dbo.tr".into(), "C2: dbo.tr".into()],
            semnate: vec!["C1: dbo.pSemnat".into()],
            stricate: vec!["C1: dbo.p (12)".into()],
        };
        let ro = text_rezultat(&r, Limba::Romana);
        assert!(
            ro.contains("SCHEMABINDING; daca au indecsi, deploy-ul ii sterge: C1: dbo.v."),
            "{ro}"
        );
        assert!(ro.contains("se pierde: C1: dbo.tr, C2: dbo.tr."), "{ro}");
        let en = text_rezultat(&r, Limba::Engleza);
        assert!(en.contains("Warning, existing triggers"), "{en}");
        assert!(ro.contains("va cadea pe server: C1: dbo.p (12)."), "{ro}");
        assert!(
            ro.contains("revenirea nu o reface: C1: dbo.pSemnat."),
            "{ro}"
        );
        assert!(en.contains("Warning, signed objects"), "{en}");
    }
}
