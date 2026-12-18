//! Sursa de obiecte de pe un SQL Server real, prin TDS nativ (`tiberius`).
//!
//! **Se strica astfel:** conexiunea nu se deschide, autentificarea e refuzata,
//! sau interogarea cade. Toate au cod propriu (`GM-DB-001`, `002`, `004`), ca
//! din raportul utilizatorului sa se vada imediat care din cele trei e.
//!
//! Aici se opreste asincronia: `tiberius` e async, dar tipul de aici tine un
//! runtime `tokio` propriu si expune metode sincrone. Vezi `sursa.rs` pentru de
//! ce.
//!
//! **Fara ODBC.** Versiunea Python construia un text de conexiune cu
//! `DRIVER={ODBC Driver 18 for SQL Server}` si cerea driverul instalat pe
//! masina tinta. TDS vorbit direct scoate cerinta. Vezi `JURNAL.md`.

use std::time::Duration;

use tiberius::{AuthMethod, Client, Config, Row};
use tokio::net::TcpStream;
use tokio_util::compat::TokioAsyncWriteCompatExt;

use crate::eroare::{valideaza_baza, valideaza_nume, Eroare, Redactat, Rezultat};
use crate::model::{
    Autentificare, Certificat, EvenimentDdl, EvenimentTrigger, InfoServer, MesajServer, Obiect,
    Setari, StareUpgrade, Tinta, TriggerDml, VerificareServer,
};
use crate::sursa::SursaObiecte;

/// Interogarea care aduce obiectele comparabile. Tipurile vin din
/// `gmotion_core::TIPURI_OBIECTE`, ca sa existe o singura definitie a ceea ce
/// „se compara": `P` procedura, `V` view, `FN`/`IF`/`TF` functii, `TR` trigger.
fn interogare_obiecte() -> String {
    let tipuri = gmotion_core::TIPURI_OBIECTE
        .iter()
        .map(|t| format!("'{t}'"))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "SELECT s.name, o.name, o.type, m.definition, \
         m.uses_ansi_nulls, m.uses_quoted_identifier, \
         OBJECTPROPERTY(o.object_id, 'IsEncrypted'), \
         CONVERT(nvarchar(19), o.modify_date, 120), \
         CONVERT(nvarchar(19), o.create_date, 120), \
         CAST(CASE WHEN EXISTS (SELECT 1 FROM sys.crypt_properties cp \
         WHERE cp.class = 1 AND cp.major_id = o.object_id) THEN 1 ELSE 0 END AS bit) \
         FROM sys.objects o \
         JOIN sys.schemas s ON s.schema_id = o.schema_id \
         JOIN sys.sql_modules m ON m.object_id = o.object_id \
         WHERE o.type IN ({tipuri}) \
         ORDER BY s.name, o.name"
    )
}

/// Perechile distincte obiect / program din tabela de audit DDL CharismaERP
/// (etapa 37). Tabela sau una din coloane lipsa = niciun rand, nu eroare: nu
/// e tabela de sistem. Interogarea propriu-zisa e in `EXEC`, ca o coloana
/// lipsa sa nu pice compilarea batch-ului inainte de `IF`.
const INTEROGARE_EVENIMENTE_DDL: &str = "\
IF OBJECT_ID(N'dbo.InstallationDataDDLEvents', N'U') IS NOT NULL \
   AND COL_LENGTH(N'dbo.InstallationDataDDLEvents', N'ObjectName') IS NOT NULL \
   AND COL_LENGTH(N'dbo.InstallationDataDDLEvents', N'ProgramName') IS NOT NULL \
    EXEC(N'SELECT DISTINCT CAST(ObjectName AS nvarchar(512)), \
        CAST(ProgramName AS nvarchar(512)) \
        FROM dbo.InstallationDataDDLEvents \
        WHERE ObjectName IS NOT NULL') \
ELSE \
    SELECT CAST(NULL AS nvarchar(512)), CAST(NULL AS nvarchar(512)) WHERE 1 = 0";

/// Colatiile si `LicensingServer` (extended property pe baza: `class = 0`,
/// cum o pune scriptul „baza licentiata" cu `sp_addextendedproperty` fara
/// nivel). Etapa 38.
const INTEROGARE_STARE_BAZA: &str = "SELECT \
     CAST(SERVERPROPERTY('Collation') AS nvarchar(128)), \
     CAST(DATABASEPROPERTYEX(DB_NAME(), 'Collation') AS nvarchar(128)), \
     (SELECT TOP 1 CAST(value AS nvarchar(512)) FROM sys.extended_properties \
      WHERE class = 0 AND name = N'LicensingServer')";

/// Triggerele DML cu evenimentele lor si ordinea `First` / `Last`. Un rand pe
/// (trigger, eveniment).
const INTEROGARE_TRIGGERE: &str = "SELECT \
     OBJECT_SCHEMA_NAME(t.parent_id), OBJECT_NAME(t.parent_id), t.name, \
     t.is_disabled, te.type_desc, te.is_first, te.is_last \
     FROM sys.triggers t \
     JOIN sys.trigger_events te ON te.object_id = t.object_id \
     WHERE t.parent_class = 1 \
     ORDER BY OBJECT_NAME(t.parent_id), t.name, te.type_desc";

/// `database_id > 4` sare peste master, tempdb, model si msdb. `state = 0`
/// inseamna ONLINE: o baza in restaurare ar da eroare la citire.
///
/// `HAS_DBACCESS`: o baza online in care utilizatorul n-are acces ar opri
/// toata citirea fara `--baze` (C11 din `cercetare/audit-qa-2026-11-22.md`).
const INTEROGARE_BAZE: &str = "SELECT name FROM sys.databases \
     WHERE database_id > 4 AND state = 0 AND HAS_DBACCESS(name) = 1 ORDER BY name";

const INTEROGARE_INFO: &str = "SELECT \
     CAST(SERVERPROPERTY('Edition') AS NVARCHAR(200)), \
     CAST(SERVERPROPERTY('ProductVersion') AS NVARCHAR(200)), \
     DATEDIFF(SECOND, (SELECT create_date FROM sys.databases WHERE name = 'tempdb'), GETDATE()), \
     (SELECT COUNT(*) FROM sys.databases WHERE database_id > 4 AND state = 0 AND HAS_DBACCESS(name) = 1)";

/// Cat asteptam deschiderea conexiunii: TCP, TLS si login, impreuna.
/// Versiunea Python folosea 30 s. Pana la audit acoperea doar TCP-ul; un
/// server care accepta conexiunea si apoi tace bloca programul la nesfarsit.
const TIMEOUT_CONECTARE: Duration = Duration::from_secs(30);

/// Cat poate dura o interogare. Citirea a ~21.000 de obiecte dureaza ~10 s pe
/// o retea locala; limita e larga, dar exista: un server care moare la
/// jumatatea raspunsului nu mai blocheaza programul.
const TIMEOUT_INTEROGARE: Duration = Duration::from_secs(600);

/// Cat asteptam raspunsul SQL Browser pentru o instanta numita.
const TIMEOUT_BROWSER: Duration = Duration::from_secs(2);

/// Portul pe care asculta SQL Browser.
const PORT_BROWSER: u16 = 1434;

type ClientTds = Client<tokio_util::compat::Compat<TcpStream>>;

pub struct SursaSqlServer {
    runtime: tokio::runtime::Runtime,
    tinta: Tinta,
    auth: Autentificare,
    /// Baza la care e legata conexiunea curenta. `tiberius` leaga clientul de o
    /// baza, deci schimbarea de baza cere reconectare. Dupa orice eroare
    /// conexiunea se arunca: una rupta la jumatatea unui raspuns nu mai e
    /// sigura (raman token-uri necitite).
    conexiune: Option<(String, ClientTds)>,
    /// `TIMEOUT_CONECTARE`, schimbabil doar in teste (un test de 30 s nu).
    timeout_conectare: Duration,
    /// Cate baze se citesc deodata in [`SursaObiecte::obiecte_multe`].
    paralelism: usize,
}

impl SursaSqlServer {
    /// Nu deschide nicio conexiune: doar valideaza. Conexiunea se face la
    /// primul apel care are nevoie de ea.
    pub fn nou(tinta: Tinta, auth: Autentificare) -> Rezultat<Self> {
        valideaza_nume(&tinta.server)?;
        if matches!(auth, Autentificare::Integrata) && !auth_integrata_disponibila() {
            return Err(Eroare::AuthIntegrataIndisponibila);
        }
        if let Certificat::Autoritate(cale) = &tinta.certificat {
            if !cale.is_file() {
                return Err(Eroare::Conectare {
                    server: tinta.server.clone(),
                    detaliu: format!("certificatul autoritatii {} nu exista", cale.display()),
                });
            }
        }
        // o data pe sesiune, nu la fiecare conexiune (Mihai, 2026-11-25: se
        // repeta de trei ori la o comparare si acoperea restul jurnalului)
        static AVERTIZAT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if tinta.certificat == Certificat::Nevalidat
            && !AVERTIZAT.swap(true, std::sync::atomic::Ordering::Relaxed)
        {
            tracing::warn!(
                target: "gmotion::db",
                server = %tinta.server,
                "certificatul serverului NU se verifica (ca in v3.4); pe o retea nesigura parola poate fi interceptata. Vezi --certificat"
            );
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|e| Eroare::Conectare {
                server: tinta.server.clone(),
                detaliu: format!("nu pot porni runtime-ul: {e}"),
            })?;
        Ok(SursaSqlServer {
            runtime,
            tinta,
            auth,
            conexiune: None,
            timeout_conectare: TIMEOUT_CONECTARE,
            paralelism: paralelism_implicit(),
        })
    }

