//! Fotografiaza drumul adevarat: lista, apoi editorul **deschis din lista**,
//! prin aceleasi comenzi pe care le trimite binarul.
//!
//! Rostul: captura editorului din `gmotion-fereastra` porneste de la un obiect
//! dat de mana. Aici obiectul vine din lista, prin `Comanda::Deschide`, deci
//! se vede ca rutarea chiar duce unde trebuie.
//!
//!   cargo run --release -p gmotion-app --example captura_flux -- \
//!       instantaneu.json SURSA BAZA iesire-lista.png iesire-editor.png [schema.obiect] [--aplica] [--aplica-nr N]
//!       [--taburi schema.a,schema.b] [--meniu]
use std::rc::Rc;

use gmotion_app::rutare::{Aplicatie, Comanda, Ecran};
use gmotion_db::SursaObiecte;
use gmotion_fereastra::{
    aplica_tema, incarca_editor, incarca_lista, incarca_previzualizare, AntetEditor, AntetLista,
    EditorDiferente, FereastraLista,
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

fn scrie(fereastra: &MinimalSoftwareWindow, w: u32, h: u32, cale: &str) {
    let mut buf = vec![PremultipliedRgbaColor::background(); (w * h) as usize];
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
    img.save(cale).expect("PNG-ul nu se scrie");
}

/// Bara laterala, ca in aplicatie: lista si editorul sunt ecrane de lucru,
/// deci o au; o captura fara ea ar arata alt ecran decat vede omul.
fn bara<T: gmotion_fereastra::AreAplicatie>(
    ui: &T,
    limba: gmotion_core::Limba,
    before: &str,
    after: &str,
) {
    let m = gmotion_app::meniu::Meniu::direct_in_conectare(&[modul::NUME]);
    let (lucru, jos) = gmotion_app::meniu::zone_ui(&m, limba, &[]);
    let ap = ui.aplicatie();
    ap.set_zone_bara(lucru);
    ap.set_zone_bara_jos(jos);
    ap.set_zona_activa(modul::NUME.into());
    ap.set_bara_lata(true);
    ap.set_nucleu_bara(gmotion_fereastra::marca::nucleu(
        38,
        gmotion_fereastra::marca::Poza::la(gmotion_fereastra::marca::T_REPAUS),
        true,
        true,
    ));
    ap.set_sfera_noua_bara(gmotion_fereastra::marca::sfera_noua(26, 0.0));
    ap.set_before_nume(before.into());
    ap.set_after_nume(after.into());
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 6 {
        eprintln!(
            "folosire: captura_flux instantaneu.json SURSA BAZA lista.png editor.png [schema.obiect]"
        );
        std::process::exit(2);
    }
    let mut fisier = gmotion_db::SursaFixture::din_fisier(&a[1]).expect("instantaneul se citeste");
    let server = fisier.descriere();
    let sursa = modul::pregateste(&fisier.obiecte(&a[2]).expect("baza sursa"));
    let tinta = modul::pregateste(&fisier.obiecte(&a[3]).expect("baza tinta"));
    let comparare = modul::compara(&a[2], &sursa, &[(a[3].clone(), tinta.clone())], |_| {});

    let mut app = Aplicatie::noua(
        comparare.randuri,
        sursa,
        // numele bazei trebuie sa fie exact cel din comparare, altfel
        // randurile nu-si mai gasesc obiectele si nu se deschide nimic
        vec![(a[3].clone(), tinta)],
        modul::Revizuire::noua(),
    );
    app.asigura_detalii(0, 40);
    if let Some(cerut) = a.get(6).filter(|x| !x.starts_with("--")) {
        if let Some(p) = (0..app.lista().vizibile().len())
            .find(|&p| app.lista().obiect(p).is_some_and(|o| o.id() == *cerut))
        {
            app.comanda(Comanda::Selecteaza(p));
        }
    }
    // o bifa, ca sa se vada si progresul
    app.comanda(Comanda::ComutaRevizuit);
    app.comanda(Comanda::ComutaRevizuit);

    // `--latime N` / `--inaltime N`: ecranul se fotografiaza si la rezolutii
    // mici (1366x768 e cel mai comun laptop), ca sa se vada ce iese din el
    let numar = |f: &str, implicit: u32| -> u32 {
        a.iter()
            .position(|x| x == f)
            .and_then(|i| a.get(i + 1))
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(implicit)
    };
    let (w, h) = (numar("--latime", 1440), numar("--inaltime", 900));
    // `--limba en`: capturile si in engleza
    let limba = a
        .iter()
        .position(|x| x == "--limba")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| gmotion_fereastra::texte::Limba::din_nume(n))
        .unwrap_or_default();
    let fereastra = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platforma(fereastra.clone()))).expect("platforma");
    let tema = a
        .iter()
        .position(|x| x == "--tema")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| gmotion_fereastra::Mod::din_nume(n))
        .unwrap_or_default();
    let lista_ui = FereastraLista::new().expect("fereastra listei");
    aplica_tema(&lista_ui, tema);
    gmotion_fereastra::aplica_limba(&lista_ui, limba);
    incarca_lista(
        &lista_ui,
        &AntetLista {
            servere: &server,
            in_plan: app
                .lista()
                .obiecte()
                .iter()
                .filter(|o| o.stare.difera())
                .count(),
        },
        app.lista(),
    );
    if let Some((s, t, setari)) = app.texte_obiect() {
        incarca_previzualizare(&lista_ui, s, t, &setari);
    }
    bara(&lista_ui, limba, &a[2], &a[3]);
    lista_ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    scrie(&fereastra, w, h, &a[4]);
    lista_ui.hide().expect("se ascunde");

    // `--taburi a,b`: obiecte deschise intai in taburi fixate (redesign-ul
    // A, randul de taburi apare doar cu ele); apoi obiectul cerut, din nou
    // selectat, se deschide in previzualizare
    if let Some(ids) = a
        .iter()
        .position(|x| x == "--taburi")
        .and_then(|i| a.get(i + 1))
    {
        let cauta = |app: &Aplicatie, id: &str| {
            (0..app.lista().vizibile().len())
                .find(|&p| app.lista().obiect(p).is_some_and(|o| o.id() == id))
        };
        let inapoi = app.lista().selectat();
        for id in ids.split(',') {
            if let Some(p) = cauta(&app, id) {
                app.comanda(Comanda::DeschideInTabNou(Some(p)));
            }
        }
        if let Some(p) = inapoi {
            app.comanda(Comanda::Selecteaza(p));
        }
    }
    // acum chiar comanda de deschidere, ca din interfata
    app.comanda(Comanda::Deschide);
    // optional, dupa obiect: ce s-a facut in editor inainte de poza
    //   --aplica      prima diferenta adusa din sursa
    //   --ghidat      modul ghidat pornit
    //   --editeaza    panoul Baza in editarea de mana
    let are = |f: &str| a.iter().any(|x| x == f);
    if are("--aplica") {
        app.comanda(Comanda::AplicaDiferenta(Some(0)));
    }
    //   --aplica-nr N  diferenta N (de la 1, ca in editor), si editorul se
    //                  deschide pe ea
    if let Some(n) = a
        .iter()
        .position(|x| x == "--aplica-nr")
        .and_then(|i| a.get(i + 1))
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|&n| n > 0)
    {
        app.comanda(Comanda::MergiLaDiferenta(n - 1));
        app.comanda(Comanda::AplicaDiferenta(Some(n - 1)));
    }
    //   --text-final CALE  textul final scris de mana, din fisier (etapa 26)
    if let Some(cale) = a
        .iter()
        .position(|x| x == "--text-final")
        .and_then(|i| a.get(i + 1))
    {
        let text = std::fs::read_to_string(cale).expect("textul final");
        let id = app.id_obiect().expect("obiect deschis");
        app.comanda(Comanda::SalveazaText {
            id,
            text: gmotion_core::pregateste_afisare(&text),
        });
    }
    if are("--ghidat") {
        app.comanda(Comanda::PornesteGhidat);
    }
    assert_eq!(
        app.ecran(),
        Ecran::Editor,
        "Deschide trebuia sa duca in editor"
    );
    let editor_ui = EditorDiferente::new().expect("fereastra editorului");
    aplica_tema(&editor_ui, tema);
    gmotion_fereastra::aplica_limba(&editor_ui, limba);
    let o = app.obiect().expect("un obiect deschis").clone();
    let model = app.model_editor().expect("modelul editorului");
    // coloana din stanga: lista stransa, ca in aplicatie; `--dreapta` /
    // `--banda` o arata mutata pe dreapta sau stransa ca banda (etapa 16)
    editor_ui.set_lista_dreapta(a.iter().any(|x| x == "--dreapta"));
    editor_ui.set_lista_banda(a.iter().any(|x| x == "--banda"));
    // `--fara-lista`: coloana ascunsa (Ctrl B pana la capat)
    if a.iter().any(|x| x == "--fara-lista") {
        editor_ui.set_latime_lista(0.0);
    }
    gmotion_fereastra::incarca_coloana_lista(&editor_ui, app.lista(), app.arbore());
    gmotion_fereastra::incarca_taburi(&editor_ui, app.taburi(), |_| false);
    incarca_editor(
        &editor_ui,
        &AntetEditor {
            id: &format!("{}/{}.{}", o.baza, o.schema, o.nume),
            schema: &o.schema,
            nume: &o.nume,
            tip: gmotion_core::nume_tip_in(&o.tip, limba),
            sursa_baza: &a[2],
            sursa_server: &server,
            tinta_baza: &a[3],
            tinta_server: &server,
            stare_obiecte: &format!(
                "obiectul {} din {} nerevizuite",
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
            ghidat: app
                .ghidat()
                .map(|g| (g.din_sursa, g.aplicate, g.sarite, g.terminat)),
            text_sursa,
            text_final,
            salvat: if editat {
                "Modificarile se salveaza singure, ultima data la 14:52"
            } else {
                ""
            },
            probleme: &app.probleme_text_final(),
        },
    );
    editor_ui.set_editeaza_mod(are("--editeaza"));
    //   --verificare TEXT  mesajul serverului, pus de mana: pe o masina fara
    //                      SQL Server, doar ca sa se vada cum arata
    if let Some(text) = a
        .iter()
        .position(|x| x == "--verificare")
        .and_then(|i| a.get(i + 1))
    {
        editor_ui.set_verificare_text(text.as_str().into());
        editor_ui.set_verificare_ok(false);
    }
    bara(&editor_ui, limba, &a[2], &a[3]);
    // aceeasi regula ca aplicatia: in editor bara laterala e stransa
    gmotion_fereastra::AreAplicatie::aplicatie(&editor_ui)
        .set_bara_lata(!gmotion_app::stare::EcranAplicatie::Editor.bara_stransa(false));
    editor_ui.show().expect("se arata");
    fereastra.set_size(slint::PhysicalSize::new(w, h));
    // `--meniu`: meniul „..." deschis, apasat ca de mouse
    if are("--meniu") {
        use slint::platform::{PointerEventButton, WindowEvent};
        fereastra.draw_if_needed(|_| {});
        let position = slint::LogicalPosition::new(editor_ui.get_x_mai(), editor_ui.get_y_mai());
        let w = editor_ui.window();
        w.dispatch_event(WindowEvent::PointerMoved { position });
        w.dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        w.dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
    }
    scrie(&fereastra, w, h, &a[5]);

    println!(
        "{} -> {} ({} si {})",
        o.id(),
        if app.ecran() == Ecran::Editor {
            "editor"
        } else {
            "lista"
        },
        a[4],
        a[5]
    );
}
