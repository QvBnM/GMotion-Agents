//! Zonele aplicatiei si starea barii laterale.
//!
//! **Se strica astfel:** zonele ajung sa fie o lista scrisa de mana in
//! interfata, si atunci un modul nou inregistrat la platforma nu apare in
//! bara. De-aia lista pleaca de la [`gmotion_platforma::Registru`]: ce e
//! inregistrat e disponibil, restul sunt directiile declarate aici ca
//! viitoare, intr-un singur loc.
//!
//! Meniul de pe tot ecranul s-a scos (Mihai, 2026-12-05): nu mai exista un
//! ecran din care sa „iesi", zonele sunt mereu in bara din stanga.

use gmotion_fereastra::texte::{self as texte_mod, categorie, Limba, TexteCategorie};
use gmotion_fereastra::ZonaUi;

/// Unde sta o zona in bara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grup {
    /// ce se poate face azi
    Lucru,
    /// directii declarate, inca neimplementate
    InCurand,
    /// jos, sub linie: configurare si ajutor
    Jos,
}

/// Zonele care nu vin de la module: conexiunile si compararea offline exista
/// azi, restul sunt directii. Ordinea de aici e ordinea din bara, cu
/// modulele inregistrate intercalate in grupul `Lucru`.
const ZONE_FIXE: [(&str, Grup, bool, &str, &str); 6] = [
    ("conexiuni", Grup::Lucru, true, "conn", ""),
    // Compararea offline are ecranul ei (doua texte lipite), deci sta in
    // grupul de lucru, nu in „In curand".
    (ID_OFFLINE, Grup::Lucru, true, "off", ""),
    // Kit SQL (etapa 36): scriptul de deploy fata de o baza. Exista, deci
    // sta in grupul de lucru, dupa compararea offline.
    (ID_KIT, Grup::Lucru, true, "kit", ""),
    ("analiza-initiala", Grup::InCurand, false, "anz", ""),
    // Setarile exista (certificatul serverului) si se deschid peste ecranul
    // de acum, ca ajutorul. Pana pe 2026-12-07 randul asta era „in curand",
    // iar setarile se deschideau dintr-o legatura din antetul conectarii:
    // acelasi lucru in doua locuri (Mihai).
    (ID_CONFIGURARE, Grup::Jos, true, "cfg", ""),
    // Jurnalul (etapa 41): panoul cu ce face aplicatia si ce a mers prost.
    // Ca si setarile, se trage peste ecranul de acum, deci nu e zona aleasa.
    (ID_JURNAL, Grup::Jos, true, "jrn", ""),
];

/// Compararea offline: doua texte lipite, fara conexiune. **E un ecran**
/// (etapa 41): pana atunci panoul plutea peste conectare, si randul din bara
/// nu se aprindea.
pub const ID_OFFLINE: &str = "comparare-offline";

/// „Kit SQL pe baza": ecranul de conectare cu After = un script de deploy
/// (`Conectare::kit`).
pub const ID_KIT: &str = "kit-sql";

/// Setarile. **Nu e un ecran**: panoul se deschide peste cel de acum, deci
/// nu devine zona aleasa (vezi `deschide_id`).
pub const ID_CONFIGURARE: &str = "configurare";

/// Jurnalul. **Nu e un ecran**: panoul se trage de langa bara, peste ecranul
/// de acum, deci nu devine zona aleasa (vezi `deschide_id`).
pub const ID_JURNAL: &str = "jurnal";

/// Ajutorul, ultimul, cu tasta lui. **Nu e un ecran**: se deschide peste cel
/// de acum, deci nu poarta pastila „in curand" si nu devine zona aleasa
/// (vezi `deschide_id`).
pub const ID_AJUTOR: &str = "ajutor";
const AJUTOR: (&str, Grup, bool, &str, &str) = (ID_AJUTOR, Grup::Jos, true, "ajt", "F1");

/// O zona din bara laterala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zona {
    /// Identitatea: numele modulului, al zonei fixe sau al directiei.
    pub id: String,
    /// Exista azi (modul inregistrat sau zona gata) sau nu inca.
    pub disponibila: bool,
    pub grup: Grup,
    /// numele pictogramei din `comune.slint`
    pub icon: &'static str,
    /// tasta scrisa la dreapta randului; gol daca n-are
    pub tasta: &'static str,
}