    /// Cat se asteapta deschiderea conexiunii; implicit 30 s, ca in v3.4.
    /// Vine din `timeout_conectare_s` din configurare (F-B5).
    pub fn cu_timeout_conectare(mut self, d: Duration) -> Self {
        self.timeout_conectare = d;
        self
    }

    /// Cate baze deodata. `0` = cat spune masina ([`paralelism_implicit`]).
    /// Vine din `paralelism_citire` din configurare: pe un server cu doua
    /// fire, patru runtime-uri si patru deserializari de randuri pot fi mai
    /// rele decat doua (audit viteza 2026-12-16, K-VIT-DATE-2).
    #[must_use]
    pub fn cu_paralelism(mut self, n: usize) -> Self {
        self.paralelism = if n == 0 {
            paralelism_implicit()
        } else {
            n.min(PARALELISM_MAX)
        };
        self
    }

    fn configuratie(&self, baza: &str, gazda: &str, port: u16) -> Rezultat<Config> {
        valideaza_baza(baza)?;
        let mut c = Config::new();
        // `ADO string` ar fi mai scurt, dar numele de server si baza ar intra
        // intr-un text cu `;` ca separator — exact locul in care un nume
        // ostil poate injecta. Setarea campurilor evita problema.
        c.host(gazda);
        c.port(port);
        c.database(baza);
        match &self.tinta.certificat {
            Certificat::Nevalidat => c.trust_cert(),
            Certificat::Sistem => {}
            Certificat::Autoritate(cale) => c.trust_cert_ca(cale.display()),
        }
        c.authentication(match &self.auth {
            Autentificare::Sql { utilizator, parola } => AuthMethod::sql_server(utilizator, parola),
            Autentificare::Integrata => auth_integrata()?,
        });
        Ok(c)
    }

    fn conectare(&mut self, baza: &str) -> Rezultat<()> {
        if self.conexiune.as_ref().is_some_and(|(b, _)| b == baza) {
            return Ok(());
        }
        self.conexiune = None;
        valideaza_baza(baza)?;
        let server = self.tinta.server.clone();
        let a = interpreteaza_server(&server, self.tinta.port)?;

        tracing::info!(
            target: "gmotion::db",
            %server, %baza, auth = self.auth.eticheta(),
            "deschid conexiunea"
        );

        let client = self.runtime.block_on(async {
            tokio::time::timeout(self.timeout_conectare, async {
                let port = port_tinta(&a, &server).await?;
                let config = self.configuratie(baza, &a.gazda, port)?;
                deschide_client(config, &server, baza).await
            })
            .await
            .map_err(|_| timeout_conectare(&server, self.timeout_conectare))?
        })?;

        self.conexiune = Some((baza.to_string(), client));
        Ok(())
    }

    /// Cat poate dura o interogare. Cele de un rand (informatiile serverului
    /// la „Testeaza conexiunea", lista de baze) au timeout-ul conectarii, nu
    /// 600 s: un server care accepta login-ul si apoi tace tinea ecranul de
    /// conectare 10 minute (K-PLATFORMA-22). Citirea obiectelor pastreaza
    /// `TIMEOUT_INTEROGARE`.
    fn timeout_pentru(&self, sql: &str) -> Duration {
        if sql == INTEROGARE_INFO || sql == INTEROGARE_BAZE {
            self.timeout_conectare
        } else {
            TIMEOUT_INTEROGARE
        }
    }

    /// Ruleaza o interogare pe baza data si intoarce primul set de randuri.
    /// Orice eroare (si timeout-ul) arunca conexiunea.
    fn interogheaza(&mut self, baza: &str, sql: &str) -> Rezultat<Vec<Row>> {
        let limita = self.timeout_pentru(sql);
        self.conectare(baza)?;
        let Some((_, client)) = self.conexiune.as_mut() else {
            return Err(Eroare::Interogare {
                baza: baza.to_string(),
                detaliu: "conexiunea lipseste dupa conectare".into(),
            });
        };
        let eroare = |detaliu: String| Eroare::Interogare {
            baza: baza.to_string(),
            detaliu,
        };
        let t = std::time::Instant::now();
        let rez = self.runtime.block_on(async {
            tokio::time::timeout(limita, async {
                client
                    .query(sql, &[])
                    .await
                    .map_err(|e| eroare(e.to_string()))?
                    .into_first_result()
                    .await
                    .map_err(|e| eroare(e.to_string()))
            })
            .await
            .map_err(|_| eroare(format!("timeout dupa {} s", limita.as_secs())))?
        });
        // fiecare interogare in jurnal: cand o sesiune de pe alta masina
        // merge prost, jurnalul copiat spune ce a cerut aplicatia de la
        // server si cat a tinut (Mihai, 2026-12-07)
        match &rez {
            Ok(randuri) => tracing::debug!(
                target: "gmotion::db",
                %baza, sql = inceput_de_sql(sql), randuri = randuri.len(),
                ms = t.elapsed().as_millis(),
                "interogare"
            ),
            Err(e) => tracing::warn!(
                target: "gmotion::db",
                %baza, sql = inceput_de_sql(sql), ms = t.elapsed().as_millis(),
                eroare = %e,
                "interogare cazuta"
            ),
        }
        if rez.is_err() {
            self.conexiune = None;
        }
        rez
    }

    /// Tabelele unei baze, din interogarea de coloane consumata rand cu rand.
    /// Ca `interogheaza`: orice eroare arunca conexiunea.
    fn tabele(&mut self, baza: &str) -> Rezultat<Vec<Obiect>> {
        self.conectare(baza)?;
        let Some((_, client)) = self.conexiune.as_mut() else {
            return Err(Eroare::Interogare {
                baza: baza.to_string(),
                detaliu: "conexiunea lipseste dupa conectare".into(),
            });
        };
        let rez = self.runtime.block_on(tabele_in_flux(client, baza));
        if rez.is_err() {
            self.conexiune = None;
        }
        rez
    }

    /// Verificarea fara efecte pe conexiunea deschisa (vezi `verifica_cod`).
    fn verifica_pe_conexiune(
        &mut self,
        baza: &str,
        cod: &str,
        setari: Option<Setari>,
    ) -> Rezultat<VerificareServer> {
        let Some((_, client)) = self.conexiune.as_mut() else {
            return Err(Eroare::Interogare {
                baza: baza.to_string(),
                detaliu: "conexiunea lipseste dupa conectare".into(),
            });
        };
        let eroare = |detaliu: String| Eroare::Interogare {
            baza: baza.to_string(),
            detaliu,
        };
        let on = |b: bool| if b { "ON" } else { "OFF" };
        let (ansi, qi) = setari.map_or((true, true), |s| (s.ansi_nulls, s.quoted_identifier));
        self.runtime.block_on(async {
            tokio::time::timeout(TIMEOUT_INTEROGARE, async {
                // ce se cere simplu si nu trebuie sa dea eroare
                macro_rules! simplu {
                    ($sql:expr) => {
                        client
                            .simple_query($sql)
                            .await
                            .map_err(|e| eroare(e.to_string()))?
                            .into_results()
                            .await
                            .map_err(|e| eroare(e.to_string()))?
                    };
                }
                // setarile cu care se compileaza obiectul: `"x"` e nume sau sir
                simplu!(format!(
                    "SET ANSI_NULLS {}; SET QUOTED_IDENTIFIER {};",
                    on(ansi),
                    on(qi)
                ));
                let mut rez = VerificareServer::default();
                for mod_ in ["PARSEONLY", "NOEXEC"] {
                    simplu!(format!("SET {mod_} ON"));
                    // garda: in modul fara efecte, un SELECT nu intoarce nimic.
                    // Daca intoarce, modul nu e activ si codul ar rula de-a
                    // binelea: nu se trimite.
                    let proba = simplu!("SELECT 1 AS gmotion_proba");
                    if proba.iter().any(|r| !r.is_empty()) {
                        return Err(Eroare::VerificareNeconfirmata {
                            baza: baza.to_string(),
                            mod_: mod_.to_string(),
                        });
                    }
                    let trimis = match client.simple_query(cod).await {
                        Ok(s) => s.into_results().await.map(|_| ()),
                        Err(e) => Err(e),
                    };
                    let mesaj = match trimis {
                        Ok(()) => None,
                        Err(tiberius::error::Error::Server(t)) => Some(MesajServer {
                            numar: t.code(),
                            mesaj: t.message().to_string(),
                            linie: t.line(),
                        }),
                        Err(e) => return Err(eroare(e.to_string())),
                    };
                    simplu!(format!("SET {mod_} OFF"));
                    tracing::info!(target: "gmotion::db", %baza, mod_, eroare = ?mesaj, "cod verificat pe server");
                    if mod_ == "PARSEONLY" {
                        rez.sintaxa = mesaj;
                    } else {
                        rez.compilare = mesaj;
                    }
                }
                Ok(rez)
            })
            .await
            .map_err(|_| eroare(format!("timeout dupa {} s", TIMEOUT_INTEROGARE.as_secs())))?
        })
    }

