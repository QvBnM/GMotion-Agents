//! Unde si cat de mare porneste fereastra: pe monitorul pe care e cursorul,
//! centrata, sau unde a fost lasata data trecuta, daca monitorul acela mai
//! exista. Partea de Win32 (monitoare, DPI, cursor, consola, fereastra de
//! eroare la pornire) e toata aici.
//!
//! **Se strica astfel:** fereastra porneste mai mare decat ecranul, taiata la
//! dreapta sau jos (laptop la 125-150%, Mihai 2026-11-25), pe alt monitor
//! decat cel pe care lucrezi, ori intr-un loc care nu mai exista (monitorul
//! de data trecuta a fost scos).

/// Un dreptunghi in pixeli fizici, in coordonatele desktopului virtual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dreptunghi {
    pub x: i32,
    pub y: i32,
    pub latime: u32,
    pub inaltime: u32,
}

impl Dreptunghi {
    fn contine(&self, (px, py): (i32, i32)) -> bool {
        px >= self.x
            && py >= self.y
            && (px as i64) < self.x as i64 + self.latime as i64
            && (py as i64) < self.y as i64 + self.inaltime as i64
    }

    fn centru(&self) -> (i32, i32) {
        (
            self.x + (self.latime / 2) as i32,
            self.y + (self.inaltime / 2) as i32,
        )
    }
}

/// Un monitor: zona de lucru (fara bara de activitati) si marirea lui.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monitor {
    pub lucru: Dreptunghi,
    pub scara: f32,
}

/// Marimea pentru care e gandita interfata, in pixeli logici.
pub const MARIME_GANDITA: (f32, f32) = (1440.0, 900.0);
/// Cat din zona de lucru poate lua fereastra la prima pornire.
pub const CEL_MULT: f32 = 0.92;

/// Geometria de pornire. `salvata` e unde a fost lasata data trecuta;
/// `cursor` e pozitia cursorului acum. `None` daca nu se stie niciun monitor
/// (atunci decide sistemul).
pub fn alege_geometria(
    salvata: Option<Dreptunghi>,
    monitoare: &[Monitor],
    cursor: Option<(i32, i32)>,
) -> Option<Dreptunghi> {
    // data trecuta: doar daca mijlocul ei e inca pe un monitor
    if let Some(s) = salvata.filter(|s| s.latime > 0 && s.inaltime > 0) {
        if let Some(m) = monitoare.iter().find(|m| m.lucru.contine(s.centru())) {
            return Some(incadreaza(s, &m.lucru));
        }
    }
    let m = cursor
        .and_then(|c| monitoare.iter().find(|m| m.lucru.contine(c)))
        .or_else(|| monitoare.first())?;
    let l = m.lucru;
    let latime = ((MARIME_GANDITA.0 * m.scara) as u32).min((l.latime as f32 * CEL_MULT) as u32);
    let inaltime = ((MARIME_GANDITA.1 * m.scara) as u32).min((l.inaltime as f32 * CEL_MULT) as u32);
    Some(Dreptunghi {
        x: l.x + ((l.latime - latime) / 2) as i32,
        y: l.y + ((l.inaltime - inaltime) / 2) as i32,
        latime,
        inaltime,
    })
}

/// `d` mutat si, la nevoie, micsorat ca sa incapa in `zona`.
fn incadreaza(d: Dreptunghi, zona: &Dreptunghi) -> Dreptunghi {
    let latime = d.latime.min(zona.latime);
    let inaltime = d.inaltime.min(zona.inaltime);
    let max_x = zona.x + (zona.latime - latime) as i32;
    let max_y = zona.y + (zona.inaltime - inaltime) as i32;
    Dreptunghi {
        x: d.x.clamp(zona.x, max_x),
        y: d.y.clamp(zona.y, max_y),
        latime,
        inaltime,
    }
}

/// Monitoarele si cursorul, citite din sistem. Pe altceva decat Windows nu
/// se stie nimic: decide sistemul de ferestre.
pub fn citeste_sistemul() -> (Vec<Monitor>, Option<(i32, i32)>) {
    sistem::citeste()
}

