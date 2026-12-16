//! Planul de deploy din fereastra: ce s-a pus „in plan", garda „baza n-a mai
//! fost atinsa" si scrierea scripturilor, cu revenirea salvata inainte.
//!
//! **Se strica astfel:** se scrie altceva decat ce s-a ales, se scrie fara
//! garda (sau dupa o garda veche), ori pasii afisati nu sunt in ordinea din
//! script. Toate trei se decid aici, fara Slint, cu aceleasi functii ca
//! `gmotion deploy --plan` (`diff-obiecte::plan`), nu cu o a doua
//! implementare.

use std::path::Path;

use gmotion_modul_diff_obiecte::{self as modul, Baza, ModImpartire, Plan, Raport};

use crate::rutare::Aplicatie;

/// Un pas, cum se arata: operatia, obiectul, tipul, in ordinea din script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasAfisat {
    /// `false` = obiectul nu exista in baza: deploy-ul il creeaza.
    pub exista_in_baza: bool,
    /// Baza in care se scrie. Cand planul acopera mai multe, randul trebuie
    /// sa spuna care — altfel „scoate din plan" ar scoate obiectul din toate.
    pub baza: String,
    pub obiect: String,
    pub tip: String,
}

/// Ce a spus garda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Garda {
    /// Inca nu s-a verificat; scrierea nu e permisa.
    Neverificata,
    /// Recitirea ruleaza pe alt fir; scrierea nu e permisa nici acum.
    SeVerifica,
    /// Obiectele din plan sunt exact cum erau la comparare.
    Ok { la: String },
    /// Ceva s-a schimbat de la comparare; fiecare schimbare pe nume.
    Schimbata(Vec<String>),
    /// Recitirea n-a mers (conexiune, instantaneu lipsa).
    Eroare(String),
}

/// Starea ecranului de deploy, de la deschidere pana la scriere.
pub struct StareDeploy {
    pub plan: Plan,
    pub garda: Garda,
    pub impartire: ModImpartire,
    /// Rezultatul scrierii: raportul, sau de ce n-a mers.
    pub rezultat: Option<Result<Raport, EroareScriere>>,
    /// Obiectele recitite la verificare (referinta, si fiecare baza tinta):
    /// din ele se scrie, nu din cele de la comparare.
    recitite: Option<(Baza, Vec<(String, Baza)>)>,
    /// Decizii salvate care nu mai sunt valabile (N4, N5): garda le arata ca
    /// schimbari si nu lasa scrierea.
    pub decizii_cazute: Vec<String>,
    /// `(baza, obiect)` gasite schimbate de ultima garda: randul lor spune
    /// „schimbat".
    pub schimbate: std::collections::BTreeSet<(String, String)>,
}

impl StareDeploy {
    pub fn nou(plan: Plan) -> Self {
        StareDeploy {
            plan,
            garda: Garda::Neverificata,
            impartire: ModImpartire::default(),
            rezultat: None,
            recitite: None,
            decizii_cazute: Vec::new(),
            schimbate: Default::default(),
        }
    }

    /// Pasii, in ordinea in care ajung in script (dependentele intai), pe
    /// codul din `sursa`.
    pub fn pasi_in_ordine(&self, sursa: &Baza) -> Vec<PasAfisat> {
        let Ok(pe_baza) = self.plan.de_deployat(sursa) else {
            // un obiect a disparut din sursa: ordinea din plan, garda il va spune
            return self
                .plan
                .pasi
                .iter()
                .map(|p| PasAfisat {
                    exista_in_baza: p.tinta.is_some(),
                    baza: p.baza.clone(),
                    obiect: p.obiect.clone(),
                    tip: p.tip.clone(),
                })
                .collect();
        };
        let mut out = Vec::new();
        let revenire = self.revenirea();
        for (baza, obiecte) in pe_baza.iter() {
            let in_tinta = modul::deploy::refacute(revenire.as_ref(), baza);
            for i in modul::deploy::ordine_dupa_dependente(obiecte, &in_tinta) {
                let o = &obiecte[i];
                let exista = self
                    .plan
                    .pasi
                    .iter()
                    .find(|p| &p.baza == baza && p.obiect == o.obiect)
                    .is_some_and(|p| p.tinta.is_some());
                out.push(PasAfisat {
                    exista_in_baza: exista,
                    baza: baza.clone(),
                    obiect: o.obiect.clone(),
                    tip: o.tip.clone(),
                });
            }
        }
        out
    }

