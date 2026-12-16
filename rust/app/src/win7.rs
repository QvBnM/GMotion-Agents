//! Ce lipseste pe Windows 7 din bibliotecile pe care le cere `windows-core`
//! (adus de `fontique`, fonturile lui Slint prin DirectWrite).
//!
//! **Se strica astfel:** `gmotion-ui.exe` nu porneste deloc pe Windows 7 /
//! Server 2008 R2 („nu s-a gasit combase.dll"), desi codul nostru nu cheama
//! nimic de acolo. `windows-core` 0.62 leaga `combase.dll`
//! (`CoCreateFreeThreadedMarshaler`, `CoTaskMemFree`) si
//! `api-ms-win-core-winrt-error-l1-1-0.dll` (`RoOriginateErrorW`), care pe 7
//! nu exista; CI-ul le prinde cu `unelte/importuri-win7.py`.
//!
//! De aceea `build.rs` le incarca intarziat (`/DELAYLOAD`), iar carligul de
//! mai jos e chemat doar cand incarcarea cade, deci doar pe Windows 7: in
//! locul lui `combase.dll` da `ole32.dll` (unde stau aceleasi functii pe 7),
//! iar `RoOriginateErrorW` devine o functie care nu face nimic (pe 7 nu
//! exista erori WinRT de raportat; eroarea in sine ajunge tot la apelant).
//! Orice alta incarcare cazuta ramane cazuta, ca inainte.

use std::ffi::{c_void, CStr};

/// `DelayLoadProc` din `delayimp.h`.
#[repr(C)]
pub struct ProceduraIntarziata {
    pe_nume: i32,
    /// `szProcName` cand `pe_nume` e nenul, altfel ordinalul.
    nume_sau_ordinal: *const u8,
}

/// `DelayLoadInfo` din `delayimp.h`.
#[repr(C)]
pub struct InfoIntarziat {
    marime: u32,
    descriere: *const c_void,
    adresa: *mut *const c_void,
    dll: *const u8,
    procedura: ProceduraIntarziata,
    modul_curent: *mut c_void,
    functia_curenta: *const c_void,
    ultima_eroare: u32,
}

const INCARCARE_CAZUTA: u32 = 3; // dliFailLoadLib
const FUNCTIE_CAZUTA: u32 = 4; // dliFailGetProc

type Carlig = unsafe extern "system" fn(u32, *const InfoIntarziat) -> *const c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(nume: *const u16) -> *mut c_void;
    fn GetModuleHandleW(nume: *const u16) -> *mut c_void;
}

/// Citit de `delayimp.lib` (`__pfnDliFailureHook2`): fara el, o incarcare
/// intarziata cazuta opreste procesul.
#[allow(non_upper_case_globals)]
#[no_mangle]
#[used]
pub static __pfnDliFailureHook2: Option<Carlig> = Some(carlig);

unsafe extern "system" fn carlig(ce: u32, info: *const InfoIntarziat) -> *const c_void {
    let Some(info) = (unsafe { info.as_ref() }) else {
        return std::ptr::null();
    };
    if info.dll.is_null() {
        return std::ptr::null();
    }
    let dll = unsafe { CStr::from_ptr(info.dll.cast()) }.to_bytes();
    match ce {
        INCARCARE_CAZUTA if dll.eq_ignore_ascii_case(b"combase.dll") => {
            let nume: Vec<u16> = "ole32.dll\0".encode_utf16().collect();
            unsafe { LoadLibraryW(nume.as_ptr()) }.cast_const()
        }
        // nicio biblioteca de pe 7 nu are functia: modulul nostru tine locul,
        // iar cautarea functiei cade mai jos, unde primeste inlocuitorul
        INCARCARE_CAZUTA if dll.eq_ignore_ascii_case(b"api-ms-win-core-winrt-error-l1-1-0.dll") => {
            unsafe { GetModuleHandleW(std::ptr::null()) }.cast_const()
        }
        FUNCTIE_CAZUTA
            if dll.eq_ignore_ascii_case(b"api-ms-win-core-winrt-error-l1-1-0.dll")
                && info.procedura.pe_nume != 0
                && !info.procedura.nume_sau_ordinal.is_null()
                && unsafe { CStr::from_ptr(info.procedura.nume_sau_ordinal.cast()) }.to_bytes()
                    == b"RoOriginateErrorW" =>
        {
            ro_originate_error_w as *const c_void
        }
        _ => std::ptr::null(),
    }
}

/// Inlocuitorul lui `RoOriginateErrorW` pe Windows 7: nu raporteaza nimic
/// (`FALSE`), cum face si functia reala cand nu are unde.
unsafe extern "system" fn ro_originate_error_w(_: i32, _: u32, _: *const u16) -> i32 {
    0
}
