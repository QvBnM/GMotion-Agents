//! Erorile modulului, cu coduri `GM-MOD-*`.
//!
//! **Se strica astfel:** acelasi lucru ca la celelalte crate-uri — un raport
//! fara nimic de care sa te prinzi. Registrul e in `JURNAL.md`.

pub type Rezultat<T> = Result<T, Eroare>;

#[derive(Debug, thiserror::Error)]
pub enum Eroare {
    #[error("[GM-MOD-001] nu s-a rulat nicio comparare")]
    NicioComparare,

    /// Tot ce e marcat e `extra` (exista doar in baza comparata; se numara ca
    /// `sarite`): se intoarce eroarea, nu un director gol.
    #[error("[GM-MOD-002] niciun obiect de deployat. Obiectele marcate exista doar in bazele modificate (After), deci nu exista cod de adus din martor (Before)")]
    NimicDeDeployat,

    /// Tipic drepturi sau disc plin.
    #[error("[GM-MOD-003] nu pot scrie in {cale}: {detaliu}")]
    ScriereDeploy { cale: String, detaliu: String },

    #[error("[GM-MOD-004] obiectul cu id {0} nu exista in rezultate")]
    RandNecunoscut(usize),

    /// Exportul CSV cade la scriere, sau nu e nimic de exportat.
    #[error("[GM-MOD-005] nu pot exporta in {cale}: {detaliu}")]
    Export { cale: String, detaliu: String },

    /// Eroare venita de la platforma; codul ei original ramane in text.
    #[error("[GM-MOD-006] {0}")]
    Platforma(String),

    /// Eroare venita de la date (`gmotion_db`); codul ei original ramane in text.
    #[error("[GM-MOD-007] {0}")]
    Date(String),

    /// Numele nu se poate scrie in script: gol, cu caractere de control (un
    /// rand nou il face cod executabil) sau procedura numerotata `dbo.p;1`,
    /// pe care `CREATE OR ALTER` n-o accepta (F-D10).
    #[error("[GM-MOD-008] numele {nume:?} nu se poate scrie intr-un script de deploy: e gol, contine caractere de control (rand nou, tab etc., care l-ar face cod executabil) sau e o procedura numerotata (`;1`), pe care CREATE OR ALTER n-o accepta")]
    NumeNesigur { nume: String },

    #[error("[GM-MOD-009] definitia lui {obiect} are linia `GO` (liniile {linii}); sqlcmd si SSMS taie batch-ul acolo, chiar si in interiorul unui string, deci restul s-ar executa separat. Obiectul trebuie deployat de mana")]
    GoInDefinitie { obiect: String, linii: String },

    #[error("[GM-MOD-010] directorul {cale} nu e gol; fisierele dintr-o rulare veche s-ar amesteca cu cele noi. Alege un director nou sau gol")]
    DirectorNegol { cale: String },

    /// Tot aici iese obiectul fara cod (definitie goala).
    #[error("[GM-MOD-011] {obiect} e criptat (WITH ENCRYPTION) intr-una din baze; codul nu se poate citi, deci nu se compara si nu se deployeaza")]
    ObiectCriptat { obiect: String },

    /// Apare doar dintr-un plan scris de mana.
    #[error("[GM-MOD-013] {obiect} apare de doua ori in planul pentru {baza}; ar fi scris de doua ori, iar revenirea ar avea doua DROP-uri pentru el. Scoate pasul repetat din plan")]
    ObiectRepetat { obiect: String, baza: String },

    /// Tipic dupa `sp_rename` sau `ALTER SCHEMA TRANSFER`: `definition` pastreaza
    /// numele vechi (F-D4).
    #[error("[GM-MOD-014] definitia lui {obiect} creeaza {gasit}, nu {obiect}; scriptul ar face alt obiect decat cel din plan, iar revenirea ar sterge unul pe care deploy-ul nu l-a creat. Scrie numele intreg, `[schema].[nume]`, in textul final")]
    NumeDinDefinitie { obiect: String, gasit: String },

    #[error("[GM-MOD-015] codul de deploy al lui {obiect} nu incepe cu `CREATE {asteptat}` (gasit: {gasit}); s-ar executa ca SQL oarecare dupa `USE`, nu ar crea obiectul. Corecteaza textul final sau sterge-l (Reset)")]
    CodFaraCreate {
        obiect: String,
        asteptat: String,
        gasit: String,
    },

