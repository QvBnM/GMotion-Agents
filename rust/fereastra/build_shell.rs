// Generatorul shell-ului: o singura fereastra (`Aplicatie`) care contine toate
// ecranele, si cate un tip Rust per ecran (`FereastraLista`, ...) cu aceleasi
// metode ca inainte, ca restul codului sa nu stie ca ecranele nu mai sunt
// ferestre separate.
//
// Se strica astfel: o proprietate noua pe radacina unui ecran nu ajunge in
// Rust (declaratie pe care parserul nu o recunoaste), sau un tip Slint nou nu
// are corespondent Rust aici (build-ul cade cu numele tipului).
//
// Fisierul e inclus si de `build.rs`, si de testele din `lib.rs`.

/// Un ecran: numele componentei Slint, prefixul din shell, numarul lui.
pub struct EcranShell {
    pub componenta: &'static str,
    pub prefix: &'static str,
    pub fisier: &'static str,
    pub numar: i32,
    /// are `forward-focus` (un `FocusScope` pentru taste)
    pub cu_taste: bool,
}

/// Pana la ecranul asta (inclusiv) se arata bara laterala. Singurul ecran
/// care o ascunde e intrarea, ultimul: acolo marca e in mijloc si nu exista
/// inca nicio zona deschisa. „In curand" e si el o zona, deci pastreaza bara
/// (2026-12-05: altfel, deschizand o directie viitoare, nu mai aveai cum sa
/// te intorci decat cu Esc).
pub const ULTIMUL_ECRAN_DE_LUCRU: i32 = 6;

pub const ECRANE: [EcranShell; 8] = [
    EcranShell {
        componenta: "FereastraConectare",
        prefix: "conectare",
        fisier: "conectare.slint",
        numar: 0,
        cu_taste: true,
    },
    EcranShell {
        componenta: "FereastraLista",
        prefix: "lista",
        fisier: "lista.slint",
        numar: 1,
        cu_taste: true,
    },
    EcranShell {
        componenta: "EditorDiferente",
        prefix: "editor",
        fisier: "editor.slint",
        numar: 2,
        cu_taste: true,
    },
    EcranShell {
        componenta: "FereastraDeploy",
        prefix: "deploy",
        fisier: "deploy.slint",
        numar: 3,
        cu_taste: false,
    },
    EcranShell {
        componenta: "FereastraCurand",
        prefix: "curand",
        fisier: "curand.slint",
        numar: 4,
        cu_taste: true,
    },
    // Compararea offline e un ecran de lucru, deci **inaintea** intrarii:
    // bara laterala se arata pe ecranele pana la `ULTIMUL_ECRAN_DE_LUCRU`.
    EcranShell {
        componenta: "FereastraOffline",
        prefix: "offline",
        fisier: "offline.slint",
        numar: 5,
        cu_taste: true,
    },
    // Zona de sesiuni (2026-12-07): sub-categorie a conexiunilor, cu ecranul
    // ei. E ecran de lucru, deci inaintea intrarii.
    EcranShell {
        componenta: "FereastraSesiuni",
        prefix: "sesiuni",
        fisier: "sesiuni.slint",
        numar: 6,
        cu_taste: true,
    },
    EcranShell {
        componenta: "FereastraIntrare",
        prefix: "intrare",
        fisier: "intrare.slint",
        numar: 7,
        cu_taste: true,
    },
];

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Declaratie {
    /// `in`, `out` sau `in-out`, tipul Slint, numele
    Proprietate(String, String, String),
    /// numele, tipurile argumentelor, tipul intors (sau gol)
    Apel(String, Vec<String>, String),
    /// `public function`: numele, argumentele (nume, tip), tipul intors
    Functie(String, Vec<(String, String)>, String),
}

