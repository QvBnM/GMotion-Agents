//! Marca din capul barii laterale: nucleul viu si sfera noua (`fereastra::marca`).
//!
//! **Se strica astfel:** ceasul nucleului ramane pornit cand mouse-ul a plecat
//! de pe dala, si aplicatia redeseneaza la fiecare cadru pe orice ecran (pe
//! RDP, fara placa video, se simte); sau nucleul sare la alta poza cand
//! incepe sau se opreste miscarea; sau rotirea lenta merge si cu fereastra
//! minimizata. Fara mouse, nucleul se roteste incet (etapa 45, Mihai: „sa se
//! miste, dar fara sa consume"): 12 cadre pe secunda, doar dala lui se
//! redeseneaza, si nimic cat fereastra nu se vede.

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gmotion_fereastra::marca::{nucleu, sfera_noua, Poza, T_REPAUS};
use slint::Image;

/// Marimea imaginilor in pixeli logici: nucleul ocupa 38 px pe dala, sfera
/// 26. Se deseneaza la marimea fizica exacta (dupa scara ferestrei), nu mai
/// mari: micsorate de Slint, liniile subtiri ies granulate.
pub const LATURA_NUCLEU: f32 = 38.0;
pub const LATURA_SFERA: f32 = 26.0;

/// Cat de des se misca nucleul sub mouse: ~30 de cadre pe secunda ajung la
/// o imagine de 114 px (un cadru tine sub o milisecunda).
const PAS_CEAS: Duration = Duration::from_millis(33);

/// Rotirea lenta, fara mouse: 12 cadre pe secunda ajung pentru o miscare
/// atat de inceata, iar un cadru e o imagine de 38 px (sub o milisecunda,
/// ~0,5 ms): in total sub 1% dintr-un nucleu de procesor.
const PAS_LENT: Duration = Duration::from_millis(83);

/// Cat de repede merge miscarea in rotirea lenta, fata de cea de sub mouse.
const VITEZA_LENTA: f32 = 0.25;

/// Daca fereastra se vede (nu e minimizata sau ascunsa).
type Vizibila = Box<dyn Fn() -> bool>;

type Pune = Box<dyn Fn(Image)>;

/// Nucleul si sfera din bara, cu miscarea lor. Imaginile ajung in fereastra
/// prin cele doua functii date la facere.
pub struct MarcaBara {
    /// timpul miscarii la care s-a oprit nucleul ultima data; urmatorul hover
    /// continua de aici, deci nu sare
    t: Cell<f32>,
    conexiuni: Cell<(bool, bool)>,
    /// scara ferestrei (pixeli fizici pe pixel logic)
    scara: Cell<f32>,
    /// cand a inceput hover-ul de acum, si de la ce `t`
    pornit: Cell<Option<(Instant, f32)>>,
    ceas: slint::Timer,
    /// ceasul rotirii lente; pornit o data, de `porneste_rotirea`
    ceas_lent: slint::Timer,
    /// ultima bataie a rotirii lente: de aici se socoteste cat inainteaza
    ultima_lenta: Cell<Option<Instant>>,
    vizibila: std::cell::RefCell<Option<Vizibila>>,
    pune_nucleu: Pune,
    pune_sfera: Pune,
}

impl MarcaBara {
    /// Face marca in repaus si o pune o data in fereastra.
    pub fn noua(
        pune_nucleu: impl Fn(Image) + 'static,
        pune_sfera: impl Fn(Image) + 'static,
    ) -> Rc<Self> {
        let m = Rc::new(MarcaBara {
            t: Cell::new(T_REPAUS),
            conexiuni: Cell::new((true, true)),
            scara: Cell::new(1.0),
            pornit: Cell::new(None),
            ceas: slint::Timer::default(),
            ceas_lent: slint::Timer::default(),
            ultima_lenta: Cell::new(None),
            vizibila: std::cell::RefCell::new(None),
            pune_nucleu: Box::new(pune_nucleu),
            pune_sfera: Box::new(pune_sfera),
        });
        m.deseneaza();
        m
    }

