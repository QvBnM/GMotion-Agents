//! Pe Windows (MSVC): `gmotion-ui` incarca intarziat bibliotecile pe care
//! Windows 7 nu le are; inlocuitorii lor sunt in `src/win7.rs`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if windows && msvc {
        for dll in ["combase.dll", "api-ms-win-core-winrt-error-l1-1-0.dll"] {
            println!("cargo:rustc-link-arg-bin=gmotion-ui=/DELAYLOAD:{dll}");
        }
        println!("cargo:rustc-link-arg-bin=gmotion-ui=delayimp.lib");
    }
}
