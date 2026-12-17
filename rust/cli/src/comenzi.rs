//! Implementarea comenzilor.
//!
//! **Se strica astfel:** o comanda face altceva decat spune, sau iese cu codul
//! 0 cand a esuat. Al doilea e cel rau: o rulare programata ar raporta succes.
//!
//! Fiecare comanda e o functie care intoarce `Result<(), String>`. Mesajul de
//! eroare pastreaza codul original (`GM-DB-001`, ...), ca raportul
//! utilizatorului sa duca direct la cauza.

use std::path::{Path, PathBuf};

use gmotion_db::Instantaneu;
use gmotion_modul_diff_obiecte as modul;
use gmotion_platforma::Configurare;

use crate::afisare::{self, Format};
use crate::sursa::{lista, ArgumenteSursa};

use gmotion_platforma::timp::{acum, acum_compact};

pub fn diagnostic(format: Format) -> Result<(), String> {
    let cfg_cale = gmotion_platforma::cai::cale_configurare()
        .map(|c| c.display().to_string())
        .unwrap_or_else(|e| format!("(indisponibil: {e})"));
    let dir = gmotion_platforma::cai::director_date()
        .map(|c| c.display().to_string())
        .unwrap_or_else(|e| format!("(indisponibil: {e})"));
    // o configurare stricata nu ascunde restul: `diagnostic` e comanda de
    // rulat cand ceva nu merge, deci spune tot si abia apoi iese cu eroarea
    // (F-C7)
    let cfg = gmotion_platforma::cai::cale_configurare()
        .and_then(Configurare::citeste)
        .map_err(|e| e.to_string());
    let eroare_configurare = cfg.as_ref().err().cloned();
    let cfg = cfg.ok();

    #[derive(serde::Serialize)]
    struct D<'a> {
        versiune: String,
        sistem: &'a str,
        director_date: String,
        configurare: String,
        protejare_criptata: bool,
        auth_integrata_disponibila: bool,
        tipuri_obiecte: Vec<&'a str>,
        configurare_activa: Option<Configurare>,
        #[serde(skip_serializing_if = "Option::is_none")]
        eroare_configurare: Option<String>,
    }
    let d = D {
        // cu commit-ul si data, la un binar publicat de workflow
        versiune: gmotion_platforma::actualizare::versiune_curenta().text(),
        sistem: std::env::consts::OS,
        director_date: dir,
        configurare: cfg_cale,
        protejare_criptata: gmotion_platforma::protejare::e_criptat(),
        auth_integrata_disponibila: gmotion_db::sqlserver::auth_integrata_disponibila(),
        tipuri_obiecte: gmotion_core::TIPURI_OBIECTE.to_vec(),
        configurare_activa: cfg,
        eroare_configurare: eroare_configurare.clone(),
    };

    let afisat = match format {
        Format::Json => afisare::scrie_json(&d).map_err(|e| e.to_string()),
        Format::Text => {
            scrie!("GMotion {} pe {}", d.versiune, d.sistem);
            scrie!("Director de date   : {}", d.director_date);
            scrie!("Configurare        : {}", d.configurare);
            scrie!(
                "Sesiuni criptate   : {}",
                if d.protejare_criptata {
                    "da (DPAPI)"
                } else {
                    "NU - doar in dezvoltare, pe Windows se foloseste DPAPI"
                }
            );
            scrie!(
                "Auth integrata     : {}",
                if d.auth_integrata_disponibila {
                    "disponibila"
                } else {
                    "indisponibila pe acest sistem"
                }
            );
            scrie!("Tipuri comparate   : {}", d.tipuri_obiecte.join(", "));
            match &d.configurare_activa {
                Some(c) => scrie!("Timeout conectare  : {} s", c.timeout_conectare_s),
                None => scrie!("Configurare activa : NU SE CITESTE (vezi eroarea)"),
            }
            Ok(())
        }
    };
    afisat?;
    match eroare_configurare {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

pub fn servere(format: Format) -> Result<(), String> {
    let cfg = gmotion_platforma::cai::cale_configurare()
        .and_then(Configurare::citeste)
        .map_err(|e| e.to_string())?;
    let timeout = std::time::Duration::from_millis(cfg.timeout_descoperire_ms);
    format.progres(&format!(
        "Caut instante SQL Server in retea ({} ms)...",
        cfg.timeout_descoperire_ms
    ));
    let gasite = gmotion_db::cauta_instante(timeout).map_err(|e| e.to_string())?;

    match format {
        Format::Json => afisare::scrie_json(&gasite).map_err(|e| e.to_string()),
        Format::Text => {
            if gasite.is_empty() {
                scrie!(
                    "Nicio instanta gasita.\n\n\
                     Nu inseamna neaparat ca nu exista. Cauze obisnuite:\n\
                     - serviciul SQL Browser e oprit pe server\n\
                     - UDP 1434 e blocat de firewall\n\
                     - serverul e in alt subnet (broadcast-ul nu traverseaza)\n\
                     - instanta are Hide Instance = Yes\n\n\
                     Poti da serverul direct: --server NUME"
                );
                return Ok(());
            }
            let randuri: Vec<Vec<String>> = gasite
                .iter()
                .map(|i| {
                    vec![
                        i.server.clone(),
                        i.ip.clone(),
                        i.port.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
                        i.versiune.clone().unwrap_or_else(|| "-".into()),
                        [(i.cluster, "CLUSTER"), (i.implicita, "IMPLICITA")]
                            .iter()
                            .filter(|(da, _)| *da)
                            .map(|(_, e)| *e)
                            .collect::<Vec<_>>()
                            .join(" "),
                    ]
                })
                .collect();
            afisare::bucata(&afisare::tabel(
                &["SERVER", "IP", "PORT", "VERSIUNE", "ETICHETE"],
                &randuri,
            ));
            Ok(())
        }
    }
}

pub fn baze(args: &ArgumenteSursa, format: Format) -> Result<(), String> {
    let mut s = args.deschide()?;
    let b = s.baze().map_err(|e| e.to_string())?;
    match format {
        Format::Json => afisare::scrie_json(&b).map_err(|e| e.to_string()),
        Format::Text => {
            if b.is_empty() {
                scrie!("Nicio baza disponibila.");
            }
            for x in &b {
                scrie!("{x}");
            }
            Ok(())
        }
    }
}

/// „Testeaza conexiunea" din fereastra, din linia de comanda: editia,
/// versiunea, de cand merge serverul si cate baze are. Fara ea, un esec al
/// butonului nu se putea depana (F-B3).
pub fn testeaza(args: &ArgumenteSursa, format: Format) -> Result<(), String> {
    let mut s = args.deschide_server()?;
    let info = s.verifica("master").map_err(|e| e.to_string())?;
    match format {
        Format::Json => afisare::scrie_json(&info).map_err(|e| e.to_string()),
        Format::Text => {
            scrie!("Conexiune: ok");
            scrie!("Editie   : {}", info.editie);
            scrie!("Versiune : {}", info.sistem);
            if let Some(sec) = info.pornit_de_secunde {
                scrie!("Pornit de: {} ore", sec / 3600);
            }
            if let Some(n) = info.nr_baze {
                scrie!("Baze     : {n}");
            }
            Ok(())
        }
    }
}

/// `GM-CLI-010`: fisierul de iesire e chiar instantaneul de intrare. Scris
/// peste, se pierdea adesea singura copie a unui bug de pe productie
/// (K-CLI-04). Alt fisier existent se suprascrie, ca pana acum.
fn nu_e_intrarea(args: &ArgumenteSursa, iesire: &Path) -> Result<(), String> {
    let Some(sursa) = args.sursa.as_deref() else {
        return Ok(());
    };
    let acelasi = match (std::fs::canonicalize(sursa), std::fs::canonicalize(iesire)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if acelasi {
        return Err(format!(
            "[GM-CLI-010] fisierul de iesire {} e chiar instantaneul de intrare; \
             scris peste, s-ar pierde. Alege alta cale cu -o",
            iesire.display()
        ));
    }
    Ok(())
}

pub fn instantaneu(
    args: &ArgumenteSursa,
    baze_cerute: Option<&str>,
    iesire: &Path,
    nota: &str,
    format: Format,
) -> Result<(), String> {
    nu_e_intrarea(args, iesire)?;
    let mut s = args.deschide()?;
    let lista_baze = match baze_cerute {
        Some(b) => lista(b),
        None => {
            format.progres(if args.sursa.is_some() {
                "Nu s-au dat baze: iau toate bazele din instantaneu."
            } else {
                "Nu s-au dat baze: iau toate bazele de pe server."
            });
            s.baze().map_err(|e| e.to_string())?
        }
    };
    if lista_baze.is_empty() {
        return Err("[GM-CLI-006] nicio baza de citit".into());
    }

    // Numele serverului, nu descrierea pentru jurnal (care vorbeste si despre
    // autentificare). Din alt instantaneu: serverul declarat in el, nu calea
    // locala, care schimba cheia sesiunii (auditul 2026-11-23).
    let eticheta = args.eticheta_server().unwrap_or_else(|| {
        // identitatea unui instantaneu e „instantaneu <server>": in fisierul
        // nou intra doar serverul, ca reluarea sa aiba aceeasi cheie
        let id = s.identitate();
        id.strip_prefix("instantaneu ").unwrap_or(&id).to_string()
    });
    let citite = s
        .obiecte_multe(&lista_baze, &mut |i, n, baza| {
            if !baza.is_empty() {
                format.progres(&format!("[{}/{n}] citesc {baza}...", i + 1));
            }
            // comanda din terminal nu se anuleaza din interfata
            true
        })
        .map_err(|e| e.to_string())?;

    // un instantaneu facut din altul pastreaza data capturii: altfel copia
    // parea luata acum de pe server (K-CLI-17)
    let creat = match &args.sursa {
        Some(c) => Instantaneu::citeste(c).map_err(|e| e.to_string())?.creat,
        None => acum(),
    };
    let mut inst = Instantaneu::nou(eticheta, creat);
    inst.nota = nota.to_string();
    let mut total = 0usize;
    for (baza, obiecte) in citite {
        total += obiecte.len();
        // evenimentele DDL CharismaERP: cine a scris ultima oara fiecare
        // obiect; o baza fara tabela de audit nu are intrare
        let evenimente = s.evenimente_ddl(&baza).map_err(|e| e.to_string())?;
        if !evenimente.is_empty() {
            inst.evenimente.insert(baza.clone(), evenimente);
        }
        // starea bazei (colatii, triggere, licenta); un instantaneu reluat
        // din altul mai vechi n-o are, si atunci nici copia (GM-DB-017 nu
        // opreste)
        match s.stare_upgrade(&baza) {
            Ok(stare) => {
                inst.stari_upgrade.insert(baza.clone(), stare);
            }
            Err(gmotion_db::Eroare::StareUpgradeLipsa { .. }) => {}
            Err(e) => return Err(e.to_string()),
        }
        inst.baze.insert(baza, obiecte);
    }
    let text = inst.in_json().map_err(|e| e.to_string())?;
    gmotion_platforma::cai::scrie_atomic(iesire, text.as_bytes())
        .map_err(|e| format!("[GM-CLI-007] nu pot scrie {}: {e}", iesire.display()))?;

    format.progres(&format!(
        "Scris {} ({} baze, {total} obiecte).\n\
         Reia-l cu: gmotion compara --sursa {} --referinta <BAZA>",
        iesire.display(),
        inst.baze.len(),
        iesire.display()
    ));
    // pe `--json`, iesirea standard spune ce s-a scris (invarianta 3 din
    // `CRATE.md`); inainte ramanea goala (F-C5)
    if format == Format::Json {
        afisare::scrie_json(&serde_json::json!({
            "cale": iesire.display().to_string(),
            "baze": inst.baze.len(),
            "obiecte": total,
        }))
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Rezultatul unei comparari, plus obiectele pregatite — de care au nevoie
/// `deploy` si `export` ca sa nu reciteasca.
struct Rulare {
    comparare: modul::Comparare,
    referinta: modul::Baza,
    /// Bazele comparate, pastrate pentru detaliile cerute cu `--detalii`.
    altele: Vec<(String, modul::Baza)>,
}

fn ruleaza_comparare(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    format: Format,
) -> Result<Rulare, String> {
    let mut s = args.deschide()?;
    let disponibile = s.baze().map_err(|e| e.to_string())?;
    // numele cum e in sursa: `--referinta referinta` gaseste `Referinta`,
    // ca la obiecte (K-CLI-15); mai departe merge numele exact, si in cheia
    // sesiunii
    let Some(referinta) = baza_ceruta(&disponibile, referinta) else {
        return Err(format!(
            "[GM-CLI-005] baza martor {referinta:?} nu exista in sursa data. Disponibile: {}",
            disponibile.join(", ")
        ));
    };
    let referinta = referinta.as_str();
    let altele_nume: Vec<String> = match baze_cerute {
        // un nume care nu e in sursa ramane cum e dat: il refuza mai jos
        // sursa, cu codul ei (GM-DB-005)
        Some(b) => lista(b)
            .into_iter()
            .map(|x| baza_ceruta(&disponibile, &x).unwrap_or(x))
            .collect(),
        None => disponibile
            .iter()
            .filter(|b| *b != referinta)
            .cloned()
            .collect(),
    };
    let altele_nume: Vec<String> = altele_nume.into_iter().filter(|b| b != referinta).collect();

    // Cerintele modulului se verifica inainte de a citi ceva: altfel am citi
    // degeaba, posibil minute.
    use gmotion_platforma::Modul;
    let m = modul::ModulDiffObiecte;
    m.cerinte()
        .verifica(m.nume(), referinta, &altele_nume)
        .map_err(|e| e.to_string())?;

    // Referinta si celelalte baze dintr-o data: de pe un server se citesc in
    // paralel (`SursaSqlServer::obiecte_multe`), ca in v3.4.
    let mut toate_nume = Vec::with_capacity(altele_nume.len() + 1);
    toate_nume.push(referinta.to_string());
    toate_nume.extend(altele_nume.iter().cloned());
    let n_altele = altele_nume.len();
    let mut citite = s
        .obiecte_multe(&toate_nume, &mut |i, _, baza| {
            if baza.is_empty() {
                return true;
            }
            if i == 0 {
                format.progres(&format!("Citesc martorul {baza}..."));
            } else {
                format.progres(&format!("[{i}/{n_altele}] citesc {baza}..."));
            }
            true
        })
        .map_err(|e| e.to_string())?
        .into_iter();
    let ref_obiecte = match citite.next() {
        Some((_, obiecte)) => modul::pregateste(&obiecte),
        None => return Err("[GM-CLI-008] martorul nu a putut fi citit".into()),
    };
    let altele: Vec<(String, modul::Baza)> = citite
        .map(|(baza, obiecte)| (baza, modul::pregateste(&obiecte)))
        .collect();

    // mesajul de final al modulului vorbeste ca fereastra (Before / After);
    // aici, cu termenii CLI-ului, iar numaratoarea pe baze se spune ca atare
    // cand sunt mai multe (K-CLI-17)
    let comparare = modul::compara(referinta, &ref_obiecte, &altele, |_| {});
    let n = comparare.numaratoare;
    format.progres(&format!(
        "Gata. {} obiecte in martor{}: {} identice, {} diferite, {} lipsa, {} doar in modificate.",
        n.total_referinta,
        if altele.len() > 1 {
            format!(", comparate pe {} baze modificate", altele.len())
        } else {
            String::new()
        },
        n.identice,
        n.diferite,
        n.lipsa,
        n.extra
    ));
    // o baza fara niciun obiect, cand martorul are: o baza noua, sau un
    // utilizator care nu vede modulele (fara drept pe ele, SQL Server le
    // ascunde de tot). Atunci totul apare „lipsa" si deploy-ul le-ar scrie pe
    // toate peste cele personalizate: se spune, pe erori (auditul 2026-11-23)
    if !ref_obiecte.is_empty() {
        for (baza, ob) in &altele {
            if ob.is_empty() {
                eroare!(
                    "Atentie: baza {} nu are niciun obiect vizibil, desi martorul are {}. \
                     E o baza noua, sau utilizatorul nu vede modulele ei (verifica drepturile, \
                     VIEW DEFINITION): altfel deploy-ul ar rescrie tot.",
                    afisare::fara_control(baza),
                    ref_obiecte.len()
                );
            }
        }
    }
    Ok(Rulare {
        comparare,
        referinta: ref_obiecte,
        altele,
    })
}

pub fn compara(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    detalii: bool,
    format: Format,
) -> Result<(), String> {
    let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
    let detalii = if detalii {
        format.progres("Calculez in ce difera fiecare obiect...");
        detalii_randuri(&r)
    } else {
        afisare::Detalii::new()
    };
    match format {
        Format::Json => afisare::scrie_json(&afisare::comparare_json(&r.comparare, &detalii))
            .map_err(|e| e.to_string()),
        Format::Text => {
            afisare::bucata(&afisare::comparare_text(&r.comparare, &detalii));
            Ok(())
        }
    }
}

/// Compararea a doua fisiere cu cod, fara server si fara instantaneu.
///
/// **Un singur motor**: pregatirea textelor si compararea lor stau in modul
/// (`modul::compara_texte`), de unde intra si ecranul de comparare offline
/// din fereastra. Daca drumul de aici si-ar face propriile obiecte, cele doua
/// ar putea raspunde diferit pe acelasi cod.
/// O parte a compararii de texte: un `.sql`, sau un instantaneu plus
/// obiectul din el.
pub struct ParteText<'a> {
    pub cale: &'a std::path::Path,
    pub obiect: Option<&'a str>,
}

/// Primele cateva nume, ca mesajul sa incapa pe ecran: un instantaneu real
/// are mii de obiecte, iar un mesaj de 12.000 de nume nu ajuta pe nimeni.
fn primele(nume: &[String]) -> String {
    const CATE: usize = 12;
    if nume.len() <= CATE {
        return nume.join(", ");
    }
    format!(
        "{}, ... si inca {}",
        nume[..CATE].join(", "),
        nume.len() - CATE
    )
}

impl ParteText<'_> {
    /// Textul partii. Un `.json` fara `--*-obiect` nu se ghiceste: mesajul
    /// listeaza ce are instantaneul inauntru, ca urmatoarea comanda sa fie
    /// scrisa din el.
    fn text(&self, optiune: &str) -> Result<String, String> {
        let e_json = self
            .cale
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json"));
        match (e_json, self.obiect) {
            (false, None) => {
                // acelasi cititor ca in fereastra (`db::citeste_text`,
                // regula de la instantaneu): si UTF-16, cum salveaza SSMS
                gmotion_db::citeste_text(self.cale)
                    .map_err(|e| afisare::fara_control(&e.to_string()))
            }
            (false, Some(_)) => Err(format!(
                "[GM-CLI-001] {optiune} merge doar cu un instantaneu .json"
            )),
            (true, None) => {
                let s = gmotion_db::SursaFixture::din_fisier(self.cale)
                    .map_err(|e| afisare::fara_control(&e.to_string()))?;
                let lista: Vec<String> = s
                    .toate_obiectele()
                    .into_iter()
                    .map(|(baza, id, _)| format!("{baza}:{id}"))
                    .collect();
                Err(format!(
                    "[GM-CLI-001] {} e un instantaneu: da si {optiune}. Are: {}",
                    afisare::fara_control(&self.cale.display().to_string()),
                    afisare::fara_control(&primele(&lista))
                ))
            }
            (true, Some(cerut)) => {
                let s = gmotion_db::SursaFixture::din_fisier(self.cale)
                    .map_err(|e| afisare::fara_control(&e.to_string()))?;
                let toate = s.toate_obiectele();
                // `BAZA:schema.nume`, exact, apoi fara majuscule si fara
                // parantezele lui SSMS, ca `--obiect` (K-CLI-15)
                let (b_cerut, o_cerut) = cerut.split_once(':').unwrap_or(("", cerut));
                let o_cerut = obiect_cerut(o_cerut);
                toate
                    .iter()
                    .find(|(baza, id, _)| format!("{baza}:{id}") == cerut)
                    .or_else(|| {
                        let gasite: Vec<_> = toate
                            .iter()
                            .filter(|(baza, id, _)| {
                                acelasi_nume(baza, b_cerut) && acelasi_nume(id, &o_cerut)
                            })
                            .collect();
                        (gasite.len() == 1).then(|| gasite[0])
                    })
                    .map(|(_, _, def)| def.clone())
                    .ok_or_else(|| {
                        let lista: Vec<String> = toate
                            .iter()
                            .map(|(baza, id, _)| format!("{baza}:{id}"))
                            .collect();
                        format!(
                            "[GM-CLI-005] {} nu e in instantaneu. Are: {}",
                            afisare::fara_control(cerut),
                            afisare::fara_control(&primele(&lista))
                        )
                    })
            }
        }
    }
}

pub fn compara_texte(
    before: ParteText<'_>,
    after: ParteText<'_>,
    detalii: bool,
    format: Format,
) -> Result<(), String> {
    let (a, b) = (
        before.text("--before-obiect")?,
        after.text("--after-obiect")?,
    );
    let Some(t) = modul::compara_texte(&a, &b, "Before", "After") else {
        return Err("[GM-CLI-006] amandoua fisierele trebuie sa aiba cod".to_string());
    };
    let mut r = Rulare {
        comparare: t.comparare,
        referinta: t.referinta,
        altele: t.tinte,
    };
    let detalii = if detalii {
        detalii_randuri(&r)
    } else {
        afisare::Detalii::new()
    };
    // obiectul ales din instantaneu, nu numele din textul lui: dupa
    // `sp_rename` textul pastreaza numele vechi (K-CLI-17). Dupa detalii,
    // care cauta randul dupa numele din text
    let ales = before
        .obiect
        .or(after.obiect)
        .and_then(|o| o.split_once(':'))
        .map(|(_, o)| o);
    if let Some(o) = ales {
        let o = obiect_cerut(o);
        for rand in &mut r.comparare.randuri {
            rand.obiect.clone_from(&o);
        }
    }
    match format {
        Format::Json => afisare::scrie_json(&afisare::comparare_json(&r.comparare, &detalii))
            .map_err(|e| e.to_string()),
        Format::Text => {
            afisare::bucata(&afisare::comparare_text(&r.comparare, &detalii));
            Ok(())
        }
    }
}

/// Ce ar face un script de deploy pe o baza (etapa 36). Logica e in modul
/// (`modul::analizeaza_script`); aici doar se citesc scriptul si baza.
pub fn analizeaza_script(
    args: &ArgumenteSursa,
    script: &Path,
    baza: &str,
    format: Format,
) -> Result<(), String> {
    // acelasi cititor ca la `compara-texte`: si UTF-16, cum salveaza SSMS
    let text =
        gmotion_db::citeste_text(script).map_err(|e| afisare::fara_control(&e.to_string()))?;
    // scriptul intai: fara obiecte in el, baza nu se mai citeste degeaba
    if modul::analizeaza_script(&text, baza, &[])
        .randuri
        .is_empty()
    {
        return Err(format!(
            "[GM-CLI-009] {} nu creeaza, nu modifica si nu sterge niciun obiect \
             (CREATE / ALTER / DROP in afara comentariilor si a string-urilor)",
            afisare::fara_control(&script.display().to_string())
        ));
    }
    let mut s = args.deschide()?;
    let disponibile = s.baze().map_err(|e| e.to_string())?;
    let Some(baza) = baza_ceruta(&disponibile, baza) else {
        return Err(format!(
            "[GM-CLI-005] baza {:?} nu exista in sursa data. Disponibile: {}",
            afisare::fara_control(baza),
            afisare::fara_control(&disponibile.join(", "))
        ));
    };
    let baza = baza.as_str();
    format.progres(&format!("Citesc {baza}..."));
    let obiecte = s.obiecte(baza).map_err(|e| e.to_string())?;
    let a = modul::analizeaza_script(&text, baza, &obiecte);
    let cale = script.display().to_string();
    match format {
        Format::Json => {
            afisare::scrie_json(&afisare::analiza_script_json(&cale, &a)).map_err(|e| e.to_string())
        }
        Format::Text => {
            afisare::bucata(&afisare::analiza_script_text(&cale, &a));
            Ok(())
        }
    }
}

/// In ce difera fiecare obiect **diferit** si cate linii se misca. Numai
/// pentru `Diferit`: la `Lipsa` / `Extra` / `Criptat` nu exista cu ce compara.
fn detalii_randuri(r: &Rulare) -> afisare::Detalii {
    let mut rez = afisare::Detalii::new();
    for rand in &r.comparare.randuri {
        if rand.categorie != modul::Categorie::Diferit {
            continue;
        }
        let (Some(a), Some(b)) = (
            r.referinta.get(&rand.obiect),
            r.altele
                .iter()
                .find(|(nume, _)| *nume == rand.baza)
                .and_then(|(_, baza)| baza.get(&rand.obiect)),
        ) else {
            continue;
        };
        let setari = modul::diferente_ascunse(a, b);
        rez.insert(
            rand.id,
            modul::detalii_obiect(&a.afisare, &b.afisare, &setari),
        );
    }
    rez
}

/// Ce ai marcat ca revizuit, pe o comparare: arata, marcheaza, scoate, sterge.
///
/// Compararea se reface de fiecare data, fiindca bifa e legata de amprenta
/// continutului: fara definitiile de acum nu se poate spune daca mai e
/// valabila. Asa se vede si cate bife au cazut fiindca obiectul s-a schimbat
/// pe server — informatia pentru care exista comanda.
/// Sesiunea salvata a referintei, sau una noua. Aceeasi pentru `revizuire`
/// si `editare`: progresul si textele finale stau impreuna, ca in fereastra.
///
/// Intoarce si lacatul sesiunii, de tinut pana dupa `salveaza`: citita fara
/// el, doua rulari in paralel isi scriau una peste alta (K-CLI-06).
fn sesiune_sau_noua(
    sesiuni: &gmotion_platforma::Sesiuni,
    args: &ArgumenteSursa,
    referinta: &str,
) -> Result<(gmotion_platforma::LacatSesiune, gmotion_platforma::Sesiune), String> {
    let identitate = args.identitate()?;
    let lacat = sesiuni
        .blocheaza(&identitate, referinta)
        .map_err(|e| e.to_string())?;
    let sesiune = sesiuni
        .incarca(&identitate, referinta)
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| {
            gmotion_platforma::Sesiune::noua(
                identitate.clone(),
                if args.sursa.is_some() {
                    "instantaneu"
                } else if args.auth.utilizator.is_some() {
                    "SQL"
                } else {
                    "Windows"
                },
                referinta,
                acum(),
            )
        });
    Ok((lacat, sesiune))
}

#[allow(clippy::too_many_arguments)]
pub fn revizuire(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    schimbari: SchimbariRevizuire,
    goleste: bool,
    format: Format,
) -> Result<(), String> {
    let SchimbariRevizuire {
        marcheaza,
        omite,
        scoate,
        nota,
    } = schimbari;
    // acelasi obiect in doua actiuni: `--marcheaza X --omite X` il lasa
    // omis, `--marcheaza X --scoate X` nu face nimic, amandoua cu 0 si fara
    // semn (K-CLI-13). Inainte de citire (invarianta 4)
    let actiuni = [
        ("--marcheaza", marcheaza),
        ("--omite", omite),
        ("--scoate", scoate),
    ];
    for (i, (a, la)) in actiuni.iter().enumerate() {
        for (b, lb) in &actiuni[i + 1..] {
            let (Some(la), Some(lb)) = (la, lb) else {
                continue;
            };
            let (la, lb) = (lista(la), lista(lb));
            if let Some(x) = la.iter().find(|x| lb.iter().any(|y| acelasi_nume(x, y))) {
                return Err(format!(
                    "[GM-CLI-001] {} e si in {a}, si in {b}: alege o singura actiune",
                    afisare::fara_control(x)
                ));
            }
        }
    }
    let sesiuni =
        gmotion_platforma::Sesiuni::pentru_modul(modul::NUME).map_err(|e| e.to_string())?;
    // doar bifele: textele finale, notele, bazele si marcajele de deploy
    // raman. Inainte se stergea toata sesiunea, si textele finale scrise de
    // mana cu ea (C10 din `cercetare/audit-qa-2026-11-22.md`)
    if goleste {
        let referinta = {
            let mut s = args.deschide()?;
            let disponibile = s.baze().map_err(|e| e.to_string())?;
            baza_ceruta(&disponibile, referinta).unwrap_or_else(|| referinta.to_string())
        };
        let referinta = referinta.as_str();
        let identitate = args.identitate()?;
        let _lacat = sesiuni
            .blocheaza(&identitate, referinta)
            .map_err(|e| e.to_string())?;
        let Some(mut sesiune) = sesiuni
            .incarca(&identitate, referinta)
            .map_err(|e| e.to_string())?
        else {
            format.progres("Nu exista progres salvat pentru martorul asta.");
            return Ok(());
        };
        let mut revizuire = modul::Revizuire::din_sesiune(&sesiune);
        let n = revizuire.goleste_bifele();
        revizuire.in_sesiune(&mut sesiune);
        sesiune.salvata = acum();
        sesiuni.salveaza(&sesiune).map_err(|e| e.to_string())?;
        format.progres(&format!(
            "{n} bife sterse (revizuit / omis). Textele finale, notele si marcajele de deploy raman."
        ));
        if format == Format::Json {
            afisare::scrie_json(&serde_json::json!({ "bife_sterse": n }))
                .map_err(|e| e.to_string())?;
        }
        return Ok(());
    }

    let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
    // numele exact din sursa, si pentru cheia sesiunii (K-CLI-15)
    let referinta = r.comparare.referinta.as_str();
    let (lacat, mut sesiune) = sesiune_sau_noua(&sesiuni, args, referinta)?;
    let mut revizuire = modul::Revizuire::din_sesiune(&sesiune);
    let (valabile, cazute) = revizuire.valabile(&r.comparare.randuri);

    let mut schimbat = false;
    let mut necunoscute: Vec<String> = Vec::new();
    if let Some(l) = marcheaza {
        for obiect in lista(l) {
            // pe toate bazele comparate, ca `--omite` si `--scoate`: cu
            // `.find` se bifa doar prima, tacut (F-C1 din auditul QA)
            let mut gasit = false;
            for rand in potrivite(&r.comparare.randuri, &obiect) {
                revizuire.marcheaza(rand);
                gasit = true;
            }
            schimbat |= gasit;
            if !gasit {
                necunoscute.push(obiect);
            }
        }
    }
    if let Some(l) = omite {
        for obiect in lista(l) {
            let mut gasit = false;
            for rand in potrivite(&r.comparare.randuri, &obiect) {
                revizuire.omite(rand);
                gasit = true;
            }
            schimbat |= gasit;
            if !gasit {
                necunoscute.push(obiect);
            }
        }
    }
    if let Some(l) = scoate {
        for obiect in lista(l) {
            // pe toate bazele, nu doar pe prima: acelasi obiect poate fi
            // bifat separat pe fiecare baza comparata (deci fara `any`, care
            // s-ar opri la prima)
            let mut gasit = false;
            for x in potrivite(&r.comparare.randuri, &obiect) {
                gasit |= revizuire.scoate(&x.baza, &x.obiect);
                gasit |= revizuire.scoate_omis(&x.baza, &x.obiect);
            }
            schimbat |= gasit;
            if !gasit {
                necunoscute.push(obiect);
            }
        }
    }
    if let Some((obiect, text)) = nota {
        let mut gasit = false;
        for x in potrivite(&r.comparare.randuri, obiect) {
            schimbat |= revizuire.pune_nota(&x.baza, &x.obiect, text);
            gasit = true;
        }
        if !gasit {
            necunoscute.push(obiect.to_string());
        }
    }
    if !necunoscute.is_empty() {
        return Err(format!(
            "[GM-CLI-005] obiecte care nu sunt in comparare (sau nu erau bifate): {}",
            necunoscute.join(", ")
        ));
    }
    if schimbat {
        revizuire.curata(&r.comparare.randuri, &r.comparare.baze);
        revizuire.in_sesiune(&mut sesiune);
        sesiune.salvata = acum();
        sesiune.adauga_baze(&r.comparare.baze);
        sesiuni.salveaza(&sesiune).map_err(|e| e.to_string())?;
    }
    drop(lacat);

    let (valabile_acum, _) = revizuire.valabile(&r.comparare.randuri);
    let total = r.comparare.randuri.len();
    match format {
        Format::Json => {
            // numai bifele inca valabile: una cazuta nu mai spune nimic
            // despre ce e acum pe server
            // cu baza: acelasi obiect revizuit pe trei baze iesea de trei ori,
            // fara sa se stie pe care (F-C5)
            let pe_baza =
                |x: &modul::Rand| serde_json::json!({ "baza": x.baza, "obiect": x.obiect });
            let obiecte: Vec<serde_json::Value> = r
                .comparare
                .randuri
                .iter()
                .filter(|x| revizuire.e_revizuit(x))
                .map(pe_baza)
                .collect();
            let omise: Vec<serde_json::Value> = r
                .comparare
                .randuri
                .iter()
                .filter(|x| revizuire.e_omis(x))
                .map(pe_baza)
                .collect();
            let note: Vec<serde_json::Value> = revizuire
                .note()
                .into_iter()
                .map(|(b, o, t)| serde_json::json!({ "baza": b, "obiect": o, "text": t }))
                .collect();
            afisare::scrie_json(&serde_json::json!({
                "referinta": referinta,
                "note": note,
                "omise": omise,
                "revizuite": valabile_acum,
                "total": total,
                "cazute": cazute,
                "obiecte": obiecte,
            }))
            .map_err(|e| e.to_string())
        }
        Format::Text => {
            scrie!("Revizuite: {valabile_acum} din {total} obiecte care difera.");
            if cazute > 0 {
                scrie!(
                    "{cazute} bife au cazut: obiectele s-au schimbat de cand au fost revizuite."
                );
            }
            if valabile_acum > 0 {
                scrie!();
                for x in r
                    .comparare
                    .randuri
                    .iter()
                    .filter(|x| revizuire.e_revizuit(x))
                {
                    scrie!("  {}  {}", x.baza, x.obiect);
                }
            }
            let omise: Vec<&modul::Rand> = r
                .comparare
                .randuri
                .iter()
                .filter(|x| revizuire.e_omis(x))
                .collect();
            if !omise.is_empty() {
                scrie!("\nOmise (nu intra in deploy): {}", omise.len());
                for x in omise {
                    scrie!("  {}  {}", x.baza, x.obiect);
                }
            }
            let note = revizuire.note();
            if !note.is_empty() {
                scrie!("\nNote: {}", note.len());
                for (b, o, t) in note {
                    scrie!(
                        "  {}  {}  {}",
                        b,
                        o,
                        afisare::fara_control(&t.replace('\n', " / "))
                    );
                }
            }
            let _ = valabile;
            Ok(())
        }
    }
}

/// Ce schimba `revizuire` in progresul salvat.
pub struct SchimbariRevizuire<'a> {
    pub marcheaza: Option<&'a str>,
    pub omite: Option<&'a str>,
    pub scoate: Option<&'a str>,
    /// `(schema.obiect, text)`; textul gol sterge nota.
    pub nota: Option<(&'a str, &'a str)>,
}