    /// Verifica conexiunea si intoarce ce raporteaza serverul despre el insusi.
    /// Pentru ecranul de conectare si pentru `gmotion testeaza --server ...`
    /// (nu `gmotion diagnostic`, care nu se conecteaza nicaieri — comentariul
    /// de aici a fost gresit pana la auditul 2026-11-23).
    pub fn verifica(&mut self, baza: &str) -> Rezultat<InfoServer> {
        let randuri = self.interogheaza(baza, INTEROGARE_INFO)?;
        let Some(r) = randuri.first() else {
            return Err(Eroare::Interogare {
                baza: baza.to_string(),
                detaliu: "interogarea de informatii nu a intors niciun rand".into(),
            });
        };
        Ok(InfoServer {
            editie: text(r, 0, baza)?.unwrap_or("necunoscuta").to_string(),
            sistem: text(r, 1, baza)?.unwrap_or("necunoscut").to_string(),
            pornit_de_secunde: intreg(r, 2, baza)?.map(i64::from),
            nr_baze: intreg(r, 3, baza)?,
        })
    }
}

/// O coloana text. `try_get`, nu `get`: `get` da panica daca serverul
/// intoarce alt tip decat cel asteptat, iar serverul (sau cineva intre noi si
/// el) nu e de incredere. Gasit la audit.
/// Inceputul unei interogari, pentru jurnal: prima linie cu continut, cel
/// mult 90 de caractere. Interogarile noastre au zeci de linii; in jurnal e
/// de ajuns cat sa se recunoasca interogarea.
fn inceput_de_sql(sql: &str) -> String {
    let linie = sql
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("--"))
        .unwrap_or("");
    if linie.chars().count() > 90 {
        let taiat: String = linie.chars().take(90).collect();
        format!("{taiat}…")
    } else {
        linie.to_string()
    }
}

fn text<'a>(r: &'a Row, i: usize, baza: &str) -> Rezultat<Option<&'a str>> {
    r.try_get::<&str, _>(i).map_err(|e| Eroare::Interogare {
        baza: baza.to_string(),
        detaliu: format!("coloana {i}: {e}"),
    })
}

fn bit(r: &Row, i: usize, baza: &str) -> Rezultat<Option<bool>> {
    r.try_get::<bool, _>(i).map_err(|e| Eroare::Interogare {
        baza: baza.to_string(),
        detaliu: format!("coloana {i}: {e}"),
    })
}

fn intreg(r: &Row, i: usize, baza: &str) -> Rezultat<Option<i32>> {
    r.try_get::<i32, _>(i).map_err(|e| Eroare::Interogare {
        baza: baza.to_string(),
        detaliu: format!("coloana {i}: {e}"),
    })
}

/// `Debug` scris de mana, nu derivat: un `derive` ar tipari parola la primul
/// `dbg!` sau intr-un mesaj de panica. Tipul tine acreditari, deci nu are voie
/// sa aiba o reprezentare care le scurge.
impl std::fmt::Debug for SursaSqlServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SursaSqlServer")
            .field("server", &self.tinta.server)
            .field("port", &self.tinta.port)
            .field("auth", &self.auth.eticheta())
            .field("conectat_la", &self.conexiune.as_ref().map(|(b, _)| b))
            .finish_non_exhaustive()
    }
}

impl SursaObiecte for SursaSqlServer {
    fn identitate(&self) -> String {
        format!(
            "{}{}",
            self.tinta.server,
            self.tinta.port.map(|p| format!(":{p}")).unwrap_or_default()
        )
    }

    fn descriere(&self) -> String {
        let parola = match &self.auth {
            Autentificare::Sql { parola, .. } => format!(", parola {}", Redactat(parola)),
            Autentificare::Integrata => String::new(),
        };
        format!(
            "{}{} (auth {}{})",
            self.tinta.server,
            self.tinta.port.map(|p| format!(":{p}")).unwrap_or_default(),
            self.auth.eticheta(),
            parola
        )
    }

    fn baze(&mut self) -> Rezultat<Vec<String>> {
        // `master` exista mereu si nu cere drepturi speciale pentru lista.
        let randuri = self.interogheaza("master", INTEROGARE_BAZE)?;
        let mut out = Vec::with_capacity(randuri.len());
        for r in &randuri {
            if let Some(n) = text(r, 0, "master")? {
                out.push(n.to_string());
            }
        }
        Ok(out)
    }

    fn obiecte(&mut self, baza: &str) -> Rezultat<Vec<Obiect>> {
        let randuri = self.interogheaza(baza, &interogare_obiecte())?;
        let mut out = obiecte_din_randuri(&randuri, baza)?;
        // randurile brute nu mai trebuie: eliberate inainte de a doua
        // interogare, ca varful sa nu tina ambele seturi (K-VIT-DATE-3)
        drop(randuri);
        // si tabelele (etapa 28), ca obiecte de tip `U`, citite in flux
        out.extend(self.tabele(baza)?);
        Ok(out)
    }

    fn evenimente_ddl(&mut self, baza: &str) -> Rezultat<Vec<EvenimentDdl>> {
        valideaza_baza(baza)?;
        let randuri = self.interogheaza(baza, INTEROGARE_EVENIMENTE_DDL)?;
        evenimente_din_randuri(&randuri, baza)
    }

    fn stare_upgrade(&mut self, baza: &str) -> Rezultat<StareUpgrade> {
        valideaza_baza(baza)?;
        let randuri = self.interogheaza(baza, INTEROGARE_STARE_BAZA)?;
        let mut stare = StareUpgrade::default();
        if let Some(r) = randuri.first() {
            stare.colatie_server = text(r, 0, baza)?.unwrap_or_default().to_string();
            stare.colatie_baza = text(r, 1, baza)?.unwrap_or_default().to_string();
            stare.licensing_server = text(r, 2, baza)?.map(|v| v.trim().to_string());
        }
        let randuri = self.interogheaza(baza, INTEROGARE_TRIGGERE)?;
        let mut brute = Vec::with_capacity(randuri.len());
        for r in &randuri {
            brute.push(RandTrigger {
                schema: text(r, 0, baza)?.unwrap_or_default().to_string(),
                tabel: text(r, 1, baza)?.unwrap_or_default().to_string(),
                nume: text(r, 2, baza)?.unwrap_or_default().to_string(),
                dezactivat: bit(r, 3, baza)?.unwrap_or(false),
                fel: text(r, 4, baza)?.unwrap_or_default().to_string(),
                primul: bit(r, 5, baza)?.unwrap_or(false),
                ultimul: bit(r, 6, baza)?.unwrap_or(false),
            });
        }
        stare.triggere = triggere_din_randuri(brute);
        Ok(stare)
    }

    /// Trimite codul **fara efecte**, pe o conexiune proaspata aruncata la
    /// final: setarile de sesiune (`PARSEONLY`, `NOEXEC`,
    /// `QUOTED_IDENTIFIER`) nu raman pentru citirile de dupa.
    ///
    /// Intai `SET PARSEONLY ON` (sintaxa), apoi `SET NOEXEC ON` (compilarea),
    /// cu `ANSI_NULLS` / `QUOTED_IDENTIFIER` ale obiectului. Doua garduri:
    /// inainte de cod, un `SELECT 1` trebuie sa nu intoarca nimic
    /// (`GM-DB-013`); iar cu `SET NOEXEC` / `PARSEONLY` / `FMTONLY` chiar in
    /// cod nu se verifica deloc (`GM-DB-018`), fiindca ar dezarma gardul.
    /// `MesajServer` = numarul, mesajul si linia erorii (etapa 26).
    fn verifica_cod(
        &mut self,
        baza: &str,
        cod: &str,
        setari: Option<Setari>,
    ) -> Rezultat<VerificareServer> {
        // inainte de orice conexiune: codul nu pleaca daca isi schimba modul
        if let Some(comanda) = schimba_modul_fara_efecte(cod) {
            return Err(Eroare::VerificareCuModSchimbat { comanda });
        }
        self.conexiune = None;
        self.conectare(baza)?;
        let rez = self.verifica_pe_conexiune(baza, cod, setari);
        self.conexiune = None;
        rez
    }

