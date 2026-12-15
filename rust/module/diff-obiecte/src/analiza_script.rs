//! Ce ar face un script de deploy pe o baza: pentru fiecare obiect atins de
//! script, nou / identic / modificat / de sters / alta schimbare, si
//! comenzile care ar cadea.
//!
//! **Se strica astfel:** un obiect pe care scriptul il schimba iese
//! „identic" (si nu-l mai verifica nimeni inainte de rulare), sau o comanda
//! care ar cadea pe baza (`ALTER` pe ceva ce nu exista) nu e semnalata.
//!
//! **Un singur motor.** Modulele din script se compara cu baza prin acelasi
//! [`compara`] ca lista de obiecte: scriptul e martorul, baza e cea
//! modificata. Singura pregatire in plus e antetul adus la `CREATE <FEL>
//! [schema].[nume]` pe ambele parti (`deploy::aplica_create_or_alter` si
//! `gmotion_core::script::antet_create`), fiindca acelasi corp trimis cu
//! `ALTER`, `CREATE OR ALTER` sau cu numele scris altfel nu e o modificare.
//! Setarile `SET ANSI_NULLS` / `QUOTED_IDENTIFIER` date de script intra in
//! comparatie ca setarile obiectului.

use std::collections::{BTreeMap, HashMap};

use gmotion_core::script::{analizeaza, antet_create, Actiune, FelObiect, Instructiune};
use gmotion_db::{Obiect, Setari};
use serde::{Deserialize, Serialize};

use crate::comparare::{compara, pregateste, Baza, Categorie};

/// Schema in care ajunge un nume scris fara schema, cand baza nu spune
/// altceva. Pe serverele noastre utilizatorii au `dbo` ca schema implicita.
pub const SCHEMA_IMPLICITA: &str = "dbo";

/// Ce s-ar intampla cu obiectul daca scriptul ruleaza pe baza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StareScript {
    /// Nu exista in baza; scriptul il creeaza.
    Nou,
    /// Exista si scriptul il schimba.
    Modificat,
    /// Exista; scriptul il sterge si nu-l mai creeaza.
    DeSters,
    /// Scriptul nu-i schimba definitia, dar ii schimba datele, indecsii,
    /// drepturile sau numele.
    AltaSchimbare,
    /// Scriptul il face in alta baza (`USE`, sau numele pe 3-4 parti) decat
    /// cea analizata.
    AltaBaza,
    /// Scriptul il sterge, dar baza nu-l are: nu se schimba nimic.
    StergereFaraEfect,
    /// Criptat in baza: nu se poate compara.
    Criptat,
    /// Tabel, sinonim, tip, trigger de baza: se stie cel mult daca exista,
    /// continutul nu se compara.
    Necomparat,
    /// Exista exact asa in baza: scriptul nu schimba nimic la el.
    Identic,
}

impl StareScript {
    pub fn eticheta(self) -> &'static str {
        match self {
            StareScript::Nou => "nou",
            StareScript::Modificat => "modificat",
            StareScript::DeSters => "de sters",
            StareScript::AltaSchimbare => "alta schimbare",
            StareScript::AltaBaza => "alta baza",
            StareScript::StergereFaraEfect => "stergere fara efect",
            StareScript::Criptat => "criptat",
            StareScript::Necomparat => "necomparat",
            StareScript::Identic => "identic",
        }
    }
}

/// Un obiect atins de script.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RandScript {
    /// `schema.nume`, cu majusculele din baza daca obiectul exista acolo.
    /// Fara schema la obiectele care n-au (schema, trigger de baza).
    pub obiect: String,
    /// `PROCEDURE`, `FUNCTION`, `VIEW`, `TRIGGER`, `TABLE`, ...
    pub fel: String,
    /// Comenzile din script pe obiect, in ordine: `DROP`, `CREATE`,
    /// `INSERT`, `GRANT`...
    pub actiuni: Vec<String>,
    /// Linia comenzii care decide efectul, de la 1.
    pub linie: usize,
    pub stare: StareScript,
    pub rezumat: String,
    /// Similaritatea, la `Modificat` cu text diferit.
    pub scor: Option<f64>,
    /// Cat la suta din obiect e atins, la `Modificat`.
    pub schimbat: Option<f64>,
    /// Comenzi care ar cadea pe baza asta si presupuneri ale analizei.
    pub avertizari: Vec<String>,
}

