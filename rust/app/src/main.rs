//! Binarul cu interfata: `gmotion-ui`.
//!
//! **Se strica astfel:** fereastra nu porneste pe o masina fara GPU, sau
//! comenzile ajung in alta stare decat ce se vede. Prima se rezolva cu
//! randarea software a lui Slint; a doua, tinand starea in `rutare` si
//! pornirea in `pornire`, amandoua testate fara fereastra — aici raman doar
//! desenul si legaturile.
//!
//! Pornit fara argumente, incepe cu ecranul de conectare. Pentru probe si
//! capturi se poate da sursa de la inceput:
//!
//!   gmotion-ui --sursa instantaneu.json --referinta Referinta --baza Client1
//!
//! Modul ferestrei (acelasi pe toate ecranele): `--tema intunecat|luminos`.

// Aplicatie grafica pe Windows: fara consola neagra la dublu clic. Din cmd,
// `main` se leaga de consola parintelui (`monitor::leaga_consola_parinte`).
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(all(windows, target_env = "msvc"))]
mod win7;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gmotion_app::memorie::Memorie;
use gmotion_app::pornire;
use gmotion_app::rutare::{Comanda, Ecran};
use gmotion_app::stare::{self, EcranAplicatie, Progres, Stare};
use gmotion_fereastra::dublu_clic::DubluClic;
use gmotion_fereastra::model_conectare::Conectare;
use gmotion_fereastra::model_lista::{FiltruRevizuire, Stare as StareObiect};
use gmotion_fereastra::{
    aplica_tema, goleste_previzualizarea, incarca_conectare, incarca_deploy, incarca_editarea,
    incarca_editor, incarca_jurnal, incarca_lista, incarca_previzualizare, AntetEditor, AntetLista,
    Aplicatie, AreAplicatie, EditorDiferente, FereastraConectare, FereastraCurand, FereastraDeploy,
    FereastraIntrare, FereastraLista, FereastraOffline, FereastraSesiuni, Mod, StareEditare,
};
use gmotion_modul_diff_obiecte as modul;
use slint::ComponentHandle;

/// Ce scrie `gmotion-ui --help`. Pana la auditul 2026-11-23 binarul n-avea
/// `--help` si inghitea in tacere orice argument scris gresit: un `--tena`
/// pornea fereastra ca si cum nimic nu s-ar fi intamplat (C-S7).
const AJUTOR_CLI: &str = "\
gmotion-ui — comparare si deploy de obiecte SQL Server, cu fereastra.

Folosire:
  gmotion-ui [optiuni]

Optiuni:
  --sursa <CALE>        porneste de la un instantaneu `.json`, fara server
  --referinta <BAZA>    baza martor, cu --sursa si --baza: compara direct
  --baza <BAZA>         baza modificata, cu --sursa si --referinta
  --previzualizare      instantaneul sintetic din instalare, fara server
  --tema <intunecat|luminos>
  --limba <ro|en>
  --fps                 monitorul de cadre (cadre/s, cel mai lung cadru);
                        la fel cu variabila GMOTION_FPS=1
  --gpu                 desenarea pe placa video (OpenGL), in locul celei
                        software; la fel cu GMOTION_GPU=1. Daca nu porneste
                        (RDP, driver vechi), ramane cea software
  -h, --help            textul asta

Fara optiuni porneste ecranul de conectare. Tema si limba se tin minte
intre porniri; optiunea le schimba doar pentru rularea asta.
Tot ce face fereastra se poate face si din `gmotion` (linia de comanda).
";

/// Optiunile pe care le stie binarul. Un argument care nu e aici si nu e
/// valoarea uneia dintre ele e o greseala de scriere, si se spune.
const OPTIUNI: [&str; 9] = [
    "--fps",
    "--gpu",
    "--sursa",
    "--referinta",
    "--baza",
    "--previzualizare",
    "--tema",
    "--limba",
    "--ajutor",
];

/// Argumentele care nu sunt recunoscute. Valoarea unei optiuni cu valoare nu
/// se numara: vine imediat dupa ea.
fn argumente_necunoscute() -> Vec<String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let cu_valoare = ["--sursa", "--referinta", "--baza", "--tema", "--limba"];
    let mut rele = Vec::new();
    let mut i = 0;
    while i < a.len() {
        let x = &a[i];
        if cu_valoare.contains(&x.as_str()) {
            i += 2;
            continue;
        }
        if !OPTIUNI.contains(&x.as_str()) && x != "-h" && x != "--help" {
            rele.push(x.clone());
        }
        i += 1;
    }
    rele
}

/// Ce intoarce: ceasul (de tinut in viata) si ce are de facut la fiecare
/// eveniment al ferestrei. Filtrul de evenimente winit e **unul singur** pe
/// fereastra (`on_winit_window_event` il inlocuieste pe cel dinainte), deci
/// monitorul nu si-l pune singur: il cheama filtrul pus in `ruleaza`, cel
/// care prinde si tragerea fisierelor.
type Monitor = (
    slint::Timer,
    Rc<dyn Fn(&slint::winit_030::winit::event::WindowEvent)>,
);

/// Monitorul de cadre (`gmotion_app::cadre`): momentele vin din winit, prin
/// filtrul de evenimente al ferestrei — fiecare eveniment (lucrul lui) si
/// fiecare `RedrawRequested` (desenarea). Nu provoaca nicio desenare: in
/// repaus nu e niciun cadru si nu se scrie nimic. O data pe secunda, daca s-a
/// desenat ceva, secunda intra in rezumatul diagnosticului; cu `--fps`,
/// textul ajunge si in fereastra si in jurnal (`gmotion::cadre`).
fn porneste_monitorul_cadre(aplicatie: &Aplicatie, stare: &Rc<RefCell<Stare>>) -> Monitor {
    use slint::winit_030::winit;
    let argumente: Vec<String> = std::env::args().collect();
    let variabila = std::env::var("GMOTION_FPS").ok();
    // cadrele se masoara mereu, pentru rezumatul diagnosticului; `--fps`
    // le arata doar si in fereastra, si scrie fiecare secunda in jurnal
    let arata = gmotion_app::cadre::cerut(&argumente, variabila.as_deref());
    // pe firul ferestrei; un `thread_local`, ca apelul pus in coada buclei
    // (`invoke_from_event_loop` cere `Send`) sa nu care nimic cu el
    thread_local! {
        static STATISTICA: RefCell<gmotion_app::cadre::StatisticaCadre> =
            RefCell::new(gmotion_app::cadre::StatisticaCadre::default());
    }
    // Sfarsitul unui eveniment / al desenarii: primul dintre urmatorul
    // eveniment al ferestrei si un apel pus in coada buclei (care ruleaza
    // dupa ce winit a terminat ce avea in mana, inainte de orice asteptare).
    let sfarsit = || {
        let cadru = STATISTICA.with_borrow_mut(|st| {
            let acum = std::time::Instant::now();
            st.eveniment_sfarsit(acum);
            st.dupa(acum)
        });
        noteaza_cadrul(cadru);
    };
    let pe_eveniment: Rc<dyn Fn(&winit::event::WindowEvent)> = Rc::new(move |ev| {
        let cadru = STATISTICA.with_borrow_mut(|st| {
            let acum = std::time::Instant::now();
            st.eveniment_sfarsit(acum);
            let cadru = st.dupa(acum);
            if matches!(ev, winit::event::WindowEvent::RedrawRequested) {
                st.inainte(acum);
            } else {
                st.eveniment_inceput(acum);
            }
            cadru
        });
        noteaza_cadrul(cadru);
        let _ = slint::invoke_from_event_loop(sfarsit);
    });
    aplicatie
        .global::<gmotion_fereastra::Cadre>()
        .set_arata(arata);
    let a = aplicatie.as_weak();
    let stare = stare.clone();
    let ceas = slint::Timer::default();
    ceas.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(1),
        move || {
            let Some(r) = STATISTICA.with_borrow_mut(|st| st.incheie(std::time::Instant::now())) else {
                return;
            };
            DIAG.with_borrow_mut(|d| d.cadre(&r));
            if !arata {
                return;
            }
            let limba = stare.borrow().conectare.limba;
            tracing::info!(target: "gmotion::cadre", cadre = r.cadre, p99_ms = format!("{:.1}", r.p99_ms), peste_16_7 = r.peste_prag, cel_mai_lung_ms = format!("{:.1}", r.cel_mai_lung_ms), mediu_ms = format!("{:.1}", r.mediu_ms), pe_secunda = format!("{:.0}", r.pe_secunda), "cadre");
            if let Some(a) = a.upgrade() {
                let g = a.global::<gmotion_fereastra::Cadre>();
                let text: slint::SharedString = r.text(limba).into();
                if g.get_text() != text || g.get_lent() != r.lent() {
                    // textul nou provoaca un cadru: al monitorului, nu se numara
                    STATISTICA.with_borrow_mut(|st| st.ignora_urmatorul());
                    g.set_text(text);
                    g.set_lent(r.lent());
                }
            }
        },
    );
    (ceas, pe_eveniment)
}

fn main() {
    // calea exe-ului, cat inca e cea adevarata: dupa actualizare, pe Linux,
    // `current_exe` arata `.vechi` (K-PLATFORMA-7)
    gmotion_app::actualizare::retine_calea();
    gmotion_app::monitor::leaga_consola_parinte();
    if std::env::args().any(|a| a == "--help" || a == "-h" || a == "--ajutor") {
        print!("{AJUTOR_CLI}");
        return;
    }
    let rele = argumente_necunoscute();
    if !rele.is_empty() {
        eprintln!("Nu cunosc: {}\n", rele.join(", "));
        eprint!("{AJUTOR_CLI}");
        std::process::exit(2);
    }
    // mesaj de om la iesirea de erori, nu un `Debug` al tipului de eroare:
    // asta e tot ce vede cineva care porneste gresit aplicatia
    if let Err(e) = ruleaza() {
        eprintln!("{e}");
        tracing::error!(target: "gmotion::app", eroare = %e, "pornirea a esuat");
        gmotion_app::monitor::arata_eroare_pornire(&gmotion_app::monitor::mesaj_eroare_pornire(
            &e,
            JURNAL.get().map(|p| p.as_path()),
        ));
        // `exit` nu ruleaza nimic la iesire: jurnalul tamponat intai pe disc
        gmotion_platforma::jurnal::goleste_fisierul();
        std::process::exit(1);
    }
    gmotion_platforma::jurnal::goleste_fisierul();
}

/// Calea jurnalului sesiunii, pentru fereastra de eroare de la pornire.
static JURNAL: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

fn argument(nume: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == nume)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

/// Ultima actiune a utilizatorului, pentru ceasul de garda: daca interfata
/// ingheata, jurnalul spune dupa ce.
static ULTIMA_ACTIUNE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// Cand a batut ultima data ceasul firului de interfata (ms de la pornire).
static BATAIE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Ceasul de garda: un fir care se uita daca firul interfetei mai bate. Pe
/// Windows o fereastra care nu raspunde ~5 s e omorata de sistem
/// (-805306369, 2026-11-25) si jurnalul nu spunea nimic; acum spune cat a
/// stat si dupa ce actiune.
fn porneste_garda(pornire: Instant) {
    use std::sync::atomic::Ordering;
    let _ = std::thread::Builder::new()
        .name("garda-interfata".into())
        .spawn(move || {
            // ultima bataie dinainte de blocajul raportat
            let mut raportat: Option<u64> = None;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let acum = pornire.elapsed().as_millis() as u64;
                let ultima = BATAIE_MS.load(Ordering::Relaxed);
                let stat = acum.saturating_sub(ultima);
                if stat > PRAG_INGHETARE_MS && raportat.is_none() {
                    tracing::error!(target: "gmotion::app", ms = stat, dupa = %ultima_actiune(), "interfata nu raspunde");
                    raportat = Some(ultima);
                } else if stat <= PRAG_INGHETARE_MS {
                    if let Some(de_la) = raportat.take() {
                        // de la ultima bataie dinainte la prima de dupa
                        tracing::warn!(target: "gmotion::app", ms_blocat = ultima.saturating_sub(de_la), "interfata raspunde din nou");
                    }
                }
            }
        });
}

/// Cel mult o redesenare a listei la atat, cat fereastra se redimensioneaza
/// (`on_latime_nume_schimbata`): un cadru la 60 Hz ar fi 16 ms, dar o
/// redesenare a listei mari tine mai mult decat un cadru pe o masina slaba.
const PAS_REDIMENSIONARE: std::time::Duration = std::time::Duration::from_millis(50);

/// De la cat timp fara bataie se considera ca interfata a inghetat.
const PRAG_INGHETARE_MS: u64 = 2000;

fn ultima_actiune() -> String {
    ULTIMA_ACTIUNE.lock().map(|a| a.clone()).unwrap_or_default()
}

/// Timpul de la pornire, acelasi pentru bataie si pentru cauze.
fn de_la_pornire() -> std::time::Duration {
    static PORNIRE: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    PORNIRE.get_or_init(Instant::now).elapsed()
}

thread_local! {
    /// Diagnosticul (`gmotion_app::diagnostic`), pe firul ferestrei.
    static DIAG: RefCell<gmotion_app::diagnostic::Diagnostic> = RefCell::new(
        gmotion_app::diagnostic::Diagnostic::nou(std::time::Duration::from_millis(BATAIE_INTERVAL_MS)),
    );
}

/// Intervalul ceasului care aduce lucrarile si bate pentru garda.
const BATAIE_INTERVAL_MS: u64 = 120;

/// Un lucru lent cunoscut tocmai s-a terminat: cauza unui eventual sughit.
fn noteaza_cauza(durata: std::time::Duration, text: String) {
    let acum = de_la_pornire();
    // o redesenare din interiorul altui lucru notat nu strica nimic: ramane
    // ultima notata, iar comanda (care o contine) vine dupa ea
    let _ = DIAG.try_with(|d| {
        if let Ok(mut d) = d.try_borrow_mut() {
            d.noteaza_cauza(acum, durata, text);
        }
    });
}

/// Un cadru lung (de la prag in sus) e cauza posibila a unei opriri.
fn noteaza_cadrul(cadru: Option<std::time::Duration>) {
    let Some(d) = cadru.filter(|d| *d >= gmotion_app::diagnostic::PRAG_SUGHIT) else {
        return;
    };
    let acum = de_la_pornire();
    let _ = DIAG.try_with(|g| {
        if let Ok(mut g) = g.try_borrow_mut() {
            g.noteaza_cadru(acum, d);
        }
    });
}

/// Scrie in jurnal ce a gasit diagnosticul la o bataie.
fn scrie_raportul(r: gmotion_app::diagnostic::Raport) {
    use gmotion_app::diagnostic::Raport;
    match r {
        Raport::Oprire { ms } => {
            tracing::debug!(target: "gmotion::diagnostic", ms, dupa = %ultima_actiune(), "interfata oprita");
        }
        Raport::Sughit(s) => {
            tracing::warn!(target: "gmotion::diagnostic", sughit = %s.text(), "sughit: interfata s-a oprit si si-a revenit");
        }
        Raport::Tragere { ms } => {
            tracing::debug!(target: "gmotion::diagnostic", ms, "bucla a stat cat sistemul a tras fereastra; nu e sughit");
        }
        Raport::Somn { ms } => {
            tracing::info!(target: "gmotion::diagnostic", ms, "bucla a stat (somn sau ecran blocat); nu e sughit");
        }
        Raport::Rezumat(z) => {
            tracing::info!(target: "gmotion::diagnostic", rezumat = %z.text(), "rezumat");
        }
    }
}

/// O actiune a utilizatorului (buton, camp, tasta legata), in jurnalul de
/// sesiune: ecranul, numele callback-ului si argumentele (taiate la 200 de
/// caractere; parola nu se scrie niciodata). Cele foarte dese (mouse peste
/// harta) merg la `trace`, ca sa nu ingroape restul.
///
/// Fiecare callback legat o cheama: un buton fara linie in jurnal nu e legat.
fn actiune(ecran: &str, nume: &str, argumente: &str, des: bool) {
    if let Ok(mut u) = ULTIMA_ACTIUNE.lock() {
        *u = format!("{ecran}.{nume}");
    }
    let a: String = argumente.chars().take(200).collect();
    if des {
        tracing::trace!(target: "gmotion::actiuni", ecran, nume, argumente = %a, "actiune");
    } else {
        tracing::info!(target: "gmotion::actiuni", ecran, nume, argumente = %a, "actiune");
    }
}

/// Pune fereastra pe monitorul cursorului, centrata, sau unde a fost lasata
/// data trecuta daca monitorul acela mai exista. Inainte de `show`: Slint o
/// creeaza direct acolo, fara sa sara.
fn pune_geometria(a: &Aplicatie, cfg: &gmotion_platforma::Configurare) {
    use gmotion_app::monitor::{alege_geometria, citeste_sistemul, Dreptunghi};
    let salvata = match cfg.fereastra.as_slice() {
        [x, y, l, i] if *l > 0 && *i > 0 => Some(Dreptunghi {
            x: *x,
            y: *y,
            latime: *l as u32,
            inaltime: *i as u32,
        }),
        _ => None,
    };
    let (monitoare, cursor) = citeste_sistemul();
    let ales = alege_geometria(salvata, &monitoare, cursor);
    tracing::debug!(target: "gmotion::app", monitoare = monitoare.len(), reluata = salvata.is_some(), geometrie = ?ales, "pozitia ferestrei la pornire");
    if let Some(g) = ales {
        a.window()
            .set_size(slint::PhysicalSize::new(g.latime, g.inaltime));
        a.window()
            .set_position(slint::PhysicalPosition::new(g.x, g.y));
    }
    if cfg.fereastra_maximizata {
        a.window().set_maximized(true);
    }
}