impl Zona {
    /// Textele ei in limba ceruta. Un modul inregistrat fara texte se vede cu
    /// `id`-ul lui, ca sa nu dispara din bara fara urma.
    pub fn texte(&self, l: Limba) -> TexteCategorie {
        categorie(&self.id, l).unwrap_or(TexteCategorie {
            titlu: "?",
            descriere: "",
            explicatie: "",
        })
    }
}

/// Unde suntem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pornire {
    /// Intrarea: marca si pasii de pornire, o data pe sesiune. Se sare cu
    /// orice tasta sau clic.
    Intrare,
    /// Intr-o zona: care, spune `ales`.
    InZona,
}

/// Cat de larga e bara laterala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bara {
    /// lata (cu etichete) sau stransa (doar pictograme)
    pub lata: bool,
    /// stransa, dar deschisa peste continut
    pub deschisa: bool,
    /// Omul a apasat butonul de latime pe ecranul de acum. Cat e adevarat,
    /// bara nu se mai strange singura la intrarea in Editor sau Deploy:
    /// alegerea lui bate regula. Se uita la schimbarea ecranului.
    pub aleasa_de_om: bool,
}

#[derive(Debug, Clone)]
pub struct Meniu {
    pub unde: Pornire,
    pub ales: usize,
    pub bara: Bara,
    /// Cati pasi de pornire s-au aratat pana acum, in intrare.
    pas: usize,
    zone: Vec<Zona>,
}

impl Meniu {
    /// Zonele, cu modulele inregistrate puse in grupul de lucru, dupa
    /// conexiuni.
    pub fn nou(module: &[&str]) -> Self {
        let mut zone: Vec<Zona> = Vec::new();
        for (id, grup, disponibila, icon, tasta) in ZONE_FIXE {
            // un modul se pune inaintea compararii offline: ordinea din bara
            // e conexiuni, modulele, offline
            if id == ID_OFFLINE {
                for m in module {
                    zone.push(Zona {
                        id: (*m).to_string(),
                        disponibila: true,
                        grup: Grup::Lucru,
                        icon: "cmp",
                        tasta: "",
                    });
                }
            }
            // o directie care a devenit modul nu se mai adauga a doua oara
            if zone.iter().any(|z| z.id == id) {
                continue;
            }
            zone.push(Zona {
                id: id.to_string(),
                disponibila,
                grup,
                icon,
                tasta,
            });
        }
        let (id, grup, disponibila, icon, tasta) = AJUTOR;
        zone.push(Zona {
            id: id.to_string(),
            disponibila,
            grup,
            icon,
            tasta,
        });
        Meniu {
            unde: Pornire::Intrare,
            ales: 0,
            bara: Bara {
                lata: true,
                deschisa: false,
                aleasa_de_om: false,
            },
            pas: 0,
            zone,
        }
    }

    /// Cati pasi de pornire s-au aratat. Cat tine intrarea, creste cu unul
    /// la fiecare bataie de ceas.
    pub fn pas(&self) -> usize {
        self.pas
    }

    /// Urmatorul pas al intrarii. Intoarce `true` cat mai e de aratat;
    /// `false` cand intrarea s-a terminat si se intra in prima zona.
    pub fn bate(&mut self, pasi: usize) -> bool {
        if self.unde != Pornire::Intrare {
            return false;
        }
        if self.pas < pasi {
            self.pas += 1;
            return true;
        }
        self.unde = Pornire::InZona;
        false
    }

    /// Orice tasta sau clic in timpul intrarii: se intra pe loc in aplicatie.
    /// Intoarce `true` daca intrarea chiar rula (deci nu s-a sarit altceva).
    pub fn sari_intrarea(&mut self) -> bool {
        if self.unde != Pornire::Intrare {
            return false;
        }
        self.unde = Pornire::InZona;
        true
    }

    /// Pornit direct in zona de conexiuni (`--fara-meniu`): fara intrare.
    pub fn direct_in_conectare(module: &[&str]) -> Self {
        Meniu {
            unde: Pornire::InZona,
            ..Meniu::nou(module)
        }
    }

    pub fn zone(&self) -> &[Zona] {
        &self.zone
    }

    /// Zona deschisa acum.
    pub fn zona(&self) -> &Zona {
        // `ales` e tinut in lista de `alege`, si lista nu e niciodata goala
        // (zonele fixe sunt in cod), deci indicele e valid
        &self.zone[self.ales.min(self.zone.len() - 1)]
    }