    #[error("[GM-MOD-016] textul final al lui {obiect} e gol; ar sterge codul obiectului. Sterge textul final (Reset) daca vrei codul din martor (Before)")]
    TextFinalGol { obiect: String },

    #[error("[GM-MOD-017] {obiect} e {martor} in martor (Before) si {modificata} in {baza}; `CREATE OR ALTER` nu poate schimba tipul unui obiect, deci scriptul ar cadea. Obiectul se deployeaza de mana (DROP, apoi CREATE)")]
    TipSchimbat {
        obiect: String,
        baza: String,
        martor: String,
        modificata: String,
    },

    /// Cazurile: omis apoi schimbat, text final facut pe alta versiune, omis
    /// dupa plan (`Editari::cazute`).
    #[error("[GM-MOD-018] o decizie salvata nu mai e valabila, deci deploy-ul nu se scrie: {lista}. Obiectul s-a schimbat de cand ai decis (sau l-ai omis dupa plan): revizuieste-l in editor (omite din nou sau scoate omiterea; refa textul final sau Reset) si apoi deploy")]
    DecizieCazuta { lista: String },

    /// K-DEPLOY-3: `sqlcmd` si SSMS nu taie pe `GO` in comentariu, deci restul
    /// scriptului (garzile, obiectele de dupa) ar ajunge in comentariu.
    #[error("[GM-MOD-019] codul lui {obiect} are un comentariu `/*` care nu se inchide (linia {linie}); in script ar inghiti tot ce urmeaza: GO-ul obiectului, garda care opreste la eroare si obiectele de dupa. Inchide comentariul cu `*/` in textul final")]
    ComentariuNeinchis { obiect: String, linie: usize },

    /// K-DEPLOY-4: `sqlcmd -b` executa liniile de comanda si inlocuieste
    /// `$(X)` oriunde, si in siruri.
    #[error("[GM-MOD-020] codul lui {obiect} are o comanda sau o variabila sqlcmd (liniile {linii}): `:r`, `:!!`, `!!`, `EXIT`, `QUIT` la inceput de linie, sau `$(` oriunde. sqlcmd ar executa comanda pe masina care ruleaza scriptul, iar variabila ar fi inlocuita si in siruri. Rescrie linia (un sir `'$' + '('` in loc de `'$('`) sau deployeaza obiectul de mana")]
    ComandaSqlcmd { obiect: String, linii: String },

    /// Garda vede si tinta, si referinta; `schimbari` numeste fiecare obiect
    /// aparut, disparut sau modificat.
    #[error("[GM-MOD-012] baza s-a schimbat de la comparare, deci deploy-ul nu se scrie: {schimbari}. Compara din nou si revizuieste ce s-a schimbat")]
    BazaAtinsa { schimbari: String },

    /// K-DEPLOY-11: `deploy --plan` cere amprenta aratata de `gmotion plan`,
    /// ca planul sa fie cel aprobat. `data`: `None` daca n-a fost data. Amprenta
    /// planului de acum nu se spune: copiata din mesaj, ar ocoli aprobarea.
    #[error("[GM-MOD-021] {}", match data {
        None => "deploy --plan cere --amprenta, cea aratata de `gmotion plan` cand s-a facut planul".to_string(),
        Some(d) => format!("planul nu mai e cel aprobat (amprenta {d}): fisierul s-a schimbat dupa aprobare. Fa planul din nou si aproba-l"),
    })]
    AmprentaPlan { data: Option<String> },
}

