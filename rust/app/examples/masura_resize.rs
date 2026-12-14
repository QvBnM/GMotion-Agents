//! Cat costa un cadru cand fereastra se redimensioneaza (Mihai, 2026-12-14:
//! „cand faceam resize a inceput sa sacadeze", sughituri de ~500 ms pe
//! Conectare, la fiecare trecere a pragului barii). Randare software, ca
//! implicitul de pe Windows.
//!
//!   cargo run --profile proba -p gmotion-app --example masura_resize -- \
//!       [--de 900] [--la 1400] [--pas 6] [--inaltime 800] [--ecran 0]
//!
//! Trage latimea de la `--de` la `--la` si inapoi; la fiecare pas: marimea
//! noua, bara asezata dupa regula aplicatiei (`bara_stransa`), un cadru
//! desenat. Scrie media, p95, cel mai lung cadru si cadrele de la trecerea
//! pragului.
use std::rc::Rc;
use std::time::Instant;

use gmotion_app::meniu::Meniu;
use gmotion_app::stare::EcranAplicatie;
use gmotion_fereastra::model_conectare::{Conectare, StareConexiune};
use gmotion_fereastra::{aplica_tema, AreAplicatie, FereastraConectare, FereastraIntrare};
use gmotion_modul_diff_obiecte as modul;
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType, TargetPixel,
};

struct Platforma(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for Platforma {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn argument<T: std::str::FromStr>(nume: &str, implicit: T) -> T {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == nume)
        .and_then(|i| a.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(implicit)
}

fn main() {
    let de: u32 = argument("--de", 900);
    let la: u32 = argument("--la", 1400);
    let pas: u32 = argument("--pas", 6);
    let h: u32 = argument("--inaltime", 800);
    let ecran: i32 = argument("--ecran", 0);
    let limba = gmotion_core::Limba::Romana;

    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let m = FereastraIntrare::new().expect("aplicatia");
    let c_ui = FereastraConectare::din(m.aplicatie());
    aplica_tema(&m, gmotion_fereastra::Mod::Intunecat);
    gmotion_fereastra::aplica_limba(&m, limba);
    m.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(de, h));
    gmotion_fereastra::leaga_scara(&c_ui);

    let mut c = Conectare::noua();
    c.limba = limba;
    c.sursa.server = "srv-prod".into();
    c.sursa.stare = StareConexiune::Conectat("conectat, SQL Server 2019".into());
    c.sursa.baze = (0..40).map(|i| format!("Charisma_{i:02}")).collect();
    c.sursa.baza = "Charisma_03".into();
    gmotion_fereastra::incarca_conectare(&c_ui, &c);

    let meniu = Meniu::nou(&[modul::NUME]);
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&meniu, limba, &[]);
    let a = m.aplicatie();
    a.set_zone_bara(lucru);
    a.set_zone_bara_jos(jos);
    a.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
        38,
        gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
        true,
        false,
    ));
    a.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
    a.set_zona_activa("conexiuni".into());
    a.set_ecran(ecran);

    let tinta = EcranAplicatie::Conectare;
    let mut buf = vec![PremultipliedRgbaColor::background(); 4000 * 3000];
    let mut desen = |_w: u32| -> f64 {
        let t = Instant::now();
        slint::platform::update_timers_and_animations();
        let m = fereastra.size();
        fereastra.draw_if_needed(|r| {
            r.render(&mut buf[..(m.width * m.height) as usize], m.width as usize);
        });
        t.elapsed().as_secs_f64() * 1000.0
    };
    // incalzire: primul cadru face fonturile si imaginile
    a.set_bara_lata(!tinta.bara_stransa((de as f32) < tinta.prag_bara_lata()));
    desen(de);
    desen(de);

    let mut latimi: Vec<u32> = (de..=la).step_by(pas as usize).collect();
    let inapoi: Vec<u32> = latimi.iter().rev().copied().collect();
    latimi.extend(inapoi);
    let mut cadre = Vec::new();
    let mut la_prag = Vec::new();
    for w in latimi {
        let t = Instant::now();
        fereastra.set_size(slint::PhysicalSize::new(w, h));
        let lata = !tinta.bara_stransa((w as f32) < tinta.prag_bara_lata());
        let schimbat = a.get_bara_lata() != lata;
        a.set_bara_lata(lata);
        let pre = t.elapsed().as_secs_f64() * 1000.0;
        let ms = pre + desen(w);
        // `leaga_scara` amana pe Timer; inca un cadru il prinde
        let ms2 = desen(w);
        cadre.push(ms + ms2);
        if schimbat {
            la_prag.push((w, lata, ms + ms2));
        }
    }
    let mut s = cadre.clone();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let medie = s.iter().sum::<f64>() / s.len() as f64;
    let p95 = s[(s.len() * 95 / 100).min(s.len() - 1)];
    println!(
        "pasi={} medie={medie:.1} ms p95={p95:.1} ms max={:.1} ms",
        s.len(),
        s.last().unwrap()
    );
    for (w, lata, ms) in la_prag {
        println!("prag: latime={w} lata={lata} {ms:.1} ms");
    }
    // schimbarea scarii (fereastra trasa pe alt monitor)
    for f in [1.25f32, 1.5, 1.0, 1.25] {
        let t = Instant::now();
        fereastra
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: f });
        fereastra.set_size(slint::PhysicalSize::new(la, h));
        let ms = t.elapsed().as_secs_f64() * 1000.0 + desen(la) + desen(la);
        println!("scara {f}: {ms:.1} ms");
    }
    // un cadru in repaus: doar nucleul barii se schimba
    let mut v = Vec::new();
    for i in 0..30 {
        let t = Instant::now();
        a.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
            38,
            gmotion_fereastra::marca::Poza::la(
                gmotion_fereastra::marca::T_REPAUS + i as f32 * 0.02,
            ),
            true,
            false,
        ));
        a.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, i as f32 * 0.02));
        v.push(t.elapsed().as_secs_f64() * 1000.0 + desen(la));
    }
    println!(
        "repaus (nucleu nou, cadru plin): medie {:.1} ms",
        v.iter().sum::<f64>() / v.len() as f64
    );
}
