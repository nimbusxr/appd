//! How a component signs in to a system outside that asks who is there (ADR 121), and is not told the password.
//!
//! It speaks that system's language, and leads the conversation. The one step that takes the password is the host's, and is here. It is the same for a broker, a
//! database or a mail server, and its names are SASL's:
//!
//! - `SCRAM-SHA-256` and `SCRAM-SHA-512` (RFC 5802, RFC 7677). Each side proves to the other that it knows the password, and none says it. A component is given the proof, which is
//!   good for this one conversation.
//! - `PLAIN` (RFC 4616). The password itself is sent, over an encrypted connection only. All that the system hears until then is written by the host, as the composition says it
//!   (`"says"`, ADR 152): a component that could say what stands around a password could have it kept somewhere, and read it there. When a component may ask for that, and when it may
//!   say something itself, is in `lines.ts` of the host.
//!
//! What the composition says is a list of messages. Each is one part or a list of parts, and a part is one of these:
//!
//! - text, in which `{user}` and `{password}` stand for whom it signs in as, and with what;
//! - `{ "hex": "0011 ff" }`, bytes;
//! - `{ "size": 4, "of": … }`, how long something is, in so many bytes with the highest first, and then that. With `"itself": true` these bytes count as well;
//! - `{ "base64": … }`.
//!
//! It is no language: nothing is asked, chosen or worked out in it but a length. What cannot be said so is for a step of the host's, as SCRAM is.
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

/// The `nth` of the messages that a system hears on a connection until it was told the password itself, as the composition says them. Whatever is wrong
/// with that, a component is told no part of it.
pub fn plain(system: &str, to: &Value, encrypted: bool, nth: usize) -> Result<Telling, String> {
    let (user, password) = known(system, to)?;
    if !encrypted { return Err(format!("[503] \"{system}\" wants the password itself, and the connection is not encrypted, so it is not told: say \"tls\" in the composition")); }
    let all = to["says"].as_array().ok_or_else(|| format!("[503] \"{system}\" wants the password itself, and nothing says how it is told one: the composition does, in \"says\", beside \"password\""))?;
    let one = all.get(nth).ok_or_else(|| format!("[503] \"{system}\" was sent all that the composition has in \"says\", and this component waits for more of it"))?;
    let say = written(one, user, password).map_err(|_| format!("[503] \"{system}\" cannot be told the password as the composition has it in \"says\""))?;
    Ok(Telling { say: b64(&say), last: nth + 1 == all.len() })
}

/// What is wrong with how a configuration says that systems outside are told a password. None: nothing. It is asked when a composition is applied, so that
/// whoever writes one hears of it, and not whoever signs in.
pub fn unsaid(config: &Value) -> Option<String> {
    config["outside"].as_object()?.iter().filter(|(_, to)| !to["says"].is_null()).find_map(|(system, to)| {
        let why = |why: &str| Some(format!("what the composition has in \"says\" for \"{system}\" {why}"));
        if to["tls"] != true && to["tls"] != "own" { return why("tells it a password, and the connection is not encrypted: say \"tls\" as well"); }
        let Some(all) = to["says"].as_array().filter(|all| !all.is_empty()) else { return why("is not a list: it has one entry for each message"); };
        // (It has the password somewhere if it is another one with another password.)
        let with = |password| all.iter().map(|one| written(one, "user", password)).collect::<Result<Vec<_>, _>>();
        match (with("a"), with("b")) {
            (Err(odd), _) | (_, Err(odd)) => why(&format!("cannot be sent: {odd}")),
            (Ok(a), Ok(b)) if a == b => why("tells it no password: {password} stands nowhere in it"),
            _ => None,
        }
    })
}