    /// Muta alegerea, fara sa iasa din lista. O alegere in afara listei ar
    /// lasa bara fara rand aprins.
    pub fn alege(&mut self, i: i32) {
        let ultim = self.zone.len().saturating_sub(1) as i32;
        self.ales = i.clamp(0, ultim) as usize;
    }

    /// Deschide zona cu id-ul dat. Intoarce `true` daca exista.
    pub fn deschide_id(&mut self, id: &str) -> bool {
        // ajutorul, setarile si jurnalul se arata peste ecranul de acum, nu
        // in locul lui: daca ar deveni zona aleasa, randul lor ar ramane
        // aprins peste ecranul celeilalte zone. Compararea offline e ecran
        // de la etapa 41 incoace, deci trece mai departe.
        if id == ID_AJUTOR || id == ID_CONFIGURARE || id == ID_JURNAL {
            self.bara.deschisa = false;
            return false;
        }
        let Some(i) = self.zone.iter().position(|z| z.id == id) else {
            return false;
        };
        self.ales = i;
        self.unde = Pornire::InZona;
        // bara stransa se inchide dupa ce s-a ales: altfel ar sta peste
        // continutul pe care omul s-a dus sa-l vada
        self.bara.deschisa = false;
        true
    }

    /// Zona al carei ecran „in curand" e deschis acum; `None` daca zona
    /// deschisa exista deja.
    pub fn in_curand(&self) -> Option<&Zona> {
        let z = self.zona();
        (!z.disponibila && self.unde == Pornire::InZona).then_some(z)
    }

    /// Butonul care ingusteaza sau lateste bara. De aici incolo, pe ecranul
    /// de acum, regula automata tace: omul a spus ce vrea.
    pub fn comuta_latimea(&mut self) {
        self.bara.lata = !self.bara.lata;
        self.bara.deschisa = false;
        self.bara.aleasa_de_om = true;
        tracing::debug!(target: "gmotion::app", lata = self.bara.lata, "bara: latimea aleasa de om");
    }

    /// Latimea barii la trecerea pe alt ecran (Mihai, 2026-12-07: „ecranul
    /// lateral ramane permanent deschis pana nu dau pe hide, trebuia sa faca
    /// asta by default cand intru intr-un anumit ecran").
    ///
    /// Regula: bara se strange singura in **Editor** si **Deploy** — acolo
    /// latimea e tot ce conteaza (doua panouri de cod alaturi, respectiv
    /// planul) — si se lateste la loc in rest. Un singur buton apasat de om
    /// opreste regula cat sta pe ecranul acela; la urmatoarea schimbare de
    /// ecran regula revine.
    ///
    /// `ecran_stramt` vine din `EcranAplicatie::bara_stransa`, care strange
    /// bara si pe celelalte ecrane cand fereastra e prea ingusta.
    ///
    /// Intoarce `true` daca s-a schimbat ceva (deci trebuie redesenat).
    pub fn aseaza_bara_pentru(&mut self, ecran_stramt: bool) -> bool {
        if self.bara.aleasa_de_om {
            return false;
        }
        let lata = !ecran_stramt;
        if self.bara.lata == lata {
            return false;
        }
        self.bara.lata = lata;
        self.bara.deschisa = false;
        tracing::debug!(target: "gmotion::app", lata, ecran_stramt, "bara: asezata de regula");
        true
    }

    /// Butonul de latime cand fereastra e prea ingusta pentru bara lata:
    /// bara nu se lateste (ar impinge ecranul afara din fereastra), ci se
    /// deschide peste continut, ca la o apasare pe ea (etapa 44).
    pub fn comuta_latimea_cat_incape(&mut self, incape_lata: bool) {
        if incape_lata || self.bara.lata {
            self.comuta_latimea();
        } else if self.bara.deschisa {
            self.inchide_bara();
        } else {
            self.deschide_bara();
        }
    }

    /// S-a schimbat ecranul: regula automata are din nou cuvantul.
    pub fn ecran_schimbat(&mut self) {
        tracing::debug!(target: "gmotion::app", "bara: ecran schimbat, regula are iar cuvantul");
        self.bara.aleasa_de_om = false;
    }