/// `gmotion-ui.exe` e o aplicatie grafica (`windows_subsystem`): pornita cu
/// dublu clic nu deschide o consola neagra langa fereastra. Pornita din cmd
/// sau din `unelte\\porneste.bat`, se leaga de consola de acolo, ca
/// `--help`, argumentele gresite si erorile de pornire sa se vada tot acolo.
/// Intoarce `true` daca s-a legat de o consola; pe alte sisteme, `false`
/// (acolo iesirile standard sunt deja ale terminalului).
pub fn leaga_consola_parinte() -> bool {
    sistem::leaga_consola_parinte()
}

/// Textul ferestrei de eroare la pornire: ce s-a intamplat si unde e
/// jurnalul, ca omul sa-l poata trimite.
pub fn mesaj_eroare_pornire(eroare: &str, jurnal: Option<&std::path::Path>) -> String {
    let mut m = format!("GMotion nu a putut porni.\n\n{}", eroare.trim());
    if let Some(j) = jurnal {
        m.push_str(&format!("\n\nJurnalul: {}", j.display()));
    }
    m
}

/// La dublu clic `gmotion-ui.exe` n-are consola, deci o eroare de pornire
/// sau o cadere il inchidea fara niciun semn: „nu se deschide" (Mihai,
/// 2026-12-10). Pe Windows arata mesajul intr-o fereastra de sistem si
/// intoarce `true`; pe alte sisteme nu face nimic (mesajul e pe terminal).
pub fn arata_eroare_pornire(mesaj: &str) -> bool {
    sistem::arata_eroare(mesaj)
}

#[cfg(not(windows))]
mod sistem {
    pub fn leaga_consola_parinte() -> bool {
        false
    }

    pub fn arata_eroare(_mesaj: &str) -> bool {
        false
    }

    pub fn citeste() -> (Vec<super::Monitor>, Option<(i32, i32)>) {
        (Vec::new(), None)
    }
}

#[cfg(windows)]
mod sistem {
    use super::{Dreptunghi, Monitor};
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Punct {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct InfoMonitor {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }

    type Hmonitor = *mut c_void;
    type Enumerare = unsafe extern "system" fn(Hmonitor, *mut c_void, *mut Rect, isize) -> i32;

    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(p: *mut Punct) -> i32;
        fn EnumDisplayMonitors(
            hdc: *mut c_void,
            clip: *const Rect,
            f: Enumerare,
            date: isize,
        ) -> i32;
        fn GetMonitorInfoW(m: Hmonitor, info: *mut InfoMonitor) -> i32;
    }
    #[link(name = "shcore")]
    extern "system" {
        fn GetDpiForMonitor(m: Hmonitor, fel: i32, x: *mut u32, y: *mut u32) -> i32;
    }

    unsafe extern "system" fn unul(m: Hmonitor, _: *mut c_void, _: *mut Rect, date: isize) -> i32 {
        // SAFETY: `date` e adresa vectorului din `citeste`, viu pe toata
        // durata lui `EnumDisplayMonitors` (apel sincron).
        let v = unsafe { &mut *(date as *mut Vec<Monitor>) };
        let mut info = InfoMonitor {
            cb_size: std::mem::size_of::<InfoMonitor>() as u32,
            rc_monitor: Rect::default(),
            rc_work: Rect::default(),
            dw_flags: 0,
        };
        // SAFETY: `info` are `cb_size` pus, cum cere API-ul
        if unsafe { GetMonitorInfoW(m, &mut info) } == 0 {
            return 1;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        // 0 = MDT_EFFECTIVE_DPI; la esec ramane 96 (100%)
        // SAFETY: pointerii sunt la variabile locale
        let _ = unsafe { GetDpiForMonitor(m, 0, &mut dx, &mut dy) };
        let r = info.rc_work;
        if r.right > r.left && r.bottom > r.top {
            v.push(Monitor {
                lucru: Dreptunghi {
                    x: r.left,
                    y: r.top,
                    latime: (r.right - r.left) as u32,
                    inaltime: (r.bottom - r.top) as u32,
                },
                scara: dx.max(96) as f32 / 96.0,
            });
        }
        1
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(proces: u32) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            fereastra: *mut c_void,
            text: *const u16,
            titlu: *const u16,
            fel: u32,
        ) -> i32;
    }