/// A part of a message, or a list of them, as bytes.
fn written(part: &Value, user: &str, password: &str) -> Result<Vec<u8>, String> {
    let all = |of: &Value| written(of, user, password);
    let map = match part {
        Value::String(text) => return said(text, user, password),
        Value::Array(parts) => return Ok(parts.iter().map(all).collect::<Result<Vec<_>, _>>()?.concat()),
        Value::Object(map) => map,
        _ => return Err(format!("{part} is no text (a number needs quotes)")),
    };
    let is = |names: &[&str]| map.contains_key(names[0]) && map.keys().all(|name| names.contains(&name.as_str()));
    if is(&["hex"]) {
        let text: String = part["hex"].as_str().ok_or_else(|| format!("hex {} is no text (it needs quotes)", part["hex"]))?.split_whitespace().collect();
        let bytes = |text: &str| (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok()).collect::<Option<Vec<u8>>>();
        return Some(&text).filter(|text| text.len() % 2 == 0 && text.bytes().all(|c| c.is_ascii_hexdigit())).and_then(|text| bytes(text)).ok_or_else(|| format!("{} is not hex, two of 0 to f for each byte", part["hex"]));
    }
    if is(&["base64"]) {
        // (One inside another inside another… is longer each time.)
        let of = all(&part["base64"])?;
        return if of.len() > 65_536 { Err("more than 64 KB in base64 are no message".into()) } else { Ok(b64(&of).into_bytes()) };
    }
    if !is(&["size", "itself", "of"]) || !map.contains_key("of") { return Err(format!("a part is text, \"hex\", \"base64\" or \"size\" with \"of\", and this has {}", map.keys().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(" and "))); }
    let bytes = part["size"].as_u64().filter(|n| (1..=8).contains(n)).ok_or("the \"size\" of a length is 1 to 8 bytes")? as usize;
    let itself = match &part["itself"] { Value::Null => false, Value::Bool(is) => *is, _ => return Err("\"itself\" is true or false".into()) };
    let of = all(&part["of"])?;
    let long = (of.len() + if itself { bytes } else { 0 }) as u64;
    if bytes < 8 && long >> (8 * bytes) != 0 { return Err(format!("a length does not fit into {bytes} bytes")); }
    Ok([&long.to_be_bytes()[8 - bytes..], &of].concat())
}

