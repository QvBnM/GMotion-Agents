//! Intro-ul D, animatia de pornire: o singura functie de timp, `cadru(t)`,
//! portata din macheta (`cercetare/machete/logo-d/intro.html`, varianta
//! aleasa: text „carbiti", fundal abstract, punctul D). Nucleul se naste din
//! date, fagurii vin din fundal si inchid globul, o raza il strabate, apoi
//! `g m Motion` iese din biti; ` m` se sterge, `M` vine in locul lui, globul
//! se desface in biti din care se tese sfera noua; totul se strange in dala
//! barii laterale si implodeaza. Ultimul pas, iesirea logo-ului in bara, e
//! `iesire_in_bara`.
//!
//! **Se strica astfel:** cadrul de la un `t` nu mai seamana cu macheta la
//! acelasi `t` (o constanta portata gresit, o ordine de desen schimbata), sau
//! un cadru ajunge sa coste prea mult pentru randarea software.

use crate::glife;
use crate::marca::{self, Panza, OE, OF, OV};
use slint::Image;
use std::sync::{Arc, Mutex, OnceLock};

// ---- timpul
/// Intarzierea textului fata de glob, in macheta (`DL`).
pub const DL: f32 = 1.4;
/// Cand dispare intro-ul si apare, fara tranzitie, ecranul aplicatiei.
pub const T_APLICATIE: f32 = DL + 12.95;
/// Cand logo-ul a iesit de tot in capul barii: intro-ul s-a terminat.
pub const T_GATA: f32 = DL + 13.55;

/// Cat tine intro-ul pe ceas, in secunde. Povestea ramane intreaga (toate
/// cifrele de mai jos sunt ale machetei, in timpul ei), dar se joaca mai
/// repede: pe o masina fara placa video un cadru plin costa 23-26 ms, deci
/// 14,95 s de intro inseamna ~575 de cadre sacadate la fiecare pornire
/// (audit viteza 2026-12-16, K-VIT-RANDARE-1; scurtarea e alegerea lui
/// Mihai, JURNAL 2026-12-16). Se schimba doar aici.
pub const DURATA: f32 = 3.0;

/// De cate ori mai repede curge timpul machetei fata de ceasul real.
/// `timpul_machetei(secunde_reale)` il aplica.
pub const VITEZA: f32 = T_GATA / DURATA;

/// Timpul machetei la care s-a ajuns dupa `secunde` de la prima bataie a
/// ceasului. Ceasul masoara timp real (nu numara cadre), deci pe o masina
/// inceata cadrele se sar, nu se intarzie.
#[must_use]
pub fn timpul_machetei(secunde: f32) -> f32 {
    secunde * VITEZA
}

/// Culorile textelor scrise de fereastra peste intro: Before (chihlimbar),
/// After (turcoaz) si textul tert. Aceleasi ca in desen.
pub const CULORI: [[u8; 3]; 3] = [[251, 191, 36], [34, 211, 238], [125, 135, 171]];

// ---- scena machetei, in pixeli logici ai ei
const W: f64 = 1440.0;
const H: f64 = 900.0;
const GY: f64 = 402.0;
const R: f64 = 96.0;
/// latimea unui caracter din `g m Motion` (Geist Mono 500, 64 px)
const CW: f64 = 38.4;
const CX: f64 = W / 2.0 - (2.0 * R + 60.0 + CW * 9.0) / 2.0 + R;
const TX: f64 = CX + R + 60.0;
const TY: f64 = GY + 22.0;
const TAG_Y: f64 = GY + R * 1.55;
/// cat tine textul din dala: `g m` (3,36 caractere) si `Motion`
const DTXT: f64 = CW * 3.36 + CW * 6.0;

type C3 = [f64; 3];
const AMB: C3 = [251.0, 191.0, 36.0];
const AMB_F: C3 = [245.0, 158.0, 11.0];
const AMB_H: C3 = [254.0, 240.0, 138.0];
const AMB_N: C3 = [254.0, 249.0, 195.0];
const TUR: C3 = [34.0, 211.0, 238.0];
const TUR_F: C3 = [6.0, 182.0, 212.0];
const TUR_H: C3 = [186.0, 246.0, 255.0];
const TUR_N: C3 = [224.0, 242.0, 254.0];
const AURA0: C3 = [249.0, 115.0, 22.0];
const AURA1: C3 = [6.0, 182.0, 212.0];
const ALB_CALD: C3 = [255.0, 248.0, 200.0];
const TEXT: C3 = [238.0, 241.0, 255.0];
const TERT: C3 = [125.0, 135.0, 171.0];
const ALB: C3 = [255.0, 255.0, 255.0];

// ---- ajutoare, ca in macheta (in f64, ca sa iasa aceleasi numere)
fn cl(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
fn ez(x: f64) -> f64 {
    1.0 - (1.0 - cl(x)).powi(3)
}
fn ezio(x: f64) -> f64 {
    let x = cl(x);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}
fn seg(t: f64, a: f64, b: f64) -> f64 {
    cl((t - a) / (b - a))
}
fn sm(t: f64, a: f64, b: f64) -> f64 {
    ezio(seg(t, a, b))
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn hs(i: f64) -> f64 {
    let h = (i * 12.9898 + 0.31).sin() * 43758.5453;
    h - h.floor()
}
/// Amestecul din macheta: rotunjit la intregi, ca acolo.
fn mix(a: C3, b: C3, t: f64) -> C3 {
    let t = cl(t);
    [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * t).round())
}
fn heat(h: f64) -> C3 {
    const ST: [(f64, C3); 5] = [
        (0.0, [90.0, 12.0, 0.0]),
        (0.35, [200.0, 50.0, 10.0]),
        (0.65, [249.0, 115.0, 22.0]),
        (0.85, [251.0, 191.0, 36.0]),
        (1.0, [255.0, 236.0, 190.0]),
    ];
    for i in 1..ST.len() {
        if h <= ST[i].0 {
            let t = (h - ST[i - 1].0) / (ST[i].0 - ST[i - 1].0);
            return mix(ST[i - 1].1, ST[i].1, t);
        }
    }
    ST[4].1
}
fn rot(p: C3, ry: f64, rx: f64, rz: f64) -> C3 {
    let (cy, sy) = (ry.cos(), ry.sin());
    let (x1, z1) = (p[0] * cy - p[2] * sy, p[0] * sy + p[2] * cy);
    let (cx, sx) = (rx.cos(), rx.sin());
    let (y2, z2) = (p[1] * cx - z1 * sx, p[1] * sx + z1 * cx);
    let (cz, sz) = (rz.cos(), rz.sin());
    [x1 * cz - y2 * sz, x1 * sz + y2 * cz, z2]
}
fn norm(p: C3) -> C3 {
    let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    [p[0] / l, p[1] / l, p[2] / l]
}
fn dot(a: C3, b: C3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: C3, b: C3) -> C3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len3(a: C3) -> f64 {
    dot(a, a).sqrt()
}
fn c32(c: C3) -> [f32; 3] {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}
/// Bitul care palpaie: `hs(i * 17 + floor(t * rata)) > 0,5`.
fn bitc(i: f64, t: f64, rata: f64) -> char {
    if hs(i * 17.0 + (t * rata).floor()) > 0.5 {
        '1'
    } else {
        '0'
    }
}
fn bezier(a: (f64, f64), c: (f64, f64), b: (f64, f64), e: f64) -> (f64, f64) {
    (
        (1.0 - e) * (1.0 - e) * a.0 + 2.0 * (1.0 - e) * e * c.0 + e * e * b.0,
        (1.0 - e) * (1.0 - e) * a.1 + 2.0 * (1.0 - e) * e * c.1 + e * e * b.1,
    )
}

// ---- geometria globului: fagurii (Goldberg, dual de icosaedru subdivizat)
struct Celula {
    c: C3,
    k: Vec<C3>,
    sus: bool,
    w: f64,
}

fn geodez(freq: usize) -> Vec<Celula> {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let bv: Vec<C3> = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .iter()
    .map(|v| norm(*v))
    .collect();
    let bf: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let mut harta: std::collections::HashMap<(i64, i64, i64), usize> = Default::default();
    let mut c: Vec<C3> = Vec::new();
    let mut tri: Vec<([usize; 3], C3)> = Vec::new();
    // Math.round din JS: jumatatile urca spre +infinit
    let rjs = |a: f64| (a + 0.5).floor() as i64;
    let mut add = |p: C3, c: &mut Vec<C3>| -> usize {
        let n = norm(p);
        let k = (rjs(n[0] * 1e4), rjs(n[1] * 1e4), rjs(n[2] * 1e4));
        if let Some(i) = harta.get(&k) {
            return *i;
        }
        c.push(n);
        harta.insert(k, c.len() - 1);
        c.len() - 1
    };
    let f = freq as f64;
    for [a, b, cc] in bf {
        let (pa, pb, pc) = (bv[a], bv[b], bv[cc]);
        let mut g: Vec<Vec<usize>> = Vec::new();
        for i in 0..=freq {
            let mut rand = Vec::new();
            for j in 0..=(freq - i) {
                let k = (freq - i - j) as f64;
                let (fi, fj) = (i as f64, j as f64);
                let p = [0, 1, 2].map(|q| (pa[q] * k + pb[q] * fi + pc[q] * fj) / f);
                rand.push(add(p, &mut c));
            }
            g.push(rand);
        }
        let mut t3 = |p: usize, q: usize, r: usize, c: &Vec<C3>| {
            let m = norm([0, 1, 2].map(|i| c[p][i] + c[q][i] + c[r][i]));
            tri.push(([p, q, r], m));
        };
        for i in 0..freq {
            for j in 0..(freq - i) {
                t3(g[i][j], g[i + 1][j], g[i][j + 1], &c);
                if i + j < freq - 1 {
                    t3(g[i + 1][j], g[i + 1][j + 1], g[i][j + 1], &c);
                }
            }
        }
    }
    c.iter()
        .enumerate()
        .map(|(i, &cv)| {
            let mut adj: Vec<C3> = tri
                .iter()
                .filter(|t| t.0.contains(&i))
                .map(|t| t.1)
                .collect();
            let ax = if cv[1].abs() > 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let u = norm(cross(ax, cv));
            let v = cross(cv, u);
            adj.sort_by(|p, q| {
                let a = dot(*p, v).atan2(dot(*p, u));
                let b = dot(*q, v).atan2(dot(*q, u));
                a.total_cmp(&b)
            });
            let r = (i * 37 + 13) % 19;
            let w = if r == 0 || r == 7 {
                0.03
            } else if r % 4 == 1 {
                0.62
            } else if r % 3 == 0 {
                0.38
            } else {
                0.22
            };
            Celula {
                c: cv,
                k: adj,
                sus: cv[1] <= 0.0,
                w,
            }
        })
        .collect()
}

/// Fiecare emisfera se termina pe ecuator: fagurii care il trec se taie in
/// doua, cate o bucata pentru fiecare.
fn taie_ecuator(cel: Vec<Celula>) -> Vec<Celula> {
    let mut r = Vec::new();
    for c in cel {
        let sus0 = c.k.iter().all(|q| q[1] <= 1e-9);
        let jos0 = c.k.iter().all(|q| q[1] >= -1e-9);
        if sus0 || jos0 {
            let sus = if sus0 && !jos0 {
                true
            } else if jos0 && !sus0 {
                false
            } else {
                c.sus
            };
            r.push(Celula { sus, ..c });
            continue;
        }
        for sus in [true, false] {
            let in_ = |q: &C3| if sus { q[1] <= 1e-9 } else { q[1] >= -1e-9 };
            let mut o = Vec::new();
            for i in 0..c.k.len() {
                let (a, b) = (c.k[i], c.k[(i + 1) % c.k.len()]);
                if in_(&a) {
                    o.push(a);
                }
                if in_(&a) != in_(&b) {
                    let t = a[1] / (a[1] - b[1]);
                    o.push(norm([
                        a[0] + (b[0] - a[0]) * t,
                        0.0,
                        a[2] + (b[2] - a[2]) * t,
                    ]));
                }
            }
            if o.len() < 3 {
                continue;
            }
            let n = o.len() as f64;
            let m = o.iter().fold([0.0; 3], |s, q| {
                [s[0] + q[0] / n, s[1] + q[1] / n, s[2] + q[2] / n]
            });
            r.push(Celula {
                c: norm(m),
                k: o,
                sus,
                w: c.w,
            });
        }
    }
    r
}

/// Datele intro-ului calculate o data: geometria, simularile cu pas fix
/// (acelasi `t` da mereu acelasi cadru) si fundalul abstract.
struct Lume {
    cel: Vec<Celula>,
    rang: Vec<f64>,
    ori: Vec<C3>,
    atom: Vec<[f64; 5]>,
    loviri: Vec<(f64, C3, f64)>,
    nuc: Vec<[f64; 7]>,
    fire: Vec<Fir>,
}

struct Fir {
    pts: [(f64, f64); 4],
    sus: Option<bool>,
    patrat: bool,
}

const ORI_DT: f64 = 1.0 / 240.0;
const ATOM_T0: f64 = 3.55;
const ATOM_DT: f64 = 1.0 / 300.0;
const NUC_DT: f64 = 1.0 / 240.0;
const VE: C3 = [6.2, -7.4, 8.1];

fn lume() -> &'static Lume {
    static L: OnceLock<Lume> = OnceLock::new();
    L.get_or_init(|| {
        let cel = taie_ecuator(geodez(3));
        // ordinea in care pleaca fagurii: emisfera de sus intai, pe meridiane
        let mut ord: Vec<(usize, f64)> = cel
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let k = (if c.sus { 0.0 } else { 1.0 })
                    + ((c.c[2].atan2(c.c[0]) / std::f64::consts::TAU + 0.5) * 0.5
                        + (if c.sus { 1.0 + c.c[1] } else { 1.0 - c.c[1] }) * 0.5)
                        * 0.999;
                (i, k)
            })
            .collect();
        ord.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut rang = vec![0.0; cel.len()];
        for (j, (i, _)) in ord.iter().enumerate() {
            rang[*i] = j as f64 / (cel.len() - 1) as f64;
        }
        Lume {
            cel,
            rang,
            ori: orientare(),
            atom: atom_sim().0,
            loviri: atom_sim().1,
            nuc: nucleu_sim(),
            fire: abstract_fire(),
        }
    })
}

