//! How a component signs in to a system outside that asks who is there (ADR 121), and is not told the password.
//!
//! It speaks that system's language, and leads the conversation. The one step that takes the password is the host's, and is here. It is the same for a broker, a
//! database or a mail server, and its names are SASL's:
//!
//! - `SCRAM-SHA-256` and `SCRAM-SHA-512` (RFC 5802, RFC 7677). Each side proves to the other that it knows the password, and none says it. A component is given the proof, which is
//!   good for this one conversation.
//! - `PLAIN` (RFC 4616). The password itself is sent, over an encrypted connection only. The host writes the message that it stands in, all of it, and all that is said before it on that
//!   connection: a component that could say what stands around it could have it kept somewhere, and read it there. Each system has messages of its own for this, and those that are known
//!   are in `plain`. When a component may ask for them, and when it may say something itself, is in `lines.ts` of the host.
use crate::sign::{b64, unb64};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};
use ts_rs::TS;

/// How often the password is hashed, which the other side says. Fewer make it easy to guess from a proof; more would keep everybody else waiting.
const ROUNDS: std::ops::RangeInclusive<u32> = 4096..=100_000;

/// What a component hands to the other side, and what that answers if it knows the password too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Proof { pub say: String, pub expects: String }

/// Whom a composition has a component sign in as, and with what (`to`: the system as configured, its secrets filled in).
fn known<'a>(system: &str, to: &'a Value) -> Result<(&'a str, &'a str), String> {
    let user = to["user"].as_str().ok_or_else(|| format!("[503] nobody is named to sign in to \"{system}\": the composition says who, in \"user\""))?;
    let password = match &to["password"] {
        Value::String(password) => password,
        Value::Null => return Err(format!("[503] there is no password for \"{user}\" to sign in to \"{system}\" with: the composition says it, or names a secret that is not kept here")),
        _ => return Err(format!("[503] the password for \"{user}\" is not text: it needs quotes in the composition")),
    };
    if user.contains('\0') || password.contains('\0') { return Err(format!("[503] the name or the password for \"{system}\" has a character that no system takes")); }
    Ok((user, password))
}

/// What is said next in a conversation by SCRAM. `nonce`: what the component made up for this conversation. `said`: what the other side answered, nothing at first.
pub fn scram(system: &str, to: &Value, by: &str, nonce: &str, said: &str) -> Result<Proof, String> {
    let (user, password) = known(system, to)?;
    if nonce.is_empty() || !nonce.chars().all(|c| c.is_ascii_graphic() && c != ',') { return Err("a conversation needs a name of letters and digits".into()); }
    let first = format!("n={},r={nonce}", user.replace('=', "=3D").replace(',', "=2C"));
    if said.is_empty() { return Ok(Proof { say: format!("n,,{first}"), expects: String::new() }); }
    let odd = |what: &str| format!("[502] \"{system}\" does not sign anybody in as it should: {what}");
    let part = |name: char| said.split(',').find_map(|part| part.strip_prefix(name)?.strip_prefix('='));
    let (Some(both), Some(salt), Some(rounds)) = (part('r'), part('s').and_then(unb64), part('i').and_then(|n| n.parse().ok())) else { return Err(odd("it does not say what to prove")) };
    if !both.starts_with(nonce) || both.len() == nonce.len() { return Err(odd("its answer belongs to another conversation")); }
    if !ROUNDS.contains(&rounds) { return Err(odd(&format!("it asks for {rounds} rounds, and {} to {} are taken", ROUNDS.start(), ROUNDS.end()))); }
    // `biws` is "n,,": this side does not say which encrypted connection it is on.
    let last = format!("c=biws,r={both}");
    let all = format!("{first},{said},{last}");
    let (proof, server) = match by {
        "SCRAM-SHA-256" => proves::<Hmac<Sha256>, Sha256>(password, &salt, rounds, &all),
        "SCRAM-SHA-512" => proves::<Hmac<Sha512>, Sha512>(password, &salt, rounds, &all),
        _ => return Err(format!("[503] nobody can sign in to \"{system}\" by \"{by}\" here")),
    };
    Ok(Proof { say: format!("{last},p={proof}"), expects: format!("v={server}") })
}

