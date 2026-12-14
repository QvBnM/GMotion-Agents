//! Jurnalul de diagnostic: sughiturile interfetei (bucla ferestrei oprita si
//! apoi revenita), conflictele de imprumut, discrepantele de ecran si un
//! rezumat pe minut. Mereu pornit, fara `--fps` (Mihai, 2026-12-11: „a
//! sughitat undeva si dupa a revenit", iar jurnalul nu spunea nimic).
//!
//! **Se strica astfel:** un sughit se raporteaza de zeci de ori (o linie pe
//! bataie in loc de una pe episod), un somn al laptopului pare un blocaj de
//! o ora, cauza scrisa e a altui moment decat oprirea, sau rezumatul tace
//! tocmai cand s-a intamplat ceva. De-aia calculul e aici, pur, pe durate
//! date din afara; `main.rs` doar ii da momentele si scrie ce primeste.
//!
//! La depanare, in jurnalul sesiunii: intai `gmotion::diagnostic` (`sughit`,
//! `rezumat`), apoi `redesenare lenta` / `comanda lenta` din jurul momentului.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::cadre::RaportCadre;

/// De la cat intarziere a bataii se socoteste oprire: trei cadre la 60/s.
pub const PRAG_SUGHIT: Duration = Duration::from_millis(50);
/// Fara nicio oprire atata timp, episodul s-a incheiat: interfata a revenit.
pub const LINISTE: Duration = Duration::from_secs(1);
/// O bucla oprita mai mult de atat n-a fost blocata, a dormit (somn,
/// hibernare, ecran blocat): nu e sughit.
pub const PRAG_SOMN: Duration = Duration::from_secs(60);
/// Cat de des se scrie rezumatul (doar daca s-a intamplat ceva).
pub const PERIOADA_REZUMAT: Duration = Duration::from_secs(60);

/// Ce se numara, de oriunde (si de pe alte fire), pana la rezumat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contor {
    /// O redesenare ceruta din alta redesenare, sarita.
    ImprumutRedesenare,
    /// Previzualizarea la hover sarita: starea era imprumutata.
    ImprumutHover,
    /// Reasezarea la latimea de wrap sarita: starea era imprumutata.
    ImprumutWrap,
    /// Ecranul aratat nu era cel cerut de stare (redesenare pierduta).
    DiscrepantaEcran,
    /// Redesenare peste 100 ms.
    RedesenareLenta,
    /// Comanda (cu redesenarea ei) peste 200 ms.
    ComandaLenta,
    /// Lucrare din fundal peste [`PRAG_LUCRARE`].
    LucrareLunga,
}

/// Lucrarile din fundal mai lungi de atat se scriu la `info`.
pub const PRAG_LUCRARE: Duration = Duration::from_secs(2);

const CATE: usize = 7;
const NUME: [&str; CATE] = [
    "imprumut_redesenare",
    "imprumut_hover",
    "imprumut_wrap",
    "discrepante_ecran",
    "redesenari_lente",
    "comenzi_lente",
    "lucrari_lungi",
];

/// Contoarele procesului; `CONTOARE` e cel folosit de aplicatie.
#[derive(Debug, Default)]
pub struct Contoare([AtomicU32; CATE]);

/// Contoarele aplicatiei. Testele isi fac propriile `Contoare`.
pub static CONTOARE: Contoare = Contoare::noi();

impl Contoare {
    pub const fn noi() -> Self {
        Contoare([const { AtomicU32::new(0) }; CATE])
    }

    pub fn numara(&self, c: Contor) {
        self.0[c as usize].fetch_add(1, Ordering::Relaxed);
    }

    /// Valorile de pana acum, si le pune pe zero.
    pub fn ia_si_goleste(&self) -> [u32; CATE] {
        std::array::from_fn(|i| self.0[i].swap(0, Ordering::Relaxed))
    }
}

/// Numara `c` in contoarele aplicatiei.
pub fn numara(c: Contor) {
    CONTOARE.numara(c);
}

