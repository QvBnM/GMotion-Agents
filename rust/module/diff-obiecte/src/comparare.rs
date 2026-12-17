//! Compararea unei baze fata de referinta: ce lipseste, ce e in plus, ce e
//! identic, ce difera.
//!
//! **Se strica astfel:** un obiect e pus in categoria gresita — cel mai rau,
//! raportat ca identic cand nu e, fiindca atunci nu-l mai deschide nimeni ca sa
//! vada. De-aia clasificarea trece prin hash **si** prin scor, in ordinea asta.
//!
//! Portat din `_comparatie` din `mostenire/app.py`, cu aceeasi ordine de
//! decizie. Diferenta: aici nu se tin token-ii in memorie pentru fiecare obiect
//! din fiecare baza.

use std::collections::BTreeMap;

use gmotion_core::{
    amprenta_comentarii, calc_hash, hinturi, normalizeaza, pregateste_afisare, scor_similaritate,
};
use gmotion_db::{Obiect, Setari};
use serde::{Deserialize, Serialize};

/// In ce categorie cade un obiect comparat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Categorie {
    /// Exista in referinta, lipseste din baza comparata.
    Lipsa,
    /// Exista in ambele, dar difera.
    Diferit,
    /// Exista doar in baza comparata.
    Extra,
    /// Criptat (`WITH ENCRYPTION`) in referinta sau in baza comparata: codul
    /// nu se poate citi, deci nu se compara si nu se deployeaza. Pana la audit
    /// obiectele criptate se sareau la citire, deci in tinta pareau „lipsa" si
    /// deploy-ul le-ar fi suprascris.
    Criptat,
}

impl Categorie {
    pub fn eticheta(self) -> &'static str {
        match self {
            Categorie::Lipsa => "lipsa",
            Categorie::Diferit => "diferit",
            Categorie::Extra => "extra",
            Categorie::Criptat => "criptat",
        }
    }
}

/// Un rand din lista de rezultate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rand {
    pub id: usize,
    /// `schema.nume`.
    pub obiect: String,
    pub baza: String,
    /// `None` pentru `Lipsa` si `Extra`: nu exista cu ce compara.
    pub scor: Option<f64>,
    pub rezumat: String,
    pub tip: String,
    pub categorie: Categorie,
    /// Hash-urile celor doua versiuni, pentru reluarea unei sesiuni: daca
    /// obiectul s-a schimbat intre timp pe server, progresul salvat nu mai e
    /// valabil pentru el.
    pub hash_referinta: Option<String>,
    pub hash_curent: Option<String>,
    /// Ultima modificare (`sys.objects.modify_date`) a obiectului din baza
    /// comparata; pentru `Lipsa`, a celui din martor. Coloana „Ultima
    /// modificare" din v3.4. `None` cand sursa nu o stie (instantaneu vechi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modificat: Option<String>,
    /// Data crearii, din aceeasi parte ca `modificat` (etapa 27).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creat: Option<String>,
    /// Amprenta **exacta** a versiunii din baza comparata (cu comentarii si
    /// spatii): un text final facut peste alta versiune nu mai e valabil,
    /// chiar daca diferenta e doar un comentariu (F-D5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exacta_curent: Option<String>,
    /// Cat la suta din obiect e atins, ponderat pe marimea blocurilor
    /// (`gmotion_core::Masura::schimbat`). Langa `scor`, nu in locul lui:
    /// scorul spune cat seamana textele, asta spune cat s-a schimbat. O
    /// instructiune schimbata din patruzeci da scor ~98 si `schimbat` ~2,5,
    /// dar un obiect rescris pe jumatate da scor ~50 si `schimbat` ~50 — la
    /// scor mic cele doua se apropie, la scor mare `schimbat` e cel care se
    /// citeste (etapa 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schimbat: Option<f64>,
}

/// Cat de departe a ajuns compararea. Platforma o publica prin metoda comuna
/// `progres`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progres {
    pub mesaj: String,
    pub procent: u8,
    pub gata: bool,
}

/// Numarul de obiecte pe categorii, pentru rezumatul de sus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Numaratoare {
    pub total_referinta: usize,
    pub identice: usize,
    pub diferite: usize,
    pub lipsa: usize,
    pub extra: usize,
    pub criptate: usize,
}

/// Forma pregatita a unui obiect: ce e nevoie pentru comparare, calculat o
/// singura data.
///
/// `afisare` se pastreaza fiindca diff-ul se face pe ea, nu pe forma
/// normalizata. `hash` se calculeaza din forma normalizata.
#[derive(Debug, Clone)]
pub struct ObiectPregatit {
    pub tip: String,
    /// Textul exact din baza. **Asta** se deployeaza: `afisare` are, in afara
    /// sirurilor, terminatoarele unificate, spatiile de la capat de linie si
    /// liniile goale de la margini sterse, deci nu e octet cu octet obiectul
    /// din baza (v3.4 deploya `afisare`).
    pub definitie: String,
    /// `ANSI_NULLS` / `QUOTED_IDENTIFIER` cu care a fost creat; se refac la
    /// deploy.
    pub setari: Option<Setari>,
    pub afisare: String,
    pub hash: String,
    /// Hinturile de blocare (`gmotion_core::hinturi`): normalizarea le sterge,
    /// deci un obiect care difera doar prin ele ar iesi identic (F-M3).
    pub hinturi: String,
    /// Amprenta comentariilor (`gmotion_core::amprenta_comentarii`): acelasi
    /// mecanism ca la hinturi. Normalizarea sterge comentariile, deci un
    /// obiect care difera doar intr-un comentariu ieseau „identic" si nu
    /// ajungea niciodata in lista (etapa 30; decizia e in `JURNAL.md`).
    pub comentarii: String,
    /// `Obiect::modificat`, purtat pana pe `Rand`.
    pub modificat: Option<String>,
    /// `Obiect::creat`, la fel.
    pub creat: Option<String>,
    /// `Obiect::semnat`: in tinta, deploy-ul ii scoate semnatura (K-DEPLOY-13).
    pub semnat: bool,
}

