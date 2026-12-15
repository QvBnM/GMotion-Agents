//! Garda de cost pentru motor.
//!
//! Plafon pe **numarul de pasi**, nu pe timp: un test pe timpi trece azi si
//! cade aleator peste o luna, pe o masina incarcata. Pasii sunt deterministi,
//! deci plafonul inseamna ceva.
//!
//! Istoria pe care o pazeste: pana la etapa 20, `scor_similaritate` trecea,
//! pentru fiecare token, prin toate aparitiile lui din celalalt text. Pe SQL,
//! unde `select` si `from` apar de mii de ori, costul crestea cubic — 38 s pe
//! un obiect de 16.000 de linii, 400 s pe 32.000.

// I/O are voie aici (fixture-uri, ceas); `rust/core/clippy.toml` e pentru biblioteca.
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use gmotion_core::normalizare::tokeni_scor;
use gmotion_core::seqmatch::SequenceMatcher;

fn obiect(n_blocuri: usize, modifica: bool) -> String {
    let mut s = String::from("CREATE PROCEDURE p AS\nBEGIN\n");
    for i in 0..n_blocuri {
        let v = if modifica && i % 37 == 0 { i + 1 } else { i };
        s.push_str(&format!(
            "SELECT col_{i}, alt_{i} FROM dbo.Tabela_{i} WITH (NOLOCK)\n  WHERE id = {v} AND activ = 1\n  ORDER BY col_{i}\n\n"
        ));
    }
    s.push_str("END\n");
    s
}

/// 8.000 de linii, ~32.000 de token-uri. Bucla din difflib facea aici
/// ~960.000.000 de pasi; automatul de sufixe face sub un milion.
#[test]
fn scorul_pe_un_obiect_mare_nu_redevine_patratic() {
    let a = gmotion_core::pregateste_afisare(&obiect(2000, false));
    let b = gmotion_core::pregateste_afisare(&obiect(2000, true));
    let ta = tokeni_scor(&a);
    let tb = tokeni_scor(&b);
    assert!(ta.len() > 30_000, "cazul cere un obiect mare: {}", ta.len());

    let sm = SequenceMatcher::new(&ta, &tb);
    let potriviri: usize = sm.matching_blocks().iter().map(|x| x.2).sum();
    assert!(potriviri > 0);

    const PLAFON: u64 = 5_000_000;
    assert!(
        sm.operatii() < PLAFON,
        "cautarea a facut {} pasi, peste plafonul de {PLAFON}: a redevenit patratica in aparitii",
        sm.operatii()
    );
}

/// Plafonul pentru `plasare::plasari`, drumul pe care-l face editorul la
/// fiecare deschidere de obiect. Pana la etapa 20 `cel_mai_apropiat`
/// token-iza toate blocurile tintei pentru **fiecare** bloc fara pereche:
/// 8,5 s la 3.200 de instructiuni (auditul 2026-11-23).
///
/// Cazul greu nu e „tinta are jumatate din blocuri" — acolo blocurile tintei
/// sunt toate imperecheate, deci niciunul nu e candidat si cautarea nu costa
/// nimic. Greu e cand **amandoua** partile au blocuri fara pereche si fara
/// nicio asemanare intre ele: atunci fiecare bloc al martorului se compara cu
/// fiecare bloc liber al tintei. Garda e pe **numarul de comparatii**
/// (`RaportPlasare::comparatii`), nu pe timp.
/// `g` grupuri de forma „o ancora, doua blocuri numai in martor, doua blocuri
/// numai in tinta". Ancorele tin golurile mici (sub `MAX_PRODUS_ALINIERE`,
/// altfel imperecherea cade pozitional si **tot** iese „modificat", deci
/// nimic nu mai e fara pereche si cautarea nu mai costa nimic), dar blocurile
/// fara pereche se aduna peste tot obiectul: `2g` in martor contra `2g` libere
/// in tinta, adica `4g^2` comparatii.
fn fara_nicio_pereche(g: usize) -> (String, String) {
    let mut a = String::new();
    let mut b = String::new();
    for i in 0..g {
        let ancora = format!("SELECT comun_{i} FROM dbo.Comun_{i};\n");
        a.push_str(&ancora);
        b.push_str(&ancora);
        a.push_str(&format!("SELECT coloana_{i} FROM dbo.Tabela_{i};\n"));
        a.push_str(&format!("DELETE FROM dbo.Vechi_{i} WHERE id = {i};\n"));
        b.push_str(&format!("EXEC dbo.procedura_{i} @parametru = {i};\n"));
        b.push_str(&format!("PRINT 'mesajul numarul {i}';\n"));
    }
    (a, b)
}

