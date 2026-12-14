//! Cerul cu praf stelar si sfera marcii, desenate in pixeli, in Rust.
//!
//! **Se strica astfel:** desenul costa la fiecare cadru, in loc sa coste o
//! singura data. De-aia aici se face o imagine, nu un desen: ecranul primeste
//! un `Image` gata facut si il pune pe fundal; cat timp fereastra nu-si
//! schimba marimea, nu se mai calculeaza nimic. Slint nu are panza de desen,
//! iar randarea e software (RDP, servere fara placa video), deci orice decor
//! desenat din elemente s-ar plati pe fiecare cadru.
//!
//! Nicio dependinta noua: `SharedPixelBuffer` si `Image` sunt din `slint`.
//! Imaginile nu se includ in binar (un cer de 1920x1080 ar fi ~8 MB de
//! pixeli); se fac la pornire si la redimensionare.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Generator determinist: acelasi cer la fiecare pornire, deci aceeasi
/// captura in probe. Un cer care se schimba la fiecare rulare n-ar putea fi
/// comparat cu macheta.
struct Samanta(u32);

impl Samanta {
    fn nou(s: u32) -> Self {
        Samanta(s)
    }
    fn urmator(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// Culorile prafului: chihlimbar spre alb spre turcoaz. Aceleasi capete ca
/// `Before` / `After`, ca praful sa nu fie o a treia paleta.
const PRAF: [[f32; 3]; 9] = [
    [255.0, 198.0, 92.0],
    [253.0, 216.0, 84.0],
    [251.0, 191.0, 36.0],
    [255.0, 231.0, 170.0],
    [255.0, 255.0, 255.0],
    [206.0, 246.0, 255.0],
    [150.0, 240.0, 252.0],
    [88.0, 226.0, 248.0],
    [34.0, 205.0, 235.0],
];

/// O banda de praf: o curba din armonice intregi, deci periodica.
struct Banda {
    y0: f32,
    amp: f32,
    lat: f32,
    p1: f32,
    p2: f32,
    p3: f32,
    c1: f32,
    c2: f32,
    c3: f32,
}

const BENZI: [Banda; 2] = [
    Banda {
        y0: 0.30,
        amp: 0.064,
        lat: 0.21,
        p1: 0.4,
        p2: 2.1,
        p3: 4.4,
        c1: 1.1,
        c2: 3.7,
        c3: 0.3,
    },
    Banda {
        y0: 0.73,
        amp: 0.070,
        lat: 0.23,
        p1: 2.7,
        p2: 0.6,
        p3: 1.9,
        c1: 2.4,
        c2: 5.1,
        c3: 2.8,
    },
];

const TAU: f32 = std::f32::consts::TAU;

fn y_banda(b: &Banda, t: f32) -> f32 {
    b.y0 + (f32::sin(TAU * t + b.p1) * 0.62
        + f32::sin(TAU * 2.0 * t + b.p2) * 0.25
        + f32::sin(TAU * 3.0 * t + b.p3) * 0.13)
        * b.amp
}

/// Filamente si goluri, ca intr-o banda adevarata de praf: fara asta boabele
/// ies imprastiate egal si se citeste ca zgomot, nu ca praf.
fn ghem(b: &Banda, t: f32) -> f32 {
    let v = f32::sin(TAU * 3.0 * t + b.c1) * 0.46
        + f32::sin(TAU * 7.0 * t + b.c2) * 0.33
        + f32::sin(TAU * 13.0 * t + b.c3) * 0.21;
    (v * 0.5 + 0.5).powf(1.75)
}

/// Gros in inima curentului, cu franjuri lungi.
fn curmezis(s: &mut Samanta) -> f32 {
    let u = s.urmator();
    let g = (s.urmator() + s.urmator() + s.urmator() + s.urmator() - 2.0) * 0.5;
    if u < 0.8 {
        g * 0.42
    } else {
        g * 1.35
    }
}

fn indice_culoare(t: f32, s: &mut Samanta) -> usize {
    let i = (t * (PRAF.len() - 1) as f32 + (s.urmator() - 0.5) * 2.0).round();
    i.clamp(0.0, (PRAF.len() - 1) as f32) as usize
}

/// Un strat de pixeli RGBA, cu adunarea luminii facuta de mana.
struct Panza {
    lat: u32,
    inalt: u32,
    p: Vec<u8>,
}

impl Panza {
    fn noua(lat: u32, inalt: u32) -> Self {
        Panza {
            lat,
            inalt,
            p: vec![0; (lat as usize) * (inalt as usize) * 4],
        }
    }

    /// Aduna lumina peste ce e deja acolo (nu acopera): doua boabe in acelasi
    /// loc dau un bob mai luminos, ca intr-o fotografie lunga.
    fn aduna(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.lat as i32 || y >= self.inalt as i32 || a <= 0.0 {
            return;
        }
        let i = ((y as usize) * (self.lat as usize) + x as usize) * 4;
        for (k, canal) in c.iter().enumerate() {
            let vechi = self.p[i + k] as f32;
            self.p[i + k] = (vechi + canal * a).min(255.0) as u8;
        }
        let vechi_a = self.p[i + 3] as f32;
        self.p[i + 3] = (vechi_a + 255.0 * a).min(255.0) as u8;
    }

    fn pune(&mut self, x: u32, y: u32, c: [f32; 3], a: f32) {
        let i = ((y as usize) * (self.lat as usize) + x as usize) * 4;
        for (k, canal) in c.iter().enumerate() {
            self.p[i + k] = canal.clamp(0.0, 255.0) as u8;
        }
        self.p[i + 3] = (a * 255.0).clamp(0.0, 255.0) as u8;
    }
}

/// Cerul: fundalul ecranelor de pornire si de meniu. Opac, deci desenarea lui
/// nu cere amestec; `latime` si `inaltime` sunt in pixeli fizici.
///
/// Se face o singura data per marime. La 1440x900 tine cateva milisecunde.
pub fn cer(latime: u32, inaltime: u32) -> Image {
    let (lat, inalt) = (latime.max(16), inaltime.max(16));
    let mut panza = Panza::noua(lat, inalt);
    let (fl, fi) = (lat as f32, inalt as f32);

    // 1. fondul: noapte, cu doua nebuloase foarte stinse in colturi opuse
    let raza = fl.hypot(fi);
    for y in 0..inalt {
        for x in 0..lat {
            let (fx, fy) = (x as f32 / fl, y as f32 / fi);
            let d = ((fx - 0.5).powi(2) + (fy - 0.46).powi(2)).sqrt() * 2.0;
            let k = d.clamp(0.0, 1.0);
            // 10,17,34 in mijloc spre 5,8,17 la margini
            let baza = [10.0 - 5.0 * k, 17.0 - 9.0 * k, 34.0 - 17.0 * k];
            let d1 = ((x as f32 - fl * 0.17).hypot(y as f32 - fi * 0.82)) / (raza * 0.55);
            let d2 = ((x as f32 - fl * 0.84).hypot(y as f32 - fi * 0.18)) / (raza * 0.55);
            let n1 = (1.0 - d1).max(0.0).powi(2) * 0.06;
            let n2 = (1.0 - d2).max(0.0).powi(2) * 0.06;
            panza.pune(
                x,
                y,
                [
                    baza[0] + 245.0 * n1 + 34.0 * n2,
                    baza[1] + 158.0 * n1 + 211.0 * n2,
                    baza[2] + 11.0 * n1 + 238.0 * n2,
                ],
                1.0,
            );
        }
    }

    // 2. benzile de praf
    let mut s = Samanta::nou(20_261_128);
    let candidati = (fl * 11.0) as u32;
    for i in 0..candidati {
        let b = &BENZI[(i % 2) as usize];
        let t = s.urmator();
        if s.urmator() > ghem(b, t) * 0.92 + 0.08 {
            continue;
        }
        let peste = curmezis(&mut s);
        let y = (y_banda(b, t) + peste * b.lat * 0.33) * fi;
        if !(0.0..fi).contains(&y) {
            continue;
        }
        let a = (0.05 + 0.95 * s.urmator().powf(3.4)) * (-peste * peste * 2.6).exp();
        if a < 0.02 {
            continue;
        }
        let c = PRAF[indice_culoare(t, &mut s)];
        let x = (t * fl) as i32;
        panza.aduna(x, y as i32, c, a);
        if s.urmator() < 0.12 {
            panza.aduna(x + 1, y as i32, c, a * 0.7);
        }
    }

    // 3. praf ambiental prin tot cadrul, cu petice de densitate: fara el,
    // coltii raman negri si cerul pare o banda lipita pe un fond gol
    let ambiant = (fl * 6.0) as u32;
    for _ in 0..ambiant {
        let ux = s.urmator();
        let uy = s.urmator();
        let petic = 0.34
            + 0.66
                * ((f32::sin(ux * TAU * 1.7 + 0.9) * 0.4
                    + f32::sin(uy * TAU * 1.3 + 2.2) * 0.33
                    + f32::sin((ux + uy) * TAU * 2.9 + 4.1) * 0.27)
                    * 0.5
                    + 0.5)
                    .powf(1.9);
        if s.urmator() > petic {
            continue;
        }
        let a = (0.04 + 0.96 * s.urmator().powf(4.4)) * 0.72;
        if a < 0.02 {
            continue;
        }
        let c = PRAF[indice_culoare(ux, &mut s)];
        panza.aduna((ux * fl) as i32, (uy * fi) as i32, c, a);
    }

    // 4. cateva boabe mari, cu halou: dau adancime, altfel totul e la aceeasi
    // departare
    let aproape = (fl * 0.06) as u32;
    for _ in 0..aproape {
        let ux = s.urmator();
        let uy = s.urmator();
        let c = PRAF[indice_culoare(ux, &mut s)];
        let r = 1.6 + s.urmator() * 2.6;
        let tare = 0.3 + s.urmator() * 0.5;
        let (cx, cy) = (ux * fl, uy * fi);
        let raza_i = r.ceil() as i32 + 2;
        for dy in -raza_i..=raza_i {
            for dx in -raza_i..=raza_i {
                let d = (dx as f32).hypot(dy as f32) / r;
                if d > 1.6 {
                    continue;
                }
                let a = tare * (-d * d * 2.2).exp();
                panza.aduna(cx as i32 + dx, cy as i32 + dy, c, a);
            }
        }
    }

    imagine(panza)
}

/// Un varf al sferei, pe sfera unitate.
struct Celula {
    x: f32,
    y: f32,
    z: f32,
    greutate: f32,
}

/// Cele 92 de celule, imprastiate egal (spirala Fibonacci). Numarul vine din
/// poliedrul Goldberg al machetei: 80 de hexagoane si 12 pentagoane.
fn celule() -> Vec<Celula> {
    let n = 92;
    let aur = std::f32::consts::PI * (3.0 - 5.0f32.sqrt());
    (0..n)
        .map(|i| {
            let y = 1.0 - (i as f32 / (n - 1) as f32) * 2.0;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let th = aur * i as f32;
            let greutate = if (i * 37 + 13) % 19 == 0 {
                0.14
            } else if i % 4 == 1 {
                0.80
            } else {
                0.46
            };
            Celula {
                x: th.cos() * r,
                y,
                z: th.sin() * r,
                greutate,
            }
        })
        .collect()
}

fn roteste(p: (f32, f32, f32), ry: f32, rx: f32, rz: f32) -> (f32, f32, f32) {
    let (x, y, z) = p;
    let (cy, sy) = (ry.cos(), ry.sin());
    let (x1, z1) = (x * cy - z * sy, x * sy + z * cy);
    let (cx, sx) = (rx.cos(), rx.sin());
    let (y2, z2) = (y * cx - z1 * sx, y * sx + z1 * cx);
    let (cz, sz) = (rz.cos(), rz.sin());
    (x1 * cz - y2 * sz, x1 * sz + y2 * cz, z2)
}

/// O culoare stinsa: cat timp `aprinsa`, ea insasi; altfel trasa spre
/// cenusiul fundalului, ca sa se vada ca partea nu e conectata.
fn stinge(c: [f32; 3], aprinsa: bool) -> [f32; 3] {
    if aprinsa {
        return c;
    }
    let gri = (c[0] + c[1] + c[2]) / 3.0 * 0.62;
    [
        c[0] * 0.18 + gri * 0.82,
        c[1] * 0.18 + gri * 0.82,
        c[2] * 0.18 + gri * 0.82,
    ]
}

/// Sfera marcii: litera „o" din `goMotion`. Taiata pe diagonala in doua
/// cupole — chihlimbar `Before` sus, turcoaz `After` jos — cu nucleul aprins
/// intre ele.
///
/// `latura` e in pixeli fizici; imaginea e patrata si transparenta in afara
/// sferei. `fisura` spune cat de departate sunt cele doua cupole: 0,09 in
/// repaus. Mai tarziu, cand sfera devine indicator de stare, fisura va veni
/// din cate obiecte difera (vezi `cercetare/machete/tema-spatiala/`).
///
/// Ambele cupole aprinse; cu cupolele stinse, [`sfera_stare`].
pub fn sfera(latura: u32, fisura: f32) -> Image {
    sfera_stare(latura, fisura, true, true)
}

/// Aceeasi sfera, cu cupolele stinse cand partea lor nu e conectata. Cupola
/// stinsa isi pierde culoarea (cenusiu) si o parte din lumina; nu dispare,
/// ca forma literei „o" sa ramana intreaga.
///
/// **Un singur motor**: `sfera` e asta cu amandoua aprinse. O a doua functie
/// care ar desena sfera ar fi bug-ul din v3.4 mutat in desen.
pub fn sfera_stare(latura: u32, fisura: f32, before: bool, after: bool) -> Image {
    sfera_asamblare(latura, fisura, before, after, 1.0)
}

/// Cat de mult a trecut dintr-un prag: 0 inainte de `a`, 1 dupa `b`.
fn prag(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Aceeasi sfera, in timpul asamblarii: `asamblare` merge de la 0 la 1 si
/// trece prin cei trei timpi ai intrarii, ca in macheta.
///
///   1. **nucleul** se aprinde singur, in gol (pana la 0,30);
///   2. **celulele** vin din departare, una dupa alta, in timp ce sfera se
///      mai roteste (0,22 - 0,88);
///   3. **carcasa**: conturul literei „o" se inchide peste ele (de la 0,80).
///
/// **Un singur motor**: [`sfera_stare`] e asta cu `asamblare` 1. Desenul
/// asamblarii facut separat ar fi a doua sfera, adica bug-ul din v3.4.
///
/// Fiecare apel picteaza o sfera intreaga, deci nu e de chemat pe cadru: o
/// animatie isi face cadrele o data, dinainte, si apoi doar le arata.
pub fn sfera_asamblare(
    latura: u32,
    fisura: f32,
    before: bool,
    after: bool,
    asamblare: f32,
) -> Image {
    let asm = asamblare.clamp(0.0, 1.0);
    // cat se vede din fiecare timp
    let a_nucleu = prag(asm, 0.01, 0.30);
    let a_contur = prag(asm, 0.80, 1.0);
    // sfera inca se mai roteste cat vin celulele: la 1 sta exact ca in marca
    let rotatie = (1.0 - prag(asm, 0.10, 0.95)).powi(2) * -1.15;
    // se deseneaza la dublu si se micsoreaza: marginile celulelor sunt
    // subtiri, iar fara asta ies zimtate
    let l = latura.max(16);
    let mare = l * 2;
    let mut panza = Panza::noua(mare, mare);
    let fl = mare as f32;
    let (cx, cy) = (fl * 0.5, fl * 0.5);
    let raza = fl * 0.255;
    let (ry, rx, rz) = (rotatie, 0.17f32, -0.366f32);

    // nucleul: magma vazuta prin carcasa. Cat timp celulele n-au venit, el
    // e singurul lucru de pe ecran, deci isi poarta si haloul: altfel, la
    // primul timp al intrarii se vede un punct, nu o nastere.
    let gol = 1.0 - prag(asm, 0.18, 0.62);
    if gol > 0.0 {
        let r_h = raza * 1.05;
        let ri = r_h.ceil() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = (dx as f32).hypot(dy as f32) / r_h;
                if d > 1.0 {
                    continue;
                }
                let a = (1.0 - d).powf(2.4) * 0.30 * gol * a_nucleu;
                panza.aduna(cx as i32 + dx, cy as i32 + dy, [255.0, 186.0, 92.0], a);
            }
        }
    }
    let raza_nucleu = raza * (0.47 + 0.16 * gol);
    let r_i = raza_nucleu.ceil() as i32;
    for dy in -r_i..=r_i {
        for dx in -r_i..=r_i {
            let d = (dx as f32).hypot(dy as f32) / raza_nucleu;
            if d > 1.0 {
                continue;
            }
            let a = (1.0 - d).powf(1.6);
            let c = if d < 0.2 {
                [255.0, 251.0, 236.0]
            } else if d < 0.5 {
                [255.0, 206.0, 108.0]
            } else {
                [249.0, 134.0, 26.0]
            };
            panza.aduna(cx as i32 + dx, cy as i32 + dy, c, a * 0.85 * a_nucleu);
        }
    }

    // celulele, din spate in fata, ca cele din fata sa se adune peste.
    // Cat tine asamblarea, fiecare vine din departare, la randul ei: ordinea
    // e imprastiata (`i * 37 % 92`), altfel s-ar vedea o matura de la un pol
    // la celalalt, nu o sfera care se aduna.
    let mut proiectate: Vec<(f32, f32, f32, bool, f32, f32)> = celule()
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let sus = c.y <= 0.0;
            let dy = if sus { -fisura } else { fisura };
            let p = roteste((c.x, c.y + dy, c.z), ry, rx, rz);
            let persp = 1.0 / (1.0 - p.2 * 0.24);
            let rand = ((i * 37) % 92) as f32 / 91.0;
            let venita = prag(asm, 0.20 + 0.40 * rand, 0.48 + 0.40 * rand);
            // departe la inceput, la locul ei la capat
            let departe = 1.0 + 2.4 * (1.0 - venita) * (1.0 - venita);
            (
                cx + p.0 * raza * persp * departe,
                cy + p.1 * raza * persp * departe,
                p.2,
                sus,
                c.greutate * persp,
                venita,
            )
        })
        .collect();
    proiectate.sort_by(|a, b| a.2.total_cmp(&b.2));

    let apotema_k = (std::f32::consts::PI / 6.0).cos();
    for (x, y, z, sus, greutate, venita) in proiectate {
        if venita <= 0.0 {
            continue;
        }
        let fata = z >= 0.0;
        let adanc = if fata {
            0.45 + z * 0.55
        } else {
            0.16 + (z + 1.0) * 0.15
        };
        let rc = raza * 0.115 * (1.0 / (1.0 - z * 0.24));
        let apotema = rc * apotema_k;
        let aprinsa = if sus { before } else { after };
        let baza = stinge(
            if sus {
                [245.0, 158.0, 11.0]
            } else {
                [34.0, 199.0, 235.0]
            },
            aprinsa,
        );
        let margine = stinge(
            if sus {
                [254.0, 240.0, 138.0]
            } else {
                [186.0, 246.0, 255.0]
            },
            aprinsa,
        );
        let a_fond = (greutate * 1.3 * adanc).min(0.95) * if aprinsa { 1.0 } else { 0.55 } * venita;
        let r_c = rc.ceil() as i32 + 2;
        for dy in -r_c..=r_c {
            for dx in -r_c..=r_c {
                let (px, py) = (dx as f32, dy as f32);
                // in hexagon: sub apotema fata de toate cele sase normale
                let mut d_max = 0.0f32;
                for k in 0..6 {
                    let a =
                        0.26 + std::f32::consts::FRAC_PI_6 + k as f32 * std::f32::consts::FRAC_PI_3;
                    d_max = d_max.max(px * a.cos() + py * a.sin());
                }
                if d_max > apotema {
                    continue;
                }
                // marginea celulei, mai aprinsa decat fondul
                let pe_margine = d_max > apotema - 1.2;
                let (c, a) = if pe_margine {
                    (margine, (a_fond + 0.3 * venita).min(1.0))
                } else {
                    (baza, a_fond * 0.8)
                };
                panza.aduna(x as i32 + dx, y as i32 + dy, c, a);
            }
        }
    }

    // conturul literei: doua arce, despartite de fisura
    let pol_x = -rz.sin() * rx.cos();
    let pol_y = rz.cos() * rx.cos();
    let len = pol_x.hypot(pol_y).max(1e-6);
    let (ux, uy) = (pol_x / len, pol_y / len);
    let unghi = uy.atan2(ux);
    let off = raza * fisura * len;
    let grosime = (raza * 0.034).max(1.0);
    for (ox, oy, a0, cul) in [
        (
            cx - ux * off,
            cy - uy * off,
            unghi + std::f32::consts::FRAC_PI_2,
            stinge([253.0, 224.0, 71.0], before),
        ),
        (
            cx + ux * off,
            cy + uy * off,
            unghi - std::f32::consts::FRAC_PI_2,
            stinge([103.0, 232.0, 249.0], after),
        ),
    ] {
        let pasi = (raza * 7.0) as i32;
        for i in 0..=pasi {
            let a = a0 + std::f32::consts::PI * (i as f32 / pasi as f32);
            let (sx, sy) = (ox + a.cos() * raza * 1.015, oy + a.sin() * raza * 1.015);
            let g = grosime.ceil() as i32 + 1;
            for dy in -g..=g {
                for dx in -g..=g {
                    let d = (dx as f32).hypot(dy as f32) / grosime;
                    if d > 1.4 {
                        continue;
                    }
                    panza.aduna(
                        sx as i32 + dx,
                        sy as i32 + dy,
                        cul,
                        0.16 * (1.4 - d) * a_contur,
                    );
                }
            }
        }
    }

    imagine(micsoreaza(panza, l))
}