impl ObiectPregatit {
    pub fn din(o: &Obiect) -> Self {
        let normalizat = normalizeaza(&o.definitie);
        ObiectPregatit {
            tip: o.tip.clone(),
            definitie: o.definitie.clone(),
            setari: o.setari,
            afisare: pregateste_afisare(&o.definitie),
            hash: calc_hash(&normalizat),
            hinturi: hinturi(&o.definitie),
            comentarii: amprenta_comentarii(&o.definitie),
            modificat: o.modificat.clone(),
            creat: o.creat.clone(),
            semnat: o.semnat,
        }
    }
}

/// Setarile de sesiune care difera intre doua versiuni ale aceluiasi obiect.
///
/// Nu se vad in text, dar schimba comportamentul la executie: pe serverul
/// real, ~21% din obiecte aveau `QUOTED_IDENTIFIER OFF`, iar un deploy rulat
/// din SSMS le-ar fi schimbat. Daca setarile unei parti nu se stiu
/// (instantaneu vechi), nu se afirma nimic: lista goala.
pub fn setari_diferite(a: Option<Setari>, b: Option<Setari>) -> Vec<&'static str> {
    let (Some(a), Some(b)) = (a, b) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    if a.quoted_identifier != b.quoted_identifier {
        v.push("QUOTED_IDENTIFIER");
    }
    if a.ansi_nulls != b.ansi_nulls {
        v.push("ANSI_NULLS");
    }
    v
}

/// Ce difera intre doua versiuni fara sa se vada in textul normalizat: setarile
/// de creare si hinturile de blocare (`hinturi`). Apare in „Difera in" ca o
/// eticheta proprie, ca setarile. Tot aici intra si amprenta comentariilor
/// (`comentarii`), din acelasi motiv: normalizarea le sterge.
pub fn diferente_ascunse(a: &ObiectPregatit, b: &ObiectPregatit) -> Vec<&'static str> {
    let mut v = setari_diferite(a.setari, b.setari);
    if a.hinturi != b.hinturi {
        v.push("hinturi");
    }
    if a.comentarii != b.comentarii {
        v.push("comentarii");
    }
    v
}

/// Obiectele unei baze, indexate pe `schema.nume`.
pub type Baza = BTreeMap<String, ObiectPregatit>;

pub fn pregateste(obiecte: &[Obiect]) -> Baza {
    obiecte
        .iter()
        .map(|o| (o.id(), ObiectPregatit::din(o)))
        .collect()
}

/// Numele sub care intra un text lipit in comparare. Acelasi in fereastra
/// si in `cli`, ca randul sa arate la fel pe amandoua drumurile. Doar cand
/// [`obiect_din_cod`] nu gaseste un obiect numit in cod.
pub const NUME_TEXT_LIPIT: (&str, &str, &str) = ("dbo", "cod_lipit", "P");

/// Obiectul pe care il defineste un text lipit: primul `CREATE` / `ALTER` de
/// procedura, functie, view, trigger sau tabel, cautat pe rand in texte
/// (de obicei After, apoi Before). `(schema, nume, tip)`, cu `dbo` cand
/// schema lipseste; un `DROP` nu defineste obiectul, deci nu conteaza.
/// `None` daca niciun text nu defineste un obiect: atunci
/// cine cheama isi alege numele (fereastra: „Sesiune N", `cli`:
/// [`NUME_TEXT_LIPIT`]). Lexerul e cel din `core`, ca numele sa iasa la fel
/// ca in compararea scripturilor.
pub fn obiect_din_cod(texte: &[&str]) -> Option<(String, String, String)> {
    use gmotion_core::script::{Actiune, FelObiect};
    texte.iter().find_map(|t| {
        gmotion_core::script::instructiuni(t)
            .into_iter()
            .find_map(|i| {
                if !i.actiune.e_definitie() || i.actiune == Actiune::Stergere {
                    return None;
                }
                let tip = match i.fel {
                    FelObiect::Procedura => "P",
                    FelObiect::Functie => "FN",
                    FelObiect::View => "V",
                    FelObiect::Trigger => "TR",
                    FelObiect::Tabel => "U",
                    _ => return None,
                };
                Some((
                    i.schema.unwrap_or_else(|| "dbo".into()),
                    i.nume,
                    tip.to_string(),
                ))
            })
    })
}

/// Ce iese din `compara_texte`: comparatia si cele doua baze pregatite, in
/// forma pe care o asteapta restul codului (lista, deploy, afisare).
#[derive(Debug, Clone)]
pub struct TexteComparate {
    pub comparare: Comparare,
    /// Martorul pregatit, cu un singur obiect.
    pub referinta: Baza,
    /// Baza modificata, sub numele dat. Una singura, dar in forma pe care o
    /// asteapta restul codului.
    pub tinte: Vec<(String, Baza)>,
}

/// Compararea a doua texte, fara server si fara instantaneu: fiecare text e
/// un singur obiect; martorul se numeste `nume_referinta`, baza modificata
/// `nume_tinta`. Numele intra in rezultat, deci cine cheama le da in limba
/// lui („Before" / „After" in `cli`).
///
/// **Un singur motor.** Fereastra (ecranul de comparare offline) si `cli`
/// (`gmotion compara-texte`) intra amandoua pe aici; o a doua pregatire a
/// textelor ar putea da alt rezultat pe un drum decat pe celalalt.
/// `None` daca vreunul dintre texte e gol: ce raspunde omului tine de cine
/// cheama, fiindca mesajul e in limba lui.
pub fn compara_texte(
    sursa: &str,
    tinta: &str,
    nume_referinta: &str,
    nume_tinta: &str,
) -> Option<TexteComparate> {
    if sursa.trim().is_empty() || tinta.trim().is_empty() {
        return None;
    }
    let (schema, nume, tip) = obiect_din_cod(&[tinta, sursa]).unwrap_or_else(|| {
        let (s, n, t) = NUME_TEXT_LIPIT;
        (s.into(), n.into(), t.into())
    });
    let p = PerecheTexte {
        schema,
        nume,
        tip,
        before: sursa.to_string(),
        after: tinta.to_string(),
    };
    Some(compara_perechi(&[p], nume_referinta, nume_tinta))
}

/// O pereche de texte (Before / After) si obiectul sub care intra in
/// comparare. Numele il da cine cheama: in fereastra, unul stabil pe sesiune.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerecheTexte {
    pub schema: String,
    pub nume: String,
    pub tip: String,
    pub before: String,
    pub after: String,
}