    /// Starea celor doua conexiuni: jumatatea neconectata a nucleului isi
    /// pierde culoarea. Nu redeseneaza daca nu s-a schimbat nimic.
    pub fn conexiuni(&self, before: bool, after: bool) {
        if self.conexiuni.replace((before, after)) != (before, after) {
            self.deseneaza();
        }
    }

    /// Scara ferestrei: imaginile se refac la marimea fizica noua, doar daca
    /// s-a schimbat (mutare pe un monitor cu alta marire).
    pub fn scara(&self, s: f32) {
        let s = if s.is_finite() && s > 0.0 { s } else { 1.0 };
        if self.scara.replace(s) != s {
            self.deseneaza();
        }
    }

    /// Mouse-ul a intrat pe dala (`true`) sau a iesit. Cat e pe ea, nucleul se
    /// misca; cand iese, ramane in poza la care a ajuns si ceasul se opreste.
    pub fn hover(self: &Rc<Self>, pe: bool) {
        if pe {
            if self.ceas.running() {
                return;
            }
            self.pornit.set(Some((Instant::now(), self.t.get())));
            let slab: Weak<Self> = Rc::downgrade(self);
            self.ceas
                .start(slint::TimerMode::Repeated, PAS_CEAS, move || {
                    if let Some(m) = slab.upgrade() {
                        m.bataie();
                    }
                });
        } else {
            self.bataie();
            self.ceas.stop();
            self.pornit.set(None);
        }
    }

    /// Porneste rotirea lenta: cat fereastra se vede (`vizibila`) si mouse-ul
    /// nu e pe dala, nucleul inainteaza incet. Minimizata, nu se deseneaza
    /// nimic, iar la intoarcere continua de unde a ramas, fara salt.
    pub fn porneste_rotirea(self: &Rc<Self>, vizibila: impl Fn() -> bool + 'static) {
        *self.vizibila.borrow_mut() = Some(Box::new(vizibila));
        let slab: Weak<Self> = Rc::downgrade(self);
        self.ceas_lent
            .start(slint::TimerMode::Repeated, PAS_LENT, move || {
                if let Some(m) = slab.upgrade() {
                    m.bataie_lenta(Instant::now());
                }
            });
    }

    /// Rotirea lenta e pornita.
    pub fn se_roteste(&self) -> bool {
        self.ceas_lent.running()
    }

    fn bataie_lenta(&self, acum: Instant) {
        let vede = self.vizibila.borrow().as_ref().is_none_or(|v| v());
        // sub mouse merge ceasul rapid; ascunsa, nu se deseneaza nimic
        if self.ceas.running() || !vede {
            self.ultima_lenta.set(None);
            return;
        }
        if let Some(inainte) = self.ultima_lenta.replace(Some(acum)) {
            // o pauza lunga (fereastra blocata) nu face nucleul sa sara
            let dt = acum.duration_since(inainte).as_secs_f32().min(0.25);
            self.t.set(self.t.get() + dt * VITEZA_LENTA);
            self.deseneaza();
        }
    }

    /// Ceasul nucleului merge (deci aplicatia redeseneaza). Doar cat e
    /// mouse-ul pe dala.
    pub fn se_misca(&self) -> bool {
        self.ceas.running()
    }

    /// Timpul miscarii la care e nucleul acum.
    pub fn timp(&self) -> f32 {
        self.t.get()
    }

    fn bataie(&self) {
        if let Some((cand, de_la)) = self.pornit.get() {
            self.t.set(de_la + cand.elapsed().as_secs_f32());
            self.deseneaza();
        }
    }

    fn deseneaza(&self) {
        let (b, a) = self.conexiuni.get();
        let (t, s) = (self.t.get(), self.scara.get());
        let px = |l: f32| (l * s).round() as u32;
        (self.pune_nucleu)(nucleu(px(LATURA_NUCLEU), Poza::la(t), b, a));
        // sfera se intoarce incet odata cu nucleul; in repaus sta
        (self.pune_sfera)(sfera_noua(px(LATURA_SFERA), (t - T_REPAUS) * 0.22));
    }

    /// Doar pentru teste: o bataie de ceas, fara sa astepti dupa el.
    #[cfg(test)]
    fn bate(&self) {
        self.bataie();
    }
}

