//! Jetoanele temei, in doua palete cu aceleasi nume: `INTUNECAT` si
//! `LUMINOS` (`cercetare/schita-slint/`, decizia din 2026-11-18 in
//! `JURNAL.md`). De aici se umple globalul `Tema` din Slint si de aici se
//! verifica contrastul, pe amandoua.
//!
//! **Se strica astfel:** o culoare scrisa de mana in `.slint` divergeaza de
//! paleta (si nimic nu o mai verifica), un text ajunge pe un fundal pe care nu
//! se citeste, sau o paleta primeste un jeton pe care cealalta nu-l are.
//! De-aia culorile nu stau in `.slint`, iar `Paleta` e o singura structura.

/// O culoare opaca, `0xRRGGBB`.
pub type Culoare = u32;

/// O culoare cu transparenta, `0xAARRGGBB`: umbrele si voalurile. Stau in
/// paleta din acelasi motiv ca restul — scrise de mana in `.slint`, nu le
/// mai verifica nimeni si diferenta dintre teme se pierde.
pub type CuloareA = u32;

/// Modul ferestrei. Acelasi set de jetoane, alte valori.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mod {
    /// Implicit: stilul hartii, ales primul de Mihai. Butonul de tema il
    /// schimba, iar alegerea se tine minte in configurare.
    #[default]
    Intunecat,
    Luminos,
}

impl Mod {
    pub fn paleta(self) -> &'static Paleta {
        match self {
            Mod::Intunecat => &INTUNECAT,
            Mod::Luminos => &LUMINOS,
        }
    }

    /// `intunecat` / `luminos`, ca la `gmotion-ui --tema`.
    pub fn din_nume(nume: &str) -> Option<Mod> {
        match nume.trim().to_lowercase().as_str() {
            "intunecat" | "întunecat" | "dark" => Some(Mod::Intunecat), // diacritice-permise: date de test
            "luminos" | "light" => Some(Mod::Luminos),
            _ => None,
        }
    }

    pub fn nume(self) -> &'static str {
        match self {
            Mod::Intunecat => "intunecat",
            Mod::Luminos => "luminos",
        }
    }
}