    /// Pana la `self.paralelism` baze deodata ([`paralelism_implicit`], sau
    /// `paralelism_citire` din configurare), pe conexiuni separate, ca v3.4
    /// (4 conexiuni). Secvential, pe o retea cu latenta mare (VPN) citirea a
    /// doua baze CharismaERP a durat 48,6 s fata de 28,9 s in v3.4; pe LAN
    /// diferenta nu se vedea (19 s). Ordinea rezultatului e cea ceruta, iar
    /// prima eroare opreste tot (restul conexiunilor se inchid).
    fn obiecte_multe(
        &mut self,
        baze: &[String],
        progres: &mut dyn FnMut(usize, usize, &str) -> bool,
    ) -> Rezultat<Vec<(String, Vec<Obiect>)>> {
        for b in baze {
            valideaza_baza(b)?;
        }
        let n = baze.len();
        let server = self.tinta.server.clone();
        let a = interpreteaza_server(&server, self.tinta.port)?;
        let timeout = self.timeout_conectare;
        let paralelism = self.paralelism;
        tracing::info!(
            target: "gmotion::db",
            %server, baze = n, paralel = self.paralelism.min(n), auth = self.auth.eticheta(),
            "citesc bazele"
        );
        let rez = self.runtime.block_on(async {
            let port = tokio::time::timeout(timeout, port_tinta(&a, &server))
                .await
                .map_err(|_| timeout_conectare(&server, timeout))??;
            let mut configuratii = Vec::with_capacity(n);
            for b in baze {
                configuratii.push(self.configuratie(b, &a.gazda, port)?);
            }
            let mut configuratii = configuratii.into_iter();

            let mut in_lucru = tokio::task::JoinSet::new();
            let mut rezultate: Vec<Option<Vec<Obiect>>> = (0..n).map(|_| None).collect();
            let mut urmator = 0usize;
            let mut porneste = |in_lucru: &mut tokio::task::JoinSet<_>, i: usize| {
                let (config, baza, server) =
                    (configuratii.next(), baze[i].clone(), server.clone());
                in_lucru.spawn(async move {
                    let Some(config) = config else {
                        return (i, Err(Eroare::Conectare { server, detaliu: "configuratie lipsa".into() }));
                    };
                    (i, citeste_baza(config, &server, &baza, timeout).await)
                });
            };
            // `false` de la progres = „Anuleaza": nu se mai porneste nimic,
            // iar ce s-a pornit se duce pana la capat (o citire in curs nu se
            // poate rupe la jumatate fara sa lase conexiunea nesigura)
            let mut oprit = false;
            while urmator < n && in_lucru.len() < paralelism {
                if !progres(urmator, n, &baze[urmator]) {
                    oprit = true;
                    break;
                }
                porneste(&mut in_lucru, urmator);
                urmator += 1;
            }
            while let Some(gata) = in_lucru.join_next().await {
                let (i, r) = gata.map_err(|e| Eroare::Conectare {
                    server: server.clone(),
                    detaliu: format!("citirea s-a intrerupt: {e}"),
                })?;
                let ob = r?; // prima eroare: JoinSet-ul se arunca, conexiunile se inchid
                tracing::debug!(target: "gmotion::db", baza = %baze[i], nr = ob.len(), "obiecte citite");
                rezultate[i] = Some(ob);
                if urmator < n && !oprit {
                    if progres(urmator, n, &baze[urmator]) {
                        porneste(&mut in_lucru, urmator);
                        urmator += 1;
                    } else {
                        oprit = true;
                    }
                }
            }
            Ok((rezultate, oprit))
        })?;
        let (rez, oprit) = rez;
        if oprit {
            // doar bazele terminate, in ordine, pana la prima nepornita: cine
            // cheama vede oprirea dupa numarul lor
            let gata: Vec<(String, Vec<Obiect>)> = baze
                .iter()
                .cloned()
                .zip(rez)
                .map_while(|(b, o)| o.map(|o| (b, o)))
                .collect();
            tracing::info!(target: "gmotion::db", cerute = n, citite = gata.len(), "citirea bazelor a fost oprita");
            return Ok(gata);
        }
        progres(n, n, "");
        Ok(baze
            .iter()
            .cloned()
            .zip(rez.into_iter().map(Option::unwrap_or_default))
            .collect())
    }
}

/// Cate baze se citesc deodata, cand nu spune nimeni altceva: ca in v3.4
/// (patru), dar niciodata mai multe decat are masina de dus, si cel putin
/// doua — castigul pe retea cu latenta mare vine din suprapunere, nu din
/// procesor (audit viteza 2026-12-16, K-VIT-DATE-2).
#[must_use]
pub fn paralelism_implicit() -> usize {
    let fire = std::thread::available_parallelism().map_or(2, std::num::NonZeroUsize::get);
    fire.clamp(2, PARALELISM_IMPLICIT_MAX)
}

/// Peste atat nu se trece nici din configurare: fiecare conexiune e un
/// runtime, o conexiune TCP si o deserializare de randuri in plus.
pub const PARALELISM_MAX: usize = 16;

/// Cat ia `paralelism_implicit` cel mult, ca in v3.4.
const PARALELISM_IMPLICIT_MAX: usize = 4;

fn timeout_conectare(server: &str, durata: Duration) -> Eroare {
    Eroare::Conectare {
        server: server.to_string(),
        detaliu: format!(
            "timeout dupa {} s (TCP, TLS si autentificare)",
            durata.as_secs()
        ),
    }
}

/// Portul TCP la care se conecteaza: cel dat, cel spus de SQL Browser pentru
/// o instanta numita, sau 1433.
async fn port_tinta(a: &Adresa, server: &str) -> Rezultat<u16> {
    Ok(match (a.port, &a.instanta) {
        (Some(p), _) => p,
        (None, Some(i)) => rezolva_port_instanta(&a.gazda, PORT_BROWSER, i, server).await?,
        (None, None) => 1433,
    })
}

/// TCP, TLS si login. Timeout-ul il pune apelantul.
async fn deschide_client(config: Config, server: &str, baza: &str) -> Rezultat<ClientTds> {
    let tcp = TcpStream::connect(config.get_addr())
        .await
        .map_err(|e| Eroare::Conectare {
            server: server.to_string(),
            detaliu: e.to_string(),
        })?;
    tcp.set_nodelay(true).ok();
    Client::connect(config, tcp.compat_write())
        .await
        .map_err(|e| clasifica_conectare(server, baza, e))
}

/// O baza, pe o conexiune proprie: deschidere, interogare, conversie.
async fn citeste_baza(
    config: Config,
    server: &str,
    baza: &str,
    timeout: Duration,
) -> Rezultat<Vec<Obiect>> {
    let mut client = tokio::time::timeout(timeout, deschide_client(config, server, baza))
        .await
        .map_err(|_| timeout_conectare(server, timeout))??;
    let eroare = |detaliu: String| Eroare::Interogare {
        baza: baza.to_string(),
        detaliu,
    };
    let t = std::time::Instant::now();
    let sql = interogare_obiecte();
    let randuri = tokio::time::timeout(TIMEOUT_INTEROGARE, async {
        client
            .query(sql.as_str(), &[])
            .await
            .map_err(|e| eroare(e.to_string()))?
            .into_first_result()
            .await
            .map_err(|e| eroare(e.to_string()))
    })
    .await
    .map_err(|_| eroare(format!("timeout dupa {} s", TIMEOUT_INTEROGARE.as_secs())))??;
    tracing::debug!(
        target: "gmotion::db",
        %baza, randuri = randuri.len(), ms = t.elapsed().as_millis(),
        "obiecte citite de pe server"
    );
    let mut out = obiecte_din_randuri(&randuri, baza)?;
    // randurile brute nu mai trebuie (K-VIT-DATE-3)
    drop(randuri);
    // si tabelele (etapa 28), pe aceeasi conexiune, citite in flux
    out.extend(tabele_in_flux(&mut client, baza).await?);
    Ok(out)
}

/// Interogarea de coloane, consumata rand cu rand in loc de `Vec<Row>` intreg.
///
/// A doua interogare pe baza intoarce **un rand pe coloana**, nu pe tabel: pe
/// o baza cu mii de tabele a zeci de coloane sunt sute de mii de randuri.
/// `into_first_result()` le tinea pe toate in memorie inainte de conversie,
/// deci varful era „randuri brute + obiecte convertite" in acelasi timp — iar
/// paginarea, nu procesorul, e cea care se simte ca sacadare (K-VIT-DATE-3).
async fn tabele_in_flux(client: &mut ClientTds, baza: &str) -> Rezultat<Vec<Obiect>> {
    use futures_util::TryStreamExt as _;
    let eroare = |detaliu: String| Eroare::Interogare {
        baza: baza.to_string(),
        detaliu,
    };
    let t = std::time::Instant::now();
    let rez = tokio::time::timeout(TIMEOUT_INTEROGARE, async {
        let mut flux = client
            .query(crate::tabele::INTEROGARE_TABELE, &[])
            .await
            .map_err(|e| eroare(e.to_string()))?
            .into_row_stream();
        let mut strange = crate::tabele::StrangeTabele::nou();
        let mut randuri: usize = 0;
        while let Some(r) = flux.try_next().await.map_err(|e| eroare(e.to_string()))? {
            adauga_rand_coloana(&mut strange, &r, baza)?;
            randuri += 1;
        }
        Ok::<_, Eroare>((strange.termina(), randuri))
    })
    .await
    .map_err(|_| eroare(format!("timeout dupa {} s", TIMEOUT_INTEROGARE.as_secs())))?;
    match &rez {
        Ok((tabele, randuri)) => tracing::debug!(
            target: "gmotion::db",
            %baza, randuri = *randuri, tabele = tabele.len(),
            ms = t.elapsed().as_millis(),
            "coloane citite de pe server, in flux"
        ),
        Err(e) => tracing::warn!(
            target: "gmotion::db",
            %baza, ms = t.elapsed().as_millis(), eroare = %e,
            "citirea coloanelor a cazut"
        ),
    }
    rez.map(|(tabele, _)| tabele)
}

/// Un rand de coloana, dat direct acumulatorului de tabele.
///
/// Schema, numele tabelului si datele lui se dau ca `&str` imprumutat din
/// `Row`: acumulatorul le copiaza doar cand se schimba tabelul, nu pe fiecare
/// coloana. Inainte, fiecare rand de coloana trecea printr-un tuplu cu patru
/// `String` si doua `Option<String>` (K-VIT-DATE-3).
fn adauga_rand_coloana(
    strange: &mut crate::tabele::StrangeTabele,
    r: &Row,
    baza: &str,
) -> Rezultat<()> {
    strange.adauga(
        text(r, 0, baza)?.unwrap_or_default(),
        text(r, 1, baza)?.unwrap_or_default(),
        crate::tabele::Coloana {
            nume: text(r, 2, baza)?.unwrap_or_default().to_string(),
            tip: text(r, 3, baza)?.unwrap_or_default().to_string(),
            lungime: intreg(r, 4, baza)?.unwrap_or(0),
            precizie: intreg(r, 5, baza)?.unwrap_or(0),
            scala: intreg(r, 6, baza)?.unwrap_or(0),
            null: bit(r, 7, baza)?.unwrap_or(true),
            identitate: bit(r, 8, baza)?.unwrap_or(false),
        },
        text(r, 9, baza)?,
        text(r, 10, baza)?,
    );
    Ok(())
}