    /// Apasare pe bara stransa: o deschide peste continut.
    pub fn deschide_bara(&mut self) {
        if !self.bara.lata {
            self.bara.deschisa = true;
        }
    }

    /// Escape sau un clic in afara barii deschise.
    pub fn inchide_bara(&mut self) {
        self.bara.deschisa = false;
    }
}

/// Ce scrie in bara pentru o parte: baza aleasa, sau „neconectat" daca nu
/// s-a ales nimic. Numele serverului nu incape pe 150 px, iar baza e ce
/// conteaza cand te uiti la bara.
pub fn nume_conexiune(p: &gmotion_fereastra::model_conectare::Parte, limba: Limba) -> String {
    if p.baza.trim().is_empty() {
        texte_mod::texte(limba).neconectat.to_string()
    } else {
        p.baza.clone()
    }
}

/// Becul verde al unei parti: aprins doar cand conexiunea a fost probata cu
/// succes. „Netestata" nu e „conectat".
pub fn stare_buna(s: &gmotion_fereastra::model_conectare::StareConexiune) -> bool {
    matches!(
        s,
        gmotion_fereastra::model_conectare::StareConexiune::Conectat(_)
    )
}

/// Compararea obiectelor. **Nu are sesiuni stivuite sub ea**: randul duce la
/// compararea incarcata, daca exista; altfel la formularul de conectare, iar
/// fara conexiune probata si fara instantaneu, la ecranul care cere intai
/// conexiunea (`Stare::cere_conexiune`).
pub const ID_DIFF: &str = "diff-obiecte";

/// Randul „Sesiuni", retras sub Conexiuni: toate sesiunile salvate, pe
/// ecranul lor. **Nu e in `zone`**: e o sub-categorie a conexiunilor, deci
/// `Stare::lista_sesiuni` spune daca ecranul lui e deschis.
pub const ID_SESIUNI: &str = "sesiuni-salvate";

/// Prefixul id-ului unui rand de sesiune din bara: `sesiune:3`. Dupa el se
/// stie, la apasare, ca nu s-a apasat o zona, ci o comparare de reluat.
pub const ID_SESIUNE: &str = "sesiune:";

/// Indicele sesiunii din randul apasat, daca randul e o sesiune. E indicele
/// din `Conectare::recente`, pe care il cer `Stare::intra_in_sesiune`,
/// `redenumeste_sesiunea` si `ignora_recenta`.
pub fn indice_sesiune(id: &str) -> Option<i32> {
    id.strip_prefix(ID_SESIUNE)?.parse().ok()
}

/// Un rand retras sub o zona: fara pictograma, fara pastila.
fn rand_retras(id: String, titlu: String, detaliu: String, editabil: bool) -> ZonaUi {
    ZonaUi {
        id: id.into(),
        titlu: titlu.into(),
        grup: "".into(),
        icon: "".into(),
        curand: false,
        pilula: "".into(),
        tasta: "".into(),
        sub: true,
        detaliu: detaliu.into(),
        sesiuni: 0,
        editabil,
    }
}

/// Sesiunile comparari offline, pentru pastila zonei lor.
fn sesiuni_offline(
    sesiuni: &[gmotion_fereastra::model_conectare::Recenta],
) -> impl Iterator<Item = &gmotion_fereastra::model_conectare::Recenta> {
    sesiuni
        .iter()
        .filter(|r| r.auth == crate::stare::AUTH_OFFLINE)
}

