//! Ce e comun tuturor uneltelor din GMotion.
//!
//! Regula de impartire: ce foloseste mai mult de un modul sta aici; ce e
//! specific unei unelte sta in crate-ul uneltei. Niciun modul nu depinde de alt
//! modul — daca are nevoie de ceva din altul, acel ceva apartine platformei.
//!
//! Modulele, fiecare cu categoria lui de bug:
//!
//! - [`eroare`] — coduri stabile `GM-PLAT-*`;
//! - [`cai`] — unde stau datele pe disc;
//! - [`protejare`] — DPAPI pe Windows, marcaj clar in dezvoltare;
//! - [`retea`] — daca un port TCP raspunde (verificarile de upgrade);
//! - [`sesiune`] — progres salvat, cu spatiu de nume per modul;
//! - [`configurare`] — ce se schimba fara recompilare;
//! - [`csv`] — campurile CSV pentru Excel, comune exporturilor;
//! - [`jurnal`] — tinte per crate, plus tampon in memorie;
//! - [`modul`] — contractul de modul, registrul si rutarea;
//! - [`actualizare`] — versiunea publicata, descarcarea si inlocuirea exe-ului.
//!
//! Contractul complet e in `CRATE.md`.

pub mod actualizare;
pub mod cai;
pub mod configurare;
pub mod csv;
pub mod eroare;
pub mod jurnal;
pub mod modul;
pub mod protejare;
pub mod retea;
pub mod semnatura;
pub mod sesiune;
pub mod timp;

pub use configurare::Configurare;
pub use eroare::{valideaza_identificator, Eroare, Rezultat};
pub use modul::{CerinteBaze, Ecran, Modul, Registru, Ruta, METODE_PLATFORMA};
pub use sesiune::{
    server_normalizat, slug, slug_sesiune, LacatSesiune, Sesiune, Sesiuni, VERSIUNE_SESIUNE,
};