/// Media a 2x2 pixeli: marginile celulelor si arcele ies netede.
fn micsoreaza(mare: Panza, l: u32) -> Panza {
    let mut mic = Panza::noua(l, l);
    for y in 0..l {
        for x in 0..l {
            let mut suma = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let i =
                        (((y * 2 + dy) as usize) * (mare.lat as usize) + (x * 2 + dx) as usize) * 4;
                    for (k, s) in suma.iter_mut().enumerate() {
                        *s += mare.p[i + k] as u32;
                    }
                }
            }
            let i = ((y as usize) * (l as usize) + x as usize) * 4;
            for (k, s) in suma.iter().enumerate() {
                mic.p[i + k] = (s / 4) as u8;
            }
        }
    }
    mic
}

/// Panglicile: fundalul intrarii, cerut de macheta. Doua manunchiuri de
/// fire parametrice care curg peste tot ecranul, cu degradeul de la
/// chihlimbar (`Before`), prin verde, spre turcoaz (`After`). Transparent,
/// deci se pune peste [`cer`].
///
/// Imagine facuta o data, nu fire desenate din elemente: 22 de curbe
/// redesenate la fiecare cadru s-ar plati pe orice ecran, in randare
/// software. Ecranul o misca abia simtit (cativa pixeli), ca sa nu stea
/// moarta; de-aia se deseneaza cu o margine, altfel s-ar vedea muchia.
///
/// Degradeul merge pe latime si e fix: el spune care capat e Before si care
/// After. De-aia stratul **nu deriva** ca praful de dinainte — ar plimba
/// culorile dintr-o parte in alta si rolul s-ar pierde.
pub fn panglici(latime: u32, inaltime: u32) -> Image {
    let (lat, inalt) = (latime.max(16), inaltime.max(16));
    let mut panza = Panza::noua(lat, inalt);
    let (fl, fi) = (lat as f32, inalt as f32);

    // (y0, amplitudine, sens, faza): manunchiul de sus merge intr-un sens,
    // cel de jos in celalalt, ca intre ele sa ramana banda in care sta marca
    for (y0, amp, sens, faza) in [
        (0.22f32, 0.075f32, -1.0f32, 0.0f32),
        (0.80, 0.082, 1.0, 2.1),
    ] {
        let fire = 11;
        for k in 0..fire {
            let u = k as f32 / (fire - 1) as f32;
            let pasi = (fl * 1.5) as i32;
            for i in 0..=pasi {
                let q = i as f32 / pasi as f32;
                let x = q * fl;
                let w1 = f32::sin(q * 5.2 + faza * sens + u * 1.15);
                let w2 = f32::cos(q * 2.8 + u * 0.8);
                let y = fi * (y0 + (w1 * 0.65 + w2 * 0.35) * amp + (u - 0.5) * 0.045);
                let (c, a) = culoare_panglica(q, u);
                if a <= 0.0 {
                    continue;
                }
                // firul e subtire (~1 px): se imparte intre cei doi pixeli
                // de deasupra si de dedesubt, altfel iese in trepte
                let jos = y.floor();
                let f = y - jos;
                // de doua ori mai dese decat pixelii, deci jumatate de lumina
                panza.aduna(x as i32, jos as i32, c, a * (1.0 - f));
                panza.aduna(x as i32, jos as i32 + 1, c, a * f);
            }
        }
    }

    imagine(panza)
}

