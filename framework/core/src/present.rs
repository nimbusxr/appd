//! Showing who you are to someone who cannot ask the origin.
//!
//! Two people meet, one of them there to do something for the other, and neither one's device can
//! reach the origin or another node. A person's own device still knows who that is, and holds what
//! is theirs. This is how it shows that to a device the operator enrolled, so that what they came
//! for can be done there and then, and how little either has to take on trust.
//!
//! Three things, each signed, make a presentation:
//!
//!   a pass      the origin's word that an account is signed in on a device: the account, the
//!               device's key, and until when. Given while the device could reach the origin.
//!   records     the origin's copies of what is that person's own, signed for that
//!               device and that person. A copy given to anyone else shows nothing.
//!   a consent   the device's own signature, made now, with the key the pass names: for one
//!               request and no other (the scope, the method, the path and the whole body),
//!               covering exactly that pass and those records, for a few minutes, under an id
//!               that is used once. The sentence the person said yes to is signed with it, so
//!               that whoever is shown it reads the same one.
//!
//! Whoever is shown it needs the origin's public key and nothing else. A pass alone is no use
//! to anyone who copies it: a consent needs the device's key. A consent alone is no use for
//! anything but the request it spells out, and no use twice: someone who copies the whole text
//! can at most have done what its owner was asking for.
//!
//! The two devices need no connection to each other either. All of it is one text, and how that
//! gets from one to the other is the application's business.
//!
//! What is done on the strength of it is still a request, sent to the origin later, where all
//! of this is checked again along with two things nobody could check there: that the
//! pass has not been withdrawn since, and that the consent has not been used before.
use crate::api::Stored;
use crate::data::parts;
use crate::method::looks;
use crate::nodes::{Enrolled, ToSign};
use crate::sign;
use appd_engine::{seconds, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use ts_rs::TS;

/// How far apart two devices' clocks may be.
const SLACK_MS: u64 = 60_000;
/// The longest a consent may be good for.
pub const CONSENT_MS: u64 = 60 * 60_000;
/// How long one is good for where nobody says: long enough to walk up to someone with it.
const HOLDS_MS: u64 = 10 * 60_000;
/// The longest a sentence may be that somebody says yes to, in characters. They have to read it.
const SENTENCE: usize = 300;

/// Something signed: the text that was signed, and the signature. Whose key it is checked
/// against is never taken from the thing itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Vouched {
    pub payload: String,
    pub signature: String,
}

/// What a consent is for: one request. The person agrees to this and to nothing else.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Purpose {
    pub scope: String,
    pub method: String,
    /// The path within the scope, without a query.
    pub path: String,
    #[serde(default)]
    pub body: Json,
}

impl Purpose {
    pub fn covers(&self, scope: &str, method: &str, path: &str, body: &Value) -> bool {
        let same = parts(&self.path).is_some_and(|agreed| parts(path).as_ref() == Some(&agreed));
        same && self.scope == scope && self.method.eq_ignore_ascii_case(method) && sign::canonical(&self.body) == sign::canonical(body)
    }
}

/// What somebody said yes to on their own device.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Agreement {
    pub purpose: Purpose,
    /// The sentence they were asked. None: an older app asked them nothing.
    pub agrees: Option<String>,
    /// How long it is good for.
    pub life_ms: u64,
}

/// Is this a sentence somebody can be asked? There is something to read, all of it can be seen, and it is read in the order it is
/// written: nothing in it hides a part, or turns the letters around.
fn asks(sentence: &str) -> bool {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    !sentence.trim().is_empty() && sentence.chars().count() <= SENTENCE && !sentence.chars().any(hidden)
}

/// What a press says somebody agrees to (`{ "for", "agrees", "holds" }`), if a device can sign that. `holds` is a length of time as a
/// manifest writes it. An older app sends no sentence.
pub fn agreement(said: &Value) -> Result<Agreement, String> {
    let purpose = serde_json::from_value::<Purpose>(said["for"].clone()).ok().filter(|p| !p.scope.is_empty() && !p.method.is_empty() && !looks(&p.method.to_ascii_uppercase()) && !p.path.contains(['?', '#']) && p.path.starts_with('/') && parts(&p.path).is_some_and(|all| !all.iter().any(|part| part == "." || part == "..")));
    let purpose = purpose.ok_or("say what it is for: { \"for\": { \"scope\", \"method\", \"path\", \"body\" } }, a request that does something")?;
    let agrees = match &said["agrees"] {
        Value::Null => None,
        Value::String(sentence) if asks(sentence) => Some(sentence.clone()),
        _ => return Err(format!("\"agrees\" is the sentence that the person says yes to: one that can be read, of {SENTENCE} letters at most")),
    };
    let life_ms = match &said["holds"] {
        Value::Null => HOLDS_MS,
        holds => holds.as_str().and_then(seconds).map(|s| u64::from(s) * 1000).filter(|ms| *ms <= CONSENT_MS).ok_or_else(|| format!("{holds} is not for how long: \"30s\", \"10m\", at most \"1h\""))?,
    };
    Ok(Agreement { purpose, agrees, life_ms })
}