/// Un rand din `INTEROGARE_TRIGGERE`, inainte de grupare.
struct RandTrigger {
    schema: String,
    tabel: String,
    nume: String,
    dezactivat: bool,
    fel: String,
    primul: bool,
    ultimul: bool,
}

/// Randurile (trigger, eveniment) grupate pe trigger. Separat de retea, ca sa
/// se poata testa.
fn triggere_din_randuri(randuri: Vec<RandTrigger>) -> Vec<TriggerDml> {
    let mut out: Vec<TriggerDml> = Vec::new();
    for r in randuri {
        let ev = EvenimentTrigger {
            fel: r.fel.trim().to_uppercase(),
            primul: r.primul,
            ultimul: r.ultimul,
        };
        match out
            .last_mut()
            .filter(|t| t.nume == r.nume && t.tabel == r.tabel && t.schema == r.schema)
        {
            Some(t) => t.evenimente.push(ev),
            None => out.push(TriggerDml {
                schema: r.schema,
                tabel: r.tabel,
                nume: r.nume,
                activ: !r.dezactivat,
                evenimente: vec![ev],
            }),
        }
    }
    out
}

/// Randurile interogarii de evenimente DDL. Un program lipsa (`NULL`) devine
/// text gol: perechea tot spune ca obiectul a fost atins.
fn evenimente_din_randuri(randuri: &[Row], baza: &str) -> Rezultat<Vec<EvenimentDdl>> {
    let mut out = Vec::with_capacity(randuri.len());
    for r in randuri {
        let Some(obiect) = text(r, 0, baza)? else {
            continue;
        };
        out.push(EvenimentDdl {
            obiect: obiect.trim().to_string(),
            program: text(r, 1, baza)?.unwrap_or_default().trim().to_string(),
        });
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// `SET NOEXEC` / `PARSEONLY` / `FMTONLY` in codul de verificat (doar in cod,
/// nu in comentarii sau siruri, dupa `gmotion_core::lexer`), ca text:
/// trimis dupa `SET NOEXEC ON`, ar reactiva executia (K-PLATFORMA-19). Si in
/// lista (`SET NOCOUNT, NOEXEC OFF`).
fn schimba_modul_fara_efecte(cod: &str) -> Option<String> {
    use gmotion_core::lexer::{segmente, Fel};
    let mut cuvinte: Vec<String> = Vec::new();
    for s in segmente(cod) {
        if s.fel == Fel::Cod {
            cuvinte.extend(
                cod[s.start..s.sfarsit]
                    .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '@'))
                    .filter(|w| !w.is_empty())
                    .map(str::to_ascii_lowercase),
            );
        } else if !matches!(s.fel, Fel::ComentariuLinie | Fel::ComentariuBloc) {
            // un sir sau un nume intrerupe lista unui `SET`
            cuvinte.push(String::new());
        }
    }
    for (i, w) in cuvinte.iter().enumerate() {
        // `SET @x = ...` e atribuire, nu optiune
        if w != "set" || cuvinte.get(i + 1).is_some_and(|o| o.starts_with('@')) {
            continue;
        }
        for o in cuvinte[i + 1..]
            .iter()
            .take(10)
            .take_while(|o| !matches!(o.as_str(), "on" | "off" | ""))
        {
            if matches!(o.as_str(), "noexec" | "parseonly" | "fmtonly") {
                return Some(format!("SET {}", o.to_ascii_uppercase()));
            }
        }
    }
    None
}

/// Randurile interogarii de obiecte, ca `Obiect`.
fn obiecte_din_randuri(randuri: &[Row], baza: &str) -> Rezultat<Vec<Obiect>> {
    let mut out = Vec::with_capacity(randuri.len());
    let mut fara_definitie: Vec<(String, Option<i32>)> = Vec::new();
    for r in randuri {
        let schema = text(r, 0, baza)?.unwrap_or("dbo");
        let nume = text(r, 1, baza)?.unwrap_or_default();
        // Obiect criptat (WITH ENCRYPTION): definitia e NULL. Se pastreaza
        // cu definitie goala, ca sa nu para „lipsa" in tinta — altfel
        // deploy-ul ar suprascrie un obiect criptat al furnizorului.
        let definitie = text(r, 3, baza)?;
        if definitie.is_none() {
            fara_definitie.push((format!("{schema}.{nume}"), intreg(r, 6, baza)?));
        }
        out.push(Obiect {
            schema: schema.to_string(),
            nume: nume.to_string(),
            tip: text(r, 2, baza)?.unwrap_or_default().trim().to_string(),
            definitie: definitie.unwrap_or_default().to_string(),
            setari: match (bit(r, 4, baza)?, bit(r, 5, baza)?) {
                (Some(ansi_nulls), Some(quoted_identifier)) => Some(Setari {
                    ansi_nulls,
                    quoted_identifier,
                }),
                _ => None,
            },
            modificat: text(r, 7, baza)?.map(str::to_string),
            creat: text(r, 8, baza)?.map(str::to_string),
            semnat: bit(r, 9, baza)?.unwrap_or(false),
        });
    }
    // O singura linie pe baza, nu una pe obiect: o baza de furnizor cu mii de
    // obiecte criptate inseamna mii de perechi formatare+scriere in jurnal,
    // chiar in mijlocul citirii (K-VIT-DATE-4). Numarul si primele nume spun
    // acelasi lucru.
    let criptate: Vec<&str> = fara_definitie
        .iter()
        .filter(|(_, criptat)| *criptat == Some(1))
        .map(|(n, _)| n.as_str())
        .collect();
    if !criptate.is_empty() {
        tracing::warn!(
            target: "gmotion::db",
            %baza, numar = criptate.len(), obiecte = %primele(&criptate, 5),
            "obiecte fara definitie (criptate): nu se compara si nu se deployeaza"
        );
    }
    verifica_definitiile(baza, &fara_definitie)?;
    Ok(out)
}

/// Primele `cate` nume, lipite, cu `, ...` daca sunt mai multe. Aceeasi forma
/// in jurnal si in eroare: cine citeste jurnalul si cine citeste mesajul de
/// eroare vad acelasi lucru.
fn primele(nume: &[&str], cate: usize) -> String {
    let mut out = nume
        .iter()
        .take(cate)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    if nume.len() > cate {
        out.push_str(", ...");
    }
    out
}

/// Obiectele fara definitie: criptate (`IsEncrypted = 1`) sunt in regula si
/// raman „criptat". Restul inseamna ca utilizatorul n-are `VIEW DEFINITION`:
/// pana la auditul QA (F-B2) apareau toate „criptate", iar compararea parea
/// reusita desi nu vazuse niciun cod. Acum e eroare, cu primele nume.
fn verifica_definitiile(baza: &str, fara_definitie: &[(String, Option<i32>)]) -> Rezultat<()> {
    let fara_drept: Vec<&str> = fara_definitie
        .iter()
        .filter(|(_, criptat)| *criptat != Some(1))
        .map(|(n, _)| n.as_str())
        .collect();
    if fara_drept.is_empty() {
        return Ok(());
    }
    Err(Eroare::FaraDreptDefinitie {
        baza: baza.to_string(),
        numar: fara_drept.len(),
        exemple: primele(&fara_drept, 5),
    })
}

/// Erorile de la deschiderea conexiunii: parola gresita, baza inaccesibila sau
/// server inaccesibil, fiecare cu codul ei, ca utilizatorul sa stie daca sa
/// verifice reteaua, acreditarile sau numele bazei. Erorile de interogare nu
/// trec pe aici (sunt `GM-DB-004`): pana la audit treceau, si o interogare
/// respinsa aparea ca „nu pot deschide conexiunea", marcata ca reincercabila.
#[derive(Debug, PartialEq, Eq)]
enum FelConectare {
    Autentificare,
    BazaLipsa,
    Retea,
}

/// Ce inseamna codul de eroare al serverului la conectare. 18486 (cont
/// blocat), 18487 (parola expirata) si 18488 (parola trebuie schimbata) sunt
/// tot autentificare: pana la auditul QA (F-B6) ieseau „nu pot deschide
/// conexiunea", deci omul reincerca in loc sa-si schimbe parola.
fn cod_conectare(cod: Option<u32>) -> FelConectare {
    match cod {
        Some(18456 | 18452 | 18451 | 18486 | 18487 | 18488) => FelConectare::Autentificare,
        // 4060: „Cannot open database requested by the login": baza nu exista,
        // e offline, sau utilizatorul nu are acces la ea.
        Some(4060) => FelConectare::BazaLipsa,
        _ => FelConectare::Retea,
    }
}

fn clasifica_conectare(server: &str, baza: &str, e: tiberius::error::Error) -> Eroare {
    let cod = match &e {
        tiberius::error::Error::Server(t) => Some(t.code()),
        _ => None,
    };
    match cod_conectare(cod) {
        FelConectare::Autentificare => Eroare::Autentificare {
            server: server.to_string(),
            detaliu: e.to_string(),
        },
        FelConectare::BazaLipsa => Eroare::BazaLipsa {
            server: server.to_string(),
            baza: baza.to_string(),
        },
        FelConectare::Retea => Eroare::Conectare {
            server: server.to_string(),
            detaliu: e.to_string(),
        },
    }
}

