//! Ce obiecte atinge un script de deploy: din textul lui (batch-uri cu `GO`),
//! instructiunile care creeaza, modifica, sterg, redenumesc obiecte sau le
//! schimba datele, indecsii si drepturile; cu schema, nume, linia, baza din
//! `USE`, setarile `SET` in vigoare si, pentru module, textul care se creeaza.
//!
//! **Se strica astfel:** un obiect atins de script lipseste din lista (si nu-l
//! mai verifica nimeni inainte de rulare), sau apare unul pe care scriptul nu-l
//! atinge: un `CREATE` dintr-un comentariu, dintr-un `PRINT`, ori un
//! `CREATE TABLE #t` din corpul unei proceduri luat drept tabel creat.
//!
//! Nu e un parser T-SQL. Se uita doar la cod (granitele vin din `lexer`) si
//! recunoaste formele care apar in scripturile de deploy: `CREATE [OR ALTER]
//! | ALTER | DROP <fel>`, indecsii, `INSERT` / `UPDATE` / `DELETE` / `MERGE`
//! / `TRUNCATE`, `GRANT` / `DENY` / `REVOKE`, `sp_rename`, `USE`, `SET
//! ANSI_NULLS` / `QUOTED_IDENTIFIER`, si SQL-ul dinamic dat ca sir literal lui
//! `EXEC(...)` sau `sp_executesql`. Un modul (procedura, functie, view,
//! trigger) e singur in batch-ul lui, deci dupa antetul lui restul batch-ului
//! e corp si nu se mai cauta nimic in el.

use crate::lexer::{bucati_go, segmente, Fel};