/// What somebody's own node shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Presentation {
    pub pass: Vouched,
    pub records: Vec<Vouched>,
    pub consent: Vouched,
}

/// One record a presentation showed: the origin's copy of something that is the person's own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Record {
    pub name: String,
    pub schema: Option<u32>,
    pub state: Vec<Stored>,
    /// When the origin made the copy.
    pub at: u64,
}

/// A presentation that was checked, and what it says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Shown {
    /// The consent's id: it is good for one request.
    pub id: String,
    /// The account.
    pub subject: String,
    /// The key of the device that showed it.
    pub node: String,
    /// The scope the account is known in.
    pub scope: String,
    #[serde(rename = "for")]
    pub purpose: Purpose,
    /// The sentence the person said yes to. It is for whoever the device is held out to, to read, and no component is told it
    /// ([`Presenter`]). None: an older app showed it, which asked nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub agrees: Option<String>,
    pub records: Vec<Record>,
    pub made: u64,
    pub expires: u64,
    /// When the origin gave the pass.
    pub issued: u64,
}

/// What a component, and the route that serves a request, are told of a presentation: who
/// showed it, what for, and the names of the records they showed. Not the sentence the person said yes to: a component says on its
/// screen where that stands, and the device draws it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Presenter {
    /// The consent's id: what was agreed to, once.
    pub id: String,
    pub subject: String,
    /// The scope whose identity component knows that account.
    pub scope: String,
    pub records: Vec<String>,
    #[serde(rename = "for")]
    pub purpose: Purpose,
}

impl Shown {
    pub fn presenter(&self) -> Presenter {
        Presenter { id: self.id.clone(), subject: self.subject.clone(), scope: self.scope.clone(), records: self.records.iter().map(|r| r.name.clone()).collect(), purpose: self.purpose.clone() }
    }
}

// ------------------------------------------------------------------ what the origin signs

/// The origin's word that an account is signed in on a device, for anyone that device shows it
/// to. It names no session: nothing in it lets its reader act as the person.
pub fn pass(app: &str, scope: &str, subject: &str, node: &str, now: u64, life_ms: u64) -> ToSign {
    let payload = json!({ "app": app, "scope": scope, "subject": subject, "node": node, "issued": now, "expires": now + life_ms }).to_string();
    ToSign { message: sign::pass_message(&payload), payload }
}

/// The origin's copy of a record that is a person's own, for that person's device.
pub fn record(app: &str, name: &str, schema: Option<u32>, state: &[Stored], node: &str, subject: &str, now: u64) -> ToSign {
    let payload = json!({ "app": app, "name": name, "schema": schema, "state": state, "node": node, "subject": subject, "at": now }).to_string();
    ToSign { message: sign::record_message(&payload), payload }
}

/// The origin's word that a node is one the operator enrolled: what such a node shows
/// somebody's own, so that one knows who it is showing itself to.
pub fn enrolment(app: &str, node: &Enrolled, now: u64, life_ms: u64) -> ToSign {
    let payload = json!({ "app": app, "name": node.name, "key": node.key, "scopes": node.scopes, "issued": now, "expires": now + life_ms }).to_string();
    ToSign { message: sign::enrolment_message(&payload), payload }
}

/// The node an enrolment names, if it is the origin's word, for this application, and has not
/// run out.
pub fn enrolled(said: &Vouched, origin: &str, app: &str, now: u64) -> Option<Enrolled> {
    if !sign::verify(origin, &sign::enrolment_message(&said.payload), &said.signature) {
        return None;
    }
    let v: Value = serde_json::from_str(&said.payload).ok()?;
    if v["app"] != json!(app) || v["expires"].as_u64()? < now {
        return None;
    }
    Some(Enrolled { name: v["name"].as_str()?.into(), key: v["key"].as_str()?.into(), scopes: serde_json::from_value(v["scopes"].clone()).ok()?, alone: None, asks: Vec::new(), left: Default::default() })
}

/// Whose a record is, as its own state says at `path` ("note.author.id": the state key
/// `note`, then into its value).
pub fn owner_of(state: &[Stored], path: &str) -> Option<String> {
    let mut parts = path.split('.');
    let mut at = &state.iter().find(|s| s.key == parts.next().unwrap_or(""))?.value;
    for part in parts {
        at = at.get(part)?;
    }
    at.as_str().filter(|s| !s.is_empty()).map(str::to_string)
}

// ------------------------------------------------------------------ what the device signs

