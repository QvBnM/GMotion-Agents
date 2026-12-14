//! Glifele intro-ului D, in pixeli: cifrele bitilor si literele marcii
//! (`g`, `Motion`), randate o data din Geist Mono 500 (`unelte/glife-intro.py`)
//! si puse aici ca acoperire. fereastra n-are rasterizator de fonturi, iar
//! intro-ul isi deseneaza marca intr-o singura imagine pe cadru.
//!
//! **Se strica astfel:** o litera iese granulata sau mutata fata de linia de
//! baza, ori o cifra mica se face pata (nivelul de micsorare ales prost).

use std::sync::OnceLock;

/// Marimea la care sunt randate glifele, in pixeli pe em.
const EM: f32 = 160.0;

/// O glifa la un nivel de micsorare: acoperirea 0..1, cu originea scrisului
/// (stanga, linia de baza) la `(-stanga, -sus)` in imagine.
struct Nivel {
    lat: usize,
    inalt: usize,
    /// cati pixeli din `EM` are un pixel de aici
    pas: f32,
    acop: Vec<f32>,
}

struct Glifa {
    c: char,
    stanga: f32,
    sus: f32,
    avans: f32,
    niveluri: Vec<Nivel>,
}

fn citeste() -> Vec<Glifa> {
    let d: &[u8] = include_bytes!("../fonturi/glife-intro.bin");
    let mut r = Vec::new();
    if d.len() < 5 || &d[..4] != b"GLF1" {
        return r;
    }
    let n = d[4] as usize;
    let mut i = 5;
    let u16_ = |o: usize| u16::from_le_bytes([d[o], d[o + 1]]);
    let i16_ = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]);
    for _ in 0..n {
        if i + 11 > d.len() {
            break;
        }
        let c = d[i] as char;
        let (w, h) = (u16_(i + 1) as usize, u16_(i + 3) as usize);
        let (st, su, av) = (i16_(i + 5) as f32, i16_(i + 7) as f32, u16_(i + 9) as f32);
        i += 11;
        if i + w * h > d.len() {
            break;
        }
        let baza = Nivel {
            lat: w,
            inalt: h,
            pas: 1.0,
            acop: d[i..i + w * h].iter().map(|&v| v as f32 / 255.0).collect(),
        };
        i += w * h;
        // niveluri la jumatate, ca o cifra de 9 px sa nu fie esantionata
        // din glifa de 160 (ar iesi zgomot)
        let mut niveluri = vec![baza];
        while let Some(u) = niveluri.last() {
            if u.lat < 6 || u.inalt < 6 {
                break;
            }
            let (lw, lh) = (u.lat / 2, u.inalt / 2);
            let mut a = vec![0f32; lw * lh];
            for y in 0..lh {
                for x in 0..lw {
                    let s = |xx: usize, yy: usize| u.acop[yy * u.lat + xx];
                    a[y * lw + x] = (s(2 * x, 2 * y)
                        + s(2 * x + 1, 2 * y)
                        + s(2 * x, 2 * y + 1)
                        + s(2 * x + 1, 2 * y + 1))
                        / 4.0;
                }
            }
            let pas = u.pas * 2.0;
            niveluri.push(Nivel {
                lat: lw,
                inalt: lh,
                pas,
                acop: a,
            });
        }
        r.push(Glifa {
            c,
            stanga: st,
            sus: su,
            avans: av,
            niveluri,
        });
    }
    r
}

fn glife() -> &'static [Glifa] {
    static G: OnceLock<Vec<Glifa>> = OnceLock::new();
    G.get_or_init(citeste)
}

/// Latimea unui caracter la marimea `marime` (fontul e monospatiat: 0,6 em).
pub fn avans(marime: f32) -> f32 {
    glife().first().map(|g| g.avans / EM).unwrap_or(0.6) * marime
}

/// Exista glifa pentru caracterul asta? Setul e doar `01gmMotin`; pentru
/// altceva `scrie` nu deseneaza nimic.
pub fn are(c: char) -> bool {
    glife().iter().any(|g| g.c == c)
}

