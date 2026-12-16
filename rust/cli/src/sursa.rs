//! De unde vin obiectele: de pe un server sau din un instantaneu.
//!
//! **Se strica astfel:** o comanda merge pe server dar nu pe instantaneu (sau
//! invers), si atunci se pierde exact proprietatea pentru care exista
//! `SursaObiecte` — ca tot ce face aplicatia sa poata fi reluat offline.
//!
//! De-aia construirea sursei e intr-un singur loc, si fiecare comanda care are
//! nevoie de obiecte o foloseste. Daca apare o comanda care accepta doar
//! server, asta e bug-ul.

use gmotion_db::{Autentificare, Certificat, SursaFixture, SursaObiecte, SursaSqlServer, Tinta};

use crate::acreditari::ArgumenteAuth;

#[derive(Debug, Clone, clap::Args)]
pub struct ArgumenteSursa {
    /// Serverul SQL: `SRV01`, `SRV01\SQLEXPRESS` sau `srv.domeniu.local`.
    #[arg(long, value_name = "SERVER", conflicts_with = "sursa")]
    pub server: Option<String>,

    /// Port, daca nu e cel implicit.
    ///
    /// Nu `conflicts_with = "sursa"`: refuzul il face `deschide`, cu
    /// `GM-CLI-001` si un mesaj care spune de ce. Mesajul lui clap („cannot
    /// be used with") n-are cod stabil.
    /// Portul 0 nu e un port: se refuza la citirea argumentelor (K-CLI-13).
    #[arg(long, requires = "server", value_parser = clap::value_parser!(u16).range(1..))]
    pub port: Option<u16>,

    /// Verificarea certificatului serverului: `nevalidat` (implicit, ca in
    /// v3.4: criptat, dar oricine se pune la mijloc poate citi parola),
    /// `sistem` (depozitul de certificate al sistemului), sau calea unei
    /// autoritati de certificare (`.pem`/`.crt`).
    #[arg(
        long,
        value_name = "MOD",
        requires = "server",
        default_value = "nevalidat"
    )]
    pub certificat: String,

    /// Citeste dintr-un instantaneu in loc de pe un server. Asa se reia un bug
    /// de pe o baza reala, pe orice masina.
    #[arg(long, value_name = "CALE")]
    pub sursa: Option<std::path::PathBuf>,

    #[command(flatten)]
    pub auth: ArgumenteAuth,
}

impl ArgumenteSursa {
    /// Ce se scrie in campul `server` al unui instantaneu: numele dat, cu
    /// portul in forma `SRV,PORT` daca a fost dat. **Nu** `descriere()` — aceea
    /// e pentru jurnal si a dus o data informatii despre parola intr-un
    /// fisier commitat.
    pub fn eticheta_server(&self) -> Option<String> {
        self.server.as_ref().map(|s| match self.port {
            Some(p) => format!("{s},{p}"),
            None => s.clone(),
        })
    }

    /// Cine e sursa, pentru **cheia sesiunii**: deschide sursa si o intreaba.
    ///
    /// Nu se ghiceste din argumente: pentru un instantaneu identitatea e
    /// serverul declarat **in fisier**, nu calea lui. Acelasi lucru la
    /// scriere si la citire, altfel progresul s-ar salva sub o cheie si s-ar
    /// cauta sub alta (F-B4).
    pub fn identitate(&self) -> Result<String, String> {
        Ok(self.deschide()?.identitate())
    }

    pub fn deschide(&self) -> Result<Box<dyn SursaObiecte>, String> {
        match (&self.sursa, &self.server) {
            (Some(cale), _) => {
                // argumentele de server n-au sens pe un instantaneu: erau
                // acceptate si ignorate tacut (auditul 2026-11-23)
                let in_plus: Vec<&str> = [
                    (self.port.is_some(), "--port"),
                    (self.certificat != "nevalidat", "--certificat"),
                    (self.auth.utilizator.is_some(), "--utilizator"),
                    (self.auth.parola_fisier.is_some(), "--parola-fisier"),
                    (self.auth.parola_stdin, "--parola-stdin"),
                ]
                .into_iter()
                .filter_map(|(da, nume)| da.then_some(nume))
                .collect();
                if !in_plus.is_empty() {
                    return Err(format!(
                        "[GM-CLI-001] {} merg doar cu --server, nu cu --sursa (instantaneu)",
                        in_plus.join(", ")
                    ));
                }
                let s = SursaFixture::din_fisier(cale).map_err(|e| e.to_string())?;
                tracing::info!(target: "gmotion::cli", sursa = %s.descriere(), "citesc din instantaneu");
                Ok(Box::new(s))
            }
            (None, Some(_)) => {
                let s = self.deschide_server()?;
                tracing::info!(target: "gmotion::cli", sursa = %s.descriere(), "citesc de pe server");
                Ok(Box::new(s))
            }
            (None, None) => {
                Err("[GM-CLI-001] da ori --server <SERVER>, ori --sursa <instantaneu.json>".into())
            }
        }
    }