/// Un episod incheiat: interfata s-a oprit (o data sau de mai multe ori,
/// la mai putin de [`LINISTE`] una de alta) si si-a revenit.
#[derive(Debug, Clone, PartialEq)]
pub struct Sughit {
    /// Cand a inceput prima oprire, in ms de la pornire.
    pub la_ms: u64,
    /// De la inceputul primei opriri la sfarsitul ultimei.
    pub durata_ms: u64,
    pub opriri: u32,
    pub cea_mai_lunga_ms: u64,
    /// Suma opririlor: cat n-a raspuns interfata, de fapt.
    pub blocat_ms: u64,
    /// Ecranul si ultima actiune, in clipa celei mai lungi opriri.
    pub context: String,
    /// Ce lucru lent cunoscut a cazut in cea mai lunga oprire.
    pub cauza: Option<String>,
}

impl Sughit {
    pub fn text(&self) -> String {
        format!(
            "la={:.1}s durata_ms={} opriri={} cea_mai_lunga_ms={} blocat_ms={} {} cauza={}",
            self.la_ms as f64 / 1000.0,
            self.durata_ms,
            self.opriri,
            self.cea_mai_lunga_ms,
            self.blocat_ms,
            self.context,
            self.cauza.as_deref().unwrap_or("necunoscuta")
        )
    }
}

/// Ce are de scris `main.rs` dupa o bataie.
#[derive(Debug, Clone, PartialEq)]
pub enum Raport {
    /// O oprire tocmai s-a terminat (`debug`, ca sa se vada si in timp real).
    Oprire {
        ms: u64,
    },
    /// Episodul s-a incheiat: interfata a revenit.
    Sughit(Sughit),
    /// Bucla a stat mai mult de [`PRAG_SOMN`]: somn, nu blocaj.
    Somn {
        ms: u64,
    },
    /// Bucla a stat cat sistemul a tras fereastra (bucla lui modala, pe
    /// Windows): asteptat, nu sughit.
    Tragere {
        ms: u64,
    },
    Rezumat(Rezumat),
}

/// Ce s-a strans intr-o perioada de rezumat.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rezumat {
    pub cadre: u32,
    pub peste_prag: u32,
    /// Cel mai rau p99 al unei secunde din perioada.
    pub p99_max_ms: f64,
    pub cel_mai_lung_ms: f64,
    pub sughituri: u32,
    pub blocat_ms: u64,
    pub contoare: [u32; CATE],
}

impl Rezumat {
    fn adauga_cadre(&mut self, r: &RaportCadre) {
        self.cadre += r.cadre;
        self.peste_prag += r.peste_prag;
        self.p99_max_ms = self.p99_max_ms.max(r.p99_ms);
        self.cel_mai_lung_ms = self.cel_mai_lung_ms.max(r.cel_mai_lung_ms);
    }

    fn gol(&self) -> bool {
        self.cadre == 0 && self.sughituri == 0 && self.contoare.iter().all(|c| *c == 0)
    }

    pub fn text(&self) -> String {
        let mut t = format!(
            "cadre={} peste_16_7={} p99_max_ms={:.1} cel_mai_lung_ms={:.1} sughituri={} blocat_ms={}",
            self.cadre,
            self.peste_prag,
            self.p99_max_ms,
            self.cel_mai_lung_ms,
            self.sughituri,
            self.blocat_ms
        );
        for (n, v) in NUME.iter().zip(self.contoare) {
            t.push_str(&format!(" {n}={v}"));
        }
        t
    }
}

#[derive(Debug, Clone)]
struct Episod {
    inceput: Duration,
    sfarsit: Duration,
    opriri: u32,
    cea_mai_lunga: Duration,
    blocat: Duration,
    context: String,
    cauza: Option<String>,
}