/// Acoperirea caracterului `c` scris cu marimea `marime` (pixeli pe em), cu
/// originea (stanga, linia de baza) in `(x, y)`: cheama `pune(px, py, a)`
/// pentru fiecare pixel atins. Pozitia e cu subpixeli: un caracter care se
/// misca nu sare din pixel in pixel.
pub fn scrie(c: char, x: f32, y: f32, marime: f32, mut pune: impl FnMut(i32, i32, f32)) {
    let Some(g) = glife().iter().find(|g| g.c == c) else {
        return;
    };
    if marime <= 0.5 {
        return;
    }
    // cati pixeli din glifa de 160 cad pe un pixel de aici
    let f = EM / marime;
    // nivelul cel mai mare care e inca mai fin decat pixelul de aici
    let nv = g
        .niveluri
        .iter()
        .rev()
        .find(|n| n.pas <= f.max(1.0))
        .unwrap_or(&g.niveluri[0]);
    let k = marime / EM;
    let x0 = x + g.stanga * k;
    let y0 = y + g.sus * k;
    let (w, h) = (g.niveluri[0].lat as f32 * k, g.niveluri[0].inalt as f32 * k);
    let (px0, py0) = (x0.floor() as i32, y0.floor() as i32);
    let (px1, py1) = ((x0 + w).ceil() as i32, (y0 + h).ceil() as i32);
    let esantion = |u: f32, v: f32| -> f32 {
        // biliniar in nivelul ales; u, v in pixelii nivelului
        let (u, v) = (u - 0.5, v - 0.5);
        let (iu, iv) = (u.floor(), v.floor());
        let (fu, fv) = (u - iu, v - iv);
        let a = |xx: f32, yy: f32| -> f32 {
            if xx < 0.0 || yy < 0.0 || xx >= nv.lat as f32 || yy >= nv.inalt as f32 {
                0.0
            } else {
                nv.acop[yy as usize * nv.lat + xx as usize]
            }
        };
        let s0 = a(iu, iv) * (1.0 - fu) + a(iu + 1.0, iv) * fu;
        let s1 = a(iu, iv + 1.0) * (1.0 - fu) + a(iu + 1.0, iv + 1.0) * fu;
        s0 * (1.0 - fv) + s1 * fv
    };
    for py in py0..py1 {
        for px in px0..px1 {
            // centrul pixelului, in pixelii nivelului
            let u = (px as f32 + 0.5 - x0) * f / nv.pas;
            let v = (py as f32 + 0.5 - y0) * f / nv.pas;
            let a = esantion(u, v);
            if a > 0.003 {
                pune(px, py, a);
            }
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn acoperire(c: char, marime: f32) -> f32 {
        let mut s = 0.0;
        scrie(c, 10.0, 40.0, marime, |_, _, a| s += a);
        s
    }

    #[test]
    fn glifele_marcii_si_ale_bitilor_exista() {
        for c in "01gmMotin".chars() {
            assert!(are(c), "lipseste {c}");
        }
        assert!(!are('x'));
        // monospatiat, 0,6 em
        assert!((avans(64.0) - 38.4).abs() < 0.01, "{}", avans(64.0));
    }

    #[test]
    fn cerneala_creste_cu_patratul_marimii() {
        // aceeasi litera la dublu: de patru ori cerneala (cu toleranta de
        // margine); altfel nivelul de micsorare e ales prost
        for c in ['0', 'M', 'g'] {
            let (a, b) = (acoperire(c, 20.0), acoperire(c, 40.0));
            let r = b / a;
            assert!((3.4..4.6).contains(&r), "{c}: {a} -> {b} ({r})");
        }
        assert_eq!(acoperire('x', 20.0), 0.0);
    }

    #[test]
    fn litera_sta_pe_linia_de_baza() {
        // `M` nu coboara sub linia de baza; `g` coboara (coada lui in Geist
        // Mono e ~0,14 em: 5-6 px la 40 px)
        let sub = |c: char| {
            let mut m = 0;
            scrie(c, 0.0, 50.0, 40.0, |_, y, a| {
                if a > 0.3 {
                    m = m.max(y)
                }
            });
            m
        };
        assert!(sub('M') <= 50, "M coboara la {}", sub('M'));
        assert!(sub('g') >= 54, "g nu coboara: {}", sub('g'));
    }
}
