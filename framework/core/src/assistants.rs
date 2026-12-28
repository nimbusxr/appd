//! What becomes of an assistant that somebody let in (ADR 62 and 109).
//!
//! In each scope of an application a person has one place for the assistants they let in there, and a host keeps one
//! [`LetIn`] in it for each. Nothing of that opens anything. What an assistant holds is a pass: it names the place, which
//! of the assistants there it is, and how many passes that one had before. The first is the code it is sent back with, and
//! each is changed for the next. They are signed, so nobody makes one up, and whoever tries makes no work for a host.
//!
//! One pass is good at a time, and once. Any other that comes was used before. Then there are two who have it, and no
//! telling which of them is the assistant: it is let in no more (RFC 6749, 4.1.2, and RFC 9700, 4.14.2).
use crate::tools::{is_signed, pkce, signed, Grant, Waiting, ACCESS_SECONDS};
use appd_engine::types::seconds;
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use ts_rs::TS;

/// How long a code is good.
const CODE_MS: u64 = 60_000;
/// How long it is known of one that is over. That is longer than anybody can answer the question again that it was let in
/// with, and whoever comes late hears why.
const KNOWN_MS: u64 = 3_600_000;

/// How long an assistant stays: for `keep` without coming, and for `ends` at most. In milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Stays {
    pub keep: u64,
    pub ends: u64,
}

/// How long, as whoever offers the tools says it (`{ "keep": "30d", "ends": "365d" }`, and that where they say nothing).
pub fn stays(said: &Json) -> Result<Stays, String> {
    let time = |name: &str, otherwise: &str| {
        let long = if said[name].is_null() { Some(otherwise) } else { said[name].as_str() };
        long.and_then(seconds).map(|n| u64::from(n) * 1000).ok_or_else(|| format!("how long an assistant stays is said as \"30d\", \"6h\" or \"10m\", and \"{name}\" is {}", said[name]))
    };
    if !(said.is_null() || said.is_object()) {
        return Err(format!("how long an assistant stays is said as {{ \"keep\": \"30d\", \"ends\": \"365d\" }}, and not as {said}"));
    }
    Ok(Stays { keep: time("keep", "30d")?, ends: time("ends", "365d")? })
}

/// A length of time as a person reads it.
pub fn long(ms: u64) -> String {
    let s = ms / 1000;
    let (n, what) = match s {
        _ if s % 86_400 == 0 => (s / 86_400, "day"),
        _ if s % 3_600 == 0 => (s / 3_600, "hour"),
        _ if s % 60 == 0 => (s / 60, "minute"),
        _ => (s, "second"),
    };
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// What is kept of an assistant that somebody let in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct LetIn {
    /// The one of the question the person answered, so that a question is answered once.
    pub id: String,
    pub subject: String,
    /// The address that says who it is, and what it calls itself there.
    pub client: String,
    pub name: String,
    pub scopes: Vec<String>,
    /// The MCP address it was let in to.
    pub resource: String,
    /// What whoever comes with the code has to know besides: where it was sent to, and what the challenge was made from.
    /// Nothing, once it came.
    pub redirect: String,
    pub challenge: String,
    pub stays: Stays,
    pub made: u64,
    /// When it last changed its pass: every ten minutes, while it is used.
    pub used: u64,
    /// Which pass is good, and until when. The first is the code.
    pub pass: u32,
    pub until: u64,
    /// Since when it is let in no more, though its time is not over.
    pub cut: Option<u64>,
}

/// Somebody allowed what an assistant asked for.
pub fn let_in(asked: &Waiting, subject: &str, now_ms: u64) -> LetIn {
    let p = &asked.pending;
    LetIn {
        id: asked.id.clone(), subject: subject.into(), client: p.client.id.clone(), name: p.client.name.clone(), scopes: p.scopes.clone(), resource: p.resource.clone(),
        redirect: p.redirect.clone(), challenge: p.challenge.clone(), stays: asked.stays, made: now_ms, used: now_ms, pass: 1, until: now_ms + CODE_MS, cut: None,
    }
}

