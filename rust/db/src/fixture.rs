//! Sursa de obiecte dintr-un fisier: instantanee scrise de pe o baza reala.
//!
//! **Se strica astfel:** un instantaneu nu se incarca, sau se incarca si
//! produce alte rezultate decat baza din care a fost luat. Al doilea caz e cel
//! rau, fiindca duce la depanarea unui bug care nu exista.
//!
//! Rostul acestui fisier e sa faca bug-urile reproductibile. Fluxul:
//! utilizatorul loveste o problema pe o baza de productie, ruleaza
//! `gmotion instantaneu`, trimite JSON-ul; acelasi JSON se reia aici, pe orice
//! masina, fara SQL Server, si devine test de regresie. Fara asta, orice bug de
//! pe un server la care nu avem acces se depaneaza prin „incearca si spune-mi
//! ce vezi".

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::eroare::{Eroare, Rezultat};
use crate::model::{EvenimentDdl, Obiect, StareUpgrade};
use crate::sursa::SursaObiecte;

/// Versiunea formatului. Se incrementeaza doar la o schimbare incompatibila, si
/// atunci se noteaza in `JURNAL.md`.
pub const VERSIUNE_INSTANTANEU: u32 = 1;

/// Un instantaneu: obiectele brute ale mai multor baze, la un moment dat.
///
/// `BTreeMap` si nu `HashMap`: ordinea stabila face diff-ul a doua instantanee
/// citibil, si JSON-ul reproductibil intre rulari.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instantaneu {
    pub versiune: u32,
    /// De pe ce server a fost luat. Informativ — pentru jurnal si rapoarte.
    pub server: String,
    /// ISO 8601, ca text: `db` nu depinde de un crate de date pentru o eticheta.
    pub creat: String,
    /// Note libere: ce bug se urmarea, ce versiune de GMotion.
    #[serde(default)]
    pub nota: String,
    #[serde(deserialize_with = "fara_dubluri")]
    pub baze: BTreeMap<String, Vec<Obiect>>,
    /// Perechile obiect / program din `InstallationDataDDLEvents`, pe baza
    /// (etapa 37). Camp optional, deci nu schimba versiunea: instantaneele
    /// vechi il citesc gol, iar o baza fara tabela nu apare deloc.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "fara_dubluri"
    )]
    pub evenimente: BTreeMap<String, Vec<EvenimentDdl>>,
    /// Starea de upgrade, pe baza (etapa 38). Optional, la fel.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "fara_dubluri"
    )]
    pub stari_upgrade: BTreeMap<String, StareUpgrade>,
}

/// Un obiect JSON cu chei pe baza, refuzat daca o baza apare de doua ori.
/// `serde_json` pastreaza tacut ultima cheie: un instantaneu lipit de mana
/// din doua exporturi pierdea toate obiectele primei copii (K-PLATFORMA-15).
fn fara_dubluri<'de, D, V>(d: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct Vizitator<V>(std::marker::PhantomData<V>);
    impl<'de, V: Deserialize<'de>> serde::de::Visitor<'de> for Vizitator<V> {
        type Value = BTreeMap<String, V>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("un obiect cu bazele drept chei")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut m: A,
        ) -> Result<Self::Value, A::Error> {
            let mut rez = BTreeMap::new();
            while let Some((cheie, valoare)) = m.next_entry::<String, V>()? {
                if rez.contains_key(&cheie) {
                    return Err(serde::de::Error::custom(format!(
                        "baza {cheie:?} apare de doua ori"
                    )));
                }
                rez.insert(cheie, valoare);
            }
            Ok(rez)
        }
    }
    d.deserialize_map(Vizitator(std::marker::PhantomData))
}

impl Instantaneu {
    pub fn nou(server: impl Into<String>, creat: impl Into<String>) -> Self {
        Instantaneu {
            versiune: VERSIUNE_INSTANTANEU,
            server: server.into(),
            creat: creat.into(),
            nota: String::new(),
            baze: BTreeMap::new(),
            evenimente: BTreeMap::new(),
            stari_upgrade: BTreeMap::new(),
        }
    }