/// Toate culorile unei palete. Starile: `mod_*` modificat, `add_*` doar in
/// sursa (se aduce in baza), `del_*` doar in baza; `*_text` text si numere
/// de linie, `*_fundal` randul, `*_bara` jgheabul si patratul de pe harta,
/// `*_inlinie` caracterele schimbate. `s_*` sintaxa.
///
/// Un ecran nu stie in ce mod e: daca are nevoie de altceva decat o culoare
/// (ex. umbra), citeste `Tema.intunecat`, nu un jeton anume.
///
/// **Un jeton nou se adauga in trei locuri:** campul aici (cu valoare in
/// ambele palete), proprietatea in `Tema` din `comune.slint` si linia din
/// `cu_jetoanele!` in `lib.rs`. Compilatorul prinde campul lipsa din lista si
/// linia fara proprietate in `Tema`. **Nu prinde** o proprietate pusa in
/// `Tema` si uitata in rest: `Tema` n-are valori implicite, deci ramane
/// transparenta si ecranul o deseneaza invizibil. Un camp pus gresit in lista
/// face sa cada `aplica_tema_pune_fiecare_jeton_in_slint_in_ambele_moduri`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paleta {
    /// fereastra
    pub fundal: Culoare,
    /// antete, carduri, panouri
    pub suprafata: Culoare,
    /// un nivel deasupra suprafetei: rand peste care treci, buton secundar
    pub strat: Culoare,
    /// butonul / randul **apasat**, o treapta peste `strat`. Pana pe
    /// 2026-12-07 apasarea folosea `mod_fundal` (chihlimbarul starii
    /// „modificat"): pe fundal luminos iesea un galben care nu insemna nimic.
    pub apasat: Culoare,
    /// inelul de focus (Tab, camp activ): se vede pe orice fundal al temei
    pub contur_focus: Culoare,
    /// fundul zonelor „sapate" in material (`Sapat.adanc` din `.slint`)
    pub sapat_adanc: Culoare,
    /// muchia fina a zonei sapate (`Sapat.muchie`)
    pub sapat_muchie: Culoare,
    /// zona de cod; panoul Baza din editor
    pub cod_fundal: Culoare,
    /// panoul Sursa din editor (doar citire)
    pub panou_sursa: Culoare,
    /// capul panoului Sursa
    pub cap_sursa: Culoare,
    /// capul panoului Baza (editabil)
    pub cap_baza: Culoare,
    /// conturul panoului Baza
    pub contur_baza: Culoare,
    /// separatoare, contururi
    pub linie: Culoare,
    /// intre randuri
    pub linie_slaba: Culoare,
    /// textul principal
    pub text: Culoare,
    /// etichete, contoare
    pub text_secundar: Culoare,
    /// numere de linie, schema, indicii
    pub text_tert: Culoare,
    /// randul selectat, plin
    pub selectie: Culoare,
    /// textul pe randul selectat
    pub pe_selectie: Culoare,
    /// actiunea principala (albastrul GitHub)
    pub accent: Culoare,
    /// textul pe accent
    pub pe_accent: Culoare,
    /// text in culoarea accentului (link, „referinta")
    pub accent_text: Culoare,
    /// ce ai scris tu, „editabil"
    pub tine: Culoare,
    /// textul pe eticheta „editabil"
    pub pe_tine: Culoare,
    pub mod_text: Culoare,
    pub mod_fundal: Culoare,
    pub mod_bara: Culoare,
    pub mod_inlinie: Culoare,
    pub add_text: Culoare,
    pub add_fundal: Culoare,
    pub add_bara: Culoare,
    pub add_inlinie: Culoare,
    pub del_text: Culoare,
    pub del_fundal: Culoare,
    pub del_bara: Culoare,
    pub del_inlinie: Culoare,
    /// obiect care difera doar in setari SET (patratul de pe harta)
    pub set_bara: Culoare,
    /// patrat / bara pentru „identic"
    pub ident: Culoare,
    /// Rolul Before: starea de dinainte. Galbenul GitHub (`attention`); sfera din marca ramane chihlimbar, ca emisfera de sus
    /// a sferei din marca; Before e punctul de plecare al comparari.
    pub before: Culoare,
    /// Rolul After: starea de dupa. Albastrul deschis GitHub; sfera din marca ramane turcoaz, ca emisfera de jos.
    pub after: Culoare,
    /// becul verde: conectat, pas trecut
    pub ok: Culoare,
    /// harta din lista: patratele si bara de proportie (modificat, doar in
    /// sursa, doar in baza, identic). Mai stinse decat `*_bara` din editor,
    /// ca sute de patrate alaturi sa nu orbeasca.
    pub harta_mod: Culoare,
    pub harta_add: Culoare,
    pub harta_del: Culoare,
    pub harta_gol: Culoare,
    /// hasura de pe partea fara linii, dunga 1
    pub hasura_a: Culoare,
    /// hasura, dunga 2
    pub hasura_b: Culoare,
    pub s_cuvant: Culoare,
    pub s_sir: Culoare,
    pub s_numar: Culoare,
    pub s_variabila: Culoare,
    pub s_comentariu: Culoare,
    /// umbra scurta: un card ridicat de pe panza, zona sapata
    pub umbra_mica: CuloareA,
    /// umbra unui panou care pluteste (sertar, meniu deschis)
    pub umbra_mare: CuloareA,
    /// voalul peste ecran, cat un panou e deschis peste el
    pub voal: CuloareA,
    /// fundalul pastilei de cadre (`--fps`), peste orice ecran
    pub fundal_monitor: CuloareA,
    /// banda unei linii de eroare din jurnal
    pub banda_eroare: CuloareA,
    /// banda unei linii de atentie din jurnal
    pub banda_atentie: CuloareA,
    /// butonul de inchidere a ferestrei, sub cursor
    pub inchidere: Culoare,
    /// acelasi buton, apasat
    pub inchidere_apasat: Culoare,
    /// crucea de pe butonul de inchidere aprins
    pub pe_inchidere: Culoare,
    /// cadrele sub prag, in monitorul de cadre
    pub cadre_bune: Culoare,
    /// cadrele peste prag
    pub cadre_lente: Culoare,
    /// fundalul deschis de sub sigla Slint din „Despre": `AboutSlint` are
    /// culorile lui, gandite pe fond deschis
    pub pat_sigla: Culoare,
}

