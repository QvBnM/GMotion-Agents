//! Marca D, desenata in pixeli: nucleul (cristalul cu cei trei electroni) si
//! sfera noua (icosfera cu un singur inel). Le folosesc capul barii laterale
//! si intro-ul, la marimi diferite: **un singur motor de desen al marcii**.
//!
//! **Se strica astfel:** marca din bara si cea din intro ajung sa arate altfel
//! (geometrie, culori, miscare), sau desenul ajunge sa costa pe fiecare cadru
//! cand nimic nu se misca. Machetele: `cercetare/machete/logo-d/`.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::sync::OnceLock;

/// Culorile lumii spatiale: marca se deseneaza mereu ca pe intunecat (pe
/// dala bleumarin), deci nu depinde de tema. Chihlimbarul e `Spatiu.accent`.
pub(crate) const CHIHLIMBAR: [f32; 3] = [251.0, 191.0, 36.0];
pub(crate) const TURCOAZ: [f32; 3] = [34.0, 211.0, 238.0];
pub(crate) const FATA_SUS: [f32; 3] = [245.0, 158.0, 11.0];
pub(crate) const FATA_JOS: [f32; 3] = [6.0, 182.0, 212.0];
pub(crate) const MUCHIE: [f32; 3] = [255.0, 248.0, 200.0];
pub(crate) const ALB: [f32; 3] = [255.0, 255.0, 255.0];
const ELECTRON_3: [f32; 3] = [235.0, 240.0, 255.0];