impl Eroare {
    /// Mesajul in limba data, cu codul in fata ca in `Display`. Romana e
    /// chiar `Display` (jurnalul si `cli` raman pe ea); engleza e pentru
    /// fereastra, care altfel arata randurile cu problema din Deploy in
    /// romana si cu interfata in engleza (K-UI-11). GM-MOD-006 / 007 poarta
    /// mesajul altui crate, lasat cum a venit.
    pub fn mesaj_in(&self, l: gmotion_core::Limba) -> String {
        if l == gmotion_core::Limba::Romana {
            return self.to_string();
        }
        let text = match self {
            Eroare::NicioComparare => "no comparison has been run".to_string(),
            Eroare::NimicDeDeployat => "nothing to deploy. The marked objects exist only in the After databases, so there is no code to bring from Before".to_string(),
            Eroare::ScriereDeploy { cale, detaliu } => format!("cannot write to {cale}: {detaliu}"),
            Eroare::RandNecunoscut(id) => format!("the object with id {id} is not in the results"),
            Eroare::Export { cale, detaliu } => format!("cannot export to {cale}: {detaliu}"),
            Eroare::Platforma(m) | Eroare::Date(m) => m.clone(),
            Eroare::NumeNesigur { nume } => format!("the name {nume:?} cannot be written into a deploy script: it is empty, contains control characters (new line, tab etc., which would make it executable code) or is a numbered procedure (`;1`), which CREATE OR ALTER does not accept"),
            Eroare::GoInDefinitie { obiect, linii } => format!("the definition of {obiect} has a `GO` line (lines {linii}); sqlcmd and SSMS cut the batch there, even inside a string, so the rest would run separately. The object has to be deployed by hand"),
            Eroare::DirectorNegol { cale } => format!("the folder {cale} is not empty; files from an old run would mix with the new ones. Choose a new or empty folder"),
            Eroare::ObiectCriptat { obiect } => format!("{obiect} is encrypted (WITH ENCRYPTION) in one of the databases; its code cannot be read, so it is neither compared nor deployed"),
            Eroare::ObiectRepetat { obiect, baza } => format!("{obiect} appears twice in the plan for {baza}; it would be written twice, and the rollback would have two DROPs for it. Remove the repeated step from the plan"),
            Eroare::NumeDinDefinitie { obiect, gasit } => format!("the definition of {obiect} creates {gasit}, not {obiect}; the script would make a different object than the one in the plan, and the rollback would drop one the deploy did not create. Write the full name, `[schema].[name]`, in the final text"),
            Eroare::CodFaraCreate { obiect, asteptat, gasit } => format!("the deploy code of {obiect} does not start with `CREATE {asteptat}` (found: {gasit}); it would run as plain SQL after `USE` and would not create the object. Fix the final text or clear it (Reset)"),
            Eroare::TextFinalGol { obiect } => format!("the final text of {obiect} is empty; it would delete the code of the object. Clear the final text (Reset) if you want the code from Before"),
            Eroare::TipSchimbat { obiect, baza, martor, modificata } => format!("{obiect} is {martor} in Before and {modificata} in {baza}; `CREATE OR ALTER` cannot change the type of an object, so the script would fail. The object is deployed by hand (DROP, then CREATE)"),
            Eroare::DecizieCazuta { lista } => format!("a saved decision is no longer valid, so the deploy is not written: {lista}. The object changed since you decided (or you skipped it after the plan): review it in the editor (skip it again or undo the skip; redo the final text or Reset) and then deploy"),
            Eroare::ComentariuNeinchis { obiect, linie } => format!("the code of {obiect} has a `/*` comment that is never closed (line {linie}); in the script it would swallow everything after it: the GO of the object, the guard that stops on error and the objects that follow. Close the comment with `*/` in the final text"),
            Eroare::ComandaSqlcmd { obiect, linii } => format!("the code of {obiect} has an sqlcmd command or variable (lines {linii}): `:r`, `:!!`, `!!`, `EXIT`, `QUIT` at the start of a line, or `$(` anywhere. sqlcmd would run the command on the machine running the script, and the variable would be replaced inside strings too. Rewrite the line (a string `'$' + '('` instead of `'$('`) or deploy the object by hand"),
            Eroare::BazaAtinsa { schimbari } => format!("the database changed since the comparison, so the deploy is not written: {schimbari}. Compare again and review what changed"),
            Eroare::AmprentaPlan { data: None } => "deploy --plan needs --amprenta, the one shown by `gmotion plan` when the plan was made".to_string(),
            Eroare::AmprentaPlan { data: Some(d) } => format!("the plan is no longer the approved one (fingerprint {d}): the file changed after approval. Make the plan again and approve it"),
        };
        format!("[{}] {text}", self.cod())
    }