/// Zonele barii, in doua liste: cele de lucru si cele de jos (configurare,
/// ajutor). Titlul grupului sta pe primul rand al grupului: bara deseneaza
/// un titlu doar unde gaseste unul, deci nu exista o a doua lista de grupuri
/// care s-ar putea desincroniza de zone. Fereastra si uneltele de captura o
/// cheama amandoua, ca bara din captura sa plece de pe acelasi drum.
pub fn zone_ui(
    m: &Meniu,
    limba: Limba,
    sesiuni: &[gmotion_fereastra::model_conectare::Recenta],
) -> (slint::ModelRc<ZonaUi>, slint::ModelRc<ZonaUi>) {
    let t = texte_mod::texte(limba);
    let mut lucru: Vec<ZonaUi> = Vec::new();
    let mut jos: Vec<ZonaUi> = Vec::new();
    let mut grup_pus: Option<Grup> = None;
    for z in m.zone() {
        let tx = z.texte(limba);
        let grup = if grup_pus == Some(z.grup) {
            ""
        } else {
            grup_pus = Some(z.grup);
            match z.grup {
                Grup::Lucru => t.grup_lucru,
                Grup::InCurand => t.grup_in_curand,
                // randurile de jos n-au titlu de grup: le separa linia
                Grup::Jos => "",
            }
        };
        let rand = ZonaUi {
            id: z.id.clone().into(),
            titlu: tx.titlu.into(),
            grup: grup.into(),
            icon: z.icon.into(),
            curand: !z.disponibila,
            pilula: if z.disponibila {
                "".into()
            } else {
                texte_mod::insigna_categorie(false, limba).into()
            },
            tasta: z.tasta.into(),
            sub: false,
            detaliu: "".into(),
            // Compararea offline poarta numarul sesiunilor ei; ele se
            // deschid ca taburi din editor (etapa 46), nu din bara.
            sesiuni: if z.id == ID_OFFLINE {
                i32::try_from(sesiuni_offline(sesiuni).count()).unwrap_or(i32::MAX)
            } else {
                0
            },
            editabil: false,
        };
        if z.grup == Grup::Jos {
            jos.push(rand);
        } else {
            lucru.push(rand);
        }
        if z.id == "conexiuni" {
            let n = sesiuni.len();
            lucru.push(rand_retras(
                ID_SESIUNI.to_string(),
                categorie(ID_SESIUNI, limba).map_or("?", |c| c.titlu).into(),
                if n == 0 {
                    String::new()
                } else {
                    format!("{n} {}", t.sesiuni_salvate)
                },
                false,
            ));
        }
        // Sesiunile offline **nu** se mai stivuiesc sub zona lor (Mihai,
        // 2026-12-11): sunt obiectele din Object Explorer-ul editorului
        // (etapa 46), iar in bara ramane doar pastila cu numarul lor.
    }
    (
        slint::ModelRc::new(slint::VecModel::from(lucru)),
        slint::ModelRc::new(slint::VecModel::from(jos)),
    )
}

#[cfg(test)]
mod teste {
    use super::*;

    fn meniu() -> Meniu {
        Meniu::nou(&["diff-obiecte"])
    }

    #[test]
    fn sesiunile_offline_sunt_doar_pastila_zonei_lor() {
        use gmotion_fereastra::model_conectare::Recenta;
        use slint::Model;
        let m = meniu();
        let s = |nume: &str, sursa: &str, auth: &str| Recenta {
            sursa: sursa.into(),
            nume: nume.into(),
            auth: auth.into(),
            progres: "3 revizuite".into(),
            cand: "ieri, 17:40".into(),
            ..Default::default()
        };
        let sesiuni = [
            s("", "A", "Windows"),
            s("", "Lipit 1a2b3c4d", crate::stare::AUTH_OFFLINE),
            s("Deploy mart", "Lipit 9f8e7d6c", crate::stare::AUTH_OFFLINE),
        ];
        let (lucru, _) = zone_ui(&m, Limba::Romana, &sesiuni);
        let randuri: Vec<(String, bool, i32)> = (0..lucru.row_count())
            .filter_map(|i| lucru.row_data(i))
            .map(|z| (z.id.to_string(), z.sub, z.sesiuni))
            .collect();
        let unde = |id: &str| {
            randuri
                .iter()
                .position(|(x, ..)| x == id)
                .unwrap_or_else(|| panic!("randul {id}: {randuri:?}"))
        };
        // randul „Sesiuni", imediat sub conexiuni
        assert_eq!(unde(ID_SESIUNI), unde("conexiuni") + 1);
        // compararea de obiecte n-are nici pastila, nici sesiuni dedesubt
        let d = unde(ID_DIFF);
        assert_eq!(randuri[d].2, 0, "compararea obiectelor n-are pastila");
        assert!(!randuri[d + 1].0.starts_with(ID_SESIUNE), "{randuri:?}");
        // sesiunile offline nu mai stau sub zona lor (sunt obiectele din
        // editor); zona poarta doar pastila cu numarul lor
        let o = unde(ID_OFFLINE);
        assert_eq!(randuri[o].2, 2, "pastila cu numarul sesiunilor offline");
        assert!(
            !randuri.iter().any(|(x, ..)| x.starts_with(ID_SESIUNE)),
            "{randuri:?}"
        );
        assert_eq!(indice_sesiune("sesiune:1"), Some(1));
        assert_eq!(indice_sesiune(ID_DIFF), None);
        assert_eq!(indice_sesiune(ID_SESIUNI), None);
        // randul „Sesiuni" e o zona, nu o sesiune: n-are creion si cruce
        let sesiuni_rand = randuri.iter().position(|(x, ..)| x == ID_SESIUNI);
        assert!(sesiuni_rand.is_some());
        let z = lucru.row_data(unde(ID_SESIUNI)).expect("randul Sesiuni");
        assert!(z.sub, "randul e retras sub conexiuni");
        assert!(!z.editabil);
        assert_eq!(z.detaliu.to_string(), "3 salvate");
    }