/// Culorile ecranelor spatiale (pornire, meniu, „in curand"). **Nu depind
/// de tema**: acolo fundalul e cerul, o imagine intunecata, iar un text pe
/// paleta luminoasa ar fi ilizibil pe el. Decizia e in `JURNAL.md`,
/// 2026-11-28: comutatorul de tema isi pastreaza efectul de la conectare
/// incolo. Globalul `Spatiu` din Slint il umple tot `aplica_tema`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spatiu {
    pub text: Culoare,
    pub text_secundar: Culoare,
    pub text_tert: Culoare,
    /// randul din meniu: in repaus, sub mouse, ales
    pub rand: Culoare,
    pub rand_hover: Culoare,
    pub rand_ales: Culoare,
    pub linie: Culoare,
    pub accent: Culoare,
    pub pe_accent: Culoare,
}

pub const SPATIU: Spatiu = Spatiu {
    text: 0xeef1ff,
    text_secundar: 0xa3acd0,
    text_tert: 0x7d87ab,
    rand: 0x0d1324,
    rand_hover: 0x16203c,
    rand_ales: 0x1b2440,
    linie: 0x2a3658,
    accent: 0xfbbf24,
    pe_accent: 0x1a1200,
};

/// Paleta modului intunecat: tema GitHub Dark (Primer), aleasa de Mihai pe
/// 2026-12-07 dintre opt teme de editor masurate cu testele de mai jos
/// (`JURNAL.md`). Valorile sunt ale GitHub, cu trei abateri ca sa treaca
/// toate perechile: `apasat`, `selectie` (albastrul de buton, nu cel de
/// link) si fondurile in-linie din diff (culoarea la 25%, nu 35%), plus
/// movul GitHub pentru `tine`.
pub const INTUNECAT: Paleta = Paleta {
    fundal: 0x010409,
    suprafata: 0x0d1117,
    strat: 0x161b22,
    apasat: 0x262c36,
    contur_focus: 0x1f6feb,
    sapat_adanc: 0x010409,
    sapat_muchie: 0x000000,
    cod_fundal: 0x0d1117,
    panou_sursa: 0x0d1117,
    cap_sursa: 0x161b22,
    cap_baza: 0x1a2633,
    contur_baza: 0x43698b,
    linie: 0x30363d,
    linie_slaba: 0x30363d,
    text: 0xe6edf3,
    text_secundar: 0xc9d1d9,
    text_tert: 0x9198a1,
    selectie: 0x1f6feb,
    pe_selectie: 0xffffff,
    accent: 0x1f6feb,
    pe_accent: 0xffffff,
    accent_text: 0x4493f8,
    tine: 0xa371f7,
    pe_tine: 0x010409,
    mod_text: 0xd29922,
    mod_fundal: 0x2b2519,
    mod_bara: 0xd29922,
    mod_inlinie: 0x3e331a,
    add_text: 0x3fb950,
    add_fundal: 0x152a20,
    add_bara: 0x3fb950,
    add_inlinie: 0x1a3b25,
    del_text: 0xf85149,
    del_fundal: 0x301b1f,
    del_bara: 0xf85149,
    del_inlinie: 0x482124,
    set_bara: 0x79c0ff,
    ident: 0x30363d,
    before: 0xd29922,
    after: 0x79c0ff,
    ok: 0x3fb950,
    harta_mod: 0xd29922,
    harta_add: 0x3fb950,
    harta_del: 0xf85149,
    harta_gol: 0x30363d,
    hasura_a: 0x0d1117,
    hasura_b: 0x161b22,
    s_cuvant: 0xff7b72,
    s_sir: 0xa5d6ff,
    s_numar: 0x79c0ff,
    s_variabila: 0xffa657,
    s_comentariu: 0x8b949e,
    umbra_mica: 0x80000000,
    umbra_mare: 0x8c000000,
    voal: 0x99000000,
    fundal_monitor: 0xc0000000,
    banda_eroare: 0x16f85149,
    banda_atentie: 0x16d29922,
    inchidere: 0xc62828,
    inchidere_apasat: 0xa01b24,
    pe_inchidere: 0xffffff,
    cadre_bune: 0x7cfc9a,
    cadre_lente: 0xffb347,
    pat_sigla: 0xf4f5f7,
};