/// Declaratiile publice de pe radacina componentei `componenta` din `sursa`:
/// liniile cu exact 4 spatii intre `export component X inherits ... {` si
/// acolada care o inchide (coloana 0). Se recunosc doar `in property`,
/// `out property`, `in-out property`, `callback` si `public function`; o
/// declaratie pe alt format nu ajunge in Rust, iar compilarea cade abia la
/// apel, cu „no method named ...".
pub fn declaratii(sursa: &str, componenta: &str) -> Vec<Declaratie> {
    let antet = format!("export component {componenta} inherits ");
    let mut in_radacina = false;
    let mut v = Vec::new();
    for linie in sursa.lines() {
        if !in_radacina {
            in_radacina = linie.starts_with(&antet);
            continue;
        }
        if linie.starts_with('}') {
            break;
        }
        let Some(rest) = linie.strip_prefix("    ") else {
            continue;
        };
        if rest.starts_with(' ') {
            continue;
        }
        if let Some(d) = proprietate(rest) {
            v.push(d);
        } else if let Some(d) = functie(rest) {
            v.push(d);
        } else if let Some(d) = apel(rest) {
            v.push(d);
        }
    }
    v
}

fn proprietate(rest: &str) -> Option<Declaratie> {
    let (acces, dupa) = ["in-out", "in", "out"].iter().find_map(|a| {
        rest.strip_prefix(&format!("{a} property <"))
            .map(|d| (*a, d))
    })?;
    let (tip, dupa) = dupa.split_once("> ")?;
    let nume: String = dupa
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    (!nume.is_empty()).then(|| Declaratie::Proprietate(acces.into(), tip.trim().into(), nume))
}

fn functie(rest: &str) -> Option<Declaratie> {
    let rest = fara_comentarii(rest);
    let dupa = rest
        .strip_prefix("public function ")
        .or_else(|| rest.strip_prefix("public pure function "))
        .or_else(|| rest.strip_prefix("pure public function "))?;
    let (nume, dupa) = dupa.split_once('(')?;
    let (argumente, dupa) = dupa.split_once(')')?;
    let argumente = argumente
        .split(',')
        .filter(|a| !a.trim().is_empty())
        .filter_map(|a| {
            let (n, t) = a.split_once(':')?;
            Some((n.trim().to_string(), t.trim().to_string()))
        })
        .collect();
    let intors = dupa
        .trim()
        .strip_prefix("->")
        .map(|r| r.trim().trim_end_matches('{').trim().to_string())
        .unwrap_or_default();
    Some(Declaratie::Functie(
        nume.trim().to_string(),
        argumente,
        intors,
    ))
}

/// Linia fara comentarii (`/* ... */` si `// ...`).
fn fara_comentarii(l: &str) -> String {
    let mut s = String::new();
    let mut rest = l;
    while let Some(i) = rest.find("/*") {
        s.push_str(&rest[..i]);
        rest = rest[i..].split_once("*/").map_or("", |(_, d)| d);
    }
    s.push_str(rest);
    match s.find("//") {
        Some(i) => s[..i].to_string(),
        None => s,
    }
}

fn apel(rest: &str) -> Option<Declaratie> {
    let rest = fara_comentarii(rest);
    let rest = rest.strip_prefix("pure ").unwrap_or(&rest);
    let dupa = rest.strip_prefix("callback ")?;
    let nume: String = dupa
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if nume.is_empty() {
        return None;
    }
    let dupa = &dupa[nume.len()..];
    let (argumente, intors) = match dupa.strip_prefix('(') {
        Some(d) => {
            let (a, r) = d.split_once(')')?;
            (a.to_string(), r.to_string())
        }
        None => (String::new(), dupa.to_string()),
    };
    let argumente: Vec<String> = argumente
        .split(',')
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        // `nume: tip` sau doar `tip`
        .map(|a| a.rsplit(':').next().unwrap_or(a).trim().to_string())
        .collect();
    let intors = intors
        .trim()
        .strip_prefix("->")
        .map(|r| r.trim().trim_end_matches(';').trim().to_string())
        .unwrap_or_default();
    Some(Declaratie::Apel(nume, argumente, intors))
}

/// Tipul Rust pentru un tip Slint de pe radacina unui ecran.
pub fn tip_rust(tip: &str) -> String {
    let tip = tip.trim();
    if let Some(interior) = tip.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
        return format!("slint::ModelRc<{}>", tip_rust(interior));
    }
    match tip {
        "string" => "slint::SharedString".into(),
        "bool" => "bool".into(),
        "int" => "i32".into(),
        "float" | "length" | "percent" | "physical-length" | "angle" | "relative-font-size" => {
            "f32".into()
        }
        "duration" => "i64".into(),
        "color" => "slint::Color".into(),
        "brush" => "slint::Brush".into(),
        "image" => "slint::Image".into(),
        alt => alt.into(),
    }
}

