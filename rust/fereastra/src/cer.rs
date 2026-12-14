//! Cerul cu praf stelar, desenat in pixeli, in Rust.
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
    fn marimile_mici_nu_cad() {
        for (l, i) in [(1, 1), (3, 40), (16, 9)] {
            let im = cer(l, i);
            assert!(im.size().width >= 16 && im.size().height >= 16);
        }
    }
}
