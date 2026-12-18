//! Jurnalul: o tinta per crate, filtrabila din mediu.
//!
//! **Se strica astfel:** cand ceva merge prost nu ai ce citi, sau ai prea mult
//! si nu gasesti nimic. De-aia fiecare crate are tinta lui
//! (`gmotion::core`, `gmotion::db`, `gmotion::platforma`, `gmotion::modul`):
//! la depanare se porneste doar partea suspecta.
//!
//! Tine si un tampon in memorie cu ultimele linii, pentru metoda comuna
//! `jurnal` — interfata si CLI-ul arata ce s-a intamplat fara sa citeasca
//! fisiere.

use std::sync::{Arc, Mutex, OnceLock};

use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Cate linii se tin in memorie. Peste atat, cele mai vechi se arunca: un
/// tampon care creste nemarginit intr-o aplicatie care ramane deschisa toata
/// ziua e o scurgere de memorie, nu o facilitate.
const MAX_LINII: usize = 2000;

/// Indexurile date apelantului sunt **absolute** (a cata linie de la pornire),
/// nu pozitii in coada: dupa ce tamponul se umple, coada are mereu `MAX_LINII`
/// elemente, si un index pozitional ar spune „nimic nou" la nesfarsit.
#[derive(Default)]
struct Tampon {
    linii: std::collections::VecDeque<String>,
    /// Cate linii au fost aruncate de la inceput = indexul absolut al primei
    /// linii din coada.
    aruncate: usize,
}

impl Tampon {
    fn adauga(&mut self, linie: String, max: usize) {
        if self.linii.len() >= max {
            self.linii.pop_front();
            self.aruncate += 1;
        }
        self.linii.push_back(linie);
    }

    /// Uita tot ce s-a adunat, pastrand indexul absolut: cine citeste
    /// incremental nu primeste iar liniile vechi.
    fn goleste(&mut self) {
        self.aruncate += self.linii.len();
        self.linii.clear();
    }

    /// Liniile de la indexul absolut `de_la`. Daca unele au fost deja aruncate,
    /// se incepe cu cea mai veche pastrata.
    fn de_la(&self, de_la: usize) -> (Vec<String>, usize) {
        let total = self.aruncate + self.linii.len();
        let sari = de_la.saturating_sub(self.aruncate);
        if sari >= self.linii.len() {
            return (Vec::new(), total);
        }
        (self.linii.iter().skip(sari).cloned().collect(), total)
    }
}

static TAMPON: OnceLock<Arc<Mutex<Tampon>>> = OnceLock::new();

fn tampon() -> &'static Arc<Mutex<Tampon>> {
    TAMPON.get_or_init(|| Arc::new(Mutex::new(Tampon::default())))
}

/// Liniile de jurnal de la indexul dat incolo, plus indexul urmator.
///
/// Apelantul tine indexul si cere doar ce e nou — exact ce facea `log_lines`
/// din versiunea Python, dar fara sa retrimita tot de fiecare data.
pub fn linii(de_la: usize) -> (Vec<String>, usize) {
    tampon()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .de_la(de_la)
}

/// Goleste tamponul („Sterge log" din ecranul de conectare). Indexul
/// absolut **nu** se da inapoi: cine tine un index de unde a citit nu
/// primeste de doua ori aceleasi linii.
pub fn goleste() {
    tampon().lock().unwrap_or_else(|e| e.into_inner()).goleste();
}

/// Adauga o linie in tampon. Publica fiindca o folosesc si straturile de
/// deasupra pentru mesaje destinate utilizatorului, nu doar `tracing`.
pub fn adauga_linie(linie: impl Into<String>) {
    let linie = curata_linia(linie.into());
    tampon()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .adauga(linie, MAX_LINII);
}

/// Octetul se scrie ca `\xNN`? Randul nou si tab-ul raman: sunt ale
/// formatului. ESC intra aici, dar drumul lent il lasa sa treaca atunci cand
/// deschide o secventa de culoare.
fn e_de_scapat(b: u8) -> bool {
    (b < 0x20 && b != b'\n' && b != b'\t') || b == 0x7f
}

/// Scriitor care scapa caracterele de control (ESC, CR...) inainte de
/// terminal sau fisier: un nume de server dintr-un instantaneu, cu ESC in el,
/// rescria terminalul (auditul 2026-11-23). Randul nou si tab-ul raman: sunt
/// ale formatului.
struct Curatat<W>(W);