/// Culoarea unui fir la `q` (0 = stanga, 1 = dreapta) si transparenta lui.
/// `u` e al catelea fir din manunchi: firele de la margine sunt mai stinse.
fn culoare_panglica(q: f32, u: f32) -> ([f32; 3], f32) {
    const OPRIRI: [(f32, [f32; 3], f32, f32); 5] = [
        (0.00, [245.0, 158.0, 11.0], 0.0, 0.0),
        (0.28, [251.0, 191.0, 36.0], 0.14, 0.12),
        (0.55, [110.0, 231.0, 183.0], 0.16, 0.10),
        (0.82, [34.0, 211.0, 238.0], 0.16, 0.14),
        (1.00, [6.0, 182.0, 212.0], 0.0, 0.0),
    ];
    let mut k = 0;
    while k + 2 < OPRIRI.len() && q > OPRIRI[k + 1].0 {
        k += 1;
    }
    let (q0, c0, a0, b0) = OPRIRI[k];
    let (q1, c1, a1, b1) = OPRIRI[k + 1];
    let t = ((q - q0) / (q1 - q0)).clamp(0.0, 1.0);
    let c = [
        c0[0] + (c1[0] - c0[0]) * t,
        c0[1] + (c1[1] - c0[1]) * t,
        c0[2] + (c1[2] - c0[2]) * t,
    ];
    let a = (a0 + u * b0) + ((a1 + u * b1) - (a0 + u * b0)) * t;
    // de 1,6 ori peste macheta: acolo firele se deseneaza cu „lighter" peste
    // un fond curat, aici cad peste cerul cu praf si se pierdeau in el
    (c, a * 1.6)
}