    /// Instantaneul ca JSON formatat, citibil si diff-abil de om. Se scrie pe
    /// disc cu `gmotion_platforma::cai::scrie_atomic`, singurul loc care
    /// scrie fisierele GMotion: un temporar si `rename` facute aici inlocuiau
    /// orice tinta, linkuri si fisiere speciale incluse (K-CLI-03).
    pub fn in_json(&self) -> Rezultat<String> {
        serde_json::to_string_pretty(self).map_err(|e| Eroare::ScriereInstantaneu {
            cale: String::new(),
            detaliu: e.to_string(),
        })
    }

    pub fn citeste(cale: impl AsRef<Path>) -> Rezultat<Self> {
        let cale = cale.as_ref();
        let octeti =
            citeste_octeti(cale, LIMITA_INSTANTANEU).map_err(|e| Eroare::CitireInstantaneu {
                cale: cale.display().to_string(),
                detaliu: e.to_string(),
            })?;
        let text = text_din_vec(octeti).map_err(|detaliu| Eroare::CitireInstantaneu {
            cale: cale.display().to_string(),
            detaliu,
        })?;
        let inst: Instantaneu =
            serde_json::from_str(&text).map_err(|e| Eroare::CitireInstantaneu {
                cale: cale.display().to_string(),
                detaliu: e.to_string(),
            })?;
        if inst.versiune != VERSIUNE_INSTANTANEU {
            return Err(Eroare::VersiuneInstantaneu {
                cale: cale.display().to_string(),
                gasita: inst.versiune,
                asteptata: VERSIUNE_INSTANTANEU,
            });
        }
        inst.valideaza()
            .map_err(|detaliu| Eroare::CitireInstantaneu {
                cale: cale.display().to_string(),
                detaliu,
            })?;
        Ok(inst)
    }

    /// Un instantaneu circula intre oameni, deci continutul lui nu e de
    /// incredere. Pana la audit nu se verifica nimic: o baza numita
    /// `x];DROP DATABASE Prod;--` sau doua obiecte cu acelasi nume (ultimul
    /// castiga, tacut) treceau mai departe.
    fn valideaza(&self) -> Result<(), String> {
        // serverul declarat intra in cheia sesiunii, in bara laterala si in
        // jurnal: ESC, NUL sau rand nou fabricau linii false (K-PLATFORMA-17)
        if self.server.chars().any(crate::eroare::caracter_ascuns) {
            return Err(format!(
                "serverul declarat {:?} contine caractere de control sau invizibile",
                self.server
            ));
        }
        for (baza, obiecte) in &self.baze {
            if crate::eroare::valideaza_baza(baza).is_err() {
                return Err(format!("numele de baza {baza:?} nu e valid"));
            }
            let mut vazute = std::collections::BTreeSet::new();
            for o in obiecte {
                if o.nume.is_empty() || o.schema.is_empty() {
                    return Err(format!("obiect fara nume sau schema in baza {baza:?}"));
                }
                if !vazute.insert(o.id()) {
                    return Err(format!(
                        "obiectul {} apare de doua ori in baza {baza:?}",
                        o.id()
                    ));
                }
            }
        }
        for baza in self.evenimente.keys().chain(self.stari_upgrade.keys()) {
            if !self.baze.contains_key(baza) {
                return Err(format!(
                    "evenimente DDL sau stare de upgrade pentru baza {baza:?}, care nu e in instantaneu"
                ));
            }
        }
        Ok(())
    }
}

/// Sursa de obiecte alimentata dintr-un instantaneu.
pub struct SursaFixture {
    instantaneu: Instantaneu,
    cale: Option<PathBuf>,
}

impl SursaFixture {
    pub fn din_fisier(cale: impl AsRef<Path>) -> Rezultat<Self> {
        let cale = cale.as_ref().to_path_buf();
        Ok(SursaFixture {
            instantaneu: Instantaneu::citeste(&cale)?,
            cale: Some(cale),
        })
    }

    pub fn din_instantaneu(instantaneu: Instantaneu) -> Self {
        SursaFixture {
            instantaneu,
            cale: None,
        }
    }