pub fn sarpe(n: &str) -> String {
    n.replace('-', "_")
}

/// Sursa `.slint` a shell-ului. `ui` e calea absoluta a directorului `ui/`.
/// `structuri`: (numele tipului, fisierul `.slint` care il exporta).
pub fn shell_slint(
    ui: &str,
    exporturi: &[String],
    structuri: &[(String, String)],
    decl: &[Vec<Declaratie>],
) -> String {
    let mut s = String::new();
    s.push_str("// GENERAT de build.rs (build_shell.rs). Nu se editeaza de mana.\n");
    // tipurile struct folosite pe radacina ecranelor, din fisierul lor
    let mut folosite: Vec<&(String, String)> = structuri
        .iter()
        .filter(|(n, _)| {
            !exporturi.contains(n)
                && decl.iter().flatten().any(|d| match d {
                    Declaratie::Proprietate(_, t, _) => {
                        t.trim_matches(|c| c == '[' || c == ']') == n
                    }
                    Declaratie::Apel(_, a, r) => a.iter().any(|t| t == n) || r == n,
                    Declaratie::Functie(_, a, r) => a.iter().any(|(_, t)| t == n) || r == n,
                })
        })
        .collect();
    folosite.sort();
    for (n, f) in folosite {
        s.push_str(&format!("import {{ {n} }} from \"{ui}/{f}\";\n"));
        s.push_str(&format!("export {{ {n} }}\n"));
    }
    let ecrane: Vec<&str> = ECRANE.iter().map(|e| e.componenta).collect();
    let mut importate: Vec<&str> = ecrane.clone();
    importate.extend(exporturi.iter().map(|e| e.as_str()));
    if !importate.contains(&"Tema") {
        importate.push("Tema");
    }
    s.push_str(&format!(
        "import {{ Sfat, SfatAfisat, Cadre, MonitorCadre, BaraLaterala, ZonaUi, Actualizare, Jurnal, PanouJurnal, BaraTitlu, PanouActualizare, Dialoguri, DialoguriShell }} from \"{ui}/comune.slint\";\n"
    ));
    // si in Rust: testele il citesc
    s.push_str("export { Sfat, Cadre, ZonaUi, Actualizare, Jurnal, Dialoguri }\n");
    s.push_str(&format!(
        "import {{ {} }} from \"{ui}/fereastra.slint\";\n",
        importate.join(", ")
    ));
    if !exporturi.is_empty() {
        s.push_str(&format!("export {{ {} }}\n", exporturi.join(", ")));
    }
    s.push_str("export component Aplicatie inherits Window {\n");
    s.push_str("    title: root.ecran == 1 ? lista.titlu : root.ecran == 2 ? editor.titlu : root.ecran == 3 ? deploy.titlu : conectare.titlu;\n");
    s.push_str("    preferred-width: 1440px;\n    preferred-height: 900px;\n");
    s.push_str("    min-width: 900px;\n    min-height: 560px;\n");
    s.push_str("    background: Tema.fundal;\n");
    s.push_str("    default-font-family: Tema.font-ui;\n    default-font-size: 13px;\n");
    s.push_str("    // ecranul vizibil: 0 conectare, 1 lista, 2 editor, 3 deploy\n");
    // Fereastra n-are rama de sistem: bara de titlu e a noastra (etapa 41).
    // `bara-titlu` ramane ca sa se poata stinge in capturi si in teste.
    s.push_str("    no-frame: true;\n");
    // Redimensionarea o face sistemul, ca la o fereastra cu rama: Slint
    // porneste bucla lui (`drag_resize_window`) cand se apasa la mai putin
    // de atat de margine. Pana pe 2026-12-14 marginile erau ale noastre si
    // fiecare miscare de mouse muta si redimensiona fereastra din Rust: pe
    // Windows, ~500 ms pe pas (Mihai, de doua ori). Rust citeste latimea de
    // aici, ca sa stie ca o apasare a pornit tragerea sistemului.
    s.push_str("    out property <length> margine-redimensionare: 5px;\n");
    s.push_str("    resize-border-width: root.bara-titlu ? root.margine-redimensionare : 0px;\n");
    // Implicit **stinsa**: harness-urile de test si capturile masoara ecranele
    // fara chenarul ferestrei, iar binarul o aprinde (`set_bara_titlu(true)`).
    // Deci o cota masurata pe o captura e fara ea: in aplicatie totul coboara
    // cu `titlu-h` (30 px). Nimic din bara nu se poate proba pe Linux fara
    // manager de ferestre.
    s.push_str("    in property <bool> bara-titlu;\n");
    s.push_str("    out property <length> titlu-h: root.bara-titlu ? 30px : 0px;\n");
    // butoanele din dreapta barii de titlu; restul barii muta fereastra,
    // prin sistem: filtrul winit din `app` prinde apasarea in afara
    // butoanelor (`titlu-h`, `titlu-butoane`) si o da lui `drag_window`;
    // la fel dublu-clicul. Butoanele urca in Rust prin cele trei callback-uri.
    s.push_str("    out property <length> titlu-butoane: 3 * 44px;\n");
    s.push_str("    callback micsoreaza();\n");
    s.push_str("    callback comuta-marirea();\n");
    s.push_str("    callback inchide-fereastra();\n");
    // 0 conectare, 1 lista, 2 editor, 3 deploy, 4 „in curand", 5 offline,
    // 6 sesiuni, 7 intrare (`ECRANE`). Schimbarea e o tranzitie de opacitate
    // pe aceeasi fereastra, nu o fereastra noua.
    s.push_str("    in-out property <int> ecran;\n");
    s.push_str("    // cat dureaza trecerea dintre ecrane; 0 la pornire si in capturi\n");
    s.push_str("    in property <duration> durata-tranzitie: 0ms;\n");
    // Bara laterala cu categoriile, pe ecranele de lucru: meniul nu dispare
    // dupa ce intri in aplicatie (Mihai, 2026-12-04). E in shell, nu in
    // fiecare ecran: altfel ar fi patru copii care se iau la cearta pe cote.
    // Zonele vin ca date, nu scrise in `.slint`: lista lor pleaca din
    // registrul de module, in `app`.
    s.push_str("    in property <[ZonaUi]> zone-bara;\n");
    s.push_str("    in property <[ZonaUi]> zone-bara-jos;\n");
    s.push_str("    in property <string> zona-activa;\n");
    // imaginile marcii D din capul barii, desenate de `marca`; nucleul e si
    // indicatorul celor doua conexiuni (jumatatea neconectata e stinsa)
    s.push_str("    in property <image> nucleu-bara;\n");
    s.push_str("    in property <image> sfera-noua-bara;\n");
    // finalul intro-ului: logo-ul care iese in capul barii (`intro::logo_iesind`),
    // ca imagine pe cadru, fiindca randarea software a Slint nu scaleaza
    s.push_str("    in property <image> iesire-marca;\n");
    s.push_str("    in property <bool> iesire-marca-activa;\n");
    // mouse-ul pe dala marcii (cu bara stransa, citit prin zona care o
    // deschide): numai atunci se misca nucleul
    s.push_str("    callback marca-hover(bool);\n");
    s.push_str("    in property <bool> bara-lata: true;\n");
    s.push_str("    in property <bool> bara-deschisa;\n");
    // Comutatoarele de tema si de limba stau in josul barii, deci pe shell,
    // nu pe ecrane: era acelasi comutator in patru locuri. `limbi` sunt
    // numele scurte venite din Rust (RO, EN); un clic trece pe urmatoarea.
    s.push_str("    in property <[string]> limbi;\n");
    s.push_str("    in property <int> limba-aleasa;\n");
    s.push_str("    callback alege-tema(bool);\n");
    s.push_str("    callback alege-limba(int);\n");
    s.push_str("    in property <string> before-nume;\n");
    s.push_str("    in property <string> after-nume;\n");
    s.push_str("    in property <bool> before-ok;\n");
    s.push_str("    in property <bool> after-ok;\n");
    s.push_str("    callback alege-zona(string);\n");
    s.push_str("    callback redenumeste-sesiunea(string, string);\n");
    s.push_str("    callback uita-sesiunea(string);\n");
    s.push_str("    callback deschide-bara();\n");
    s.push_str("    callback inchide-bara();\n");
    s.push_str("    callback comuta-latimea-barii();\n");
    // fereastra sub pragul ecranului de acum: bara lata nu-i mai lasa loc,
    // deci se strange (etapa 44; pana atunci 1200 px fix, doar pe lista).
    // Pragul il da Rust (`EcranAplicatie::prag_bara_lata`). Se anunta doar la
    // trecerea pragului, nu la fiecare pixel de redimensionare.
    s.push_str("    in property <length> prag-ingust: 1200px;\n");
    // Cu histerezis: se strange sub prag, dar se lateste abia de la
    // `prag + 24 px`. Fara ea, o fereastra trasa in jurul pragului muta bara
    // de 252 px in 64 si inapoi la fiecare pixel, si tot ecranul se
    // reaseaza (sacadarea din 2026-12-14). Ramane o legatura, nu o stare
    // pusa dintr-un `changed`, ca Rust s-o citeasca pe loc dupa
    // `set_prag_ingust`.
    s.push_str("    property <bool> ingusta-inainte;\n");
    s.push_str("    out property <bool> ingusta: root.width < root.prag-ingust\n        || (root.ingusta-inainte && root.width < root.prag-ingust + 24px);\n");
    s.push_str("    callback ingustare-schimbata();\n");
    // Fara categorii bara n-are ce arata, deci nu ocupa nimic: asa ecranele
    // raman la toata latimea in harness-urile de test si in capturile de
    // ecran singur, iar in aplicatie bara apare pentru ca lista vine de la
    // `Registru` inainte de prima desenare.
    // Latimea pe care o ia bara din ecran: lata 252 px, stransa 64 px (ca in
    // macheta). Deschisa peste continut, continutul nu se muta — de-aia
    // `bara-lat` rama ne 64 si bara se deseneaza mai lata peste el.
    s.push_str(&format!(
        "    property <length> bara-lat: root.zone-bara.length > 0 && root.ecran <= {} ? (root.bara-lata ? 252px : 64px) : 0px;\n",
        ULTIMUL_ECRAN_DE_LUCRU
    ));
    s.push_str("    property <length> bara-desen: root.bara-deschisa && !root.bara-lata ? 252px : root.bara-lat;\n");
    for (i, e) in ECRANE.iter().enumerate() {
        // un ecran care declara `in property <bool> activ` afla de aici ca e
        // cel vizibil. Toate ecranele stau in arbore, si fara asta un ecran
        // cu animatii ambientale ar cere cadre si cand e stins — vezi
        // `meniu.slint`, unde `activ` scoate straturile care se misca.
        let activ =
            decl.get(i).map(|v| v.as_slice()).unwrap_or(&[]).iter().any(
                |x| matches!(x, Declaratie::Proprietate(_, t, n) if n == "activ" && t == "bool"),
            );
        s.push_str(&format!(
            "    {p} := {c} {{\n        x: root.bara-lat; y: root.titlu-h; width: root.width - root.bara-lat; height: root.height - root.titlu-h;\n        opacity: root.ecran == {n} ? 1 : 0;\n        visible: self.opacity > 0;\n{a}        animate opacity {{ duration: root.durata-tranzitie; easing: ease-out; }}\n    }}\n",
            p = e.prefix,
            c = e.componenta,
            n = e.numar,
            a = if activ {
                format!("        activ: root.ecran == {};\n", e.numar)
            } else {
                String::new()
            }
        ));
    }
    // bara laterala, la stanga ecranelor de lucru
    // umbra peste continut, cat bara stransa e deschisa: un clic pe ea o
    // inchide, ca in macheta
    s.push_str("    if root.bara-deschisa && !root.bara-lata: Rectangle {\n        x: root.bara-lat; y: root.titlu-h; width: root.width - root.bara-lat; height: root.height - root.titlu-h;\n        background: #0508119e;\n        TouchArea { clicked => { root.inchide-bara(); } }\n    }\n");
    s.push_str("    if root.bara-lat > 0px: BaraLaterala {\n        x: 0; y: root.titlu-h; width: root.bara-desen; height: root.height - root.titlu-h;\n        zone: root.zone-bara;\n        jos: root.zone-bara-jos;\n        activa: root.zona-activa;\n        nucleu: root.nucleu-bara;\n        sfera-noua: root.sfera-noua-bara;\n        iesire: root.iesire-marca;\n        iesire-activa: root.iesire-marca-activa;\n        marca-hover(h) => { root.marca-hover(h); }\n        lata: root.bara-lata;\n        deschisa: root.bara-deschisa;\n        before-nume: root.before-nume;\n        after-nume: root.after-nume;\n        before-ok: root.before-ok;\n        after-ok: root.after-ok;\n        limbi: root.limbi;\n        limba-aleasa: root.limba-aleasa;\n        alege-tema(i) => { root.alege-tema(i); }\n        alege-limba(i) => { root.alege-limba(i); }\n        alege(id) => { root.alege-zona(id); }\n        redenumeste-sesiunea(id, nume) => { root.redenumeste-sesiunea(id, nume); }\n        uita-sesiunea(id) => { root.uita-sesiunea(id); }\n        deschide => { root.deschide-bara(); }\n        comuta-latimea => { root.comuta-latimea-barii(); }\n    }\n");
    // Panoul de jurnal (etapa 41): se trage de langa bara laterala, peste
    // ecranul de acum, de pe orice ecran. E in shell din acelasi motiv ca
    // bara: patru copii s-ar lua la cearta pe cote.
    s.push_str("    if Jurnal.deschis: Rectangle {\n        x: root.bara-lat + root.jurnal-lat; y: root.titlu-h; width: root.width - root.bara-lat - root.jurnal-lat; height: root.height - root.titlu-h;\n        background: #0508119e;\n        TouchArea { clicked => { Jurnal.inchide(); } }\n    }\n");
    s.push_str(
        "    property <length> jurnal-lat: Math.min(560px, Math.max(380px, root.width * 0.34));\n",
    );
    s.push_str("    if Jurnal.deschis: PanouJurnal {\n        x: root.bara-desen; y: root.titlu-h; width: root.jurnal-lat; height: root.height - root.titlu-h;\n    }\n");
    // Ajutorul, Configurarea si Despre pe ecranele fara panouri proprii
    // (K-UI-3): peste ecranul vizibil, langa bara, ca jurnalul. Cand se
    // inchid, tastele se intorc la ecran.
    s.push_str("    property <bool> dialog-shell: Dialoguri.ajutor || Dialoguri.setari || Dialoguri.despre;\n");
    s.push_str("    if root.dialog-shell: DialoguriShell {\n        x: root.bara-lat; y: root.titlu-h; width: root.width - root.bara-lat; height: root.height - root.titlu-h;\n    }\n");
    s.push_str("    changed dialog-shell => { if (!root.dialog-shell) { root.focus-ecran(); } }\n");
    // bara de titlu proprie, deasupra ecranelor
    s.push_str("    if root.bara-titlu: BaraTitlu {\n        x: 0; y: 0; width: root.width; height: root.titlu-h;\n        titlu: root.title;\n        micsoreaza => { root.micsoreaza(); }\n        comuta-marirea => { root.comuta-marirea(); }\n        inchide => { root.inchide-fereastra(); }\n        latime-butoane: root.titlu-butoane;\n    }\n");
    // sfatul la hover, unul pentru toata fereastra, deasupra ecranelor
    // panoul de instalare a versiunii noi: peste tot, inclusiv peste bara de
    // titlu — cat se inlocuieste exe-ul nu se mai umbla la nimic
    s.push_str("    if Actualizare.instaleaza: PanouActualizare { x: 0; y: 0; width: root.width; height: root.height; }\n");
    s.push_str("    SfatAfisat { x: 0; y: 0; width: root.width; height: root.height; }\n");
    // monitorul de cadre (`--fps`), deasupra a tot
    s.push_str("    MonitorCadre { x: 0; y: 0; width: root.width; height: root.height; }\n");
    // o fereastra redimensionata muta totul de sub mouse: sfatul ar ramane
    // pe locul vechi, cu textul altui rand (2026-11-25)
    s.push_str("    changed width => { Sfat.goleste(); }\n");
    s.push_str("    changed ingusta => {\n        root.ingusta-inainte = root.ingusta;\n        root.ingustare-schimbata();\n    }\n");
    s.push_str("    changed height => { Sfat.goleste(); }\n");
    // tastele merg pe ecranul vizibil; un sfat ramas de pe ecranul vechi pleaca
    // un dialog din shell ramas deschis nu trece pe alt ecran
    s.push_str("    changed ecran => {\n        Sfat.goleste();\n        Dialoguri.inchide();\n        root.focus-ecran();\n    }\n");
    s.push_str("    function focus-ecran() {\n");
    // un ecran care are `public function intra()` decide singur unde merg
    // tastele (editorul nu fura focusul campului de editare)
    for (e, d) in ECRANE.iter().zip(decl) {
        let are_intra = d
            .iter()
            .any(|x| matches!(x, Declaratie::Functie(n, a, _) if n == "intra" && a.is_empty()));
        if are_intra {
            s.push_str(&format!(
                "        if (root.ecran == {}) {{ {}.intra(); }}\n",
                e.numar, e.prefix
            ));
        } else if e.cu_taste {
            s.push_str(&format!(
                "        if (root.ecran == {}) {{ {}.focus(); }}\n",
                e.numar, e.prefix
            ));
        }
    }
    s.push_str("    }\n");
    for (e, d) in ECRANE.iter().zip(decl) {
        for x in d {
            match x {
                Declaratie::Proprietate(acces, tip, nume) => s.push_str(&format!(
                    "    {acces} property <{tip}> {p}-{nume} <=> {p}.{nume};\n",
                    p = e.prefix
                )),
                Declaratie::Apel(nume, _, _) => s.push_str(&format!(
                    "    callback {p}-{nume} <=> {p}.{nume};\n",
                    p = e.prefix
                )),
                Declaratie::Functie(nume, argumente, intors) => {
                    let semn: Vec<String> =
                        argumente.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                    let nume_arg: Vec<&str> = argumente.iter().map(|(n, _)| n.as_str()).collect();
                    let (r, ret) = if intors.is_empty() {
                        (String::new(), "")
                    } else {
                        (format!(" -> {intors}"), "return ")
                    };
                    s.push_str(&format!(
                        "    public function {p}-{nume}({}){r} {{ {ret}{p}.{nume}({}); }}\n",
                        semn.join(", "),
                        nume_arg.join(", "),
                        p = e.prefix
                    ));
                }
            }
        }
    }
    s.push_str("}\n");
    s
}