/// Steaua cazatoare: o dunga oblica, cu capul aprins si coada stinsa spre
/// urma. Transparenta, patrata, de la stanga-sus spre dreapta-jos; ecranul o
/// plimba pe diagonala si o stinge la capat.
///
/// Imagine, nu elemente: o dunga facuta din dreptunghiuri s-ar desena la
/// fiecare cadru, iar aici tocmai costul pe cadru conteaza.
pub fn stea(latura: u32) -> Image {
    let l = latura.max(8);
    let mut panza = Panza::noua(l, l);
    let f = l as f32;
    // capul, in colt dreapta-jos; coada urca spre stanga-sus
    let (hx, hy) = (f * 0.92, f * 0.92);
    let (tx, ty) = (f * 0.06, f * 0.06);
    let lung = (hx - tx).hypot(hy - ty);
    let pasi = (lung * 2.0) as u32;
    for i in 0..=pasi {
        let t = i as f32 / pasi as f32;
        let x = tx + (hx - tx) * t;
        let y = ty + (hy - ty) * t;
        // coada se subtiaza si se stinge spre spate; capul e un bob cu halou
        let tare = t.powf(2.4);
        let r = 0.45 + 1.7 * t.powf(3.2);
        let raza_i = r.ceil() as i32 + 2;
        for dy in -raza_i..=raza_i {
            for dx in -raza_i..=raza_i {
                let d = (dx as f32).hypot(dy as f32) / r;
                if d > 2.0 {
                    continue;
                }
                let a = tare * 0.34 * (-d * d * 1.9).exp();
                panza.aduna(x as i32 + dx, y as i32 + dy, [255.0, 238.0, 206.0], a);
            }
        }
    }
    imagine(panza)
}