    /// Toate obiectele din instantaneu, ca `(baza, "schema.nume", definitie)`,
    /// in ordinea bazelor si a obiectelor din fisier. Pentru cine vrea **un
    /// singur obiect** din instantaneu — panoul de comparare offline si
    /// `gmotion compara-texte --before-obiect` — nu o comparare intreaga.
    ///
    /// Cele fara definitie (criptate, sau fara dreptul VIEW DEFINITION) nu
    /// apar: n-ar avea ce pune in panou.
    pub fn toate_obiectele(&self) -> Vec<(String, String, String)> {
        let mut rez = Vec::new();
        for (baza, obiecte) in &self.instantaneu.baze {
            for o in obiecte {
                if o.definitie.trim().is_empty() {
                    continue;
                }
                rez.push((baza.clone(), o.id(), o.definitie.clone()));
            }
        }
        rez
    }
}

impl SursaObiecte for SursaFixture {
    fn identitate(&self) -> String {
        // serverul **declarat in instantaneu**, nu calea fisierului: acelasi
        // server exportat de doua ori e tot acelasi server, deci aceeasi
        // sesiune (F-B4). Calea e in `descriere`, pentru om.
        format!("instantaneu {}", self.instantaneu.server)
    }

    fn descriere(&self) -> String {
        match &self.cale {
            Some(c) => format!(
                "instantaneu {} (server {})",
                c.display(),
                self.instantaneu.server
            ),
            None => format!(
                "instantaneu in memorie (server {})",
                self.instantaneu.server
            ),
        }
    }

    fn baze(&mut self) -> Rezultat<Vec<String>> {
        Ok(self.instantaneu.baze.keys().cloned().collect())
    }

    fn obiecte(&mut self, baza: &str) -> Rezultat<Vec<Obiect>> {
        self.instantaneu
            .baze
            .get(baza)
            .cloned()
            .ok_or_else(|| Eroare::BazaLipsa {
                server: self.instantaneu.server.clone(),
                baza: baza.to_string(),
            })
    }

    fn evenimente_ddl(&mut self, baza: &str) -> Rezultat<Vec<EvenimentDdl>> {
        if !self.instantaneu.baze.contains_key(baza) {
            return Err(Eroare::BazaLipsa {
                server: self.instantaneu.server.clone(),
                baza: baza.to_string(),
            });
        }
        Ok(self
            .instantaneu
            .evenimente
            .get(baza)
            .cloned()
            .unwrap_or_default())
    }

    fn stare_upgrade(&mut self, baza: &str) -> Rezultat<StareUpgrade> {
        self.instantaneu
            .stari_upgrade
            .get(baza)
            .cloned()
            .ok_or_else(|| Eroare::StareUpgradeLipsa {
                sursa: self.identitate(),
                baza: baza.to_string(),
            })
    }
}

/// Textul unui fisier scris de om — un `.sql` dat in panoul de comparare
/// offline sau pe linia de comanda — citit cu aceeasi regula ca instantaneul
/// (`text_din_octeti`). Sta langa el tocmai ca sa nu existe a doua regula:
/// un `.sql` salvat de SSMS pe „Unicode" e UTF-16LE cu BOM, si
/// `read_to_string` cade pe el.
pub fn citeste_text(cale: &Path) -> Rezultat<String> {
    let octeti = citeste_octeti(cale, LIMITA_TEXT).map_err(|e| Eroare::CitireFisier {
        cale: cale.display().to_string(),
        detaliu: e.to_string(),
    })?;
    text_din_vec(octeti).map_err(|detaliu| Eroare::FisierNuEText {
        cale: cale.display().to_string(),
        detaliu,
    })
}

/// Cel mai mare instantaneu citit. Unul real, cu mii de obiecte pe zeci de
/// baze, are zeci de MB; peste asta e o greseala (`--sursa /dev/zero`).
pub const LIMITA_INSTANTANEU: u64 = 512 * 1024 * 1024;

/// Cel mai mare fisier text citit (`.sql`, text final, script de deploy).
pub const LIMITA_TEXT: u64 = 128 * 1024 * 1024;

