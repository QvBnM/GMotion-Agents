//! Aplicatia cu interfata: leaga ecranele din `gmotion-fereastra` de motor.
//!
//! **Se strica astfel:** o comanda face altceva decat se vede pe ecran (bifa
//! pusa in editor nu ajunge in lista, obiectul deschis nu mai e cel selectat).
//! De-aia starea si rutarea stau in `rutare`, fara Slint, si se testeaza acolo;
//! binarul doar deseneaza si trimite comenzi.

pub mod actualizare;
pub mod cadre;
pub mod deploy;
pub mod diagnostic;
pub mod fir;
pub mod marca_bara;
pub mod memorie;
pub mod meniu;
pub mod monitor;
pub mod offline;
pub mod pornire;
pub mod rutare;
pub mod stare;

pub use monitor::{geometrie_trasa, pe_desktop, TragereMargine};
pub use rutare::{Aplicatie, Comanda, Ecran};