/// Mai multe perechi de texte intr-o singura comparare: Before-urile sunt
/// martorul, After-urile baza `nume_tinta`, fiecare pereche un obiect. Asa
/// sesiunile offline intra in editor ca obiectele unei comparari obisnuite
/// (etapa 46), pe acelasi motor ca [`compara_texte`]. Doua perechi cu acelasi
/// `schema.nume` s-ar suprapune: numele unice sunt treaba celui care cheama.
pub fn compara_perechi(
    perechi: &[PerecheTexte],
    nume_referinta: &str,
    nume_tinta: &str,
) -> TexteComparate {
    let obiect = |p: &PerecheTexte, text: &str| Obiect {
        schema: p.schema.clone(),
        nume: p.nume.clone(),
        tip: p.tip.clone(),
        definitie: text.to_string(),
        setari: None,
        modificat: None,
        creat: None,
        semnat: false,
    };
    let inainte: Vec<Obiect> = perechi.iter().map(|p| obiect(p, &p.before)).collect();
    let dupa: Vec<Obiect> = perechi.iter().map(|p| obiect(p, &p.after)).collect();
    let s = pregateste(&inainte);
    let tinte = vec![(nume_tinta.to_string(), pregateste(&dupa))];
    let comparare = compara(nume_referinta, &s, &tinte, |_| {});
    TexteComparate {
        comparare,
        referinta: s,
        tinte,
    }
}

/// Rezultatul unei comparari complete.
#[derive(Debug, Clone)]
pub struct Comparare {
    pub referinta: String,
    pub baze: Vec<String>,
    pub randuri: Vec<Rand>,
    pub numaratoare: Numaratoare,
}

/// Scorul unui obiect diferit nu poate fi afisat 100: rotunjirea la doua
/// zecimale ar spune „identic" despre ceva care nu e.
fn scor_afisat(scor: f64) -> f64 {
    if scor >= 100.0 {
        99.99
    } else {
        scor
    }
}

/// Compara fiecare baza cu referinta.
///
/// Ordinea de decizie, aceeasi ca in versiunea Python, si conteaza:
///
/// 1. obiectul lipseste din baza -> `Lipsa`;
///    apoi, definitie goala intr-una din parti -> `Criptat`;
/// 2. hash-urile formelor normalizate sunt egale -> identic;
/// 3. altfel -> `Diferit`, cu scor si rezumat.
///
/// Versiunea Python mai avea un pas: „scor 100 -> identic". Scorul e rotunjit
/// la doua zecimale, deci pe obiecte mari (10.000+ token-uri) un `NOT` sters
/// dadea 99,995 -> 100 -> „identic", si modificarea nu ajungea nici in lista,
/// nici in deploy. Scos la auditul din 2026-11-17; hash-ul e deja calculat pe
/// forma normalizata, deci ce e cosmetic e prins la pasul 2.
///
/// Pasul 2 inainte de 3 e optimizarea care conteaza: pe baze aproape identice,
/// majoritatea obiectelor se opresc la comparatia de hash-uri.
pub fn compara(
    referinta: &str,
    ref_obiecte: &Baza,
    altele: &[(String, Baza)],
    progres: impl FnMut(Progres),
) -> Comparare {
    match compara_cu_oprire(referinta, ref_obiecte, altele, progres, || true) {
        Some(c) => c,
        // `continua` intoarce mereu `true`, deci nu se poate opri
        None => unreachable!("fara oprire, compararea ajunge la capat"),
    }
}