    pub fn cod(&self) -> &'static str {
        match self {
            Eroare::NicioComparare => "GM-MOD-001",
            Eroare::NimicDeDeployat => "GM-MOD-002",
            Eroare::ScriereDeploy { .. } => "GM-MOD-003",
            Eroare::RandNecunoscut(_) => "GM-MOD-004",
            Eroare::Export { .. } => "GM-MOD-005",
            Eroare::Platforma(_) => "GM-MOD-006",
            Eroare::Date(_) => "GM-MOD-007",
            Eroare::NumeNesigur { .. } => "GM-MOD-008",
            Eroare::GoInDefinitie { .. } => "GM-MOD-009",
            Eroare::DirectorNegol { .. } => "GM-MOD-010",
            Eroare::ObiectCriptat { .. } => "GM-MOD-011",
            Eroare::BazaAtinsa { .. } => "GM-MOD-012",
            Eroare::ObiectRepetat { .. } => "GM-MOD-013",
            Eroare::NumeDinDefinitie { .. } => "GM-MOD-014",
            Eroare::CodFaraCreate { .. } => "GM-MOD-015",
            Eroare::TextFinalGol { .. } => "GM-MOD-016",
            Eroare::TipSchimbat { .. } => "GM-MOD-017",
            Eroare::DecizieCazuta { .. } => "GM-MOD-018",
            Eroare::ComentariuNeinchis { .. } => "GM-MOD-019",
            Eroare::ComandaSqlcmd { .. } => "GM-MOD-020",
            Eroare::AmprentaPlan { .. } => "GM-MOD-021",
        }
    }
}

impl From<gmotion_db::Eroare> for Eroare {
    fn from(e: gmotion_db::Eroare) -> Self {
        // Codul original se pastreaza in text, ca sa nu se pierda informatia
        // la traversarea granitei.
        Eroare::Date(e.to_string())
    }
}