/// Paleta modului luminos: tema GitHub Light (Primer), aceeasi decizie ca
/// `INTUNECAT`. Fondurile de diff sunt cele GitHub (`dafbe1` / `aceebb`...).
/// Abaterile, ca sa treaca toate perechile: `apasat` mai deschis
/// (`dce1e6`), cuvintele cheie in rosul mai inchis din gama GitHub
/// (`a40e26`, nu `cf222e`, care cadea pe fondurile in-linie) si movul
/// inchis GitHub (`6639ba`) pentru `tine`.
pub const LUMINOS: Paleta = Paleta {
    fundal: 0xf6f8fa,
    suprafata: 0xffffff,
    strat: 0xeff2f5,
    apasat: 0xdce1e6,
    contur_focus: 0x0969da,
    sapat_adanc: 0xf6f8fa,
    sapat_muchie: 0xd1d9e0,
    cod_fundal: 0xffffff,
    panou_sursa: 0xffffff,
    cap_sursa: 0xeff2f5,
    cap_baza: 0xe1eaf5,
    contur_baza: 0x82a8d7,
    linie: 0xd1d9e0,
    linie_slaba: 0xd1d9e0,
    text: 0x1f2328,
    text_secundar: 0x393f46,
    text_tert: 0x59636e,
    selectie: 0x0550ae,
    pe_selectie: 0xffffff,
    accent: 0x0969da,
    pe_accent: 0xffffff,
    accent_text: 0x0550ae,
    tine: 0x6639ba,
    pe_tine: 0xffffff,
    mod_text: 0x9a6700,
    mod_fundal: 0xfff8c5,
    mod_bara: 0x9a6700,
    mod_inlinie: 0xf2e7a5,
    add_text: 0x1a7f37,
    add_fundal: 0xdafbe1,
    add_bara: 0x1a7f37,
    add_inlinie: 0xaceebb,
    del_text: 0xd1242f,
    del_fundal: 0xffebe9,
    del_bara: 0xd1242f,
    del_inlinie: 0xffcecb,
    set_bara: 0x0550ae,
    ident: 0xd1d9e0,
    before: 0x9a6700,
    after: 0x0550ae,
    ok: 0x1a7f37,
    harta_mod: 0x9a6700,
    harta_add: 0x1a7f37,
    harta_del: 0xd1242f,
    harta_gol: 0xd1d9e0,
    hasura_a: 0xffffff,
    hasura_b: 0xeff2f5,
    s_cuvant: 0xa40e26,
    s_sir: 0x0a3069,
    s_numar: 0x0550ae,
    s_variabila: 0x953800,
    s_comentariu: 0x59636e,
    umbra_mica: 0x260f1115,
    umbra_mare: 0x400f1115,
    voal: 0x660f1115,
    fundal_monitor: 0xc0000000,
    banda_eroare: 0x10d1242f,
    banda_atentie: 0x109a6700,
    inchidere: 0xd32f2f,
    inchidere_apasat: 0xa01b24,
    pe_inchidere: 0xffffff,
    cadre_bune: 0x1f7a3f,
    cadre_lente: 0xb27400,
    pat_sigla: 0xf4f5f7,
}; // --- tipografie: Geist si Geist Mono (SIL OFL 1.1, `fonturi/LICENSE-OFL-1.1-Geist.txt`)
pub const FONT_UI: &str = "Geist";
pub const FONT_MONO: &str = "Geist Mono";