    pub fn arata_eroare(mesaj: &str) -> bool {
        let lat = |s: &str| {
            s.encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<u16>>()
        };
        let (text, titlu) = (lat(mesaj), lat("GMotion"));
        // MB_OK | MB_ICONERROR | MB_SETFOREGROUND
        // SAFETY: sirurile sunt terminate cu zero si traiesc cat tine apelul
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                titlu.as_ptr(),
                0x10 | 0x1_0000,
            ) != 0
        }
    }

    pub fn leaga_consola_parinte() -> bool {
        // ATTACH_PARENT_PROCESS; esueaza (si nu e nimic de facut) cand
        // parintele n-are consola, adica la dublu clic din Explorer
        // SAFETY: apel fara pointeri
        unsafe { AttachConsole(u32::MAX) != 0 }
    }

    pub fn citeste() -> (Vec<Monitor>, Option<(i32, i32)>) {
        let mut v: Vec<Monitor> = Vec::new();
        // SAFETY: callback-ul primeste adresa lui `v` si o foloseste doar cat
        // tine apelul
        unsafe {
            EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                unul,
                &mut v as *mut Vec<Monitor> as isize,
            )
        };
        let mut p = Punct::default();
        // SAFETY: `p` e local
        let cursor = (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y));
        (v, cursor)
    }
}

#[cfg(test)]
mod teste_consola {
    #[test]
    fn consola_parinte_nu_cade_si_pe_linux_nu_face_nimic() {
        let legata = super::leaga_consola_parinte();
        if !cfg!(windows) {
            assert!(!legata);
        }
    }