/// What a device signs to show itself: this pass and these records and no others, for one
/// purpose, from now until soon, once. (A device of before the sentence was signed reads this too, and does not see one.)
pub fn consent(app: &str, id: &str, pass: &Vouched, records: &[Vouched], agreed: &Agreement, made: u64) -> ToSign {
    let mut said = json!({
        "app": app, "id": id, "pass": sign::sha256hex(pass.payload.as_bytes()),
        "records": records.iter().map(|r| sign::sha256hex(r.payload.as_bytes())).collect::<Vec<_>>(),
        "for": agreed.purpose, "made": made, "expires": made + agreed.life_ms.min(CONSENT_MS),
    });
    if let Some(sentence) = &agreed.agrees {
        said["agrees"] = json!(sentence);
    }
    let payload = said.to_string();
    ToSign { message: sign::consent_message(&payload), payload }
}

// ------------------------------------------------------------------ as text

/// How such a text begins, so that whoever reads one knows it from any other.
pub const CODE: &str = "APPD1:";
/// The most one may unpack to: a small text can claim to hold a very large one.
const UNPACKED: usize = 256 * 1024;
/// The letters it is written in, which every way there is of handing over a text takes as they are: RFC 9285 (Base45).
const BASE45: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

fn base45(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3 / 2 + 2);
    for pair in bytes.chunks(2) {
        let n = pair.iter().fold(0u32, |n, b| n * 256 + *b as u32);
        out.push(BASE45[(n % 45) as usize] as char);
        out.push(BASE45[(n / 45 % 45) as usize] as char);
        if pair.len() == 2 {
            out.push(BASE45[(n / 2025) as usize] as char);
        }
    }
    out
}

fn unbase45(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u32> = text.bytes().map(|c| BASE45.iter().position(|b| *b == c).map(|at| at as u32)).collect::<Option<_>>()?;
    let mut out = Vec::with_capacity(digits.len() * 2 / 3);
    for group in digits.chunks(3) {
        match group {
            [a, b, c] => out.extend(u16::try_from(a + b * 45 + c * 2025).ok()?.to_be_bytes()),
            [a, b] => out.push(u8::try_from(a + b * 45).ok()?),
            _ => return None,
        }
    }
    Some(out)
}

/// Something for one device to hand another, as a text: packed.
pub fn code<T: Serialize>(what: &T) -> String {
    format!("{CODE}{}", base45(&miniz_oxide::deflate::compress_to_vec(json!(what).to_string().as_bytes(), 9)))
}

/// Something to send in a header.
pub fn header<T: Serialize>(what: &T) -> String {
    sign::b64(json!(what).to_string().as_bytes())
}

/// Read either. None: it is not one of these.
pub fn read<T: serde::de::DeserializeOwned>(text: &str) -> Option<T> {
    let bytes = match text.trim_matches(['\n', '\r']).strip_prefix(CODE) {
        Some(packed) => miniz_oxide::inflate::decompress_to_vec_with_limit(&unbase45(packed)?, UNPACKED).ok()?,
        None => sign::unb64(text)?,
    };
    serde_json::from_slice(&bytes).ok()
}

// ------------------------------------------------------------------ checking one