#[test]
fn plasarile_pe_un_obiect_mare_nu_sunt_patratice() {
    let comparatii = |n: usize| -> usize {
        let (a, b) = fara_nicio_pereche(n);
        let al = gmotion_core::aliniaza_cu(&a, &b, false);
        gmotion_core::plasari_aliniere_cu_raport(&al, &b, false)
            .1
            .comparatii
    };
    let (p60, p120) = (comparatii(60), comparatii(120));
    assert!(p60 > 1000 && p120 > p60, "{p60} -> {p120}");
    // patratic, dar nu mai rau: dublarea obiectului nu inmulteste cu 8
    assert!(
        p120 < p60 * 5,
        "comparatiile cresc mai repede decat patratic: {p60} -> {p120}"
    );
}

/// Plafonul de cost al lui `plasari` **se atinge** si se raporteaza: fara
/// proba asta, plafonul ar fi cod pe care nu l-a vazut nimeni lucrand (B-5 din
/// auditul 2026-11-23-clever-cerf cerea plafonul; un plafon netestat nu apara
/// nimic). Vazut cazand cu plafonul ridicat la `usize::MAX`.
#[test]
fn plafonul_de_cost_al_plasarilor_se_vede_lucrand() {
    let (a, b) = fara_nicio_pereche(250);
    let al = gmotion_core::aliniaza_cu(&a, &b, false);
    let (plasari, raport) = gmotion_core::plasari_aliniere_cu_raport(&al, &b, false);
    assert!(
        raport.degradate > 0,
        "plafonul nu s-a atins: {raport:?} pe {} plasari",
        plasari.len()
    );
    // degradat nu inseamna pierdut: fiecare bloc care difera are tot o plasare
    assert!(
        plasari.len() >= 500,
        "{} plasari, {raport:?}",
        plasari.len()
    );
}

/// Segmentarea unei instructiuni care nu se termina niciodata (`UPDATE` fara
/// `SET`, `MERGE` fara `;`) ramane **liniara**. Pana pe 2026-11-24 starea se
/// recalcula renormalizand instructiunea intreaga la fiecare linie: 94 ms la
/// 500 de linii, 7.020 ms la 4.000. Masura e numarul de normalizari
/// (`Segmentare::normalizari`), nu timpul. Vazut cazand cu starea incrementala
/// si plafonul scoase: 125.751 -> 501.501 normalizari la dublarea liniilor.
#[test]
fn instructiunea_neterminata_nu_e_patratica() {
    for prefix in [
        "UPDATE dbo.Tinta",
        "MERGE dbo.t AS x USING dbo.s AS y ON x.id = y.id",
    ] {
        let text = |n: usize| -> String {
            let mut s = format!("{prefix}\n");
            for i in 0..n {
                s.push_str(&format!("SELECT {i} FROM dbo.T{i}\n\n"));
            }
            s
        };
        let normalizari = |n: usize| gmotion_core::segmenteaza(&text(n), false).normalizari;
        let (n1, n2) = (normalizari(500), normalizari(1000));
        assert!(n1 > 0 && n2 > 0, "{prefix}: {n1} {n2}");
        // liniar: dublarea liniilor dubleaza normalizarile. Patratic ar da x4.
        assert!(
            n2 < n1 * 3,
            "{prefix}: normalizarile cresc patratic, {n1} -> {n2}"
        );
        // si plafonul taie instructiunea, ca sa nu inghita obiectul
        let s = gmotion_core::segmenteaza(&text(1000), false);
        assert_eq!(s.instructiuni_retezate, 1, "{prefix}");
        assert!(s.blocuri.len() > 100, "{prefix}: {}", s.blocuri.len());
    }
}

