//! Masoara motorul Rust pe acelasi corpus ca echivalentul Python.
//!
//!     cargo run --release --example bench
//!     python3 -I referinta/bench.py

// I/O are voie aici (fixture-uri, ceas); `rust/core/clippy.toml` e pentru biblioteca.
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::time::Instant;

fn main() {
    let cale = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../referinta/corpus_bench.json"
    );
    // `corpus_bench.json` nu e in git: daca lipseste, se genereaza cu
    // `python3 -I referinta/genereaza_corpus.py`.
    let text = std::fs::read_to_string(cale).expect("corpus_bench.json lipseste");
    let perechi: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();

    let date: Vec<(String, String)> = perechi
        .iter()
        .map(|p| {
            (
                gmotion_core::pregateste_afisare(p["ref"].as_str().unwrap()),
                gmotion_core::pregateste_afisare(p["cur"].as_str().unwrap()),
            )
        })
        .collect();

    let t = Instant::now();
    for (r, c) in &date {
        let _ = gmotion_core::scor_similaritate(r, c);
        let _ = gmotion_core::rezumat_rapid(r, c);
    }
    println!(
        "rust   scor+rezumat : {:>8.0} ms pentru {} perechi",
        t.elapsed().as_secs_f64() * 1000.0,
        date.len()
    );

    let t = Instant::now();
    let randuri: usize = date
        .iter()
        .map(|(r, c)| gmotion_core::diff_aliniat(r, c).len())
        .sum();
    println!(
        "rust   diff_aliniat : {:>8.0} ms ({} randuri)",
        t.elapsed().as_secs_f64() * 1000.0,
        randuri
    );

    // Obiecte mari, construite aici: corpusul n-are asa ceva, iar un cost
    // patratic in numarul de blocuri se vede doar pe ele.
    for n in [5_000usize, 20_000] {
        let cod: String = (0..n)
            .map(|i| format!("SELECT {i} FROM t{i};\n\n"))
            .collect();
        let t = Instant::now();
        let s = gmotion_core::segmenteaza(&cod, false);
        let linii = gmotion_core::linii_start(&s);
        println!(
            "rust   segmenteaza    : {:>8.1} ms ({} blocuri, {} pozitii)",
            t.elapsed().as_secs_f64() * 1000.0,
            s.blocuri.len(),
            linii.len()
        );
        let alt = format!("{cod}SELECT 1\n");
        let t = Instant::now();
        let _ = gmotion_core::aliniaza(&cod, &alt);
        println!(
            "rust   aliniaza      : {:>8.1} ms ({n} instructiuni)",
            t.elapsed().as_secs_f64() * 1000.0
        );
    }
}