/// Impactul estimat al fiecarui obiect care difera (`modul::impact`), cel mai
/// mare primul. Cu `obiect`, doar el, plus cine il foloseste (in baza
/// comparata) si ce foloseste el (in Martor; la Extra, in baza comparata) —
/// aceleasi liste ca panoul de detalii din lista.
pub fn impact(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    obiect: Option<&str>,
    format: Format,
) -> Result<(), String> {
    let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
    let referinta = r.comparare.referinta.as_str();
    let obiect = obiect.map(obiect_cerut);
    let obiect = obiect.as_deref();
    let dep: std::collections::BTreeMap<&str, modul::Dependente> = r
        .altele
        .iter()
        .map(|(nume, baza)| (nume.as_str(), modul::impact::dependente(baza)))
        .collect();
    let dep_martor = if obiect.is_some() {
        modul::impact::dependente(&r.referinta)
    } else {
        modul::Dependente::default()
    };
    let foloseste = |x: &modul::Rand| -> Vec<String> {
        let de_unde = if x.categorie == modul::Categorie::Extra {
            dep.get(x.baza.as_str())
        } else {
            Some(&dep_martor)
        };
        de_unde
            .and_then(|d| d.foloseste.get(&x.obiect))
            .cloned()
            .unwrap_or_default()
    };
    let mut randuri: Vec<(&modul::Rand, modul::Impact, Vec<String>)> = r
        .comparare
        .randuri
        .iter()
        .filter(|x| obiect.is_none_or(|o| acelasi_nume(&x.obiect, o)))
        .map(|x| {
            let cine = dep
                .get(x.baza.as_str())
                .and_then(|d| d.folosit_de.get(&x.obiect))
                .cloned()
                .unwrap_or_default();
            (x, modul::impact::estimeaza(x, cine.len()), cine)
        })
        .collect();
    if let Some(o) = obiect {
        if randuri.is_empty() {
            // „nu difera" doar daca exista; altfel numele e gresit, ca la
            // `diferente` (K-CLI-15)
            let exista = r.referinta.keys().any(|n| acelasi_nume(n, o))
                || r.altele
                    .iter()
                    .any(|(_, b)| b.keys().any(|n| acelasi_nume(n, o)));
            return Err(if exista {
                format!("[GM-CLI-005] obiectul {o:?} nu difera in nicio baza comparata")
            } else {
                format!(
                    "[GM-CLI-005] obiectul {o:?} nu exista in martor si nici in bazele comparate"
                )
            });
        }
    }
    randuri.sort_by(|a, b| {
        b.1.nivel
            .cmp(&a.1.nivel)
            .then(b.1.folosit_de.cmp(&a.1.folosit_de))
            .then(a.0.obiect.cmp(&b.0.obiect))
    });
    match format {
        Format::Json => {
            let v: Vec<serde_json::Value> = randuri
                .iter()
                .map(|(x, i, cine)| {
                    let mut v = serde_json::json!({
                        "baza": x.baza,
                        "obiect": x.obiect,
                        "nivel": i.nivel,
                        "folosit_de": i.folosit_de,
                        // texte, nu variante: forma iesirii `--json` nu se schimba
                        "motive": i.motive.iter()
                            .map(|m| m.text(gmotion_core::Limba::Romana))
                            .collect::<Vec<_>>(),
                    });
                    if obiect.is_some() {
                        v["cine_il_foloseste"] = serde_json::json!(cine);
                        v["foloseste"] = serde_json::json!(foloseste(x));
                    }
                    v
                })
                .collect();
            afisare::scrie_json(&serde_json::json!({ "referinta": referinta, "obiecte": v }))
                .map_err(|e| e.to_string())
        }
        Format::Text => {
            for (x, i, cine) in &randuri {
                scrie!(
                    "{:<8} {}  {}  {}",
                    i.nivel.eticheta(),
                    afisare::fara_control(&x.baza),
                    afisare::fara_control(&x.obiect),
                    modul::impact::text_motive(&i.motive, ", ", gmotion_core::Limba::Romana)
                );
                if obiect.is_some() {
                    for c in cine {
                        scrie!("           folosit de {}", afisare::fara_control(c));
                    }
                    for c in foloseste(x) {
                        scrie!("           foloseste  {}", afisare::fara_control(&c));
                    }
                }
            }
            if randuri.is_empty() {
                scrie!("Niciun obiect nu difera.");
            }
            Ok(())
        }
    }
}