/// Orientarea globului ca un corp rigid: o axa trasa de un arc amortizat
/// (inertie, o depasire mica) si o rotire in jurul ei care nu se opreste.
fn orientare() -> Vec<C3> {
    let n = (13.0 / ORI_DT).round() as usize;
    let mut out = Vec::with_capacity(n + 1);
    let (tx, tz) = (0.24f64, -0.58f64);
    let tinta = [-tx.cos() * tz.sin(), tx.cos() * tz.cos(), tx.sin()];
    let sus = [0.0, 1.0, 0.0];
    let (mut ax, mut w, mut phi, mut sp) = ([0.0, 1.0, 0.0], [0.0; 3], 0.6f64, 0.6f64);
    for i in 0..=n {
        let t = i as f64 * ORI_DT;
        let tumb = sm(t, 2.0, 2.6) * (1.0 - sm(t, 4.3, 4.8));
        let settle = sm(t, 4.4, 4.9);
        let tg = if settle > 0.0 { tinta } else { sus };
        let k = lerp(lerp(60.0, 5.0, sm(t, 1.8, 2.4)), 15.0, settle);
        let c = lerp(
            lerp(16.0, 1.8, sm(t, 1.8, 2.4)),
            2.0 * 0.48 * 15f64.sqrt(),
            settle,
        );
        let tq = [
            4.2 * (t * 1.3 + 0.4).sin() + 1.8 * (t * 2.9 + 1.7).sin(),
            1.2 * (t * 1.7).sin(),
            3.6 * (t * 1.1 + 2.2).sin() + 1.8 * (t * 2.3 + 0.9).sin(),
        ]
        .map(|v| v * tumb);
        let sprg = cross(ax, tg).map(|v| v * k);
        for j in 0..3 {
            w[j] += (tq[j] + sprg[j] - c * w[j]) * ORI_DT;
        }
        let d = cross(w, ax);
        for j in 0..3 {
            ax[j] += d[j] * ORI_DT;
        }
        let l = len3(ax);
        ax = ax.map(|v| v / l);
        let st = lerp(lerp(0.8, 2.6, tumb), 0.42, settle);
        sp += (st - sp) * ORI_DT * 1.6;
        phi += sp * ORI_DT;
        out.push([phi, ax[2].clamp(-1.0, 1.0).asin(), (-ax[0]).atan2(ax[1])]);
    }
    out
}

/// Nucleul ca un atom: se zbate in glob, loveste peretii, apoi se linisteste
/// in centru. Pozitiile si loviturile, cu pas fix.
#[allow(clippy::type_complexity)]
fn atom_sim() -> (Vec<[f64; 5]>, Vec<(f64, C3, f64)>) {
    let (mut p, mut v) = ([0.0f64; 3], [0.55f64, -0.8, 0.35]);
    let nv = len3(v);
    v = v.map(|x| x / nv * 5.2);
    let (mut sp, mut seed) = (0.0f64, 1.0f64);
    let (mut pp, mut hh) = (Vec::new(), Vec::new());
    let mut t = ATOM_T0;
    while t <= 5.6 {
        let calm = cl((t - 4.15) / 0.6);
        let k = calm * calm * 90.0;
        for i in 0..3 {
            v[i] += (-k * p[i]) * ATOM_DT;
            v[i] *= 1.0 - (0.2 + calm * 5.0) * ATOM_DT;
            p[i] += v[i] * ATOM_DT;
        }
        let rw = 0.44;
        let d = len3(p);
        if d > rw {
            let n = p.map(|x| x / d);
            let vn = dot(v, n);
            if vn > 0.0 {
                let sp0 = len3(v);
                v = [0, 1, 2].map(|i| v[i] - 2.0 * vn * n[i]);
                seed += 1.0;
                let r = [hs(seed) - 0.5, hs(seed + 0.3) - 0.5, hs(seed + 0.6) - 0.5];
                v = [0, 1, 2].map(|i| v[i] + r[i] * sp0 * 0.7);
                let s2 = len3(v);
                v = v.map(|x| x / s2 * sp0 * 0.93);
                hh.push((t, n, (sp0 / 4.5).min(1.0)));
            }
            p = n.map(|x| x * rw);
        }
        sp += len3(v) * ATOM_DT * 2.2;
        pp.push([p[0], p[1], p[2], sp, len3(v)]);
        t += ATOM_DT;
    }
    (pp, hh)
}

/// Rotatia vie a nucleului: rafale, rasturnari, acalmii; si unghiurile
/// electronilor, care accelereaza cand nucleul e agitat.
fn nucleu_sim() -> Vec<[f64; 7]> {
    #[derive(Clone, Copy, PartialEq)]
    enum Tip {
        Spin,
        Flip,
        Lull,
        SpinFlip,
    }
    let tipuri = [
        Tip::Spin,
        Tip::Flip,
        Tip::Lull,
        Tip::SpinFlip,
        Tip::Spin,
        Tip::Lull,
        Tip::Flip,
    ];
    let mut ev = Vec::new();
    let (mut t, mut k) = (3.55f64, 0usize);
    while t < 18.0 {
        let ty = tipuri[k % tipuri.len()];
        ev.push((t, ty, hs(k as f64 + 0.37)));
        t += if ty == Tip::Lull {
            1.5
        } else {
            0.95 + hs(k as f64 + 0.71) * 0.8
        };
        k += 1;
    }
    let g = |t: f64, c: f64, w: f64| (-((t - c) / w).powi(2)).exp();
    let spi = std::f64::consts::PI.sqrt();
    let n = (18.0 / NUC_DT).ceil() as usize;
    let mut out = Vec::with_capacity(n + 1);
    let (mut y, mut x, mut z, mut e) = (0.0, 0.0, 0.0, [0.0f64; 3]);
    for i in 0..=n {
        let t = i as f64 * NUC_DT;
        let on = sm(t, 3.0, 4.0);
        let (mut base, mut wy, mut wx, mut wz) = (1.5, 0.0, 0.0, 0.5 * (t * 0.9).cos());
        for &(tv, ty, h) in &ev {
            if (t - tv).abs() > 1.2 {
                continue;
            }
            match ty {
                Tip::Spin => {
                    let w = 0.2 + 0.1 * h;
                    let imp = std::f64::consts::TAU * (1.0 + if h > 0.5 { 1.0 } else { 0.0 });
                    wy += imp / (w * spi) * g(t, tv, w) * if h > 0.3 { 1.0 } else { -1.0 };
                }
                Tip::Flip => {
                    let w = 0.26;
                    wx += std::f64::consts::PI / (w * spi) * g(t, tv, w);
                    wz += 1.2 * g(t, tv, 0.3);
                }
                Tip::SpinFlip => {
                    let w = 0.3;
                    wx += std::f64::consts::PI / (w * spi) * g(t, tv, w);
                    wy += std::f64::consts::TAU / (w * spi) * g(t, tv + 0.08, w);
                }
                Tip::Lull => base *= 1.0 - 0.92 * g(t, tv + 0.6, 0.55),
            }
        }
        wy += base;
        wy *= on;
        wx *= on;
        wz *= on;
        let exc = wy.abs() + wx.abs();
        out.push([y, x, z, exc, e[0], e[1], e[2]]);
        y += wy * NUC_DT;
        x += wx * NUC_DT;
        z += wz * NUC_DT * 0.3;
        for j in 0..3 {
            e[j] += VE[j] * (0.75 + 0.09 * exc) * NUC_DT;
        }
    }
    out
}

/// Fundalul abstract: trasee care pleaca de pe laturile unui patrat din
/// jurul globului, cu cate un nod la capat.
fn abstract_fire() -> Vec<Fir> {
    let mut sd = 53.0f64;
    let mut rnd = || {
        let v = hs(sd * 1.618 + 0.13);
        sd += 1.0;
        v
    };
    let (cx, cy, hsz) = (CX, GY, 72.0);
    let mut fire = Vec::new();
    for lat in 0..4 {
        // sus, jos, stanga, dreapta
        let vert = lat < 2;
        let n = if vert { 9 } else { 6 };
        for k in 0..n {
            let u = (k as f64 + 0.5) / n as f64 * 2.0 - 1.0;
            let v = u * (hsz - 10.0);
            let (dx, dy) = match lat {
                0 => (0.0, -1.0),
                1 => (0.0, 1.0),
                2 => (-1.0, 0.0),
                _ => (1.0, 0.0),
            };
            let p = (
                cx + if dx != 0.0 { dx * hsz } else { v },
                cy + if dy != 0.0 { dy * hsz } else { v },
            );
            let sg = if u == 0.0 { 1.0 } else { u.signum() };
            let l1 = 20.0 + rnd() * 60.0;
            let l2 = (0.3 + u.abs()) * (60.0 + rnd() * 160.0);
            let l3 = 40.0 + rnd() * if vert { 220.0 } else { 420.0 };
            let a = (p.0 + dx * l1, p.1 + dy * l1);
            let b = if dx != 0.0 {
                (
                    a.0 + dx * l2 * std::f64::consts::FRAC_1_SQRT_2,
                    a.1 + sg * l2 * std::f64::consts::FRAC_1_SQRT_2,
                )
            } else {
                (
                    a.0 + sg * l2 * std::f64::consts::FRAC_1_SQRT_2,
                    a.1 + dy * l2 * std::f64::consts::FRAC_1_SQRT_2,
                )
            };
            let e = (b.0 + dx * l3, b.1 + dy * l3);
            if rnd() < 0.22 {
                continue;
            }
            let patrat = rnd() < 0.28;
            fire.push(Fir {
                pts: [e, b, a, p],
                sus: match lat {
                    0 => Some(true),
                    1 => Some(false),
                    _ => None,
                },
                patrat,
            });
        }
    }
    fire
}

fn cul_s(y: f64) -> C3 {
    mix(
        mix(AMB, TUR, cl((y - GY + 220.0) / 440.0)),
        [150.0, 162.0, 205.0],
        0.25,
    )
}

fn pe_linie(pts: &[(f64, f64); 4], u: f64) -> (f64, f64) {
    let l: f64 = (1..4)
        .map(|i| (pts[i].0 - pts[i - 1].0).hypot(pts[i].1 - pts[i - 1].1))
        .sum();
    let mut r = cl(u) * l;
    for i in 1..4 {
        let (a, b) = (pts[i - 1], pts[i]);
        let li = (b.0 - a.0).hypot(b.1 - a.1);
        if r <= li || i == 3 {
            let f = if li > 0.0 { (r / li).min(1.0) } else { 0.0 };
            return (lerp(a.0, b.0, f), lerp(a.1, b.1, f));
        }
        r -= li;
    }
    pts[3]
}

/// Nodul din fundal din care pleaca fagurele `i`.
fn spot(i: usize) -> (f64, f64) {
    let l = lume();
    let c = &l.cel[i];
    let f: Vec<&Fir> = l
        .fire
        .iter()
        .filter(|t| {
            if c.sus {
                t.pts[0].1 < GY - 120.0
            } else {
                t.pts[0].1 > GY + 120.0
            }
        })
        .collect();
    if f.is_empty() {
        return (CX, GY);
    }
    let t = f[((hs(i as f64 + 0.4) * f.len() as f64).floor() as usize).min(f.len() - 1)];
    t.pts[0]
}

fn plecare(i: usize) -> f64 {
    2.6 + lume().rang[i] * 1.25
}

fn orient(t: f64) -> (f64, f64, f64) {
    let o = &lume().ori;
    let i = (t / ORI_DT).clamp(0.0, (o.len() - 2) as f64);
    let i0 = i.floor() as usize;
    let f = i - i0 as f64;
    let g = |k: usize| lerp(o[i0][k], o[i0 + 1][k], f);
    (g(0), g(1), g(2))
}

struct Atom {
    x: f64,
    y: f64,
    z: f64,
    sp: f64,
}

fn atom(t: f64) -> Atom {
    let a = &lume().atom;
    if t <= ATOM_T0 || a.is_empty() {
        return Atom {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            sp: 0.0,
        };
    }
    let i = (((t - ATOM_T0) / ATOM_DT).floor() as usize).min(a.len() - 1);
    let q = a[i];
    let st = 1.0 - ez(seg(t, 4.55, 4.95));
    let j = 0.012 * q[4] * st;
    Atom {
        x: (q[0] + j * (t * 97.0).sin()) * st,
        y: (q[1] + j * (t * 83.0 + 1.0).sin()) * st,
        z: q[2] * st,
        sp: q[3],
    }
}

fn nuc(t: f64) -> [f64; 7] {
    let n = &lume().nuc;
    n[((t / NUC_DT).round().max(0.0) as usize).min(n.len() - 1)]
}

// ---- desenul: panza in pixeli fizici, scena in pixelii machetei

/// Cum se pune scena machetei (1440 x 900) pe ecran: scara si decalajul,
/// in pixeli fizici. Scena se centreaza si pastreaza proportiile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vedere {
    k: f64,
    ox: f64,
    oy: f64,
}

impl Vedere {
    fn pentru(lat: u32, inalt: u32) -> Vedere {
        let k = (lat as f64 / W).min(inalt as f64 / H);
        Vedere {
            k,
            ox: (lat as f64 - W * k) / 2.0,
            oy: (inalt as f64 - H * k) / 2.0,
        }
    }
}

struct Scena<'a> {
    p: &'a mut Panza,
    v: Vedere,
    /// transformarea curenta, in pixelii machetei: x -> x * s + tx
    s: f64,
    tx: f64,
    ty: f64,
    /// alfa globala
    ga: f64,
    /// lumina peste lumina (`lighter`) sau vopsea (`source-over`)
    aduna: bool,
}