/// The id somebody's own node gives what it shows: letters, digits and dashes. It is made by a
/// device nobody vouches for, and ends up in addresses and headers.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Check a presentation against the origin's key, for an application, as of `at`: the time it
/// is being shown, or the time a node says it was used. Everything about it that can be
/// checked without asking anyone.
pub fn check(p: &Presentation, app: &str, origin: &str, at: u64) -> Result<Shown, String> {
    if origin.is_empty() || !sign::verify(origin, &sign::pass_message(&p.pass.payload), &p.pass.signature) {
        return Err("the pass is not the origin's word".into());
    }
    let pass: Value = serde_json::from_str(&p.pass.payload).map_err(|_| "the pass is unreadable")?;
    let (Some(subject), Some(node), Some(issued), Some(until)) = (pass["subject"].as_str().filter(|s| !s.is_empty()), pass["node"].as_str().filter(|s| !s.is_empty()), pass["issued"].as_u64(), pass["expires"].as_u64()) else {
        return Err("the pass names nobody".into());
    };
    if pass["app"] != json!(app) {
        return Err("the pass is for another application".into());
    }
    // Only the device the pass was given to can have signed this.
    if !sign::verify(node, &sign::consent_message(&p.consent.payload), &p.consent.signature) {
        return Err("the consent is not signed by the device the pass was given to".into());
    }
    let consent: Value = serde_json::from_str(&p.consent.payload).map_err(|_| "the consent is unreadable")?;
    let (Some(id), Some(made), Some(expires)) = (consent["id"].as_str().filter(|id| is_id(id)), consent["made"].as_u64(), consent["expires"].as_u64()) else {
        return Err("the consent is incomplete".into());
    };
    let purpose: Purpose = serde_json::from_value(consent["for"].clone()).map_err(|_| "the consent does not say what it is for")?;
    if consent["app"] != json!(app) || consent["pass"] != json!(sign::sha256hex(p.pass.payload.as_bytes())) {
        return Err("the consent is for another pass".into());
    }
    if made + SLACK_MS < issued || made > until {
        return Err("the pass had run out when this was shown: the device has to reach the origin, signed in, for a new one".into());
    }
    if expires < made || expires - made > CONSENT_MS {
        return Err("the consent is good for longer than a consent may be".into());
    }
    if at + SLACK_MS < made {
        return Err("the consent is dated later than now".into());
    }
    if at > expires + SLACK_MS {
        return Err("the consent has run out: it has to be shown again".into());
    }
    let agrees = match &consent["agrees"] {
        Value::Null => None,
        Value::String(sentence) if asks(sentence) => Some(sentence.clone()),
        _ => return Err("the consent does not say what was agreed to in a way that can be read".into()),
    };
    let covered: Vec<String> = serde_json::from_value(consent["records"].clone()).unwrap_or_default();
    if covered.len() != p.records.len() {
        return Err("the consent does not cover exactly the records shown".into());
    }
    let mut records = Vec::new();
    // A copy is worth what a pass is: one made longer ago than a pass lasts is too old to go by.
    let life = until.saturating_sub(issued);
    for vouched in &p.records {
        if !sign::verify(origin, &sign::record_message(&vouched.payload), &vouched.signature) {
            return Err("a record is not the origin's word".into());
        }
        if !covered.contains(&sign::sha256hex(vouched.payload.as_bytes())) {
            return Err("the consent does not cover a record that was shown".into());
        }
        let said: Value = serde_json::from_str(&vouched.payload).map_err(|_| "a record is unreadable")?;
        if said["app"] != json!(app) || said["node"] != json!(node) || said["subject"] != json!(subject) {
            return Err("a record was shown that the origin gave to someone else".into());
        }
        let copied = said["at"].as_u64().unwrap_or(0);
        if made > copied + life + SLACK_MS {
            return Err("a record that was shown is too old a copy to go by".into());
        }
        records.push(Record {
            name: said["name"].as_str().ok_or("a record has no name")?.to_string(),
            schema: said["schema"].as_u64().map(|s| s as u32),
            state: serde_json::from_value(said["state"].clone()).map_err(|_| "a record is unreadable")?,
            at: copied,
        });
    }
    Ok(Shown { id: id.into(), subject: subject.into(), node: node.into(), scope: pass["scope"].as_str().unwrap_or("").into(), purpose, agrees, records, made, expires, issued })
}

/// What the papers themselves cannot say, of a presentation that checked out: has the pass been
/// withdrawn since it was given (`revoked`: when the account or the device was last cut off),
/// and has the consent been used for another request (`used_by`)? None: it stands. The origin
/// knows both for certain; an enrolled node knows what it did itself and what it was last told.
pub fn standing(shown: &Shown, revoked: Option<u64>, used_by: Option<&str>, request: &str) -> Option<String> {
    if revoked.is_some_and(|when| shown.issued <= when) {
        return Some("what was shown was withdrawn: whoever showed it has to sign in again".into());
    }
    if used_by.is_some_and(|other| other != request) {
        return Some("what was shown was already used: it is good for one request".into());
    }
    None
}

/// What has been withdrawn lately, for an enrolled node: the origin's word, so a node that is
/// cut off afterwards refuses what it was told of. Accounts and when; devices' keys and when.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Withdrawn {
    pub subjects: BTreeMap<String, u64>,
    pub nodes: BTreeMap<String, u64>,
}

impl Withdrawn {
    /// When the pass that was shown was withdrawn, as far as this says. A device's are
    /// withdrawn for good; an account's, the ones given until then.
    pub fn of(&self, shown: &Shown) -> Option<u64> {
        if self.nodes.contains_key(&shown.node) { Some(u64::MAX) } else { self.subjects.get(&shown.subject).copied() }
    }
}

pub fn withdrawn(app: &str, node: &str, list: &Withdrawn, now: u64) -> ToSign {
    let payload = json!({ "app": app, "node": node, "at": now, "withdrawn": list }).to_string();
    ToSign { message: sign::withdrawn_message(&payload), payload }
}

// ------------------------------------------------------------------ what the person leaves with

/// What a node gives the person it did something for: its own signed word on what it did, and
/// the origin's word on whose machine it is. `says` is the component's own words for it;
/// `settled`, whether the origin has run it already or is still to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Slip {
    pub app: String,
    /// The consent it answers.
    pub consent: String,
    /// The request it was done as, by its id.
    pub request: String,
    #[serde(rename = "for")]
    pub subject: String,
    pub scope: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub says: String,
    pub settled: bool,
    pub at: u64,
}

/// A slip as it is handed over: the signed text, the key that signed it, and that key's
/// enrolment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Handed {
    pub key: String,
    pub slip: Vouched,
    pub enrolment: Vouched,
}

pub fn slip(slip: &Slip) -> ToSign {
    let payload = json!(slip).to_string();
    ToSign { message: sign::slip_message(&payload), payload }
}