/// Acelasi nume de obiect, fara sa conteze majusculele, si dincolo de ASCII
/// (`pȘtergere` / `pștergere`): colatia SQL Server nu le deosebeste. diacritice-permise
/// Randurile obiectului cerut: cele cu numele **exact**, daca exista; altfel
/// cele care difera doar prin majuscule. `dbo.P1` nu mai bifeaza si obiectul
/// distinct `dbo.p1` cand amandoua exista (auditul 2026-11-23).
fn potrivite<'a>(randuri: &'a [modul::Rand], obiect: &str) -> Vec<&'a modul::Rand> {
    let obiect = obiect_cerut(obiect);
    let obiect = obiect.as_str();
    let exacte: Vec<&modul::Rand> = randuri.iter().filter(|x| x.obiect == obiect).collect();
    if !exacte.is_empty() {
        return exacte;
    }
    randuri
        .iter()
        .filter(|x| acelasi_nume(&x.obiect, obiect))
        .collect()
}

fn acelasi_nume(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase()
}

/// Numele unei baze cum e in sursa: exact, sau singurul care difera doar prin
/// majuscule. Pe SQL Server, in colatia obisnuita, `client1` e `Client1`;
/// pana acum `--baze client1` dadea GM-DB-005, desi `--obiect` cu alte
/// majuscule mergea (K-CLI-15). Doua baze care difera doar prin majuscule
/// (colatie sensibila) cer numele exact.
fn baza_ceruta(disponibile: &[String], cerut: &str) -> Option<String> {
    if let Some(b) = disponibile.iter().find(|b| *b == cerut) {
        return Some(b.clone());
    }
    let mut gasite = disponibile.iter().filter(|b| acelasi_nume(b, cerut));
    match (gasite.next(), gasite.next()) {
        (Some(b), None) => Some(b.clone()),
        _ => None,
    }
}