/// Cat dureaza trecerea de la un ecran la altul: destul cat sa se vada ca
/// ecranul se schimba pe loc, nu atat cat sa astepti dupa el.
/// Tranzitia dintre ecrane: 0 = fara. Cat tinea, **ambele** ecrane erau
/// vizibile si se desenau complet, cu alfa, la fiecare cadru — adica un cadru
/// plin (12-38 ms software) de fiecare data cand intrai in editor (audit
/// viteza 2026-12-16, K-VIT-RANDARE-2; taiata la cererea lui Mihai).
const DURATA_TRANZITIE_MS: i64 = 0;

/// Butoanele panoului de jurnal: pragul de nivel, exportul intr-un fisier,
/// golirea si inchiderea. „Copiaza" se face in `.slint`, cu un `TextInput`
/// ascuns, ca in editor: clipboard-ul nu trece prin Rust.
fn leaga_jurnalul(a: &Aplicatie, deseneaza: impl Fn() + Clone + 'static) {
    let j = a.global::<gmotion_fereastra::Jurnal>();
    {
        let a = a.as_weak();
        let d = deseneaza.clone();
        j.on_schimba_pragul(move |prag| {
            actiune("jurnal", "prag", &format!("{prag}"), false);
            if let Some(a) = a.upgrade() {
                a.global::<gmotion_fereastra::Jurnal>().set_prag(prag);
            }
            d();
        });
    }
    {
        let a = a.as_weak();
        let d = deseneaza.clone();
        j.on_sterge(move || {
            actiune("jurnal", "sterge", "", false);
            gmotion_platforma::jurnal::goleste();
            if let Some(a) = a.upgrade() {
                a.global::<gmotion_fereastra::Jurnal>()
                    .set_raspuns(Default::default());
            }
            d();
        });
    }
    {
        let a = a.as_weak();
        let d = deseneaza.clone();
        j.on_inchide(move || {
            actiune("jurnal", "inchide", "", false);
            if let Some(a) = a.upgrade() {
                a.global::<gmotion_fereastra::Jurnal>().set_deschis(false);
            }
            d();
        });
    }
    {
        let a = a.as_weak();
        let d = deseneaza.clone();
        j.on_exporta(move || {
            actiune("jurnal", "exporta", "", false);
            let Some(a) = a.upgrade() else { return };
            let g = a.global::<gmotion_fereastra::Jurnal>();
            let limba = gmotion_fereastra::texte::Limba::Romana;
            let t = gmotion_fereastra::texte::texte(limba);
            match scrie_jurnalul(&g.get_text_brut()) {
                Ok(cale) => {
                    tracing::info!(target: "gmotion::app", "jurnalul s-a scris");
                    g.set_raspuns(format!("{} {}", t.jurnal_scris, cale.display()).into());
                }
                Err(e) => {
                    tracing::warn!(target: "gmotion::app", eroare = %e, "jurnalul nu s-a scris");
                    g.set_raspuns(t.jurnal_nescris.into());
                }
            }
            d();
        });
    }
}

/// Scrie liniile aratate intr-un fisier din folderul de date, cu ora in
/// nume: doua exporturi la rand nu se suprascriu.
fn scrie_jurnalul(text: &str) -> Result<std::path::PathBuf, String> {
    let d = gmotion_platforma::cai::director_date().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let cale = d.join(format!(
        "jurnal-{}.txt",
        gmotion_platforma::timp::acum_compact()
    ));
    std::fs::write(&cale, text).map_err(|e| e.to_string())?;
    Ok(cale)
}

/// Pasul actualizarii ca numere pentru bara de progres: cati pasi s-au
/// terminat, din cati, si numele fisierului de acum (`None` la final).
/// Descarcarea e prima jumatate a drumului, inlocuirea a doua.
fn pas_actualizare(
    p: &gmotion_platforma::actualizare::PasActualizare<'_>,
) -> (usize, usize, Option<String>) {
    use gmotion_platforma::actualizare::PasActualizare as P;
    match p {
        P::Descarc { nume, facute, din } => (*facute, din * 2, Some((*nume).to_string())),
        P::Inlocuiesc { nume, facute, din } => (din + facute, din * 2, Some((*nume).to_string())),
        P::Gata { din } => (din * 2, din * 2, None),
    }
}

/// Numarul ecranului din shell pentru decizia luata in `Stare::ecran_tinta`.
/// Singurul loc unde cele doua numerotari se intalnesc.
fn numarul_ecranului(e: EcranAplicatie) -> i32 {
    match e {
        EcranAplicatie::Intrare => FereastraIntrare::ECRAN,
        EcranAplicatie::Curand => FereastraCurand::ECRAN,
        EcranAplicatie::Conectare => FereastraConectare::ECRAN,
        EcranAplicatie::Offline => FereastraOffline::ECRAN,
        EcranAplicatie::Sesiuni => FereastraSesiuni::ECRAN,
        EcranAplicatie::Lista => FereastraLista::ECRAN,
        EcranAplicatie::Editor => EditorDiferente::ECRAN,
        EcranAplicatie::Deploy => FereastraDeploy::ECRAN,
    }
}

/// Face vizibil ecranul `ecran` din fereastra unica. Fereastra nu se
/// inchide si nu se redeschide intre ecrane: ramane pe acelasi monitor, in
/// aceeasi pozitie, iar ecranele trec unul in altul (opacitate,
/// `durata-tranzitie`). Trecerea dintre ecrane are un singur loc, aici.
///
/// Fereastra doar se arata, nu se ascunde niciodata: Slint inchide bucla de
/// evenimente cand nu mai e nicio fereastra vizibila.
///
/// Nimic de aici nu se probeaza pe Linux: capturile randeaza ecranul direct,
/// fara bucla de evenimente, deci nu spun nimic despre pornire, inchidere sau
/// trecerea intre ecrane. Un bug de ciclu de viata se vede doar rulat pe
/// Windows.
fn arata(a: &Aplicatie, ecran: i32) {
    if a.get_ecran() != ecran {
        tracing::debug!(target: "gmotion::app", din = a.get_ecran(), in_ = ecran, "schimb ecranul");
        a.set_ecran(ecran);
    }
    if !a.window().is_visible() {
        let _ = a.show();
    }
}

