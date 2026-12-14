//! Semnatura actualizarii: `versiune.json` e semnat de workflow cu o cheie
//! Ed25519 tinuta in secretele repo-ului (`ssh-keygen -Y sign`, formatul
//! SSHSIG din OpenSSH), iar aplicatia il verifica cu cheia publica compilata
//! in ea (Ed25519 prin `ed25519-compact`). **Se strica astfel:** o semnatura falsa sau a altei chei e
//! acceptata, sau una buna e refuzata si nimeni nu se mai poate actualiza.

use sha2::{Digest, Sha256, Sha512};

const MAGIC: &[u8] = b"SSHSIG";
const TIP: &[u8] = b"ssh-ed25519";

/// Spatiul de nume al semnaturii (`ssh-keygen -n`): o semnatura facuta cu
/// aceeasi cheie pentru altceva (un commit, un fisier oarecare) nu trece.
pub const SPATIU: &str = "gmotion-actualizare";

/// Cheia publica cu care se verifica actualizarile, linia din
/// `gmotion-semnare.pub` (`ssh-ed25519 AAAA... comentariu`). Perechea ei
/// privata e secretul `GMOTION_CHEIE_SEMNARE` din GitHub (JURNAL.md,
/// 2026-12-14).
pub const CHEIE_PUBLICA: &str = include_str!("../cheie-actualizare.pub");

/// Verifica `semnatura` (armura `-----BEGIN SSH SIGNATURE-----`) peste
/// `mesaj`, facuta cu cheia din `cheie_publica` in spatiul `spatiu`. Eroarea
/// e textul pentru om.
pub fn verifica(
    mesaj: &[u8],
    semnatura: &str,
    cheie_publica: &str,
    spatiu: &str,
) -> Result<(), String> {
    let cheie = cheie_din_linie(cheie_publica)?;
    let blob = din_armura(semnatura)?;
    let mut r = Cititor(&blob);
    if r.octeti(MAGIC.len())? != MAGIC {
        return Err("nu e o semnatura SSH".into());
    }
    if r.u32()? != 1 {
        return Err("versiune de semnatura necunoscuta".into());
    }
    let pk = r.sir()?;
    let ns = r.sir()?;
    let rezervat = r.sir()?;
    let alg = r.sir()?;
    let sig = r.sir()?;

    let mut p = Cititor(pk);
    if p.sir()? != TIP || p.sir()? != cheie.as_slice() {
        return Err("e semnata cu alta cheie decat cea a aplicatiei".into());
    }
    if ns != spatiu.as_bytes() {
        return Err(format!(
            "e semnata pentru {:?}, nu pentru {spatiu:?}",
            String::from_utf8_lossy(ns)
        ));
    }
    let amprenta: Vec<u8> = match alg {
        b"sha512" => Sha512::digest(mesaj).to_vec(),
        b"sha256" => Sha256::digest(mesaj).to_vec(),
        _ => return Err("algoritm de amprenta necunoscut".into()),
    };
    let mut s = Cititor(sig);
    if s.sir()? != TIP {
        return Err("semnatura nu e Ed25519".into());
    }
    let sig = s.sir()?;

    let mut semnat = MAGIC.to_vec();
    for camp in [ns, rezervat, alg, &amprenta] {
        semnat.extend_from_slice(&(camp.len() as u32).to_be_bytes());
        semnat.extend_from_slice(camp);
    }
    let gresita = || "semnatura nu se potriveste cu continutul".to_string();
    let cheie = ed25519_compact::PublicKey::from_slice(&cheie).map_err(|_| gresita())?;
    let sig = ed25519_compact::Signature::from_slice(sig).map_err(|_| gresita())?;
    cheie.verify(&semnat, &sig).map_err(|_| gresita())
}

/// Semneaza `mesaj` ca `ssh-keygen -Y sign -n <spatiu>` (sha512), cu cheia
/// data prin samanta ei. Intoarce linia cheii publice si armura semnaturii.
/// Doar pentru probe: actualizarile reale le semneaza workflow-ul, cu
/// `ssh-keygen` si cheia din secret.
pub fn semneaza(mesaj: &[u8], samanta: &[u8; 32], spatiu: &str) -> (String, String) {
    let pereche = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(*samanta));
    let sir = |v: &mut Vec<u8>, camp: &[u8]| {
        v.extend_from_slice(&(camp.len() as u32).to_be_bytes());
        v.extend_from_slice(camp);
    };
    let mut pk = Vec::new();
    sir(&mut pk, TIP);
    sir(&mut pk, pereche.pk.as_ref());
    let amprenta = Sha512::digest(mesaj);
    let mut semnat = MAGIC.to_vec();
    for camp in [spatiu.as_bytes(), b"", b"sha512", &amprenta] {
        sir(&mut semnat, camp);
    }
    let mut sig = Vec::new();
    sir(&mut sig, TIP);
    sir(&mut sig, pereche.sk.sign(&semnat, None).as_ref());
    let mut blob = MAGIC.to_vec();
    blob.extend_from_slice(&1u32.to_be_bytes());
    for camp in [&pk[..], spatiu.as_bytes(), b"", b"sha512", &sig] {
        sir(&mut blob, camp);
    }
    let text = in_base64(&blob);
    let mut armura = String::from("-----BEGIN SSH SIGNATURE-----\n");
    for rand in text.as_bytes().chunks(70) {
        armura.push_str(std::str::from_utf8(rand).unwrap_or_default());
        armura.push('\n');
    }
    armura.push_str("-----END SSH SIGNATURE-----\n");
    (format!("ssh-ed25519 {} proba", in_base64(&pk)), armura)
}