impl Scena<'_> {
    fn pt(&self, x: f64, y: f64) -> (f32, f32) {
        (
            (self.v.ox + (x * self.s + self.tx) * self.v.k) as f32,
            (self.v.oy + (y * self.s + self.ty) * self.v.k) as f32,
        )
    }
    fn l(&self, d: f64) -> f32 {
        (d * self.s * self.v.k) as f32
    }
    /// `translate(a, b) scale(m) translate(-c, -d)`, ca pe canvas
    fn transforma(&mut self, a: f64, b: f64, m: f64, c: f64, d: f64) {
        self.tx += self.s * (a - m * c);
        self.ty += self.s * (b - m * d);
        self.s *= m;
    }
    fn stare(&self) -> (f64, f64, f64, f64, bool, Option<[i32; 4]>) {
        (self.s, self.tx, self.ty, self.ga, self.aduna, self.p.taiere)
    }
    fn reface(&mut self, st: (f64, f64, f64, f64, bool, Option<[i32; 4]>)) {
        (self.s, self.tx, self.ty, self.ga, self.aduna, self.p.taiere) = st;
    }
    /// Taie desenul la un dreptunghi din scena (peste taierea de acum).
    fn taie(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let (a, b) = (self.pt(x, y), self.pt(x + w, y + h));
        let mut r = [
            a.0.round() as i32,
            a.1.round() as i32,
            b.0.round() as i32,
            b.1.round() as i32,
        ];
        if let Some(t) = self.p.taiere {
            r = [
                r[0].max(t[0]),
                r[1].max(t[1]),
                r[2].min(t[2]),
                r[3].min(t[3]),
            ];
        }
        self.p.taiere = Some(r);
    }
    fn linie(&mut self, a: (f64, f64), b: (f64, f64), lw: f64, c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let (pa, pb, g, ad) = (self.pt(a.0, a.1), self.pt(b.0, b.1), self.l(lw), self.aduna);
        self.p.linie(pa, pb, g, c32(c), al, ad);
    }
    fn polilinie(&mut self, pts: &[(f64, f64)], lw: f64, c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 || pts.len() < 2 {
            return;
        }
        let q: Vec<(f32, f32)> = pts.iter().map(|p| self.pt(p.0, p.1)).collect();
        let (g, ad) = (self.l(lw), self.aduna);
        self.p.polilinie(&q, g, c32(c), al, ad);
    }
    fn contur(&mut self, pts: &[(f64, f64)], lw: f64, c: C3, alfa: f64) {
        let mut q = pts.to_vec();
        if let Some(f) = pts.first() {
            q.push(*f);
        }
        self.polilinie(&q, lw, c, alfa);
    }
    fn poligon(&mut self, pts: &[(f64, f64)], c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let q: Vec<(f32, f32)> = pts.iter().map(|p| self.pt(p.0, p.1)).collect();
        let ad = self.aduna;
        self.p.poligon(&q, c32(c), al, ad);
    }
    fn disc(&mut self, x: f64, y: f64, r: f64, c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let (p, rr, ad) = (self.pt(x, y), self.l(r), self.aduna);
        self.p.disc(p.0, p.1, rr, c32(c), al, ad);
    }
    fn cerc(&mut self, x: f64, y: f64, r: f64, lw: f64, c: C3, alfa: f64) {
        let pts: Vec<(f64, f64)> = (0..=48)
            .map(|i| {
                let a = i as f64 / 48.0 * std::f64::consts::TAU;
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect();
        self.polilinie(&pts, lw, c, alfa);
    }
    /// Gradient radial adunat (lumina): opririle (pozitie, culoare, alfa),
    /// de la raza `r0` (sub ea, prima oprire) la `r`.
    fn halou(&mut self, x: f64, y: f64, r0: f64, r: f64, opriri: &[(f64, C3, f64)]) {
        if r <= 0.0 || opriri.iter().all(|o| o.2 * self.ga <= 0.003) {
            return;
        }
        let (c, rp, r0p) = (self.pt(x, y), self.l(r), self.l(r0));
        let ga = self.ga as f32;
        let ri = rp.ceil() as i32 + 1;
        let (lat, inalt) = (self.p.lat as i32, self.p.inalt as i32);
        let (x0, x1) = ((c.0 as i32 - ri).max(0), (c.0 as i32 + ri).min(lat - 1));
        let (y0, y1) = ((c.1 as i32 - ri).max(0), (c.1 as i32 + ri).min(inalt - 1));
        for py in y0..=y1 {
            for px in x0..=x1 {
                let d = (px as f32 + 0.5 - c.0).hypot(py as f32 + 0.5 - c.1);
                if d >= rp {
                    continue;
                }
                let t = ((d - r0p) / (rp - r0p).max(1e-6)).clamp(0.0, 1.0) as f64;
                let mut k = 1;
                while k < opriri.len() - 1 && opriri[k].0 < t {
                    k += 1;
                }
                let (p0, c0, a0) = opriri[k - 1];
                let (p1, c1, a1) = opriri[k];
                let u = cl((t - p0) / (p1 - p0).max(1e-9));
                let col = [0, 1, 2].map(|i| (c0[i] + (c1[i] - c0[i]) * u) as f32);
                let a = lerp(a0, a1, u) as f32 * ga;
                if a > 0.002 {
                    self.p.pune(px, py, col, a, true);
                }
            }
        }
    }
    /// `lumina` din macheta: un punct alb in mijloc, culoarea in jur.
    fn lumina(&mut self, x: f64, y: f64, r: f64, c: C3, a: f64) {
        if a < 0.01 {
            return;
        }
        self.halou(
            x,
            y,
            0.0,
            r,
            &[
                (0.0, mix(c, ALB, 0.55), a),
                (0.3, c, 0.55 * a),
                (1.0, c, 0.0),
            ],
        );
    }
    fn dreptunghi(&mut self, x: f64, y: f64, w: f64, h: f64, c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let (a, b, ad) = (self.pt(x, y), self.pt(x + w, y + h), self.aduna);
        self.p.dreptunghi(a.0, a.1, b.0, b.1, c32(c), al, ad);
    }
    /// Un caracter cu originea (stanga, linia de baza) in `(x, y)`.
    fn litera(&mut self, ch: char, x: f64, y: f64, marime: f64, c: C3, alfa: f64) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let (p, m, ad, col) = (self.pt(x, y), self.l(marime), self.aduna, c32(c));
        let panza = &mut *self.p;
        glife::scrie(ch, p.0, p.1, m, |px, py, a| {
            panza.pune(px, py, col, a * al, ad)
        });
    }
    /// Un bit centrat in `(x, y)` (`textAlign: center`, `textBaseline:
    /// middle` din macheta: linia de baza e cu 0,355 em mai jos).
    fn bit(&mut self, ch: char, x: f64, y: f64, marime: f64, c: C3, alfa: f64) {
        let w = glife::avans(marime as f32) as f64;
        self.litera(ch, x - w / 2.0, y + 0.355 * marime, marime, c, alfa);
    }
    /// Dreptunghi cu colturi rotunde, plin sau doar conturul.
    #[allow(clippy::too_many_arguments)]
    fn dreptunghi_rotund(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
        c: C3,
        alfa: f64,
        contur: Option<f64>,
    ) {
        let al = (alfa * self.ga) as f32;
        if al <= 0.003 {
            return;
        }
        let (a, b) = (self.pt(x, y), self.pt(x + w, y + h));
        let rr = self
            .l(r)
            .min((b.0 - a.0) / 2.0)
            .min((b.1 - a.1) / 2.0)
            .max(0.0);
        let g = contur.map(|l| self.l(l));
        let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (hx, hy) = ((b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0);
        let col = c32(c);
        let ad = self.aduna;
        for py in (a.1.floor() as i32 - 1)..=(b.1.ceil() as i32 + 1) {
            for px in (a.0.floor() as i32 - 1)..=(b.0.ceil() as i32 + 1) {
                let (qx, qy) = (
                    (px as f32 + 0.5 - cx).abs() - (hx - rr),
                    (py as f32 + 0.5 - cy).abs() - (hy - rr),
                );
                // distanta cu semn pana la marginea dreptunghiului rotunjit
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rr;
                let acop = match g {
                    None => (0.5 - d).clamp(0.0, 1.0),
                    Some(g) => (g / 2.0 + 0.5 - (d + g / 2.0).abs()).clamp(0.0, 1.0),
                };
                if acop > 0.0 {
                    self.p.pune(px, py, col, al * acop, ad);
                }
            }
        }
    }
}

// ---- fundalul: tot ce nu se misca se face o data pe marime de ecran

struct Fundal {
    lat: u32,
    inalt: u32,
    /// fundalul fara fire, deja umbrit spre margini (vigneta)
    baza: Vec<[f32; 3]>,
    /// ce adauga firele abstracte (inmultit cu cat de vizibile sunt)
    fire: Vec<(u32, [f32; 3])>,
    /// elipsa care stinge mijlocul cand vine textul: cadrul ei si cat
    /// acopera fiecare pixel din el
    elipsa: ([i32; 4], Vec<f32>),
}

fn fundal(lat: u32, inalt: u32) -> Arc<Fundal> {
    static F: Mutex<Option<Arc<Fundal>>> = Mutex::new(None);
    let mut g = F.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = g.as_ref() {
        if f.lat == lat && f.inalt == inalt {
            return f.clone();
        }
    }
    let f = Arc::new(fa_fundal(lat, inalt));
    *g = Some(f.clone());
    f
}

fn fa_fundal(lat: u32, inalt: u32) -> Fundal {
    let v = Vedere::pentru(lat, inalt);
    let n = (lat * inalt) as usize;
    // gradientul de baza: doua cercuri, (CX, GY, 40) -> (W/2, H/2, 900)
    let (c0, r0, c1, r1) = ((CX, GY), 40.0, (W / 2.0, H / 2.0), 900.0);
    let (dx, dy, dr) = (c1.0 - c0.0, c1.1 - c0.1, r1 - r0);
    let a = dx * dx + dy * dy - dr * dr;
    let (ci, ce) = ([13.0, 20.0, 40.0], [5.0, 8.0, 17.0]);
    let mut baza = vec![[0f32; 3]; n];
    let mut vig = vec![0f32; n];
    for py in 0..inalt {
        for px in 0..lat {
            let x = (px as f64 + 0.5 - v.ox) / v.k;
            let y = (py as f64 + 0.5 - v.oy) / v.k;
            let (qx, qy) = (x - c0.0, y - c0.1);
            let b = qx * dx + qy * dy + r0 * dr;
            let c = qx * qx + qy * qy - r0 * r0;
            let disc = (b * b - a * c).max(0.0);
            let (t1, t2) = ((b + disc.sqrt()) / a, (b - disc.sqrt()) / a);
            let t = if r0 + t1 * dr >= 0.0 && (t1 >= t2 || r0 + t2 * dr < 0.0) {
                t1
            } else {
                t2
            };
            let t = cl(t);
            let col = [0, 1, 2].map(|i| lerp(ci[i], ce[i], t) / 255.0);
            let d = (x - W / 2.0).hypot(y - H / 2.0);
            let vv = 0.8 * cl((d - 300.0) / 560.0);
            let i = (py * lat + px) as usize;
            vig[i] = vv as f32;
            baza[i] = [0, 1, 2].map(|k| (col[k] * (1.0 - vv) + ce[k] / 255.0 * vv) as f32);
        }
    }
    // firele: desenate pe o panza transparenta, apoi puse ca diferenta
    let mut p = Panza::noua(lat, inalt);
    {
        let mut s = Scena {
            p: &mut p,
            v,
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            ga: 1.0,
            aduna: false,
        };
        let sl = |x: f64, y: f64| 1.0 - cl(((x - CX).hypot(y - GY) - 120.0) / 620.0);
        let mut y = 12.0;
        while y < H {
            let mut x = 12.0;
            while x < W {
                let a = 0.07 * sl(x, y);
                if a >= 0.005 {
                    s.dreptunghi(x, y, 1.2, 1.2, [150.0, 162.0, 205.0], a);
                }
                x += 24.0;
            }
            y += 24.0;
        }
        for f in &lume().fire {
            let e = f.pts[0];
            let cu = cul_s(e.1);
            fir_gradient(&mut s, &f.pts, cu);
            let a = 0.22 * sl(e.0, e.1) + 0.05;
            if f.patrat {
                s.contur(
                    &[
                        (e.0 - 6.5, e.1 - 6.5),
                        (e.0 + 6.5, e.1 - 6.5),
                        (e.0 + 6.5, e.1 + 6.5),
                        (e.0 - 6.5, e.1 + 6.5),
                    ],
                    1.0,
                    cu,
                    a,
                );
            } else {
                s.cerc(e.0, e.1, 3.0, 1.0, cu, a);
            }
        }
        let hsz = 72.0;
        for (m, a) in [(0.5, 0.16), (-11.5, 0.06)] {
            let (x0, y0) = (CX - hsz + m, GY - hsz + m);
            let l = 2.0 * hsz - 2.0 * m;
            s.contur(
                &[(x0, y0), (x0 + l, y0), (x0 + l, y0 + l), (x0, y0 + l)],
                1.0,
                [150.0, 165.0, 210.0],
                a,
            );
        }
    }
    let mut fire = Vec::new();
    for (i, q) in p.p.iter().enumerate() {
        if q[3] <= 0.0 {
            continue;
        }
        let b = baza[i];
        let un = 1.0 - vig[i];
        // ce schimba stratul peste fundalul nevignetat, apoi umbrit
        // vigneta e liniara: ce adauga stratul trece prin ea inmultit cu
        // (1 - vigneta); aproximat pe fundalul deja vignetat
        let d = [0, 1, 2].map(|k| (q[k] - b[k] * q[3]) * un);
        fire.push((i as u32, d));
    }
    // elipsa: (W/2, GY+20), intinsa de 2,9 ori pe orizontala, 20 -> 240
    let (a0, b0) = (
        v.ox + (W / 2.0 - 240.0 * 2.9) * v.k,
        v.oy + (GY + 20.0 - 240.0) * v.k,
    );
    let (a1, b1) = (
        v.ox + (W / 2.0 + 240.0 * 2.9) * v.k,
        v.oy + (GY + 20.0 + 240.0) * v.k,
    );
    let r = [
        (a0.floor() as i32).max(0),
        (b0.floor() as i32).max(0),
        (a1.ceil() as i32).min(lat as i32),
        (b1.ceil() as i32).min(inalt as i32),
    ];
    let mut el = Vec::new();
    for py in r[1]..r[3] {
        for px in r[0]..r[2] {
            let x = (px as f64 + 0.5 - v.ox) / v.k;
            let y = (py as f64 + 0.5 - v.oy) / v.k;
            let d = ((x - W / 2.0) / 2.9).hypot(y - GY - 20.0);
            el.push((1.0 - cl((d - 20.0) / 220.0)) as f32);
        }
    }
    Fundal {
        lat,
        inalt,
        baza,
        fire,
        elipsa: (r, el),
    }
}

/// Un fir din fundal: linie frinta cu gradient de la capatul liber (slab)
/// spre patrat (mai aprins).
fn fir_gradient(s: &mut Scena, pts: &[(f64, f64); 4], cu: C3) {
    let q: Vec<(f32, f32)> = pts.iter().map(|p| s.pt(p.0, p.1)).collect();
    let r = (s.l(1.0) / 2.0).max(0.5);
    let (e, p) = (q[0], q[3]);
    let (gx, gy) = (p.0 - e.0, p.1 - e.1);
    let gl = (gx * gx + gy * gy).max(1e-6);
    let x0 = (q.iter().map(|p| p.0).fold(f32::MAX, f32::min) - r - 1.0).floor() as i32;
    let x1 = (q.iter().map(|p| p.0).fold(f32::MIN, f32::max) + r + 1.0).ceil() as i32;
    let y0 = (q.iter().map(|p| p.1).fold(f32::MAX, f32::min) - r - 1.0).floor() as i32;
    let y1 = (q.iter().map(|p| p.1).fold(f32::MIN, f32::max) + r + 1.0).ceil() as i32;
    let alfa_lat = if r < 0.5 { r * 2.0 } else { 1.0 };
    for py in y0..=y1 {
        for px in x0..=x1 {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let mut acop = 0f32;
            for w in q.windows(2) {
                let (a, b) = (w[0], w[1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let l2 = (dx * dx + dy * dy).max(1e-6);
                let t = (((fx - a.0) * dx + (fy - a.1) * dy) / l2).clamp(0.0, 1.0);
                let d = (fx - (a.0 + dx * t)).hypot(fy - (a.1 + dy * t));
                acop = acop.max((r + 0.5 - d).clamp(0.0, 1.0));
            }
            if acop <= 0.0 {
                continue;
            }
            let t = (((fx - e.0) * gx + (fy - e.1) * gy) / gl).clamp(0.0, 1.0);
            let a = 0.05 + (0.28 - 0.05) * t;
            s.p.pune(px, py, c32(cu), a * acop * alfa_lat, false);
        }
    }
}

// ---- cadrul

/// Unde si cum se scriu textele de sub logo (tagline-ul, starea, indicatia
/// de sarit). Le scrie fereastra, din `Texte`, fiindca sunt texte pentru om
/// (in doua limbi); intro-ul spune doar locul, marimea si cat se vad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexteIntro {
    /// pixeli logici pe un pixel al machetei (cu implozia inclusa)
    pub scara: f32,
    /// unde ajunge originea machetei, in pixeli logici
    pub x0: f32,
    pub y0: f32,
    /// cat se vad toate (se sting cand vine dala)
    pub alfa: f32,
    /// 0..1, aparitia tagline-ului
    pub tagline: f32,
    /// ce scrie sub bara de progres: 0 construiesc motorul, 1 citesc Before
    /// si After, 2 compar, 3 gata
    pub stare: i32,
}

impl TexteIntro {
    /// Linia de baza a tagline-ului, a starii si a indicatiei de sarit, in
    /// pixelii machetei (centrate pe `W / 2`).
    pub const Y_TAGLINE: f32 = TAG_Y as f32;
    pub const Y_STARE: f32 = (TAG_Y + 26.0 + 18.0) as f32;
    pub const Y_SARI: f32 = (H - 22.0) as f32;
    pub const X_MIJLOC: f32 = (W / 2.0) as f32;
}

/// Un cadru al intro-ului.
pub struct Cadru {
    pub imagine: Image,
    pub texte: TexteIntro,
}

/// Cadrul intro-ului la secunda `t`, pentru un ecran de `latime` x
/// `inaltime` pixeli logici la scara `dpi`. Imaginea are pixelii fizici
/// exacti (altfel Slint o intinde si iese granulata).
///
/// Determinist: acelasi `t`, acelasi cadru. Cost la 1920x1080, 4 nuclee:
/// ~23 ms imaginea + ~3 ms textele Slint, primul cadru ~100 ms
/// (`--example masura_cer`; peste 16 ms media, animatia sacadeaza).
pub fn cadru(t: f32, latime: f32, inaltime: f32, dpi: f32) -> Cadru {
    let (lat, inalt) = (
        (latime * dpi).round().max(16.0) as u32,
        (inaltime * dpi).round().max(16.0) as u32,
    );
    // panza se refoloseste de la un cadru la altul: are milioane de pixeli
    static PANZA: Mutex<Option<Panza>> = Mutex::new(None);
    let mut g = PANZA.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref()
        .is_none_or(|p| p.lat != lat as usize || p.inalt != inalt as usize)
    {
        *g = Some(Panza::noua(lat, inalt));
    }
    let Some(p) = g.as_mut() else {
        return Cadru {
            imagine: Image::default(),
            texte: TexteIntro {
                scara: 1.0,
                x0: 0.0,
                y0: 0.0,
                alfa: 0.0,
                tagline: 0.0,
                stare: 0,
            },
        };
    };
    p.taiere = None;
    let tx = deseneaza(p, t as f64);
    let vl = Vedere::pentru(lat, inalt);
    Cadru {
        imagine: p.imagine_opaca(),
        texte: TexteIntro {
            scara: (vl.k * tx.0 / dpi as f64) as f32,
            x0: ((vl.ox + tx.1 * vl.k) / dpi as f64) as f32,
            y0: ((vl.oy + tx.2 * vl.k) / dpi as f64) as f32,
            alfa: tx.3 as f32,
            tagline: tx.4 as f32,
            stare: tx.5,
        },
    }
}

/// Starea logo-ului D la un moment (`punctStare` din macheta).
struct Punct {
    /// nucleul: unde e si cat de mare
    nuc: Option<(f64, f64, f64)>,
    dala: Option<Dala>,
    /// globul care se desface: scara si cat se mai vede
    sursa: (f64, f64),
    dot: (f64, f64, f64),
    m: (f64, f64),
}

struct Dala {
    sh: f64,
    l: f64,
    r: f64,
    y: f64,
    h: f64,
    raza: f64,
    ut: f64,
    uf: f64,
    /// implozia: scara (in jurul lui W/2, y)
    im: Option<f64>,
}

fn punct(tt: f64) -> Option<Punct> {
    if tt < 7.6 {
        return None;
    }
    let rn = (R * 0.36).min((2.36 * CW - 10.0) / 2.4);
    let my = TY - 20.0;
    let mut nuc = (CX, GY, lerp(1.0, 1.45, ez(seg(tt, 7.7, 9.0))));
    let mut dala = None;
    if tt >= 10.5 {
        let k = 64.0 / 18.0;
        let ud = ezio(seg(tt, 10.7, 11.9));
        let l = TX - 38.0 * k;
        let rr = TX + DTXT + 11.0 * k;
        let sh = W / 2.0 - (l + rr) / 2.0;
        nuc.0 = lerp(CX, TX - 19.0 * k, ud) + sh * ud;
        nuc.2 = lerp(1.45, 8.3 * k / (R * 0.34), ud);
        let mut d = Dala {
            sh: sh * ud,
            l,
            r: rr,
            y: GY + 1.0,
            h: 38.0 * k,
            raza: 9.0 * k,
            ut: ez(seg(tt, 11.3, 12.2)),
            uf: ez(seg(tt, 10.5, 11.3)),
            im: None,
        };
        let im = seg(tt, 12.5, 12.95);
        if im > 0.0 {
            let sc = 1.0 - im * im * im;
            d.im = Some(sc);
            let cx = W / 2.0;
            nuc.0 = cx + (nuc.0 - cx) * sc;
            nuc.1 = d.y + (nuc.1 - d.y) * sc;
            nuc.2 *= sc;
        }
        dala = Some(d);
    }
    Some(Punct {
        nuc: Some(nuc),
        dala,
        sursa: (
            1.0 + 0.08 * seg(tt, 7.6, 8.45),
            1.0 - ez(seg(tt, 7.75, 8.45)),
        ),
        dot: (TX + 2.18 * CW, my, rn),
        m: (TX + 3.86 * CW, my),
    })
}

/// Deseneaza cadrul; intoarce transformarea textelor (scara, tx, ty in
/// pixelii machetei), alfa lor, aparitia tagline-ului si starea.
fn deseneaza(p: &mut Panza, t: f64) -> (f64, f64, f64, f64, f64, i32) {
    let tt = t - DL as f64;
    let v = Vedere::pentru(p.lat as u32, p.inalt as u32);
    let pu = punct(tt);
    let stins = ez(seg(t, 5.3 + DL as f64, 6.8 + DL as f64)) * 0.7;
    // fundalul
    {
        let f = fundal(p.lat as u32, p.inalt as u32);
        let viz = ez(seg(t, 0.0, 1.4));
        let st = 1.0 - stins * 0.75;
        let fire = std::thread::available_parallelism().map_or(4, |n| n.get());
        let bucata = (p.lat * p.inalt.div_ceil(fire)).max(1);
        std::thread::scope(|sc| {
            for (d, b) in p.p.chunks_mut(bucata).zip(f.baza.chunks(bucata)) {
                sc.spawn(move || {
                    for (d, b) in d.iter_mut().zip(b) {
                        *d = [b[0], b[1], b[2], 1.0];
                    }
                });
            }
        });
        let k = (viz * st) as f32;
        if k > 0.0 {
            for (i, d) in &f.fire {
                let q = &mut p.p[*i as usize];
                for c in 0..3 {
                    q[c] = (q[c] + d[c] * k).clamp(0.0, 1.0);
                }
            }
        }
        let mut s = Scena {
            p: &mut *p,
            v,
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            ga: 1.0,
            aduna: true,
        };
        impulsuri(&mut s, t, viz, st);
        if stins > 0.0 {
            let (r, el) = &f.elipsa;
            let a = (0.85 * stins / 0.7) as f32;
            let w = (r[2] - r[0]).max(0) as usize;
            let col = [9.0 / 255.0, 14.0 / 255.0, 28.0 / 255.0];
            for (j, m) in el.iter().enumerate() {
                let am = a * m;
                if am <= 0.0 || w == 0 {
                    continue;
                }
                let (px, py) = (r[0] + (j % w) as i32, r[1] + (j / w) as i32);
                let q = &mut p.p[(py as u32 * p.lat as u32 + px as u32) as usize];
                for c in 0..3 {
                    q[c] = q[c] * (1.0 - am) + col[c] * am;
                }
            }
        }
    }
    let mut s = Scena {
        p,
        v,
        s: 1.0,
        tx: 0.0,
        ty: 0.0,
        ga: 1.0,
        aduna: false,
    };
    if tt >= 12.95 {
        // ecranul aplicatiei a venit; intro-ul nu mai are ce desena
        return (1.0, 0.0, 0.0, 0.0, 1.0, 3);
    }
    let st0 = s.stare();
    if let Some(Dala {
        im: Some(sc), y, ..
    }) = pu.as_ref().and_then(|p| p.dala.as_ref())
    {
        s.transforma(W / 2.0, *y, *sc, W / 2.0, *y);
    }
    // transformarea textelor: implozia, fara deplasarea dalei
    let tr_texte = (s.s, s.tx, s.ty);
    if let Some(d) = pu.as_ref().and_then(|p| p.dala.as_ref()) {
        dala(&mut s, d);
    }
    let st1 = s.stare();
    if let Some(d) = pu.as_ref().and_then(|p| p.dala.as_ref()) {
        s.transforma(d.sh, 0.0, 1.0, 0.0, 0.0);
    }
    match &pu {
        Some(pc) => {
            // globul care se desface (fara nucleu), apoi nucleul, apoi ploaia
            let st2 = s.stare();
            s.transforma(CX, GY, pc.sursa.0, CX, GY);
            s.ga *= pc.sursa.1;
            if s.ga > 0.003 {
                glob3(&mut s, t, Parte::Glob, None);
            }
            s.reface(st2);
            glob3(&mut s, t, Parte::Nuc, pc.nuc);
            ploaie_d(&mut s, t, tt, pc);
        }
        None => glob3(&mut s, t, Parte::Tot, None),
    }
    text_logo(&mut s, tt);
    s.reface(st1);
    // tagline-ul, bara de progres: aceeasi transformare ca textele
    let alfa_texte = 1.0
        - pu.as_ref()
            .and_then(|p| p.dala.as_ref())
            .map(|d| d.uf)
            .unwrap_or(0.0);
    bara_progres(&mut s, t, alfa_texte);
    s.reface(st0);
    if let Some(Dala {
        im: Some(sc), y, ..
    }) = pu.as_ref().and_then(|p| p.dala.as_ref())
    {
        s.aduna = true;
        punct_lum(
            &mut s,
            W / 2.0,
            *y,
            seg(tt, 12.6, 12.95) * 0.95,
            40.0 + 60.0 * (1.0 - sc),
        );
    }
    let stare = if t < 2.4 {
        0
    } else if t < 5.0 {
        1
    } else if t < 6.2 + DL as f64 {
        2
    } else {
        3
    };
    (
        tr_texte.0,
        tr_texte.1,
        tr_texte.2,
        alfa_texte,
        ez(seg(tt, 9.0, 9.7)),
        stare,
    )
}

fn punct_lum(s: &mut Scena, x: f64, y: f64, a: f64, r: f64) {
    if a <= 0.0 {
        return;
    }
    s.halou(
        x,
        y,
        0.0,
        r,
        &[
            (0.0, [255.0, 252.0, 235.0], a),
            (0.25, mix(AMB, TUR, 0.5), 0.5 * a),
            (1.0, mix(AMB, TUR, 0.5), 0.0),
        ],
    );
}

/// Impulsurile din fundal: spre procesor cat se naste nucleul, apoi rar; si
/// nodul din care pleaca un fagure, aprins scurt.
fn impulsuri(s: &mut Scena, t: f64, viz: f64, st: f64) {
    let l = lume();
    let suge = seg(t, 0.25, 0.5) * (1.0 - seg(t, 2.4, 3.0));
    let lucru = seg(t, 4.8, 5.6);
    for (i, f) in l.fire.iter().enumerate() {
        let fi = i as f64;
        let w = (suge * if hs(fi + 0.2) < 0.7 { 1.0 } else { 0.0 })
            .max(lucru * if hs(fi + 0.9) < 0.3 { 1.0 } else { 0.0 } * 0.45);
        if w < 0.01 {
            continue;
        }
        let u = (t * (0.35 + hs(fi) * 0.3) + hs(fi * 3.0)) % 1.0;
        let q = pe_linie(&f.pts, u);
        let c = cul_s(q.1);
        s.disc(q.0, q.1, 1.4, c, 0.7 * w * viz * st);
        s.lumina(q.0, q.1, 7.0, c, 0.22 * w * viz * st);
    }
    for i in 0..l.cel.len() {
        let d = (t - (plecare(i) - 0.15)) / 0.14;
        if d.abs() > 3.0 {
            continue;
        }
        let e = spot(i);
        let a = (-d * d).exp() * viz * st;
        s.lumina(e.0, e.1, 16.0, cul_s(e.1), 0.4 * a);
    }
}

fn dala(s: &mut Scena, d: &Dala) {
    // tot ecranul se intuneca putin (sub implozie, ca in macheta)
    let st = s.stare();
    s.aduna = false;
    s.dreptunghi(-W, -H, 3.0 * W, 3.0 * H, [6.0, 9.0, 19.0], 0.6 * d.uf);
    s.transforma(d.sh, 0.0, 1.0, 0.0, 0.0);
    let (x, w, y) = (d.l, d.r - d.l, d.y - d.h / 2.0);
    let ex = (1.0 - d.ut) * 18.0;
    s.ga *= d.ut;
    s.dreptunghi_rotund(
        x - ex,
        y - ex,
        w + 2.0 * ex,
        d.h + 2.0 * ex,
        d.raza + ex,
        [14.0, 18.0, 34.0],
        1.0,
        None,
    );
    s.dreptunghi_rotund(
        x - ex + 1.0,
        y - ex + 1.0,
        w + 2.0 * ex - 2.0,
        d.h + 2.0 * ex - 2.0,
        d.raza + ex - 1.0,
        [34.0, 42.0, 72.0],
        1.0,
        Some(2.0),
    );
    s.reface(st);
}

fn bara_progres(s: &mut Scena, t: f64, alfa: f64) {
    let st = s.stare();
    s.aduna = false;
    s.ga *= alfa;
    let (pw, px, py) = (360.0, W / 2.0 - 180.0, TAG_Y + 26.0);
    s.dreptunghi(px, py, pw, 2.0, [42.0, 54.0, 88.0], 0.9);
    let u = (t / (7.0 + DL as f64)).min(1.0);
    // gradient chihlimbar -> turcoaz, in fasii de un pixel
    let n = (s.l(pw * u)).ceil().max(1.0) as usize;
    for i in 0..n {
        let x0 = px + pw * u * i as f64 / n as f64;
        let x1 = px + pw * u * (i + 1) as f64 / n as f64;
        let c = [0, 1, 2].map(|k| lerp(AMB[k], TUR[k], ((x0 + x1) / 2.0 - px) / pw));
        s.dreptunghi(x0, py, x1 - x0, 2.0, c, 1.0);
    }
    s.reface(st);
}

#[derive(Clone, Copy, PartialEq)]
enum Parte {
    Tot,
    Glob,
    Nuc,
}

struct Fag {
    i: usize,
    f: f64,
    aer: f64,
    z: f64,
    n: C3,
    k: Vec<(f64, f64)>,
    dara: f64,
}

/// Globul: nucleul care se naste, fagurii care vin din fundal, inelele,
/// conturul emisferelor, raza de comparatie. `nuc_t`: unde se muta nucleul
/// in D (centru si scara, in afara transformarii curente).
#[allow(clippy::too_many_lines)]
fn glob3(s: &mut Scena, t: f64, parte: Parte, nuc_t: Option<(f64, f64, f64)>) {
    let l = lume();
    let (ory, orx, orz) = orient(t);
    let (cx, cy) = (CX, GY);
    let pr = |q: C3| {
        let k = 1.0 / (1.0 - q[2] * 0.24);
        (cx + q[0] * R * k, cy + q[1] * R * k, q[2])
    };
    let sc = 1.1;
    let d_ = seg(t, 0.3, 2.4);
    let ed = seg(t, 0.6, 2.4);
    let va = seg(t, 0.15, 0.7);
    let fl = ez(seg(t, 2.1, 2.8));
    let hh = ez(seg(t, 0.2, 2.9));
    let x_ = ez(seg(t, 3.7, 4.5));
    let spl = ezio(seg(t, 5.0, 5.9)) * 0.3;
    let i_ = ez(seg(t, 5.1, 6.0));
    let st0 = s.stare();
    s.aduna = true;
    let sk = parte == Parte::Nuc;
    let fx = seg(t, 2.6, 4.6);
    if fx > 0.0 && !sk {
        s.halou(
            cx,
            cy,
            R * 0.2,
            R * 1.7,
            &[
                (0.0, AMB_F, 0.16 * fx),
                (0.55, TUR_F, 0.10 * fx),
                (1.0, TUR_F, 0.0),
            ],
        );
    }
    let rc = R * (0.52 - 0.18 * x_);
    let at = atom(t);
    let (acx, acy) = (cx + at.x * R, cy + at.y * R);
    let lv: Vec<&(f64, C3, f64)> = l
        .loviri
        .iter()
        .filter(|h| t >= h.0 && t - h.0 < 0.6)
        .collect();
    let hit_e: f64 = lv.iter().map(|h| h.2 * (-(t - h.0) * 9.0).exp()).sum();
    let fs = if t < 3.0 {
        7.0 * t - 7.0 * t * t / 6.0
    } else {
        10.5
    };
    let puls = 1.0
        + 0.07 * (t * 9.0).sin() * seg(t, 1.4, 2.0) * (1.0 - seg(t, 2.9, 3.4))
        + 0.12 * (-((t - 2.15) * 7.0).powi(2)).exp();
    let rcp = rc * puls;
    struct Orb {
        lk: f64,
        a: f64,
        rr: f64,
        t1: f64,
        t2: f64,
        loc: C3,
    }
    let orb: Vec<Orb> = (0..6)
        .map(|i| {
            let fi = i as f64;
            let lk = ez(seg(t, 0.85 + fi * 0.13, 1.35 + fi * 0.13));
            let u = seg(t, 0.15 + fi * 0.08, 1.35 + fi * 0.13);
            let rr = 2.7 - 1.7 * ez(u);
            // 6.28 si 3.14 ca in macheta: unghiuri la intamplare, nu cercuri
            #[allow(clippy::approx_constant)]
            let a = hs(fi + 0.2) * 6.28 + t * (7.0 - 3.0 * u);
            #[allow(clippy::approx_constant)]
            let (t1, t2) = (hs(fi + 0.5) * 3.14, hs(fi + 0.8) * 3.14);
            let o1 = rot([a.cos() * rr, 0.0, a.sin() * rr], t1, t2, 0.0);
            let ov = OV[i].map(|v| v as f64);
            Orb {
                lk,
                a,
                rr,
                t1,
                t2,
                loc: [0, 1, 2].map(|k| lerp(o1[k], ov[k], lk)),
            }
        })
        .collect();
    let nu = nuc(t);
    let (nry, nrx, nrz) = (
        -(fs + at.sp) - nu[0],
        0.3 + fs * 0.35 + at.sp * 0.6 + nu[1],
        nu[2],
    );
    let ea = ez(seg(t, 2.7, 3.6));
    let e_r = 1.8 * rcp / R;
    let orbe: [(f64, f64, C3); 3] = [
        (1.15, 0.3, AMB),
        (-0.95, 1.25, TUR),
        (0.25, -1.05, [235.0, 240.0, 255.0]),
    ];
    let e_poz = |k: usize, th: f64| {
        let (a, b, _) = orbe[k];
        let p = rot(
            [th.cos() * e_r, 0.0, th.sin() * e_r],
            t * 0.35 * (k as f64 - 1.0),
            a + 0.25 * (t * 0.4 + k as f64).sin(),
            b,
        );
        [p[0] + at.x, p[1] + at.y, p[2] + at.z]
    };
    let rot_c = |q: C3| {
        let p = rot(q.map(|v| v * rcp / R), nry, nrx, nrz);
        [p[0] + at.x, p[1] + at.y, p[2] + at.z]
    };
    let vv: Vec<(f64, f64, f64)> = orb.iter().map(|q| pr(rot_c(q.loc))).collect();
    // datele: caractere care vin din fundal si intra in varfurile cristalului
    if d_ > 0.0 && t < 2.8 {
        let up: Vec<&Fir> = l.fire.iter().filter(|f| f.sus == Some(true)).collect();
        let jos: Vec<&Fir> = l.fire.iter().filter(|f| f.sus == Some(false)).collect();
        for i in 0..130 {
            let fi = i as f64;
            let (a, t0, w, s_) = (
                hs(fi) * std::f64::consts::TAU,
                0.3 + hs(fi + 0.9) * 1.6,
                (hs(fi + 0.2) - 0.5) * 2.4,
                9.0 + hs(fi + 0.7) * 4.0,
            );
            let g = b"0110100101"[i % 10] as char;
            let vi = i % 6;
            let u = seg(t, t0, t0 + 0.95);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let e = ez(u);
            let tv = vv[vi];
            let lst = if vi % 2 == 0 { &up } else { &jos };
            if lst.is_empty() {
                continue;
            }
            let f = lst[((hs(a) * lst.len() as f64).floor() as usize).min(lst.len() - 1)];
            let sp0 = f.pts[0];
            let k = e * e;
            let sw = (e * std::f64::consts::PI).sin() * (w * 26.0);
            let x = lerp(sp0.0, tv.0, k) + sw;
            let y = lerp(sp0.1, tv.1, e.powf(0.8));
            s.bit(
                g,
                x,
                y,
                s_ * (1.0 - 0.5 * e),
                heat(0.45 + 0.4 * e),
                (u * std::f64::consts::PI).sin() * 0.9,
            );
        }
    }
    // fagurii
    let mut cells: Vec<Fag> = Vec::new();
    for (i, cc) in l.cel.iter().enumerate() {
        let f = cl((t - plecare(i)) / 1.05);
        if f <= 0.0 {
            continue;
        }
        let yo = if cc.sus { -spl } else { spl };
        let fin = rot([cc.c[0], cc.c[1] + yo, cc.c[2]], ory, orx, orz);
        let fc = pr(fin);
        let kk: Vec<(f64, f64)> =
            cc.k.iter()
                .map(|q| {
                    let p = pr(rot([q[0], q[1] + yo, q[2]], ory, orx, orz));
                    (p.0, p.1)
                })
                .collect();
        let stp = spot(i);
        let fi = i as f64;
        let pose = |u: f64| -> Vec<(f64, f64)> {
            let e = ez(u);
            let side = if cc.sus { -1.0 } else { 1.0 };
            let ctl = (
                lerp(stp.0, fc.0, 0.5) + side * -60.0,
                stp.1.min(fc.1) - 140.0 * (hs(fi + 3.0) - 0.2),
            );
            let (x, y) = bezier(stp, ctl, (fc.0, fc.1), e);
            let sca = 0.35 + 0.65 * e;
            let sp = (1.0 - e) * side * (2.0 + hs(fi) * 2.0);
            let (cs, sn) = (sp.cos(), sp.sin());
            kk.iter()
                .map(|p| {
                    let (dx, dy) = ((p.0 - fc.0) * sca, (p.1 - fc.1) * sca);
                    (x + dx * cs - dy * sn, y + dx * sn + dy * cs)
                })
                .collect()
        };
        let aer = if f < 1.0 {
            1.0 - ez((f - 0.35) / 0.45)
        } else {
            0.0
        };
        let z = if f < 1.0 {
            lerp(0.5, fin[2], ez(f))
        } else {
            fin[2]
        };
        cells.push(Fag {
            i,
            f,
            aer,
            z,
            n: fin,
            k: if f < 1.0 { pose(f) } else { kk.clone() },
            dara: 0.0,
        });
        if aer > 0.02 && f - 0.07 > 0.0 {
            cells.push(Fag {
                i,
                f,
                aer,
                z: z - 0.001,
                n: fin,
                k: pose(f - 0.07),
                dara: 0.07,
            });
        }
    }
    cells.sort_by(|a, b| a.z.total_cmp(&b.z));
    let fag = |s: &mut Scena, front: bool| {
        for it in &cells {
            if (it.z >= 0.0) != front {
                continue;
            }
            let cc = &l.cel[it.i];
            let (pf, ph, pw, pn) = if cc.sus {
                (AMB_F, AMB_H, AMB, AMB_N)
            } else {
                (TUR_F, TUR_H, TUR, TUR_N)
            };
            let st = s.stare();
            if it.f < 1.0 {
                let m = ez(seg(it.f, 0.7, 1.0));
                let ab = (1.0 - m)
                    * if it.dara > 0.0 {
                        0.55 - it.dara * 3.0
                    } else {
                        1.0
                    };
                if ab > 0.02 {
                    let (c, sz) = if it.dara > 0.0 {
                        (pw, 9.0)
                    } else {
                        (mix(ph, ALB, 0.25), 12.0)
                    };
                    for (j, q) in it.k.iter().enumerate() {
                        let ch = if hs(j as f64 + cc.c[0] * 7.0 + (t * 14.0).floor()) > 0.5 {
                            '1'
                        } else {
                            '0'
                        };
                        s.bit(ch, q.0, q.1, sz, c, ab * 0.85);
                    }
                }
                if it.dara > 0.0 || m <= 0.0 {
                    continue;
                }
                s.ga *= m;
            }
            if it.dara > 0.0 {
                s.reface(st);
                continue;
            }
            let n = it.n;
            let kl = cl((-0.42 * n[0] - 0.48 * n[1] + 0.76 * n[2] + 0.35) / 1.35);
            let scu = lerp(0.72, 1.28, kl) * lerp(0.92, 1.1, 1.0 - cc.c[1].abs());
            let df = if it.f < 1.0 {
                0.96
            } else if front {
                lerp(0.6, 1.1, it.z) * scu
            } else {
                lerp(0.14, 0.3, it.z + 1.0)
            };
            let baza = if cc.w > 0.5 { ph } else { pf };
            let fr = mix(baza, ALB, 0.45 * it.aer);
            if it.aer > 0.02 {
                let nk = it.k.len() as f64;
                let hx = it.k.iter().map(|p| p.0).sum::<f64>() / nk;
                let hy = it.k.iter().map(|p| p.1).sum::<f64>() / nk;
                // gradientul umple fagurele si un disc de 24 px in jur
                let op = [(0.0, ph, 0.34 * it.aer), (1.0, ph, 0.0)];
                s.halou(hx, hy, 2.0, 24.0, &op);
                s.halou(hx, hy, 2.0, 24.0, &op);
            }
            s.poligon(
                &it.k,
                fr,
                (lerp(cc.w.max(0.06), 0.78, it.aer) * df).min(0.9),
            );
            let (ca, lw) = if it.f < 1.0 {
                (lerp(0.55, 0.95, it.aer), lerp(0.9, 2.3, it.aer))
            } else if front {
                (lerp(0.34, 0.84, it.z), 0.95)
            } else {
                (lerp(0.08, 0.2, it.z + 1.0), 0.6)
            };
            s.contur(&it.k, lw, mix(pw, ALB, 0.75 * it.aer), ca);
            if it.f >= 1.0 && !lv.is_empty() {
                let mut flc = 0.0f64;
                let nn = len3(n);
                for h in &lv {
                    let d = dot(n, h.1) / nn;
                    let u = t - h.0;
                    let und = d.min(1.0).acos();
                    let r = u * 2.2;
                    flc = flc.max(
                        h.2 * (-u * 5.0).exp()
                            * ((-und * und * 30.0).exp()
                                + 0.7 * (-((und - r) * 7.0).powi(2)).exp()),
                    );
                }
                if flc > 0.02 {
                    s.poligon(
                        &it.k,
                        mix(pn, ALB, 0.5),
                        (flc * if front { 0.65 } else { 0.4 }).min(0.6),
                    );
                    s.contur(
                        &it.k,
                        1.6,
                        ALB,
                        (flc * if front { 1.0 } else { 0.5 }).min(1.0),
                    );
                }
            }
            s.reface(st);
            if front && it.f >= 1.0 && it.z > 0.12 {
                let a = 0.85 * cl((it.z - 0.12) / 0.6);
                for q in &it.k {
                    s.disc(q.0, q.1, 1.2, pn, a);
                }
            }
        }
    };
    let inel = |s: &mut Scena, back: bool| {
        if i_ <= 0.0 {
            return;
        }
        for (ti, ys) in [(0, -spl), (1, spl)] {
            let col = if ti == 1 { TUR } else { [253.0, 224.0, 71.0] };
            let au = if ti == 1 { AURA1 } else { AURA0 };
            let mut i = 0;
            while (i as f64) < 96.0 * i_ {
                let a1 = i as f64 / 96.0 * std::f64::consts::TAU;
                let a2 = (i + 1) as f64 / 96.0 * std::f64::consts::TAU;
                i += 1;
                let p1 = rot([a1.cos(), ys, a1.sin()], ory, orx, orz);
                let p2 = rot([a2.cos(), ys, a2.sin()], ory, orx, orz);
                let z = (p1[2] + p2[2]) / 2.0;
                if if back { z > 0.0 } else { z <= 0.0 } {
                    continue;
                }
                let s1 = pr([p1[0] * 1.01, p1[1] * 1.01, p1[2]]);
                let s2 = pr([p2[0] * 1.01, p2[1] * 1.01, p2[2]]);
                let pl = 0.72 + 0.28 * (a1 * 4.0 - t * 3.2).sin();
                let al = (if back { 0.3 } else { 0.58 + z * 0.42 }) * pl;
                let (a, b) = ((s1.0, s1.1), (s2.0, s2.1));
                s.linie(
                    a,
                    b,
                    (if back { 3.5 } else { 5.0 + z * 3.0 }) * sc,
                    au,
                    al * 0.5,
                );
                s.linie(
                    a,
                    b,
                    (if back { 1.1 } else { 2.0 + z }) * sc,
                    col,
                    (al * 1.1).min(1.0),
                );
                if !back {
                    s.linie(a, b, 1.0, [255.0, 253.0, 232.0], (pl - 0.45) * 1.1);
                }
            }
        }
    };
    let electroni = |s: &mut Scena, spate: bool| {
        if ea <= 0.0 {
            return;
        }
        for (k, &(_, _, col)) in orbe.iter().enumerate() {
            for i in 0..72 {
                let p1 = e_poz(k, i as f64 / 72.0 * std::f64::consts::TAU);
                let p2 = e_poz(k, (i + 1) as f64 / 72.0 * std::f64::consts::TAU);
                let z = (p1[2] + p2[2]) / 2.0;
                if if spate { z >= 0.0 } else { z < 0.0 } {
                    continue;
                }
                let (a, b) = (pr(p1), pr(p2));
                s.linie(
                    (a.0, a.1),
                    (b.0, b.1),
                    0.9,
                    col,
                    (if spate { 0.08 } else { 0.2 }) * ea,
                );
            }
            let th = nu[4 + k];
            let sg = VE[k].signum();
            let hd = e_poz(k, th);
            if if spate { hd[2] >= 0.0 } else { hd[2] < 0.0 } {
                continue;
            }
            let cs = if spate { 0.5 } else { 1.0 };
            for j in 1..26 {
                let f = 1.0 - j as f64 / 26.0;
                let a = pr(e_poz(k, th - sg * (j - 1) as f64 * 0.06));
                let b = pr(e_poz(k, th - sg * j as f64 * 0.06));
                s.linie(
                    (a.0, a.1),
                    (b.0, b.1),
                    3.4 * f + 0.5,
                    mix(col, ALB, 0.3 * f),
                    f * 0.95 * ea * cs,
                );
            }
            let h = pr(hd);
            let rr = 12.0 + 3.0 * hd[2];
            s.halou(
                h.0,
                h.1,
                0.0,
                rr,
                &[
                    (0.0, ALB, 0.95 * ea * cs),
                    (0.25, col, 0.8 * ea * cs),
                    (1.0, col, 0.0),
                ],
            );
        }
    };
    let cristal = |s: &mut Scena| {
        let cald = heat(0.25 + 0.55 * hh);
        let ld = [-0.45, -0.55, 0.7];
        let ldn = len3(ld);
        if fl > 0.0 {
            let rq = rc * 1.5 * (1.0 + 0.4 * hit_e);
            s.halou(
                acx,
                acy,
                0.0,
                rq,
                &[
                    (
                        0.0,
                        heat((0.35 + 0.55 * hh).min(1.0)),
                        0.5 * fl * (1.0 - 0.55 * x_),
                    ),
                    (1.0, [40.0, 5.0, 0.0], 0.0),
                ],
            );
            let st = s.stare();
            s.aduna = false;
            let mut fete: Vec<(f64, f64, usize)> = OF
                .iter()
                .enumerate()
                .map(|(i, (f, _))| {
                    let z = (vv[f[0]].2 + vv[f[1]].2 + vv[f[2]].2) / 3.0;
                    let n = [0, 1, 2].map(|c| (OV[f[0]][c] + OV[f[1]][c] + OV[f[2]][c]) as f64);
                    let nr = rot(n, nry, nrx, nrz);
                    (z, dot(nr, ld) / len3(nr) / ldn, i)
                })
                .collect();
            fete.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (z, ndl, i) in fete {
                let fi = ez((fl - i as f64 * 0.05) / 0.6);
                if fi <= 0.0 {
                    continue;
                }
                let (f, sus) = OF[i];
                let fata = z >= 0.0;
                let fin = if sus { AMB_F } else { TUR_F };
                let b = mix(cald, fin, x_);
                let sh = (if fata {
                    lerp(0.66, 1.3, cl((ndl + 0.4) / 1.4))
                } else {
                    lerp(0.3, 0.55, z + 1.0)
                }) * (1.0 + 0.5 * hit_e.min(1.0));
                let c = b.map(|v| (v * sh).round().min(255.0));
                let pts = f.map(|k| (vv[k].0, vv[k].1));
                s.poligon(&pts, c, (if fata { 0.92 } else { 0.6 }) * fi);
            }
            s.reface(st);
        }
        for (i, [a, b]) in OE.iter().enumerate() {
            let e = cl(ed * OE.len() as f64 - i as f64);
            if e <= 0.0 {
                continue;
            }
            let (pa, pb) = (vv[*a], vv[*b]);
            let (x, y) = (lerp(pa.0, pb.0, e), lerp(pa.1, pb.1, e));
            let c = mix(heat(0.3 + 0.45 * hh.max(e * 0.4)), ALB_CALD, x_);
            let z = (pa.2 + pb.2) / 2.0;
            let viu = (1.0 - orb[*a].lk * orb[*b].lk) * 0.8 + (1.0 - e) * 0.6;
            let n = 7;
            let (dx, dy) = (y - pa.1, -(x - pa.0));
            let dl = dx.hypot(dy);
            let dl = if dl == 0.0 { 1.0 } else { dl };
            let mut arc = vec![(pa.0, pa.1)];
            for k in 1..=n {
                let tk = k as f64 / n as f64;
                let j = if k < n {
                    (hs(i as f64 * 31.0 + k as f64 + (t * 28.0).floor()) - 0.5) * 16.0 * viu
                } else {
                    0.0
                };
                arc.push((
                    lerp(pa.0, x, tk) + dx / dl * j,
                    lerp(pa.1, y, tk) + dy / dl * j,
                ));
            }
            let vis = z >= 0.0 || fl < 0.5;
            s.polilinie(&arc, 4.5 * sc, c, 0.3 * if vis { 1.0 } else { 0.4 });
            s.polilinie(
                &arc,
                (if z >= 0.0 { 1.7 } else { 1.0 }) * sc,
                c,
                if vis { 0.95 } else { 0.4 },
            );
            if e < 1.0 {
                s.disc(x, y, 2.4, [255.0, 240.0, 200.0], 0.95);
            }
        }
        for (i, q) in orb.iter().enumerate() {
            let vis = ez(seg(t, 0.15 + i as f64 * 0.08, 0.45 + i as f64 * 0.08)) * (1.0 - q.lk);
            if vis <= 0.02 {
                continue;
            }
            for k in 0..14 {
                let a = q.a - k as f64 * 0.09;
                let o1 = rot([a.cos() * q.rr, 0.0, a.sin() * q.rr], q.t1, q.t2, 0.0);
                let a2 = a - 0.09;
                let o2 = rot([a2.cos() * q.rr, 0.0, a2.sin() * q.rr], q.t1, q.t2, 0.0);
                let (p1, p2) = (pr(rot_c(o1)), pr(rot_c(o2)));
                s.linie(
                    (p1.0, p1.1),
                    (p2.0, p2.1),
                    1.3,
                    heat(0.5 + 0.3 * hh),
                    0.55 * vis * (1.0 - k as f64 / 14.0),
                );
            }
        }
        let u = t - 2.15;
        if u > 0.0 && u < 0.7 {
            let a = 1.0 - u / 0.7;
            s.cerc(
                acx,
                acy,
                rc * (1.0 + u * 5.0),
                1.5 + 5.0 * a,
                AMB_F,
                0.7 * a,
            );
        }
        for (i, v) in vv.iter().enumerate() {
            let a = ez(va * 6.0 - i as f64 * 0.8) * (1.0 - 0.7 * fl);
            if a <= 0.0 {
                continue;
            }
            let c = mix(heat(0.4 + 0.6 * hh), ALB_CALD, x_);
            let r = 2.6 + 2.0 * (1.0 - (ed * 2.0).min(1.0));
            s.halou(v.0, v.1, 0.0, r * 4.0, &[(0.0, c, 0.9 * a), (1.0, c, 0.0)]);
        }
    };
    if !sk {
        fag(s, false);
        inel(s, true);
    }
    if parte != Parte::Glob {
        let st = s.stare();
        if let Some((nx, ny, ns)) = nuc_t {
            // nucleul fix: in afara transformarilor de acum, doar a lui
            s.s = 1.0;
            s.tx = 0.0;
            s.ty = 0.0;
            s.transforma(nx, ny, ns, CX, GY);
        }
        electroni(s, true);
        cristal(s);
        electroni(s, false);
        s.reface(st);
    }
    for h in &lv {
        let u = t - h.0;
        let q = pr(h.1.map(|v| v * 0.97));
        let a = h.2 * (-u * 7.0).exp();
        let c = if h.1[1] < 0.0 { AMB_H } else { TUR_H };
        if a < 0.02 {
            continue;
        }
        s.halou(
            q.0,
            q.1,
            0.0,
            10.0 + u * 90.0,
            &[
                (0.0, [255.0, 255.0, 240.0], 0.8 * a),
                (0.4, c, 0.4 * a),
                (1.0, c, 0.0),
            ],
        );
    }
    if !sk {
        fag(s, true);
    }
    if i_ > 0.0 && !sk {
        let ax = rot([0.0, 1.0, 0.0], ory, orx, orz);
        for sus in [true, false] {
            let off = rot([0.0, if sus { -spl } else { spl }, 0.0], ory, orx, orz);
            let (col, au) = if sus { (AMB, AURA0) } else { (TUR, AURA1) };
            let n = 160;
            for i in 0..n {
                let a1 = i as f64 / n as f64 * std::f64::consts::TAU;
                let a2 = (i + 1) as f64 / n as f64 * std::f64::consts::TAU;
                let d = (a1 + 0.0196).cos() * ax[0] + (a1 + 0.0196).sin() * ax[1];
                let k = cl((if sus { -d } else { d }) / 0.02 + 0.5);
                if k <= 0.0 {
                    continue;
                }
                let p1 = pr([a1.cos() * 1.005 + off[0], a1.sin() * 1.005 + off[1], 0.0]);
                let p2 = pr([a2.cos() * 1.005 + off[0], a2.sin() * 1.005 + off[1], 0.0]);
                let pl = 0.8 + 0.2 * (a1 * 3.0 - t * 1.6).sin();
                let al = k * i_ * pl;
                s.linie((p1.0, p1.1), (p2.0, p2.1), 4.5, au, 0.22 * al);
                s.linie(
                    (p1.0, p1.1),
                    (p2.0, p2.1),
                    1.3,
                    mix(col, ALB, 0.35),
                    0.75 * al,
                );
            }
        }
    }
    if fx > 0.0 && !sk {
        s.halou(
            cx,
            cy,
            0.0,
            R * 0.55,
            &[
                (0.0, [255.0, 236.0, 190.0], 0.16 * fx),
                (1.0, [255.0, 236.0, 190.0], 0.0),
            ],
        );
    }
    if !sk {
        inel(s, false);
    }
    // raza de comparatie: un plan de lumina strabate globul, Before -> After
    let sr = seg(t, 5.5 + DL as f64, 6.2 + DL as f64);
    if sr > 0.0 && sr < 1.0 {
        let yy = cy - R * 1.25 + sr * R * 2.5;
        let a = (sr * std::f64::consts::PI).sin();
        let c = mix(AMB, TUR, sr);
        let st = s.stare();
        // taiat la cercul globului: pe linii orizontale, cat intra in cerc
        let rr = R * 1.32;
        let n = (s.l(36.0)).ceil().max(4.0) as usize;
        for i in 0..n {
            let y0 = yy - 18.0 + 36.0 * i as f64 / n as f64;
            let y1 = yy - 18.0 + 36.0 * (i + 1) as f64 / n as f64;
            let ym = (y0 + y1) / 2.0;
            let dy = ym - cy;
            if dy.abs() >= rr {
                continue;
            }
            let hx = (rr * rr - dy * dy).sqrt().min(R * 1.4);
            let u = (ym - (yy - 18.0)) / 36.0;
            let al = 0.55 * a * (1.0 - (u - 0.5).abs() * 2.0);
            s.dreptunghi(cx - hx, y0, 2.0 * hx, y1 - y0, c, al);
        }
        s.reface(st);
    }
    s.reface(st0);
}

/// Sfera noua din intro: icosfera fina care se tese din muchii, cu un
/// singur inel. `form` 0..1, cat s-a tesut.
fn sfera_noua(s: &mut Scena, x: f64, y: f64, r: f64, t: f64, form: f64) {
    if form <= 0.0 {
        return;
    }
    let st = s.stare();
    s.aduna = true;
    let (v, muchii) = marca::icosfera_pentru_intro();
    let p: Vec<(f64, f64, f64)> = v
        .iter()
        .map(|q| {
            let q = rot(
                [q[0] as f64, q[1] as f64, q[2] as f64],
                t * 0.6,
                0.32,
                -0.25,
            );
            let k = 1.0 / (1.0 - q[2] * 0.18);
            (x + q[0] * r * k, y + q[1] * r * k, q[2])
        })
        .collect();
    let cul = |yy: f64| mix(AMB, TUR, cl((yy - y + r) / (2.0 * r)));
    s.halou(
        x - r * 0.15,
        y - r * 0.17,
        r * 0.1,
        r * 1.6,
        &[
            (0.0, [255.0, 250.0, 235.0], 0.22 * form),
            (0.5, mix(AMB, TUR, 0.5), 0.12 * form),
            (1.0, mix(AMB, TUR, 0.5), 0.0),
        ],
    );
    for (i, [a, b]) in muchii.iter().enumerate() {
        let (pa, pb) = (p[*a], p[*b]);
        let z = (pa.2 + pb.2) / 2.0;
        let vz = cl((form - hs(i as f64 * 1.7) * 0.75) / 0.25);
        if vz <= 0.0 {
            continue;
        }
        let fata = z > 0.0;
        s.linie(
            (pa.0, pa.1),
            (pb.0, pb.1),
            if fata { 1.0 } else { 0.6 },
            mix(cul((pa.1 + pb.1) / 2.0), ALB, if fata { 0.08 } else { 0.0 }),
            vz * if fata { 0.4 + 0.55 * z } else { 0.12 },
        );
    }
    for q in &p {
        if q.2 < 0.35 {
            continue;
        }
        s.disc(
            q.0,
            q.1,
            1.1,
            mix(cul(q.1), ALB, 0.5),
            0.8 * form * (q.2 - 0.35),
        );
    }
    let n = 80;
    let mut i = 0;
    while (i as f64) < n as f64 * form {
        let a1 = i as f64 / n as f64 * std::f64::consts::TAU;
        let a2 = (i + 1) as f64 / n as f64 * std::f64::consts::TAU;
        let p1 = rot([a1.cos() * 1.2, 0.0, a1.sin() * 1.2], t * 0.25, 0.3, -0.3);
        let p2 = rot([a2.cos() * 1.2, 0.0, a2.sin() * 1.2], t * 0.25, 0.3, -0.3);
        let fr = (p1[2] + p2[2]) / 2.0 > 0.0;
        s.linie(
            (x + p1[0] * r, y + p1[1] * r),
            (x + p2[0] * r, y + p2[1] * r),
            if fr { 1.6 } else { 0.9 },
            mix(AMB, TUR, i as f64 / n as f64),
            if fr { 0.9 } else { 0.3 },
        );
        i += 1;
    }
    s.reface(st);
}

/// Bitii din globul care se desface: curg in locul lui `M` si in locul
/// punctului, unde se tese sfera noua.
fn ploaie_d(s: &mut Scena, t: f64, tt: f64, d: &Punct) {
    let st = s.stare();
    s.aduna = true;
    for i in 0..130 {
        let fi = i as f64;
        let an = hs(fi * 3.1) * std::f64::consts::TAU;
        let rr = hs(fi * 5.7).sqrt() * R * 0.95;
        if rr < R * 0.45 {
            continue;
        }
        let (sx, sy) = (CX + an.cos() * rr, GY + an.sin() * rr);
        let col = if sy < GY { AMB } else { TUR };
        let spre_m = i % 3 != 0;
        let tg = if spre_m { d.m } else { (d.dot.0, d.dot.1) };
        let ts = 7.75 + hs(fi * 1.3) * 0.55;
        let du = 0.6 + hs(fi * 2.1) * 0.35;
        let u = seg(tt, ts, ts + du);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let tx = tg.0 + (hs(fi * 7.7) - 0.5) * if spre_m { 34.0 } else { d.dot.2 * 1.6 };
        let ty = tg.1 - if spre_m { 40.0 } else { d.dot.2 * 1.3 };
        let c2 = (lerp(sx, tx, 0.5), sy.min(ty) - 60.0 - 100.0 * hs(fi * 9.1));
        for k in 0..3 {
            let e = ezio(cl(u - k as f64 * 0.04));
            let (x, y) = bezier((sx, sy), c2, (tx, ty), e);
            let a =
                (u * 5.0).min(1.0) * (1.0 - u * 0.35) * if k > 0 { 0.35 / k as f64 } else { 1.0 };
            let c = if u < 0.1 {
                ALB
            } else {
                mix(col, ALB, if k > 0 { 0.0 } else { 0.25 })
            };
            s.bit(bitc(fi, t, 18.0), x, y, lerp(13.0, 10.0, e).round(), c, a);
        }
    }
    let (bx, by, br) = d.dot;
    let ra = ez(seg(tt, 8.4, 8.6)) * (1.0 - seg(tt, 9.3, 9.7));
    if ra > 0.0 {
        let (x0, x1, y0, y1) = (bx - br * 1.1, bx + br * 1.1, by - br * 1.3, by + br * 1.3);
        let st2 = s.stare();
        s.taie(x0, y0, x1 - x0, y1 - y0);
        let pas = 12.0;
        for c in 0..5 {
            let fc = c as f64;
            let xx = x0 + (fc + 0.5) * (x1 - x0) / 5.0;
            let v = 150.0 + hs(fc * 9.0) * 90.0;
            let cap = y0 - 20.0 + ((tt - 8.4) * v + hs(fc * 5.0) * 80.0) % (y1 - y0 + 50.0);
            for k in 0..6 {
                let yy = cap - k as f64 * pas;
                if yy < y0 - 6.0 || yy > y1 + 6.0 {
                    continue;
                }
                let col = mix(AMB, TUR, cl((yy - y0) / (y1 - y0)));
                let (c, a) = if k > 0 {
                    (col, 0.8 * (1.0 - k as f64 / 6.0))
                } else {
                    (mix(col, ALB, 0.75), 1.0)
                };
                let ch = bitc(fc * 40.0 + k as f64, t, if k > 0 { 5.0 } else { 18.0 });
                s.bit(ch, xx, (yy / pas).round() * pas, 11.0, c, a * ra);
            }
        }
        s.reface(st2);
    }
    sfera_noua(s, bx, by, br, t, ez(seg(tt, 9.0, 9.9)));
    let f = seg(tt, 9.0, 9.5);
    if f > 0.0 && f < 1.0 {
        let a = (f * std::f64::consts::PI).sin();
        s.halou(
            bx,
            by,
            0.0,
            br * 3.0,
            &[
                (0.0, [255.0, 250.0, 230.0], 0.35 * a),
                (1.0, [255.0, 250.0, 230.0], 0.0),
            ],
        );
    }
    s.reface(st);
}

/// `g m Motion` iese din biti: bitii zboara din nucleu spre fiecare
/// caracter, curg in locul lui, apoi caracterul se fixeaza; ` m` se sterge
/// in biti care se intorc in nucleu, `M` vine in locul lui. `tt` e timpul
/// textului (fara intarzierea `DL`).
fn text_logo(s: &mut Scena, tt: f64) {
    let t = tt;
    let (sus, jos, pas) = (TY - 60.0, TY + 14.0, 14.0);
    let ploaie = |s: &mut Scena, x: f64, w: f64, cul: C3, t0: f64, sem: f64, a: f64, lent: bool| {
        if a < 0.01 || w < 1.0 {
            return;
        }
        let st = s.stare();
        s.aduna = false;
        s.taie(x, sus, w, jos - sus);
        let nc = (w / 14.0).round().max(1.0) as usize;
        for c in 0..nc {
            let fc = c as f64;
            let xx = x + (fc + 0.5) * w / nc as f64;
            let v = (260.0 + hs(sem * 9.0 + fc) * 160.0) * if lent { 0.45 } else { 1.0 };
            let off = hs(sem * 5.0 + fc + 0.2) * 120.0;
            let cap = sus - 20.0 + ((t - t0) * v + off) % (jos - sus + 60.0);
            for k in 0..7 {
                let yy = cap - k as f64 * pas;
                if yy < sus - 8.0 || yy > jos + 8.0 {
                    continue;
                }
                let (c, al) = if k > 0 {
                    (cul, 0.8 * (1.0 - k as f64 / 7.0))
                } else {
                    (mix(cul, ALB, 0.75), 1.0)
                };
                let ch = bitc(
                    sem * 40.0 + fc * 7.0 + k as f64,
                    t,
                    if k > 0 { 5.0 } else { 18.0 },
                );
                s.bit(ch, xx, (yy / pas).round() * pas, 13.0, c, al * a);
            }
        }
        s.reface(st);
    };
    let zbor = |s: &mut Scena, xc: f64, cul: C3, t0: f64, sem: f64, spre: bool| -> f64 {
        let mut em = 0.0f64;
        let st = s.stare();
        s.aduna = false;
        for k in 0..5 {
            let fk = k as f64;
            let u = seg(t, t0 + fk * 0.05, t0 + fk * 0.05 + 0.38);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            em = em.max(1.0 - u);
            let e = ezio(if spre { u } else { 1.0 - u });
            let ty = TY - 22.0;
            let c2 = (
                lerp(CX, xc, 0.5),
                GY.min(ty) - 30.0 - 25.0 * hs(sem * 7.0 + fk),
            );
            let (x, y) = bezier((CX, GY), c2, (xc, ty), e);
            s.bit(
                bitc(sem * 31.0 + fk, t, 18.0),
                x,
                y,
                lerp(9.0, 15.0, e).round(),
                mix([255.0, 250.0, 230.0], cul, e),
                (u * 5.0).min(1.0) * (0.5 + 0.4 * e),
            );
        }
        s.reface(st);
        em
    };
    let ins = ez(seg(t, 7.8, 8.25));
    let del = ezio(seg(t, 7.55, 8.15));
    let mk = ez(seg(t, 6.8, 7.0)) * (1.0 - ez(seg(t, 9.3, 9.6)));
    // (caracter, fel): k = ramane, d = se sterge, i = vine
    let ch: [(char, char); 9] = [
        ('g', 'k'),
        (' ', 'd'),
        ('m', 'd'),
        ('M', 'i'),
        ('o', 'k'),
        ('t', 'k'),
        ('i', 'k'),
        ('o', 'k'),
        ('n', 'k'),
    ];
    let mut x = TX;
    let mut n = 0usize;
    let mut em = 0.0f64;
    let st0 = s.stare();
    s.aduna = false;
    for (j, &(c, k)) in ch.iter().enumerate() {
        let fj = j as f64;
        let w = match k {
            'i' => CW * ins,
            'd' => CW * (1.0 + 0.18 * del),
            _ => CW,
        };
        if w < 0.5 {
            continue;
        }
        let cb = match k {
            'i' => TUR,
            'd' => AMB,
            _ if j == 0 => AMB,
            _ => mix(TEXT, TUR, 0.4),
        };
        let fin = if j == 0 {
            AMB
        } else if k == 'd' {
            mix(TERT, AMB, 0.5)
        } else {
            TEXT
        };
        if k == 'k' || k == 'd' {
            let t0 = 5.5 + n as f64 * 0.07;
            let tr = t0 + 0.45 + hs(fj + 0.4) * 0.15;
            let tf = tr + 0.3;
            n += 1;
            em = em.max(zbor(s, x + w / 2.0, cb, t0 - 0.4, fj, true));
            if t > t0 && t < tf {
                ploaie(
                    s,
                    x,
                    w,
                    cb,
                    t0,
                    fj,
                    ez(seg(t, t0, t0 + 0.15)) * (1.0 - seg(t, tr, tf)),
                    false,
                );
            }
            if t >= tr {
                let f = ez(seg(t, tr, tr + 0.4));
                let mkd = mk * (1.0 - seg(t, 8.5, 8.95));
                if k == 'd' && mkd > 0.0 {
                    s.dreptunghi(x, TY - 50.0, w, 62.0, AMB, 0.26 * mkd);
                }
                let st = s.stare();
                s.taie(x, TY - 80.0, w, 110.0);
                let al = if k == 'd' {
                    1.0 - ez(seg(t, 7.05, 7.55))
                } else {
                    1.0
                };
                if c != ' ' {
                    s.litera(c, x, TY, 64.0, mix(ALB, fin, f), al);
                }
                if k == 'd' && mkd > 0.0 {
                    s.dreptunghi(x, TY - 20.0, w, 2.5, AMB, 0.9 * mkd);
                }
                s.reface(st);
                if k == 'd' {
                    ploaie(
                        s,
                        x,
                        w,
                        AMB,
                        7.0,
                        fj + 50.0,
                        ez(seg(t, 7.0, 7.25)) * (1.0 - seg(t, 7.85, 8.15)),
                        true,
                    );
                    em = em.max(zbor(s, x + w / 2.0, AMB, 7.6, fj + 50.0, false));
                }
            }
        } else {
            if mk > 0.0 {
                s.dreptunghi(x, TY - 50.0, w, 62.0, TUR, 0.28 * mk);
            }
            let (tr, tf) = (9.05, 9.45);
            if t < tf {
                ploaie(
                    s,
                    x,
                    w,
                    TUR,
                    7.85,
                    fj,
                    ez(seg(t, 8.3, 8.5)) * (1.0 - seg(t, tr, tf)),
                    true,
                );
            }
            if t >= tr {
                let f = ez(seg(t, tr, tr + 0.4));
                let st = s.stare();
                s.taie(x, TY - 80.0, w, 110.0);
                s.litera(c, x, TY, 64.0, mix(ALB, mix(TEXT, TUR, 0.5 * mk), f), 1.0);
                s.reface(st);
            }
        }
        x += w;
    }
    s.reface(st0);
    if em > 0.0 {
        let st = s.stare();
        s.aduna = true;
        s.halou(
            CX,
            GY,
            0.0,
            R * 0.5,
            &[
                (0.0, [255.0, 240.0, 200.0], 0.12 * em),
                (1.0, [255.0, 240.0, 200.0], 0.0),
            ],
        );
        s.reface(st);
    }
}

// ---- iesirea in bara

/// Cat de mare e logo-ul din capul barii (0..1, cu o depasire mica) si cat
/// de aprins e punctul de lumina din mijlocul lui, la secunda `t` a intro-ului.
pub fn iesire_in_bara(t: f32) -> (f32, f32) {
    let tt = t as f64 - DL as f64;
    let ease_back = |x: f64| {
        if x <= 0.0 {
            0.0
        } else if x >= 1.0 {
            1.0
        } else {
            1.0 + 2.70158 * (x - 1.0).powi(3) + 1.70158 * (x - 1.0).powi(2)
        }
    };
    let sc = ease_back(seg(tt, 13.0, 13.55)).max(0.0);
    let lum = (seg(tt, 12.95, 13.3) * std::f64::consts::PI).sin() * 0.9;
    (sc as f32, lum.max(0.0) as f32)
}

/// Latimea, in pixeli logici, a imaginii care acopera capul barii cat iese
/// logo-ul (si lumina din jurul lui).
pub const IESIRE_LAT: f32 = 260.0;
pub const IESIRE_INALT: f32 = 110.0;

/// Logo-ul care iese in capul barii: dala, nucleul, `g`, sfera noua si
/// `Motion` (doar nucleul, daca bara e stransa), la scara `sc` in jurul
/// mijlocului dalei, plus punctul de lumina. Aceleasi masuri ca dala din
/// `BaraLaterala`, ca la capat sa nu sara nimic. Imaginea are
/// `IESIRE_LAT` x `IESIRE_INALT` pixeli logici, la scara `dpi`.
///
/// Shell-ul o pune in `iesire-marca`; cresterea (pana la `T_GATA`) se
/// picteaza aici, pe cadru, fiindca randarea software a Slint nu scaleaza.
pub fn logo_iesind(lata: bool, dpi: f32, sc: f32, lumina: f32, before: bool, after: bool) -> Image {
    let (lw, lh) = (
        (IESIRE_LAT * dpi).round().max(1.0) as u32,
        (IESIRE_INALT * dpi).round().max(1.0) as u32,
    );
    let mut p = Panza::noua(lw, lh);
    let u = dpi;
    // masurile din bara (comune.slint): litere de 18 px, dala de 38 px
    let fs = 18.0f32;
    let cwb = glife::avans(fs);
    let sfera_w = 3.0 + fs * 0.42 * 1.22 * 2.0;
    let fin = 12.0 + 38.0 + cwb + sfera_w + 4.0 + 6.0 * cwb;
    let (x0, x1) = if lata {
        (12.0, fin + 11.0)
    } else {
        (13.0, 51.0)
    };
    let (cx, cy) = ((x0 + x1) / 2.0, 32.0f32);
    let sc = sc.max(0.0);
    let tr = |x: f32, y: f32| ((cx + (x - cx) * sc) * u, (cy + (y - cy) * sc) * u);
    if sc > 0.001 {
        // dala
        {
            let v = Vedere {
                k: (u * sc) as f64,
                ox: ((cx - cx * sc) * u) as f64,
                oy: ((cy - cy * sc) * u) as f64,
            };
            let mut s = Scena {
                p: &mut p,
                v,
                s: 1.0,
                tx: 0.0,
                ty: 0.0,
                ga: 1.0,
                aduna: false,
            };
            let (x0, x1) = (x0 as f64, x1 as f64);
            s.dreptunghi_rotund(x0, 13.0, x1 - x0, 38.0, 9.0, [14.0, 18.0, 34.0], 1.0, None);
            s.dreptunghi_rotund(
                x0,
                13.0,
                x1 - x0,
                38.0,
                9.0,
                [34.0, 42.0, 72.0],
                1.0,
                Some(1.0),
            );
            if lata {
                let baza = 13.0 + (38.0 - fs as f64 * 1.3) / 2.0 + 1.005 * fs as f64;
                s.litera('g', 50.0, baza, fs as f64, AMB, 1.0);
                let mx = 50.0 + cwb as f64 + sfera_w as f64 + 4.0;
                for (i, c) in "Motion".chars().enumerate() {
                    s.litera(c, mx + i as f64 * cwb as f64, baza, fs as f64, TEXT, 1.0);
                }
            }
        }
        let (nx, ny) = tr(x0 + 19.0, 32.0);
        marca::nucleu_pe(
            &mut p,
            nx,
            ny,
            u * sc,
            marca::Poza::la(marca::T_REPAUS),
            before,
            after,
        );
        if lata {
            let sx = 50.0 + cwb + 3.0 + (sfera_w - 3.0) / 2.0;
            let (qx, qy) = tr(sx, 33.0);
            marca::sfera_noua_pe(&mut p, qx, qy, u * sc, 0.0);
        }
    }
    if lumina > 0.0 {
        let v = Vedere {
            k: u as f64,
            ox: 0.0,
            oy: 0.0,
        };
        let mut s = Scena {
            p: &mut p,
            v,
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            ga: 1.0,
            aduna: true,
        };
        punct_lum(&mut s, cx as f64, cy as f64, lumina as f64, 46.0);
    }
    p.imagine()
}

#[cfg(test)]
mod teste {
    use super::*;

    fn octeti(i: &Image) -> Vec<u8> {
        i.to_rgba8()
            .map(|b| b.as_bytes().to_vec())
            .unwrap_or_default()
    }

    #[test]
    fn globul_are_fagurii_machetei_taiati_pe_ecuator() {
        let l = lume();
        // 92 de faguri (12 pentagoane, 80 hexagoane), cei de pe ecuator in doua
        let g = geodez(3);
        assert_eq!(g.len(), 92);
        assert_eq!(g.iter().filter(|c| c.k.len() == 5).count(), 12);
        assert!(l.cel.len() > 92, "{}", l.cel.len());
        assert!(l.cel.iter().all(|c| c.k.len() >= 3));
        // fiecare bucata sta intr-o singura emisfera
        for c in &l.cel {
            assert!(
                c.k.iter()
                    .all(|q| if c.sus { q[1] <= 1e-6 } else { q[1] >= -1e-6 }),
                "un fagure trece ecuatorul"
            );
        }
        // rangurile de plecare acopera 0..1
        let mx = l.rang.iter().cloned().fold(0.0, f64::max);
        assert!((mx - 1.0).abs() < 1e-9);
    }

    #[test]
    fn simularile_se_aseaza_unde_cere_macheta() {
        // globul se opreste in pozitia din logo; nucleul se linisteste in centru
        let (_, rx, rz) = orient(12.0);
        assert!((rx - 0.24).abs() < 0.05, "inclinarea: {rx}");
        assert!((rz + 0.58).abs() < 0.05, "rasucirea: {rz}");
        let a = atom(6.0);
        assert!(
            a.x.abs() < 1e-9 && a.y.abs() < 1e-9,
            "nucleul nu e in centru"
        );
        assert!(!lume().loviri.is_empty(), "nucleul n-a lovit peretii");
        // electronii se misca mereu
        assert_ne!(nuc(5.0)[4], nuc(5.5)[4]);
    }

    #[test]
    fn acelasi_t_da_acelasi_cadru_iar_timpul_il_schimba() {
        let a = cadru(4.0, 360.0, 225.0, 1.0);
        let b = cadru(4.0, 360.0, 225.0, 1.0);
        assert_eq!(octeti(&a.imagine), octeti(&b.imagine));
        let c = cadru(4.2, 360.0, 225.0, 1.0);
        assert_ne!(octeti(&a.imagine), octeti(&c.imagine));
        assert_eq!(
            (a.imagine.size().width, a.imagine.size().height),
            (360, 225)
        );
    }

    #[test]
    fn imaginea_are_pixelii_fizici_ai_ecranului() {
        let c = cadru(1.0, 200.0, 120.0, 1.5);
        assert_eq!(
            (c.imagine.size().width, c.imagine.size().height),
            (300, 180)
        );
    }

    #[test]
    fn povestea_merge_in_ordinea_machetei() {
        // textele se aprind tarziu si se sting cand vine dala
        let t = |x: f32| cadru(x, 240.0, 150.0, 1.0).texte;
        assert_eq!(t(1.0).tagline, 0.0);
        assert_eq!(t(1.0).stare, 0);
        assert_eq!(t(3.0).stare, 1);
        assert_eq!(t(6.0).stare, 2);
        assert_eq!(t(9.0).stare, 3);
        assert!(t(DL + 9.8).tagline > 0.99);
        assert!(t(DL + 9.8).alfa > 0.99);
        assert!(t(DL + 11.5).alfa < 0.5, "textele nu se sting sub dala");
        // implozia strange textele spre mijloc
        assert!(t(DL + 12.9).scara < t(DL + 12.0).scara * 0.5);
    }

    #[test]
    fn logo_ul_iese_in_bara_cu_o_depasire_mica() {
        let (sc0, l0) = iesire_in_bara(T_APLICATIE);
        assert_eq!(sc0, 0.0);
        assert!(l0 < 0.01);
        let (sc, l) = iesire_in_bara(DL + 13.4);
        assert!(sc > 1.0, "fara depasire: {sc}");
        assert!(l < 0.5);
        assert_eq!(iesire_in_bara(T_GATA).0, 1.0);
    }

    #[test]
    fn intro_se_termina_in_durata_secunde_reale() {
        // povestea e intreaga, dar incape in `DURATA` secunde de ceas
        assert!((timpul_machetei(DURATA) - T_GATA).abs() < 0.01);
        assert!(timpul_machetei(DURATA - 0.1) < T_GATA);
        assert!(timpul_machetei(DURATA + 0.1) > T_GATA);
        assert_eq!(timpul_machetei(0.0), 0.0);
        let i = logo_iesind(true, 1.0, 1.0, 0.0, true, true);
        assert_eq!(
            (i.size().width, i.size().height),
            (IESIRE_LAT as u32, IESIRE_INALT as u32)
        );
        // dala e desenata, coltul din dreapta-jos e gol
        let o = octeti(&i);
        let px = |x: usize, y: usize| o[(y * IESIRE_LAT as usize + x) * 4 + 3];
        assert!(px(20, 20) > 200, "dala lipseste");
        assert_eq!(px(250, 100), 0);
        // stransa: doar nucleul, dala de 38 px
        let s = logo_iesind(false, 1.0, 1.0, 0.0, true, true);
        let o = octeti(&s);
        assert_eq!(o[(32 * IESIRE_LAT as usize + 120) * 4 + 3], 0);
    }
}