    /// Garda, pe obiectele recitite acum. Le tine minte: din ele se scrie.
    pub fn aplica_verificarea(&mut self, referinta: Baza, tinte: Vec<(String, Baza)>, la: &str) {
        let gasite = self.plan.verifica(&referinta, &tinte);
        self.schimbate = gasite
            .iter()
            .map(|s| (s.baza.clone(), s.obiect.clone()))
            .collect();
        let mut schimbari: Vec<String> = gasite.iter().map(ToString::to_string).collect();
        schimbari.extend(self.decizii_cazute.iter().cloned());
        self.rezultat = None;
        if schimbari.is_empty() {
            self.garda = Garda::Ok { la: la.to_string() };
            self.recitite = Some((referinta, tinte));
        } else {
            self.garda = Garda::Schimbata(schimbari);
            self.recitite = None;
        }
    }

    /// Ce s-ar scrie acum, pe baze: din obiectele recitite dupa garda (exact
    /// ce scrie [`StareDeploy::scrie`]), altfel din cele de la comparare
    /// (`sursa`, `tinte`). Si inainte de garda trece prin filtrul „pastreaza
    /// tinta": altfel ecranul arata un pas pe care scrierea nu-l face.
    pub fn de_scris(
        &self,
        sursa: &Baza,
        tinte: &[(String, Baza)],
        texte_finale: &std::collections::BTreeMap<(String, String), String>,
    ) -> modul::Rezultat<std::collections::BTreeMap<String, Vec<modul::DeDeployat>>> {
        match &self.recitite {
            Some((referinta, altele)) => {
                self.plan
                    .de_deployat_cu_tinte(referinta, altele, texte_finale)
            }
            None => self.plan.de_deployat_cu_tinte(sursa, tinte, texte_finale),
        }
    }

    /// Revenirea, pe baze, din tintele recitite; `None` inainte de garda:
    /// revenirea se scrie din ce e in baza atunci, nu la comparare.
    pub fn revenirea(&self) -> Option<std::collections::BTreeMap<String, Vec<modul::PasRevenire>>> {
        self.recitite
            .as_ref()
            .map(|(referinta, altele)| self.plan.revenire(referinta, altele))
    }

    /// Recitirea a pornit pe alt fir.
    pub fn verificarea_a_pornit(&mut self) {
        self.garda = Garda::SeVerifica;
        self.recitite = None;
    }

    /// Recitirea a esuat: scrierea ramane blocata.
    pub fn verificare_esuata(&mut self, motiv: String) {
        self.garda = Garda::Eroare(motiv);
        self.recitite = None;
    }

    /// Se poate scrie doar dupa o garda trecuta si inainte de o scriere reusita.
    pub fn poate_scrie(&self) -> bool {
        matches!(self.garda, Garda::Ok { .. })
            && self.recitite.is_some()
            && !self.plan.pasi.is_empty()
            && !matches!(self.rezultat, Some(Ok(_)))
    }

    /// Scrie scripturile si, inainte, revenirea, din obiectele recitite.
    ///
    /// `texte_finale` se dau **la scriere**, nu la deschiderea planului: un
    /// instantaneu tinut aici ar fi cel de la prima deschidere, si editorul ar
    /// arata altceva decat ce pleaca in baza (C1 din auditul QA).
    pub fn scrie(
        &mut self,
        director: &Path,
        acum: &str,
        texte_finale: &std::collections::BTreeMap<(String, String), String>,
    ) {
        let Some((referinta, altele)) = self.recitite.as_ref().filter(|_| self.poate_scrie())
        else {
            self.rezultat = Some(Err(EroareScriere::FaraGarda));
            return;
        };
        let altele = altele.clone();
        let r = self
            .plan
            .de_deployat_cu_tinte(referinta, &altele, texte_finale)
            .and_then(|pe_baza| {
                let revenire = self.plan.revenire(referinta, &altele);
                modul::deploy::scrie_cu_revenire(
                    director,
                    &self.plan.referinta,
                    &pe_baza,
                    &revenire,
                    self.impartire,
                    self.plan.sarite,
                    acum,
                )
            })
            .map_err(|e| EroareScriere::Modul {
                ro: e.to_string(),
                en: e.mesaj_in(gmotion_core::Limba::Engleza),
            });
        if let Err(EroareScriere::Modul { ro, .. }) = &r {
            tracing::warn!(target: "gmotion::app", eroare = %ro, "deploy-ul nu s-a scris");
        }
        self.rezultat = Some(r);
    }