/// Tipurile Rust, cate unul per ecran, peste `Aplicatie`.
pub fn shell_rust(decl: &[Vec<Declaratie>]) -> String {
    let mut s = String::new();
    s.push_str("// GENERAT de build.rs (build_shell.rs). Nu se editeaza de mana.\n");
    for (e, d) in ECRANE.iter().zip(decl) {
        let t = e.componenta;
        let p = sarpe(e.prefix);
        s.push_str(&format!(
            r#"
/// Ecranul `{t}` din fereastra unica. Se comporta ca o fereastra: `show`
/// il face ecranul vizibil, `window` e fereastra comuna.
pub struct {t}(Aplicatie);
impl Clone for {t} {{
    fn clone(&self) -> Self {{
        Self(slint::ComponentHandle::clone_strong(&self.0))
    }}
}}
/// Referinta slaba la [`{t}`].
#[derive(Clone)]
pub struct {t}Slaba(slint::Weak<Aplicatie>);
impl {t}Slaba {{
    pub fn upgrade(&self) -> Option<{t}> {{
        self.0.upgrade().map({t})
    }}
}}
impl AreAplicatie for {t} {{
    fn aplicatie(&self) -> &Aplicatie {{
        &self.0
    }}
}}
impl {t} {{
    /// Numarul ecranului in `Aplicatie::ecran`.
    pub const ECRAN: i32 = {n};
    /// O fereastra noua cu doar acest ecran vizibil (teste, capturi).
    pub fn new() -> Result<Self, slint::PlatformError> {{
        let a = Aplicatie::new()?;
        a.set_ecran({n});
        Ok(Self(a))
    }}
    /// Ecranul acesta din fereastra `a`.
    pub fn din(a: &Aplicatie) -> Self {{
        Self(slint::ComponentHandle::clone_strong(a))
    }}
    pub fn as_weak(&self) -> {t}Slaba {{
        {t}Slaba(slint::ComponentHandle::as_weak(&self.0))
    }}
    pub fn clone_strong(&self) -> Self {{
        self.clone()
    }}
    pub fn window(&self) -> &slint::Window {{
        slint::ComponentHandle::window(&self.0)
    }}
    /// Face ecranul vizibil si arata fereastra, daca nu era.
    pub fn show(&self) -> Result<(), slint::PlatformError> {{
        self.0.set_ecran({n});
        slint::ComponentHandle::show(&self.0)
    }}
    /// Fereastra e comuna: un ecran nu o poate ascunde singur.
    pub fn hide(&self) -> Result<(), slint::PlatformError> {{
        if self.0.get_ecran() == {n} {{
            slint::ComponentHandle::hide(&self.0)
        }} else {{
            Ok(())
        }}
    }}
    pub fn global<'a, T: slint::Global<'a, Aplicatie>>(&'a self) -> T {{
        slint::ComponentHandle::global::<T>(&self.0)
    }}
"#,
            n = e.numar
        ));
        for x in d {
            match x {
                Declaratie::Proprietate(acces, tip, nume) => {
                    let n = sarpe(nume);
                    let r = tip_rust(tip);
                    s.push_str(&format!(
                        "    pub fn get_{n}(&self) -> {r} {{ self.0.get_{p}_{n}() }}\n"
                    ));
                    if acces != "out" {
                        s.push_str(&format!(
                            "    pub fn set_{n}(&self, v: {r}) {{ self.0.set_{p}_{n}(v) }}\n"
                        ));
                    }
                }
                Declaratie::Functie(nume, argumente, intors) => {
                    let n = sarpe(nume);
                    let r = if intors.is_empty() {
                        String::new()
                    } else {
                        format!(" -> {}", tip_rust(intors))
                    };
                    let parametri: Vec<String> = argumente
                        .iter()
                        .enumerate()
                        .map(|(i, (_, t))| format!("a{i}: {}", tip_rust(t)))
                        .collect();
                    let nume_arg: Vec<String> =
                        (0..argumente.len()).map(|i| format!("a{i}")).collect();
                    s.push_str(&format!(
                        "    pub fn invoke_{n}(&self, {}){r} {{ self.0.invoke_{p}_{n}({}) }}\n",
                        parametri.join(", "),
                        nume_arg.join(", ")
                    ));
                }
                Declaratie::Apel(nume, argumente, intors) => {
                    let n = sarpe(nume);
                    let tipuri: Vec<String> = argumente.iter().map(|a| tip_rust(a)).collect();
                    let r = if intors.is_empty() {
                        String::new()
                    } else {
                        format!(" -> {}", tip_rust(intors))
                    };
                    let parametri: Vec<String> = tipuri
                        .iter()
                        .enumerate()
                        .map(|(i, t)| format!("a{i}: {t}"))
                        .collect();
                    let nume_arg: Vec<String> =
                        (0..tipuri.len()).map(|i| format!("a{i}")).collect();
                    s.push_str(&format!(
                        "    pub fn on_{n}(&self, f: impl FnMut({}){r} + 'static) {{ self.0.on_{p}_{n}(f) }}\n",
                        tipuri.join(", ")
                    ));
                    s.push_str(&format!(
                        "    pub fn invoke_{n}(&self, {}){r} {{ self.0.invoke_{p}_{n}({}) }}\n",
                        parametri.join(", "),
                        nume_arg.join(", ")
                    ));
                }
            }
        }
        s.push_str("}\n");
    }
    s
}

/// Ce exporta `fereastra.slint`, fara ecrane (shell-ul le exporta ca tipuri
/// Rust proprii).
pub fn exporturi(fereastra: &str) -> Vec<String> {
    let mut v = Vec::new();
    for linie in fereastra.lines() {
        let Some(rest) = linie.trim().strip_prefix("export {") else {
            continue;
        };
        let Some((lista, _)) = rest.split_once('}') else {
            continue;
        };
        for n in lista.split(',') {
            let n = n.trim();
            if !n.is_empty() && !ECRANE.iter().any(|e| e.componenta == n) {
                v.push(n.to_string());
            }
        }
    }
    v
}

/// `export struct Nume` din sursa unui fisier `.slint`.
pub fn structuri_exportate(sursa: &str) -> Vec<String> {
    sursa
        .lines()
        .filter_map(|l| l.strip_prefix("export struct "))
        .map(|r| {
            r.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}