fn cl(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn amesteca(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

fn roteste(p: [f32; 3], ry: f32, rx: f32, rz: f32) -> [f32; 3] {
    let [x, y, z] = p;
    let (cy, sy) = (ry.cos(), ry.sin());
    let (x1, z1) = (x * cy - z * sy, x * sy + z * cy);
    let (cx, sx) = (rx.cos(), rx.sin());
    let (y2, z2) = (y * cx - z1 * sx, y * sx + z1 * cx);
    let (cz, sz) = (rz.cos(), rz.sin());
    [x1 * cz - y2 * sz, x1 * sz + y2 * cz, z2]
}

/// Zgomot determinist, acelasi ca in macheta: aceeasi miscare la fiecare
/// pornire, deci aceeasi captura.
fn hs(i: f32) -> f32 {
    let h = (i * 12.9898 + 0.31).sin() * 43_758.547;
    h - h.floor()
}

/// Pixeli RGBA cu alfa premultiplicat, in 0..1. Doua feluri de a pune
/// culoare: `peste` (acopera, ca o vopsea) si `aduna` (lumina peste lumina).
pub(crate) struct Panza {
    pub(crate) lat: usize,
    pub(crate) inalt: usize,
    pub(crate) p: Vec<[f32; 4]>,
    /// dreptunghiul in care se poate desena (x0, y0, x1, y1), daca e taiat
    pub(crate) taiere: Option<[i32; 4]>,
}

impl Panza {
    pub(crate) fn noua(lat: u32, inalt: u32) -> Self {
        let (lat, inalt) = (lat.max(1) as usize, inalt.max(1) as usize);
        Panza {
            lat,
            inalt,
            p: vec![[0.0; 4]; lat * inalt],
            taiere: None,
        }
    }

    pub(crate) fn pune(&mut self, x: i32, y: i32, c: [f32; 3], a: f32, aduna: bool) {
        if a <= 0.0 || x < 0 || y < 0 || x >= self.lat as i32 || y >= self.inalt as i32 {
            return;
        }
        if let Some([x0, y0, x1, y1]) = self.taiere {
            if x < x0 || y < y0 || x >= x1 || y >= y1 {
                return;
            }
        }
        let a = a.min(1.0);
        let px = &mut self.p[y as usize * self.lat + x as usize];
        let s = [c[0] / 255.0 * a, c[1] / 255.0 * a, c[2] / 255.0 * a, a];
        if aduna {
            for k in 0..4 {
                px[k] = (px[k] + s[k]).min(1.0);
            }
        } else {
            for k in 0..4 {
                px[k] = s[k] + px[k] * (1.0 - a);
            }
        }
    }

    /// O linie cu capete rotunde, netezita dupa distanta pana la segment.
    pub(crate) fn linie(
        &mut self,
        a: (f32, f32),
        b: (f32, f32),
        gros: f32,
        c: [f32; 3],
        alfa: f32,
        aduna: bool,
    ) {
        if alfa <= 0.0 {
            return;
        }
        // o linie mai subtire de un pixel se deseneaza de un pixel, mai stinsa
        let (g, alfa) = if gros < 1.0 {
            (1.0, alfa * gros)
        } else {
            (gros, alfa)
        };
        let r = g / 2.0;
        let x0 = (a.0.min(b.0) - r - 1.0).floor() as i32;
        let x1 = (a.0.max(b.0) + r + 1.0).ceil() as i32;
        let y0 = (a.1.min(b.1) - r - 1.0).floor() as i32;
        let y1 = (a.1.max(b.1) + r + 1.0).ceil() as i32;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = cl(((px - a.0) * dx + (py - a.1) * dy) / l2);
                let d = (px - (a.0 + dx * t)).hypot(py - (a.1 + dy * t));
                let acop = cl(r + 0.5 - d);
                if acop > 0.0 {
                    self.pune(x, y, c, alfa * acop, aduna);
                }
            }
        }
    }

    /// O linie frinta, trasa dintr-o bucata: unde segmentele se ating,
    /// acoperirea e cea mai mare dintre ele, nu suma lor (altfel, adunata,
    /// linia iese punctata la fiecare imbinare).
    pub(crate) fn polilinie(
        &mut self,
        puncte: &[(f32, f32)],
        gros: f32,
        c: [f32; 3],
        alfa: f32,
        aduna: bool,
    ) {
        if puncte.len() < 2 || alfa <= 0.0 {
            return;
        }
        let (g, alfa) = if gros < 1.0 {
            (1.0, alfa * gros)
        } else {
            (gros, alfa)
        };
        let r = g / 2.0;
        let x0 = (puncte.iter().map(|p| p.0).fold(f32::MAX, f32::min) - r - 1.0)
            .floor()
            .max(0.0) as i32;
        let x1 = ((puncte.iter().map(|p| p.0).fold(f32::MIN, f32::max) + r + 1.0).ceil() as i32)
            .min(self.lat as i32 - 1);
        let y0 = (puncte.iter().map(|p| p.1).fold(f32::MAX, f32::min) - r - 1.0)
            .floor()
            .max(0.0) as i32;
        let y1 = ((puncte.iter().map(|p| p.1).fold(f32::MIN, f32::max) + r + 1.0).ceil() as i32)
            .min(self.inalt as i32 - 1);
        if x1 < x0 || y1 < y0 {
            return;
        }
        let w = (x1 - x0 + 1) as usize;
        let mut acop = vec![0f32; w * (y1 - y0 + 1) as usize];
        for s in puncte.windows(2) {
            let (a, b) = (s[0], s[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = (dx * dx + dy * dy).max(1e-6);
            let sx0 = ((a.0.min(b.0) - r - 1.0).floor() as i32).max(x0);
            let sx1 = ((a.0.max(b.0) + r + 1.0).ceil() as i32).min(x1);
            let sy0 = ((a.1.min(b.1) - r - 1.0).floor() as i32).max(y0);
            let sy1 = ((a.1.max(b.1) + r + 1.0).ceil() as i32).min(y1);
            for y in sy0..=sy1 {
                for x in sx0..=sx1 {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let t = cl(((px - a.0) * dx + (py - a.1) * dy) / l2);
                    let d = (px - (a.0 + dx * t)).hypot(py - (a.1 + dy * t));
                    let k = (y - y0) as usize * w + (x - x0) as usize;
                    acop[k] = acop[k].max(cl(r + 0.5 - d));
                }
            }
        }
        for (k, a) in acop.iter().enumerate() {
            if *a > 0.0 {
                self.pune(x0 + (k % w) as i32, y0 + (k / w) as i32, c, alfa * a, aduna);
            }
        }
    }

    /// Un triunghi plin, netezit pe margini.
    pub(crate) fn triunghi(&mut self, v: [(f32, f32); 3], c: [f32; 3], alfa: f32) {
        let arie = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[1].1 - v[0].1) * (v[2].0 - v[0].0);
        if arie.abs() < 1e-4 {
            return;
        }
        let semn = arie.signum();
        let x0 = v.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor() as i32 - 1;
        let x1 = v.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil() as i32 + 1;
        let y0 = v.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor() as i32 - 1;
        let y1 = v.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil() as i32 + 1;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut d_min = f32::MAX;
                for i in 0..3 {
                    let (a, b) = (v[i], v[(i + 1) % 3]);
                    let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                    let l = ex.hypot(ey).max(1e-6);
                    // distanta cu semn: pozitiva in interior
                    let d = semn * (ex * (py - a.1) - ey * (px - a.0)) / l;
                    d_min = d_min.min(d);
                }
                let acop = cl(d_min + 0.5);
                if acop > 0.0 {
                    self.pune(x, y, c, alfa * acop, false);
                }
            }
        }
    }

    /// Un disc de lumina care se stinge spre margine: opririle sunt
    /// (pozitie 0..1, culoare, alfa), ca un gradient radial.
    pub(crate) fn halou(&mut self, cx: f32, cy: f32, r: f32, opriri: &[(f32, [f32; 3], f32)]) {
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (x, y) = (cx.floor() as i32 + dx, cy.floor() as i32 + dy);
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) / r;
                if d >= 1.0 {
                    continue;
                }
                let mut k = 1;
                while k < opriri.len() - 1 && opriri[k].0 < d {
                    k += 1;
                }
                let (p0, c0, a0) = opriri[k - 1];
                let (p1, c1, a1) = opriri[k];
                let t = cl((d - p0) / (p1 - p0).max(1e-6));
                self.pune(x, y, amesteca(c0, c1, t), lerp(a0, a1, t), true);
            }
        }
    }

    pub(crate) fn disc(&mut self, cx: f32, cy: f32, r: f32, c: [f32; 3], alfa: f32, aduna: bool) {
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (x, y) = (cx.floor() as i32 + dx, cy.floor() as i32 + dy);
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let acop = cl(r + 0.5 - d);
                if acop > 0.0 {
                    self.pune(x, y, c, alfa * acop, aduna);
                }
            }
        }
    }

    /// Un poligon convex plin, netezit pe margini (fagurii globului din
    /// intro). Varfurile pot fi in orice sens.
    pub(crate) fn poligon(&mut self, v: &[(f32, f32)], c: [f32; 3], alfa: f32, aduna: bool) {
        if v.len() < 3 || alfa <= 0.0 {
            return;
        }
        let mut arie = 0.0;
        for i in 0..v.len() {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            arie += a.0 * b.1 - b.0 * a.1;
        }
        if arie.abs() < 1e-4 {
            return;
        }
        let semn = arie.signum();
        // muchiile ca (punct, directie unitara), o data
        let muchii: Vec<(f32, f32, f32, f32)> = (0..v.len())
            .filter_map(|i| {
                let (a, b) = (v[i], v[(i + 1) % v.len()]);
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let l = ex.hypot(ey);
                (l > 1e-6).then_some((a.0, a.1, ex / l, ey / l))
            })
            .collect();
        let x0 = (v.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor() as i32 - 1).max(0);
        let x1 = (v.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil() as i32 + 1)
            .min(self.lat as i32 - 1);
        let y0 = (v.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor() as i32 - 1).max(0);
        let y1 = (v.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil() as i32 + 1)
            .min(self.inalt as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut d_min = f32::MAX;
                for &(ax, ay, ux, uy) in &muchii {
                    d_min = d_min.min(semn * (ux * (py - ay) - uy * (px - ax)));
                }
                let acop = cl(d_min + 0.5);
                if acop > 0.0 {
                    self.pune(x, y, c, alfa * acop, aduna);
                }
            }
        }
    }

    /// Un dreptunghi plin, cu marginile netezite (subpixeli).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dreptunghi(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        c: [f32; 3],
        alfa: f32,
        aduna: bool,
    ) {
        if alfa <= 0.0 || x1 <= x0 || y1 <= y0 {
            return;
        }
        let ix0 = (x0.floor() as i32).max(0);
        let ix1 = (x1.ceil() as i32).min(self.lat as i32);
        let iy0 = (y0.floor() as i32).max(0);
        let iy1 = (y1.ceil() as i32).min(self.inalt as i32);
        for y in iy0..iy1 {
            let fy = cl((y as f32 + 1.0).min(y1) - (y as f32).max(y0));
            for x in ix0..ix1 {
                let fx = cl((x as f32 + 1.0).min(x1) - (x as f32).max(x0));
                self.pune(x, y, c, alfa * fx * fy, aduna);
            }
        }
    }

    /// Imaginea Slint a unei panze opace (fundalul intro-ului): fara
    /// impartirea la alfa, deci mai ieftina pe un ecran intreg.
    pub(crate) fn imagine_opaca(&self) -> Image {
        let mut buf =
            SharedPixelBuffer::<slint::Rgb8Pixel>::new(self.lat as u32, self.inalt as u32);
        // pe un ecran intreg sunt milioane de pixeli: pe mai multe fire
        let fire = std::thread::available_parallelism().map_or(4, |n| n.get());
        let bucata = (self.lat * self.inalt.div_ceil(fire)).max(1);
        std::thread::scope(|sc| {
            for (d, s) in buf
                .make_mut_slice()
                .chunks_mut(bucata)
                .zip(self.p.chunks(bucata))
            {
                sc.spawn(move || {
                    for (d, s) in d.iter_mut().zip(s) {
                        *d = slint::Rgb8Pixel {
                            r: (s[0] * 255.0).clamp(0.0, 255.0) as u8,
                            g: (s[1] * 255.0).clamp(0.0, 255.0) as u8,
                            b: (s[2] * 255.0).clamp(0.0, 255.0) as u8,
                        };
                    }
                });
            }
        });
        Image::from_rgb8(buf)
    }

    /// Imaginea Slint: din premultiplicat in culoare dreapta.
    pub(crate) fn imagine(&self) -> Image {
        let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(self.lat as u32, self.inalt as u32);
        for (d, s) in buf.make_mut_slice().iter_mut().zip(&self.p) {
            let a = s[3];
            let f = if a > 0.0 { 255.0 / a } else { 0.0 };
            *d = Rgba8Pixel {
                r: (s[0] * f).clamp(0.0, 255.0) as u8,
                g: (s[1] * f).clamp(0.0, 255.0) as u8,
                b: (s[2] * f).clamp(0.0, 255.0) as u8,
                a: (a * 255.0).clamp(0.0, 255.0) as u8,
            };
        }
        Image::from_rgba8(buf)
    }
}