    #[test]
    fn mesajul_de_pornire_spune_eroarea_si_jurnalul() {
        let j = std::path::Path::new("C:/jurnale/gmotion-1.log");
        let m = super::mesaj_eroare_pornire("  GM-DB-003: nu pot citi sesiunile \n", Some(j));
        assert!(m.contains("nu a putut porni"));
        assert!(
            m.contains("GM-DB-003: nu pot citi sesiunile\n\nJurnalul: C:/jurnale/gmotion-1.log")
        );
        assert!(!super::mesaj_eroare_pornire("x", None).contains("Jurnalul"));
        if !cfg!(windows) {
            assert!(!super::arata_eroare_pornire("x"));
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn monitor(x: i32, latime: u32, inaltime: u32, scara: f32) -> Monitor {
        Monitor {
            lucru: Dreptunghi {
                x,
                y: 0,
                latime,
                inaltime,
            },
            scara,
        }
    }

    #[test]
    fn porneste_centrata_pe_monitorul_cursorului() {
        let m = [monitor(0, 1920, 1040, 1.0), monitor(1920, 2560, 1400, 1.0)];
        let g = alege_geometria(None, &m, Some((2500, 300))).expect("geometrie");
        assert_eq!((g.latime, g.inaltime), (1440, 900));
        assert_eq!(g.x, 1920 + (2560 - 1440) / 2);
        assert_eq!(g.y, (1400 - 900) / 2);
    }

    #[test]
    fn pe_un_laptop_marit_nu_iese_din_ecran() {
        // 1920x1080 la 150%, bara jos: 1440x900 logici ar fi 2160x1350 fizici
        let m = [monitor(0, 1920, 1032, 1.5)];
        let g = alege_geometria(None, &m, Some((10, 10))).expect("geometrie");
        assert!(g.latime <= 1920 && g.inaltime <= 1032, "{g:?}");
        assert!(g.x >= 0 && g.y >= 0);
        assert!(g.x as u32 + g.latime <= 1920 && g.y as u32 + g.inaltime <= 1032);
    }

    #[test]
    fn reia_locul_de_data_trecuta_daca_monitorul_mai_exista() {
        let m = [monitor(0, 1920, 1040, 1.0), monitor(1920, 1920, 1040, 1.0)];
        let s = Dreptunghi {
            x: 2000,
            y: 50,
            latime: 1200,
            inaltime: 800,
        };
        assert_eq!(alege_geometria(Some(s), &m, Some((10, 10))), Some(s));
        // monitorul al doilea a fost scos: pe al cursorului, centrata
        let g = alege_geometria(Some(s), &m[..1], Some((10, 10))).expect("geometrie");
        assert!(g.x < 1920, "{g:?}");
    }

    #[test]
    fn locul_de_data_trecuta_se_incadreaza_in_monitor() {
        let m = [monitor(0, 1366, 728, 1.0)];
        let s = Dreptunghi {
            x: 600,
            y: 200,
            latime: 1440,
            inaltime: 900,
        };
        let g = alege_geometria(Some(s), &m, None).expect("geometrie");
        assert_eq!((g.x, g.y, g.latime, g.inaltime), (0, 0, 1366, 728));
    }

    #[test]
    fn fara_monitoare_decide_sistemul() {
        assert_eq!(alege_geometria(None, &[], Some((1, 1))), None);
        // cursorul in afara oricarui monitor: primul
        let m = [monitor(0, 1920, 1040, 1.0)];
        assert!(alege_geometria(None, &m, Some((-5000, 0))).is_some());
    }
}

/// Latura de care se trage si cat: unde ajunge fereastra. Pozitia si
/// marimea sunt in pixeli fizici, `[x, y, latime, inaltime]`; `scara` e
/// marirea monitorului, fiindca minimul ferestrei (900 x 560) e in pixeli
/// logici, ca `min-width` din shell. Pana pe 2026-12-14 minimul era in
/// fizici: la 125% tragerea cerea 900, sistemul tinea 1125, iar tragerea de
/// stanga muta fereastra fara s-o strice — fereastra „mergea" si sacada.
///
/// Fara rama de sistem nu exista nimeni care sa opreasca fereastra sa se
/// faca de 2 pixeli: de-aia minimul e aici, si tragerea de marginea de sus
/// sau de stanga **muta si coltul**, altfel marginea opusa ar fugi.
pub fn geometrie_trasa(latura: &str, dx: i32, dy: i32, g: [i32; 4], scara: f32) -> [i32; 4] {
    let scara = if scara.is_finite() && scara > 0.0 {
        scara
    } else {
        1.0
    };
    let min_l = (MIN_LATIME * scara).ceil() as i32;
    let min_i = (MIN_INALTIME * scara).ceil() as i32;
    let [mut x, mut y, mut l, mut i] = g;
    if latura.contains("dreapta") {
        l = (l + dx).max(min_l);
    }
    if latura.contains("stanga") {
        let nou = (l - dx).max(min_l);
        x += l - nou;
        l = nou;
    }
    if latura.contains("jos") {
        i = (i + dy).max(min_i);
    }
    if latura.contains("sus") {
        let nou = (i - dy).max(min_i);
        y += i - nou;
        i = nou;
    }
    [x, y, l, i]
}

/// Cea mai mica fereastra, in pixeli logici (`min-width` / `min-height` din
/// shell).
pub const MIN_LATIME: f32 = 900.0;
pub const MIN_INALTIME: f32 = 560.0;

/// O margine trasa, ancorata la apasare: mouse-ul si fereastra de atunci,
/// in pixeli fizici ai desktopului. Fiecare miscare da geometria **absolut**,
/// fata de ancora, nu adunand delte: o delta citita fata de o margine care
/// tocmai s-a mutat (marimea noua n-a ajuns inca in layout) se aduna de doua
/// ori, fereastra trece de mouse, apoi se intoarce — sacadarea de la resize
/// (Mihai, 2026-12-14). Cu ancora, o miscare citita prost se corecteaza la
/// urmatoarea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TragereMargine {
    latura: String,
    mouse: (i32, i32),
    fereastra: [i32; 4],
}

impl TragereMargine {
    /// Apasarea pe `latura`, cu mouse-ul la `mouse` (desktop, fizic) si
    /// fereastra la `fereastra` (`[x, y, latime, inaltime]`).
    pub fn noua(latura: &str, mouse: (i32, i32), fereastra: [i32; 4]) -> Self {
        TragereMargine {
            latura: latura.to_string(),
            mouse,
            fereastra,
        }
    }