impl From<gmotion_platforma::Eroare> for Eroare {
    fn from(e: gmotion_platforma::Eroare) -> Self {
        Eroare::Platforma(e.to_string())
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    /// O eroare din fiecare varianta.
    fn toate() -> Vec<Eroare> {
        vec![
            Eroare::NicioComparare,
            Eroare::NimicDeDeployat,
            Eroare::ScriereDeploy {
                cale: "c".into(),
                detaliu: "d".into(),
            },
            Eroare::RandNecunoscut(1),
            Eroare::Export {
                cale: "c".into(),
                detaliu: "d".into(),
            },
            Eroare::Platforma("p".into()),
            Eroare::Date("d".into()),
            Eroare::NumeNesigur { nume: "n".into() },
            Eroare::GoInDefinitie {
                obiect: "o".into(),
                linii: "1".into(),
            },
            Eroare::DirectorNegol { cale: "c".into() },
            Eroare::ObiectCriptat { obiect: "o".into() },
            Eroare::BazaAtinsa {
                schimbari: "s".into(),
            },
            Eroare::ObiectRepetat {
                obiect: "o".into(),
                baza: "b".into(),
            },
            Eroare::NumeDinDefinitie {
                obiect: "o".into(),
                gasit: "g".into(),
            },
            Eroare::CodFaraCreate {
                obiect: "o".into(),
                asteptat: "PROCEDURE".into(),
                gasit: "g".into(),
            },
            Eroare::TextFinalGol { obiect: "o".into() },
            Eroare::TipSchimbat {
                obiect: "o".into(),
                martor: "P".into(),
                modificata: "V".into(),
                baza: "b".into(),
            },
            Eroare::DecizieCazuta { lista: "l".into() },
            Eroare::ComentariuNeinchis {
                obiect: "o".into(),
                linie: 1,
            },
            Eroare::ComandaSqlcmd {
                obiect: "o".into(),
                linii: "1".into(),
            },
            Eroare::AmprentaPlan {
                data: Some("a".into()),
            },
        ]
    }

    /// In fereastra, mesajul e in limba ei: in engleza, fiecare rand cu
    /// problema din Deploy era in romana (K-UI-11, auditul Kamikaze
    /// 2026-12-14). Codul ramane primul, in ambele limbi; romana e chiar
    /// `Display`, ca in jurnal si in `cli`.
    #[test]
    fn mesajul_se_da_in_ambele_limbi_cu_acelasi_cod() {
        use gmotion_core::Limba;
        for e in toate() {
            assert_eq!(e.mesaj_in(Limba::Romana), e.to_string());
            let en = e.mesaj_in(Limba::Engleza);
            assert!(en.starts_with(&format!("[{}] ", e.cod())), "{en}");
            // GM-MOD-006 / 007 poarta mesajul altui crate, asa cum a venit
            if !matches!(e, Eroare::Platforma(_) | Eroare::Date(_)) {
                assert_ne!(en, e.to_string(), "{} netradus", e.cod());
            }
            for cuvant in [" nu ", " si ", " baza", "obiectul", "codul", "textul"] {
                assert!(!en.contains(cuvant), "{}: „{cuvant}\" in {en}", e.cod());
            }
        }
    }

    #[test]
    fn coduri_unice_si_prezente_in_mesaj() {
        // Lista e scrisa de mana, deci se poate uita o varianta — si s-a
        // uitat: pana la auditul 2026-11-23 avea 12 din 18, fara chiar
        // ultimele adaugate. `match`-ul de mai jos e exhaustiv, deci
        // compilatorul cade daca apare o varianta noua si nu e pusa aici.
        fn exemplu(e: &Eroare) -> Eroare {
            match e {
                Eroare::NicioComparare => Eroare::NicioComparare,
                Eroare::NimicDeDeployat => Eroare::NimicDeDeployat,
                Eroare::ScriereDeploy { .. } => Eroare::ScriereDeploy {
                    cale: "c".into(),
                    detaliu: "d".into(),
                },
                Eroare::RandNecunoscut(_) => Eroare::RandNecunoscut(1),
                Eroare::Export { .. } => Eroare::Export {
                    cale: "c".into(),
                    detaliu: "d".into(),
                },
                Eroare::Platforma(_) => Eroare::Platforma("p".into()),
                Eroare::Date(_) => Eroare::Date("d".into()),
                Eroare::NumeNesigur { .. } => Eroare::NumeNesigur { nume: "n".into() },
                Eroare::GoInDefinitie { .. } => Eroare::GoInDefinitie {
                    obiect: "o".into(),
                    linii: "1".into(),
                },
                Eroare::DirectorNegol { .. } => Eroare::DirectorNegol { cale: "c".into() },
                Eroare::ObiectCriptat { .. } => Eroare::ObiectCriptat { obiect: "o".into() },
                Eroare::BazaAtinsa { .. } => Eroare::BazaAtinsa {
                    schimbari: "s".into(),
                },
                Eroare::ObiectRepetat { .. } => Eroare::ObiectRepetat {
                    obiect: "o".into(),
                    baza: "b".into(),
                },
                Eroare::NumeDinDefinitie { .. } => Eroare::NumeDinDefinitie {
                    obiect: "o".into(),
                    gasit: "g".into(),
                },
                Eroare::CodFaraCreate { .. } => Eroare::CodFaraCreate {
                    obiect: "o".into(),
                    asteptat: "PROCEDURE".into(),
                    gasit: "g".into(),
                },
                Eroare::TextFinalGol { .. } => Eroare::TextFinalGol { obiect: "o".into() },
                Eroare::TipSchimbat { .. } => Eroare::TipSchimbat {
                    obiect: "o".into(),
                    martor: "P".into(),
                    modificata: "V".into(),
                    baza: "b".into(),
                },
                Eroare::DecizieCazuta { .. } => Eroare::DecizieCazuta { lista: "l".into() },
                Eroare::ComentariuNeinchis { .. } => Eroare::ComentariuNeinchis {
                    obiect: "o".into(),
                    linie: 1,
                },
                Eroare::ComandaSqlcmd { .. } => Eroare::ComandaSqlcmd {
                    obiect: "o".into(),
                    linii: "1".into(),
                },
                Eroare::AmprentaPlan { .. } => Eroare::AmprentaPlan { data: None },
            }
        }
        let toate = toate();
        // fiecare varianta din lista se regaseste in `exemplu`: daca enum-ul
        // creste, compilatorul cere si acolo o ramura noua
        for e in &toate {
            assert_eq!(exemplu(e).cod(), e.cod());
        }
        let mut c: Vec<&str> = toate.iter().map(|e| e.cod()).collect();
        c.sort_unstable();
        let n = c.len();
        c.dedup();
        assert_eq!(c.len(), n);
        for e in &toate {
            assert!(e.to_string().contains(e.cod()));
        }
    }

    #[test]
    fn codul_original_nu_se_pierde_la_traversare() {
        let db = gmotion_db::Eroare::BazaLipsa {
            server: "s".into(),
            baza: "b".into(),
        };
        let m: Eroare = db.into();
        assert_eq!(m.cod(), "GM-MOD-007");
        assert!(m.to_string().contains("GM-DB-005"), "codul original: {m}");
    }
}