/// Luminanta relativa WCAG a unei culori.
fn luminanta(c: Culoare) -> f64 {
    let canal = |v: u32| {
        let x = v as f64 / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal((c >> 16) & 0xff) + 0.7152 * canal((c >> 8) & 0xff) + 0.0722 * canal(c & 0xff)
}

/// Raportul de contrast WCAG 2.1 intre doua culori opace (1,0 .. 21,0).
pub fn contrast(a: Culoare, b: Culoare) -> f64 {
    let (la, lb) = (luminanta(a), luminanta(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod teste {
    use super::*;

    /// Minimul WCAG AA pentru text normal.
    const AA: f64 = 4.5;

    type Jeton = fn(&Paleta) -> Culoare;

    /// Fiecare pereche text / fundal pe care o deseneaza ecranele, in ambele
    /// moduri. Daca adaugi o culoare de text, adauga-i si perechile aici.
    const PERECHI: &[(&str, Jeton, Jeton)] = &[
        ("text pe fundal", |p| p.text, |p| p.fundal),
        ("text pe suprafata", |p| p.text, |p| p.suprafata),
        ("text pe strat", |p| p.text, |p| p.strat),
        ("text pe apasat", |p| p.text, |p| p.apasat),
        ("text pe cod", |p| p.text, |p| p.cod_fundal),
        ("text pe panoul sursa", |p| p.text, |p| p.panou_sursa),
        ("text pe capul sursei", |p| p.text, |p| p.cap_sursa),
        ("text pe capul bazei", |p| p.text, |p| p.cap_baza),
        ("text pe bloc modificat", |p| p.text, |p| p.mod_fundal),
        ("text pe bloc adaugat", |p| p.text, |p| p.add_fundal),
        ("text pe bloc sters", |p| p.text, |p| p.del_fundal),
        ("text pe in-linie modificat", |p| p.text, |p| p.mod_inlinie),
        ("text pe in-linie adaugat", |p| p.text, |p| p.add_inlinie),
        ("text pe in-linie sters", |p| p.text, |p| p.del_inlinie),
        ("secundar pe fundal", |p| p.text_secundar, |p| p.fundal),
        (
            "secundar pe suprafata",
            |p| p.text_secundar,
            |p| p.suprafata,
        ),
        ("secundar pe strat", |p| p.text_secundar, |p| p.strat),
        ("secundar pe apasat", |p| p.text_secundar, |p| p.apasat),
        ("secundar pe cod", |p| p.text_secundar, |p| p.cod_fundal),
        (
            "secundar pe panoul sursa",
            |p| p.text_secundar,
            |p| p.panou_sursa,
        ),
        (
            "secundar pe capul sursei",
            |p| p.text_secundar,
            |p| p.cap_sursa,
        ),
        (
            "secundar pe capul bazei",
            |p| p.text_secundar,
            |p| p.cap_baza,
        ),
        ("tert pe fundal", |p| p.text_tert, |p| p.fundal),
        ("tert pe suprafata", |p| p.text_tert, |p| p.suprafata),
        ("tert pe strat", |p| p.text_tert, |p| p.strat),
        ("tert pe apasat", |p| p.text_tert, |p| p.apasat),
        ("tert pe cod", |p| p.text_tert, |p| p.cod_fundal),
        ("tert pe panoul sursa", |p| p.text_tert, |p| p.panou_sursa),
        // in interiorul unui bloc diferit, numarul de linie ia culoarea blocului
        (
            "numar de linie in bloc modificat",
            |p| p.mod_text,
            |p| p.mod_fundal,
        ),
        (
            "numar de linie in bloc adaugat",
            |p| p.add_text,
            |p| p.add_fundal,
        ),
        (
            "numar de linie in bloc sters",
            |p| p.del_text,
            |p| p.del_fundal,
        ),
        ("modificat pe suprafata", |p| p.mod_text, |p| p.suprafata),
        ("adaugat pe suprafata", |p| p.add_text, |p| p.suprafata),
        ("sters pe suprafata", |p| p.del_text, |p| p.suprafata),
        ("modificat pe fundal", |p| p.mod_text, |p| p.fundal),
        ("adaugat pe fundal", |p| p.add_text, |p| p.fundal),
        ("sters pe fundal", |p| p.del_text, |p| p.fundal),
        ("text pe selectie", |p| p.pe_selectie, |p| p.selectie),
        ("text pe accent", |p| p.pe_accent, |p| p.accent),
        (
            "accent ca text pe suprafata",
            |p| p.accent_text,
            |p| p.suprafata,
        ),
        ("accent ca text pe fundal", |p| p.accent_text, |p| p.fundal),
        ("text pe „editabil”", |p| p.pe_tine, |p| p.tine),
        ("„scris de tine” pe capul bazei", |p| p.tine, |p| p.cap_baza),
        ("„scris de tine” pe suprafata", |p| p.tine, |p| p.suprafata),
        // sintaxa: pe cele doua panouri si pe fundalurile blocurilor diferite
        ("cuvant cheie pe cod", |p| p.s_cuvant, |p| p.cod_fundal),
        (
            "cuvant cheie pe panoul sursa",
            |p| p.s_cuvant,
            |p| p.panou_sursa,
        ),
        (
            "cuvant cheie pe bloc modificat",
            |p| p.s_cuvant,
            |p| p.mod_fundal,
        ),
        (
            "cuvant cheie pe bloc adaugat",
            |p| p.s_cuvant,
            |p| p.add_fundal,
        ),
        (
            "cuvant cheie pe bloc sters",
            |p| p.s_cuvant,
            |p| p.del_fundal,
        ),
        (
            "cuvant cheie pe in-linie modificat",
            |p| p.s_cuvant,
            |p| p.mod_inlinie,
        ),
        (
            "cuvant cheie pe in-linie adaugat",
            |p| p.s_cuvant,
            |p| p.add_inlinie,
        ),
        (
            "cuvant cheie pe in-linie sters",
            |p| p.s_cuvant,
            |p| p.del_inlinie,
        ),
        ("sir pe cod", |p| p.s_sir, |p| p.cod_fundal),
        ("sir pe panoul sursa", |p| p.s_sir, |p| p.panou_sursa),
        ("sir pe bloc modificat", |p| p.s_sir, |p| p.mod_fundal),
        ("sir pe bloc adaugat", |p| p.s_sir, |p| p.add_fundal),
        ("sir pe bloc sters", |p| p.s_sir, |p| p.del_fundal),
        ("sir pe in-linie modificat", |p| p.s_sir, |p| p.mod_inlinie),
        ("sir pe in-linie adaugat", |p| p.s_sir, |p| p.add_inlinie),
        ("sir pe in-linie sters", |p| p.s_sir, |p| p.del_inlinie),
        ("numar pe cod", |p| p.s_numar, |p| p.cod_fundal),
        (
            "numar pe in-linie modificat",
            |p| p.s_numar,
            |p| p.mod_inlinie,
        ),
        ("variabila pe cod", |p| p.s_variabila, |p| p.cod_fundal),
        (
            "variabila pe panoul sursa",
            |p| p.s_variabila,
            |p| p.panou_sursa,
        ),
        (
            "variabila pe bloc modificat",
            |p| p.s_variabila,
            |p| p.mod_fundal,
        ),
        (
            "variabila pe bloc adaugat",
            |p| p.s_variabila,
            |p| p.add_fundal,
        ),
        (
            "variabila pe bloc sters",
            |p| p.s_variabila,
            |p| p.del_fundal,
        ),
        (
            "variabila pe in-linie modificat",
            |p| p.s_variabila,
            |p| p.mod_inlinie,
        ),
        (
            "variabila pe in-linie adaugat",
            |p| p.s_variabila,
            |p| p.add_inlinie,
        ),
        (
            "variabila pe in-linie sters",
            |p| p.s_variabila,
            |p| p.del_inlinie,
        ),
        ("comentariu pe cod", |p| p.s_comentariu, |p| p.cod_fundal),
        (
            "comentariu pe panoul sursa",
            |p| p.s_comentariu,
            |p| p.panou_sursa,
        ),
        (
            "comentariu pe bloc modificat",
            |p| p.s_comentariu,
            |p| p.mod_fundal,
        ),
        (
            "comentariu pe bloc adaugat",
            |p| p.s_comentariu,
            |p| p.add_fundal,
        ),
        (
            "comentariu pe bloc sters",
            |p| p.s_comentariu,
            |p| p.del_fundal,
        ),
    ];

    /// Abaterile acceptate, cu motivul. Nu se adauga ca sa treaca testul:
    /// fiecare e o decizie, si decizia sta in `JURNAL.md`.
    ///
    /// Un comentariu are gri; cand chiar caracterele lui sunt cele schimbate,
    /// fundalul de in-linie il duce sub 4,5:1. Acolo fundalul mai tare e semnal
    /// suplimentar peste cel al blocului, nu fundalul de referinta al textului.
    /// Decizia lui Mihai, 2026-11-17; pragul de 3,5 ramane pe ambele moduri.
    const ABATERI: &[(&str, Jeton, Jeton, f64)] = &[
        (
            "comentariu pe in-linie modificat",
            |p| p.s_comentariu,
            |p| p.mod_inlinie,
            3.5,
        ),
        (
            "comentariu pe in-linie adaugat",
            |p| p.s_comentariu,
            |p| p.add_inlinie,
            3.5,
        ),
        (
            "comentariu pe in-linie sters",
            |p| p.s_comentariu,
            |p| p.del_inlinie,
            3.5,
        ),
    ];

    const MODURI: [(&str, &Paleta); 2] = [("intunecat", &INTUNECAT), ("luminos", &LUMINOS)];

    /// Cat trebuie sa difere doua suprafete vecine ca sa se vada una pe
    /// alta, ca **raport de contrast** (nu ca diferenta de luminanta: pe
    /// fundal inchis luminanta e aproape plata, si orice prag absolut ar
    /// cere in modul intunecat trepte care l-ar face cenusiu).
    ///
    /// Pe paleta luminoasa de pana la 2026-12-07 cardul pe panza era la
    /// 1,017 si hover-ul pe card la 1,037 — adica nimic: cardurile pluteau
    /// si hover-ul nu se vedea („pe Light nu arata foarte bine"). 1,06 e
    /// pragul de la care treapta se distinge si pe un LCD de birou, si il
    /// trec amandoua paletele.
    const PAS_SUPRAFATA: f64 = 1.06;

    /// Treptele de suprafata, si cine trebuie sa se vada peste cine.
    /// `fundal` e panza, `suprafata` cardul de pe ea, `strat` randul sub
    /// mouse, `apasat` randul in timpul clicului. Zonele „sapate" nu sunt
    /// aici: in modul intunecat adancimea lor vine din umbra interioara, nu
    /// din culoarea fundului (`Sapat` in `comune.slint`).
    const TREPTE: &[(&str, Jeton, Jeton)] = &[
        ("cardul pe panza", |p| p.suprafata, |p| p.fundal),
        ("hover-ul pe card", |p| p.strat, |p| p.suprafata),
        ("apasarea pe hover", |p| p.apasat, |p| p.strat),
        ("conturul pe card", |p| p.linie, |p| p.suprafata),
    ];

    #[test]
    fn treptele_de_suprafata_se_vad_una_pe_alta_in_ambele_moduri() {
        let mut cazute = Vec::new();
        for (m, p) in MODURI {
            for &(nume, a, b) in TREPTE {
                let pas = contrast(a(p), b(p));
                if pas < PAS_SUPRAFATA {
                    cazute.push(format!("{m}: {nume}: {pas:.3} (minim {PAS_SUPRAFATA})"));
                }
            }
        }
        assert!(
            cazute.is_empty(),
            "trepte de suprafata care nu se vad:\n{}",
            cazute.join("\n")
        );
    }

    #[test]
    fn fiecare_pereche_text_fundal_trece_contrastul_aa_in_ambele_moduri() {
        let mut cazute = Vec::new();
        for (m, p) in MODURI {
            for &(nume, fg, bg) in PERECHI {
                let r = contrast(fg(p), bg(p));
                if r < AA {
                    cazute.push(format!("{m}: {nume}: {r:.2}:1 (minim {AA})"));
                }
            }
        }
        assert!(
            cazute.is_empty(),
            "contrast insuficient:\n{}",
            cazute.join("\n")
        );
    }

    #[test]
    fn abaterile_acceptate_sunt_tot_peste_minimul_notat() {
        for (m, p) in MODURI {
            for &(nume, fg, bg, minim) in ABATERI {
                let r = contrast(fg(p), bg(p));
                assert!(
                    r >= minim,
                    "{m}: {nume}: {r:.2}:1, sub {minim} notat in abateri"
                );
            }
        }
    }

    #[test]
    fn contrastul_e_calculat_ca_in_wcag() {
        // reperele din specificatie: alb/negru = 21:1, o culoare cu ea insasi = 1:1
        assert!((contrast(0xffffff, 0x000000) - 21.0).abs() < 0.01);
        assert!((contrast(LUMINOS.selectie, LUMINOS.selectie) - 1.0).abs() < 1e-9);
        // valoarea din macheta veche, respinsa: text-tert pe fundalul de cod
        assert!((contrast(0x9c978b, 0xffffff) - 2.91).abs() < 0.01);
    }

    #[test]
    fn modurile_se_aleg_dupa_nume() {
        assert_eq!(Mod::din_nume("intunecat"), Some(Mod::Intunecat));
        assert_eq!(Mod::din_nume(" Întunecat "), Some(Mod::Intunecat)); // diacritice-permise: date de test
        assert_eq!(Mod::din_nume("luminos"), Some(Mod::Luminos));
        assert_eq!(Mod::din_nume("verde"), None);
        for m in [Mod::Intunecat, Mod::Luminos] {
            assert_eq!(Mod::din_nume(m.nume()), Some(m));
        }
        assert_eq!(Mod::default(), Mod::Intunecat);
        assert_eq!(Mod::Intunecat.paleta(), &INTUNECAT);
    }

    #[test]
    fn cele_doua_palete_chiar_difera() {
        // o paleta copiata din cealalta ar trece toate testele de contrast
        assert_ne!(INTUNECAT.fundal, LUMINOS.fundal);
        assert!(
            luminanta(INTUNECAT.fundal) < 0.05,
            "fondul intunecat nu e intunecat"
        );
        assert!(
            luminanta(LUMINOS.fundal) > 0.8,
            "fondul luminos nu e luminos"
        );
        assert!(luminanta(INTUNECAT.text) > luminanta(INTUNECAT.fundal));
        assert!(luminanta(LUMINOS.text) < luminanta(LUMINOS.fundal));
    }
}