/// Starea diagnosticului, pe firul ferestrei. Timpul e dat din afara, ca
/// durata de la pornire, deci testele nu asteapta nimic.
#[derive(Debug)]
pub struct Diagnostic {
    /// Intervalul ceasului care bate (bataia normala nu e oprire).
    interval: Duration,
    ultima_bataie: Option<Duration>,
    episod: Option<Episod>,
    /// Ultimul lucru lent cunoscut: (sfarsit, durata, text).
    cauza: Option<(Duration, Duration, String)>,
    rezumat: Rezumat,
    ultim_rezumat: Duration,
    /// Cand a dat aplicatia o tragere sistemului (`tragere_nativa`).
    tragere: Option<Duration>,
}

/// Cat dupa `tragere_nativa` se mai asteapta oprirea ei. Sistemul porneste
/// bucla lui dupa ce se goleste coada, deci nu chiar pe loc.
pub const ASTEPTARE_TRAGERE: Duration = Duration::from_secs(1);

impl Diagnostic {
    pub fn nou(interval: Duration) -> Self {
        Diagnostic {
            interval,
            ultima_bataie: None,
            episod: None,
            cauza: None,
            rezumat: Rezumat::default(),
            ultim_rezumat: Duration::ZERO,
            tragere: None,
        }
    }

    /// Aplicatia a dat la `acum` redimensionarea sau mutarea ferestrei
    /// sistemului. Pe Windows bucla noastra sta cat tine mouse-ul apasat;
    /// prima oprire care incepe dupa asta e a tragerii, nu un sughit.
    pub fn tragere_nativa(&mut self, acum: Duration) {
        self.tragere = Some(acum);
    }

    /// Un lucru lent cunoscut (redesenare, comanda) s-a terminat la `acum`
    /// si a tinut `durata`. Devine cauza opririi in care cade.
    pub fn noteaza_cauza(&mut self, acum: Duration, durata: Duration, text: String) {
        self.cauza = Some((acum, durata, text));
    }

    /// Un cadru al ferestrei (evenimentele lui plus desenarea Slint) s-a
    /// terminat la `acum` si a tinut `durata`. E cauza doar daca in el nu
    /// s-a notat ceva mai precis (o redesenare a noastra, o comanda).
    pub fn noteaza_cadru(&mut self, acum: Duration, durata: Duration) {
        let inceput = acum.saturating_sub(durata);
        if self.cauza.as_ref().is_some_and(|(la, _, _)| *la >= inceput) {
            return;
        }
        self.cauza = Some((
            acum,
            durata,
            "cadru: evenimente + desenarea Slint".to_string(),
        ));
    }

    /// Secunda de cadre incheiata de monitorul de cadre.
    pub fn cadre(&mut self, r: &RaportCadre) {
        self.rezumat.adauga_cadre(r);
    }

    /// Bataia ceasului ferestrei, la `acum`. `context` (ecranul, ultima
    /// actiune) se cere doar cand e nevoie de el.
    pub fn bataie(
        &mut self,
        acum: Duration,
        contoare: &Contoare,
        context: &dyn Fn() -> String,
    ) -> Vec<Raport> {
        let mut rapoarte = Vec::new();
        if let Some(inainte) = self.ultima_bataie.replace(acum) {
            let pas = acum.saturating_sub(inainte);
            let intarziere = pas.saturating_sub(self.interval);
            let tragere = self.tragere.take();
            let a_tras = tragere.is_some_and(|t| {
                intarziere >= PRAG_SUGHIT && acum.saturating_sub(intarziere) + self.interval >= t
            });
            if !a_tras && tragere.is_some_and(|t| acum.saturating_sub(t) < ASTEPTARE_TRAGERE) {
                self.tragere = tragere;
            }
            if a_tras {
                rapoarte.push(Raport::Tragere {
                    ms: intarziere.as_millis() as u64,
                });
            } else if pas >= PRAG_SOMN {
                // un somn rupe si episodul in curs: ce era, s-a terminat
                if let Some(s) = self.inchide_episodul() {
                    rapoarte.push(Raport::Sughit(s));
                }
                rapoarte.push(Raport::Somn {
                    ms: pas.as_millis() as u64,
                });
            } else if intarziere >= PRAG_SUGHIT {
                rapoarte.push(Raport::Oprire {
                    ms: intarziere.as_millis() as u64,
                });
                self.oprire(acum.saturating_sub(intarziere), acum, context);
            }
        }
        if self
            .episod
            .as_ref()
            .is_some_and(|e| acum.saturating_sub(e.sfarsit) >= LINISTE)
        {
            if let Some(s) = self.inchide_episodul() {
                rapoarte.push(Raport::Sughit(s));
            }
        }
        if acum.saturating_sub(self.ultim_rezumat) >= PERIOADA_REZUMAT {
            self.ultim_rezumat = acum;
            let mut r = std::mem::take(&mut self.rezumat);
            r.contoare = contoare.ia_si_goleste();
            if !r.gol() {
                rapoarte.push(Raport::Rezumat(r));
            }
        }
        rapoarte
    }