/// Text with the user and the password in their places. A brace that has no word in it is a brace.
fn said(text: &str, user: &str, password: &str) -> Result<Vec<u8>, String> {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        rest = after;
        let Some((word, after)) = rest.split_once('}').filter(|(word, _)| !word.is_empty() && word.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-$".contains(&c))) else { out.push('{'); continue; };
        out.push_str(match word { "user" => user, "password" => password, _ => return Err(format!("{{{word}}} is neither {{user}} nor {{password}}")) });
        rest = after;
    }
    out.push_str(rest);
    Ok(out.into_bytes())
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

    /// A system with this in `says`. Each length in it is worked out here by hand.
    fn told(says: Value) -> Value { json!({ "tls": true, "user": "reader", "password": "made-up", "says": says }) }

    /// A log: it is told in which way somebody signs in, and then the token of RFC 4616, with a length of four bytes around each, and one around the token.
    /// A database (PostgreSQL): who it is, and then the password, and the length counts itself. A mail server (RFC 4954): text, and the same token in base64.
    #[test]
    fn a_composition_can_say_how_systems_of_quite_different_kinds_are_told_a_password() {
        let sends = |says: Value| (0..2).map(|nth| plain("log", &told(says.clone()), true, nth).map(|it| (unb64(&it.say).unwrap(), it.last)).unwrap()).collect::<Vec<_>>();
        let log = json!([
            { "size": 4, "of": [{ "hex": "0011 0001 00000000 ffff" }, { "size": 2, "of": "PLAIN" }] },
            { "size": 4, "of": [{ "hex": "0024 0001 00000001 ffff" }, { "size": 4, "of": "\0{user}\0{password}" }] },
        ]);
        assert_eq!(sends(log), [
            (b"\0\0\0\x11\0\x11\0\x01\0\0\0\0\xff\xff\0\x05PLAIN".to_vec(), false),
            (b"\0\0\0\x1d\0\x24\0\x01\0\0\0\x01\xff\xff\0\0\0\x0f\0reader\0made-up".to_vec(), true),
        ]);
        let database = json!([{ "size": 4, "itself": true, "of": [{ "hex": "0003 0000" }, "user\0{user}\0database\0books\0\0"] }, ["p", { "size": 4, "itself": true, "of": "{password}\0" }]]);
        assert_eq!(sends(database), [(b"\0\0\0\x24\0\x03\0\0user\0reader\0database\0books\0\0".to_vec(), false), (b"p\0\0\0\x0cmade-up\0".to_vec(), true)]);
        let mail = json!(["EHLO library.example\r\n", ["AUTH PLAIN ", { "base64": "\0{user}\0{password}" }, "\r\n"]]);
        assert_eq!(sends(mail), [(b"EHLO library.example\r\n".to_vec(), false), (b"AUTH PLAIN AHJlYWRlcgBtYWRlLXVw\r\n".to_vec(), true)]);
    }

    #[test]
    fn the_password_itself_is_said_over_an_encrypted_connection_only_and_only_as_the_composition_says() {
        let to = told(json!(["{user}\n", "{password}\n"]));
        assert!(plain("log", &to, false, 0).unwrap_err().contains("not encrypted"));
        assert!(plain("log", &to, true, 2).unwrap_err().contains("waits for more"));
        assert!(plain("log", &json!({ "user": "reader", "password": "made-up" }), true, 0).unwrap_err().contains("in \"says\", beside \"password\""));
        // What stands in for something is not looked at again, and what has no word in it is not looked at.
        let says = |text: &str, password: &str| String::from_utf8(said(text, "{password}", password).unwrap()).unwrap();
        assert_eq!(says(r#"{"as":"{user}","with":"{password}"} { } {}"#, "{user}"), r#"{"as":"{password}","with":"{user}"} { } {}"#);
        assert_eq!(says("{user", "x"), "{user");
    }

    #[test]
    fn whoever_writes_a_composition_hears_at_once_what_is_wrong_with_it() {
        let hears = |to: Value| unsaid(&json!({ "outside": { "books": { "url": "https://books" }, "log": to } }));
        let (good, with) = (json!(["{password}\n"]), |says: Value| json!({ "tls": "own", "user": "reader", "password": { "$secret": "log/reader" }, "says": says }));
        assert_eq!([hears(with(good.clone())), hears(told(json!([{ "base64": { "size": 1, "of": ["{password}"] } }]))), hears(json!({ "tcp": "log:1" })), unsaid(&Value::Null), unsaid(&json!({ "outside": ["log"] }))], [None, None, None, None, None]);
        for tls in [Value::Null, json!(false), json!("yes")] { assert!(hears(json!({ "says": good, "tls": tls })).unwrap().contains("not encrypted")); }
        for (says, why) in [
            (json!([]), "not a list"), (json!("{password}"), "not a list"), (json!(["{user}\n"]), "stands nowhere"), (json!(["{password}", "{pasword}"]), "{pasword} is neither"), (json!(["{password}", "{$secret}"]), "is neither"),
            (json!(["{password}", { "hex": "0g" }]), "\"0g\" is not hex"), (json!(["{password}", { "hex": "001" }]), "is not hex"), (json!(["{password}", { "hex": "+1 é" }]), "is not hex"), (json!(["{password}", { "hex": 11 }]), "hex 11 is no text"), (json!(["{password}", 11]), "11 is no text"),
            (json!([{ "size": 9, "of": "{password}" }]), "1 to 8 bytes"), (json!([{ "size": 0, "of": "{password}" }]), "1 to 8 bytes"), (json!([{ "size": 4 }, "{password}"]), "this has \"size\""), (json!([{ "size": 4, "of": "{password}", "itself": 1 }]), "true or false"),
            (json!([{ "size": 1, "of": ["{password}", "x".repeat(255)] }]), "does not fit into 1 bytes"), (json!(["{password}", { "hex": "00", "base64": "x" }]), "\"base64\" and \"hex\""), (json!(["{password}", { "$secret": "log/other" }]), "this has \"$secret\""), (json!(["{password}", {}]), "a part is"),
            ((0..60).fold(json!(["{password}"]), |of, _| json!([{ "base64": of }])), "more than 64 KB"),
        ] {
            let no = hears(with(says.clone())).unwrap_or_default();
            assert!(no.contains("for \"log\"") && no.contains(why), "{says}: {no}");
        }
    }

    /// A component is told that it does not work, and nothing of what the composition has there, nor how long something is.
    #[test]
    fn a_component_hears_nothing_of_how_a_system_is_told() {
        for says in [json!([{ "size": 1, "of": ["{password}", "x".repeat(250)] }]), json!(["{password} {hidden}"]), json!([{ "hidden": "{password}" }]), json!([7])] {
            assert_eq!(plain("log", &told(says), true, 0).unwrap_err(), "[503] \"log\" cannot be told the password as the composition has it in \"says\"");
        }
    }

    /// Everything a component is ever told of it: none has the password, and what is wrong is said so that somebody can put it right.
    #[test]
    fn nobody_is_told_the_password() {
        for (to, why) in [
            (json!({ "password": "made-up" }), "nobody is named"), (json!({ "user": "reader" }), "no password for \"reader\""), (json!({ "user": "reader", "password": 20261226 }), "needs quotes"),
            (json!({ "user": "reader", "password": "made\0up" }), "no system takes"),
        ] {
            for no in [scram("log", &to, "SCRAM-SHA-256", "abc", "").unwrap_err(), plain("log", &to, true, 0).unwrap_err()] {
                assert!(no.starts_with("[503]") && no.contains(why) && !no.contains("made") && !no.contains("20261226"), "{no}");
            }
        }
        let to = json!({ "user": "reader", "password": "made-up" });
        for told in [scram("log", &to, "SCRAM-SHA-256", "abc", ""), scram("log", &to, "SCRAM-SHA-256", "abc", "r=abcXYZ,s=c2FsdA==,i=4096"), scram("log", &to, "SCRAM-SHA-256", "abc", "r=abcXYZ,s=c2FsdA==,i=1")] {
            assert!(!format!("{told:?}").contains("made-up"));
        }
    }
}
