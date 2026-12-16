//! Modulul 1: compara obiectele SQL ale mai multor baze fata de o referinta si
//! genereaza scripturi de deploy.
//!
//! Acelasi lucru pe care-l face GMotion v3.4, dar ca **biblioteca**: toata
//! orchestrarea e aici, fara nicio interfata. Interfata (si linia de comanda)
//! doar cheama.
//!
//! Modulele, fiecare cu categoria lui de bug:
//!
//! - [`analiza_script`] — ce ar face un script de deploy pe o baza. Se
//!   strica spunand „identic" despre un obiect pe care scriptul il schimba;
//! - [`comparare`] — clasificarea obiectelor. Se strica punand un obiect in
//!   categoria gresita;
//! - [`diferente`] — diff-ul unui obiect, la cerere;
//! - [`deploy`] — generatorul de scripturi. Cea mai scumpa greseala posibila,
//!   fiindca se vede dupa ce a rulat pe o baza;
//! - [`plan`] — ce intra in deploy, cu amprentele de la comparare, si garda
//!   „baza n-a mai fost atinsa". Se strica spunand „neatins" despre un obiect
//!   schimbat intre timp;
//! - [`editare`] — textul final (Aplica, Reset, scris de mana). Se strica
//!   deployand alt text decat cel vazut;
//! - [`export`] — CSV pentru Excel;
//! - [`impact`] — impactul estimat al deploy-ului unui obiect. Se strica
//!   spunand „Scazut" despre un obiect folosit peste tot;
//! - [`eroare`] — coduri `GM-MOD-*`.
//!
//! Contractul complet e in `CRATE.md`.

pub mod analiza_script;
pub mod comparare;
pub mod deploy;
pub mod diferente;
pub mod editare;
pub mod eroare;
pub mod export;
pub mod impact;
mod modul;
pub mod plan;
pub mod revizuire;

pub use analiza_script::{analizeaza_script, AnalizaScript, RandScript, StareScript};
pub use comparare::{
    compara, compara_cu_oprire, compara_perechi, compara_texte, diferente_ascunse, obiect_din_cod,
    pregateste, setari_diferite, Baza, Categorie, Comparare, Numaratoare, PerecheTexte, Progres,
    Rand, TexteComparate, NUME_TEXT_LIPIT,
};
pub use deploy::{
    aplica_alter, verifica_text_final, DeDeployat, ModImpartire, PasRevenire, Raport,
};
pub use diferente::{
    detalii_obiect, diferente_obiect, plasari_obiect, Bucata, Detalii, Diferenta, Fel, Marcaj,
    Plasare,
};
pub use editare::{Editari, TextFinal};
pub use eroare::{Eroare, Rezultat};
pub use export::{scrie_csv, Stare};
pub use impact::{Dependente, Impact, Nivel};
pub use modul::ModulDiffObiecte;
pub use plan::{amprenta_exacta, FelSchimbare, Parte, Pas, Plan, Schimbare};
pub use revizuire::{Amprenta, Revizuire};

/// Identificatorul modulului. Devine prefix de ruta si nume de director pentru
/// sesiuni, deci e un singur loc de adevar.
pub const NUME: &str = "diff-obiecte";
