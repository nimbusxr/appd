//! The authorities of an operator's own (ADR 161): whoever shows a certificate from one of them is believed where a composition says `tls: own` of a
//! system outside. They are added and taken away while everything runs. Whether a certificate is in order the helper says (framework/tls), which can
//! compute that; what is kept, and under which name, is decided here.
use crate::registry::Problem;
use appd_engine::valid_name;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What may be told of a certificate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Certificate {
    /// Whose it is, as it says itself.
    pub name: String,
    pub until: String,
    /// As `openssl x509 -fingerprint -sha256` says it.
    pub fingerprint: String,
}
/// One that was added, under the name that it was given: one certificate, or several from one file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Authority {
    pub name: String,
    /// The certificates (PEM), and nothing else that stood in that file.
    pub text: String,
    pub certificates: Vec<Certificate>,
}

const MANY: usize = 50;
const BEGINS: &str = "-----BEGIN CERTIFICATE-----";
const ENDS: &str = "-----END CERTIFICATE-----";

fn no<T>(code: &str, message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem { code: code.into(), message: message.into() })
}
/// Only the certificates in a text.
fn certificates(text: &str) -> String {
    text.split(BEGINS).skip(1).filter_map(|one| Some(format!("{BEGINS}{}{ENDS}\n", one.split_once(ENDS)?.0))).collect()
}

/// `had`, and this one, which takes the place of one with the same name. `known`: what was found in the text, which is in order.
pub fn added(had: Vec<Authority>, name: &str, text: &str, known: Vec<Certificate>) -> Result<Vec<Authority>, Problem> {
    if !valid_name(name) {
        return no("BAD_NAME", format!("\"{name}\" cannot be an authority's name: letters, digits and - are"));
    }
    if text.contains("PRIVATE KEY-----") {
        return no("BAD_AUTHORITY", "there is a key in it: that stays with the authority, and nobody else needs it. Hand over its certificate only");
    }
    let text = certificates(text);
    if text.is_empty() || known.is_empty() {
        return no("BAD_AUTHORITY", "there is no certificate in it");
    }
    let mut all: Vec<Authority> = had.into_iter().filter(|one| one.name != name).collect();
    if let Some(other) = all.iter().find(|one| known.iter().all(|this| one.certificates.iter().any(|that| that.fingerprint == this.fingerprint))) {
        return no("EXISTS", format!("it is there already, as \"{}\"", other.name));
    }
    if all.len() >= MANY {
        return no("TOO_MANY", format!("there are {MANY} authorities already, and more are not kept: take away those that nobody needs any more"));
    }
    all.push(Authority { name: name.into(), text, certificates: known });
    all.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(all)
}
/// `had` without this one.
pub fn removed(mut had: Vec<Authority>, name: &str) -> Result<Vec<Authority>, Problem> {
    let many = had.len();
    had.retain(|one| one.name != name);
    if had.len() == many {
        return no("NOT_FOUND", format!("no authority called \"{name}\" was added here. One from a file on the servers is taken away there, and counts no more a moment later"));
    }
    Ok(had)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn known(print: &str) -> Vec<Certificate> { vec![Certificate { name: "Library CA".into(), until: "2030-01-01T00:00:00Z".into(), fingerprint: print.into() }] }
    fn text(of: &str) -> String { format!("{BEGINS}\n{of}\n{ENDS}\n") }

    #[test]
    fn one_is_kept_under_its_name_and_only_its_certificates() {
        let all = added(vec![], "library", &format!("made by hand\n{}and more", text("AAAA")), known("1")).unwrap();
        assert_eq!((all.len(), all[0].text.as_str()), (1, text("AAAA").as_str()));
        // Another one of the same name takes its place, and one of another name stands beside it.
        let all = added(all, "library", &text("BBBB"), known("2")).unwrap();
        let all = added(all, "archive", &(text("CCCC") + &text("DDDD")), known("3")).unwrap();
        assert_eq!(all.iter().map(|one| (one.name.as_str(), one.text.matches(BEGINS).count(), one.certificates[0].fingerprint.as_str())).collect::<Vec<_>>(), [("archive", 2, "3"), ("library", 1, "2")]);
        assert_eq!(removed(all.clone(), "library").unwrap().len(), 1);
        assert_eq!(removed(all.clone(), "nobody").unwrap_err().code, "NOT_FOUND");
        assert_eq!(added(all.clone(), "again", &text("BBBB"), known("2")).unwrap_err().code, "EXISTS");
        assert_eq!(added(all.clone(), "library", &text("BBBB"), known("2")).unwrap(), all);
    }
    #[test]
    fn a_key_is_never_kept() {
        let no = added(vec![], "library", &format!("{}-----BEGIN PRIVATE KEY-----\nmade-up\n-----END PRIVATE KEY-----\n", text("AAAA")), known("1")).unwrap_err();
        assert!(no.code == "BAD_AUTHORITY" && !no.message.contains("made-up"));
        for odd in ["", "nothing", BEGINS] { assert_eq!(added(vec![], "library", odd, known("1")).unwrap_err().code, "BAD_AUTHORITY"); }
        for odd in ["", "a/b", "a b"] { assert_eq!(added(vec![], odd, &text("AAAA"), known("1")).unwrap_err().code, "BAD_NAME"); }
        let many = (0..MANY).try_fold(vec![], |all, n| added(all, &format!("a{n}"), &text("AAAA"), known(&n.to_string()))).unwrap();
        assert_eq!(added(many, "more", &text("AAAA"), known("more")).unwrap_err().code, "TOO_MANY");
    }
}