// ---- Miscarea vie a nucleului: rafale de rotire, rasturnari peste cap,
// acalmii in care aproape se opreste; electronii accelereaza cand nucleul e
// agitat. Integrata o data, cu pas fix (ca in macheta), apoi doar citita:
// acelasi `t` da aceeasi poza.

const PAS: f32 = 1.0 / 60.0;
const DURATA: f32 = 600.0;

struct Miscare {
    ay: Vec<f32>,
    ax: Vec<f32>,
    az: Vec<f32>,
    el: [Vec<f32>; 3],
}

fn miscare() -> &'static Miscare {
    static M: OnceLock<Miscare> = OnceLock::new();
    M.get_or_init(|| {
        #[derive(Clone, Copy, PartialEq)]
        enum Tip {
            Rotire,
            Rasturnare,
            Acalmie,
            RotireRasturnare,
        }
        let tipuri = [
            Tip::Rotire,
            Tip::Rasturnare,
            Tip::Acalmie,
            Tip::RotireRasturnare,
            Tip::Rotire,
            Tip::Acalmie,
            Tip::Rasturnare,
        ];
        let mut ev: Vec<(f32, Tip, f32)> = Vec::new();
        let (mut t, mut k) = (1.2f32, 0usize);
        while t < DURATA {
            let tip = tipuri[k % tipuri.len()];
            ev.push((t, tip, hs(k as f32 + 0.37)));
            t += if tip == Tip::Acalmie {
                1.5
            } else {
                0.95 + hs(k as f32 + 0.71) * 0.8
            } * 1.6;
            k += 1;
        }
        let g = |t: f32, c: f32, w: f32| (-((t - c) / w).powi(2)).exp();
        let sp = std::f32::consts::PI.sqrt();
        let ve = [6.2f32, -7.4, 8.1];
        let n = (DURATA / PAS) as usize + 1;
        let mut m = Miscare {
            ay: Vec::with_capacity(n),
            ax: Vec::with_capacity(n),
            az: Vec::with_capacity(n),
            el: [
                Vec::with_capacity(n),
                Vec::with_capacity(n),
                Vec::with_capacity(n),
            ],
        };
        let (mut y, mut x, mut z, mut e) = (0f32, 0f32, 0f32, [0f32; 3]);
        let mut j0 = 0;
        for i in 0..n {
            let t = i as f32 * PAS;
            let (mut baza, mut wy, mut wx, mut wz) = (1.1f32, 0f32, 0f32, 0.5 * (t * 0.9).cos());
            while j0 < ev.len() && ev[j0].0 < t - 1.2 {
                j0 += 1;
            }
            for &(tv, tip, h) in ev[j0..].iter().take_while(|v| v.0 < t + 1.2) {
                match tip {
                    Tip::Rotire => {
                        let w = 0.2 + 0.1 * h;
                        let imp = std::f32::consts::TAU * (1.0 + if h > 0.5 { 1.0 } else { 0.0 });
                        wy += imp / (w * sp) * g(t, tv, w) * if h > 0.3 { 1.0 } else { -1.0 };
                    }
                    Tip::Rasturnare => {
                        let w = 0.26;
                        wx += std::f32::consts::PI / (w * sp) * g(t, tv, w);
                        wz += 1.2 * g(t, tv, 0.3);
                    }
                    Tip::RotireRasturnare => {
                        let w = 0.3;
                        wx += std::f32::consts::PI / (w * sp) * g(t, tv, w);
                        wy += std::f32::consts::TAU / (w * sp) * g(t, tv + 0.08, w);
                    }
                    Tip::Acalmie => baza *= 1.0 - 0.92 * g(t, tv + 0.6, 0.55),
                }
            }
            wy += baza;
            let agitatie = wy.abs() + wx.abs();
            m.ay.push(y);
            m.ax.push(x);
            m.az.push(z);
            for (k, el) in m.el.iter_mut().enumerate() {
                el.push(e[k]);
            }
            y += wy * PAS;
            x += wx * PAS;
            z += wz * PAS * 0.3;
            for k in 0..3 {
                e[k] += ve[k] * (0.75 + 0.09 * agitatie) * 0.8 * PAS;
            }
        }
        m
    })
}

