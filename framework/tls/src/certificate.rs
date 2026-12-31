//! What is in a certificate that somebody hands over, and whether it is in order: said in words, before anybody goes by it. None of them has a part of a
//! key in it.
use rustls::crypto::aws_lc_rs::sign::any_supported_type;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::sign::CertifiedKey;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

/// What may be known of a certificate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct About {
    /// Whose it is, as it says itself.
    pub name: String,
    /// Until when it counts.
    pub until: String,
    /// As `openssl x509 -fingerprint -sha256` says it.
    pub fingerprint: String,
    #[serde(skip)]
    pub from_s: i64,
    #[serde(skip)]
    pub until_s: i64,
}

pub fn now_s() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// The certificates in a text (PEM), in the order in which they stand there.
pub fn all(text: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    CertificateDer::pem_slice_iter(text.as_bytes()).collect::<Result<_, _>>().map_err(|_| "a certificate in it is not whole".to_string())
}

/// A certificate to show, and its key, from one text (PEM): the certificate, those between it and its authority if there are any, and the key, in any order.
pub fn pair(text: &str) -> Result<(CertifiedKey, About), String> {
    const FORM: &str = "one text has both, the certificate and its key, each from its line -----BEGIN to its line -----END (PEM)";
    let mut chain = all(text)?;
    if chain.is_empty() {
        return Err(format!("there is no certificate in it: {FORM}"));
    }
    if text.contains("BEGIN ENCRYPTED PRIVATE KEY") || text.contains("Proc-Type: 4,ENCRYPTED") {
        return Err("its key is locked with a password: `openssl pkey -in <file> -out <new file>` asks for that, and writes the key without one".into());
    }
    if !text.contains("PRIVATE KEY-----") {
        return Err(format!("there is a certificate in it, and no key: {FORM}"));
    }
    // (What is wrong with a key is not said any closer.)
    let key = PrivateKeyDer::from_pem_slice(text.as_bytes()).map_err(|_| "its key is not whole".to_string())?;
    let key = any_supported_type(&key).map_err(|_| "its key is of a kind that is not known here: RSA, ECDSA (P-256, P-384, P-521) and Ed25519 are".to_string())?;
    let theirs = |cert: &CertificateDer<'static>| CertifiedKey::new(vec![cert.clone()], key.clone()).keys_match().is_ok();
    let Some(at) = chain.iter().position(theirs) else {
        return Err(if chain.len() == 1 { "the key in it is not the certificate's: it belongs to another one".into() } else { "the key in it is of none of the certificates in it: it belongs to another one".into() });
    };
    let first = chain.remove(at);
    let about = about(&first)?;
    chain.insert(0, first);
    Ok((CertifiedKey::new(chain, key), about))
}

/// Why a certificate does not count now, if it does not.
pub fn over(about: &About, now: i64) -> Option<String> {
    if about.until_s <= now {
        return Some(format!("it ran out on {}", about.until));
    }
    (about.from_s > now).then(|| format!("it does not count before {}", said(about.from_s)))
}

/// What is said of a certificate in it. Of its form only as much is read as that takes; whether it is signed as it should be is for whoever is shown it.
pub fn about(cert: &CertificateDer<'_>) -> Result<About, String> {
    let read = || {
        let (_, whole, _) = part(cert.as_ref())?;
        let (_, mut rest, _) = part(whole)?;
        // Which version it is, if it says so; its number; how it is signed; by whom.
        if rest.first() == Some(&0xa0) {
            rest = part(rest)?.2;
        }
        for _ in 0..3 {
            rest = part(rest)?.2;
        }
        let (_, times, rest) = part(rest)?;
        let (kind, from, until) = part(times)?;
        let (kind_until, until, _) = part(until)?;
        let (_, whose, _) = part(rest)?;
        Some((time(kind, from)?, time(kind_until, until)?, whose))
    };
    let (from_s, until_s, whose) = read().ok_or("a certificate in it is not whole")?;
    let print = Sha256::digest(cert.as_ref()).iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":");
    // What it calls itself, or else whose it is.
    let name = called(whose, 3).or_else(|| called(whose, 10)).unwrap_or_else(|| "without a name".into());
    Ok(About { name, until: said(until_s), fingerprint: print, from_s, until_s })
}