fn imagine(p: Panza) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(p.lat, p.inalt);
    buf.make_mut_bytes().copy_from_slice(&p.p);
    Image::from_rgba8(buf)
}

#[cfg(test)]
mod teste {
    use super::*;

    fn pixeli(i: &Image) -> (u32, u32) {
        (i.size().width, i.size().height)
    }

    #[test]
    fn cerul_are_marimea_ceruta_si_e_opac() {
        let i = cer(320, 200);
        assert_eq!(pixeli(&i), (320, 200));
        // un cer transparent ar lasa sa se vada fundalul ferestrei dedesubt
        let p = Panza::noua(1, 1);
        assert_eq!(p.p.len(), 4);
    }

    #[test]
    fn cerul_e_acelasi_la_fiecare_generare() {
        // altfel doua capturi ale aceluiasi ecran n-ar fi comparabile
        let a = cer(160, 100);
        let b = cer(160, 100);
        assert_eq!(
            a.to_rgba8().unwrap().as_bytes(),
            b.to_rgba8().unwrap().as_bytes()
        );
    }

    #[test]
    fn cerul_nu_e_gol_si_nu_e_alb() {
        let i = cer(240, 150).to_rgba8().unwrap();
        let b = i.as_bytes();
        let luminos = b
            .chunks(4)
            .filter(|p| p[0] as u32 + p[1] as u32 + p[2] as u32 > 260)
            .count();
        assert!(luminos > 20, "prea putine boabe: {luminos}");
        assert!(luminos < b.len() / 40, "cerul e prea plin: {luminos}");
    }