fn ruleaza() -> Result<(), String> {
    let pornit_la = std::time::Instant::now();
    // jurnalul de sesiune, si in fisier: fiecare actiune, cu durata ei, ca o
    // proba de mana sa se poata trimite si citi dupa
    let cale_jurnal = gmotion_platforma::cai::director_jurnale()
        .ok()
        .and_then(|d| gmotion_platforma::jurnal::porneste_cu_fisier(&d));
    if let Some(c) = &cale_jurnal {
        let _ = JURNAL.set(c.clone());
    }
    match &cale_jurnal {
        Some(cale) => {
            tracing::info!(target: "gmotion::app", fisier = %cale.display(), versiune = env!("CARGO_PKG_VERSION"), "jurnalul sesiunii se scrie in fisier")
        }
        None => gmotion_platforma::jurnal::porneste(),
    }
    let director_date = gmotion_platforma::cai::director_date().ok();
    // scripturile lipite in Kit SQL; `director_date` se muta in desenare
    let dir_lipite = director_date
        .clone()
        .unwrap_or_else(std::env::temp_dir)
        .join("scripturi-lipite");
    // o cadere ajunge si ea in jurnal, cu locul ei, nu doar pe consola
    let vechi = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(target: "gmotion::app", cadere = %info, "aplicatia a cazut");
        // fisierul e tamponat (K-VIT-DATE-4), iar release-ul e `panic = abort`:
        // fara golirea asta, tocmai linia caderii ar ramane nescrisa
        gmotion_platforma::jurnal::goleste_fisierul();
        vechi(info);
        // o cadere pe firul ferestrei inchide aplicatia: fara consola, omul
        // n-ar vedea nimic
        if std::thread::current().name() == Some("main") {
            gmotion_app::monitor::arata_eroare_pornire(
                &gmotion_app::monitor::mesaj_eroare_pornire(
                    &info.to_string(),
                    JURNAL.get().map(|p| p.as_path()),
                ),
            );
        }
    }));
    // Pasii de pornire, cu duratele lor adevarate, in jurnal: cand pornirea
    // se simte lenta, de aici se vede care pas e de vina.
    let masoara = |nume: &'static str, t: std::time::Instant| {
        tracing::debug!(target: "gmotion::app", pas = nume, ms = t.elapsed().as_millis() as u64, "pornire");
    };
    masoara("jurnal", pornit_la);
    let t = std::time::Instant::now();
    let sesiuni =
        gmotion_platforma::Sesiuni::pentru_modul(modul::NUME).map_err(|e| e.to_string())?;
    masoara("sesiuni", t);

    let previzualizare = std::env::args().any(|a| a == "--previzualizare");
    // „--fara-meniu": direct in comparare, pentru cine lucreaza zilnic pe ea
    let fara_meniu = std::env::args().any(|a| a == "--fara-meniu");
    let mut conectare = Conectare::noua();
    // compararile salvate se citesc pe alt fir, dupa primul cadru: citirea
    // tuturor sesiunilor de pe disc tinea fereastra inchisa inainte sa apara
    // ceva (K-VIT-DATE-1). Bara laterala porneste goala.
    conectare.recente = Vec::new();
    conectare.instantaneu = argument("--sursa");
    if previzualizare && conectare.instantaneu.is_none() {
        match stare::cale_previzualizare() {
            Some(c) => conectare.instantaneu = Some(c.display().to_string()),
            None => {
                return Err(
                    "nu gasesc previzualizare.json; ruleaza unelte/genereaza-previzualizare.py"
                        .to_string(),
                )
            }
        }
    }
    if conectare.instantaneu.is_some() {
        if let (Some(r), Some(b)) = (argument("--referinta"), argument("--baza")) {
            conectare.sursa.baza = r;
            conectare.baza.baza = b;
        }
    }

    let t = std::time::Instant::now();
    let registru = {
        let mut r = gmotion_platforma::Registru::nou();
        r.inregistreaza(Box::new(modul::ModulDiffObiecte))
            .map_err(|e| e.to_string())?;
        r
    };
    let module: Vec<String> = registru
        .nume_module()
        .iter()
        .map(|m| m.to_string())
        .collect();
    masoara("module", t);

    let stare = Rc::new(RefCell::new(Stare::noua(conectare, sesiuni)));
    stare.borrow_mut().porneste_recente();
    {
        let nume: Vec<&str> = module.iter().map(String::as_str).collect();
        let m = &mut stare.borrow_mut().meniu;
        *m = if fara_meniu || previzualizare {
            gmotion_app::meniu::Meniu::direct_in_conectare(&nume)
        } else {
            gmotion_app::meniu::Meniu::nou(&nume)
        };
    }

    // o singura fereastra; ecranele sunt in ea (vezi `arata`)
    // `--gpu`: desenarea pe placa video (etapa 33). Implicit ramane cea
    // software, care merge si pe RDP fara placa video (decizia din JURNAL),
    // **aleasa explicit**: lasat singur, Slint ia femtovg cand e compilat
    // (`cadre::randarea`). Daca placa video nu porneste, tot software.
    {
        let argumente: Vec<String> = std::env::args().collect();
        let variabila = std::env::var("GMOTION_GPU").ok();
        let ceruta = gmotion_app::cadre::randarea(gmotion_app::cadre::gpu_cerut(
            &argumente,
            variabila.as_deref(),
        ));
        let alege = |r: &str| {
            slint::BackendSelector::new()
                .backend_name("winit".into())
                .renderer_name(r.into())
                .select()
        };
        match alege(ceruta) {
            Ok(()) => {
                tracing::info!(target: "gmotion::app", randare = ceruta, "randarea ferestrei")
            }
            Err(e) => {
                tracing::warn!(target: "gmotion::app", randare = ceruta, eroare = %e, "randarea ceruta nu porneste; desenez software");
                if let Err(e) = alege("software") {
                    tracing::warn!(target: "gmotion::app", eroare = %e, "nici randarea software nu se alege; ramane cea implicita");
                }
            }
        }
    }
    let t = std::time::Instant::now();
    let aplicatie = Aplicatie::new().map_err(|e| e.to_string())?;
    masoara("interfata", t);
    let conectare_ui = FereastraConectare::din(&aplicatie);
    gmotion_fereastra::leaga_scara(&conectare_ui);
    let lista_ui = FereastraLista::din(&aplicatie);
    let editor_ui = EditorDiferente::din(&aplicatie);
    let deploy_ui = FereastraDeploy::din(&aplicatie);
    let meniu_ui = FereastraIntrare::din(&aplicatie);
    let curand_ui = FereastraCurand::din(&aplicatie);
    let offline_ui = FereastraOffline::din(&aplicatie);
    let sesiuni_ui = FereastraSesiuni::din(&aplicatie);
    // monitorul de cadre: masoara mereu (diagnosticul); se arata doar cu
    // `--fps` sau GMOTION_FPS=1.
    // Filtrul de evenimente se pune o singura data, mai jos, fiindca il
    // foloseste si tragerea fisierelor peste fereastra.
    let monitor_cadre = porneste_monitorul_cadre(&aplicatie, &stare);
    // actualizarea: verificarea porneste acum, pe alt fir, si nu tine intrarea
    let (reporneste, reface_actualizarea) = leaga_actualizarea(&aplicatie);
    // configurarea: un fisier stricat nu opreste fereastra, dar se spune
    let t = std::time::Instant::now();
    let cale_cfg = gmotion_platforma::cai::cale_configurare().ok();
    let cfg = stare::citeste_configurarea(cale_cfg.as_deref());
    masoara("configurare", t);
    // setarile din configurare care schimba comportamentul (F-B5)
    stare.borrow_mut().conectare.timeout_conectare_s = Some(cfg.timeout_conectare_s);
    stare.borrow_mut().conectare.paralelism_citire = Some(cfg.paralelism_citire);
    stare.borrow_mut().uneste_implicit = cfg.uneste_cursor;
    // plierea liniilor identice: ce s-a ales ultima data (implicit, tot codul)
    editor_ui.set_pliaza_identicul(cfg.pliaza_identicul);
    pune_geometria(&aplicatie, &cfg);
    // in binar bara de titlu e aprinsa; in teste si in capturi, nu
    aplicatie.set_bara_titlu(true);
    // Bara de titlu proprie: fereastra n-are rama de sistem, deci mutarea,
    // marirea si redimensionarea trec prin Rust. Nimic din asta nu se poate
    // proba pe Linux fara manager de ferestre — se probeaza pe Windows.
    {
        let a = aplicatie.as_weak();
        aplicatie.on_micsoreaza(move || {
            if let Some(a) = a.upgrade() {
                a.window().set_minimized(true);
            }
        });
        let a = aplicatie.as_weak();
        aplicatie.on_comuta_marirea(move || {
            if let Some(a) = a.upgrade() {
                let w = a.window();
                w.set_maximized(!w.is_maximized());
            }
        });
        let a = aplicatie.as_weak();
        aplicatie.on_inchide_fereastra(move || {
            if let Some(a) = a.upgrade() {
                a.window()
                    .dispatch_event(slint::platform::WindowEvent::CloseRequested);
            }
        });
    }
    // la inchidere se tine minte unde a ramas fereastra
    {
        let a = aplicatie.as_weak();
        let cale_cfg = cale_cfg.clone();
        aplicatie.window().on_close_requested(move || {
            if let (Some(a), Some(cale)) = (a.upgrade(), cale_cfg.as_ref()) {
                let w = a.window();
                let (p, m) = (w.position(), w.size());
                let maximizata = w.is_maximized();
                tracing::info!(target: "gmotion::app", x = p.x, y = p.y, latime = m.width, inaltime = m.height, maximizata, "inchid; tin minte locul ferestrei");
                stare::salveaza_in_configurare(cale, "fereastra", |c| {
                    if !maximizata {
                        c.fereastra = vec![p.x, p.y, m.width as i32, m.height as i32];
                    }
                    c.fereastra_maximizata = maximizata;
                });
            }
            slint::CloseRequestResponse::HideWindow
        });
    }

    // modul (intunecat / luminos), acelasi pe toate ecranele: argumentul,
    // altfel ce s-a ales ultima data cu butonul de tema, altfel implicitul
    let mod_ales = match argument("--tema") {
        Some(n) => Mod::din_nume(&n)
            .ok_or_else(|| format!("tema necunoscuta: „{n}”; alege intunecat sau luminos"))?,
        None => Mod::din_nume(&cfg.tema).unwrap_or_default(),
    };
    // limba: din `--limba`, altfel din configurare, altfel implicitul
    let limba_aleasa = match argument("--limba") {
        Some(n) => gmotion_fereastra::texte::Limba::din_nume(&n)
            .ok_or_else(|| format!("limba necunoscuta: {n}; alege ro sau en"))?,
        None => gmotion_fereastra::texte::Limba::din_nume(&cfg.limba).unwrap_or_default(),
    };
    let pune_limba = |l: gmotion_fereastra::texte::Limba| {
        use gmotion_fereastra::texte::Limba;
        let etichete: Vec<slint::SharedString> = Limba::toate()
            .iter()
            .map(|x| slint::SharedString::from(x.nume().to_uppercase()))
            .collect();
        let indice = Limba::toate().iter().position(|x| *x == l).unwrap_or(0) as i32;
        // textele sunt globale pe `Aplicatie`, deci ajunge un ecran; lista
        // de limbi si cea aleasa stau si ele pe shell, fiindca de acolo le
        // ia bara laterala (singurul loc cu comutatorul, 2026-12-05)
        gmotion_fereastra::aplica_limba(&conectare_ui, l);
        let a = gmotion_fereastra::AreAplicatie::aplicatie(&conectare_ui);
        a.set_limbi(slint::ModelRc::new(slint::VecModel::from(etichete.clone())));
        a.set_limba_aleasa(indice);
    };
    pune_limba(limba_aleasa);

    aplica_tema(&conectare_ui, mod_ales);
    aplica_tema(&lista_ui, mod_ales);
    aplica_tema(&editor_ui, mod_ales);
    aplica_tema(&deploy_ui, mod_ales);

    // butonul de tema: schimba modul pe toate ecranele si il tine minte
    // comutatorul de limba: schimba textele pe toate ecranele si le tine minte
    let alege_limba = {
        let c_ui = conectare_ui.as_weak();
        let cale_cfg = cale_cfg.clone();
        Rc::new(move |i: i32| {
            use gmotion_fereastra::texte::Limba;
            let Some(l) = usize::try_from(i)
                .ok()
                .and_then(|i| Limba::toate().get(i).copied())
            else {
                return;
            };
            if let Some(u) = c_ui.upgrade() {
                gmotion_fereastra::aplica_limba(&u, l);
                gmotion_fereastra::AreAplicatie::aplicatie(&u).set_limba_aleasa(i);
            }
            if let Some(cale) = cale_cfg.as_ref() {
                stare::salveaza_in_configurare(cale, "limba", |c| c.limba = l.nume().to_string());
            }
        })
    };

    let alege_tema = {
        let (c_ui, l_ui, e_ui, d_ui) = (
            conectare_ui.as_weak(),
            lista_ui.as_weak(),
            editor_ui.as_weak(),
            deploy_ui.as_weak(),
        );
        let cale_cfg = cale_cfg.clone();
        Rc::new(move |intunecat: bool| {
            let m = if intunecat {
                Mod::Intunecat
            } else {
                Mod::Luminos
            };
            macro_rules! pe_fiecare {
                ($($ui:expr),*) => {$(
                    if let Some(u) = $ui.upgrade() {
                        aplica_tema(&u, m);
                    }
                )*};
            }
            pe_fiecare!(c_ui, l_ui, e_ui, d_ui);
            // Hasura golurilor e o imagine pictata in Rust, nu o culoare din
            // tema: fara asta ramanea cea a modului vechi — dungi intunecate
            // peste codul alb, daca schimbai tema cu editorul deschis
            // (gasit cu capturi la 1366x768, 2026-12-07).
            let tigla = gmotion_fereastra::tigla_hasura(m);
            if let Some(u) = e_ui.upgrade() {
                u.set_tigla_hasura(tigla.clone());
            }
            if let Some(u) = l_ui.upgrade() {
                u.set_tigla_hasura(tigla);
            }
            if let Some(cale) = cale_cfg.as_ref() {
                stare::salveaza_in_configurare(cale, "tema", |c| c.tema = m.nume().to_string());
            }
        })
    };

    // o singura functie de redesenat: altfel un ecran ramane in urma celuilalt
    // N din „Cate N obiecte per fisier": din configurare, schimbabil din ecran
    let cate_per_fisier = Rc::new(std::cell::Cell::new(cfg.obiecte_per_script.max(1)));
    // marca din capul barii (logo-ul D): se roteste incet, mai repede cat e
    // mouse-ul pe dala (`gmotion_app::marca_bara`)
    let marca_bara = {
        let (a1, a2) = (aplicatie.as_weak(), aplicatie.as_weak());
        gmotion_app::marca_bara::MarcaBara::noua(
            move |i| {
                if let Some(a) = a1.upgrade() {
                    a.set_nucleu_bara(i);
                }
            },
            move |i| {
                if let Some(a) = a2.upgrade() {
                    a.set_sfera_noua_bara(i);
                }
            },
        )
    };
    // Fereastra e in fata si nu e acoperita (`Focused` / `Occluded` din
    // winit). `is_visible` spune doar ca fereastra e aratata: una acoperita
    // de alta, sau un RDP neatins, desenau mai departe (audit viteza
    // 2026-12-16, K-VIT-RANDARE-3).
    let fereastra_activa = Rc::new(std::cell::Cell::new(true));
    {
        let m = marca_bara.clone();
        aplicatie.on_marca_hover(move |pe| m.hover(pe));
        // fara mouse, logo-ul se roteste incet (etapa 45); minimizata,
        // ascunsa, acoperita sau in spate, fereastra nu mai deseneaza nimic
        // pentru el
        let a = aplicatie.as_weak();
        let activa = fereastra_activa.clone();
        marca_bara.porneste_rotirea(move || {
            activa.get()
                && a.upgrade().is_some_and(|a| {
                    let w = a.window();
                    w.is_visible() && !w.is_minimized()
                })
        });
    }
    let deseneaza_brut = {
        // **`Memorie`, nu `Cell` gol.** `deseneaza` se cloneaza la fiecare
        // legare de callback, iar un `Cell` captat se copiaza cu clona:
        // fiecare buton ar desena cu memoria lui, pornita de la zero. Vezi
        // `gmotion_app::memorie`.
        let limba_textelor = Memorie::noua(None::<gmotion_core::Limba>);
        let progres_aratat = Memorie::noua(false);
        // ecranul aratat la redesenarea trecuta: la schimbare, bara laterala
        // se aseaza din nou dupa regula (`Meniu::aseaza_bara_pentru`)
        let ecran_aratat = Memorie::noua(None::<EcranAplicatie>);
        let banda_vazuta = Memorie::noua(0u64);
        let stare = stare.clone();
        let cate_per_fisier = cate_per_fisier.clone();
        let (c_ui, l_ui, e_ui, d_ui, m_ui, cu_ui, o_ui, s_ui) = (
            conectare_ui.as_weak(),
            lista_ui.as_weak(),
            editor_ui.as_weak(),
            deploy_ui.as_weak(),
            meniu_ui.as_weak(),
            curand_ui.as_weak(),
            offline_ui.as_weak(),
            sesiuni_ui.as_weak(),
        );
        // cerul se face o data per marime de fereastra, nu pe cadru
        let cer_facut = Memorie::noua((0u32, 0u32));
        let marca_bara = marca_bara.clone();
        let reface_actualizarea = reface_actualizarea.clone();
        move || {
            // o redesenare cheama uneori alta din interiorul ei: un `changed`
            // din `.slint` (latimea de wrap) se declanseaza cand Rust citeste
            // proprietatea. Cu `borrow_mut`, aplicatia cadea („RefCell already
            // borrowed", proba pe Windows 2026-11-19); acum a doua se renunta:
            // cea in curs deseneaza oricum starea de acum. Singurul drum
            // cunoscut (wrap-ul) e amanat cu un Timer, deci nu se pierde nimic.
            let Ok(mut s) = stare.try_borrow_mut() else {
                gmotion_app::diagnostic::numara(
                    gmotion_app::diagnostic::Contor::ImprumutRedesenare,
                );
                tracing::debug!(target: "gmotion::app", dupa = %ultima_actiune(), "redesenare ceruta din alta redesenare; sarita");
                return;
            };
            let (
                Some(c_ui),
                Some(l_ui),
                Some(e_ui),
                Some(d_ui),
                Some(m_ui),
                Some(cu_ui),
                Some(o_ui),
            ) = (
                c_ui.upgrade(),
                l_ui.upgrade(),
                e_ui.upgrade(),
                d_ui.upgrade(),
                m_ui.upgrade(),
                cu_ui.upgrade(),
                o_ui.upgrade(),
            )
            else {
                return;
            };
            // Jurnalul, cat panoul e deschis: el sta peste orice ecran, deci
            // se incarca inainte de ramurile pe ecrane (care ies cu `return`).
            // Inchis, nu costa nimic.
            {
                let j = c_ui.aplicatie().global::<gmotion_fereastra::Jurnal>();
                if j.get_deschis() {
                    incarca_jurnal(&j, &gmotion_platforma::jurnal::linii(0).0);
                }
            }
            // Felul compararii cerut de zona aleasa se pune **inainte** de
            // orice ramura: `Stare::ecran_tinta` il citeste, si tot el decide
            // ce ecran se arata mai jos.
            // Kit SQL e un mod al formularului de conectare.
            s.conectare.kit = s.meniu.zona().id == gmotion_app::meniu::ID_KIT;
            let tinta = s.ecran_tinta();
            // Bara laterala se aseaza dupa ecran: stransa in Editor si
            // Deploy, in Lista doar pe fereastra ingusta, lata in rest, pana cand omul apasa butonul de latime
            // (atunci alegerea lui tine pana la urmatoarea schimbare de
            // ecran). Vezi `Meniu::aseaza_bara_pentru`.
            if ecran_aratat.s_a_schimbat(Some(tinta)) {
                s.meniu.ecran_schimbat();
            }
            // pragul il da ecranul; `ingusta` se recalculeaza pe loc
            c_ui.aplicatie().set_prag_ingust(tinta.prag_bara_lata());
            s.meniu
                .aseaza_bara_pentru(tinta.bara_stransa(c_ui.aplicatie().get_ingusta()));
            // limba aleasa ajunge si in textele facute in Rust (conectare,
            // ajutor); comutatorul cheama redesenarea dupa ce o schimba
            let limba = gmotion_fereastra::limba_curenta(&c_ui);
            s.conectare.limba = limba;
            if let Some(c) = s.coloana_noua.take() {
                e_ui.set_latime_lista(c.latime);
                e_ui.set_latime_lista_aleasa(c.latime);
                e_ui.set_lista_fixata(c.fixata);
                e_ui.set_lista_dreapta(c.dreapta);
                e_ui.set_lista_banda(c.banda);
            }
            // ajutorul si „Despre" sunt texte lungi: doar cand se schimba limba
            // (pana pe 2026-11-25 se refaceau la fiecare redesenare)
            if limba_textelor.s_a_schimbat(Some(limba)) {
                c_ui.set_text_ajutor(gmotion_fereastra::ajutor(limba).into());
                l_ui.set_text_ajutor(gmotion_fereastra::ajutor(limba).into());
                let despre = gmotion_fereastra::text_despre(
                    limba,
                    // „GMotion 4.78", nu versiunea pachetului: numarul asta
                    // il vede omul si pe pagina release-ului (Mihai,
                    // 2026-12-17)
                    &gmotion_platforma::actualizare::versiune_curenta().afisata(),
                    cale_jurnal.as_deref(),
                    director_date.as_deref(),
                );
                c_ui.set_text_despre(despre.as_str().into());
                l_ui.set_text_despre(despre.as_str().into());
                let dialoguri = c_ui.aplicatie().global::<gmotion_fereastra::Dialoguri>();
                dialoguri.set_text_ajutor(gmotion_fereastra::ajutor(limba).into());
                dialoguri.set_text_despre(despre.into());
                reface_actualizarea(c_ui.aplicatie());
            }
            // intrarea, o data pe sesiune, si ecranele „in curand" ale
            // zonelor care nu exista inca. Conectarea ramane exact ce era,
            // mai jos.
            if tinta == EcranAplicatie::Intrare {
                // intro-ul isi deseneaza singur cadrele (ceasul de mai jos)
                arata(m_ui.aplicatie(), FereastraIntrare::ECRAN);
                return;
            }
            // bara laterala: aceeasi lista, pe orice ecran de lucru. Se pune
            // si cand s-a pornit cu `--fara-meniu`, altfel bara ar lipsi
            // exact la cine lucreaza zilnic pe comparare.
            {
                let (lucru, jos) =
                    gmotion_app::meniu::zone_ui(&s.meniu, limba, &s.conectare.recente);
                let a = m_ui.aplicatie();
                a.set_zone_bara(lucru);
                a.set_zone_bara_jos(jos);
                // in editorul spatiului offline ramane aprinsa zona offline:
                // sesiunile nu mai au randuri in bara (2026-12-11)
                a.set_zona_activa(if s.lista_sesiuni {
                    gmotion_app::meniu::ID_SESIUNI.into()
                } else {
                    s.meniu.zona().id.clone().into()
                });
                a.set_bara_lata(s.meniu.bara.lata);
                a.set_bara_deschisa(s.meniu.bara.deschisa);
                // starea conexiunii, in bara: numele bazei si becul, pentru
                // fiecare rol. Asa se vede fara sa intri in zona de conexiuni.
                let (b, t) = (&s.conectare.sursa, &s.conectare.baza);
                a.set_before_nume(gmotion_app::meniu::nume_conexiune(b, limba).into());
                // cu mai multe baze modificate incape doar numarul lor, ca
                // in antetul listei de pana acum
                let baze = s.baze();
                // in Kit SQL, After e scriptul, nu o baza
                let in_kit = s.meniu.zona().id == gmotion_app::meniu::ID_KIT;
                let script = match &s.kit_amprenta {
                    Some(Ok(k)) if in_kit => Some(k.nume.clone()),
                    _ => None,
                };
                a.set_after_nume(
                    match baze.as_slice() {
                        _ if in_kit => script.clone().unwrap_or_else(|| {
                            gmotion_app::meniu::nume_conexiune(&Default::default(), limba)
                        }),
                        [] | [_] => gmotion_app::meniu::nume_conexiune(t, limba),
                        multe => format!(
                            "{} {}",
                            multe.len(),
                            s.conectare.limba.alege("baze", "databases")
                        ),
                    }
                    .into(),
                );
                let (b_ok, t_ok) = (
                    gmotion_app::meniu::stare_buna(&b.stare),
                    if in_kit {
                        script.is_some()
                    } else {
                        gmotion_app::meniu::stare_buna(&t.stare)
                    },
                );
                a.set_before_ok(b_ok);
                a.set_after_ok(t_ok);
                marca_bara.conexiuni(b_ok, t_ok);
                marca_bara.scara(a.window().scale_factor());
            }
            if tinta == EcranAplicatie::Curand {
                asigura_cerul(&cu_ui, &cer_facut);
                if let Some(z) = s.meniu.in_curand() {
                    let t = z.texte(limba);
                    cu_ui.set_nume(t.titlu.into());
                    cu_ui.set_explicatie(t.explicatie.into());
                    cu_ui.set_insigna(
                        gmotion_fereastra::texte::insigna_categorie(false, limba).into(),
                    );
                    cu_ui.set_actiune(Default::default());
                } else {
                    // Comparare obiecte fara conexiune: ce se face intai, si
                    // butonul care duce acolo. Fara insigna „in curand":
                    // zona exista, doar ca ii lipseste conexiunea.
                    let t = gmotion_fereastra::texte::texte(limba);
                    cu_ui.set_nume(t.cere_conexiune_titlu.into());
                    cu_ui.set_explicatie(t.cere_conexiune_text.into());
                    cu_ui.set_insigna(Default::default());
                    cu_ui.set_actiune(t.cere_conexiune_buton.into());
                }
                arata(cu_ui.aplicatie(), FereastraCurand::ECRAN);
                return;
            }
            // compararea offline: ecranul lui (etapa 41), doar pentru lipit;
            // Compara duce in editor (etapa 46). Textele lipite traiesc in
            // fereastra; Rust le pune doar cand se deschide o sesiune sau o
            // pereche noua (`de_pus`), altfel ar sterge ce se tasteaza.
            if tinta == EcranAplicatie::Offline {
                let p = &mut s.perechea;
                if let Some((a, b)) = p.de_pus.take() {
                    o_ui.set_sursa(a.into());
                    o_ui.set_tinta(b.into());
                }
                o_ui.set_nume(p.nume.clone().into());
                o_ui.set_eroare(p.eroare.clone().into());
                o_ui.set_se_calculeaza(p.se_pregateste());
                arata(o_ui.aplicatie(), FereastraOffline::ECRAN);
                return;
            }
            // zona de sesiuni: toate compararile salvate, cu progresul lor
            if tinta == EcranAplicatie::Sesiuni {
                if let Some(u) = s_ui.upgrade() {
                    let t = u.aplicatie().global::<gmotion_fereastra::Texte>();
                    u.set_sesiuni(gmotion_fereastra::sesiuni_ui(&s.conectare.recente, &t));
                    arata(u.aplicatie(), FereastraSesiuni::ECRAN);
                }
                return;
            }
            if tinta == EcranAplicatie::Conectare {
                // Cat ruleaza compararea, formularul e blocat si nu se schimba:
                // bataia ceasului (8 pe secunda) pune doar progresul. Pana pe
                // 2026-11-25 refacea tot formularul (listele de baze, jurnalul)
                // si dadea cadre de ~26 ms cat dura compararea.
                let doar_progres = s.rulare.is_some() && progres_aratat.ia();
                progres_aratat.pune(s.rulare.is_some());
                if !doar_progres {
                    arata(c_ui.aplicatie(), FereastraConectare::ECRAN);
                    // „Aceeasi conexiune": ce s-a schimbat la martor ajunge si la
                    // modificata, inainte sa se deseneze
                    s.conectare.sincronizeaza();
                    incarca_conectare(&c_ui, &s.conectare);
                    gmotion_fereastra::incarca_kit(&c_ui, &s.kit_afisat(limba));
                }
                // progresul compararii, cat ruleaza pe alt fir
                match s.rulare.as_ref() {
                    Some(r) => {
                        c_ui.set_ruleaza(true);
                        c_ui.set_progres(r.fractie());
                        c_ui.set_progres_text(r.text_in(limba).into());
                        c_ui.set_progres_timp(r.timp().into());
                        gmotion_fereastra::pune_etape(
                            &c_ui,
                            r.etape(limba)
                                .into_iter()
                                .map(|(nume, durata, stare)| gmotion_fereastra::EtapaUi {
                                    nume: nume.into(),
                                    durata: durata.into(),
                                    stare,
                                })
                                .collect(),
                        );
                    }
                    None => c_ui.set_ruleaza(false),
                }
                return;
            }
            // planul de deploy: se reface cand nu mai e al starii de acum
            {
                // campuri separate, ca sa se poata citi `app` si scrie `deploy`
                let Stare {
                    app,
                    deploy,
                    referinta,
                    ..
                } = &mut *s;
                if let Some(app) = app.as_ref().filter(|a| a.ecran() == Ecran::Deploy) {
                    let acum = gmotion_platforma::timp::acum();
                    gmotion_app::deploy::asigura_planul(deploy, app, referinta, &acum, || {
                        stare::director_deploy(referinta)
                    });
                }
            }
            // referinta cu care a rulat compararea, nu ce scrie acum in
            // formular: formularul se poate schimba intre timp (F-A3)
            // in spatiul offline (etapa 46): partile se numesc Before si
            // After, iar „serverul" e compararea offline
            let spatiu = s.e_spatiul();
            let referinta = if spatiu {
                gmotion_app::offline::NUME_BEFORE.to_string()
            } else {
                s.referinta.clone()
            };
            let bara = s.text_bara_lista(limba);
            let verificare = s.text_verificare(limba);
            let progres = s.progres_recomparare(limba);
            let server = if spatiu {
                gmotion_app::offline::SERVER.to_string()
            } else {
                // „instantaneu SRV" in limba ferestrei (K-UI-11)
                gmotion_app::pornire::sursa_afisata(&s.server, limba)
            };
            // Kit SQL: ce face scriptul in afara compararii de text
            let banda = s.banda_script(limba);
            // banda ascunsa ramane ascunsa doar pana la compararea urmatoare
            if banda_vazuta.s_a_schimbat(s.comparari) {
                l_ui.set_banda_ascunsa(false);
            }
            let app = s.app.as_mut().expect("verificat mai sus");
            // timpii pe bucati (debug): o redesenare lenta spune unde a stat
            let mut bucati = gmotion_app::cadre::Bucati::porneste();
            // restul vin de pe firul de detalii; obiectul selectat le are pe loc
            if let Some(p) = app.lista().selectat() {
                app.asigura_detalii(p, p + 1);
            }
            // ecranul listei (randurile, previzualizarea, panoul de detalii)
            // nu se vede din editor: acolo se refacea degeaba la fiecare clic
            // (2-8 ms aici, etapa 33). Iesirea din editor e tot o comanda,
            // deci il reface atunci, la zi. Orice drum nou care schimba
            // ecranul trece la fel printr-o comanda (deci printr-o
            // redesenare), altfel lista ramane in urma.
            let lista_pe_ecran = app.ecran() != Ecran::Editor;
            if lista_pe_ecran {
                incarca_lista(
                    &l_ui,
                    &AntetLista {
                        servere: &server,
                        in_plan: app.lista().in_plan().len(),
                    },
                    app.lista(),
                );
                gmotion_fereastra::incarca_banda_script(&l_ui, &banda);
            }
            bucati.marcheaza("lista");
            l_ui.set_mesaj_csv(bara.into());
            l_ui.set_recompara_ruleaza(progres.is_some());
            if let Some((text, fractie)) = progres {
                l_ui.set_recompara_text(text.into());
                l_ui.set_recompara_fractie(fractie);
            }
            if lista_pe_ecran {
                match app.texte_obiect() {
                    Some((a, b, setari)) => incarca_previzualizare(&l_ui, a, b, &setari),
                    None => goleste_previzualizarea(&l_ui),
                }
                let mut panou = app.panou_detalii();
                gmotion_fereastra::incarca_detalii(&l_ui, &panou.pentru_fereastra(limba));
            }
            bucati.marcheaza("previzualizare_si_panou");
            // Pictarea editorului e partea care ramane dupa Rust (~12 ms o
            // pictare completa, ~22 ms la schimbarea obiectului, 1920x1080, in
            // container); `examples/masura_ui` o masoara separat.
            if tinta == EcranAplicatie::Editor {
                e_ui.set_inapoi_la_texte(spatiu);
                // luate inainte: cat `app` si `model` sunt imprumutate, `s`
                // nu se mai poate citi
                let pozitie = s.text_pozitie(limba);
                let salvat = s.text_salvat(limba);
                let app = s.app.as_mut().expect("verificat mai sus");
                if let (Some(o), Some(model)) = (app.obiect().cloned(), app.model_editor()) {
                    // dupa `model_editor`: o reconstruire tocmai s-a numarat
                    let refaceri = app.refaceri_model();
                    incarca_editor(
                        &e_ui,
                        &AntetEditor {
                            id: &format!("{}/{}.{}", o.baza, o.schema, o.nume),
                            schema: &o.schema,
                            nume: &o.nume,
                            tip: gmotion_core::nume_tip_in(&o.tip, limba),
                            sursa_baza: &referinta,
                            sursa_server: &server,
                            tinta_baza: &o.baza,
                            tinta_server: &server,
                            stare_obiecte: &pozitie,
                            revizuit: o.revizuit,
                            in_plan: o.in_plan,
                            generatie: Some(refaceri),
                        },
                        &model,
                    );
                    match &verificare {
                        Some((text, bine)) => {
                            e_ui.set_verificare_text(text.as_str().into());
                            e_ui.set_verificare_ok(*bine);
                        }
                        None => e_ui.set_verificare_text(Default::default()),
                    }
                    // blocul lasat de mana in alt loc decat cel sugerat
                    e_ui.set_plasare_text(
                        app.plasat_altundeva()
                            .map(|b| gmotion_fereastra::text_plasat_altundeva(b, limba))
                            .unwrap_or_default()
                            .into(),
                    );
                    bucati.marcheaza("editor");
                    gmotion_fereastra::incarca_coloana_lista(&e_ui, app.lista(), app.arbore());
                    bucati.marcheaza("coloana");
                    gmotion_fereastra::incarca_taburi(&e_ui, app.taburi(), |c| {
                        app.are_text_final(c)
                    });
                    e_ui.set_are_cursor(app.are_cursor());
                    e_ui.set_uneste_cursorul(app.uneste_cursorul());
                    let (editat, _) = app.stare_text_final();
                    let (text_sursa, text_final) = app.texte_curente().unwrap_or_default();
                    // `model` e un `Ref` in celula modelului din `Aplicatie`:
                    // tinut peste o chemare care o imprumuta mutabil, da
                    // panica. Se elibereaza aici, inainte de restul.
                    drop(model);
                    let probleme = app.probleme_text_final();
                    incarca_editarea(
                        &e_ui,
                        &StareEditare {
                            omis: o.omis,
                            editat,
                            se_poate_anula: app.se_poate_anula(),
                            diferenta: app.diferenta_curenta(),
                            ghidat: app
                                .ghidat()
                                .map(|g| (g.din_sursa, g.aplicate, g.sarite, g.terminat)),
                            text_sursa,
                            text_final,
                            salvat: &salvat,
                            probleme: &probleme,
                        },
                    );
                    bucati.marcheaza("editare");
                }
                arata(e_ui.aplicatie(), EditorDiferente::ECRAN);
            } else if tinta == EcranAplicatie::Deploy {
                // bazele se impart cu `Arc`, nu se copiaza: ecranul asta se
                // reface la fiecare redesenare (audit viteza 2026-12-16,
                // K-VIT-UI-3)
                let (sursa, tinte) = app.bazele();
                let texte_finale = app.texte_finale();
                // dupa o scriere reusita, directorul scris; inainte, cel in
                // care se va scrie. Pana la audit se arata mereu al doilea,
                // deci „Deschide folderul" ducea in alta parte.
                let director = s
                    .director_scris()
                    .unwrap_or_else(|| s.director_deploy_curent())
                    .display()
                    .to_string();
                if let Some(st) = s.deploy.as_ref().map(|d| &d.stare) {
                    let e = gmotion_app::deploy::ecran(
                        st,
                        &sursa,
                        &tinte[..],
                        &texte_finale,
                        &director,
                        cate_per_fisier.get(),
                        limba,
                    );
                    incarca_deploy(&d_ui, &e);
                }
                arata(d_ui.aplicatie(), FereastraDeploy::ECRAN);
            } else {
                arata(l_ui.aplicatie(), FereastraLista::ECRAN);
            }
            bucati.scrie();
        }
    };
    // redesenarea, cu timpul ei: peste 100 ms se simte, si intra in jurnal
    // cu ecranul si bucatile; de la 50 ms e cauza unui eventual sughit
    let deseneaza = {
        let stare = stare.clone();
        move || {
            let _ = gmotion_app::cadre::ia_ultimele_bucati();
            let t = std::time::Instant::now();
            deseneaza_brut();
            let durata = t.elapsed();
            let ms = durata.as_millis() as u64;
            if durata >= gmotion_app::diagnostic::PRAG_SUGHIT {
                let ecran = stare
                    .try_borrow()
                    .map(|s| format!("{:?}", s.ecran_tinta()))
                    .unwrap_or_else(|_| "?".into());
                let bucati = gmotion_app::cadre::ia_ultimele_bucati();
                if ms > 100 {
                    gmotion_app::diagnostic::numara(
                        gmotion_app::diagnostic::Contor::RedesenareLenta,
                    );
                    tracing::warn!(target: "gmotion::app", ms, ecran = %ecran, bucati = %bucati, "redesenare lenta");
                }
                noteaza_cauza(durata, format!("redesenare ecran={ecran} {bucati}"));
            } else {
                tracing::trace!(target: "gmotion::app", ms, "redesenare");
            }
        }
    };
    leaga_jurnalul(&aplicatie, deseneaza.clone());

    let salveaza = {
        let stare = stare.clone();
        let e_ui = editor_ui.as_weak();
        // `fundal`: fisierul se citeste, se uneste si se scrie pe alt fir
        // (salvarea amanata, etapa 33); altfel pe loc (deconectare,
        // scripturi scrise, inchidere: dupa ele nu mai e cine sa astepte)
        move |fundal: bool| {
            // coloana listei din editor (etapa 16): starea ei e in fereastra
            let coloana = e_ui.upgrade().map(|u| gmotion_app::rutare::StareColoana {
                latime: u.get_latime_lista_aleasa(),
                fixata: u.get_lista_fixata(),
                dreapta: u.get_lista_dreapta(),
                banda: u.get_lista_banda(),
            });
            if fundal {
                stare.borrow_mut().salveaza_in_fundal(coloana);
            } else {
                stare.borrow_mut().salveaza(coloana);
            }
        }
    };

    let salveaza = Rc::new(salveaza);
    // salvarea dupa o comanda e amanata si grupata (`SalvareAmanata`); cele
    // explicite (deconectare, scripturi scrise, inchidere) raman imediate
    let amanata = Rc::new(std::cell::Cell::new(stare::SalvareAmanata::default()));
    let ceas_salvare = Rc::new(slint::Timer::default());
    let salveaza_acum = {
        let salveaza = salveaza.clone();
        let amanata = amanata.clone();
        let ceas = ceas_salvare.clone();
        Rc::new(move |fundal: bool| {
            ceas.stop();
            let mut a = amanata.get();
            a.facuta();
            amanata.set(a);
            salveaza(fundal);
        })
    };
    let cere_salvarea = {
        let amanata = amanata.clone();
        let ceas = Rc::downgrade(&ceas_salvare);
        let salveaza_acum = salveaza_acum.clone();
        move || {
            let mut a = amanata.get();
            a.cere(std::time::Instant::now());
            amanata.set(a);
            let Some(c) = ceas.upgrade() else { return };
            let (amanata, salveaza_acum) = (amanata.clone(), salveaza_acum.clone());
            // repornit la fiecare cerere: se scrie o data, dupa ultima
            c.start(
                slint::TimerMode::SingleShot,
                stare::AMANARE_SALVARE,
                move || {
                    if amanata
                        .get()
                        .e_timpul(std::time::Instant::now(), stare::AMANARE_SALVARE)
                    {
                        salveaza_acum(true);
                    }
                },
            );
        }
    };
    let salveaza = {
        let s = salveaza_acum.clone();
        Rc::new(move || s(false))
    };

    let comanda = {
        let stare = stare.clone();
        let deseneaza = deseneaza.clone();
        let cere_salvarea = cere_salvarea.clone();
        let lista_slaba = lista_ui.as_weak();
        move |c: Comanda| {
            // mesajul din bara listei („Nu intra in plan", CSV scris) e al
            // comenzii de dinainte: altfel ramanea pe ecran la nesfarsit
            // (F-A16); desenarea il pune din nou daca e inca adevarat
            if let Some(l) = lista_slaba.upgrade() {
                l.set_mesaj_csv("".into());
            }
            let t = std::time::Instant::now();
            let text: String = format!("{c:?}").chars().take(200).collect();
            let schimbat = stare
                .borrow_mut()
                .app
                .as_mut()
                .map(|a| a.comanda(c))
                .unwrap_or(false);
            let ms_comanda = t.elapsed().as_millis() as u64;
            if schimbat {
                cere_salvarea();
            }
            deseneaza();
            let ms = t.elapsed().as_millis() as u64;
            // starea dupa comanda: unde esti si ce e selectat
            let dupa = stare.borrow().app.as_ref().map(|a| {
                format!(
                    "ecran={:?} obiect={:?} vizibile={} din={} diferenta={}",
                    a.ecran(),
                    a.obiect().map(|o| o.cheie()),
                    a.lista().vizibile().len(),
                    a.lista().obiecte().len(),
                    a.diferenta_curenta()
                )
            });
            if t.elapsed() >= gmotion_app::diagnostic::PRAG_SUGHIT {
                noteaza_cauza(
                    t.elapsed(),
                    format!("comanda {text} ms_comanda={ms_comanda}"),
                );
            }
            if ms > 200 {
                gmotion_app::diagnostic::numara(gmotion_app::diagnostic::Contor::ComandaLenta);
                tracing::warn!(target: "gmotion::actiuni", comanda = %text, ms_comanda, ms_total = ms, stare = ?dupa, "comanda lenta");
            } else {
                tracing::debug!(target: "gmotion::actiuni", comanda = %text, ms_comanda, ms_total = ms, stare = ?dupa, "comanda");
            }
        }
    };

    // numele ecranului in jurnal, din numele ferestrei: `lista_ui` -> "lista"
    macro_rules! ecran {
        ($ui:ident) => {
            stringify!($ui).trim_end_matches("_ui")
        };
    }
    // Leaga un callback care doar schimba `Stare`: actiunea in jurnal, corpul,
    // apoi redesenarea. Logica sta in `gmotion_app::stare`, unde se testeaza;
    // aici ramane doar legatura (`arg` = argumentele scrise in jurnal).
    // O captura nu dovedeste ca un buton merge: uneltele de captura pornesc
    // ecranul direct in starea ceruta, iar un comutator nelegat arata perfect.
    // Un buton se probeaza prin handler-ul lui (`on_*`, aici) si printr-un
    // test care il apasa.
    macro_rules! pe_stare {
        ($ui:ident . $on:ident(|$st:ident $(, $a:ident)*| $corp:expr)) => {
            pe_stare!(@ $ui, $on, true, |$st $(, $a)*| $corp)
        };
        // fara argumente in jurnal: parola nu se scrie niciodata
        (secret $ui:ident . $on:ident(|$st:ident $(, $a:ident)*| $corp:expr)) => {
            pe_stare!(@ $ui, $on, false, |$st $(, $a)*| $corp)
        };
        (@ $ui:ident, $on:ident, $cu_arg:expr, |$st:ident $(, $a:ident)*| $corp:expr) => {{
            let s = stare.clone();
            let d = deseneaza.clone();
            $ui.$on(move |$($a),*| {
                let arg = if $cu_arg { format!("{:?}", ($(&$a,)*)) } else { String::new() };
                actiune(ecran!($ui), stringify!($on).trim_start_matches("on_"), &arg, false);
                {
                    let $st = &mut *s.borrow_mut();
                    $corp;
                }
                d();
            });
        }};
    }

    // Comutatorul de limba si butonul de tema: un singur loc, in josul barii
    // laterale (macheta zonelor, 2026-12-05). Pana atunci erau in antetul
    // fiecarui ecran, adica patru locuri pentru acelasi comutator.
    {
        let bara = gmotion_fereastra::AreAplicatie::aplicatie(&conectare_ui);
        let al = alege_limba.clone();
        let d = deseneaza.clone();
        bara.on_alege_limba(move |i| {
            actiune("bara", "alege_limba", &format!("{:?}", (&i,)), false);
            al(i);
            d();
        });
        let a = alege_tema.clone();
        let d = deseneaza.clone();
        bara.on_alege_tema(move |intunecat| {
            actiune("bara", "alege_tema", &format!("{:?}", (&intunecat,)), false);
            a(intunecat);
            // hasura e pictata in culorile modului
            d();
        });
    }

    // --- ecranul de conectare
    {
        pe_stare!(
            conectare_ui.on_server_schimbat(|st, sursa, text| st.server_schimbat(sursa, &text))
        );
        pe_stare!(
            conectare_ui.on_auth_schimbat(|st, sursa, windows| st.auth_schimbat(sursa, windows))
        );
        pe_stare!(conectare_ui
            .on_utilizator_schimbat(|st, sursa, text| st.utilizator_schimbat(sursa, &text)));
        pe_stare!(secret conectare_ui.on_parola_schimbata(|st, sursa, text| st.parola_schimbata(sursa, &text))
        );
        pe_stare!(conectare_ui.on_baza_schimbata(|st, sursa, text| st.baza_schimbata(sursa, &text)));
        pe_stare!(conectare_ui.on_cere_bazele(|st, sursa| st.cere_bazele(sursa)));
        pe_stare!(conectare_ui.on_deconecteaza(|st, sursa| st.deconecteaza_partea(sursa)));
        let timeout = std::time::Duration::from_millis(cfg.timeout_descoperire_ms);
        pe_stare!(conectare_ui.on_cauta_servere(|st, sursa| st.cauta_servere(sursa, timeout)));
        pe_stare!(conectare_ui.on_server_ales(|st, sursa, server| st.server_ales(sursa, &server)));
        pe_stare!(conectare_ui.on_aceeasi_conexiune_comutata(|st| st.comuta_aceeasi_conexiune()));
        pe_stare!(conectare_ui.on_schimba_certificatul(|st| st.comuta_certificatul()));
        // acelasi panou de setari e si pe lista (randul „Configurare" din bara)
        pe_stare!(lista_ui.on_schimba_certificatul(|st| st.comuta_certificatul()));
        // si cel din shell, pe celelalte ecrane (K-UI-3); textul se reface
        // pe loc, panoul e deschis
        {
            let s = stare.clone();
            let c = conectare_ui.as_weak();
            let d = deseneaza.clone();
            conectare_ui
                .aplicatie()
                .global::<gmotion_fereastra::Dialoguri>()
                .on_schimba_certificatul(move || {
                    actiune("shell", "schimba_certificatul", "", false);
                    let cert = {
                        let mut st = s.borrow_mut();
                        st.comuta_certificatul();
                        st.conectare.text_certificat_in(st.conectare.limba)
                    };
                    if let Some(u) = c.upgrade() {
                        u.aplicatie()
                            .global::<gmotion_fereastra::Dialoguri>()
                            .set_certificat(cert.into());
                    }
                    d();
                });
        }
        let d = deseneaza.clone();
        let c_ui = conectare_ui.as_weak();
        conectare_ui.on_deschide_instantaneu(move || {
            actiune("conectare", "deschide_instantaneu", "", false);
            // alegerea se face in aplicatie, nu cu un dialog nativ: acela ar
            // fi o dependinta noua, si nu se poate proba pe Linux fara ecran.
            // Vezi `JURNAL.md`.
            let gasite = pornire::instantanee_gasite();
            tracing::info!(target: "gmotion::app", gasite = gasite.len(), "caut instantanee");
            if let Some(ui) = c_ui.upgrade() {
                ui.set_instantanee(slint::ModelRc::new(slint::VecModel::from(
                    gasite
                        .iter()
                        .map(|c| slint::SharedString::from(c.display().to_string()))
                        .collect::<Vec<_>>(),
                )));
                ui.set_alege_fisierul(true);
            }
            d();
        });
        let c_ui = conectare_ui.as_weak();
        pe_stare!(conectare_ui.on_alege_instantaneul(|st, cale| {
            if st.alege_instantaneul(&cale) {
                if let Some(ui) = c_ui.upgrade() {
                    ui.set_alege_fisierul(false);
                }
            }
        }));
        pe_stare!(conectare_ui.on_compara(|st| st.compara()));
        let c_ui = conectare_ui.as_weak();
        pe_stare!(conectare_ui.on_alege_cu_dialogul(|st| {
            let ales = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .pick_file();
            if let Some(cale) = ales {
                if st.alege_instantaneul(&cale.display().to_string()) {
                    if let Some(ui) = c_ui.upgrade() {
                        ui.set_alege_fisierul(false);
                    }
                    // butonul exista si pe ecranul de comparare offline: un
                    // instantaneu are baze intregi, deci se intra pe drumul
                    // obisnuit, si ecranul offline nu mai are ce arata
                    st.offline = false;
                }
            }
        }));
        pe_stare!(conectare_ui.on_testeaza(|st, sursa| st.testeaza(sursa)));
        // zona de sesiuni: reluarea, redenumirea si uitarea, pe indicele
        // randului (acelasi ca in `Stare::conectare.recente`)
        {
            let s = stare.clone();
            let d = deseneaza.clone();
            sesiuni_ui.on_reia(move |i| {
                actiune("sesiuni", "reia", &format!("{i}"), false);
                {
                    let st = &mut *s.borrow_mut();
                    st.lista_sesiuni = false;
                    st.offline = false;
                    let offline = st
                        .conectare
                        .recente
                        .get(usize::try_from(i).unwrap_or(0))
                        .is_some_and(|r| r.auth == gmotion_app::stare::AUTH_OFFLINE);
                    st.meniu.deschide_id(if offline {
                        gmotion_app::meniu::ID_OFFLINE
                    } else {
                        gmotion_app::meniu::ID_DIFF
                    });
                    st.intra_in_sesiune(i);
                }
                d();
            });
        }
        pe_stare!(sesiuni_ui.on_redenumeste(|st, i, nume| st.redenumeste_sesiunea(i, &nume)));
        pe_stare!(sesiuni_ui.on_uita(|st, i| st.ignora_recenta(i)));
        {
            let s = stare.clone();
            let d = deseneaza.clone();
            sesiuni_ui.on_inchide(move || {
                actiune("sesiuni", "inchide", "", false);
                s.borrow_mut().lista_sesiuni = false;
                d();
            });
        }
        {
            let s = stare.clone();
            let d = deseneaza.clone();
            let o = offline_ui.as_weak();
            offline_ui.on_inchide(move || {
                actiune("offline", "inchide", "", false);
                s.borrow_mut().inchide_offline();
                if let Some(u) = o.upgrade() {
                    u.set_alege_obiect(false);
                }
                d();
            });
        }
        // Kit SQL: scriptul After, ales cu dialogul. Dialogul se deschide
        // inainte de a lua starea: cat sta deschis, fereastra se mai poate
        // redesena.
        let s = stare.clone();
        let d = deseneaza.clone();
        conectare_ui.on_kit_alege_script(move || {
            actiune("conectare", "kit_alege_script", "", false);
            let Some(cale) = rfd::FileDialog::new()
                .add_filter("SQL", &["sql", "txt"])
                .pick_file()
            else {
                return;
            };
            s.borrow_mut().alege_script(&cale);
            d();
        });
        // scriptul lipit: se scrie in folderul de date si merge ca un fisier
        {
            let dir = dir_lipite.clone();
            pe_stare!(secret conectare_ui.on_kit_foloseste_textul(|st, text| st.lipeste_script(&text, &dir)));
        }
        // „Fisier .sql": aceeasi comparare, dar textul vine de pe disc.
        // `cli` il citeste la fel (`gmotion compara-texte --before A.sql`).
        let c_ui = offline_ui.as_weak();
        let d = deseneaza.clone();
        let s_sql = stare.clone();
        offline_ui.on_incarca_sql(move |after| {
            actiune("offline", "incarca_sql", &format!("{after:?}"), false);
            let Some(cale) = rfd::FileDialog::new()
                .add_filter("SQL", &["sql", "txt"])
                .pick_file()
            else {
                return;
            };
            if let Some(ui) = c_ui.upgrade() {
                let limba = gmotion_fereastra::limba_curenta(&ui);
                match gmotion_app::pornire::citeste_sql(&cale, limba) {
                    Ok(text) => {
                        if after {
                            ui.set_tinta(text.into());
                        } else {
                            ui.set_sursa(text.into());
                        }
                        s_sql.borrow_mut().perechea.text_adus(Ok(()));
                    }
                    Err(e) => s_sql.borrow_mut().perechea.text_adus(Err(e)),
                }
            }
            d();
        });
        // „Instantaneu .json": obiectele lui se aleg dintr-o lista, si cel
        // ales intra in panoul cerut. Instantaneul citit sta aici, langa
        // fereastra: e o alegere in curs, nu stare a aplicatiei.
        let obiecte_offline: Rc<RefCell<Option<(bool, gmotion_app::pornire::ObiecteInstantaneu)>>> =
            Rc::new(RefCell::new(None));
        let c_ui = offline_ui.as_weak();
        let d = deseneaza.clone();
        let oi = obiecte_offline.clone();
        let s_inst = stare.clone();
        offline_ui.on_incarca_instantaneu(move |after| {
            actiune(
                "offline",
                "incarca_instantaneu",
                &format!("{after:?}"),
                false,
            );
            let Some(cale) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .pick_file()
            else {
                return;
            };
            if let Some(ui) = c_ui.upgrade() {
                let limba = gmotion_fereastra::limba_curenta(&ui);
                match gmotion_app::pornire::obiecte_din_instantaneu(&cale, limba) {
                    Ok(o) => {
                        let linii: Vec<slint::SharedString> =
                            o.linii.iter().map(slint::SharedString::from).collect();
                        ui.set_obiecte(slint::ModelRc::new(slint::VecModel::from(linii)));
                        ui.set_alege_obiect(true);
                        s_inst.borrow_mut().perechea.text_adus(Ok(()));
                        *oi.borrow_mut() = Some((after, o));
                    }
                    Err(e) => s_inst.borrow_mut().perechea.text_adus(Err(e)),
                }
            }
            d();
        });
        let c_ui = offline_ui.as_weak();
        let d = deseneaza.clone();
        let oi = obiecte_offline.clone();
        let s_ales = stare.clone();
        offline_ui.on_alege_obiectul(move |i| {
            actiune("offline", "alege_obiectul", &format!("{i:?}"), false);
            let ales = oi.borrow();
            let Some((after, o)) = ales.as_ref() else {
                return;
            };
            let Some(text) = usize::try_from(i).ok().and_then(|i| o.text(i)) else {
                return;
            };
            if let Some(ui) = c_ui.upgrade() {
                if *after {
                    ui.set_tinta(text.into());
                } else {
                    ui.set_sursa(text.into());
                }
                ui.set_alege_obiect(false);
            }
            drop(ales);
            s_ales.borrow_mut().perechea.text_adus(Ok(()));
            d();
        });
        let c_ui = offline_ui.as_weak();
        let d = deseneaza.clone();
        offline_ui.on_inchide_alegerea(move || {
            actiune("offline", "inchide_alegerea", "", false);
            if let Some(ui) = c_ui.upgrade() {
                ui.set_alege_obiect(false);
            }
            d();
        });
        // Tragerea unui fisier peste fereastra. Slint 1.19 nu trimite
        // evenimentul singur, dar il lasa sa treaca prin filtrul winit al
        // ferestrei — acelasi filtru in care sta si monitorul de cadre, de
        // aia se pune aici, o singura data.
        // Filtrul vine din functia `unstable-winit-030`: de aia `slint` e
        // fixat `~1.19` in `Cargo.toml`.
        {
            use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
            let c_ui = conectare_ui.as_weak();
            let o_ui = offline_ui.as_weak();
            let d = deseneaza.clone();
            let s = stare.clone();
            let oi = obiecte_offline.clone();
            let cadre = monitor_cadre.1.clone();
            // ultima pozitie a cursorului: `DroppedFile` n-o poarta cu el, si
            // nici apasarea
            let x = std::cell::Cell::new(0.0_f32);
            let cursor = std::cell::Cell::new((0.0_f64, 0.0_f64));
            let ap = aplicatie.as_weak();
            let dublu_titlu = RefCell::new(DubluClic::default());
            let activa = fereastra_activa.clone();
            aplicatie.window().on_winit_window_event(move |w, ev| {
                cadre(ev);
                match ev {
                    winit::event::WindowEvent::Focused(da) => activa.set(*da),
                    winit::event::WindowEvent::Occluded(acoperita) => activa.set(!*acoperita),
                    _ => {}
                }
                match ev {
                    winit::event::WindowEvent::CursorMoved { position, .. } => {
                        x.set(position.x as f32);
                        cursor.set((position.x, position.y));
                    }
                    // Apasare pe marginea ferestrei: Slint da redimensionarea
                    // sistemului (`resize-border-width`), iar pe Windows bucla
                    // noastra sta cat tine tragerea. Diagnosticul afla ca nu e
                    // sughit; jurnalul, ca s-a tras.
                    winit::event::WindowEvent::MouseInput {
                        state: winit::event::ElementState::Pressed,
                        button: winit::event::MouseButton::Left,
                        ..
                    } => {
                        let Some(a) = ap.upgrade() else {
                            return EventResult::Propagate;
                        };
                        let s = w.scale_factor() as f64;
                        let m = w.size();
                        let margine = f64::from(a.get_margine_redimensionare()) * s;
                        let pe = a.get_bara_titlu()
                            && !w.is_maximized()
                            && gmotion_app::pe_margine(cursor.get(), (m.width, m.height), margine);
                        let tragere_nativa = || {
                            let _ = DIAG.try_with(|g| {
                                if let Ok(mut g) = g.try_borrow_mut() {
                                    g.tragere_nativa(de_la_pornire());
                                }
                            });
                        };
                        if pe {
                            actiune("aplicatie", "trage_marginea", "", false);
                            tragere_nativa();
                            return EventResult::Propagate;
                        }
                        // Bara de titlu, in afara butoanelor: mutarea o face
                        // sistemul (`drag_window`), cu snap-ul lui, ca la o
                        // fereastra cu rama (Mihai, 2026-12-14; pana atunci
                        // Rust muta fereastra la fiecare miscare de mouse).
                        // Apasarea nu mai ajunge la Slint: bucla sistemului
                        // inghite eliberarea, iar o zona ramasa „apasata" ar
                        // fura urmatorul clic. Dublu-clicul il numaram aici.
                        // Un buton nou in bara de titlu mareste `titlu-butoane`,
                        // altfel apasarea pe el muta fereastra. Pe Linux fara
                        // manager de ferestre nimic de aici nu se vede cazand:
                        // o schimbare se probeaza pe Windows.
                        let (cx, cy) = cursor.get();
                        let pe_titlu = a.get_bara_titlu()
                            && gmotion_app::pe_bara_titlu(
                                (cx / s, cy / s),
                                f64::from(m.width) / s,
                                f64::from(a.get_titlu_h()),
                                f64::from(a.get_titlu_butoane()),
                            );
                        if !pe_titlu {
                            return EventResult::Propagate;
                        }
                        if dublu_titlu.borrow_mut().apasat(0, Instant::now()) {
                            actiune("aplicatie", "comuta_marirea", "dublu-clic", false);
                            // pe bataia urmatoare: fereastra e in mijlocul
                            // evenimentului ei
                            let a = a.as_weak();
                            slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                                if let Some(a) = a.upgrade() {
                                    let w = a.window();
                                    w.set_maximized(!w.is_maximized());
                                }
                            });
                            return EventResult::PreventDefault;
                        }
                        let pornita = w
                            .with_winit_window(|f| f.drag_window().is_ok())
                            .unwrap_or(false);
                        if pornita {
                            actiune("aplicatie", "trage_fereastra", "", false);
                            tragere_nativa();
                            return EventResult::PreventDefault;
                        }
                    }
                    winit::event::WindowEvent::DroppedFile(cale) => {
                        let (Some(ui), Some(off)) = (c_ui.upgrade(), o_ui.upgrade()) else {
                            return EventResult::Propagate;
                        };
                        let offline = s.borrow().offline;
                        // Kit SQL: un fisier tras peste formular e scriptul After
                        if ui.get_kit() && !offline {
                            actiune("conectare", "kit_fisier_tras", "", false);
                            s.borrow_mut().alege_script(cale);
                            d();
                            return EventResult::Propagate;
                        }
                        let limba = gmotion_fereastra::limba_curenta(&ui);
                        let latime = ui.window().size().width as f32;
                        let ce = gmotion_app::pornire::fisier_tras(cale, offline, x.get(), latime);
                        actiune("conectare", "fisier_tras", &format!("{ce:?}"), false);
                        use gmotion_app::pornire::FisierTras;
                        match ce {
                            FisierTras::Text(after) => {
                                s.borrow_mut().offline = true;
                                match gmotion_app::pornire::citeste_sql(cale, limba) {
                                    Ok(text) => {
                                        if after {
                                            off.set_tinta(text.into());
                                        } else {
                                            off.set_sursa(text.into());
                                        }
                                        s.borrow_mut().perechea.text_adus(Ok(()));
                                    }
                                    Err(e) => s.borrow_mut().perechea.text_adus(Err(e)),
                                }
                            }
                            FisierTras::ObiectDinInstantaneu(after) => {
                                match gmotion_app::pornire::obiecte_din_instantaneu(cale, limba) {
                                    Ok(o) => {
                                        let linii: Vec<slint::SharedString> =
                                            o.linii.iter().map(slint::SharedString::from).collect();
                                        off.set_obiecte(slint::ModelRc::new(
                                            slint::VecModel::from(linii),
                                        ));
                                        off.set_alege_obiect(true);
                                        s.borrow_mut().perechea.text_adus(Ok(()));
                                        *oi.borrow_mut() = Some((after, o));
                                    }
                                    Err(e) => s.borrow_mut().perechea.text_adus(Err(e)),
                                }
                            }
                            FisierTras::Instantaneu => {
                                if s.borrow_mut()
                                    .alege_instantaneul(&cale.display().to_string())
                                {
                                    ui.set_alege_fisierul(false);
                                }
                            }
                            FisierTras::Nimic => {}
                        }
                        d();
                    }
                    _ => {}
                }
                EventResult::Propagate
            });
        }
        // Compara scrie perechea si pregateste editorul pe alt fir; cand e
        // gata, se deschide tabul perechii (etapa 46). Eroarea o tine
        // `perechea`.
        // `secret`: textele lipite (pana la 2 MB fiecare) nu intra in jurnal
        pe_stare!(secret offline_ui.on_compara(|st, a, b| {
            let _ = st.compara_offline(&a, &b);
        }));
        pe_stare!(offline_ui.on_noua(|st| {
            st.perechea.pereche_noua();
            st.meniu.deschide_id(gmotion_app::meniu::ID_OFFLINE);
        }));
        conectare_ui.on_ajutor(|| {
            tracing::info!(target: "gmotion::app", "deschid ajutorul");
        });
        pe_stare!(conectare_ui.on_ignora_recenta(|st, i| st.ignora_recenta(i)));
        pe_stare!(conectare_ui.on_anuleaza(|st| st.anuleaza()));
        pe_stare!(conectare_ui.on_reia(|st, i| st.reia(i)));
    }

    // Leaga un callback care trimite o comanda aplicatiei (`rutare`).
    macro_rules! pe_comanda {
        ($ui:ident . $on:ident(|| $corp:expr)) => {{
            let c = comanda.clone();
            $ui.$on(move || {
                actiune(ecran!($ui), stringify!($on).trim_start_matches("on_"), "", false);
                c($corp);
            });
        }};
        ($ui:ident . $on:ident(|$($a:ident),*| $corp:expr)) => {{
            let c = comanda.clone();
            $ui.$on(move |$($a),*| {
                actiune(ecran!($ui), stringify!($on).trim_start_matches("on_"), &format!("{:?}", ($(&$a,)*)), false);
                c($corp);
            });
        }};
    }
    // `0`-ul unui indice venit din fereastra; negativ = nimic ales
    fn indice(i: i32) -> Option<usize> {
        usize::try_from(i).ok()
    }
    // Randul clicat, dupa obiectul pe care il arata fereastra, nu dupa
    // pozitie: detaliile vin pe loturi si resorteaza lista intre desenare si
    // clic, iar pozitia veche nimerea alt obiect (K-UI-14). Fara obiect pe
    // rand, ramane pozitia.
    let pozitia_clicata =
        {
            let s = stare.clone();
            let l = lista_ui.as_weak();
            move |i: i32| -> Option<usize> {
                let rand = l.upgrade().and_then(|u| {
                    use slint::Model;
                    u.get_randuri().row_data(usize::try_from(i).ok()?)
                });
                match rand {
                    Some(r) => s.borrow().app.as_ref().and_then(|a| {
                        a.pozitia_cheii(&r.baza, &format!("{}.{}", r.schema, r.nume))
                    }),
                    None => indice(i),
                }
            }
        };

    // --- lista
    {
        // harta (Ctrl+H): deschiderea, reasezarea si bula sunt ale ferestrei;
        // clicul pe patrat schimba selectia, deci trece prin `Comanda`
        gmotion_fereastra::leaga_harta(&lista_ui);
        // sintaxa cat scrii in campul de editare (etapa 25)
        gmotion_fereastra::leaga_editarea(&editor_ui);
        let c = comanda.clone();
        let l = lista_ui.as_weak();
        lista_ui.on_clic_harta(move |grup, x, y| {
            actiune(
                "lista",
                "clic_harta",
                &format!("{grup:?} {x:?} {y:?}"),
                false,
            );
            let Some(ui) = l.upgrade() else { return };
            if let Some(r) = gmotion_fereastra::rand_din_harta(&ui, grup, x, y) {
                // harta se inchide inainte, ca redesenarea sa nu o mai picteze
                ui.set_arata_harta(false);
                c(Comanda::Selecteaza(r));
            }
        });
        pe_comanda!(lista_ui.on_alege_randul(|i| Comanda::Selecteaza(indice(i).unwrap_or(0))));
        // un clic: selecteaza si deschide / inchide detaliile. Dublul clic nu
        // mai deschide obiectul (Mihai, 2026-11-25): deschide butonul de pe rand
        let c = comanda.clone();
        let p = pozitia_clicata.clone();
        lista_ui.on_clic_rand(move |i| {
            actiune("lista", "clic_rand", &format!("{:?}", (&i,)), false);
            if let Some(poz) = p(i) {
                c(Comanda::ClicPeRand(poz));
            }
        });
        let c = comanda.clone();
        let p = pozitia_clicata.clone();
        lista_ui.on_deschide_randul(move |i| {
            actiune("lista", "deschide_randul", &format!("{:?}", (&i,)), false);
            if let Some(poz) = p(i) {
                c(Comanda::Selecteaza(poz));
                c(Comanda::Deschide);
            }
        });
        // numele se taie pe latimea coloanei: o latime noua le reface (amanat,
        // `changed` vine din mijlocul unei aranjari).
        //
        // Rarit si doar cu lista pe ecran (2026-12-14): lista sta in arbore si
        // cand nu se vede, iar latimea numelui se schimba la fiecare pixel de
        // redimensionare, pe orice ecran. Inainte, fiecare pixel cerea o
        // redesenare intreaga a aplicatiei (cate una pentru fiecare eveniment
        // din coada), si asta pe Conectare, unde lista nici nu se vede. Acum:
        // cel mult una la `PAS_REDIMENSIONARE` cat se trage, iar ultima vine
        // dupa ce mouse-ul s-a oprit. Intrarea pe lista o redeseneaza oricum.
        let rarita = {
            let d = deseneaza.clone();
            let l = lista_ui.as_weak();
            let ceas = Rc::new(slint::Timer::default());
            move || {
                if ceas.running() {
                    return;
                }
                let (d, l) = (d.clone(), l.clone());
                ceas.start(
                    slint::TimerMode::SingleShot,
                    PAS_REDIMENSIONARE,
                    move || {
                        if l.upgrade()
                            .is_some_and(|l| l.aplicatie().get_ecran() == FereastraLista::ECRAN)
                        {
                            d();
                        }
                    },
                );
            }
        };
        let r = Rc::new(rarita);
        let r2 = r.clone();
        lista_ui.on_latime_nume_schimbata(move || r2());
        lista_ui.on_previz_redimensionata(move || r());
        pe_comanda!(lista_ui.on_reseteaza_filtrele(|| Comanda::ResetFiltre));
        pe_comanda!(lista_ui.on_deschide_obiectul(|| Comanda::Deschide));
        // „+" pe rand / „+ Tab nou" in panou (etapa 33); -1 = selectia
        let c = comanda.clone();
        let p = pozitia_clicata.clone();
        lista_ui.on_deschide_in_tab_nou(move |i| {
            actiune(
                "lista",
                "deschide_in_tab_nou",
                &format!("{:?}", (&i,)),
                false,
            );
            if let Some(poz) = p(i) {
                c(Comanda::DeschideInTabNou(Some(poz)));
            }
        });
        pe_comanda!(lista_ui.on_comuta_omis(|| Comanda::ComutaOmis));
        pe_comanda!(lista_ui.on_nota_editata(|baza, id, text| {
            Comanda::PuneNota(baza.to_string(), id.to_string(), text.to_string())
        }));
        lista_ui.on_ajutor(|| {
            tracing::info!(target: "gmotion::app", "deschid ajutorul");
        });
        let l = lista_ui.as_weak();
        lista_ui.on_cere_deconectarea(move || {
            actiune("lista", "cere_deconectarea", "", false);
            if let Some(ui) = l.upgrade() {
                ui.set_intreaba_deconectarea(true);
            }
        });
        let l = lista_ui.as_weak();
        lista_ui.on_renunta_la_deconectare(move || {
            actiune("lista", "renunta_la_deconectare", "", false);
            if let Some(ui) = l.upgrade() {
                ui.set_intreaba_deconectarea(false);
            }
        });
        let s = stare.clone();
        let l = lista_ui.as_weak();
        let sv = salveaza.clone();
        let d = deseneaza.clone();
        lista_ui.on_deconecteaza(move || {
            actiune("lista", "deconecteaza", "", false);
            // progresul se salveaza inainte de a arunca starea: altfel
            // „Deconecteaza" ar insemna „pierde ce ai revizuit"
            sv();
            s.borrow_mut().deconecteaza();
            if let Some(ui) = l.upgrade() {
                ui.set_intreaba_deconectarea(false);
            }
            d();
        });
        // recompararea: acelasi drum ca prima comparare, revizuirea ramane
        pe_stare!(lista_ui.on_recompara(|st| st.compara()));
        pe_stare!(lista_ui.on_anuleaza_recompararea(|st| st.anuleaza()));
        // indicele randului apasat, nu cel selectat (V9)
        pe_comanda!(lista_ui.on_comuta_revizuit(|i| match indice(i) {
            Some(p) => Comanda::ComutaRevizuitLa(p),
            None => Comanda::ComutaRevizuit,
        }));
        pe_comanda!(lista_ui.on_cauta(|t| Comanda::Cauta(t.to_string())));
        pe_comanda!(lista_ui.on_alege_categoria(|i| {
            Comanda::Filtreaza(indice(i).and_then(|i| StareObiect::TOATE.get(i).copied()))
        }));
        let s = stare.clone();
        pe_comanda!(
            lista_ui.on_alege_tipul(|i| Comanda::FiltreazaTip(indice(i).and_then(|i| {
                s.borrow()
                    .app
                    .as_ref()
                    .and_then(|a| a.lista().contoare_tipuri().get(i).map(|(t, _)| t.clone()))
            })))
        );
        // clic pe un cap de coloana: sorteaza dupa ea; al doilea clic inverseaza
        pe_comanda!(lista_ui.on_sorteaza_coloana(|cod| {
            Comanda::Sorteaza(gmotion_fereastra::ordine_din_cod(cod))
        }));
        let s = stare.clone();
        let l = lista_ui.as_weak();
        let d = deseneaza.clone();
        let dc = RefCell::new(DubluClic::default());
        lista_ui.on_clic_margine_coloana(move |cod| {
            actiune("lista", "clic_margine_coloana", &format!("{cod:?}"), false);
            // dublul clic pe margine = autofit; clicul simplu nu face nimic
            if dc.borrow_mut().apasat(cod, Instant::now()) {
                tracing::debug!(target: "gmotion::actiuni", cod, "autofit coloana");
                let latime = s.borrow().app.as_ref().map(|a| {
                    gmotion_fereastra::latime_autofit(
                        a.lista(),
                        gmotion_fereastra::ordine_din_cod(cod),
                    )
                });
                if let (Some(ui), Some(latime)) = (l.upgrade(), latime) {
                    ui.global::<gmotion_fereastra::Coloane>()
                        .invoke_pune(cod, latime);
                }
                d();
            }
        });
        let s = stare.clone();
        pe_comanda!(
            lista_ui.on_alege_baza(|i| Comanda::FiltreazaBaza(indice(i).and_then(|i| {
                s.borrow()
                    .app
                    .as_ref()
                    .and_then(|a| a.lista().contoare_baze().get(i).map(|(b, _)| b.clone()))
            })))
        );
        pe_comanda!(lista_ui.on_alege_starea(|i| {
            Comanda::FiltreazaRevizuire(
                indice(i).and_then(|i| FiltruRevizuire::TOATE.get(i).copied()),
            )
        }));
        pe_comanda!(lista_ui.on_alege_impactul(|i| {
            Comanda::FiltreazaImpact(indice(i).and_then(|i| {
                gmotion_fereastra::model_lista::Impact::TOATE
                    .get(i)
                    .copied()
            }))
        }));
        // etapa 27: operatia si perioadele de creare / modificare
        pe_comanda!(lista_ui.on_alege_operatia(|i| Comanda::FiltreazaOperatie(
            indice(i).and_then(|i| gmotion_fereastra::model_lista::Operatie::TOATE
                .get(i)
                .copied())
        )));
        pe_comanda!(
            lista_ui.on_alege_creat(|i| Comanda::FiltreazaCreat(indice(i).and_then(|i| {
                gmotion_fereastra::model_lista::Perioada::TOATE
                    .get(i)
                    .copied()
            })))
        );
        pe_comanda!(lista_ui.on_alege_modificat(|i| Comanda::FiltreazaModificat(
            indice(i).and_then(|i| gmotion_fereastra::model_lista::Perioada::TOATE
                .get(i)
                .copied())
        )));
        // campurile sunt numerice, dar pot fi goale cat se scrie in ele
        pe_comanda!(lista_ui.on_schimba_scorul(|min, max| {
            let n = |t: &str, implicit: f64| t.trim().parse::<f64>().unwrap_or(implicit);
            Comanda::FiltreazaScor(n(&min, 0.0), n(&max, 100.0))
        }));
        pe_comanda!(lista_ui.on_pune_vizibilele_in_plan(|cu| Comanda::PuneVizibileleInPlan(cu)));
        pe_stare!(lista_ui.on_exporta_csv(|st| st.exporta_csv()));
    }

    // --- planul de deploy
    {
        pe_comanda!(lista_ui.on_adauga_in_plan(|| Comanda::ComutaInPlan));
        pe_comanda!(lista_ui.on_deschide_deploy(|| Comanda::DeschideDeploy));
        pe_comanda!(editor_ui.on_adauga_in_plan(|| Comanda::ComutaInPlan));
        pe_comanda!(deploy_ui.on_inapoi_lista(|| Comanda::InapoiLaLista));
        pe_comanda!(deploy_ui.on_scoate_din_plan(|baza, id| {
            Comanda::ScoateDinPlan(baza.to_string(), id.to_string())
        }));
        // garda: se recitesc ambele baze si se compara amprentele
        pe_stare!(deploy_ui.on_verifica_baza(|st| st.porneste_garda()));
        // textul final la SQL Server, fara efecte (etapa 26)
        pe_stare!(editor_ui.on_verifica_pe_server(|st| st.verifica_pe_server()));
        pe_stare!(editor_ui.on_inchide_verificarea(|st| st.rezultat_verificare = None));
        // dialogul nativ (etapa 25): unde se scrie, si folderul deschis dupa
        pe_stare!(deploy_ui.on_alege_folderul(|st| {
            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                tracing::info!(target: "gmotion::app", folder = %d.display(), "folder de deploy ales");
                st.folder_deploy = Some(d);
            }
        }));
        pe_stare!(deploy_ui.on_deschide_folderul(|st| {
            if let Some(d) = st.director_scris() {
                if let Err(e) = stare::deschide_in_explorer(&d) {
                    tracing::warn!(target: "gmotion::app", eroare = %e, "folderul nu s-a deschis");
                }
            }
        }));
        let s = stare.clone();
        let d = deseneaza.clone();
        let sv = salveaza.clone();
        deploy_ui.on_scrie_scripturile(move || {
            actiune("deploy", "scrie_scripturile", "", false);
            let de_salvat = {
                let mut st = s.borrow_mut();
                let dir = st.director_deploy_curent();
                st.scrie_deploy(&dir)
            };
            // obiectele scrise devin „deployate" in lista si in sesiune
            if de_salvat {
                sv();
            }
            d();
        });
        let s = stare.clone();
        let d = deseneaza.clone();
        let cate = cate_per_fisier.clone();
        deploy_ui.on_alege_impartirea(move |i| {
            actiune("deploy", "alege_impartirea", &format!("{:?}", (&i,)), false);
            {
                if let Some(dep) = s.borrow_mut().deploy.as_mut().map(|d| &mut d.stare) {
                    dep.alege_impartirea(gmotion_app::deploy::impartire_din(i, cate.get()));
                }
                d();
            }
        });
        // N scris in camp: un numar invalid sau 0 se ignora, cat se scrie
        let s = stare.clone();
        let d = deseneaza.clone();
        let cate = cate_per_fisier.clone();
        deploy_ui.on_schimba_cate(move |t| {
            actiune("deploy", "schimba_cate", &format!("{:?}", (&t,)), false);
            {
                let Some(n) = t.trim().parse::<usize>().ok().filter(|&n| n > 0) else {
                    return;
                };
                cate.set(n);
                if let Some(dep) = s.borrow_mut().deploy.as_mut().map(|d| &mut d.stare) {
                    dep.alege_impartirea(gmotion_app::deploy::impartire_din(3, n));
                }
                d();
            }
        });
    }

    // --- editor
    {
        pe_comanda!(editor_ui.on_inapoi_lista(|| Comanda::InapoiLaLista));
        // + Nou in spatiul offline: pereche noua, pe ecranul de lipit
        pe_stare!(editor_ui.on_pereche_noua(|st| st.pereche_noua_offline()));
        pe_comanda!(editor_ui.on_obiect_urmator(|| Comanda::ObiectUrmator));
        pe_comanda!(editor_ui.on_obiect_anterior(|| Comanda::ObiectAnterior));
        pe_comanda!(editor_ui.on_comuta_revizuit(|| Comanda::ComutaRevizuit));
        // clic in coloana din stanga: schimba obiectul pe loc, fara sa pleci
        // din editor (pachetul B)
        // „Deschide" pe un rand din Object Explorer: in tabul curent (de
        // previzualizare), ca pana acum. Un clic simplu doar alege randul, in
        // `.slint` (etapa 33): tabul deschis nu se mai pierde din greseala
        let c = comanda.clone();
        editor_ui.on_alege_randul(move |i| {
            actiune("editor", "alege_randul", &format!("{:?}", (&i,)), false);
            c(Comanda::Selecteaza(i.max(0) as usize));
        });
        // ---- taburile (etapa 16); regulile sunt in `rutare` / `model_taburi`
        // „+ Tab nou" / dublu clic: tab nou, fara sa atinga tabul deschis
        pe_comanda!(editor_ui.on_fixeaza_randul(|i| Comanda::DeschideInTabNou(indice(i))));
        let c = comanda.clone();
        let dc = RefCell::new(DubluClic::default());
        editor_ui.on_activeaza_tab(move |cod| {
            actiune("editor", "activeaza_tab", &format!("{:?}", (&cod,)), false);
            c(Comanda::ActiveazaTab(usize::try_from(cod).ok()));
            // dublu clic pe previzualizare (codul -1): o fixeaza
            if dc.borrow_mut().apasat(cod, Instant::now()) && cod < 0 {
                tracing::debug!(target: "gmotion::actiuni", "dublu clic pe previzualizare");
                c(Comanda::FixeazaPrevizualizarea);
            }
        });
        // arborele din coloana: clicul pe un obiect doar il alege (in Slint);
        // al doilea clic pe acelasi obiect il deschide in tab nou
        let c = comanda.clone();
        let e = editor_ui.as_weak();
        let dc = RefCell::new(DubluClic::default());
        editor_ui.on_clic_explorer(move |i| {
            actiune("editor", "clic_explorer", &format!("{:?}", (&i,)), false);
            if dc.borrow_mut().apasat(i, Instant::now()) {
                if let Some(ui) = e.upgrade() {
                    ui.set_ales_explorer(-1);
                }
                c(Comanda::DeschideInTabNou(indice(i)));
            }
        });
        // arborele din coloana (Object Explorer): baza / dosar se deschid si
        // se inchid, ca in lista
        pe_comanda!(editor_ui.on_comuta_nod(|cheie| Comanda::ComutaNod(cheie.to_string())));
        pe_comanda!(editor_ui.on_inchide_tab(|cod| Comanda::InchideTab(usize::try_from(cod).ok())));
        pe_comanda!(editor_ui.on_fixeaza_previzualizarea(|| Comanda::FixeazaPrevizualizarea));
        pe_comanda!(editor_ui.on_inchide_tab_activ(|| Comanda::InchideTabActiv));
        // Deploy (N) din bara de sus a editorului (etapa 18)
        pe_comanda!(editor_ui.on_deschide_deploy(|| Comanda::DeschideDeploy));
        // previzualizarea la hover pe sageata: nu e o comanda (nu schimba
        // nimic, nu redeseneaza), doar umple liniile ferestrei
        let e = editor_ui.as_weak();
        let st = stare.clone();
        editor_ui.on_previzualizeaza(move |k| {
            actiune("editor", "previzualizeaza", &format!("{:?}", (&k,)), true);
            // `try_borrow`: hover-ul vine dintr-un `changed`, care poate porni
            // in mijlocul unei desenari (care tine starea imprumutata); un
            // `borrow` simplu ar fi panica, deci in release caderea aplicatiei
            let Ok(stare) = st.try_borrow() else {
                gmotion_app::diagnostic::numara(gmotion_app::diagnostic::Contor::ImprumutHover);
                tracing::debug!(target: "gmotion::app", "previzualizare sarita: starea e imprumutata");
                return;
            };
            let linii = usize::try_from(k)
                .ok()
                .and_then(|k| stare.app.as_ref().and_then(|a| a.previzualizare(k)))
                .unwrap_or_default();
            drop(stare);
            if let Some(ui) = e.upgrade() {
                ui.set_previzualizare_linii(gmotion_fereastra::previzualizare_ui(&linii));
            }
        });
        // doar arborele din coloana: obiectul deschis ramane
        pe_comanda!(editor_ui.on_cauta(|t| Comanda::CautaInArbore(t.to_string())));
        let e = editor_ui.as_weak();
        let d = deseneaza.clone();
        // `[` (si «): coloana devine banda ingusta cu contoare, sau inapoi
        // (etapa 16); fara coloana deloc, `[` o readuce la latimea trasa
        let sv = salveaza.clone();
        editor_ui.on_ascunde_lista(move || {
            actiune("editor", "ascunde_lista", "", false);
            if let Some(ui) = e.upgrade() {
                if ui.get_latime_lista() > 0.0 {
                    ui.set_lista_banda(!ui.get_lista_banda());
                } else {
                    ui.set_latime_lista(ui.get_latime_lista_aleasa());
                }
            }
            sv();
            d();
        });
        // pin, partea, banda, latimea: se tin minte in sesiune
        let sv = salveaza.clone();
        let d = deseneaza.clone();
        editor_ui.on_coloana_schimbata(move || {
            actiune("editor", "coloana_schimbata", "", false);
            sv();
            d();
        });
        // plierea si alaturat / unificat stau in fereastra; modelul se
        // reconstruieste la redesenare, din ce arata fereastra acum
        pe_comanda!(editor_ui.on_comuta_omis(|| Comanda::ComutaOmis));
        pe_comanda!(editor_ui.on_comuta_unirea_cursorului(|cu| Comanda::ComutaUnireaCursorului(cu)));
        // prin `pe_comanda!`, ca toate celelalte: scrie si linia in jurnalul
        // de sesiune. Era singura actiune reala fara ea, si tocmai cea care
        // schimba textul ce pleaca in baza — „un buton fara linie in jurnal
        // nu e legat" (C-D5 din auditul 2026-11-23)
        pe_comanda!(
            editor_ui.on_aplica_diferenta(|k| Comanda::AplicaDiferenta(usize::try_from(k).ok()))
        );
        // un bloc tras si lasat: pe locul sugerat (-1) sau unde l-a lasat omul
        let c = comanda.clone();
        editor_ui.on_plaseaza(move |bloc, loc| {
            actiune("editor", "plaseaza", &format!("{:?}", (&bloc, &loc)), false);
            let Ok(bloc) = usize::try_from(bloc) else {
                return;
            };
            c(Comanda::Plaseaza {
                bloc,
                loc: gmotion_fereastra::loc_din_ui(loc),
            })
        });
        pe_comanda!(editor_ui.on_aplica_toate(|| Comanda::AplicaToate));
        pe_comanda!(editor_ui.on_reset(|| Comanda::Reset));
        pe_comanda!(editor_ui.on_anuleaza(|| Comanda::Anuleaza));
        pe_comanda!(editor_ui.on_salveaza_textul(|id, t| {
            Comanda::SalveazaText {
                id: id.to_string(),
                text: t.to_string(),
            }
        }));
        pe_comanda!(editor_ui.on_ghidat_porneste(|| Comanda::PornesteGhidat));
        pe_comanda!(editor_ui.on_ghidat_opreste(|| Comanda::OpresteGhidat));
        pe_comanda!(editor_ui.on_ghidat_alege(|din_sursa| Comanda::GhidatAlege(din_sursa)));
        pe_comanda!(editor_ui.on_ghidat_aplica(|| Comanda::GhidatAplica));
        pe_comanda!(editor_ui.on_ghidat_sari(|| Comanda::GhidatSari));
        // „Re-sincronizeaza": se compara din nou textul curent (modelul se
        // reconstruieste la redesenare)
        let d = deseneaza.clone();
        editor_ui.on_resincronizeaza(move || {
            actiune("editor", "resincronizeaza", "", false);
            d();
        });
        editor_ui.on_editeaza_textul_final(|| {
            tracing::info!(target: "gmotion::app", "editez textul final de mana");
        });
        // n / p muta doar desenul (fara redesenare: pe un obiect mare,
        // reconstruirea modelului la fiecare tasta s-ar simti); aplicatia
        // tine minte pozitia ca s-o pastreze dupa „Aplica"
        let s = stare.clone();
        editor_ui.on_diferenta_schimbata(move |k| {
            actiune("editor", "diferenta_schimbata", &format!("{k}"), true);
            if let Some(a) = s.borrow_mut().app.as_mut() {
                a.comanda(Comanda::MergiLaDiferenta(indice(k).unwrap_or(0)));
            }
        });
        let d = deseneaza.clone();
        let cale = gmotion_platforma::cai::cale_configurare().ok();
        editor_ui.on_comuta_plierea(move |pliat| {
            actiune("editor", "comuta_plierea", &format!("{pliat:?}"), false);
            // tinuta minte ca tema: se reciteste configurarea, ca sa nu
            // suprascrie ce s-a schimbat de mana intre timp
            if let Some(cale) = cale.as_ref() {
                stare::salveaza_in_configurare(cale, "plierea", |c| c.pliaza_identicul = pliat);
            }
            d()
        });
        let d = deseneaza.clone();
        editor_ui.on_comuta_alaturat(move |_| {
            actiune("editor", "comuta_alaturat", "", false);
            d()
        });
        // wrap (etapa 19): se redeseneaza cu liniile rupte la latimea panoului
        let d = deseneaza.clone();
        // amanat: o redesenare nu porneste din mijlocul alteia
        editor_ui.on_comuta_wrap(move |pornit| {
            actiune("editor", "comuta_wrap", &format!("{:?}", (&pornit,)), false);
            slint::Timer::single_shot(std::time::Duration::ZERO, d.clone());
        });
        // latimea panoului (nu omul): la pornire si la maximizare veneau doua-
        // trei pe rand, fiecare cu randurile refacute (`comuta_wrap` de doua
        // ori la pornire, cadru de 118 ms dupa comparare). Grupate la 120 ms
        // si doar cu editorul pe ecran: altfel il reface oricum intrarea in el
        let d = deseneaza.clone();
        let st = stare.clone();
        let ceas_wrap = Rc::new(slint::Timer::default());
        editor_ui.on_latime_wrap_schimbata(move || {
            let (d, st) = (d.clone(), st.clone());
            ceas_wrap.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_millis(120),
                move || {
                    let Ok(s) = st.try_borrow() else {
                        gmotion_app::diagnostic::numara(gmotion_app::diagnostic::Contor::ImprumutWrap);
                        tracing::debug!(target: "gmotion::app", "reasezare la wrap sarita: starea e imprumutata");
                        return;
                    };
                    let in_editor = s.app.as_ref().is_some_and(|a| a.ecran() == Ecran::Editor);
                    drop(s);
                    tracing::debug!(target: "gmotion::app", in_editor, "latimea de wrap s-a schimbat");
                    if in_editor {
                        d();
                    }
                },
            );
        });
    }

    // ceasul care aduce progresul compararii de pe celalalt fir. Bate tot
    // timpul, dar nu face nimic cat nu ruleaza nimic.
    let ceas = slint::Timer::default();
    let pornit = Instant::now();
    porneste_garda(pornit);
    {
        let s = stare.clone();
        let d = deseneaza.clone();
        let c_ceas = conectare_ui.as_weak();
        ceas.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(BATAIE_INTERVAL_MS),
            move || {
                BATAIE_MS.store(
                    pornit.elapsed().as_millis() as u64,
                    std::sync::atomic::Ordering::Relaxed,
                );
                // diagnosticul: o bataie intarziata e o oprire a buclei
                let context = || {
                    let ecran = s
                        .try_borrow()
                        .map(|s| format!("{:?}", s.ecran_tinta()))
                        .unwrap_or_else(|_| "?".into());
                    format!("ecran={ecran} dupa={}", ultima_actiune())
                };
                let rapoarte = DIAG.with_borrow_mut(|d| {
                    d.bataie(de_la_pornire(), &gmotion_app::diagnostic::CONTOARE, &context)
                });
                rapoarte.into_iter().for_each(scrie_raportul);
                // jurnalul din fisier, pe disc: tamponul lui aduna cel mult o
                // bataie de linii, ca o cadere sa nu ia cu ea ce s-a scris
                // chiar inainte (K-VIT-DATE-4)
                gmotion_platforma::jurnal::goleste_fisierul();
                // celelalte lucruri de pe alte fire, apoi compararea
                let s_a_schimbat = s.borrow_mut().verifica_lucrarile();
                // salvarea din fundal: ora „salvat la", sau marcaje din `cli`
                let salvata = s.borrow_mut().verifica_salvarea();
                if s_a_schimbat || salvata {
                    d();
                }
                let progres = s.borrow_mut().verifica_compararea();
                match progres {
                    Progres::Nimic => {}
                    // inca ruleaza: bara si ceasul; s-a terminat: tot ecranul
                    Progres::InCurs | Progres::Terminata => d(),
                }
                // Plasa de siguranta: ecranul aratat trebuie sa fie cel pe
                // care-l cere starea. Daca nu e, o redesenare s-a pierdut pe
                // drum si aplicatia ar ramane pe formular dupa o comparare
                // reusita (Mihai, 2026-12-07: „prima oara nu ma baga in
                // ecran, trebuie sa mai dau odata"). Costa o comparatie de
                // numere pe bataie; se repara in cel mult 120 ms, si se
                // scrie in jurnal, ca sa se vada daca se mai intampla.
                if let Some(c) = c_ceas.upgrade() {
                    let tinta = numarul_ecranului(s.borrow().ecran_tinta());
                    let a = c.aplicatie();
                    if a.get_ecran() != tinta {
                        gmotion_app::diagnostic::numara(gmotion_app::diagnostic::Contor::DiscrepantaEcran);
                        tracing::warn!(target: "gmotion::app", aratat = a.get_ecran(), tinta, cerut = ?s.borrow().ecran_tinta(), dupa = %ultima_actiune(), "ecranul aratat nu e cel cerut de stare; il reasez");
                        d();
                    }
                }
            },
        );
    }

    // F11: tot ecranul, din oricare fereastra. Slint tine starea pe
    // fereastra, deci se comuta pe cea care a primit tasta.
    macro_rules! ecran_complet {
        ($ui:expr) => {{
            let w = $ui.as_weak();
            $ui.on_ecran_complet(move || {
                if let Some(ui) = w.upgrade() {
                    let f = ui.window().is_fullscreen();
                    ui.window().set_fullscreen(!f);
                }
            });
        }};
    }
    // Intro-ul D (`fereastra::intro`): un cadru la fiecare bataie cat e pe
    // ecran. Ceasul masoara timp real si il inmulteste cu `intro::VITEZA`
    // (`timpul_machetei`), ca povestea sa incapa in `intro::DURATA`; pe o
    // masina inceata se sar cadre, nu se intarzie. La `T_APLICATIE` ecranul
    // aplicatiei apare pe loc, fara tranzitie, iar logo-ul iese in capul
    // barii pana la `T_GATA`; apoi ceasul se opreste. Orice tasta sau clic
    // sare direct la iesirea in bara.
    let ceas_intrare = Rc::new(slint::Timer::default());
    // s-a cerut saritul (tasta sau clic); ceasul il face la bataia urmatoare
    let sari_intrarea = Rc::new(std::cell::Cell::new(false));
    if stare.borrow().meniu.unde == gmotion_app::meniu::Pornire::Intrare {
        let (m, a) = (meniu_ui.as_weak(), aplicatie.as_weak());
        let s = stare.clone();
        let d = deseneaza.clone();
        let ceas = ceas_intrare.clone();
        let sari = sari_intrarea.clone();
        let salt = std::cell::Cell::new(0f32);
        let c = ceas_intrare.clone();
        // Ceasul porneste la **prima bataie**, nu aici: intre `start` si
        // primul cadru trece crearea ferestrei, care pe Windows poate tine
        // cateva sute de milisecunde (Mihai, 2026-12-07).
        let inceput: std::cell::Cell<Option<std::time::Instant>> = std::cell::Cell::new(None);
        let [cb, ca, ct] =
            gmotion_fereastra::intro::CULORI.map(|c| slint::Color::from_rgb_u8(c[0], c[1], c[2]));
        if let Some(m) = m.upgrade() {
            m.set_c_before(cb);
            m.set_c_after(ca);
            m.set_c_tert(ct);
        }
        c.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(16),
            move || {
                let (Some(m), Some(a)) = (m.upgrade(), a.upgrade()) else {
                    ceas.stop();
                    return;
                };
                let t0 = *inceput.get().get_or_insert_with(std::time::Instant::now);
                inceput.set(Some(t0));
                let scurs = gmotion_fereastra::intro::timpul_machetei(t0.elapsed().as_secs_f32());
                if sari.replace(false) && scurs + salt.get() < gmotion_fereastra::intro::T_APLICATIE
                {
                    salt.set(gmotion_fereastra::intro::T_APLICATIE - scurs);
                }
                let t = scurs + salt.get();
                let dpi = a.window().scale_factor();
                if t < gmotion_fereastra::intro::T_APLICATIE {
                    let z = a.window().size();
                    let c = gmotion_fereastra::intro::cadru(
                        t,
                        z.width as f32 / dpi,
                        z.height as f32 / dpi,
                        dpi,
                    );
                    m.set_cadru(c.imagine);
                    m.set_scara(c.texte.scara);
                    m.set_x0(c.texte.x0);
                    m.set_y0(c.texte.y0);
                    m.set_alfa(c.texte.alfa);
                    m.set_tagline(c.texte.tagline);
                    m.set_stare(c.texte.stare);
                    return;
                }
                // ecranul aplicatiei, pe loc
                if s.borrow_mut().meniu.sari_intrarea() {
                    a.set_durata_tranzitie(0);
                    d();
                    m.set_cadru(slint::Image::default());
                }
                let (sc, lum) = gmotion_fereastra::intro::iesire_in_bara(t);
                a.set_iesire_marca(gmotion_fereastra::intro::logo_iesind(
                    a.get_bara_lata(),
                    dpi,
                    sc,
                    lum,
                    a.get_before_ok(),
                    a.get_after_ok(),
                ));
                a.set_iesire_marca_activa(true);
                if t >= gmotion_fereastra::intro::T_GATA {
                    a.set_iesire_marca_activa(false);
                    a.set_iesire_marca(slint::Image::default());
                    a.set_durata_tranzitie(DURATA_TRANZITIE_MS);
                    ceas.stop();
                }
            },
        );
    }
    {
        let s = stare.clone();
        let sari = sari_intrarea.clone();
        meniu_ui.on_sari(move || {
            if s.borrow().meniu.unde != gmotion_app::meniu::Pornire::Intrare {
                return;
            }
            actiune("meniu", "sari_intrarea", "", false);
            // ceasul intro-ului sare la iesirea in bara, la bataia urmatoare
            sari.set(true);
        });
    }
    {
        // bara laterala: zonele, si cele trei stari ale barii
        {
            // Ajutorul nu e un ecran: se deschide peste cel de acum, acolo
            // unde exista (conectare si lista). Restul id-urilor sunt zone.
            let s = stare.clone();
            let d = deseneaza.clone();
            let (c_ui, l_ui) = (conectare_ui.as_weak(), lista_ui.as_weak());
            aplicatie.on_alege_zona(move |id| {
                actiune("bara", "alege_zona", &format!("{:?}", (&id,)), false);
                // randul unei sesiuni stivuite: se **reia** compararea, nu se
                // porneste una noua (etapa 41, cererea lui Mihai)
                if let Some(i) = gmotion_app::meniu::indice_sesiune(&id) {
                    {
                        let st = &mut *s.borrow_mut();
                        st.offline = false;
                        st.lista_sesiuni = false;
                        st.meniu.deschide_id(gmotion_app::meniu::ID_OFFLINE);
                        st.intra_in_sesiune(i);
                    }
                    d();
                    return;
                }
                // randul „Sesiuni", retras sub conexiuni: ecranul cu toate
                // compararile salvate. Zona aleasa ramane conexiunile, ca
                // Esc sa se intoarca acolo.
                if id == gmotion_app::meniu::ID_SESIUNI {
                    {
                        let st = &mut *s.borrow_mut();
                        st.offline = false;
                        st.lista_sesiuni = true;
                        st.meniu.deschide_id("conexiuni");
                        st.meniu.inchide_bara();
                    }
                    d();
                    return;
                }
                s.borrow_mut().meniu.deschide_id(&id);
                // Ajutorul si setarile se deschid pe ecranul care se vede:
                // lista si conectarea le au pe ale lor, celelalte le primesc
                // din shell (`Dialoguri`). Pana la K-UI-3 mergeau pe
                // conectare si cand ea era ascunsa (editor, deploy, offline).
                let vizibil = c_ui.upgrade().map(|u| u.aplicatie().get_ecran());
                let pe_lista = vizibil == Some(FereastraLista::ECRAN);
                let pe_conectare = vizibil == Some(FereastraConectare::ECRAN);
                if id == gmotion_app::meniu::ID_AJUTOR {
                    if pe_lista {
                        if let Some(u) = l_ui.upgrade() {
                            u.set_arata_ajutorul(true);
                        }
                    } else if pe_conectare {
                        if let Some(u) = c_ui.upgrade() {
                            u.set_arata_ajutorul(true);
                        }
                    } else if let Some(u) = c_ui.upgrade() {
                        u.aplicatie()
                            .global::<gmotion_fereastra::Dialoguri>()
                            .set_ajutor(true);
                    }
                }
                // compararea offline: panoul peste ecranul de conectare. Se
                // deschide si cand o comparare e deja incarcata — atunci
                // `deseneaza` arata conectarea cat panoul e deschis.
                // jurnalul: panoul se trage de langa bara, peste ecranul de
                // acum. Al doilea clic pe rand il inchide.
                if id == gmotion_app::meniu::ID_JURNAL {
                    if let Some(u) = c_ui.upgrade() {
                        let j = u.aplicatie().global::<gmotion_fereastra::Jurnal>();
                        j.set_deschis(!j.get_deschis());
                    }
                }
                // compararea offline e un ecran: intrand in alta zona se
                // iese din el, deci flagul urmeaza zona aleasa
                // Ajutorul, setarile si jurnalul se deschid peste ecranul de
                // acum: nu scot din editorul spatiului.
                let peste = id == gmotion_app::meniu::ID_AJUTOR
                    || id == gmotion_app::meniu::ID_CONFIGURARE
                    || id == gmotion_app::meniu::ID_JURNAL;
                if !peste {
                    let mut st = s.borrow_mut();
                    if id == gmotion_app::meniu::ID_OFFLINE {
                        // sesiunile offline se vad in editor (etapa 48)
                        st.intra_in_offline();
                    } else {
                        // zona de sesiuni si editorul spatiului sunt tot
                        // ecrane: alta zona le inchide
                        st.lista_sesiuni = false;
                        st.in_spatiu = false;
                        st.offline = false;
                    }
                }
                // setarile: tot peste ecranul de acum, ca ajutorul. Textul
                // certificatului se pune la deschidere, nu la fiecare
                // redesenare: panoul il arata doar cat e deschis.
                if id == gmotion_app::meniu::ID_CONFIGURARE {
                    let cert = {
                        let st = s.borrow();
                        st.conectare.text_certificat_in(st.conectare.limba)
                    };
                    if pe_lista {
                        if let Some(u) = l_ui.upgrade() {
                            u.set_certificat(cert.into());
                            u.set_arata_setarile(true);
                        }
                    } else if pe_conectare {
                        if let Some(u) = c_ui.upgrade() {
                            u.set_certificat(cert.into());
                            u.set_arata_setarile(true);
                        }
                    } else if let Some(u) = c_ui.upgrade() {
                        let d = u.aplicatie().global::<gmotion_fereastra::Dialoguri>();
                        d.set_certificat(cert.into());
                        d.set_setari(true);
                    }
                }
                d();
            });
        }
        pe_stare!(aplicatie.on_redenumeste_sesiunea(|st, id, nume| {
            if let Some(i) = gmotion_app::meniu::indice_sesiune(&id) {
                st.redenumeste_sesiunea(i, &nume);
            }
        }));
        pe_stare!(aplicatie.on_uita_sesiunea(|st, id| {
            if let Some(i) = gmotion_app::meniu::indice_sesiune(&id) {
                st.ignora_recenta(i);
            }
        }));
        pe_stare!(aplicatie.on_deschide_bara(|st| st.meniu.deschide_bara()));
        pe_stare!(aplicatie.on_inchide_bara(|st| st.meniu.inchide_bara()));
        {
            let s = stare.clone();
            let d = deseneaza.clone();
            let a = aplicatie.as_weak();
            aplicatie.on_comuta_latimea_barii(move || {
                actiune("aplicatie", "comuta_latimea_barii", "()", false);
                let incape = a.upgrade().is_some_and(|a| !a.get_ingusta());
                s.borrow_mut().meniu.comuta_latimea_cat_incape(incape);
                d();
            });
        }
        // fereastra a trecut pragul ecranului de acum: regula are iar cuvantul, ca
        // la o schimbare de ecran, iar redesenarea reaseaza bara
        // (`EcranAplicatie::bara_stransa`)
        //
        // Nu pe loc: `changed width` vine si cat fereastra se arata din
        // `deseneaza`, care tine starea imprumutata. O fereastra repusa sub
        // prag (`prag_bara_lata`) cadea la pornire cu „RefCell already
        // borrowed". Pe bataia urmatoare starea e libera.
        {
            let s = stare.clone();
            let d = deseneaza.clone();
            aplicatie.on_ingustare_schimbata(move || {
                actiune("aplicatie", "ingustare_schimbata", "()", false);
                let (s, d) = (s.clone(), d.clone());
                slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                    s.borrow_mut().meniu.ecran_schimbat();
                    d();
                });
            });
        }
        // Esc pe un ecran „in curand" duce in prima zona: altfel ramai pe un
        // ecran care nu face nimic
        pe_stare!(curand_ui.on_inapoi(|st| {
            st.meniu.deschide_id("conexiuni");
        }));
        // butonul „Mergi la Conexiuni" al zonei care cere intai o conexiune
        pe_stare!(curand_ui.on_actioneaza(|st| {
            st.meniu.deschide_id("conexiuni");
        }));
    }
    ecran_complet!(conectare_ui);
    ecran_complet!(lista_ui);
    ecran_complet!(editor_ui);
    ecran_complet!(deploy_ui);

    // previzualizarea: se intra direct in lista, cu toate bazele bifate
    if previzualizare {
        stare.borrow_mut().porneste_previzualizarea();
    }

    deseneaza();
    // primul ecran apare pe loc; de aici incolo ecranele trec unul in altul
    // (cu intro, tranzitiile pornesc abia dupa el: aplicatia apare din intro
    // fara tranzitie, ca in macheta; le porneste ceasul intro-ului)
    if stare.borrow().meniu.unde != gmotion_app::meniu::Pornire::Intrare {
        let a = aplicatie.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(400), move || {
            if let Some(a) = a.upgrade() {
                a.set_durata_tranzitie(DURATA_TRANZITIE_MS);
            }
        });
    }
    slint::run_event_loop().map_err(|e| e.to_string())?;
    // ce a ramas amanat se scrie la iesire
    if amanata.get().in_asteptare() {
        salveaza();
    }
    // si cea care inca se scrie pe alt fir
    stare.borrow_mut().termina_salvarea();
    // jurnalul tamponat, pe disc, inainte de o repornire care inlocuieste
    // procesul (K-VIT-DATE-4)
    gmotion_platforma::jurnal::goleste_fisierul();
    // exe-ul a fost inlocuit: pornesc versiunea noua, cu aceleasi argumente
    if reporneste.load(std::sync::atomic::Ordering::SeqCst) {
        match gmotion_app::actualizare::reporneste() {
            Ok(()) => tracing::info!(target: "gmotion::app", "repornesc pe versiunea noua"),
            Err(e) => {
                return Err(format!(
                "Versiunea noua e pusa, dar nu am putut-o porni: {e}. Porneste aplicatia din nou."
            ))
            }
        }
    }
    Ok(())
}