/// Ca [`compara`], dar se opreste daca `continua()` spune `false`: se
/// intreaba inainte de fiecare obiect din referinta, deci oprirea vine cel
/// mult dupa un obiect. `None` = oprita.
///
/// Fara asta, „Anuleaza" din fereastra intorcea ecranul pe loc, dar firul
/// compararii ardea procesorul pana la capat (P8 din auditul QA).
pub fn compara_cu_oprire(
    referinta: &str,
    ref_obiecte: &Baza,
    altele: &[(String, Baza)],
    mut progres: impl FnMut(Progres),
    mut continua: impl FnMut() -> bool,
) -> Option<Comparare> {
    let mut randuri = Vec::new();
    let mut n = Numaratoare {
        total_referinta: ref_obiecte.len(),
        ..Numaratoare::default()
    };
    let mut id = 0usize;
    let total = ref_obiecte.len().max(1);
    // numele fiecarei baze comparate, cu litere mici -> primul nume real cu
    // aceleasi litere. Construit lenes, o data pe baza, la primul obiect care
    // lipseste din ea: inainte se parcurgeau toate cheile bazei pentru fiecare
    // lipsa (12.000 x 12.000 la un prim deploy, ~0,6 s aici si de 2-4 ori mai
    // mult pe procesor slab — audit viteza 2026-12-16, K-VIT-MOTOR-3).
    // `BTreeMap` da cheile in ordine, iar indexul pastreaza prima: acelasi
    // raspuns ca inainte si in cazul rar cu doua variante.
    let mut variante: Vec<Option<std::collections::HashMap<String, &str>>> =
        vec![None; altele.len()];

    progres(Progres {
        mesaj: format!(
            "Before '{referinta}': {} obiecte. Incep compararea...",
            ref_obiecte.len()
        ),
        procent: 5,
        gata: false,
    });

    for (idx, (nume, r)) in ref_obiecte.iter().enumerate() {
        if !continua() {
            tracing::info!(target: "gmotion::modul", facute = idx, "compararea a fost oprita");
            return None;
        }
        if idx % 1000 == 0 && idx > 0 {
            let procent = 5 + (85 * idx / total) as u8;
            progres(Progres {
                mesaj: format!("Compar obiectele: {idx}/{total}"),
                procent,
                gata: false,
            });
        }
        for (i_baza, (baza, obiecte)) in altele.iter().enumerate() {
            let Some(c) = obiecte.get(nume) else {
                n.lipsa += 1;
                // o varianta care difera doar prin majuscule exista in baza:
                // pe o colatie case-insensitive (implicita la SQL Server)
                // deploy-ul o va **modifica**, nu va crea un obiect nou, deci
                // randul trebuie s-o spuna (C8 din auditul QA)
                let index = variante[i_baza].get_or_insert_with(|| {
                    let mut m = std::collections::HashMap::with_capacity(obiecte.len());
                    for k in obiecte.keys() {
                        m.entry(k.to_ascii_lowercase()).or_insert(k.as_str());
                    }
                    m
                });
                let varianta = index
                    .get(&nume.to_ascii_lowercase())
                    .map(|v| (*v).to_string());
                randuri.push(Rand {
                    id,
                    obiect: nume.clone(),
                    baza: baza.clone(),
                    scor: None,
                    rezumat: match &varianta {
                        Some(v) => format!("lipseste; in baza exista {v} (difera majusculele)"),
                        None => "lipseste complet".to_string(),
                    },
                    tip: r.tip.clone(),
                    categorie: Categorie::Lipsa,
                    hash_referinta: Some(r.hash.clone()),
                    hash_curent: None,
                    modificat: r.modificat.clone(),
                    creat: r.creat.clone(),
                    exacta_curent: None,
                    schimbat: None,
                });
                id += 1;
                continue;
            };
            if r.definitie.is_empty() || c.definitie.is_empty() {
                n.criptate += 1;
                randuri.push(Rand {
                    id,
                    obiect: nume.clone(),
                    baza: baza.clone(),
                    scor: None,
                    rezumat: "criptat: nu se poate compara".into(),
                    tip: r.tip.clone(),
                    categorie: Categorie::Criptat,
                    hash_referinta: Some(r.hash.clone()),
                    hash_curent: Some(c.hash.clone()),
                    modificat: c.modificat.clone(),
                    creat: c.creat.clone(),
                    exacta_curent: Some(crate::plan::amprenta_exacta(c)),
                    schimbat: None,
                });
                id += 1;
                continue;
            }
            if c.hash == r.hash {
                // acelasi text, dar setarile de creare pot diferi: cu
                // `QUOTED_IDENTIFIER OFF` un `"a"` e sir, cu ON e coloana.
                // Nu se vede in text, deci pana la auditul QA (C6) obiectul
                // era numarat identic si nu se putea deploia.
                let setari = diferente_ascunse(r, c);
                if setari.is_empty() {
                    n.identice += 1;
                    continue;
                }
                n.diferite += 1;
                randuri.push(Rand {
                    id,
                    obiect: nume.clone(),
                    baza: baza.clone(),
                    // textul e acelasi: un procent de similaritate ar minti
                    scor: None,
                    rezumat: format!("difera doar in: {}", setari.join(", ")),
                    tip: r.tip.clone(),
                    categorie: Categorie::Diferit,
                    hash_referinta: Some(r.hash.clone()),
                    hash_curent: Some(c.hash.clone()),
                    modificat: c.modificat.clone(),
                    creat: c.creat.clone(),
                    exacta_curent: Some(crate::plan::amprenta_exacta(c)),
                    schimbat: None,
                });
                id += 1;
                continue;
            }
            let scor = scor_afisat(scor_similaritate(&r.afisare, &c.afisare));
            n.diferite += 1;
            // procedura in martor, view in modificata: `ALTER` nu
            // poate trece de la un tip la altul, deci randul trebuie sa spuna
            // asta, nu doar un procent (F-D3)
            let (rezumat_blocuri, masura) =
                gmotion_core::rezumat_si_masura_rapide(&r.afisare, &c.afisare);
            let rezumat = if r.tip.trim() != c.tip.trim() {
                format!(
                    "tip schimbat: {} in Before, {} in After; {rezumat_blocuri}",
                    r.tip.trim(),
                    c.tip.trim(),
                )
            } else {
                rezumat_blocuri
            };
            randuri.push(Rand {
                id,
                obiect: nume.clone(),
                baza: baza.clone(),
                scor: Some(scor),
                rezumat,
                tip: r.tip.clone(),
                categorie: Categorie::Diferit,
                hash_referinta: Some(r.hash.clone()),
                hash_curent: Some(c.hash.clone()),
                modificat: c.modificat.clone(),
                creat: c.creat.clone(),
                exacta_curent: Some(crate::plan::amprenta_exacta(c)),
                schimbat: Some(masura.schimbat),
            });
            id += 1;
        }
    }

    progres(Progres {
        mesaj: "Caut obiecte care exista doar in bazele comparate...".into(),
        procent: 92,
        gata: false,
    });

    for (baza, obiecte) in altele {
        for (nume, o) in obiecte {
            if ref_obiecte.contains_key(nume) {
                continue;
            }
            n.extra += 1;
            randuri.push(Rand {
                id,
                obiect: nume.clone(),
                baza: baza.clone(),
                scor: None,
                rezumat: "exista doar in aceasta baza".into(),
                tip: o.tip.clone(),
                categorie: Categorie::Extra,
                hash_referinta: None,
                hash_curent: Some(o.hash.clone()),
                modificat: o.modificat.clone(),
                creat: o.creat.clone(),
                exacta_curent: Some(crate::plan::amprenta_exacta(o)),
                schimbat: None,
            });
            id += 1;
        }
    }

    progres(Progres {
        mesaj: format!(
            "Gata. {} obiecte in Before: {} identice, {} diferite, {} lipsa, {} extra.",
            n.total_referinta, n.identice, n.diferite, n.lipsa, n.extra
        ),
        procent: 100,
        gata: true,
    });

    Some(Comparare {
        referinta: referinta.to_string(),
        baze: altele.iter().map(|(b, _)| b.clone()).collect(),
        randuri,
        numaratoare: n,
    })
}

#[cfg(test)]
mod teste {
    use super::*;
    use gmotion_core::normalizare::tokeni_scor;