/// Ce face o instructiune cu obiectul.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actiune {
    /// `CREATE`: cade daca obiectul exista deja.
    Creare,
    /// `ALTER`: cade daca obiectul nu exista.
    Modificare,
    /// `CREATE OR ALTER`: merge in ambele cazuri.
    CreareSauModificare,
    /// `DROP`.
    Stergere,
    /// `sp_rename` sau `ALTER SCHEMA ... TRANSFER`: obiectul (sau o coloana /
    /// un index al lui) primeste alt nume; numele nou e in `detaliu`.
    Redenumire(&'static str),
    /// `DISABLE TRIGGER` / `ENABLE TRIGGER`.
    Activare(&'static str),
    /// Datele tabelului: `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `TRUNCATE`.
    Date(&'static str),
    /// Un index al tabelului: `CREATE INDEX`, `ALTER INDEX`, `DROP INDEX`;
    /// numele indexului e in `detaliu`.
    Index(&'static str),
    /// Drepturile pe obiect: `GRANT`, `DENY`, `REVOKE`.
    Drepturi(&'static str),
}

impl Actiune {
    /// Cuvintele din script, pentru afisare.
    pub fn cod(self) -> &'static str {
        match self {
            Actiune::Creare => "CREATE",
            Actiune::Modificare => "ALTER",
            Actiune::CreareSauModificare => "CREATE OR ALTER",
            Actiune::Stergere => "DROP",
            Actiune::Redenumire(c)
            | Actiune::Activare(c)
            | Actiune::Date(c)
            | Actiune::Index(c)
            | Actiune::Drepturi(c) => c,
        }
    }

    /// Schimba definitia obiectului (`CREATE` / `ALTER` / `DROP`), nu doar
    /// datele, indecsii, drepturile sau numele lui.
    pub fn e_definitie(self) -> bool {
        matches!(
            self,
            Actiune::Creare
                | Actiune::Modificare
                | Actiune::CreareSauModificare
                | Actiune::Stergere
        )
    }
}

/// Ce fel de obiect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FelObiect {
    Procedura,
    Functie,
    View,
    Trigger,
    /// `CREATE TRIGGER ... ON DATABASE | ALL SERVER`: nu tine de o schema si
    /// nu e in `sys.objects`, deci nu se compara.
    TriggerBaza,
    Tabel,
    /// `SYNONYM`, `TYPE`, `SEQUENCE`, `SCHEMA`: cuvantul, cu litere mici.
    Altul(String),
}

impl FelObiect {
    /// Modul: are text in `sys.sql_modules`, deci se poate compara cu baza.
    pub fn e_modul(&self) -> bool {
        matches!(
            self,
            FelObiect::Procedura | FelObiect::Functie | FelObiect::View | FelObiect::Trigger
        )
    }

    /// Obiectul are schema (`schema.nume`). O schema si un trigger de baza
    /// n-au: numele lor e singur.
    pub fn are_schema(&self) -> bool {
        !matches!(self, FelObiect::TriggerBaza) && *self != FelObiect::Altul("schema".into())
    }

    /// Cuvantul T-SQL, cu majuscule.
    pub fn cuvant(&self) -> String {
        match self {
            FelObiect::Procedura => "PROCEDURE".into(),
            FelObiect::Functie => "FUNCTION".into(),
            FelObiect::View => "VIEW".into(),
            FelObiect::Trigger => "TRIGGER".into(),
            FelObiect::TriggerBaza => "DATABASE TRIGGER".into(),
            FelObiect::Tabel => "TABLE".into(),
            FelObiect::Altul(c) => c.to_ascii_uppercase(),
        }
    }

    fn din_cuvant(c: &str) -> Option<FelObiect> {
        Some(match c.to_ascii_lowercase().as_str() {
            "proc" | "procedure" => FelObiect::Procedura,
            "function" => FelObiect::Functie,
            "view" => FelObiect::View,
            "trigger" => FelObiect::Trigger,
            "table" => FelObiect::Tabel,
            c @ ("synonym" | "type" | "sequence" | "schema") => FelObiect::Altul(c.to_string()),
            _ => return None,
        })
    }
}

/// O instructiune din script care atinge un obiect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instructiune {
    pub actiune: Actiune,
    pub fel: FelObiect,
    /// `None` cand numele n-are schema (`DROP PROCEDURE p`): obiectul e in
    /// schema implicita a celui care ruleaza scriptul.
    pub schema: Option<String>,
    pub nume: String,
    /// Linia cuvantului care incepe instructiunea, de la 1, in tot scriptul.
    pub linie: usize,
    /// Textul care creeaza modulul (batch-ul, sau sirul dat lui `EXEC`), fara
    /// spatiile de la capete. Doar la module create sau modificate: asta
    /// ajunge in `sys.sql_modules`.
    pub text: Option<String>,
    /// Baza din numele pe 3 parti (`Baza.dbo.T`; pe 4, `Server.Baza`), altfel
    /// din ultimul `USE` dinaintea instructiunii; `None` daca scriptul n-are
    /// `USE` (sau numele bazei e o variabila `sqlcmd`).
    pub baza: Option<String>,
    /// `SET ANSI_NULLS` / `SET QUOTED_IDENTIFIER` in vigoare, daca scriptul le
    /// da explicit inainte de instructiune.
    pub ansi_nulls: Option<bool>,
    pub quoted_identifier: Option<bool>,
    /// In corpul unui `IF` / `WHILE` / `ELSE` (instructiunea de dupa
    /// conditie sau blocul `BEGIN ... END`): poate sa nu ruleze, deci o
    /// comanda care ar cadea „neconditionat" nu se semnaleaza. Ce vine dupa
    /// corp nu mai e conditionat (K-CORE-17).
    pub conditionat: bool,
    /// Numele indexului, numele nou (`sp_rename`), coloana redenumita.
    pub detaliu: Option<String>,
}

/// Tot ce iese din script: instructiunile si ce nu se poate urmari de aici.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    pub instructiuni: Vec<Instructiune>,
    /// `(linie, mesaj)`: fisiere incluse cu `:r`, variabile `sqlcmd`, SQL
    /// dinamic construit din variabile.
    pub avertizari: Vec<(usize, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FelJeton {
    Cuvant,
    Identificator,
    /// Sir literal: `text` e interiorul, cu `''` desfacut.
    Sir,
    Semn,
}

#[derive(Debug, Clone)]
pub(crate) struct Jeton {
    pub(crate) fel: FelJeton,
    /// Pentru identificatori: interiorul, fara paranteze si fara dublari.
    pub(crate) text: String,
    /// Identificator intre ghilimele (`"..."`): cu `QUOTED_IDENTIFIER OFF`
    /// e un sir (K-CORE-4).
    ghilimele: bool,
    pub(crate) start: usize,
    sfarsit: usize,
}

fn e_caracter_cuvant(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$')
}

/// Interiorul unui delimitat (`'..'`, `[..]`, `".."`), cu dublarile desfacute.
fn interior(bucata: &str, deschis: char, inchis: char) -> String {
    let fara = bucata.strip_prefix(deschis).unwrap_or(bucata);
    let fara = fara.strip_suffix(inchis).unwrap_or(fara);
    fara.replace(&format!("{inchis}{inchis}"), &inchis.to_string())
}

/// Jetoanele de cod ale unui text: cuvinte, identificatori delimitati, siruri
/// si semne. Comentariile nu dau jetoane.
pub(crate) fn jetoane(text: &str) -> Vec<Jeton> {
    let mut rez = Vec::new();
    for s in segmente(text) {
        let bucata = &text[s.start..s.sfarsit];
        let jeton = |fel, text: String| Jeton {
            fel,
            text,
            ghilimele: s.fel == Fel::IdentificatorGhilimele,
            start: s.start,
            sfarsit: s.sfarsit,
        };
        match s.fel {
            Fel::Cod => {
                let mut it = bucata.char_indices().peekable();
                while let Some((i, c)) = it.next() {
                    if c.is_whitespace() {
                        continue;
                    }
                    let start = s.start + i;
                    let mut sf = start + c.len_utf8();
                    let fel = if e_caracter_cuvant(c) {
                        while let Some(&(j, d)) = it.peek() {
                            if !e_caracter_cuvant(d) {
                                break;
                            }
                            sf = s.start + j + d.len_utf8();
                            it.next();
                        }
                        FelJeton::Cuvant
                    } else {
                        FelJeton::Semn
                    };
                    rez.push(Jeton {
                        fel,
                        text: text[start..sf].to_string(),
                        ghilimele: false,
                        start,
                        sfarsit: sf,
                    });
                }
            }
            Fel::IdentificatorParanteze => {
                rez.push(jeton(FelJeton::Identificator, interior(bucata, '[', ']')))
            }
            Fel::IdentificatorGhilimele => {
                rez.push(jeton(FelJeton::Identificator, interior(bucata, '"', '"')))
            }
            Fel::Sir => rez.push(jeton(FelJeton::Sir, interior(bucata, '\'', '\''))),
            Fel::ComentariuLinie | Fel::ComentariuBloc => {}
        }
    }
    rez
}

fn e_cuvant(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Cuvant && j.text.eq_ignore_ascii_case(c))
}

fn e_unul(j: Option<&Jeton>, cuvinte: &[&str]) -> bool {
    cuvinte.iter().any(|c| e_cuvant(j, c))
}

fn e_semn(j: Option<&Jeton>, c: &str) -> bool {
    j.is_some_and(|j| j.fel == FelJeton::Semn && j.text == c)
}

/// Un nume din mai multe parti incepand cu `j[i]`: partile si pozitia de dupa
/// el. `db..x` da o parte goala in mijloc.
fn citeste_nume(j: &[Jeton], mut i: usize) -> Option<(Vec<String>, usize)> {
    let parte = |t: Option<&Jeton>| {
        t.filter(|t| matches!(t.fel, FelJeton::Cuvant | FelJeton::Identificator))
            .map(|t| t.text.clone())
    };
    let mut parti = vec![parte(j.get(i))?];
    i += 1;
    while e_semn(j.get(i), ".") {
        i += 1;
        match parte(j.get(i)) {
            Some(p) => {
                parti.push(p);
                i += 1;
            }
            None => parti.push(String::new()),
        }
    }
    if parti.last().is_some_and(String::is_empty) {
        return None;
    }
    Some((parti, i))
}

/// Partile unui nume scris intr-un sir (`'dbo.pFactura'`, `'[dbo].[t].[c]'`).
fn nume_din_sir(s: &str) -> Vec<String> {
    let j = jetoane(s);
    citeste_nume(&j, 0).map(|(p, _)| p).unwrap_or_default()
}

fn schema_si_nume(parti: &[String]) -> (Option<String>, String) {
    match parti {
        [nume] => (None, nume.clone()),
        [.., schema, nume] if schema.is_empty() => (None, nume.clone()),
        [.., schema, nume] => (Some(schema.clone()), nume.clone()),
        [] => (None, String::new()),
    }
}

/// Un nume de tinta care nu e obiect al bazei: tabel temporar, variabila.
fn e_temporar(nume: &str) -> bool {
    nume.starts_with('#') || nume.starts_with('@')
}

/// Pozitiile caracterelor `\n` din text, in ordine: indexul pentru [`linia`].
/// Il folosesc si `structura` (K-CORE-11).
pub(crate) fn randuri_noi(text: &str) -> Vec<usize> {
    text.bytes()
        .enumerate()
        .filter(|&(_, b)| b == b'\n')
        .map(|(i, _)| i)
        .collect()
}

/// Cuvintele cu care incepe o instructiune noua: acolo se opreste citirea
/// unui `ALTER TABLE` scris fara `;`.
const INCEPUT_INSTRUCTIUNE: &[&str] = &[
    "alter",
    "create",
    "drop",
    "insert",
    "update",
    "delete",
    "merge",
    "select",
    "exec",
    "execute",
    "if",
    "while",
    "begin",
    "end",
    "print",
    "grant",
    "deny",
    "revoke",
    "declare",
    "set",
    "go",
    "use",
    "with",
    "truncate",
    "raiserror",
    "throw",
    "commit",
    "rollback",
    "return",
    "enable",
    "disable",
];

/// Ce face un `ALTER TABLE`, dupa nume: `ADD COLUMN a, b`, `DROP COLUMN a`,
/// `ALTER COLUMN a`, `ADD CONSTRAINT x`, `DROP CONSTRAINT x` sau cuvantul
/// comenzii. Formele cu coloane sunt citite de `diff-obiecte`, care le
/// verifica pe coloanele din baza.
fn alter_tabel(j: &[Jeton], mut i: usize) -> Option<String> {
    let nume = |t: Option<&Jeton>| {
        t.filter(|t| matches!(t.fel, FelJeton::Cuvant | FelJeton::Identificator))
            .map(|t| t.text.clone())
    };
    // `WITH CHECK ADD CONSTRAINT ...`
    if e_cuvant(j.get(i), "with") && e_unul(j.get(i + 1), &["check", "nocheck"]) {
        i += 2;
    }
    let comanda = j.get(i)?.text.to_ascii_uppercase();
    match comanda.as_str() {
        "ADD" => {
            if e_cuvant(j.get(i + 1), "constraint") {
                return Some(format!("ADD CONSTRAINT {}", nume(j.get(i + 2))?));
            }
            // coloanele: primul nume, apoi fiecare nume de dupa o virgula de
            // pe nivelul de sus, pana la urmatoarea instructiune
            let mut coloane = Vec::new();
            let mut k = i + 1;
            let mut adancime = 0usize;
            let mut asteapta_nume = true;
            while let Some(t) = j.get(k) {
                if adancime == 0
                    && (e_semn(Some(t), ";")
                        || (!asteapta_nume && e_unul(Some(t), INCEPUT_INSTRUCTIUNE)))
                {
                    break;
                }
                if e_semn(Some(t), "(") {
                    adancime += 1;
                } else if e_semn(Some(t), ")") {
                    adancime = adancime.saturating_sub(1);
                } else if adancime == 0 && e_semn(Some(t), ",") {
                    asteapta_nume = true;
                } else if asteapta_nume {
                    asteapta_nume = false;
                    // `ADD a int, CONSTRAINT x ...`, `ADD PRIMARY KEY (...)`
                    if !e_unul(
                        Some(t),
                        &[
                            "constraint",
                            "primary",
                            "unique",
                            "foreign",
                            "check",
                            "index",
                            "period",
                        ],
                    ) {
                        coloane.push(nume(Some(t))?);
                    }
                }
                k += 1;
            }
            (!coloane.is_empty()).then(|| format!("ADD COLUMN {}", coloane.join(", ")))
        }
        "DROP" => {
            // `DROP CONSTRAINT x, COLUMN a, b`: o parte pe fel, cu `; `
            let mut parti = Vec::new();
            let mut k = i + 1;
            loop {
                let fel = if e_unul(j.get(k), &["column", "constraint"]) {
                    k += 1;
                    j[k - 1].text.to_ascii_uppercase()
                } else {
                    // `DROP x` fara cuvant e o constrangere
                    "CONSTRAINT".to_string()
                };
                if e_cuvant(j.get(k), "if") && e_cuvant(j.get(k + 1), "exists") {
                    k += 2;
                }
                let mut nume_uri = vec![nume(j.get(k))?];
                while e_semn(j.get(k + 1), ",") && !e_unul(j.get(k + 2), &["column", "constraint"])
                {
                    k += 2;
                    nume_uri.push(nume(j.get(k))?);
                }
                parti.push(format!("DROP {fel} {}", nume_uri.join(", ")));
                if !(e_semn(j.get(k + 1), ",") && e_unul(j.get(k + 2), &["column", "constraint"])) {
                    break;
                }
                k += 2;
            }
            Some(parti.join("; "))
        }
        "ALTER" if e_cuvant(j.get(i + 1), "column") => {
            Some(format!("ALTER COLUMN {}", nume(j.get(i + 2))?))
        }
        _ => Some(comanda).filter(|c| c.chars().all(|c| c.is_ascii_alphabetic())),
    }
}

/// Textul cu liniile de comanda `sqlcmd` (`:r`, `:setvar`, `:on error`...,
/// aceeasi regula ca `lexer::linii_sqlcmd`) inlocuite cu spatii, octet cu octet: pozitiile si liniile raman aceleasi.
fn fara_sqlcmd(text: &str) -> String {
    use crate::lexer::{segmente, Fel};
    // o linie dintr-un sir sau comentariu pe mai multe linii nu e comanda:
    // golita, isi pierdea apostroful de inchidere (K-CORE-6)
    let necod: Vec<(usize, usize)> = segmente(text)
        .into_iter()
        .filter(|s| s.fel != Fel::Cod)
        .map(|s| (s.start, s.sfarsit))
        .collect();
    let mut cursor = 0usize;
    let mut rez = String::with_capacity(text.len());
    let mut poz = 0usize;
    for (k, l) in text.split('\n').enumerate() {
        if k > 0 {
            rez.push('\n');
        }
        let inceput = poz + (l.len() - l.trim_start().len());
        while necod.get(cursor).is_some_and(|&(_, sf)| sf <= inceput) {
            cursor += 1;
        }
        let in_cod = !necod
            .get(cursor)
            .is_some_and(|&(st, sf)| st < inceput && inceput < sf);
        if in_cod && crate::lexer::e_comanda_sqlcmd(l) {
            rez.extend(std::iter::repeat_n(' ', l.len()));
        } else {
            rez.push_str(l);
        }
        poz += l.len() + 1;
    }
    rez
}

/// Linia (de la 1) a pozitiei `poz`, cautata binar in `randuri_noi`.
/// Inainte se numarau `\n`-urile de la inceputul textului la fiecare jeton:
/// patratic, minute intregi pe un script de 50.000 de `INSERT` (stres,
/// 2026-12-06).
pub(crate) fn linia(randuri_noi: &[usize], poz: usize) -> usize {
    randuri_noi.partition_point(|&p| p < poz) + 1
}

/// Antetul unui modul in jetoane: `(actiune, fel, indicele de dupa cuvantul
/// felului)`, daca `j[i]` incepe `CREATE [OR ALTER] <fel>` sau `ALTER <fel>`.
fn antet(j: &[Jeton], i: usize) -> Option<(Actiune, FelObiect, usize)> {
    let (actiune, poz_fel) = if e_cuvant(j.get(i), "create") {
        if e_cuvant(j.get(i + 1), "or") && e_cuvant(j.get(i + 2), "alter") {
            (Actiune::CreareSauModificare, i + 3)
        } else {
            (Actiune::Creare, i + 1)
        }
    } else if e_cuvant(j.get(i), "alter") {
        (Actiune::Modificare, i + 1)
    } else {
        return None;
    };
    let t = j.get(poz_fel).filter(|t| t.fel == FelJeton::Cuvant)?;
    let fel = FelObiect::din_cuvant(&t.text)?;
    Some((actiune, fel, poz_fel + 1))
}

/// `j[i]` e numele unui CTE: `WITH c AS (`, `, c AS (`, `WITH c (a, b) AS (`.
fn e_cte(j: &[Jeton], i: usize) -> Option<String> {
    let inainte = i.checked_sub(1).and_then(|p| j.get(p));
    if !(e_cuvant(inainte, "with") || e_semn(inainte, ",")) {
        return None;
    }
    let t = j
        .get(i)
        .filter(|t| matches!(t.fel, FelJeton::Cuvant | FelJeton::Identificator))?;
    let mut k = i + 1;
    if e_semn(j.get(k), "(") {
        // lista de coloane: doar nume si virgule pana la `)`. Altceva
        // inseamna ca nu e o lista de coloane; cautarea `)`-ului pana la
        // capatul batch-ului era patratica pe `, nume (` neinchise (K-CORE-16)
        k += 1;
        while j.get(k).is_some_and(|t| {
            matches!(t.fel, FelJeton::Cuvant | FelJeton::Identificator) || e_semn(Some(t), ",")
        }) {
            k += 1;
        }
        if !e_semn(j.get(k), ")") {
            return None;
        }
        k += 1;
    }
    (e_cuvant(j.get(k), "as") && e_semn(j.get(k + 1), "(")).then(|| t.text.to_ascii_lowercase())
}

/// Pentru fiecare jeton `(`, indicele de dupa `)`-ul lui; `j.len()` daca nu
/// se inchide. Calculat o data pe batch: cautat de la fiecare `WITH`, era
/// patratic pe paranteze neinchise (K-CORE-16).
fn dupa_paranteze(j: &[Jeton]) -> Vec<usize> {
    let mut dupa = vec![j.len(); j.len()];
    let mut deschise: Vec<usize> = Vec::new();
    for (k, t) in j.iter().enumerate() {
        if e_semn(Some(t), "(") {
            deschise.push(k);
        } else if e_semn(Some(t), ")") {
            if let Some(d) = deschise.pop() {
                dupa[d] = k + 1;
            }
        }
    }
    dupa
}

/// Granitele unui batch de care are nevoie corpul unui `IF` / `WHILE` /
/// `ELSE`, calculate o data pe batch: cautate de la fiecare `IF`, ar fi
/// patratice pe blocuri neinchise (ca K-CORE-16).
struct Corpuri<'a> {
    j: &'a [Jeton],
    /// [`dupa_paranteze`].
    paranteze: &'a [usize],
    /// Pentru un `BEGIN` de bloc (nu `BEGIN TRAN` & co) sau un `CASE`,
    /// indicele de dupa `END`-ul lui (si de dupa `TRY` / `CATCH` din
    /// `END TRY` / `END CATCH`); `j.len()` daca nu se inchide.
    blocuri: Vec<usize>,
    /// Jetonul e primul de pe randul lui.
    la_inceput_de_rand: Vec<bool>,
    /// Pentru un `IF` / `WHILE`, capatul (exclus) instructiunii lui
    /// ([`Corpuri::sfarsit_if`]). Calculate de la coada batch-ului spre cap:
    /// un `IF` pus in corpul altuia e mai la dreapta, deci e deja calculat,
    /// fara recursie si fara sa-l calculeze fiecare `IF` dinaintea lui.
    ifuri: Vec<usize>,
}

impl<'a> Corpuri<'a> {
    fn new(batch: &str, j: &'a [Jeton], paranteze: &'a [usize]) -> Self {
        let mut blocuri = vec![j.len(); j.len()];
        let mut deschise: Vec<usize> = Vec::new();
        for (k, t) in j.iter().enumerate() {
            if e_bloc_begin(j, k) || e_cuvant(Some(t), "case") {
                deschise.push(k);
            } else if e_cuvant(Some(t), "end") && !e_cuvant(j.get(k + 1), "conversation") {
                if let Some(d) = deschise.pop() {
                    let dupa = if e_unul(j.get(k + 1), &["try", "catch"]) {
                        k + 2
                    } else {
                        k + 1
                    };
                    blocuri[d] = dupa;
                }
            }
        }
        let la_inceput_de_rand = j
            .iter()
            .enumerate()
            .map(|(k, t)| {
                k == 0
                    || batch
                        .get(j[k - 1].sfarsit..t.start)
                        .is_some_and(|intre| intre.contains(['\n', '\r']))
            })
            .collect();
        let mut c = Corpuri {
            j,
            paranteze,
            blocuri,
            la_inceput_de_rand,
            ifuri: vec![j.len(); j.len()],
        };
        for k in (0..j.len()).rev() {
            if e_unul(j.get(k), &["if", "while"]) {
                c.ifuri[k] = c.sfarsit_if(k);
            }
        }
        c
    }