    /// Modul de impartire s-a schimbat: un rezultat vechi nu mai e al lui.
    ///
    /// Dupa o scriere, o a doua cere **o noua verificare**: intre timp baza
    /// poate sa se fi schimbat, iar garda de atunci ar fi autorizat-o fara sa
    /// recitesca nimic (F-A10 din auditul QA).
    pub fn alege_impartirea(&mut self, m: ModImpartire) {
        if m != self.impartire {
            self.impartire = m;
            if matches!(self.rezultat, Some(Ok(_))) {
                self.rezultat = None;
                self.garda = Garda::Neverificata;
                self.recitite = None;
            }
        }
    }
}

/// De ce depinde planul deschis: ce e „in plan", textele finale din editor si
/// **care** comparare l-a produs.
///
/// Exista fiindca planul si garda se refoloseau cat timp multimea „in plan"
/// nu se schimba: o editare intre doua deschideri ajungea in script cu textul
/// vechi (C1), iar o recomparare lasa in urma o garda „Ok" data pe obiecte
/// recitite demult (C2).
///
/// O stare noua de care depinde planul intra si aici; lasata afara, se
/// intoarce C1/C2: scriere cu text vechi sau cu garda mostenita de la alta
/// comparare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cheie {
    alese: Vec<(String, String)>,
    texte: String,
    comparare: u64,
}

impl Cheie {
    /// Cheia starii de acum.
    pub fn a_aplicatiei(app: &Aplicatie) -> Cheie {
        Cheie {
            alese: app.lista().in_plan(),
            texte: app.amprenta_texte_finale(),
            comparare: app.id_comparare(),
        }
    }
}

/// Planul de deploy deschis, legat de cheia lui.
pub struct Deschis {
    pub cheie: Cheie,
    pub stare: StareDeploy,
    /// Directorul in care se va scrie, ales o data la deschidere: ecranul
    /// il arata, scrierea il foloseste. Inainte fiecare desenare calcula
    /// altul (marcaj pe secunda), deci ecranul arata alt director decat cel
    /// scris (auditul 2026-11-23).
    pub director: std::path::PathBuf,
}

/// Se asigura ca planul deschis e al starii de acum; altfel il reface de la
/// zero — deci **si fara garda**, care nu se poate mosteni.
///
/// `referinta` e numele bazei sursa, `acum` momentul compararii pe care se
/// sprijina planul.
pub fn asigura_planul(
    deschis: &mut Option<Deschis>,
    app: &Aplicatie,
    referinta: &str,
    acum: &str,
    director: impl FnOnce() -> std::path::PathBuf,
) {
    let cheie = Cheie::a_aplicatiei(app);
    if deschis.as_ref().is_some_and(|d| d.cheie == cheie) {
        return;
    }
    let plan = app.plan(referinta, acum);
    let mut stare = StareDeploy::nou(plan);
    // Modul de impartire e o preferinta de interfata, nu o parte a planului:
    // scoteai un obiect din plan de pe ecranul de deploy si „Un fisier per
    // obiect" sarea inapoi la „Un fisier per baza" (C-S5 din auditul
    // 2026-11-23). Garda si rezultatul **se** refac, corect (C1/C2).
    if let Some(d) = deschis.as_ref() {
        stare.impartire = d.stare.impartire;
    }
    stare.decizii_cazute = app.decizii_cazute(&stare.plan);
    *deschis = Some(Deschis {
        cheie,
        stare,
        director: director(),
    });
}

/// Modul de impartire dupa pozitia din ecran (0 per baza, 1 unul, 2 per
/// obiect, 3 cate `cate`), si invers.
pub fn impartire_din(i: i32, cate: usize) -> ModImpartire {
    match i {
        1 => ModImpartire::Unul,
        2 => ModImpartire::PerObiect,
        3 => ModImpartire::CateN(cate.max(1)),
        _ => ModImpartire::PerBaza,
    }
}

pub fn pozitia_impartirii(m: ModImpartire) -> i32 {
    match m {
        ModImpartire::PerBaza => 0,
        ModImpartire::Unul => 1,
        ModImpartire::PerObiect => 2,
        ModImpartire::CateN(_) => 3,
    }
}

/// De ce n-a iesit scrierea. Nu un `String`: textul se face la desenare, in
/// limba ferestrei — „verifica intai ca baza n-a mai fost atinsa" ajungea pe
/// un ecran in engleza asa cum era (auditul 2026-11-23).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EroareScriere {
    /// Nu s-a cerut inca verificarea bazei, sau planul e gol.
    FaraGarda,
    /// Eroare venita din modul, cu codul ei `GM-MOD-*`, in ambele limbi:
    /// textul se alege la desenare (K-UI-11).
    Modul { ro: String, en: String },
}