/// Autentificarea integrata Windows (SSPI) exista doar pe Windows. Pe Linux
/// `tiberius` o ofera prin Kerberos/GSSAPI, dar asta ar cere o configurare de
/// domeniu care nu are rost in dezvoltare — deci aici se raporteaza cinstit ca
/// nu e disponibila, in loc sa esueze mai tarziu cu un mesaj obscur.
pub fn auth_integrata_disponibila() -> bool {
    cfg!(windows)
}

/// Unde se deschide conexiunea TCP, din ce a scris utilizatorul.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Adresa {
    gazda: String,
    port: Option<u16>,
    instanta: Option<String>,
}

/// Interpreteaza numele de server cum o face si driverul ODBC folosit de
/// versiunea Python: `GAZDA`, `GAZDA\INSTANTA`, `GAZDA,PORT`, iar `.` e
/// calculatorul curent. Alte forme ODBC (`tcp:`, `(local)`, spatii) nu trec de
/// `valideaza_nume`, care ruleaza inainte, in `SursaSqlServer::nou`.
///
/// Fara asta, `SRV01\SQLEXPRESS` ajungea intreg la DNS („No such host is
/// known") — regresie fata de Python, gasita la prima rulare pe o baza reala.
fn interpreteaza_server(server: &str, port: Option<u16>) -> Rezultat<Adresa> {
    // un nume de server scris gresit e eroare de nume (GM-DB-010), nu de
    // conexiune: aceea e socotita reincercabila, iar o reincercare n-are ce
    // repara aici (auditul 2026-11-23)
    let gresit = |detaliu: String| Eroare::NumeInvalid(format!("{server}: {detaliu}"));
    let (rest, port_din_nume) = match server.rsplit_once(',') {
        Some((r, p)) => {
            let p: u16 = p
                .parse()
                .map_err(|_| gresit(format!("portul {p:?} dupa virgula nu e un numar valid")))?;
            (r, Some(p))
        }
        None => (server, None),
    };
    let port = match (port, port_din_nume) {
        (Some(a), Some(b)) if a != b => {
            return Err(gresit(format!(
                "portul e dat de doua ori, diferit: --port {a} si ,{b} in nume"
            )))
        }
        (a, b) => a.or(b),
    };
    let (gazda, instanta) = match rest.split_once('\\') {
        Some((g, "")) => return Err(gresit(format!("lipseste numele instantei dupa {g:?}\\"))),
        Some((g, i)) => (g, Some(i.to_string())),
        None => (rest, None),
    };
    let gazda = match gazda {
        "" | "." => "localhost",
        g => g,
    };
    Ok(Adresa {
        gazda: gazda.to_string(),
        port,
        instanta,
    })
}

/// Portul unei instante numite, intrebat de la SQL Browser (SSRP, UDP).
///
/// Cod propriu in locul `connect_named` din `tiberius`, din trei motive gasite
/// la audit: (1) un raspuns de 1-2 octeti dadea panica in `tiberius`, deci
/// oricine de pe LAN putea opri aplicatia; (2) socket-ul nu era conectat, deci
/// primul raspuns de la **oricine** alegea portul; (3) nu se verifica numele
/// instantei din raspuns. Aici socket-ul UDP e conectat la gazda intrebata
/// (sistemul arunca datagramele venite de la altcineva), raspunsul trece prin
/// parserul validat din `descoperire`, si se ia doar instanta ceruta.
async fn rezolva_port_instanta(
    gazda: &str,
    port_browser: u16,
    instanta: &str,
    server: &str,
) -> Rezultat<u16> {
    let eroare = |detaliu: String| Eroare::Conectare {
        server: server.to_string(),
        detaliu: format!(
            "{detaliu}. Instanta numita {instanta:?}: portul ei il spune serviciul \
             SQL Browser (UDP {port_browser}). Verifica ca SQL Browser ruleaza pe server \
             si ca instanta exista, sau da portul direct cu --port"
        ),
    };
    let adrese: Vec<std::net::SocketAddr> = tokio::net::lookup_host((gazda, port_browser))
        .await
        .map_err(|e| eroare(format!("nu pot rezolva {gazda}: {e}")))?
        .collect();
    let mut ultima = format!("{gazda} nu are nicio adresa");
    for adr in adrese {
        let local: std::net::SocketAddr = if adr.is_ipv4() {
            (std::net::Ipv4Addr::UNSPECIFIED, 0).into()
        } else {
            (std::net::Ipv6Addr::UNSPECIFIED, 0).into()
        };
        let incercare = async {
            let sock = tokio::net::UdpSocket::bind(local).await?;
            sock.connect(adr).await?;
            let mut cerere = vec![0x04u8];
            cerere.extend_from_slice(instanta.as_bytes());
            sock.send(&cerere).await?;
            let mut tampon = vec![0u8; 65_536];
            let n = sock.recv(&mut tampon).await?;
            tampon.truncate(n);
            Ok::<_, std::io::Error>(tampon)
        };
        match tokio::time::timeout(TIMEOUT_BROWSER, incercare).await {
            Err(_) => {
                ultima = format!(
                    "SQL Browser de la {adr} nu a raspuns in {} s",
                    TIMEOUT_BROWSER.as_secs()
                )
            }
            Ok(Err(e)) => ultima = format!("SQL Browser de la {adr}: {e}"),
            Ok(Ok(raspuns)) => {
                let gasita = crate::descoperire::parseaza_raspuns(&raspuns, &adr.ip().to_string())
                    .into_iter()
                    .find(|i| {
                        i.server
                            .rsplit_once('\\')
                            .is_some_and(|(_, n)| n.eq_ignore_ascii_case(instanta))
                    });
                match gasita.and_then(|i| i.port) {
                    Some(p) => return Ok(p),
                    None => {
                        ultima = format!("raspunsul de la {adr} nu contine instanta cu port TCP")
                    }
                }
            }
        }
    }
    Err(eroare(ultima))
}

#[cfg(windows)]
fn auth_integrata() -> Rezultat<AuthMethod> {
    Ok(AuthMethod::Integrated)
}

#[cfg(not(windows))]
fn auth_integrata() -> Rezultat<AuthMethod> {
    Err(Eroare::AuthIntegrataIndisponibila)
}

#[cfg(test)]
mod teste {
    use super::*;

    fn adresa(gazda: &str, port: Option<u16>, instanta: Option<&str>) -> Adresa {
        Adresa {
            gazda: gazda.into(),
            port,
            instanta: instanta.map(Into::into),
        }
    }

    /// In jurnal intra prima linie cu continut a interogarii, scurtata:
    /// interogarile noastre au zeci de linii, iar comentariile de la inceput
    /// n-ar spune ce s-a cerut.
    #[test]
    fn jurnalul_arata_inceputul_interogarii() {
        assert_eq!(
            inceput_de_sql("-- un comentariu\n\n  SELECT 1\nFROM t"),
            "SELECT 1"
        );
        let lung = format!("SELECT {}", "a".repeat(200));
        let scurt = inceput_de_sql(&lung);
        assert_eq!(scurt.chars().count(), 91, "90 de caractere plus semnul");
        assert!(scurt.ends_with('\u{2026}'));
        assert_eq!(inceput_de_sql(""), "");
    }

    #[test]
    fn contul_blocat_si_parola_expirata_sunt_autentificare() {
        for c in [18456, 18486, 18487, 18488] {
            assert_eq!(cod_conectare(Some(c)), FelConectare::Autentificare, "{c}");
        }
        assert_eq!(cod_conectare(Some(4060)), FelConectare::BazaLipsa);
        assert_eq!(cod_conectare(None), FelConectare::Retea);
    }

    /// F-B2: o definitie lipsa fara `IsEncrypted = 1` e drept lipsa, nu
    /// obiect criptat.
    #[test]
    fn definitia_lipsa_fara_criptare_e_drept_lipsa() {
        assert!(verifica_definitiile("B", &[]).is_ok());
        assert!(verifica_definitiile("B", &[("dbo.c".into(), Some(1))]).is_ok());
        let e = verifica_definitiile(
            "B",
            &[
                ("dbo.c".into(), Some(1)),
                ("dbo.p".into(), Some(0)),
                ("dbo.q".into(), None),
            ],
        )
        .unwrap_err();
        assert_eq!(e.cod(), "GM-DB-014");
        let m = e.to_string();
        assert!(
            m.contains("VIEW DEFINITION") && m.contains("dbo.p, dbo.q"),
            "{m}"
        );
        assert!(!m.contains("dbo.c"), "{m}");
    }

    /// K-VIT-DATE-4: lista de nume e aceeasi in jurnal si in eroare.
    #[test]
    fn primele_nume_se_taie_la_cate_cere_apelantul() {
        assert_eq!(primele(&[], 5), "");
        assert_eq!(primele(&["dbo.a", "dbo.b"], 5), "dbo.a, dbo.b");
        assert_eq!(
            primele(&["a", "b", "c", "d", "e", "f"], 5),
            "a, b, c, d, e, ..."
        );
    }

