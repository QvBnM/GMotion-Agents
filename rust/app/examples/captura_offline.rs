//! Fotografiaza editorul spatiului offline (etapa 46) pe drumul adevarat:
//! doua perechi comparate prin `Stare::compara_offline`, spatiul pregatit pe
//! firul offline, tabul celei de-a doua deschis. Bara arata sesiunile offline.
//!
//!   cargo run --release -p gmotion-app --example captura_offline -- \
//!       iesire.png [--latime 1440] [--inaltime 900] [--ales N] [--lata]
use std::rc::Rc;

use gmotion_fereastra::{aplica_tema, incarca_editor, AntetEditor, EditorDiferente};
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

const RAPORT_BEFORE: &str = "CREATE PROCEDURE dbo.uspRaportLunar\n    @luna INT,\n    @an   INT\nAS\nBEGIN\n    SET NOCOUNT ON;\n    SELECT l.id, l.valoare, l.data\n    FROM dbo.Linii AS l\n    WHERE l.luna = @luna AND l.an = @an\n    ORDER BY l.data;\nEND";
const RAPORT_AFTER: &str = "CREATE OR ALTER PROCEDURE dbo.uspRaportLunar\n    @luna INT,\n    @an   INT,\n    @doar_vizibile BIT = 1\nAS\nBEGIN\n    SET NOCOUNT ON;\n    SELECT l.id, l.valoare, l.data\n    FROM dbo.Linii AS l\n    WHERE l.luna = @luna AND l.an = @an\n      AND l.sters = 0\n    ORDER BY l.data DESC;\nEND";
const FACTURA_BEFORE: &str = "CREATE PROCEDURE dbo.uspFactura\n    @id INT\nAS\nBEGIN\n    SET NOCOUNT ON;\n    DECLARE @total MONEY;\n    SELECT @total = SUM(p.valoare)\n    FROM dbo.Pozitii AS p\n    WHERE p.factura = @id;\n    UPDATE dbo.Facturi SET total = @total WHERE id = @id;\nEND";
const FACTURA_AFTER: &str = "CREATE PROCEDURE dbo.uspFactura\n    @id INT,\n    @cu_tva BIT = 0\nAS\nBEGIN\n    SET NOCOUNT ON;\n    DECLARE @total MONEY;\n    SELECT @total = SUM(p.valoare * CASE WHEN @cu_tva = 1 THEN 1.19 ELSE 1 END)\n    FROM dbo.Pozitii AS p\n    WHERE p.factura = @id AND p.anulata = 0;\n    UPDATE dbo.Facturi SET total = @total, calculat = SYSDATETIME() WHERE id = @id;\nEND";

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let iesire = a
        .get(1)
        .expect("folosire: captura_offline iesire.png")
        .clone();
    let arg = |n: &str, d: u32| {
        a.iter()
            .position(|x| x == n)
            .and_then(|i| a.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let (w, h) = (arg("--latime", 1440), arg("--inaltime", 900));
    let limba = gmotion_core::Limba::Engleza;

    let d = std::env::temp_dir().join(format!("gmotion-captura-spatiu-{}", std::process::id()));
    let sesiuni =
        gmotion_platforma::Sesiuni::in_director(modul::NUME, d.join("sesiuni")).expect("sesiunile");
    let mut c = gmotion_fereastra::model_conectare::Conectare::noua();
    c.limba = limba;
    let mut s = gmotion_app::stare::Stare::noua(c, sesiuni);
    s.meniu.sari_intrarea();
    let asteapta = |s: &mut gmotion_app::stare::Stare| {
        s.perechea.termina_scrierile();
        s.verifica_lucrarile();
    };
    s.offline = true;
    s.compara_offline(RAPORT_BEFORE, RAPORT_AFTER)
        .expect("prima pereche");
    asteapta(&mut s);
    s.offline = true;
    s.perechea.pereche_noua();
    s.compara_offline(FACTURA_BEFORE, FACTURA_AFTER)
        .expect("a doua pereche");
    asteapta(&mut s);
    assert_eq!(
        s.ecran_tinta(),
        gmotion_app::stare::EcranAplicatie::Editor,
        "Compara trebuia sa duca in editor"
    );

    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let editor_ui = EditorDiferente::new().expect("fereastra editorului");
    aplica_tema(&editor_ui, gmotion_fereastra::Mod::Intunecat);
    editor_ui.set_inapoi_la_texte(true);
    gmotion_fereastra::aplica_limba(&editor_ui, limba);
    let activa = s.sesiune_offline_activa();
    let recente = s.conectare.recente.clone();
    let app = s.app.as_mut().expect("spatiul");
    let o = app.obiect().expect("un obiect deschis").clone();
    let model = app.model_editor().expect("modelul editorului");
    gmotion_fereastra::incarca_coloana_lista(&editor_ui, app.lista(), app.arbore());
    gmotion_fereastra::incarca_taburi(&editor_ui, app.taburi(), |_| false);
    incarca_editor(
        &editor_ui,
        &AntetEditor {
            id: &format!("{}/{}.{}", o.baza, o.schema, o.nume),
            schema: &o.schema,
            nume: &o.nume,
            tip: gmotion_core::nume_tip_in(&o.tip, limba),
            sursa_baza: gmotion_app::offline::NUME_BEFORE,
            sursa_server: gmotion_app::offline::SERVER,
            tinta_baza: &o.baza,
            tinta_server: gmotion_app::offline::SERVER,
            stare_obiecte: &format!(
                "object {} of {}",
                app.lista().selectat().map_or(0, |p| p + 1),
                app.lista().vizibile().len()
            ),
            revizuit: o.revizuit,
            in_plan: false,
            generatie: None,
        },
        &model,
    );
    let (editat, _) = app.stare_text_final();
    let (text_sursa, text_final) = app.texte_curente().unwrap_or_default();
    gmotion_fereastra::incarca_editarea(
        &editor_ui,
        &gmotion_fereastra::StareEditare {
            omis: o.omis,
            editat,
            se_poate_anula: app.se_poate_anula(),
            diferenta: app.diferenta_curenta(),
            ghidat: None,
            text_sursa,
            text_final,
            salvat: "",
            probleme: &app.probleme_text_final(),
        },
    );

    // bara: zona offline cu sesiunile ei, randul tabului activ aprins
    let mut meniu = gmotion_app::meniu::Meniu::nou(&[modul::NUME]);
    meniu.sari_intrarea();
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&meniu, limba, &recente);
    let ap = gmotion_fereastra::AreAplicatie::aplicatie(&editor_ui);
    ap.set_zone_bara(lucru);
    ap.set_zone_bara_jos(jos);
    // comutatorul de limba din josul barii: RO | EN, ca in aplicatie
    let etichete: Vec<slint::SharedString> = gmotion_core::Limba::toate()
        .iter()
        .map(|x| slint::SharedString::from(x.nume().to_uppercase()))
        .collect();
    ap.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete)));
    ap.set_limba_aleasa(1);
    // sesiunile offline n-au randuri in bara (etapa 48): zona e aprinsa
    let _ = activa;
    ap.set_zona_activa(gmotion_app::meniu::ID_OFFLINE.into());
    // `--ales N`: obiectul ales in explorer, cu Deschide / + Tab nou sub el
    if a.iter().any(|x| x == "--ales") {
        editor_ui.set_ales_explorer(arg("--ales", 0) as i32);
    }
    // `--lata`: bara cu etichete; altfel stransa, ca in editor
    ap.set_bara_lata(
        a.iter().any(|x| x == "--lata")
            || !gmotion_app::stare::EcranAplicatie::Editor.bara_stransa(false),
    );
    ap.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
        38,
        gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
        false,
        false,
    ));
    ap.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
    editor_ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));

    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
    for _ in 0..2 {
        fereastra.request_redraw();
        fereastra.draw_if_needed(|rd| {
            rd.render(&mut buf, w as usize);
        });
    }
    let mut img = image::RgbaImage::new(w, h);
    for (k, p) in buf.iter().enumerate() {
        img.put_pixel(
            k as u32 % w,
            k as u32 / w,
            image::Rgba([p.red, p.green, p.blue, p.alpha]),
        );
    }
    img.save(&iesire).expect("PNG-ul nu se scrie");
    println!("{iesire} {w}x{h}");
    let _ = std::fs::remove_dir_all(d);
}