impl EroareScriere {
    pub fn text(&self, l: gmotion_core::Limba) -> String {
        match self {
            EroareScriere::FaraGarda => l
                .alege(
                    "verifica intai ca baza n-a mai fost atinsa",
                    "check first that the database has not been touched",
                )
                .to_string(),
            EroareScriere::Modul { ro, en } => l.alege(ro, en).to_string(),
        }
    }
}

/// Ce se deseneaza pe ecranul de deploy, din starea lui.
///
/// `sursa` si `tinte` sunt bazele de la comparare (pentru `+N -M`),
/// `texte_finale` cele din editor: scriptul aratat pe fiecare pas e blocul
/// care s-ar scrie, din acelasi motor (`diff-obiecte::deploy::text_pas`).
pub fn ecran(
    st: &StareDeploy,
    sursa: &Baza,
    tinte: &[(String, Baza)],
    texte_finale: &std::collections::BTreeMap<(String, String), String>,
    director: &str,
    cate: usize,
    limba: gmotion_core::Limba,
) -> gmotion_fereastra::model_deploy::EcranDeploy {
    use gmotion_fereastra::model_deploy::{
        EcranDeploy, GardaDeploy, PasDeploy, RezultatDeploy, StarePas,
    };
    let de_scris = st.de_scris(sursa, tinte, texte_finale);
    let revenire = st.revenirea();
    // indexuri construite o data: altfel fiecare pas cauta liniar in plan, in
    // revenire si in tinte, deci ecranul e patratic in numarul de pasi
    // (audit viteza 2026-12-16, K-VIT-UI-5)
    let in_plan: std::collections::HashMap<(&str, &str), bool> = st
        .plan
        .pasi
        .iter()
        .map(|p| ((p.baza.as_str(), p.obiect.as_str()), p.tinta.is_some()))
        .collect();
    let finale: std::collections::HashMap<(&str, &str), &str> = texte_finale
        .iter()
        .map(|((b, o), t)| ((b.as_str(), o.as_str()), t.as_str()))
        .collect();
    let mut pasi: Vec<PasDeploy> = Vec::new();
    match &de_scris {
        Ok(pe_baza) => {
            for (baza, obiecte) in pe_baza {
                let din_revenire = revenire.as_ref().and_then(|r| r.get(baza));
                let revenire_pas: std::collections::HashMap<&str, &modul::PasRevenire> =
                    din_revenire
                        .map(|v| {
                            v.iter()
                                .map(|p| match p {
                                    modul::PasRevenire::Reface(x)
                                    | modul::PasRevenire::Sterge(x) => (x.obiect.as_str(), p),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                let tinta = tinte.iter().find(|(n, _)| n == baza).map(|(_, b)| b);
                let in_tinta = modul::deploy::refacute(revenire.as_ref(), baza);
                for i in modul::deploy::ordine_dupa_dependente(obiecte, &in_tinta) {
                    let o = &obiecte[i];
                    let exista = in_plan
                        .get(&(baza.as_str(), o.obiect.as_str()))
                        .copied()
                        .unwrap_or(false);
                    let text = modul::deploy::text_pas(o);
                    let stare = match modul::deploy::problema(o) {
                        Some(e) => problema_pas(&e, limba),
                        None => stare_garda(st, baza, &o.obiect),
                    };
                    let (linii_plus, linii_minus) = linii(sursa, tinta, &finale, baza, &o.obiect);
                    pasi.push(PasDeploy {
                        creeaza: !exista,
                        baza: baza.clone(),
                        obiect: o.obiect.clone(),
                        tip: o.tip.clone(),
                        linii_plus,
                        linii_minus,
                        stare,
                        script: text.text,
                        linii_problema: text.linii_problema,
                        revenire: revenire_pas
                            .get(o.obiect.as_str())
                            .map(|p| modul::deploy::text_pas_revenire(p)),
                    });
                }
            }
        }
        // planul nu se poate face (un obiect a disparut, tipul s-a
        // schimbat): pasii in ordinea din plan, cel numit de eroare cu ea
        Err(e) => {
            let mesaj = e.to_string();
            for p in st.pasi_in_ordine(sursa) {
                let tinta = tinte.iter().find(|(n, _)| *n == p.baza).map(|(_, b)| b);
                let (linii_plus, linii_minus) = linii(sursa, tinta, &finale, &p.baza, &p.obiect);
                pasi.push(PasDeploy {
                    creeaza: !p.exista_in_baza,
                    stare: if mesaj.contains(&p.obiect) {
                        problema_pas(e, limba)
                    } else {
                        stare_garda(st, &p.baza, &p.obiect)
                    },
                    baza: p.baza,
                    obiect: p.obiect,
                    tip: p.tip,
                    linii_plus,
                    linii_minus,
                    script: String::new(),
                    linii_problema: Vec::new(),
                    revenire: None,
                });
            }
        }
    }
    let mut baze: Vec<String> = Vec::new();
    for p in &pasi {
        if !baze.contains(&p.baza) {
            baze.push(p.baza.clone());
        }
    }
    let fisiere = match &de_scris {
        Ok(pe_baza) => modul::deploy::nume_fisiere(pe_baza, revenire.as_ref(), &baze, st.impartire),
        Err(_) => Vec::new(),
    };
    let fara_probleme = !pasi
        .iter()
        .any(|p| matches!(p.stare, StarePas::Problema { .. }));
    EcranDeploy {
        referinta: st.plan.referinta.clone(),
        tinta: match baze.as_slice() {
            [] => String::new(),
            [una] => una.clone(),
            // in limba interfetei, nu mereu in romana (auditul 2026-11-23)
            multe => format!("{} {}", multe.len(), limba.alege("baze", "databases")),
        },
        baze,
        pasi,
        sarite: st.plan.sarite,
        garda: match &st.garda {
            Garda::Neverificata => GardaDeploy::Neverificata,
            Garda::SeVerifica => GardaDeploy::SeVerifica,
            Garda::Ok { la } => GardaDeploy::Ok { la: la.clone() },
            Garda::Schimbata(v) => GardaDeploy::Schimbata(v.clone()),
            Garda::Eroare(e) => GardaDeploy::Eroare(e.clone()),
        },
        impartire: pozitia_impartirii(st.impartire),
        cate,
        // o problema pe un pas ar opri oricum scrierea (`GM-MOD-*`); butonul
        // nu se preface ca merge
        poate_scrie: st.poate_scrie() && fara_probleme,
        director: director.to_string(),
        fisiere,
        rezultat: match &st.rezultat {
            None => RezultatDeploy::Nescris,
            Some(Ok(r)) => {
                use modul::deploy::Avertisment;
                let mut views_legate = Vec::new();
                let mut triggere = Vec::new();
                let mut semnate = Vec::new();
                let mut stricate = Vec::new();
                for a in &r.avertismente {
                    match a {
                        Avertisment::ViewPosibilIndexat { baza, obiect } => {
                            views_legate.push(format!("{baza}: {obiect}"))
                        }
                        Avertisment::OrdineTrigger { baza, obiect } => {
                            triggere.push(format!("{baza}: {obiect}"))
                        }
                        Avertisment::SemnaturaPierduta { baza, obiect } => {
                            semnate.push(format!("{baza}: {obiect}"))
                        }
                        Avertisment::StructuraStricata {
                            baza,
                            obiect,
                            linie,
                        } => stricate.push(format!("{baza}: {obiect} ({linie})")),
                    }
                }
                RezultatDeploy::Scris {
                    director: r.director.display().to_string(),
                    fisiere: r.fisiere.len(),
                    revenire: r.revenire.len(),
                    views_legate,
                    triggere,
                    semnate,
                    stricate,
                }
            }
            Some(Err(e)) => RezultatDeploy::Eroare(e.text(limba)),
        },
    }
}

/// Starea unui pas fara problema: ce a spus garda despre el.
fn stare_garda(
    st: &StareDeploy,
    baza: &str,
    obiect: &str,
) -> gmotion_fereastra::model_deploy::StarePas {
    use gmotion_fereastra::model_deploy::StarePas;
    match &st.garda {
        Garda::Ok { .. } => StarePas::Neschimbat,
        Garda::Schimbata(_)
            if st
                .schimbate
                .contains(&(baza.to_string(), obiect.to_string())) =>
        {
            StarePas::Schimbat
        }
        Garda::Schimbata(_) => StarePas::Neschimbat,
        _ => StarePas::Neverificat,
    }
}

/// O eroare a modulului ca stare de pas: codul separat, mesajul fara el, in
/// limba ferestrei (K-UI-11: in engleza ramanea in romana).
fn problema_pas(
    e: &modul::Eroare,
    limba: gmotion_core::Limba,
) -> gmotion_fereastra::model_deploy::StarePas {
    let cod = e.cod().to_string();
    let text = e.mesaj_in(limba);
    let mesaj = text
        .strip_prefix(&format!("[{cod}] "))
        .unwrap_or(&text)
        .to_string();
    gmotion_fereastra::model_deploy::StarePas::Problema { cod, mesaj }
}

/// `+N -M` ale pasului: textul care pleaca (final, sau din Before) fata de
/// ce e in tinta la comparare; un obiect nou are doar `+`. Acelasi calcul
/// ca lista (`detalii_obiect`).
fn linii(
    sursa: &Baza,
    tinta: Option<&Baza>,
    finale: &std::collections::HashMap<(&str, &str), &str>,
    baza: &str,
    obiect: &str,
) -> (usize, usize) {
    let pleaca = finale
        .get(&(baza, obiect))
        .copied()
        .or_else(|| sursa.get(obiect).map(|o| o.afisare.as_str()))
        .unwrap_or("");
    let acum = tinta
        .and_then(|b| b.get(obiect))
        .map_or("", |o| o.afisare.as_str());
    let d = modul::detalii_obiect(pleaca, acum, &[]);
    (d.linii_plus, d.linii_minus)
}

#[cfg(test)]
mod teste {
    use super::*;
    use gmotion_db::Obiect as ObiectDb;

    fn baza(obiecte: &[(&str, &str)]) -> Baza {
        let v: Vec<ObiectDb> = obiecte
            .iter()
            .map(|(nume, def)| ObiectDb {
                schema: "dbo".into(),
                nume: (*nume).into(),
                tip: if nume.starts_with("vw") { "V" } else { "P" }.into(),
                definitie: (*def).into(),
                setari: None,
                modificat: None,
                creat: None,
                semnat: false,
            })
            .collect();
        modul::pregateste(&v)
    }

    /// Sursa: o procedura care foloseste un view nou, si o procedura
    /// modificata. Baza: doar procedura veche.
    fn date() -> (Baza, Baza) {
        let sursa = baza(&[
            (
                "pRaport",
                "CREATE PROC dbo.pRaport AS SELECT * FROM dbo.vwStoc",
            ),
            ("vwStoc", "CREATE VIEW dbo.vwStoc AS SELECT 1 AS x"),
            ("pVechi", "CREATE PROC dbo.pVechi AS SELECT 2"),
        ]);
        let tinta = baza(&[("pVechi", "CREATE PROC dbo.pVechi AS SELECT 1")]);
        (sursa, tinta)
    }

    fn plan_din(sursa: &Baza, tinta: &Baza, alese: &[&str]) -> Plan {
        let c = modul::compara("Dev", sursa, &[("Prod".into(), tinta.clone())], |_| {});
        Plan::din_comparare(
            &c,
            sursa,
            &[("Prod".into(), tinta.clone())],
            |r| alese.iter().any(|a| *a == r.obiect),
            "2026-11-18 14:00",
        )
    }

    fn dir(eticheta: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("gmotion-deploy-{eticheta}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        d
    }

    #[test]
    fn intra_doar_ce_s_a_ales_in_ordinea_dependentelor() {
        let (s, t) = date();
        let st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pRaport", "dbo.vwStoc"]));
        let pasi = st.pasi_in_ordine(&s);
        let nume: Vec<&str> = pasi.iter().map(|p| p.obiect.as_str()).collect();
        // view-ul de care depinde procedura vine intai; pVechi n-a fost ales
        assert_eq!(nume, ["dbo.vwStoc", "dbo.pRaport"]);
        assert!(
            pasi.iter().all(|p| !p.exista_in_baza),
            "amandoua sunt noi in baza"
        );
    }

    #[test]
    fn fara_garda_nu_se_scrie_nimic() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi"]));
        assert!(!st.poate_scrie());
        let d = dir("fara-garda");
        st.scrie(&d, "2026-11-18 14:05", &Default::default());
        assert!(matches!(st.rezultat, Some(Err(_))));
        assert!(!d.exists(), "nimic scris inainte de garda");
    }

    #[test]
    fn baza_atinsa_opreste_scrierea_si_spune_ce_s_a_schimbat() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi"]));
        // intre comparare si deploy, cineva a schimbat pVechi in Prod
        let atinsa = baza(&[("pVechi", "CREATE PROC dbo.pVechi AS SELECT 99")]);
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), atinsa)], "14:05");
        match &st.garda {
            Garda::Schimbata(v) => assert!(v[0].contains("dbo.pVechi"), "{v:?}"),
            g => panic!("garda trebuia sa opreasca: {g:?}"),
        }
        assert!(!st.poate_scrie());
    }

    #[test]
    fn dupa_garda_se_scriu_scripturile_si_revenirea() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi", "dbo.vwStoc"]));
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), t.clone())], "14:05");
        assert_eq!(st.garda, Garda::Ok { la: "14:05".into() });
        assert!(st.poate_scrie());
        let d = dir("scrie");
        st.scrie(&d, "2026-11-18 14:05", &Default::default());
        let r = st
            .rezultat
            .as_ref()
            .unwrap()
            .as_ref()
            .expect("scrierea merge");
        assert_eq!(r.obiecte, 2);
        assert!(!r.fisiere.is_empty() && !r.revenire.is_empty());
        let script: String = r
            .fisiere
            .iter()
            .map(|f| std::fs::read_to_string(f).unwrap())
            .collect();
        assert!(script.contains("dbo.pVechi") && script.contains("dbo.vwStoc"));
        assert!(!script.contains("dbo.pRaport"), "doar ce s-a ales");
        // o a doua scriere peste aceeasi garda nu se face
        assert!(!st.poate_scrie());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn alta_impartire_permite_o_noua_scriere() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi"]));
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), t.clone())], "14:05");
        let d = dir("impartire");
        st.scrie(&d, "2026-11-18 14:05", &Default::default());
        assert!(!st.poate_scrie());
        st.alege_impartirea(ModImpartire::Unul);
        assert!(
            !st.poate_scrie(),
            "alta scriere, dar dupa o noua verificare (F-A10)"
        );
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), t.clone())], "14:09");
        assert!(st.poate_scrie(), "alt mod de impartire = alta scriere");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn ecranul_arata_pasii_si_starea_garzii() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(
            &s,
            &t,
            &["dbo.pRaport", "dbo.vwStoc", "dbo.pVechi"],
        ));
        let e = ecran(
            &st,
            &s,
            &[("Prod".to_string(), t.clone())],
            &Default::default(),
            "C:\\deploy",
            10,
            gmotion_core::Limba::Romana,
        );
        assert_eq!(e.pasi.len(), 3);
        assert_eq!(
            e.pasi.iter().filter(|p| p.creeaza).count(),
            2,
            "vwStoc si pRaport sunt noi"
        );
        assert!(!e.poate_scrie);
        assert_eq!(e.impartire, 0);
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), t.clone())], "14:05");
        let e = ecran(
            &st,
            &s,
            &[("Prod".to_string(), t.clone())],
            &Default::default(),
            "C:\\deploy",
            10,
            gmotion_core::Limba::Romana,
        );
        assert!(e.poate_scrie);
        for i in 0..4 {
            assert_eq!(pozitia_impartirii(impartire_din(i, 10)), i);
        }
    }

    /// Un text final egal cu afisarea tintei e decizia „pastreaza tinta": nu
    /// intra in script, deci nici ecranul nu-l arata ca pas, nici inainte de
    /// garda.
    #[test]
    fn pastreaza_tinta_nu_e_pas_nici_inainte_de_garda() {
        let (s, t) = date();
        let tinte = [("Prod".to_string(), t.clone())];
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi"]));
        let mut texte = std::collections::BTreeMap::new();
        let din_tinta = &t.get("dbo.pVechi").expect("pVechi e in tinta").definitie;
        texte.insert(
            ("Prod".to_string(), "dbo.pVechi".to_string()),
            gmotion_core::pregateste_afisare(din_tinta),
        );
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\deploy",
            10,
            gmotion_core::Limba::Romana,
        );
        assert!(e.pasi.is_empty(), "inainte de garda: {:?}", e.pasi.len());
        st.aplica_verificarea(s.clone(), tinte.to_vec(), "14:05");
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\deploy",
            10,
            gmotion_core::Limba::Romana,
        );
        assert!(e.pasi.is_empty(), "dupa garda: {:?}", e.pasi.len());
    }

    #[test]
    fn ecranul_arata_scriptul_liniile_si_fisierele_fiecarui_pas() {
        let (s, t) = date();
        let tinte = [("Prod".to_string(), t.clone())];
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi", "dbo.vwStoc"]));
        let texte = std::collections::BTreeMap::from([(
            ("Prod".to_string(), "dbo.pVechi".to_string()),
            "CREATE PROC dbo.pVechi AS\nSELECT 3\nSELECT 4".to_string(),
        )]);
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\d",
            10,
            gmotion_core::Limba::Romana,
        );
        let p = e.pasi.iter().find(|p| p.obiect == "dbo.pVechi").unwrap();
        assert!(
            p.script.contains("SELECT 4"),
            "scriptul are textul final: {}",
            p.script
        );
        assert_eq!(
            (p.linii_plus, p.linii_minus),
            (3, 1),
            "fata de tinta: si prima linie difera"
        );
        assert_eq!(
            p.stare,
            gmotion_fereastra::model_deploy::StarePas::Neverificat
        );
        assert_eq!(p.revenire, None, "revenirea se citeste la garda");
        let v = e.pasi.iter().find(|p| p.obiect == "dbo.vwStoc").unwrap();
        assert_eq!((v.linii_plus, v.linii_minus), (1, 0), "nou: doar plus");
        assert_eq!(e.fisiere, ["revenire/Prod.sql", "Prod.sql"]);

        st.aplica_verificarea(s.clone(), tinte.to_vec(), "14:05");
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\d",
            10,
            gmotion_core::Limba::Romana,
        );
        let p = e.pasi.iter().find(|p| p.obiect == "dbo.pVechi").unwrap();
        assert_eq!(
            p.stare,
            gmotion_fereastra::model_deploy::StarePas::Neschimbat
        );
        assert!(
            p.revenire.as_deref().unwrap().contains("SELECT 1"),
            "reface tinta"
        );
        let v = e.pasi.iter().find(|p| p.obiect == "dbo.vwStoc").unwrap();
        assert!(v.revenire.as_deref().unwrap().contains("DROP VIEW"));
        assert!(e.poate_scrie);

        // un `GO` in definitie: pasul il spune, butonul nu se preface activ
        let texte = std::collections::BTreeMap::from([(
            ("Prod".to_string(), "dbo.pVechi".to_string()),
            "CREATE PROC dbo.pVechi AS\nPRINT 'a\nGO\nb'".to_string(),
        )]);
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\d",
            10,
            gmotion_core::Limba::Romana,
        );
        let p = e.pasi.iter().find(|p| p.obiect == "dbo.pVechi").unwrap();
        match &p.stare {
            gmotion_fereastra::model_deploy::StarePas::Problema { cod, mesaj } => {
                assert_eq!(cod, "GM-MOD-009");
                assert!(!mesaj.starts_with('['), "{mesaj}");
            }
            alt => panic!("trebuia problema: {alt:?}"),
        }
        assert_eq!(p.linii_problema.len(), 1);
        assert!(!e.poate_scrie, "problema opreste butonul");

        // in engleza, problema e in engleza, cu acelasi cod (K-UI-11)
        let e = ecran(
            &st,
            &s,
            &tinte,
            &texte,
            "C:\\d",
            10,
            gmotion_core::Limba::Engleza,
        );
        let p = e.pasi.iter().find(|p| p.obiect == "dbo.pVechi").unwrap();
        match &p.stare {
            gmotion_fereastra::model_deploy::StarePas::Problema { cod, mesaj } => {
                assert_eq!(cod, "GM-MOD-009");
                assert!(mesaj.starts_with("the definition of dbo.pVechi"), "{mesaj}");
            }
            alt => panic!("trebuia problema: {alt:?}"),
        }
    }

    #[test]
    fn garda_schimbata_marcheaza_randul() {
        let (s, t) = date();
        let tinte = [("Prod".to_string(), t.clone())];
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi", "dbo.vwStoc"]));
        let atinsa = baza(&[("pVechi", "CREATE PROC dbo.pVechi AS SELECT 99")]);
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), atinsa)], "14:05");
        let e = ecran(
            &st,
            &s,
            &tinte,
            &Default::default(),
            "C:\\d",
            10,
            gmotion_core::Limba::Romana,
        );
        let stare = |o: &str| e.pasi.iter().find(|p| p.obiect == o).unwrap().stare.clone();
        use gmotion_fereastra::model_deploy::StarePas;
        assert_eq!(stare("dbo.pVechi"), StarePas::Schimbat);
        assert_eq!(stare("dbo.vwStoc"), StarePas::Neschimbat);
    }

    #[test]
    fn o_recitire_esuata_blocheaza_scrierea() {
        let (s, t) = date();
        let mut st = StareDeploy::nou(plan_din(&s, &t, &["dbo.pVechi"]));
        st.aplica_verificarea(s.clone(), vec![("Prod".to_string(), t.clone())], "14:05");
        st.verificare_esuata("serverul nu raspunde".into());
        assert!(!st.poate_scrie());
        assert_eq!(st.garda, Garda::Eroare("serverul nu raspunde".into()));
    }
}
