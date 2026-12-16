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
    type DpiMonitor = unsafe extern "system" fn(Hmonitor, i32, *mut u32, *mut u32) -> i32;

    // `shcore.dll` exista doar de la Windows 8.1: legat static, exe-ul nu
    // pornea deloc pe Windows 7 / Server 2008 R2 („shcore.dll lipseste").
    // Se cauta la rulare; fara el, DPI-ul sistemului (acelasi pe toate
    // monitoarele, cum e pe Windows 7).
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(nume: *const u16) -> *mut c_void;
        fn GetProcAddress(modul: *mut c_void, nume: *const u8) -> *mut c_void;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetDC(fereastra: *mut c_void) -> *mut c_void;
        fn ReleaseDC(fereastra: *mut c_void, dc: *mut c_void) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn GetDeviceCaps(dc: *mut c_void, index: i32) -> i32;
    }

    fn dpi_monitor() -> Option<DpiMonitor> {
        static F: std::sync::OnceLock<Option<DpiMonitor>> = std::sync::OnceLock::new();
        *F.get_or_init(|| {
            let nume: Vec<u16> = "shcore.dll\0".encode_utf16().collect();
            // SAFETY: nume terminat cu zero; modulul ramane incarcat cat
            // traieste procesul, deci pointerul la functie ramane valid
            unsafe {
                let m = LoadLibraryW(nume.as_ptr());
                if m.is_null() {
                    return None;
                }
                let f = GetProcAddress(m, c"GetDpiForMonitor".as_ptr().cast());
                // SAFETY: semnatura e cea documentata a `GetDpiForMonitor`
                (!f.is_null()).then(|| std::mem::transmute::<*mut c_void, DpiMonitor>(f))
            }
        })
    }

    /// DPI-ul sistemului (`LOGPIXELSX`), cand nu exista DPI pe monitor.
    fn dpi_sistem() -> u32 {
        // SAFETY: DC-ul ecranului, eliberat imediat
        unsafe {
            let dc = GetDC(std::ptr::null_mut());
            if dc.is_null() {
                return 96;
            }
            let d = GetDeviceCaps(dc, 88);
            ReleaseDC(std::ptr::null_mut(), dc);
            u32::try_from(d).unwrap_or(96)
        }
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
        match dpi_monitor() {
            // 0 = MDT_EFFECTIVE_DPI; la esec ramane 96 (100%)
            // SAFETY: pointerii sunt la variabile locale
            Some(f) => {
                let _ = unsafe { f(m, 0, &mut dx, &mut dy) };
            }
            None => dx = dpi_sistem(),
        }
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

/// Apasarea la `punct` (pixeli fizici, in fereastra) cade pe marginea de
/// redimensionare, groasa de `margine` pixeli fizici, a unei ferestre de
/// `marime`? Aceeasi regula ca Slint cand porneste tragerea sistemului
/// (`resize-border-width`): asa diagnosticul stie ca bucla care urmeaza e
/// a sistemului, nu un sughit. Redimensionarea o face sistemul, nu
/// aplicatia: trase de mana, marginile costau ~500 ms pe pas pe Windows.
pub fn pe_margine(punct: (f64, f64), marime: (u32, u32), margine: f64) -> bool {
    let (x, y) = punct;
    let (l, i) = (f64::from(marime.0), f64::from(marime.1));
    margine > 0.0 && (x < margine || y < margine || x > l - margine || y > i - margine)
}

/// Apasarea la `punct` (pixeli logici, in fereastra) cade pe bara de titlu,
/// in afara butoanelor din dreapta? Acolo fereastra se muta prin sistem
/// (`drag_window`), ca la o fereastra cu rama.
///
/// `butoane` e `titlu-butoane` din shell: un buton nou in bara de titlu il
/// mareste, altfel apasarea pe buton muta fereastra. Nici asta, nici
/// `pe_margine` nu se vad cazand pe Linux fara manager de ferestre: o
/// schimbare aici se probeaza pe Windows.
pub fn pe_bara_titlu(punct: (f64, f64), latime: f64, inaltime_bara: f64, butoane: f64) -> bool {
    let (x, y) = punct;
    inaltime_bara > 0.0 && y >= 0.0 && y < inaltime_bara && x >= 0.0 && x < latime - butoane
}

#[cfg(test)]
mod teste_margine {
    use super::{pe_bara_titlu, pe_margine};

    #[test]
    fn apasarea_pe_bara_de_titlu_se_recunoaste() {
        // fereastra de 1200, bara de 30, butoanele 132 in dreapta
        assert!(pe_bara_titlu((10.0, 10.0), 1200.0, 30.0, 132.0));
        assert!(pe_bara_titlu((1067.0, 29.0), 1200.0, 30.0, 132.0));
        assert!(
            !pe_bara_titlu((1068.0, 10.0), 1200.0, 30.0, 132.0),
            "butonul"
        );
        assert!(
            !pe_bara_titlu((10.0, 30.0), 1200.0, 30.0, 132.0),
            "sub bara"
        );
        // fara bara de titlu (capturi, teste) nimic nu muta fereastra
        assert!(!pe_bara_titlu((10.0, 0.0), 1200.0, 0.0, 132.0));
    }

    #[test]
    fn apasarea_pe_margine_se_recunoaste() {
        let m = (1200, 800);
        assert!(pe_margine((2.0, 400.0), m, 5.0), "stanga");
        assert!(pe_margine((1197.0, 400.0), m, 5.0), "dreapta");
        assert!(pe_margine((600.0, 1.0), m, 5.0), "sus");
        assert!(pe_margine((600.0, 799.0), m, 5.0), "jos");
        assert!(pe_margine((1199.0, 799.0), m, 5.0), "colt");
        assert!(!pe_margine((600.0, 400.0), m, 5.0), "mijloc");
        assert!(
            !pe_margine((5.0, 400.0), m, 5.0),
            "chiar la grosime: inauntru"
        );
        // fara bara de titlu marginea e 0: nicio apasare nu e pe ea
        assert!(!pe_margine((0.0, 0.0), m, 0.0));
    }
}