    #[test]
    fn conexiunile_sunt_prima_zona_si_modulul_vine_dupa() {
        let m = meniu();
        assert_eq!(m.zone()[0].id, "conexiuni");
        assert!(m.zone()[0].disponibila);
        assert_eq!(m.zone()[1].id, "diff-obiecte");
        assert!(m.zone()[1].disponibila);
        assert_eq!(m.zone()[1].icon, "cmp");
    }

    #[test]
    fn grupurile_vin_in_ordine_lucru_curand_jos() {
        let m = meniu();
        let g: Vec<Grup> = m.zone().iter().map(|z| z.grup).collect();
        let rang = |x: &Grup| match x {
            Grup::Lucru => 0,
            Grup::InCurand => 1,
            Grup::Jos => 2,
        };
        assert!(
            g.windows(2).all(|p| rang(&p[0]) <= rang(&p[1])),
            "grupurile nu sunt grupate: {g:?}"
        );
        assert_eq!(m.zone().last().unwrap().id, "ajutor");
        assert_eq!(m.zone().last().unwrap().tasta, "F1");
    }

    #[test]
    fn un_modul_nou_apare_in_bara_fara_sa_se_atinga_lista() {
        // exact rostul pornirii de la registru
        let m = Meniu::nou(&["diff-obiecte", "stoc2"]);
        assert!(m.zone().iter().any(|z| z.id == "stoc2" && z.disponibila));
    }

    #[test]
    fn o_directie_devenita_modul_nu_se_dubleaza() {
        let m = Meniu::nou(&["diff-obiecte", "configurare"]);
        assert_eq!(m.zone().iter().filter(|z| z.id == "configurare").count(), 1);
        assert!(
            m.zone()
                .iter()
                .find(|z| z.id == "configurare")
                .unwrap()
                .disponibila,
            "devenita modul, e disponibila"
        );
    }

    #[test]
    fn intrarea_ruleaza_o_data_si_apoi_se_intra_in_zona() {
        let mut m = meniu();
        assert_eq!(m.unde, Pornire::Intrare, "intrarea e prima");
        for i in 1..=3 {
            assert!(m.bate(3), "mai sunt pasi");
            assert_eq!(m.pas(), i);
        }
        assert!(!m.bate(3), "dupa ultimul pas, intrarea se termina");
        assert_eq!(m.unde, Pornire::InZona);
        // o bataie in plus nu scoate din aplicatie
        assert!(!m.bate(3));
        assert_eq!(m.unde, Pornire::InZona);
    }

    #[test]
    fn orice_tasta_sare_intrarea_o_singura_data() {
        let mut m = meniu();
        assert!(m.sari_intrarea(), "intrarea rula");
        assert_eq!(m.unde, Pornire::InZona);
        assert!(!m.sari_intrarea(), "a doua oara nu mai are ce sari");
    }

    #[test]
    fn fara_pasi_intrarea_nu_blocheaza() {
        // daca pornirea n-a avut nimic de raportat, intrarea se incheie
        let mut m = meniu();
        assert!(!m.bate(0));
        assert_eq!(m.unde, Pornire::InZona);
    }

    #[test]
    fn alegerea_nu_iese_din_lista() {
        let mut m = meniu();
        m.alege(-3);
        assert_eq!(m.ales, 0);
        m.alege(99);
        assert_eq!(m.ales, m.zone().len() - 1);
    }