    #[test]
    fn numele_de_server_se_interpreteaza_ca_in_odbc() {
        let cazuri = [
            ("SRV01", None, adresa("SRV01", None, None)),
            (
                r"TS2409\MIHAIG",
                None,
                adresa("TS2409", None, Some("MIHAIG")),
            ),
            ("srv,1500", None, adresa("srv", Some(1500), None)),
            (
                r"srv\inst,1500",
                None,
                adresa("srv", Some(1500), Some("inst")),
            ),
            (
                r".\SQLEXPRESS",
                None,
                adresa("localhost", None, Some("SQLEXPRESS")),
            ),
            (".", None, adresa("localhost", None, None)),
            ("srv", Some(1433), adresa("srv", Some(1433), None)),
            ("srv,1433", Some(1433), adresa("srv", Some(1433), None)),
        ];
        for (nume, port, asteptat) in cazuri {
            assert_eq!(
                interpreteaza_server(nume, port).unwrap(),
                asteptat,
                "{nume:?}"
            );
        }
    }

    fn sql(server: &str, port: Option<u16>) -> SursaSqlServer {
        SursaSqlServer::nou(
            Tinta::noua(server, port),
            Autentificare::Sql {
                utilizator: "sa".into(),
                parola: "S3cret-Pa55".into(),
            },
        )
        .unwrap()
    }

    /// K-PLATFORMA-22: verificarea si lista de baze nu asteapta 10 minute.
    #[test]
    fn interogarile_de_un_rand_au_timeout_scurt() {
        let s = sql("srv", None).cu_timeout_conectare(Duration::from_secs(7));
        assert_eq!(s.timeout_pentru(INTEROGARE_INFO), Duration::from_secs(7));
        assert_eq!(s.timeout_pentru(INTEROGARE_BAZE), Duration::from_secs(7));
        assert_eq!(
            s.timeout_pentru(crate::tabele::INTEROGARE_TABELE),
            TIMEOUT_INTEROGARE
        );
    }

    #[test]
    fn autoritate_de_certificare_inexistenta_e_refuzata_devreme() {
        let mut tinta = Tinta::noua("srv", None);
        tinta.certificat = Certificat::Autoritate("/nu/exista/ca.pem".into());
        let e = SursaSqlServer::nou(tinta, Autentificare::Integrata).err();
        // pe Linux poate cadea si pe auth integrata; important e ca nu trece
        assert!(e.is_some());
    }

    #[test]
    fn nume_de_server_rupte_dau_eroare_explicata() {
        for (nume, port) in [("srv,abc", None), (r"srv\", None), ("srv,1500", Some(1433))] {
            let e = interpreteaza_server(nume, port).unwrap_err();
            // nume gresit, nu conexiune: o reincercare n-ar repara nimic
            assert_eq!(e.cod(), "GM-DB-010", "{nume:?}");
        }
    }

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    fn raspuns_ssrp(corp: &str) -> Vec<u8> {
        let mut v = vec![5u8];
        v.extend_from_slice(&(corp.len() as u16).to_le_bytes());
        v.extend_from_slice(corp.as_bytes());
        v
    }

    /// SQL Browser fals pe localhost, pe un port efemer. Verifica tot drumul:
    /// intrebarea, raspunsul, portul ales.
    #[test]
    fn instanta_numita_se_rezolva_prin_sql_browser() {
        rt().block_on(async {
            let udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let port_browser = udp.local_addr().unwrap().port();
            let browser = tokio::spawn(async move {
                let mut b = [0u8; 256];
                let (n, de) = udp.recv_from(&mut b).await.unwrap();
                let r = "ServerName;TS2409;InstanceName;ALTA;tcp;1111;;\
                         ServerName;TS2409;InstanceName;MIHAIG;IsClustered;No;Version;16.0;tcp;52383;;";
                udp.send_to(&raspuns_ssrp(r), de).await.unwrap();
                b[..n].to_vec()
            });
            let p = rezolva_port_instanta("127.0.0.1", port_browser, "mihaig", "x")
                .await
                .unwrap();
            assert_eq!(p, 52383, "portul instantei cerute, nu al alteia");
            assert_eq!(browser.await.unwrap(), b"\x04mihaig", "intrebarea catre Browser");
        });
    }

    #[test]
    fn browser_care_nu_raspunde_da_mesaj_despre_sql_browser() {
        rt().block_on(async {
            // Socket deschis care nu raspunde niciodata: Browser oprit.
            let mut_udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let port = mut_udp.local_addr().unwrap().port();
            let e = rezolva_port_instanta("127.0.0.1", port, "NUEXISTA", "x")
                .await
                .unwrap_err();
            assert_eq!(e.cod(), "GM-DB-001");
            assert!(e.to_string().contains("SQL Browser"), "{e}");
        });
    }

    /// Regresie din audit: un raspuns de 2 octeti dadea panica in `tiberius`
    /// (`&buf[3..len]`), iar release-ul are `panic = "abort"`.
    #[test]
    fn raspuns_scurt_de_la_browser_nu_da_panica() {
        rt().block_on(async {
            let udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let port = udp.local_addr().unwrap().port();
            tokio::spawn(async move {
                let mut b = [0u8; 64];
                let (_, de) = udp.recv_from(&mut b).await.unwrap();
                udp.send_to(&[0x05, 0x00], de).await.unwrap();
            });
            let e = rezolva_port_instanta("127.0.0.1", port, "X", "x")
                .await
                .unwrap_err();
            assert_eq!(e.cod(), "GM-DB-001");
        });
    }

    /// Regresie din audit: raspunsul venit de la ALT socket decat cel intrebat
    /// alegea portul (socket neconectat). Acum sistemul il arunca.
    #[test]
    fn raspunsul_de_la_alta_sursa_e_ignorat() {
        rt().block_on(async {
            let browser = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let port = browser.local_addr().unwrap().port();
            let atacator = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            tokio::spawn(async move {
                let mut b = [0u8; 64];
                let (_, de) = browser.recv_from(&mut b).await.unwrap();
                let r = raspuns_ssrp("ServerName;S;InstanceName;X;tcp;4444;;");
                atacator.send_to(&r, de).await.unwrap();
                // browserul adevarat tace
                tokio::time::sleep(Duration::from_secs(5)).await;
                drop(browser);
            });
            let e = rezolva_port_instanta("127.0.0.1", port, "X", "x")
                .await
                .unwrap_err();
            assert!(e.to_string().contains("nu a raspuns"), "{e}");
        });
    }

    /// Regresie din audit: dupa TCP, nimic nu avea timeout; un server care
    /// accepta conexiunea si tace bloca programul la nesfarsit.
    #[test]
    fn serverul_care_tace_dupa_tcp_da_timeout() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let _tine = std::thread::spawn(move || {
            let _c = listener.accept();
            std::thread::sleep(Duration::from_secs(10));
        });
        // prin `cu_timeout_conectare`, ca din configurare (F-B5)
        let mut s = sql("127.0.0.1", Some(port)).cu_timeout_conectare(Duration::from_secs(1));
        let start = std::time::Instant::now();
        let e = s.baze().unwrap_err();
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
        assert_eq!(e.cod(), "GM-DB-001");
        assert!(e.to_string().contains("timeout"), "{e}");
    }