/// Poza nucleului la un moment: unghiurile cristalului si ale electronilor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poza {
    /// timpul miscarii, in secunde; orbitele precesioneaza dupa el
    pub t: f32,
    ay: f32,
    ax: f32,
    az: f32,
    el: [f32; 3],
}

impl Poza {
    /// Poza miscarii vii la secunda `t` (se reia dupa 10 minute).
    pub fn la(t: f32) -> Poza {
        let m = miscare();
        let i = ((t.rem_euclid(DURATA) / PAS).round() as usize).min(m.ay.len() - 1);
        Poza {
            t,
            ay: m.ay[i],
            ax: m.ax[i],
            az: m.az[i],
            el: [m.el[0][i], m.el[1][i], m.el[2][i]],
        }
    }
}

/// Poza in repaus: nucleul din bara cat nu e mouse-ul pe el.
pub const T_REPAUS: f32 = 2.3;

pub(crate) const OV: [[f32; 3]; 6] = [
    [0.0, -1.25, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [-1.0, 0.0, 0.0],
    [0.0, 0.0, -1.0],
    [0.0, 1.25, 0.0],
];
pub(crate) const OE: [[usize; 2]; 12] = [
    [0, 1],
    [0, 2],
    [0, 3],
    [0, 4],
    [1, 2],
    [2, 3],
    [3, 4],
    [4, 1],
    [5, 1],
    [5, 2],
    [5, 3],
    [5, 4],
];
/// fetele: trei varfuri si daca e in jumatatea de sus (Before)
pub(crate) const OF: [([usize; 3], bool); 8] = [
    ([0, 2, 1], true),
    ([0, 3, 2], true),
    ([0, 4, 3], true),
    ([0, 1, 4], true),
    ([5, 1, 2], false),
    ([5, 2, 3], false),
    ([5, 3, 4], false),
    ([5, 4, 1], false),
];

/// O culoare stinsa: partea care nu e conectata isi pierde culoarea, nu
/// forma (ca la sfera veche din bara: nucleul e si indicatorul conexiunii).
fn stinge(c: [f32; 3], aprinsa: bool) -> [f32; 3] {
    if aprinsa {
        return c;
    }
    let gri = (c[0] + c[1] + c[2]) / 3.0 * 0.62;
    amesteca(c, [gri; 3], 0.82)
}

/// Nucleul: cristalul octaedric (sus chihlimbar = Before, jos turcoaz =
/// After) cu cei trei electroni pe orbite inclinate, intr-o imagine patrata
/// de `latura` pixeli. In imagine, cristalul are raza `latura * 8.3 / 38`:
/// proportia din bara (nucleul de 8,3 px pe dala de 38 px).
///
/// `before` / `after` sting jumatatea neconectata. Imaginea e transparenta in
/// afara desenului; se pune pe dala bleumarin.
///
/// Un nucleu de 114 px tine ~0,5 ms (`--example captura_marca`).
pub fn nucleu(latura: u32, poza: Poza, before: bool, after: bool) -> Image {
    let l = latura.max(8);
    let mut p = Panza::noua(l, l);
    let u = l as f32 / 38.0;
    nucleu_pe(
        &mut p,
        l as f32 / 2.0,
        l as f32 / 2.0,
        u,
        poza,
        before,
        after,
    );
    p.imagine()
}

/// Nucleul pe o panza data, cu centrul in `(cx, cy)`; `u` e cati pixeli are
/// un pixel logic al barii (8,3 px raza cristalului). Il folosesc `nucleu`
/// si iesirea logo-ului in bara, la finalul intro-ului.
pub(crate) fn nucleu_pe(
    p: &mut Panza,
    cx: f32,
    cy: f32,
    u: f32,
    poza: Poza,
    before: bool,
    after: bool,
) {
    let rc = 8.3 * u;
    let e_r = 1.8f32;
    // grosimile din macheta sunt in pixeli logici, la nucleul de 8,3 px
    let s = 8.3f32 / 68.0;
    let pr = |q: [f32; 3]| {
        let k = 1.0 / (1.0 - q[2] * 0.121_212);
        (cx + q[0] * rc * k, cy + q[1] * rc * k, q[2])
    };
    let (nry, nrx, nrz) = (-poza.ay, 0.3 + poza.ax, poza.az);
    let t = poza.t;
    let orbe = [
        (1.15f32, 0.3f32, stinge(CHIHLIMBAR, before)),
        (-0.95, 1.25, stinge(TURCOAZ, after)),
        (0.25, -1.05, ELECTRON_3),
    ];
    let e_poz = |k: usize, th: f32| {
        let (a, b, _) = orbe[k];
        roteste(
            [th.cos() * e_r, 0.0, th.sin() * e_r],
            t * 0.35 * (k as f32 - 1.0),
            a + 0.25 * (t * 0.4 + k as f32).sin(),
            b,
        )
    };
    let electroni = |p: &mut Panza, spate: bool| {
        for (k, &(_, _, col)) in orbe.iter().enumerate() {
            let g = (0.9 * s * 2.0).max(0.6) * u;
            // orbita, in bucatile ei din fata (sau din spate)
            let mut bucata: Vec<(f32, f32)> = Vec::new();
            for i in 0..=60 {
                let q = e_poz(k, i as f32 / 60.0 * std::f32::consts::TAU);
                if (q[2] < 0.0) == spate {
                    let a = pr(q);
                    bucata.push((a.0, a.1));
                } else {
                    p.polilinie(&bucata, g, col, if spate { 0.12 } else { 0.3 }, true);
                    bucata.clear();
                }
            }
            p.polilinie(&bucata, g, col, if spate { 0.12 } else { 0.3 }, true);
            let th = poza.el[k];
            let sg = [6.2f32, -7.4, 8.1][k].signum();
            let cap = e_poz(k, th);
            if (cap[2] < 0.0) != spate {
                continue;
            }
            let ca = if spate { 0.5 } else { 1.0 };
            for j in 1..22 {
                let f = 1.0 - j as f32 / 22.0;
                let a = pr(e_poz(k, th - sg * (j - 1) as f32 * 0.07));
                let b = pr(e_poz(k, th - sg * j as f32 * 0.07));
                let g = ((3.4 * f + 0.5) * s * 1.6).max(0.5) * u;
                p.linie(
                    (a.0, a.1),
                    (b.0, b.1),
                    g,
                    amesteca(col, ALB, 0.3 * f),
                    f * 0.95 * ca,
                    true,
                );
            }
            let h = pr(cap);
            let rr = ((12.0 + 3.0 * cap[2]) * s * 1.5).max(2.5) * u;
            p.halou(
                h.0,
                h.1,
                rr,
                &[
                    (0.0, ALB, 0.95 * ca),
                    (0.25, col, 0.8 * ca),
                    (1.0, col, 0.0),
                ],
            );
        }
    };
    electroni(p, true);
    p.halou(
        cx,
        cy,
        rc * 1.7,
        &[(0.0, CHIHLIMBAR, 0.25), (1.0, CHIHLIMBAR, 0.0)],
    );
    let vv: Vec<(f32, f32, f32)> = OV.iter().map(|v| pr(roteste(*v, nry, nrx, nrz))).collect();
    let lumina = [-0.45f32, -0.55, 0.7];
    let ln = (lumina[0] * lumina[0] + lumina[1] * lumina[1] + lumina[2] * lumina[2]).sqrt();
    let mut fete: Vec<(f32, f32, usize)> = OF
        .iter()
        .enumerate()
        .map(|(i, (f, _))| {
            let z = (vv[f[0]].2 + vv[f[1]].2 + vv[f[2]].2) / 3.0;
            let n = [0, 1, 2].map(|c| OV[f[0]][c] + OV[f[1]][c] + OV[f[2]][c]);
            let nr = roteste(n, nry, nrx, nrz);
            let nn = (nr[0] * nr[0] + nr[1] * nr[1] + nr[2] * nr[2])
                .sqrt()
                .max(1e-6);
            let ndl = (nr[0] * lumina[0] + nr[1] * lumina[1] + nr[2] * lumina[2]) / nn / ln;
            (z, ndl, i)
        })
        .collect();
    fete.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (z, ndl, i) in fete {
        let (f, sus) = OF[i];
        let fata = z >= 0.0;
        let baza = if sus {
            stinge(FATA_SUS, before)
        } else {
            stinge(FATA_JOS, after)
        };
        let umbra = if fata {
            lerp(0.66, 1.3, cl((ndl + 0.4) / 1.4))
        } else {
            lerp(0.3, 0.55, z + 1.0)
        };
        let c = baza.map(|v| (v * umbra).min(255.0));
        let v = f.map(|k| (vv[k].0, vv[k].1));
        p.triunghi(v, c, if fata { 0.95 } else { 0.6 });
    }
    for [a, b] in OE {
        let (pa, pb) = (vv[a], vv[b]);
        let fata = (pa.2 + pb.2) / 2.0 >= 0.0;
        p.linie(
            (pa.0, pa.1),
            (pb.0, pb.1),
            (4.5 * s * 1.4).max(1.2) * u,
            MUCHIE,
            0.3,
            false,
        );
        let g = ((if fata { 1.7 } else { 1.0 }) * s * 1.6).max(0.6) * u;
        p.linie(
            (pa.0, pa.1),
            (pb.0, pb.1),
            g,
            MUCHIE,
            if fata { 0.95 } else { 0.4 },
            false,
        );
    }
    electroni(p, false);
}

/// Icosfera: icosaedrul subdivizat de `n` ori, cu varfurile pe sfera, si
/// muchiile ei (fiecare o data).
/// Varfurile si muchiile unei icosfere.
type Plasa = (Vec<[f32; 3]>, Vec<[usize; 2]>);

fn icosfera(n: usize) -> Plasa {
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let mut v: Vec<[f32; 3]> = [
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
    .map(|p| {
        let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        [p[0] / l, p[1] / l, p[2] / l]
    })
    .collect();
    let mut f: Vec<[usize; 3]> = vec![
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
    for _ in 0..n {
        let mut mijloace = std::collections::HashMap::new();
        let mut mij = |a: usize, b: usize, v: &mut Vec<[f32; 3]>| {
            *mijloace.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let m = [0, 1, 2].map(|i| (v[a][i] + v[b][i]) / 2.0);
                let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt();
                v.push([m[0] / l, m[1] / l, m[2] / l]);
                v.len() - 1
            })
        };
        let mut nou = Vec::with_capacity(f.len() * 4);
        for [a, b, c] in f {
            let ab = mij(a, b, &mut v);
            let bc = mij(b, c, &mut v);
            let ca = mij(c, a, &mut v);
            nou.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        f = nou;
    }
    let mut muchii = Vec::new();
    let mut vazute = std::collections::HashSet::new();
    for [a, b, c] in &f {
        for (p, q) in [(*a, *b), (*b, *c), (*c, *a)] {
            if vazute.insert((p.min(q), p.max(q))) {
                muchii.push([p, q]);
            }
        }
    }
    (v, muchii)
}

fn icosfera_mica() -> &'static Plasa {
    static I: OnceLock<Plasa> = OnceLock::new();
    I.get_or_init(|| icosfera(1))
}

fn icosfera_fina() -> &'static Plasa {
    static I: OnceLock<Plasa> = OnceLock::new();
    I.get_or_init(|| icosfera(2))
}