    #[test]
    fn o_zona_nedisponibila_duce_la_in_curand() {
        let mut m = meniu();
        m.sari_intrarea();
        assert!(m.deschide_id("conexiuni"));
        assert!(m.in_curand().is_none(), "conexiunile exista");
        assert!(m.deschide_id("analiza-initiala"));
        assert_eq!(
            m.in_curand().map(|z| z.id.as_str()),
            Some("analiza-initiala")
        );
        // Kit SQL exista (etapa 36): nu mai e „in curand"
        assert!(m.deschide_id(ID_KIT));
        assert!(m.in_curand().is_none());
        assert_eq!(m.zona().grup, Grup::Lucru);
    }

    #[test]
    fn ajutorul_nu_devine_zona_aleasa() {
        // se deschide peste ecranul de acum: randul lui nu se aprinde si
        // zona ramane cea dinainte. Si nu poarta pastila „in curand".
        let mut m = meniu();
        m.sari_intrarea();
        m.deschide_id("conexiuni");
        m.deschide_bara();
        assert!(!m.deschide_id(ID_AJUTOR));
        assert_eq!(m.zona().id, "conexiuni");
        assert!(!m.bara.deschisa, "bara ramane deschisa peste ajutor");
        let ajutor = m.zone().iter().find(|z| z.id == ID_AJUTOR).unwrap();
        assert!(ajutor.disponibila, "ajutorul exista, nu e „in curand\"");
    }

    /// Compararea offline e un ecran de lucru (etapa 41): randul se aprinde
    /// ca al oricarei zone, si zona nu poarta pastila „in curand".
    #[test]
    fn compararea_offline_e_o_zona_de_lucru_cu_ecranul_ei() {
        let mut m = meniu();
        m.sari_intrarea();
        m.deschide_id("conexiuni");
        m.deschide_bara();
        assert!(m.deschide_id(ID_OFFLINE));
        assert_eq!(m.zona().id, ID_OFFLINE);
        assert!(!m.bara.deschisa);
        let z = m.zone().iter().find(|z| z.id == ID_OFFLINE).unwrap();
        assert!(z.disponibila, "panoul exista, nu e „in curand\"");
        assert_eq!(z.grup, Grup::Lucru);
        assert!(m.in_curand().is_none());
    }

    #[test]
    fn o_zona_inexistenta_nu_schimba_nimic() {
        let mut m = meniu();
        m.sari_intrarea();
        m.deschide_id("conexiuni");
        assert!(!m.deschide_id("nu-exista"));
        assert_eq!(m.zona().id, "conexiuni");
    }

    #[test]
    fn bara_stransa_se_deschide_la_apasare_si_se_inchide_dupa_alegere() {
        let mut m = meniu();
        assert!(m.bara.lata, "porneste lata");
        m.comuta_latimea();
        assert!(!m.bara.lata);
        assert!(!m.bara.deschisa);
        m.deschide_bara();
        assert!(m.bara.deschisa, "apasarea pe bara stransa o deschide");
        m.deschide_id("conexiuni");
        assert!(!m.bara.deschisa, "dupa alegere nu mai sta peste continut");
    }

    #[test]
    fn pe_fereastra_ingusta_butonul_de_latime_deschide_bara_peste_continut() {
        let mut m = meniu();
        m.comuta_latimea(); // stransa
        m.comuta_latimea_cat_incape(false);
        assert!(!m.bara.lata, "nu se lateste: ecranul ar iesi din fereastra");
        assert!(m.bara.deschisa);
        m.comuta_latimea_cat_incape(false);
        assert!(!m.bara.deschisa, "a doua apasare o inchide");
        m.comuta_latimea_cat_incape(true);
        assert!(m.bara.lata, "cand incape, se lateste ca inainte");
        m.comuta_latimea_cat_incape(false);
        assert!(!m.bara.lata, "lata se poate strange oricand");
    }

    #[test]
    fn bara_lata_nu_se_deschide_peste_continut() {
        // lata, n-are ce deschide: ar fi o stare in plus fara efect
        let mut m = meniu();
        m.deschide_bara();
        assert!(!m.bara.deschisa);
    }

    #[test]
    fn latirea_barii_inchide_deschiderea_peste_continut() {
        let mut m = meniu();
        m.comuta_latimea();
        m.deschide_bara();
        m.comuta_latimea();
        assert!(m.bara.lata);
        assert!(!m.bara.deschisa, "lata, nu mai are ce sta peste continut");
    }
}