#[cfg(test)]
mod teste {
    use super::*;
    use std::cell::RefCell;

    fn marca() -> (Rc<MarcaBara>, Rc<RefCell<usize>>) {
        let puse = Rc::new(RefCell::new(0usize));
        let p = puse.clone();
        let m = MarcaBara::noua(move |_| *p.borrow_mut() += 1, |_| {});
        (m, puse)
    }

    #[test]
    fn in_repaus_nu_se_misca_nimic() {
        let (m, puse) = marca();
        // imaginea de repaus se pune o data, la facere
        assert_eq!(*puse.borrow(), 1);
        assert!(!m.se_misca());
        // aceeasi stare a conexiunilor nu redeseneaza
        m.conexiuni(true, true);
        assert_eq!(*puse.borrow(), 1);
        m.conexiuni(true, false);
        assert_eq!(*puse.borrow(), 2);
        // scara: aceeasi nu redeseneaza, alta da (alt monitor)
        m.scara(1.0);
        assert_eq!(*puse.borrow(), 2);
        m.scara(1.5);
        assert_eq!(*puse.borrow(), 3);
        assert!(!m.se_misca());
    }

    #[test]
    fn hover_porneste_ceasul_si_iesirea_il_opreste() {
        let (m, puse) = marca();
        m.hover(true);
        assert!(m.se_misca(), "sub mouse nucleul trebuie sa se miste");
        // al doilea „a intrat" nu porneste alt ceas
        m.hover(true);
        std::thread::sleep(Duration::from_millis(5));
        m.bate();
        assert!(m.timp() > T_REPAUS, "timpul miscarii n-a inaintat");
        m.hover(false);
        assert!(!m.se_misca(), "ceasul a ramas pornit dupa iesire");
        let dupa = *puse.borrow();
        let t = m.timp();
        // fara mouse, o bataie ratacita nu mai deseneaza si nu muta poza
        m.bate();
        assert_eq!(*puse.borrow(), dupa);
        assert_eq!(m.timp(), t);
        // urmatorul hover continua din poza la care s-a oprit, nu sare
        m.hover(true);
        m.bate();
        assert!(m.timp() >= t);
        m.hover(false);
    }

    /// Etapa 45: fara mouse, nucleul se roteste incet; cu fereastra
    /// ascunsa nu se deseneaza nimic, iar la intoarcere nu sare.
    #[test]
    fn rotirea_lenta_merge_doar_cat_fereastra_se_vede() {
        let (m, puse) = marca();
        let vede = Rc::new(Cell::new(true));
        let v = vede.clone();
        m.porneste_rotirea(move || v.get());
        assert!(m.se_roteste());
        let t0 = Instant::now();
        m.bataie_lenta(t0);
        let (t, n) = (m.timp(), *puse.borrow());
        m.bataie_lenta(t0 + PAS_LENT);
        assert!(m.timp() > t, "rotirea lenta n-a inaintat");
        assert!(
            m.timp() - t < PAS_LENT.as_secs_f32(),
            "mai incet decat sub mouse"
        );
        assert_eq!(*puse.borrow(), n + 1);

        // minimizata: nicio imagine noua, timpul sta
        vede.set(false);
        let (t, n) = (m.timp(), *puse.borrow());
        m.bataie_lenta(t0 + PAS_LENT * 2);
        m.bataie_lenta(t0 + Duration::from_secs(60));
        assert_eq!((m.timp(), *puse.borrow()), (t, n));
        // inapoi: prima bataie doar reia ceasul, nu sare peste un minut
        vede.set(true);
        m.bataie_lenta(t0 + Duration::from_secs(61));
        m.bataie_lenta(t0 + Duration::from_secs(61) + PAS_LENT);
        assert!(m.timp() - t < 0.1, "a sarit dupa pauza");

        // sub mouse rotirea lenta tace: merge ceasul rapid
        m.hover(true);
        let n = *puse.borrow();
        m.bataie_lenta(t0 + Duration::from_secs(62));
        assert_eq!(*puse.borrow(), n);
        m.hover(false);
    }
}