    fn oprire(&mut self, inceput: Duration, sfarsit: Duration, context: &dyn Fn() -> String) {
        let durata = sfarsit.saturating_sub(inceput);
        // cauza e a acestei opriri doar daca lucrul lent s-a terminat in ea
        // (o bataie are toleranta unui interval: lucrul poate sfarsi chiar
        // inainte ca oprirea sa fie socotita inceputa)
        let cauza = self.cauza.as_ref().and_then(|(la, d, t)| {
            let in_oprire = *la + self.interval >= inceput && *la <= sfarsit;
            in_oprire.then(|| format!("{t} ({} ms)", d.as_millis()))
        });
        let e = self.episod.get_or_insert_with(|| Episod {
            inceput,
            sfarsit,
            opriri: 0,
            cea_mai_lunga: Duration::ZERO,
            blocat: Duration::ZERO,
            context: String::new(),
            cauza: None,
        });
        e.sfarsit = sfarsit;
        e.opriri += 1;
        e.blocat += durata;
        if durata > e.cea_mai_lunga {
            e.cea_mai_lunga = durata;
            e.context = context();
            e.cauza = cauza;
        }
    }

    fn inchide_episodul(&mut self) -> Option<Sughit> {
        let e = self.episod.take()?;
        let s = Sughit {
            la_ms: e.inceput.as_millis() as u64,
            durata_ms: e.sfarsit.saturating_sub(e.inceput).as_millis() as u64,
            opriri: e.opriri,
            cea_mai_lunga_ms: e.cea_mai_lunga.as_millis() as u64,
            blocat_ms: e.blocat.as_millis() as u64,
            context: e.context,
            cauza: e.cauza,
        };
        self.rezumat.sughituri += 1;
        self.rezumat.blocat_ms += s.blocat_ms;
        Some(s)
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    const I: Duration = Duration::from_millis(120);

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Bate la fiecare `I` de la `de_la` pana la `pana_la`, inclusiv; strange
    /// rapoartele.
    fn bate_normal(d: &mut Diagnostic, c: &Contoare, de_la: u64, pana_la: u64) -> Vec<Raport> {
        let mut r = Vec::new();
        let mut t = de_la;
        while t <= pana_la {
            r.extend(d.bataie(ms(t), c, &|| "ecran=Editor dupa=editor.tasta".into()));
            t += I.as_millis() as u64;
        }
        r
    }

    fn sughituri(r: &[Raport]) -> Vec<Sughit> {
        r.iter()
            .filter_map(|x| match x {
                Raport::Sughit(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn bataia_normala_nu_e_sughit() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        // si o intarziere mica (30 ms) e sub prag
        let mut r = bate_normal(&mut d, &c, 0, 1200);
        r.extend(d.bataie(ms(1200 + 120 + 30), &c, &String::new));
        r.extend(bate_normal(&mut d, &c, 1470, 5000));
        assert!(r
            .iter()
            .all(|x| !matches!(x, Raport::Sughit(_) | Raport::Oprire { .. })));
    }

    #[test]
    fn un_episod_se_raporteaza_o_data_dupa_revenire() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        // doua opriri apropiate: 400 ms, apoi 200 ms dupa doua batai normale
        let mut r = d.bataie(ms(1200 + 120 + 400), &c, &|| "ecran=Editor dupa=a".into());
        r.extend(bate_normal(&mut d, &c, 1840, 1960));
        r.extend(d.bataie(ms(1960 + 120 + 200), &c, &|| "ecran=Lista dupa=b".into()));
        // cat dureaza linistea, nimic inca
        assert!(sughituri(&r).is_empty());
        assert_eq!(
            r.iter()
                .filter(|x| matches!(x, Raport::Oprire { .. }))
                .count(),
            2
        );
        r.extend(bate_normal(&mut d, &c, 2400, 4000));
        let s = sughituri(&r);
        assert_eq!(s.len(), 1, "un singur raport pentru tot episodul");
        let s = &s[0];
        assert_eq!(s.opriri, 2);
        assert_eq!(s.cea_mai_lunga_ms, 400);
        assert_eq!(s.blocat_ms, 600);
        // de la 1320 (inceputul primei opriri) la 2280 (sfarsitul ultimei)
        assert_eq!(s.la_ms, 1320);
        assert_eq!(s.durata_ms, 960);
        assert_eq!(
            s.context, "ecran=Editor dupa=a",
            "contextul celei mai lungi"
        );
        assert_eq!(s.cauza, None);
    }

    #[test]
    fn cauza_e_doar_a_lucrului_din_oprire() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        // un lucru lent vechi (la 500 ms) nu e cauza opririi de la 1320
        d.noteaza_cauza(ms(500), ms(60), "redesenare veche".into());
        d.bataie(ms(1200 + 120 + 300), &c, &String::new);
        // ultima bataie: 2940
        let r = bate_normal(&mut d, &c, 1740, 3000);
        assert_eq!(sughituri(&r)[0].cauza, None);
        // unul terminat in oprire, da
        d.noteaza_cauza(
            ms(3300),
            ms(280),
            "redesenare ecran=Editor editor=270.0".into(),
        );
        d.bataie(ms(2940 + 120 + 300), &c, &String::new);
        let r = bate_normal(&mut d, &c, 3480, 5000);
        assert_eq!(
            sughituri(&r)[0].cauza.as_deref(),
            Some("redesenare ecran=Editor editor=270.0 (280 ms)")
        );
    }

    #[test]
    fn somnul_nu_e_sughit() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        let r = d.bataie(ms(1200 + 3_600_000), &c, &String::new);
        assert_eq!(r, vec![Raport::Somn { ms: 3_600_000 }]);
        let r = bate_normal(&mut d, &c, 3_601_320, 3_603_000);
        assert!(sughituri(&r).is_empty());
    }

    #[test]
    fn tragerea_data_sistemului_nu_e_sughit() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        // apasare pe margine la 1250; bucla sistemului tine 3 s
        d.tragere_nativa(ms(1250));
        let r = d.bataie(ms(1200 + 120 + 3000), &c, &String::new);
        assert_eq!(r, vec![Raport::Tragere { ms: 3000 }]);
        let r = bate_normal(&mut d, &c, 4440, 8000);
        assert!(sughituri(&r).is_empty(), "{r:?}");
        // o oprire de mai tarziu e iar sughit: tragerea s-a consumat
        let mut r = d.bataie(ms(7920 + 120 + 400), &c, &String::new);
        r.extend(bate_normal(&mut d, &c, 8560, 10000));
        assert_eq!(sughituri(&r).len(), 1);
    }