/// Rezultatul analizei. `script` si `baza_obiecte` sunt gata de comparat cu
/// acelasi `compara` ca lista (fereastra: Before = `baza_obiecte`, After =
/// `script`): antetul adus la `CREATE <FEL> [schema].[nume]`, comentariile
/// scoase din amprenta, deci verdictele sunt cele din `randuri`.
#[derive(Debug, Clone)]
pub struct AnalizaScript {
    pub baza: String,
    pub randuri: Vec<RandScript>,
    /// Ce nu se poate urmari din script: fisiere incluse (`:r`), variabile
    /// `sqlcmd`, SQL dinamic din variabile. Cu linia.
    pub avertizari: Vec<String>,
    /// Modulele pe care le lasa scriptul (create sau modificate).
    pub script: Baza,
    /// Modulele din baza pe care scriptul le atinge, si cele pe care le
    /// sterge (acelea lipsesc din `script`: in lista ies „doar in Before").
    pub baza_obiecte: Baza,
}

impl AnalizaScript {
    /// Cate randuri sunt in fiecare stare, in ordinea starilor.
    pub fn numaratoare(&self) -> Vec<(StareScript, usize)> {
        let mut n: BTreeMap<StareScript, usize> = BTreeMap::new();
        for r in &self.randuri {
            *n.entry(r.stare).or_default() += 1;
        }
        n.into_iter().collect()
    }
}

/// Familia de tipuri `sys.objects.type` a unui fel; primul e cel folosit
/// cand obiectul nu exista in baza.
fn tipuri(fel: &FelObiect) -> &'static [&'static str] {
    match fel {
        FelObiect::Procedura => &["P", "PC"],
        FelObiect::Functie => &["FN", "IF", "TF", "FS", "FT"],
        FelObiect::View => &["V"],
        FelObiect::Trigger => &["TR", "TA"],
        FelObiect::Tabel => &["U"],
        FelObiect::TriggerBaza | FelObiect::Altul(_) => &[],
    }
}

/// Obiectele bazei, cautate fara majuscule (colatia implicita a SQL
/// Server). Inainte, fiecare instructiune parcurgea toata baza: 50.000 de
/// `INSERT` contra unei baze de 30.000 de obiecte dura minute (stres,
/// 2026-12-06). La doua obiecte care difera doar prin majuscule (colatie
/// case-sensitive), primul castiga, ca inainte.
struct IndexBaza<'a> {
    pe_id: HashMap<String, &'a Obiect>,
    pe_nume: HashMap<String, Vec<&'a Obiect>>,
}

impl<'a> IndexBaza<'a> {
    fn nou(obiecte: &'a [Obiect]) -> Self {
        let mut pe_id = HashMap::with_capacity(obiecte.len());
        let mut pe_nume: HashMap<String, Vec<&Obiect>> = HashMap::with_capacity(obiecte.len());
        for o in obiecte {
            pe_id.entry(o.id().to_ascii_lowercase()).or_insert(o);
            pe_nume
                .entry(o.nume.to_ascii_lowercase())
                .or_default()
                .push(o);
        }
        IndexBaza { pe_id, pe_nume }
    }