    /// Unde ajunge fereastra cu mouse-ul la `mouse`.
    pub fn geometria(&self, mouse: (i32, i32), scara: f32) -> [i32; 4] {
        geometrie_trasa(
            &self.latura,
            mouse.0 - self.mouse.0,
            mouse.1 - self.mouse.1,
            self.fereastra,
            scara,
        )
    }
}

/// Un punct din fereastra (pixeli logici) pe desktop (pixeli fizici), cu
/// fereastra la `pozitie` si marirea `scara`.
pub fn pe_desktop(pozitie: (i32, i32), punct: (f32, f32), scara: f32) -> (i32, i32) {
    (
        pozitie.0 + (punct.0 * scara).round() as i32,
        pozitie.1 + (punct.1 * scara).round() as i32,
    )
}

#[cfg(test)]
mod teste_margine {
    use super::{geometrie_trasa, pe_desktop, TragereMargine};

    #[test]
    fn tragerea_de_margini_creste_si_muta_coltul() {
        let g = [100, 200, 1000, 700];
        // dreapta si jos cresc, coltul din stanga-sus sta pe loc
        assert_eq!(
            geometrie_trasa("dreapta", 50, 0, g, 1.0),
            [100, 200, 1050, 700]
        );
        assert_eq!(geometrie_trasa("jos", 0, 40, g, 1.0), [100, 200, 1000, 740]);
        // stanga si sus muta coltul cu exact cat s-a tras
        assert_eq!(
            geometrie_trasa("stanga", -50, 0, g, 1.0),
            [50, 200, 1050, 700]
        );
        assert_eq!(
            geometrie_trasa("sus", 0, -40, g, 1.0),
            [100, 160, 1000, 740]
        );
        // coltul misca pe amandoua
        assert_eq!(
            geometrie_trasa("jos-dreapta", 10, 20, g, 1.0),
            [100, 200, 1010, 720]
        );
        // sub minim nu se poate, si nici coltul nu mai pleaca
        assert_eq!(
            geometrie_trasa("stanga", 500, 0, [100, 200, 1000, 700], 1.0),
            [200, 200, 900, 700]
        );
        assert_eq!(
            geometrie_trasa("sus", 0, 500, [100, 200, 1000, 700], 1.0),
            [100, 340, 1000, 560]
        );
    }

    #[test]
    fn minimul_e_in_pixeli_logici() {
        // la 125% fereastra nu coboara sub 1125 x 700 fizici; tragerea de
        // stanga nu mai muta fereastra cand s-a oprit la minim
        let g = [100, 200, 1200, 800];
        assert_eq!(
            geometrie_trasa("stanga", 300, 0, g, 1.25),
            [175, 200, 1125, 800]
        );
        assert_eq!(
            geometrie_trasa("sus", 0, 300, g, 1.25),
            [100, 300, 1200, 700]
        );
        // o scara stricata nu scoate minimul din uz
        assert_eq!(
            geometrie_trasa("dreapta", -900, 0, g, f32::NAN),
            [100, 200, 900, 800]
        );
    }

    #[test]
    fn tragerea_e_absoluta_fata_de_apasare() {
        let t = TragereMargine::noua("dreapta", (1300, 500), [100, 200, 1200, 800]);
        // acelasi mouse da aceeasi fereastra, oricate miscari au fost
        // intre ele: nicio delta nu se aduna
        let a = t.geometria((1350, 510), 1.0);
        let _ = t.geometria((1500, 510), 1.0);
        assert_eq!(t.geometria((1350, 510), 1.0), a);
        assert_eq!(a, [100, 200, 1250, 800]);
        // inapoi la punctul apasarii: fereastra de la inceput
        assert_eq!(t.geometria((1300, 500), 1.0), [100, 200, 1200, 800]);
    }

    #[test]
    fn punctul_din_fereastra_ajunge_pe_desktop_la_scara() {
        assert_eq!(pe_desktop((100, 50), (10.0, 4.0), 1.0), (110, 54));
        assert_eq!(pe_desktop((-1920, 0), (10.0, 4.0), 1.5), (-1905, 6));
    }
}
