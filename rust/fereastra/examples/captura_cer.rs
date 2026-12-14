//! Scrie cerul in PNG, ca sa se poata pune langa macheta din
//! `cercetare/machete/tema-spatiala/`.
//!
//!   cargo run -p gmotion-fereastra --example captura_cer -- /tmp 1440 900
//!
//! Fara argumente: directorul temporar al sistemului, 1440x900.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = a
        .get(1)
        .cloned()
        .unwrap_or_else(|| std::env::temp_dir().display().to_string());
    let lat: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1440);
    let inalt: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(900);

    let r = gmotion_fereastra::cer::cer(lat, inalt)
        .to_rgba8()
        .expect("imaginea are pixeli");
    let cale = std::path::Path::new(&dir).join("cer.png");
    image::save_buffer(
        &cale,
        r.as_bytes(),
        r.width(),
        r.height(),
        image::ColorType::Rgba8,
    )
    .expect("PNG-ul se scrie");
    println!("{} {}x{}", cale.display(), r.width(), r.height());
}