/// Octetii unui fisier de intrare, cu doua garzi: trebuie sa fie un fisier
/// obisnuit (un FIFO atarna, `/dev/zero` umple memoria si declanseaza OOM
/// killer-ul, K-CLI-05) si sa nu treaca de `limita` octeti.
pub fn citeste_octeti(cale: &Path, limita: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let prea_mare = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("fisierul are peste {} octeti", limita),
        )
    };
    let nu_e_fisier = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "nu e un fisier obisnuit (dispozitiv, FIFO sau director)",
        )
    };
    // inainte de deschidere: deschiderea unui FIFO atarna pana scrie cineva
    let m = std::fs::metadata(cale)?;
    if !m.is_file() {
        return Err(nu_e_fisier());
    }
    if m.len() > limita {
        return Err(prea_mare());
    }
    let f = std::fs::File::open(cale)?;
    // si dupa: intre cele doua, calea poate fi inlocuita
    if !f.metadata()?.is_file() {
        return Err(nu_e_fisier());
    }
    let mut octeti = Vec::new();
    f.take(limita.saturating_add(1)).read_to_end(&mut octeti)?;
    if octeti.len() as u64 > limita {
        return Err(prea_mare());
    }
    Ok(octeti)
}

/// Ca [`text_din_octeti`], dar pe vectorul citit, fara copie cand e UTF-8:
/// un instantaneu de sute de MB ocupa altfel de doua ori memoria inainte de
/// parsare (K-PLATFORMA-18; plafonul e `LIMITA_INSTANTANEU`, K-CLI-05).
fn text_din_vec(mut o: Vec<u8>) -> Result<String, String> {
    match o.as_slice() {
        [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..] => text_din_octeti(&o),
        [0xEF, 0xBB, 0xBF, ..] => {
            o.drain(..3);
            String::from_utf8(o).map_err(|e| e.to_string())
        }
        _ => String::from_utf8(o).map_err(|e| e.to_string()),
    }
}