/// Ce intoarce `leaga_actualizarea`: steagul de repornire si cum se rescrie
/// textul din „Despre" in limba noua.
type LegaturaActualizare = (
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    Rc<dyn Fn(&Aplicatie)>,
);

/// Actualizarea (etapa 35): verificarea la pornire pe alt fir, butoanele
/// globalului `Actualizare` (bara laterala si „Despre"), repornirea.
/// Intoarce steagul pus cand exe-ul a fost inlocuit: dupa bucla de
/// evenimente, aplicatia porneste versiunea noua.
fn leaga_actualizarea(a: &Aplicatie) -> LegaturaActualizare {
    use gmotion_app::actualizare as act;
    use gmotion_fereastra::StareActualizare;
    use std::sync::{atomic::AtomicBool, Arc, Mutex};

    let reporneste = Arc::new(AtomicBool::new(false));
    // versiunea de aplicat, gasita de ultima verificare
    let de_aplicat: Arc<Mutex<Option<gmotion_platforma::actualizare::Manifest>>> = Arc::default();
    let ruleaza = gmotion_platforma::actualizare::versiune_curenta().text();

    // ultima stare: la schimbarea limbii, textul se scrie din nou
    let ultima: Arc<Mutex<StareActualizare>> = Arc::new(Mutex::new(StareActualizare::Caut));
    // textul se scrie in limba curenta a ferestrei
    let pune_starea = {
        let ruleaza = ruleaza.clone();
        let ultima = ultima.clone();
        move |a: &Aplicatie, s: &StareActualizare| {
            if let Ok(mut u) = ultima.lock() {
                *u = s.clone();
            }
            let l = gmotion_fereastra::texte::Limba::din_nume(
                &a.global::<gmotion_fereastra::Texte>().get_cod_limba(),
            )
            .unwrap_or_default();
            a.global::<gmotion_fereastra::Actualizare>()
                .set_stare(gmotion_fereastra::text_actualizare(l, &ruleaza, s).into());
        }
    };

    let cauta = {
        let slab = a.as_weak();
        let de_aplicat = de_aplicat.clone();
        let pune_starea = pune_starea.clone();
        move || {
            let Some(a) = slab.upgrade() else { return };
            let g = a.global::<gmotion_fereastra::Actualizare>();
            if g.get_lucreaza() {
                return;
            }
            g.set_lucreaza(true);
            pune_starea(&a, &StareActualizare::Caut);
            let slab = a.as_weak();
            let de_aplicat = de_aplicat.clone();
            let pune_starea = pune_starea.clone();
            std::thread::spawn(move || {
                let r = act::verifica();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(a) = slab.upgrade() else { return };
                    let (s, m) = act::ce_arat(&r);
                    let g = a.global::<gmotion_fereastra::Actualizare>();
                    g.set_lucreaza(false);
                    g.set_disponibila(m.is_some());
                    g.set_versiune_noua(
                        m.as_ref()
                            .map(|m| m.commit_scurt().to_string())
                            .unwrap_or_default()
                            .into(),
                    );
                    if let Ok(mut d) = de_aplicat.lock() {
                        *d = m;
                    }
                    pune_starea(&a, &s);
                });
            });
        }
    };

    let aplica = {
        let slab = a.as_weak();
        let reporneste = reporneste.clone();
        let pune_starea = pune_starea.clone();
        move || {
            let Some(a) = slab.upgrade() else { return };
            let g = a.global::<gmotion_fereastra::Actualizare>();
            let m = de_aplicat.lock().ok().and_then(|d| d.clone());
            let Some(m) = m else { return };
            if g.get_lucreaza() {
                return;
            }
            g.set_lucreaza(true);
            // panoul de instalare, peste tot: pana la 2026-12-07 nu se vedea
            // nimic cat se descarca, si Mihai apasa a doua oara
            g.set_instaleaza(true);
            g.set_progres(-1.0);
            g.set_pas(Default::default());
            pune_starea(
                &a,
                &StareActualizare::Descarc {
                    versiune: m.afisata(),
                },
            );
            tracing::info!(target: "gmotion::app", commit = m.commit_scurt(), "actualizez");
            let slab = a.as_weak();
            let reporneste = reporneste.clone();
            let pune_starea = pune_starea.clone();
            std::thread::spawn(move || {
                let pentru_pas = slab.clone();
                let r = act::aplica_cu_pasi(&m, &move |p| {
                    let (facute, din, text) = pas_actualizare(&p);
                    let slab = pentru_pas.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(a) = slab.upgrade() else { return };
                        let g = a.global::<gmotion_fereastra::Actualizare>();
                        let t = a.global::<gmotion_fereastra::Texte>();
                        g.set_pas(
                            match &text {
                                Some(nume) => format!(
                                    "{} {nume}  {}/{din}",
                                    t.get_actualizare_instalez(),
                                    facute + 1
                                ),
                                None => t.get_actualizare_repornesc().to_string(),
                            }
                            .into(),
                        );
                        g.set_progres(if din == 0 {
                            -1.0
                        } else {
                            // descarcarea e prima jumatate, inlocuirea a doua
                            facute as f32 / din as f32
                        });
                    });
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(a) = slab.upgrade() else { return };
                    match r {
                        Ok(()) => {
                            // inchiderea obisnuita (locul ferestrei, sesiunea),
                            // apoi `ruleaza` porneste exe-ul nou
                            reporneste.store(true, std::sync::atomic::Ordering::SeqCst);
                            a.window()
                                .dispatch_event(slint::platform::WindowEvent::CloseRequested);
                        }
                        Err(e) => {
                            tracing::warn!(target: "gmotion::app", eroare = %e, "actualizarea a cazut");
                            let g = a.global::<gmotion_fereastra::Actualizare>();
                            g.set_lucreaza(false);
                            g.set_instaleaza(false);
                            pune_starea(&a, &StareActualizare::Eroare(e));
                        }
                    }
                });
            });
        }
    };

    let g = a.global::<gmotion_fereastra::Actualizare>();
    g.on_aplica(aplica);
    g.on_cauta(cauta.clone());
    act::curata_la_pornire();
    if std::env::var_os(act::VAR_FARA_VERIFICARE).is_some() {
        pune_starea(
            a,
            &StareActualizare::Eroare(format!(
                "{} (verificarea la pornire e oprita)",
                act::VAR_FARA_VERIFICARE
            )),
        );
    } else {
        cauta();
    }
    let reface: Rc<dyn Fn(&Aplicatie)> = Rc::new(move |a: &Aplicatie| {
        let s = ultima
            .lock()
            .map(|u| u.clone())
            .unwrap_or(StareActualizare::Caut);
        pune_starea(a, &s);
    });
    (reporneste, reface)
}