/// K-CORE-11: `structura::verifica` numara liniile fiecarei probleme de la
/// inceputul textului: patratic in numarul de probleme (100 KB de paranteze
/// neinchise: 33 s). Functia nu numara pasi, deci garda e pe timp, cu o
/// marja de peste 100 de ori fata de forma liniara (sub 0,1 s aici).
#[test]
fn structura_nu_e_patratica_in_probleme() {
    let text = "(\n".repeat(50_000);
    let start = std::time::Instant::now();
    let p = gmotion_core::structura::verifica(&text);
    let durata = start.elapsed();
    assert_eq!(p.len(), 50_000);
    assert_eq!(p.last().map(|x| x.linie), Some(50_000));
    assert!(
        durata < std::time::Duration::from_secs(5),
        "structura::verifica pe 50.000 de probleme: {durata:?}"
    );
}

/// K-CORE-10: evidentierea din interiorul unui bloc (`SequenceMatcher` pe
/// tokeni) era patratica pe o linie lunga cu tokeni repetati: un `IN (...)`
/// de 24 KB cu alte valori tinea editorul ~27 s la deschidere. Peste un
/// plafon de pasi, blocul se marcheaza intreg, si se spune. Garda pe timp are
/// marja larga (era 120 s in debug pe cazul de aici; cu plafonul, ~4 s).
#[test]
fn evidentierea_unei_linii_lungi_are_plafon() {
    let lista = |p: &str, n: usize| {
        (0..n)
            .map(|i| format!("{p}{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let a = format!("SELECT x FROM t WHERE id IN ({})", lista("a", 8000));
    let b = format!("SELECT x FROM t WHERE id IN ({})", lista("b", 8000));
    let start = std::time::Instant::now();
    let al = gmotion_core::aliniere::aliniaza(&a, &b);
    let durata = start.elapsed();
    assert!(
        durata < std::time::Duration::from_secs(20),
        "aliniaza pe un IN de 8000 de valori: {durata:?}"
    );
    assert!(!al.diferente().is_empty());
    assert_eq!(al.blocuri_fara_cuvinte, 1, "se spune, nu tacut");
    // un bloc obisnuit isi pastreaza evidentierea pe cuvinte
    let al = gmotion_core::aliniere::aliniaza(
        "SELECT a FROM t WHERE x = 1",
        "SELECT a FROM t WHERE x = 2",
    );
    assert_eq!(al.blocuri_fara_cuvinte, 0);
}

/// K-CORE-16: `e_cte` cauta `)`-ul listei de coloane pana la capatul
/// batch-ului pentru fiecare `, nume (`: patratic pe parantezele neinchise
/// (14 s in debug pe cazul de aici). Functia nu numara pasi, deci garda e pe
/// timp, cu marja larga fata de forma liniara.
#[test]
fn cte_ul_nu_e_patratic_pe_paranteze_neinchise() {
    // `, a (` intra in lista de coloane; `WITH a AS (` in corpul CTE-ului,
    // pe care `sfarsit_cte` il sare cautand `)`-ul
    for bucata in [", a (\n", "WITH a AS (\n"] {
        let text = bucata.repeat(30_000);
        let start = std::time::Instant::now();
        let s = gmotion_core::script::analizeaza(&text);
        let durata = start.elapsed();
        assert!(s.instructiuni.is_empty());
        assert!(
            durata < std::time::Duration::from_secs(3),
            "analizeaza pe 30.000 de {bucata:?}: {durata:?}"
        );
    }
}

/// K-CORE-17: corpul fiecarui `IF` se calculeaza; pe blocuri neinchise, pe
/// `IF`-uri puse unul in altul sau pe instructiuni lungi nu are voie sa
/// devina patratic (sau sa umple stiva).
#[test]
fn corpul_if_ului_nu_e_patratic() {
    for bucata in [
        "IF 1=1 BEGIN\n",
        "IF 1=1\n",
        "IF (1=1\n",
        "IF 1=1 SELECT CASE\n",
        "IF 1=1 UPDATE dbo.T\nSET a = 1\n",
    ] {
        let text = bucata.repeat(30_000);
        let start = std::time::Instant::now();
        let _ = gmotion_core::script::analizeaza(&text);
        let durata = start.elapsed();
        assert!(
            durata < std::time::Duration::from_secs(5),
            "analizeaza pe 30.000 de {bucata:?}: {durata:?}"
        );
    }
}