/// Icosfera fina, pentru sfera noua din intro (acolo e mereu mare).
pub(crate) fn icosfera_pentru_intro() -> &'static Plasa {
    icosfera_fina()
}

/// Sfera noua: punctul dintre `g` si `Motion`. Icosfera cu muchiile in
/// gradient de la chihlimbar (sus) la turcoaz (jos) si un singur inel, intr-o
/// imagine patrata de `latura` pixeli; sfera are raza `latura / 3.4` (loc
/// pentru inel si halou). `rotire` intoarce sfera in jurul axei ei (0 in
/// repaus). Mica (sub 18 px raza) are o subdiviziune mai putin: altfel
/// muchiile se fac pasla.
pub fn sfera_noua(latura: u32, rotire: f32) -> Image {
    let l = latura.max(8);
    let mut p = Panza::noua(l, l);
    sfera_noua_pe(
        &mut p,
        l as f32 / 2.0,
        l as f32 / 2.0,
        l as f32 / 26.0,
        rotire,
    );
    p.imagine()
}

/// Sfera noua pe o panza data, cu centrul in `(x, y)`; `u` e cati pixeli
/// are un pixel logic al barii (imaginea din bara are 26 px).
pub(crate) fn sfera_noua_pe(p: &mut Panza, x: f32, y: f32, u: f32, rotire: f32) {
    let r = 26.0 * u / 3.4;
    let (v, muchii) = if r / u < 18.0 {
        icosfera_mica()
    } else {
        icosfera_fina()
    };
    let (ry, rx) = (0.6 + rotire, 0.32f32);
    let pr: Vec<(f32, f32, f32)> = v
        .iter()
        .map(|q| {
            let q = roteste(*q, ry, rx, -0.25);
            let k = 1.0 / (1.0 - q[2] * 0.18);
            (x + q[0] * r * k, y + q[1] * r * k, q[2])
        })
        .collect();
    let cul = |yy: f32| amesteca(CHIHLIMBAR, TURCOAZ, cl((yy - y + r) / (2.0 * r)));
    p.halou(
        x - r * 0.15,
        y - r * 0.17,
        r * 1.7,
        &[
            (0.0, [255.0, 250.0, 235.0], 0.2),
            (0.5, amesteca(CHIHLIMBAR, TURCOAZ, 0.5), 0.1),
            (1.0, CHIHLIMBAR, 0.0),
        ],
    );
    let lw = (r / u / 13.0).max(0.55) * u;
    for [a, b] in muchii {
        let (pa, pb) = (pr[*a], pr[*b]);
        let z = (pa.2 + pb.2) / 2.0;
        let fata = z > 0.0;
        let c = amesteca(cul((pa.1 + pb.1) / 2.0), ALB, if fata { 0.08 } else { 0.0 });
        let alfa = if fata { 0.45 + 0.55 * z } else { 0.14 };
        p.linie(
            (pa.0, pa.1),
            (pb.0, pb.1),
            if fata { lw } else { lw * 0.6 },
            c,
            alfa,
            true,
        );
    }
    for q in &pr {
        if q.2 < 0.35 {
            continue;
        }
        p.disc(
            q.0,
            q.1,
            (r / u / 11.0).max(0.7) * u,
            amesteca(cul(q.1), ALB, 0.5),
            0.85 * (q.2 - 0.35),
            true,
        );
    }
    let n = 72;
    let ia = 0.8 + rotire * 0.5;
    for i in 0..n {
        let a1 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a2 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let p1 = roteste([a1.cos() * 1.22, 0.0, a1.sin() * 1.22], ia, 0.3, -0.3);
        let p2 = roteste([a2.cos() * 1.22, 0.0, a2.sin() * 1.22], ia, 0.3, -0.3);
        let fata = (p1[2] + p2[2]) / 2.0 > 0.0;
        p.linie(
            (x + p1[0] * r, y + p1[1] * r),
            (x + p2[0] * r, y + p2[1] * r),
            if fata { 1.5 * lw } else { 0.8 * lw },
            amesteca(CHIHLIMBAR, TURCOAZ, i as f32 / n as f32),
            if fata { 0.95 } else { 0.3 },
            true,
        );
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn octeti(i: &Image) -> Vec<u8> {
        i.to_rgba8().unwrap().as_bytes().to_vec()
    }

    fn acoperire(i: &Image) -> usize {
        octeti(i).chunks(4).filter(|p| p[3] > 40).count()
    }

    #[test]
    fn nucleul_are_marimea_ceruta_si_e_desenat_in_mijloc() {
        let i = nucleu(76, Poza::la(T_REPAUS), true, true);
        assert_eq!((i.size().width, i.size().height), (76, 76));
        let o = octeti(&i);
        // mijlocul e cristalul, deci opac; coltul e gol
        let mijloc = (38 * 76 + 38) * 4;
        assert!(o[mijloc + 3] > 200, "mijlocul nu e desenat");
        assert_eq!(o[3], 0, "coltul nu e transparent");
        assert!(acoperire(&i) > 76 * 76 / 10);
    }

    #[test]
    fn aceeasi_poza_da_aceeasi_imagine() {
        // altfel capturile nu se pot compara cu macheta
        let a = nucleu(60, Poza::la(4.1), true, true);
        let b = nucleu(60, Poza::la(4.1), true, true);
        assert_eq!(octeti(&a), octeti(&b));
        assert_eq!(octeti(&sfera_noua(52, 0.0)), octeti(&sfera_noua(52, 0.0)));
    }

    #[test]
    fn nucleul_se_misca_in_timp() {
        let a = Poza::la(3.0);
        let b = Poza::la(3.5);
        assert_ne!(a, b);
        assert_ne!(
            octeti(&nucleu(60, a, true, true)),
            octeti(&nucleu(60, b, true, true))
        );
        // se reia dupa durata miscarii, fara sa iasa din tabel
        let _ = Poza::la(DURATA * 3.0 + 0.5);
        let _ = Poza::la(-1.0);
    }

    #[test]
    fn partea_neconectata_isi_pierde_culoarea() {
        let saturatie = |i: &Image| {
            octeti(i)
                .chunks(4)
                .filter(|p| p[3] > 200)
                .map(|p| {
                    let (mx, mn) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                    (mx - mn) as u64
                })
                .sum::<u64>()
        };
        let p = Poza::la(T_REPAUS);
        let ambele = saturatie(&nucleu(76, p, true, true));
        let fara_after = saturatie(&nucleu(76, p, true, false));
        let niciuna = saturatie(&nucleu(76, p, false, false));
        assert!(fara_after < ambele, "{fara_after} >= {ambele}");
        assert!(niciuna < fara_after, "{niciuna} >= {fara_after}");
    }

    #[test]
    fn sfera_noua_e_rotunda_cu_inel_si_mai_fina_cand_e_mare() {
        let i = sfera_noua(52, 0.0);
        assert_eq!((i.size().width, i.size().height), (52, 52));
        assert!(acoperire(&i) > 52 * 52 / 8);
        let (mica, _) = icosfera_mica();
        let (fina, m_fina) = icosfera_fina();
        assert_eq!(mica.len(), 42);
        assert_eq!(fina.len(), 162);
        assert_eq!(m_fina.len(), 480);
    }
}