impl LetIn {
    /// Whether it is let in. A token of its own says so as well, and is believed no longer than this.
    pub fn stands(&self, now_ms: u64) -> bool {
        self.cut.is_none() && now_ms < self.until
    }
    /// When nothing needs to be known of it any more.
    pub fn goes(&self) -> u64 {
        self.cut.unwrap_or(self.until) + KNOWN_MS
    }
    /// As the person who let it in sees it. One that did not come yet is not there yet.
    pub fn shown(&self, now_ms: u64) -> Option<Assistant> {
        (self.stands(now_ms) && self.pass > 1).then(|| Assistant {
            id: self.id.clone(), name: self.name.clone(), address: self.client.clone(), shell: self.resource.rsplit('/').next().unwrap_or("").into(),
            acts: self.scopes.iter().any(|s| s == "act"), since: self.made, used: self.used, ends: self.made + self.stays.ends,
        })
    }
}

/// An assistant, as a component is told of it that shows somebody whom they let in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Assistant {
    pub id: String,
    /// What it calls itself. Anybody can call themselves so: who it is, is its address.
    pub name: String,
    pub address: String,
    /// The shell whose tools it uses.
    pub shell: String,
    /// It may change something with them, and not only look.
    pub acts: bool,
    pub since: u64,
    pub used: u64,
    /// When it has to ask again, however much it is used.
    pub ends: u64,
}

/// What an assistant holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Pass {
    pub place: String,
    pub id: String,
    pub number: u32,
}

/// The name of the place where a scope keeps whom somebody let in. It says to nobody whose it is, and a pass goes through
/// addresses, which others write down.
pub fn place(key: &str, app: &str, scope: &str, subject: &str) -> Option<String> {
    signed(key, &format!("place.{}", json!([app, scope, subject])))
}

pub fn pass(key: &str, app: &str, pass: &Pass) -> Option<String> {
    let said = format!("{}.{}.{}", pass.place, pass.id, pass.number);
    Some(format!("{said}.{}", signed(key, &format!("pass.{app}.{said}"))?))
}

/// The pass that came, if it is one of this application's.
pub fn passed(key: &str, app: &str, text: &str) -> Option<Pass> {
    let (said, signature) = text.rsplit_once('.')?;
    if !is_signed(key, &format!("pass.{app}.{said}"), signature) {
        return None;
    }
    let mut parts = said.split('.');
    let pass = Pass { place: parts.next()?.into(), id: parts.next()?.into(), number: parts.next()?.parse().ok()? };
    parts.next().is_none().then_some(pass)
}

/// What comes of a pass.
#[derive(Debug, Default, Serialize, TS)]
pub struct Came {
    /// What is to be kept from now on, where that is something else than before.
    pub kept: Option<LetIn>,
    /// What it gets a token for, and for how many seconds. The next pass goes with it.
    pub grant: Option<Grant>,
    pub seconds: u64,
    pub error: Option<Json>,
}