/// The proof that this side knows the password, and the one that the other side will give.
fn proves<M: Mac + KeyInit + Clone, D: Digest>(password: &str, salt: &[u8], rounds: u32, all: &str) -> (String, String) {
    let keyed = |key: &[u8]| <M as KeyInit>::new_from_slice(key).expect("a key may be of any length");
    let mac = |mut by: M, parts: &[&[u8]]| { parts.iter().for_each(|part| by.update(part)); by.finalize().into_bytes().to_vec() };
    let by = keyed(password.as_bytes());
    let mut turn = mac(by.clone(), &[salt, &1u32.to_be_bytes()]);
    let mut salted = turn.clone();
    for _ in 1..rounds {
        turn = mac(by.clone(), &[&turn]);
        salted.iter_mut().zip(&turn).for_each(|(all, one)| *all ^= one);
    }
    let client = mac(keyed(&salted), &[b"Client Key"]);
    let signed = mac(keyed(&D::digest(&client)), &[all.as_bytes()]);
    let server = mac(keyed(&salted), &[b"Server Key"]);
    (b64(&client.iter().zip(&signed).map(|(key, by)| key ^ by).collect::<Vec<_>>()), b64(&mac(keyed(&server), &[all.as_bytes()])))
}

/// One of the messages with which a system is told the password itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Telling {
    /// In base64. It is for that system, and no component hears of it, nor how long it is.
    pub say: String,
    /// None comes after it: the system was told the password.
    pub last: bool,
}