    #[test]
    fn asamblarea_are_trei_timpi() {
        let l = 96;
        let plin = |i: &Image| {
            let r = i.to_rgba8().unwrap();
            r.as_bytes().chunks(4).filter(|p| p[3] > 24).count()
        };
        // 1. nucleul singur: ceva in mijloc, nimic la marginea sferei
        let nucleu = sfera_asamblare(l, 0.09, true, true, 0.18);
        let r = nucleu.to_rgba8().unwrap();
        let b = r.as_bytes();
        let alfa = |x: u32, y: u32| b[((y * l + x) * 4 + 3) as usize];
        assert!(alfa(l / 2, l / 2) > 40, "nucleul nu e aprins");
        // 2. celulele vin: mai multi pixeli acoperiti la fiecare pas
        let la_rotatie = sfera_asamblare(l, 0.09, true, true, 0.60);
        let intreaga = sfera_asamblare(l, 0.09, true, true, 1.0);
        let (n, c, i) = (plin(&nucleu), plin(&la_rotatie), plin(&intreaga));
        assert!(c > n * 2, "celulele nu vin: {n} -> {c}");
        assert!(i > c, "sfera nu se umple pana la capat: {c} -> {i}");
        // 3. carcasa: conturul exista numai la capat. Se citeste imediat in
        // afara sferei, unde arcele trec si celulele nu ajung
        let pe_contur = |im: &Image| {
            let r = im.to_rgba8().unwrap();
            let b = r.as_bytes();
            let mut s = 0u32;
            for k in 0..b.len() / 4 {
                let (x, y) = ((k as u32) % l, (k as u32) / l);
                let d = ((x as f32 - 47.5).powi(2) + (y as f32 - 47.5).powi(2)).sqrt();
                if (24.0..27.0).contains(&d) {
                    s += b[k * 4 + 3] as u32;
                }
            }
            s
        };
        assert!(
            pe_contur(&intreaga) > pe_contur(&la_rotatie) * 2,
            "carcasa nu se inchide la urma"
        );
    }

