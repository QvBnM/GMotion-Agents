//! Interfata nativa GMotion.
//!
//! **Se strica astfel:** ce vede utilizatorul nu corespunde motorului (alt
//! aliniament, alte culori decat ce a decis `core`), sau fereastra nu se
//! deseneaza deloc pe un server fara GPU. Desenarea e prin Slint, cu randare
//! software (merge si prin RDP); modelele se construiesc aici, in Rust, si se
//! testeaza fara fereastra.
//!
//! Culorile si fonturile vin din `jetoane` (designul aprobat) si se pun in
//! globalul `Tema` cu [`aplica_tema`] — in `.slint` nu se scrie nicio culoare.

pub mod cer;
pub mod dublu_clic;
pub mod glife;
pub mod harta;
pub mod intro;
pub mod jetoane;
pub mod marca;
pub mod model_arbore;
pub mod model_conectare;
pub mod model_deploy;
pub mod model_editor;
pub mod model_lista;
pub mod model_taburi;
pub mod scara;
pub mod texte;

slint::include_modules!();

/// Orice are in spate fereastra unica: `Aplicatie` insasi si fiecare ecran
/// din ea (`FereastraLista`, ...). Functiile care pun tema, limba sau scara
/// iau asta, ca sa mearga cu oricare.
pub trait AreAplicatie {
    fn aplicatie(&self) -> &Aplicatie;
}

impl AreAplicatie for Aplicatie {
    fn aplicatie(&self) -> &Aplicatie {
        self
    }
}

// Tipurile per ecran, generate de `build.rs` (vezi `build_shell.rs`).
include!(concat!(env!("OUT_DIR"), "/ecrane.rs"));

#[cfg(test)]
#[path = "../build_shell.rs"]
#[allow(dead_code)]
mod build_shell;

pub use jetoane::Mod;
use model_editor::{Bucata, Marcaj, ModelEditor, RandAfisat, Sintaxa, Stare};
use slint::{Color, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};

/// Pune textele limbii alese in globalul `Texte`. Se cheama inainte de orice
/// afisare si din nou la fiecare schimbare de limba, ca `aplica_tema`.
pub fn aplica_limba(ui: &impl AreAplicatie, l: texte::Limba) {
    let g = slint::ComponentHandle::global::<Texte>(ui.aplicatie());
    macro_rules! pune {
        ($($camp:ident $set:ident),* $(,)?) => {
            // destructurare fara `..`: un camp din `Texte` lipsa din lista
            // nu compileaza, deci nu poate ramane nepus
            let texte::Texte { $($camp),* } = *texte::texte(l);
            $( g.$set($camp.into()); )*
        };
    }
    cu_textele!(pune);
}

/// Textul ferestrei de ajutor (F1), in limba data. Intr-un singur loc, ca
/// ecranele sa nu spuna lucruri diferite despre aceleasi taste.
pub fn ajutor(l: texte::Limba) -> &'static str {
    l.alege(AJUTOR, AJUTOR_EN)
}

/// Textul ecranului „Despre": versiunea, componentele terte cu licentele lor
/// si unde sunt jurnalul si datele, ca o problema sa se poata trimite cu
/// fisierul potrivit. Atribuirea Slint o face `AboutSlint`, sub text.
pub fn text_despre(
    l: texte::Limba,
    versiune: &str,
    jurnal: Option<&std::path::Path>,
    date: Option<&std::path::Path>,
) -> String {
    let cale = |c: Option<&std::path::Path>| {
        c.map_or_else(
            || l.alege("(necunoscut)", "(unknown)").to_string(),
            |c| c.display().to_string(),
        )
    };
    format!(
        "GMotion {versiune}\n\n{}\n\n{}\n\
         \u{2022} Slint ({}): Slint Royalty-free License 2.0.\n\
         \u{2022} {}: SIL Open Font License 1.1.\n\
         \u{2022} tiberius ({}): MIT / Apache-2.0.\n\
         \u{2022} {}\n\n\
         {}:\n{}\n{}:\n{}",
        l.alege(
            "Compara obiectele SQL Server (proceduri, functii, view-uri, triggere) dintre o baza Before (starea de dinainte) si una After (starea de dupa) si pregateste deploy-ul, cu revenire.",
            "Compares SQL Server objects (procedures, functions, views, triggers) between a Before database (the state before) and an After one (the state after) and prepares the deploy, with rollback.",
        ),
        l.alege("Componente terte:", "Third-party components:"),
        l.alege("interfata", "user interface"),
        l.alege("Fonturile Geist si Geist Mono", "The Geist and Geist Mono fonts"),
        l.alege("conexiunea SQL Server", "SQL Server connection"),
        l.alege(
            "restul bibliotecilor Rust: MIT si/sau Apache-2.0, lista completa in Cargo.lock.",
            "the other Rust libraries: MIT and/or Apache-2.0, full list in Cargo.lock.",
        ),
        l.alege("Jurnalul acestei sesiuni", "This session's log"),
        cale(jurnal),
        l.alege("Datele aplicatiei", "Application data"),
        cale(date),
    )
}

/// Ce se stie despre actualizare, pentru textul din „Despre" (etapa 35).
/// Datele vin din `platforma::actualizare`, traduse de aplicatie: fereastra
/// nu depinde de platforma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StareActualizare {
    /// Verificarea ruleaza.
    Caut,
    LaZi,
    /// Exista o versiune publicata mai noua: numarul ei (`4.79`), data,
    /// mesajul. Aplicatia trimite numarul, nu commit-ul: commit-ul ramane in
    /// jurnal, omul citeste versiunea (Mihai, 2026-12-17).
    Noua {
        versiune: String,
        data: String,
        mesaj: String,
    },
    /// Ruleaza ceva mai nou decat ce e publicat.
    MaiNoua {
        versiune: String,
    },
    /// Binar compilat local: nu se stie din ce commit.
    Local {
        versiune: String,
        data: String,
    },
    /// Se descarca versiunea noua.
    Descarc {
        versiune: String,
    },
    /// Mesajul erorii, cu codul ei (`[GM-PLAT-012] ...`).
    Eroare(String),
}

/// Textul starii actualizarii, in limba data: ce ruleaza si ce s-a aflat.
pub fn text_actualizare(l: texte::Limba, ruleaza: &str, s: &StareActualizare) -> String {
    let ce = match s {
        StareActualizare::Caut => l
            .alege(
                "Caut versiunea publicata...",
                "Looking for the published version...",
            )
            .to_string(),
        StareActualizare::LaZi => l
            .alege(
                "Rulezi ultima versiune publicata.",
                "You are running the latest published version.",
            )
            .to_string(),
        StareActualizare::Noua {
            versiune,
            data,
            mesaj,
        } => format!(
            "{} {versiune} ({}): {mesaj}",
            l.alege("Versiune noua publicata:", "New version published:"),
            data.get(..10).unwrap_or(data)
        ),
        StareActualizare::MaiNoua { versiune } => format!(
            "{} {versiune}.",
            l.alege(
                "Rulezi o versiune mai noua decat cea publicata,",
                "You are running a newer version than the published one,"
            )
        ),
        StareActualizare::Local { versiune, data } => format!(
            "{} {versiune} ({}).",
            l.alege(
                "Versiune compilata local, nu se stie din ce commit. Ultima publicata:",
                "Locally built version, its commit is unknown. Latest published:"
            ),
            data.get(..10).unwrap_or(data)
        ),
        StareActualizare::Descarc { versiune } => format!(
            "{} {versiune}...",
            l.alege("Descarc si verific", "Downloading and checking")
        ),
        StareActualizare::Eroare(e) => format!(
            "{} {e}",
            l.alege("Nu s-a putut verifica:", "Could not check:")
        ),
    };
    format!("{} {ruleaza}\n{ce}", l.alege("Versiunea:", "Version:"))
}

/// Ajutorul in romana. Partile sunt Before si After, ca in restul ferestrei
/// (`docs/agenti/fereastra.md`); fara butoane care nu mai exista (K-UI-12).
pub const AJUTOR: &str = "\
GMotion compara obiectele programabile (proceduri, functii, view-uri, \
triggere) dintr-o baza Before (starea de dinainte) cu una sau mai multe \
baze After (starea de dupa), si scrie scripturile de deploy, cu revenire. \
Citeste; nu scrie nimic pe server.\n\
\n\
CONEXIUNI\n\
  Alege serverul si baza Before in stanga, serverul si bazele After in \
dreapta. Bifeaza mai multe baze After ca sa le compari pe toate cu acelasi \
Before deodata.\n\
  Conecteaza          spune ce raspunde serverul (editie, sistem, cate baze).\n\
  Ctrl+Enter          porneste compararea.\n\
  Esc                 anuleaza compararea care ruleaza.\n\
  Doua bucati de cod, fara server: Comparare offline, din bara din stanga.\n\
\n\
LISTA\n\
  Ctrl+J K / sageti  obiectul urmator, anterior\n\
  Enter          deschide obiectul in editor\n\
  Ctrl+R         revizuit\n\
  Ctrl+I         pune sau scoate din planul de deploy\n\
  Ctrl+O         omite obiectul\n\
  Ctrl+F         cauta\n\
  Ctrl+H         harta: toate obiectele dintr-o privire; Esc inapoi\n\
  Clic pe capul unei coloane sorteaza; al doilea clic inverseaza.\n\
\n\
EDITOR\n\
  Esc            inapoi la lista\n\
  Ctrl+J K       obiectul urmator, anterior (si PageDown, PageUp)\n\
  Ctrl+N         diferenta urmatoare (si F7)\n\
  Ctrl+Shift+N   diferenta anterioara (si Shift+F7)\n\
  Ctrl+P         cauta un obiect in coloana listei\n\
  Ctrl+U         alaturat / unificat\n\
  Ctrl+L         rupe liniile lungi\n\
  Shift+sageti   deruleaza codul pe orizontala (liniile lungi); Home inapoi\n\
  Ctrl+E         editeaza textul final de mana\n\
  Ctrl+G         modul ghidat (fiecare diferenta pe rand)\n\
  Ctrl+R / I / O revizuit, in plan, omite\n\
  Ctrl+B         ascunde sau arata coloana listei\n\
  Ctrl+W         inchide tabul\n\
  Ctrl+Z         anuleaza ultima schimbare a textului final\n\
\n\
DEPLOY\n\
  Esc            inapoi la lista\n\
  sus / jos      pasul anterior, urmator\n\
  Space          arata sau ascunde scriptul pasului (cand lista e lunga)\n\
  Ctrl+F         cauta un pas (cand lista e lunga)\n\
  Planul se verifica inainte de scriere (ca bazele n-au mai fost atinse de \
la comparare), iar revenirea se scrie inaintea scripturilor.\n\
\n\
F1 deschide si inchide fereastra asta. F11 trece pe tot ecranul.";

/// Ajutorul in engleza; aceleasi taste, aceeasi ordine ca `AJUTOR`.
pub const AJUTOR_EN: &str = "\
GMotion compares programmable objects (procedures, functions, views, \
triggers) in a Before database (the state before) with one or more After \
databases (the state after), and writes the deploy scripts, with rollback. \
It only reads; it writes nothing on the server.\n\
\n\
CONNECTIONS\n\
  Choose the server and the Before database on the left, the server and the \
After databases on the right. Tick several After databases to compare all of \
them with the same Before at once.\n\
  Connect             shows what the server answers (edition, system, databases).\n\
  Ctrl+Enter          starts the comparison.\n\
  Esc                 cancels the running comparison.\n\
  Two pieces of code, no server: Offline comparison, in the bar on the left.\n\
\n\
LIST\n\
  Ctrl+J K / arrows  next, previous object\n\
  Enter          open the object in the editor\n\
  Ctrl+R         reviewed\n\
  Ctrl+I         add to or remove from the deploy plan\n\
  Ctrl+O         skip the object\n\
  Ctrl+F         search\n\
  Ctrl+H         map: every object at a glance; Esc back\n\
  Click a column header to sort; a second click reverses.\n\
\n\
EDITOR\n\
  Esc            back to the list\n\
  Ctrl+J K       next, previous object (also PageDown, PageUp)\n\
  Ctrl+N         next difference (also F7)\n\
  Ctrl+Shift+N   previous difference (also Shift+F7)\n\
  Ctrl+P         find an object in the list column\n\
  Ctrl+U         side by side / unified\n\
  Ctrl+L         wrap long lines\n\
  Shift+arrows   scroll the code horizontally (long lines); Home back\n\
  Ctrl+E         edit the final text by hand\n\
  Ctrl+G         guided mode (each difference in turn)\n\
  Ctrl+R / I / O reviewed, in plan, skip\n\
  Ctrl+B         hide or show the list column\n\
  Ctrl+W         close the tab\n\
  Ctrl+Z         undo the last change to the final text\n\
\n\
DEPLOY\n\
  Esc            back to the list\n\
  up / down      previous, next step\n\
  Space          show or hide the script of the step (when the list is long)\n\
  Ctrl+F         find a step (when the list is long)\n\
  The plan is checked before writing (that the databases were not touched \
since the comparison), and the rollback is written before the scripts.\n\
\n\
F1 opens and closes this window. F11 goes full screen.";

fn culoare(c: jetoane::Culoare) -> Color {
    // peste `0xffffff` jetonul are si octet de transparenta (`0xAARRGGBB`):
    // asa stau umbrele si voalurile in paleta, nu scrise de mana in `.slint`
    let a = if c > 0xff_ffff {
        (c >> 24) & 0xff
    } else {
        0xff
    };
    Color::from_argb_u8(
        a as u8,
        ((c >> 16) & 0xff) as u8,
        ((c >> 8) & 0xff) as u8,
        (c & 0xff) as u8,
    )
}

/// Lista jetoanelor din `Tema`: campul din `Paleta`, setter-ul si getter-ul
/// Slint. O singura lista, din care se umple tema si se face testul care
/// prinde un jeton uitat (ar ramane transparent):
/// `aplica_tema_pune_fiecare_jeton_in_slint_in_ambele_moduri`.
///
/// Un jeton nou se adauga in trei locuri: campul in `jetoane::Paleta` (cu
/// valoare in ambele palete), proprietatea in `Tema` din `comune.slint` si
/// linia de aici. Compilatorul prinde campul lipsa de aici si linia fara
/// proprietate in `Tema`; **nu prinde** o proprietate pusa in `Tema` si uitata
/// in rest: ramane transparenta, iar ecranul o deseneaza invizibil.
macro_rules! cu_jetoanele {
    ($m:ident) => {
        $m!(
        fundal set_fundal get_fundal,
        suprafata set_suprafata get_suprafata,
        strat set_strat get_strat,
        apasat set_apasat get_apasat,
        contur_focus set_contur_focus get_contur_focus,
        sapat_adanc set_sapat_adanc get_sapat_adanc,
        sapat_muchie set_sapat_muchie get_sapat_muchie,
        cod_fundal set_cod_fundal get_cod_fundal,
        panou_sursa set_panou_sursa get_panou_sursa,
        cap_sursa set_cap_sursa get_cap_sursa,
        cap_baza set_cap_baza get_cap_baza,
        contur_baza set_contur_baza get_contur_baza,
        linie set_linie get_linie,
        linie_slaba set_linie_slaba get_linie_slaba,
        text set_text get_text,
        text_secundar set_text_secundar get_text_secundar,
        text_tert set_text_tert get_text_tert,
        selectie set_selectie get_selectie,
        pe_selectie set_pe_selectie get_pe_selectie,
        accent set_accent get_accent,
        pe_accent set_pe_accent get_pe_accent,
        accent_text set_accent_text get_accent_text,
        tine set_tine get_tine,
        pe_tine set_pe_tine get_pe_tine,
        mod_text set_mod_text get_mod_text,
        mod_fundal set_mod_fundal get_mod_fundal,
        mod_bara set_mod_bara get_mod_bara,
        mod_inlinie set_mod_inlinie get_mod_inlinie,
        add_text set_add_text get_add_text,
        add_fundal set_add_fundal get_add_fundal,
        add_bara set_add_bara get_add_bara,
        add_inlinie set_add_inlinie get_add_inlinie,
        del_text set_del_text get_del_text,
        del_fundal set_del_fundal get_del_fundal,
        del_bara set_del_bara get_del_bara,
        del_inlinie set_del_inlinie get_del_inlinie,
        set_bara set_set_bara get_set_bara,
        ident set_ident get_ident,
        before set_before get_before,
        after set_after get_after,
        ok set_ok get_ok,
        harta_mod set_harta_mod get_harta_mod,
        harta_add set_harta_add get_harta_add,
        harta_del set_harta_del get_harta_del,
        harta_gol set_harta_gol get_harta_gol,
        hasura_a set_hasura_a get_hasura_a,
        hasura_b set_hasura_b get_hasura_b,
        s_cuvant set_s_cuvant get_s_cuvant,
        s_sir set_s_sir get_s_sir,
        s_numar set_s_numar get_s_numar,
        s_variabila set_s_variabila get_s_variabila,
        s_comentariu set_s_comentariu get_s_comentariu,
        umbra_mica set_umbra_mica get_umbra_mica,
        umbra_mare set_umbra_mare get_umbra_mare,
        voal set_voal get_voal,
        fundal_monitor set_fundal_monitor get_fundal_monitor,
        banda_eroare set_banda_eroare get_banda_eroare,
        banda_atentie set_banda_atentie get_banda_atentie,
        inchidere set_inchidere get_inchidere,
        inchidere_apasat set_inchidere_apasat get_inchidere_apasat,
        pe_inchidere set_pe_inchidere get_pe_inchidere,
        cadre_bune set_cadre_bune get_cadre_bune,
        cadre_lente set_cadre_lente get_cadre_lente,
        pat_sigla set_pat_sigla get_pat_sigla
        )
    };
}

/// Pune paleta modului ales in globalul `Tema`. Se cheama inainte de orice
/// afisare si din nou la fiecare comutare de mod: in `.slint` culorile nu au
/// valori implicite, tocmai ca sa nu existe o a doua lista de culori pe care
/// nu o verifica nimeni.
pub fn aplica_tema(ui: &impl AreAplicatie, m: Mod) {
    let t = slint::ComponentHandle::global::<Tema>(ui.aplicatie());
    let p = m.paleta();
    t.set_font_ui(jetoane::FONT_UI.into());
    t.set_font_mono(jetoane::FONT_MONO.into());
    t.set_intunecat(m == Mod::Intunecat);
    macro_rules! pune {
        ($($camp:ident $set:ident $get:ident),* $(,)?) => {
            // destructurare fara `..`: un camp din `Paleta` lipsa din lista
            // de mai sus nu compileaza, deci nu poate ramane nepus in tema
            let jetoane::Paleta { $($camp),* } = *p;
            $( t.$set(culoare($camp)); )*
        };
    }
    cu_jetoanele!(pune);
    // ecranele spatiale nu asculta de comutatorul de tema: pe cer, paleta
    // luminoasa ar fi text alb pe alb
    let sp = slint::ComponentHandle::global::<Spatiu>(ui.aplicatie());
    let jetoane::Spatiu {
        text,
        text_secundar,
        text_tert,
        rand,
        rand_hover,
        rand_ales,
        linie,
        accent,
        pe_accent,
    } = jetoane::SPATIU;
    sp.set_text(culoare(text));
    sp.set_text_secundar(culoare(text_secundar));
    sp.set_text_tert(culoare(text_tert));
    sp.set_rand(culoare(rand));
    sp.set_rand_hover(culoare(rand_hover));
    sp.set_rand_ales(culoare(rand_ales));
    sp.set_linie(culoare(linie));
    sp.set_accent(culoare(accent));
    sp.set_pe_accent(culoare(pe_accent));
}

/// Pune randurile unei liste Slint **pe loc**, cand numarul lor nu s-a
/// schimbat: un model nou la fiecare redesenare recrea randurile, deci al
/// doilea clic al unui dublu clic cadea pe alt rand si dublu clicul nu se
/// forma niciodata (gasit pe Windows, 2026-11-19). Intoarce modelul de pus,
/// sau `None` daca s-a actualizat cel vechi.
fn pe_loc<T: Clone + PartialEq + 'static>(vechi: ModelRc<T>, noi: Vec<T>) -> Option<ModelRc<T>> {
    use slint::Model;
    if let Some(v) = vechi.as_any().downcast_ref::<VecModel<T>>() {
        if v.row_count() == noi.len() {
            for (i, r) in noi.into_iter().enumerate() {
                if v.row_data(i).as_ref() != Some(&r) {
                    v.set_row_data(i, r);
                }
            }
            return None;
        }
    }
    Some(ModelRc::new(VecModel::from(noi)))
}

/// Limba pusa in `Texte` de ultimul [`aplica_limba`]; inainte de el, romana.
///
/// Asa afla fiecare ecran limba (`Limba` sta in `core`). Un text pentru om
/// facut in Rust (`model_deploy`, editorul, lista, conectarea) trece prin
/// `limba.alege(ro, en)` sau `limba.numar(..)` cu limba de aici, altfel ramane
/// in romana cand fereastra e in engleza.
pub fn limba_curenta(ui: &impl AreAplicatie) -> texte::Limba {
    texte::Limba::din_nume(&slint::ComponentHandle::global::<Texte>(ui.aplicatie()).get_cod_limba())
        .unwrap_or_default()
}

/// Modul pus in `Tema` de ultimul [`aplica_tema`].
pub fn mod_curent(ui: &impl AreAplicatie) -> Mod {
    if slint::ComponentHandle::global::<Tema>(ui.aplicatie()).get_intunecat() {
        Mod::Intunecat
    } else {
        Mod::Luminos
    }
}

/// Tigla hasurii de pe partea fara linii: dungi la 135°, din paleta modului.
///
/// E o imagine pictata aici, nu o culoare din `Tema`: la comutarea temei
/// trebuie repictata explicit, altfel ramane in culorile modului vechi. La fel
/// orice altceva desenat in Rust din paleta (harta, de exemplu).
pub fn tigla_hasura(m: Mod) -> Image {
    let (pas, pixeli) = tigla_pixeli(m.paleta());
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(pas, pas);
    buf.make_mut_slice().copy_from_slice(&pixeli);
    Image::from_rgba8(buf)
}

/// Pixelii tiglei, separat de Slint ca sa se poata verifica: dungile trebuie
/// sa se imbine cand tigla se repeta (de-aia pasul imparte latura exact).
fn tigla_pixeli(paleta: &jetoane::Paleta) -> (u32, Vec<Rgba8Pixel>) {
    const PAS: u32 = 7;
    let p = |c: jetoane::Culoare| Rgba8Pixel {
        r: ((c >> 16) & 0xff) as u8,
        g: ((c >> 8) & 0xff) as u8,
        b: (c & 0xff) as u8,
        a: 255,
    };
    let mut v = Vec::with_capacity((PAS * PAS) as usize);
    for y in 0..PAS {
        for x in 0..PAS {
            v.push(if (x + y) % PAS == 0 {
                p(paleta.hasura_b)
            } else {
                p(paleta.hasura_a)
            });
        }
    }
    (PAS, v)
}

/// Codul culorii de sintaxa pentru `.slint` (`BucataUi::sintaxa`).
fn cod_sintaxa(s: Sintaxa) -> i32 {
    match s {
        Sintaxa::Text => 0,
        Sintaxa::CuvantCheie => 1,
        Sintaxa::Variabila => 2,
        Sintaxa::Numar => 3,
        Sintaxa::Sir => 4,
        Sintaxa::Comentariu => 5,
    }
}

fn bucati_ui(b: &[Bucata]) -> ModelRc<BucataUi> {
    ModelRc::new(VecModel::from(bucati_unite(b)))
}

/// Bucatile alaturate cu aceeasi culoare si aceeasi evidentiere devin una:
/// fiecare bucata e un `Rectangle` + `Text` in fiecare rand afisat, iar
/// desenarea editorului e proportionala cu numarul lor (etapa 33: ~25 ms
/// aici, ~100 ms pe Windows la schimbarea obiectului). Textul si culorile
/// raman aceleasi; fontul e monospatiat, deci si latimile.
fn bucati_unite(b: &[Bucata]) -> Vec<BucataUi> {
    let mut out: Vec<(String, i32, bool)> = Vec::new();
    for x in b {
        let sintaxa = cod_sintaxa(x.sintaxa);
        // spatiile n-au culoare: merg cu bucata de dinainte, daca nici una
        // nu e evidentiata
        let spatiu = !x.schimbat && x.text.chars().all(|c| c == ' ' || c == '\t');
        match out.last_mut() {
            Some((text, s, ch)) if (*s == sintaxa || spatiu) && *ch == x.schimbat => {
                text.push_str(&x.text)
            }
            _ => out.push((x.text.clone(), sintaxa, x.schimbat)),
        }
    }
    out.into_iter()
        .map(|(text, sintaxa, schimbat)| BucataUi {
            text: text.into(),
            sintaxa,
            schimbat,
        })
        .collect()
}

/// Latimea estimata a unui caracter mono de 12,5 px, in pixeli logici (Slint
/// nu masoara un text fara sa-l deseneze). Aceeasi in `.slint`, la
/// `coloane-wrap`: daca se schimba fontul sau marimea lui, se schimba in
/// amandoua locurile, altfel wrap-ul rupe prea devreme sau prea tarziu.
const CARACTER_MONO: f32 = 7.52;

/// Cate coloane ocupa un caracter pe ecran: tabul se socoteste 4.
fn coloane_caracter(c: char) -> usize {
    if c == '\t' {
        4
    } else {
        1
    }
}

/// Bucatile unei linii, rupte in randuri de cel mult `coloane` (wrap, etapa
/// 19). Se rupe dupa ultimul spatiu din a doua jumatate a randului, ca un
/// cuvant sa nu se taie; fara spatiu acolo, la margine. O bucata taiata isi
/// pastreaza culoarea si marcajul. Intoarce mereu cel putin un rand (gol,
/// pentru linia goala). Fara `coloane`, linia ramane intreaga.
fn rupe_linia(bucati: &[Bucata], coloane: Option<usize>) -> Vec<Vec<Bucata>> {
    let Some(max) = coloane.filter(|&c| c >= 8) else {
        return vec![bucati.to_vec()];
    };
    // linia care incape (aproape toate): fara vectorul de caractere de mai
    // jos, care pe 2 MB era jumatate din timpul randurilor (etapa 45)
    let latime: usize = bucati
        .iter()
        .flat_map(|b| b.text.chars())
        .map(coloane_caracter)
        .sum();
    if latime <= max {
        return vec![bucati.to_vec()];
    }
    // fiecare caracter, cu bucata lui
    let car: Vec<(char, usize)> = bucati
        .iter()
        .enumerate()
        .flat_map(|(k, b)| b.text.chars().map(move |c| (c, k)))
        .collect();
    // unde incepe fiecare rand afisat
    let mut inceputuri = vec![0usize];
    let (mut start, mut ocupat) = (0usize, 0usize);
    let mut i = 0usize;
    while i < car.len() {
        let w = coloane_caracter(car[i].0);
        if ocupat + w > max && i > start {
            // ultimul spatiu din a doua jumatate a randului
            let rupe = (start + 1..i)
                .rev()
                .take_while(|&k| k > start + max / 2)
                .find(|&k| car[k - 1].0 == ' ')
                .unwrap_or(i);
            inceputuri.push(rupe);
            start = rupe;
            ocupat = car[start..i]
                .iter()
                .map(|&(c, _)| coloane_caracter(c))
                .sum();
            continue;
        }
        ocupat += w;
        i += 1;
    }
    inceputuri.push(car.len());
    inceputuri
        .windows(2)
        .map(|g| {
            let mut rand: Vec<Bucata> = Vec::new();
            for &(c, k) in &car[g[0]..g[1]] {
                match rand.last_mut() {
                    // bucatile vecine cu acelasi aspect se lipesc
                    Some(b)
                        if b.sintaxa == bucati[k].sintaxa && b.schimbat == bucati[k].schimbat =>
                    {
                        b.text.push(c)
                    }
                    _ => rand.push(Bucata {
                        text: c.to_string(),
                        ..bucati[k].clone()
                    }),
                }
            }
            rand
        })
        .collect()
}

/// Codul de stare pentru `.slint`: 0 egal, 1 modificat, **2 doar in sursa**,
/// **3 doar in baza**.
///
/// Motorul numeste blocurile fata de referinta (`Sters` = e in sursa si
/// lipseste din baza). Editorul le arata insa in sensul deploy-ului, ca in
/// machete: ce e doar in sursa se va **adauga** in baza (verde), ce e doar in
/// baza se va **scoate** (rosu). De-aia cele doua se incruciseaza aici — intr-un
/// singur loc, nu in `.slint`.
fn cod_stare(s: Stare) -> i32 {
    match s {
        Stare::Egal => 0,
        Stare::Modificat => 1,
        Stare::Sters => 2,
        Stare::Adaugat => 3,
    }
}

/// Liniile previzualizarii la hover, cum le deseneaza `EditorDiferente`.
pub fn previzualizare_ui(
    linii: &[model_editor::LiniePrevizualizare],
) -> ModelRc<LiniePrevizualizareUi> {
    ModelRc::new(VecModel::from(
        linii
            .iter()
            .map(|l| LiniePrevizualizareUi {
                nr: l
                    .nr
                    .map_or_else(SharedString::new, |n| n.to_string().into()),
                text: l.text.as_str().into(),
                adusa: l.adusa,
            })
            .collect::<Vec<_>>(),
    ))
}

/// Locul unde se lasa un bloc, cum il poarta un rand din Slint: >= 0
/// inlocuieste blocul cu indexul asta, <= -2 se insereaza inaintea liniei
/// `-(cod + 2)`, -1 nimic. Inversul e [`loc_din_ui`].
pub fn loc_ui(loc: Option<gmotion_core::Loc>) -> i32 {
    match loc {
        Some(gmotion_core::Loc::Inlocuieste(b)) => i32::try_from(b).unwrap_or(-1),
        Some(gmotion_core::Loc::Insereaza(l)) => i32::try_from(l).map_or(-1, |l| -l - 2),
        None => -1,
    }
}

/// Codul primit inapoi din Slint, ca loc (vezi [`loc_ui`]). Fereastra cheama
/// `plaseaza(bloc, loc)` cu -1 (deci `None`) pe locul sugerat de motor.
/// Fantoma care urmeaza mouse-ul si conturul locului de sub el sunt doar
/// desen; unde ajunge blocul decide `core::aplica_blocuri_la`.
pub fn loc_din_ui(cod: i32) -> Option<gmotion_core::Loc> {
    match cod {
        c if c >= 0 => Some(gmotion_core::Loc::Inlocuieste(c as usize)),
        c if c <= -2 => Some(gmotion_core::Loc::Insereaza((-c - 2) as usize)),
        _ => None,
    }
}

/// Randurile de afisat si randul de inceput al fiecarei diferente, **in
/// coordonatele listei afisate** (plierea schimba indicii, iar navigarea
/// deruleaza lista, nu modelul).
/// Numai pentru probe si exemple: randurile asa cum ajung in Slint.
#[doc(hidden)]
pub fn randuri_ui_pentru_test(model: &ModelEditor, pliat: bool) -> (Vec<RandUi>, Vec<i32>) {
    randuri_ui(model, pliat, false, texte::Limba::Romana, None)
}

fn randuri_ui(
    model: &ModelEditor,
    pliat: bool,
    unificat: bool,
    limba: texte::Limba,
    wrap: Option<usize>,
) -> (Vec<RandUi>, Vec<i32>) {
    let (randuri, start, _) = randuri_ui_cu_tinte(model, pliat, unificat, limba, wrap);
    (randuri, start)
}

/// Locul in care ajunge fiecare diferenta, pe randuri afisate: `[de_la,
/// pana_la)`, sau `(-1, -1)` cand n-are loc. Pe diferenta, nu pe rand: doua
/// blocuri pot cadea in acelasi loc (blocurile 4 si 5 pe acelasi
/// rand-fantoma), iar un singur numar pe rand il tinea doar pe ultimul.
type Tinte = Vec<(i32, i32)>;

fn randuri_ui_cu_tinte(
    model: &ModelEditor,
    pliat: bool,
    unificat: bool,
    limba: texte::Limba,
    wrap: Option<usize>,
) -> (Vec<RandUi>, Vec<i32>, Tinte) {
    randuri_ui_cu_context(model, pliat, CONTEXT_EDITOR, unificat, limba, wrap)
}

/// Cate linii identice se lasa langa o diferenta, in editorul pliat.
const CONTEXT_EDITOR: usize = 3;

/// Randurile previzualizarii din panoul listei: **doar** blocurile diferite,
/// fara linii identice in jur, rupte pe latimea panoului (Mihai, 2026-11-25:
/// „direct diferentele, ca sa-ti faci o idee dintr-o privire").
pub fn randuri_doar_diferente(
    model: &ModelEditor,
    limba: texte::Limba,
    wrap: Option<usize>,
) -> Vec<RandUi> {
    randuri_ui_cu_context(model, true, 0, false, limba, wrap).0
}

fn randuri_ui_cu_context(
    model: &ModelEditor,
    pliat: bool,
    context: usize,
    unificat: bool,
    limba: texte::Limba,
    wrap: Option<usize>,
) -> (Vec<RandUi>, Vec<i32>, Tinte) {
    // un rand al modelului devine unul sau mai multe randuri afisate: cu
    // wrap, linia lunga continua pe randuri fara numar, iar partea mai
    // scurta primeste randuri goale, ca stanga si dreapta sa ramana aliniate
    let pune = |randuri: &mut Vec<RandUi>, sablon: RandUi, st: &[Bucata], dr: &[Bucata]| {
        let st_r = rupe_linia(st, wrap);
        let dr_r = rupe_linia(dr, wrap);
        let n = st_r.len().max(dr_r.len());
        let st_lipsa = sablon.st_nr.is_empty();
        let dr_lipsa = sablon.dr_nr.is_empty();
        for j in 0..n {
            let parte =
                |v: &Vec<Vec<Bucata>>| v.get(j).map_or_else(|| bucati_ui(&[]), |b| bucati_ui(b));
            let mut r = RandUi {
                st: parte(&st_r),
                dr: parte(&dr_r),
                ..sablon.clone()
            };
            if j > 0 {
                r.st_nr = SharedString::new();
                r.dr_nr = SharedString::new();
                r.inceput = false;
                r.continuare = true;
                r.st_lipsa = st_lipsa;
                r.dr_lipsa = dr_lipsa;
            }
            randuri.push(r);
        }
    };
    // un obiect fara nicio diferenta se arata intreg: pliat, ramanea un
    // singur rand („5 linii identice") si nu se vedea codul deloc (Mihai,
    // 2026-11-19: „vreau sa vad indiferent")
    let pliat = pliat && !model.diferente.is_empty();
    let afisate = if pliat {
        model_editor::plieaza(model, context, limba)
    } else {
        (0..model.randuri.len()).map(RandAfisat::Linie).collect()
    };
    let a_cata = model_editor::diferenta_fiecarui_rand(model);
    let gol = || ModelRc::new(VecModel::from(Vec::<BucataUi>::new()));
    let nr =
        |n: Option<usize>| n.map_or(SharedString::new(), |n| SharedString::from(n.to_string()));

    let mut randuri = Vec::with_capacity(afisate.len());
    let mut start = vec![-1i32; model.diferente.len()];
    // unde a ajuns fiecare rand al modelului in lista afisata (plierea si
    // wrap-ul schimba indicii): din asta ies legaturile din canal
    let mut afisat_pentru = vec![-1i32; model.randuri.len()];
    // drumul invers: din randul afisat in cel al modelului
    let mut model_pentru: Vec<usize> = Vec::with_capacity(afisate.len());
    for r in &afisate {
        match r {
            RandAfisat::Pliere { eticheta, .. } => randuri.push(RandUi {
                fel: 1,
                pliere: SharedString::from(eticheta.as_str()),
                st_nr: SharedString::new(),
                st: gol(),
                dr_nr: SharedString::new(),
                dr: gol(),
                stare: 0,
                diferenta: -1,
                dr_marcaj: 0,
                inceput: false,
                linii_bloc: 0,
                pereche: gol(),
                pereche_nr: SharedString::new(),
                continuare: false,
                st_lipsa: false,
                dr_lipsa: false,
                eticheta: SharedString::new(),
                fantoma: false,
                delta_tinta: 0,
                tinta_gol: false,
                loc: -1,
                bloc: -1,
                text_st: SharedString::new(),
                inserare: false,
                cutie_st: false,
                cutie_dr: false,
                cutie_jos: false,
                nr_diferenta: 0,
            }),
            &RandAfisat::Linie(i) => {
                let rand = &model.randuri[i];
                // eticheta blocului sta pe un rand al ei, deasupra, in ambele
                // panouri: pusa peste cod acoperea linia, iar cu wrap se
                // repeta pe fiecare bucata (sesizat de Mihai, 2026-11-20).
                // `diferenta: -1`: randul nu e al blocului (nu se numara in
                // linia din canal si nu se aprinde la tragere). Randurile
                // afisate au deci trei feluri (0 cod, 1 pliere, 2 eticheta): o
                // socoteala pe randuri afisate care uita de eticheta greseste
                // cu unu.
                let text_et = model_editor::text_eticheta(&rand.eticheta, limba);
                if !text_et.is_empty() {
                    randuri.push(RandUi {
                        fel: 2,
                        pliere: SharedString::new(),
                        st_nr: SharedString::new(),
                        st: gol(),
                        dr_nr: SharedString::new(),
                        dr: gol(),
                        stare: cod_stare(rand.stare),
                        diferenta: -1,
                        dr_marcaj: 0,
                        inceput: false,
                        linii_bloc: 0,
                        pereche: gol(),
                        pereche_nr: SharedString::new(),
                        continuare: false,
                        st_lipsa: false,
                        dr_lipsa: false,
                        eticheta: SharedString::from(text_et.as_str()),
                        fantoma: false,
                        delta_tinta: 0,
                        tinta_gol: false,
                        loc: -1,
                        bloc: -1,
                        text_st: SharedString::new(),
                        inserare: false,
                        cutie_st: false,
                        cutie_dr: false,
                        cutie_jos: false,
                        nr_diferenta: 0,
                    });
                }
                afisat_pentru[i] = randuri.len() as i32;
                let k = a_cata[i];
                if let Some(k) = k {
                    if start[k] < 0 {
                        start[k] = randuri.len() as i32;
                    }
                }
                let baza = RandUi {
                    fel: 0,
                    pliere: SharedString::new(),
                    st_nr: nr(rand.stanga.nr),
                    // textul il pune `pune`, rupt pe latime; facut si aici
                    // era o alocare irosita pe fiecare rand (etapa 45)
                    st: gol(),
                    dr_nr: nr(rand.dreapta.nr),
                    dr: gol(),
                    stare: cod_stare(rand.stare),
                    diferenta: k.map_or(-1, |k| k as i32),
                    dr_marcaj: match rand.marcaj {
                        Marcaj::Niciunul => 0,
                        Marcaj::Adus => 1,
                        Marcaj::ScrisDeTine => 2,
                    },
                    // primul rand al unei diferente, sau al unui sir de linii
                    // aduse: acolo sta sageata (sau bifa) din canal
                    inceput: rand.inceput_bloc
                        || (rand.marcaj != Marcaj::Niciunul
                            && (i == 0 || model.randuri[i - 1].marcaj == Marcaj::Niciunul)),
                    linii_bloc: 0,
                    pereche: gol(),
                    pereche_nr: SharedString::new(),
                    continuare: false,
                    st_lipsa: false,
                    dr_lipsa: false,
                    eticheta: SharedString::new(),
                    fantoma: rand.fantoma,
                    // se completeaza la final: tinta se stie abia cand se
                    // cunosc toate randurile afisate
                    delta_tinta: 0,
                    tinta_gol: false,
                    loc: loc_ui(rand.loc),
                    bloc: match (rand.stare, rand.bloc) {
                        (Stare::Egal, _) | (_, None) => -1,
                        (_, Some(b)) => b as i32,
                    },
                    text_st: rand
                        .stanga
                        .bucati
                        .iter()
                        .map(|b| b.text.as_str())
                        .collect::<String>()
                        .trim()
                        .into(),
                    inserare: rand.inserare.is_some(),
                    cutie_st: false,
                    cutie_dr: false,
                    cutie_jos: false,
                    nr_diferenta: 0,
                };
                if !unificat || rand.stare != Stare::Modificat {
                    pune(
                        &mut randuri,
                        baza,
                        &rand.stanga.bucati,
                        &rand.dreapta.bucati,
                    );
                    continue;
                }
                // unificat: blocul modificat se vede de doua ori, intai cum e
                // in sursa, apoi cum e in baza
                // cealalta versiune ramane pe rand, in `pereche`: la hover
                // se vede fara sa comuti pe alaturat (v3.4 facea la fel)
                if rand.stanga.nr.is_some() {
                    let sablon = RandUi {
                        dr_nr: SharedString::new(),
                        pereche: bucati_ui(&rand.dreapta.bucati),
                        pereche_nr: nr(rand.dreapta.nr),
                        ..baza.clone()
                    };
                    pune(&mut randuri, sablon, &rand.stanga.bucati, &[]);
                }
                if rand.dreapta.nr.is_some() {
                    let sablon = RandUi {
                        st_nr: SharedString::new(),
                        pereche: bucati_ui(&rand.stanga.bucati),
                        pereche_nr: nr(rand.stanga.nr),
                        ..baza
                    };
                    pune(&mut randuri, sablon, &[], &rand.dreapta.bucati);
                }
            }
        }
    }
    // cate randuri afisate tine fiecare diferenta: linia de legatura din
    // canal se deseneaza de la primul la ultimul rand al blocului
    let mut cate = vec![0i32; model.diferente.len()];
    for r in &randuri {
        if r.diferenta >= 0 {
            if let Some(n) = cate.get_mut(r.diferenta as usize) {
                *n += 1;
            }
        }
    }
    for r in randuri.iter_mut().filter(|r| r.inceput && r.diferenta >= 0) {
        r.linii_bloc = cate.get(r.diferenta as usize).copied().unwrap_or(0);
    }
    // din ce rand al modelului vine fiecare rand afisat
    for (i, m) in afisat_pentru.iter().enumerate() {
        if *m >= 0 {
            while model_pentru.len() <= *m as usize {
                model_pentru.push(usize::MAX);
            }
            model_pentru[*m as usize] = i;
        }
    }
    // randul modelului din care vine fiecare rand afisat (continuarile si
    // etichetele il iau pe cel de deasupra). Calculat o data: cautat la
    // fiecare rand, pentru fiecare tinta, costa T x R x M — 10 s pe 2 MB
    // (etapa 45).
    let model_al: Vec<Option<usize>> = {
        let mut v: Vec<Option<usize>> = vec![None; randuri.len()];
        for (m, &a) in afisat_pentru.iter().enumerate() {
            if a >= 0 {
                if let Some(x) = v.get_mut(a as usize) {
                    *x = Some(m);
                }
            }
        }
        let mut cur = None;
        for x in v.iter_mut() {
            if x.is_some() {
                cur = *x;
            } else {
                *x = cur;
            }
        }
        v
    };
    let model_al_randului =
        |afisat: usize| -> Option<usize> { model_al.get(afisat).copied().flatten() };

    // legatura din canal: de la primul rand al diferentei la randul unde
    // ajunge blocul. Pe randuri afisate, nu pe randuri de model — plierea si
    // wrap-ul le muta.
    let mut tinte: Tinte = vec![(-1, -1); model.tinte.len()];
    for (k, tinta) in model.tinte.iter().enumerate() {
        let (Some(tinta), Some(&de_la)) = (tinta, start.get(k)) else {
            continue;
        };
        if de_la < 0 {
            continue;
        }
        let pana_la = afisat_pentru.get(*tinta).copied().unwrap_or(-1);
        if pana_la < 0 {
            continue;
        }
        let gol = model.randuri.get(*tinta).is_some_and(|r| r.fantoma);
        if let Some(r) = randuri.get_mut(de_la as usize) {
            r.delta_tinta = pana_la - de_la;
            r.tinta_gol = gol;
        }
        // tot blocul tinta se aprinde cat timp se trage, nu doar primul rand:
        // altfel pare ca blocul ar intra pe o singura linie
        let bloc_tinta = model.randuri.get(*tinta).and_then(|r| r.bloc);
        // doar randurile de cod: eticheta blocului urmator ar parea, dupa
        // pozitie, inca un rand al blocului tinta
        // locul de inserare se aprinde intreg (toate randurile lui), nu doar
        // randul cu textul
        let grup_inserare = model.randuri.get(*tinta).and_then(|r| r.inserare);
        let in_loc: Vec<usize> = (0..randuri.len())
            .filter(|&i| randuri[i].fel == 0)
            .filter(|&i| match (grup_inserare, bloc_tinta) {
                (Some(g), _) => model_al_randului(i)
                    .and_then(|m| model.randuri.get(m))
                    .is_some_and(|m| m.inserare == Some(g)),
                (None, b) => match b {
                    Some(b) => model_al_randului(i)
                        .and_then(|m| model.randuri.get(m))
                        .is_some_and(|m| m.bloc == Some(b)),
                    None => i as i32 == pana_la,
                },
            })
            .collect();
        if let (Some(&a), Some(&z)) = (in_loc.first(), in_loc.last()) {
            tinte[k] = (a as i32, z as i32 + 1);
        }
    }
    marcheaza_cutiile(&mut randuri);
    (randuri, start, tinte)
}

/// Blocul ca in v3.4 (Mihai, 2026-11-20): o cutie cu chenar in jurul codului
/// lui, in panoul unde are cod (Martor pentru ce vine de acolo, Modificata
/// pentru ce e doar acolo, amandoua la modificat), cu eticheta pe randul de
/// sus al cutiei. Aici se decide doar ce rand e in cutie, pe ce parte, si
/// care e ultimul; desenul e in `.slint`.
fn marcheaza_cutiile(randuri: &mut [RandUi]) {
    // partile pe care are cod un bloc in starea asta (cod_stare)
    let parti = |stare: i32| match stare {
        1 => (true, true),
        2 => (true, false),
        3 => (false, true),
        _ => (false, false),
    };
    let n = randuri.len();
    for i in 0..n {
        let r = &randuri[i];
        let k = if r.fel == 2 {
            // eticheta sta deasupra primului rand al blocului
            randuri.get(i + 1).map_or(-1, |u| u.diferenta)
        } else if r.fel == 0 {
            r.diferenta
        } else {
            -1
        };
        if k < 0 {
            continue;
        }
        let (st, dr) = parti(r.stare);
        let ultimul = r.fel == 0
            && !randuri
                .get(i + 1)
                .is_some_and(|u| u.fel == 0 && u.diferenta == k);
        let r = &mut randuri[i];
        r.cutie_st = st;
        r.cutie_dr = dr;
        r.cutie_jos = ultimul;
        r.nr_diferenta = k + 1;
    }
}

/// Datele afisate in antetul editorului.
pub struct AntetEditor<'a> {
    /// Cheia obiectului deschis, `baza/schema.nume`. Cand se schimba,
    /// `incarca_editor` **inchide editarea de mana**: altfel campul ramanea cu
    /// textul obiectului dinainte (legatura spre Slint se rupe la prima tasta)
    /// si „Salveaza" il punea pe obiectul nou (F-A1 din auditul QA).
    pub id: &'a str,
    pub schema: &'a str,
    pub nume: &'a str,
    /// „procedura", „vedere", „functie"...
    pub tip: &'a str,
    pub sursa_baza: &'a str,
    pub sursa_server: &'a str,
    pub tinta_baza: &'a str,
    pub tinta_server: &'a str,
    /// „obiectul 4 din 212 nerevizuite"
    pub stare_obiecte: &'a str,
    pub revizuit: bool,
    /// Obiectul e in planul de deploy.
    pub in_plan: bool,
    /// A cata construire a modelului (`Aplicatie::refaceri_model`). Cand e
    /// aceeasi ca la incarcarea de dinainte (si optiunile de afisare la fel),
    /// randurile si derularea raman: altfel orice comanda (bifa, „In plan")
    /// arunca vederea la coloana 0 si la diferenta curenta (C6 din
    /// `cercetare/audit-qa-2026-11-22.md`). `None`: incarca mereu.
    pub generatie: Option<u64>,
}

/// „1 diferenta" / „4 diferente" / „21 de diferente".
fn numar_diferente(n: usize, l: texte::Limba) -> String {
    if n == 0 {
        return l.alege("fara diferente", "no differences").to_string();
    }
    l.numar(n, ("diferenta", "diferente"), ("difference", "differences"))
}

/// „srv-dev · 47 linii".
fn detaliu_panou(server: &str, linii: usize, limba: texte::Limba) -> String {
    let l = limba.numar(linii, ("linie", "linii"), ("line", "lines"));
    if server.is_empty() {
        l
    } else {
        format!("{server} · {l}")
    }
}

/// Numele din lista: fara `dbo.` (schema implicita, pe aproape toate
/// obiectele: lua loc si nu spunea nimic, Mihai 2026-11-25); celelalte
/// scheme raman, ca doua obiecte cu acelasi nume sa nu se confunde.
pub fn nume_afisat(schema: &str, nume: &str) -> String {
    if schema.is_empty() || schema.eq_ignore_ascii_case("dbo") {
        nume.to_string()
    } else {
        format!("{schema}.{nume}")
    }
}

/// Codul tipului, scurt, pentru coloana „Tip": codul din `sys.objects`
/// (`P`, `V`, `FN`, `IF`, `TF`, `TR`), iar tabela `TB` (`U` nu spune nimic
/// cuiva care nu stie catalogul).
pub fn tip_scurt(tip: &str) -> String {
    match tip.trim().to_ascii_uppercase().as_str() {
        "U" => "TB".to_string(),
        "" => "?".to_string(),
        t => t.to_string(),
    }
}

/// Data, fara ora: primele zece caractere ale lui „2026-11-22 10:32:05".
pub fn data_scurta(cand: Option<&str>) -> &str {
    cand.map_or("", |m| m.get(..10).unwrap_or(m))
}

/// Cate caractere mono de 12,5 px incap pe `latime` pixeli logici (cu o
/// margine de 8 px), cel putin 6.
pub fn caractere_pe(latime: f32) -> usize {
    (((latime - 8.0) / CARACTER_MONO).floor().max(6.0)) as usize
}

thread_local! {
    /// Amprenta fiecarui rand pus ultima data in lista (vezi `incarca_lista`).
    static AMPRENTE_RANDURI: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// La fel pentru coloana editorului (Object Explorer): amprenta fiecarui
    /// rand si a arborelui puse ultima data (vezi `incarca_coloana_lista`).
    static AMPRENTE_COLOANA: std::cell::RefCell<(Vec<u64>, u64)> = const { std::cell::RefCell::new((Vec::new(), 0)) };
}

/// Amprenta nodurilor arborelui: ordinea vizibilelor, obiectele de pe ele
/// (baza, tip, nume), ce e deschis / cautat, limba. Bifele nu intra: nodurile
/// nu le arata (le arata randurile). Un camp nou pe nod intra si aici, altfel
/// nodul ramane vechi pe ecran (nodurile se refac doar cand se schimba
/// amprenta, `AMPRENTE_COLOANA`).
pub fn amprenta_noduri(
    lista: &model_lista::Lista,
    arbore: &model_arbore::Arbore,
    limba: texte::Limba,
) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut pune = |x: u64| h = (h ^ x).wrapping_mul(0x0100_0000_01b3);
    pune(limba as u64);
    for b in format!("{arbore:?}").bytes() {
        pune(u64::from(b));
    }
    for &i in lista.vizibile() {
        pune(i as u64);
        let o = &lista.obiecte()[i];
        for t in [&o.schema, &o.nume, &o.baza, &o.tip] {
            for b in t.bytes() {
                pune(u64::from(b));
            }
            pune(0xff);
        }
    }
    h
}

/// Amprenta a tot ce se vede pe randurile listei: ordinea, si pe fiecare
/// obiect vizibil campurile care se pot schimba fara sa se schimbe obiectul
/// (revizuit, in plan, omis, deploy, detaliile sosite, impactul). Plus limba
/// si cate caractere incap din nume. Doua amprente egale = aceleasi randuri.
pub fn amprenta_randuri(lista: &model_lista::Lista, limba: texte::Limba, cate: usize) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in amprente_randuri(lista, limba, cate) {
        h = (h ^ x).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Amprenta fiecarui rand vizibil, in ordine (vezi [`amprenta_randuri`]):
/// doua randuri cu aceeasi amprenta pe aceeasi pozitie arata la fel, deci o
/// bifa pe un obiect reface un singur rand, nu toata lista.
///
/// Un camp nou pe `RandListaUi` care se poate schimba fara sa se schimbe
/// obiectul trebuie pus si aici, altfel ramane vechi pe ecran, in lista si in
/// coloana editorului.
pub fn amprente_randuri(lista: &model_lista::Lista, limba: texte::Limba, cate: usize) -> Vec<u64> {
    lista
        .vizibile()
        .iter()
        .map(|&i| {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            let mut pune = |x: u64| h = (h ^ x).wrapping_mul(0x0100_0000_01b3);
            pune(limba as u64);
            pune(cate as u64);
            let o = &lista.obiecte()[i];
            pune(i as u64);
            // si obiectul insusi: o recomparare aduce alte obiecte pe aceiasi indici
            for t in [&o.schema, &o.nume, &o.baza, &o.tip] {
                for b in t.bytes() {
                    pune(u64::from(b));
                }
                pune(0xff);
            }
            pune(o.stare as u64);
            pune(o.modificat.as_deref().map_or(0, str::len) as u64);
            pune(u64::from(o.revizuit) | u64::from(o.in_plan) << 1 | u64::from(o.omis) << 2);
            pune(cod_deploy(o) as u64);
            pune(o.impact.map_or(9, |x| x as u64));
            pune(o.folosit_de.map_or(u64::MAX, |x| x as u64));
            match &o.detalii {
                Some(d) => {
                    pune(d.linii_plus as u64);
                    pune(d.linii_minus as u64);
                    pune(d.difera_in.len() as u64);
                }
                None => pune(u64::MAX - 1),
            }
            pune(o.scor.map_or(u64::MAX, f64::to_bits));
            h
        })
        .collect()
}

/// Randurile listei, pentru tabelul intreg si pentru coloana ingusta din
/// editor. Un singur loc: altfel cele doua ar arata altceva despre acelasi
/// obiect.
fn randuri_lista_ui(lista: &model_lista::Lista, limba: texte::Limba) -> Vec<RandListaUi> {
    lista
        .vizibile()
        .iter()
        .enumerate()
        .map(|(pozitie, &i)| rand_lista_ui(lista, pozitie, i, limba))
        .collect()
}

/// Un rand al listei: obiectul `i`, pe pozitia vizibila `pozitie`.
fn rand_lista_ui(
    lista: &model_lista::Lista,
    pozitie: usize,
    i: usize,
    limba: texte::Limba,
) -> RandListaUi {
    use model_lista::Stare;
    let cod = |s: Stare| match s {
        Stare::Modificat => 0,
        Stare::DoarSursa => 1,
        Stare::DoarBaza => 2,
        Stare::Identic => 3,
        Stare::Criptat => 4,
    };
    {
        {
            let o = &lista.obiecte()[i];
            let (plus, minus) = match &o.detalii {
                Some(d) => (
                    format!("+{}", d.linii_plus),
                    format!("\u{2212}{}", d.linii_minus),
                ),
                None => (String::new(), String::new()),
            };
            RandListaUi {
                antet: SharedString::new(),
                pozitie: pozitie as i32,
                nume_scurt: nume_afisat(&o.schema, &o.nume).into(),
                schema: o.schema.as_str().into(),
                nume: o.nume.as_str().into(),
                baza: o.baza.as_str().into(),
                tip: gmotion_core::nume_tip_in(&o.tip, limba).into(),
                tip_scurt: tip_scurt(&o.tip).into(),
                litera: o.stare.litera().into(),
                stare: cod(o.stare),
                plus: plus.into(),
                minus: minus.into(),
                difera_in: o
                    .detalii
                    .as_ref()
                    .map_or(String::new(), |d| {
                        gmotion_core::clasificare::traduce_eticheta(&d.difera_in, limba)
                    })
                    .into(),
                revizuit: o.revizuit,
                in_plan: o.in_plan,
                omis: o.omis,
                scor: o.scor.unwrap_or(0.0) as f32 / 100.0,
                scor_text: o.scor.map_or(String::new(), |x| format!("{x:.0}%")).into(),
                deploy: cod_deploy(o),
                folosit_de: o.folosit_de.map_or(String::new(), |n| n.to_string()).into(),
                impact: o.impact.map_or(-1, |i| i as i32),
                // doar data: ora nu ajuta la nimic aici (Mihai, 2026-11-25)
                modificat: data_scurta(o.modificat.as_deref()).into(),
            }
        }
    }
}

/// Umple coloana din stanga a editorului: lista stransa, din acelasi model
/// ca lista intreaga. Fara ea, „Deschide" te scotea din ecran si trebuia sa
/// te intorci cu Esc pentru fiecare obiect (pachetul B al etapei 15).
pub fn incarca_coloana_lista(
    ui: &EditorDiferente,
    lista: &model_lista::Lista,
    arbore: &model_arbore::Arbore,
) {
    let t = ui.global::<Texte>();
    let (nerevizuite, vizibile) = lista.rezumat_vizibile();
    ui.set_rezumat_lista(format!("{nerevizuite} {} {vizibile}", t.get_nerevizuite_din()).into());
    ui.set_selectat_lista(lista.selectat().map_or(0, |p| p as i32));
    let limba = limba_curenta(ui);
    ui.set_numar_obiecte(lista.vizibile().len() as i32);
    // bara de sus (etapa 18): progresul revizuirii, ca in lista mare
    let (revizuite, total) = lista.progres_revizuire();
    ui.set_progres_text(
        format!(
            "{revizuite}/{total} {}",
            limba.alege("revizuite", "reviewed")
        )
        .into(),
    );
    ui.set_progres_fractie(if total == 0 {
        0.0
    } else {
        revizuite as f32 / total as f32
    });
    ui.set_numar_deploy(lista.in_plan().len() as i32);
    // antetul obiectului: +/- si unde difera, din detaliile randului
    match lista.obiect_selectat().and_then(|o| o.detalii.as_ref()) {
        Some(d) => {
            ui.set_plus(format!("+{}", d.linii_plus).into());
            ui.set_minus(format!("\u{2212}{}", d.linii_minus).into());
            let eticheta = gmotion_core::clasificare::traduce_eticheta(&d.difera_in, limba);
            let chips: Vec<SharedString> = eticheta
                .split(", ")
                .filter(|x| !x.is_empty() && *x != "\u{2014}")
                .map(SharedString::from)
                .collect();
            ui.set_difera_in(ModelRc::new(VecModel::from(chips)));
        }
        None => {
            ui.set_plus(SharedString::new());
            ui.set_minus(SharedString::new());
            ui.set_difera_in(ModelRc::new(VecModel::from(Vec::<SharedString>::new())));
        }
    }
    // coloana e arborele din lista (Object Explorer, Mihai 2026-11-19):
    // randurile raman in ordinea listei, nodurile le aleg dupa `pozitie`.
    // Numele incape in latimea coloanei: ce ramane dupa indentarea
    // obiectului (2 niveluri), cerc, litera si +/-
    let caractere = ((ui.get_latime_lista() - 140.0) / 7.3).max(8.0) as usize;
    // Etapa 33: pana acum se refaceau la fiecare clic toate randurile si
    // toate nodurile (9-16 ms la 12.000 de obiecte aici, de cateva ori mai
    // mult pe Windows: „redesenare lenta ms=119" la `alege_randul`). Ca in
    // lista: amprente, si se refac doar randurile schimbate; nodurile, doar
    // cand s-a schimbat arborele.
    let rand = |pozitie: usize, i: usize| {
        let mut r = rand_lista_ui(lista, pozitie, i, limba);
        r.nume_scurt = model_taburi::taie_pe_mijloc(&r.nume, caractere).into();
        r
    };
    let noi = amprente_randuri(lista, limba, caractere);
    let noduri_noi = amprenta_noduri(lista, arbore, limba);
    let model = ui.get_randuri_lista();
    let pe_rand = slint::Model::as_any(&model).downcast_ref::<VecModel<RandListaUi>>();
    let refa_noduri = AMPRENTE_COLOANA.with_borrow_mut(|(vechi, noduri_vechi)| {
        match pe_rand {
            Some(m) if slint::Model::row_count(m) == noi.len() && vechi.len() == noi.len() => {
                for (pozitie, (&i, (a, b))) in lista
                    .vizibile()
                    .iter()
                    .zip(noi.iter().zip(vechi.iter()))
                    .enumerate()
                {
                    if a != b {
                        slint::Model::set_row_data(m, pozitie, rand(pozitie, i));
                    }
                }
            }
            _ => {
                let randuri: Vec<RandListaUi> = lista
                    .vizibile()
                    .iter()
                    .enumerate()
                    .map(|(pozitie, &i)| rand(pozitie, i))
                    .collect();
                ui.set_randuri_lista(ModelRc::new(VecModel::from(randuri)));
            }
        }
        *vechi = noi;
        let refa =
            *noduri_vechi != noduri_noi || slint::Model::row_count(&ui.get_noduri_lista()) == 0;
        *noduri_vechi = noduri_noi;
        refa
    });
    use slint::Model as _;
    let selectat = lista.selectat();
    if refa_noduri {
        let (noduri, nod_selectat) = noduri_ui(arbore, lista, limba);
        if let Some(m) = pe_loc(ui.get_noduri_lista(), noduri) {
            ui.set_noduri_lista(m);
        }
        ui.set_nod_selectat_lista(nod_selectat);
    } else {
        // nodurile sunt aceleasi: doar al catelea e selectat
        let noduri = ui.get_noduri_lista();
        let nod_selectat = (0..noduri.row_count())
            .find(|&k| {
                noduri
                    .row_data(k)
                    .is_some_and(|n| n.pozitie >= 0 && Some(n.pozitie as usize) == selectat)
            })
            .map_or(-1, |k| k as i32);
        ui.set_nod_selectat_lista(nod_selectat);
    }
    ui.set_banda_text(
        lista
            .contoare_stari()
            .iter()
            .filter(|(s, n)| s.difera() && *n > 0)
            .map(|(s, n)| format!("{}\n{n}", s.litera()))
            .collect::<Vec<_>>()
            .join("\n\n")
            .into(),
    );
}

/// Umple editorul cu modelul unui obiect. Nu atinge jetoanele: `aplica_tema`
/// se cheama o data, la pornire.
pub fn incarca_editor(ui: &EditorDiferente, antet: &AntetEditor, model: &ModelEditor) {
    let semnatura = antet.generatie.map(|g| {
        format!(
            "{}|{g}|{}|{}|{}|{}|{:?}",
            antet.id,
            ui.get_pliaza_identicul(),
            ui.get_alaturat(),
            ui.get_impacheteaza(),
            ui.get_coloane_wrap(),
            limba_curenta(ui)
        )
    });
    if semnatura.is_some() && semnatura.as_deref() == Some(ui.get_semnatura_randuri().as_str()) {
        // acelasi model, aceleasi optiuni: doar antetul se poate schimba
        ui.set_in_plan(antet.in_plan);
        ui.set_revizuit(antet.revizuit);
        ui.set_stare_obiecte(antet.stare_obiecte.into());
        return;
    }
    ui.set_semnatura_randuri(semnatura.unwrap_or_default().into());
    let (randuri, start, tinte) = randuri_ui_cu_tinte(
        model,
        ui.get_pliaza_identicul(),
        !ui.get_alaturat(),
        limba_curenta(ui),
        ui.get_impacheteaza()
            .then(|| usize::try_from(ui.get_coloane_wrap()).unwrap_or(0)),
    );
    let total = randuri.len().max(1) as f32;
    let mut marcaje: Vec<MarcajUi> = Vec::new();
    for (k, &s) in start.iter().enumerate() {
        if s < 0 {
            continue;
        }
        let pana = start
            .get(k + 1)
            .copied()
            .filter(|&u| u > s)
            .unwrap_or(s + 1);
        let stare = model.randuri[model.diferente[k]].stare;
        marcaje.push(MarcajUi {
            pozitie: s as f32 / total,
            inaltime: ((pana - s).min(3) as f32) / total,
            stare: cod_stare(stare),
        });
    }
    let linii = |t: &ModelEditor, stanga: bool| {
        t.randuri
            .iter()
            .filter(|r| {
                if stanga {
                    r.stanga.nr.is_some()
                } else {
                    r.dreapta.nr.is_some()
                }
            })
            .count()
    };

    ui.set_tigla_hasura(tigla_hasura(mod_curent(ui)));
    // acelasi obiect, randuri refacute (textul final s-a schimbat, wrap,
    // pliere): vederea ramane unde era, in ambele panouri (etapa 33, B)
    let acelasi_obiect = ui.get_obiect_id() == antet.id;
    let derulare_y = ui.get_derulare_y();
    if !acelasi_obiect {
        // alt obiect: editarea de mana nu se duce cu el (F-A1), dar nici nu se
        // pierde: ce s-a tastat se salveaza pe obiectul **lui**, dupa
        // desenare (desenarea tine starea aplicatiei imprumutata). Inainte un
        // clic in coloana arunca textul fara intrebare (auditul 2026-11-23)
        let tastat = ui.get_text_in_lucru();
        if ui.get_editeaza_mod() && !tastat.is_empty() && tastat != ui.get_text_final() {
            let vechi = ui.get_obiect_id();
            let slab = ui.as_weak();
            slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                if let Some(ui) = slab.upgrade() {
                    ui.invoke_salveaza_textul(vechi, tastat);
                }
            });
        }
        ui.set_text_in_lucru("".into());
        ui.set_editeaza_mod(false);
        ui.set_obiect_id(antet.id.into());
    }
    ui.set_obiect_schema(antet.schema.into());
    ui.set_obiect_nume(antet.nume.into());
    ui.set_tip_obiect(antet.tip.into());
    ui.set_in_plan(antet.in_plan);
    let limba = limba_curenta(ui);
    ui.set_rezumat(numar_diferente(model.diferente.len(), limba).into());
    ui.set_sursa_baza(antet.sursa_baza.into());
    ui.set_sursa_detaliu(detaliu_panou(antet.sursa_server, linii(model, true), limba).into());
    ui.set_tinta_baza(antet.tinta_baza.into());
    ui.set_tinta_detaliu(detaliu_panou(antet.tinta_server, linii(model, false), limba).into());
    ui.set_stare_obiecte(antet.stare_obiecte.into());
    ui.set_revizuit(antet.revizuit);
    ui.set_randuri(ModelRc::new(VecModel::from(randuri)));
    ui.set_marcaje(ModelRc::new(VecModel::from(marcaje)));
    ui.set_total_diferente(model.diferente.len() as i32);
    ui.set_start_diferente(ModelRc::new(VecModel::from(start)));
    ui.set_tinte_de_la(ModelRc::new(VecModel::from(
        tinte.iter().map(|t| t.0).collect::<Vec<_>>(),
    )));
    ui.set_tinte_pana_la(ModelRc::new(VecModel::from(
        tinte.iter().map(|t| t.1).collect::<Vec<_>>(),
    )));
    // -1: `incarca_editarea` vede ca e alta decat cea ceruta si derulam la ea;
    // pe acelasi obiect doar o marcheaza, derularea se pune la loc
    ui.set_diferenta_curenta(-1);
    ui.set_pastreaza_derularea(acelasi_obiect);
    if acelasi_obiect {
        ui.set_derulare_y(derulare_y);
    }
    // cu wrap nu mai e nimic de derulat pe orizontala
    ui.set_latime_continut(if ui.get_impacheteaza() {
        0.0
    } else {
        latime_continut(model)
    });
    ui.set_derulare_x(0.0);
}

/// Latimea celei mai lungi linii, in pixeli logici.
///
/// Liniile mai lungi decat panoul erau taiate fara elipsa si fara derulare:
/// o diferenta la coloana 90 era invizibila intr-o unealta de diff (V10 din
/// auditul QA). Fereastra deruleaza pe orizontala, si are nevoie sa stie pana
/// unde. Latimea unui caracter mono de 12,5 px e estimata, ca in `harta`:
/// Slint nu da latimea unui text fara sa-l deseneze, iar o supraestimare mica
/// inseamna doar cateva pixeli de derulat in gol. Daca se schimba fontul sau
/// marimea lui in editor, se schimba si [`CARACTER_MONO`].
fn latime_continut(model: &ModelEditor) -> f32 {
    const CARACTER: f32 = CARACTER_MONO;
    let cele_mai_lungi = model
        .randuri
        .iter()
        .map(|r| {
            r.stanga
                .text()
                .chars()
                .count()
                .max(r.dreapta.text().chars().count())
        })
        .max()
        .unwrap_or(0);
    cele_mai_lungi as f32 * CARACTER
}

/// Starea editarii obiectului deschis: textul final, omis, modul ghidat.
/// Separat de [`AntetEditor`], care descrie obiectul, nu ce faci cu el.
pub struct StareEditare<'a> {
    pub omis: bool,
    /// Exista un text final (deci „Reset" are ce face).
    pub editat: bool,
    pub se_poate_anula: bool,
    /// Diferenta curenta, care ramane pe loc dupa „Aplica".
    pub diferenta: usize,
    /// Modul ghidat: `(din_sursa, aplicate, sarite, terminat)`.
    pub ghidat: Option<(bool, usize, usize, bool)>,
    /// Ce copiaza „Copiaza" si ce se editeaza de mana.
    pub text_sursa: &'a str,
    pub text_final: &'a str,
    /// „salvat la 14:52", sau gol.
    pub salvat: &'a str,
    /// Ce nu se inchide in textul final (etapa 26): gol daca nu e text final
    /// sau daca e in regula.
    pub probleme: &'a [gmotion_core::structura::Problema],
}

/// Ce nu se inchide in textul final, pentru om: prima problema, cu linia, si
/// cate mai sunt. Gol daca nu e nicio problema.
pub fn text_probleme(p: &[gmotion_core::structura::Problema], l: texte::Limba) -> String {
    use gmotion_core::structura::FelProblema as F;
    let Some(prima) = p.first() else {
        return String::new();
    };
    let ce = match &prima.fel {
        F::DeschisNeinchis(b) => format!(
            "{} {} {}",
            b.cod(),
            l.alege("fara", "without"),
            b.inchidere()
        ),
        F::InchisFaraDeschidere(b) => format!(
            "{} {}",
            b.inchidere(),
            l.alege("in plus, fara deschidere", "too many, nothing to close")
        ),
        F::InchisAltceva { asteptat, gasit } => format!(
            "{} {} {}",
            gasit.inchidere(),
            l.alege("inchide un", "closes a"),
            asteptat.cod()
        ),
        F::ParantezaNeinchisa => l
            .alege("o paranteza ( nu se inchide", "a ( is never closed")
            .into(),
        F::ParantezaInPlus => l.alege("o paranteza ) in plus", "an extra )").into(),
        F::SirNeinchis => l
            .alege(
                "un sir '...' nu se inchide",
                "a '...' string is never closed",
            )
            .into(),
        F::IdentificatorNeinchis => l
            .alege(
                "un nume [...] nu se inchide",
                "a [...] name is never closed",
            )
            .into(),
        F::ComentariuNeinchis => l
            .alege(
                "un comentariu /* nu se inchide",
                "a /* comment is never closed",
            )
            .into(),
        F::Go => l
            .alege("GO in mijlocul obiectului", "GO inside the object")
            .into(),
    };
    let rest = match p.len() {
        1 => String::new(),
        n => format!(" (+{} {})", n - 1, l.alege("altele", "more")),
    };
    format!(
        "{}: {} {}: {ce}{rest}",
        l.alege(
            "Textul final nu se mai compileaza",
            "The final text no longer compiles"
        ),
        l.alege("linia", "line"),
        prima.linie
    )
}

/// Pune starea editarii in editor. Se cheama dupa [`incarca_editor`].
pub fn incarca_editarea(ui: &EditorDiferente, e: &StareEditare) {
    ui.set_omis(e.omis);
    ui.set_editat(e.editat);
    ui.set_se_poate_anula(e.se_poate_anula);
    ui.set_text_sursa(e.text_sursa.into());
    ui.set_text_final(e.text_final.into());
    ui.set_salvat(e.salvat.into());
    ui.set_probleme_structura(text_probleme(e.probleme, limba_curenta(ui)).into());
    let total = ui.get_total_diferente().max(0) as usize;
    match e.ghidat {
        Some((din_sursa, aplicate, sarite, terminat)) => {
            ui.set_ghidat(true);
            ui.set_ghidat_din_sursa(din_sursa);
            ui.set_ghidat_terminat(terminat);
            ui.set_ghidat_titlu(
                match (terminat, limba_curenta(ui)) {
                    (true, texte::Limba::Romana) => format!(
                        "Mod ghidat incheiat: {aplicate} aplicate, {sarite} lasate cum erau"
                    ),
                    (true, texte::Limba::Engleza) => format!(
                        "Guided mode finished: {aplicate} applied, {sarite} left as they were"
                    ),
                    (false, l) => format!(
                        "{} {} {} {total}",
                        l.alege("Mod ghidat, diferenta", "Guided mode, difference"),
                        e.diferenta + 1,
                        l.alege("din", "of")
                    ),
                }
                .into(),
            );
        }
        None => {
            ui.set_ghidat(false);
            ui.set_ghidat_terminat(false);
        }
    }
    // doar cand diferenta ceruta e alta decat cea aratata (sau randurile s-au
    // reincarcat): altfel vederea ramane unde a lasat-o omul (C6)
    let pastreaza = ui.get_pastreaza_derularea();
    ui.set_pastreaza_derularea(false);
    if total > 0 {
        let ceruta = e.diferenta.min(total - 1) as i32;
        if ui.get_diferenta_curenta() != ceruta {
            if pastreaza {
                ui.set_diferenta_curenta(ceruta);
            } else {
                ui.invoke_mergi_la(ceruta);
            }
        }
    }
}

/// Datele din antetul listei. Fara numele bazelor: le arata bara laterala.
pub struct AntetLista<'a> {
    /// „srv-dev → srv-prod · comparat la 14:32"
    pub servere: &'a str,
    /// Cate obiecte sunt in planul de deploy.
    pub in_plan: usize,
}

/// Coloana sortata, ca numar pentru `.slint` (`global Sortare`). Ordinea e
/// aceeasi cu cea din `model_lista::Ordine`; daca una se muta, se muta in
/// ambele locuri — testul `codurile_de_sortare_se_potrivesc` cade altfel.
fn cod_ordine(o: model_lista::Ordine) -> i32 {
    use model_lista::Ordine;
    match o {
        Ordine::Nume => 0,
        Ordine::Tip => 1,
        Ordine::Linii => 2,
        Ordine::Scor => 3,
        Ordine::DiferaIn => 4,
        Ordine::Revizuire => 5,
        Ordine::Deploy => 6,
        Ordine::Baza => 7,
        Ordine::FolositDe => 8,
        Ordine::Impact => 9,
        Ordine::Modificat => 10,
    }
}

/// Inversul lui `cod_ordine`: ce coloana a apasat utilizatorul.
pub fn ordine_din_cod(c: i32) -> model_lista::Ordine {
    use model_lista::Ordine;
    match c {
        1 => Ordine::Tip,
        2 => Ordine::Linii,
        3 => Ordine::Scor,
        4 => Ordine::DiferaIn,
        5 => Ordine::Revizuire,
        6 => Ordine::Deploy,
        7 => Ordine::Baza,
        8 => Ordine::FolositDe,
        9 => Ordine::Impact,
        10 => Ordine::Modificat,
        _ => Ordine::Nume,
    }
}

/// Coloana „Deploy" din v3.4: omis bate orice (obiectul e lasat deoparte
/// deliberat), apoi ce s-a trimis, apoi ce e pregatit.
fn cod_deploy(o: &model_lista::Obiect) -> i32 {
    use model_lista::Deploy;
    if o.omis {
        return 4;
    }
    match o.deploy {
        Deploy::Deployat => 2,
        Deploy::VersiuneNoua => 3,
        Deploy::Nu if o.in_plan => 1,
        Deploy::Nu => 0,
    }
}

/// Latimea de care are nevoie o coloana ca sa-si arate tot continutul, in
/// pixeli logici („autofit", dublu clic pe marginea capului).
///
/// Latimea unui text nu se poate masura din Slint, deci se socoteste din
/// numarul de caractere si latimea unui caracter mono la 12px. E o
/// aproximare deliberata: mai bine cu cateva zeci de pixeli in plus decat un
/// nume taiat.
pub fn latime_autofit(lista: &model_lista::Lista, coloana: model_lista::Ordine) -> f32 {
    use model_lista::Ordine;
    const CARACTER: f32 = 7.3;
    const PADDING: f32 = 20.0;
    let text = |o: &model_lista::Obiect| -> usize {
        match coloana {
            Ordine::Nume => o.id().chars().count(),
            Ordine::Baza => o.baza.chars().count(),
            Ordine::Tip => gmotion_core::nume_tip(&o.tip).chars().count(),
            Ordine::Linii => o.detalii.as_ref().map_or(0, |d| {
                format!("+{} −{}", d.linii_plus, d.linii_minus)
                    .chars()
                    .count()
            }),
            Ordine::Scor => 10,
            Ordine::DiferaIn => o
                .detalii
                .as_ref()
                .map_or(0, |d| d.difera_in.chars().count()),
            Ordine::Revizuire => 8,
            Ordine::Deploy => "Extra · fara deploy".chars().count(),
            Ordine::FolositDe => o.folosit_de.map_or(1, |n| n.to_string().len()),
            Ordine::Impact => "Ridicat".len(),
            Ordine::Modificat => o.modificat.as_deref().map_or(0, |m| m.chars().count()),
        }
    };
    // doar randurile vizibile: autofit pe ce se vede, ca in orice tabel
    let maxim = lista
        .vizibile()
        .iter()
        .map(|&i| text(&lista.obiecte()[i]))
        .max()
        .unwrap_or(0);
    // si capul coloanei trebuie sa incapa
    let cap = match coloana {
        Ordine::Nume => "Obiect",
        Ordine::Baza => "Baza",
        Ordine::Tip => "Tip",
        Ordine::Linii => "Linii",
        Ordine::Scor => "Similar",
        Ordine::DiferaIn => "Difera in",
        Ordine::Revizuire => "Revizuit",
        Ordine::Deploy => "Deploy",
        Ordine::FolositDe => "Folosit de",
        Ordine::Impact => "Impact",
        Ordine::Modificat => "Ultima modificare",
    }
    .chars()
    .count();
    (maxim.max(cap) as f32) * CARACTER + PADDING
}

/// Umple ecranul listei din modelul ei. Nu calculeaza nimic: filtrele,
/// contoarele si selectia sunt deja decise in `model_lista`.
pub fn incarca_lista(ui: &FereastraLista, antet: &AntetLista, lista: &model_lista::Lista) {
    use model_lista::Stare;
    // etichetele vin din `Texte`, nu din constante in Rust: altfel bara
    // laterala si filtrele ar ramane intr-o singura limba
    let t = ui.global::<Texte>();
    let categorie = |s: Stare| -> SharedString {
        match s {
            Stare::Modificat => t.get_categorie_modificate(),
            Stare::DoarSursa => t.get_categorie_doar_martor(),
            Stare::DoarBaza => t.get_categorie_doar_modificata(),
            Stare::Identic => t.get_categorie_identice(),
            Stare::Criptat => t.get_categorie_criptate(),
        }
    };
    let eticheta_filtru = |f: model_lista::FiltruRevizuire| -> SharedString {
        use model_lista::FiltruRevizuire as F;
        match f {
            F::Nerevizuite => t.get_filtru_nerevizuite(),
            F::Revizuite => t.get_filtru_revizuite(),
            F::Omise => t.get_filtru_omise(),
            F::InPlan => t.get_filtru_in_plan(),
            F::Deployate => t.get_filtru_deployate(),
            F::Nedeployate => t.get_filtru_nedeployate(),
        }
    };
    // numele se taie pe mijloc, pe latimea coloanei: capatul unei proceduri
    // spune mai mult decat inceputul (`uspX_..._Delete` / `_Insert`)
    let cate = caractere_pe(ui.get_latime_nume());
    // randurile se refac doar cand s-a schimbat ceva din ce arata: un clic pe
    // rand (detaliile) le lasa neatinse. Pe 12.000 de obiecte, refacerea lor
    // era cea mai mare parte dintr-o redesenare (2026-11-25).
    // Pe aceeasi lungime se refac doar randurile cu alta amprenta: bifa
    // „Revizuit" pe un obiect refacea toate cele 28.000 (~15 ms aici, peste
    // 100 ms pe Windows, „redesenare lenta ms=137" in proba lui Mihai).
    let limba = limba_curenta(ui);
    let noi = amprente_randuri(lista, limba, cate);
    let model = ui.get_randuri();
    let pe_rand = slint::Model::as_any(&model).downcast_ref::<VecModel<RandListaUi>>();
    let refa = AMPRENTE_RANDURI.with_borrow_mut(|vechi| {
        let refa = match pe_rand {
            Some(m) if slint::Model::row_count(m) == noi.len() && vechi.len() == noi.len() => {
                for (pozitie, (&i, (a, b))) in lista
                    .vizibile()
                    .iter()
                    .zip(noi.iter().zip(vechi.iter()))
                    .enumerate()
                {
                    if a != b {
                        let mut r = rand_lista_ui(lista, pozitie, i, limba);
                        r.nume_scurt =
                            model_taburi::taie_pe_mijloc(r.nume_scurt.as_str(), cate).into();
                        slint::Model::set_row_data(m, pozitie, r);
                    }
                }
                false
            }
            _ => true,
        };
        *vechi = noi;
        refa
    });
    let mut randuri = if refa {
        randuri_lista_ui(lista, limba)
    } else {
        Vec::new()
    };
    for r in randuri.iter_mut() {
        r.nume_scurt = model_taburi::taie_pe_mijloc(r.nume_scurt.as_str(), cate).into();
    }
    let cod_categorie = |s: Stare| match s {
        Stare::Modificat => 0,
        Stare::DoarSursa => 1,
        Stare::DoarBaza => 2,
        Stare::Identic => 3,
        Stare::Criptat => 4,
    };
    let categorii: Vec<CategorieUi> = lista
        .contoare_stari()
        .into_iter()
        .map(|(s, n)| CategorieUi {
            litera: s.litera().into(),
            nume: categorie(s),
            numar: n.to_string().into(),
            stare: cod_categorie(s),
        })
        .collect();
    let tipuri: Vec<TipUi> = lista
        .contoare_tipuri()
        .into_iter()
        .map(|(t, n)| TipUi {
            nume: nume_tip_plural(&t, limba_curenta(ui)).into(),
            numar: n.to_string().into(),
        })
        .collect();
    let (revizuite, total) = lista.progres_revizuire();

    ui.set_tigla_hasura(tigla_hasura(mod_curent(ui)));
    ui.set_servere(antet.servere.into());
    ui.set_numar_deploy(antet.in_plan.to_string().into());
    ui.set_progres_revizuite(format!("{revizuite}/{total}").into());
    ui.set_progres_fractie(if total == 0 {
        0.0
    } else {
        revizuite as f32 / total as f32
    });
    ui.set_categorie_activa(
        lista
            .filtru()
            .stare
            .and_then(|s| model_lista::Stare::TOATE.iter().position(|&x| x == s))
            .map_or(-1, |i| i as i32),
    );
    ui.set_tip_activ(
        lista
            .filtru()
            .tip
            .as_deref()
            .and_then(|t| lista.contoare_tipuri().iter().position(|(x, _)| x == t))
            .map_or(-1, |i| i as i32),
    );
    let baze: Vec<(String, usize)> = lista.contoare_baze();
    ui.set_baze(ModelRc::new(VecModel::from(
        baze.iter()
            .map(|(b, n)| TipUi {
                nume: b.as_str().into(),
                numar: n.to_string().into(),
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_baza_activa(
        lista
            .filtru()
            .baza
            .as_deref()
            .and_then(|b| baze.iter().position(|(x, _)| x == b))
            .map_or(-1, |i| i as i32),
    );
    ui.set_nume_baze(ModelRc::new(VecModel::from(
        baze.iter()
            .map(|(b, _)| SharedString::from(b.as_str()))
            .collect::<Vec<_>>(),
    )));
    // coloana Baza: dupa bazele comparate, nu dupa cele cu diferente. Cu
    // doua baze si diferente doar intr-una, coloana disparea, iar randurile
    // nu mai spuneau din ce baza sunt (F-A17).
    ui.set_mai_multe_baze(
        baze.len() > 1
            || lista
                .obiecte()
                .iter()
                .map(|o| o.baza.as_str())
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                > 1,
    );
    let (nerevizuite, vizibile) = lista.rezumat_vizibile();
    ui.set_rezumat_lista(format!("{nerevizuite} {} {vizibile}", t.get_nerevizuite_din()).into());
    // panoul de filtre: cate obiecte trec de filtre, din cate sunt
    ui.set_numar_filtrate(
        format!(
            "{vizibile} {} {} {}",
            t.get_din(),
            lista.obiecte().len(),
            t.get_din_obiecte()
        )
        .into(),
    );
    ui.set_coloana_sortata(cod_ordine(lista.ordine()));
    ui.set_sens_descrescator(lista.descrescator());
    ui.set_stari(ModelRc::new(VecModel::from(
        model_lista::FiltruRevizuire::TOATE
            .iter()
            .map(|&f| eticheta_filtru(f))
            .collect::<Vec<_>>(),
    )));
    ui.set_impacturi(ModelRc::new(VecModel::from(
        model_lista::Impact::TOATE
            .iter()
            .map(|i| match i {
                model_lista::Impact::Ridicat => t.get_impact_ridicat(),
                model_lista::Impact::Mediu => t.get_impact_mediu(),
                model_lista::Impact::Scazut => t.get_impact_scazut(),
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_impact_activ(lista.filtru().impact.map_or(-1, |i| {
        model_lista::Impact::TOATE
            .iter()
            .position(|&x| x == i)
            .map_or(-1, |p| p as i32)
    }));
    // etapa 27: operatia si perioadele
    {
        use model_lista::{Operatie, Perioada};
        let lista_de = |v: Vec<SharedString>| ModelRc::new(VecModel::from(v));
        ui.set_operatii(lista_de(vec![
            t.get_op_create(),
            t.get_op_alter(),
            t.get_op_drop(),
        ]));
        ui.set_perioade_creat(lista_de(vec![
            t.get_creat_azi(),
            t.get_creat_7(),
            t.get_creat_30(),
        ]));
        ui.set_perioade_modificat(lista_de(vec![
            t.get_modificat_azi(),
            t.get_modificat_7(),
            t.get_modificat_30(),
        ]));
        let poz_p = |p: Option<&(Perioada, String)>| {
            p.and_then(|(p, _)| Perioada::TOATE.iter().position(|x| x == p))
                .map_or(-1, |i| i as i32)
        };
        ui.set_creat_activ(poz_p(lista.filtru().creat.as_ref()));
        ui.set_modificat_activ(poz_p(lista.filtru().modificat.as_ref()));
        ui.set_operatie_activa(
            lista
                .filtru()
                .operatie
                .and_then(|o| Operatie::TOATE.iter().position(|x| *x == o))
                .map_or(-1, |i| i as i32),
        );
    }
    ui.set_stare_activa(lista.filtru().revizuire.map_or(-1, |f| {
        model_lista::FiltruRevizuire::TOATE
            .iter()
            .position(|&x| x == f)
            .map_or(-1, |i| i as i32)
    }));
    // campul cautarii urmeaza filtrul: dupa o conectare noua nu mai arata
    // textul de dinainte, care nu mai filtreaza nimic (F-A16). Doar cand
    // difera, ca scrisul in camp sa nu-si piarda cursorul.
    if ui.get_cautare().as_str() != lista.filtru().cautare {
        ui.set_cautare(lista.filtru().cautare.as_str().into());
    }
    ui.set_scor_min(format!("{:.0}", lista.filtru().scor_min).into());
    ui.set_scor_max(format!("{:.0}", lista.filtru().scor_max).into());
    let (deployate, total_deploy) = lista.progres_deploy();
    ui.set_progres_deployate(format!("{deployate}/{total_deploy}").into());
    ui.set_progres_deploy(if total_deploy == 0 {
        0.0
    } else {
        deployate as f32 / total_deploy as f32
    });
    let selectat = lista.selectat().map_or(0, |p| p as i32);
    let schimbat = ui.get_selectat() != selectat;
    ui.set_selectat(selectat);
    if refa {
        if let Some(m) = pe_loc(ui.get_randuri(), randuri) {
            ui.set_randuri(m);
        }
    }
    // o selectie schimbata din Rust (harta, recomparare, filtru) se aduce in
    // vedere; una neschimbata lasa derularea omului in pace (V12)
    if schimbat {
        ui.invoke_arata_selectia();
    }
    // harta deschisa urmeaza lista: revizuirea, filtrele, selectia
    if ui.get_arata_harta() {
        incarca_harta(ui, lista.selectat());
    }
    ui.set_categorii(ModelRc::new(VecModel::from(categorii)));
    // lista goala spune de ce (K-UI-8): sfatul cu cautarea doar cand chiar
    // filtrele ascund ceva
    let mesaj_gol = if lista.obiecte().is_empty() {
        t.get_nimic_de_comparat()
    } else if lista.obiecte().iter().all(|o| o.stare == Stare::Identic) {
        t.get_baze_identice()
    } else {
        t.get_niciun_obiect()
    };
    ui.set_mesaj_gol(mesaj_gol);
    // meniul tipurilor, cand cipurile nu incap (K-UI-6)
    let nume_tipuri: Vec<SharedString> = tipuri.iter().map(|t| t.nume.clone()).collect();
    ui.set_nume_tipuri(ModelRc::new(VecModel::from(nume_tipuri)));
    ui.set_tipuri(ModelRc::new(VecModel::from(tipuri)));

    match lista.obiect_selectat() {
        Some(o) => {
            ui.set_obiect_schema(o.schema.as_str().into());
            ui.set_obiect_nume(o.nume.as_str().into());
            ui.set_obiect_revizuit(o.revizuit);
            ui.set_obiect_in_plan(o.in_plan);
            ui.set_ce_difera(
                o.detalii
                    .as_ref()
                    .map_or(String::new(), |d| {
                        let l = limba_curenta(ui);
                        format!(
                            "{} {}",
                            l.alege("difera in", "differs in"),
                            gmotion_core::clasificare::traduce_eticheta(&d.difera_in, l)
                        )
                    })
                    .into(),
            );
        }
        None => {
            ui.set_obiect_schema(SharedString::new());
            ui.set_obiect_nume(SharedString::new());
            ui.set_ce_difera(SharedString::new());
            ui.set_obiect_revizuit(false);
            // nimic selectat: butonul nu poate ramane „In plan ✓" de la
            // obiectul de dinainte (F-A16)
            ui.set_obiect_in_plan(false);
        }
    }
}

/// Cu o singura baza, nodul ei nu spune nimic (redesign-ul A): arborele
/// incepe direct cu dosarele, un nivel mai la stanga. Doar cand baza e
/// deschisa; inchisa, nodul e singurul lucru de apasat ca sa se deschida.
fn fara_baza_unica(mut noduri: Vec<model_arbore::Nod>) -> Vec<model_arbore::Nod> {
    let baze = noduri
        .iter()
        .filter(|n| n.fel == model_arbore::Fel::Baza)
        .count();
    if baze == 1
        && noduri
            .first()
            .is_some_and(|n| n.fel == model_arbore::Fel::Baza && n.deschis)
    {
        noduri.remove(0);
        for n in &mut noduri {
            n.nivel = n.nivel.saturating_sub(1);
        }
    }
    noduri
}

/// Nodurile arborelui pentru `.slint` si randul obiectului selectat (-1 cand
/// nu se vede), pentru coloana din stanga a editorului.
fn noduri_ui(
    arbore: &model_arbore::Arbore,
    lista: &model_lista::Lista,
    limba: texte::Limba,
) -> (Vec<NodUi>, i32) {
    let noduri = fara_baza_unica(arbore.noduri(lista, limba));
    let selectat = lista.selectat();
    let nod_selectat = noduri
        .iter()
        .position(|n| n.pozitie.is_some() && n.pozitie == selectat)
        .map_or(-1, |i| i as i32);
    let v: Vec<NodUi> = noduri
        .into_iter()
        .map(|n| NodUi {
            nivel: i32::from(n.nivel),
            fel: match n.fel {
                model_arbore::Fel::Baza => 0,
                model_arbore::Fel::Dosar => 1,
                model_arbore::Fel::Obiect => 2,
            },
            eticheta: n.eticheta.into(),
            numar: n.numar as i32,
            deschis: n.deschis,
            cheie: n.cheie.into(),
            pozitie: n.pozitie.map_or(-1, |p| p as i32),
        })
        .collect();
    (v, nod_selectat)
}

/// Ce arata panoul de detalii din lista, pe langa randul selectat. Date
/// simple: fereastra nu stie de module (impactul vine din `diff-obiecte`).
pub struct PanouDetalii<'a> {
    pub deschis: bool,
    /// Baza comparata si `schema.nume` al obiectului; nota se leaga de ele.
    pub baza: &'a str,
    pub obiect: &'a str,
    /// 0 scazut, 1 mediu, 2 ridicat; `None` = nu se stie. Eticheta vine din
    /// `Texte`, in limba aleasa.
    pub impact: Option<i32>,
    /// Motivele impactului, deja in limba ferestrei. `app` le traduce, cu
    /// `impact::text_motive`: pana la auditul 2026-11-23 erau compuse in
    /// romana si ramaneau asa si pe interfata in engleza.
    pub motive: &'a str,
    pub nota: &'a str,
    /// Cine foloseste obiectul si ce foloseste el (`schema.nume`).
    pub folosit_de: &'a [String],
    pub foloseste: &'a [String],
}

/// Umple panoul de detalii. Nota se pune doar cand s-a schimbat obiectul:
/// rescrisa la fiecare tasta, ar muta cursorul si ar taia spatiul de la
/// capat pe care tocmai l-ai scris. Din acelasi motiv nota se salveaza pe
/// `nota-id` / `nota-baza`, nu pe selectie.
pub fn incarca_detalii(ui: &FereastraLista, p: &PanouDetalii) {
    ui.set_detalii_deschise(p.deschis);
    ui.set_impact_nivel(p.impact.unwrap_or(-1));
    ui.set_impact_motive(p.motive.into());
    // ca text, unul pe rand: se selecteaza si se copiaza
    ui.set_folosit_de_text(p.folosit_de.join("\n").into());
    ui.set_folosit_de_numar(p.folosit_de.len() as i32);
    ui.set_foloseste_text(p.foloseste.join("\n").into());
    ui.set_foloseste_numar(p.foloseste.len() as i32);
    if ui.get_nota_id().as_str() != p.obiect || ui.get_nota_baza().as_str() != p.baza {
        ui.set_nota_baza(p.baza.into());
        ui.set_nota_id(p.obiect.into());
        ui.set_nota(p.nota.into());
    }
}

/// Numele tipului la plural, pentru filtrele de tip („Proceduri"), ca in
/// machete. Pe codul din `sys.objects`, nu pe numele singular: cele trei
/// feluri de functii (`FN`, `IF`, `TF`) au filtre separate, si toate trei
/// scriau „Functii" (sesizat de Mihai).
fn nume_tip_plural(tip: &str, l: texte::Limba) -> &'static str {
    match tip.trim().to_ascii_uppercase().as_str() {
        "P" => l.alege("Proceduri", "Procedures"),
        "V" => l.alege("View-uri", "Views"),
        "FN" => l.alege("Functii scalare", "Scalar functions"),
        "IF" => l.alege("Functii inline", "Inline functions"),
        "TF" => l.alege("Functii tabel", "Table functions"),
        "TR" => l.alege("Triggere", "Triggers"),
        "U" => l.alege("Tabele", "Tables"),
        _ => l.alege("Alte obiecte", "Other objects"),
    }
}

/// Pune in previzualizare diferenta obiectului selectat: aceleasi randuri ca
/// in editor (un singur motor), pliate, plus propozitia care spune ce s-a
/// schimbat („un singur caracter, intr-un sir: Nu → nu").
///
/// Pliate inseamna aici doar blocurile diferite, fara context
/// ([`randuri_doar_diferente`]); rezumatul de linii (adaugate / sterse /
/// modificate / mutate) iese pe aceeasi aliniere ca editorul.
///
/// Textele sunt cele pregatite pentru afisare (`pregateste_afisare`).
pub fn incarca_previzualizare(
    ui: &FereastraLista,
    text_sursa: &str,
    text_baza: &str,
    setari: &[&str],
) {
    // Lista se redeseneaza la fiecare comanda (filtru, clic, revizuit), iar
    // diff-ul unui obiect mare costa peste o secunda (proba pe Windows,
    // 2026-11-19: 1,2 s la un filtru). Se recalculeaza doar cand obiectul
    // sau limba s-au schimbat, ori latimea de wrap.
    /// Textele, setarile, limba si wrap-ul din care s-a calculat ultima
    /// previzualizare.
    type Calculata = (String, String, Vec<String>, texte::Limba, Option<usize>);
    thread_local! {
        static ULTIMA: std::cell::RefCell<Option<Calculata>> =
            const { std::cell::RefCell::new(None) };
    }
    let limba = limba_curenta(ui);
    // rupta pe latimea jumatatii de panou, ca sa nu se derulezi pe orizontala
    let coloane = ui.get_previz_coloane();
    let wrap: Option<usize> = (coloane >= 20).then_some(coloane as usize);
    let acelasi = ULTIMA.with_borrow(|u| {
        u.as_ref().is_some_and(|(a, b, s, l, w)| {
            a == text_sursa
                && b == text_baza
                && s.iter().map(String::as_str).eq(setari.iter().copied())
                && *l == limba
                && *w == wrap
        })
    });
    if acelasi && slint::Model::row_count(&ui.get_previzualizare()) > 0 {
        return;
    }
    let model = model_editor::construieste(text_sursa, text_baza);
    let randuri = randuri_doar_diferente(&model, limba, wrap);
    ui.set_previzualizare(ModelRc::new(VecModel::from(randuri)));
    let r = model_editor::rezumat_linii(text_sursa, text_baza);
    ui.set_linii_adaugate(r.adaugate as i32);
    ui.set_linii_sterse(r.sterse as i32);
    ui.set_linii_modificate(r.modificate as i32);
    ui.set_linii_mutate(r.mutate as i32);
    // in limba ferestrei; un obiect dintr-o singura parte nu „difera in
    // cod", e doar acolo (K-UI-4, auditul Kamikaze 2026-12-14)
    let ce_difera = match (text_sursa.trim().is_empty(), text_baza.trim().is_empty()) {
        (false, true) => limba.alege("doar in Before", "only in Before").to_string(),
        (true, false) => limba.alege("doar in After", "only in After").to_string(),
        _ => gmotion_core::clasificare::propozitie_in(text_sursa, text_baza, setari, limba),
    };
    ui.set_ce_difera(ce_difera.into());
    ULTIMA.with_borrow_mut(|u| {
        *u = Some((
            text_sursa.to_string(),
            text_baza.to_string(),
            setari.iter().map(|x| x.to_string()).collect(),
            limba,
            wrap,
        ))
    });
}

/// Goleste previzualizarea (niciun obiect selectat).
pub fn goleste_previzualizarea(ui: &FereastraLista) {
    ui.set_previzualizare(ModelRc::new(VecModel::from(Vec::<RandUi>::new())));
    ui.set_linii_adaugate(-1);
    ui.set_linii_sterse(-1);
    ui.set_linii_modificate(-1);
    ui.set_linii_mutate(-1);
}

/// Ce scrie in campul bazelor cand se pot bifa mai multe: numele, daca sunt
/// una sau doua, altfel „N baze" — un sir lung ar iesi din camp oricum.
fn eticheta_baze(p: &model_conectare::Parte, l: texte::Limba) -> String {
    let alese = p.baze_alese();
    match alese.len() {
        0 => String::new(),
        1 | 2 => alese.join(", "),
        n => l.numar(n, ("baza", "baze"), ("database", "databases")),
    }
}

/// Taburile editorului, cum se deseneaza: fixatele in ordine, apoi
/// previzualizarea (inclinata), ca in macheta. `editat` spune care au text
/// final (punctul de pe tab).
pub fn taburi_ui(
    t: &model_taburi::Taburi,
    editat: impl Fn(&model_taburi::Cheie) -> bool,
) -> Vec<TabUi> {
    use model_taburi::Activ;
    let ui = |c: &model_taburi::Cheie, cod: i32, activ: bool, prev: bool| {
        let scurt = c.1.split_once('.').map_or(c.1.as_str(), |(_, n)| n);
        TabUi {
            cod,
            nume: model_taburi::taie_pe_mijloc(scurt, 22).into(),
            complet: format!("{} / {}", c.0, c.1).into(),
            activ,
            previzualizare: prev,
            editat: editat(c),
        }
    };
    let mut v: Vec<TabUi> = t
        .fixate()
        .into_iter()
        .enumerate()
        .map(|(i, c)| ui(c, i as i32, t.activ() == Activ::Fixat(i), false))
        .collect();
    if let Some(c) = t.previzualizare() {
        v.push(ui(c, -1, t.activ() == Activ::Previzualizare, true));
    }
    v
}

/// Pune taburile in editor.
pub fn incarca_taburi(
    ui: &EditorDiferente,
    t: &model_taburi::Taburi,
    editat: impl Fn(&model_taburi::Cheie) -> bool,
) {
    ui.set_taburi(ModelRc::new(VecModel::from(taburi_ui(t, editat))));
}

/// Umple ecranul de deploy. Numarul mare si propozitia vin din pasi
/// (`model_deploy::rezumat`), ca sa nu poata spune altceva decat lista.
pub fn incarca_deploy(ui: &FereastraDeploy, e: &model_deploy::EcranDeploy) {
    use model_deploy::{GardaDeploy, RezultatDeploy};
    let l = limba_curenta(ui);
    ui.set_referinta(e.referinta.as_str().into());
    ui.set_tinta(e.tinta.as_str().into());
    ui.set_numar(e.pasi.len().to_string().into());
    ui.set_rezumat(model_deploy::rezumat(&e.pasi, l).into());
    ui.set_mai_multe_baze(e.baze.len() > 1);
    ui.set_total_pasi(e.pasi.len() as i32);
    ui.set_lista_lunga(model_deploy::lista_lunga(e.pasi.len()));
    ui.set_numarari(ModelRc::new(VecModel::from(
        model_deploy::numara(&e.pasi)
            .iter()
            .map(|&n| n as i32)
            .collect::<Vec<_>>(),
    )));
    let (problema, indemn) = model_deploy::text_problema(&e.pasi, l);
    ui.set_text_problema(problema.into());
    ui.set_indemn_problema(indemn.into());
    ui.set_sarite(
        match e.sarite {
            0 => String::new(),
            1 => l
                .alege(
                    "Un obiect ales nu intra: exista doar in baza After sau e criptat.",
                    "One chosen object is left out: it exists only in the modified database or is encrypted.",
                )
                .into(),
            n => match l {
                texte::Limba::Romana => format!(
                    "{n} obiecte alese nu intra: exista doar in baza After sau sunt criptate."
                ),
                texte::Limba::Engleza => format!(
                    "{n} chosen objects are left out: they exist only in the modified database or are encrypted."
                ),
            },
        }
        .into(),
    );
    let (fel, schimbari) = match &e.garda {
        GardaDeploy::Neverificata => (0, Vec::new()),
        GardaDeploy::SeVerifica => (4, Vec::new()),
        GardaDeploy::Ok { .. } => (1, Vec::new()),
        GardaDeploy::Schimbata(v) => (2, v.iter().take(6).cloned().collect()),
        GardaDeploy::Eroare(_) => (3, Vec::new()),
    };
    ui.set_garda(fel);
    ui.set_text_garda(model_deploy::text_garda(&e.garda, &e.tinta, l).into());
    ui.set_schimbari(ModelRc::new(VecModel::from(
        schimbari
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )));
    ui.set_impartire(e.impartire);
    ui.set_cate(e.cate.to_string().into());
    ui.set_director(e.director.as_str().into());
    ui.set_fisiere(ModelRc::new(VecModel::from(
        e.fisiere
            .iter()
            .map(|f| SharedString::from(f.as_str()))
            .collect::<Vec<_>>(),
    )));
    ui.set_text_buton(
        if e.fisiere.is_empty() {
            texte::texte(l).scrie_scripturile.to_string()
        } else {
            model_deploy::text_buton(e.fisiere.len(), l)
        }
        .into(),
    );
    ui.set_poate_scrie(e.poate_scrie);
    ui.set_rezultat(match e.rezultat {
        RezultatDeploy::Nescris => 0,
        RezultatDeploy::Scris { .. } => 1,
        RezultatDeploy::Eroare(_) => 2,
    });
    ui.set_text_rezultat(model_deploy::text_rezultat(&e.rezultat, l).into());
    // randurile si scriptul pasului ales se refac la fiecare alegere, din
    // pasii de acum
    let pasi = std::rc::Rc::new(e.pasi.clone());
    umple_deploy(ui, &pasi);
    let w = ui.as_weak();
    ui.on_reimprospateaza(move || {
        if let Some(ui) = w.upgrade() {
            umple_deploy(&ui, &pasi);
        }
    });
}

/// Randurile vizibile (filtru, cautare), titlurile bazelor si scriptul
/// pasului ales, din `ales` / `fila` / `filtru` / `cautare` ale ecranului.
/// Un `ales` iesit din plan (dupa „scoate din plan") trece pe primul pas.
/// Se cheama si din callback-ul `reimprospateaza`, legat de [`incarca_deploy`].
pub fn umple_deploy(ui: &FereastraDeploy, pasi: &[model_deploy::PasDeploy]) {
    let l = limba_curenta(ui);
    let mut ales = usize::try_from(ui.get_ales()).unwrap_or(0);
    if ales >= pasi.len() {
        ales = 0;
        ui.set_ales(0);
    }
    let vizibili = model_deploy::filtreaza(
        pasi,
        model_deploy::Filtru::din(ui.get_filtru()),
        ui.get_cautare().as_str(),
    );
    let mai_multe_baze = pasi.iter().any(|p| p.baza != pasi[0].baza);
    let randuri: Vec<PasDeployUi> = vizibili
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let p = &pasi[i];
            let (schema, nume) = p.obiect.split_once('.').unwrap_or(("dbo", &p.obiect));
            let baza_noua = k == 0 || pasi[vizibili[k - 1]].baza != p.baza;
            let (stare, mesaj) = match &p.stare {
                model_deploy::StarePas::Neverificat => (0, ""),
                model_deploy::StarePas::Neschimbat => (1, ""),
                model_deploy::StarePas::Schimbat => (2, ""),
                model_deploy::StarePas::Problema { mesaj, .. } => (3, mesaj.as_str()),
            };
            PasDeployUi {
                nr: (i + 1).to_string().into(),
                creeaza: p.creeaza,
                schema: schema.into(),
                nume: nume.into(),
                tip: gmotion_core::nume_tip_in(&p.tip, l).into(),
                id: p.obiect.as_str().into(),
                baza: p.baza.as_str().into(),
                index: i as i32,
                plus: if p.linii_plus > 0 {
                    format!("+{}", p.linii_plus)
                } else {
                    String::new()
                }
                .into(),
                minus: if p.linii_minus > 0 {
                    format!("-{}", p.linii_minus)
                } else {
                    String::new()
                }
                .into(),
                stare,
                text_stare: model_deploy::text_stare(&p.stare, l).into(),
                mesaj: mesaj.into(),
                titlu_baza: if mai_multe_baze && baza_noua {
                    let n = pasi.iter().filter(|x| x.baza == p.baza).count();
                    model_deploy::titlu_baza(&p.baza, n, l)
                } else {
                    String::new()
                }
                .into(),
            }
        })
        .collect();
    // sus-ul randului ales in lista vizibila: aceleasi inaltimi ca `RandPas`
    let lunga = model_deploy::lista_lunga(pasi.len());
    let inaltime = |r: &PasDeployUi| -> (f32, f32) {
        let cap = if r.titlu_baza.is_empty() { 0.0 } else { 30.0 };
        let rand = if lunga { 31.0 } else { 39.0 };
        let mesaj = if r.stare == 3 { 24.0 } else { 0.0 };
        (cap, rand + mesaj)
    };
    let mut y = 0.0;
    let mut ales_y = (-1.0, 0.0);
    for r in &randuri {
        let (cap, corp) = inaltime(r);
        if r.index as usize == ales {
            ales_y = (y + cap, corp);
        }
        y += cap + corp;
    }
    ui.set_ales_y(ales_y.0);
    ui.set_ales_h(ales_y.1);
    ui.set_pasi(ModelRc::new(VecModel::from(randuri)));
    let Some(p) = pasi.get(ales) else {
        ui.set_ales_pozitie("".into());
        ui.set_ales_obiect("".into());
        ui.set_cod(ModelRc::default());
        ui.set_cod_gol("".into());
        return;
    };
    ui.set_ales_pozitie(format!("{} / {}", ales + 1, pasi.len()).into());
    ui.set_ales_obiect(p.obiect.as_str().into());
    let (text, problema, gol) = match (ui.get_fila(), &p.revenire) {
        (1, Some(r)) => (r.as_str(), &[][..], ""),
        (1, None) => ("", &[][..], texte::texte(l).revenirea_la_verificare),
        _ => (p.script.as_str(), p.linii_problema.as_slice(), ""),
    };
    ui.set_cod(ModelRc::new(VecModel::from(linii_cod(text, problema))));
    ui.set_cod_gol(gol.into());
}

/// Liniile unui script, colorate, numerotate de la 1; `problema` sunt
/// numerele liniilor care ar taia batch-ul.
fn linii_cod(text: &str, problema: &[usize]) -> Vec<LinieCodUi> {
    let text = text.replace("\r\n", "\n");
    let text = text.trim_end_matches('\n');
    let mut colorate = model_editor::linii_sintaxa(text);
    if colorate.is_empty() && !text.is_empty() {
        // prea lung de colorat: liniile simple
        colorate = text
            .split('\n')
            .map(|l| {
                vec![model_editor::Bucata {
                    text: l.to_string(),
                    sintaxa: model_editor::Sintaxa::Text,
                    schimbat: false,
                }]
            })
            .collect();
    }
    colorate
        .iter()
        .enumerate()
        .map(|(i, b)| LinieCodUi {
            nr: (i + 1).to_string().into(),
            bucati: bucati_ui(b),
            problema: problema.contains(&(i + 1)),
        })
        .collect()
}

/// Cate linii de jurnal tine panoul din bara laterala. Panoul se deruleaza,
/// deci numarul e cat istoric vrem la indemana, nu cat incape pe ecran.
pub const LINII_JURNAL: usize = 400;

/// O linie din jurnalul aplicatiei, despicata pe coloane.
///
/// Forma pe fir e `[NIVEL] ora tinta mesaj camp=valoare`
/// (`gmotion_platforma::jurnal`). Ora si tinta pot lipsi — liniile puse de
/// mana cu `adauga_linie` n-au trecut prin stratul de `tracing` — si atunci
/// coloanele raman goale, nu se inventeaza.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinieJurnal {
    /// 0 info, 2 atentie, 3 eroare
    pub nivel: i32,
    /// `10:30:45`, sau gol
    pub cand: String,
    /// de unde vine: `db`, `core`, `app` (fara prefixul `gmotion::`)
    pub sursa: String,
    pub text: String,
}

/// E `10:30:45`?
fn e_ora(t: &str) -> bool {
    t.len() == 8
        && t.as_bytes().iter().enumerate().all(|(i, b)| {
            if i == 2 || i == 5 {
                *b == b':'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// Despica o linie de jurnal in coloane. Nivelul devine culoare (0 info, 2
/// atentie, 3 eroare), iar prefixul dispare din text.
pub fn linie_jurnal(linie: &str) -> LinieJurnal {
    // doar nivelurile lui `tracing` sunt prefix; `[GM-DB-001]` e parte din mesaj
    let mut nivel = 0;
    let mut rest = linie;
    for (prefix, n) in [
        ("[ERROR] ", 3),
        ("[WARN] ", 2),
        ("[INFO] ", 0),
        ("[DEBUG] ", 0),
        ("[TRACE] ", 0),
    ] {
        if let Some(r) = linie.strip_prefix(prefix) {
            nivel = n;
            rest = r;
            break;
        }
    }
    let mut cand = String::new();
    if let Some((cap, r)) = rest.split_once(' ') {
        if e_ora(cap) {
            cand = cap.to_string();
            rest = r;
        }
    }
    let mut sursa = String::new();
    if let Some((cap, r)) = rest.split_once(' ') {
        if let Some(t) = cap.strip_prefix("gmotion::") {
            sursa = t.to_string();
            rest = r;
        } else if cap == "gmotion" {
            sursa = cap.to_string();
            rest = r;
        }
    }
    LinieJurnal {
        nivel,
        cand,
        sursa,
        text: rest.to_string(),
    }
}

/// Campurile care nu ajung in jurnalul din fereastra: numele serverului, al
/// bazei, al utilizatorului, cai de fisiere, si orice poate contine unul din
/// ele (argumentele unei actiuni, starea conexiunii). Raman in fisierul de
/// jurnal, pentru depanare (Mihai, 2026-11-25).
const CAMPURI_ASCUNSE: &[&str] = &[
    "server",
    "baza",
    "utilizator",
    "fisier",
    "cale",
    "referinta",
    "argumente",
    "obiect",
    "stare",
    "director",
    "tinta",
    "dupa",
    "comanda",
];

/// Mesajele care in fereastra sunt doar zgomot (fiecare clic, fiecare
/// desenare); in fisier raman.
const MESAJE_ASCUNSE: &[&str] = &[
    "actiune",
    "comanda",
    "redesenare",
    "redesenare lenta",
    "comanda lenta",
    "redesenare pe bucati",
    "latimea de wrap s-a schimbat",
    // monitorul de cadre (`--fps`): de doua ori pe secunda; in fisier ramane
    "cadre",
];

/// O linie din jurnal, cum se arata in fereastra: fara zgomot si fara
/// campurile din [`CAMPURI_ASCUNSE`]. `None` = nu se arata.
pub fn linie_jurnal_vizibila(linie: &str) -> Option<LinieJurnal> {
    let l = linie_jurnal(linie);
    let (nivel, text) = (l.nivel, l.text.clone());
    let e_camp = |t: &str| {
        t.split_once('=').is_some_and(|(k, _)| {
            !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
    };
    let bucati: Vec<&str> = text.split(' ').collect();
    let inceput_campuri = bucati
        .iter()
        .position(|t| e_camp(t))
        .unwrap_or(bucati.len());
    let mesaj = bucati[..inceput_campuri].join(" ");
    if MESAJE_ASCUNSE.contains(&mesaj.trim()) {
        return None;
    }
    let mut iesire = mesaj;
    let mut ascuns = false;
    for t in &bucati[inceput_campuri..] {
        if e_camp(t) {
            let cheie = t.split_once('=').map_or("", |(k, _)| k);
            ascuns = CAMPURI_ASCUNSE.contains(&cheie);
        }
        if !ascuns {
            iesire.push(' ');
            iesire.push_str(t);
        }
    }
    Some(LinieJurnal {
        nivel,
        text: iesire.trim().to_string(),
        ..l
    })
}

/// Pune ultimele [`LINII_JURNAL`] linii in panoul de jurnal din bara
/// laterala, dupa [`linie_jurnal_vizibila`] si dupa pragul de nivel ales in
/// panou (0 tot, 2 atentionari si erori, 3 doar erori).
///
/// Filtrarea se face **aici**, nu in Slint: o a doua regula de filtrare,
/// scrisa in `.slint`, ar fi divergat de asta.
pub fn incarca_jurnal(j: &Jurnal<'_>, linii: &[String]) {
    let vizibile: Vec<LinieJurnal> = linii
        .iter()
        .filter_map(|l| linie_jurnal_vizibila(l))
        .collect();
    let prag = j.get_prag();
    let (peste_prag, sub_prag): (Vec<&LinieJurnal>, Vec<&LinieJurnal>) =
        vizibile.iter().partition(|l| l.nivel >= prag);
    let de_la = peste_prag.len().saturating_sub(LINII_JURNAL);
    let v: Vec<LinieJurnalUi> = peste_prag[de_la..]
        .iter()
        .map(|l| LinieJurnalUi {
            nivel: l.nivel,
            cand: l.cand.clone().into(),
            sursa: l.sursa.clone().into(),
            text: l.text.clone().into(),
        })
        .collect();
    // pe loc: un model nou la fiecare redesenare refacea si repicta tot
    // jurnalul, de 8 ori pe secunda cat ruleaza compararea (etapa 33)
    if let Some(m) = pe_loc(j.get_linii(), v) {
        j.set_linii(m);
    }
    let ascunse = sub_prag.len() as i32;
    if j.get_ascunse() != ascunse {
        j.set_ascunse(ascunse);
    }
    let brut = text_jurnal(&peste_prag[de_la..]);
    if j.get_text_brut() != brut.as_str() {
        j.set_text_brut(brut.into());
    }
}

/// Liniile aratate, ca text: ce ia „Copiaza" si ce se scrie in fisierul de
/// la „Exporta". Un singur loc, ca sa nu difere de ce se vede.
pub fn text_jurnal(linii: &[&LinieJurnal]) -> String {
    linii
        .iter()
        .map(|l| {
            let nivel = match l.nivel {
                3 => "EROARE",
                2 => "ATENTIE",
                _ => "INFO",
            };
            format!("{} {nivel:7} {} {}", l.cand, l.sursa, l.text)
                .trim()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Etapele compararii, in panoul de progres; pe loc, ca `incarca_jurnal`:
/// se cheama la fiecare bataie de ceas cat ruleaza compararea.
pub fn pune_etape(ui: &FereastraConectare, etape: Vec<EtapaUi>) {
    if let Some(m) = pe_loc(ui.get_etape(), etape) {
        ui.set_etape(m);
    }
}

/// Ecranul de conectare se strange pe o fereastra scunda (`scund`). Pana pe
/// 2026-11-25 aici se punea si o scara proprie, trimitand ferestrei un
/// `ScaleFactorChanged` peste cel al sistemului; la mutarea pe un monitor
/// cu alta marire, cele doua se bateau si fereastra ingheta (Windows a
/// inchis-o cu -805306369). Acum marirea e doar cea a sistemului: nimic din
/// fereastra nu trimite `ScaleFactorChanged` (pazit de
/// `schimbarea_de_marire_intre_monitoare_nu_intra_in_bucla`).
pub fn leaga_scara(ui: &FereastraConectare) {
    let slaba = ui.as_weak();
    let aplica = move || {
        let slaba = slaba.clone();
        // amanat: `changed width` vine din mijlocul unei desenari
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(ui) = slaba.upgrade() {
                let w = ui.window();
                let logic = w.size().to_logical(w.scale_factor());
                let scund = logic.height < 820.0;
                if ui.get_scund() != scund {
                    ui.set_scund(scund);
                }
            }
        });
    };
    aplica();
    ui.on_dimensiune_schimbata(aplica);
}

/// Sesiunile pentru ecranul lor (zona de sesiuni, 2026-12-07): acelasi drum
/// ca randurile din bara, dar cu toate coloanele. Indicele randului e
/// indicele din `recente`, deci reluarea nu are nevoie de alta cheie.
pub fn sesiuni_ui(recente: &[model_conectare::Recenta], t: &Texte) -> ModelRc<SesiuneUi> {
    let randuri: Vec<SesiuneUi> = recente
        .iter()
        .map(|r| SesiuneUi {
            nume: if r.nume.is_empty() {
                r.sursa.as_str().into()
            } else {
                r.nume.as_str().into()
            },
            sursa: r.sursa.as_str().into(),
            baza: r.baza.as_str().into(),
            server: r.server.as_str().into(),
            cand: r.cand.as_str().into(),
            progres: r.progres.as_str().into(),
            fel: match r.auth.as_str() {
                "offline" => t.get_comparare_offline(),
                "instantaneu" => t.get_instantaneu_json(),
                alt => alt.into(),
            },
        })
        .collect();
    ModelRc::new(VecModel::from(randuri))
}

/// Umple ecranul de conectare din modelul lui.
pub fn incarca_conectare(ui: &FereastraConectare, c: &model_conectare::Conectare) {
    use model_conectare::StareConexiune;
    let fel = |s: &StareConexiune| match s {
        StareConexiune::Neincercat => 0,
        StareConexiune::SeConecteaza | StareConexiune::SeCauta => 1,
        StareConexiune::Conectat(_) => 2,
        StareConexiune::Eroare(_) => 3,
    };
    let parte = |p: &model_conectare::Parte, e_sursa: bool, eticheta: &str, rol: &str| {
        // recentele intai, cu titlul lor in lista (redesign-ul A)
        let (baze, numar_recente) = c.baze_ordonate(e_sursa);
        ParteUi {
            eticheta: eticheta.into(),
            rol: rol.into(),
            server: p.server.as_str().into(),
            auth_windows: p.auth_windows,
            utilizator: p.acreditari.utilizator.as_str().into(),
            // campul de parola arata doar cat de lunga e, niciodata continutul.
            // De-aia `Camp` din `conectare.slint` nu-l rescrie din model, ca pe
            // celelalte: rescris cu bulinele, prima tasta de dupa ar trimite
            // bulinele ca parola
            parola: "•"
                .repeat(if p.acreditari.are_parola() { 10 } else { 0 })
                .into(),
            baza: p.baza.as_str().into(),
            baze: ModelRc::new(VecModel::from(
                baze.iter()
                    .map(|b| SharedString::from(b.as_str()))
                    .collect::<Vec<_>>(),
            )),
            alese: ModelRc::new(VecModel::from(
                baze.iter().map(|b| p.e_aleasa(b)).collect::<Vec<bool>>(),
            )),
            numar_recente: numar_recente as i32,
            eticheta_baze: eticheta_baze(p, limba_curenta(ui)).into(),
            stare: p.stare.text_in(limba_curenta(ui)).into(),
            fel_stare: fel(&p.stare),
            se_cauta: matches!(p.stare, StareConexiune::SeCauta),
            servere_total: p.servere_gasite.len() as i32,
            servere_gasite: ModelRc::new(VecModel::from(
                p.servere_filtrate()
                    .into_iter()
                    .map(|s| ServerGasitUi {
                        nume: s.nume.as_str().into(),
                        cluster: s.cluster,
                        implicita: s.implicita,
                    })
                    .collect::<Vec<_>>(),
            )),
        }
    };
    let recente: Vec<RecentaUi> = c
        .recente
        .iter()
        .map(|r| RecentaUi {
            sursa: r.sursa.as_str().into(),
            baza: r.baza.as_str().into(),
            server: r.server.as_str().into(),
            cand: r.cand.as_str().into(),
            progres: r.progres.as_str().into(),
        })
        .collect();
    // numele panourilor vin din `Texte`, ca sa urmeze limba aleasa
    let t = ui.global::<Texte>();
    let rol_before = if c.kit {
        t.get_kit_rol_before()
    } else {
        t.get_martor_explicatie()
    };
    ui.set_sursa(parte(&c.sursa, true, &t.get_martor(), &rol_before));
    ui.set_kit(c.kit);
    // Kit SQL: in locul campurilor conexiunii, de unde vine (starea ei se
    // vede langa, din `sursa`)
    ui.set_kit_subtitlu_before(if c.instantaneu.is_some() || c.sursa.server.is_empty() {
        t.get_kit_din_server()
    } else {
        c.sursa.server.as_str().into()
    });
    ui.set_baza(parte(
        &c.baza,
        false,
        &t.get_modificata(),
        &t.get_modificata_explicatie(),
    ));
    ui.set_certificat(c.text_certificat_in(limba_curenta(ui)).into());
    ui.set_aceeasi_conexiune(c.aceeasi_conexiune && c.instantaneu.is_none());
    ui.set_baza_blocata(
        c.baza
            .baze
            .iter()
            .find(|b| c.e_baza_martorului(b))
            .map(String::as_str)
            .unwrap_or("")
            .into(),
    );
    ui.set_nota_instanta(
        // cu „Aceeasi conexiune" e evident: nu se mai spune
        if c.aceeasi_instanta() && !c.aceeasi_conexiune {
            limba_curenta(ui).alege(
                "Before si After sunt pe aceeasi instanta",
                "Before and After are on the same instance",
            )
        } else {
            ""
        }
        .into(),
    );
    ui.set_eroare_comparare(c.eroare_comparare.as_deref().unwrap_or("").into());
    ui.set_instantaneu(c.instantaneu.as_deref().unwrap_or("").into());
    ui.set_recente(ModelRc::new(VecModel::from(recente)));
    let (aleasa, potrivita) = c.recenta_potrivita().unwrap_or((0, false));
    ui.set_recenta_aleasa(aleasa as i32);
    ui.set_recenta_potrivita(potrivita);
    ui.set_ce_lipseste(
        c.ce_lipseste_in(limba_curenta(ui))
            .unwrap_or_default()
            .into(),
    );
}

/// Banda Kit SQL de deasupra listei: (text, fel 0 informatie, 1 comanda
/// care ar cadea). Goala = banda nu se vede.
pub fn incarca_banda_script(ui: &FereastraLista, linii: &[(String, i32)]) {
    let v: Vec<LinieBandaUi> = linii
        .iter()
        .map(|(t, f)| LinieBandaUi {
            text: t.as_str().into(),
            fel: *f,
        })
        .collect();
    ui.set_banda_script(ModelRc::new(VecModel::from(v)));
}

/// Ce arata cardul After din Kit SQL. `Default` = niciun script ales.
/// `obiecte`: (obiect, comenzile, linia, fel: 0 definitie, 1 alta schimbare,
/// 2 sters), in ordinea din script.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KitAfisat {
    pub script: String,
    pub info: String,
    pub amprenta: String,
    pub obiecte: Vec<(String, String, String, i32)>,
    pub avertizare: String,
    pub eroare: String,
    /// textul butonului Compara; gol = „Compara"
    pub buton: String,
}

/// Pune cardul After al Kit SQL in ecranul de conectare.
pub fn incarca_kit(ui: &FereastraConectare, k: &KitAfisat) {
    ui.set_kit_script(k.script.as_str().into());
    ui.set_kit_info(k.info.as_str().into());
    ui.set_kit_amprenta(k.amprenta.as_str().into());
    ui.set_kit_avertizare(k.avertizare.as_str().into());
    ui.set_kit_eroare(k.eroare.as_str().into());
    ui.set_kit_buton(k.buton.as_str().into());
    let obiecte: Vec<KitObiectUi> = k
        .obiecte
        .iter()
        .map(|(o, c, l, f)| KitObiectUi {
            obiect: o.as_str().into(),
            comenzi: c.as_str().into(),
            linie: l.as_str().into(),
            fel: *f,
        })
        .collect();
    ui.set_kit_obiecte(ModelRc::new(VecModel::from(obiecte)));
}

/// Latimea si inaltimea in care se aseaza harta: ecranul ei, fara capul de
/// 60 px si marginile cartusului (16 + 16 in afara, 18 + 18 / 16 + 16
/// inauntru, vezi `lista.slint`). Inainte de prima afisare, 1440 x 900.
///
/// Masurile astea sunt scrise de doua ori, aici si in `lista.slint` (ca si
/// `harta::CAP`, `Y_BARA` si `SPATIU_X / 2`): mutata doar intr-o parte, clicul
/// nimereste patratul de sub cel aratat. Testele din `harta.rs` nu vad `.slint`.
///
/// Masura e a ecranului listei, nu a ferestrei: in aplicatie bara laterala
/// (pana la 252 px) si bara de titlu ii iau din loc, iar harta asezata pe
/// toata fereastra iesea din cartus in dreapta (K-UI-9).
fn loc_harta(ui: &FereastraLista) -> (f32, f32) {
    let (latime, inaltime) = (ui.get_latime_ecran(), ui.get_inaltime_ecran());
    let (latime, inaltime) = if latime > 0.0 && inaltime > 0.0 {
        (latime, inaltime)
    } else {
        (1440.0, 900.0)
    };
    (
        (latime - 68.0).max(200.0),
        (inaltime - 60.0 - 16.0 - 16.0 - 32.0).max(120.0),
    )
}

/// Harta (Ctrl+H): obiectele din lista, pe tipuri, pictate in culorile modului
/// curent, cu conturul pe patratul obiectului selectat. Citeste randurile
/// deja puse in fereastra, ca harta sa arate exact ce arata lista.
pub fn incarca_harta(ui: &FereastraLista, selectat: Option<usize>) {
    use slint::Model;
    let randuri = ui.get_randuri();
    // grupurile, in ordinea tipurilor dupa cate obiecte au
    let mut pe_tip: Vec<(String, Vec<harta::Celula>)> = Vec::new();
    for (i, r) in randuri.iter().enumerate() {
        let c = harta::Celula {
            rand: i,
            stare: r.stare,
            revizuit: r.revizuit,
        };
        match pe_tip
            .iter_mut()
            .find(|(t, _)| t.as_str() == r.tip.as_str())
        {
            Some((_, v)) => v.push(c),
            None => pe_tip.push((r.tip.to_string(), vec![c])),
        }
    }
    pe_tip.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    let (latime, inaltime) = loc_harta(ui);
    let (grupuri, total) = harta::aseaza(pe_tip, latime, inaltime);
    let paleta = mod_curent(ui).paleta();
    // la scalarea ecranului (125-200%), pictata in pixeli logici harta iesea
    // neclara: se picteaza la pixelii fizici si se afiseaza la marimea logica
    // (`width = source.width / factor-harta` in `lista.slint`). O imagine noua
    // pictata cu `picteaza` (1x) iese acolo pe jumatate la 2x; uitata
    // impartirea, iese dubla
    let factor = ui.window().scale_factor().max(1.0);
    ui.set_factor_harta(factor);
    let ui_grupuri: Vec<GrupHartaUi> = grupuri
        .iter()
        .map(|g| GrupHartaUi {
            titlu: g.titlu.as_str().into(),
            numar: g.celule.len().to_string().into(),
            x: g.x,
            y: g.y,
            latime: g.latime,
            inaltime: g.inaltime,
            desparte: g.x > 0.0,
            coloane: g.coloane as i32,
            imagine: imagine(harta::picteaza_la(g, paleta, factor)),
            bara: imagine(harta::picteaza_bara_la(g, paleta, factor)),
            randuri: ModelRc::new(VecModel::from(
                g.celule.iter().map(|c| c.rand as i32).collect::<Vec<_>>(),
            )),
        })
        .collect();
    let sel = selectat.and_then(|s| harta::pozitie_randului(&grupuri, s));
    ui.set_sel_pe_harta(sel.is_some());
    if let Some((x, y)) = sel {
        ui.set_sel_x(x);
        ui.set_sel_y(y);
    }
    // o singura treapta pe toata harta: fereastra tine doar latura ei
    let scara = grupuri.first().map_or(harta::SCARI[0], |g| g.scara);
    ui.set_patrat(scara.latura as f32);
    ui.set_harta(ModelRc::new(VecModel::from(ui_grupuri)));
    ui.set_harta_inaltime(total);
}

/// O imagine Slint din pixelii pictati de `harta`.
fn imagine((w, h, px): (u32, u32, Vec<[u8; 4]>)) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
    for (d, s) in buf.make_mut_slice().iter_mut().zip(&px) {
        *d = Rgba8Pixel {
            r: s[0],
            g: s[1],
            b: s[2],
            a: s[3],
        };
    }
    Image::from_rgba8(buf)
}

/// Randul din lista al patratului de la (x, y) din grupul `grup` al hartii,
/// in coordonatele imaginii grupului. Calculul e in `harta::indice_la`.
pub fn rand_din_harta(ui: &FereastraLista, grup: i32, x: f32, y: f32) -> Option<usize> {
    use slint::Model;
    let g = ui.get_harta().row_data(usize::try_from(grup).ok()?)?;
    let k = harta::indice_la(scara_hartii(ui)?, u32::try_from(g.coloane).ok()?, x, y)?;
    usize::try_from(g.randuri.row_data(k)?).ok()
}

/// Treapta de zoom a hartii afisate, din latura pusa in fereastra (singurul
/// lucru despre treapta pe care il tine fereastra). Doua trepte din
/// `harta::SCARI` cu aceeasi latura ar strica deci clicul.
fn scara_hartii(ui: &FereastraLista) -> Option<harta::Scara> {
    harta::Scara::cu_latura(ui.get_patrat().round() as u32)
}

/// Obiectul selectat, daca e unul din randurile afisate.
fn selectat_in_fereastra(ui: &FereastraLista) -> Option<usize> {
    use slint::Model;
    usize::try_from(ui.get_selectat())
        .ok()
        .filter(|&s| s < ui.get_randuri().row_count())
}

/// Evidentierea de sintaxa cat scrii (etapa 25): la fiecare schimbare a
/// campului de editare, randurile colorate de peste el se refac din text.
/// Peste [`model_editor::LINII_SINTAXA_LA_SCRIERE`] linii raman goale, deci
/// se vede textul simplu al campului.
pub fn leaga_editarea(ui: &EditorDiferente) {
    let slab = ui.as_weak();
    ui.on_text_editat(move |text| {
        if let Some(ui) = slab.upgrade() {
            ui.set_ed_linii(linii_editare_ui(&text));
        }
    });
}

/// Mesajul din editor dupa un bloc lasat de mana in alt loc decat cel
/// sugerat (`bloc` de la 0; pe ecran, ca pe pastile, de la 1).
pub fn text_plasat_altundeva(bloc: usize, limba: texte::Limba) -> String {
    format!(
        "{} {} {}",
        limba.alege("Blocul", "Block"),
        bloc + 1,
        limba.alege(
            "e pus in alt loc decat cel sugerat; de aici golurile hasurate din Before. Ctrl+Z il ia inapoi.",
            "was placed somewhere else than suggested; hence the hatched gaps in Before. Ctrl+Z takes it back."
        )
    )
}

/// Randurile colorate pentru campul de editare.
pub fn linii_editare_ui(text: &str) -> ModelRc<LinieUi> {
    ModelRc::new(VecModel::from(
        model_editor::linii_sintaxa(text)
            .iter()
            .map(|l| {
                let mut caractere = 0;
                let mut taburi = 0;
                let bucati: Vec<BucataEditareUi> = l
                    .iter()
                    .map(|b| {
                        let ui = BucataEditareUi {
                            text: SharedString::from(b.text.as_str()),
                            sintaxa: cod_sintaxa(b.sintaxa),
                            caractere,
                            taburi,
                        };
                        for c in b.text.chars() {
                            if c == '\t' {
                                taburi += 1;
                            } else {
                                caractere += 1;
                            }
                        }
                        ui
                    })
                    .collect();
                LinieUi {
                    bucati: ModelRc::new(VecModel::from(bucati)),
                }
            })
            .collect::<Vec<_>>(),
    ))
}

/// Leaga harta: deschiderea, reasezarea la redimensionare si bula de sub
/// mouse. Nu tin de starea aplicatiei, deci se leaga aici, o data, dupa
/// crearea ferestrei. Clicul pe patrat schimba selectia, deci e al `app`.
pub fn leaga_harta(ui: &FereastraLista) {
    let slab = ui.as_weak();
    ui.on_deschide_harta(move || {
        let Some(ui) = slab.upgrade() else { return };
        ui.set_bula("".into());
        incarca_harta(&ui, selectat_in_fereastra(&ui));
        ui.set_arata_harta(true);
    });
    let slab = ui.as_weak();
    ui.on_harta_redimensionata(move || {
        let Some(ui) = slab.upgrade() else { return };
        incarca_harta(&ui, selectat_in_fereastra(&ui));
    });
    let slab = ui.as_weak();
    // vine din `changed mouse-x` / `mouse-y` in `lista.slint`, nu din `moved`:
    // acela vine doar cu butonul apasat, si bula nu aparea la simpla trecere
    ui.on_peste_harta(move |grup, x, y| {
        use slint::Model;
        let Some(ui) = slab.upgrade() else { return };
        let gasit = usize::try_from(grup).ok().and_then(|gi| {
            let g = ui.get_harta().row_data(gi)?;
            let col = u32::try_from(g.coloane).ok()?;
            let k = harta::indice_la(scara_hartii(&ui)?, col, x, y)?;
            let rand = ui
                .get_randuri()
                .row_data(usize::try_from(g.randuri.row_data(k)?).ok()?)?;
            Some((g, col, k, rand))
        });
        let (Some((g, col, k, r)), Some(scara)) = (gasit, scara_hartii(&ui)) else {
            ui.set_bula("".into());
            return;
        };
        // coltul patratului, in coordonatele hartii; bula se aseaza in Slint,
        // care ii stie latimea
        let (cx, cy) = harta::coltul_in_grila(scara, col, k);
        ui.set_bula(format!("{}.{}", r.schema, r.nume).into());
        ui.set_bula_stare(r.stare);
        ui.set_hover_x(g.x + cx as f32);
        ui.set_hover_y(g.y + harta::CAP + cy as f32);
    });
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Redesign-ul A: cu o singura baza deschisa, arborele incepe cu
    /// dosarele; cu doua baze, sau cu baza inchisa, nodul ramane.
    #[test]
    fn nodul_bazei_unice_dispare_doar_cand_e_deschisa_si_singura() {
        use model_arbore::{Fel, Nod};
        let nod = |nivel: u8, fel: Fel, deschis: bool| Nod {
            nivel,
            fel,
            cheie: format!("{nivel}{fel:?}"),
            eticheta: String::new(),
            numar: 0,
            deschis,
            pozitie: None,
        };
        let una = vec![
            nod(0, Fel::Baza, true),
            nod(1, Fel::Dosar, true),
            nod(2, Fel::Obiect, false),
        ];
        let r = fara_baza_unica(una);
        assert_eq!(
            r.iter().map(|n| (n.nivel, n.fel)).collect::<Vec<_>>(),
            [(0, Fel::Dosar), (1, Fel::Obiect)]
        );
        let inchisa = vec![nod(0, Fel::Baza, false)];
        assert_eq!(fara_baza_unica(inchisa.clone()), inchisa);
        let doua = vec![
            nod(0, Fel::Baza, true),
            nod(1, Fel::Dosar, true),
            nod(0, Fel::Baza, true),
        ];
        assert_eq!(fara_baza_unica(doua.clone()), doua);
    }
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::{ComponentHandle, Model};
    use std::rc::Rc;

    struct Platforma(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for Platforma {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    /// O fereastra fara ecran, pentru teste. Platforma Slint se tine pe fir
    /// (`thread_local`), iar `cargo test` da fiecarui test firul lui, deci
    /// nu e nevoie de lacat: a doua chemare pe acelasi fir doar esueaza, si
    /// atunci fereastra existenta e buna.
    ///
    /// Porneste la 0x0, cu aranjarea degenerata: un test cu mouse-ul cheama
    /// intai `window().set_size(...)`, altfel clicurile nu gasesc nimic.
    fn fereastra() -> EditorDiferente {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = EditorDiferente::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        ui
    }

    /// 15 B: marginea dintre coloana listei si editor se trage cu mouse-ul,
    /// in limite, si latimea trasa se tine minte.
    #[test]
    fn marginea_coloanei_de_lista_se_trage_cu_mouse_ul() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.show().expect("fereastra se arata");
        let trage = |de_la: f32, la: f32| {
            let (a, b) = (
                LogicalPosition::new(de_la, 450.0),
                LogicalPosition::new(la, 450.0),
            );
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position: a });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position: a,
                button: PointerEventButton::Left,
            });
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position: b });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position: b,
                button: PointerEventButton::Left,
            });
        };
        // 320 px implicit: arborele are nevoie de loc pentru nume (etapa 19)
        assert_eq!(ui.get_latime_lista(), 320.0);
        trage(320.0, 340.0);
        assert_eq!(ui.get_latime_lista(), 340.0, "marginea a urmat mouse-ul");
        assert_eq!(ui.get_latime_lista_aleasa(), 340.0, "si se tine minte");
        trage(340.0, 0.0);
        assert_eq!(ui.get_latime_lista(), 200.0, "nu se strange sub 200 px");
        trage(200.0, 1400.0);
        assert_eq!(ui.get_latime_lista(), 520.0, "cel mult 520 px (etapa 19)");
        let _ = ui.hide();
    }

    /// Etapa 16: fixatele intai, previzualizarea la urma; numele scurt,
    /// taiat pe mijloc; codul care se intoarce in Rust la clic.
    #[test]
    fn taburile_se_deseneaza_din_model() {
        use model_taburi::Taburi;
        let mut t = Taburi::noi();
        let k = |n: &str| ("Client1".to_string(), format!("dbo.{n}"));
        t.deschide(k("uspFoarteFoarteFoarteLungCaNumeDeProcedura"));
        t.fixeaza(k("a"), |_| false).unwrap();
        t.deschide(k("p"));
        let v = taburi_ui(&t, |c| c.1 == "dbo.a");
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].cod, v[0].nume.as_str(), v[0].editat), (0, "a", true));
        assert!(v[1].previzualizare && v[1].activ && v[1].cod == -1);
        assert_eq!(v[1].complet, "Client1 / dbo.p");
        let ui = fereastra();
        incarca_taburi(&ui, &t, |_| false);
        assert_eq!(ui.get_taburi().row_count(), 2);
        // un nume lung se taie pe mijloc, la 22 de caractere
        let mut t = Taburi::noi();
        t.deschide(k("uspFoarteFoarteFoarteLungCaNumeDeProcedura"));
        let v = taburi_ui(&t, |_| false);
        assert_eq!(v[0].nume.chars().count(), 22);
        assert!(v[0].nume.ends_with("umeDeProcedura"), "{}", v[0].nume);
    }

    /// Etapa 16: butoanele din capul coloanei (pin, muta, banda) se apasa cu
    /// mouse-ul; fiecare schimba starea si o anunta pentru sesiune.
    #[test]
    fn butoanele_coloanei_se_apasa_cu_mouse_ul() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::Cell;
        use std::rc::Rc;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.show().expect("fereastra se arata");
        let schimbari = Rc::new(Cell::new(0));
        let s = schimbari.clone();
        ui.on_coloana_schimbata(move || s.set(s.get() + 1));
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // capul coloanei: Esc la dreapta, inaintea lui «, ⇄, pinul (24 px
        // fiecare, cu 4 px intre ele); se cauta pinul de la stanga spre Esc
        let x_pin = (100..300)
            .step_by(2)
            .map(|x| x as f32)
            .find(|&x| {
                // capul coloanei sta sus, la nivelul antetului (52 px,
                // redesign-ul A)
                clic(x, 26.0);
                let gasit = !ui.get_lista_fixata();
                if gasit {
                    ui.set_lista_fixata(true);
                }
                gasit
            })
            .expect("pinul raspunde la clic");
        assert!(schimbari.get() >= 1, "pinul anunta schimbarea");
        clic(x_pin + 28.0, 26.0);
        assert!(ui.get_lista_dreapta(), "⇄ muta coloana pe dreapta");
        ui.set_lista_dreapta(false);
        clic(x_pin + 56.0, 26.0);
        assert!(ui.get_lista_banda(), "« o strange ca banda");
        let _ = ui.hide();
    }

    /// Intrarea nu are decat o tasta: oricare o sare. Sub Xvfb, tastele
    /// trimise cu XTest nu ajung in aplicatie (capcana din `STARE.md`), deci
    /// singurul loc in care se pot proba e aici.
    #[test]
    fn orice_tasta_sare_intrarea() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraIntrare::new().expect("intrarea de test");
        aplica_tema(&ui, Mod::Intunecat);
        aplica_limba(&ui, texte::Limba::default());
        ui.show().expect("intrarea se arata");
        ui.invoke_intra();

        let sarituri = Rc::new(std::cell::Cell::new(0));
        {
            let s = sarituri.clone();
            ui.on_sari(move || s.set(s.get() + 1));
        }
        for tasta in [
            SharedString::from("3"),
            SharedString::from("x"),
            SharedString::from(slint::platform::Key::Return),
            SharedString::from(slint::platform::Key::Escape),
        ] {
            apasa(&ui, &tasta);
        }
        assert_eq!(sarituri.get(), 4, "fiecare tasta sare intrarea");
        let _ = ui.hide();
    }

    /// Esc pe ecranul „in curand" se intoarce in meniu: altfel ramai blocat
    /// pe un ecran care nu face nimic.
    #[test]
    fn esc_din_curand_se_intoarce() {
        use std::cell::Cell;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraCurand::new().expect("ecranul de test");
        aplica_tema(&ui, Mod::Intunecat);
        aplica_limba(&ui, texte::Limba::default());
        ui.show().expect("ecranul se arata");
        ui.invoke_intra();
        let inapoi = Rc::new(Cell::new(0));
        {
            let i = inapoi.clone();
            ui.on_inapoi(move || i.set(i.get() + 1));
        }
        apasa(&ui, &SharedString::from(slint::platform::Key::Escape));
        assert_eq!(inapoi.get(), 1);
        let _ = ui.hide();
    }

    /// Meniul nu asculta de comutatorul de tema: pe cer, paleta luminoasa ar
    /// fi text alb pe alb (JURNAL.md, 2026-11-28).
    #[test]
    fn ecranele_spatiale_arata_la_fel_in_ambele_teme() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraIntrare::new().expect("meniul de test");
        let sp = || {
            let g = slint::ComponentHandle::global::<Spatiu>(ui.aplicatie());
            (g.get_text(), g.get_rand(), g.get_accent(), g.get_linie())
        };
        aplica_tema(&ui, Mod::Intunecat);
        let intunecat = sp();
        aplica_tema(&ui, Mod::Luminos);
        assert_eq!(intunecat, sp(), "paleta spatiala s-a schimbat cu tema");
        // si chiar e cea intunecata, nu una oarecare
        let t = slint::ComponentHandle::global::<Tema>(ui.aplicatie());
        assert_ne!(
            t.get_fundal(),
            sp().1,
            "in modul luminos, fundalul temei si cel al meniului nu pot fi acelasi"
        );
        let _ = ui.hide();
    }

    /// Apasa o tasta in fereastra, ca un utilizator (apasat si eliberat).
    /// Tastele se probeaza asa, nu cu capturi: sub Xvfb, tastele trimise cu
    /// XTest nu ajung in aplicatie (clicurile si mutarile de mouse, da).
    fn apasa<T: AreAplicatie>(ui: &T, tasta: &str) {
        use slint::platform::WindowEvent;
        let t: SharedString = tasta.into();
        ui.aplicatie()
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        ui.aplicatie()
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: t });
    }

    /// O tasta cu Ctrl tinut apasat.
    fn cu_ctrl<T: AreAplicatie>(ui: &T, t: &str) {
        use slint::platform::{Key, WindowEvent};
        ui.aplicatie()
            .window()
            .dispatch_event(WindowEvent::KeyPressed {
                text: Key::Control.into(),
            });
        apasa(ui, t);
        ui.aplicatie()
            .window()
            .dispatch_event(WindowEvent::KeyReleased {
                text: Key::Control.into(),
            });
    }

    /// Redesign-ul A: Ctrl P arata coloana (si din banda) si pune cursorul in
    /// cautare; diferenta anterioara a trecut pe Ctrl Shift N.
    #[test]
    fn ctrl_p_cauta_obiectul_si_ctrl_shift_n_merge_inapoi() {
        use slint::platform::{Key, WindowEvent};
        use std::cell::RefCell;
        use std::rc::Rc;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.show().expect("fereastra se arata");
        ui.set_lista_banda(true);
        let cautat: Rc<RefCell<String>> = Rc::default();
        let c = cautat.clone();
        ui.on_cauta(move |t| *c.borrow_mut() = t.to_string());
        cu_ctrl(&ui, "p");
        assert!(!ui.get_lista_banda(), "Ctrl P scoate coloana din banda");
        ui.window().request_redraw();
        apasa(&ui, "x");
        assert_eq!(*cautat.borrow(), "x", "dupa Ctrl P se scrie in cautare");

        ui.set_start_diferente(ModelRc::new(VecModel::from(vec![0, 5, 10])));
        ui.set_total_diferente(3);
        ui.set_diferenta_curenta(2);
        ui.invoke_focus_taste();
        let w = ui.window();
        w.dispatch_event(WindowEvent::KeyPressed {
            text: Key::Shift.into(),
        });
        cu_ctrl(&ui, "N");
        w.dispatch_event(WindowEvent::KeyReleased {
            text: Key::Shift.into(),
        });
        assert_eq!(ui.get_diferenta_curenta(), 1, "Ctrl Shift N: inapoi");
        cu_ctrl(&ui, "n");
        assert_eq!(ui.get_diferenta_curenta(), 2, "Ctrl N: inainte");
    }

    /// `double-clicked` din Slint nu ajunge pe Windows: dublul clic se
    /// numara in Rust (`dublu_clic`), din clicurile simple. Pus intr-un
    /// `.slint`, merge pe Linux si nu face nimic pe Windows.
    #[test]
    fn niciun_slint_nu_foloseste_double_clicked() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
        let mut gasite = Vec::new();
        for intrare in std::fs::read_dir(&dir).expect("ui/ exista") {
            let cale = intrare.expect("intrare in ui/").path();
            if cale.extension().is_some_and(|e| e == "slint") {
                let text = std::fs::read_to_string(&cale).expect("se citeste");
                for (i, linie) in text.lines().enumerate() {
                    let cod = linie.split("//").next().unwrap_or("");
                    if cod.contains("double-clicked") {
                        gasite.push(format!("{}:{}", cale.display(), i + 1));
                    }
                }
            }
        }
        assert!(gasite.is_empty(), "double-clicked in: {gasite:?}");
    }

    /// Tastele editorului ajung la callback-urile lor: aceleasi pe care le
    /// cheama butoanele. Un buton sau o tasta fara efect e exact ce a trecut
    /// neobservat prin etapele 8-11.
    ///
    /// Poarta verifica doar ca fiecare `callback` al unei ferestre are `on_...`
    /// in Rust; un callback intern al unei componente il prinde doar testul asta.
    #[test]
    fn tastele_editorului_cheama_actiunile() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let ui = fereastra();
        ui.show().expect("fereastra se arata");
        let apeluri: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        macro_rules! inregistreaza {
            ($($on:ident => $nume:literal),* $(,)?) => {
                $( let a = apeluri.clone(); ui.$on(move || a.borrow_mut().push($nume)); )*
            };
        }
        inregistreaza!(
            on_comuta_omis => "omite",
            on_resincronizeaza => "resincronizeaza",
            on_ghidat_porneste => "ghidat",
            on_ghidat_opreste => "opreste",
            on_ghidat_aplica => "aplica",
            on_ghidat_sari => "sari",
            on_anuleaza => "anuleaza",
            on_editeaza_textul_final => "editeaza",
            on_inapoi_lista => "lista",
            on_obiect_urmator => "j",
            on_obiect_anterior => "k",
            on_ascunde_lista => "ctrl+b",
            on_inchide_tab_activ => "ctrl+w",
            on_fixeaza_previzualizarea => "fixeaza-prev",
        );
        // taburile: clic, X, dublu clic pe un rand din coloana (etapa 16)
        let a = apeluri.clone();
        ui.on_activeaza_tab(move |c| {
            a.borrow_mut()
                .push(if c == -1 { "tab-prev" } else { "tab?" })
        });
        let a = apeluri.clone();
        ui.on_inchide_tab(move |c| a.borrow_mut().push(if c == 2 { "x-tab2" } else { "x?" }));
        let a = apeluri.clone();
        ui.on_fixeaza_randul(move |i| {
            a.borrow_mut()
                .push(if i == 1 { "fixeaza-rand1" } else { "f?" })
        });
        let a = apeluri.clone();
        ui.on_clic_explorer(move |i| {
            a.borrow_mut()
                .push(if i == 4 { "clic-explorer4" } else { "c?" })
        });
        ui.invoke_activeaza_tab(-1);
        ui.invoke_inchide_tab(2);
        ui.invoke_fixeaza_randul(1);
        ui.invoke_fixeaza_previzualizarea();
        ui.invoke_clic_explorer(4);
        assert_eq!(
            *apeluri.borrow(),
            [
                "tab-prev",
                "x-tab2",
                "fixeaza-rand1",
                "fixeaza-prev",
                "clic-explorer4"
            ]
        );
        apeluri.borrow_mut().clear();
        // butoanele noi din insula de jos: unirea cursorului si tragerea
        // unui bloc peste panoul din dreapta
        let a = apeluri.clone();
        ui.on_comuta_unirea_cursorului(move |cu| {
            a.borrow_mut().push(if cu { "uneste" } else { "desparte" })
        });
        let a = apeluri.clone();
        ui.on_aplica_diferenta(move |_| a.borrow_mut().push("aplica-bloc"));
        // coloana din stanga: un clic pe un rand schimba obiectul pe loc
        let a = apeluri.clone();
        ui.on_alege_randul(move |i| a.borrow_mut().push(if i == 3 { "rand3" } else { "rand?" }));
        ui.invoke_alege_randul(3);
        ui.invoke_resincronizeaza();
        ui.invoke_comuta_unirea_cursorului(true);
        ui.invoke_comuta_unirea_cursorului(false);
        ui.invoke_aplica_diferenta(0);
        assert_eq!(
            *apeluri.borrow(),
            [
                "rand3",
                "resincronizeaza",
                "uneste",
                "desparte",
                "aplica-bloc"
            ],
            "butoanele noi din editor au actiune"
        );
        apeluri.borrow_mut().clear();

        // o litera singura nu mai face nimic (se scrie in cautare); cu Ctrl, da
        apasa(&ui, "o");
        apasa(&ui, "g");
        apasa(&ui, "j");
        assert!(
            apeluri.borrow().is_empty(),
            "litere fara Ctrl: {:?}",
            apeluri.borrow()
        );
        cu_ctrl(&ui, "o");
        cu_ctrl(&ui, "g");
        cu_ctrl(&ui, "e");
        assert!(ui.get_editeaza_mod(), "Ctrl+E deschide editarea de mana");
        ui.set_editeaza_mod(false);
        ui.invoke_focus_taste();
        // Ctrl+Z: Control tinut apasat, apoi z
        use slint::platform::{Key, WindowEvent};
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        apasa(&ui, "z");
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
        // Ctrl+J / K / B si Ctrl+W (etapa 16; Ctrl de la 2026-11-20)
        cu_ctrl(&ui, "j");
        cu_ctrl(&ui, "k");
        cu_ctrl(&ui, "b");
        cu_ctrl(&ui, "w");
        // in modul ghidat, Enter aplica si Esc sare (nu te intoarce in lista)
        ui.set_ghidat(true);
        apasa(&ui, &SharedString::from(Key::Return));
        apasa(&ui, &SharedString::from(Key::Escape));
        // la final, Enter inchide
        ui.set_ghidat_terminat(true);
        apasa(&ui, &SharedString::from(Key::Return));
        // in afara modului ghidat, Esc e lista
        ui.set_ghidat(false);
        apasa(&ui, &SharedString::from(Key::Escape));
        assert_eq!(
            *apeluri.borrow(),
            [
                "omite", "ghidat", "editeaza", "anuleaza", "j", "k", "ctrl+b", "ctrl+w", "aplica",
                "sari", "opreste", "lista"
            ]
        );
    }

    /// Capetele de coloana, filtrul pe stare, intervalul de similaritate si
    /// Export CSV cheama fiecare actiunea lui. Un buton desenat si nelegat
    /// arata perfect in captura — asa au trecut etapele 8-11 cu 7 butoane
    /// moarte.
    #[test]
    fn butoanele_listei_cheama_actiunile() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraLista::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        let apeluri: Rc<RefCell<Vec<String>>> = Rc::default();
        let a = apeluri.clone();
        ui.on_sorteaza_coloana(move |c| a.borrow_mut().push(format!("sort{c}")));
        let a = apeluri.clone();
        ui.on_alege_starea(move |i| a.borrow_mut().push(format!("stare{i}")));
        let a = apeluri.clone();
        ui.on_schimba_scorul(move |min, max| a.borrow_mut().push(format!("scor{min}-{max}")));
        let a = apeluri.clone();
        ui.on_exporta_csv(move || a.borrow_mut().push("csv".into()));
        let a = apeluri.clone();
        ui.on_cauta(move |t| a.borrow_mut().push(format!("cauta{t}")));
        let a = apeluri.clone();
        ui.on_pune_vizibilele_in_plan(move |cu| a.borrow_mut().push(format!("plan{cu}")));

        let a = apeluri.clone();
        ui.on_alege_impactul(move |i| a.borrow_mut().push(format!("impact{i}")));
        ui.invoke_alege_impactul(0);
        ui.invoke_sorteaza_coloana(cod_ordine(model_lista::Ordine::Scor));
        ui.invoke_alege_starea(2);
        ui.invoke_schimba_scorul("40".into(), "90".into());
        ui.invoke_exporta_csv();
        ui.invoke_pune_vizibilele_in_plan(true);
        let a = apeluri.clone();
        ui.on_cere_deconectarea(move || a.borrow_mut().push("cere".into()));
        let a = apeluri.clone();
        ui.on_deconecteaza(move || a.borrow_mut().push("deconecteaza".into()));
        let a = apeluri.clone();
        ui.on_renunta_la_deconectare(move || a.borrow_mut().push("ramai".into()));
        let a = apeluri.clone();
        ui.on_alege_baza(move |i| a.borrow_mut().push(format!("baza{i}")));
        ui.invoke_cere_deconectarea();
        ui.invoke_deconecteaza();
        ui.invoke_renunta_la_deconectare();
        ui.invoke_alege_baza(1);
        assert_eq!(
            *apeluri.borrow(),
            [
                "impact0",
                "sort3",
                "stare2",
                "scor40-90",
                "csv",
                "plantrue",
                "cere",
                "deconecteaza",
                "ramai",
                "baza1"
            ],
            "fiecare element nou din bara de filtre are actiune"
        );

        // Ctrl+F duce cursorul in cautare: proba e ca ce tastezi dupa aia
        // ajunge acolo, nu ca scurtatura „a fost apasata"
        ui.show().expect("fereastra se arata");
        use slint::platform::{Key, WindowEvent};
        let tasta = |t: SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        tasta("f".into());
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
        tasta("p".into());
        assert_eq!(ui.get_cautare(), "p", "textul merge in campul de cautare");
        assert!(
            apeluri.borrow().iter().any(|a| a == "cautap"),
            "si anunta modelul: {:?}",
            apeluri.borrow()
        );
    }

    /// Un dialog deschis e modal si la tastatura: Enter si Ctrl+I nu lucreaza
    /// pe sub „Te deconectezi?" sau pe sub Ajutor (auditul 2026-11-23).
    #[test]
    fn tastele_listei_nu_trec_pe_sub_dialoguri() {
        use slint::platform::{Key, WindowEvent};
        use std::cell::Cell;
        use std::rc::Rc;
        let ui = fereastra_lista();
        incarca_lista(&ui, &antet_lista(), &lista_de_proba());
        let deschideri = Rc::new(Cell::new(0));
        let d = deschideri.clone();
        ui.on_deschide_obiectul(move || d.set(d.get() + 1));
        let renuntari = Rc::new(Cell::new(0));
        let r = renuntari.clone();
        ui.on_renunta_la_deconectare(move || r.set(r.get() + 1));
        ui.show().expect("fereastra se arata");
        let tasta = |t: slint::SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        ui.set_intreaba_deconectarea(true);
        tasta(Key::Return.into());
        assert_eq!(deschideri.get(), 0, "Enter sub dialogul de deconectare");
        tasta(Key::Escape.into());
        assert_eq!(renuntari.get(), 1);
        ui.set_intreaba_deconectarea(false);
        ui.set_arata_ajutorul(true);
        tasta(Key::Return.into());
        assert_eq!(deschideri.get(), 0, "Enter sub ajutor");
        tasta(Key::Escape.into());
        assert!(!ui.get_arata_ajutorul());
        tasta(Key::Return.into());
        assert_eq!(deschideri.get(), 1, "fara dialog, Enter deschide");
    }

    /// Ajutorul vorbeste ca restul ferestrei: Before / After, nu „martor" /
    /// „modificata" (fereastra.md), nu descrie butoane care nu mai exista si
    /// are tastele ecranului Deploy (K-UI-12, auditul Kamikaze 2026-12-14).
    #[test]
    fn ajutorul_foloseste_before_after_si_are_tastele_deploy() {
        for (l, text) in [
            (texte::Limba::Romana, AJUTOR),
            (texte::Limba::Engleza, AJUTOR_EN),
        ] {
            let mic = text.to_lowercase();
            for interzis in [
                "martor",
                "modificat",
                "witness",
                "modified database",
                "testeaza conexiunea",
                "test connection",
            ] {
                assert!(
                    !mic.contains(interzis),
                    "{l:?}: ajutorul spune „{interzis}\""
                );
            }
            assert!(text.contains("Before") && text.contains("After"), "{l:?}");
            let deploy = text.split("DEPLOY").nth(1).expect("sectiunea Deploy");
            for tasta in ["Esc", "Space", "Ctrl+F"] {
                assert!(deploy.contains(tasta), "{l:?}: lipseste {tasta} la Deploy");
            }
        }
        assert_eq!(
            AJUTOR.lines().count(),
            AJUTOR_EN.lines().count(),
            "aceleasi randuri in ambele limbi"
        );
    }

    /// „Despre" si „Configurare" sunt la fel de modale ca Ajutorul: Enter,
    /// Ctrl+I, Ctrl+R si Ctrl+O nu lucreaza pe obiectul de sub ele (K-UI-2,
    /// auditul Kamikaze 2026-12-14).
    #[test]
    fn tastele_listei_nu_trec_pe_sub_despre_si_configurare() {
        use slint::platform::{Key, WindowEvent};
        use std::cell::RefCell;
        use std::rc::Rc;
        let ui = fereastra_lista();
        incarca_lista(&ui, &antet_lista(), &lista_de_proba());
        let apeluri = Rc::new(RefCell::new(Vec::<&str>::new()));
        let a = apeluri.clone();
        ui.on_deschide_obiectul(move || a.borrow_mut().push("deschide"));
        let a = apeluri.clone();
        ui.on_adauga_in_plan(move || a.borrow_mut().push("plan"));
        let a = apeluri.clone();
        ui.on_comuta_revizuit(move |_| a.borrow_mut().push("revizuit"));
        let a = apeluri.clone();
        ui.on_comuta_omis(move || a.borrow_mut().push("omis"));
        ui.show().expect("fereastra se arata");
        let tasta = |t: slint::SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        let cu_ctrl = |t: &str| {
            ui.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::Control.into(),
            });
            tasta(t.into());
            ui.window().dispatch_event(WindowEvent::KeyReleased {
                text: Key::Control.into(),
            });
        };
        for (nume, deschide) in [
            ("despre", &(|| ui.set_arata_despre(true)) as &dyn Fn()),
            ("setari", &(|| ui.set_arata_setarile(true)) as &dyn Fn()),
        ] {
            deschide();
            tasta(Key::Return.into());
            cu_ctrl("i");
            cu_ctrl("r");
            cu_ctrl("o");
            assert!(
                apeluri.borrow().is_empty(),
                "sub {nume}: {:?}",
                apeluri.borrow()
            );
            tasta(Key::Escape.into());
            assert!(
                !ui.get_arata_despre() && !ui.get_arata_setarile(),
                "Esc inchide {nume}"
            );
        }
        tasta(Key::Return.into());
        assert_eq!(
            *apeluri.borrow(),
            ["deschide"],
            "fara dialog, Enter deschide"
        );
    }

    /// Clicul pe rand, dublu clicul, X-ul, Esc, `o` si nota ajung la
    /// C-1 din auditul 2026-11-23: coloana „Obiect" e continutul listei, si
    /// disparea. Latimile fixe insumau 968 px, iar numele lua ce ramanea: la
    /// 1024x768 ii ramaneau ~56 px (patru randuri scriau identic `dbo.u…`),
    /// iar cu panoul de detalii deschis ajungea la 0 px, fara nici cap de
    /// coloana. Testul se uita la latimea chiar calculata, la rezolutiile
    /// cerute de `STARE.md`, cu panoul inchis si deschis.
    ///
    /// Daca pica dupa ce ai adaugat o coloana: nu creste pragul, ci pune-o in
    /// cascada de ascundere din `lista.slint`.
    #[test]
    fn numele_obiectului_are_loc_la_toate_rezolutiile() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = FereastraLista::new().expect("fereastra de test");
        ui.show().expect("fereastra se arata");
        for (latime, inaltime) in [(1024u32, 768u32), (1366, 768), (1440, 900)] {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            for deschise in [false, true] {
                ui.set_detalii_deschise(deschise);
                // o desenare, ca aranjarea sa se faca: fara ea latimile sunt 0
                w.request_redraw();
                let mut buf = vec![
                    slint::platform::software_renderer::PremultipliedRgbaColor::default();
                    (latime * inaltime) as usize
                ];
                w.draw_if_needed(|rd| {
                    rd.render(&mut buf, latime as usize);
                });
                let nume = ui.get_latime_nume();
                assert!(
                    nume >= 190.0,
                    "{latime}x{inaltime}, panou {}: coloana „Obiect\" are {nume} px",
                    if deschise { "deschis" } else { "inchis" }
                );
            }
        }
    }

    /// Numele se taie pe mijloc in Rust pe latimea calculata a coloanei; daca
    /// celula reala e mai ingusta, Slint il mai taie o data la capat si se
    /// pierde exact sufixul care deosebea obiectele (`..._obj00050` ->
    /// `..._obj00...`). Latimea calculata a tabelului trebuie sa fie cea din
    /// layout, cu panoul de detalii inchis si deschis (K-UI-5, auditul
    /// Kamikaze 2026-12-14: lipseau marginea zonei si manerul panoului).
    #[test]
    fn numele_taiat_in_rust_incape_in_celula() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = FereastraLista::new().expect("fereastra de test");
        let o = |i: usize| model_lista::Obiect {
            nume: format!("Procedura_Foarte_Lunga_Care_Nu_Se_Termina_Niciodata_obj{i:05}"),
            ..lista_de_proba().obiecte()[0].clone()
        };
        let lista = model_lista::Lista::noua((0..300).map(o).collect());
        incarca_lista(&ui, &antet_lista(), &lista);
        ui.show().expect("fereastra se arata");
        for (latime, inaltime) in [(900u32, 560u32), (1024, 768), (1366, 768), (1920, 1080)] {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            for deschise in [false, true] {
                ui.set_detalii_deschise(deschise);
                w.request_redraw();
                let mut buf = vec![
                    slint::platform::software_renderer::PremultipliedRgbaColor::default();
                    (latime * inaltime) as usize
                ];
                w.draw_if_needed(|rd| {
                    rd.render(&mut buf, latime as usize);
                });
                let (reala, calculata) =
                    (ui.get_latime_tabel_reala(), ui.get_latime_tabel_calculata());
                assert!(
                    (reala - calculata).abs() < 0.5,
                    "{latime}x{inaltime}, panou {}: tabelul are {reala} px, numele se taie pe {calculata}",
                    if deschise { "deschis" } else { "inchis" }
                );
            }
        }
    }

    /// Pe un ecran mare panoul de detalii creste cu fereastra: la 4K ramanea
    /// la 460 px si previzualizarea codului se rupea la ~20 de caractere, cu
    /// tabelul de 3000 px alaturi (K-UI-13, auditul Kamikaze 2026-12-14). La
    /// 1440 ramane cum era; latimea trasa cu manerul castiga.
    #[test]
    fn panoul_de_detalii_creste_pe_ecran_mare() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = FereastraLista::new().expect("fereastra de test");
        incarca_lista(&ui, &antet_lista(), &lista_de_proba());
        ui.set_detalii_deschise(true);
        ui.show().expect("fereastra se arata");
        let coloane = |latime: u32, inaltime: u32| {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            w.request_redraw();
            let mut buf = vec![
                slint::platform::software_renderer::PremultipliedRgbaColor::default();
                (latime * inaltime) as usize
            ];
            w.draw_if_needed(|rd| {
                rd.render(&mut buf, latime as usize);
            });
            ui.get_previz_coloane()
        };
        let la_1440 = coloane(1188, 868);
        let la_4k = coloane(3588, 2130);
        assert!(la_4k >= 60, "la 4K previzualizarea are {la_4k} coloane");
        assert_eq!(coloane(1188, 868), la_1440);
        assert!(
            (22..=24).contains(&la_1440),
            "la 1440 ramane ~23: {la_1440}"
        );
    }

    /// Cu cinci tipuri, randul de unelte tot incape: tipurile trec intr-un
    /// meniu inaintea butoanelor de actiune, care au prioritate („Harta",
    /// „Recompara", „..." ieseau din fereastra la 1366 cu bara lata si la
    /// minimul ferestrei; K-UI-6, auditul Kamikaze 2026-12-14). Latimile sunt
    /// ale ecranului listei: fereastra fara bara laterala.
    #[test]
    fn randul_de_unelte_incape_cu_multe_tipuri() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = FereastraLista::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        let o = |i: usize, tip: &str| model_lista::Obiect {
            nume: format!("obiect_{i}"),
            tip: tip.into(),
            ..lista_de_proba().obiecte()[0].clone()
        };
        let obiecte: Vec<_> = ["P", "V", "FN", "TR", "IF", "TF"]
            .iter()
            .enumerate()
            .flat_map(|(k, t)| (0..120 * (k + 1)).map(move |i| o(k * 1000 + i, t)))
            .collect();
        let lista = model_lista::Lista::noua(obiecte);
        ui.show().expect("fereastra se arata");
        for limba in [texte::Limba::Romana, texte::Limba::Engleza] {
            aplica_limba(&ui, limba);
            incarca_lista(&ui, &antet_lista(), &lista);
            // 900 - 64, 1280 - 252, 1366 - 252, 1440 - 252, 1920 - 252
            for latime in [836u32, 1028, 1114, 1188, 1668] {
                ui.window().set_size(slint::PhysicalSize::new(latime, 700));
                w.request_redraw();
                let mut buf = vec![
                    slint::platform::software_renderer::PremultipliedRgbaColor::default();
                    (latime * 700) as usize
                ];
                w.draw_if_needed(|rd| {
                    rd.render(&mut buf, latime as usize);
                });
                let capat = ui.get_capat_antet();
                assert!(
                    capat > 0.0 && capat <= latime as f32 - 16.0 + 0.5,
                    "{limba:?} {latime}: „...\" se termina la {capat} px"
                );
                // la minimul ferestrei tipurile sunt in meniu; pe un ecran
                // lat, cipuri
                if latime == 836 {
                    assert!(!ui.get_cipuri_incap(), "{limba:?} {latime}: meniu");
                }
                if latime == 1668 {
                    assert!(ui.get_cipuri_incap(), "{limba:?} {latime}: cipuri");
                }
            }
        }
    }

    /// Antetul listei (redesign-ul A) incape la 1024, 1366 si 1440: „..."
    /// (ultimul de pe randul 2) se termina inainte de marginea ferestrei.
    /// Iar „Filtre" se apasa cu mouse-ul: deschide panoul, un clic in afara
    /// il inchide, Esc la fel.
    #[test]
    fn antetul_listei_incape_si_filtrele_se_deschid_cu_mouse_ul() {
        use slint::platform::{Key, PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = fereastra_lista();
        incarca_lista(&ui, &antet_lista(), &lista_de_proba());
        ui.show().expect("fereastra se arata");
        let deseneaza = |latime: u32, inaltime: u32| {
            w.request_redraw();
            let mut buf = vec![
                slint::platform::software_renderer::PremultipliedRgbaColor::default();
                (latime * inaltime) as usize
            ];
            w.draw_if_needed(|rd| {
                rd.render(&mut buf, latime as usize);
            });
        };
        for (latime, inaltime) in [(1024u32, 768u32), (1366, 768), (1440, 900)] {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            deseneaza(latime, inaltime);
            let capat = ui.get_capat_antet();
            assert!(
                capat > 0.0 && capat <= latime as f32,
                "{latime}x{inaltime}: antetul se termina la {capat} px"
            );
        }
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        assert_eq!(ui.get_filtre_active(), 0, "fara filtre la pornire");
        clic(ui.get_x_filtre() + 10.0, ui.get_y_filtre() + 10.0);
        assert!(ui.get_arata_filtre(), "clicul pe „Filtre\" deschide panoul");
        deseneaza(1440, 900);
        clic(20.0, 880.0);
        assert!(!ui.get_arata_filtre(), "clicul in afara il inchide");
        clic(ui.get_x_filtre() + 10.0, ui.get_y_filtre() + 10.0);
        assert!(ui.get_arata_filtre());
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Escape.into(),
        });
        assert!(!ui.get_arata_filtre(), "Esc il inchide");

        // un filtru activ se numara pe buton
        ui.set_impact_activ(1);
        ui.set_scor_min("40".into());
        assert_eq!(ui.get_filtre_active(), 2);
    }

    /// actiunile lor, prin mouse si tastatura adevarate (nu prin `invoke_`):
    /// un `TouchArea` acoperit de alt element ar trece de un test cu
    /// `invoke_`, nu si de asta.
    #[test]
    fn panoul_de_detalii_raspunde_la_mouse_si_tastatura() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraLista::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        let rand = |nume: &str| RandListaUi {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "procedura".into(),
            litera: "M".into(),
            ..Default::default()
        };
        ui.set_randuri(ModelRc::new(VecModel::from(vec![rand("pA"), rand("pB")])));
        ui.show().expect("fereastra se arata");
        let apeluri: Rc<RefCell<Vec<String>>> = Rc::default();
        let a = apeluri.clone();
        ui.on_clic_rand(move |i| a.borrow_mut().push(format!("clic{i}")));
        let a = apeluri.clone();
        ui.on_deschide_obiectul(move || a.borrow_mut().push("deschide".into()));
        let a = apeluri.clone();
        ui.on_comuta_omis(move || a.borrow_mut().push("omite".into()));
        let a = apeluri.clone();
        ui.on_nota_editata(move |b, id, t| a.borrow_mut().push(format!("nota {b}/{id}={t}")));

        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // unde e primul rand nu se scrie de mana (depinde de antet si de
        // bara de filtre): se cauta, cu clicuri pe coloana „Obiect"
        let y0 = (0..900)
            .step_by(4)
            .map(|y| y as f32)
            .find(|&y| {
                clic(300.0, y);
                let gasit = apeluri.borrow().last().is_some_and(|a| a == "clic0");
                apeluri.borrow_mut().clear();
                gasit
            })
            .expect("primul rand raspunde la clic");
        clic(300.0, y0 + 34.0);
        assert_eq!(*apeluri.borrow(), ["clic1"], "al doilea rand e al doilea");
        apeluri.borrow_mut().clear();

        // dublu clic: din Slint vin doar cele doua clicuri; deschiderea o
        // hotaraste Rust-ul (`dublu_clic`), fiindca `double-clicked` nu
        // ajungea pe Windows. Daca Slint ar deschide si el, s-ar deschide
        // de doua ori.
        std::thread::sleep(std::time::Duration::from_millis(600));
        clic(300.0, y0 + 2.0);
        clic(300.0, y0 + 2.0);
        assert_eq!(*apeluri.borrow(), ["clic0", "clic0"]);
        apeluri.borrow_mut().clear();

        // panoul e mereu deschis (Mihai, 2026-11-25): Esc nu mai cere
        // nimic, Ctrl+O omite
        ui.set_detalii_deschise(true);
        ui.set_nota_id("dbo.pA".into());
        let tasta = |t: SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        tasta(slint::platform::Key::Escape.into());
        cu_ctrl(&ui, "o");
        assert_eq!(*apeluri.borrow(), ["omite"]);
        apeluri.borrow_mut().clear();

        // randurile nu se editeaza din lista: un clic oriunde pe rand,
        // inclusiv pe „Revizuit" si „Deploy", doar il selecteaza
        let a = apeluri.clone();
        ui.on_comuta_revizuit(move |i| a.borrow_mut().push(format!("revizuit{i}")));
        let a = apeluri.clone();
        ui.on_adauga_in_plan(move || a.borrow_mut().push("plan".into()));
        let latime = ui
            .window()
            .size()
            .to_logical(ui.window().scale_factor())
            .width;
        let latime_tabel = latime - 3.0 - ui.get_latime_detalii();
        for x in (40..latime_tabel as i32 - 20).step_by(5) {
            std::thread::sleep(std::time::Duration::from_millis(1));
            clic(x as f32, y0 + 17.0);
        }
        let apeluri_rand = apeluri.borrow().clone();
        assert!(
            apeluri_rand.iter().all(|a| a == "clic0" || a == "deschide"),
            "doar selectie (si butonul Deschide): {apeluri_rand:?}"
        );
        assert!(apeluri_rand.iter().any(|a| a == "clic0"));
        apeluri.borrow_mut().clear();

        // nota: textul tastat ajunge cu obiectul lui
        ui.set_nota("".into());
        ui.set_nota_baza("B1".into());
        ui.set_nota_id("dbo.pB".into());
        let gasit_nota = (1000..1440).step_by(6).any(|x| {
            (y0 as i32..900).step_by(6).any(|y| {
                clic(x as f32, y as f32);
                tasta("z".into());
                let e = apeluri.borrow().iter().any(|a| a.starts_with("nota"));
                e
            })
        });
        assert!(gasit_nota, "campul de nota primeste text");
        assert!(
            apeluri.borrow().iter().any(|a| a == "nota B1/dbo.pB=z"),
            "{:?}",
            apeluri.borrow()
        );
    }

    #[test]
    fn mesajul_de_plasare_spune_blocul_si_revenirea() {
        let ro = text_plasat_altundeva(2, texte::Limba::Romana);
        assert!(ro.starts_with("Blocul 3 ") && ro.contains("Ctrl+Z"), "{ro}");
        let en = text_plasat_altundeva(0, texte::Limba::Engleza);
        assert!(en.starts_with("Block 1 ") && en.contains("Ctrl+Z"), "{en}");
    }

    /// Editorul porneste cu `Wrap lines` (Mihai, 2026-11-25), iar modelul
    /// randurilor chiar e rupt: nicio linie mai lata decat coloanele panoului.
    /// Etapa 33: bucatile alaturate de aceeasi culoare se unesc (desenarea
    /// e proportionala cu numarul lor); textul ramane acelasi.
    #[test]
    fn bucatile_de_aceeasi_culoare_se_unesc() {
        use model_editor::{Bucata, Sintaxa};
        let b = |t: &str, s: Sintaxa, ch: bool| Bucata {
            text: t.into(),
            sintaxa: s,
            schimbat: ch,
        };
        let v = vec![
            b("SELECT", Sintaxa::CuvantCheie, false),
            b(" ", Sintaxa::Text, false),
            b("a", Sintaxa::Text, false),
            b(",", Sintaxa::Text, false),
            b(" ", Sintaxa::Text, false),
            b("b", Sintaxa::Text, true),
            b(" ", Sintaxa::Text, false),
            b("FROM", Sintaxa::CuvantCheie, false),
        ];
        let u = bucati_unite(&v);
        let texte: Vec<&str> = u.iter().map(|x| x.text.as_str()).collect();
        assert_eq!(texte, ["SELECT ", "a, ", "b", " ", "FROM"]);
        assert_eq!(
            u.iter().map(|x| x.text.as_str()).collect::<String>(),
            v.iter().map(|x| x.text.as_str()).collect::<String>(),
            "acelasi text"
        );
        assert!(u[2].schimbat && !u[1].schimbat);
    }

    #[test]
    fn editorul_porneste_cu_wrap_pornit() {
        let ui = fereastra();
        assert!(ui.get_impacheteaza(), "wrap pornit implicit");
    }

    /// Etapa 33, C: un clic in editor (alt obiect selectat) nu reface
    /// coloana: acelasi model de randuri si de noduri, doar selectia se
    /// muta. O bifa reface doar randul ei; un filtru reface nodurile.
    #[test]
    fn coloana_se_reface_doar_unde_s_a_schimbat_ceva() {
        let ui = fereastra();
        aplica_limba(&ui, texte::Limba::default());
        let mut lista = lista_de_proba();
        let arbore = model_arbore::Arbore::default();
        lista.selecteaza(0);
        incarca_coloana_lista(&ui, &lista, &arbore);
        let randuri = ui.get_randuri_lista();
        let noduri = ui.get_noduri_lista();
        let rand1 = randuri.row_data(1).unwrap();
        // alt obiect selectat: nimic refacut
        lista.selecteaza(1);
        incarca_coloana_lista(&ui, &lista, &arbore);
        assert!(ui.get_noduri_lista() == noduri, "nodurile raman");
        assert!(ui.get_randuri_lista() == randuri, "randurile raman");
        let sel = ui.get_nod_selectat_lista();
        assert_eq!(
            ui.get_noduri_lista()
                .row_data(sel as usize)
                .unwrap()
                .pozitie,
            1
        );
        // bifa pe randul 1: doar el se schimba
        lista.comuta_revizuit(1);
        incarca_coloana_lista(&ui, &lista, &arbore);
        assert!(ui.get_randuri_lista() == randuri);
        assert_ne!(
            ui.get_randuri_lista().row_data(1).unwrap(),
            rand1,
            "randul bifat e nou"
        );
        assert!(ui.get_noduri_lista() == noduri, "bifa nu atinge nodurile");
        // un filtru schimba vizibilele: randuri si noduri noi
        lista.cauta("zzz-nimic");
        incarca_coloana_lista(&ui, &lista, &arbore);
        assert_eq!(ui.get_randuri_lista().row_count(), 0);
        assert!(ui.get_noduri_lista().row_count() <= 1);
    }

    /// Coloana din stanga arata aceleasi randuri ca lista intreaga: daca ar
    /// fi construita separat, cele doua ar putea spune altceva despre acelasi
    /// obiect.
    #[test]
    fn coloana_din_editor_arata_aceleasi_randuri_ca_lista() {
        let ui_lista = fereastra_lista();
        let ui_editor = fereastra();
        aplica_limba(&ui_lista, texte::Limba::default());
        aplica_limba(&ui_editor, texte::Limba::default());
        let mut lista = lista_de_proba();
        lista.selecteaza(1);
        incarca_lista(&ui_lista, &antet_lista(), &lista);
        incarca_coloana_lista(&ui_editor, &lista, &model_arbore::Arbore::default());

        // coloana e arborele (Object Explorer): dosar, obiecte (baza unica
        // nu mai are nod, redesign-ul A), iar `pozitie` duce la acelasi rand
        // ca in lista mare
        let noduri: Vec<NodUi> = ui_editor.get_noduri_lista().iter().collect();
        assert_eq!(noduri[0].fel, 1, "primul nod e dosarul");
        assert_eq!(noduri[1].fel, 2, "apoi obiectele");
        let obiecte: Vec<&NodUi> = noduri.iter().filter(|n| n.fel == 2).collect();
        assert_eq!(obiecte.len(), ui_lista.get_randuri().row_count());
        for n in obiecte {
            let a = ui_lista.get_randuri().row_data(n.pozitie as usize).unwrap();
            let b = ui_editor
                .get_randuri_lista()
                .row_data(n.pozitie as usize)
                .unwrap();
            assert_eq!(a.nume, b.nume);
            assert_eq!(a.baza, b.baza);
            assert_eq!(a.stare, b.stare);
            assert_eq!(a.scor_text, b.scor_text);
        }
        let sel = ui_editor.get_nod_selectat_lista();
        assert_eq!(
            noduri[sel as usize].pozitie, 1,
            "nodul selectat e randul selectat"
        );
        // contoarele benzii: doar ce difera
        assert_eq!(ui_editor.get_banda_text(), "M\n1\n\nS\n1");
        assert_eq!(ui_editor.get_selectat_lista(), 1, "acelasi rand selectat");
        assert_eq!(ui_editor.get_rezumat_lista(), ui_lista.get_rezumat_lista());
    }

    #[test]
    fn starea_editarii_ajunge_in_fereastra() {
        let ui = fereastra();
        let model = model_editor::construieste(
            "SELECT 1\n\nUPDATE t SET a = 1",
            "SELECT 1\n\nUPDATE t SET a = 2",
        );
        incarca_editor(
            &ui,
            &AntetEditor {
                id: "Prod/dbo.usp_Test",
                schema: "dbo",
                nume: "p",
                tip: "procedura",
                sursa_baza: "A",
                sursa_server: "",
                tinta_baza: "B",
                tinta_server: "",
                stare_obiecte: "",
                revizuit: false,
                in_plan: false,
                generatie: None,
            },
            &model,
        );
        incarca_editarea(
            &ui,
            &StareEditare {
                omis: true,
                editat: true,
                se_poate_anula: true,
                diferenta: 0,
                ghidat: Some((true, 0, 0, false)),
                text_sursa: "sursa",
                text_final: "final",
                salvat: "salvat la 14:52",
                probleme: &[],
            },
        );
        assert!(ui.get_omis() && ui.get_editat() && ui.get_se_poate_anula() && ui.get_ghidat());
        assert_eq!(ui.get_ghidat_titlu(), "Mod ghidat, diferenta 1 din 1");
        assert_eq!(ui.get_text_final(), "final");
        incarca_editarea(
            &ui,
            &StareEditare {
                omis: false,
                editat: false,
                se_poate_anula: false,
                diferenta: 0,
                ghidat: Some((true, 1, 0, true)),
                text_sursa: "",
                text_final: "",
                salvat: "",
                probleme: &[],
            },
        );
        assert!(ui.get_ghidat_terminat());
        assert!(
            ui.get_ghidat_titlu().contains("1 aplicate"),
            "{}",
            ui.get_ghidat_titlu()
        );
    }

    /// Niciun text nu e gol, in nicio limba. Un camp uitat ar ramane gol pe
    /// ecran — exact ce nu se vede intr-o captura.
    ///
    /// Ca ajunge si in Slint o garanteaza `aplica_limba`: destructureaza
    /// `Texte` fara `..`, deci un camp nou care nu e pus in globalul Slint nu
    /// compileaza.
    #[test]
    fn niciun_text_nu_e_gol_in_nicio_limba() {
        for l in texte::Limba::toate() {
            let t = texte::texte(l);
            macro_rules! verifica {
                ($($camp:ident $set:ident),* $(,)?) => {
                    $(
                        assert!(
                            !t.$camp.trim().is_empty(),
                            "textul `{}` e gol in limba {:?}",
                            stringify!($camp),
                            l
                        );
                    )*
                };
            }
            cu_textele!(verifica);
        }
    }

    /// Romana si engleza chiar difera: un tabel copiat de-a gata ar trece
    /// testul de mai sus fara sa traduca nimic.
    #[test]
    fn cele_doua_limbi_nu_sunt_acelasi_tabel() {
        let (ro, en) = (
            texte::texte(texte::Limba::Romana),
            texte::texte(texte::Limba::Engleza),
        );
        assert_eq!(ro.compara, "Compara");
        assert_eq!(en.compara, "Compare");
        assert_eq!(ro.martor, "Before");
        assert_eq!(en.martor, "Before");
        assert_ne!(ro.martor_explicatie, en.martor_explicatie);
        assert_ne!(ro.deconecteaza, en.deconecteaza);
    }

    #[test]
    fn aplica_tema_pune_fiecare_jeton_in_slint_in_ambele_moduri() {
        let ui = fereastra();
        let t = ui.global::<Tema>();
        for m in [Mod::Intunecat, Mod::Luminos] {
            aplica_tema(&ui, m);
            aplica_limba(&ui, texte::Limba::default());
            let p = m.paleta();
            assert_eq!(mod_curent(&ui), m);
            macro_rules! verifica {
                ($($camp:ident $set:ident $get:ident),* $(,)?) => {
                    $(
                        let c = t.$get();
                        let nume = stringify!($camp);
                        // un jeton uitat ramane complet transparent; umbrele
                        // si voalurile au transparenta lor, dar niciodata 0
                        assert!(c.alpha() > 0, "{m:?}: jetonul {nume} a ramas nepus (transparent)");
                        assert_eq!(c, culoare(p.$camp), "{m:?}: jetonul {nume}");
                    )*
                };
            }
            cu_jetoanele!(verifica);
            assert_eq!(t.get_font_ui(), jetoane::FONT_UI);
            assert_eq!(t.get_font_mono(), jetoane::FONT_MONO);
        }
    }

    #[test]
    fn tigla_hasurii_are_ambele_culori_si_se_imbina() {
        let (pas, px) = tigla_pixeli(&jetoane::LUMINOS);
        assert_eq!(px.len(), (pas * pas) as usize);
        let dunga = |c: jetoane::Culoare| Rgba8Pixel {
            r: ((c >> 16) & 0xff) as u8,
            g: ((c >> 8) & 0xff) as u8,
            b: (c & 0xff) as u8,
            a: 255,
        };
        let (a, b) = (
            dunga(jetoane::LUMINOS.hasura_a),
            dunga(jetoane::LUMINOS.hasura_b),
        );
        assert!(px.contains(&a) && px.contains(&b), "ambele culori");
        // cate un pixel de dunga pe fiecare rand si pe fiecare coloana: asta
        // face dunga continua cand tigla se repeta
        for y in 0..pas {
            let pe_rand = (0..pas).filter(|x| px[(y * pas + x) as usize] == b).count();
            assert_eq!(pe_rand, 1, "randul {y}");
        }
        for x in 0..pas {
            let pe_coloana = (0..pas).filter(|y| px[(y * pas + x) as usize] == b).count();
            assert_eq!(pe_coloana, 1, "coloana {x}");
        }
        assert_eq!(tigla_hasura(Mod::Luminos).size().width, pas);
        // hasura urmeaza modul: pe fond intunecat, dungile sunt intunecate
        let (_, inchis) = tigla_pixeli(&jetoane::INTUNECAT);
        assert!(
            !inchis.contains(&a),
            "tigla intunecata are culori din paleta luminoasa"
        );
    }

    fn antet_de_proba() -> AntetEditor<'static> {
        AntetEditor {
            id: "Prod/dbo.usp_Test",
            schema: "dbo",
            nume: "usp_Test",
            tip: "procedura",
            sursa_baza: "Dev",
            sursa_server: "srv-dev",
            tinta_baza: "Prod",
            tinta_server: "srv-prod",
            stare_obiecte: "obiectul 1 din 2 nerevizuite",
            revizuit: false,
            in_plan: false,
            generatie: None,
        }
    }

    fn model_de_proba() -> model_editor::ModelEditor {
        let a: Vec<String> = (1..=40).map(|i| format!("SELECT {i}")).collect();
        let mut b = a.clone();
        b[20] = "SELECT 999".to_string();
        model_editor::construieste(&a.join("\n\n"), &b.join("\n\n"))
    }

    /// Blocurile 4 si 5 din cazul machetelor cad pe acelasi rand-fantoma si
    /// sunt consecutive: de la etapa 23 sunt **o singura diferenta**, cu un
    /// singur loc aprins la tragere (randul-fantoma) si amandoua blocurile in
    /// grup.
    #[test]
    fn blocurile_consecutive_spre_acelasi_loc_sunt_o_diferenta() {
        let m = model_editor::construieste(
            &gmotion_core::pregateste_afisare(include_str!(
                "../../../cercetare/machete/editor-functii/martor.sql"
            )),
            &gmotion_core::pregateste_afisare(include_str!(
                "../../../cercetare/machete/editor-functii/modificata.sql"
            )),
        );
        let (randuri, _, tinte) = randuri_ui_cu_tinte(&m, true, false, texte::Limba::Romana, None);
        let spre_fantoma: Vec<usize> = (0..tinte.len())
            .filter(|&k| {
                let (a, _) = tinte[k];
                a >= 0 && randuri[a as usize].fantoma
            })
            .collect();
        assert_eq!(spre_fantoma.len(), 1, "{tinte:?}");
        assert_eq!(m.grupuri[spre_fantoma[0]].len(), 2, "{:?}", m.grupuri);
        // blocul care inlocuieste aprinde tot blocul tinta, nu un rand
        let antet = tinte[0];
        assert!(antet.1 - antet.0 > 1, "{antet:?}");
    }

    /// 2026-11-25: fantoma unui bloc tras ramanea agatata pe ecran cand
    /// mouse-ul iesea din fereastra cu butonul apasat (nu mai vine niciun
    /// `up`). Acum pleaca odata cu apasarea.
    #[test]
    fn fantoma_de_tragere_pleaca_daca_mouse_ul_iese_din_fereastra() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.set_pliaza_identicul(true);
        incarca_editor(&ui, &antet_de_proba(), &model_de_proba());
        ui.show().expect("fereastra se arata");
        let muta = |x: f32, y: f32| {
            ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: LogicalPosition::new(x, y),
            });
        };
        // un loc din care se poate trage: se cauta ca un om
        let mut prins = None;
        'cauta: for y in (60..500).step_by(6) {
            for x in (340..800).step_by(20) {
                let p = LogicalPosition::new(x as f32, y as f32);
                muta(p.x, p.y);
                ui.window().dispatch_event(WindowEvent::PointerPressed {
                    position: p,
                    button: PointerEventButton::Left,
                });
                muta(p.x + 300.0, p.y);
                if ui.get_trage_diferenta() >= 0 {
                    prins = Some(p);
                    break 'cauta;
                }
                ui.window().dispatch_event(WindowEvent::PointerReleased {
                    position: LogicalPosition::new(p.x + 300.0, p.y),
                    button: PointerEventButton::Left,
                });
            }
        }
        assert!(prins.is_some(), "un bloc care se poate trage");
        assert!(ui.get_trage_bloc() >= 0);
        // mouse-ul iese din fereastra cu butonul inca apasat
        ui.window().dispatch_event(WindowEvent::PointerExited);
        slint::platform::update_timers_and_animations();
        assert_eq!(ui.get_trage_diferenta(), -1, "fantoma a plecat");
        assert_eq!(ui.get_trage_bloc(), -1);
        let _ = ui.hide();
    }

    /// 2026-11-25: un ecran nu mai e o fereastra. Toate sunt in aceeasi
    /// `Aplicatie`; `show` pe un ecran il face vizibil fara sa ascunda
    /// fereastra, iar `hide` pe un ecran ascuns nu inchide nimic.
    #[test]
    fn toate_ecranele_sunt_in_aceeasi_fereastra() {
        let ui = fereastra();
        let a = ui.aplicatie();
        let lista = FereastraLista::din(a);
        let conectare = FereastraConectare::din(a);
        let deploy = FereastraDeploy::din(a);
        assert!(std::ptr::eq(ui.window(), lista.window()));
        assert!(std::ptr::eq(ui.window(), deploy.window()));
        lista.show().expect("se arata");
        assert_eq!(a.get_ecran(), FereastraLista::ECRAN);
        assert!(a.window().is_visible());
        // ascunderea unui ecran care nu e cel vizibil nu inchide fereastra
        conectare.hide().expect("nimic");
        assert!(a.window().is_visible(), "fereastra ramane deschisa");
        ui.show().expect("se arata");
        assert_eq!(a.get_ecran(), EditorDiferente::ECRAN);
        // proprietatile fiecarui ecran sunt ale lui, cu acelasi nume
        lista.set_text_ajutor("lista".into());
        conectare.set_text_ajutor("conectare".into());
        assert_eq!(lista.get_text_ajutor(), "lista");
        assert_eq!(conectare.get_text_ajutor(), "conectare");
        let _ = ui.hide();
    }

    /// Mutarea pe un monitor cu alta marire (DPI), de multe ori la rand:
    /// fereastra se linisteste dupa fiecare (nicio bucla de redesenare, nicio
    /// redimensionare ceruta din interior). Pe Windows, bucla se termina cu
    /// „Not Responding" si -805306369 (2026-11-25).
    #[test]
    fn schimbarea_de_marire_intre_monitoare_nu_intra_in_bucla() {
        use slint::platform::WindowEvent;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let a = Aplicatie::new().expect("fereastra");
        aplica_tema(&a, Mod::Intunecat);
        aplica_limba(&a, texte::Limba::default());
        let c = FereastraConectare::din(&a);
        leaga_scara(&c);
        a.show().expect("se arata");
        let mut buf = vec![slint::platform::software_renderer::Rgb565Pixel::default(); 2600 * 1500];
        for ecran in [0, 1, 2, 3, 0] {
            a.set_ecran(ecran);
            for (k, factor) in [1.0f32, 1.5, 1.25, 2.0, 1.0, 1.75, 1.0, 1.5, 1.0, 1.25]
                .into_iter()
                .enumerate()
            {
                let fizic = slint::PhysicalSize::new(1300 + 50 * k as u32, 800 + 30 * k as u32);
                a.window().dispatch_event(WindowEvent::ScaleFactorChanged {
                    scale_factor: factor,
                });
                a.window().dispatch_event(WindowEvent::Resized {
                    size: fizic.to_logical(factor),
                });
                // se linisteste: dupa cateva cadre nu mai cere desenare
                let mut cadre = 0;
                loop {
                    slint::platform::update_timers_and_animations();
                    let desenat = w.draw_if_needed(|r| {
                        r.render(&mut buf, 2600);
                    });
                    if !desenat && !w.has_active_animations() {
                        break;
                    }
                    cadre += 1;
                    assert!(
                        cadre < 20,
                        "ecranul {ecran} nu se linisteste la factorul {factor}"
                    );
                }
                assert_eq!(
                    a.window().scale_factor(),
                    factor,
                    "factorul e al sistemului, neatins"
                );
            }
        }
        let _ = a.hide();
    }

    /// Etapa 21, cu mouse-ul: peste sageata din canal apare previzualizarea
    /// (si dispare cand pleci), iar blocul tras din Martor peste panoul din
    /// dreapta si lasat acolo cheama `aplica-diferenta` pe blocul lui.
    /// „Alege locul" (Mihai, 2026-11-22): un clic pe blocul din Martor imparte
    /// Modificata in chenare; un clic pe un chenar pune blocul acolo; Esc si al
    /// doilea clic pe bloc renunta.
    #[test]
    fn clic_pe_bloc_alege_locul_si_clic_pe_chenar_il_pune_acolo() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.set_pliaza_identicul(true);
        incarca_editor(&ui, &antet_de_proba(), &model_de_proba());
        ui.show().expect("fereastra se arata");
        let lasate: Rc<RefCell<Vec<(i32, i32)>>> = Rc::default();
        let a = lasate.clone();
        ui.on_plaseaza(move |bloc, loc| a.borrow_mut().push((bloc, loc)));
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // blocul din Martor, cautat cu mouse-ul in panoul din stanga
        let mut gasit = None;
        'cauta: for y in (60..600).step_by(4) {
            for x in [200.0_f32, 400.0] {
                clic(x, y as f32);
                if ui.get_alege_activ() {
                    gasit = Some((x, y as f32));
                    break 'cauta;
                }
            }
        }
        let (x, y) = gasit.expect("un clic pe bloc porneste alegerea");
        assert_eq!(ui.get_alege_diferenta(), 0);
        // al doilea clic pe acelasi bloc renunta, al treilea porneste din nou
        clic(x, y);
        assert!(!ui.get_alege_activ());
        clic(x, y);
        assert!(ui.get_alege_activ());
        // Esc renunta (si nu iese din editor)
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Escape.into(),
        });
        assert!(!ui.get_alege_activ());
        clic(x, y);
        assert!(ui.get_alege_activ());
        // un clic in alta parte iese din mod (Mihai, 2026-12-07): sus, pe
        // antetul obiectului, nu e niciun chenar
        clic(700.0, 70.0);
        assert!(!ui.get_alege_activ(), "clicul in alta parte scoate din mod");
        clic(x, y);
        assert!(ui.get_alege_activ());
        // un clic pe un chenar din Modificata pune blocul acolo. Chenarul se
        // cauta cu mouse-ul (`alege-sub-mouse`), nu cu clicuri: un clic pe
        // langa ar iesi acum din mod.
        let bloc = ui.get_alege_bloc();
        assert!(bloc >= 0);
        let mut peste = None;
        'cauta_chenar: for yy in (60..800).step_by(4) {
            ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: LogicalPosition::new(1200.0, yy as f32),
            });
            if ui.get_alege_sub_mouse() != -1 {
                peste = Some(yy as f32);
                break 'cauta_chenar;
            }
        }
        let yy = peste.expect("un chenar sub mouse in panoul din dreapta");
        clic(1200.0, yy);
        let l = lasate.borrow();
        assert_eq!(l.len(), 1, "un singur clic, o singura plasare");
        assert_eq!(l[0].0, bloc, "blocul ales, nu altul");
        assert!(!ui.get_alege_activ(), "dupa plasare, modul se inchide");
        let _ = ui.hide();
    }

    #[test]
    fn hover_pe_sageata_previzualizeaza_si_tragerea_aplica_blocul() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::{Cell, RefCell};
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        // pliat, ca diferenta sa fie pe ecran fara derulare
        ui.set_pliaza_identicul(true);
        incarca_editor(&ui, &antet_de_proba(), &model_de_proba());
        ui.show().expect("fereastra se arata");
        let cerute: Rc<RefCell<Vec<i32>>> = Rc::default();
        let c = cerute.clone();
        ui.on_previzualizeaza(move |k| c.borrow_mut().push(k));
        let lasate: Rc<RefCell<Vec<(i32, i32)>>> = Rc::default();
        let a = lasate.clone();
        ui.on_plaseaza(move |bloc, loc| a.borrow_mut().push((bloc, loc)));
        let muta = |x: f32, y: f32| {
            ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: LogicalPosition::new(x, y),
            });
        };

        // sageata se cauta cu mouse-ul, ca un om
        let gasit = Cell::new(None);
        'cauta: for y in (60..500).step_by(6) {
            for x in (300..1440).step_by(4) {
                muta(x as f32, y as f32);
                if !cerute.borrow().is_empty() {
                    gasit.set(Some((x as f32, y as f32)));
                    break 'cauta;
                }
            }
        }
        let (x, y) = gasit
            .get()
            .expect("o sageata care previzualizeaza la hover");
        assert_eq!(
            *cerute.borrow(),
            [0],
            "previzualizeaza diferenta de sub mouse"
        );
        assert_eq!(ui.get_previzualizare_diferenta(), 0);
        assert!(
            ui.get_previzualizare_y() > 0.0,
            "fereastra stie unde sa apara"
        );
        ui.set_previzualizare_linii(previzualizare_ui(&[model_editor::LiniePrevizualizare {
            nr: Some(3),
            text: "UPDATE t SET a = 1".into(),
            adusa: true,
        }]));
        muta(x, y + 300.0);
        assert_eq!(ui.get_previzualizare_diferenta(), -1, "pleci, dispare");

        // tragerea: de pe blocul din Martor (stanga sagetii) peste Modificata
        let (de_la, la) = (
            LogicalPosition::new(x - 200.0, y),
            LogicalPosition::new(x + 200.0, y),
        );
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position: de_la });
        ui.window().dispatch_event(WindowEvent::PointerPressed {
            position: de_la,
            button: PointerEventButton::Left,
        });
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position: la });
        assert_eq!(ui.get_trage_diferenta(), 0, "cat tragi, blocul e tinut");
        let bloc = ui.get_trage_bloc();
        assert!(bloc >= 0, "se trage un bloc anume");
        assert!(ui.get_trage_text() != "", "fantoma arata randul luat");
        assert!(ui.get_trage_rand() >= 0, "si stie randul de sub mouse");
        // ce se asteapta la lasare: locul sugerat (-1) sau locul randului
        let asteptat = if ui.get_trage_pe_sugerat() {
            -1
        } else {
            ui.get_trage_loc()
        };
        assert!(asteptat != -1 || ui.get_trage_pe_sugerat());
        ui.window().dispatch_event(WindowEvent::PointerReleased {
            position: la,
            button: PointerEventButton::Left,
        });
        assert_eq!(
            *lasate.borrow(),
            [(bloc, asteptat)],
            "lasat peste Modificata"
        );
        assert_eq!(ui.get_trage_diferenta(), -1);
        assert_eq!(ui.get_trage_bloc(), -1);
        let _ = ui.hide();
    }

    #[test]
    fn locul_ajunge_in_slint_si_inapoi_neschimbat() {
        use gmotion_core::Loc;
        for loc in [
            Loc::Inlocuieste(0),
            Loc::Inlocuieste(7),
            Loc::Insereaza(0),
            Loc::Insereaza(42),
        ] {
            assert_eq!(loc_din_ui(loc_ui(Some(loc))), Some(loc));
        }
        assert_eq!(loc_ui(None), -1);
        assert_eq!(loc_din_ui(-1), None);
    }

    #[test]
    fn incarca_editor_umple_antetul_si_randurile() {
        let ui = fereastra();
        let model = model_de_proba();
        incarca_editor(
            &ui,
            &AntetEditor {
                id: "Prod/dbo.usp_Test",
                schema: "dbo",
                nume: "usp_Test",
                tip: "procedura",
                sursa_baza: "Dev",
                sursa_server: "srv-dev",
                tinta_baza: "Prod",
                tinta_server: "srv-prod",
                stare_obiecte: "obiectul 1 din 2 nerevizuite",
                revizuit: false,
                in_plan: false,
                generatie: None,
            },
            &model,
        );
        assert_eq!(ui.get_obiect_schema(), "dbo");
        assert_eq!(ui.get_rezumat(), "1 diferenta");
        assert_eq!(ui.get_total_diferente(), 1);
        assert!(ui.get_randuri().row_count() > 0);
        assert_eq!(ui.get_marcaje().row_count(), 1);
        // randul de start al diferentei e in coordonatele listei afisate
        let start = ui.get_start_diferente().row_data(0).expect("start");
        assert!(start >= 0 && (start as usize) < ui.get_randuri().row_count());
        let r = ui
            .get_randuri()
            .row_data(start as usize)
            .expect("randul diferentei");
        assert_eq!(r.fel, 0);
        assert_eq!(r.stare, 1, "blocul e modificat");
        assert_eq!(r.diferenta, 0);
    }

    #[test]
    fn plierea_scurteaza_lista_si_muta_startul_diferentei() {
        let ui = fereastra();
        let model = model_de_proba();
        let antet = AntetEditor {
            id: "Prod/dbo.p",
            schema: "dbo",
            nume: "usp_Test",
            tip: "procedura",
            sursa_baza: "Dev",
            sursa_server: "",
            tinta_baza: "Prod",
            tinta_server: "",
            stare_obiecte: "",
            revizuit: false,
            in_plan: false,
            generatie: None,
        };
        ui.set_pliaza_identicul(false);
        incarca_editor(&ui, &antet, &model);
        let intreg = ui.get_randuri().row_count();
        let start_intreg = ui.get_start_diferente().row_data(0).expect("start");
        // fiecare bloc cu eticheta are si randul ei, deasupra
        let etichete = model
            .randuri
            .iter()
            .filter(|r| r.eticheta != model_editor::Eticheta::Niciuna)
            .count();
        assert_eq!(intreg, model.randuri.len() + etichete);

        ui.set_pliaza_identicul(true);
        incarca_editor(&ui, &antet, &model);
        let pliat = ui.get_randuri().row_count();
        let start_pliat = ui.get_start_diferente().row_data(0).expect("start");
        assert!(pliat < intreg, "{pliat} randuri pliate din {intreg}");
        assert!(
            start_pliat < start_intreg,
            "startul diferentei urmeaza lista afisata: {start_pliat} vs {start_intreg}"
        );
        let r = ui
            .get_randuri()
            .row_data(start_pliat as usize)
            .expect("rand");
        assert_eq!(r.stare, 1);
    }

    #[test]
    fn unificat_arata_blocul_modificat_de_doua_ori() {
        let ui = fereastra();
        let model = model_de_proba();
        let antet = AntetEditor {
            id: "Prod/dbo.p",
            schema: "dbo",
            nume: "usp_Test",
            tip: "procedura",
            sursa_baza: "Dev",
            sursa_server: "",
            tinta_baza: "Prod",
            tinta_server: "",
            stare_obiecte: "",
            revizuit: false,
            in_plan: false,
            generatie: None,
        };
        ui.set_pliaza_identicul(false);
        ui.set_alaturat(true);
        incarca_editor(&ui, &antet, &model);
        let alaturat = ui.get_randuri().row_count();
        ui.set_alaturat(false);
        incarca_editor(&ui, &antet, &model);
        let unificat = ui.get_randuri().row_count();
        assert!(
            unificat > alaturat,
            "blocul modificat ocupa doua randuri: {unificat} vs {alaturat}"
        );
        // in unificat fiecare rand are o singura parte
        for i in 0..unificat {
            let r = ui.get_randuri().row_data(i).expect("rand");
            assert!(
                r.st_nr.is_empty() || r.dr_nr.is_empty() || r.stare == 0,
                "randul {i} are ambele parti intr-un bloc diferit"
            );
        }
    }

    #[test]
    fn numeralele_sunt_in_romana_si_in_engleza() {
        const R: texte::Limba = texte::Limba::Romana;
        const E: texte::Limba = texte::Limba::Engleza;
        assert_eq!(numar_diferente(0, R), "fara diferente");
        assert_eq!(numar_diferente(1, R), "1 diferenta");
        assert_eq!(numar_diferente(4, R), "4 diferente");
        assert_eq!(numar_diferente(21, R), "21 de diferente");
        assert_eq!(detaliu_panou("srv-dev", 47, R), "srv-dev · 47 de linii");
        assert_eq!(detaliu_panou("", 1, R), "1 linie");
        assert_eq!(detaliu_panou("srv", 9, R), "srv · 9 linii");
        assert_eq!(numar_diferente(0, E), "no differences");
        assert_eq!(numar_diferente(21, E), "21 differences");
        assert_eq!(detaliu_panou("srv", 1, E), "srv · 1 line");
    }

    #[test]
    fn starile_se_dau_in_sensul_deploy_ului() {
        // ce e doar in sursa se va adauga in baza: verde (2)
        assert_eq!(cod_stare(Stare::Sters), 2);
        // ce e doar in baza se va scoate: rosu (3)
        assert_eq!(cod_stare(Stare::Adaugat), 3);
        assert_eq!(cod_stare(Stare::Modificat), 1);
        assert_eq!(cod_stare(Stare::Egal), 0);
    }

    fn fereastra_lista() -> FereastraLista {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraLista::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        ui
    }

    fn lista_de_proba() -> model_lista::Lista {
        use model_lista::{Obiect, Stare};
        let o = |nume: &str, tip: &str, stare: Stare| Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            baza: "CharismaProd".into(),
            tip: tip.into(),
            stare,
            detalii: None,
            revizuit: false,
            in_plan: false,
            omis: false,
            scor: None,
            deploy: Default::default(),
            folosit_de: Some(nume.len() % 3),
            impact: Some(model_lista::Impact::Mediu),
            modificat: None,
            creat: None,
        };
        model_lista::Lista::noua(vec![
            o("usp_Stoc", "P", Stare::Modificat),
            o("usp_Import", "P", Stare::DoarSursa),
            o("vw_Facturi", "V", Stare::Identic),
        ])
    }

    fn antet_lista() -> AntetLista<'static> {
        AntetLista {
            servere: "srv-dev → srv-prod",
            in_plan: 2,
        }
    }

    /// Etapa 22: coloanele „Folosit de" si „Impact" vin din model, filtrul
    /// pe impact se alege din meniu; din 2026-11-25, numele din panou
    /// („Folosit de" / „Foloseste") sunt text de copiat, toate, nu legaturi.
    #[test]
    fn dependentele_si_impactul_se_vad_si_se_copiaza() {
        let ui = fereastra_lista();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        let mut lista = lista_de_proba();
        lista.filtreaza_impact(Some(model_lista::Impact::Mediu));
        incarca_lista(&ui, &antet_lista(), &lista);
        let r = ui
            .get_randuri()
            .iter()
            .find(|r| r.nume == "usp_Stoc")
            .expect("usp_Stoc");
        assert_eq!(r.folosit_de, "2", "usp_Stoc: 8 % 3");
        assert_eq!(r.impact, 1, "Mediu");
        assert_eq!(
            ui.get_impacturi()
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            ["Ridicat", "Mediu", "Scazut"]
        );
        assert_eq!(ui.get_impact_activ(), 1);

        let folosit: Vec<String> = (0..11).map(|i| format!("dbo.p{i:02}")).collect();
        let foloseste = vec!["dbo.fCalc".to_string()];
        incarca_detalii(
            &ui,
            &PanouDetalii {
                deschis: true,
                baza: "CharismaProd",
                obiect: "dbo.usp_Stoc",
                impact: Some(1),
                motive: "folosit de 11 obiecte",
                nota: "",
                folosit_de: &folosit,
                foloseste: &foloseste,
            },
        );
        // toate numele, ca text de copiat (nu taiate la opt, nu legaturi:
        // Mihai, 2026-11-25)
        assert_eq!(ui.get_folosit_de_numar(), 11);
        assert_eq!(ui.get_folosit_de_text().lines().count(), 11);
        assert!(ui.get_folosit_de_text().starts_with("dbo.p00\n"));
        assert_eq!(ui.get_foloseste_text(), "dbo.fCalc");
        assert_eq!(ui.get_foloseste_numar(), 1);
        ui.show().expect("fereastra se arata");
        let _ = ui.hide();
    }

    /// Cele trei feluri de functii au filtre separate, deci si nume diferite.
    #[test]
    fn felurile_de_functii_au_nume_diferite() {
        for l in texte::Limba::toate() {
            let n: std::collections::BTreeSet<&str> = ["P", "V", "FN", "IF", "TF", "TR", "U", "X"]
                .iter()
                .map(|t| nume_tip_plural(t, l))
                .collect();
            assert_eq!(n.len(), 8, "{l:?}: {n:?}");
        }
        assert_eq!(
            nume_tip_plural("tf ", texte::Limba::Romana),
            "Functii tabel"
        );
    }

    /// F-A16: campul cautarii si butonul „In plan" nu raman de la lista de
    /// dinainte (o conectare noua aduce o lista fara cautare si fara
    /// selectie).
    #[test]
    fn lista_noua_nu_pastreaza_cautarea_si_planul_celei_vechi() {
        let ui = fereastra_lista();
        let mut veche = lista_de_proba();
        veche.cauta("Stoc");
        incarca_lista(&ui, &antet_lista(), &veche);
        assert_eq!(ui.get_cautare(), "Stoc");
        ui.set_obiect_in_plan(true);

        let noua = model_lista::Lista::noua(Vec::new());
        incarca_lista(&ui, &antet_lista(), &noua);
        assert_eq!(
            ui.get_cautare(),
            "",
            "cautarea veche nu mai filtreaza nimic"
        );
        assert!(!ui.get_obiect_in_plan(), "nimic selectat, nimic in plan");
    }

    /// F-A17: doua baze comparate, diferente doar intr-una — coloana Baza
    /// ramane, altfel randurile nu spun din ce baza sunt.
    #[test]
    fn coloana_baza_ramane_cand_doar_o_baza_are_diferente() {
        use model_lista::{Deploy, Obiect, Stare};
        let ob = |baza: &str, stare: Stare| Obiect {
            schema: "dbo".into(),
            nume: "p".into(),
            baza: baza.into(),
            tip: "P".into(),
            stare,
            detalii: None,
            revizuit: false,
            in_plan: false,
            omis: false,
            scor: None,
            deploy: Deploy::Nu,
            folosit_de: None,
            impact: None,
            modificat: None,
            creat: None,
        };
        let ui = fereastra_lista();
        let o_baza =
            model_lista::Lista::noua(vec![ob("C1", Stare::Modificat), ob("C1", Stare::Identic)]);
        incarca_lista(&ui, &antet_lista(), &o_baza);
        assert!(!ui.get_mai_multe_baze());
        let doua =
            model_lista::Lista::noua(vec![ob("C1", Stare::Modificat), ob("C2", Stare::Identic)]);
        incarca_lista(&ui, &antet_lista(), &doua);
        assert!(
            ui.get_mai_multe_baze(),
            "C2 e comparata, chiar daca e identica"
        );
    }

    /// Etapa 25: coloana „Ultima modificare" arata minutul si sorteaza cele
    /// mai recente primele.
    #[test]
    fn ultima_modificare_se_arata_ca_data_si_sorteaza_recentele_intai() {
        use model_lista::{Deploy, Obiect, Ordine, Stare};
        let ob = |nume: &str, cand: Option<&str>| Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            baza: "C1".into(),
            tip: "P".into(),
            stare: Stare::Modificat,
            detalii: None,
            revizuit: false,
            in_plan: false,
            omis: false,
            scor: None,
            deploy: Deploy::Nu,
            folosit_de: None,
            impact: None,
            modificat: cand.map(str::to_string),
            creat: None,
        };
        let ui = fereastra_lista();
        let mut l = model_lista::Lista::noua(vec![
            ob("pVechi", Some("2025-01-01 08:00:00")),
            ob("pNou", Some("2026-11-22 10:32:15")),
            ob("pNestiut", None),
        ]);
        l.sorteaza(ordine_din_cod(10));
        assert_eq!(l.ordine(), Ordine::Modificat);
        incarca_lista(&ui, &antet_lista(), &l);
        let randuri: Vec<(String, String)> = ui
            .get_randuri()
            .iter()
            .map(|r| (r.nume.to_string(), r.modificat.to_string()))
            .collect();
        // doar data, fara ora (Mihai, 2026-11-25)
        assert_eq!(randuri[0], ("pNou".into(), "2026-11-22".into()));
        assert_eq!(randuri[1].0, "pVechi");
        assert_eq!(randuri[2], ("pNestiut".into(), String::new()));
        assert_eq!(ui.get_coloana_sortata(), 10);
    }

    /// Etapa 25: „Despre" se deschide din Ajutor (antetul ramane ca in
    /// macheta) si se inchide cu Esc.
    #[test]
    fn despre_se_deschide_din_ajutor_si_se_inchide_cu_esc() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        let ui = fereastra_lista();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        ui.show().expect("fereastra se arata");
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // butonul sta in capul ferestrei de ajutor, langa „Inchide"; se cauta
        let gasit = (180..230).step_by(4).any(|y| {
            (700..1040).step_by(8).any(|x| {
                ui.set_arata_despre(false);
                ui.set_arata_ajutorul(true);
                clic(x as f32, y as f32);
                ui.get_arata_despre()
            })
        });
        assert!(gasit, "butonul Despre din Ajutor");
        assert!(!ui.get_arata_ajutorul(), "Ajutorul s-a inchis");
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Escape.into(),
        });
        assert!(!ui.get_arata_despre(), "Esc inchide Despre");
        let _ = ui.hide();
    }

    /// Etapa 25: campul de editare se coloreaza cand se deschide si la
    /// fiecare tasta, prin `leaga_editarea`.
    #[test]
    fn campul_de_editare_se_coloreaza_la_deschidere_si_la_scriere() {
        use slint::platform::WindowEvent;
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        leaga_editarea(&ui);
        ui.set_text_final("SELECT 1\nFROM t".into());
        ui.set_editeaza_mod(true);
        ui.show().expect("fereastra se arata");
        assert_eq!(ui.get_ed_linii().row_count(), 2, "la deschidere");
        // o tasta in camp: Enter adauga o linie
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Return.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: slint::platform::Key::Return.into(),
        });
        assert_eq!(ui.get_ed_linii().row_count(), 3, "la scriere");
        let _ = ui.hide();
    }

    /// Etapa 25: fiecare bucata colorata stie cate caractere si cate taburi
    /// are inaintea ei pe linie: din ele se pune exact peste glifele campului.
    #[test]
    fn bucatile_de_editare_isi_stiu_pozitia_in_linie() {
        let linii = linii_editare_ui("\tSELECT @a, 'x'\n\nEND");
        assert_eq!(linii.row_count(), 3);
        let prima: Vec<BucataEditareUi> = linii.row_data(0).unwrap().bucati.iter().collect();
        let select = prima.iter().find(|b| b.text == "SELECT").expect("SELECT");
        assert_eq!((select.caractere, select.taburi, select.sintaxa), (0, 1, 1));
        let var = prima.iter().find(|b| b.text == "@a").expect("@a");
        assert_eq!((var.caractere, var.taburi, var.sintaxa), (7, 1, 2));
        let sir = prima.iter().find(|b| b.text == "'x'").expect("sirul");
        assert_eq!((sir.caractere, sir.sintaxa), (11, 4));
        assert_eq!(
            linii.row_data(1).unwrap().bucati.row_count(),
            0,
            "linia goala"
        );
    }

    /// Mesajul de structura inchis cu × nu revine pentru acelasi text, dar
    /// revine cand problema se schimba; × pe raspunsul serverului cere
    /// inchiderea lui (aplicatia il sterge).
    #[test]
    fn mesajele_se_inchid_cu_x_si_nu_raman_blocate() {
        use std::cell::Cell;
        let ui = fereastra();
        ui.set_probleme_structura("linia 14: BEGIN fara END".into());
        assert!(ui.get_arata_probleme());
        ui.set_probleme_ascunse(ui.get_probleme_structura());
        assert!(!ui.get_arata_probleme(), "× il ascunde");
        ui.set_probleme_structura("linia 20: BEGIN fara END".into());
        assert!(ui.get_arata_probleme(), "alta problema, se arata din nou");
        ui.set_probleme_structura("".into());
        assert!(!ui.get_arata_probleme(), "textul reparat: dispare");
        let inchis = std::rc::Rc::new(Cell::new(false));
        let i = inchis.clone();
        ui.on_inchide_verificarea(move || i.set(true));
        ui.invoke_inchide_verificarea();
        assert!(inchis.get());
    }

    #[test]
    fn problemele_de_structura_se_spun_cu_linia_in_ambele_limbi() {
        // `GO` la mijloc, nu pe ultima linie: unul final nu taie obiectul in
        // doua, deci nu mai e o problema (auditul 2026-11-23)
        let p = gmotion_core::structura::verifica("BEGIN\nSELECT (1\nGO\nSELECT 2");
        assert_eq!(text_probleme(&[], texte::Limba::Romana), "");
        let ro = text_probleme(&p, texte::Limba::Romana);
        assert!(
            ro.starts_with("Textul final nu se mai compileaza: linia 1: BEGIN fara END"),
            "{ro}"
        );
        assert!(ro.ends_with("(+2 altele)"), "{ro}");
        let en = text_probleme(&p, texte::Limba::Engleza);
        assert!(en.contains("line 1: BEGIN without END"), "{en}");
    }

    #[test]
    fn actualizarea_spune_ce_ruleaza_si_ce_e_publicat() {
        use StareActualizare as S;
        let noua = S::Noua {
            versiune: "4.79".into(),
            data: "2026-12-05T10:00:00Z".into(),
            mesaj: "Bara".into(),
        };
        let t = text_actualizare(texte::Limba::Romana, "4.78 aaaaaaa", &noua);
        assert_eq!(
            t,
            "Versiunea: 4.78 aaaaaaa\nVersiune noua publicata: 4.79 (2026-12-05): Bara"
        );
        for l in texte::Limba::toate() {
            for s in [
                S::Caut,
                S::LaZi,
                noua.clone(),
                S::MaiNoua {
                    versiune: "4.80".into(),
                },
                S::Local {
                    versiune: "4.78".into(),
                    data: "d".into(),
                },
                S::Descarc {
                    versiune: "4.79".into(),
                },
                S::Eroare("[GM-PLAT-012] x".into()),
            ] {
                let t = text_actualizare(l, "0.1.0", &s);
                assert!(t.contains("0.1.0") && t.lines().count() == 2, "{t}");
            }
        }
        assert!(text_actualizare(
            texte::Limba::Engleza,
            "1",
            &S::Eroare("[GM-PLAT-012] x".into())
        )
        .contains("GM-PLAT-012"));
    }

    #[test]
    fn despre_spune_versiunea_licentele_si_unde_e_jurnalul() {
        let j = std::path::Path::new("/d/jurnale/gmotion-1.log");
        for l in texte::Limba::toate() {
            let t = text_despre(l, "1.2.3", Some(j), None);
            assert!(t.starts_with("GMotion 1.2.3"), "{t}");
            assert!(t.contains("Slint Royalty-free License 2.0"), "{t}");
            assert!(t.contains("SIL Open Font License 1.1"), "{t}");
            assert!(t.contains("/d/jurnale/gmotion-1.log"), "{t}");
        }
        assert!(text_despre(texte::Limba::Romana, "1", None, None).contains("(necunoscut)"));
        assert!(text_despre(texte::Limba::Engleza, "1", None, None).contains("Third-party"));
    }

    /// Etapa 27: filtrele pe operatie si pe date se vad in bara, cu
    /// optiunile in limba aleasa.
    #[test]
    fn filtrele_de_operatie_si_data_se_vad_in_bara() {
        use model_lista::{Operatie, Perioada};
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(
            (
                ui.get_operatie_activa(),
                ui.get_creat_activ(),
                ui.get_modificat_activ()
            ),
            (-1, -1, -1)
        );
        assert_eq!(ui.get_operatii().row_count(), 3);
        assert!(ui.get_operatii().row_data(2).unwrap().starts_with("DROP"));
        lista.filtreaza_operatie(Some(Operatie::Drop));
        lista.filtreaza_creat(Some(Perioada::Zile7), "2026-11-22");
        lista.filtreaza_modificat(Some(Perioada::Zile30), "2026-11-22");
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(
            (
                ui.get_operatie_activa(),
                ui.get_creat_activ(),
                ui.get_modificat_activ()
            ),
            (2, 1, 2)
        );
        assert_eq!(
            ui.get_perioade_creat().row_data(1).unwrap(),
            "Creat in ultimele 7 zile"
        );
    }

    #[test]
    fn coloanele_de_scor_si_deploy_vin_din_model() {
        use model_lista::{Deploy, FiltruRevizuire, Ordine};
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        lista.pune_deploy("CharismaProd", "dbo.usp_Stoc", Deploy::Deployat);
        lista.pune_deploy("CharismaProd", "dbo.usp_Import", Deploy::VersiuneNoua);
        lista.sorteaza(Ordine::Scor);
        lista.filtreaza_revizuire(Some(FiltruRevizuire::Nerevizuite));
        lista.filtreaza_scor(30.0, 80.0);
        incarca_lista(&ui, &antet_lista(), &lista);

        assert_eq!(ui.get_coloana_sortata(), 3, "coloana Similar");
        assert!(!ui.get_sens_descrescator(), "scorul incepe crescator");
        assert_eq!(ui.get_stare_activa(), 0, "Nerevizuite e prima optiune");
        assert_eq!(ui.get_stari().row_count(), 6);
        assert_eq!(ui.get_scor_min(), "30");
        assert_eq!(ui.get_scor_max(), "80");
        // filtrul de scor e activ, deci obiectele fara scor nu se mai vad
        assert_eq!(ui.get_randuri().row_count(), 0);

        // fara filtrul de scor: coloanele randurilor
        lista.filtreaza_scor(0.0, 100.0);
        incarca_lista(&ui, &antet_lista(), &lista);
        let rand = |n: &str| {
            ui.get_randuri()
                .iter()
                .find(|r| r.nume == n)
                .unwrap_or_else(|| panic!("randul {n}"))
        };
        assert_eq!(rand("usp_Stoc").deploy, 2, "trimis");
        assert_eq!(rand("usp_Import").deploy, 3, "versiune noua");
        assert_eq!(rand("vw_Facturi").deploy, 0, "neintrodus");
        assert_eq!(
            rand("usp_Stoc").scor_text,
            "",
            "fara scor calculat, coloana ramane goala, nu „0%”"
        );
        // „% deploy" numara doar ce difera si e neschimbat
        assert_eq!(ui.get_progres_deployate(), "1/2");
    }

    /// V12: o selectie mutata din Rust (harta, recomparare) se aduce in
    /// vedere; reincarcarea cu aceeasi selectie nu misca derularea.
    #[test]
    fn selectia_mutata_din_rust_se_vede() {
        use model_lista::{Obiect, Stare};
        let ui = fereastra_lista();
        ui.window().set_size(slint::PhysicalSize::new(1366, 768));
        let obiecte: Vec<Obiect> = (0..200)
            .map(|i| {
                let mut o = lista_de_proba().obiecte()[0].clone();
                o.nume = format!("p{i:03}");
                o.stare = Stare::Modificat;
                o
            })
            .collect();
        let mut lista = model_lista::Lista::noua(obiecte);
        lista.selecteaza(0);
        incarca_lista(&ui, &antet_lista(), &lista);
        ui.show().expect("fereastra se arata");
        assert_eq!(ui.get_derulare_tabel(), 0.0);
        lista.selecteaza(150);
        incarca_lista(&ui, &antet_lista(), &lista);
        let d = -ui.get_derulare_tabel();
        assert!(d > 100.0 * 34.0, "randul 150 adus in vedere: {d}");
        // aceeasi selectie, alta incarcare: derularea ramane
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(-ui.get_derulare_tabel(), d);
    }

    #[test]
    fn omisul_bate_starea_de_deploy_in_coloana() {
        use model_lista::Deploy;
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        lista.pune_deploy("CharismaProd", "dbo.usp_Stoc", Deploy::Deployat);
        let p = (0..lista.vizibile().len())
            .find(|&p| lista.obiect(p).unwrap().nume == "usp_Stoc")
            .unwrap();
        lista.pune_revizuirea(p, false, true);
        incarca_lista(&ui, &antet_lista(), &lista);
        let r = ui
            .get_randuri()
            .iter()
            .find(|r| r.nume == "usp_Stoc")
            .expect("randul");
        assert_eq!(r.deploy, 4, "omis: lasat deoparte deliberat");
        assert!(r.omis);
    }

    #[test]
    fn lista_arata_aceleasi_cifre_ca_modelul() {
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        lista.selecteaza(0);
        incarca_lista(&ui, &antet_lista(), &lista);

        assert_eq!(ui.get_randuri().row_count(), 3);
        assert_eq!(ui.get_numar_deploy(), "2");
        assert_eq!(ui.get_progres_revizuite(), "0/2");
        // categoriile sunt toate cinci, in ordinea din machete
        let categorii: Vec<String> = ui
            .get_categorii()
            .iter()
            .map(|c| c.nume.to_string())
            .collect();
        assert_eq!(
            categorii,
            [
                "Modificate",
                "Doar in Before",
                "Extra",
                "Identice",
                "Criptate"
            ]
        );
        assert_eq!(ui.get_categorii().row_data(0).unwrap().numar, "1");
        // tipurile numara doar ce difera: o procedura modificata, una doar in sursa
        let tipuri: Vec<(String, String)> = ui
            .get_tipuri()
            .iter()
            .map(|t| (t.nume.to_string(), t.numar.to_string()))
            .collect();
        assert_eq!(tipuri, [("Proceduri".to_string(), "2".to_string())]);
        // numele tipului e cel pentru utilizator, nu codul din sys.objects
        let r = ui
            .get_randuri()
            .iter()
            .find(|r| r.nume == "usp_Stoc")
            .expect("randul obiectului modificat");
        assert_eq!(r.tip, "procedura");
        assert_eq!(r.litera, "M");
        // lista e sortata alfabetic, deci primul rand e altul
        assert_eq!(ui.get_randuri().row_data(0).unwrap().nume, "usp_Import");
    }

    #[test]
    fn filtrul_din_model_se_vede_in_bara_laterala() {
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(ui.get_categorie_activa(), -1, "fara filtru");
        lista.filtreaza_stare(Some(model_lista::Stare::DoarSursa));
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(ui.get_categorie_activa(), 1);
        assert_eq!(ui.get_randuri().row_count(), 1);
        assert_eq!(ui.get_randuri().row_data(0).unwrap().nume, "usp_Import");
    }

    #[test]
    fn previzualizarea_spune_ce_s_a_schimbat() {
        let ui = fereastra_lista();
        let a = gmotion_core::pregateste_afisare("RAISERROR('Nu s-au gasit date', 16, 1);");
        let b = gmotion_core::pregateste_afisare("RAISERROR('nu s-au gasit date', 16, 1);");
        incarca_previzualizare(&ui, &a, &b, &[]);
        assert_eq!(
            ui.get_ce_difera(),
            "un singur caracter, intr-un sir: Nu → nu"
        );
        assert!(ui.get_previzualizare().row_count() > 0);
        // a doua redesenare pe acelasi obiect nu mai recalculeaza diff-ul
        let inainte = ui.get_previzualizare();
        incarca_previzualizare(&ui, &a, &b, &[]);
        assert!(
            inainte == ui.get_previzualizare(),
            "acelasi model, nerecalculat"
        );
        incarca_previzualizare(&ui, &b, &a, &[]);
        assert!(inainte != ui.get_previzualizare(), "alt obiect, recalculat");
        goleste_previzualizarea(&ui);
        assert_eq!(ui.get_previzualizare().row_count(), 0);
    }

    /// Lista goala spune de ce e goala: nimic de comparat, totul identic,
    /// sau filtrele ascund obiectele. Sfatul cu cautarea doar in ultimul caz
    /// (K-UI-8, auditul Kamikaze 2026-12-14).
    #[test]
    fn lista_goala_spune_de_ce() {
        let ui = fereastra_lista();
        let t = texte::texte(texte::Limba::Romana);
        incarca_lista(&ui, &antet_lista(), &model_lista::Lista::noua(vec![]));
        assert_eq!(ui.get_mesaj_gol(), t.nimic_de_comparat);
        let mut identice = lista_de_proba();
        identice.filtreaza_stare(Some(model_lista::Stare::Modificat));
        incarca_lista(&ui, &antet_lista(), &identice);
        assert_eq!(ui.get_randuri().row_count(), 1, "doar usp_Stoc e modificat");
        let mut lista = lista_de_proba();
        lista.filtreaza_stare(Some(model_lista::Stare::Criptat));
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(ui.get_mesaj_gol(), t.niciun_obiect, "filtrul le ascunde");
        let o = |nume: &str| model_lista::Obiect {
            nume: nume.into(),
            stare: model_lista::Stare::Identic,
            ..lista_de_proba().obiecte()[0].clone()
        };
        let mut toate_identice = model_lista::Lista::noua(vec![o("a"), o("b")]);
        toate_identice.filtreaza_stare(Some(model_lista::Stare::Modificat));
        incarca_lista(&ui, &antet_lista(), &toate_identice);
        assert_eq!(ui.get_mesaj_gol(), t.baze_identice);
    }

    /// In engleza, propozitia de sub nota e in engleza; un obiect care e
    /// doar intr-o parte spune asta, nu „difera in cod" (K-UI-4, auditul
    /// Kamikaze 2026-12-14).
    #[test]
    fn previzualizarea_vorbeste_in_limba_ferestrei() {
        let ui = fereastra_lista();
        aplica_limba(&ui, texte::Limba::Engleza);
        let a = gmotion_core::pregateste_afisare("CREATE PROC p AS\nSELECT 1");
        let b = gmotion_core::pregateste_afisare("CREATE PROC p AS\nSELECT 2\nSELECT 3");
        incarca_previzualizare(&ui, &a, &b, &[]);
        assert!(
            ui.get_ce_difera().starts_with("differs in"),
            "{}",
            ui.get_ce_difera()
        );
        incarca_previzualizare(&ui, &a, "", &[]);
        assert_eq!(ui.get_ce_difera(), "only in Before");
        incarca_previzualizare(&ui, "", &b, &[]);
        assert_eq!(ui.get_ce_difera(), "only in After");
        aplica_limba(&ui, texte::Limba::Romana);
        incarca_previzualizare(&ui, &a, "", &[]);
        assert_eq!(ui.get_ce_difera(), "doar in Before");
    }

    #[test]
    fn randurile_fara_detalii_calculate_au_coloanele_goale_nu_zerouri() {
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        incarca_lista(&ui, &antet_lista(), &lista);
        let r = ui
            .get_randuri()
            .iter()
            .find(|r| r.nume == "usp_Stoc")
            .expect("randul obiectului modificat");
        assert_eq!(
            (r.plus.as_str(), r.minus.as_str(), r.difera_in.as_str()),
            ("", "", "")
        );
        let p = lista
            .vizibile()
            .iter()
            .position(|&i| lista.obiecte()[i].nume == "usp_Stoc")
            .unwrap();
        lista.pune_detalii(
            p,
            model_lista::Detalii {
                difera_in: "un sir".into(),
                linii_plus: 1,
                linii_minus: 1,
            },
        );
        incarca_lista(&ui, &antet_lista(), &lista);
        let r = ui
            .get_randuri()
            .iter()
            .find(|r| r.nume == "usp_Stoc")
            .unwrap();
        assert_eq!((r.plus.as_str(), r.minus.as_str()), ("+1", "−1"));
        assert_eq!(r.difera_in, "un sir");
    }

    #[test]
    fn linia_de_jurnal_isi_pierde_prefixul_si_da_nivelul() {
        let l = linie_jurnal("[INFO] 10:30:45 gmotion::db deschid conexiunea server=X");
        assert_eq!(l.nivel, 0);
        assert_eq!(l.cand, "10:30:45");
        assert_eq!(l.sursa, "db");
        assert_eq!(l.text, "deschid conexiunea server=X");
        assert_eq!(linie_jurnal("[WARN] certificat neverificat").nivel, 2);
        let e = linie_jurnal("[ERROR] 00:00:01 gmotion::core [GM-DB-001] nu raspunde");
        assert_eq!((e.nivel, e.text.as_str()), (3, "[GM-DB-001] nu raspunde"));
        // fara prefix, fara ora, fara tinta: ramane cum e, ca informatie
        let f = linie_jurnal("fara nivel");
        assert_eq!(f.nivel, 0);
        assert_eq!((f.cand.as_str(), f.sursa.as_str()), ("", ""));
        assert_eq!(f.text, "fara nivel");
        // `[GM-DB-001]` e cod de eroare, nu nivel
        assert_eq!(linie_jurnal("[GM-DB-001] cod, nu nivel").nivel, 0);
        // un cuvant care seamana a ora, dar nu e, ramane in mesaj
        assert_eq!(linie_jurnal("[INFO] 10:3a:45 ceva").text, "10:3a:45 ceva");
    }

    #[test]
    fn panoul_de_jurnal_arata_doar_ultimele_linii() {
        let ui = fereastra_conectare();
        let j = ui.aplicatie().global::<Jurnal>();
        let linii: Vec<String> = (1..=LINII_JURNAL + 4)
            .map(|i| format!("[INFO] 10:00:01 gmotion::app pasul {i}"))
            .collect();
        incarca_jurnal(&j, &linii);
        let m = j.get_linii();
        assert_eq!(m.row_count(), LINII_JURNAL);
        assert_eq!(m.row_data(0).unwrap().text, "pasul 5");
        assert_eq!(
            m.row_data(LINII_JURNAL - 1).unwrap().text,
            format!("pasul {}", LINII_JURNAL + 4)
        );
        assert_eq!(m.row_data(0).unwrap().cand, "10:00:01");
        assert_eq!(m.row_data(0).unwrap().sursa, "app");
        incarca_jurnal(&j, &[]);
        assert_eq!(j.get_linii().row_count(), 0);
    }

    #[test]
    fn pragul_de_nivel_lasa_doar_ce_e_cerut_si_spune_cat_a_ascuns() {
        let ui = fereastra_conectare();
        let j = ui.aplicatie().global::<Jurnal>();
        let linii = [
            "[INFO] 10:00:01 gmotion::app merge".to_string(),
            "[WARN] 10:00:02 gmotion::db incet".to_string(),
            "[ERROR] 10:00:03 gmotion::db a cazut".to_string(),
        ];
        incarca_jurnal(&j, &linii);
        assert_eq!(j.get_linii().row_count(), 3);
        assert_eq!(j.get_ascunse(), 0);

        j.set_prag(2);
        incarca_jurnal(&j, &linii);
        assert_eq!(j.get_linii().row_count(), 2);
        assert_eq!(j.get_ascunse(), 1);

        j.set_prag(3);
        incarca_jurnal(&j, &linii);
        assert_eq!(j.get_linii().row_count(), 1);
        assert_eq!(j.get_linii().row_data(0).unwrap().text, "a cazut");
        assert_eq!(j.get_ascunse(), 2);
    }

    #[test]
    fn textul_de_copiat_e_exact_ce_se_vede() {
        let ui = fereastra_conectare();
        let j = ui.aplicatie().global::<Jurnal>();
        incarca_jurnal(&j, &["[ERROR] 10:00:03 gmotion::db a cazut".to_string()]);
        assert_eq!(j.get_text_brut(), "10:00:03 EROARE  db a cazut");
    }

    /// Butoanele noi din conectare cheama fiecare actiunea lui. Ce se
    /// deseneaza fara sa fie legat arata perfect in captura (etapele 8-11).
    #[test]
    fn butoanele_conectarii_cheama_actiunile() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let ui = fereastra_conectare();
        let apeluri: Rc<RefCell<Vec<String>>> = Rc::default();
        let a = apeluri.clone();
        ui.on_testeaza(move |sursa| a.borrow_mut().push(format!("testeaza{sursa}")));
        let a = apeluri.clone();
        ui.on_anuleaza(move || a.borrow_mut().push("anuleaza".into()));
        let a = apeluri.clone();
        ui.on_ignora_recenta(move |i| a.borrow_mut().push(format!("ignora{i}")));
        let a = apeluri.clone();
        ui.on_ajutor(move || a.borrow_mut().push("ajutor".into()));
        let a = apeluri.clone();
        ui.on_deschide_instantaneu(move || a.borrow_mut().push("instantaneu".into()));
        let a = apeluri.clone();
        ui.on_alege_instantaneul(move |c| a.borrow_mut().push(format!("ales{c}")));

        ui.invoke_testeaza(true);
        ui.invoke_anuleaza();
        ui.invoke_ignora_recenta(2);
        ui.invoke_ajutor();
        ui.invoke_deschide_instantaneu();
        ui.invoke_alege_instantaneul("/x/y.json".into());
        assert_eq!(
            *apeluri.borrow(),
            [
                "testeazatrue",
                "anuleaza",
                "ignora2",
                "ajutor",
                "instantaneu",
                "ales/x/y.json"
            ]
        );
    }

    /// Etapa 17: bifa „Aceeasi conexiune", randurile din cele doua liste de
    /// baze si Setari, apasate cu mouse-ul, la 1440x900 (scara 1). Baza
    /// martorului din lista modificatei nu raspunde la clic.
    #[test]
    fn conectarea_noua_raspunde_la_clicuri() {
        use model_conectare::{Conectare, Parte, StareConexiune};
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        use std::rc::Rc;

        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        c.sursa = Parte {
            server: "SRV-DEV".into(),
            baza: "Dev".into(),
            baze: vec!["Dev".into(), "Prod".into(), "Test".into()],
            stare: StareConexiune::Conectat("conectat".into()),
            auth_windows: true,
            ..Parte::default()
        };
        c.sincronizeaza();
        c.alege_baza_modificata("Prod");
        incarca_conectare(&ui, &c);
        assert!(ui.get_aceeasi_conexiune());
        assert_eq!(ui.get_baza_blocata(), "Dev");
        ui.show().expect("fereastra se arata");
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));

        let apeluri: Rc<RefCell<Vec<String>>> = Rc::default();
        let a = apeluri.clone();
        ui.on_baza_schimbata(move |sursa, t| a.borrow_mut().push(format!("baza {sursa} {t}")));
        let a = apeluri.clone();
        ui.on_aceeasi_conexiune_comutata(move || a.borrow_mut().push("bifa".into()));
        let a = apeluri.clone();
        ui.on_schimba_certificatul(move || a.borrow_mut().push("certificat".into()));

        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // al doilea rand din lista martorului, apoi primul si al treilea din
        // a modificatei (primul e chiar martorul: nu raspunde)
        clic(300.0, 323.0);
        clic(1000.0, 289.0);
        clic(1000.0, 357.0);
        clic(1320.0, 105.0);
        assert_eq!(
            *apeluri.borrow(),
            ["baza true Prod", "baza false Test", "bifa"]
        );

        // Setarile nu se mai deschid din antet (2026-12-07: existau si in
        // bara laterala, deci in doua locuri). Antetul nu mai are nicio
        // legatura in afara instantaneului: niciun clic pe banda de sus nu
        // mai deschide panoul.
        assert!(!ui.get_arata_setarile());
        assert!(
            !(900..1440).step_by(4).any(|x| {
                clic(x as f32, 30.0);
                ui.get_arata_setarile()
            }),
            "nicio legatura „Setari” in antet: randul din bara o deschide"
        );
        // panoul se deschide de unde il deschide bara laterala, adica din
        // Rust; de acolo incolo „Schimba" lui trebuie sa mearga
        ui.set_arata_setarile(true);
        // de la mijloc in jos: un clic in afara ferestrei mici o inchide
        let apasat = (440..520).step_by(4).any(|y| {
            clic(945.0, y as f32);
            apeluri.borrow().last().is_some_and(|x| x == "certificat")
        });
        assert!(apasat, "„Schimba” din Setari schimba certificatul");
    }

    /// Butonul „Compara" exista si raspunde la clic, la toate rezolutiile
    /// cerute de `STARE.md`; cat lipseste ceva, clicul nu porneste nimic.
    /// Pe 2026-12-07 (3d12861) blocul lui a fost sters odata cu tabul
    /// Sesiuni si nimic n-a cazut: compararea mai pornea doar cu Ctrl+Enter.
    /// Butonul se cauta pe verticala, nu la o coordonata fixa: ecranul se mai
    /// muta. Din redesign-ul A (2026-12-09) sta in bara de jos, la dreapta,
    /// deci linia cautarii e la 100 px de marginea dreapta.
    #[test]
    fn butonul_compara_exista_si_porneste_compararea() {
        use model_conectare::{Conectare, Parte, StareConexiune};
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::Cell;
        use std::rc::Rc;

        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        c.sursa = Parte {
            server: "SRV-DEV".into(),
            baza: "Dev".into(),
            baze: vec!["Dev".into(), "Prod".into()],
            stare: StareConexiune::Conectat("conectat".into()),
            auth_windows: true,
            ..Parte::default()
        };
        c.sincronizeaza();
        c.alege_baza_modificata("Prod");
        incarca_conectare(&ui, &c);
        assert_eq!(ui.get_ce_lipseste(), "", "formularul e complet");
        ui.show().expect("fereastra se arata");

        let comparari = Rc::new(Cell::new(0));
        let n = comparari.clone();
        ui.on_compara(move || n.set(n.get() + 1));
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        for (latime, inaltime) in [(1440u32, 900u32), (1366, 768), (1024, 768)] {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            ui.set_ce_lipseste("".into());
            comparari.set(0);
            let gasit = (0..inaltime).step_by(4).any(|y| {
                clic(latime as f32 - 100.0, y as f32);
                comparari.get() > 0
            });
            assert!(gasit, "{latime}x{inaltime}: niciun buton „Compara”");

            // cat lipseste ceva, acelasi drum de clicuri nu compara
            ui.set_ce_lipseste("alege baza".into());
            comparari.set(0);
            for y in (0..inaltime).step_by(4) {
                clic(latime as f32 - 100.0, y as f32);
            }
            assert_eq!(
                comparari.get(),
                0,
                "{latime}x{inaltime}: a comparat incomplet"
            );
        }
    }

    /// Ecranul de comparare offline: cele doua surse de pe fiecare parte
    /// („Fisier .sql", „Instantaneu .json") si alegerea obiectului din
    /// instantaneu. Butoanele se cauta, nu se scriu la coordonate: ecranul
    /// se mai muta.
    #[test]
    fn ecranul_offline_are_cele_doua_surse_pe_fiecare_parte() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        use std::rc::Rc;

        let ui = fereastra_offline();
        ui.show().expect("fereastra se arata");
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));

        let apeluri: Rc<RefCell<Vec<String>>> = Rc::default();
        let a = apeluri.clone();
        ui.on_incarca_sql(move |after| a.borrow_mut().push(format!("sql {after}")));
        let a = apeluri.clone();
        ui.on_incarca_instantaneu(move |after| a.borrow_mut().push(format!("instantaneu {after}")));
        let a = apeluri.clone();
        ui.on_alege_obiectul(move |i| a.borrow_mut().push(format!("obiect {i}")));

        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // randul cu etichetele si butoanele e deasupra casetelor de cod; se
        // baleiaza pe x si pe y, pe fiecare jumatate, pana raspunde fiecare
        // buton: coordonatele exacte se muta la orice schimbare de antet
        let gaseste = |de_la: u32, pana: u32, ce: &str| -> bool {
            (de_la..pana).step_by(6).any(|x| {
                (60..190).step_by(4).any(|y| {
                    clic(x as f32, y as f32);
                    apeluri.borrow().last().is_some_and(|u| u == ce)
                })
            })
        };
        assert!(gaseste(30, 710, "sql false"), "butonul de fisier pe Before");
        assert!(
            gaseste(30, 710, "instantaneu false"),
            "butonul de instantaneu pe Before"
        );
        assert!(gaseste(730, 1410, "sql true"), "butonul de fisier pe After");
        assert!(
            gaseste(730, 1410, "instantaneu true"),
            "butonul de instantaneu pe After"
        );

        // lista obiectelor unui instantaneu: clicul pe un rand da indicele lui
        let obiecte: Vec<slint::SharedString> = ["A · dbo.p", "A · dbo.q", "B · dbo.p"]
            .iter()
            .map(|x| slint::SharedString::from(*x))
            .collect();
        ui.set_obiecte(slint::ModelRc::new(slint::VecModel::from(obiecte)));
        ui.set_alege_obiect(true);
        apeluri.borrow_mut().clear();
        let ales = (260..640).step_by(6).any(|y| {
            clic(720.0, y as f32);
            apeluri.borrow().last().is_some_and(|u| u == "obiect 1")
        });
        assert!(ales, "al doilea rand din lista da indicele 1");
    }

    /// Progresul compararii si etichetele serverelor gasite ajung pe ecran.
    #[test]
    fn progresul_si_etichetele_serverelor_ajung_in_fereastra() {
        use model_conectare::{Conectare, ServerGasit};
        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        c.sursa.server = "SRV".into();
        c.sursa.servere_gasite = vec![
            ServerGasit {
                nume: "SRV01".into(),
                implicita: true,
                cluster: false,
            },
            ServerGasit {
                nume: "SRV02\\SQL2019".into(),
                implicita: false,
                cluster: true,
            },
        ];
        c.baza.baze = vec!["C1".into(), "C2".into(), "C3".into()];
        c.baza.comuta_baza("C1");
        c.baza.comuta_baza("C3");
        incarca_conectare(&ui, &c);

        let g = ui.get_sursa().servere_gasite;
        assert_eq!(g.row_count(), 2);
        assert!(g.row_data(0).unwrap().implicita && !g.row_data(0).unwrap().cluster);
        assert!(g.row_data(1).unwrap().cluster);
        // bifele si eticheta bazelor
        let b = ui.get_baza();
        assert_eq!(b.eticheta_baze, "C1, C3");
        let bifate: Vec<bool> = b.alese.iter().collect();
        assert_eq!(bifate, [true, false, true]);
    }

    /// Eticheta bazelor se scurteaza cand sunt multe: un sir lung ar iesi
    /// din camp.
    #[test]
    fn eticheta_bazelor_se_scurteaza_la_mai_mult_de_doua() {
        use model_conectare::Parte;
        let mut p = Parte::default();
        assert_eq!(eticheta_baze(&p, texte::Limba::Romana), "");
        p.baza = "C1".into();
        assert_eq!(eticheta_baze(&p, texte::Limba::Romana), "C1");
        p.alese = vec!["C1".into(), "C2".into()];
        assert_eq!(eticheta_baze(&p, texte::Limba::Romana), "C1, C2");
        p.alese.push("C3".into());
        assert_eq!(eticheta_baze(&p, texte::Limba::Romana), "3 baze");
    }

    fn fereastra_offline() -> FereastraOffline {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraOffline::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        ui
    }

    fn fereastra_conectare() -> FereastraConectare {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraConectare::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        ui
    }

    /// 15 F: ecranul spune cand martorul si modificata sunt pe aceeasi
    /// instanta, si cand cautarea in retea inca ruleaza.
    #[test]
    fn conectarea_spune_aceeasi_instanta_si_cautarea_in_curs() {
        use model_conectare::{Conectare, StareConexiune};
        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        // doua conexiuni scrise separat, care se dovedesc aceeasi instanta
        c.aceeasi_conexiune = false;
        c.sursa.server = "srv-prod.firma.local".into();
        c.baza.server = "SRV-PROD,1433".into();
        incarca_conectare(&ui, &c);
        assert!(ui.get_nota_instanta().contains("aceeasi instanta"));
        c.baza.server = "SRV-TEST".into();
        c.sursa.stare = StareConexiune::SeCauta;
        incarca_conectare(&ui, &c);
        assert_eq!(ui.get_nota_instanta(), "");
        assert_eq!(ui.get_sursa().stare, "se cauta servere in retea…");
        assert_eq!(ui.get_sursa().fel_stare, 1, "ca o operatie in curs");
    }

    #[test]
    fn banda_scriptului_ajunge_in_lista() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w)));
        let ui = FereastraLista::new().expect("fereastra de test");
        incarca_banda_script(
            &ui,
            &[("dbo.T: INSERT".into(), 0), ("linia 3: cade".into(), 1)],
        );
        assert_eq!(ui.get_banda_script().row_count(), 2);
        assert_eq!(ui.get_banda_script().row_data(1).unwrap().fel, 1);
        incarca_banda_script(&ui, &[]);
        assert_eq!(ui.get_banda_script().row_count(), 0);
    }

    /// Etapa 36: in Kit SQL, Before e doar baza, pe conexiunea de la
    /// Conexiuni, iar After e scriptul.
    #[test]
    fn kit_sql_arata_serverul_before_si_scriptul_after() {
        use model_conectare::{Conectare, StareConexiune};
        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        c.kit = true;
        c.sursa.server = "srv-prod".into();
        c.sursa.stare = StareConexiune::Conectat("conectat".into());
        incarca_conectare(&ui, &c);
        assert!(ui.get_kit());
        assert_eq!(ui.get_kit_subtitlu_before(), "srv-prod");
        assert_eq!(ui.get_sursa().rol, "baza de acum");
        assert_eq!(ui.get_ce_lipseste(), "alege baza Before");
        incarca_kit(
            &ui,
            &KitAfisat {
                script: "deploy.sql".into(),
                obiecte: vec![("dbo.p".into(), "DROP".into(), "3".into(), 2)],
                buton: "Compara 1 obiecte".into(),
                ..KitAfisat::default()
            },
        );
        assert_eq!(ui.get_kit_script(), "deploy.sql");
        assert_eq!(ui.get_kit_obiecte().row_data(0).unwrap().fel, 2);
        assert_eq!(ui.get_kit_buton(), "Compara 1 obiecte");
        c.kit = false;
        incarca_conectare(&ui, &c);
        assert!(!ui.get_kit());
    }

    #[test]
    fn ecranul_de_conectare_spune_ce_lipseste_si_nu_arata_parola() {
        use model_conectare::{Acreditari, Conectare, Parte, StareConexiune};
        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        incarca_conectare(&ui, &c);
        assert_eq!(ui.get_ce_lipseste(), "completeaza serverul pentru Before");

        c.sursa = Parte {
            server: "SRV-DEV".into(),
            acreditari: Acreditari::noi("deploy_ro", "parola-secreta"),
            baza: "CharismaDev".into(),
            baze: vec!["CharismaDev".into(), "Altceva".into()],
            stare: StareConexiune::Conectat("conectat · 21.204 obiecte".into()),
            auth_windows: false,
            servere_gasite: vec![
                model_conectare::ServerGasit {
                    nume: "SRV-DEV\\SQL2019".into(),
                    implicita: false,
                    cluster: true,
                },
                model_conectare::ServerGasit::nou("SRV-PROD"),
            ],
            alese: Vec::new(),
        };
        c.baza = Parte {
            server: "SRV-PROD".into(),
            baza: "CharismaProd".into(),
            baze: vec!["CharismaProd".into()],
            stare: StareConexiune::Conectat("conectat".into()),
            auth_windows: true,
            ..Parte::default()
        };
        incarca_conectare(&ui, &c);
        assert_eq!(ui.get_ce_lipseste(), "", "se poate compara");
        assert_eq!(ui.get_sursa().utilizator, "deploy_ro");
        assert!(
            !ui.get_sursa().parola.contains("parola-secreta"),
            "parola nu ajunge in fereastra"
        );
        assert_eq!(ui.get_sursa().fel_stare, 2);
        // ce a gasit cautarea in retea ajunge in lista de sub camp, filtrata
        // de ce scrie in camp („SRV-DEV" -> doar SRV-DEV\SQL2019, etapa 33)
        assert_eq!(ui.get_sursa().servere_total, 2);
        assert_eq!(ui.get_sursa().servere_gasite.row_count(), 1);
        assert_eq!(ui.get_baza().servere_gasite.row_count(), 0);
        assert_eq!(ui.get_baza().baza, "CharismaProd");
    }

    /// F-A1 din `cercetare/audit-qa-2026-11-18.md`: `editeaza-mod` nu se
    /// inchidea la schimbarea obiectului. Campul `TextInput` isi rupe
    /// legatura cu modelul la prima tasta, deci dupa „›" arata tot textul
    /// obiectului dinainte, iar „Salveaza" il punea pe obiectul nou.
    #[test]
    fn editarea_de_mana_se_inchide_la_schimbarea_obiectului() {
        let ui = fereastra();
        let model = model_de_proba();
        let antet = |id: &'static str, nume: &'static str| AntetEditor {
            id,
            schema: "dbo",
            nume,
            tip: "procedura",
            sursa_baza: "Dev",
            sursa_server: "srv-dev",
            tinta_baza: "Prod",
            tinta_server: "srv-prod",
            stare_obiecte: "obiectul 1 din 2 nerevizuite",
            revizuit: false,
            in_plan: false,
            generatie: None,
        };
        incarca_editor(&ui, &antet("Prod/dbo.pA", "pA"), &model);
        assert_eq!(ui.get_obiect_id(), "Prod/dbo.pA");
        // omul apasa „Editeaza" si scrie
        ui.set_editeaza_mod(true);
        // acelasi obiect, o redesenare: editarea continua
        incarca_editor(&ui, &antet("Prod/dbo.pA", "pA"), &model);
        assert!(ui.get_editeaza_mod(), "o redesenare nu intrerupe editarea");
        // alt obiect: editarea de mana nu se duce cu el
        incarca_editor(&ui, &antet("Prod/dbo.pB", "pB"), &model);
        assert!(
            !ui.get_editeaza_mod(),
            "editarea de mana trebuie sa se inchida la alt obiect"
        );
        assert_eq!(ui.get_obiect_id(), "Prod/dbo.pB");

        // ce s-a tastat nu se pierde: pleaca la salvare, cu cheia obiectului
        // de dinainte (auditul 2026-11-23)
        let salvate = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let s2 = salvate.clone();
        ui.on_salveaza_textul(move |id, t| s2.borrow_mut().push((id.to_string(), t.to_string())));
        ui.set_editeaza_mod(true);
        ui.set_text_in_lucru("CREATE PROC dbo.pB AS SELECT 'tastat'".into());
        incarca_editor(&ui, &antet("Prod/dbo.pA", "pA"), &model);
        slint::platform::update_timers_and_animations();
        assert_eq!(
            *salvate.borrow(),
            [(
                "Prod/dbo.pB".to_string(),
                "CREATE PROC dbo.pB AS SELECT 'tastat'".to_string()
            )]
        );
        assert!(ui.get_text_in_lucru().is_empty());

        // Esc, cat se scrie de mana, renunta la editare si **nu** pleaca din
        // ecran: inainte urca la `inapoi-lista`, cu textul nesalvat
        ui.show().expect("fereastra se arata");
        ui.invoke_focus_taste();
        let plecat = std::rc::Rc::new(std::cell::Cell::new(false));
        let p2 = plecat.clone();
        ui.on_inapoi_lista(move || p2.set(true));
        ui.set_editeaza_mod(true);
        apasa(&ui, "\u{1b}");
        assert!(!ui.get_editeaza_mod(), "Esc inchide editarea de mana");
        assert!(!plecat.get(), "Esc nu pleaca din editor cat se scrie");
        // a doua apasare, fara editare, pleaca din editor ca pana acum
        apasa(&ui, "\u{1b}");
        assert!(plecat.get());
    }

    /// F-A2 din `cercetare/audit-qa-2026-11-18.md`: campurile din conectare nu
    /// mai urmau modelul dupa prima tasta (legatura `text: root.text` se rupe
    /// la editare). Deci dupa „Inverseaza" modelul se schimba, campurile arata
    /// vechile valori, si comparai — si deployai — in directia opusa celei de
    /// pe ecran.
    ///
    /// Testul scrie cu tastatura, apoi schimba modelul, apoi scrie din nou:
    /// ce raporteaza `server-schimbat` arata ce era in camp.
    #[test]
    fn campurile_din_conectare_urmeaza_modelul_si_dupa_ce_s_a_scris_in_ele() {
        use model_conectare::{Conectare, Parte};
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        use std::rc::Rc;

        let ui = fereastra_conectare();
        let mut c = Conectare::noua();
        c.sursa = Parte {
            server: "SRV-DEV".into(),
            ..Parte::default()
        };
        c.baza = Parte {
            server: "SRV-PROD".into(),
            ..Parte::default()
        };
        incarca_conectare(&ui, &c);
        ui.show().expect("fereastra se arata");
        // fereastra de test n-are dimensiune; fara una, aranjarea e degenerata
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));

        // ce a ajuns in model, de la camp
        let scris: Rc<RefCell<Vec<(bool, String)>>> = Rc::default();
        let sc = scris.clone();
        ui.on_server_schimbat(move |sursa, t| sc.borrow_mut().push((sursa, t.to_string())));

        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        let tasteaza = |t: &str| {
            let t: SharedString = t.into();
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };

        // unde e campul serverului sursa nu se scrie de mana: se cauta, cu
        // clicuri pe coloana din stanga si o tasta de proba. Cautarea
        // incepe **sub antet**: de cand marca a plecat de acolo (bara
        // laterala o poarta), taburile Conectare / Sesiuni stau in stanga,
        // iar un clic orb in banda de sus ar schimba tabul.
        let gasit = (70..800)
            .step_by(4)
            .map(|y| y as f32)
            .find(|&y| {
                clic(450.0, y);
                tasteaza("x");
                let gasit = scris
                    .borrow()
                    .last()
                    .is_some_and(|(sursa, t)| *sursa && t.contains('x'));
                scris.borrow_mut().clear();
                gasit
            })
            .is_some();
        assert!(
            gasit,
            "campul serverului sursa trebuie sa primeasca tastele"
        );

        // „Inverseaza": modelul se schimba sub cursorul ramas in camp
        std::mem::swap(&mut c.sursa, &mut c.baza);
        incarca_conectare(&ui, &c);
        tasteaza("1");
        let raportat = scris.borrow().last().cloned().expect("campul a raportat");
        assert!(
            raportat.1.contains("SRV-PROD"),
            "campul trebuie sa arate valoarea de acum din model, nu pe cea de dinainte: {:?}",
            raportat.1
        );

        // Campul de parola nu se rescrie din model: acolo modelul da doar
        // buline cat lungimea parolei, si rescris cu ele prima tasta de dupa
        // ar trimite bulinele ca parola.
        let parole: Rc<RefCell<Vec<(bool, String)>>> = Rc::default();
        let pa = parole.clone();
        ui.on_parola_schimbata(move |sursa, t| pa.borrow_mut().push((sursa, t.to_string())));
        let mut gasit = false;
        for x in [160.0f32, 360.0, 560.0, 760.0, 960.0] {
            // tot sub antet, din acelasi motiv
            for y in (70..800).step_by(4).map(|y| y as f32) {
                clic(x, y);
                tasteaza("s");
                gasit = parole.borrow().last().is_some_and(|(sursa, _)| *sursa);
                parole.borrow_mut().clear();
                if gasit {
                    break;
                }
            }
            if gasit {
                break;
            }
        }
        assert!(
            gasit,
            "campul parolei pentru martor trebuie sa primeasca tastele"
        );
        // modelul raspunde cu buline (parola exista acum)
        c.sursa.acreditari = model_conectare::Acreditari::noi("u", "s");
        incarca_conectare(&ui, &c);
        tasteaza("e");
        let ultima = parole.borrow().last().cloned().expect("campul a raportat");
        assert!(
            !ultima.1.contains('\u{2022}'),
            "bulinele din model nu au voie sa ajunga parola: {:?}",
            ultima.1
        );
    }

    /// V10 din `cercetare/audit-qa-2026-11-18.md`: liniile mai lungi decat
    /// panoul erau taiate fara elipsa, fara derulare si fara impachetare —
    /// o diferenta la coloana 90 era invizibila intr-o unealta de diff.
    #[test]
    fn aceeasi_generatie_a_modelului_pastreaza_derularea() {
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1024, 768));
        let lunga = format!("SELECT {} FROM t", "coloana_cu_nume_lung, ".repeat(20));
        let a = format!("CREATE PROC dbo.p AS\n{lunga} WHERE a = 1");
        let b = format!("CREATE PROC dbo.p AS\n{lunga} WHERE a = 2");
        let model = model_editor::construieste(&a, &b);
        let incarca = |generatie: u64, revizuit: bool| {
            incarca_editor(
                &ui,
                &AntetEditor {
                    id: "Prod/dbo.p",
                    schema: "dbo",
                    nume: "p",
                    tip: "procedura",
                    sursa_baza: "Dev",
                    sursa_server: "srv",
                    tinta_baza: "Prod",
                    tinta_server: "srv",
                    stare_obiecte: "",
                    revizuit,
                    in_plan: false,
                    generatie: Some(generatie),
                },
                &model,
            );
        };
        incarca(1, false);
        ui.show().expect("fereastra se arata");
        ui.set_derulare_x(120.0);
        // C6: o bifa (acelasi model) nu arunca derularea
        incarca(1, true);
        assert_eq!(ui.get_derulare_x(), 120.0);
        assert!(ui.get_revizuit(), "antetul se actualizeaza totusi");
        // un model nou (alt text) incepe de la stanga
        incarca(2, true);
        assert_eq!(ui.get_derulare_x(), 0.0);
    }

    /// Etapa 33, B: transpunerea unui bloc (sau Aplica / Anuleaza /
    /// Plaseaza) reface randurile aceluiasi obiect; vederea nu sare in capul
    /// paginii si nici la alta diferenta, ramane unde a lucrat omul. Alt
    /// obiect porneste, ca inainte, de la diferenta lui.
    #[test]
    fn transpunerea_pastreaza_derularea_pe_acelasi_obiect() {
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1366, 768));
        // 300 de linii, o diferenta la fiecare 30
        let linii = |schimbate: &[usize]| {
            let mut t = String::from("CREATE PROC dbo.p AS\n");
            for i in 0..300 {
                if i % 30 == 15 && schimbate.contains(&i) {
                    t.push_str(&format!("SELECT {i} AS schimbat\n"));
                } else {
                    t.push_str(&format!("SELECT {i} AS linie\n"));
                }
            }
            t
        };
        let toate: Vec<usize> = (0..300).filter(|i| i % 30 == 15).collect();
        let a = linii(&toate);
        let b = linii(&[]);
        let incarca = |id: &str, model: &model_editor::ModelEditor, generatie: u64, dif: usize| {
            incarca_editor(
                &ui,
                &AntetEditor {
                    id,
                    schema: "dbo",
                    nume: "p",
                    tip: "procedura",
                    sursa_baza: "Dev",
                    sursa_server: "srv",
                    tinta_baza: "Prod",
                    tinta_server: "srv",
                    stare_obiecte: "",
                    revizuit: false,
                    in_plan: false,
                    generatie: Some(generatie),
                },
                model,
            );
            incarca_editarea(
                &ui,
                &StareEditare {
                    omis: false,
                    editat: generatie > 1,
                    se_poate_anula: generatie > 1,
                    diferenta: dif,
                    ghidat: None,
                    text_sursa: "",
                    text_final: "",
                    salvat: "",
                    probleme: &[],
                },
            );
        };
        let m1 = model_editor::construieste(&a, &b);
        assert_eq!(m1.diferente.len(), 10);
        incarca("Prod/dbo.p", &m1, 1, 0);
        ui.show().expect("fereastra se arata");
        // omul a derulat la diferenta 6 si o transpune
        ui.invoke_mergi_la(6);
        let y = ui.get_derulare_y();
        assert!(y < -500.0, "s-a derulat in jos: {y}");
        // dupa transpunere: diferenta 6 nu mai e, raman 9; aplicatia tine
        // indicele 6 (acum urmatoarea)
        let m2 = model_editor::construieste(&a, &linii(&[toate[6]]));
        assert_eq!(m2.diferente.len(), 9);
        incarca("Prod/dbo.p", &m2, 2, 6);
        assert_eq!(ui.get_derulare_y(), y, "vederea ramane pe loc");
        assert_eq!(ui.get_diferenta_curenta(), 6, "diferenta curenta e marcata");
        // si dupa un cadru desenat (lista virtuala isi reface inaltimea)
        slint::platform::update_timers_and_animations();
        ui.window().request_redraw();
        assert_eq!(ui.get_derulare_y(), y);
        // Anuleaza: inapoi la modelul cu 10, tot pe loc
        incarca("Prod/dbo.p", &m1, 3, 6);
        assert_eq!(ui.get_derulare_y(), y);
        // alt obiect: de la diferenta lui, ca inainte
        incarca("Prod/dbo.q", &m1, 4, 0);
        assert!(ui.get_derulare_y() > y, "alt obiect porneste de sus");
    }

    #[test]
    fn liniile_lungi_se_pot_derula_pe_orizontala() {
        let ui = fereastra();
        ui.window().set_size(slint::PhysicalSize::new(1024, 768));
        let lunga = format!("SELECT {} FROM t", "coloana_cu_nume_lung, ".repeat(20));
        let a = format!("CREATE PROC dbo.p AS\n{lunga} WHERE a = 1");
        let b = format!("CREATE PROC dbo.p AS\n{lunga} WHERE a = 2");
        // derularea pe orizontala e a modului fara wrap (wrap-ul e pornit
        // implicit din 2026-11-25)
        ui.set_impacheteaza(false);
        let model = model_editor::construieste(&a, &b);
        incarca_editor(
            &ui,
            &AntetEditor {
                id: "Prod/dbo.p",
                schema: "dbo",
                nume: "p",
                tip: "procedura",
                sursa_baza: "Dev",
                sursa_server: "srv",
                tinta_baza: "Prod",
                tinta_server: "srv",
                stare_obiecte: "obiectul 1 din 1 nerevizuite",
                revizuit: false,
                in_plan: false,
                generatie: None,
            },
            &model,
        );
        ui.show().expect("fereastra se arata");
        ui.invoke_focus_taste();
        assert!(
            ui.get_latime_continut() > 1024.0,
            "linia de proba e mai lata decat ecranul: {}",
            ui.get_latime_continut()
        );
        assert!(
            ui.get_derulare_maxima() > 0.0,
            "deci se poate derula: {}",
            ui.get_derulare_maxima()
        );
        assert_eq!(ui.get_derulare_x(), 0.0, "incepe de la stanga");

        // Shift + sageti deruleaza, si nu trece de capete
        let cu_shift = |tasta: slint::platform::Key| {
            use slint::platform::WindowEvent;
            let t: SharedString = tasta.into();
            ui.window().dispatch_event(WindowEvent::KeyPressed {
                text: slint::platform::Key::Shift.into(),
            });
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
            ui.window().dispatch_event(WindowEvent::KeyReleased {
                text: slint::platform::Key::Shift.into(),
            });
        };
        cu_shift(slint::platform::Key::RightArrow);
        let dupa = ui.get_derulare_x();
        assert!(dupa > 0.0, "s-a derulat spre dreapta: {dupa}");
        cu_shift(slint::platform::Key::LeftArrow);
        assert_eq!(ui.get_derulare_x(), 0.0, "si inapoi");
        cu_shift(slint::platform::Key::LeftArrow);
        assert_eq!(ui.get_derulare_x(), 0.0, "nu trece de margine");
        for _ in 0..200 {
            cu_shift(slint::platform::Key::RightArrow);
        }
        assert_eq!(
            ui.get_derulare_x(),
            ui.get_derulare_maxima(),
            "nici de cealalta margine"
        );
        // un obiect fara linii lungi nu are ce derula
        let scurt = model_editor::construieste("SELECT 1", "SELECT 2");
        let ui2 = fereastra();
        ui2.window().set_size(slint::PhysicalSize::new(1024, 768));
        incarca_editor(
            &ui2,
            &AntetEditor {
                id: "Prod/dbo.q",
                schema: "dbo",
                nume: "q",
                tip: "procedura",
                sursa_baza: "Dev",
                sursa_server: "srv",
                tinta_baza: "Prod",
                tinta_server: "srv",
                stare_obiecte: "",
                revizuit: false,
                in_plan: false,
                generatie: None,
            },
            &scurt,
        );
        assert_eq!(ui2.get_derulare_maxima(), 0.0);
    }

    /// Etapa 19: linia se rupe dupa un spatiu, iar o bucata care trece de
    /// margine se taie cu culoarea ei;
    /// Legatura din canal se deseneaza pe randuri **afisate**: plierea si
    /// wrap-ul muta indicii, iar o legatura calculata pe randurile modelului
    /// ar arata spre alt loc decat cel desenat.
    #[test]
    fn legatura_din_canal_arata_spre_randul_afisat() {
        let martor = concat!(
            "CREATE PROC p AS\n\nSELECT 1\n\nSELECT 2\n\nSELECT 3\n\n",
            "EXEC dbo.doar_in_martor @x = 1\n\nSELECT 4"
        );
        let tinta = "CREATE PROC p AS\n\nSELECT 1\n\nSELECT 2\n\nSELECT 3\n\nSELECT 4";
        let model = model_editor::construieste(martor, tinta);
        for pliat in [false, true] {
            let (randuri, start, tinte) =
                randuri_ui_cu_tinte(&model, pliat, false, texte::Limba::Romana, None);
            // locul unde vine blocul fara corespondent e chiar in dreptul lui
            // (etapa 23): legatura e dreapta, pe acelasi rand afisat
            let f = randuri
                .iter()
                .position(|r| r.fantoma)
                .unwrap_or_else(|| panic!("pliat={pliat}: locul de inserare lipseste"));
            let k = randuri[f].diferenta;
            assert!(k >= 0, "pliat={pliat}: randul locului e al diferentei");
            assert_eq!(start[k as usize], f as i32, "pliat={pliat}");
            assert_eq!(
                tinte[k as usize].0, f as i32,
                "pliat={pliat}: tinta in dreptul ei"
            );
            assert!(randuri[f].inserare && randuri[f].dr_nr.is_empty());
            // celelalte legaturi cad pe randuri cu ceva in dreapta
            for (k, &(a, z)) in tinte.iter().enumerate() {
                if a < 0 {
                    continue;
                }
                assert!(z > a && (z as usize) <= randuri.len(), "pliat={pliat}: {k}");
                let r = &randuri[a as usize];
                assert!(
                    r.fantoma || !r.dr_nr.is_empty(),
                    "pliat={pliat}: {k} pe un rand gol"
                );
            }
            assert!(start.iter().any(|&s| s >= 0));
        }
    }

    /// Pastila spune si unde ajunge blocul, nu doar ce e: altfel sageata din
    /// canal ramane o actiune despre care nu stii ce face.
    #[test]
    fn pastila_blocului_ajunge_in_randul_afisat() {
        let martor = "CREATE PROC p AS\n\nSELECT 1\n\nEXEC dbo.doar_aici @x = 1";
        let tinta = "CREATE PROC p(@a int) AS\n\nSELECT 1";
        let model = model_editor::construieste(martor, tinta);
        let (randuri, _) = randuri_ui(&model, false, false, texte::Limba::Romana, None);
        let etichete: Vec<&str> = randuri
            .iter()
            .filter(|r| !r.eticheta.is_empty())
            .map(|r| r.eticheta.as_str())
            .collect();
        assert!(
            etichete.iter().any(|e| e.contains("inlocuieste blocul")),
            "{etichete:?}"
        );
        assert!(
            etichete.iter().any(|e| e.contains("se insereaza")),
            "{etichete:?}"
        );
        assert!(randuri.iter().any(|r| r.fantoma), "lipseste randul fantoma");
    }

    /// tabul ocupa 4 coloane; fara wrap linia ramane intreaga.
    /// Proba pe Windows: un obiect identic se plia intr-un singur rand si nu
    /// i se vedea codul. Fara diferente nu se pliaza nimic.
    #[test]
    fn obiectul_identic_isi_arata_tot_codul() {
        let t = "CREATE PROC dbo.p AS\nSELECT 1\nSELECT 2\nSELECT 3\nSELECT 4";
        let model = model_editor::construieste(t, t);
        let (randuri, _) = randuri_ui(&model, true, false, texte::Limba::Romana, None);
        assert_eq!(randuri.len(), 5, "toate liniile, nu o pliere");
        assert!(randuri.iter().all(|r| r.fel == 0 && !r.st_nr.is_empty()));
        // cu o diferenta, plierea ramane (destule linii identice cat sa
        // treaca de cele 3 de context)
        let lung: String = (1..=12).map(|i| format!("\nSELECT {i}")).collect();
        let a = format!("CREATE PROC dbo.p AS{lung}");
        let model = model_editor::construieste(&a, &a.replace("SELECT 12", "SELECT 99"));
        let (randuri, _) = randuri_ui(&model, true, false, texte::Limba::Romana, None);
        assert!(
            randuri.iter().any(|r| r.fel == 1),
            "contextul identic se pliaza"
        );
    }

    #[test]
    fn linia_se_rupe_la_margine_cu_bucatile_ei() {
        let b = |t: &str, schimbat: bool| Bucata {
            text: t.into(),
            sintaxa: Sintaxa::Text,
            schimbat,
        };
        let linie = [
            b("SELECT ", false),
            b("coloana_lunga", true),
            b(" FROM t", false),
        ];
        let r = rupe_linia(&linie, Some(10));
        let texte: Vec<String> = r
            .iter()
            .map(|x| {
                x.iter()
                    .map(|b| b.text.as_str())
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .collect();
        // rupe dupa spatiu; cuvantul mai lung decat randul se taie la margine
        assert_eq!(texte, ["SELECT ", "coloana_lu", "nga| FROM t"]);
        assert!(r[1][0].schimbat, "bucata taiata isi pastreaza marcajul");
        assert_eq!(rupe_linia(&linie, None).len(), 1);
        assert_eq!(rupe_linia(&[], Some(10)).len(), 1, "linia goala e un rand");
        let tab = [b("\t\t\tx", false)];
        assert_eq!(
            rupe_linia(&tab, Some(10)).len(),
            2,
            "trei taburi = 12 coloane"
        );
    }

    /// Cu wrap, linia lunga continua pe randuri fara numar, iar partea mai
    /// scurta primeste randuri goale: stanga si dreapta raman aliniate, iar
    /// blocul diferentei le numara si pe ele.
    /// Eticheta blocului sta pe randul ei, imediat deasupra primului rand al
    /// blocului, o singura data; codul nu mai are eticheta peste el, nici pe
    /// randurile rupte de wrap (sesizat de Mihai: se suprapunea si se repeta).
    #[test]
    fn eticheta_e_pe_randul_ei_o_singura_data() {
        let a = format!("CREATE PROC dbo.p AS\nSELECT {} FROM t", "a, ".repeat(30));
        let b = format!("CREATE PROC dbo.p AS\nSELECT {} FROM u", "a, ".repeat(30));
        let model = model_editor::construieste(&a, &b);
        for wrap in [None, Some(20)] {
            let (r, start) = randuri_ui(&model, false, false, texte::Limba::Romana, wrap);
            let etichete: Vec<usize> = (0..r.len()).filter(|&i| r[i].fel == 2).collect();
            assert_eq!(etichete.len(), model.diferente.len(), "{wrap:?}");
            assert!(r
                .iter()
                .filter(|x| x.fel == 0)
                .all(|x| x.eticheta.is_empty()));
            for (k, &e) in etichete.iter().enumerate() {
                assert_eq!(e + 1, start[k] as usize, "deasupra blocului {k}");
                assert!(!r[e].eticheta.is_empty() && r[e].diferenta == -1);
            }
        }
    }

    /// Cutia blocului: incepe pe randul etichetei, cuprinde randurile de cod
    /// ale diferentei si se inchide pe ultimul; pe partea unde blocul are cod.
    #[test]
    fn cutia_blocului_incepe_la_eticheta_si_se_inchide_pe_ultimul_rand() {
        let a = format!("CREATE PROC dbo.p AS\nSELECT {} FROM t", "a, ".repeat(30));
        let b = format!("CREATE PROC dbo.p AS\nSELECT {} FROM u", "a, ".repeat(30));
        let model = model_editor::construieste(&a, &b);
        for wrap in [None, Some(20)] {
            let (r, start) = randuri_ui(&model, false, false, texte::Limba::Romana, wrap);
            for (k, &s) in start.iter().enumerate() {
                let s = s as usize;
                let eticheta = &r[s - 1];
                assert_eq!(eticheta.fel, 2);
                assert_eq!(eticheta.nr_diferenta, k as i32 + 1);
                assert!(
                    eticheta.cutie_st && eticheta.cutie_dr,
                    "modificat: ambele parti"
                );
                let ale_ei: Vec<usize> = (0..r.len())
                    .filter(|&i| r[i].fel == 0 && r[i].diferenta == k as i32)
                    .collect();
                assert!(ale_ei.iter().all(|&i| r[i].cutie_st && r[i].cutie_dr));
                let jos: Vec<usize> = ale_ei.iter().copied().filter(|&i| r[i].cutie_jos).collect();
                assert_eq!(
                    jos,
                    [*ale_ei.last().unwrap()],
                    "{wrap:?}: un singur capat, ultimul"
                );
            }
            assert!(r
                .iter()
                .filter(|x| x.diferenta < 0 && x.fel != 2)
                .all(|x| !x.cutie_st && !x.cutie_dr));
        }
    }

    #[test]
    fn wrapul_pastreaza_partile_aliniate() {
        let a = format!("CREATE PROC dbo.p AS\nSELECT {} FROM t", "a, ".repeat(30));
        let b = format!("CREATE PROC dbo.p AS\nSELECT {} FROM u", "a, ".repeat(30));
        let model = model_editor::construieste(&a, &b);
        let (fara, _) = randuri_ui(&model, false, false, texte::Limba::Romana, None);
        let (cu, start) = randuri_ui(&model, false, false, texte::Limba::Romana, Some(20));
        assert!(cu.len() > fara.len(), "linia lunga s-a rupt");
        let continuari: Vec<&RandUi> = cu.iter().filter(|r| r.continuare).collect();
        assert!(!continuari.is_empty());
        assert!(continuari
            .iter()
            .all(|r| r.st_nr.is_empty() && r.dr_nr.is_empty() && !r.inceput));
        assert!(continuari.iter().all(|r| !r.st_lipsa && !r.dr_lipsa));
        // diferenta incepe pe primul ei rand si isi numara continuarile
        let s = start[0] as usize;
        assert!(cu[s].inceput && !cu[s].continuare);
        let din_bloc = cu.iter().filter(|r| r.diferenta == 0).count() as i32;
        assert_eq!(cu[s].linii_bloc, din_bloc);
        // o parte fara linie ramane hasurata si pe continuari
        let model = model_editor::construieste(
            "SELECT 1",
            &format!("SELECT 1\nPRINT '{}'", "x".repeat(60)),
        );
        let (cu, _) = randuri_ui(&model, false, false, texte::Limba::Romana, Some(20));
        assert!(cu.iter().any(|r| r.continuare && r.st_lipsa && !r.dr_lipsa));
    }

    /// Dublu clicul pe un rand din lista: modelul trebuie sa ramana acelasi
    /// intre redesenari, altfel Slint recreeaza randul dupa primul clic.
    #[test]
    fn redesenarea_pastreaza_modelul_randurilor() {
        let ui = fereastra_lista();
        let mut lista = lista_de_proba();
        incarca_lista(&ui, &antet_lista(), &lista);
        let inainte = ui.get_randuri();
        lista.selecteaza(1);
        lista.comuta_revizuit(1);
        incarca_lista(&ui, &antet_lista(), &lista);
        let dupa = ui.get_randuri();
        assert!(inainte == dupa, "acelasi model: randurile nu se recreeaza");
        assert!(
            dupa.row_data(1).unwrap().revizuit,
            "dar datele s-au schimbat"
        );
        // alt numar de randuri: model nou, firesc
        lista.cauta("usp_Stoc");
        incarca_lista(&ui, &antet_lista(), &lista);
        assert_eq!(ui.get_randuri().row_count(), 1);
    }

    /// Harta (etapa 19, dupa macheta lui Mihai): se deschide cu butonul din
    /// bara si cu `h`, se inchide cu Esc, bula urmeaza mouse-ul, iar clicul
    /// pe un patrat ajunge la `clic-harta` cu obiectul lui. Totul prin mouse
    /// si tastatura adevarate: un `TouchArea` acoperit ar trece de `invoke_`.
    #[test]
    fn harta_se_deschide_cu_butonul_si_h_iar_clicul_pe_patrat_alege_obiectul() {
        use slint::platform::{Key, PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        let ui = fereastra_lista();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        let lista = lista_de_proba();
        incarca_lista(&ui, &antet_lista(), &lista);
        leaga_harta(&ui);
        ui.show().expect("fereastra se arata");
        let tasta = |t: SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        let muta = |x: f32, y: f32| {
            ui.window().dispatch_event(WindowEvent::PointerMoved {
                position: LogicalPosition::new(x, y),
            });
        };
        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            muta(x, y);
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };

        // `h` singur nu face nimic (se scrie in cautare); Ctrl+H o deschide,
        // cu un grup pe tip; Esc o inchide
        tasta("h".into());
        assert!(!ui.get_arata_harta(), "h fara Ctrl nu deschide harta");
        cu_ctrl(&ui, "h");
        assert!(ui.get_arata_harta(), "Ctrl+H deschide harta");
        let tipuri: std::collections::BTreeSet<String> =
            ui.get_randuri().iter().map(|r| r.tip.to_string()).collect();
        assert_eq!(ui.get_harta().row_count(), tipuri.len());
        tasta(Key::Escape.into());
        assert!(!ui.get_arata_harta(), "Esc inchide harta");

        // butonul din bara: pe randul al doilea al antetului (redesign-ul
        // A): randul filelor are 44 px + muchia, randul cautarii 52, deci
        // mijlocul lui e la ~71 px.
        let x = (600..1440)
            .step_by(4)
            .map(|x| x as f32)
            .find(|&x| {
                clic(x, 45.0 + 26.0);
                ui.get_arata_harta()
            })
            .expect("butonul Harta raspunde la clic");
        assert!(x > 600.0);

        // primul patrat al primului grup: bula, apoi clicul il alege
        let alese: Rc<RefCell<Vec<Option<usize>>>> = Rc::default();
        let a = alese.clone();
        let slab = ui.as_weak();
        ui.on_clic_harta(move |g, x, y| {
            let ui = slab.upgrade().expect("fereastra");
            a.borrow_mut().push(rand_din_harta(&ui, g, x, y));
        });
        let primul = ui.get_harta().row_data(0).expect("un grup");
        let asteptat = primul.randuri.row_data(0).expect("o celula") as usize;
        let y = (80..400)
            .map(|y| y as f32)
            .find(|&y| {
                muta(42.0, y);
                ui.get_bula() != ""
            })
            .expect("bula apare peste primul patrat");
        let r = &ui.get_randuri().row_data(asteptat).expect("randul");
        assert_eq!(ui.get_bula(), format!("{}.{}", r.schema, r.nume));
        clic(42.0, y + 2.0);
        assert_eq!(*alese.borrow(), [Some(asteptat)]);
        let _ = ui.hide();
    }
    /// Codurile de sortare din `.slint` (`global Sortare`) si `Ordine` sunt
    /// aceeasi lista. Daca una se muta si cealalta nu, clicul pe „Tip" ar
    /// sorta dupa linii, fara ca nimic sa cada.
    #[test]
    fn codurile_de_sortare_se_potrivesc() {
        use model_lista::Ordine;
        for o in [
            Ordine::Nume,
            Ordine::Tip,
            Ordine::Linii,
            Ordine::Scor,
            Ordine::DiferaIn,
            Ordine::Revizuire,
            Ordine::Deploy,
        ] {
            assert_eq!(ordine_din_cod(cod_ordine(o)), o, "dus-intors pentru {o:?}");
        }
        // un cod necunoscut nu da panica: cade pe sortarea implicita
        assert_eq!(ordine_din_cod(99), Ordine::Nume);
    }

    /// Coloanele noi din lista (Similar, Deploy) si starea barei de filtre
    /// vin din model, nu din desen.
    #[test]
    fn autofitul_tine_cont_si_de_cap_si_de_randuri() {
        use model_lista::Ordine;
        let mut lista = lista_de_proba();
        // capul „Baza" e scurt, dar numele bazei e lung
        let baza = latime_autofit(&lista, Ordine::Baza);
        assert!(baza > 80.0, "numele bazei nu incape: {baza}");
        // o coloana fara continut ramane cat capul ei
        let tip = latime_autofit(&lista, Ordine::Tip);
        assert!(tip > 20.0 && tip < baza, "{tip} vs {baza}");
        // pe o lista filtrata la zero ramane latimea capului
        lista.cauta("nu-exista");
        let gol = latime_autofit(&lista, Ordine::DiferaIn);
        assert!(gol > 20.0, "capul coloanei tot trebuie sa incapa: {gol}");
    }

    /// V9 din `cercetare/audit-qa-2026-11-18.md`: bifa „Revizuit" de pe un
    /// rand bifa alt obiect. `lista.slint` trimitea `comuta-revizuit(i)`, dar
    /// legatura din Rust ignora indicele si bifa randul **selectat**; clicul
    /// pe bifa nu selecteaza randul (TouchArea-ul bifei sta peste cel al
    /// randului). In plus `Bifa` isi scria singura `bifat`, deci randul arata
    /// bifat fara sa fie — si un rand reciclat de `ListView` arata apoi
    /// starea altui obiect.
    #[test]
    fn clicul_pe_rand_nu_bifeaza_nimic_doar_selecteaza_randul_lui() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        let ui = fereastra_lista();
        ui.window().set_size(slint::PhysicalSize::new(1440, 900));
        let rand = |nume: &str| RandListaUi {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "procedura".into(),
            litera: "M".into(),
            ..Default::default()
        };
        ui.set_randuri(ModelRc::new(VecModel::from(vec![
            rand("pA"),
            rand("pB"),
            rand("pC"),
        ])));
        ui.set_selectat(0);
        ui.show().expect("fereastra se arata");

        let bifate: Rc<RefCell<Vec<i32>>> = Rc::default();
        let b = bifate.clone();
        ui.on_comuta_revizuit(move |i| b.borrow_mut().push(i));
        let clicuri: Rc<RefCell<Vec<i32>>> = Rc::default();
        let c = clicuri.clone();
        ui.on_clic_rand(move |i| c.borrow_mut().push(i));

        let clic = |x: f32, y: f32| {
            let position = LogicalPosition::new(x, y);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        // primul rand: se cauta pe coloana „Obiect", ca in testul de panou
        let y0 = (0..900)
            .step_by(4)
            .map(|y| y as f32)
            .find(|&y| {
                clic(300.0, y);
                let gasit = clicuri.borrow().last() == Some(&0);
                clicuri.borrow_mut().clear();
                gasit
            })
            .expect("primul rand raspunde la clic");
        // Din 2026-11-25 lista nu mai bifeaza deloc (Mihai: „nu vreau sa
        // mearga sa modifici acele campuri din lista"): pe toata latimea
        // randului al treilea, inclusiv „Revizuit" si „Deploy", clicul
        // selecteaza randul lui si nu bifeaza nimic — nici alt rand.
        let randul = 2usize;
        let y = y0 + 34.0 * randul as f32 + 2.0;
        for x in (40..960).step_by(4) {
            clic(x as f32, y);
        }
        assert!(bifate.borrow().is_empty(), "{:?}", bifate.borrow());
        assert!(
            clicuri.borrow().iter().all(|&i| i == randul as i32),
            "{:?}",
            clicuri.borrow()
        );
        assert!(!clicuri.borrow().is_empty());
        assert!(!ui.get_randuri().row_data(randul).unwrap().revizuit);
    }

    /// Generatorul shell-ului (`build_shell.rs`) citeste declaratiile de pe
    /// radacina unui ecran, nu si pe cele din componentele interioare.
    #[test]
    fn generatorul_shell_citeste_radacina_ecranului() {
        use build_shell::{declaratii, tip_rust, Declaratie};
        let sursa = r#"component Alt inherits Rectangle {
    in property <int> nu-e-al-ecranului;
}
export component Ecran inherits Rectangle {
    in property <[RandUi]> randuri;
    out property <bool> arata: root.x > 0
        && true;
    in-out property <string> text: "a";
    callback ales(int, string /* nume */);
    pure callback masoara(string) -> length;
    public function mergi-la(i: int) {
        root.text = "b";
    }
    Rectangle {
        in property <int> nici-asta;
    }
}
"#;
        let d = declaratii(sursa, "Ecran");
        assert_eq!(
            d,
            vec![
                Declaratie::Proprietate("in".into(), "[RandUi]".into(), "randuri".into()),
                Declaratie::Proprietate("out".into(), "bool".into(), "arata".into()),
                Declaratie::Proprietate("in-out".into(), "string".into(), "text".into()),
                Declaratie::Apel(
                    "ales".into(),
                    vec!["int".into(), "string".into()],
                    String::new()
                ),
                Declaratie::Apel("masoara".into(), vec!["string".into()], "length".into()),
                Declaratie::Functie(
                    "mergi-la".into(),
                    vec![("i".into(), "int".into())],
                    String::new()
                ),
            ]
        );
        assert_eq!(tip_rust("[RandUi]"), "slint::ModelRc<RandUi>");
        assert_eq!(tip_rust("[string]"), "slint::ModelRc<slint::SharedString>");
        assert_eq!(tip_rust("length"), "f32");
        assert_eq!(tip_rust("duration"), "i64");
    }

    /// Fiecare ecran real are declaratii gasite de generator: un ecran fara
    /// ele ar insemna ca s-a schimbat antetul si shell-ul l-ar pierde.
    #[test]
    fn generatorul_gaseste_declaratiile_fiecarui_ecran() {
        for e in build_shell::ECRANE.iter() {
            let sursa = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("ui")
                    .join(e.fisier),
            )
            .expect("ecranul se citeste");
            let d = build_shell::declaratii(&sursa, e.componenta);
            // pragul e mic intentionat: masoara ca antetul mai e recunoscut,
            // nu cat de mare e ecranul. Meniul are 9 declaratii, „in curand"
            // 7; pana la 2026-11-28 pragul era 10 si ar fi taiat ecranele
            // mici fara niciun motiv.
            assert!(d.len() >= 5, "{}: {}", e.componenta, d.len());
        }
    }

    /// Un ecran care declara `activ` il primeste legat de ecranul vizibil, si
    /// unul care nu-l declara nu primeste nimic. Fara legatura asta, intrarea
    /// si-ar cere cadre pentru animatiile ambientale si cand e stinsa.
    #[test]
    fn ecranul_care_cere_activ_il_primeste_de_la_shell() {
        let cu: Vec<Vec<build_shell::Declaratie>> = build_shell::ECRANE
            .iter()
            .map(|e| {
                if e.prefix == "intrare" {
                    vec![build_shell::Declaratie::Proprietate(
                        "in".into(),
                        "bool".into(),
                        "activ".into(),
                    )]
                } else {
                    vec![]
                }
            })
            .collect();
        let s = build_shell::shell_slint("/ui", &[], &[], &cu);
        let numar = build_shell::ECRANE
            .iter()
            .find(|e| e.prefix == "intrare")
            .expect("intrarea e un ecran")
            .numar;
        assert!(
            s.contains(&format!("activ: root.ecran == {numar};")),
            "intrarea nu primeste `activ`:\n{s}"
        );
        assert_eq!(s.matches("activ: root.ecran").count(), 1);
        // acelasi generator, fara declaratie: nicio legatura
        let fara: Vec<Vec<build_shell::Declaratie>> =
            build_shell::ECRANE.iter().map(|_| vec![]).collect();
        assert!(!build_shell::shell_slint("/ui", &[], &[], &fara).contains("activ: root.ecran"));
    }

    /// Bara laterala ocupa loc doar pe ecranele de lucru **si** doar daca are
    /// zone: fara conditia pe lista, orice harness care deschide un ecran
    /// singur l-ar primi mutat cu 64 px la dreapta. Latimea vine din starea
    /// barii: 252 px lata, 64 px stransa.
    #[test]
    fn bara_laterala_ocupa_loc_doar_cu_zone_si_pe_ecranele_de_lucru() {
        let fara: Vec<Vec<build_shell::Declaratie>> =
            build_shell::ECRANE.iter().map(|_| vec![]).collect();
        let s = build_shell::shell_slint("/ui", &[], &[], &fara);
        assert!(
            s.contains(&format!(
                "bara-lat: root.zone-bara.length > 0 && root.ecran <= {} ? (root.bara-lata ? 252px : 64px) : 0px;",
                build_shell::ULTIMUL_ECRAN_DE_LUCRU
            )),
            "{s}"
        );
        // numai intrarea e dupa ultimul ecran de lucru: „in curand" e o zona
        // ca oricare alta si pastreaza bara
        for e in build_shell::ECRANE.iter() {
            assert_eq!(
                e.numar > build_shell::ULTIMUL_ECRAN_DE_LUCRU,
                e.prefix == "intrare",
                "{}",
                e.prefix
            );
        }
        assert!(s.contains("if root.bara-lat > 0px: BaraLaterala"));
        assert!(s.contains("x: root.bara-lat; y: root.titlu-h; width: root.width - root.bara-lat;"));
        // deschisa peste continut, bara se deseneaza mai lata decat locul pe
        // care-l ia din ecran — altfel continutul ar sari la fiecare apasare
        assert!(s.contains("property <length> bara-desen: root.bara-deschisa && !root.bara-lata ? 252px : root.bara-lat;"));
        assert!(s.contains("width: root.bara-desen;"));
        // bara de titlu proprie: fereastra n-are rama de sistem, deci
        // butoanele si marginile de redimensionare sunt ale noastre
        assert!(s.contains("no-frame: true;"), "{s}");
        assert!(s.contains("if root.bara-titlu: BaraTitlu"), "{s}");
        // marginile le trage sistemul (2026-12-14), doar cu bara de titlu
        assert!(
            s.contains("resize-border-width: root.bara-titlu ? root.margine-redimensionare : 0px;"),
            "{s}"
        );
        assert!(!s.contains("MargineFereastra"), "{s}");
        // stinsa, nu ia loc: capturile si harness-urile masoara ecranele
        assert!(s.contains("property <length> titlu-h: root.bara-titlu ? 30px : 0px;"));
    }

    /// Ajutorul, Configurarea si Despre se deschid si pe ecranele care n-au
    /// panouri proprii (editor, deploy, offline, sesiuni): stau in shell,
    /// peste ecranul vizibil, sunt modale la tastatura si Esc le inchide.
    /// Pana la K-UI-3 (auditul Kamikaze 2026-12-14) se aprindeau pe ecranul
    /// de conectare, ascuns, si sareau in fata abia la deconectare.
    #[test]
    fn dialogurile_din_bara_se_vad_pe_orice_ecran() {
        use slint::platform::{Key, WindowEvent};
        use std::cell::Cell;
        use std::rc::Rc;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let a = Aplicatie::new().expect("fereastra");
        aplica_tema(&a, Mod::Luminos);
        aplica_limba(&a, texte::Limba::default());
        a.window().set_size(slint::PhysicalSize::new(1440, 900));
        let e = EditorDiferente::din(&a);
        let inapoi = Rc::new(Cell::new(0));
        let i = inapoi.clone();
        e.on_inapoi_lista(move || i.set(i.get() + 1));
        a.show().expect("se arata");
        let deseneaza = || {
            w.request_redraw();
            let mut buf = vec![
                slint::platform::software_renderer::PremultipliedRgbaColor::default();
                1440 * 900
            ];
            w.draw_if_needed(|rd| {
                rd.render(&mut buf, 1440);
            });
        };
        a.set_ecran(EditorDiferente::ECRAN);
        deseneaza();
        let d = a.global::<Dialoguri>();
        let tasta = |t: SharedString| {
            a.window()
                .dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            a.window()
                .dispatch_event(WindowEvent::KeyReleased { text: t });
        };
        for (nume, deschide) in [
            ("ajutor", &(|| d.set_ajutor(true)) as &dyn Fn()),
            ("setari", &(|| d.set_setari(true)) as &dyn Fn()),
            ("despre", &(|| d.set_despre(true)) as &dyn Fn()),
        ] {
            deschide();
            deseneaza();
            tasta(Key::Escape.into());
            assert_eq!(inapoi.get(), 0, "{nume}: Esc a trecut la editor");
            assert!(
                !d.get_ajutor() && !d.get_setari() && !d.get_despre(),
                "{nume}: Esc il inchide"
            );
        }
        // inchis dialogul, tastele ajung iar la editor
        tasta(Key::Escape.into());
        assert_eq!(inapoi.get(), 1, "fara dialog, Esc intoarce la lista");
        // schimbarea ecranului inchide un dialog ramas deschis
        d.set_ajutor(true);
        deseneaza();
        a.set_ecran(FereastraLista::ECRAN);
        deseneaza();
        assert!(!d.get_ajutor(), "nu ramane agatat pe alt ecran");
    }

    /// Harta se aseaza pe latimea ecranului listei, nu a ferestrei: cu bara
    /// laterala lata (252 px), coloana din dreapta (triggerele) iesea din
    /// cartus si nu se putea vedea sau apasa (K-UI-9, auditul Kamikaze
    /// 2026-12-14).
    #[test]
    fn harta_incape_langa_bara_laterala() {
        use slint::Model;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let a = Aplicatie::new().expect("fereastra");
        aplica_tema(&a, Mod::Luminos);
        aplica_limba(&a, texte::Limba::default());
        a.set_zone_bara(std::rc::Rc::new(slint::VecModel::from(vec![ZonaUi::default()])).into());
        a.set_bara_lata(true);
        a.set_bara_titlu(true);
        a.window().set_size(slint::PhysicalSize::new(1440, 900));
        let ui = FereastraLista::din(&a);
        a.set_ecran(FereastraLista::ECRAN);
        a.show().expect("se arata");
        let o = |i: usize, tip: &str| model_lista::Obiect {
            nume: format!("obiect_{i}"),
            tip: tip.into(),
            stare: model_lista::Stare::Modificat,
            ..lista_de_proba().obiecte()[0].clone()
        };
        let mut obiecte = Vec::new();
        for (tip, cate) in [("P", 1500), ("V", 600), ("FN", 300), ("TR", 600)] {
            let start = obiecte.len();
            obiecte.extend((0..cate).map(|i| o(start + i, tip)));
        }
        incarca_lista(&ui, &antet_lista(), &model_lista::Lista::noua(obiecte));
        w.request_redraw();
        let mut buf =
            vec![slint::platform::software_renderer::PremultipliedRgbaColor::default(); 1440 * 900];
        w.draw_if_needed(|rd| {
            rd.render(&mut buf, 1440);
        });
        incarca_harta(&ui, None);
        let harta = ui.get_harta();
        assert_eq!(harta.row_count(), 4);
        // ecranul listei: 1440 - 252 (bara); cartusul ia 68 px din el
        let loc = 1440.0 - 252.0 - 68.0;
        for g in harta.iter() {
            assert!(
                g.x + g.latime <= loc + 0.5,
                "grupul {} se termina la {} px, cartusul are {loc}",
                g.titlu,
                g.x + g.latime
            );
        }
    }

    /// Marca din capul barii (logo-ul D, etapa 43): mouse-ul pe dala anunta
    /// Rust-ul, ca sa miste nucleul, si iesirea il anunta la fel — altfel
    /// ceasul nucleului ar ramane pornit si aplicatia ar redesena mereu.
    /// Cu bara stransa, zona care deschide bara acopera dala: hover-ul se
    /// citeste prin ea, iar clicul tot deschide bara.
    #[test]
    fn hover_pe_dala_marcii_porneste_si_opreste_nucleul() {
        use slint::platform::{PointerEventButton, WindowEvent};
        use slint::LogicalPosition;
        use std::cell::RefCell;
        use std::rc::Rc;
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let a = Aplicatie::new().expect("fereastra");
        aplica_tema(&a, Mod::Luminos);
        aplica_limba(&a, texte::Limba::default());
        a.set_zone_bara(std::rc::Rc::new(slint::VecModel::from(vec![ZonaUi::default()])).into());
        a.set_ecran(0);
        a.set_bara_lata(true);
        a.window().set_size(slint::PhysicalSize::new(1440, 900));
        a.show().expect("se arata");
        let anunturi = Rc::new(RefCell::new(Vec::<bool>::new()));
        let deschideri = Rc::new(RefCell::new(0));
        {
            let v = anunturi.clone();
            a.on_marca_hover(move |h| v.borrow_mut().push(h));
            let d = deschideri.clone();
            a.on_deschide_bara(move || *d.borrow_mut() += 1);
        }
        let muta = |x: f32, y: f32| {
            a.window().dispatch_event(WindowEvent::PointerMoved {
                position: LogicalPosition::new(x, y),
            });
        };
        // lata: pe nucleu, pe text, apoi in afara dalei
        muta(31.0, 32.0);
        muta(120.0, 32.0);
        muta(700.0, 400.0);
        assert_eq!(*anunturi.borrow(), vec![true, false], "lata");
        // stransa: zona de deschidere e deasupra, dar hover-ul tot se vede
        anunturi.borrow_mut().clear();
        a.set_bara_lata(false);
        muta(32.0, 32.0);
        muta(32.0, 300.0);
        assert_eq!(*anunturi.borrow(), vec![true, false], "stransa");
        muta(32.0, 32.0);
        let p = LogicalPosition::new(32.0, 32.0);
        a.window().dispatch_event(WindowEvent::PointerPressed {
            position: p,
            button: PointerEventButton::Left,
        });
        a.window().dispatch_event(WindowEvent::PointerReleased {
            position: p,
            button: PointerEventButton::Left,
        });
        assert_eq!(
            *deschideri.borrow(),
            1,
            "clicul pe dala, cu bara stransa, o deschide"
        );
        let _ = a.hide();
    }

    /// Jurnalul din fereastra nu arata server, baza, utilizator sau cai, si
    /// nici zgomotul fiecarui clic (Mihai, 2026-11-25).
    #[test]
    fn jurnalul_vizibil_nu_arata_nume_si_nici_zgomot() {
        assert_eq!(
            linie_jurnal_vizibila(
                r#"[INFO] actiune ecran="lista" nume="clic_rand" argumente=(1,)"#
            ),
            None
        );
        assert_eq!(linie_jurnal_vizibila("[TRACE] redesenare ms=3"), None);
        assert_eq!(
            linie_jurnal_vizibila("[INFO] cadre pe_secunda=90 cel_mai_lung_ms=16.4"),
            None,
            "monitorul de cadre nu umple jurnalul din fereastra"
        );
        let l = linie_jurnal_vizibila(
            r#"[WARN] certificatul serverului NU se verifica server=TS2409\MIHAIG"#,
        )
        .expect("se arata");
        assert_eq!(
            (l.nivel, l.text.as_str()),
            (2, "certificatul serverului NU se verifica")
        );
        let t = linie_jurnal_vizibila(
            r#"[INFO] deschid conexiunea server=SRV baza=CharismaERP_GetsBet auth="Windows""#,
        )
        .expect("se arata")
        .text;
        assert_eq!(t, r#"deschid conexiunea auth="Windows""#);
        let t = linie_jurnal_vizibila(
            r#"[INFO] baze citite sursa=true baze=7 stare=Conectat("connected · 7 databases")"#,
        )
        .expect("se arata")
        .text;
        assert_eq!(t, "baze citite sursa=true baze=7");
        assert!(!t.contains("connected"));
        let t = linie_jurnal_vizibila("[INFO] Citesc Before: 4,8 s")
            .expect("se arata")
            .text;
        assert_eq!(t, "Citesc Before: 4,8 s");
        // ora si tinta trec prin filtrul de campuri neatinse
        let l = linie_jurnal_vizibila("[ERROR] 10:00:03 gmotion::db a cazut server=X")
            .expect("se arata");
        assert_eq!(
            (l.cand.as_str(), l.sursa.as_str(), l.text.as_str()),
            ("10:00:03", "db", "a cazut")
        );
    }

    /// Un clic pe rand nu reface randurile listei (erau refacute toate, la
    /// fiecare clic); o schimbare pe un obiect, sau alte obiecte pe aceiasi
    /// pozitii (recomparare), le reface.
    #[test]
    fn randurile_listei_se_refac_doar_cand_se_schimba_ceva() {
        use model_lista::{Deploy, Obiect, Stare};
        use slint::Model;
        let ob = |n: &str| Obiect {
            schema: "dbo".into(),
            nume: n.into(),
            tip: "P".into(),
            baza: "B".into(),
            stare: Stare::Modificat,
            revizuit: false,
            in_plan: false,
            omis: false,
            detalii: None,
            scor: Some(50.0),
            deploy: Deploy::Nu,
            folosit_de: None,
            impact: None,
            modificat: None,
            creat: None,
        };
        let ui = fereastra_lista();
        let mut l = model_lista::Lista::noua(vec![ob("pA"), ob("pB")]);
        incarca_lista(&ui, &antet_lista(), &l);
        let m = ui.get_randuri();
        // „inainte de" se vede prin marcajul pus de mana pe model
        let mut r0 = m.row_data(0).expect("rand");
        r0.antet = "atins".into();
        m.set_row_data(0, r0);
        incarca_lista(&ui, &antet_lista(), &l);
        assert_eq!(
            ui.get_randuri().row_data(0).expect("rand").antet,
            "atins",
            "nimic nou: nu s-a refacut"
        );
        l.comuta_revizuit(0);
        incarca_lista(&ui, &antet_lista(), &l);
        let r = ui.get_randuri().row_data(0).expect("rand");
        assert!(r.revizuit && r.antet.is_empty(), "revizuit: refacut");
        // alte obiecte, aceleasi pozitii si aceleasi bife
        let mut alta = model_lista::Lista::noua(vec![ob("pX"), ob("pY")]);
        alta.comuta_revizuit(0);
        incarca_lista(&ui, &antet_lista(), &alta);
        assert_eq!(ui.get_randuri().row_data(0).expect("rand").nume, "pX");
    }

    /// Lista (Mihai, 2026-11-25): numele fara `dbo.`, tipul prescurtat, data
    /// fara ora, si cate caractere de nume incap pe o latime.
    #[test]
    fn numele_tipul_si_data_din_lista_sunt_scurte() {
        assert_eq!(nume_afisat("dbo", "uspX"), "uspX");
        assert_eq!(nume_afisat("DBO", "uspX"), "uspX");
        assert_eq!(nume_afisat("vanzari", "uspX"), "vanzari.uspX");
        assert_eq!(nume_afisat("", "uspX"), "uspX");
        assert_eq!(tip_scurt("P "), "P");
        assert_eq!(tip_scurt("fn"), "FN");
        assert_eq!(tip_scurt("U"), "TB");
        assert_eq!(tip_scurt(""), "?");
        assert_eq!(data_scurta(Some("2026-11-22 10:32:15")), "2026-11-22");
        assert_eq!(data_scurta(Some("2026")), "2026");
        assert_eq!(data_scurta(None), "");
        assert_eq!(caractere_pe(0.0), 6);
        assert_eq!(caractere_pe(8.0 + CARACTER_MONO * 30.0), 30);
        // taiat pe mijloc: inceputul si capatul raman
        let t = model_taburi::taie_pe_mijloc("ContractManagement_ActivityCodeValue_Delete", 20);
        assert_eq!(t.chars().count(), 20);
        assert!(t.ends_with("_Delete") && t.starts_with("Contr"), "{t}");
    }

    /// Bara se strange sub prag, dar se lateste abia de la prag + 24 px:
    /// o fereastra trasa in jurul pragului n-o mai muta la fiecare pixel
    /// (sacadarea de la resize, 2026-12-14). Si o citire pe loc, dupa un
    /// prag nou, da raspunsul nou.
    #[test]
    fn bara_are_histerezis_la_prag() {
        let ui = fereastra_lista();
        let a = ui.aplicatie();
        a.set_prag_ingust(1100.0);
        a.window().set_size(slint::PhysicalSize::new(1200, 800));
        a.show().expect("se arata");
        let la = |w: u32| {
            a.window().set_size(slint::PhysicalSize::new(w, 800));
            slint::platform::update_timers_and_animations();
            a.get_ingusta()
        };
        assert!(!la(1200), "peste prag: lata");
        assert!(la(1099), "sub prag: stransa");
        assert!(la(1100), "la prag, venind de jos: ramane stransa");
        assert!(la(1123), "in banda: ramane stransa");
        assert!(!la(1124), "la prag + 24: lata");
        assert!(!la(1110), "in banda, venind de sus: ramane lata");
        assert!(la(1099), "sub prag: iar stransa");
        // pragul nou se vede pe loc, fara o trecere a buclei
        a.set_prag_ingust(1000.0);
        assert!(!a.get_ingusta(), "prag mai jos: lata pe loc");
        let _ = a.hide();
    }

    /// Sfatul la hover pleaca la schimbarea ecranului si la redimensionarea
    /// ferestrei (ar ramane pe locul vechi, cu textul altui rand).
    #[test]
    fn sfatul_pleaca_la_schimbarea_ecranului_si_a_marimii() {
        let ui = fereastra_lista();
        let a = ui.aplicatie();
        a.window().set_size(slint::PhysicalSize::new(1440, 900));
        a.show().expect("se arata");
        let sfat = || a.global::<Sfat>();
        sfat().invoke_arata("dbo.p".into(), 10.0, 10.0, 20.0);
        assert_eq!(sfat().get_text(), "dbo.p");
        a.window().set_size(slint::PhysicalSize::new(1366, 900));
        slint::platform::update_timers_and_animations();
        assert_eq!(sfat().get_text(), "", "mai ingusta");
        sfat().invoke_arata("dbo.p".into(), 10.0, 10.0, 20.0);
        a.window().set_size(slint::PhysicalSize::new(1366, 768));
        slint::platform::update_timers_and_animations();
        assert_eq!(sfat().get_text(), "", "mai scunda");
        sfat().invoke_arata("dbo.p".into(), 10.0, 10.0, 20.0);
        a.set_ecran(EditorDiferente::ECRAN);
        slint::platform::update_timers_and_animations();
        assert_eq!(sfat().get_text(), "", "alt ecran");
        let _ = a.hide();
    }

    fn ecran_deploy(n: usize) -> model_deploy::EcranDeploy {
        use model_deploy::{EcranDeploy, GardaDeploy, PasDeploy, RezultatDeploy, StarePas};
        let pasi: Vec<PasDeploy> = (0..n)
            .map(|i| PasDeploy {
                creeaza: i == 1,
                baza: if i < n - 1 { "Client1" } else { "Client2" }.into(),
                obiect: format!("dbo.usp{i}"),
                tip: "P".into(),
                linii_plus: i,
                linii_minus: 0,
                stare: if i == 2 {
                    StarePas::Problema {
                        cod: "GM-MOD-009".into(),
                        mesaj: "GO in sir".into(),
                    }
                } else {
                    StarePas::Neschimbat
                },
                script: format!(
                    "SET ANSI_NULLS ON;\r\nGO\r\nCREATE OR ALTER PROCEDURE dbo.usp{i} AS\r\nGO\r\n"
                ),
                linii_problema: if i == 2 { vec![4] } else { vec![] },
                revenire: (i != 0).then(|| format!("DROP PROCEDURE IF EXISTS dbo.usp{i};")),
            })
            .collect();
        EcranDeploy {
            referinta: "Dev".into(),
            tinta: "2 baze".into(),
            baze: vec!["Client1".into(), "Client2".into()],
            pasi,
            sarite: 0,
            garda: GardaDeploy::Ok { la: "14:52".into() },
            impartire: 0,
            cate: 10,
            poate_scrie: false,
            director: "D:\\deploy".into(),
            fisiere: vec!["revenire/Client1.sql".into(), "Client1.sql".into()],
            rezultat: RezultatDeploy::Nescris,
        }
    }

    /// K-UI-1 (auditul Kamikaze): un nume de baza lung (un cuvant fara spatii,
    /// SQL Server permite 128 de caractere) dadea textelor panoului din dreapta
    /// o latime minima mai mare decat panoul; cardul iesea din fereastra, iar
    /// butonul „Alege..." nu mai era pe ecran.
    #[test]
    fn panoul_de_deploy_ramane_in_fereastra_cu_un_nume_lung_de_baza() {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let _ = slint::platform::set_platform(Box::new(Platforma(w.clone())));
        let ui = EditorDiferente::new().expect("fereastra de test");
        aplica_tema(&ui, Mod::Luminos);
        aplica_limba(&ui, texte::Limba::default());
        let d = FereastraDeploy::din(ui.aplicatie());
        let lung = "Baza".repeat(20);
        let mut e = ecran_deploy(3);
        e.tinta = lung.clone();
        e.baze = vec![lung.clone()];
        e.fisiere = vec![format!("revenire/{lung}.sql"), format!("{lung}.sql")];
        e.director = format!("D:\\deploy\\{lung}");
        e.garda =
            model_deploy::GardaDeploy::Schimbata(vec![format!("{lung}: dbo.{lung} modificat")]);
        incarca_deploy(&d, &e);
        d.show().expect("se arata");
        for (latime, inaltime) in [(1366u32, 768u32), (900, 560)] {
            ui.window()
                .set_size(slint::PhysicalSize::new(latime, inaltime));
            w.request_redraw();
            let mut buf = vec![
                slint::platform::software_renderer::PremultipliedRgbaColor::default();
                (latime * inaltime) as usize
            ];
            w.draw_if_needed(|rd| {
                rd.render(&mut buf, latime as usize);
            });
            let capat = d.get_capat_alege();
            assert!(
                capat > 0.0 && capat <= latime as f32,
                "{latime}x{inaltime}: butonul „Alege...\" se termina la {capat} px"
            );
        }
    }

    /// Etapa 42, macheta A: randurile, grupurile bazelor, filtrul, cautarea
    /// si scriptul pasului ales se refac din `ales` / `fila` / `filtru` /
    /// `cautare`.
    #[test]
    fn deploy_arata_pasul_ales_si_filtreaza() {
        let ui = fereastra();
        let d = FereastraDeploy::din(ui.aplicatie());
        incarca_deploy(&d, &ecran_deploy(14));
        assert!(d.get_lista_lunga(), "14 pasi: planul lung");
        assert_eq!(d.get_pasi().row_count(), 14);
        let rand = |k: usize| d.get_pasi().row_data(k).unwrap();
        assert_eq!(rand(0).titlu_baza, "Client1 · 13 pasi");
        assert_eq!(rand(1).titlu_baza, "");
        assert_eq!(rand(13).titlu_baza, "Client2 · 1 pas");
        assert_eq!(rand(2).stare, 3);
        assert_eq!(rand(2).text_stare, "GM-MOD-009");
        assert_eq!(rand(3).plus, "+3");
        assert_eq!(rand(0).plus, "", "zero nu se scrie");
        assert_eq!(
            d.get_text_problema(),
            "Nu s-a scris nimic. GM-MOD-009 la dbo.usp2 (pasul 3)."
        );
        assert_eq!(d.get_text_buton(), "Scrie 2 fisiere");
        let numarari: Vec<i32> = d.get_numarari().iter().collect();
        assert_eq!(numarari, [14, 13, 1, 1]);

        // pasul ales: scriptul lui, cu linia problemei
        d.set_ales(2);
        d.invoke_reimprospateaza();
        assert_eq!(d.get_ales_pozitie(), "3 / 14");
        assert_eq!(d.get_ales_obiect(), "dbo.usp2");
        let cod = d.get_cod();
        assert_eq!(cod.row_count(), 4, "fara linia goala de la sfarsit");
        assert!(cod.row_data(3).unwrap().problema);
        assert!(!cod.row_data(2).unwrap().problema);
        // revenirea
        d.set_fila(1);
        d.invoke_reimprospateaza();
        assert_eq!(d.get_cod().row_count(), 1);
        assert_eq!(d.get_cod_gol(), "");
        d.set_ales(0);
        d.invoke_reimprospateaza();
        assert_ne!(d.get_cod_gol(), "", "revenirea inainte de garda: se spune");

        // filtrul si cautarea
        d.set_filtru(3);
        d.invoke_reimprospateaza();
        assert_eq!(d.get_pasi().row_count(), 1);
        assert_eq!(d.get_pasi().row_data(0).unwrap().index, 2);
        d.set_filtru(0);
        d.set_cautare("USP1".into());
        d.invoke_reimprospateaza();
        let gasite: Vec<i32> = d.get_pasi().iter().map(|p| p.index).collect();
        assert_eq!(gasite, [1, 10, 11, 12, 13]);
        // ales 0 e ascuns de cautare: nu se deruleaza spre el
        assert_eq!(d.get_ales_y(), -1.0);
        d.set_cautare("".into());
        d.set_ales(3);
        d.invoke_reimprospateaza();
        // titlul bazei 30, trei randuri joase de 31, dintre care unul cu mesaj
        assert_eq!(d.get_ales_y(), 30.0 + 3.0 * 31.0 + 24.0);
        assert_eq!(d.get_ales_h(), 31.0);

        // un ales iesit din plan trece pe primul pas
        d.set_ales(40);
        incarca_deploy(&d, &ecran_deploy(5));
        assert_eq!(d.get_ales(), 0);
        assert!(!d.get_lista_lunga());
    }
}
