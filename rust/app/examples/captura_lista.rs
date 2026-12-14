//! Randeaza ecranul listei fara ecran, intr-un PNG, pornind de la o comparare
//! adevarata dintr-un instantaneu.
//!
//!   cargo run --release -p gmotion-app --example captura_lista -- \
//!       instantaneu.json SURSA BAZE iesire.png [schema.obiect-selectat] [--tema intunecat|luminos] [--limba ro|en] [--toate] [--latime 960] [--inaltime 900] [--harta] [--recompara] [--despre] [--panou-filtre] [--meniu-mai]
//!
//! `BAZE` poate fi o lista separata prin virgula: asa se fotografiaza si
//! coloana „Baza".
use std::rc::Rc;

use gmotion_app::pornire;
use gmotion_app::rutare::{Aplicatie, Comanda};
use gmotion_db::SursaObiecte;
use gmotion_fereastra::{
    aplica_tema, incarca_lista, incarca_previzualizare, model_lista, AntetLista, FereastraLista,
};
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("folosire: captura_lista instantaneu.json SURSA BAZA iesire.png [schema.obiect]");
        std::process::exit(2);
    }
    let fisier = gmotion_db::SursaFixture::din_fisier(&a[1]).expect("instantaneul nu se citeste");
    let server = fisier.descriere();

    // aceeasi cale ca aplicatia: conectare -> comparare -> `Aplicatie`.
    // Captura n-are voie sa-si construiasca singura lista; a doua
    // implementare a aratat deja altceva decat aplicatia (scorul lipsea).
    let mut c = gmotion_fereastra::model_conectare::Conectare::noua();
    c.instantaneu = Some(a[1].clone());
    c.sursa.baza = a[2].clone();
    for baza in a[3].split(',') {
        c.baza.comuta_baza(baza.trim());
    }
    let r = pornire::compara(&c).expect("compararea merge pe instantaneu");
    let mut app = Aplicatie::noua(r.randuri, r.sursa, r.tinte, modul::Revizuire::noua());

    // implicit doar modificatele; `--toate` arata toate starile
    if !a.iter().any(|x| x == "--toate") {
        app.comanda(Comanda::Filtreaza(Some(model_lista::Stare::Modificat)));
    }
    // detaliile se calculeaza doar pentru randurile de pe ecran, ca in
    // aplicatie
    app.asigura_detalii(0, 60);
    // un obiect revizuit, ca sa se vada bifa si progresul
    app.comanda(Comanda::Selecteaza(1));
    app.comanda(Comanda::ComutaRevizuit);
    let cerut = a.get(5).filter(|x| !x.starts_with("--"));
    let pozitie = match cerut {
        Some(cerut) => (0..app.lista().vizibile().len()).find(|&p| {
            app.lista()
                .obiect(p)
                .is_some_and(|o| o.id().eq_ignore_ascii_case(cerut))
        }),
        None => Some(0),
    };
    app.comanda(Comanda::Selecteaza(pozitie.unwrap_or(0)));
    // `--operatie N` / `--modificat N` (de la 1): filtrele din etapa 27 active
    let numar_dupa = |f: &str| {
        a.iter()
            .position(|x| x == f)
            .and_then(|i| a.get(i + 1))
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|&n| n > 0)
    };
    // `--tip U`: filtrul pe tip (de exemplu doar tabelele, etapa 28)
    if let Some(tip) = a
        .iter()
        .position(|x| x == "--tip")
        .and_then(|i| a.get(i + 1))
    {
        app.comanda(Comanda::FiltreazaTip(Some(tip.clone())));
    }
    if let Some(n) = numar_dupa("--operatie") {
        app.comanda(Comanda::FiltreazaOperatie(
            gmotion_fereastra::model_lista::Operatie::TOATE
                .get(n - 1)
                .copied(),
        ));
    }
    if let Some(n) = numar_dupa("--modificat") {
        app.comanda(Comanda::FiltreazaModificat(
            gmotion_fereastra::model_lista::Perioada::TOATE
                .get(n - 1)
                .copied(),
        ));
    }
    // antetul arata o singura tinta, ca in aplicatie
    let baze = app.baze();
    let tinta_baza = match baze.as_slice() {
        [una] => una.clone(),
        multe => format!("{} baze", multe.len()),
    };
    let lista = app.lista();

    // `--latime N`: fereastra mai ingusta, ca sa se vada cum curge antetul
    let w = a
        .iter()
        .position(|x| x == "--latime")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1440);
    let h = a
        .iter()
        .position(|x| x == "--inaltime")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(900);
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let ui = FereastraLista::new().expect("fereastra nu se creeaza");
    let tema = a
        .iter()
        .position(|x| x == "--tema")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| gmotion_fereastra::Mod::din_nume(n))
        .unwrap_or_default();
    aplica_tema(&ui, tema);
    let limba = a
        .iter()
        .position(|x| x == "--limba")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| gmotion_fereastra::texte::Limba::din_nume(n))
        .unwrap_or_default();
    gmotion_fereastra::aplica_limba(&ui, limba);
    // bara laterala, ca in aplicatie: de cand exista ea, ecranele de lucru
    // n-au marca in antet. O captura fara bara ar arata alt ecran decat
    // vede omul.
    {
        let m = gmotion_app::meniu::Meniu::nou(&[modul::NUME]);
        let (lucru, jos) = gmotion_app::meniu::zone_ui(&m, limba, &[]);
        let ap = gmotion_fereastra::AreAplicatie::aplicatie(&ui);
        ap.set_zone_bara(lucru);
        ap.set_zone_bara_jos(jos);
        ap.set_zona_activa(modul::NUME.into());
        // aceeasi regula ca aplicatia: sub pragul listei bara se strange
        {
            use gmotion_app::stare::EcranAplicatie::Lista;
            ap.set_bara_lata(!Lista.bara_stransa((w as f32) < Lista.prag_bara_lata()));
        }
        ap.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
            38,
            gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
            true,
            true,
        ));
        ap.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
        ap.set_before_nume(a[2].clone().into());
        ap.set_after_nume(tinta_baza.clone().into());
        ap.set_before_ok(true);
        ap.set_after_ok(true);
        let etichete: Vec<slint::SharedString> = gmotion_core::Limba::toate()
            .iter()
            .map(|x| slint::SharedString::from(x.nume().to_uppercase()))
            .collect();
        ap.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete)));
        ap.set_limba_aleasa(
            gmotion_core::Limba::toate()
                .iter()
                .position(|x| *x == limba)
                .unwrap_or(0) as i32,
        );
    }
    // fereastra are marime inainte de incarcare: latimea de wrap vine din ea
    ui.show().expect("fereastra nu se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    incarca_lista(
        &ui,
        &AntetLista {
            servere: &server,
            in_plan: lista.in_plan().len(),
        },
        lista,
    );
    gmotion_fereastra::incarca_detalii(&ui, &app.panou_detalii().pentru_fereastra(limba));
    if let Some((sursa, tinta, setari)) = app.texte_obiect() {
        incarca_previzualizare(&ui, sursa, tinta, &setari);
    }
    // `--harta`: ecranul hartii (Ctrl+H), cu bula peste al treilea patrat
    if a.iter().any(|x| x == "--harta") {
        gmotion_fereastra::leaga_harta(&ui);
        ui.invoke_deschide_harta();
        let pas = gmotion_fereastra::harta::Scara::cu_latura(ui.get_patrat() as u32)
            .unwrap_or(gmotion_fereastra::harta::SCARI[0])
            .pas as f32;
        ui.invoke_peste_harta(0, 2.0 * pas + 2.0, 2.0);
    }
    // `--recompara`: bara listei cat ruleaza o recomparare (etapa 25)
    if a.iter().any(|x| x == "--recompara") {
        ui.set_recompara_ruleaza(true);
        ui.set_recompara_text("Citesc CharismaERP_Client2_Prod (3 din 4) · 0:07".into());
        ui.set_recompara_fractie(0.5);
    }
    // `--panou-filtre`: panoul „Filtre" deschis (redesign-ul A)
    if a.iter().any(|x| x == "--panou-filtre") {
        ui.set_arata_filtre(true);
    }
    // `--despre`: ecranul „Despre" (etapa 25)
    if a.iter().any(|x| x == "--despre") {
        ui.set_text_despre(
            gmotion_fereastra::text_despre(
                gmotion_fereastra::texte::Limba::Romana,
                env!("CARGO_PKG_VERSION"),
                Some(std::path::Path::new(
                    "C:\\Users\\mihai\\AppData\\Roaming\\GMotion\\jurnale\\gmotion-20261122_103215.log",
                )),
                Some(std::path::Path::new("C:\\Users\\mihai\\AppData\\Roaming\\GMotion")),
            )
            .into(),
        );
        ui.set_arata_despre(true);
    }
    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    fereastra.draw_if_needed(|rd| {
        rd.render(&mut buf, w as usize);
    });
    // dupa primul cadru coloanele au latimea adevarata: ca in aplicatie
    // (`changed coloane-wrap`), lista si previzualizarea se refac la ea.
    // Fara asta, numele obiectelor ies taiate la cateva litere, fiindca
    // bugetul de caractere s-a calculat pe o coloana de latime zero.
    incarca_lista(
        &ui,
        &AntetLista {
            servere: &server,
            in_plan: lista.in_plan().len(),
        },
        lista,
    );
    if let Some((sursa, tinta, setari)) = app.texte_obiect() {
        incarca_previzualizare(&ui, sursa, tinta, &setari);
    }
    // `--meniu-mai`: meniul „..." deschis, cu un clic adevarat pe buton
    if a.iter().any(|x| x == "--meniu-mai") {
        use slint::platform::{PointerEventButton, WindowEvent};
        let position = slint::LogicalPosition::new(ui.get_x_mai(), ui.get_y_mai());
        fereastra.dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        fereastra.dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
    }
    fereastra.request_redraw();
    fereastra.draw_if_needed(|rd| {
        rd.render(&mut buf, w as usize);
    });
    let mut img = image::RgbaImage::new(w, h);
    for (i, p) in buf.iter().enumerate() {
        img.put_pixel(
            i as u32 % w,
            i as u32 / w,
            image::Rgba([p.red, p.green, p.blue, p.alpha]),
        );
    }
    img.save(&a[4]).expect("PNG-ul nu se scrie");
    println!(
        "{} obiecte, {} vizibile -> {}",
        lista.obiecte().len(),
        lista.vizibile().len(),
        a[4]
    );
}