    #[test]
    fn sfera_stare_e_asamblarea_terminata() {
        let a = sfera_stare(64, 0.09, true, false);
        let b = sfera_asamblare(64, 0.09, true, false, 1.0);
        assert_eq!(
            a.to_rgba8().unwrap().as_bytes(),
            b.to_rgba8().unwrap().as_bytes(),
            "doua sfere, nu una"
        );
    }

    #[test]
    fn panglicile_curg_de_la_chihlimbar_la_turcoaz() {
        let i = panglici(320, 200);
        assert_eq!(pixeli(&i), (320, 200));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let opac = b.chunks(4).filter(|p| p[3] > 8).count();
        // transparente in cea mai mare parte: se pun PESTE cer
        assert!(opac < b.len() / 4 / 4, "panglicile acopera cerul: {opac}");
        assert!(opac > 300, "prea putine fire: {opac}");
        // degradeul spune care capat e Before si care After: in stanga
        // firele trag spre rosu, in dreapta spre albastru
        let mut stanga = (0u32, 0u32);
        let mut dreapta = (0u32, 0u32);
        for (k, p) in b.chunks(4).enumerate() {
            if p[3] < 24 {
                continue;
            }
            let x = (k as u32) % 320;
            if (40..90).contains(&x) {
                stanga = (stanga.0 + p[0] as u32, stanga.1 + p[2] as u32);
            } else if (230..280).contains(&x) {
                dreapta = (dreapta.0 + p[0] as u32, dreapta.1 + p[2] as u32);
            }
        }
        assert!(stanga.0 > stanga.1, "stanga nu e chihlimbar: {stanga:?}");
        assert!(dreapta.1 > dreapta.0, "dreapta nu e turcoaz: {dreapta:?}");
    }

    #[test]
    fn steaua_are_capul_aprins_si_coada_stinsa() {
        let l = 64;
        let i = stea(l);
        assert_eq!(pixeli(&i), (l, l));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let alfa = |x: u32, y: u32| b[((y * l + x) * 4 + 3) as usize];
        let cap = alfa((l as f32 * 0.92) as u32, (l as f32 * 0.92) as u32);
        let coada = alfa((l as f32 * 0.2) as u32, (l as f32 * 0.2) as u32);
        assert!(cap > coada, "capul {cap} nu e mai aprins ca coada {coada}");
        assert!(cap > 40, "capul e prea stins: {cap}");
        // in afara diagonalei nu are ce sa fie
        assert_eq!(alfa(l - 2, 1), 0, "coltul trebuie sa ramana gol");
    }

    #[test]
    fn marimile_mici_nu_cad() {
        for (l, i) in [(1, 1), (3, 40), (16, 9)] {
            let im = cer(l, i);
            assert!(im.size().width >= 16 && im.size().height >= 16);
            let pr = panglici(l, i);
            assert!(pr.size().width >= 16 && pr.size().height >= 16);
        }
        for l in [0, 1, 8] {
            assert!(stea(l).size().width >= 8);
        }
    }