/// Textul unui instantaneu: UTF-8 cu sau fara BOM, sau UTF-16 cu BOM (un
/// fisier salvat din Notepad sau PowerShell). Inainte, BOM-ul dadea
/// „expected value at line 1 column 1", iar UTF-16 „not valid UTF-8".
pub fn text_din_octeti(o: &[u8]) -> Result<String, String> {
    let utf16 = |o: &[u8], le: bool| -> Result<String, String> {
        if !o.len().is_multiple_of(2) {
            return Err("UTF-16 cu un numar impar de octeti".into());
        }
        let unitati: Vec<u16> = o
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| {
                if le {
                    u16::from_le_bytes([p[0], p[1]])
                } else {
                    u16::from_be_bytes([p[0], p[1]])
                }
            })
            .collect();
        String::from_utf16(&unitati).map_err(|e| e.to_string())
    };
    match o {
        [0xEF, 0xBB, 0xBF, rest @ ..] => {
            String::from_utf8(rest.to_vec()).map_err(|e| e.to_string())
        }
        [0xFF, 0xFE, rest @ ..] => utf16(rest, true),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, false),
        _ => String::from_utf8(o.to_vec()).map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    fn obiect(nume: &str) -> Obiect {
        Obiect {
            schema: "dbo".into(),
            nume: nume.into(),
            tip: "P".into(),
            definitie: format!("CREATE PROCEDURE dbo.{nume} AS SELECT 1"),
            setari: None,
            modificat: None,
            creat: None,
            semnat: false,
        }
    }

    fn exemplu() -> Instantaneu {
        let mut i = Instantaneu::nou("SRV01", "2026-11-17T10:00:00Z");
        i.baze
            .insert("Baza1".into(), vec![obiect("pA"), obiect("pB")]);
        i.baze.insert("Baza2".into(), vec![obiect("pA")]);
        i
    }

    fn din_text(eticheta: &str, json: &str) -> Rezultat<Instantaneu> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("gmotion-db-json-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("directorul de test");
        let c = d.join(format!(
            "{eticheta}-{}.json",
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&c, json).expect("fisierul de test");
        let r = Instantaneu::citeste(&c);
        std::fs::remove_file(&c).ok();
        r
    }

    const PA: &str =
        r#"{"schema":"dbo","nume":"pA","tip":"P","definitie":"CREATE PROC dbo.pA AS SELECT 1"}"#;
    const PB: &str =
        r#"{"schema":"dbo","nume":"pB","tip":"P","definitie":"CREATE PROC dbo.pB AS SELECT 1"}"#;

    /// K-PLATFORMA-15: aceeasi baza de doua ori in `baze` pierdea tacut
    /// obiectele primei copii (serde_json pastreaza ultima cheie).
    #[test]
    fn baza_de_doua_ori_in_instantaneu_se_refuza() {
        let json = format!(
            r#"{{"versiune":1,"server":"S","creat":"c","baze":{{"B":[{PA}],"B":[{PB}]}}}}"#
        );
        let e = din_text("dublura", &json).unwrap_err();
        assert_eq!(e.cod(), "GM-DB-007");
        assert!(e.to_string().contains("de doua ori"), "{e}");
        // si in `evenimente` / `stari_upgrade`
        let json = format!(
            r#"{{"versiune":1,"server":"S","creat":"c","baze":{{"B":[{PA}]}},"evenimente":{{"B":[],"B":[]}}}}"#
        );
        assert_eq!(
            din_text("dublura-ev", &json).unwrap_err().cod(),
            "GM-DB-007"
        );
        let json = format!(
            r#"{{"versiune":1,"server":"S","creat":"c","baze":{{"B":[{PA}],"C":[{PB}]}}}}"#
        );
        assert_eq!(din_text("fara-dublura", &json).unwrap().baze.len(), 2);
    }

    /// K-PLATFORMA-17: serverul declarat intra in cheia sesiunii, in bara
    /// laterala si in jurnal: aceeasi regula ca numele de baza.
    #[test]
    fn serverul_declarat_in_instantaneu_se_valideaza() {
        for server in [
            "PROD\\u001b[2J",
            "PROD\\u0000",
            "PROD\\n[ERROR] fals",
            "P\\u202eX",
        ] {
            let json = format!(
                r#"{{"versiune":1,"server":"{server}","creat":"c","baze":{{"B":[{PA}]}}}}"#
            );
            let e = din_text("server", &json).unwrap_err();
            assert_eq!(e.cod(), "GM-DB-007", "{server}");
        }
        let json = format!(
            r#"{{"versiune":1,"server":"SRV01\\SQL, 2019","creat":"c","baze":{{"B":[{PA}]}}}}"#
        );
        assert!(din_text("server-bun", &json).is_ok());
    }

    /// K-PLATFORMA-18: drumul fara copie da acelasi text ca `text_din_octeti`.
    #[test]
    fn textul_din_vector_e_acelasi_ca_din_octeti() {
        let mut le = vec![0xFF, 0xFE];
        le.extend("ab".encode_utf16().flat_map(u16::to_le_bytes));
        for o in [
            b"abc".to_vec(),
            vec![0xEF, 0xBB, 0xBF, b'x'],
            le,
            vec![0xC3],
            vec![],
        ] {
            assert_eq!(text_din_vec(o.clone()), text_din_octeti(&o), "{o:?}");
        }
    }

    /// K-CLI-05: un director, un fisier peste limita (rar, deci fara sa
    /// ocupe disc) si `/dev/zero` se refuza fara sa fie citite.
    #[test]
    fn citeste_octeti_refuza_ce_nu_e_fisier_si_ce_e_prea_mare() {
        let d = std::env::temp_dir().join(format!("gmotion-db-octeti-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("directorul de test");
        assert!(citeste_octeti(&d, 10).is_err(), "director");
        let mic = d.join("mic.txt");
        std::fs::write(&mic, b"abc").expect("fisierul de test");
        assert_eq!(citeste_octeti(&mic, 3).unwrap(), b"abc");
        assert!(citeste_octeti(&mic, 2).is_err(), "peste limita");
        let mare = d.join("mare.bin");
        let f = std::fs::File::create(&mare).expect("fisierul de test");
        f.set_len(LIMITA_TEXT + 1).expect("fisier rar");
        assert!(citeste_text(&mare).is_err());
        #[cfg(unix)]
        assert!(citeste_octeti(Path::new("/dev/zero"), 10).is_err());
        std::fs::remove_dir_all(&d).ok();
    }

    /// `citeste_text` si `toate_obiectele`: cele doua lucruri de care are
    /// nevoie cine vrea **un singur obiect** din instantaneu (panoul offline,
    /// `gmotion compara-texte`). Numele fisierului are contor propriu —
    /// testele ruleaza in paralel in acelasi proces.
    #[test]
    fn un_singur_obiect_din_instantaneu_si_un_sql_de_pe_disc() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("gmotion-db-text-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("directorul de test");
        let scrie = |ce: &[u8], ext: &str| {
            let c = d.join(format!("x{}.{ext}", N.fetch_add(1, Ordering::Relaxed)));
            std::fs::write(&c, ce).expect("fisierul de test");
            c
        };

        // .sql de pe disc: UTF-8, si UTF-16 cum salveaza SSMS pe „Unicode"
        assert_eq!(
            citeste_text(&scrie(b"SELECT 1\n", "sql")).unwrap(),
            "SELECT 1\n"
        );
        let mut le = vec![0xFF, 0xFE];
        le.extend("SELECT 2".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(citeste_text(&scrie(&le, "sql")).unwrap(), "SELECT 2");
        assert_eq!(
            citeste_text(&scrie(&[0xC3], "sql")).unwrap_err().cod(),
            "GM-DB-016"
        );
        assert_eq!(
            citeste_text(&d.join("nu-exista.sql")).unwrap_err().cod(),
            "GM-DB-015"
        );

        // obiectele instantaneului, in ordinea bazelor; cele fara cod
        // (criptate, sau fara VIEW DEFINITION) nu apar: n-au ce pune in panou
        let mut i = exemplu();
        let mut gol = obiect("pGol");
        gol.definitie = String::new();
        i.baze.get_mut("Baza2").unwrap().push(gol);
        let s = SursaFixture::din_instantaneu(i);
        let toate = s.toate_obiectele();
        assert_eq!(
            toate
                .iter()
                .map(|(b, id, _)| format!("{b}:{id}"))
                .collect::<Vec<_>>(),
            vec!["Baza1:dbo.pA", "Baza1:dbo.pB", "Baza2:dbo.pA"]
        );
        assert!(toate[0].2.contains("CREATE PROCEDURE dbo.pA"));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn instantaneul_se_citeste_si_cu_bom_si_in_utf16() {
        let json = "{\"a\": \"ț\"}"; // diacritice-permise: date de test
        let mut cu_bom = vec![0xEF, 0xBB, 0xBF];
        cu_bom.extend_from_slice(json.as_bytes());
        assert_eq!(text_din_octeti(&cu_bom).unwrap(), json);
        let mut le = vec![0xFF, 0xFE];
        le.extend(json.encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(text_din_octeti(&le).unwrap(), json);
        let mut be = vec![0xFE, 0xFF];
        be.extend(json.encode_utf16().flat_map(u16::to_be_bytes));
        assert_eq!(text_din_octeti(&be).unwrap(), json);
        assert!(text_din_octeti(&[0xC3]).is_err());
    }

    #[test]
    fn dus_intors_prin_json() {
        let i = exemplu();
        let text = serde_json::to_string(&i).unwrap();
        let revenit: Instantaneu = serde_json::from_str(&text).unwrap();
        assert_eq!(revenit.baze, i.baze);
        assert_eq!(revenit.server, "SRV01");
    }

    /// Evenimentele DDL (etapa 37): dus-intors prin JSON, gol pentru o baza
    /// fara ele, eroare pentru o baza care nu e in instantaneu, iar un
    /// instantaneu scris inainte (fara camp) se citeste.
    #[test]
    fn evenimentele_ddl_circula_prin_instantaneu() {
        let mut i = exemplu();
        let ev = EvenimentDdl {
            obiect: "pA".into(),
            program: "CharismaDatabaseDeployer".into(),
        };
        i.evenimente.insert("Baza1".into(), vec![ev.clone()]);
        let json = serde_json::to_string(&i).unwrap();
        let inapoi: Instantaneu = serde_json::from_str(&json).unwrap();
        let mut s = SursaFixture::din_instantaneu(inapoi);
        assert_eq!(s.evenimente_ddl("Baza1").unwrap(), vec![ev]);
        assert!(s.evenimente_ddl("Baza2").unwrap().is_empty());
        assert_eq!(s.evenimente_ddl("Nu").unwrap_err().cod(), "GM-DB-005");

        // fara camp: scris de o versiune veche
        let vechi = serde_json::to_string(&exemplu()).unwrap();
        assert!(!vechi.contains("evenimente"));
        let citit: Instantaneu = serde_json::from_str(&vechi).unwrap();
        assert!(citit.evenimente.is_empty());
    }

    #[test]
    fn starea_de_upgrade_circula_prin_instantaneu() {
        let mut i = exemplu();
        let stare = StareUpgrade {
            colatie_server: "SQL_Latin1_General_CP1_CS_AS".into(),
            colatie_baza: "SQL_Latin1_General_CP1_CS_AS".into(),
            licensing_server: Some("CHARISMAERP:15151".into()),
            triggere: vec![],
        };
        i.stari_upgrade.insert("Baza1".into(), stare.clone());
        let json = serde_json::to_string(&i).unwrap();
        let mut s = SursaFixture::din_instantaneu(serde_json::from_str(&json).unwrap());
        assert_eq!(s.stare_upgrade("Baza1").unwrap(), stare);
        // o baza fara stare (sau un instantaneu vechi): cod propriu
        assert_eq!(s.stare_upgrade("Baza2").unwrap_err().cod(), "GM-DB-017");
        assert!(!serde_json::to_string(&exemplu())
            .unwrap()
            .contains("stari_upgrade"));

        let mut i = exemplu();
        i.stari_upgrade
            .insert("Alta".into(), StareUpgrade::default());
        assert!(i.valideaza().unwrap_err().contains("Alta"));
    }

    #[test]
    fn evenimente_pentru_o_baza_inexistenta_sunt_refuzate() {
        let mut i = exemplu();
        i.evenimente.insert("Alta".into(), vec![]);
        assert!(i.valideaza().unwrap_err().contains("Alta"));
    }

    #[test]
    fn sursa_intoarce_bazele_sortate() {
        let mut s = SursaFixture::din_instantaneu(exemplu());
        assert_eq!(s.baze().unwrap(), vec!["Baza1", "Baza2"]);
        assert_eq!(s.obiecte("Baza1").unwrap().len(), 2);
    }

    #[test]
    fn baza_lipsa_da_eroarea_cu_cod() {
        let mut s = SursaFixture::din_instantaneu(exemplu());
        let e = s.obiecte("Inexistenta").unwrap_err();
        assert_eq!(e.cod(), "GM-DB-005");
    }

    #[test]
    fn versiune_necunoscuta_e_refuzata() {
        let dir = std::env::temp_dir().join(format!("gmotion-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cale = dir.join("vechi.json");
        let mut i = exemplu();
        i.versiune = 99;
        std::fs::write(&cale, serde_json::to_string(&i).unwrap()).unwrap();
        let e = Instantaneu::citeste(&cale).unwrap_err();
        assert_eq!(e.cod(), "GM-DB-009");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn fisier_lipsa_si_json_rupt_dau_cod_007() {
        let e = Instantaneu::citeste("/cale/care/nu/exista.json").unwrap_err();
        assert_eq!(e.cod(), "GM-DB-007");

        let dir = std::env::temp_dir().join(format!("gmotion-test-rupt-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cale = dir.join("rupt.json");
        std::fs::write(&cale, "{ nu e json").unwrap();
        assert_eq!(Instantaneu::citeste(&cale).unwrap_err().cod(), "GM-DB-007");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Regresie din audit: continutul instantaneului nu se verifica.
    #[test]
    fn instantaneu_cu_continut_ostil_e_refuzat() {
        let dir = std::env::temp_dir().join(format!("gmotion-test-ostil-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ob =
            |n: &str| serde_json::json!({"schema":"dbo","nume":n,"tip":"P","definitie":"SELECT 1"});
        for (eticheta, baze) in [
            (
                "control",
                serde_json::json!({"x\nGO\nDROP DATABASE Prod": [ob("p")]}),
            ),
            ("duplicat", serde_json::json!({"A": [ob("p"), ob("p")]})),
            ("gol", serde_json::json!({"A": [ob("")]})),
        ] {
            let cale = dir.join(format!("{eticheta}.json"));
            let inst = serde_json::json!({"versiune":1,"server":"s","creat":"t","baze":baze});
            std::fs::write(&cale, inst.to_string()).unwrap();
            let e = Instantaneu::citeste(&cale).unwrap_err();
            assert_eq!(e.cod(), "GM-DB-007", "{eticheta}: {e}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
