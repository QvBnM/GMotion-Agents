//! Ca `masura_resize`, dar pe fereastra adevarata (winit + softbuffer, ca in
//! aplicatie), sub un X virtual: cat tine desenarea + prezentarea fiecarui
//! cadru cat fereastra isi schimba marimea.
//!
//!   xvfb-run -s "-screen 0 2560x1440x24" \
//!     cargo run --profile proba -p gmotion-app --example masura_resize_winit [-- --gpu]
//!
//! Randarea se alege ca in aplicatie (`cadre::randarea`): software, sau
//! femtovg cu `--gpu`. Pe 2026-12-14, sub Xvfb: software 3,5 ms pe cadru,
//! femtovg (llvmpipe) 31 ms — de aici s-a vazut ca aplicatia desena pe
//! OpenGL fara sa i se ceara. `PAS=<px>` schimba pasul latimii.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gmotion_app::meniu::Meniu;
use gmotion_fereastra::model_conectare::{Conectare, StareConexiune};
use gmotion_fereastra::{aplica_tema, AreAplicatie, FereastraConectare, FereastraIntrare};
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::ComponentHandle;

fn main() {
    let gpu = std::env::args().any(|a| a == "--gpu");
    let randare = gmotion_app::cadre::randarea(gpu);
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(randare.into())
        .select()
        .expect("randarea");
    println!("randare={randare}");
    let m = FereastraIntrare::new().expect("aplicatia");
    let c_ui = FereastraConectare::din(m.aplicatie());
    aplica_tema(&m, gmotion_fereastra::Mod::Intunecat);
    let limba = gmotion_core::Limba::Romana;
    gmotion_fereastra::aplica_limba(&m, limba);
    let mut c = Conectare::noua();
    c.limba = limba;
    c.sursa.server = "srv-prod".into();
    c.sursa.stare = StareConexiune::Conectat("conectat".into());
    c.sursa.baze = (0..40).map(|i| format!("Charisma_{i:02}")).collect();
    gmotion_fereastra::incarca_conectare(&c_ui, &c);
    let meniu = Meniu::nou(&[gmotion_modul_diff_obiecte::NUME]);
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&meniu, limba, &[]);
    let a = m.aplicatie();
    a.set_zone_bara(lucru);
    a.set_zone_bara_jos(jos);
    a.set_zona_activa("conexiuni".into());
    a.set_bara_titlu(true);
    a.set_ecran(0);
    a.window().set_size(slint::PhysicalSize::new(900, 800));

    thread_local! {
        static CADRE: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
        static INCEPUT: RefCell<Option<Instant>> = const { RefCell::new(None) };
    }
    a.window().on_winit_window_event(move |_, ev| {
        if matches!(ev, winit::event::WindowEvent::RedrawRequested) {
            INCEPUT.with_borrow_mut(|i| *i = Some(Instant::now()));
            let _ = slint::invoke_from_event_loop(|| {
                if let Some(t) = INCEPUT.with_borrow_mut(|i| i.take()) {
                    CADRE.with_borrow_mut(|c| c.push(t.elapsed().as_secs_f64() * 1000.0));
                }
            });
        }
        EventResult::Propagate
    });
    let pas_px: usize = std::env::var("PAS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);
    let mut latimi: Vec<u32> = (900..=1500).step_by(pas_px).collect();
    let inapoi: Vec<u32> = latimi.iter().rev().copied().collect();
    latimi.extend(inapoi);
    let pas = Rc::new(std::cell::Cell::new(0usize));
    let ceas = slint::Timer::default();
    let aw = a.as_weak();
    ceas.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(16),
        move || {
            let Some(a) = aw.upgrade() else { return };
            let i = pas.get();
            if i == 0 {
                CADRE.with_borrow_mut(|c| c.clear());
            }
            if let Some(w) = latimi.get(i) {
                let prag = gmotion_app::stare::EcranAplicatie::Conectare.prag_bara_lata();
                a.set_bara_lata((*w as f32) >= prag);
                a.window().set_size(slint::PhysicalSize::new(*w, 800));
                pas.set(i + 1);
            } else {
                let mut v = CADRE.with_borrow(|c| c.clone());
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let n = v.len().max(1);
                println!(
                    "cadre={} medie={:.1} p95={:.1} max={:.1} ms",
                    v.len(),
                    v.iter().sum::<f64>() / n as f64,
                    v.get(n * 95 / 100).copied().unwrap_or(0.0),
                    v.last().copied().unwrap_or(0.0)
                );
                let _ = slint::quit_event_loop();
            }
        },
    );
    let _ = a.window().with_winit_window(|_| ());
    a.run().expect("bucla");
}