/// Numele unui obiect dat de om, fara parantezele drepte ale lui SSMS:
/// `[dbo].[pClienti]` e `dbo.pClienti` (K-CLI-15). `]]` dintr-un nume intre
/// paranteze e un `]`.
fn obiect_cerut(s: &str) -> String {
    let s = s.trim();
    let mut out = String::with_capacity(s.len());
    let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        if x != '[' {
            out.push(x);
            continue;
        }
        // o parte intre paranteze: pana la `]` neurmat de alt `]`
        while let Some(y) = c.next() {
            if y == ']' {
                if c.peek() == Some(&']') {
                    c.next();
                    out.push(']');
                } else {
                    break;
                }
            } else {
                out.push(y);
            }
        }
    }
    out
}

/// „Uneste ciclul cursorului", din configurare, ca in fereastra: altfel
/// blocurile se taie altfel, iar `--aplica N` aplica alta diferenta decat a
/// N-a din editor (C9 din `cercetare/audit-qa-2026-11-22.md`).
fn uneste_cursor() -> Result<bool, String> {
    gmotion_platforma::cai::cale_configurare()
        .and_then(Configurare::citeste)
        .map(|c| c.uneste_cursor)
        .map_err(|e| e.to_string())
}

/// Alinierea si diferentele asa cum le numara editorul: pe grupuri.
fn grupuri_editare(
    sursa: &str,
    curent: &str,
    uneste: bool,
) -> (gmotion_core::Aliniere, Vec<Vec<usize>>) {
    let a = gmotion_core::aliniaza_cu(sursa, curent, uneste);
    let plasari = gmotion_core::plasari_aliniere(&a, curent, uneste);
    let grupuri = gmotion_core::grupuri_diferente(&a.diff, &plasari);
    (a, grupuri)
}

/// Ce face `editare` cu textul final.
pub enum ActiuneEditare {
    /// Doar arata diferentele ramase, numerotate.
    Arata,
    /// Aplica diferentele cu numerele astea (de la 1, ca in editor); cu o
    /// linie (de la 1), o singura diferenta lasata acolo, nu pe locul sugerat.
    Aplica(Vec<usize>, Option<usize>),
    AplicaToate,
    Reset,
    /// Textul final, scris de mana, dintr-un fisier.
    DinFisier(PathBuf),
}