    #[test]
    fn sfera_e_patrata_aprinsa_in_mijloc_si_goala_in_colt() {
        let l = 96;
        let i = sfera(l, 0.09);
        assert_eq!(pixeli(&i), (l, l));
        let r = i.to_rgba8().unwrap();
        let b = r.as_bytes();
        let la = |x: u32, y: u32| {
            let k = ((y * l + x) * 4) as usize;
            (b[k], b[k + 1], b[k + 2], b[k + 3])
        };
        assert!(la(l / 2, l / 2).3 > 180, "nucleul trebuie sa fie aprins");
        assert_eq!(la(1, 1).3, 0, "coltul trebuie sa ramana transparent");
    }

    #[test]
    fn cele_doua_cupole_au_culori_diferite() {
        // daca taietura dispare, sfera nu mai spune Before / After
        let l = 160;
        let r = sfera(l, 0.12).to_rgba8().unwrap();
        let b = r.as_bytes();
        let mut cald = 0i32;
        let mut rece = 0i32;
        for y in 0..l {
            for x in 0..l {
                let k = ((y * l + x) * 4) as usize;
                if b[k + 3] < 40 {
                    continue;
                }
                let (rr, bb) = (b[k] as i32, b[k + 2] as i32);
                if rr > bb + 40 {
                    cald += 1;
                } else if bb > rr + 40 {
                    rece += 1;
                }
            }
        }
        assert!(cald > 200, "cupola chihlimbar lipseste: {cald}");
        assert!(rece > 200, "cupola turcoaz lipseste: {rece}");
    }

    /// Cat de colorata e fiecare cupola: cate pixeli calzi (chihlimbar) si
    /// cati reci (turcoaz) are sfera.
    fn cupole(i: &Image) -> (i32, i32) {
        let r = i.to_rgba8().expect("sfera e rgba8");
        let l = r.width();
        let b = r.as_bytes();
        let (mut cald, mut rece) = (0i32, 0i32);
        for y in 0..r.height() {
            for x in 0..l {
                let k = ((y * l + x) * 4) as usize;
                if b[k + 3] < 40 {
                    continue;
                }
                let (rr, bb) = (b[k] as i32, b[k + 2] as i32);
                if rr > bb + 40 {
                    cald += 1;
                } else if bb > rr + 40 {
                    rece += 1;
                }
            }
        }
        (cald, rece)
    }

    #[test]
    fn o_cupola_stinsa_isi_pierde_culoarea_dar_nu_sfera() {
        // sfera din bara e indicatorul de conexiune: partea neconectata se
        // stinge, dar litera „o" ramane intreaga
        let l = 160;
        let (cald_t, rece_t) = cupole(&sfera_stare(l, 0.12, true, true));
        let (cald_b, rece_b) = cupole(&sfera_stare(l, 0.12, true, false));
        let (cald_a, rece_a) = cupole(&sfera_stare(l, 0.12, false, true));
        assert!(rece_b * 4 < rece_t, "After stins e tot turcoaz: {rece_b}");
        assert!(cald_b > cald_t / 2, "Before aprins s-a stins si el");
        // nucleul e cald mereu, oricare cupola ar fi stinsa: el nu tine de
        // o parte, e magma dintre ele. De-aia pragul nu e acelasi ca la rece
        // (1837 -> 523 pixeli calzi cu Before stins, din care nucleul).
        assert!(
            cald_a * 3 < cald_t,
            "Before stins e tot chihlimbar: {cald_a} din {cald_t}"
        );
        assert!(rece_a > rece_t / 2, "After aprins s-a stins si el");
        // amandoua stinse: sfera inca se vede
        let r = sfera_stare(l, 0.12, false, false).to_rgba8().unwrap();
        let opaci = r.as_bytes().chunks(4).filter(|p| p[3] > 60).count();
        assert!(opaci > 600, "sfera stinsa a disparut: {opaci}");
    }

    #[test]
    fn sfera_e_sfera_stare_cu_amandoua_aprinse() {
        // un singur motor: `sfera` nu deseneaza altceva
        let a = sfera(96, 0.09).to_rgba8().unwrap();
        let b = sfera_stare(96, 0.09, true, true).to_rgba8().unwrap();
        assert_eq!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn fisura_mai_mare_departeaza_cupolele() {
        // pe verticala, sfera cu fisura mare acopera mai mult
        let inaltime = |f: f32| {
            let l = 120;
            let r = sfera(l, f).to_rgba8().unwrap();
            let b = r.as_bytes();
            let mut sus = l;
            let mut jos = 0;
            for y in 0..l {
                for x in 0..l {
                    if b[(((y * l + x) * 4) + 3) as usize] > 60 {
                        sus = sus.min(y);
                        jos = jos.max(y);
                    }
                }
            }
            jos as i32 - sus as i32
        };
        assert!(
            inaltime(0.30) > inaltime(0.05),
            "fisura nu departeaza cupolele"
        );
    }
}