fn in_base64(b: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for bucata in b.chunks(3) {
        let mut acc = [0u8; 3];
        acc[..bucata.len()].copy_from_slice(bucata);
        let n = u32::from_be_bytes([0, acc[0], acc[1], acc[2]]);
        for i in 0..4 {
            if i <= bucata.len() {
                s.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Cei 32 de octeti ai cheii din linia `ssh-ed25519 AAAA... comentariu`.
fn cheie_din_linie(linie: &str) -> Result<Vec<u8>, String> {
    let mut parti = linie.split_whitespace();
    let (Some("ssh-ed25519"), Some(b64)) = (parti.next(), parti.next()) else {
        return Err("cheia publica a aplicatiei nu e o cheie ssh-ed25519".into());
    };
    let blob = base64(b64).ok_or("cheia publica a aplicatiei nu e base64")?;
    let mut r = Cititor(&blob);
    if r.sir()? != TIP {
        return Err("cheia publica a aplicatiei nu e ssh-ed25519".into());
    }
    let k = r.sir()?;
    if k.len() != 32 {
        return Err("cheia publica a aplicatiei nu are 32 de octeti".into());
    }
    Ok(k.to_vec())
}

fn din_armura(text: &str) -> Result<Vec<u8>, String> {
    let text = text.trim();
    let corp = text
        .strip_prefix("-----BEGIN SSH SIGNATURE-----")
        .and_then(|t| t.strip_suffix("-----END SSH SIGNATURE-----"))
        .ok_or("nu e o semnatura SSH (lipseste BEGIN / END)")?;
    let b64: String = corp.split_whitespace().collect();
    base64(&b64).ok_or_else(|| "semnatura nu e base64".into())
}

/// Base64 standard, cu `=` la sfarsit. `None` la orice caracter strain.
fn base64(text: &str) -> Option<Vec<u8>> {
    let valoare = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let b = text.trim_end_matches('=').as_bytes();
    if !text.len().is_multiple_of(4) || text.len() - b.len() > 2 {
        return None;
    }
    let mut iesire = Vec::with_capacity(b.len() * 3 / 4);
    for bucata in b.chunks(4) {
        let mut acc = 0u32;
        for &c in bucata {
            acc = (acc << 6) | valoare(c)?;
        }
        acc <<= 6 * (4 - bucata.len() as u32);
        let n = bucata.len() * 6 / 8;
        iesire.extend_from_slice(&acc.to_be_bytes()[1..1 + n]);
    }
    Some(iesire)
}

/// Citeste campurile formatului SSH: `u32` big-endian si `string` (lungime
/// `u32` + octeti). Orice depasire e eroare, nu panica.
struct Cititor<'a>(&'a [u8]);

impl<'a> Cititor<'a> {
    fn octeti(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("semnatura e trunchiata".into());
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.octeti(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn sir(&mut self) -> Result<&'a [u8], String> {
        let n = self.u32()? as usize;
        self.octeti(n)
    }
}

#[cfg(test)]
mod teste {
    use super::*;

    // perechi de proba, generate cu `ssh-keygen -t ed25519`; cheile private
    // nu sunt pastrate nicaieri
    const CHEIE: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBU137kMOotutcxDqZ0eJfx9+9GsLkeOXdYiZr64EkRO proba";
    const ALTA: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINwGp1wroWMuLgMbofHlEocGcMKux1VacSsBNKmszhou alta";
    const MESAJ: &[u8] = b"{\"format\":1}\n";
    // `ssh-keygen -Y sign -f proba -n gmotion-actualizare` (sha512, implicit)
    const SEMN: &str = "-----BEGIN SSH SIGNATURE-----
U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgFTXfuQw6i261zEOpnR4l/H370a
wuR45d1iJmvrgSRE4AAAATZ21vdGlvbi1hY3R1YWxpemFyZQAAAAAAAAAGc2hhNTEyAAAA
UwAAAAtzc2gtZWQyNTUxOQAAAECS2eU6pPRktr2CngieRsQvZ4VbuWzjVha4NZimXoFo3P
NIAx8GSt5Mk7bWz8vFaSSQ1+1p+fi+A7B2EgKZA5gK
-----END SSH SIGNATURE-----
";
    // `-n alt-spatiu -O hashalg=sha256`, acelasi mesaj
    const SEMN_ALT_SPATIU: &str = "-----BEGIN SSH SIGNATURE-----
U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgFTXfuQw6i261zEOpnR4l/H370a
wuR45d1iJmvrgSRE4AAAAKYWx0LXNwYXRpdQAAAAAAAAAGc2hhMjU2AAAAUwAAAAtzc2gt
ZWQyNTUxOQAAAEC9EUEUbF4+8jhDyaYNSQjdetreBBn3qkYsFgaF0ssBgYw2wWUbCFTPH9
umuekXXnR6j2Dobn7XErBkaL80xD4N
-----END SSH SIGNATURE-----
";

    #[test]
    fn semnatura_buna_trece() {
        verifica(MESAJ, SEMN, CHEIE, SPATIU).unwrap();
        // sha256 si alt spatiu, cand e cerut exact acela
        verifica(MESAJ, SEMN_ALT_SPATIU, CHEIE, "alt-spatiu").unwrap();
        // CRLF in armura (fisier deschis si salvat pe Windows)
        verifica(MESAJ, &SEMN.replace('\n', "\r\n"), CHEIE, SPATIU).unwrap();
    }

    #[test]
    fn orice_abatere_e_refuzata() {
        // un octet schimbat in mesaj
        assert!(verifica(b"{\"format\":2}\n", SEMN, CHEIE, SPATIU).is_err());
        // alta cheie
        let e = verifica(MESAJ, SEMN, ALTA, SPATIU).unwrap_err();
        assert!(e.contains("alta cheie"), "{e}");
        // aceeasi cheie, semnatura facuta pentru altceva
        let e = verifica(MESAJ, SEMN_ALT_SPATIU, CHEIE, SPATIU).unwrap_err();
        assert!(e.contains("alt-spatiu"), "{e}");
        // nu e semnatura deloc
        for gunoi in [
            "",
            "<html>404</html>",
            "-----BEGIN SSH SIGNATURE-----\n!!\n-----END SSH SIGNATURE-----",
        ] {
            assert!(verifica(MESAJ, gunoi, CHEIE, SPATIU).is_err(), "{gunoi:?}");
        }
        // cheie a aplicatiei stricata
        for cheie in ["", "ssh-rsa AAAA", "ssh-ed25519 !!!", "ssh-ed25519 AAAA"] {
            assert!(verifica(MESAJ, SEMN, cheie, SPATIU).is_err(), "{cheie:?}");
        }
    }

    /// Semnatura vine de pe retea: orice trunchiere sau octet schimbat da
    /// eroare, nu panica.
    #[test]
    fn semnatura_trunchiata_sau_alterata_nu_da_panica() {
        let blob = din_armura(SEMN).unwrap();
        let armura = |b: &[u8]| {
            format!(
                "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
                in_base64(b)
            )
        };
        // armura refacuta da exact semnatura originala
        verifica(MESAJ, &armura(&blob), CHEIE, SPATIU).unwrap();
        for n in 0..blob.len() {
            assert!(verifica(MESAJ, &armura(&blob[..n]), CHEIE, SPATIU).is_err());
            let mut b = blob.clone();
            b[n] ^= 0x01;
            assert!(
                verifica(MESAJ, &armura(&b), CHEIE, SPATIU).is_err(),
                "octetul {n}"
            );
        }
    }

    /// `semneaza` scrie exact ce scrie `ssh-keygen`: aceeasi cheie si acelasi
    /// mesaj dau aceeasi semnatura (Ed25519 e determinist), iar ce semneaza
    /// trece prin `verifica`.
    #[test]
    fn semneaza_ca_ssh_keygen() {
        let (cheie, semn) = semneaza(MESAJ, &[7; 32], SPATIU);
        verifica(MESAJ, &semn, &cheie, SPATIU).unwrap();
        assert!(verifica(MESAJ, &semn, CHEIE, SPATIU).is_err());
        assert!(semn
            .lines()
            .all(|l| l.len() <= 70 || l.starts_with("-----")));
    }

    #[test]
    fn cheia_aplicatiei_se_citeste() {
        assert_eq!(cheie_din_linie(CHEIE_PUBLICA).map(|k| k.len()), Ok(32));
    }
}