    /// Sare peste paranteza sau blocul `CASE` / `BEGIN` care incepe la `k`.
    fn peste(&self, k: usize) -> usize {
        if e_semn(self.j.get(k), "(") {
            self.paranteze.get(k).copied().unwrap_or(self.j.len())
        } else if e_cuvant(self.j.get(k), "case") || e_bloc_begin(self.j, k) {
            self.blocuri.get(k).copied().unwrap_or(self.j.len())
        } else {
            k + 1
        }
    }

    /// Capatul (exclus) instructiunii `IF` / `WHILE` de la `i`: conditia,
    /// corpul si, la `IF`, ramura `ELSE`.
    fn sfarsit_if(&self, i: usize) -> usize {
        // conditia tine pana la primul cuvant care incepe o instructiune, in
        // afara parantezelor; `UPDATE(col)` dintr-un trigger e functie
        let mut k = i + 1;
        while k < self.j.len() {
            let t = self.j.get(k);
            if e_unul(t, INCEPUT_CORP) && !(e_cuvant(t, "update") && e_semn(self.j.get(k + 1), "("))
            {
                break;
            }
            k = self.peste(k);
        }
        let mut e = self.sfarsit_corp(k);
        if e_cuvant(self.j.get(i), "if") && e_cuvant(self.j.get(e), "else") {
            e = self.sfarsit_corp(e + 1);
        }
        e
    }

    /// Capatul (exclus) corpului care incepe la `k`: un bloc `BEGIN ... END`
    /// (cu `BEGIN CATCH`-ul de dupa un `END TRY`), un `IF` / `WHILE` intreg
    /// sau o singura instructiune.
    fn sfarsit_corp(&self, k: usize) -> usize {
        let j = self.j;
        if k >= j.len() {
            return j.len();
        }
        if e_bloc_begin(j, k) {
            let e = self.peste(k);
            if e_cuvant(j.get(k + 1), "try")
                && e_bloc_begin(j, e)
                && e_cuvant(j.get(e + 1), "catch")
            {
                return self.peste(e);
            }
            return e;
        }
        if e_unul(j.get(k), &["if", "while"]) {
            return self.ifuri.get(k).copied().unwrap_or(j.len());
        }
        // o singura instructiune: pana la `;`, la `ELSE`, la `END`-ul
        // blocului care o cuprinde, la un cuvant care nu poate fi decat
        // inceput de instructiune, sau la unul care de obicei incepe o
        // instructiune, pus la inceput de rand. `SET` dupa `UPDATE`, `SELECT`
        // / `EXEC` dupa `INSERT` si ramurile unui `MERGE` (care se termina
        // doar la `;`) sunt ale ei.
        let prim = j.get(k);
        let merge = e_cuvant(prim, "merge");
        let mut p = self.peste(k);
        while p < j.len() {
            let t = j.get(p);
            if e_semn(t, ";") || e_unul(t, &["else", "end"]) {
                return p;
            }
            if !merge {
                if e_unul(t, INCEPUT_SIGUR) {
                    return p;
                }
                let continuare = (e_cuvant(t, "set") && e_cuvant(prim, "update"))
                    || (e_unul(t, &["select", "exec", "execute", "with"])
                        && e_cuvant(prim, "insert"))
                    || (e_cuvant(t, "select")
                        && e_unul(j.get(p - 1), &["union", "all", "except", "intersect"]))
                    || (e_cuvant(t, "with") && e_semn(j.get(p + 1), "("));
                if self.la_inceput_de_rand[p] && e_unul(t, INCEPUT_DE_RAND) && !continuare {
                    return p;
                }
            }
            p = self.peste(p);
        }
        j.len()
    }
}

/// `j[k]` e un `BEGIN` de bloc (`BEGIN`, `BEGIN TRY`, `BEGIN CATCH`), nu o
/// instructiune (`BEGIN TRAN`, `BEGIN DIALOG`...).
fn e_bloc_begin(j: &[Jeton], k: usize) -> bool {
    e_cuvant(j.get(k), "begin")
        && !e_unul(
            j.get(k + 1),
            &[
                "tran",
                "transaction",
                "distributed",
                "dialog",
                "conversation",
            ],
        )
}

/// Cuvintele care incep corpul unui `IF` / `WHILE` (sfarsitul conditiei).
const INCEPUT_CORP: &[&str] = &[
    "begin",
    "if",
    "while",
    "select",
    "set",
    "insert",
    "update",
    "delete",
    "merge",
    "drop",
    "create",
    "alter",
    "truncate",
    "exec",
    "execute",
    "declare",
    "print",
    "return",
    "raiserror",
    "throw",
    "goto",
    "break",
    "continue",
    "commit",
    "rollback",
    "save",
    "grant",
    "revoke",
    "deny",
    "open",
    "close",
    "fetch",
    "deallocate",
    "waitfor",
    "use",
    "dbcc",
    "with",
    "bulk",
    "enable",
    "disable",
    "kill",
    "checkpoint",
    "reconfigure",
    "backup",
    "restore",
    "readtext",
    "writetext",
    "updatetext",
    "receive",
    "send",
    "move",
    "get",
];

/// Cuvintele care nu pot continua o instructiune: oriunde ar fi, incep alta.
const INCEPUT_SIGUR: &[&str] = &[
    "if",
    "while",
    "begin",
    "declare",
    "print",
    "return",
    "raiserror",
    "throw",
    "goto",
    "break",
    "continue",
    "use",
];

/// Cuvintele care de obicei incep o instructiune, dar pot fi si in
/// interiorul uneia (`ALTER TABLE t DROP ...`, `INSERT ... SELECT`): o
/// termina doar la inceput de rand.
const INCEPUT_DE_RAND: &[&str] = &[
    "select",
    "set",
    "insert",
    "update",
    "delete",
    "merge",
    "drop",
    "create",
    "alter",
    "truncate",
    "exec",
    "execute",
    "grant",
    "revoke",
    "deny",
    "commit",
    "rollback",
    "save",
    "open",
    "close",
    "fetch",
    "deallocate",
    "waitfor",
    "dbcc",
    "with",
    "bulk",
    "enable",
    "disable",
];

/// Unde se termina instructiunea unui `WITH`, de la numele primului CTE
/// (`i`): dupa definitii (`c AS (...)`, despartite prin virgula) vine
/// instructiunea care le foloseste; ea se termina la primul `;` de nivel 0
/// sau la inceputul altei instructiuni de nivel 0. Un `MERGE` se termina
/// doar la `;` (il cere T-SQL): ramurile lui (`THEN DELETE`) sunt tot ale
/// lui. Fara capat, sfarsitul batch-ului. Inainte, CTE-ul traia pana la
/// `GO` si ascundea tabelul real cu acelasi nume (K-CORE-5).
///
/// `dupa` e [`dupa_paranteze`] pe acelasi `j`: parantezele se sar dintr-un
/// pas, deci fiecare `WITH` costa doar jetoanele de nivel 0 pana la capatul
/// instructiunii lui.
fn sfarsit_cte(j: &[Jeton], dupa: &[usize], i: usize) -> usize {
    // sare peste paranteza care incepe la `k`, daca e una
    let peste = |k: usize| -> usize {
        if e_semn(j.get(k), "(") {
            dupa.get(k).copied().unwrap_or(j.len())
        } else {
            k
        }
    };
    // definitiile: nume [(coloane)] AS (...) [, ...]
    let mut k = i;
    loop {
        k = peste(k + 1);
        if !e_cuvant(j.get(k), "as") {
            return j.len();
        }
        k = peste(k + 1);
        if e_semn(j.get(k), ",") {
            k += 1;
            continue;
        }
        break;
    }
    // instructiunea care le foloseste
    let merge = e_cuvant(j.get(k), "merge");
    let mut p = k + 1;
    while p < j.len() {
        let t = &j[p];
        if e_semn(Some(t), "(") {
            p = peste(p);
            continue;
        }
        if e_semn(Some(t), ";") {
            return p;
        }
        let incepe = e_unul(
            Some(t),
            &[
                "insert", "update", "delete", "merge", "drop", "create", "alter", "truncate",
                "exec", "execute", "declare", "if", "while", "begin", "end", "print", "return",
            ],
        ) || (e_cuvant(Some(t), "with") && !e_semn(j.get(p + 1), "("));
        if incepe && !merge {
            return p;
        }
        p += 1;
    }
    j.len()
}

/// Numele care se termina la jetonul `sf` (inclusiv), citit inapoi:
/// partile si indicele primului jeton.
fn nume_inapoi(j: &[Jeton], sf: usize) -> Option<(Vec<String>, usize)> {
    let e_parte = |k: usize| {
        j.get(k)
            .is_some_and(|t| matches!(t.fel, FelJeton::Cuvant | FelJeton::Identificator))
    };
    if !e_parte(sf) {
        return None;
    }
    let mut start = sf;
    while start >= 2 && e_semn(j.get(start - 1), ".") && e_parte(start - 2) {
        start -= 2;
    }
    let parti = (start..=sf).step_by(2).map(|k| j[k].text.clone()).collect();
    Some((parti, start))
}

/// Tabelul unui alias: dupa `de_la`, un `FROM | JOIN | , tabel [AS] alias`.
/// Cauta in cel mult 300 de jetoane, cat tine o instructiune obisnuita.
fn tabel_alias(j: &[Jeton], de_la: usize, alias: &str) -> Option<Vec<String>> {
    let pana = j.len().min(de_la + 300);
    for k in de_la..pana {
        let t = &j[k];
        if t.fel != FelJeton::Cuvant || !t.text.eq_ignore_ascii_case(alias) || k < 2 {
            continue;
        }
        let sf = if e_cuvant(j.get(k - 1), "as") {
            k - 2
        } else {
            k - 1
        };
        let Some((parti, start)) = nume_inapoi(j, sf) else {
            continue;
        };
        let inainte = start.checked_sub(1).and_then(|p| j.get(p));
        if e_unul(inainte, &["from", "join"]) || e_semn(inainte, ",") {
            return Some(parti);
        }
    }
    None
}

/// Ce stie scriptul, de la un batch la altul.
#[derive(Debug, Clone, Default)]
struct Sesiune {
    baza: Option<String>,
    ansi_nulls: Option<bool>,
    quoted_identifier: Option<bool>,
}

/// Cititorul unui text (scriptul, sau un sir de SQL dinamic din el).
struct Cititor<'a> {
    rez: &'a mut Script,
    sesiune: Sesiune,
    /// Numele CTE-urilor din batch-ul curent (`WITH c AS (...)`): un
    /// `UPDATE c` nu atinge un obiect cu numele asta.
    cte: std::collections::HashSet<String>,
    /// Jetonul (in batch-ul curent) unde se termina instructiunea CTE-urilor
    /// din `cte`: de acolo numele lor sunt iar tabele (K-CORE-5).
    cte_pana: usize,
    /// Jetonul de dupa un `SET ... ON|OFF` din batch-ul curent: acolo incepe
    /// o instructiune noua, deci `ON`-ul dinainte nu e `ON DELETE` (K-CORE-1).
    dupa_set: Option<usize>,
}