    #[test]
    fn o_tragere_fara_oprire_expira() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        // sistemul a refuzat sau bucla n-a oprit nimic: dupa o secunda,
        // o oprire nu mai e a tragerii
        d.tragere_nativa(ms(1250));
        bate_normal(&mut d, &c, 1320, 2880);
        let mut r = d.bataie(ms(2880 + 120 + 400), &c, &String::new);
        assert!(
            r.iter().any(|x| matches!(x, Raport::Oprire { ms: 400 })),
            "{r:?}"
        );
        r.extend(bate_normal(&mut d, &c, 3520, 6000));
        assert_eq!(sughituri(&r).len(), 1);
    }

    #[test]
    fn rezumatul_tace_in_repaus_si_vorbeste_cand_s_a_intamplat_ceva() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        let r = bate_normal(&mut d, &c, 0, 61_000);
        assert!(!r.iter().any(|x| matches!(x, Raport::Rezumat(_))));
        c.numara(Contor::ImprumutHover);
        c.numara(Contor::DiscrepantaEcran);
        c.numara(Contor::DiscrepantaEcran);
        d.cadre(&RaportCadre {
            pe_secunda: 30.0,
            p99_ms: 22.0,
            cel_mai_lung_ms: 40.0,
            mediu_ms: 8.0,
            peste_prag: 3,
            cadre: 30,
        });
        // ultima bataie normala a fost la 60_960
        d.bataie(ms(60_960 + 120 + 500), &c, &String::new);
        let r = bate_normal(&mut d, &c, 61_700, 125_000);
        let rez: Vec<_> = r
            .iter()
            .filter_map(|x| match x {
                Raport::Rezumat(z) => Some(z.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(rez.len(), 1);
        let z = &rez[0];
        assert_eq!(
            (z.cadre, z.peste_prag, z.sughituri, z.blocat_ms),
            (30, 3, 1, 500)
        );
        let t = z.text();
        assert!(t.contains("imprumut_hover=1"), "{t}");
        assert!(t.contains("discrepante_ecran=2"), "{t}");
        assert!(t.contains("p99_max_ms=22.0"), "{t}");
        // contoarele s-au golit
        assert_eq!(c.ia_si_goleste(), [0; CATE]);
    }

    #[test]
    fn contoarele_aplicatiei_numara() {
        // doar creste: alte teste pot numara in paralel pe acelasi static
        let inainte = CONTOARE.0[Contor::LucrareLunga as usize].load(Ordering::Relaxed);
        numara(Contor::LucrareLunga);
        let dupa = CONTOARE.0[Contor::LucrareLunga as usize].load(Ordering::Relaxed);
        assert!(dupa > inainte);
    }

    #[test]
    fn textul_sughitului_are_tot() {
        let s = Sughit {
            la_ms: 12_345,
            durata_ms: 900,
            opriri: 3,
            cea_mai_lunga_ms: 450,
            blocat_ms: 700,
            context: "ecran=Editor dupa=editor.tasta".into(),
            cauza: None,
        };
        assert_eq!(
            s.text(),
            "la=12.3s durata_ms=900 opriri=3 cea_mai_lunga_ms=450 blocat_ms=700 ecran=Editor dupa=editor.tasta cauza=necunoscuta"
        );
    }

    #[test]
    fn cadrul_e_cauza_doar_fara_alta_mai_precisa() {
        let mut d = Diagnostic::nou(I);
        let c = Contoare::noi();
        bate_normal(&mut d, &c, 0, 1200);
        // un cadru lung, fara altceva notat: cadrul e cauza
        d.noteaza_cadru(ms(1500), ms(250));
        d.bataie(ms(1200 + 120 + 300), &c, &String::new);
        let r = bate_normal(&mut d, &c, 1740, 3000);
        assert_eq!(
            sughituri(&r)[0].cauza.as_deref(),
            Some("cadru: evenimente + desenarea Slint (250 ms)")
        );
        // o comanda notata in cadru ramane cauza
        d.noteaza_cauza(ms(3250), ms(200), "comanda Deschide".into());
        d.noteaza_cadru(ms(3300), ms(260));
        d.bataie(ms(2940 + 120 + 300), &c, &String::new);
        let r = bate_normal(&mut d, &c, 3480, 5000);
        assert_eq!(
            sughituri(&r)[0].cauza.as_deref(),
            Some("comanda Deschide (200 ms)")
        );
    }
}