/// Cerul ecranului „in curand": o imagine facuta o data per marime de
/// fereastra, nu un desen pe fiecare cadru. La 1920x1080 facerea tine
/// ~50 ms, iar desenarea imaginii costa ~2,7 ms pe cadru fata de un fond
/// plin (`masura_cer`, 2026-11-28). De-aia ecranele de lucru n-o primesc.
fn asigura_cerul(c: &FereastraCurand, facut: &Memorie<(u32, u32)>) {
    let d = c.window().size();
    let (w, h) = (d.width.max(16), d.height.max(16));
    if !facut.s_a_schimbat((w, h)) {
        return;
    }
    let t = std::time::Instant::now();
    c.set_cer(gmotion_fereastra::cer::cer(w, h));
    tracing::debug!(target: "gmotion::app", latime = w, inaltime = h, ms = t.elapsed().as_millis(), "cerul facut");
}

#[cfg(test)]
mod teste {
    use super::*;

    #[test]
    fn progresul_actualizarii_creste_pana_la_capat() {
        use gmotion_platforma::actualizare::PasActualizare as P;
        let d = pas_actualizare(&P::Descarc {
            nume: "gmotion-ui.exe",
            facute: 0,
            din: 3,
        });
        assert_eq!(d, (0, 6, Some("gmotion-ui.exe".to_string())));
        // inlocuirea incepe de la jumatatea drumului
        let i = pas_actualizare(&P::Inlocuiesc {
            nume: "gmotion.exe",
            facute: 0,
            din: 3,
        });
        assert_eq!(i.0, 3);
        assert_eq!(i.1, 6);
        let g = pas_actualizare(&P::Gata { din: 3 });
        assert_eq!(g, (6, 6, None), "la final bara e plina si n-are fisier");
    }
}