/// Textul final al unui obiect: ce face in editor „Aplica", „Aplica toate",
/// „Reset" si „Editeaza", aici fara fereastra (`docs/agenti/cod.md`). Se salveaza in
/// aceeasi sesiune ca revizuirea, deci fereastra il vede, si invers.
#[allow(clippy::too_many_arguments)]
pub fn editare(
    args: &ArgumenteSursa,
    referinta: &str,
    baza: &str,
    obiect: &str,
    actiune: ActiuneEditare,
    arata_final: bool,
    pe_server: bool,
    format: Format,
) -> Result<(), String> {
    // ce se poate refuza din argumente, inainte de citire (invarianta 4,
    // K-CLI-13): altfel se citea si se compara tot, abia apoi venea eroarea
    // acelasi cod ca inainte (GM-DB-012), doar mai devreme
    if let (true, Some(cale)) = (pe_server, &args.sursa) {
        return Err(gmotion_db::Eroare::VerificareFaraServer {
            sursa: format!("instantaneul {}", cale.display()),
        }
        .to_string());
    }
    if acelasi_nume(baza, referinta) {
        return Err(format!(
            "[GM-CLI-001] --baza {} e chiar martorul (--referinta): da baza modificata",
            afisare::fara_control(baza)
        ));
    }
    // cu `--arata-final`, iesirea standard e **fisierul** cerut de om: progresul
    // merge pe erori, ca la `--json`. Altfel textul redirectat incepea cu
    // „Citesc referinta..." (F-C3 din auditul QA).
    let progres = if arata_final { Format::Json } else { format };
    let r = ruleaza_comparare(args, referinta, Some(baza), progres)?;
    // numele exacte din sursa: cheia sesiunii si cautarea randului (K-CLI-15)
    let referinta = r.comparare.referinta.as_str();
    let baza = r.comparare.baze.first().map_or(baza, String::as_str);
    let obiect = obiect_cerut(obiect);
    let obiect = obiect.as_str();
    let rand = r
        .comparare
        .randuri
        .iter()
        .find(|x| x.baza == baza && x.obiect == obiect)
        .or_else(|| {
            r.comparare
                .randuri
                .iter()
                .find(|x| x.baza == baza && acelasi_nume(&x.obiect, obiect))
        })
        .ok_or_else(|| {
            // „nu difera" doar daca exista; altfel numele e gresit
            let exista = r.referinta.keys().any(|n| acelasi_nume(n, obiect));
            if exista {
                format!("[GM-CLI-005] {obiect} nu difera intre {referinta} si {baza}")
            } else {
                format!("[GM-CLI-005] {obiect} nu exista in martorul {referinta}")
            }
        })?
        .clone();
    let text_sursa = r
        .referinta
        .get(&rand.obiect)
        .map(|o| o.afisare.clone())
        .ok_or_else(|| {
            format!("[GM-CLI-005] {obiect} nu exista in {referinta}: nu e nimic de adus")
        })?;
    let text_baza = r
        .altele
        .iter()
        .find(|(b, _)| b == baza)
        .and_then(|(_, o)| o.get(&rand.obiect))
        .map(|o| o.afisare.clone())
        .unwrap_or_default();

    let sesiuni =
        gmotion_platforma::Sesiuni::pentru_modul(modul::NUME).map_err(|e| e.to_string())?;
    let (lacat, mut sesiune) = sesiune_sau_noua(&sesiuni, args, referinta)?;
    let mut editari = modul::Editari::din_sesiune(&sesiune);
    let uneste = uneste_cursor()?;

    let schimbat = match actiune {
        ActiuneEditare::Arata => false,
        ActiuneEditare::Aplica(numere, la) => {
            let curent = editari.curent(&rand, &text_baza).to_string();
            let (a, grupuri) = grupuri_editare(&text_sursa, &curent, uneste);
            let cerute: Vec<String> = numere.iter().map(|n| n.to_string()).collect();
            let cerute = cerute.join(",");
            let mut blocuri = Vec::new();
            for n in numere {
                let g = n
                    .checked_sub(1)
                    .and_then(|i| grupuri.get(i))
                    .ok_or_else(|| {
                        format!(
                            "[GM-CLI-005] nu exista diferenta {n}: obiectul are {} diferente ramase",
                            grupuri.len()
                        )
                    })?;
                blocuri.extend_from_slice(g);
            }
            let text = match la {
                None => editari.aplica_blocuri(&rand, &text_sursa, &text_baza, uneste, &blocuri),
                Some(linie) => {
                    let total = curent.lines().count();
                    if linie == 0 || linie > total + 1 {
                        return Err(format!(
                            "[GM-CLI-001] --la {linie}: textul curent are {total} linii; da o \
                             linie intre 1 si {}",
                            total + 1
                        ));
                    }
                    let loc = gmotion_core::loc_la_linie(&a, linie - 1);
                    // o diferenta care exista doar in modificata n-are ce
                    // aduce: fara asta se salva modificata ca text final, iar
                    // deploy-ul scotea obiectul din script (K-CLI-01)
                    editari
                        .aplica_blocuri_la(&rand, &text_sursa, &text_baza, uneste, &blocuri, loc)
                        .ok_or_else(|| {
                            format!(
                                "[GM-CLI-001] diferenta {cerute} nu are ce aduce din martor \
                                 (exista doar in {baza}); foloseste --aplica {cerute} fara --la"
                            )
                        })?
                }
            };
            // ce iese din aplicare trece prin aceeasi verificare ca
            // `--din-fisier`: altfel se salva, cu iesire 0, un text care oprea
            // apoi tot deploy-ul (K-CLI-02). Editarile din memorie nu se
            // salveaza: eroarea iese inainte de `in_sesiune`.
            modul::verifica_text_final(&rand.obiect, &rand.tip, &text)
                .map_err(|e| e.to_string())?;
            true
        }
        ActiuneEditare::AplicaToate => {
            editari.aplica_toate(&rand, &text_sursa);
            true
        }
        ActiuneEditare::Reset => editari.reset(&rand),
        ActiuneEditare::DinFisier(cale) => {
            // UTF-8 cu sau fara BOM, sau UTF-16 (PowerShell 5.1 scrie UTF-16 cu
            // `>`): acelasi decodor ca la instantaneu
            let text = gmotion_db::citeste_octeti(&cale, gmotion_db::LIMITA_TEXT)
                .map_err(|e| e.to_string())
                .and_then(|o| gmotion_db::text_din_octeti(&o))
                .map_err(|e| format!("[GM-CLI-003] nu pot citi {}: {e}", cale.display()))?;
            let text = gmotion_core::pregateste_afisare(&text);
            // un text care n-ar trece de deploy se refuza acum, nu abia la
            // deploy (B2, F-C6 din auditul 2026-11-22)
            modul::verifica_text_final(&rand.obiect, &rand.tip, &text)
                .map_err(|e| e.to_string())?;
            editari.pune(&rand, text, true);
            true
        }
    };
    if schimbat {
        editari.curata(&r.comparare.randuri, &r.comparare.baze);
        editari.in_sesiune(&mut sesiune);
        sesiune.salvata = acum();
        sesiune.adauga_baze(&r.comparare.baze);
        sesiuni.salveaza(&sesiune).map_err(|e| e.to_string())?;
    }
    // inainte de `--pe-server`, care poate dura: nimeni nu asteapta dupa el
    drop(lacat);

    let curent = editari.curent(&rand, &text_baza).to_string();
    // numerotate ca in editor: instructiunile consecutive care merg in acelasi
    // gol sunt o singura diferenta (`core::grupuri_diferente`)
    let (a, grupuri) = grupuri_editare(&text_sursa, &curent, uneste);
    let diferente: Vec<usize> = grupuri.iter().map(|g| g[0]).collect();
    let manual = editari.text_final(&rand).is_some_and(|t| t.manual);
    let editat = editari.text_final(&rand).is_some();
    // ce nu se inchide in textul final (etapa 26); baza neatinsa se compila
    let probleme = if editat {
        gmotion_core::structura::verifica(&curent)
    } else {
        Vec::new()
    };
    // si ce spune serverul, fara efecte, in forma care se deployeaza
    let server = if pe_server {
        let mut s = args.deschide()?;
        let setari = r.referinta.get(&rand.obiect).and_then(|o| o.setari);
        let cod = modul::aplica_alter(&curent, &rand.obiect);
        Some(
            s.verifica_cod(baza, &cod, setari)
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    if format == Format::Json {
        let lista_dif: Vec<serde_json::Value> = diferente
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                let d = &a.diff[b];
                serde_json::json!({
                    "nr": i + 1,
                    "tip": d.tip.eticheta(),
                    "sursa": d.stanga,
                    "baza": d.dreapta,
                    "instructiuni": grupuri[i].len(),
                })
            })
            .collect();
        return afisare::scrie_json(&serde_json::json!({
            "obiect": rand.obiect,
            "baza": baza,
            "editat": editat,
            "manual": manual,
            "diferente": lista_dif,
            "text_final": if editat { Some(curent.as_str()) } else { None },
            "probleme": probleme.iter().map(|p| serde_json::json!({
                "linie": p.linie,
                "text": p.to_string(),
            })).collect::<Vec<_>>(),
            "server": server,
        }))
        .map_err(|e| e.to_string());
    }
    if arata_final {
        scrie!("{curent}");
        return Ok(());
    }
    scrie!(
        "{} in {baza}: {}{}",
        rand.obiect,
        if editat {
            "text final salvat"
        } else {
            "needitat (textul bazei modificate)"
        },
        if manual { ", scris si de mana" } else { "" }
    );
    // `scrie!`, nu `println!`: panica pe o teava inchisa (K-CLI-08); si fara
    // caractere de control, ca restul iesirii: textul si mesajul serverului
    // vin din baza
    for p in &probleme {
        scrie!(
            "Atentie: textul final nu se mai compileaza: {}.",
            afisare::fara_control(&p.to_string())
        );
    }
    if let Some(v) = &server {
        for (ce, m) in [("sintaxa", &v.sintaxa), ("compilarea", &v.compilare)] {
            match m {
                None => scrie!("Serverul, {ce}: fara erori."),
                Some(m) => scrie!(
                    "Serverul, {ce}: eroarea {} la linia {}: {}",
                    m.numar,
                    m.linie,
                    afisare::fara_control(&m.mesaj)
                ),
            }
        }
    }
    if diferente.is_empty() {
        scrie!("Nicio diferenta ramasa fata de {referinta}.");
    }
    for (i, &b) in diferente.iter().enumerate() {
        let d = &a.diff[b];
        // caracterele de control din definitii (ESC, de exemplu) nu ajung
        // brute in terminal, ca la `diferente` (auditul 2026-11-22)
        let prima = |t: &Option<String>| {
            afisare::fara_control(
                &t.as_deref()
                    .and_then(|t| t.lines().next())
                    .unwrap_or("—")
                    .chars()
                    .take(70)
                    .collect::<String>(),
            )
        };
        scrie!(
            "  {:>3}. {:<9} martor:     {}\n       {:<9} modificata: {}",
            i + 1,
            d.tip.eticheta(),
            prima(&d.stanga),
            "",
            prima(&d.dreapta)
        );
    }
    Ok(())
}