    fn dupa_id(&self, id: &str) -> Option<&'a Obiect> {
        self.pe_id.get(&id.to_ascii_lowercase()).copied()
    }

    fn dupa_nume(&self, nume: &str) -> &[&'a Obiect] {
        self.pe_nume
            .get(&nume.to_ascii_lowercase())
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

/// `schema.nume` pentru o instructiune. Un nume fara schema ia schema din
/// baza daca acolo exista un singur obiect cu numele asta si nu e in `dbo`;
/// altfel `dbo`. A doua parte: avertizarea, daca s-a presupus ceva.
fn identificator(i: &Instructiune, baza: &IndexBaza<'_>) -> (String, Option<String>) {
    if !i.fel.are_schema() {
        return (i.nume.clone(), None);
    }
    if let Some(s) = &i.schema {
        return (format!("{s}.{}", i.nume), None);
    }
    let implicit = format!("{SCHEMA_IMPLICITA}.{}", i.nume);
    if baza.dupa_id(&implicit).is_some() {
        return (
            implicit,
            Some(format!(
                "numele e scris fara schema; analiza presupune {SCHEMA_IMPLICITA}"
            )),
        );
    }
    if let [o] = baza.dupa_nume(&i.nume) {
        return (
            o.id(),
            Some(format!(
                "numele e scris fara schema; in baza exista doar {}, analiza il foloseste \
                 (pe {SCHEMA_IMPLICITA} ar crea alt obiect)",
                o.id()
            )),
        );
    }
    (
        implicit,
        Some(format!(
            "numele e scris fara schema; analiza presupune {SCHEMA_IMPLICITA}"
        )),
    )
}

/// Instructiunile scriptului, grupate pe obiect (fara majuscule: colatia
/// implicita a SQL Server), in ordinea primei aparitii, cu presupunerile
/// facute pe nume.
fn grupeaza(
    instr: Vec<Instructiune>,
    baza: &IndexBaza<'_>,
) -> Vec<(String, Vec<Instructiune>, Vec<String>)> {
    let mut grupuri: Vec<(String, Vec<Instructiune>, Vec<String>)> = Vec::new();
    let mut pozitii: HashMap<String, usize> = HashMap::new();
    for i in instr {
        let (id, presupunere) = identificator(&i, baza);
        let poz = *pozitii.entry(id.to_ascii_lowercase()).or_insert_with(|| {
            grupuri.push((id, Vec::new(), Vec::new()));
            grupuri.len() - 1
        });
        let g = &mut grupuri[poz];
        g.1.push(i);
        if let Some(p) = presupunere {
            if !g.2.contains(&p) {
                g.2.push(p);
            }
        }
    }
    grupuri
}

/// Comenzile care ar cadea, urmarind daca obiectul exista dupa fiecare. O
/// comanda sub `IF` poate sa nu ruleze, deci nu se semnaleaza.
fn avertizari(instr: &[Instructiune], exista_in_baza: bool) -> Vec<String> {
    let mut exista = exista_in_baza;
    let mut rez = Vec::new();
    for i in instr {
        match i.actiune {
            Actiune::Creare => {
                if exista && !i.conditionat {
                    rez.push(format!(
                        "linia {}: CREATE pe un obiect care exista deja; comanda cade",
                        i.linie
                    ));
                }
                exista = true;
            }
            Actiune::Modificare => {
                if !exista && !i.conditionat {
                    rez.push(format!(
                        "linia {}: ALTER pe un obiect care nu exista; comanda cade",
                        i.linie
                    ));
                }
                exista = true;
            }
            Actiune::CreareSauModificare => exista = true,
            // un DROP fara obiect cade doar daca nu e pazit (`IF EXISTS`,
            // `if exists(select ...)`), iar garda nu se vede intotdeauna
            Actiune::Stergere => exista = false,
            Actiune::Redenumire(cod) => {
                if !exista && !i.conditionat && i.fel != FelObiect::Tabel {
                    rez.push(format!(
                        "linia {}: {cod} pe un obiect care nu exista; comanda cade",
                        i.linie
                    ));
                }
                // dupa redenumire numele vechi nu mai exista (doar la obiect,
                // nu la coloana sau index)
                if i.fel != FelObiect::Tabel {
                    exista = false;
                }
            }
            Actiune::Date(_) | Actiune::Index(_) | Actiune::Drepturi(_) | Actiune::Activare(_) => {
                if !exista && !i.conditionat {
                    rez.push(format!(
                        "linia {}: {} pe un obiect care nu exista in baza (sau e un alias)",
                        i.linie,
                        i.actiune.cod()
                    ));
                }
            }
        }
    }
    rez
}

/// Ce face scriptul cu obiectul, in afara de definitie: date, indecsi,
/// drepturi, redenumiri. Gol daca nu face nimic din astea.
fn alte_schimbari(instr: &[Instructiune]) -> String {
    let mut date = Vec::new();
    let mut parti = Vec::new();
    for i in instr {
        match i.actiune {
            Actiune::Date(c) => {
                if !date.contains(&c) {
                    date.push(c);
                }
            }
            Actiune::Index(c) => {
                parti.push(format!("{c} {}", i.detaliu.as_deref().unwrap_or_default()))
            }
            Actiune::Drepturi(c) => parti.push(format!("drepturi ({c})")),
            Actiune::Activare(c) => parti.push(match &i.detaliu {
                Some(d) => format!("{c} ({d})"),
                None => c.to_string(),
            }),
            Actiune::Redenumire(c) if c != "sp_rename" => parti.push(format!(
                "mutat in {}",
                i.detaliu.as_deref().unwrap_or_default()
            )),
            Actiune::Redenumire(_) => parti.push(match &i.detaliu {
                Some(d) if i.fel == FelObiect::Tabel => format!("redenumeste {d}"),
                Some(d) => format!("redenumit in {d}"),
                None => "redenumit".into(),
            }),
            _ => {}
        }
    }
    if !date.is_empty() {
        parti.insert(0, format!("modifica date ({})", date.join(", ")));
    }
    parti.join("; ")
}

/// Coloanele unui tabel din definitia lui din baza (`db::definitie_tabel`:
/// o coloana pe linie, `[nume] tip`), cu litere mici.
fn coloane_tabel(definitie: &str) -> Vec<String> {
    definitie
        .lines()
        .skip(1)
        .filter_map(|l| {
            let rest = l.trim_start().strip_prefix('[')?;
            // `]]` e o paranteza in nume; `]` singur il inchide
            let mut nume = String::new();
            let mut c = rest.chars().peekable();
            while let Some(x) = c.next() {
                if x == ']' {
                    if c.peek() == Some(&']') {
                        c.next();
                    } else {
                        return Some(nume.to_lowercase());
                    }
                }
                nume.push(x);
            }
            None
        })
        .collect()
}

/// Ce fac `ALTER TABLE`-urile scriptului pe un tabel (`ADD COLUMN Moneda;
/// DROP CONSTRAINT DF_x`) si, pe coloanele din baza, comenzile care ar cadea:
/// o coloana adaugata care exista, una stearsa sau modificata care lipseste.
/// Cele sub `IF` nu se semnaleaza: pot sa nu ruleze, dar coloanele lor conteaza
/// mai departe.
fn alter_tabel(instr: &[Instructiune], din_baza: Option<&Obiect>) -> (String, Vec<String>) {
    let mut coloane: Option<Vec<String>> = din_baza
        .filter(|d| d.tip.trim() == "U")
        .map(|d| coloane_tabel(&d.definitie))
        .filter(|c| !c.is_empty());
    let mut descrieri = Vec::new();
    let mut avertizari = Vec::new();
    for i in instr {
        match i.actiune {
            // un tabel creat sau sters de script: coloanele nu se mai stiu
            Actiune::Creare | Actiune::Stergere => coloane = None,
            Actiune::Modificare => {}
            _ => continue,
        }
        let Some(detaliu) = i.detaliu.as_deref() else {
            continue;
        };
        descrieri.push(detaliu.to_string());
        for parte in detaliu.split("; ") {
            let (adauga, nume) = if let Some(n) = parte.strip_prefix("ADD COLUMN ") {
                (true, n)
            } else if let Some(n) = parte
                .strip_prefix("DROP COLUMN ")
                .or_else(|| parte.strip_prefix("ALTER COLUMN "))
            {
                (false, n)
            } else {
                continue;
            };
            let Some(c) = coloane.as_mut() else {
                continue;
            };
            let comanda = parte.split(' ').take(2).collect::<Vec<_>>().join(" ");
            for n in nume.split(", ") {
                let mic = n.to_lowercase();
                let exista = c.contains(&mic);
                if !i.conditionat && adauga == exista {
                    avertizari.push(format!(
                        "linia {}: {comanda} {n}: coloana {} in baza; comanda ar cadea",
                        i.linie,
                        if exista { "exista deja" } else { "nu exista" }
                    ));
                }
                if adauga && !exista {
                    c.push(mic);
                } else if parte.starts_with("DROP") {
                    c.retain(|x| *x != mic);
                }
            }
        }
    }
    (descrieri.join("; "), avertizari)
}

/// Obiectele in forma in care se compara: antetul adus la `CREATE <FEL>
/// [schema].[nume]` (cuvantul `ALTER` / `PROC` si felul in care e scris
/// numele, `p` / `dbo.p` / `[rap].[p]`, nu sunt modificari; numele se rescrie
/// cu acelasi cod ca la deploy) si fara amprenta comentariilor: un antet de
/// comentariu pus de script deasupra unui obiect identic nu e o schimbare
/// (Mihai, 2026-12-06). Lista baza-contra-baza le numara in continuare.
fn gata_de_comparat(obiecte: &[Obiect]) -> Baza {
    let cu_antet: Vec<Obiect> = obiecte
        .iter()
        .map(|o| Obiect {
            definitie: antet_create(&crate::deploy::aplica_create_or_alter(
                &o.definitie,
                &o.id(),
            )),
            ..o.clone()
        })
        .collect();
    let mut p = pregateste(&cu_antet);
    for x in p.iter_mut() {
        x.1.comentarii.clear();
    }
    p
}

/// Ce ar face `script` pe baza `baza`, ale carei obiecte sunt `obiecte`.
///
/// Pazita de corpusul din `tests/date/scripturi/`: un caz nou e un `.sql` si
/// randul lui in `asteptat.json`.
pub fn analizeaza_script(script: &str, baza: &str, obiecte: &[Obiect]) -> AnalizaScript {
    let analiza = analizeaza(script);
    let index = IndexBaza::nou(obiecte);
    let grupuri = grupeaza(analiza.instructiuni, &index);
    let in_baza = |id: &str| index.dupa_id(id);

    let mut randuri = Vec::with_capacity(grupuri.len());
    let mut de_comparat: Vec<(usize, Obiect, Obiect, String)> = Vec::new();
    let mut ale_scriptului: Vec<Obiect> = Vec::new();
    let mut ale_bazei: Vec<Obiect> = Vec::new();

    for (id, instr, presupuneri) in grupuri {
        let Some(ultima) = instr.last().cloned() else {
            continue;
        };
        // comanda care decide: ultima care schimba definitia, daca exista
        let decide = instr
            .iter()
            .rev()
            .find(|i| i.actiune.e_definitie())
            .cloned()
            .unwrap_or_else(|| ultima.clone());
        let din_baza = in_baza(&id);
        let obiect = din_baza.map(Obiect::id).unwrap_or_else(|| id.clone());
        let alte = alte_schimbari(&instr);
        let mut rand = RandScript {
            obiect: obiect.clone(),
            fel: match (&decide.fel, din_baza) {
                // `sp_rename` / `GRANT` nu spun felul: il spune baza
                (FelObiect::Altul(c), Some(d)) if c == "obiect" => [
                    FelObiect::Procedura,
                    FelObiect::Functie,
                    FelObiect::View,
                    FelObiect::Trigger,
                    FelObiect::Tabel,
                ]
                .into_iter()
                .find(|f| tipuri(f).contains(&d.tip.trim()))
                .map(|f| f.cuvant())
                .unwrap_or_else(|| "OBJECT".into()),
                (f, _) => f.cuvant(),
            },
            actiuni: instr.iter().map(|i| i.actiune.cod().to_string()).collect(),
            linie: decide.linie,
            stare: StareScript::Necomparat,
            rezumat: String::new(),
            scor: None,
            schimbat: None,
            avertizari: presupuneri,
        };
        rand.avertizari
            .extend(avertizari(&instr, din_baza.is_some()));
        if let Some(d) = din_baza {
            let fam = tipuri(&decide.fel);
            if !fam.is_empty()
                && !fam.contains(&d.tip.trim())
                && decide.actiune != Actiune::Stergere
            {
                rand.avertizari.push(format!(
                    "in baza e {}, scriptul il trateaza ca {}",
                    gmotion_core::nume_tip(&d.tip),
                    decide.fel.cuvant()
                ));
            }
        }
        // alta baza (`USE`, sau numele pe 3-4 parti): nimic din ce face aici
        // nu atinge baza analizata
        if let Some(b) = decide
            .baza
            .as_deref()
            .filter(|b| !b.eq_ignore_ascii_case(baza))
        {
            rand.stare = StareScript::AltaBaza;
            rand.rezumat = format!("scriptul il face in baza {b}, nu in {baza}");
            randuri.push(rand);
            continue;
        }
        if !decide.actiune.e_definitie() {
            rand.stare = StareScript::AltaSchimbare;
            rand.rezumat = alte.clone();
            if din_baza.is_none()
                && !instr.iter().any(|i| {
                    matches!(i.actiune, Actiune::Redenumire(_)) && i.fel != FelObiect::Tabel
                })
            {
                rand.rezumat.push_str("; nu exista in baza");
            }
            randuri.push(rand);
            continue;
        }
        let la_final = |r: &mut RandScript| {
            if !alte.is_empty() {
                r.rezumat.push_str(&format!("; plus: {alte}"));
            }
        };
        match (decide.actiune, decide.fel.e_modul(), din_baza) {
            (Actiune::Stergere, _, Some(d)) => {
                if decide.fel.e_modul() {
                    ale_bazei.push(d.clone());
                }
                rand.stare = StareScript::DeSters;
                rand.rezumat = "exista in baza; scriptul il sterge".into();
            }
            (Actiune::Stergere, _, None) => {
                rand.stare = StareScript::StergereFaraEfect;
                rand.rezumat = "nu exista in baza".into();
            }
            (_, true, _) => {
                let (schema, nume) = obiect
                    .split_once('.')
                    .unwrap_or((SCHEMA_IMPLICITA, &obiect));
                let tip = din_baza
                    .map(|d| d.tip.trim().to_string())
                    .filter(|t| tipuri(&decide.fel).contains(&t.as_str()))
                    .unwrap_or_else(|| tipuri(&decide.fel)[0].to_string());
                // setarile scriptului, unde le da; restul ca in baza, ca sa
                // nu se afirme o diferenta care nu se stie
                let setari = match (decide.ansi_nulls, decide.quoted_identifier) {
                    (None, None) => None,
                    (a, q) => din_baza.and_then(|d| d.setari).map(|s| Setari {
                        ansi_nulls: a.unwrap_or(s.ansi_nulls),
                        quoted_identifier: q.unwrap_or(s.quoted_identifier),
                    }),
                };
                let s = Obiect {
                    schema: schema.to_string(),
                    nume: nume.to_string(),
                    tip,
                    definitie: decide.text.clone().unwrap_or_default(),
                    setari,
                    modificat: None,
                    creat: None,
                    semnat: false,
                };
                // un `GO` dintr-un sir sau un `END` lipsa taie modulul: ce
                // s-ar crea nu e ce pare (`core::structura`, ca la deploy)
                let probleme = gmotion_core::structura::verifica(&s.definitie);
                for p in probleme.iter().take(3) {
                    rand.avertizari.push(format!(
                        "codul nu se inchide (de la linia {} a scriptului): {p}",
                        decide.linie
                    ));
                }
                if let Some(d) = din_baza {
                    ale_bazei.push(d.clone());
                    de_comparat.push((randuri.len(), s.clone(), d.clone(), alte.clone()));
                } else {
                    rand.stare = StareScript::Nou;
                    rand.rezumat = "nu exista in baza; scriptul il creeaza".into();
                    la_final(&mut rand);
                }
                ale_scriptului.push(s);
            }
            (_, false, Some(_)) if decide.fel == FelObiect::Tabel => {
                let (ce, probleme) = alter_tabel(&instr, din_baza);
                rand.rezumat = if ce.is_empty() {
                    "exista in baza; structura nu se compara".into()
                } else {
                    format!("exista in baza; {ce}")
                };
                rand.avertizari.extend(probleme);
                la_final(&mut rand);
            }
            (_, false, Some(_)) => {
                rand.rezumat = "exista in baza; structura nu se compara".into();
                la_final(&mut rand);
            }
            (_, false, None) if decide.fel == FelObiect::Tabel => {
                rand.stare = StareScript::Nou;
                rand.rezumat = "nu exista in baza; scriptul il creeaza".into();
                la_final(&mut rand);
            }
            (_, false, None) => {
                rand.rezumat = "nu se verifica in baza".into();
                la_final(&mut rand);
            }
        }
        randuri.push(rand);
    }

    // Comparatia, printr-un singur `compara`, pe aceleasi forme pe care le
    // primeste si fereastra (`gata_de_comparat`). Ce nu apare in rezultat e
    // identic.
    let s_cmp: Vec<Obiect> = de_comparat.iter().map(|(_, s, _, _)| s.clone()).collect();
    let b_cmp: Vec<Obiect> = de_comparat.iter().map(|(_, _, b, _)| b.clone()).collect();
    let comparare = compara(
        "script",
        &gata_de_comparat(&s_cmp),
        &[(baza.to_string(), gata_de_comparat(&b_cmp))],
        |_| {},
    );
    for (k, s, _, alte) in &de_comparat {
        let rand = &mut randuri[*k];
        match comparare.randuri.iter().find(|r| r.obiect == s.id()) {
            None => {
                rand.stare = StareScript::Identic;
                rand.rezumat = "la fel ca in baza".into();
            }
            Some(r) if r.categorie == Categorie::Criptat => {
                rand.stare = StareScript::Criptat;
                rand.rezumat = r.rezumat.clone();
            }
            Some(r) => {
                rand.stare = StareScript::Modificat;
                rand.rezumat = r.rezumat.clone();
                rand.scor = r.scor;
                rand.schimbat = r.schimbat;
            }
        }
        // `GRANT` pe procedura, `sp_rename`...: dupa verdictul pe text
        if !alte.is_empty() {
            rand.rezumat.push_str(&format!("; plus: {alte}"));
        }
    }
    tracing::info!(
        target: "gmotion::modul",
        %baza,
        obiecte = randuri.len(),
        comparate = de_comparat.len(),
        "script analizat"
    );

    AnalizaScript {
        baza: baza.to_string(),
        randuri,
        avertizari: analiza
            .avertizari
            .into_iter()
            .map(|(l, m)| format!("linia {l}: {m}"))
            .collect(),
        script: gata_de_comparat(&ale_scriptului),
        baza_obiecte: gata_de_comparat(&ale_bazei),
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn ob(schema: &str, nume: &str, tip: &str, def: &str) -> Obiect {
        Obiect {
            schema: schema.into(),
            nume: nume.into(),
            tip: tip.into(),
            definitie: def.into(),
            setari: None,
            modificat: None,
            creat: None,
            semnat: false,
        }
    }

    fn stari(a: &AnalizaScript) -> Vec<(&str, StareScript)> {
        a.randuri
            .iter()
            .map(|r| (r.obiect.as_str(), r.stare))
            .collect()
    }

    #[test]
    fn drop_apoi_create_al_aceluiasi_corp_e_identic() {
        let script = "if exists(select * from sysobjects where id = object_id('p'))\n  drop procedure p\nGO\ncreate procedure p as\nselect 1\nGO\n";
        let baza = [ob(
            "dbo",
            "p",
            "P",
            "CREATE PROCEDURE [dbo].[p] AS\r\nSELECT 1",
        )];
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(stari(&a), vec![("dbo.p", StareScript::Identic)]);
        let r = &a.randuri[0];
        assert_eq!(r.actiuni, vec!["DROP", "CREATE"]);
        assert_eq!(r.linie, 4);
        // DROP inainte de CREATE: CREATE nu cade; numele fara schema, da
        assert_eq!(r.avertizari.len(), 1, "{:?}", r.avertizari);
        assert!(r.avertizari[0].contains("fara schema"));
    }

    /// K-CORE-2 (auditul Kamikaze): un nume pe 3-4 parti pierdea baza si
    /// serverul, deci `DROP TABLE AltaBaza.dbo.Clienti` aparea ca stergere in
    /// baza analizata, care avea si ea un `dbo.Clienti`.
    #[test]
    fn numele_cu_baza_sau_server_merge_in_alta_baza() {
        let baza = [ob("dbo", "Clienti", "U", ""), ob("dbo", "Facturi", "U", "")];
        let script =
            "USE B\nGO\nDROP TABLE AltaBaza.dbo.Clienti\nDELETE FROM Srv.AltaBaza.dbo.Facturi";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.Clienti", StareScript::AltaBaza),
                ("dbo.Facturi", StareScript::AltaBaza)
            ]
        );
        assert!(
            a.randuri[0].rezumat.contains("AltaBaza"),
            "{}",
            a.randuri[0].rezumat
        );
        assert!(
            a.randuri[1].rezumat.contains("Srv.AltaBaza"),
            "{}",
            a.randuri[1].rezumat
        );
        // baza analizata scrisa in nume: e tot ea
        let a = analizeaza_script("DROP TABLE b.dbo.Clienti", "B", &baza);
        assert_eq!(stari(&a), vec![("dbo.Clienti", StareScript::DeSters)]);
    }

    #[test]
    fn alter_sau_create_or_alter_nu_e_modificare_daca_corpul_e_acelasi() {
        let baza = [
            ob("dbo", "p", "P", "CREATE PROC dbo.p AS SELECT 1"),
            ob("dbo", "v", "V", "CREATE VIEW dbo.v AS SELECT 1 AS a"),
        ];
        let script = "ALTER PROCEDURE dbo.p AS SELECT 1\nGO\nCREATE OR ALTER VIEW dbo.v AS SELECT 1 AS a\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.p", StareScript::Identic),
                ("dbo.v", StareScript::Identic)
            ]
        );
        assert!(a.randuri.iter().all(|r| r.avertizari.is_empty()));
    }

    #[test]
    fn corp_diferit_e_modificat_cu_rezumat_si_scor() {
        let baza = [ob(
            "dbo",
            "P",
            "P",
            "CREATE PROCEDURE dbo.P AS\nSELECT a FROM t\nSELECT b FROM u",
        )];
        let script = "CREATE OR ALTER PROCEDURE dbo.p AS\nSELECT a FROM t\nSELECT c FROM u\nGO";
        let a = analizeaza_script(script, "B", &baza);
        // majusculele din baza, nu din script
        assert_eq!(stari(&a), vec![("dbo.P", StareScript::Modificat)]);
        let r = &a.randuri[0];
        assert!(
            r.scor.is_some_and(|s| s > 50.0 && s < 100.0),
            "{:?}",
            r.scor
        );
        assert!(!r.rezumat.is_empty());
        // editorul are cu ce lucra: ambele parti, sub acelasi nume
        assert!(a.script.contains_key("dbo.P") && a.baza_obiecte.contains_key("dbo.P"));
    }

    #[test]
    fn nou_de_sters_si_stergere_fara_efect() {
        let baza = [ob("dbo", "vechi", "P", "CREATE PROC dbo.vechi AS SELECT 1")];
        let script = "CREATE PROCEDURE dbo.nou AS SELECT 1\nGO\nDROP PROCEDURE dbo.vechi\nGO\nDROP VIEW IF EXISTS dbo.lipsa\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.nou", StareScript::Nou),
                ("dbo.vechi", StareScript::DeSters),
                ("dbo.lipsa", StareScript::StergereFaraEfect),
            ]
        );
        assert_eq!(
            a.numaratoare(),
            vec![
                (StareScript::Nou, 1),
                (StareScript::DeSters, 1),
                (StareScript::StergereFaraEfect, 1)
            ]
        );
    }

    #[test]
    fn comenzile_care_ar_cadea_sunt_semnalate() {
        let baza = [ob(
            "dbo",
            "exista",
            "P",
            "CREATE PROC dbo.exista AS SELECT 1",
        )];
        let script =
            "CREATE PROCEDURE dbo.exista AS SELECT 1\nGO\nALTER PROCEDURE dbo.lipsa AS SELECT 1\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert!(a.randuri[0].avertizari[0].contains("linia 1: CREATE"));
        assert!(a.randuri[1].avertizari[0].contains("linia 3: ALTER"));
        assert_eq!(a.randuri[1].stare, StareScript::Nou);
    }

    #[test]
    fn tabelele_si_altele_nu_se_compara() {
        let baza = [ob(
            "dbo",
            "T",
            "U",
            "CREATE TABLE [dbo].[T] (\n  a int NULL\n)",
        )];
        let script = "ALTER TABLE dbo.T ADD b int\nCREATE TABLE dbo.Noua (x int)\nGO\nCREATE SYNONYM dbo.s FOR x.y";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(
            stari(&a),
            vec![
                ("dbo.T", StareScript::Necomparat),
                ("dbo.Noua", StareScript::Nou),
                ("dbo.s", StareScript::Necomparat),
            ]
        );
    }

    #[test]
    fn obiect_criptat_si_tip_schimbat() {
        let baza = [
            ob("dbo", "c", "P", ""),
            ob("dbo", "x", "V", "CREATE VIEW dbo.x AS SELECT 1 AS a"),
        ];
        let script = "ALTER PROC dbo.c AS SELECT 1\nGO\nCREATE OR ALTER PROC dbo.x AS SELECT 1\nGO";
        let a = analizeaza_script(script, "B", &baza);
        assert_eq!(a.randuri[0].stare, StareScript::Criptat);
        assert_eq!(a.randuri[1].stare, StareScript::Modificat);
        assert!(a.randuri[1].avertizari[0].contains("in baza e view"));
    }

    #[test]
    fn etichetele_starilor() {
        assert_eq!(StareScript::DeSters.eticheta(), "de sters");
        assert_eq!(
            StareScript::StergereFaraEfect.eticheta(),
            "stergere fara efect"
        );
        assert_eq!(StareScript::Identic.eticheta(), "identic");
    }
}