impl<W: std::io::Write> std::io::Write for Curatat<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // Cazul normal: nimic de scapat, deci nicio copie. Pana la
        // K-VIT-DATE-4 fiecare linie trecea printr-un `Vec` nou, octet cu
        // octet, desi mesajele n-au caractere de control (le-a scapat deja
        // `campuri_curate` pe campuri). Scanarea e un singur `memchr`-like
        // peste linie; ESC (0x1b) intra in ea, deci o secventa de culoare
        // trece tot pe drumul lent, unde se decide daca e culoare.
        if !buf.iter().any(|&b| e_de_scapat(b)) {
            self.0.write_all(buf)?;
            return Ok(buf.len());
        }
        // o secventa de culoare (ESC [ cifre ; m), pusa de formatul jurnalului
        // pe terminal, trece; orice alt ESC (stergere de ecran, mutare de
        // cursor) se scapa
        let e_culoare = |i: usize| {
            buf.get(i + 1) == Some(&b'[')
                && buf[i + 2..]
                    .iter()
                    .position(|&c| !(c.is_ascii_digit() || c == b';'))
                    .is_some_and(|k| buf[i + 2 + k] == b'm')
        };
        let mut out = Vec::with_capacity(buf.len());
        for (i, &b) in buf.iter().enumerate() {
            if b == 0x1b && e_culoare(i) {
                out.push(b);
            } else if e_de_scapat(b) {
                out.extend_from_slice(format!("\\x{b:02x}").as_bytes());
            } else {
                out.push(b);
            }
        }
        self.0.write_all(&out)?;
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

/// Cat se tine in memorie inainte de o scriere pe disc. O linie de jurnal are
/// ~180 de octeti, deci ~45 de linii pe tampon: la rafalele din citire (o
/// linie pe interogare) un singur `write` de sistem acopera zeci de
/// evenimente. Mai mult n-ar ajuta — la 120 ms tamponul pleaca oricum pe disc.
const TAMPON_FISIER: usize = 8 * 1024;

/// Fisierul de jurnal: scapat de caractere de control, apoi tamponat.
type ScriitorFisier = Curatat<std::io::BufWriter<std::fs::File>>;

/// Scriitorul fisierului de jurnal, tinut si pe dinafara stratului de
/// `tracing`, ca sa se poata goli ([`goleste_fisierul`]). Gol cat jurnalul
/// n-are fisier (linia de comanda).
static FISIER: OnceLock<Arc<Mutex<ScriitorFisier>>> = OnceLock::new();

/// `MakeWriter` peste scriitorul partajat. Garda se tine cat tine tot
/// evenimentul, ca doua linii scrise de pe doua fire sa nu se intercaleze —
/// exact ce facea `Mutex<W>` inainte de tampon.
struct FacScriitor(Arc<Mutex<ScriitorFisier>>);

/// Garda scriitorului, cu `Write` dus mai departe.
struct GardaScriitor<'a>(std::sync::MutexGuard<'a, ScriitorFisier>);