/// The first part of what is here (DER): what it is, what is in it, and what comes after it.
fn part(all: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&kind, rest) = all.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (long, rest) = if first < 0x80 { (first as usize, rest) } else {
        let n = (first & 0x7f) as usize;
        if n == 0 || n > 4 { return None; }
        (rest.get(..n)?.iter().fold(0usize, |all, b| all << 8 | *b as usize), rest.get(n..)?)
    };
    Some((kind, rest.get(..long)?, rest.get(long..)?))
}
/// One of the names in a certificate: the attribute 2.5.4.`which`.
fn called(mut names: &[u8], which: u8) -> Option<String> {
    while !names.is_empty() {
        let (_, mut set, rest) = part(names)?;
        names = rest;
        while !set.is_empty() {
            let (_, one, rest) = part(set)?;
            set = rest;
            let (_, id, value) = part(one)?;
            if id == [0x55, 0x04, which] {
                // (It goes into a log and onto a terminal, and is somebody else's text.)
                return part(value).map(|(_, text, _)| String::from_utf8_lossy(text).chars().map(|c| if c.is_control() { ' ' } else { c }).take(100).collect());
            }
        }
    }
    None
}
/// A time in a certificate: with two digits for the year (from 1950 to 2049), or with four.
fn time(kind: u8, text: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(text).ok()?.strip_suffix('Z')?;
    if !text.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let (year, rest) = match kind {
        0x17 if text.len() == 12 => { let year = text[..2].parse::<i64>().ok()?; (if year < 50 { 2000 + year } else { 1900 + year }, &text[2..]) }
        0x18 if text.len() == 14 => (text[..4].parse().ok()?, &text[4..]),
        _ => return None,
    };
    let two = |at: usize| rest[at..at + 2].parse::<i64>().ok();
    let (month, day) = (two(0)?, two(2)?);
    // The days since 1970, with years that begin in March, so that the odd day is their last.
    let year = if month <= 2 { year - 1 } else { year };
    let days = 365 * year + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + (153 * ((month + 9) % 12) + 2) / 5 + day - 1 - 719_468;
    Some(days * 86_400 + two(4)? * 3600 + two(6)? * 60 + two(8)?)
}
/// And the other way round, as people read it.
fn said(seconds: i64) -> String {
    let (days, left) = (seconds.div_euclid(86_400) + 719_468, seconds.rem_euclid(86_400));
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let (day, month) = (of_year - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    format!("{:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", year + era * 400 + i64::from(month <= 2), left / 3600, left / 60 % 60, left % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_read_and_said_the_same() {
        for (kind, text, as_said) in [(0x17, "261231235959Z", "2026-12-31T23:59:59Z"), (0x17, "500101000000Z", "1950-01-01T00:00:00Z"), (0x17, "240229120000Z", "2024-02-29T12:00:00Z"), (0x18, "20500301000000Z", "2050-03-01T00:00:00Z"), (0x18, "99991231235959Z", "9999-12-31T23:59:59Z")] {
            assert_eq!(time(kind, text.as_bytes()).map(said).as_deref(), Some(as_said), "{text}");
        }
        assert_eq!(time(0x17, b"700101000000Z"), Some(0));
        for odd in ["", "Z", "2612312359Z", "261231235959", "26123123595xZ"] { assert_eq!(time(0x17, odd.as_bytes()), None, "{odd}"); }
    }
    #[test]
    fn what_is_cut_off_anywhere_is_no_certificate_and_no_end_of_the_program() {
        for all in [&[][..], &[0x30], &[0x30, 0x84, 0xff, 0xff, 0xff, 0xff], &[0x30, 0x80], &[0x30, 0x03, 0x30, 0x7f, 0x00]] {
            assert!(about(&CertificateDer::from(all.to_vec())).is_err());
        }
    }
}