/// All that a system hears on a connection until it was told the password itself, one message after the other, of which this is the `nth`. `speaks`: whose language they are in.
pub fn plain(system: &str, to: &Value, encrypted: bool, speaks: &str, nth: usize) -> Result<Telling, String> {
    let (user, password) = known(system, to)?;
    if !encrypted { return Err(format!("[503] \"{system}\" wants the password itself, and the connection is not encrypted, so it is not told: say \"tls\" in the composition")); }
    let sized = |bytes: &[u8]| [&(bytes.len() as u32).to_be_bytes()[..], bytes].concat();
    let token = sized(format!("\0{user}\0{password}").as_bytes());
    let all = match speaks {
        // `SaslHandshake`, message 17 in version 1, says in which way. `SaslAuthenticate`, message 36 in version 1, has the password. Both are from nobody in particular.
        "kafka" => [sized(b"\0\x11\0\x01\0\0\0\0\xff\xff\0\x05PLAIN"), sized(&[&b"\0\x24\0\x01\0\0\0\x01\xff\xff"[..], &token].concat())],
        _ => return Err(format!("[503] how \"{speaks}\" is told a password is not known here")),
    };
    let say = all.get(nth).ok_or_else(|| format!("\"{system}\" was told the password on this connection"))?;
    Ok(Telling { say: b64(say), last: nth + 1 == all.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The conversation in section 3 of RFC 7677.
    #[test]
    fn it_proves_what_the_standard_says_it_proves() {
        let (to, nonce) = (json!({ "user": "user", "password": "pencil" }), "rOprNGfwEbeRWgbNEkqO");
        let says = |said: &str| scram("log", &to, "SCRAM-SHA-256", nonce, said).unwrap();
        assert_eq!(says(""), Proof { say: "n,,n=user,r=rOprNGfwEbeRWgbNEkqO".into(), expects: "".into() });
        let last = says("r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096");
        assert_eq!(last.say, "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,p=dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ=");
        assert_eq!(last.expects, "v=6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=");
    }

    /// No standard has an example with numbers for this one. These are from another implementation (Python's `hashlib`), which comes to those of RFC 7677 as well.
    #[test]
    fn it_does_so_with_the_longer_hash_and_with_names_and_passwords_of_any_letters() {
        let to = json!({ "user": "loans, desk", "password": "bücher, 7 = lent" });
        let last = scram("log", &to, "SCRAM-SHA-512", "a1b2c3", "r=a1b2c3d4e5f6,s=c2FsdCBvZiB0aGUgbGlicmFyeQ==,i=8192").unwrap();
        assert_eq!(last.say, "c=biws,r=a1b2c3d4e5f6,p=QTKbLI6p9+D73GKde2EGTIv0BiinL6Fjb2Xja3O/rjUgE/xkdWplDKjuMQzu0pae2tFpQqOpH5HLDSuFwk/Udw==");
        assert_eq!(last.expects, "v=JF7Nv3g059GOb4azmTlv0YHCguilKRlrWLYh5mT5UtbYzmOEMbT9CcAgMY/qESbyklcUQOCKZdw0d0JI+T6Lbw==");
    }

    #[test]
    fn it_proves_nothing_to_whoever_makes_it_easy_to_guess_or_answers_somebody_else() {
        let to = json!({ "user": "reader", "password": "made-up" });
        for (said, why) in [
            ("r=abcXYZ,s=c2FsdA==,i=1", "4096 to 100000"), ("r=abcXYZ,s=c2FsdA==,i=4000000000", "4096 to 100000"), ("r=abcXYZ,s=c2FsdA==,i=99999999999", "what to prove"),
            ("r=other,s=c2FsdA==,i=4096", "another conversation"), ("r=abc,s=c2FsdA==,i=4096", "another conversation"), ("e=unknown-user", "what to prove"), ("<html>", "what to prove"),
        ] {
            let no = scram("log", &to, "SCRAM-SHA-256", "abc", said).unwrap_err();
            assert!(no.starts_with("[502]") && no.contains(why), "{said}: {no}");
        }
        assert!(scram("log", &to, "SCRAM-SHA-1", "abc", "r=abcXYZ,s=c2FsdA==,i=4096").unwrap_err().starts_with("[503]"));
        assert!(scram("log", &to, "SCRAM-SHA-256", "a,b", "").is_err());
    }

    #[test]
    fn the_password_itself_is_said_over_an_encrypted_connection_only_and_in_that_systems_own_messages() {
        let to = json!({ "user": "reader", "password": "made-up" });
        let said = |nth| plain("log", &to, true, "kafka", nth).map(|it| (unb64(&it.say).unwrap(), it.last));
        assert_eq!(said(0), Ok(([&[0, 0, 0, 17, 0, 17, 0, 1, 0, 0, 0, 0, 0xff, 0xff, 0, 5][..], b"PLAIN"].concat(), false)));
        assert_eq!(said(1), Ok(([&[0, 0, 0, 29, 0, 36, 0, 1, 0, 0, 0, 1, 0xff, 0xff, 0, 0, 0, 15][..], b"\0reader\0made-up"].concat(), true)));
        assert!(said(2).unwrap_err().contains("was told the password"));
        assert!((0..3).all(|nth| plain("log", &to, false, "kafka", nth).unwrap_err().contains("not encrypted")));
        assert!(plain("log", &to, true, "smoke signals", 0).is_err());
    }

    /// Everything a component is ever told of it: none has the password, and what is wrong is said so that somebody can put it right.
    #[test]
    fn nobody_is_told_the_password() {
        for (to, why) in [
            (json!({ "password": "made-up" }), "nobody is named"), (json!({ "user": "reader" }), "no password for \"reader\""), (json!({ "user": "reader", "password": 20261226 }), "needs quotes"),
            (json!({ "user": "reader", "password": "made\0up" }), "no system takes"),
        ] {
            for no in [scram("log", &to, "SCRAM-SHA-256", "abc", "").unwrap_err(), plain("log", &to, true, "kafka", 0).unwrap_err()] {
                assert!(no.starts_with("[503]") && no.contains(why) && !no.contains("made") && !no.contains("20261226"), "{no}");
            }
        }
        let to = json!({ "user": "reader", "password": "made-up" });
        for told in [scram("log", &to, "SCRAM-SHA-256", "abc", ""), scram("log", &to, "SCRAM-SHA-256", "abc", "r=abcXYZ,s=c2FsdA==,i=4096"), scram("log", &to, "SCRAM-SHA-256", "abc", "r=abcXYZ,s=c2FsdA==,i=1")] {
            assert!(!format!("{told:?}").contains("made-up"));
        }
    }
}