impl Cititor<'_> {
    #[allow(clippy::too_many_arguments)]
    fn pune(
        &mut self,
        actiune: Actiune,
        fel: FelObiect,
        parti: &[String],
        linie: usize,
        text: Option<String>,
        conditionat: bool,
        detaliu: Option<String>,
    ) {
        let (schema, nume) = schema_si_nume(parti);
        if nume.is_empty() || e_temporar(&nume) {
            return;
        }
        // `AltaBaza.dbo.T` / `Srv.AltaBaza.dbo.T`: baza (si serverul) din nume
        // bat `USE`-ul; altfel operatia aparea pe baza analizata (K-CORE-2)
        let baza = match parti {
            [server, baza, _, _] if !baza.is_empty() => Some(if server.is_empty() {
                baza.clone()
            } else {
                format!("{server}.{baza}")
            }),
            [baza, _, _] if !baza.is_empty() => Some(baza.clone()),
            _ => self.sesiune.baza.clone(),
        };
        self.rez.instructiuni.push(Instructiune {
            actiune,
            fel,
            schema,
            nume,
            linie,
            text,
            baza,
            ansi_nulls: self.sesiune.ansi_nulls,
            quoted_identifier: self.sesiune.quoted_identifier,
            conditionat,
            detaliu,
        });
    }

    /// Batch-urile unui text, taiate pe `GO`; `linie_baza` e linia din
    /// script pe care incepe textul (la SQL dinamic, linia sirului).
    fn text(&mut self, text_original: &str, linie_baza: usize, conditionat: bool) {
        // comenzile `sqlcmd` nu ajung la SQL Server: le golim (aceeasi
        // lungime, ca pozitiile si liniile sa ramana), altfel `:r` dinaintea
        // unui `CREATE PROC` ar parea o instructiune in fata lui
        let golit = fara_sqlcmd(text_original);
        let text = golit.as_str();
        let nl = randuri_noi(text);
        let mut start = 0usize;
        // pe bucatile `GO` (si cele despartite cu CR singur), nu pe linia
        // fizica: ce sta langa `GO` pe aceeasi linie ramane in analiza (K-CORE-3)
        let bucati = bucati_go(text);
        // un `GO` din comentariu bloc nu taie aici, dar SSMS / `sqlcmd` pot
        // sa-l taie (neverificat): ce urmeaza ar rula ca batch separat,
        // nevazut de analiza (K-CORE-19)
        let taiate: Vec<usize> = bucati.iter().map(|&(st, _)| linia(&nl, st)).collect();
        for l in crate::lexer::linii_go(text) {
            if taiate.binary_search(&l).is_err() {
                self.rez.avertizari.push((
                    linie_baza + l - 1,
                    "GO intr-un comentariu bloc: SSMS sau sqlcmd pot taia batch-ul aici, \
                     iar ce urmeaza ar rula separat, neanalizat"
                        .into(),
                ));
            }
        }
        for (st, sf) in bucati {
            self.batch(text, &nl, start, st, linie_baza, conditionat);
            start = sf;
        }
        if start < text.len() {
            self.batch(text, &nl, start, text.len(), linie_baza, conditionat);
        }
        // comenzile `sqlcmd`, pe linii proprii, in afara oricarui batch
        for (nr, l) in text_original.lines().enumerate() {
            let t = l.trim_start();
            let linie = linie_baza + nr;
            // `get`, nu `t[..2]`: o linie care incepe cu BOM sau cu o litera
            // pe mai multi octeti nu are granita de caracter la 2 (fuzz)
            let include = t
                .get(..2)
                .filter(|p| p.eq_ignore_ascii_case(":r"))
                .and_then(|_| t.get(2..))
                .filter(|rest| rest.starts_with(' '));
            if let Some(fisier) = include {
                self.rez.avertizari.push((
                    linie,
                    format!(
                        "include fisierul {}; obiectele din el nu sunt analizate",
                        fisier.trim()
                    ),
                ));
            } else if t.contains("$(") {
                self.rez.avertizari.push((
                    linie,
                    "variabila sqlcmd $(...): valoarea ei nu se stie de aici".into(),
                ));
            }
        }
    }

    fn batch(
        &mut self,
        text: &str,
        nl: &[usize],
        start: usize,
        sfarsit: usize,
        linie_baza: usize,
        conditionat_extern: bool,
    ) {
        let batch = &text[start..sfarsit];
        let j = jetoane(batch);
        let paranteze = dupa_paranteze(&j);
        let corpuri = Corpuri::new(batch, &j, &paranteze);
        let linie_de = |k: usize| linie_baza + linia(nl, start + j[k].start) - 1;
        let mut i = 0usize;
        // jetoanele dinainte de `conditionat_pana` sunt in corpul unui `IF` /
        // `WHILE` / `ELSE`; dupa el, instructiunile ruleaza iar sigur.
        // Inainte, primul `IF` facea conditionat tot restul batch-ului
        // (K-CORE-17)
        let mut conditionat_pana = 0usize;
        self.cte.clear();
        self.dupa_set = None;
        while i < j.len() {
            let t = &j[i];
            // ce urmeaza dupa un `IF` / `WHILE` poate sa nu ruleze
            if e_unul(Some(t), &["if", "while"]) {
                conditionat_pana = conditionat_pana.max(corpuri.ifuri[i]);
                i += 1;
                continue;
            }
            // un `ELSE` ramas fara `IF`-ul lui (corpul citit prea scurt)
            if e_cuvant(Some(t), "else") {
                conditionat_pana = conditionat_pana.max(corpuri.sfarsit_corp(i + 1));
                i += 1;
                continue;
            }
            let conditionat = conditionat_extern || i < conditionat_pana;
            self.comanda_periculoasa(&j, i, linie_de(i));
            // un CTE traieste doar in instructiunea lui (K-CORE-5)
            if i >= self.cte_pana {
                self.cte.clear();
            }
            if let Some(nume) = e_cte(&j, i) {
                if e_cuvant(i.checked_sub(1).and_then(|p| j.get(p)), "with") {
                    self.cte.clear();
                    self.cte_pana = sfarsit_cte(&j, &paranteze, i);
                }
                self.cte.insert(nume);
            }
            if let Some(dupa) = self.transfer(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.activare(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.select_into(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.sesiune_din(&j, i) {
                self.dupa_set = Some(dupa);
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.dinamic(&j, i, &linie_de, conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.redenumire(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.drepturi(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.index(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if let Some(dupa) = self.date(&j, i, linie_de(i), conditionat) {
                i = dupa;
                continue;
            }
            if e_cuvant(Some(t), "drop") {
                i = self.drop(&j, i, linie_de(i), conditionat);
                continue;
            }
            let Some((actiune, mut fel, dupa_fel)) = antet(&j, i) else {
                if e_cuvant(Some(t), "alter") {
                    self.fel_neurmarit(&j, i, linie_de(i));
                }
                i += 1;
                continue;
            };
            let Some((parti, dupa)) = citeste_nume(&j, dupa_fel) else {
                i = dupa_fel;
                continue;
            };
            if fel == FelObiect::Trigger
                && e_cuvant(j.get(dupa), "on")
                && e_unul(j.get(dupa + 1), &["database", "all"])
            {
                fel = FelObiect::TriggerBaza;
            }
            let linie = linie_de(i);
            if fel.e_modul() && i > 0 {
                // SQL Server: `CREATE PROCEDURE` & co trebuie sa fie prima
                // instructiune din batch, altfel refuza tot batch-ul
                self.rez.avertizari.push((
                    linie,
                    format!(
                        "{} {} nu e prima instructiune din batch-ul lui (lipseste un GO \
                         inainte?); SQL Server refuza batch-ul",
                        actiune.cod(),
                        fel.cuvant()
                    ),
                ));
            }
            if fel.e_modul() || fel == FelObiect::TriggerBaza {
                // textul de la inceputul batch-ului, cu comentariile dinainte:
                // asa il retine SQL Server
                let text_modul = fel.e_modul().then(|| batch.trim().to_string());
                self.pune(actiune, fel, &parti, linie, text_modul, conditionat, None);
                // restul batch-ului e corpul modulului
                return;
            }
            let detaliu = (actiune == Actiune::Modificare && fel == FelObiect::Tabel)
                .then(|| alter_tabel(&j, dupa))
                .flatten();
            self.pune(actiune, fel, &parti, linie, None, conditionat, detaliu);
            i = dupa;
        }
    }

    /// `USE baza`, `SET ANSI_NULLS ON`, `SET QUOTED_IDENTIFIER OFF`,
    /// `SET ANSI_NULLS, QUOTED_IDENTIFIER ON`; orice alt `SET <optiuni> ON|OFF`
    /// si `SET IDENTITY_INSERT <tabel> ON|OFF` se consuma, fara efect.
    fn sesiune_din(&mut self, j: &[Jeton], i: usize) -> Option<usize> {
        if e_cuvant(j.get(i), "use") {
            let (parti, dupa) = citeste_nume(j, i + 1)?;
            let baza = parti.join(".");
            self.sesiune.baza = (!baza.contains("$(")).then_some(baza);
            return Some(dupa);
        }
        if !e_cuvant(j.get(i), "set") {
            return None;
        }
        // `SET IDENTITY_INSERT dbo.T ON`: optiunea are un nume de tabel
        if e_cuvant(j.get(i + 1), "identity_insert") {
            let (_, dupa) = citeste_nume(j, i + 2)?;
            return e_unul(j.get(dupa), &["on", "off"]).then_some(dupa + 1);
        }
        let mut k = i + 1;
        let mut optiuni = Vec::new();
        while let Some(t) = j.get(k).filter(|t| t.fel == FelJeton::Cuvant) {
            if t.text.eq_ignore_ascii_case("on") || t.text.eq_ignore_ascii_case("off") {
                break;
            }
            optiuni.push(t.text.to_ascii_lowercase());
            k += 1;
            if !e_semn(j.get(k), ",") {
                break;
            }
            k += 1;
        }
        let valoare = if e_cuvant(j.get(k), "on") {
            true
        } else if e_cuvant(j.get(k), "off") {
            false
        } else {
            return None;
        };
        for o in &optiuni {
            match o.as_str() {
                "ansi_nulls" => self.sesiune.ansi_nulls = Some(valoare),
                "quoted_identifier" => self.sesiune.quoted_identifier = Some(valoare),
                _ => {}
            }
        }
        Some(k + 1)
    }

    /// `EXEC('...')`, `EXEC [dbo.]sp_executesql [@statement =] N'...'`: sirul
    /// se citeste ca script. Un sir construit din variabile nu se vede.
    fn dinamic(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie_de: &dyn Fn(usize) -> usize,
        conditionat: bool,
    ) -> Option<usize> {
        let e_sp = |p: &[String]| {
            p.last()
                .is_some_and(|x| x.eq_ignore_ascii_case("sp_executesql"))
        };
        let exec = e_unul(j.get(i), &["exec", "execute"]);
        // `sp_executesql N'...'` fara `EXEC`, ca prima instructiune din batch
        let fara_exec = !exec && i == 0 && citeste_nume(j, i).is_some_and(|(p, _)| e_sp(&p));
        if !exec && !fara_exec {
            return None;
        }
        let mut k = if exec { i + 1 } else { i };
        // `EXEC @r = sp_executesql ...`: codul de retur
        if exec && j.get(k).is_some_and(|t| t.text.starts_with('@')) && e_semn(j.get(k + 1), "=") {
            k += 2;
        }
        let paranteza = exec && e_semn(j.get(k), "(");
        if paranteza {
            k += 1;
        } else {
            let (parti, dupa) = citeste_nume(j, k)?;
            if !e_sp(&parti) {
                return None;
            }
            k = dupa;
            // parametrul se numeste `@stmt`; `@statement` ramane, din istorie
            if e_unul(j.get(k), &["@stmt", "@statement"]) && e_semn(j.get(k + 1), "=") {
                k += 2;
            }
        }
        if e_cuvant(j.get(k), "n") {
            k += 1;
        }
        // `"..."` e sir doar cu `QUOTED_IDENTIFIER OFF`; necunoscut (`sqlcmd`
        // il are implicit OFF): se citeste, cu avertizare
        let qi = self.sesiune.quoted_identifier;
        let in_ghilimele = j
            .get(k)
            .is_some_and(|t| t.fel == FelJeton::Identificator && t.ghilimele);
        if in_ghilimele && qi != Some(false) {
            self.rez.avertizari.push((
                linie_de(i),
                if qi == Some(true) {
                    "SQL dinamic intre ghilimele: cu QUOTED_IDENTIFIER ON e un nume, nu se executa; verifica-l de mana".into()
                } else {
                    "SQL dinamic intre ghilimele: se executa doar cu QUOTED_IDENTIFIER OFF (implicit in sqlcmd)".into()
                },
            ));
        }
        let e_sir = |t: &&Jeton| t.fel == FelJeton::Sir || (in_ghilimele && qi != Some(true));
        let Some(sir) = j.get(k).filter(e_sir) else {
            if !in_ghilimele {
                self.rez.avertizari.push((
                    linie_de(i),
                    if j.get(k).is_some_and(|t| t.text.starts_with('@')) {
                        "SQL dinamic din variabila: ce creeaza nu se vede de aici".into()
                    } else {
                        "SQL dinamic care nu se poate citi de aici: ce creeaza nu se vede".into()
                    },
                ));
            }
            return Some(k);
        };
        let continut = sir.text.clone();
        let linie = linie_de(k);
        let sesiune = self.sesiune.clone();
        let cte = std::mem::take(&mut self.cte);
        let cte_pana = self.cte_pana;
        self.text(&continut, linie, conditionat);
        // sesiunea dinamica nu schimba sesiunea scriptului
        self.sesiune = sesiune;
        self.cte = cte;
        self.cte_pana = cte_pana;
        let mut dupa = k + 1;
        if e_semn(j.get(dupa), "+") {
            self.rez.avertizari.push((
                linie,
                "SQL dinamic lipit din bucati: s-a citit doar prima".into(),
            ));
        }
        if paranteza {
            while dupa < j.len() && !e_semn(j.get(dupa), ")") {
                dupa += 1;
            }
            dupa += 1;
        }
        Some(dupa)
    }

    /// `sp_rename 'vechi', 'nou' [, 'COLUMN' | 'INDEX' | 'OBJECT']`.
    fn redenumire(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie: usize,
        conditionat: bool,
    ) -> Option<usize> {
        let k0 = if e_unul(j.get(i), &["exec", "execute"]) {
            i + 1
        } else {
            i
        };
        let (parti, mut k) = citeste_nume(j, k0)?;
        if !parti
            .last()
            .is_some_and(|p| p.eq_ignore_ascii_case("sp_rename"))
        {
            return None;
        }
        let mut argumente = Vec::new();
        loop {
            if j.get(k).is_some_and(|t| t.text.starts_with('@')) && e_semn(j.get(k + 1), "=") {
                k += 2;
            }
            if e_cuvant(j.get(k), "n") {
                k += 1;
            }
            match j.get(k).filter(|t| t.fel == FelJeton::Sir) {
                Some(t) => argumente.push(t.text.clone()),
                None => break,
            }
            k += 1;
            if !e_semn(j.get(k), ",") {
                break;
            }
            k += 1;
        }
        let vechi = nume_din_sir(argumente.first()?);
        let nou = argumente.get(1).cloned().unwrap_or_default();
        let fel_nume = argumente
            .get(2)
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if fel_nume == "column" || fel_nume == "index" {
            // `tabel.coloana`: obiectul atins e tabelul
            let tabel = &vechi[..vechi.len().saturating_sub(1)];
            let ce = vechi.last().cloned().unwrap_or_default();
            let detaliu = format!(
                "{} {ce} -> {nou}",
                if fel_nume == "column" {
                    "coloana"
                } else {
                    "indexul"
                }
            );
            self.pune(
                Actiune::Redenumire("sp_rename"),
                FelObiect::Tabel,
                tabel,
                linie,
                None,
                conditionat,
                Some(detaliu),
            );
        } else {
            self.pune(
                Actiune::Redenumire("sp_rename"),
                FelObiect::Altul("obiect".into()),
                &vechi,
                linie,
                None,
                conditionat,
                Some(nou),
            );
        }
        Some(k)
    }

    /// `GRANT | DENY | REVOKE ... ON [OBJECT::]nume TO ...`. Drepturile pe
    /// baza sau pe server (fara `ON`) nu ating un obiect.
    fn drepturi(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie: usize,
        conditionat: bool,
    ) -> Option<usize> {
        let cod = ["grant", "deny", "revoke"]
            .into_iter()
            .find(|c| e_cuvant(j.get(i), c))?;
        let mut k = i + 1;
        while k < j.len() && !e_cuvant(j.get(k), "on") {
            if e_unul(j.get(k), &["to", "from"]) || e_semn(j.get(k), ";") {
                return Some(k);
            }
            k += 1;
        }
        k += 1;
        if e_semn(j.get(k + 1), ":") && e_semn(j.get(k + 2), ":") {
            // `SCHEMA::rap`, `DATABASE::b`: nu e un obiect
            if !e_cuvant(j.get(k), "object") {
                return Some(k + 3);
            }
            k += 3;
        }
        let (parti, dupa) = citeste_nume(j, k)?;
        let cod = match cod {
            "grant" => "GRANT",
            "deny" => "DENY",
            _ => "REVOKE",
        };
        self.pune(
            Actiune::Drepturi(cod),
            FelObiect::Altul("obiect".into()),
            &parti,
            linie,
            None,
            conditionat,
            None,
        );
        Some(dupa)
    }

    /// `CREATE [UNIQUE] [CLUSTERED | NONCLUSTERED] [COLUMNSTORE] INDEX ix ON
    /// t`, `ALTER INDEX ix | ALL ON t`, `DROP INDEX [IF EXISTS] ix ON t` si
    /// forma veche `DROP INDEX t.ix`.
    fn index(&mut self, j: &[Jeton], i: usize, linie: usize, conditionat: bool) -> Option<usize> {
        let cod = if e_cuvant(j.get(i), "create") {
            "CREATE INDEX"
        } else if e_cuvant(j.get(i), "alter") {
            "ALTER INDEX"
        } else if e_cuvant(j.get(i), "drop") {
            "DROP INDEX"
        } else {
            return None;
        };
        let mut k = i + 1;
        while e_unul(
            j.get(k),
            &[
                "unique",
                "clustered",
                "nonclustered",
                "columnstore",
                "xml",
                "spatial",
                "primary",
            ],
        ) {
            k += 1;
        }
        if !e_cuvant(j.get(k), "index") {
            return None;
        }
        k += 1;
        if e_cuvant(j.get(k), "if") && e_cuvant(j.get(k + 1), "exists") {
            k += 2;
        }
        let (ix, dupa) = citeste_nume(j, k)?;
        if e_cuvant(j.get(dupa), "on") {
            let (tabel, dupa) = citeste_nume(j, dupa + 1)?;
            let nume_ix = ix.last().cloned();
            self.pune(
                Actiune::Index(cod),
                FelObiect::Tabel,
                &tabel,
                linie,
                None,
                conditionat,
                nume_ix,
            );
            return Some(dupa);
        }
        // `DROP INDEX tabel.ix`
        let tabel = &ix[..ix.len().saturating_sub(1)];
        self.pune(
            Actiune::Index(cod),
            FelObiect::Tabel,
            tabel,
            linie,
            None,
            conditionat,
            ix.last().cloned(),
        );
        Some(dupa)
    }

    /// `INSERT [INTO] t`, `UPDATE t SET`, `DELETE [FROM] t`, `DELETE a FROM
    /// t a`, `MERGE [INTO] t`, `TRUNCATE TABLE t`.
    fn date(&mut self, j: &[Jeton], i: usize, linie: usize, conditionat: bool) -> Option<usize> {
        // `ON DELETE CASCADE`, `FOR UPDATE OF`, `WHEN MATCHED THEN UPDATE`
        // (clauza unui MERGE): nu sunt instructiuni proprii
        // `ON`-ul unui `SET NOCOUNT ON` scris fara `;` nu e o clauza: dupa el
        // incepe o instructiune (K-CORE-1)
        let inainte = i.checked_sub(1).and_then(|p| j.get(p));
        let clauza = e_unul(inainte, &["on", "for", "then"]) || e_semn(inainte, ",");
        if clauza && self.dupa_set != Some(i) {
            return None;
        }
        let (cod, mut k) = if e_cuvant(j.get(i), "insert") {
            ("INSERT", i + 1)
        } else if e_cuvant(j.get(i), "update") {
            if e_cuvant(j.get(i + 1), "statistics") {
                return None;
            }
            ("UPDATE", i + 1)
        } else if e_cuvant(j.get(i), "delete") {
            ("DELETE", i + 1)
        } else if e_cuvant(j.get(i), "merge") {
            ("MERGE", i + 1)
        } else if e_cuvant(j.get(i), "truncate") && e_cuvant(j.get(i + 1), "table") {
            ("TRUNCATE", i + 2)
        } else {
            return None;
        };
        if e_unul(j.get(k), &["into", "from"]) {
            k += 1;
        }
        if e_cuvant(j.get(k), "top") {
            // `DELETE TOP (10) FROM t`
            while k < j.len() && !e_semn(j.get(k), ")") {
                k += 1;
            }
            k += 1;
            if e_cuvant(j.get(k), "from") {
                k += 1;
            }
        }
        let (mut parti, mut dupa) = citeste_nume(j, k)?;
        if cod == "DELETE" && e_cuvant(j.get(dupa), "from") {
            // `DELETE a FROM Tabel a`: tinta e tabelul de dupa FROM
            if let Some((p, d)) = citeste_nume(j, dupa + 1) {
                parti = p;
                dupa = d;
            }
        }
        if let [unic] = parti.as_slice() {
            if self.cte.contains(&unic.to_ascii_lowercase()) {
                // `WITH c AS (...) UPDATE c`: tinta e CTE-ul, nu un obiect
                return Some(dupa);
            }
            // `UPDATE f SET ... FROM dbo.Factura f`: tinta e tabelul aliasului
            if let Some(tabel) = tabel_alias(j, dupa, unic) {
                parti = tabel;
            }
        }
        self.pune(
            Actiune::Date(cod),
            FelObiect::Tabel,
            &parti,
            linie,
            None,
            conditionat,
            None,
        );
        Some(dupa)
    }

    /// `ALTER SCHEMA s TRANSFER [OBJECT::]nume`: obiectul trece in schema
    /// `s`, deci numele vechi nu mai exista.
    fn transfer(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie: usize,
        conditionat: bool,
    ) -> Option<usize> {
        if !(e_cuvant(j.get(i), "alter") && e_cuvant(j.get(i + 1), "schema")) {
            return None;
        }
        let (schema, mut k) = citeste_nume(j, i + 2)?;
        if !e_cuvant(j.get(k), "transfer") {
            return None;
        }
        k += 1;
        if e_semn(j.get(k + 1), ":") && e_semn(j.get(k + 2), ":") {
            k += 3;
        }
        let (parti, dupa) = citeste_nume(j, k)?;
        let nou = format!(
            "{}.{}",
            schema.last().cloned().unwrap_or_default(),
            parti.last().cloned().unwrap_or_default()
        );
        self.pune(
            Actiune::Redenumire("ALTER SCHEMA TRANSFER"),
            FelObiect::Altul("obiect".into()),
            &parti,
            linie,
            None,
            conditionat,
            Some(nou),
        );
        Some(dupa)
    }

    /// `DISABLE | ENABLE TRIGGER t1[, t2] ON tabel`, `... TRIGGER ALL ON
    /// tabel`. Pe `DATABASE` / `ALL SERVER`: triggere de baza.
    fn activare(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie: usize,
        conditionat: bool,
    ) -> Option<usize> {
        let cod = if e_cuvant(j.get(i), "disable") {
            "DISABLE TRIGGER"
        } else if e_cuvant(j.get(i), "enable") {
            "ENABLE TRIGGER"
        } else {
            return None;
        };
        if !e_cuvant(j.get(i + 1), "trigger") {
            return None;
        }
        let mut k = i + 2;
        let mut triggere = Vec::new();
        let toate = e_cuvant(j.get(k), "all");
        if toate {
            k += 1;
        } else {
            while let Some((parti, dupa)) = citeste_nume(j, k) {
                triggere.push(parti);
                k = dupa;
                if !e_semn(j.get(k), ",") {
                    break;
                }
                k += 1;
            }
        }
        if !e_cuvant(j.get(k), "on") {
            return Some(k.max(i + 1));
        }
        k += 1;
        let pe_baza = e_unul(j.get(k), &["database", "all"]);
        let (tabel, dupa) = if pe_baza {
            (
                Vec::new(),
                k + if e_cuvant(j.get(k), "all") { 2 } else { 1 },
            )
        } else {
            citeste_nume(j, k)?
        };
        if toate && !pe_baza {
            self.pune(
                Actiune::Activare(cod),
                FelObiect::Tabel,
                &tabel,
                linie,
                None,
                conditionat,
                Some("toate triggerele".into()),
            );
        }
        for t in &triggere {
            let fel = if pe_baza {
                FelObiect::TriggerBaza
            } else {
                FelObiect::Trigger
            };
            self.pune(
                Actiune::Activare(cod),
                fel,
                t,
                linie,
                None,
                conditionat,
                None,
            );
        }
        Some(dupa)
    }

    /// Un `INTO` care n-a fost consumat de `INSERT` / `MERGE`: `SELECT ...
    /// INTO dbo.t` creeaza tabelul (si cade daca exista), `OUTPUT ... INTO
    /// dbo.t` scrie date in el. `FETCH ... INTO @x` e variabila.
    fn select_into(
        &mut self,
        j: &[Jeton],
        i: usize,
        linie: usize,
        conditionat: bool,
    ) -> Option<usize> {
        if !e_cuvant(j.get(i), "into") {
            return None;
        }
        let (parti, dupa) = citeste_nume(j, i + 1)?;
        let inapoi = (i.saturating_sub(300)..i)
            .rev()
            .find(|&k| e_unul(j.get(k), &["select", "output"]))?;
        if e_cuvant(j.get(inapoi), "select") {
            self.pune(
                Actiune::Creare,
                FelObiect::Tabel,
                &parti,
                linie,
                None,
                conditionat,
                Some("SELECT INTO".into()),
            );
        } else {
            self.pune(
                Actiune::Date("INSERT"),
                FelObiect::Tabel,
                &parti,
                linie,
                None,
                conditionat,
                None,
            );
        }
        Some(dupa)
    }

    /// `DROP <fel> [IF EXISTS] nume[, nume]`. Intoarce pozitia de dupa.
    /// `DROP` / `ALTER` pe ceva ce analiza nu urmareste (`DATABASE`, `USER`,
    /// `LOGIN`): avertizare, nu tacere (K-CORE-7). Ce tine de un tabel
    /// (`ALTER TABLE t DROP COLUMN`, `ALTER COLUMN`, indecsi) nu.
    fn fel_neurmarit(&mut self, j: &[Jeton], i: usize, linie: usize) {
        const AL_TABELULUI: &[&str] = &[
            "column",
            "constraint",
            "index",
            "statistics",
            "period",
            "system_versioning",
            "fulltext",
        ];
        let Some(fel) = j.get(i + 1).filter(|t| t.fel == FelJeton::Cuvant) else {
            return;
        };
        if AL_TABELULUI
            .iter()
            .any(|c| fel.text.eq_ignore_ascii_case(c))
        {
            return;
        }
        self.rez.avertizari.push((
            linie,
            format!(
                "{} {}: analiza nu urmareste ce atinge; verifica-l de mana",
                j[i].text.to_ascii_uppercase(),
                fel.text.to_ascii_uppercase()
            ),
        ));
    }

    /// Comenzi care nu ating un obiect, dar strica: `xp_cmdshell` (comanda in
    /// shell-ul serverului), `SHUTDOWN`, `KILL`, `RESTORE` (K-CORE-7).
    fn comanda_periculoasa(&mut self, j: &[Jeton], i: usize, linie: usize) {
        let t = &j[i];
        if t.fel != FelJeton::Cuvant {
            return;
        }
        let ce = if t.text.eq_ignore_ascii_case("xp_cmdshell") {
            "xp_cmdshell ruleaza o comanda in shell-ul serverului"
        } else {
            // cuvinte rezervate in T-SQL: in cod nu pot fi altceva
            match t.text.to_ascii_lowercase().as_str() {
                "shutdown" => "SHUTDOWN opreste serverul",
                "kill" => "KILL opreste o sesiune",
                "restore" => "RESTORE suprascrie o baza din backup",
                _ => return,
            }
        };
        self.rez
            .avertizari
            .push((linie, format!("{ce}; verifica-l de mana")));
    }

    fn drop(&mut self, j: &[Jeton], i: usize, linie: usize, conditionat: bool) -> usize {
        let Some(fel) = j
            .get(i + 1)
            .filter(|t| t.fel == FelJeton::Cuvant)
            .and_then(|t| FelObiect::din_cuvant(&t.text))
        else {
            self.fel_neurmarit(j, i, linie);
            return i + 1;
        };
        let mut k = i + 2;
        if e_cuvant(j.get(k), "if") && e_cuvant(j.get(k + 1), "exists") {
            k += 2;
        }
        while let Some((parti, dupa)) = citeste_nume(j, k) {
            let fel_aici = if fel == FelObiect::Trigger
                && e_cuvant(j.get(dupa), "on")
                && e_unul(j.get(dupa + 1), &["database", "all"])
            {
                FelObiect::TriggerBaza
            } else {
                fel.clone()
            };
            self.pune(
                Actiune::Stergere,
                fel_aici,
                &parti,
                linie,
                None,
                conditionat,
                None,
            );
            k = dupa;
            if !e_semn(j.get(k), ",") {
                break;
            }
            k += 1;
        }
        k.max(i + 1)
    }
}

/// Tot ce se poate afla din script: instructiunile, in ordinea din script, si
/// avertizarile. Batch-urile se taie pe liniile `GO`, ca in `sqlcmd`.
pub fn analizeaza(script: &str) -> Script {
    let mut rez = Script::default();
    let mut c = Cititor {
        rez: &mut rez,
        sesiune: Sesiune::default(),
        cte: Default::default(),
        cte_pana: 0,
        dupa_set: None,
    };
    c.text(script, 1, false);
    rez.avertizari.sort();
    rez.avertizari.dedup();
    rez
}

/// Doar instructiunile din [`analizeaza`].
pub fn instructiuni(script: &str) -> Vec<Instructiune> {
    analizeaza(script).instructiuni
}

/// Antetul modulului adus la `CREATE <FEL>`: `ALTER`, `CREATE OR ALTER`,
/// `create proc` dau acelasi text. Se foloseste doar ca doua versiuni ale
/// aceluiasi modul sa nu iasa „modificate" din cauza cuvantului cu care au
/// fost trimise la server; textul afisat si cel deployat raman cele originale.
/// Fara antet de modul, textul ramane neatins.
pub fn antet_create(text: &str) -> String {
    let j = jetoane(text);
    for i in 0..j.len() {
        if let Some((_, fel, dupa_fel)) = antet(&j, i) {
            if !fel.e_modul() {
                continue;
            }
            let (s, f) = (j[i].start, j[dupa_fel - 1].sfarsit);
            return format!("{}CREATE {}{}", &text[..s], fel.cuvant(), &text[f..]);
        }
    }
    text.to_string()
}

#[cfg(test)]
mod teste {
    use super::*;

    fn scurt(text: &str) -> Vec<(Actiune, FelObiect, Option<String>, String, usize)> {
        instructiuni(text)
            .into_iter()
            .map(|i| (i.actiune, i.fel, i.schema, i.nume, i.linie))
            .collect()
    }

    #[test]
    fn if_exists_drop_apoi_create_in_batch_urile_lor() {
        let s = "if exists( select * from sysobjects where id = object_id('uspX')  )\r\n  drop procedure uspX\r\nGO\r\ncreate procedure uspX\r\n @a int\r\nas\r\nbegin\r\n CREATE TABLE #t(a int)\r\n drop table #t\r\nend\r\nGO\r\n";
        let r = instructiuni(s);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].actiune, Actiune::Stergere);
        assert_eq!(r[0].fel, FelObiect::Procedura);
        assert_eq!((r[0].schema.as_deref(), r[0].nume.as_str()), (None, "uspX"));
        assert_eq!(r[0].linie, 2);
        assert_eq!(r[1].actiune, Actiune::Creare);
        assert_eq!(r[1].linie, 4);
        let text = r[1].text.as_deref().unwrap();
        assert!(text.starts_with("create procedure uspX"));
        assert!(text.ends_with("end"));
    }

    #[test]
    fn create_din_comentarii_si_stringuri_nu_conteaza() {
        let s = "-- CREATE PROCEDURE dbo.Fals\n/* ALTER VIEW dbo.Fals2 */\nPRINT 'CREATE TABLE dbo.Fals3'\nGO\nALTER VIEW [dbo].[V1] AS SELECT 1 AS a\nGO\n";
        assert_eq!(
            scurt(s),
            vec![(
                Actiune::Modificare,
                FelObiect::View,
                Some("dbo".into()),
                "V1".into(),
                5
            )]
        );
    }

    #[test]
    fn create_or_alter_si_numele_cu_paranteze_si_ghilimele() {
        let s = "CREATE OR ALTER PROC [sales].[p]]x] AS SELECT 1\ngo\ncreate function \"f\" () returns int as begin return 1 end";
        let r = scurt(s);
        assert_eq!(r[0].0, Actiune::CreareSauModificare);
        assert_eq!(r[0].1, FelObiect::Procedura);
        assert_eq!((r[0].2.as_deref(), r[0].3.as_str()), (Some("sales"), "p]x"));
        assert_eq!(r[1].1, FelObiect::Functie);
        assert_eq!((r[1].2.as_deref(), r[1].3.as_str()), (None, "f"));
    }

    #[test]
    fn drop_cu_if_exists_si_lista_de_nume() {
        let s = "DROP PROCEDURE IF EXISTS dbo.a, b, [x].[c];\nDROP TABLE #tmp\nDROP INDEX ix ON dbo.t\nALTER TABLE dbo.t DROP COLUMN c";
        let r = scurt(s);
        let nume: Vec<_> = r.iter().map(|x| (x.2.clone(), x.3.clone())).collect();
        assert_eq!(
            nume,
            vec![
                (Some("dbo".into()), "a".into()),
                (None, "b".into()),
                (Some("x".into()), "c".into()),
                (Some("dbo".into()), "t".into()),
                (Some("dbo".into()), "t".into()),
            ]
        );
        assert!(r[..3].iter().all(|x| x.0 == Actiune::Stergere));
        // DROP INDEX atinge tabelul, nu e un DROP de obiect
        assert_eq!(
            (r[3].0, r[3].1.clone()),
            (Actiune::Index("DROP INDEX"), FelObiect::Tabel)
        );
        assert_eq!(
            (r[4].0, r[4].1.clone()),
            (Actiune::Modificare, FelObiect::Tabel)
        );
    }

    #[test]
    fn tabelele_temporare_si_variabilele_nu_sunt_obiecte() {
        let s = "CREATE TABLE #a (x int)\nCREATE TABLE dbo.Real (x int)\nCREATE TABLE ##g (x int)";
        let r = scurt(s);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].1.clone(), r[0].3.as_str()),
            (FelObiect::Tabel, "Real")
        );
    }

    #[test]
    fn fara_go_final_si_cu_numele_pe_trei_parti() {
        let s =
            "SET ANSI_NULLS ON\nGO\nCREATE TRIGGER Baza.dbo.tr ON dbo.t AFTER INSERT AS SELECT 1";
        let r = scurt(s);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].1.clone(), r[0].2.as_deref(), r[0].3.as_str(), r[0].4),
            (FelObiect::Trigger, Some("dbo"), "tr", 3)
        );
    }

    #[test]
    fn altele_sinonim_tip_schema() {
        let s = "CREATE SYNONYM dbo.s FOR x.y\nGO\nDROP TYPE dbo.TipT\nGO\nCREATE SCHEMA rap";
        let r = scurt(s);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].1, FelObiect::Altul("synonym".into()));
        assert_eq!(
            (r[1].0, r[1].1.clone()),
            (Actiune::Stergere, FelObiect::Altul("type".into()))
        );
        assert_eq!((r[2].2.clone(), r[2].3.as_str()), (None, "rap"));
    }

    #[test]
    fn scriptul_fara_obiecte_da_lista_goala() {
        assert!(instructiuni("").is_empty());
        assert!(instructiuni("SELECT 1\nGO\nPRINT 'gata'\nSET NOCOUNT ON\n").is_empty());
    }

    #[test]
    fn antetul_se_aduce_la_create() {
        assert_eq!(
            antet_create("/* x */ alter proc dbo.p as select 1"),
            "/* x */ CREATE PROCEDURE dbo.p as select 1"
        );
        assert_eq!(
            antet_create("CREATE OR ALTER VIEW v AS SELECT 1"),
            "CREATE VIEW v AS SELECT 1"
        );
        assert_eq!(
            antet_create("-- ALTER PROC x\nCREATE FUNCTION f() RETURNS INT AS BEGIN RETURN 1 END"),
            "-- ALTER PROC x\nCREATE FUNCTION f() RETURNS INT AS BEGIN RETURN 1 END"
        );
        assert_eq!(antet_create("SELECT 1"), "SELECT 1");
        assert_eq!(
            antet_create("ALTER TABLE t ADD c int"),
            "ALTER TABLE t ADD c int"
        );
    }

    #[test]
    fn actiunea_si_felul_au_cuvintele_lor() {
        assert_eq!(Actiune::CreareSauModificare.cod(), "CREATE OR ALTER");
        assert_eq!(Actiune::Stergere.cod(), "DROP");
        assert_eq!(FelObiect::Procedura.cuvant(), "PROCEDURE");
        assert_eq!(FelObiect::Altul("synonym".into()).cuvant(), "SYNONYM");
        assert!(FelObiect::Trigger.e_modul());
        assert!(!FelObiect::Tabel.e_modul());
    }

    #[test]
    fn sql_dinamic_din_exec_si_sp_executesql() {
        let s = "IF NOT EXISTS (SELECT * FROM sys.objects WHERE object_id = OBJECT_ID(N'[dbo].[p]'))\r\nBEGIN\r\nEXEC dbo.sp_executesql @statement = N'CREATE PROCEDURE [dbo].[p] AS'\r\nEND\r\nGO\r\nALTER PROCEDURE dbo.p AS SELECT 1\r\nGO\r\nEXEC('CREATE VIEW dbo.v AS SELECT ''x'' AS a')\r\nGO\r\nEXEC(@sql)\r\nPRINT 'CREATE TABLE dbo.Fals (a int)'\r\n";
        let r = analizeaza(s);
        let scurt: Vec<_> = r
            .instructiuni
            .iter()
            .map(|i| (i.actiune, i.nume.as_str(), i.linie, i.conditionat))
            .collect();
        assert_eq!(
            scurt,
            vec![
                (Actiune::Creare, "p", 3, true),
                (Actiune::Modificare, "p", 6, false),
                (Actiune::Creare, "v", 8, false),
            ]
        );
        assert_eq!(
            r.instructiuni[2].text.as_deref(),
            Some("CREATE VIEW dbo.v AS SELECT 'x' AS a")
        );
        assert!(r
            .avertizari
            .iter()
            .any(|(l, m)| *l == 10 && m.contains("variabila")));
    }

    #[test]
    fn use_si_setarile_trec_de_la_un_batch_la_altul() {
        let s = "USE [Baza1]\nGO\nSET ANSI_NULLS ON\nGO\nSET QUOTED_IDENTIFIER OFF\nGO\nCREATE PROC dbo.a AS SELECT 1\nGO\nUSE Baza2\nSET ANSI_NULLS, QUOTED_IDENTIFIER ON\nGO\nCREATE PROC dbo.b AS SELECT 1";
        let r = instructiuni(s);
        assert_eq!(
            (
                r[0].baza.as_deref(),
                r[0].ansi_nulls,
                r[0].quoted_identifier
            ),
            (Some("Baza1"), Some(true), Some(false))
        );
        assert_eq!(
            (
                r[1].baza.as_deref(),
                r[1].ansi_nulls,
                r[1].quoted_identifier
            ),
            (Some("Baza2"), Some(true), Some(true))
        );
        // fara SET in script: nu se afirma nimic
        let r = instructiuni("CREATE PROC dbo.c AS SELECT 1");
        assert_eq!(
            (r[0].baza.clone(), r[0].ansi_nulls, r[0].quoted_identifier),
            (None, None, None)
        );
    }

    #[test]
    fn modificarile_de_date_si_formele_care_doar_seamana() {
        let s = "IF NOT EXISTS (SELECT 1 FROM Property WHERE PropertyCode = 'X')\n INSERT INTO Property (a) VALUES (1)\nUPDATE dbo.Property SET a = 2\nDELETE p FROM dbo.Param p JOIN x ON 1 = 1\nDELETE TOP (5) FROM dbo.Jurnal\nMERGE INTO dbo.Curs AS t USING s ON 1 = 1 WHEN MATCHED THEN UPDATE SET a = 1;\nTRUNCATE TABLE dbo.Temp\nUPDATE STATISTICS dbo.Factura\nINSERT INTO #t SELECT 1\nALTER TABLE dbo.F ADD CONSTRAINT fk FOREIGN KEY (a) REFERENCES dbo.C (a) ON DELETE CASCADE ON UPDATE NO ACTION";
        let r = instructiuni(s);
        let scurt: Vec<_> = r
            .iter()
            .map(|i| (i.actiune.cod(), i.nume.as_str(), i.conditionat))
            .collect();
        assert_eq!(
            scurt,
            vec![
                // doar corpul `IF`-ului e conditionat (K-CORE-17)
                ("INSERT", "Property", true),
                ("UPDATE", "Property", false),
                ("DELETE", "Param", false),
                ("DELETE", "Jurnal", false),
                ("MERGE", "Curs", false),
                ("TRUNCATE", "Temp", false),
                ("ALTER", "F", false),
            ]
        );
    }

    /// K-CORE-17: conditionat e doar corpul `IF`-ului (instructiunea de dupa
    /// conditie, blocul `BEGIN ... END`, ramura `ELSE`), nu tot restul
    /// batch-ului.
    #[test]
    fn doar_corpul_if_ului_e_conditionat() {
        let cond = |s: &str| -> Vec<(String, bool)> {
            instructiuni(s)
                .iter()
                .map(|i| (i.nume.clone(), i.conditionat))
                .collect()
        };
        let v = |x: &[(&str, bool)]| -> Vec<(String, bool)> {
            x.iter().map(|(n, c)| (n.to_string(), *c)).collect()
        };
        assert_eq!(
            cond("IF 1=1 PRINT 1\nDELETE FROM dbo.Clienti"),
            v(&[("Clienti", false)])
        );
        assert_eq!(
            cond("IF OBJECT_ID('dbo.A') IS NOT NULL\n    DROP TABLE dbo.A\nCREATE TABLE dbo.A (x int)"),
            v(&[("A", true), ("A", false)])
        );
        // blocul `BEGIN ... END`, cu `CASE ... END` si `BEGIN TRAN` in el
        assert_eq!(
            cond("IF NOT EXISTS (SELECT 1 FROM t)\nBEGIN\n  BEGIN TRAN\n  UPDATE dbo.A SET x = CASE WHEN y = 1 THEN 2 END\n  DELETE FROM dbo.B\n  COMMIT\nEND\nTRUNCATE TABLE dbo.C"),
            v(&[("A", true), ("B", true), ("C", false)])
        );
        // ramura `ELSE` e si ea conditionata; ce vine dupa, nu
        assert_eq!(
            cond("IF @a = 1\n  DELETE FROM dbo.A\nELSE\n  DELETE FROM dbo.B\nDELETE FROM dbo.C"),
            v(&[("A", true), ("B", true), ("C", false)])
        );
        // `IF` in `IF`, `WHILE`, `BEGIN TRY ... END TRY BEGIN CATCH ... END CATCH`
        assert_eq!(
            cond("WHILE @i < 3\nBEGIN\n  IF @i = 1 DELETE FROM dbo.A\n  SET @i += 1\nEND\nIF @x = 1\n  IF @y = 2\n    DELETE FROM dbo.B\n  ELSE\n    DELETE FROM dbo.C\nDELETE FROM dbo.D\nIF @z = 1\nBEGIN TRY\n  DELETE FROM dbo.E\nEND TRY\nBEGIN CATCH\n  DELETE FROM dbo.F\nEND CATCH\nDELETE FROM dbo.G"),
            v(&[
                ("A", true),
                ("B", true),
                ("C", true),
                ("D", false),
                ("E", true),
                ("F", true),
                ("G", false)
            ])
        );
        // `UPDATE ... SET` si `INSERT ... SELECT` pe randuri separate raman o
        // instructiune; `IF UPDATE(col)` dintr-un trigger e conditie
        assert_eq!(
            cond("IF @a = 1\n  UPDATE dbo.A\n  SET x = 1\n  WHERE y = 2\nIF UPDATE(x)\n  INSERT INTO dbo.B (a)\n  SELECT a FROM t\nDELETE FROM dbo.C"),
            v(&[("A", true), ("B", true), ("C", false)])
        );
    }

    /// K-CORE-2 (auditul Kamikaze): baza si serverul din nume nu se pierd.
    #[test]
    fn baza_si_serverul_din_nume_bat_use_ul() {
        let r = instructiuni(
            "USE B\nGO\nDROP TABLE AltaBaza.dbo.Clienti\nDELETE FROM Srv.AltaBaza.dbo.Facturi\nDELETE FROM X..T\nDELETE FROM dbo.Local",
        );
        let baze: Vec<_> = r
            .iter()
            .map(|i| (i.nume.as_str(), i.baza.as_deref()))
            .collect();
        assert_eq!(
            baze,
            vec![
                ("Clienti", Some("AltaBaza")),
                ("Facturi", Some("Srv.AltaBaza")),
                ("T", Some("X")),
                ("Local", Some("B")),
            ]
        );
    }

    /// K-CORE-3 (auditul Kamikaze): `linii_go` vede un `GO` despartit cu CR
    /// singur (sau NEL, U+2028), dar batch-ul se taia pe linia fizica `\n`,
    /// deci tot ce era pe ea, inainte si dupa `GO`, nu mai era analizat.
    #[test]
    fn go_despartit_cu_cr_singur_taie_doar_bucata_lui() {
        for s in [
            "SELECT 1\rGO\rDROP TABLE dbo.Clienti",
            "SELECT 1\u{2028}GO\u{2028}DROP TABLE dbo.Clienti",
            "SELECT 1\r\nGO\r\nDROP TABLE dbo.Clienti",
        ] {
            assert_eq!(
                scurt(s),
                vec![(
                    Actiune::Stergere,
                    FelObiect::Tabel,
                    Some("dbo".into()),
                    "Clienti".into(),
                    1 + s.matches('\n').count()
                )],
                "{s:?}"
            );
        }
        // doua module pe aceeasi linie fizica, despartite cu CR: fiecare in batch-ul lui
        let r =
            instructiuni("CREATE PROC dbo.a AS SELECT 1\rGO\rCREATE PROC dbo.b AS SELECT 2\rGO");
        let nume: Vec<_> = r
            .iter()
            .map(|i| (i.nume.as_str(), i.text.as_deref()))
            .collect();
        assert_eq!(
            nume,
            vec![
                ("a", Some("CREATE PROC dbo.a AS SELECT 1")),
                ("b", Some("CREATE PROC dbo.b AS SELECT 2"))
            ]
        );
    }

    /// K-CORE-1 (auditul Kamikaze): garda pentru `ON DELETE CASCADE` se uita
    /// doar la jetonul dinainte, deci `ON`-ul de la capatul unui `SET ... ON`
    /// scris fara `;` ascundea instructiunea urmatoare.
    #[test]
    fn instructiunea_de_dupa_set_on_fara_punct_si_virgula_se_vede() {
        for (s, cod, nume) in [
            (
                "SET NOCOUNT ON\nDELETE FROM dbo.Clienti",
                "DELETE",
                "Clienti",
            ),
            (
                "SET IDENTITY_INSERT dbo.T ON\nINSERT INTO dbo.T (id) VALUES (1)",
                "INSERT",
                "T",
            ),
            (
                "SET XACT_ABORT ON\nTRUNCATE TABLE dbo.Facturi",
                "TRUNCATE",
                "Facturi",
            ),
            (
                "SET NOCOUNT ON\nMERGE dbo.A AS t USING s ON 1 = 1 WHEN MATCHED THEN DELETE;",
                "MERGE",
                "A",
            ),
            (
                "SET NOCOUNT ON\nUPDATE x SET a = 1 FROM dbo.A x",
                "UPDATE",
                "A",
            ),
            (
                "SET ANSI_NULLS, QUOTED_IDENTIFIER OFF\nDELETE dbo.B",
                "DELETE",
                "B",
            ),
        ] {
            let r = instructiuni(s);
            let scurt: Vec<_> = r
                .iter()
                .map(|i| (i.actiune.cod(), i.nume.as_str()))
                .collect();
            assert_eq!(scurt, vec![(cod, nume)], "{s:?}");
        }
    }

    #[test]
    fn redenumiri_indecsi_si_drepturi() {
        let s = "EXEC sp_rename 'dbo.pVechi', 'pNou'\nGO\nEXEC sp_rename N'dbo.Factura.Total', N'TotalLei', 'COLUMN'\nGO\nCREATE UNIQUE NONCLUSTERED INDEX IX_a ON dbo.Factura (Id)\nDROP INDEX dbo.Client.IX_b\nALTER INDEX ALL ON dbo.Client REBUILD\nGRANT EXECUTE ON OBJECT::dbo.pNou TO Rol\nDENY SELECT ON dbo.vClient TO Rol\nGRANT EXECUTE ON SCHEMA::rap TO Rol\nGRANT VIEW SERVER STATE TO Rol";
        let r = instructiuni(s);
        let scurt: Vec<_> = r
            .iter()
            .map(|i| (i.actiune.cod(), i.nume.as_str(), i.detaliu.as_deref()))
            .collect();
        assert_eq!(
            scurt,
            vec![
                ("sp_rename", "pVechi", Some("pNou")),
                ("sp_rename", "Factura", Some("coloana Total -> TotalLei")),
                ("CREATE INDEX", "Factura", Some("IX_a")),
                ("DROP INDEX", "Client", Some("IX_b")),
                ("ALTER INDEX", "Client", Some("ALL")),
                ("GRANT", "pNou", None),
                ("DENY", "vClient", None),
            ]
        );
        assert!(r.iter().all(|i| !i.actiune.e_definitie()));
    }

    #[test]
    fn trigger_de_baza_n_are_schema_si_nu_e_modul() {
        let r = instructiuni(
            "CREATE TRIGGER trgDdl ON DATABASE FOR CREATE_PROCEDURE AS PRINT 1\nGO\nDROP TRIGGER trgDdl ON DATABASE",
        );
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].fel, FelObiect::TriggerBaza);
        assert!(r[0].text.is_none() && !r[0].fel.e_modul() && !r[0].fel.are_schema());
        assert_eq!(
            (r[1].actiune, r[1].fel.clone()),
            (Actiune::Stergere, FelObiect::TriggerBaza)
        );
        assert!(FelObiect::Procedura.are_schema());
        assert!(!FelObiect::Altul("schema".into()).are_schema());
    }

    #[test]
    fn comenzile_sqlcmd_sunt_avertizari() {
        let r = analizeaza(
            ":setvar Baza B\nUSE [$(Baza)]\nGO\n:r .\\alt.sql\nCREATE PROC dbo.p AS SELECT 1",
        );
        assert_eq!(r.instructiuni.len(), 1);
        assert_eq!(r.instructiuni[0].baza, None);
        let linii: Vec<usize> = r.avertizari.iter().map(|(l, _)| *l).collect();
        assert_eq!(linii, vec![2, 4]);
        assert!(r.avertizari[1].1.contains("alt.sql"));
    }

    /// K-CORE-19: un `GO` dintr-un comentariu bloc nu taie batch-ul aici,
    /// dar SSMS / `sqlcmd` pot sa-l taie (neverificat): se spune, cu linia.
    #[test]
    fn go_din_comentariu_bloc_e_avertizare() {
        let r = analizeaza("/*\nGO\nDROP TABLE dbo.A\nGO\n*/\nSELECT 1");
        assert!(r.instructiuni.is_empty());
        let linii: Vec<usize> = r.avertizari.iter().map(|(l, _)| *l).collect();
        assert_eq!(linii, vec![2, 4]);
        assert!(r.avertizari[0].1.contains("comentariu"));
        assert!(analizeaza("SELECT 1\nGO\nSELECT 2").avertizari.is_empty());
    }

    #[test]
    fn transfer_triggere_select_into_cte_si_alias() {
        let s = "ALTER SCHEMA rap TRANSFER dbo.p\nGO\nDISABLE TRIGGER dbo.tr ON dbo.Factura\nENABLE TRIGGER ALL ON dbo.Client\nGO\nSELECT * INTO dbo.Copie FROM dbo.Factura\nGO\nWITH c AS (SELECT 1 a) UPDATE c SET a = 2\nGO\nUPDATE f SET Total = 0 FROM dbo.Factura f";
        let r = instructiuni(s);
        let scurt: Vec<_> = r
            .iter()
            .map(|i| (i.actiune.cod(), i.nume.as_str(), i.detaliu.as_deref()))
            .collect();
        assert_eq!(
            scurt,
            vec![
                ("ALTER SCHEMA TRANSFER", "p", Some("rap.p")),
                ("DISABLE TRIGGER", "tr", None),
                ("ENABLE TRIGGER", "Client", Some("toate triggerele")),
                ("CREATE", "Copie", Some("SELECT INTO")),
                // CTE-ul `c` nu e obiect; aliasul `f` e `dbo.Factura`
                ("UPDATE", "Factura", None),
            ]
        );
        assert!(r
            .iter()
            .all(|i| !i.actiune.e_definitie() || i.detaliu.is_some()));
    }

    /// K-CORE-5: un CTE traieste doar in instructiunea lui. Numele lui
    /// ramanea pana la `GO`, deci un `DELETE` ulterior pe tabelul real cu
    /// acelasi nume era sarit.
    #[test]
    fn cte_ul_nu_ascunde_tabelul_dupa_instructiunea_lui() {
        let nume = |s: &str| -> Vec<(&'static str, String)> {
            instructiuni(s)
                .iter()
                .map(|i| (i.actiune.cod(), i.nume.clone()))
                .collect()
        };
        // cu `;`
        assert_eq!(
            nume("WITH Clienti AS (SELECT 1 AS x)\nSELECT * FROM Clienti;\nDELETE FROM Clienti;"),
            [("DELETE", "Clienti".to_string())]
        );
        // fara `;`: instructiunea CTE-ului se termina la urmatoarea
        assert_eq!(
            nume("WITH c AS (SELECT 1 AS x)\nSELECT * FROM c\nDELETE FROM c"),
            [("DELETE", "c".to_string())]
        );
        // in instructiunea lui, CTE-ul ramane CTE (si cu mai multe)
        assert!(
            nume("WITH a AS (SELECT 1 x), c AS (SELECT * FROM a)\nUPDATE c SET x = 2").is_empty()
        );
        assert!(nume("WITH c AS (SELECT 1 x)\nDELETE FROM c WHERE x IN (SELECT 1)").is_empty());
        // MERGE: ramurile lui sunt tot instructiunea CTE-ului
        assert!(nume(
            "WITH c AS (SELECT 1 x)\nMERGE c USING (SELECT 1 y) s ON 1 = 1\nWHEN MATCHED THEN DELETE\nWHEN NOT MATCHED THEN INSERT (x) VALUES (1);"
        )
        .iter()
        .all(|(_, n)| n != "c"));
    }

    /// K-CORE-6: o linie care incepe cu `:` in interiorul unui sir nu e o
    /// comanda sqlcmd. Golita, isi pierdea apostroful de inchidere, iar sirul
    /// inghitea restul scriptului, cu tot cu `DROP TABLE`.
    #[test]
    fn linia_cu_doua_puncte_dintr_un_sir_nu_se_goleste() {
        let r = instructiuni("PRINT 'x\n:a' DROP TABLE dbo.Clienti");
        assert_eq!(
            r.iter()
                .map(|i| (i.actiune.cod(), i.nume.as_str()))
                .collect::<Vec<_>>(),
            [("DROP", "Clienti")]
        );
        // la fel intr-un comentariu bloc
        let r = instructiuni("/* x\n:a */ DROP TABLE dbo.Clienti");
        assert_eq!(r.len(), 1);
        // o comanda in cod ramane golita
        let r = analizeaza(":r .\\a.sql\nCREATE PROC dbo.p AS SELECT 1");
        assert_eq!(r.instructiuni.len(), 1);
    }

    /// K-CORE-7: comenzile distructive care nu ating un obiect urmarit
    /// (baza, utilizatori, `xp_cmdshell`, `SHUTDOWN`) treceau fara urma:
    /// previzualizarea spunea „nimic deosebit".
    #[test]
    fn comenzile_distructive_din_afara_obiectelor_dau_avertizare() {
        let r = analizeaza(
            "DROP DATABASE Productie\nALTER DATABASE B SET SINGLE_USER\nDROP USER u\nDROP LOGIN l\nEXEC xp_cmdshell 'del c:\\*'\nGO\nSHUTDOWN\nKILL 52\nRESTORE DATABASE B FROM DISK = 'x'\nEXEC master..xp_cmdshell 'dir'",
        );
        let linii: Vec<usize> = r.avertizari.iter().map(|(l, _)| *l).collect();
        assert_eq!(linii, [1, 2, 3, 4, 5, 7, 8, 9, 10], "{:?}", r.avertizari);
        assert!(
            r.avertizari[0].1.contains("DROP DATABASE"),
            "{:?}",
            r.avertizari
        );
        assert!(
            r.avertizari[4].1.contains("xp_cmdshell"),
            "{:?}",
            r.avertizari
        );
        // ce tine de un tabel nu e avertizare
        let r = analizeaza(
            "ALTER TABLE dbo.t DROP CONSTRAINT c\nALTER TABLE dbo.t ALTER COLUMN x INT\nALTER TABLE dbo.t DROP COLUMN y\nDROP INDEX ix ON dbo.t\nDROP STATISTICS dbo.t.s",
        );
        assert!(r.avertizari.is_empty(), "{:?}", r.avertizari);
    }

    /// K-CORE-4: formele uzuale de SQL dinamic trec prin analiza, nu pe
    /// langa ea: `sp_executesql` fara `EXEC` la inceput de batch, `EXEC @r =`,
    /// parametrul `@stmt` (cel real; `@statement` nu exista) si sirul in
    /// ghilimele cu `QUOTED_IDENTIFIER OFF`.
    #[test]
    fn formele_uzuale_de_sql_dinamic_se_citesc() {
        for s in [
            "GO\nsp_executesql N'DROP TABLE dbo.Clienti'",
            "sp_executesql N'DROP TABLE dbo.Clienti'",
            "EXEC @r = sp_executesql N'DROP TABLE dbo.Clienti'",
            "EXEC sp_executesql @stmt = N'DROP TABLE dbo.Clienti'",
            "EXECUTE dbo.sp_executesql @statement = N'DROP TABLE dbo.Clienti'",
            "SET QUOTED_IDENTIFIER OFF\nGO\nEXEC(\"DROP TABLE dbo.Clienti\")",
            "SET QUOTED_IDENTIFIER OFF\nGO\nEXEC sp_executesql \"DROP TABLE dbo.Clienti\"",
        ] {
            let r = analizeaza(s);
            assert_eq!(
                r.instructiuni
                    .iter()
                    .map(|i| (i.actiune.cod(), i.nume.as_str()))
                    .collect::<Vec<_>>(),
                [("DROP", "Clienti")],
                "{s:?}: {:?}",
                r.avertizari
            );
            assert!(
                !r.avertizari.iter().any(|(_, w)| w.contains("variabila")),
                "{s:?}: {:?}",
                r.avertizari
            );
        }
        // QUOTED_IDENTIFIER necunoscut (`sqlcmd` il are implicit OFF): se
        // citeste, cu avertizare; ON: e un nume, nu SQL, dar nici tacere
        let r = analizeaza("EXEC(\"DROP TABLE dbo.Clienti\")");
        assert_eq!(r.instructiuni.len(), 1);
        assert!(!r.avertizari.is_empty(), "{:?}", r.avertizari);
        let r = analizeaza("SET QUOTED_IDENTIFIER ON\nGO\nEXEC(\"DROP TABLE dbo.Clienti\")");
        assert!(r.instructiuni.is_empty());
        assert!(!r.avertizari.is_empty(), "{:?}", r.avertizari);
        // ce nu se intelege nu trece tacut
        let r = analizeaza("EXEC sp_executesql @sql_sus");
        assert!(!r.avertizari.is_empty());
        let r = analizeaza("EXEC (CONCAT('DROP ', 'TABLE x'))");
        assert!(!r.avertizari.is_empty(), "{:?}", r.avertizari);
    }

    #[test]
    fn create_proc_dupa_alta_instructiune_e_avertizare() {
        let r = analizeaza("DROP PROC IF EXISTS dbo.p\nCREATE PROC dbo.p AS SELECT 1");
        assert_eq!(r.avertizari.len(), 1);
        assert_eq!(r.avertizari[0].0, 2);
        assert!(r.avertizari[0].1.contains("nu e prima instructiune"));
        // comenzile sqlcmd nu sunt instructiuni: nu se pun in fata
        let r = analizeaza(":r .\\a.sql\nCREATE PROC dbo.p AS SELECT 1");
        assert!(!r.avertizari.iter().any(|(_, w)| w.contains("prima")));
    }

    #[test]
    fn linie_care_incepe_cu_litera_pe_mai_multi_octeti_nu_crapa() {
        for s in [
            "\u{feff}:r x",
            "\u{1F600}x\nGO",
            ":\u{0103}",
            "\u{0103}$(",
            "\u{feff}CREATE PROC p AS SELECT 1",
        ] {
            let _ = analizeaza(s);
        }
    }

    #[test]
    fn alter_table_spune_ce_face() {
        let s = "ALTER TABLE dbo.F ADD Moneda char(3) NULL, Curs decimal(18,4) NOT NULL DEFAULT (1), CONSTRAINT CK CHECK (Curs > 0)\nUPDATE dbo.F SET Curs = 1\nALTER TABLE dbo.F WITH CHECK ADD CONSTRAINT FK_F FOREIGN KEY (Id) REFERENCES dbo.P (Id)\nALTER TABLE dbo.F DROP COLUMN IF EXISTS a, b\nALTER TABLE dbo.F DROP CONSTRAINT DF_x, COLUMN c\nALTER TABLE dbo.F ALTER COLUMN Total decimal(19,2)\nALTER TABLE dbo.F SET (LOCK_ESCALATION = AUTO);\nALTER TABLE dbo.F ADD PRIMARY KEY (Id)";
        let r: Vec<_> = instructiuni(s)
            .into_iter()
            .filter(|i| i.actiune == Actiune::Modificare)
            .map(|i| i.detaliu)
            .collect();
        assert_eq!(
            r,
            vec![
                Some("ADD COLUMN Moneda, Curs".to_string()),
                Some("ADD CONSTRAINT FK_F".to_string()),
                Some("DROP COLUMN a, b".to_string()),
                Some("DROP CONSTRAINT DF_x; DROP COLUMN c".to_string()),
                Some("ALTER COLUMN Total".to_string()),
                Some("SET".to_string()),
                None,
            ]
        );
    }
}