    fn ob(nume: &str, def: &str) -> Obiect {
        Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "P".into(),
            definitie: def.into(),
            setari: None,
            modificat: None,
            creat: None,
            semnat: false,
        }
    }

    fn fara_progres() -> impl FnMut(Progres) {
        |_| {}
    }

    /// Numele din cod: primul obiect definit, After inaintea lui Before;
    /// un `DROP` sau un text fara definitie nu dau nume.
    #[test]
    fn mai_multe_perechi_sunt_obiectele_aceleiasi_comparari() {
        let p = |n: &str, a: &str, b: &str| PerecheTexte {
            schema: "dbo".into(),
            nume: n.into(),
            tip: "P".into(),
            before: a.into(),
            after: b.into(),
        };
        let r = compara_perechi(
            &[
                p(
                    "uspA",
                    "CREATE PROC dbo.uspA AS SELECT 1",
                    "CREATE PROC dbo.uspA AS SELECT 2",
                ),
                p(
                    "uspB",
                    "CREATE PROC dbo.uspB AS SELECT 1",
                    "CREATE PROC dbo.uspB AS SELECT 1",
                ),
                p("uspC", "SELECT 7", "SELECT 8"),
            ],
            "Before",
            "After",
        );
        assert_eq!(r.referinta.len(), 3, "toate perechile sunt in martor");
        assert_eq!(r.tinte[0].1.len(), 3);
        let diferite: Vec<&str> = r
            .comparare
            .randuri
            .iter()
            .map(|r| r.obiect.as_str())
            .collect();
        assert_eq!(diferite, ["dbo.uspA", "dbo.uspC"], "identica nu e rand");
        assert_eq!(r.comparare.baze, ["After"]);
    }

    #[test]
    fn numele_obiectului_se_citeste_din_cod() {
        let o = |t: &[&str]| obiect_din_cod(t).map(|(s, n, t)| format!("{s}.{n} {t}"));
        assert_eq!(
            o(&["ALTER VIEW vwClienti AS SELECT 1"]).as_deref(),
            Some("dbo.vwClienti V")
        );
        assert_eq!(
            o(&[
                "SELECT 1",
                "CREATE FUNCTION x.fnTva() RETURNS INT AS BEGIN RETURN 1 END"
            ])
            .as_deref(),
            Some("x.fnTva FN")
        );
        assert_eq!(o(&["DROP PROCEDURE dbo.uspVechi"]), None);
        assert_eq!(o(&["SELECT 1", ""]), None);
        assert_eq!(
            o(&[
                "CREATE TABLE dbo.Facturi (id int)",
                "CREATE PROC dbo.p AS SELECT 1"
            ])
            .as_deref(),
            Some("dbo.Facturi U")
        );
    }

    /// `compara_texte`: acelasi drum pentru fereastra (comparare offline) si
    /// pentru `cli` (`gmotion compara-texte`). Un text gol da `None`, fiindca
    /// mesajul catre om e in limba celui care cheama.
    #[test]
    fn compararea_a_doua_texte_da_un_singur_rand() {
        assert!(compara_texte("", "SELECT 1", "Before", "After").is_none());
        assert!(compara_texte("SELECT 1", "   \n ", "Before", "After").is_none());

        let r = compara_texte("SELECT 1", "SELECT 2", "Before", "After").expect("doua texte");
        let (c, s, tinte) = (r.comparare, r.referinta, r.tinte);
        assert_eq!(c.referinta, "Before");
        assert_eq!(c.baze, vec!["After".to_string()]);
        assert_eq!(c.randuri.len(), 1);
        assert_eq!(c.randuri[0].obiect, "dbo.cod_lipit");
        assert_eq!(c.randuri[0].baza, "After");
        assert_eq!(s.len(), 1);
        assert_eq!(tinte.len(), 1);
        assert_eq!(tinte[0].0, "After");

        // un text care defineste un obiect ii da numele
        let r = compara_texte(
            "CREATE PROCEDURE dbo.uspFactura AS SELECT 1",
            "create or alter proc [vanzari].[uspFactura] as select 2",
            "Before",
            "After",
        )
        .expect("doua texte");
        assert_eq!(r.comparare.randuri[0].obiect, "vanzari.uspFactura");

        // cod identic: niciun rand, ca la o comparare normala
        let r = compara_texte("SELECT 1", "SELECT 1", "Before", "After").expect("identic");
        assert!(r.comparare.randuri.is_empty());
    }

    /// Etapa 25: randul poarta ultima modificare a obiectului din baza
    /// comparata; pentru cel lipsa din ea, a celui din martor.
    /// Etapa 28: tabelele, ca definitii sintetice (`gmotion_db::tabele`):
    /// fiecare fel de diferenta de coloana iese diferenta, cu linia ei; un
    /// tabel identic iese identic, unul dintr-o singura parte, lipsa / extra.
    #[test]
    fn tabelele_se_compara_pe_coloane() {
        use gmotion_db::tabele::{definitie_tabel, Coloana};
        let col = |nume: &str, tip: &str, lungime: i32, null: bool| Coloana {
            nume: nume.into(),
            tip: tip.into(),
            lungime,
            precizie: 0,
            scala: 0,
            null,
            identitate: false,
        };
        let tabel = |nume: &str, coloane: &[Coloana]| Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "U".into(),
            definitie: definitie_tabel("dbo", nume, coloane),
            setari: None,
            modificat: None,
            creat: None,
            semnat: false,
        };
        let baza = [
            col("Id", "int", 4, false),
            col("Nume", "nvarchar", 200, true),
        ];
        let r = pregateste(&[
            tabel("Identic", &baza),
            tabel("LipsaColoana", &baza),
            tabel("ColoanaInPlus", &baza),
            tabel("TipSchimbat", &baza),
            tabel("NullSchimbat", &baza),
            tabel("DoarInMartor", &baza),
        ]);
        let c = pregateste(&[
            tabel("Identic", &baza),
            tabel("LipsaColoana", &baza[..1]),
            tabel(
                "ColoanaInPlus",
                &[baza[0].clone(), baza[1].clone(), col("Nou", "int", 4, true)],
            ),
            tabel(
                "TipSchimbat",
                &[baza[0].clone(), col("Nume", "nvarchar", 400, true)],
            ),
            tabel(
                "NullSchimbat",
                &[baza[0].clone(), col("Nume", "nvarchar", 200, false)],
            ),
            tabel("DoarInModificata", &baza),
        ]);
        let rez = compara("R", &r, &[("C".into(), c)], fara_progres());
        let cat = |n: &str| {
            rez.randuri
                .iter()
                .find(|x| x.obiect == format!("dbo.{n}"))
                .map(|x| x.categorie)
        };
        assert_eq!(cat("Identic"), None, "identic: fara rand");
        for n in [
            "LipsaColoana",
            "ColoanaInPlus",
            "TipSchimbat",
            "NullSchimbat",
        ] {
            assert_eq!(cat(n), Some(Categorie::Diferit), "{n}");
        }
        assert_eq!(cat("DoarInMartor"), Some(Categorie::Lipsa));
        assert_eq!(cat("DoarInModificata"), Some(Categorie::Extra));
        // tipul schimbat e exact linia coloanei: un `CREATE TABLE` e o singura
        // instructiune pentru motor, dar alinierea coboara la linie in
        // interiorul blocului, si asa il arata editorul
        let a = definitie_tabel("dbo", "T", &baza);
        let b = definitie_tabel(
            "dbo",
            "T",
            &[baza[0].clone(), col("Nume", "nvarchar", 400, true)],
        );
        let al = gmotion_core::aliniaza(&a, &b);
        let schimbate: Vec<(String, String)> = al
            .randuri
            .iter()
            .filter_map(|r| {
                Some((
                    r.stanga.as_ref()?.text.clone(),
                    r.dreapta.as_ref()?.text.clone(),
                ))
            })
            .filter(|(s, d)| s != d)
            .collect();
        assert_eq!(schimbate.len(), 1, "{schimbate:?}");
        assert!(
            schimbate[0].0.contains("[Nume] nvarchar(100) NULL"),
            "{schimbate:?}"
        );
        assert!(
            schimbate[0].1.contains("[Nume] nvarchar(200) NULL"),
            "{schimbate:?}"
        );
    }

    #[test]
    fn randul_poarta_ultima_modificare() {
        let cu = |nume: &str, def: &str, cand: &str| Obiect {
            modificat: Some(cand.into()),
            ..ob(nume, def)
        };
        let r = pregateste(&[
            cu("pDif", "SELECT 1", "2026-01-01 00:00:00"),
            cu("pLipsa", "SELECT 2", "2026-02-02 00:00:00"),
        ]);
        let c = pregateste(&[
            cu("pDif", "SELECT 9", "2026-03-03 00:00:00"),
            cu("pExtra", "SELECT 3", "2026-04-04 00:00:00"),
        ]);
        let rez = compara("R", &r, &[("C".into(), c)], fara_progres());
        let cand = |n: &str| {
            rez.randuri
                .iter()
                .find(|x| x.obiect == format!("dbo.{n}"))
                .and_then(|x| x.modificat.clone())
        };
        assert_eq!(
            cand("pDif").as_deref(),
            Some("2026-03-03 00:00:00"),
            "din baza comparata"
        );
        assert_eq!(
            cand("pLipsa").as_deref(),
            Some("2026-02-02 00:00:00"),
            "din martor"
        );
        assert_eq!(cand("pExtra").as_deref(), Some("2026-04-04 00:00:00"));
    }

    /// `creat` vine din aceeasi parte ca `modificat`, pe orice categorie:
    /// filtrul „Creat" din lista ascundea toate obiectele diferite cu scor,
    /// iar CSV-ul le lasa coloana goala.
    #[test]
    fn randul_poarta_data_crearii() {
        let cu = |nume: &str, def: &str, cand: &str| Obiect {
            creat: Some(cand.into()),
            ..ob(nume, def)
        };
        let r = pregateste(&[
            cu("pDif", "SELECT 1", "2026-01-01 00:00:00"),
            cu("pLipsa", "SELECT 2", "2026-02-02 00:00:00"),
        ]);
        let c = pregateste(&[
            cu("pDif", "SELECT 9", "2026-03-03 00:00:00"),
            cu("pExtra", "SELECT 3", "2026-04-04 00:00:00"),
        ]);
        let rez = compara("R", &r, &[("C".into(), c)], fara_progres());
        let rand = |n: &str| {
            rez.randuri
                .iter()
                .find(|x| x.obiect == format!("dbo.{n}"))
                .expect("randul exista")
        };
        assert_eq!(rand("pDif").categorie, Categorie::Diferit);
        assert!(rand("pDif").scor.is_some(), "ramura cu scor");
        assert_eq!(rand("pDif").creat.as_deref(), Some("2026-03-03 00:00:00"));
        assert_eq!(rand("pLipsa").creat.as_deref(), Some("2026-02-02 00:00:00"));
        assert_eq!(rand("pExtra").creat.as_deref(), Some("2026-04-04 00:00:00"));
    }

    #[test]
    fn compararea_se_opreste_cand_i_se_cere() {
        let r = pregateste(&[
            ob("p1", "SELECT 1"),
            ob("p2", "SELECT 2"),
            ob("p3", "SELECT 3"),
        ]);
        let c = pregateste(&[
            ob("p1", "SELECT 10"),
            ob("p2", "SELECT 20"),
            ob("p3", "SELECT 30"),
        ]);
        let altele = vec![("C".to_string(), c)];
        let intrebari = std::cell::Cell::new(0);
        let oprita = compara_cu_oprire("R", &r, &altele, fara_progres(), || {
            intrebari.set(intrebari.get() + 1);
            intrebari.get() <= 1
        });
        assert!(oprita.is_none());
        assert_eq!(
            intrebari.get(),
            2,
            "oprirea vine dupa un obiect, nu la capat"
        );
        let intreaga = compara_cu_oprire("R", &r, &altele, fara_progres(), || true).unwrap();
        assert_eq!(
            intreaga.randuri.len(),
            compara("R", &r, &altele, fara_progres()).randuri.len()
        );
    }

    /// P8: compararea se opreste cand i se cere, fara sa termine.
    #[test]
    fn compararea_se_opreste_la_cerere() {
        let obiecte: Vec<Obiect> = (0..500)
            .map(|i| {
                ob(
                    &format!("p{i}"),
                    &format!("CREATE PROC dbo.p{i} AS SELECT {i}"),
                )
            })
            .collect();
        let r = pregateste(&obiecte);
        let a = vec![("T".to_string(), pregateste(&obiecte[..10]))];
        let mut intrebari = 0;
        let rez = compara_cu_oprire(
            "R",
            &r,
            &a,
            |_| {},
            || {
                intrebari += 1;
                intrebari < 3
            },
        );
        assert!(rez.is_none());
        assert_eq!(intrebari, 3, "s-a oprit la a treia intrebare, nu la capat");
        assert!(compara_cu_oprire("R", &r, &a, |_| {}, || true).is_some());
    }

    #[test]
    fn identic_lipsa_extra_diferit() {
        let r = pregateste(&[
            ob("pA", "CREATE PROC dbo.pA AS SELECT 1"),
            ob("pB", "CREATE PROC dbo.pB AS SELECT 2"),
            ob("pC", "CREATE PROC dbo.pC AS SELECT 3"),
        ]);
        let t = pregateste(&[
            ob("pA", "CREATE PROC dbo.pA AS SELECT 1"),
            ob("pB", "CREATE PROC dbo.pB AS SELECT 999"),
            ob("pZ", "CREATE PROC dbo.pZ AS SELECT 0"),
        ]);

        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());

        assert_eq!(c.numaratoare.identice, 1, "pA");
        assert_eq!(c.numaratoare.diferite, 1, "pB");
        assert_eq!(c.numaratoare.lipsa, 1, "pC");
        assert_eq!(c.numaratoare.extra, 1, "pZ");
        assert_eq!(c.numaratoare.total_referinta, 3);

        let g = |cat| {
            c.randuri
                .iter()
                .filter(|x| x.categorie == cat)
                .map(|x| x.obiect.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(g(Categorie::Diferit), ["dbo.pB"]);
        assert_eq!(g(Categorie::Lipsa), ["dbo.pC"]);
        assert_eq!(g(Categorie::Extra), ["dbo.pZ"]);

        // id-urile sunt unice si contigue
        let mut ids: Vec<usize> = c.randuri.iter().map(|x| x.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..c.randuri.len()).collect::<Vec<_>>());
    }

    #[test]
    fn diferenta_cosmetica_nu_se_raporteaza() {
        // Acelasi cod, alta aranjare in pagina: hash-urile textului difera,
        // dar normalizarea le aduce la aceeasi forma.
        let r = pregateste(&[ob("pA", "CREATE PROC dbo.pA AS\nSELECT a FROM t")]);
        let t = pregateste(&[ob("pA", "CREATE PROC dbo.pA AS\n   SELECT   a   FROM t  ")]);
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        assert_eq!(c.numaratoare.identice, 1);
        assert_eq!(c.numaratoare.diferite, 0);
        assert!(c.randuri.is_empty(), "nimic de raportat: {:?}", c.randuri);
    }

    /// Etapa 30, aceeasi familie ca F-M3 (hinturile): normalizarea sterge
    /// comentariile, deci un obiect cu cod identic si comentarii schimbate
    /// ieseau „identic" si nu ajungea niciodata in lista. Acum e o diferenta
    /// ascunsa, ca hinturile — verdictul pe **cod** nu se schimba.
    #[test]
    fn comentariu_adaugat_e_o_diferenta_ascunsa() {
        let r = pregateste(&[ob("pA", "CREATE PROC dbo.pA AS\nSELECT a FROM t")]);
        let t = pregateste(&[ob(
            "pA",
            "CREATE PROC dbo.pA AS\nSELECT a FROM t -- de verificat",
        )]);
        assert_eq!(r["dbo.pA"].hash, t["dbo.pA"].hash);
        assert_eq!(
            diferente_ascunse(&r["dbo.pA"], &t["dbo.pA"]),
            ["comentarii"]
        );
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        assert_eq!(c.numaratoare.identice, 0);
        assert_eq!(c.numaratoare.diferite, 1);
        assert_eq!(c.randuri[0].rezumat, "difera doar in: comentarii");
    }

    /// Regresie din audit: pe un obiect de 10.000+ token-uri, un `NOT` sters
    /// dadea scor 99,995 -> rotunjit 100 -> „identic", si modificarea nu
    /// ajungea nici in lista, nici in deploy (la fel in v3.4).
    #[test]
    fn modificarea_unui_cuvant_intr_un_obiect_mare_se_raporteaza() {
        let corp: String = (0..1200)
            .map(|i| format!("UPDATE t SET c{i} = {i} WHERE id = @id\n"))
            .collect();
        let a = format!("CREATE PROC dbo.pMare AS\nIF NOT EXISTS (SELECT 1 FROM t)\n{corp}");
        let b = format!("CREATE PROC dbo.pMare AS\nIF EXISTS (SELECT 1 FROM t)\n{corp}");
        assert!(tokeni_scor(&a).len() > 10_000);
        let r = pregateste(&[ob("pMare", &a)]);
        let t = pregateste(&[ob("pMare", &b)]);
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        assert_eq!(c.numaratoare.diferite, 1, "{:?}", c.numaratoare);
        let scor = c.randuri[0].scor.unwrap();
        assert!(
            scor < 100.0,
            "un obiect diferit nu se afiseaza cu scor 100: {scor}"
        );
    }

    /// Regresie din audit: un obiect criptat in tinta nu e „lipsa" (deploy-ul
    /// l-ar suprascrie), ci `criptat`.
    #[test]
    fn obiectul_criptat_nu_apare_lipsa() {
        let r = pregateste(&[ob("pV", "CREATE PROC dbo.pV AS SELECT 1")]);
        let t = pregateste(&[ob("pV", "")]);
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        assert_eq!(c.numaratoare.lipsa, 0);
        assert_eq!(c.numaratoare.criptate, 1);
        assert_eq!(c.randuri[0].categorie, Categorie::Criptat);
    }

    #[test]
    fn hash_urile_ajung_in_rand_pentru_reluarea_sesiunii() {
        let r = pregateste(&[ob("pA", "CREATE PROC dbo.pA AS SELECT 1")]);
        let t = pregateste(&[ob("pA", "CREATE PROC dbo.pA AS SELECT 2")]);
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        let x = &c.randuri[0];
        assert!(x.hash_referinta.is_some() && x.hash_curent.is_some());
        assert_ne!(x.hash_referinta, x.hash_curent);
    }

    #[test]
    fn mai_multe_baze_dau_cate_un_rand_fiecare() {
        let r = pregateste(&[ob("pA", "SELECT 1")]);
        let a = pregateste(&[ob("pA", "SELECT 2")]);
        let b = pregateste(&[ob("pA", "SELECT 3")]);
        let c = compara(
            "Ref",
            &r,
            &[("A".to_string(), a), ("B".to_string(), b)],
            fara_progres(),
        );
        assert_eq!(c.randuri.len(), 2);
        assert_eq!(c.baze, ["A", "B"]);
        let baze: Vec<&str> = c.randuri.iter().map(|x| x.baza.as_str()).collect();
        assert_eq!(baze, ["A", "B"]);
    }

    #[test]
    fn progresul_ajunge_la_suta_si_se_termina() {
        let r = pregateste(&[ob("pA", "SELECT 1")]);
        let t = pregateste(&[ob("pA", "SELECT 1")]);
        let mut pasi = Vec::new();
        compara("Ref", &r, &[("T".to_string(), t)], |p| pasi.push(p));
        let ultim = pasi.last().expect("cel putin un pas");
        assert_eq!(ultim.procent, 100);
        assert!(ultim.gata);
        assert!(pasi.iter().all(|p| p.procent <= 100));
    }

    #[test]
    fn referinta_goala_nu_da_panica() {
        let r = pregateste(&[]);
        let t = pregateste(&[ob("pA", "SELECT 1")]);
        let c = compara("Ref", &r, &[("T".to_string(), t)], fara_progres());
        assert_eq!(c.numaratoare.extra, 1);
        assert_eq!(c.numaratoare.total_referinta, 0);
    }

    #[test]
    fn fara_baze_de_comparat_nu_da_randuri() {
        let r = pregateste(&[ob("pA", "SELECT 1")]);
        let c = compara("Ref", &r, &[], fara_progres());
        assert!(c.randuri.is_empty());
        assert_eq!(c.numaratoare.total_referinta, 1);
    }

    #[test]
    fn setarile_diferite_se_spun_pe_nume_si_doar_cand_se_stiu() {
        let on = Setari {
            ansi_nulls: true,
            quoted_identifier: true,
        };
        let qi_off = Setari {
            quoted_identifier: false,
            ..on
        };
        assert!(setari_diferite(Some(on), Some(on)).is_empty());
        assert_eq!(
            setari_diferite(Some(on), Some(qi_off)),
            ["QUOTED_IDENTIFIER"]
        );
        assert_eq!(
            setari_diferite(
                Some(on),
                Some(Setari {
                    ansi_nulls: false,
                    quoted_identifier: false
                })
            ),
            ["QUOTED_IDENTIFIER", "ANSI_NULLS"]
        );
        // instantaneu vechi, fara setari: nu se afirma nimic
        assert!(setari_diferite(None, Some(qi_off)).is_empty());
        assert!(setari_diferite(Some(on), None).is_empty());
    }

    /// C6 din `cercetare/audit-qa-2026-11-18.md`: acelasi text cu alt
    /// `QUOTED_IDENTIFIER` se numara „identic", deci nu apare in lista si nu
    /// se poate deploia. Cu QI OFF, `"a"` e un sir; cu ON, o coloana — alt
    /// F-M3 (decizia lui Mihai): hinturile raman zgomot la comparare, dar un
    /// obiect care difera **doar** prin ele nu mai iese identic: o reparatie
    /// de concurenta (`UPDLOCK, HOLDLOCK`) nu s-ar fi deployat niciodata.
    #[test]
    fn diferenta_doar_in_hinturi_nu_e_identic() {
        let o = |def: &str| {
            pregateste(&[Obiect {
                schema: "dbo".into(),
                nume: "pH".into(),
                tip: "P".into(),
                definitie: def.into(),
                setari: None,
                modificat: None,
                creat: None,
                semnat: false,
            }])
        };
        let r = o("CREATE PROC dbo.pH AS SELECT a FROM t WITH (NOLOCK)");
        let t = o("CREATE PROC dbo.pH AS SELECT a FROM t WITH (UPDLOCK, HOLDLOCK)");
        assert_eq!(r["dbo.pH"].hash, t["dbo.pH"].hash, "la normalizare, zgomot");
        let c = compara("Ref", &r, &[("Tinta".to_string(), t.clone())], |_| {});
        assert_eq!(c.numaratoare.identice, 0);
        assert_eq!(c.randuri[0].categorie, Categorie::Diferit);
        assert_eq!(c.randuri[0].rezumat, "difera doar in: hinturi");
        assert_eq!(diferente_ascunse(&r["dbo.pH"], &t["dbo.pH"]), ["hinturi"]);
        // acelasi hint, scris altfel: tot identic
        let t2 = o("create proc dbo.pH as select a from t with ( nolock )");
        let c = compara("Ref", &r, &[("Tinta".to_string(), t2)], |_| {});
        assert_eq!(c.numaratoare.identice, 1);
    }

    /// comportament la executie, pe ~21% din obiectele serverului real.
    #[test]
    fn acelasi_text_cu_alte_setari_e_diferit_nu_identic() {
        let on = Setari {
            ansi_nulls: true,
            quoted_identifier: true,
        };
        let cod = "CREATE PROC dbo.pSet AS SELECT \"a\"";
        let r = pregateste(&[Obiect {
            schema: "dbo".into(),
            nume: "pSet".into(),
            tip: "P".into(),
            definitie: cod.into(),
            setari: Some(on),
            modificat: None,
            creat: None,
            semnat: false,
        }]);
        let t = pregateste(&[Obiect {
            schema: "dbo".into(),
            nume: "pSet".into(),
            tip: "P".into(),
            definitie: cod.into(),
            setari: Some(Setari {
                quoted_identifier: false,
                ..on
            }),
            modificat: None,
            creat: None,
            semnat: false,
        }]);
        let c = compara("Ref", &r, &[("Tinta".to_string(), t)], |_| {});
        assert_eq!(c.numaratoare.identice, 0, "setarile nu sunt o bagatela");
        assert_eq!(c.randuri.len(), 1, "{:?}", c.randuri);
        assert_eq!(c.randuri[0].categorie, Categorie::Diferit);
        assert!(
            c.randuri[0].rezumat.contains("QUOTED_IDENTIFIER"),
            "rezumatul spune ce difera: {:?}",
            c.randuri[0].rezumat
        );
    }
}