impl std::io::Write for GardaScriitor<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        std::io::Write::write(&mut *self.0, buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        std::io::Write::flush(&mut *self.0)
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for FacScriitor {
    type Writer = GardaScriitor<'a>;
    fn make_writer(&'a self) -> Self::Writer {
        GardaScriitor(self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// Scrie pe disc ce s-a adunat in tamponul fisierului de jurnal.
///
/// Fisierul e tamponat de la K-VIT-DATE-4 incoace (inainte, fiecare eveniment
/// `gmotion=debug` era un `write` de sistem propriu). Tamponul inseamna ca
/// jurnalul trebuie golit de mana, altfel o cadere ar lasa nescrise tocmai
/// ultimele linii: fereastra il goleste la fiecare bataie de 120 ms, in
/// carligul de panica si la iesire. Fara fisier, nu face nimic.
pub fn goleste_fisierul() {
    if let Some(f) = FISIER.get() {
        let _ = std::io::Write::flush(&mut *f.lock().unwrap_or_else(|e| e.into_inner()));
    }
}

/// Strat de `tracing` care scrie si in tamponul din memorie.
struct StratTampon;

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for StratTampon {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        use std::fmt::Write as _;
        /// Mesajul si **toate** campurile. Pana la audit se pastra doar
        /// mesajul, iar fiecare apel pune datele in campuri
        /// (`%server, %baza, "deschid conexiunea"`), deci tamponul arata
        /// „deschid conexiunea" fara server sau baza — inutil la depanare.
        #[derive(Default)]
        struct Culege {
            mesaj: String,
            /// Campurile lipite din mers, fiecare cu spatiul lui in fata.
            /// Pana la K-VIT-DATE-4 era un `Vec<String>` cu cate un `format!`
            /// pe camp, aruncat imediat dupa ce se lipea linia.
            campuri: String,
        }
        impl tracing::field::Visit for Culege {
            fn record_str(&mut self, camp: &tracing::field::Field, val: &str) {
                if camp.name() == "message" {
                    self.mesaj.push_str(val);
                } else {
                    let _ = write!(self.campuri, " {}={}", camp.name(), val);
                }
            }
            fn record_debug(&mut self, camp: &tracing::field::Field, val: &dyn std::fmt::Debug) {
                // `format_args!` (mesajul obisnuit) are `Debug` fara ghilimele;
                // inainte se taiau ghilimelele de la capete, si cu ele si pe
                // cele care faceau parte din mesaj.
                if camp.name() == "message" {
                    let _ = write!(self.mesaj, "{val:?}");
                } else {
                    let _ = write!(self.campuri, " {}={:?}", camp.name(), val);
                }
            }
        }
        // doar ce scrie aplicatia: liniile bibliotecilor (fereastra, TLS,
        // X11) raman in fisier, nu in jurnalul din fereastra (2026-11-25)
        if !event.metadata().target().starts_with("gmotion") {
            return;
        }
        let mut c = Culege::default();
        event.record(&mut c);
        if c.mesaj.is_empty() && c.campuri.is_empty() {
            return;
        }
        // `[NIVEL] ora tinta mesaj camp=valoare`: ora si tinta sunt coloane
        // in panoul de jurnal din fereastra (etapa 41). Fisierul de jurnal
        // are stratul lui de formatare si nu trece pe aici.
        let mut linie = String::with_capacity(32 + c.mesaj.len() + c.campuri.len());
        let _ = write!(
            linie,
            "[{}] {} {} {}{}",
            event.metadata().level(),
            crate::timp::ceas(),
            event.metadata().target(),
            c.mesaj,
            c.campuri
        );
        adauga_linie(linie);
    }
}

/// Lungimea maxima a unei linii din tampon, in caractere. Limita pe numarul de
/// linii nu ajuta daca o linie are 50 MB.
const MAX_CARACTERE_LINIE: usize = 4096;

/// O linie de jurnal sigura de afisat: caracterele de control devin `\n`,
/// `\r`, `\t` sau `\u{..}` (numele vin si din baze si de pe retea; un rand nou
/// fabrica o linie de jurnal falsa, un ESC rescrie terminalul), iar liniile
/// prea lungi se taie.
fn curata_linie(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(MAX_CARACTERE_LINIE));
    for (i, c) in s.chars().enumerate() {
        if i >= MAX_CARACTERE_LINIE {
            out.push_str(" …[taiat]");
            break;
        }
        scapa(c, &mut out);
    }
    out
}

/// Ca [`curata_linie`], dar fara copie cand linia e deja curata si incape —
/// cazul normal, si singurul care vine de mii de ori la rand (o linie pe
/// obiect, pe interogare). O singura trecere: numara caracterele si se opreste
/// la primul care ar trebui scapat.
fn curata_linia(s: String) -> String {
    let mut n = 0usize;
    let e_curata = s.chars().all(|c| {
        n += 1;
        n <= MAX_CARACTERE_LINIE && !e_de_scapat_char(c)
    });
    if e_curata {
        s
    } else {
        curata_linie(&s)
    }
}

/// Caracterul il schimba [`scapa`]? Trebuie sa spuna acelasi lucru ca el —
/// `scapa_si_e_de_scapat_spun_acelasi_lucru` tine cele doua legate.
fn e_de_scapat_char(c: char) -> bool {
    c.is_control() || gmotion_db::caracter_invizibil(c) || matches!(c, '\u{2028}' | '\u{2029}')
}

/// Un caracter scris ca secventa vizibila: control (rand nou, ESC, NEL), orice
/// invizibil (Unicode Cf, cu bidi: aceeasi regula ca in `cli`,
/// `db::caracter_invizibil`) si separatorii de rand Unicode. Toate fac o linie
/// sa arate altceva decat contine (F-B7, K-PLATFORMA-12).
fn scapa(c: char, out: &mut String) {
    match c {
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if c.is_control()
            || gmotion_db::caracter_invizibil(c)
            || matches!(c, '\u{2028}' | '\u{2029}') =>
        {
            out.push_str(&format!("\\u{{{:x}}}", c as u32))
        }
        c => out.push(c),
    }
}

/// Campurile unui eveniment (si mesajul), curatate cu [`scapa`], pentru
/// fisierul de jurnal si pentru terminal. Pana la K-PLATFORMA-12 doar
/// tamponul le curata: in fisier si pe stderr un nume cu `ESC[8m` ascundea
/// restul liniei, `U+202E` o intorcea, iar `U+2028` fabrica linii `[ERROR]`
/// false. Culorile vin doar de la formatter (`with_ansi`), nu din date.
fn campuri_curate() -> impl for<'w> tracing_subscriber::fmt::FormatFields<'w> + 'static {
    use tracing_subscriber::field::MakeExt;
    tracing_subscriber::fmt::format::debug_fn(
        |w: &mut tracing_subscriber::fmt::format::Writer<'_>,
         camp: &tracing::field::Field,
         val: &dyn std::fmt::Debug| {
            let mut v = String::new();
            for c in format!("{val:?}").chars() {
                scapa(c, &mut v);
            }
            if camp.name() == "message" {
                write!(w, "{v}")
            } else {
                write!(w, "{}={v}", camp.name())
            }
        },
    )
    .delimited(" ")
}

/// Porneste jurnalul. Sigur de chemat de mai multe ori: a doua chemare nu face
/// nimic, in loc sa dea panica — o aplicatie cu interfata si un CLI in acelasi
/// binar ar putea incerca de doua ori.
///
/// Filtrul vine din `GMOTION_JURNAL` sau `RUST_LOG`; implicit `info`.
/// Filtrul cand nu e dat altul in `GMOTION_JURNAL` / `RUST_LOG`. `tiberius`
/// scrie ~8 linii INFO la fiecare conexiune (TLS, schimbari de context); la
/// prima rulare pe o baza reala acopereau progresul. Avertismentul lui despre
/// certificat („Trusting the server certificate without validation") vine la
/// fiecare conexiune si spune ce spune deja `gmotion::db`, o data pe sesiune:
/// de la `tiberius` raman doar erorile (2026-11-25).
const FILTRU_IMPLICIT: &str = "info,tiberius=error";

/// Filtrul panoului de jurnal din fereastra: tot ce scrie aplicatia, pana la
/// `debug`. Vezi `porneste_intern`.
const FILTRU_PANOU: &str = "info,tiberius=error,gmotion=debug";

pub fn porneste() {
    porneste_intern(None);
}

/// Ca `porneste`, dar scrie jurnalul si intr-un fisier nou din `director`
/// (`gmotion-<moment>.log`), la nivel `debug` pentru tintele `gmotion`, ca o
/// sesiune de proba (fiecare buton apasat, fiecare comanda cu durata ei) sa
/// se poata trimite si citi dupa. Se pastreaza doar ultimele `PASTRATE`
/// fisiere. Intoarce calea fisierului, sau `None` daca nu s-a putut crea —
/// jurnalul pe ecran merge oricum.
pub fn porneste_cu_fisier(director: &std::path::Path) -> Option<std::path::PathBuf> {
    // pornit deja: nu se creeaza nimic. Inainte fisierul se crea (si se
    // golea) intai, si abia apoi se afla ca jurnalul merge deja (K-PLATFORMA-11)
    if PORNIT.get().is_some() {
        return None;
    }
    let deschis = fisier_nou(director).and_then(|c| deschide_nou(&c));
    let cale = deschis.as_ref().map(|(c, _)| c.clone());
    porneste_intern(deschis.map(|(_, f)| f));
    cale
}

/// Jurnalul se deschide doar daca nu exista (`create_new`); altfel, cu
/// sufix (`-2`, `-3`, ...). Numele are rezolutie de o secunda: o a doua
/// instanta pornita in aceeasi secunda il golea pe al primei, care scria
/// apoi NUL-uri (K-PLATFORMA-11).
fn deschide_nou(cale: &std::path::Path) -> Option<(std::path::PathBuf, std::fs::File)> {
    let baza = cale.with_extension("");
    for k in 1..100 {
        let incercare = if k == 1 {
            cale.to_path_buf()
        } else {
            std::path::PathBuf::from(format!("{}-{k}.log", baza.display()))
        };
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        // jurnalul are servere, utilizatori SQL, baze si inceputul
        // interogarilor: il citeste doar utilizatorul, ca sesiunile, nu toti
        // cu umask-ul (0644) (K-PLATFORMA-13)
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        match o.open(&incercare) {
            Ok(f) => return Some((incercare, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

/// Cate fisiere de jurnal se pastreaza; cele mai vechi se sterg.
pub const PASTRATE: usize = 10;

/// Calea unui fisier nou de jurnal, dupa ce le sterge pe cele vechi peste
/// `PASTRATE - 1`. Numele are momentul, deci sortarea alfabetica e cronologica.
fn fisier_nou(director: &std::path::Path) -> Option<std::path::PathBuf> {
    std::fs::create_dir_all(director).ok()?;
    let mut vechi: Vec<std::path::PathBuf> = std::fs::read_dir(director)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("gmotion-") && n.ends_with(".log"))
        })
        .collect();
    vechi.sort();
    while vechi.len() >= PASTRATE {
        let _ = std::fs::remove_file(vechi.remove(0));
    }
    Some(director.join(format!("gmotion-{}.log", crate::timp::acum_compact())))
}

/// Jurnalul procesului e pornit (o singura data pe proces).
static PORNIT: OnceLock<()> = OnceLock::new();

fn porneste_intern(fisier: Option<std::fs::File>) {
    use tracing_subscriber::Layer;
    if PORNIT.set(()).is_err() {
        return;
    }
    let filtru = std::env::var("GMOTION_JURNAL")
        .or_else(|_| std::env::var("RUST_LOG"))
        .unwrap_or_else(|_| FILTRU_IMPLICIT.to_string());
    let env = || {
        tracing_subscriber::EnvFilter::try_new(&filtru)
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(FILTRU_IMPLICIT))
    };
    // fisierul are filtrul lui: tot ce e `gmotion` pana la debug, restul info
    let strat_fisier = fisier.map(|f| {
        let scriitor = Arc::new(Mutex::new(Curatat(std::io::BufWriter::with_capacity(
            TAMPON_FISIER,
            f,
        ))));
        let _ = FISIER.set(Arc::clone(&scriitor));
        tracing_subscriber::fmt::layer()
            .with_target(true)
            .with_ansi(false)
            .fmt_fields(campuri_curate())
            .with_writer(FacScriitor(scriitor))
            .with_filter(tracing_subscriber::EnvFilter::new(
                "info,tiberius=error,gmotion=debug",
            ))
    });
    let _ = tracing_subscriber::registry()
        // La iesirea de ERORI, nu la cea standard. Linia de comanda scrie
        // JSON la iesirea standard, iar o linie de jurnal amestecata acolo il
        // face neparsabil. S-a intamplat: prima versiune folosea implicitul
        // `fmt::layer()`, care scrie la stdout, si `gmotion ... --json` nu se
        // putea citi.
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                // Culori doar pe terminal: redirectat intr-un fisier sau
                // capturat de alt program, codurile ANSI devin gunoi.
                .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
                .fmt_fields(campuri_curate())
                .with_writer(|| Curatat(std::io::stderr()))
                .with_filter(env()),
        )
        // Panoul de jurnal din fereastra vede **tot** ce face aplicatia,
        // pana la `debug`: pasii din fundal, interogarile si cat au tinut.
        // De acolo se copiaza si se trimite la depanare, iar un pas care nu
        // s-a scris nicaieri nu se poate depana de pe alta masina (Mihai,
        // 2026-12-07). Terminalul ramane la `info`. Un `GMOTION_JURNAL` /
        // `RUST_LOG` dat de om bate si aici: a cerut explicit altceva.
        .with(StratTampon.with_filter(
            if std::env::var("GMOTION_JURNAL").is_ok() || std::env::var("RUST_LOG").is_ok() {
                env()
            } else {
                tracing_subscriber::EnvFilter::new(FILTRU_PANOU)
            },
        ))
        .with(strat_fisier)
        .try_init();
}

#[cfg(test)]
mod teste {
    use super::*;

    // Logica se testeaza pe un `Tampon` local. Tamponul global e partajat cu
    // toate testele din proces (si cu jurnalul lor, dupa `porneste`), deci un
    // test pe el care presupune ca nu scrie nimeni altcineva cade aleator:
    // asa a cazut `linii_cere_doar_ce_e_nou`, ~1 rulare din 100.

    #[test]
    fn scriitorul_scapa_caracterele_de_control() {
        use std::io::Write;
        let mut v = Vec::new();
        Curatat(&mut v)
            .write_all(b"server S\x1b[2J;rm\tok\n")
            .unwrap();
        assert_eq!(String::from_utf8(v).unwrap(), "server S\\x1b[2J;rm\tok\n");
        let mut v = Vec::new();
        Curatat(&mut v).write_all(b"\x1b[2mINFO\x1b[0m").unwrap();
        assert_eq!(v, b"\x1b[2mINFO\x1b[0m", "culorile trec");
    }

    #[test]
    fn caracterele_de_directie_se_scapa() {
        let l = curata_linie("a\u{202e}b\u{2028}c");
        assert_eq!(l, "a\\u{202e}b\\u{2028}c");
    }

    /// K-PLATFORMA-12: aceeasi regula ca in `cli` (Unicode Cf, `db::
    /// caracter_invizibil`): latimea zero si BOM-ul din mijloc nu se ascund.
    #[test]
    fn caracterele_invizibile_se_scapa() {
        let l = curata_linie("a\u{200b}b\u{feff}c\u{85}d\u{2029}e");
        assert_eq!(l, "a\\u{200b}b\\u{feff}c\\u{85}d\\u{2029}e");
    }

    #[test]
    fn linii_cere_doar_ce_e_nou() {
        let mut t = Tampon::default();
        t.adauga("prima".into(), 10);
        let (_, pana_aici) = t.de_la(0);
        t.adauga("a doua".into(), 10);
        let (noi, urmator) = t.de_la(pana_aici);
        assert_eq!(noi, vec!["a doua"]);
        assert_eq!(urmator, pana_aici + 1);
        // index peste total nu da panica si nu intoarce nimic
        assert_eq!(t.de_la(urmator + 100).0.len(), 0);
    }

    #[test]
    fn golirea_uita_liniile_dar_nu_da_indexul_inapoi() {
        let mut t = Tampon::default();
        t.adauga("prima".into(), 10);
        t.adauga("a doua".into(), 10);
        let (_, inainte) = t.de_la(0);
        t.goleste();
        let (linii, total) = t.de_la(0);
        assert!(linii.is_empty(), "tamponul e gol");
        assert_eq!(total, inainte, "indexul merge mai departe de unde era");
        t.adauga("a treia".into(), 10);
        assert_eq!(t.de_la(inainte).0, vec!["a treia"], "si liniile noi se vad");
    }

    #[test]
    fn tamponul_nu_creste_nemarginit() {
        let mut t = Tampon::default();
        for i in 0..(MAX_LINII + 50) {
            t.adauga(format!("linia {i}"), MAX_LINII);
        }
        let (toate, total) = t.de_la(0);
        assert_eq!(toate.len(), MAX_LINII);
        assert_eq!(toate[0], "linia 50", "se arunca cele mai vechi");
        assert_eq!(total, MAX_LINII + 50, "indexul numara si ce s-a aruncat");
    }

    #[test]
    fn dupa_ce_tamponul_e_plin_liniile_noi_se_vad_in_continuare() {
        let mut t = Tampon::default();
        for i in 0..5 {
            t.adauga(format!("linia {i}"), 5);
        }
        let (_, pana_aici) = t.de_la(0);
        t.adauga("noua".into(), 5);
        let (noi, urmator) = t.de_la(pana_aici);
        assert_eq!(noi, vec!["noua"], "jurnalul a inghetat la tamponul plin");
        assert_eq!(urmator, pana_aici + 1);
    }

    #[test]
    fn un_apelant_ramas_in_urma_primeste_ce_s_a_pastrat() {
        let mut t = Tampon::default();
        for i in 0..8 {
            t.adauga(format!("linia {i}"), 3);
        }
        let (noi, urmator) = t.de_la(1);
        assert_eq!(noi, vec!["linia 5", "linia 6", "linia 7"]);
        assert_eq!(urmator, 8);
    }

    /// Regresii din audit: control in linii, linii nelimitate.
    #[test]
    fn liniile_se_curata_si_se_limiteaza() {
        assert_eq!(
            curata_linie("Baza\n[ERROR] fals\u{1b}[31m"),
            "Baza\\n[ERROR] fals\\u{1b}[31m"
        );
        let lunga = "x".repeat(MAX_CARACTERE_LINIE * 3);
        assert!(curata_linie(&lunga).chars().count() < MAX_CARACTERE_LINIE + 20);
        assert_eq!(
            curata_linie("\"citat\" la capete \""),
            "\"citat\" la capete \""
        );
    }

    /// Cele doua reguli de scapare trebuie sa spuna acelasi lucru: daca
    /// `e_de_scapat_char` zice „curat", `scapa` nu are voie sa schimbe nimic.
    /// Altfel linia curata ar trece neschimbata pe langa o scapare adevarata.
    #[test]
    fn scapa_si_e_de_scapat_spun_acelasi_lucru() {
        let mut de_probat: Vec<char> = (0u32..0x3000).filter_map(char::from_u32).collect();
        de_probat.extend(['\u{202e}', '\u{200b}', '\u{feff}', '\u{e0001}', '\u{1f600}']);
        for c in de_probat {
            let mut out = String::new();
            scapa(c, &mut out);
            let schimbat = out != c.to_string();
            assert_eq!(
                schimbat,
                e_de_scapat_char(c),
                "U+{:04X}: scapa={out:?}",
                c as u32
            );
        }
    }

    /// `curata_linia` nu are voie sa dea alt rezultat decat `curata_linie`:
    /// doar sa sara copia cand nu e nimic de schimbat (K-VIT-DATE-4).
    #[test]
    fn curata_linia_da_acelasi_rezultat_ca_varianta_cu_copie() {
        let lunga = "x".repeat(MAX_CARACTERE_LINIE + 10);
        for caz in [
            "linie curata, cu spatii si = si cifre 123",
            "a\u{202e}b\u{2028}c",
            "cu\nrand\tnou",
            "",
            lunga.as_str(),
        ] {
            assert_eq!(curata_linia(caz.to_string()), curata_linie(caz), "{caz:?}");
        }
    }

    /// K-VIT-DATE-4: fisierul e tamponat, deci un eveniment nu mai inseamna o
    /// scriere de sistem — dar `goleste_fisierul` trebuie sa-l duca pe disc,
    /// ca jurnalul sa supravietuiasca unei caderi.
    #[test]
    fn fisierul_de_jurnal_se_scrie_la_golire() {
        use tracing_subscriber::layer::SubscriberExt;
        let d = std::env::temp_dir().join(format!("gmotion-jurnal-tampon-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (cale, f) = deschide_nou(&d.join("gmotion-20261218_101010.log")).unwrap();
        // aceeasi asezare ca in `porneste_intern`
        let scriitor = Arc::new(Mutex::new(Curatat(std::io::BufWriter::with_capacity(
            TAMPON_FISIER,
            f,
        ))));
        let sub = tracing_subscriber::registry().with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .fmt_fields(campuri_curate())
                .with_writer(FacScriitor(Arc::clone(&scriitor))),
        );
        tracing::subscriber::with_default(sub, || {
            tracing::info!(target: "gmotion::proba", "linie-de-tampon-1");
        });
        assert_eq!(
            std::fs::metadata(&cale).unwrap().len(),
            0,
            "cat incape in tampon nu atinge discul"
        );
        let _ = std::io::Write::flush(&mut *scriitor.lock().unwrap());
        assert!(
            std::fs::read_to_string(&cale)
                .unwrap()
                .contains("linie-de-tampon-1"),
            "golirea il duce pe disc"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Fara fisier (linia de comanda) golirea nu are ce face si nu cade.
    #[test]
    fn golirea_fara_fisier_nu_cade() {
        goleste_fisierul();
    }

    /// K-PLATFORMA-12: in fisier si pe terminal, un camp cu ESC, bidi,
    /// `U+2028` sau NEL iese scapat; culorile formatului raman.
    #[test]
    fn campurile_se_curata_si_in_fisier_si_pe_terminal() {
        use tracing_subscriber::layer::SubscriberExt;
        #[derive(Clone, Default)]
        struct Tinta(std::sync::Arc<Mutex<Vec<u8>>>);
        impl std::io::Write for Tinta {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let rau = "SRV\x1b[8mASCUNS\x1b[0m\u{202e}exe.txt\u{2028}[ERROR] fals\u{85}x";
        for ansi in [false, true] {
            let t = Tinta::default();
            let t2 = t.clone();
            let sub = tracing_subscriber::registry().with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(ansi)
                    .fmt_fields(campuri_curate())
                    .with_writer(move || Curatat(t2.clone())),
            );
            tracing::subscriber::with_default(sub, || {
                tracing::info!(target: "gmotion::proba", server = %rau, "mesaj {}", rau);
            });
            let iesire = String::from_utf8(t.0.lock().unwrap().clone()).unwrap();
            assert!(!iesire.contains("\x1b[8m"), "{iesire:?}");
            for brut in ['\u{202e}', '\u{2028}', '\u{85}'] {
                assert!(!iesire.contains(brut), "{iesire:?}");
            }
            assert!(iesire.contains("server=SRV\\u{1b}[8mASCUNS"), "{iesire:?}");
            assert!(iesire.contains("mesaj SRV\\u{1b}[8m"), "{iesire:?}");
            assert_eq!(iesire.lines().count(), 1, "{iesire:?}");
        }
    }

    /// Jurnalul din fereastra arata doar ce scrie aplicatia: winit, TLS si
    /// celelalte biblioteci raman in fisier (2026-11-25).
    #[test]
    fn tamponul_primeste_doar_tintele_aplicatiei() {
        use tracing_subscriber::layer::SubscriberExt;
        let sub = tracing_subscriber::registry().with(StratTampon);
        tracing::subscriber::with_default(sub, || {
            tracing::warn!(target: "winit::x11", "biblioteca-7f3 vorbeste");
            tracing::info!(target: "gmotion::app", "aplicatia-7f3 vorbeste");
        });
        let (toate, _) = linii(0);
        assert!(
            toate.iter().any(|l| l.contains("aplicatia-7f3")),
            "{toate:?}"
        );
        assert!(
            !toate.iter().any(|l| l.contains("biblioteca-7f3")),
            "{toate:?}"
        );
    }

    /// Regresie din audit: campurile se pierdeau, iar ghilimelele reale de la
    /// capetele mesajului erau taiate.
    #[test]
    fn stratul_pastreaza_campurile_si_ghilimelele() {
        use tracing_subscriber::layer::SubscriberExt;
        let sub = tracing_subscriber::registry().with(StratTampon);
        tracing::subscriber::with_default(sub, || {
            tracing::info!(referinta = %"RefUnica-9c1", cale = "/x", "sesiune salvata");
            tracing::info!("\"citat\" la capete");
        });
        let (toate, _) = linii(0);
        assert!(
            toate.iter().any(|l| l.contains("sesiune salvata")
                && l.contains("referinta=RefUnica-9c1")
                && l.contains("cale=/x")),
            "{toate:?}"
        );
        assert!(
            toate.iter().any(|l| l.ends_with("\"citat\" la capete")),
            "{toate:?}"
        );
    }

    #[test]
    fn functiile_globale_vad_ce_s_a_adaugat() {
        // Robust la scrieri concurente: verifica doar ca linia proprie apare
        // dupa index si ca indexul avanseaza.
        let (_, inainte) = linii(0);
        adauga_linie("marcaj-unic-de-test-7f3a");
        let (noi, dupa) = linii(inainte);
        assert!(
            noi.iter().any(|l| l == "marcaj-unic-de-test-7f3a"),
            "{noi:?}"
        );
        assert!(dupa > inainte);
    }

    #[test]
    fn filtrul_implicit_e_valid() {
        assert!(tracing_subscriber::EnvFilter::try_new(FILTRU_IMPLICIT).is_ok());
    }

    #[test]
    fn pornirea_repetata_nu_da_panica() {
        porneste();
        porneste();
        porneste();
    }

    /// K-PLATFORMA-11: doua instante pornite in aceeasi secunda aveau
    /// acelasi nume de jurnal, iar a doua il deschidea cu `File::create`:
    /// jurnalul primei se golea. Si o a doua pornire in acelasi proces il
    /// golea, inainte sa afle ca jurnalul e deja pornit.
    #[test]
    fn a_doua_pornire_nu_goleste_jurnalul_primei() {
        let d = std::env::temp_dir().join(format!("gmotion-jurnal-k11-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        // jurnalul altei instante, pornita in aceeasi secunda
        let al_primei = d.join(format!("gmotion-{}.log", crate::timp::acum_compact()));
        std::fs::write(&al_primei, "PRIMA").unwrap();
        let _ = porneste_cu_fisier(&d);
        let _ = porneste_cu_fisier(&d);
        assert_eq!(std::fs::read_to_string(&al_primei).unwrap(), "PRIMA");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// K-PLATFORMA-13: jurnalul are servere, utilizatori SQL si baze; ca
    /// sesiunile, il citeste doar utilizatorul (0600), nu toti (0644).
    #[cfg(unix)]
    #[test]
    fn jurnalul_il_citeste_doar_utilizatorul() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("gmotion-jurnal-600-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (cale, _) = deschide_nou(&d.join("gmotion-20261215_101010.log")).unwrap();
        let mod_ = std::fs::metadata(&cale).unwrap().permissions().mode() & 0o777;
        assert_eq!(mod_, 0o600, "{mod_:o}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn jurnalul_nou_nu_deschide_un_fisier_existent() {
        let d = std::env::temp_dir().join(format!("gmotion-jurnal-nou-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let cale = d.join("gmotion-20261215_101010.log");
        std::fs::write(&cale, "PRIMA").unwrap();
        let (a, _) = deschide_nou(&cale).unwrap();
        let (b, _) = deschide_nou(&cale).unwrap();
        assert_eq!(a, d.join("gmotion-20261215_101010-2.log"));
        assert_eq!(b, d.join("gmotion-20261215_101010-3.log"));
        assert_eq!(std::fs::read_to_string(&cale).unwrap(), "PRIMA");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fisierele_vechi_de_jurnal_se_sterg_peste_limita() {
        let d = std::env::temp_dir().join(format!("gmotion-jurnale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..PASTRATE + 3 {
            std::fs::write(d.join(format!("gmotion-2026111{i:02}.log")), "x").unwrap();
        }
        std::fs::write(d.join("altceva.txt"), "x").unwrap();
        let nou = fisier_nou(&d).unwrap();
        assert!(nou.starts_with(&d));
        let ramase = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".log"))
            .count();
        assert_eq!(ramase, PASTRATE - 1, "loc pentru cel nou");
        assert!(d.join("altceva.txt").exists(), "nu atinge alte fisiere");
        assert!(
            !d.join("gmotion-202611100.log").exists(),
            "cele mai vechi pleaca"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