    /// Doar serverul, pentru ce n-are sens pe un instantaneu: testul de
    /// conexiune (`gmotion testeaza`, ca butonul din fereastra).
    pub fn deschide_server(&self) -> Result<SursaSqlServer, String> {
        let Some(server) = &self.server else {
            return Err(
                "[GM-CLI-001] comanda cere --server <SERVER>: un instantaneu n-are conexiune de testat".into(),
            );
        };
        let auth: Autentificare = self.auth.rezolva()?;
        Ok(SursaSqlServer::nou(
            Tinta {
                server: server.clone(),
                port: self.port,
                certificat: certificat(&self.certificat),
            },
            auth,
        )
        .map_err(|e| e.to_string())?
        .cu_timeout_conectare(std::time::Duration::from_secs(timeout_conectare_s())))
    }
}

/// `timeout_conectare_s` din configurare (F-B5). O configurare care nu se
/// citeste nu opreste comanda: se spune in jurnal si ramane implicitul.
fn timeout_conectare_s() -> u64 {
    match gmotion_platforma::cai::cale_configurare()
        .and_then(gmotion_platforma::Configurare::citeste)
    {
        Ok(c) => c.timeout_conectare_s,
        Err(e) => {
            tracing::warn!(target: "gmotion::cli", eroare = %e, "configurarea nu se citeste; timeout de conectare implicit");
            gmotion_platforma::Configurare::default().timeout_conectare_s
        }
    }
}

fn certificat(mod_: &str) -> Certificat {
    match mod_ {
        "nevalidat" => Certificat::Nevalidat,
        "sistem" => Certificat::Sistem,
        cale => Certificat::Autoritate(cale.into()),
    }
}

/// Imparte o lista data pe linia de comanda: `A,B,C`.
///
/// Spatiile se taie si elementele goale se arunca, fiindca `--baze "A, B,"` e
/// ce scrie un om.
/// Fara dubluri, in ordinea data: `--baze A,A` compara A de doua ori, dubla
/// numaratorile si scria fiecare bloc de doua ori in deploy. Gasit la audit.
pub fn lista(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in s.split(',').map(str::trim).filter(|x| !x.is_empty()) {
        if !out.iter().any(|y| y == x) {
            out.push(x.to_string());
        }
    }
    out
}

#[cfg(test)]
mod teste {
    use super::*;

    /// `unwrap_err()` ar cere `Debug` pe `Box<dyn SursaObiecte>`, care nu-l are
    /// si nici nu trebuie sa-l aiba: ar insemna o reprezentare a unui tip care
    /// tine acreditari.
    fn eroarea(a: &ArgumenteSursa) -> String {
        match a.deschide() {
            Err(e) => e,
            Ok(_) => panic!("ar fi trebuit sa esueze"),
        }
    }

    #[test]
    fn lista_tolereaza_spatii_si_virgule_in_plus() {
        assert_eq!(lista("A,B"), ["A", "B"]);
        assert_eq!(lista("A, B , C"), ["A", "B", "C"]);
        assert_eq!(lista("A,,B,"), ["A", "B"]);
        assert_eq!(lista(""), Vec::<String>::new());
        assert_eq!(lista("  "), Vec::<String>::new());
        assert_eq!(lista("A,B,A, B"), ["A", "B"]);
    }

    #[test]
    fn eticheta_de_server_nu_are_nimic_despre_autentificare() {
        let mut a = ArgumenteSursa {
            server: Some(r"TS2409\MIHAIG".into()),
            port: None,
            certificat: "nevalidat".into(),
            sursa: None,
            auth: ArgumenteAuth {
                utilizator: Some("sa".into()),
                parola_fisier: None,
                parola_stdin: false,
                rezolvata: Default::default(),
            },
        };
        assert_eq!(a.eticheta_server().as_deref(), Some(r"TS2409\MIHAIG"));
        a.port = Some(1500);
        assert_eq!(a.eticheta_server().as_deref(), Some(r"TS2409\MIHAIG,1500"));
        a.server = None;
        assert_eq!(a.eticheta_server(), None);
    }

    #[test]
    fn fara_server_si_fara_sursa_e_eroare_explicata() {
        let a = ArgumenteSursa {
            server: None,
            port: None,
            certificat: "nevalidat".into(),
            sursa: None,
            auth: ArgumenteAuth {
                utilizator: None,
                parola_fisier: None,
                parola_stdin: false,
                rezolvata: Default::default(),
            },
        };
        let e = eroarea(&a);
        assert!(e.contains("--server"), "{e}");
        assert!(e.contains("--sursa"), "{e}");
    }

    #[test]
    fn instantaneu_inexistent_da_codul_de_la_db() {
        let a = ArgumenteSursa {
            server: None,
            port: None,
            certificat: "nevalidat".into(),
            sursa: Some(std::path::PathBuf::from("/nu/exista.json")),
            auth: ArgumenteAuth {
                utilizator: None,
                parola_fisier: None,
                parola_stdin: false,
                rezolvata: Default::default(),
            },
        };
        let e = eroarea(&a);
        assert!(e.contains("GM-DB-007"), "codul nu trebuie pierdut: {e}");
    }
}