pub fn export(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    iesire: Option<PathBuf>,
    format: Format,
) -> Result<(), String> {
    let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
    let referinta = r.comparare.referinta.as_str();
    if r.comparare.randuri.is_empty() {
        return Err("[GM-CLI-006] nimic de exportat: bazele sunt identice cu martorul".into());
    }
    let cale =
        iesire.unwrap_or_else(|| PathBuf::from(format!("gmotion_export_{}.csv", acum_compact())));
    nu_e_intrarea(args, &cale)?;
    // starea de revizuire vine din sesiune: altfel „Rezolvat" si „Omis" ies
    // mereu NU, iar exportul minte despre munca facuta (F-C2 din auditul QA)
    let (revizuire, _) = salvate(args, referinta)?;
    let n = modul::scrie_csv(&cale, &r.comparare.randuri, |i| {
        r.comparare
            .randuri
            .get(i)
            .map_or_else(modul::Stare::default, |rand| modul::Stare {
                rezolvat: revizuire.e_revizuit(rand),
                omis: revizuire.e_omis(rand),
            })
    })
    .map_err(|e| e.to_string())?;
    format.progres(&format!("Scris {} ({n} randuri).", cale.display()));
    if format == Format::Json {
        afisare::scrie_json(&serde_json::json!({
            "cale": cale.display().to_string(),
            "randuri": n,
        }))
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Planul din compararea de acum: randurile alese (toate, sau `--doar`).
fn plan_din(args: &ArgumenteSursa, r: &Rulare, doar: Option<&str>) -> Result<modul::Plan, String> {
    // `--doar` cu un nume care nu e in comparare (gresit, sau identic) era
    // ignorat tacut, iar majusculele conteaza in mod gresit: colatia SQL
    // Server nu le deosebeste (F-C4)
    let filtru = match doar.map(|d| lista(d).iter().map(|x| obiect_cerut(x)).collect::<Vec<_>>()) {
        Some(nume) => {
            let necunoscute: Vec<&String> = nume
                .iter()
                .filter(|n| {
                    !r.comparare
                        .randuri
                        .iter()
                        .any(|x| acelasi_nume(&x.obiect, n))
                })
                .collect();
            if !necunoscute.is_empty() {
                return Err(format!(
                    "[GM-CLI-005] --doar: {} nu sunt in comparare (nu exista, sau sunt identice cu martorul)",
                    necunoscute
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            Some(nume)
        }
        None => None,
    };
    // ce s-a omis (in fereastra sau cu `revizuire --omite`) nu intra in deploy,
    // ca in v3.4; cu `--doar` se poate cere totusi explicit
    let (omise, editari) = salvate(args, &r.comparare.referinta)?;
    // amprenta textelor finale intra in plan: `deploy --plan` le verifica
    let texte = editari.pentru_deploy(&r.comparare.randuri);
    Ok(modul::Plan::din_comparare(
        &r.comparare,
        &r.referinta,
        &r.altele,
        |rand| match &filtru {
            Some(f) => f.iter().any(|x| acelasi_nume(x, &rand.obiect)),
            None => !omise.e_omis(rand),
        },
        &acum(),
    )
    .cu_texte_finale(&texte))
}

/// Dupa un deploy scris: obiectele din plan se tin minte ca deployate, cu
/// amprenta de acum. Fereastra arata coloana „Deploy" din aceeasi stare, deci
/// un deploy facut din `cli` se vede si acolo.
///
/// Nu opreste deploy-ul daca sesiunea nu se poate salva: scripturile sunt deja
/// pe disc, iar pierderea e doar a marcajului.
fn marcheaza_deployatele(
    args: &ArgumenteSursa,
    referinta: &str,
    plan: &modul::Plan,
    randuri: &[modul::Rand],
) {
    let Ok(sesiuni) = gmotion_platforma::Sesiuni::pentru_modul(modul::NUME) else {
        return;
    };
    let Ok((_lacat, mut sesiune)) = sesiune_sau_noua(&sesiuni, args, referinta) else {
        return;
    };
    let mut revizuire = modul::Revizuire::din_sesiune(&sesiune);
    let mut marcate = 0;
    // index o data, nu `find` pe toate randurile pentru fiecare pas (P6)
    let index: std::collections::HashMap<(&str, &str), &modul::Rand> = randuri
        .iter()
        .map(|r| ((r.baza.as_str(), r.obiect.as_str()), r))
        .collect();
    for pas in &plan.pasi {
        if let Some(rand) = index.get(&(pas.baza.as_str(), pas.obiect.as_str())) {
            revizuire.marcheaza_deployat(rand);
            marcate += 1;
        }
    }
    if marcate == 0 {
        return;
    }
    revizuire.in_sesiune(&mut sesiune);
    sesiune.salvata = acum();
    if let Err(e) = sesiuni.salveaza(&sesiune) {
        tracing::warn!(target: "gmotion::cli", eroare = %e, "marcajul de deploy nu s-a salvat");
    }
}

/// Revizuirea (cu omisele) si textele finale salvate pentru referinta.
///
/// Lipsa sesiunii da stari goale: deploy-ul merge si fara ea, cu codul din
/// referinta. O sesiune care **exista** dar nu se poate citi opreste comanda:
/// altfel obiectele omise ar ajunge in deploy si textele finale s-ar pierde,
/// fara niciun semn (B1 din `cercetare/audit-qa-2026-11-22.md`).
fn salvate(
    args: &ArgumenteSursa,
    referinta: &str,
) -> Result<(modul::Revizuire, modul::Editari), String> {
    let sesiuni =
        gmotion_platforma::Sesiuni::pentru_modul(modul::NUME).map_err(|e| e.to_string())?;
    let id = args.identitate()?;
    match sesiuni.incarca(&id, referinta).map_err(|e| e.to_string())? {
        None => Ok(Default::default()),
        // o parte a sesiunii care nu se citeste e eroare, nu stare goala:
        // goala, omisele intrau in deploy si apoi se stergeau de pe disc
        Some(s) => Ok((
            modul::Revizuire::din_sesiune_verificat(&s).map_err(|e| e.to_string())?,
            modul::Editari::din_sesiune_verificat(&s).map_err(|e| e.to_string())?,
        )),
    }
}

/// Deciziile salvate care nu mai sunt valabile pentru obiectele din plan:
/// omiteri ale unor obiecte schimbate de atunci, texte finale facute pe alta
/// versiune, sau (cu un plan vechi) obiecte omise dupa plan. Fiecare ar fi
/// schimbat tacut ce pleaca in baza (N4, N5 din auditul 2026-11-23).
fn decizii_cazute(
    plan: &modul::Plan,
    randuri: &[modul::Rand],
    revizuire: &modul::Revizuire,
    editari: &modul::Editari,
    plan_vechi: bool,
) -> Result<(), String> {
    let in_plan = |b: &str, o: &str| plan.pasi.iter().any(|p| p.baza == b && p.obiect == o);
    let mut lista: Vec<String> = Vec::new();
    for (b, o) in revizuire.omise_cazute(randuri) {
        if in_plan(&b, &o) {
            lista.push(format!("{o} pe {b} (omis, apoi schimbat)"));
        }
    }
    for (b, o) in editari.cazute(randuri) {
        if in_plan(&b, &o) {
            lista.push(format!("{o} pe {b} (text final facut pe alta versiune)"));
        }
    }
    // un plan facut acum (fara `--plan`) a sarit deja omisele, iar `--doar`
    // le poate cere explicit; doar unul vechi poate contine o omitere ulterioara
    for p in plan.pasi.iter().filter(|_| plan_vechi) {
        if randuri
            .iter()
            .any(|r| r.baza == p.baza && r.obiect == p.obiect && revizuire.e_omis(r))
        {
            lista.push(format!("{} pe {} (omis dupa plan)", p.obiect, p.baza));
        }
    }
    if lista.is_empty() {
        return Ok(());
    }
    Err(modul::Eroare::DecizieCazuta {
        lista: lista.join("; "),
    }
    .to_string())
}

/// Scrie planul de deploy, cu amprentele de acum, ca sa fie verificat de
/// `deploy --plan` inainte de a scrie ceva.
pub fn plan(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    doar: Option<&str>,
    iesire: Option<PathBuf>,
    format: Format,
) -> Result<(), String> {
    let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
    let referinta = r.comparare.referinta.as_str();
    let p = plan_din(args, &r, doar)?;
    if p.pasi.is_empty() {
        return Err(modul::Eroare::NimicDeDeployat.to_string());
    }
    // un plan scris peste decizii cazute le-ar ascunde de deploy-ul de mai tarziu
    let (revizuire, editari) = salvate(args, referinta)?;
    decizii_cazute(&p, &r.comparare.randuri, &revizuire, &editari, false)?;
    let cale = iesire.unwrap_or_else(|| PathBuf::from(format!("plan_{}.json", acum_compact())));
    let text = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
    nu_e_intrarea(args, &cale)?;
    gmotion_platforma::cai::scrie_atomic(&cale, text.as_bytes())
        .map_err(|e| format!("[GM-CLI-007] nu pot scrie {}: {e}", cale.display()))?;
    let amprenta = p.amprenta();
    format.progres(&format!(
        "Scris {} ({} pasi{}).\n\
         Amprenta planului: {amprenta}\n\
         Deploy-ul, cu verificarea ca planul e cel aprobat si ca baza n-a mai fost atinsa:\n  \
         gmotion deploy <SURSA> --referinta {referinta} --plan {} --amprenta {amprenta}",
        cale.display(),
        p.pasi.len(),
        if p.sarite > 0 {
            format!(", {} sarite", p.sarite)
        } else {
            String::new()
        },
        cale.display()
    ));
    if format == Format::Json {
        return afisare::scrie_json(&p).map_err(|e| e.to_string());
    }
    Ok(())
}

/// Cel mai mare plan citit de `deploy --plan`: unul cu mii de pasi are cativa
/// MB.
const LIMITA_PLAN: u64 = 64 * 1024 * 1024;

#[allow(clippy::too_many_arguments)]
pub fn deploy(
    args: &ArgumenteSursa,
    referinta: &str,
    baze_cerute: Option<&str>,
    director: Option<PathBuf>,
    mod_impartire: modul::ModImpartire,
    doar: Option<&str>,
    plan_aprobat: Option<(&Path, Option<&str>)>,
    format: Format,
) -> Result<(), String> {
    let cale_plan = plan_aprobat.map(|(c, _)| c);
    // Cu `--plan`: bazele sunt cele din plan, iar ce se citeste acum e
    // verificat contra amprentelor de atunci. Fara: planul se face acum, din
    // ce tocmai s-a citit, deci garda e trivial adevarata.
    let (plan, r) = match cale_plan {
        Some(c) => {
            // fisier obisnuit si cu limita: un FIFO atarna, `/dev/zero` umple
            // memoria (K-CLI-05). Cu BOM sau UTF-16, cum il salveaza
            // PowerShell sau Notepad: acelasi decodor ca la instantaneu
            // (K-CLI-11)
            let text = gmotion_db::citeste_octeti(c, LIMITA_PLAN)
                .map_err(|e| e.to_string())
                .and_then(|o| gmotion_db::text_din_octeti(&o))
                .map_err(|e| format!("[GM-CLI-003] nu pot citi planul {}: {e}", c.display()))?;
            let plan: modul::Plan = serde_json::from_str(&text)
                .map_err(|e| format!("[GM-CLI-004] planul {} nu e valid: {e}", c.display()))?;
            // planul e cel aprobat, inainte de orice citire din baze
            plan.verifica_amprenta(plan_aprobat.and_then(|(_, a)| a))
                .map_err(|e| e.to_string())?;
            // fara majuscule, ca peste tot (K-CLI-15); mai departe, numele
            // exact din plan
            if !acelasi_nume(&plan.referinta, referinta) {
                return Err(format!(
                    "[GM-CLI-004] planul e facut cu martorul {:?}, nu {referinta:?}",
                    plan.referinta
                ));
            }
            let mut baze: Vec<&str> = plan.pasi.iter().map(|p| p.baza.as_str()).collect();
            baze.sort_unstable();
            baze.dedup();
            if baze.is_empty() {
                return Err(modul::Eroare::NimicDeDeployat.to_string());
            }
            let r = ruleaza_comparare(args, &plan.referinta, Some(&baze.join(",")), format)?;
            plan.verifica_sau_opreste(&r.referinta, &r.altele)
                .map_err(|e| e.to_string())?;
            (plan, r)
        }
        None => {
            let r = ruleaza_comparare(args, referinta, baze_cerute, format)?;
            (plan_din(args, &r, doar)?, r)
        }
    };

    let referinta = r.comparare.referinta.as_str();
    // textele finale facute in editor (sau cu `gmotion editare`), daca sunt
    // inca valabile pentru obiectele de acum
    let (revizuire, editari) = salvate(args, referinta)?;
    decizii_cazute(
        &plan,
        &r.comparare.randuri,
        &revizuire,
        &editari,
        cale_plan.is_some(),
    )?;
    let texte_finale = editari.pentru_deploy(&r.comparare.randuri);
    // cu `--plan`, textele finale trebuie sa fie cele de la plan: un text
    // schimbat dupa plan ar pleca in baza fara sa-l fi vazut cine a aprobat
    // planul (F-D5)
    if cale_plan.is_some() {
        let s = plan.verifica_texte(&texte_finale);
        if !s.is_empty() {
            return Err(modul::Eroare::BazaAtinsa {
                schimbari: s
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; "),
            }
            .to_string());
        }
    }
    let cu_text_final = plan
        .pasi
        .iter()
        .filter(|p| texte_finale.contains_key(&(p.baza.clone(), p.obiect.clone())))
        .count();
    if cu_text_final > 0 {
        format.progres(&format!(
            "{cu_text_final} obiecte se deployeaza cu textul final din editor, nu cu codul din martor."
        ));
    }
    let pe_baza = plan
        .de_deployat_cu_tinte(&r.referinta, &r.altele, &texte_finale)
        .map_err(|e| e.to_string())?;
    let revenire = plan.revenire(&r.referinta, &r.altele);
    let sarite = plan.sarite;

    let director = director.unwrap_or_else(|| {
        PathBuf::from(format!(
            "deploy_{}_{}",
            referinta.replace(|c: char| !c.is_ascii_alphanumeric(), "_"),
            acum_compact()
        ))
    });

    let raport = modul::deploy::scrie_cu_revenire(
        &director,
        referinta,
        &pe_baza,
        &revenire,
        mod_impartire,
        sarite,
        &acum(),
    )
    .map_err(|e| e.to_string())?;

    marcheaza_deployatele(args, referinta, &plan, &r.comparare.randuri);

    // abia dupa scriere: inainte, mesajul aparea si cand deploy-ul cadea
    // apoi pe o verificare de mai jos (GM-MOD-013, K-CLI-17)
    if cale_plan.is_some() {
        format.progres(&format!(
            "Baza modificata n-a mai fost atinsa: cele {} obiecte din plan (facut la {}) sunt exact cum erau.",
            plan.pasi.len(),
            plan.facut_la
        ));
    }

    format.progres(&format!(
        "Scris {} fisiere in {} ({} obiecte{}).\n\
         Revenirea, salvata inainte: {} fisiere in {}.",
        raport.fisiere.len(),
        raport.director.display(),
        raport.obiecte,
        if sarite > 0 {
            format!(
                ", {sarite} sarite - exista doar in baza modificata, sunt criptate sau sunt tabele"
            )
        } else {
            String::new()
        },
        raport.revenire.len(),
        raport.director.join("revenire").display(),
    ));
    for a in &raport.avertismente {
        format.progres(&format!("Atentie: {a}."));
    }
    if format == Format::Json {
        #[derive(serde::Serialize)]
        struct R {
            director: String,
            fisiere: Vec<String>,
            revenire: Vec<String>,
            obiecte: usize,
            sarite: usize,
            avertismente: Vec<String>,
        }
        let siruri = |v: &[PathBuf]| v.iter().map(|f| f.display().to_string()).collect();
        return afisare::scrie_json(&R {
            director: raport.director.display().to_string(),
            fisiere: siruri(&raport.fisiere),
            revenire: siruri(&raport.revenire),
            obiecte: raport.obiecte,
            sarite: raport.sarite,
            avertismente: raport.avertismente.iter().map(|a| a.to_string()).collect(),
        })
        .map_err(|e| e.to_string());
    }
    Ok(())
}

pub fn diferente(
    args: &ArgumenteSursa,
    referinta: &str,
    baza: &str,
    obiect: &str,
    format: Format,
) -> Result<(), String> {
    let mut s = args.deschide()?;
    // aceeasi potrivire a numelor ca in celelalte comenzi (K-CLI-15)
    let disponibile = s.baze().map_err(|e| e.to_string())?;
    let referinta = baza_ceruta(&disponibile, referinta).unwrap_or_else(|| referinta.to_string());
    let baza = baza_ceruta(&disponibile, baza).unwrap_or_else(|| baza.to_string());
    let (referinta, baza) = (referinta.as_str(), baza.as_str());
    let obiect = obiect_cerut(obiect);
    let obiect = obiect.as_str();
    let ref_ob = s.obiecte(referinta).map_err(|e| e.to_string())?;
    let cur_ob = s.obiecte(baza).map_err(|e| e.to_string())?;
    // exact, apoi fara majuscule, ca la `editare` (auditul 2026-11-23)
    let gaseste = |v: &[gmotion_db::Obiect]| {
        v.iter()
            .find(|o| o.id() == obiect)
            .or_else(|| v.iter().find(|o| acelasi_nume(&o.id(), obiect)))
            .cloned()
    };

    // un obiect dintr-o singura parte se arata si el, cu cealalta parte
    // goala: tot codul adaugat sau sters, ca in editor (F-A9)
    let (r, c) = (gaseste(&ref_ob), gaseste(&cur_ob));
    if r.is_none() && c.is_none() {
        return Err(format!(
            "[GM-CLI-005] obiectul {obiect:?} nu exista in niciuna din baze ({referinta}, {baza})"
        ));
    }
    let afisare = |o: Option<gmotion_db::Obiect>| {
        o.map(|o| gmotion_core::pregateste_afisare(&o.definitie))
            .unwrap_or_default()
    };
    let text_ref = afisare(r);
    let text_tinta = afisare(c);
    let (d, rezumat) = modul::diferente_obiect(&text_ref, &text_tinta);
    let plasari = modul::plasari_obiect(&text_ref, &text_tinta);

    match format {
        Format::Json => {
            #[derive(serde::Serialize)]
            struct D<'a> {
                obiect: &'a str,
                referinta: &'a str,
                baza: &'a str,
                rezumat: &'a str,
                randuri: &'a [modul::Diferenta],
                plasare: &'a [modul::Plasare],
            }
            afisare::scrie_json(&D {
                obiect,
                referinta,
                baza,
                rezumat: &rezumat,
                randuri: &d,
                plasare: &plasari,
            })
            .map_err(|e| e.to_string())
        }
        Format::Text => {
            use std::io::IsTerminal;
            let culori = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
            let aliniere = gmotion_core::aliniaza(&text_ref, &text_tinta);
            let (linii, locuri) = text_diferente(&aliniere, culori);
            scrie!(
                "{}",
                afisare::fara_control(&format!("{obiect}: {referinta} -> {baza}"))
            );
            scrie!("{rezumat}");
            if !locuri.is_empty() {
                let lista: Vec<&str> = locuri.iter().take(20).map(String::as_str).collect();
                let rest = locuri.len().saturating_sub(20);
                scrie!(
                    "Diferente la liniile (martor/modificata): {}{}",
                    lista.join(", "),
                    if rest > 0 {
                        format!(" si inca {rest}")
                    } else {
                        String::new()
                    }
                );
            }
            if !plasari.is_empty() {
                scrie!();
                scrie!("Plasarea blocurilor din martor, adica ce face Aplica:");
                for p in &plasari {
                    let unde = if p.inlocuieste {
                        format!(
                            "inlocuieste blocul {} (linia {}), potrivire {:.2}%",
                            p.bloc_tinta + 1,
                            p.linie_tinta,
                            p.scor
                        )
                    } else if p.linie_tinta > 0 {
                        format!(
                            "fara corespondent: se insereaza inaintea liniei {}",
                            p.linie_tinta
                        )
                    } else {
                        "fara corespondent: se adauga la sfarsit".to_string()
                    };
                    let impreuna = if p.randuri_mutate.len() > 1 {
                        format!(" (cu {} blocuri)", p.randuri_mutate.len())
                    } else {
                        String::new()
                    };
                    scrie!("  linia {:>5} -> {unde}{impreuna}", p.linie_martor);
                }
            }
            scrie!();
            for linie in linii {
                scrie!("{linie}");
            }
            Ok(())
        }
    }
}

/// Textul lui `gmotion diferente`: tot obiectul, ca in editor, cu numerele de
/// linie din martor si din versiunea modificata, plus locurile diferentelor
/// (pentru rezumatul de sus).
///
/// Asezarea pe linii vine din `gmotion_core::aliniaza`, nu se recalculeaza
/// aici: o socoteala proprie a liniilor ar fi a doua implementare a aceleiasi
/// logici, adica exact felul in care au divergat motoarele din v3.4. Liniile
/// din interiorul unui bloc modificat sunt imperecheate intre ele, nu pe
/// pozitie.
///
/// Un rand modificat se arata cu **ambele** versiuni: `-` martorul, `+`
/// versiunea modificata. Bucatile schimbate se evidentiaza: pe terminal cu
/// culoare inversata, redirectat in fisier cu `[-...-]` / `{+...+}`, ca
/// `git diff --word-diff`.
fn text_diferente(a: &gmotion_core::Aliniere, culori: bool) -> (Vec<String>, Vec<String>) {
    const ROSU: &str = "\x1b[31m";
    const VERDE: &str = "\x1b[32m";
    const INVERS: &str = "\x1b[7m";
    const FARA_INVERS: &str = "\x1b[27m";
    const NORMAL: &str = "\x1b[0m";
    // Caracterele de control din cod (venit din baze) nu ajung pe terminal;
    // culorile se adauga abia dupa curatare.
    let curat = |s: &str| afisare::fara_control(s);

    // marcajele pe linii, calculate o data per bloc si parte
    /// Marcajele unui bloc, pe linii: `[stanga, dreapta]`, calculate la cerere.
    type MarcajeBloc = [Option<Vec<Vec<(usize, usize)>>>; 2];
    let mut marcaje: Vec<MarcajeBloc> = vec![[None, None]; a.diff.len()];

    let evidentiat = |text: &str, m: &[(usize, usize)], semn: char| -> String {
        let (deschis, inchis) = match (culori, semn) {
            (true, _) => (INVERS, FARA_INVERS),
            (false, '-') => ("[-", "-]"),
            (false, _) => ("{+", "+}"),
        };
        if m.is_empty() {
            return curat(text);
        }
        let caractere: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut poz = 0usize;
        for &(x, y) in m {
            let (x, y) = (x.min(caractere.len()), y.min(caractere.len()));
            if poz < x {
                out.push_str(&curat(&caractere[poz..x].iter().collect::<String>()));
            }
            out.push_str(deschis);
            out.push_str(&curat(&caractere[x..y].iter().collect::<String>()));
            out.push_str(inchis);
            poz = y;
        }
        if poz < caractere.len() {
            out.push_str(&curat(&caractere[poz..].iter().collect::<String>()));
        }
        out
    };

    let rand = |r: Option<usize>, t: Option<usize>, semn: char, text: &str| -> String {
        let nr = |n: Option<usize>| n.map_or("     ".to_string(), |n| format!("{n:>5}"));
        let culoare = match (culori, semn) {
            (true, '-') => ROSU,
            (true, '+') => VERDE,
            _ => "",
        };
        let sfarsit = if culoare.is_empty() { "" } else { NORMAL };
        format!("{} {} {culoare}{semn} {text}{sfarsit}", nr(r), nr(t))
    };

    // locurile diferentelor: prima linie a blocului, pe fiecare parte
    let mut locuri = Vec::new();
    for (b, d) in a.diff.iter().enumerate() {
        if d.tip == gmotion_core::TipDiferenta::Egal {
            continue;
        }
        let ale_lui = a.randuri.iter().filter(|r| r.bloc == Some(b));
        let (mut st, mut dr) = (None, None);
        for r in ale_lui {
            st = st.or(r.stanga.as_ref().map(|l| l.nr));
            dr = dr.or(r.dreapta.as_ref().map(|l| l.nr));
        }
        let text = |n: Option<usize>| n.map_or("-".to_string(), |n| n.to_string());
        locuri.push(format!("{}/{}", text(st), text(dr)));
    }

    let mut linii = Vec::new();
    for r in &a.randuri {
        let mut marcaj = |parte: usize, indice: Option<usize>| -> Vec<(usize, usize)> {
            // o linie ignorata la comparare (goala sau numai comentariu) n-are
            // ce sa aiba marcat: normalizarea oricum n-o vede, deci marcajul ar
            // spune „asta s-a schimbat" despre ceva ce motorul nu numara
            let (Some(b), Some(i)) = (r.bloc, indice.filter(|_| !r.ignorata)) else {
                return Vec::new();
            };
            let cache = &mut marcaje[b][parte];
            let m = cache.get_or_insert_with(|| {
                let seg = if parte == 0 {
                    a.diff[b].seg_stanga.as_deref()
                } else {
                    a.diff[b].seg_dreapta.as_deref()
                };
                seg.map(gmotion_core::diff::marcaje_pe_linii)
                    .unwrap_or_default()
            });
            m.get(i).cloned().unwrap_or_default()
        };

        let m_st = marcaj(0, r.linie_in_bloc_stanga);
        let m_dr = marcaj(1, r.linie_in_bloc_dreapta);
        // doua linii imperecheate fara nimic marcat sunt aceeasi linie: se
        // arata o data, ca si context, chiar daca blocul din jur e modificat
        let nimic_schimbat =
            r.stanga.is_some() && r.dreapta.is_some() && m_st.is_empty() && m_dr.is_empty();
        if r.tip == gmotion_core::TipDiferenta::Egal || nimic_schimbat {
            let text = r
                .dreapta
                .as_ref()
                .or(r.stanga.as_ref())
                .map(|l| l.text.as_str())
                .unwrap_or("");
            linii.push(rand(
                r.stanga.as_ref().map(|l| l.nr),
                r.dreapta.as_ref().map(|l| l.nr),
                ' ',
                &curat(text),
            ));
            continue;
        }
        if let Some(l) = r.stanga.as_ref() {
            linii.push(rand(
                Some(l.nr),
                None,
                '-',
                &evidentiat(&l.text, &m_st, '-'),
            ));
        }
        if let Some(l) = r.dreapta.as_ref() {
            linii.push(rand(
                None,
                Some(l.nr),
                '+',
                &evidentiat(&l.text, &m_dr, '+'),
            ));
        }
    }

    (linii, locuri)
}

/// `gmotion actualizare`: ce ruleaza, ce e publicat, si inlocuirea.
pub fn actualizare(
    doar_verifica: bool,
    forteaza: bool,
    director: Option<&Path>,
    format: Format,
) -> Result<(), String> {
    use gmotion_platforma::actualizare as act;

    let exe = std::env::current_exe()
        .map_err(|e| format!("[GM-PLAT-015] nu stiu unde e acest program: {e}"))?;
    let nume_exe = exe
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("[GM-PLAT-015] numele acestui program nu e text")?
        .to_string();
    let director = match director {
        Some(d) => d.to_path_buf(),
        None => exe
            .parent()
            .map(Path::to_path_buf)
            .ok_or("[GM-PLAT-015] programul nu are director")?,
    };

    let curenta = act::versiune_curenta();
    let baza = act::url_baza().map_err(|e| e.to_string())?;
    let m = act::citeste_manifest(&act::Https, &baza).map_err(|e| e.to_string())?;
    let verdict = act::compara(&curenta, &m);
    let (cod_verdict, explicatie) = match &verdict {
        act::Verdict::LaZi => ("la_zi", "rulezi ultima versiune publicata".to_string()),
        act::Verdict::Noua(_) => ("noua", "exista o versiune mai noua".to_string()),
        act::Verdict::MaiNouaDecatPublicata(_) => (
            "mai_noua_decat_publicata",
            "rulezi o versiune mai noua decat cea publicata; nu se coboara (--forteaza ca sa o iei totusi)".to_string(),
        ),
        act::Verdict::Local(_) => (
            "local",
            "binar compilat local, nu se stie din ce commit (--forteaza ca sa-l inlocuiesti cu cel publicat)".to_string(),
        ),
    };
    let de_aplicat = !doar_verifica
        && match verdict {
            act::Verdict::Noua(_) => true,
            act::Verdict::LaZi => false,
            act::Verdict::MaiNouaDecatPublicata(_) | act::Verdict::Local(_) => forteaza,
        };

    let inlocuite = if de_aplicat {
        format.progres(&format!("Descarc {} ({})...", m.afisata(), m.data));
        act::curata(
            &director,
            &m.fisiere.keys().map(String::as_str).collect::<Vec<_>>(),
        );
        act::aplica(&act::Https, &baza, &m, &director, &nume_exe)
            .map_err(|e| e.to_string())?
            .fisiere
    } else {
        Vec::new()
    };

    #[derive(serde::Serialize)]
    struct R<'a> {
        versiune: String,
        publicata: &'a act::Manifest,
        sursa: &'a str,
        verdict: &'a str,
        inlocuite: Vec<String>,
    }
    let r = R {
        versiune: curenta.text(),
        publicata: &m,
        sursa: &baza,
        verdict: cod_verdict,
        inlocuite: inlocuite.iter().map(|c| c.display().to_string()).collect(),
    };
    match format {
        Format::Json => afisare::scrie_json(&r).map_err(|e| e.to_string()),
        Format::Text => {
            scrie!("Ruleaza            : GMotion {}", r.versiune);
            scrie!(
                "Publicata          : {} ({}, {}, {}) {}",
                m.afisata(),
                m.commit_scurt(),
                m.branch,
                m.data,
                m.mesaj
            );
            scrie!("Verdict            : {explicatie}");
            if de_aplicat {
                for c in &r.inlocuite {
                    scrie!("Inlocuit           : {c}");
                }
                scrie!("Gata. Porneste din nou programul ca sa rulezi versiunea noua.");
            } else if cod_verdict == "noua" {
                scrie!("Ruleaza `gmotion actualizare` ca sa o iei.");
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    #[test]
    fn potrivirea_exacta_bate_potrivirea_fara_majuscule() {
        let rand = |o: &str| modul::Rand {
            id: 0,
            obiect: o.into(),
            baza: "B".into(),
            scor: None,
            rezumat: String::new(),
            tip: "P".into(),
            categorie: modul::Categorie::Diferit,
            hash_referinta: None,
            hash_curent: None,
            modificat: None,
            creat: None,
            exacta_curent: None,
            schimbat: None,
        };
        let r = [rand("dbo.p1"), rand("dbo.P1")];
        let p: Vec<&str> = potrivite(&r, "dbo.P1")
            .iter()
            .map(|x| x.obiect.as_str())
            .collect();
        assert_eq!(p, ["dbo.P1"], "doar cel exact");
        assert_eq!(potrivite(&r, "DBO.P2").len(), 0);
        assert_eq!(
            potrivite(&r[..1], "DBO.P1").len(),
            1,
            "fara exact, fara majuscule"
        );
    }

    #[test]
    fn parantezele_lui_ssms_si_majusculele_bazelor() {
        assert_eq!(obiect_cerut("[dbo].[pClienti]"), "dbo.pClienti");
        assert_eq!(obiect_cerut(" dbo.[a]]b] "), "dbo.a]b");
        assert_eq!(obiect_cerut("dbo.p"), "dbo.p");
        let d = [
            "Referinta".to_string(),
            "Client1".into(),
            "a".into(),
            "A".into(),
        ];
        assert_eq!(baza_ceruta(&d, "referinta").as_deref(), Some("Referinta"));
        assert_eq!(baza_ceruta(&d, "A").as_deref(), Some("A"), "exact intai");
        assert_eq!(baza_ceruta(&d, "nu"), None);
        let d = ["a".to_string(), "A".into()];
        assert_eq!(baza_ceruta(&d, "a").as_deref(), Some("a"));
        let d = ["Ab".to_string(), "AB".into()];
        assert_eq!(baza_ceruta(&d, "ab"), None, "ambiguu: cere numele exact");
    }

    #[test]
    fn numele_se_potrivesc_fara_majuscule_si_dincolo_de_ascii() {
        assert!(acelasi_nume("dbo.pA", "DBO.PA"));
        assert!(acelasi_nume("dbo.p\u{218}tergere", "dbo.p\u{219}tergere"));
        assert!(!acelasi_nume("dbo.pA", "dbo.pB"));
    }

    #[test]
    fn randul_modificat_arata_ambele_versiuni_si_ce_s_a_schimbat() {
        let a = "SELECT 1\n\nSELECT dbo.ResStr('nu s-au gasit detalii') + x";
        let b = "SELECT 1\n\nEXEC p\n\nSELECT dbo.ResStr('Nu s-au gasit detalii') + x";
        let aliniere = gmotion_core::aliniaza(a, b);
        let (linii, locuri) = text_diferente(&aliniere, false);
        let vechi = linii
            .iter()
            .find(|l| l.contains("- SELECT dbo"))
            .expect("versiunea veche");
        let noua = linii
            .iter()
            .find(|l| l.contains("+ SELECT dbo"))
            .expect("versiunea noua");
        assert!(vechi.contains("[-nu-]"), "{vechi}");
        assert!(noua.contains("{+Nu+}"), "{noua}");
        // numerele de linie: referinta are 3 linii, tinta 5
        assert!(vechi.trim_start().starts_with('3'), "{vechi}");
        assert!(noua.trim_start().starts_with('5'), "{noua}");
        assert!(linii.iter().any(|l| l.contains("+ EXEC p")));
        assert_eq!(locuri, ["-/3", "3/5"], "{linii:#?}");
        assert!(
            !linii.iter().any(|l| l.contains('\u{1b}')),
            "fara culori cand nu se cer"
        );
        // tot obiectul, inclusiv linia goala dintre blocuri, fiecare o data
        assert_eq!(linii.iter().filter(|l| l.contains("SELECT 1")).count(), 1);
        // linia goala 2 din referinta corespunde liniei goale 4 din tinta; linia
        // goala 2 din tinta e inaintea lui EXEC p, adaugat
        assert!(linii.iter().any(|l| l.trim() == "2     4"), "{linii:#?}");
        assert!(linii.iter().any(|l| l.trim() == "2"), "{linii:#?}");
        assert_eq!(linii.len(), 6, "{linii:#?}");
        let (cu_culori, _) = text_diferente(&aliniere, true);
        assert!(
            cu_culori.iter().any(|l| l.contains("\u{1b}[7mNu")),
            "{cu_culori:#?}"
        );
    }
}