/// An assistant comes with its pass (`form`: a token request), the `number`th it has. `kept`: what is kept of it.
pub fn came(kept: Option<&LetIn>, number: u32, form: &BTreeMap<String, String>, now_ms: u64) -> Came {
    let get = |k: &str| form.get(k).map(String::as_str).unwrap_or_default();
    let no = |error: &str, why: &str| Came { error: Some(json!({ "error": error, "error_description": why })), ..Came::default() };
    let first = match get("grant_type") {
        "authorization_code" => true,
        "refresh_token" => false,
        _ => return no("unsupported_grant_type", "authorization_code or refresh_token"),
    };
    let unknown = if first { "this code is unknown, used or expired" } else { "this refresh token is unknown, used or expired" };
    let Some(it) = kept else { return no("invalid_grant", unknown) };
    if it.cut.is_some() {
        return no("invalid_grant", "this assistant was cut off");
    }
    if !it.stands(now_ms) {
        return no("invalid_grant", unknown);
    }
    let copied = |why: &str| Came { kept: Some(LetIn { cut: Some(now_ms), ..it.clone() }), ..no("invalid_grant", why) };
    if number != it.pass {
        return copied(unknown);
    }
    // Whoever has the right one, and does not say what it is, made a mistake. That is no reason to think that they are somebody else.
    if first != (number == 1) {
        return no("invalid_grant", unknown);
    }
    if form.get("resource").is_some_and(|r| *r != it.resource) {
        return no("invalid_target", "this is for another resource");
    }
    if get("client_id") != it.client || (first && get("redirect_uri") != it.redirect) {
        return copied(if first { "this code was given to another client, or for another address" } else { "this refresh token was given to another client" });
    }
    if first && !pkce(get("code_verifier"), &it.challenge) {
        return copied("the code verifier does not fit the challenge");
    }
    let until = (now_ms + it.stays.keep).min(it.made + it.stays.ends);
    Came {
        kept: Some(LetIn { redirect: String::new(), challenge: String::new(), used: now_ms, pass: it.pass + 1, until, ..it.clone() }),
        grant: Some(Grant { grant: it.id.clone(), subject: it.subject.clone(), client: it.client.clone(), scopes: it.scopes.clone(), resource: it.resource.clone() }),
        // (No token is good for longer than it stays, or it would have no reason to come in time: to the second, as a token has it.)
        seconds: ACCESS_SECONDS.min(until.div_ceil(1000) - now_ms / 1000),
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::sha256;
    use crate::tools::{b64url, Client, Pending};

    const KEY: &str = "a-test-key-that-is-long-enough-to-sign-with";
    const DAY: u64 = 86_400_000;

    fn asked() -> Waiting {
        let client = Client { id: "https://assistant.example/client.json".into(), name: "Assistant".into(), redirects: vec![] };
        let pending = Pending { client, redirect: "https://assistant.example/back".into(), state: None, challenge: b64url(&sha256("v".repeat(43).as_bytes())), scopes: vec!["read".into(), "act".into()], resource: "https://appd.example/library/main/_mcp/desk".into() };
        Waiting { id: "q1".into(), app: "library".into(), scope: "main".into(), pending, stays: stays(&Json::Null).unwrap(), until: 600_000 }
    }
    fn form(first: bool) -> BTreeMap<String, String> {
        let said: &[(&str, &str)] = if first { &[("grant_type", "authorization_code"), ("redirect_uri", "https://assistant.example/back")] } else { &[("grant_type", "refresh_token")] };
        let mut form: BTreeMap<String, String> = said.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        form.insert("client_id".into(), "https://assistant.example/client.json".into());
        if first {
            form.insert("code_verifier".into(), "v".repeat(43));
        }
        form
    }
    /// One that came with its code a second after it was let in.
    fn inside() -> LetIn {
        came(Some(&let_in(&asked(), "ada", 0)), 1, &form(true), 1_000).kept.unwrap()
    }

    #[test]
    fn each_pass_is_changed_for_the_next() {
        let kept = let_in(&asked(), "ada", 0);
        assert_eq!(kept.shown(500), None, "it did not come yet");
        let first = came(Some(&kept), 1, &form(true), 1_000);
        assert_eq!((first.grant.as_ref().unwrap().subject.as_str(), first.grant.as_ref().unwrap().grant.as_str(), first.seconds), ("ada", "q1", 600));
        let kept = first.kept.unwrap();
        assert_eq!((kept.pass, kept.until, kept.challenge.as_str()), (2, 1_000 + 30 * DAY, ""));
        let shown = kept.shown(2_000).unwrap();
        assert_eq!((shown.name.as_str(), shown.shell.as_str(), shown.acts, shown.ends), ("Assistant", "desk", true, 365 * DAY));
        assert_eq!(came(Some(&kept), 2, &form(false), 700_000).kept.unwrap().pass, 3);
    }

    #[test]
    fn one_that_was_used_before_ends_it_for_whoever_has_the_next() {
        let kept = came(Some(&inside()), 2, &form(false), 2_000).kept.unwrap();
        for before in [1, 2] {
            let again = came(Some(&kept), before, &form(before == 1), 3_000);
            assert!(again.grant.is_none());
            let cut = again.kept.unwrap();
            assert!(!cut.stands(3_000) && cut.shown(3_000).is_none());
            let next = came(Some(&cut), 3, &form(false), 3_001);
            assert_eq!(next.error.unwrap()["error_description"], "this assistant was cut off");
            assert!(next.grant.is_none() && next.kept.is_none());
        }
    }

    #[test]
    fn whoever_has_one_and_does_not_know_what_goes_with_it_has_it_from_somebody_else() {
        let kept = let_in(&asked(), "ada", 0);
        for (name, other) in [("client_id", "https://other.example/client.json"), ("redirect_uri", "https://other.example/back"), ("code_verifier", "w")] {
            let mut form = form(true);
            form.insert(name.into(), if name == "code_verifier" { other.repeat(43) } else { other.into() });
            let said = came(Some(&kept), 1, &form, 1);
            assert!(said.grant.is_none() && said.kept.unwrap().cut.is_some(), "{name}");
        }
        // One who only says it wrongly may say it right.
        let mut other = form(true);
        other.insert("resource".into(), "https://appd.example/library/main/_mcp/other".into());
        for form in [other, form(false)] {
            let said = came(Some(&kept), 1, &form, 1);
            assert!(said.grant.is_none() && said.kept.is_none() && said.error.is_some());
        }
    }

    #[test]
    fn it_ends_when_it_does_not_come_and_some_day_in_any_case() {
        let late = came(Some(&let_in(&asked(), "ada", 0)), 1, &form(true), 60_000);
        assert!(late.grant.is_none() && late.kept.is_none(), "a code is good for a minute");
        let mut kept = inside();
        assert!(kept.stands(30 * DAY) && !kept.stands(1_000 + 30 * DAY));
        assert!(came(Some(&kept), 2, &form(false), 1_000 + 30 * DAY).grant.is_none());
        // One that comes every day, until its year is over.
        for day in 1..365 {
            kept = came(Some(&kept), kept.pass, &form(false), day * DAY).kept.unwrap();
        }
        assert_eq!(kept.until, 365 * DAY);
        let last = came(Some(&kept), kept.pass, &form(false), 365 * DAY - 5_000);
        assert_eq!(last.seconds, 5, "nor is a token good for longer");
        // One that is over in the middle of a second has a token to the end of that second: until when it stays is looked up in any case.
        let short = LetIn { stays: Stays { ends: 10_500, ..kept.stays }, ..inside() };
        assert_eq!(came(Some(&LetIn { until: 10_500, ..short }), 2, &form(false), 1_900).seconds, 10);
        assert!(came(Some(&kept), kept.pass, &form(false), 365 * DAY).grant.is_none());
        assert_eq!(kept.goes(), 365 * DAY + KNOWN_MS);
    }

    #[test]
    fn nobody_makes_a_pass_up() {
        let at = place(KEY, "library", "main", "ada").unwrap();
        assert!(!at.contains("ada") && at != place(KEY, "library", "main", "bob").unwrap() && at != place(KEY, "library", "archive", "ada").unwrap());
        // What is a name of one thing is not taken apart into the names of others.
        assert_ne!(place(KEY, "a", "b\",\"c", "d"), place(KEY, "a", "b", "c\",\"d"));
        let one = Pass { place: at, id: "q1".into(), number: 2 };
        let text = pass(KEY, "library", &one).unwrap();
        assert_eq!(passed(KEY, "library", &text), Some(one.clone()));
        assert_eq!(passed(KEY, "archive", &text), None, "another application's");
        assert_eq!(passed("another-key-that-is-long-enough-to-sign-with", "library", &text), None);
        let next = pass(KEY, "library", &Pass { number: 3, ..one }).unwrap();
        let forged = format!("{}.{}", next.rsplit_once('.').unwrap().0, text.rsplit_once('.').unwrap().1);
        for nothing in [forged.as_str(), "", ".", "a.b", "a.b.1.c", "a-code-nobody-was-given"] {
            assert_eq!(passed(KEY, "library", nothing), None, "{nothing}");
        }
        assert!(!crate::tools::assistants(&text), "it is no token");
    }

    #[test]
    fn whoever_offers_the_tools_says_how_long() {
        assert_eq!(stays(&json!({ "ends": "90d" })).unwrap(), Stays { keep: 30 * DAY, ends: 90 * DAY });
        for wrong in [json!({ "keep": "soon" }), json!({ "ends": 5 }), json!("30d"), json!({ "keep": "0d" })] {
            assert!(stays(&wrong).unwrap_err().starts_with("how long an assistant stays"), "{wrong}");
        }
        assert_eq!([long(DAY), long(30 * DAY), long(90 * 60_000), long(3_600_000), long(5_000)], ["1 day", "30 days", "90 minutes", "1 hour", "5 seconds"]);
    }
}