/// Check a slip: signed by the machine it names, which the origin says the operator enrolled
/// for the scope it speaks of. None: it is worth nothing.
pub fn read_slip(handed: &Handed, origin: &str, app: &str, now: u64) -> Option<(Slip, Enrolled)> {
    let by = enrolled(&handed.enrolment, origin, app, now).filter(|node| node.key == handed.key)?;
    if !sign::verify(&handed.key, &sign::slip_message(&handed.slip.payload), &handed.slip.signature) {
        return None;
    }
    let slip: Slip = serde_json::from_str(&handed.slip.payload).ok()?;
    (slip.app == app && by.scopes.contains(&slip.scope)).then_some((slip, by))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Key;

    const APP: &str = "shop";
    const NOW: u64 = 1_000_000_000;

    fn vouch(key: &Key, to_sign: ToSign) -> Vouched {
        Vouched { signature: key.sign(&to_sign.message), payload: to_sign.payload }
    }

    struct World {
        origin: Key,
        phone: Key,
        pass: Vouched,
        order: Vouched,
    }

    fn world() -> World {
        let (origin, phone) = (Key::from_seed([1; 32]), Key::from_seed([2; 32]));
        let pass = vouch(&origin, pass(APP, "ecommerce", "ada", &phone.public(), NOW, 3_600_000));
        let state = vec![Stored { key: "order".into(), value: json!({ "id": "HW-1", "customer": { "id": "ada" } }) }];
        let order = vouch(&origin, record(APP, "shop/ecommerce/order/HW-1", Some(1), &state, &phone.public(), "ada", NOW));
        World { origin, phone, pass, order }
    }

    fn mug() -> Value {
        json!({ "orderId": "HW-1", "sku": "mug", "quantity": 1 })
    }

    fn purpose() -> Purpose {
        Purpose { scope: "store-001".into(), method: "POST".into(), path: "/returns".into(), body: mug() }
    }

    const SENTENCE_LONG: usize = super::SENTENCE + 1;
    const SENTENCE: &str = "Bring back one mug of order HW-1";

    fn agreed() -> Agreement {
        Agreement { purpose: purpose(), agrees: Some(SENTENCE.into()), life_ms: 600_000 }
    }

    fn shown(w: &World, signer: &Key) -> Presentation {
        let consent = vouch(signer, consent(APP, "c1", &w.pass, std::slice::from_ref(&w.order), &agreed(), NOW + 1000));
        Presentation { pass: w.pass.clone(), records: vec![w.order.clone()], consent }
    }

    #[test]
    fn a_presentation_says_who_what_and_what_for() {
        let w = world();
        let p = shown(&w, &w.phone);
        let s = check(&read(&code(&p)).unwrap(), APP, &w.origin.public(), NOW + 2000).unwrap();
        assert_eq!(read::<Presentation>(&header(&p)).unwrap(), p);
        assert_eq!((s.subject.as_str(), s.id.as_str(), s.node.clone()), ("ada", "c1", w.phone.public()));
        assert_eq!(s.records[0].name, "shop/ecommerce/order/HW-1");
        assert!(s.purpose.covers("store-001", "post", "/returns/", &json!({ "quantity": 1, "sku": "mug", "orderId": "HW-1" })));
        assert!(!s.purpose.covers("store-001", "POST", "/refunds", &mug()));
        assert!(!s.purpose.covers("store-001", "POST", "/returns/%zz", &mug()));
        assert!(!s.purpose.covers("store-002", "POST", "/returns", &mug()));
        assert!(!s.purpose.covers("store-001", "POST", "/returns", &json!({ "orderId": "HW-1", "sku": "mug", "quantity": 2 })));
        assert_eq!(owner_of(&s.records[0].state, "order.customer.id").as_deref(), Some("ada"));
        assert_eq!(owner_of(&s.records[0].state, "order.nobody.id"), None);
    }

    #[test]
    fn the_sentence_somebody_said_yes_to_is_signed_and_no_component_is_told_it() {
        let w = world();
        let p = shown(&w, &w.phone);
        let s = check(&p, APP, &w.origin.public(), NOW + 2000).unwrap();
        assert_eq!(s.agrees.as_deref(), Some(SENTENCE));
        assert!(!json!(s.presenter()).to_string().contains(SENTENCE));
        // Another sentence under the same signature.
        let mut other = p.clone();
        other.consent.payload = other.consent.payload.replace("one mug", "two mugs");
        assert!(check(&other, APP, &w.origin.public(), NOW + 2000).unwrap_err().contains("not signed by the device"));
        // One of an older app, which asked nothing.
        let quiet = vouch(&w.phone, consent(APP, "c1", &w.pass, &[], &Agreement { agrees: None, ..agreed() }, NOW));
        assert!(!quiet.payload.contains("agrees"));
        assert_eq!(check(&Presentation { pass: w.pass.clone(), records: vec![], consent: quiet }, APP, &w.origin.public(), NOW).unwrap().agrees, None);
        // One that cannot be read as it is written, signed by somebody who changed their device.
        for sentence in ["", " ", "Bring back\nnothing", "Bring back \u{202e}gum eno", "Bring\u{200b}back", &"a".repeat(SENTENCE_LONG)] {
            let odd = vouch(&w.phone, consent(APP, "c1", &w.pass, &[], &Agreement { agrees: Some(sentence.into()), ..agreed() }, NOW));
            assert!(check(&Presentation { pass: w.pass.clone(), records: vec![], consent: odd }, APP, &w.origin.public(), NOW).unwrap_err().contains("can be read"), "{sentence:?}");
        }
    }

    #[test]
    fn what_a_press_asks_a_device_to_sign_is_a_request_a_sentence_and_a_while() {
        let said = |more: Value| {
            let mut said = json!({ "for": purpose(), "agrees": SENTENCE });
            said.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            agreement(&said)
        };
        assert_eq!(said(json!({})).unwrap(), agreed());
        assert_eq!(said(json!({ "holds": "30s" })).unwrap().life_ms, 30_000);
        assert_eq!(said(json!({ "holds": "1h" })).unwrap().life_ms, CONSENT_MS);
        assert_eq!(said(json!({ "agrees": null })).unwrap().agrees, None);
        for holds in [json!("61m"), json!("2d"), json!("0m"), json!("soon"), json!(""), json!(600)] {
            assert!(said(json!({ "holds": holds })).unwrap_err().contains("at most"), "{holds}");
        }
        for agrees in [json!(""), json!("  "), json!(7), json!("one\ntwo"), json!("a".repeat(SENTENCE_LONG))] {
            assert!(said(json!({ "agrees": agrees })).unwrap_err().contains("agrees"), "{agrees}");
        }
        // Only what does something is agreed to, at an address that is read in one way.
        for (method, path) in [("GET", "/returns"), ("QUERY", "/returns"), ("", "/returns"), ("POST", "returns"), ("POST", "/returns?all=1"), ("POST", "/../returns"), ("POST", "/returns/%2e%2e/x")] {
            assert!(said(json!({ "for": { "scope": "store-001", "method": method, "path": path } })).unwrap_err().contains("what it is for"), "{method} {path}");
        }
    }

    #[test]
    fn an_id_that_would_read_as_something_else_is_refused() {
        let w = world();
        for id in ["", "a/b", "a b", "a\r\nx: y", "APPD1:A", &"a".repeat(65)] {
            let consent = vouch(&w.phone, consent(APP, id, &w.pass, &[], &agreed(), NOW));
            assert!(check(&Presentation { pass: w.pass.clone(), records: vec![], consent }, APP, &w.origin.public(), NOW).is_err(), "{id:?}");
        }
    }

    #[test]
    fn a_pass_is_the_origins_word_and_nobody_elses() {
        let w = world();
        let p = shown(&w, &w.phone);
        // Checked against another origin's key.
        assert!(check(&p, APP, &Key::from_seed([9; 32]).public(), NOW + 2000).unwrap_err().contains("origin's word"));
        // A pass someone made for themselves.
        let thief = Key::from_seed([5; 32]);
        let forged = vouch(&thief, pass(APP, "ecommerce", "ada", &thief.public(), NOW, 3_600_000));
        let consent = vouch(&thief, consent(APP, "c1", &forged, &[], &agreed(), NOW));
        assert!(check(&Presentation { pass: forged, records: vec![], consent }, APP, &w.origin.public(), NOW).unwrap_err().contains("origin's word"));
        assert!(check(&p, "other-app", &w.origin.public(), NOW + 2000).unwrap_err().contains("another application"));
    }

    #[test]
    fn a_pass_someone_copied_is_no_use_without_the_devices_key() {
        let w = world();
        let thief = Key::from_seed([5; 32]);
        let p = shown(&w, &thief);
        assert!(check(&p, APP, &w.origin.public(), NOW + 2000).unwrap_err().contains("not signed by the device"));
    }

    #[test]
    fn a_consent_covers_what_it_names_and_nothing_else() {
        let w = world();
        let mut p = shown(&w, &w.phone);
        // A record added afterwards.
        let state = vec![Stored { key: "order".into(), value: json!({ "id": "HW-2" }) }];
        let other = vouch(&w.origin, record(APP, "shop/ecommerce/order/HW-2", Some(1), &state, &w.phone.public(), "ada", NOW));
        p.records.push(other.clone());
        assert!(check(&p, APP, &w.origin.public(), NOW + 2000).unwrap_err().contains("exactly the records"));
        // A record swapped for another.
        p.records = vec![other];
        assert!(check(&p, APP, &w.origin.public(), NOW + 2000).unwrap_err().contains("does not cover"));
        // A consent made for another pass.
        let mut p = shown(&w, &w.phone);
        p.pass = vouch(&w.origin, pass(APP, "ecommerce", "ada", &w.phone.public(), NOW + 5, 3_600_000));
        assert!(check(&p, APP, &w.origin.public(), NOW + 2000).unwrap_err().contains("another pass"));
    }

    #[test]
    fn a_record_is_the_origins_and_was_given_to_this_person_on_this_device() {
        let w = world();
        let state = vec![Stored { key: "order".into(), value: json!({ "id": "HW-9" }) }];
        let show = |record: Vouched| {
            let consent = vouch(&w.phone, consent(APP, "c1", &w.pass, std::slice::from_ref(&record), &agreed(), NOW));
            check(&Presentation { pass: w.pass.clone(), records: vec![record], consent }, APP, &w.origin.public(), NOW).unwrap_err()
        };
        // Changed after it was signed.
        let mut changed = w.order.clone();
        changed.payload = changed.payload.replace("HW-1", "HW-7");
        assert!(show(changed).contains("origin's word"));
        // Somebody else's order, on somebody else's device.
        let bobs = vouch(&w.origin, record(APP, "shop/ecommerce/order/HW-9", Some(1), &state, &Key::from_seed([6; 32]).public(), "bob", NOW));
        assert!(show(bobs).contains("someone else"));
        // This device, another account that was signed in on it.
        let earlier = vouch(&w.origin, record(APP, "shop/ecommerce/order/HW-9", Some(1), &state, &w.phone.public(), "bob", NOW));
        assert!(show(earlier).contains("someone else"));
    }

    #[test]
    fn a_consent_is_good_for_a_short_while_and_a_pass_until_it_runs_out() {
        let w = world();
        let p = shown(&w, &w.phone);
        assert!(check(&p, APP, &w.origin.public(), NOW + 1000 + 600_000 + SLACK_MS + 1).unwrap_err().contains("run out"));
        assert!(check(&p, APP, &w.origin.public(), NOW - 10 * 60_000).unwrap_err().contains("later than now"));
        // Shown after the pass ran out.
        let late = vouch(&w.phone, consent(APP, "c2", &w.pass, std::slice::from_ref(&w.order), &agreed(), NOW + 3_600_001));
        let p = Presentation { pass: w.pass.clone(), records: vec![w.order.clone()], consent: late };
        assert!(check(&p, APP, &w.origin.public(), NOW + 3_600_002).unwrap_err().contains("pass had run out"));
        // A consent cannot be made to last.
        let long = consent(APP, "c3", &w.pass, &[], &agreed(), NOW).payload.replace(&(NOW + 600_000).to_string(), &(NOW + 2 * CONSENT_MS).to_string());
        let long = Vouched { signature: w.phone.sign(&sign::consent_message(&long)), payload: long };
        assert!(check(&Presentation { pass: w.pass.clone(), records: vec![], consent: long }, APP, &w.origin.public(), NOW).unwrap_err().contains("longer than"));
    }

    #[test]
    fn the_origin_knows_what_nobody_in_the_store_could() {
        let w = world();
        let s = check(&shown(&w, &w.phone), APP, &w.origin.public(), NOW + 2000).unwrap();
        assert_eq!(standing(&s, None, None, "r1"), None);
        assert_eq!(standing(&s, None, Some("r1"), "r1"), None);
        assert!(standing(&s, None, Some("r0"), "r1").unwrap().contains("already used"));
        assert!(standing(&s, Some(NOW + 50), None, "r1").unwrap().contains("withdrawn"));
        // A pass given after the account was cut off, and let back in, stands.
        assert_eq!(standing(&s, Some(NOW - 50), None, "r1"), None);
    }

    #[test]
    fn a_slip_is_signed_by_the_machine_that_did_it_and_says_whose_machine_that_is() {
        let w = world();
        let now = NOW;
        let handheld = Key::from_seed([3; 32]);
        let node = Enrolled { name: "handheld-4".into(), key: handheld.public(), scopes: vec!["store-001".into()], alone: None, asks: vec![], left: Default::default() };
        let cert = vouch(&w.origin, enrolment(APP, &node, NOW, 86_400_000));
        assert_eq!(enrolled(&cert, &w.origin.public(), APP, NOW + 5).unwrap().name, "handheld-4");
        assert!(enrolled(&cert, &w.origin.public(), APP, NOW + 86_400_001).is_none());
        assert!(enrolled(&cert, &w.phone.public(), APP, NOW).is_none());
        let took = |scope: &str| Slip { app: APP.into(), consent: "c1".into(), request: "r1".into(), subject: "ada".into(), scope: scope.into(), method: "POST".into(), path: "/returns".into(), status: 201, says: "Taken back.".into(), settled: false, at: NOW };
        let good = Handed { key: handheld.public(), slip: vouch(&handheld, slip(&took("store-001"))), enrolment: cert.clone() };
        let (read, by) = read_slip(&super::read(&code(&good)).unwrap(), &w.origin.public(), APP, now).unwrap();
        assert_eq!((by.name.as_str(), read), ("handheld-4", took("store-001")));
        // Someone else's enrolment beside their own slip; a slip for a scope the machine is
        // not enrolled for; one that was changed.
        let stranger = Key::from_seed([8; 32]);
        for bad in [
            Handed { key: stranger.public(), slip: vouch(&stranger, slip(&took("store-001"))), enrolment: cert.clone() },
            Handed { key: handheld.public(), slip: vouch(&handheld, slip(&took("store-002"))), enrolment: cert.clone() },
            Handed { key: handheld.public(), slip: Vouched { payload: good.slip.payload.replace("201", "200"), ..good.slip.clone() }, enrolment: cert.clone() },
        ] {
            assert!(read_slip(&bad, &w.origin.public(), APP, now).is_none());
        }
    }

    #[test]
    fn a_store_that_was_told_of_a_withdrawal_goes_by_it() {
        let w = world();
        let s = check(&shown(&w, &w.phone), APP, &w.origin.public(), NOW + 2000).unwrap();
        let lately = |subjects: &[(&str, u64)], nodes: &[(String, u64)]| Withdrawn { subjects: subjects.iter().map(|(s, at)| (s.to_string(), *at)).collect(), nodes: nodes.iter().cloned().collect() };
        assert_eq!(standing(&s, lately(&[("bob", NOW + 9)], &[]).of(&s), None, "r"), None);
        assert_eq!(standing(&s, lately(&[("ada", NOW - 9)], &[]).of(&s), None, "r"), None);
        assert!(standing(&s, lately(&[("ada", NOW + 9)], &[]).of(&s), None, "r").is_some());
        // A lost phone: every pass it was ever given.
        assert!(standing(&s, lately(&[], &[(w.phone.public(), NOW - 9)]).of(&s), None, "r").is_some());
    }

    #[test]
    fn a_copy_that_is_older_than_a_pass_lasts_is_not_gone_by() {
        let w = world();
        let state = vec![Stored { key: "order".into(), value: json!({ "id": "HW-1" }) }];
        let old = vouch(&w.origin, record(APP, "shop/ecommerce/order/HW-1", Some(1), &state, &w.phone.public(), "ada", NOW - 3_600_000 - SLACK_MS - 1));
        let consent = vouch(&w.phone, consent(APP, "c1", &w.pass, std::slice::from_ref(&old), &agreed(), NOW));
        assert!(check(&Presentation { pass: w.pass.clone(), records: vec![old], consent }, APP, &w.origin.public(), NOW).unwrap_err().contains("too old"));
    }

    #[test]
    fn text_is_packed_small() {
        // RFC 9285's own examples.
        assert_eq!(base45(b"AB"), "BB8");
        assert_eq!(base45(b"Hello!!"), "%69 VD92EX0");
        assert_eq!(unbase45("QED8WEX0").unwrap(), b"ietf!");
        for bad in ["GGW", "::", "A", "ab"] {
            assert!(unbase45(bad).is_none(), "{bad}");
        }
        assert!(read::<Value>("HW-21490").is_none());
        // A small text that claims to hold a very large one is not unpacked.
        let bomb = format!("{CODE}{}", base45(&miniz_oxide::deflate::compress_to_vec(&vec![b' '; 4 * UNPACKED], 9)));
        assert!(bomb.len() < 4000 && read::<Value>(&bomb).is_none());
        // An order of two lines, as the reference application keeps one: whatever hands it over is done in a moment.
        let line = |sku: &str| json!({ "sku": sku, "name": "Matte Stoneware Mug", "quantity": 2, "unitPrice": 1200, "amount": 2400, "picture": { "key": format!("products/{sku}"), "alt": "A matte stoneware mug on a table", "tint": "#d9cdbd" } });
        let order = json!({ "id": "HW-21490", "channel": "online", "customer": { "id": "acct_7f3a9c2e41b8d605", "name": "Ada Lovelace", "email": "ada@example.com" }, "lines": [line("mug"), line("tee")], "status": "paid", "open": true,
            "totals": { "subtotal": 4800, "discounts": [], "items": 4800, "tax": 420, "fulfillment": 0, "total": 5220 }, "fulfillment": { "method": "pickup-store-001", "label": "Pick up at Hartwell Mission Street" },
            "payment": { "id": "3d0c8f5e-9d55-4b4e-8a35-0f6d1c9b8a11", "method": "card" }, "history": [{ "status": "paid", "at": NOW }, { "status": "ready-for-pickup", "at": NOW }, { "status": "picked-up", "at": NOW }] });
        let w = world();
        let shown = vouch(&w.origin, record(APP, "shop/ecommerce/order/HW-21490", Some(1), &[Stored { key: "order".into(), value: order }], &w.phone.public(), "ada", NOW));
        let consent = vouch(&w.phone, consent(APP, "6f1d2c3b-7a48-4e59-9b60-1c2d3e4f5a6b", &w.pass, std::slice::from_ref(&shown), &agreed(), NOW));
        let text = code(&Presentation { pass: w.pass.clone(), records: vec![shown], consent });
        assert!(text.len() < 2200, "{} characters", text.len());
    }
}