    /// Citirea paralela: cu un server care tace dupa TCP, patru baze expira
    /// impreuna (o singura asteptare), nu una dupa alta, si progresul a pornit
    /// fiecare baza in ordinea ceruta.
    #[test]
    fn citirea_paralela_expira_impreuna_si_porneste_in_ordine() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let _tine = std::thread::spawn(move || {
            let mut conexiuni = Vec::new();
            for c in listener.incoming().take(8) {
                conexiuni.push(c);
            }
            std::thread::sleep(Duration::from_secs(10));
        });
        let mut s = sql("127.0.0.1", Some(port));
        s.timeout_conectare = Duration::from_secs(1);
        let baze: Vec<String> = ["A", "B", "C", "D"].iter().map(|b| b.to_string()).collect();
        let mut pornite = Vec::new();
        let start = std::time::Instant::now();
        let e = s
            .obiecte_multe(&baze, &mut |i, _, b| {
                pornite.push((i, b.to_string()));
                true
            })
            .unwrap_err();
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "{:?}",
            start.elapsed()
        );
        assert_eq!(e.cod(), "GM-DB-001");
        assert_eq!(
            pornite,
            [
                (0, "A".into()),
                (1, "B".into()),
                (2, "C".into()),
                (3, "D".into())
            ]
        );
    }

    /// K-VIT-DATE-2: paralelismul implicit sta intre 2 si 4, oricat de multe
    /// fire ar avea masina, iar din configurare nu se poate cere oricat.
    #[test]
    fn paralelismul_sta_intre_margini() {
        let n = paralelism_implicit();
        assert!((2..=4).contains(&n), "paralelism implicit {n}");
        let sursa = |n: usize| {
            SursaSqlServer::nou(
                Tinta {
                    server: "srv".into(),
                    port: None,
                    certificat: Certificat::Nevalidat,
                },
                Autentificare::Sql {
                    utilizator: "u".into(),
                    parola: "p".into(),
                },
            )
            .unwrap()
            .cu_paralelism(n)
            .paralelism
        };
        assert_eq!(sursa(0), paralelism_implicit(), "0 = cat spune masina");
        assert_eq!(sursa(1), 1, "o baza pe rand, daca asa se cere");
        assert_eq!(sursa(100), PARALELISM_MAX, "peste plafon nu se trece");
    }

    #[test]
    fn citirea_paralela_refuza_numele_invalide_inainte_de_conectare() {
        let mut s = sql("127.0.0.1", Some(1));
        let e = s
            .obiecte_multe(&["ok".into(), "rau\n".into()], &mut |_, _, _| true)
            .unwrap_err();
        assert_eq!(e.cod(), "GM-DB-011");
    }

    /// Tabela de audit nu e de sistem: fara ea, sau fara una din coloane,
    /// interogarea nu are voie sa cada. Coloanele se ating doar in `EXEC`,
    /// altfel compilarea batch-ului ar cadea inainte de `IF`.
    #[test]
    fn triggerele_se_grupeaza_pe_nume() {
        let r = |tabel: &str, nume: &str, dez: bool, fel: &str, primul: bool| RandTrigger {
            schema: "dbo".into(),
            tabel: tabel.into(),
            nume: nume.into(),
            dezactivat: dez,
            fel: fel.into(),
            primul,
            ultimul: false,
        };
        let t = triggere_din_randuri(vec![
            r("Document", "trgA", true, "insert", true),
            r("Document", "trgA", true, "UPDATE", false),
            r("Document", "trgB", false, "DELETE", false),
            r("DocumentDetail", "trgA", false, "INSERT", false),
        ]);
        assert_eq!(t.len(), 3);
        assert_eq!(t[0].nume, "trgA");
        assert!(!t[0].activ);
        assert_eq!(t[0].evenimente.len(), 2);
        assert_eq!(t[0].evenimente[0].fel, "INSERT");
        assert!(t[0].evenimente[0].primul);
        assert!(t[1].activ);
        assert_eq!(t[2].tabel, "DocumentDetail");
    }

    /// K-DEPLOY-13: `ALTER` (si `CREATE OR ALTER`) scoate semnatura unui modul semnat
    /// (`ADD SIGNATURE`), iar revenirea n-o reface. Interogarea spune care
    /// obiecte sunt semnate, ca deploy-ul sa avertizeze.
    #[test]
    fn interogarea_de_obiecte_spune_semnatura() {
        let q = interogare_obiecte();
        assert!(q.contains("sys.crypt_properties"), "{q}");
        assert!(
            q.contains("cp.class = 1 AND cp.major_id = o.object_id"),
            "{q}"
        );
        // coloana noua e ultima: indicii celor vechi raman
        let selectul = &q[..q.find(" FROM sys.objects").unwrap()];
        assert!(selectul.trim_end().ends_with("AS bit)"), "{selectul}");
    }

    /// K-PLATFORMA-19: codul trimis la „Verifica pe server" ruleaza dupa
    /// `SET NOEXEC ON`; un `SET NOEXEC OFF` (sau `PARSEONLY` / `FMTONLY`) in
    /// el reactiva executia la jumatatea batch-ului. Se refuza inainte de
    /// trimitere; in comentarii si siruri nu conteaza.
    #[test]
    fn codul_care_schimba_modul_fara_efecte_nu_se_trimite() {
        for cod in [
            "SET NOEXEC OFF; CREATE TABLE dbo.gmotion_proba (x INT);",
            "CREATE PROC p AS\nset parseonly off\nDROP TABLE t",
            "SET NOCOUNT, NOEXEC OFF",
            "SET FMTONLY OFF",
            "SET /* x */ NOEXEC OFF",
        ] {
            assert!(schimba_modul_fara_efecte(cod).is_some(), "{cod:?}");
        }
        for cod in [
            "CREATE PROC p AS SET NOCOUNT ON; SELECT 1",
            "-- SET NOEXEC OFF\nSELECT 1",
            "SELECT 'SET NOEXEC OFF'",
            "SELECT noexec FROM t",
            "SET @x = 1 SELECT noexec FROM t",
        ] {
            assert!(schimba_modul_fara_efecte(cod).is_none(), "{cod:?}");
        }
    }

    #[test]
    fn interogarile_de_stare_citesc_ce_trebuie() {
        assert!(INTEROGARE_STARE_BAZA.contains("SERVERPROPERTY('Collation')"));
        assert!(INTEROGARE_STARE_BAZA.contains("DATABASEPROPERTYEX(DB_NAME(), 'Collation')"));
        assert!(INTEROGARE_STARE_BAZA.contains("class = 0 AND name = N'LicensingServer'"));
        assert!(INTEROGARE_TRIGGERE.contains("sys.trigger_events"));
        assert!(INTEROGARE_TRIGGERE.contains("te.is_first, te.is_last"));
        assert!(INTEROGARE_TRIGGERE.contains("parent_class = 1"));
    }

    #[test]
    fn interogarea_de_evenimente_e_pazita() {
        let q = INTEROGARE_EVENIMENTE_DDL;
        let inainte_de_exec = &q[..q.find("EXEC(").unwrap()];
        assert!(inainte_de_exec.contains("OBJECT_ID(N'dbo.InstallationDataDDLEvents', N'U')"));
        assert!(
            inainte_de_exec.contains("COL_LENGTH(N'dbo.InstallationDataDDLEvents', N'ObjectName')")
        );
        assert!(inainte_de_exec
            .contains("COL_LENGTH(N'dbo.InstallationDataDDLEvents', N'ProgramName')"));
        assert!(!inainte_de_exec.contains("SELECT DISTINCT"));
        assert!(q.contains("ELSE"));
        assert!(q.contains("WHERE 1 = 0"));
    }

    #[test]
    fn interogarea_acopera_toate_tipurile_din_core() {
        let q = interogare_obiecte();
        for t in gmotion_core::TIPURI_OBIECTE {
            assert!(
                q.contains(&format!("'{t}'")),
                "tipul {t} lipseste din interogare"
            );
        }
        assert!(q.contains("sys.sql_modules"));
        // „Ultima modificare", ca text fara fus orar: fara tip de data nou
        assert!(q.contains("CONVERT(nvarchar(19), o.modify_date, 120)"));
        assert!(q.contains("CONVERT(nvarchar(19), o.create_date, 120)"));
        assert!(
            q.contains("ORDER BY"),
            "ordinea trebuie stabila intre rulari"
        );
    }

    #[test]
    fn numele_ostile_sunt_refuzate_inainte_de_conectare() {
        for server in ["srv;DROP DATABASE x", "srv'--", "a b"] {
            let e = SursaSqlServer::nou(
                Tinta::noua(server, None),
                Autentificare::Sql {
                    utilizator: "u".into(),
                    parola: "p".into(),
                },
            )
            .unwrap_err();
            assert_eq!(e.cod(), "GM-DB-010", "{server} ar trebui refuzat");
        }
    }

    #[test]
    fn debug_nu_scurge_parola() {
        let s = SursaSqlServer::nou(
            Tinta::noua("SRV01", None),
            Autentificare::Sql {
                utilizator: "sa".into(),
                parola: "parola-secreta".into(),
            },
        )
        .unwrap();
        let t = format!("{s:?}");
        assert!(!t.contains("secreta"), "parola a ajuns in Debug: {t}");
        assert!(t.contains("SRV01"));
    }

    #[test]
    fn descrierea_nu_scurge_parola() {
        let s = SursaSqlServer::nou(
            Tinta::noua("SRV01", Some(1433)),
            Autentificare::Sql {
                utilizator: "sa".into(),
                parola: "parola-secreta".into(),
            },
        )
        .unwrap();
        let d = s.descriere();
        assert!(!d.contains("secreta"), "parola a ajuns in descriere: {d}");
        assert!(d.contains("SRV01"));
        assert!(d.contains("1433"));
    }

    #[cfg(not(windows))]
    #[test]
    fn auth_integrata_e_refuzata_devreme_pe_linux() {
        let e = SursaSqlServer::nou(Tinta::noua("SRV01", None), Autentificare::Integrata);
        // Pe Linux nu e disponibila: se afla la construire, nu la conectare.
        assert!(e.is_err() || !auth_integrata_disponibila());
    }

    /// Tot ce citeste GMotion merge de la SQL Server 2008 (Mihai,
    /// 2026-12-16): nicio constructie mai noua in interogari. Interogarea
    /// din `EXEC(N'...')` a evenimentelor DDL e sir, deci se verifica si
    /// interiorul ei.
    #[test]
    fn interogarile_sunt_de_sql_server_2008() {
        let evenimente = INTEROGARE_EVENIMENTE_DDL;
        let dinamic = evenimente
            .split_once("EXEC(N'")
            .and_then(|(_, r)| r.split_once("')"))
            .map(|(d, _)| d.replace("''", "'"))
            .expect("EXEC(N'...')");
        for (nume, q) in [
            ("obiecte", interogare_obiecte()),
            ("evenimente", evenimente.to_string()),
            ("evenimente, EXEC", dinamic),
            ("stare", INTEROGARE_STARE_BAZA.to_string()),
            ("triggere", INTEROGARE_TRIGGERE.to_string()),
            ("baze", INTEROGARE_BAZE.to_string()),
            ("info", INTEROGARE_INFO.to_string()),
            ("tabele", crate::tabele::INTEROGARE_TABELE.to_string()),
            // ce trimite `verifica_cod` in jurul codului
            (
                "verificare",
                "SET ANSI_NULLS ON; SET QUOTED_IDENTIFIER OFF; SET PARSEONLY ON; \
                 SET NOEXEC ON; SELECT 1 AS gmotion_proba; SET NOEXEC OFF"
                    .to_string(),
            ),
        ] {
            let gasite = gmotion_core::compatibilitate::constructii_dupa_2008(&q);
            assert!(gasite.is_empty(), "{nume}: {gasite:?}\n{q}");
        }
    }
}
