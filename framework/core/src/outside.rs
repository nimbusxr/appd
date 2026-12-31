//! What is done outside: in a system this host does not run, where nothing can be taken back
//! by restoring a copy (a card is charged, a parcel is booked, a message is sent).
//!
//! A component has no network. It names a system and says what to ask it; where that system is,
//! and with which key it is asked, is the composition's to say (`outside` in the component's
//! configuration), and the component is told neither. The request it does this for was kept
//! before any of it ran (see `once`), so whoever finds it half done runs it again and comes to
//! the same question. Each question therefore has a name that follows from the request, and is
//! asked under it (`Idempotency-Key`): asked twice, it is done once.
//!
//! An answer is an answer. No answer is not a refusal: the component is not told, its run
//! stops, and another asks again under the same name.
//!
//! A component may also say how to ask (`Way`): GET, POST, PUT or DELETE. Then it hears whatever the system answered, with its
//! status. A GET changes nothing, and is for a request that only looks as well; so is a POST or a PUT of which the component says
//! that it changes nothing there either. It is believed: only it knows the system.
//!
//! Who asks (ADR 157): the origin wherever it can be reached and has an address, and otherwise whoever decides in its place and has
//! one. A key is only ever where it was put: the origin has those it was told, a server in a building those that were set on it, and
//! no device has any. Devices ask what needs none, where the composition tells them the address (`embed` of a system). What
//! changes something is asked elsewhere than at the origin only by a machine that the operator enrolled to (`asks`), and the origin takes
//! its word for what was answered. What may have been done, and nobody knows, is not done a second time, unless the composition says
//! that the system knows a question that is asked twice (`idempotent`).
use crate::carries::CARRIES_SAID;
use crate::conditions::hold_in;
use crate::nodes::{Enrolled, Holder};
use crate::passwords;
use crate::refusals::plain;
use crate::registry;
use crate::sign;
use crate::tools::encode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use ts_rs::TS;
use appd_engine::{begins_like_a_key, names_a_secret, off_origin, typed_key, Allow, EpisodeView, Json};

/// What a component was told by a system outside.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Heard {
    Answer { value: Json },
    Refusal { message: String },
    /// It did not say: ask again, under the same name.
    Nothing,
}

/// How a component wants a system asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Way {
    /// `outside`: a POST that changes something. Of a refusal the component is told the words.
    Changes,
    /// `outside_look`: a POST that changes nothing.
    Looks,
    /// `outside_http`: the component hears what the system answered, whatever that is.
    Get,
    Post,
    Put,
    Delete,
    /// `outside_http_look`: the same, of a system that wants a body for a question that changes nothing.
    PostLooks,
    PutLooks,
}
impl Way {
    /// As a component asks: `method` for `outside_http`, `looks` for `outside_look`, both for `outside_http_look`.
    pub fn of(request: &Value) -> Result<Way, String> {
        let looks = request["looks"] == json!(true);
        match &request["method"] {
            Value::Null => Ok(if looks { Way::Looks } else { Way::Changes }),
            method => match method.as_str() {
                Some("GET") if !request["body"].is_null() => Err("a system is asked nothing in the body of a GET: say it in the path".into()),
                Some("GET") => Ok(Way::Get),
                Some("POST") => Ok(if looks { Way::PostLooks } else { Way::Post }),
                Some("PUT") => Ok(if looks { Way::PutLooks } else { Way::Put }),
                Some("DELETE") if looks => Err("a DELETE changes something: POST and PUT may be asked by whoever only looks, where the system changes nothing then".into()),
                Some("DELETE") => Ok(Way::Delete),
                _ => Err(format!("{method} is no way to ask a system: GET, POST, PUT and DELETE are")),
            },
        }
    }
    /// Nothing is changed there: if nobody answers, the component is told so, and nobody asks again later.
    pub fn looks(self) -> bool {
        matches!(self, Way::Looks | Way::Get | Way::PostLooks | Way::PutLooks)
    }
    /// It is asked under a name, so that it is done once. (`outside_look` always was, by a change.)
    pub fn named(self) -> bool {
        !self.looks() || self == Way::Looks
    }
    /// Whoever asks this again, under the same name, is told the same: such a system knows the names (ADR 53). Where the component hears whatever
    /// is answered, a second PUT or DELETE may be answered as what it is, the second; and what only asks is told how things are now.
    pub fn same(self) -> bool {
        self == Way::Changes
    }
    fn method(self) -> &'static str {
        match self { Way::Get => "GET", Way::Put | Way::PutLooks => "PUT", Way::Delete => "DELETE", Way::Changes | Way::Looks | Way::Post | Way::PostLooks => "POST" }
    }
    /// The component hears the status and the body, also of a refusal.
    fn whole(self) -> bool {
        !matches!(self, Way::Changes | Way::Looks)
    }
}

/// The name of the nth question a component asks outside for one request. `run`: the run of it
/// that asks, "<request>#<attempt>.<run>"; all runs of one attempt ask under the same names.
pub fn name(run: &str, by: &str, n: usize) -> String {
    let attempt = run.rsplit_once('.').map_or(run, |(attempt, _)| attempt);
    sign::sha256hex(json!(["appd-outside", attempt, by, n]).to_string().as_bytes())[..48].to_string()
}

/// Something a run promised to undo: a method of a component, and with what it is called.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Promise {
    pub by: String,
    pub entrypoint: String,
    pub method: String,
    pub args: Json,
}

/// The names under which what a run promised is undone, as "<request>~<attempt>~<what>.<n>". Two runs of one attempt may both promise
/// it, and it is undone once: so a name says what is undone. They may also have promised different things, where one went on
/// with another version of a component. `n` counts what is the same within a run: the same goods on two lines are put back twice.
pub fn undone_as(run: &str, promises: &[Promise]) -> Vec<String> {
    // (Only the last "#" is the run's: what comes before is the request, whatever is in its name.)
    let attempt = run.rsplit_once('.').map_or(run, |(attempt, _)| attempt);
    let attempt = attempt.rsplit_once('#').map_or(attempt.to_string(), |(request, n)| format!("{request}~{n}"));
    let mut same = std::collections::BTreeMap::new();
    let named = promises.iter().map(|p| {
        let what = sign::sha256hex(json!(["appd-undo", p.by, p.entrypoint, p.method, p.args]).to_string().as_bytes())[..16].to_string();
        let n = same.entry(what.clone()).and_modify(|n| *n += 1).or_insert(0);
        format!("{attempt}~{what}.{n}")
    });
    named.collect()
}

/// The system a component names, as its composition configured it (its secrets still by name),
/// if it may ask there for `path`: a path stays beneath the system's address, also for a system that takes an
/// encoded `/` for one. A dot is never encoded, nor is a `%`; in what follows a `?` anything can be.
pub fn place(config: &Value, system: &str, path: &str) -> Result<Value, String> {
    let to = &config["outside"][system];
    if !to.is_object() {
        return Err(format!("[503] no system \"{system}\" is configured for this component: its composition says where one is, in \"outside\""));
    }
    let (seen, asked) = path.split_once('?').unwrap_or((path, ""));
    let parts = seen.replace("%2F", "/").replace("%2f", "/");
    let beneath = !parts.contains("//") && !parts.split('/').any(|part| matches!(part, "." | ".."));
    let plain = path.starts_with('/') && beneath && !path.contains('\\') && path.chars().all(|c| c.is_ascii_graphic() && !matches!(c, '#' | '@')) && encoded(seen, |byte| !byte.is_ascii_control() && !matches!(byte, b'\\' | b'.' | b'%')) && encoded(asked, |_| true);
    if !plain {
        return Err(format!("\"{path}\" is not a path of \"{system}\""));
    }
    Ok(to.clone())
}

/// Whether all that is encoded in a text is encoded as it has to be, and `may` be.
fn encoded(text: &str, may: fn(u8) -> bool) -> bool {
    text.split('%').skip(1).all(|after| after.get(..2).filter(|two| two.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|two| u8::from_str_radix(two, 16).ok()).is_some_and(may))
}

/// A question as it is sent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Question {
    /// What it is asked under, however often. Empty: it changes nothing, and may be asked as often as anybody likes.
    pub name: String,
    pub method: String,
    pub url: String,
    /// What it is asked with besides its name, its body and what that is: the key, in the
    /// header the system takes it in (`auth`: "bearer", the default, or a header's name), and
    /// the headers it is always asked with (`headers`).
    pub headers: std::collections::BTreeMap<String, String>,
    /// The body as it is sent, and what it is.
    pub body: Option<String>,
    pub content_type: Option<String>,
    /// The host signs it, and says which component asks and for whom: there is no key to keep.
    pub signed: bool,
    /// It changes nothing there (`Way::looks`).
    pub looks: bool,
    /// Another run that asks it is told the same (`Way::same`).
    pub same: bool,
    /// What it takes to be let in there, or to believe that it is who it says, beyond what everybody trusts. Whoever asks it goes through
    /// the helper then (framework/tls).
    pub tls: Option<Tls>,
    /// The key it is asked with, for whoever has to say that it was not taken ([`Untaken`]).
    pub key: Option<String>,
    /// An answer with this status says that. None: it is asked with no key.
    pub untaken_at: Option<u16>,
}

/// What a system did not take of its keys and certificates, of those that it was asked with for one question.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Untaken {
    pub keys: Vec<String>,
    pub certificates: Vec<String>,
}
/// The system as it is asked now, and a line for whoever runs this that says so. No key is in that, only what each is called.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Next {
    pub to: Json,
    pub says: String,
}
/// What there may be a list of, and what one is called.
const SEVERAL: [&str; 2] = ["key", "certificate"];
/// How many one list has at most: each that is not taken is one more question to the system.
const EACH: usize = 4;
/// What is said as one, or as a list.
fn each(said: &Value) -> &[Value] {
    match said { Value::Null => &[], Value::Array(all) => all, one => std::slice::from_ref(one) }
}

/// A system did not take what it was asked with: with which of its keys and certificates is it asked now? None: there is none left, and what it said is said
/// to the component. Whoever does not take a key has done nothing of what it was asked, so it is the same question, under the same name.
///
/// They are tried in the order they are listed in, and right after each the one that the same secret was before it was changed (`before`): somebody
/// who gives out a wrong key finds that out in a log, and nobody else does. Every question begins with the first again. Which one was good is noted
/// nowhere, or a key that was withdrawn for an hour would stay away for longer.
///
/// `to`: as it is configured: with the names of secrets at the origin, whose values are `now` and `before`, and written out in the file of a machine. They are
/// looked up anew each time, so whoever is asking while a key is changed goes on with the new one.
pub fn next(system: &str, to: &Value, now: &BTreeMap<String, Value>, before: &BTreeMap<String, Value>, untaken: &Untaken) -> Option<Next> {
    let (mut next, mut says) = (registry::fill(to, now), String::new());
    for (what, not) in SEVERAL.into_iter().zip([&untaken.keys, &untaken.certificates]).filter(|(_, not)| !not.is_empty()) {
        let several = to[what].is_array();
        let mut all = Vec::new();
        for (i, one) in each(&to[what]).iter().enumerate() {
            match one["$secret"].as_str() {
                Some(name) => all.extend([(now.get(name), format!("\"{name}\"")), (before.get(name), format!("what \"{name}\" was before it was changed"))]),
                None => all.push((Some(one), if several { format!("number {} of its list", i + 1) } else { "the one it has".into() })),
            }
        }
        let is = |value: &Option<&Value>, other: &str| value.and_then(Value::as_str) == Some(other);
        let was = not.last().and_then(|last| all.iter().find(|(value, _)| is(value, last))).map_or("the one it was asked with", |(_, called)| called);
        let (value, called) = all.iter().find(|(value, _)| value.is_some_and(Value::is_string) && !not.iter().any(|no| is(value, no)))?;
        next[what] = value.cloned()?;
        says = format!("\"{system}\" does not take the {what} it is asked with, {was}: it is asked again with {called}");
    }
    Some(Next { to: next, says })
}

/// How an encrypted connection is made that is not like everybody's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Tls {
    /// The certificate that is shown there, and its key, in one text (PEM).
    pub certificate: Option<String>,
    /// Whose it is, an authority of the operator's own says, and none of those that everybody trusts.
    pub own: bool,
}
/// The one that a system is asked with first. (A secret that nobody has set yet is passed over.)
fn first(said: &Value) -> Option<&str> { each(said).iter().find_map(Value::as_str) }

/// `to`: the system as configured, with its secrets filled in. None: it is like everybody's.
fn tls(system: &str, to: &Value) -> Result<Option<Tls>, String> {
    let certificate = match (to.get("certificate"), first(&to["certificate"])) {
        (None, _) => None,
        (_, Some(text)) => Some(text.to_string()),
        _ => return Err(format!("[503] the certificate that \"{system}\" is to be shown is not kept here")),
    };
    let own = to["tls"] == "own";
    if !own && !matches!(to["tls"], Value::Null | Value::Bool(_)) {
        return Err(format!("[503] what the composition says about \"{system}\" in \"tls\" is neither true nor \"own\""));
    }
    Ok((own || certificate.is_some()).then_some(Tls { certificate, own }))
}

/// `to`: the system as configured, with its secrets filled in. A key is sent in the clear to
/// nobody but this machine and the network it is in. `run`: none for a GET.
pub fn question(run: Option<&str>, by: &str, n: usize, way: Way, system: &str, to: &Value, path: &str, body: &Value) -> Result<Question, String> {
    let url = to["url"].as_str().unwrap_or("").trim_end_matches('/');
    let key = first(&to["key"]).map(String::from);
    // (One that anybody may see is sent as a key is, and is none.)
    let public = to["publicKey"].as_str().map(String::from);
    let (scheme, rest) = url.split_once("://").unwrap_or(("", ""));
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if !matches!(scheme, "http" | "https") || host.is_empty() || host.contains('@') || url.contains(['?', '#']) {
        return Err(format!("[503] \"{system}\" has no address to be asked at"));
    }
    if to.get("key").is_some() && key.is_none() {
        return Err(format!("[503] the key \"{system}\" is asked with is not kept here"));
    }
    let name_of = host.rsplit_once(':').map_or(host, |(name, port)| if port.bytes().all(|b| b.is_ascii_digit()) { name } else { host });
    let near = name_of == "127.0.0.1" || name_of == "[::1]" || ["localhost", "internal"].iter().any(|end| name_of == *end || name_of.ends_with(&format!(".{end}")));
    let signed = to["auth"] == "signed";
    if signed && key.is_some() {
        return Err(format!("[503] \"{system}\" is asked with a signature or with a key, not with both"));
    }
    if signed && scheme == "http" && !near {
        return Err(format!("[503] what \"{system}\" is asked is signed, and its address is not https"));
    }
    if key.is_some() && scheme == "http" && !near {
        return Err(format!("[503] \"{system}\" is asked with a key, and its address is not https"));
    }
    let tls = tls(system, to)?;
    if tls.is_some() && scheme == "http" {
        return Err(format!("[503] \"{system}\" is to be shown a certificate, or to show one of an authority of your own, and its address is not https"));
    }
    let said = if !way.whole() && body.is_null() { &json!({}) } else { body };
    let (content_type, body) = match said {
        Value::Null => (None, None),
        said if to["encoding"] == "form" => (Some("application/x-www-form-urlencoded".into()), Some(form(said))),
        said => (Some("application/json".into()), Some(said.to_string())),
    };
    let mut headers = std::collections::BTreeMap::new();
    for (header, value) in to["headers"].as_object().into_iter().flatten() {
        let header = header.to_ascii_lowercase();
        let Some(value) = value.as_str() else { return Err(format!("[503] the header \"{header}\" of \"{system}\" is not text")) };
        // Who is asking, and the name it is asked under, are the host's to say.
        if matches!(header.as_str(), "authorization" | "idempotency-key" | "content-type" | "host" | "cookie") || header.starts_with("x-appd-") || !header.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(format!("[503] \"{system}\" may not be asked with the header \"{header}\""));
        }
        headers.insert(header, value.to_string());
    }
    if let Some(key) = key.clone().or(public) {
        match to["auth"].as_str().unwrap_or("bearer") {
            "bearer" => headers.insert("authorization".into(), format!("Bearer {key}")),
            header if !header.is_empty() && header.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => headers.insert(header.to_ascii_lowercase(), key),
            other => return Err(format!("[503] \"{system}\" takes its key in \"{other}\", which is not a header")),
        };
    }
    Ok(Question { name: run.map(|run| name(run, by, n)).unwrap_or_default(), method: way.method().into(), url: format!("{url}{path}"), headers, body, content_type, signed, looks: way.looks(), same: way.same(), tls, untaken_at: key.as_ref().map(|_| 401), key })
}

/// A body as a form, the way a system that takes forms reads nested values (Stripe's API, say):
/// `metadata[reference]=N-21490`, `items[0][title]=hello`. Configured as `encoding: form`.
pub fn form(body: &Value) -> String {
    fn put(out: &mut Vec<String>, key: String, value: &Value) {
        match value {
            Value::Object(map) => map.iter().for_each(|(k, v)| put(out, if key.is_empty() { k.clone() } else { format!("{key}[{k}]") }, v)),
            Value::Array(items) => items.iter().enumerate().for_each(|(i, v)| put(out, format!("{key}[{i}]"), v)),
            Value::Null => {}
            Value::String(text) => out.push(format!("{}={}", encode(&key), encode(text))),
            other => out.push(format!("{}={}", encode(&key), encode(&other.to_string()))),
        }
    }
    let mut out = Vec::new();
    put(&mut out, String::new(), body);
    out.join("&")
}

/// Where a component is connected to a system that does not speak HTTP.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Line {
    /// One of these: the first that takes the connection.
    pub addresses: Vec<String>,
    /// What is said there is encrypted, and the other side shows whose it is.
    pub tls: bool,
    /// As it is where the certificate that is shown there, or the one it shows, is not like everybody's.
    pub through: Option<Tls>,
    /// Whom the component signs in as, and in which way if the composition says so (passwords.rs). With what, it is not told.
    pub user: Option<String>,
    pub mechanism: Option<String>,
}

/// `to`: the system as configured. It is at one address (`"tcp": "log-1.example:9092"`) or at any of several (a list), and may name others itself, as the
/// members of a cluster do of each other: a component may be connected to those (`at`) that its composition allows (`"hosts": ["*.example:9092"]`).
/// `tls`: `true`, or `"own"`: its certificate is from an authority of the operator's own. `certificate`: which one it is shown.
pub fn line(system: &str, to: &Value, at: &str) -> Result<Line, String> {
    let address = |a: &&str| a.rsplit_once(':').is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok_and(|n| n > 0));
    let own: Vec<&str> = to["tcp"].as_str().into_iter().chain(to["tcp"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter(address).collect();
    if own.is_empty() {
        return Err(format!("[503] \"{system}\" has no address to connect to: the composition says one, in \"tcp\""));
    }
    let allowed = |pattern: &str| pattern == at || pattern.strip_prefix('*').is_some_and(|end| end.starts_with('.') && at.len() > end.len() && at.ends_with(end));
    if !at.is_empty() && !own.contains(&at) && !(address(&at) && to["hosts"].as_array().into_iter().flatten().filter_map(Value::as_str).any(allowed)) {
        return Err(format!("[403] \"{system}\" may not be connected to at {at}: the composition says where, in \"hosts\""));
    }
    let (through, said) = (tls(system, to)?, |what: &str| to[what].as_str().map(String::from));
    let encrypted = to["tls"] == "own" || to["tls"] == true;
    if through.is_some() && !encrypted {
        return Err(format!("[503] \"{system}\" is to be shown a certificate, and the connection is not encrypted: say \"tls\" as well"));
    }
    Ok(Line {
        addresses: if at.is_empty() { own.into_iter().map(String::from).collect() } else { vec![at.into()] },
        tls: encrypted, through, user: said("user"), mechanism: said("mechanism"),
    })
}

/// The configuration a component is given: of the systems outside, only their names.
pub fn given(config: &Value) -> Value {
    let mut given = config.clone();
    if let Some(outside) = given.get_mut("outside") {
        *outside = json!(outside.as_object().unwrap_or(&Map::new()).keys().collect::<Vec<_>>());
    }
    given
}

/// Has the origin an address for this system? If not, an enrolled machine has one.
pub fn at_origin(to: &Value) -> bool {
    !to["url"].is_null() || !to["tcp"].is_null()
}

/// A component's configuration as a node is told it. (Of the systems outside not a list, as `given` has: a node with an earlier
/// appd makes that out of this.) Of each system the name, and beside it:
/// - where devices ask it by themselves, and this may be one of them: where it is, and all that it is asked with, none of which is a key;
/// - `asks`, where this node was enrolled to ask it: its own address counts then. `origin` says that the origin has one too, so that both may
///   ask, and `idempotent` that this does no harm.
///
/// Never what the origin has a key for, nor what that key is called: what is said here is picked, and nothing is left out of a copy.
pub fn told(ep: &EpisodeView, holder: &Holder) -> Value {
    let mut config = ep.config.clone();
    let Some(outside) = config.get_mut("outside") else { return config };
    let said = |system: &String, to: &Value| {
        let mut said = Map::new();
        if ep.outside.get(system).and_then(Allow::conditions).is_some_and(|when| hold_in(when, &holder.held, &ep.scope)) {
            let at = if to["embed"]["url"].is_string() { &to["embed"]["url"] } else { &to["url"] };
            said.insert("url".into(), at.clone());
            said.extend(["auth", "encoding", "headers", "publicKey"].into_iter().filter(|what| !to[what].is_null()).map(|what| (what.to_string(), to[what].clone())));
        }
        if holder.asks(system) {
            said.insert("asks".into(), json!(true));
            said.extend([("origin", at_origin(to)), ("idempotent", to["idempotent"] == true)].into_iter().filter(|(_, is)| *is).map(|(what, _)| (what.to_string(), json!(true))));
        }
        (system.clone(), Value::Object(said))
    };
    *outside = Value::Object(outside.as_object().into_iter().flatten().map(|(system, to)| said(system, to)).collect());
    config
}

/// What whoever does without the outside is told: nobody was asked anything, and SDKs know it by its first word.
fn offline(why: String) -> String {
    format!("[503] offline: {why}")
}
/// And what somebody is told of a question that was asked, and to which nothing was heard: nobody knows whether it was done.
pub fn unknown(system: &str) -> String {
    format!("[504] unknown: \"{system}\" was asked and did not answer, so nobody knows whether it was done")
}

/// Where a node that decides by itself asks a system. `to`: what it was told of it. `own`: the address that was set on this machine, with
/// its key if it has one, which the origin knows nothing of.
pub fn asked_here<'a>(system: &str, to: &'a Value, own: Option<&'a Value>, way: Way) -> Result<&'a Value, String> {
    let asks = to["asks"] == true;
    let Some(at) = own.filter(|_| asks).or(Some(to)).filter(|at| at["url"].is_string()) else {
        return Err(offline(format!("only the origin asks \"{system}\" anything")));
    };
    if !way.looks() && !asks {
        return Err(offline(format!("only the origin, or a machine enrolled to, asks \"{system}\" to change something")));
    }
    // It may have been asked already, by the origin, whose answer was lost on the way here.
    if !way.looks() && to["origin"] == true && to["idempotent"] != true {
        return Err(offline(format!("only the origin asks \"{system}\" to change something: its composition does not say that it is \"idempotent\"")));
    }
    Ok(at)
}

/// What is asked, and of whom, in short: the same question again has the same.
pub fn print(system: &str, way: Way, path: &str, body: &Value) -> String {
    sign::sha256hex(sign::canonical(&json!(["appd-asked", system, way, path, body])).as_bytes())[..32].to_string()
}

/// What a component asked at a node, and what was answered: it goes to the origin with the request, whose run there is told the same.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct AskedOutside {
    /// The component that asked.
    pub by: String,
    pub system: String,
    /// See [`print`].
    pub print: String,
    /// It may have changed something there.
    #[serde(default)]
    pub changes: bool,
    /// Under which name it was asked. Empty: under none.
    #[serde(default)]
    pub name: String,
    /// `Nothing`: it was asked, and nobody knows what became of it.
    pub heard: Heard,
}
impl AskedOutside {
    /// What the component is told.
    pub fn told(&self) -> Result<Value, String> {
        match &self.heard {
            Heard::Answer { value } => Ok(value.clone()),
            Heard::Refusal { message } => Err(message.clone()),
            Heard::Nothing if self.changes => Err(unknown(&self.system)),
            Heard::Nothing => Err(format!("[504] \"{}\" does not answer", self.system)),
        }
    }
}

/// Whether what a component asks now was asked already, where its request ran before, and what it is told then. `at`: the how manyeth
/// of all that was asked there, which is not told a second time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum AskedBefore {
    Answer { at: usize, value: Json },
    Refusal { at: usize, message: String },
    /// Nobody knows whether it was done, and the system does it once: it is asked again, under the name it had there.
    Again { at: usize, name: String },
    /// It asked the same system to change something else. It comes to something else now than it came to there, and what was done there is done.
    Otherwise { message: String },
    No,
}
/// `all`: what was asked there, in that order. `used`: which of these were told again already. `idempotent`: as the composition says of the
/// system, for whoever could ask it again.
pub fn before(all: &[AskedOutside], used: &[usize], by: &str, system: &str, print: &str, changes: bool, idempotent: bool) -> AskedBefore {
    let mut left = all.iter().enumerate().filter(|(at, asked)| !used.contains(at) && asked.by == by && asked.system == system);
    if let Some((at, asked)) = left.clone().find(|(_, asked)| asked.print == print) {
        return match (&asked.heard, asked.told()) {
            (Heard::Nothing, _) if idempotent && !asked.name.is_empty() => AskedBefore::Again { at, name: asked.name.clone() },
            (_, Ok(value)) => AskedBefore::Answer { at, value },
            (_, Err(message)) => AskedBefore::Refusal { at, message },
        };
    }
    match left.find(|(_, asked)| changes && asked.changes) {
        Some(_) => AskedBefore::Otherwise { message: format!("[409] \"{system}\" was asked something else where this was done first, and that may have been done: a person has to look") },
        None => AskedBefore::No,
    }
}
/// Of what was asked elsewhere, what may have changed something and was not asked again here: it was done for nothing that is known here.
/// None: all is as it was there.
pub fn left_over(all: &[AskedOutside], used: &[usize]) -> Option<String> {
    did(all, used).map(|did| format!("it came to something else than where it was done first, and there {did}"))
}
/// Why a person has to look at what a request did outside that came to nothing where it ran, if one has to: something there may have been done, and nobody
/// knows; or was, and could not be undone (`stays`); or this last run of the request never came to it.
pub fn unsettled(all: &[AskedOutside], used: &[usize], stays: bool) -> Option<String> {
    let unknown = all.iter().any(|asked| asked.changes && asked.heard == Heard::Nothing);
    did(all, if unknown || stays { &[] } else { used }).map(|did| format!("it came to nothing, and before that {did}"))
}
/// What was asked that may have changed something, and what was said, but for these.
fn did(all: &[AskedOutside], but: &[usize]) -> Option<String> {
    let left: Vec<String> = all.iter().enumerate().filter(|(at, asked)| asked.changes && !but.contains(at) && !refused(&asked.heard)).map(|(_, asked)| match &asked.heard {
        Heard::Answer { value } => format!("\"{}\" was asked, and answered {}", asked.system, short(value)),
        _ => format!("\"{}\" was asked, and nobody knows whether it did it", asked.system),
    }).collect();
    (!left.is_empty()).then(|| left.join("; "))
}
fn refused(heard: &Heard) -> bool {
    matches!(heard, Heard::Refusal { .. })
}
/// (For somebody to read, who may have to find it there.)
fn short(value: &Value) -> String {
    let said = value.to_string();
    if said.chars().count() > 600 { said.chars().take(600).chain("...".chars()).collect() } else { said }
}

/// A question that the origin passes on to a machine enrolled to ask that system: the origin has no address for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Passed {
    /// The same question has the same name, however often it comes. What only looks has another each time.
    pub name: String,
    pub scope: String,
    /// The component that asks. (The machine need not have it.)
    pub by: String,
    pub system: String,
    pub way: Way,
    pub path: String,
    pub body: Json,
    #[serde(default)]
    pub idempotent: bool,
}

/// The nth question of a component that the origin passes on. `else_as`: under which name one is asked that only looks, for that has none.
#[allow(clippy::too_many_arguments)]
pub fn passed(run: Option<&str>, by: &str, n: usize, scope: &str, way: Way, system: &str, to: &Value, path: &str, body: &Value, else_as: &str) -> Passed {
    let name = run.filter(|_| way.named()).map_or(else_as.to_string(), |run| name(run, by, n));
    Passed { name, scope: scope.into(), by: by.into(), system: system.into(), way, path: path.into(), body: body.clone(), idempotent: to["idempotent"] == true }
}

/// Which machines the origin may ask instead, by their keys, the best first: enrolled for the scope, and to ask this system. `through`: the one that the
/// request came by, which is in the same place as whoever made it. `had`: the one that was asked this before. It may have done it, so
/// nobody else is asked, unless that does no harm.
pub fn whom(nodes: &[Enrolled], scope: &str, system: &str, through: Option<&str>, had: Option<&str>, idempotent: bool) -> Vec<String> {
    let mut all: Vec<&Enrolled> = nodes.iter().filter(|node| node.scopes.iter().any(|one| one == scope) && node.asks.iter().any(|one| one == system)).collect();
    if let Some(had) = had.filter(|_| !idempotent) {
        // (Also where it was enrolled for something else since: what it did, it did.)
        return vec![had.to_string()];
    }
    all.sort_by_key(|node| (Some(node.key.as_str()) != had, Some(node.key.as_str()) != through, node.name.clone()));
    all.into_iter().map(|node| node.key.clone()).collect()
}

/// How many systems one machine asks by itself, at most.
const MANY: usize = 50;
/// May a system be called this? A composition may call one nearly anything. (Between several of them an operator writes commas.)
fn callable(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100 && name.trim() == name && !name.chars().any(|c| c.is_control() || c == ',')
}

/// Which systems a machine is to ask by itself, as an operator says it when they enrol it: each once, in the order of their names.
pub fn asks(said: &Value) -> Result<Vec<String>, String> {
    let names: Option<std::collections::BTreeSet<&str>> = if said.is_null() { Some(Default::default()) } else { said.as_array().and_then(|all| all.iter().map(Value::as_str).collect()) };
    let names = names.ok_or("the systems that it asks by itself are a list of the names that compositions have for them")?;
    if let Some(odd) = names.iter().find(|name| !callable(name)) {
        return Err(format!("{} is no name of a system: a composition says them, in \"outside\"", json!(odd)));
    }
    if names.len() > MANY {
        return Err(format!("it is to ask {} systems by itself, and {MANY} is the most", names.len()));
    }
    Ok(names.into_iter().map(String::from).collect())
}

/// What an operator set on a machine of theirs: where the systems are that it asks by itself, and with which key, by the names that compositions have for
/// them. It is a file there, which is read when the machine starts and whenever it changes ([`Set`]), and whoever wrote it hears what is wrong with it. Nothing
/// said of that has a key in it. (`null`: no such file.)
pub fn own(file: &Value) -> Result<BTreeMap<String, Value>, String> {
    let nothing = Map::new();
    let all = match file { Value::Null => &nothing, Value::Object(all) => all, _ => return Err("the systems outside are said by their names: { \"printer\": { \"url\": \"http://10.0.0.7:9100\" } }".into()) };
    if all.len() > MANY {
        return Err(format!("{} systems outside are said, and {MANY} is the most", all.len()));
    }
    for (system, to) in all {
        if !callable(system) {
            return Err(format!("{} is no name of a system: a composition says them, in \"outside\"", json!(system)));
        }
        if let Some(why) = unasked(system, to) { return Err(why); }
    }
    Ok(all.iter().map(|(system, to)| (system.clone(), to.clone())).collect())
}

/// What that file said when it was read.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OwnFile {
    /// The same for two that say the same, and it tells nobody what they say. "": it names no system, or there is no file.
    pub print: String,
    pub systems: BTreeMap<String, Value>,
}
/// (There may be a key in what it says.)
impl std::fmt::Debug for OwnFile {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "{:?} of {:?}", self.print, self.systems.keys())
    }
}

/// What a machine goes by of that file (ADR 159). A new one counts once it is on every server of a place, for they are one node, which is in one of them at a
/// time: had one another address than the others, it would depend on that which printer prints. Whoever looks after the servers says so to the node in this form.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Set {
    /// What it goes by. `None`: the others here go by one that this machine does not have.
    pub now: Option<OwnFile>,
    /// What it has as well, and the others know that. They may go by it already, and this machine has not heard so yet.
    #[serde(default)]
    pub next: Vec<OwnFile>,
    /// Which servers are waited for, or what is wrong with the file.
    pub problem: Option<String>,
}
impl Set {
    /// What the node goes by here, which last went by the one with this print, on this server or on another: never by the one before that.
    pub fn by(&self, last: Option<&str>) -> Option<&OwnFile> {
        self.next.iter().find(|file| last == Some(&file.print)).or(self.now.as_ref())
    }
}

/// Why a machine could not ask a system that is said so.
fn unasked(system: &str, to: &Value) -> Option<String> {
    for what in SEVERAL {
        let Some(all) = to[what].as_array() else { continue };
        if all.is_empty() || all.len() > EACH || all.iter().any(Value::is_array) { return Some(format!("\"{system}\" has a list of \"{what}\" that is none: it has from one to {EACH} in it, which are tried in this order")); }
        return all.iter().find_map(|one| { let mut to = to.clone(); to[what] = one.clone(); unasked(system, &to) });
    }
    const KNOWN: [&str; 7] = ["url", "key", "certificate", "tls", "auth", "headers", "encoding"];
    let no = |why: &str| Some(format!("\"{system}\" {why}"));
    let Some(said) = to.as_object() else { return no("is said as an object: { \"url\": \"...\", \"key\": \"...\" }") };
    if let Some(odd) = said.keys().find(|what| !KNOWN.contains(&what.as_str())) {
        return no(&format!("has {}, which means nothing here: a system has a \"url\", and may have a \"key\", a \"certificate\", \"tls\", \"auth\", \"headers\" and an \"encoding\"", json!(odd)));
    }
    if to["url"].as_str().is_none_or(|url| !(url.starts_with("http://") || url.starts_with("https://")) || url.contains(['?', '#', '@']) || !url.bytes().all(|b| b.is_ascii_graphic())) {
        return no("has no address to be asked at: \"url\" begins with http:// or https://, and has no query, no name of a user and no password in it");
    }
    // (What no header takes would come back with it, from whatever sends the question.)
    let sent = |text: &Value| text.as_str().is_some_and(|text| !text.is_empty() && text.bytes().all(|b| b == b' ' || b.is_ascii_graphic()));
    let (keyed, auth) = (said.contains_key("key"), &to["auth"]);
    if keyed && !sent(&to["key"]) {
        return no("has a \"key\" that is no text, or has something in it that cannot be sent, such as the end of a line");
    }
    match auth.as_str() {
        None if !said.contains_key("auth") => {}
        Some("signed") => return no("cannot be asked with a signature: only the origin signs what it asks"),
        Some(_) if keyed => {}
        Some(_) => return no("says in \"auth\" how its key is sent, and has no \"key\""),
        None => return no("says in \"auth\" how its key is sent: \"bearer\", or the name of a header"),
    }
    if said.contains_key("certificate") && !to["certificate"].as_str().is_some_and(|text| text.contains("-----BEGIN CERTIFICATE-----") && text.contains("PRIVATE KEY-----")) {
        return no("has a \"certificate\" that is none, or that has no key with it: it is one text with both, each from its line -----BEGIN to its line -----END (PEM)");
    }
    if said.contains_key("headers") && !to["headers"].as_object().is_some_and(|all| all.values().all(sent)) {
        return no("has \"headers\" that are not each a name and a text that can be sent");
    }
    if said.contains_key("encoding") && !matches!(to["encoding"].as_str(), Some("form" | "json")) {
        return no("has an \"encoding\" that is neither \"form\" nor \"json\"");
    }
    // The rest is as wherever a system is asked.
    question(None, "", 0, Way::Get, system, to, "/", &Value::Null).err().map(|why| why.trim_start_matches("[503] ").to_string())
}

/// Is a key written out in what a composition says of the systems outside? Then why it is refused, which has the key nowhere in it. A composition is
/// a file that people send each other, and what it says can be read again: so it names a secret, and `appd secret` keeps what that is.
pub fn typed(config: &Value) -> Option<String> {
    let instead = |what: String, say: String| {
        let value = if say == "certificate" { "--file <file>" } else { "<value>" };
        Some(format!("{what} is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> {value}`, and say {say}: {{ $secret: <name> }}"))
    };
    config["outside"].as_object()?.iter().find_map(|(system, to)| {
        let written = |said: &Value| said.is_string() || said.as_array().is_some_and(|all| all.iter().any(Value::is_string));
        if let Some(what) = ["key", "password", "certificate"].into_iter().find(|what| written(&to[what])) {
            return instead(format!("the {what} of \"{system}\""), what.into());
        }
        let tells = |header: &str| ["key", "token", "secret", "auth", "password"].iter().any(|word| header.to_ascii_lowercase().contains(word));
        let header = to["headers"].as_object()?.iter().find(|(header, value)| value.is_string() && tells(header))?.0;
        instead(format!("the header \"{header}\" of \"{system}\", which looks like a key,"), header.clone())
    })
}

/// Why a composition is refused for what it says of keys and passwords.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Miswritten {
    pub code: String,
    pub message: String,
}
/// Is it? Asked when a composition is applied, so that whoever writes one hears of it. `manifest` is the component's, and `embed` what the composition says of
/// embedding it: a component that devices are given takes its configuration there, so nothing that looks like a key may be in that.
pub fn miswritten(config: &Value, manifest: &Value, embed: &Value) -> Option<Miswritten> {
    let no = |code: &str, message: String| Some(Miswritten { code: code.into(), message });
    if let Some(why) = typed(config) { return no("TYPED_KEY", why); }
    if let Some(why) = passwords::unsaid(config) { return no("BAD_OUTSIDE", why); }
    for (system, to) in config["outside"].as_object().into_iter().flatten() {
        if let Some((code, why)) = odd(to) { return no(code, format!("\"{system}\" in \"outside\": {why}")); }
    }
    let embedded = !matches!(manifest["embed"], Value::Null | Value::Bool(false)) && *embed != Value::Bool(false);
    // (One that names a secret is at the origin whatever it says.)
    let at = typed_key(config).filter(|_| embedded && !names_a_secret(config))?;
    no("TYPED_KEY", format!("devices are given this component and its configuration, and \"{at}\" in it looks like a key. If it is one, keep it with `appd secret <name> <value>` and say {{ $secret: <name> }}: the component then stays at the origin. If anybody may see it, let its name say so, as \"publicKey\" does"))
}

/// What is wrong with what is said of one system.
fn odd(to: &Value) -> Option<(&'static str, String)> {
    let (keyed, public) = (["key", "password", "certificate"].into_iter().any(|what| !to[what].is_null()), &to["publicKey"]);
    if !public.is_null() {
        let Some(said) = public.as_str() else { return Some(("BAD_OUTSIDE", "\"publicKey\" is a key that anybody may see, written out: it is text, and no secret".into())) };
        if begins_like_a_key(said) {
            return Some(("TYPED_KEY", "what is written as its \"publicKey\" begins as a secret key does: keep it with `appd secret <name> <value>`, and say key: { $secret: <name> }".into()));
        }
        if !to["key"].is_null() || !to["password"].is_null() {
            return Some(("BAD_OUTSIDE", "it is asked with a \"key\" or with a \"publicKey\", not with both".into()));
        }
    }
    if to["embed"] != Value::Null && to["embed"] != Value::Bool(false) {
        if let Err(why) = off_origin(to) {
            return Some((if keyed || names_a_secret(to) { "SECRET_OFF_ORIGIN" } else { "BAD_OUTSIDE" }, format!("devices are to ask it (\"embed\"), and {why}")));
        }
    }
    if !matches!(to["idempotent"], Value::Null | Value::Bool(_)) {
        return Some(("BAD_OUTSIDE", "\"idempotent\" is true where it does a question once that is asked twice under one name (Idempotency-Key)".into()));
    }
    if let Some(why) = SEVERAL.into_iter().find_map(|what| listed(what, to)) { return Some(("BAD_OUTSIDE", why)); }
    if let Some(why) = untold(to) { return Some(("BAD_OUTSIDE", why.into())); }
    // An enrolled machine has the address of one that the composition has none for, and the key as well.
    if to.is_object() && !at_origin(to) && keyed {
        return Some(("BAD_OUTSIDE", "it has a key, and no address: say \"url\". Where a server of your own is to ask it, that one is given both, and the composition says neither".into()));
    }
    None
}

/// What is wrong with a list of keys, or of certificates.
fn listed(what: &str, to: &Value) -> Option<String> {
    let all = to[what].as_array()?;
    if !to["tcp"].is_null() {
        return Some(format!("\"{what}\" is a list, and only a system that speaks HTTP is asked again with the next one: say one"));
    }
    (all.is_empty() || all.len() > EACH || !all.iter().all(|one| one["$secret"].is_string()))
        .then(|| format!("\"{what}\" names a secret, or a list of up to {EACH}, which are tried in this order: [{{ $secret: <name> }}, {{ $secret: <another> }}]"))
}

/// What is wrong with what is said of how a connection to a system is encrypted, whatever its secrets are.
fn untold(to: &Value) -> Option<&'static str> {
    let (certificate, encrypted) = (&to["certificate"], to["tls"] == true || to["tls"] == "own");
    if !certificate.is_null() && !certificate.is_array() && !certificate["$secret"].is_string() {
        return Some("\"certificate\" names the secret that has the certificate and its key: { $secret: <name> }");
    }
    if !encrypted && !matches!(to["tls"], Value::Null | Value::Bool(false)) {
        return Some("\"tls\" is true, or \"own\" where its certificate is from an authority of your own");
    }
    if !to["tcp"].is_null() {
        return (!certificate.is_null() && !encrypted).then_some("it is to be shown a certificate, and the connection is not encrypted: say \"tls\" as well");
    }
    // (Where the address is a secret, it is looked at when somebody asks.)
    let plain = to["url"].as_str().is_some_and(|url| url.starts_with("http://"));
    (plain && (!certificate.is_null() || to["tls"] == "own")).then_some("it is to be shown a certificate, or to show one of an authority of your own, and its address does not begin with https://")
}

/// What a system's answer means. One that is busy, or says that this same question is being
/// answered right now, has not answered yet. No body: it was more than a host takes in (carries.rs), and
/// would be the next time.
///
/// A component that says how to ask makes of a refusal what it likes. A 409 is one, since there it may be what the system says of
/// a name that is taken; and to a GET everything is, since nobody asks that again later. What is no JSON it is given as text.
pub fn heard(way: Way, status: u16, body: Option<&str>) -> Heard {
    let Some(body) = body else { return Heard::Refusal { message: format!("[502] it answered with more than {CARRIES_SAID}") } };
    let said = serde_json::from_str::<Value>(body).unwrap_or(if way.whole() && !body.is_empty() { json!(body) } else { Value::Null });
    match status {
        200..=299 => Heard::Answer { value: json!({ "status": status, "body": said }) },
        _ if way.whole() && (way.looks() || !matches!(status, 408 | 425 | 429 | 500..)) => Heard::Answer { value: json!({ "status": status, "body": said }) },
        408 | 409 | 425 | 429 | 500.. => Heard::Nothing,
        _ => {
            let why = [&said["error"]["message"], &said["message"], &said["error"]].into_iter().find_map(Value::as_str).unwrap_or("it was refused, without a reason");
            Heard::Refusal { message: format!("[{status}] {}", plain(why)) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As `outside` asks.
    fn asked(run: &str, by: &str, n: usize, system: &str, to: &Value, path: &str, body: &Value) -> Result<Question, String> {
        question(Some(run), by, n, Way::Changes, system, to, path, body)
    }

    #[test]
    fn a_node_goes_by_the_file_that_counts_and_never_by_one_from_before_the_last() {
        let file = |print: &str| OwnFile { print: print.into(), systems: BTreeMap::new() };
        let by = |now: Option<&str>, next: &[&str], last: Option<&str>| Set { now: now.map(file), next: next.iter().map(|one| file(one)).collect(), problem: None }.by(last).map(|it| it.print.clone());
        // The new one is there, and does not count yet.
        assert_eq!((by(Some("old"), &["new"], None), by(Some("old"), &["new"], Some("old"))), (Some("old".into()), Some("old".into())));
        // The node comes from a server that has heard that it does.
        assert_eq!((by(Some("old"), &["new"], Some("new")), by(None, &["newest", "new"], Some("new"))), (Some("new".into()), Some("new".into())));
        assert_eq!((by(Some("new"), &[], Some("old")), by(None, &["new"], Some("old")), by(None, &[], None)), (Some("new".into()), None, None));
        // In a log there is what they are called, and no more.
        let said = format!("{:?}", OwnFile { print: "new".into(), systems: serde_json::from_value(json!({ "payments": { "url": "https://of.example", "key": "made-up-1" } })).unwrap() });
        assert_eq!(said, r#""new" of ["payments"]"#);
    }

    #[test]
    fn a_component_says_how_a_system_is_asked() {
        let way = |request: Value| Way::of(&request);
        assert_eq!((way(json!({})), way(json!({ "looks": true })), way(json!({ "method": "PUT", "body": {} }))), (Ok(Way::Changes), Ok(Way::Looks), Ok(Way::Put)));
        assert_eq!((way(json!({ "method": "POST", "looks": true, "body": {} })), way(json!({ "method": "PUT", "looks": true })), way(json!({ "method": "GET", "looks": true }))), (Ok(Way::PostLooks), Ok(Way::PutLooks), Ok(Way::Get)));
        for no in [json!({ "method": "PATCH" }), json!({ "method": "get" }), json!({ "method": 7 }), json!({ "method": "GET", "body": {} }), json!({ "method": "DELETE", "looks": true })] {
            assert!(way(no.clone()).is_err(), "{no}");
        }
        assert!(Way::Get.looks() && Way::PutLooks.looks() && !Way::Post.looks() && !Way::Delete.looks());
        assert!(Way::Changes.same() && ![Way::Looks, Way::Get, Way::Post, Way::Put, Way::Delete, Way::PostLooks, Way::PutLooks].into_iter().any(Way::same));
        assert!(Way::Post.named() && Way::Looks.named() && !Way::Get.named() && !Way::PostLooks.named());
        let to = json!({ "url": "http://registry.internal:8081" });
        let ask = |run: Option<&str>, way: Way, body: Value| { let q = question(run, "main/schemas", 0, way, "registry", &to, "/config/orders", &body).unwrap(); (q.name, q.method, q.body, q.content_type) };
        assert_eq!(ask(None, Way::Get, Value::Null), (String::new(), "GET".into(), None, None));
        assert_eq!(ask(None, Way::PutLooks, json!({ "tasks": 1 })), (String::new(), "PUT".into(), Some(r#"{"tasks":1}"#.into()), Some("application/json".into())));
        let named = name("once:a#0.1", "main/schemas", 0);
        assert_eq!(ask(Some("once:a#0.1"), Way::Put, json!({ "compatibility": "FULL" })), (named.clone(), "PUT".into(), Some(r#"{"compatibility":"FULL"}"#.into()), Some("application/json".into())));
        assert_eq!(ask(Some("once:a#0.1"), Way::Delete, Value::Null), (named.clone(), "DELETE".into(), None, None));
        // As it was before there was another way.
        assert_eq!(ask(Some("once:a#0.1"), Way::Changes, Value::Null), (named, "POST".into(), Some("{}".into()), Some("application/json".into())));
    }

    #[test]
    fn whoever_says_how_to_ask_hears_what_was_answered() {
        let answered = |way: Way, status: u16, body: &str| match heard(way, status, Some(body)) { Heard::Answer { value } => Some((value["status"].clone(), value["body"].clone())), Heard::Nothing => None, no => panic!("{no:?}") };
        for way in [Way::Get, Way::Post, Way::Put, Way::Delete] {
            for status in [200, 302, 404, 409, 422] {
                assert_eq!(answered(way, status, r#"{"error_code":40401}"#), Some((json!(status), json!({ "error_code": 40401 }))), "{way:?} {status}");
            }
            // It has not answered yet, and is asked again under the same name. A GET is not, so whoever asked hears that.
            for status in [408, 425, 429, 500, 503] {
                assert_eq!(answered(way, status, "busy"), (way == Way::Get).then(|| (json!(status), json!("busy"))), "{way:?} {status}");
            }
            assert_eq!(answered(way, 204, ""), Some((json!(204), Value::Null)));
            assert!(matches!(heard(way, 200, None), Heard::Refusal { .. }));
        }
    }

    #[test]
    fn a_body_is_sent_as_a_form_to_a_system_that_takes_forms() {
        let body = json!({ "amount": 1305, "confirm": true, "metadata": { "reference": "HW 1&2" }, "items": [{ "sku": "mug" }], "none": null });
        assert_eq!(form(&body), "amount=1305&confirm=true&items%5B0%5D%5Bsku%5D=mug&metadata%5Breference%5D=HW%201%262");
        let q = asked("r", "b", 0, "provider", &json!({ "url": "http://provider.localhost/v1", "encoding": "form" }), "/payment_intents", &body).unwrap();
        assert_eq!((q.content_type.as_deref().unwrap(), q.url.as_str()), ("application/x-www-form-urlencoded", "http://provider.localhost/v1/payment_intents"));
        assert_eq!(asked("r", "b", 0, "provider", &json!({ "url": "http://provider.localhost/v1" }), "/x", &body).unwrap().content_type.unwrap(), "application/json");
    }

    #[test]
    fn every_run_of_an_attempt_asks_under_the_same_names() {
        assert_eq!(name("once:a#0.11", "shop/payments", 0), name("once:a#0.22", "shop/payments", 0));
        // Another question, another component, another attempt, another request.
        let first = name("once:a#0.11", "shop/payments", 0);
        for other in [name("once:a#0.11", "shop/payments", 1), name("once:a#0.11", "shop/shipping", 0), name("once:a#1.11", "shop/payments", 0), name("once:b#0.11", "shop/payments", 0)] {
            assert_ne!(first, other);
        }
    }

    #[test]
    fn what_two_runs_promised_alike_is_undone_once_and_the_same_twice_in_one_run_twice() {
        let back = |sku: &str| Promise { by: "main/loans".into(), entrypoint: "Shelf".into(), method: "adjust".into(), args: json!([sku, 1]) };
        let one = undone_as("once:a#0.11", &[back("emma"), back("persuasion"), back("emma")]);
        assert_eq!(one.iter().collect::<std::collections::BTreeSet<_>>().len(), 3);
        // Another run promised them in another order, and one that the first did not.
        let other = undone_as("once:a#0.22", &[back("persuasion"), back("emma"), back("ulysses")]);
        assert_eq!((&other[0], &other[1]), (&one[1], &one[0]));
        assert!(!one.contains(&other[2]));
        assert!(one[0].starts_with("once:a~0~") && one[0].ends_with(".0") && one[2].ends_with(".1"));
        assert_ne!(undone_as("once:a#1.11", &[back("emma")])[0], one[0]);
        assert!(undone_as("every:main/_every/a#b:7#0.11", &[back("emma")])[0].starts_with("every:main/_every/a#b:7~0~"));
    }

    #[test]
    fn a_component_is_told_no_more_than_the_names_of_what_it_may_ask() {
        let config = json!({ "theme": "dark", "outside": { "provider": { "url": "https://pay.example/v1/", "key": { "$secret": "pay/key" } } } });
        assert_eq!(given(&config), json!({ "theme": "dark", "outside": ["provider"] }));
        assert_eq!(given(&json!({ "theme": "dark" })), json!({ "theme": "dark" }));
        assert_eq!(given(&Value::Null), Value::Null);
        assert_eq!(place(&config, "provider", "/charges").unwrap(), config["outside"]["provider"]);
        assert!(place(&config, "other", "/charges").unwrap_err().starts_with("[503]"));
        for elsewhere in ["charges", "//evil.example/", "/../admin", "/a/../../b", "/x#y", "/%2e%2e/admin", "/a%2F../b", "/..%2fadmin", "/a%2F%2Fb", "/%2Fevil.example", "/a%2f.", "/a%5cb", "/a%252fb", "/a%00", "/a%2", "/a%zz", "/a%é", "/a?b=%2", "/a b", "\\evil", "@evil.example"] {
            assert!(place(&config, "provider", elsewhere).is_err(), "{elsewhere}");
        }
        for there in ["/books/War%20and%20Peace", "/books/%C3%A9", "/books/shop%2Fv1%2Fmoney.proto", "/books?title=100%25%20%2F%20a.b&page=2"] {
            assert!(place(&config, "provider", there).is_ok(), "{there}");
        }
    }

    #[test]
    fn a_node_is_told_the_names_and_nothing_beside_them_of_what_only_the_origin_asks() {
        let ep = |config: &Value| serde_json::from_value::<EpisodeView>(json!({ "key": "main/a#1", "entry": "main/a", "scope": "main", "name": "a", "family": "main/a", "arm": "main/a", "seq": 1, "state": "active", "artifact": { "name": "a", "version": "1.0.0", "digest": "d" }, "config": config, "view": {}, "provides": {}, "entities": {} })).unwrap();
        let named = |config: &Value| told(&ep(config), &Holder { scopes: Some(vec!["main".into()]), ..Holder::default() });
        let config = json!({ "theme": "dark", "outside": { "provider": { "url": "https://pay.example/v1/", "key": "sk_1", "headers": { "x-api-key": "k_2" } }, "log": { "tcp": "log:1", "user": "me", "password": "p_3", "says": ["p_4"] } } });
        assert_eq!(named(&config), json!({ "theme": "dark", "outside": { "provider": {}, "log": {} } }));
        // What a component is told there is what it is told here, also by an earlier appd.
        assert_eq!(given(&named(&config)), given(&config));
        assert_eq!([named(&json!({ "theme": "dark" })), named(&Value::Null), named(&json!({ "outside": "sk_1" }))], [json!({ "theme": "dark" }), Value::Null, json!({ "outside": {} })]);
    }

    #[test]
    fn whoever_decides_by_itself_asks_only_what_it_may_and_knows_the_address_of() {
        let own = json!({ "url": "http://10.0.0.7:9100", "key": "k" });
        let at = |to: Value, own: Option<&Value>, way: Way| asked_here("printer", &to, own, way).map(|at| at["url"].clone());
        let offline = |said: Result<Value, String>| assert!(said.unwrap_err().starts_with("[503] offline: "));
        // Only the origin's: the address that is set here counts for what the operator enrolled it to ask.
        offline(at(json!({}), None, Way::Get));
        offline(at(json!({}), Some(&own), Way::Get));
        offline(at(json!({ "asks": true }), None, Way::Changes));
        // A device looks where the composition says, and changes nothing there unless it was enrolled to.
        let weather = json!({ "url": "https://weather.example" });
        assert_eq!(at(weather.clone(), None, Way::Get), Ok(weather["url"].clone()));
        offline(at(weather, None, Way::Changes));
        let near = |more: Value| { let mut to = json!({ "url": "http://near.local", "asks": true }); to.as_object_mut().unwrap().extend(more.as_object().unwrap().clone()); to };
        assert_eq!(at(near(json!({})), None, Way::Changes), Ok(json!("http://near.local")));
        assert_eq!(at(near(json!({})), Some(&own), Way::Changes), Ok(own["url"].clone()));
        // Where the origin may have asked it already, asking twice has to do no harm.
        offline(at(near(json!({ "origin": true })), None, Way::Post));
        assert!(at(near(json!({ "origin": true })), None, Way::Get).is_ok() && at(near(json!({ "origin": true, "idempotent": true })), None, Way::Post).is_ok());
    }

    fn asked_there(by: &str, system: &str, print: &str, changes: bool, heard: Heard) -> AskedOutside {
        AskedOutside { by: by.into(), system: system.into(), print: print.into(), changes, name: "n".into(), heard }
    }

    #[test]
    fn what_was_asked_where_a_request_ran_first_is_not_asked_again() {
        let done = || Heard::Answer { value: json!({ "status": 200, "body": { "job": 7 } }) };
        let all = [asked_there("a", "printer", "slip", true, done()), asked_there("a", "printer", "slip", true, Heard::Nothing), asked_there("a", "pay", "9.00", true, done()), asked_there("a", "pay", "is it on", false, done())];
        let ask = |used: &[usize], by: &str, system: &str, print: &str, changes: bool| before(&all, used, by, system, print, changes, false);
        // The same twice is the first and then the second.
        assert_eq!(ask(&[], "a", "printer", "slip", true), AskedBefore::Answer { at: 0, value: json!({ "status": 200, "body": { "job": 7 } }) });
        assert!(matches!(ask(&[0], "a", "printer", "slip", true), AskedBefore::Refusal { at: 1, message } if message.starts_with("[504] unknown: ")));
        assert_eq!(ask(&[0, 1], "a", "printer", "slip", true), AskedBefore::No);
        // Nobody knows whether it printed: one that prints once is asked again, under the same name.
        assert_eq!(before(&all, &[0], "a", "printer", "slip", true, true), AskedBefore::Again { at: 1, name: "n".into() });
        assert_eq!([ask(&[], "b", "printer", "slip", true), ask(&[], "a", "books", "slip", true)], [AskedBefore::No, AskedBefore::No]);
        // Another sum was asked for there, and may have been paid.
        assert!(matches!(ask(&[], "a", "pay", "12.00", true), AskedBefore::Otherwise { message } if message.starts_with("[409]")));
        assert_eq!([ask(&[2], "a", "pay", "12.00", true), ask(&[], "a", "pay", "who are you", false)], [AskedBefore::No, AskedBefore::No]);
        // What nobody asked for here is told to a person, with what was answered. What only looked is no loss, nor what was refused.
        assert_eq!(left_over(&all, &[0, 1, 2]), None);
        let left = left_over(&all, &[0]).unwrap();
        assert!(left.contains("\"printer\" was asked, and nobody knows whether it did it") && left.contains("\"pay\" was asked, and answered") && left.contains("\"job\":7"), "{left}");
        assert_eq!(left_over(&[asked_there("a", "pay", "9.00", true, Heard::Refusal { message: "[402] no".into() })], &[]), None);
        // It came to nothing here. What was told to that run it has dealt with, but for what nobody knows of, or what stays though it was to be undone.
        let known = &all[2..3];
        assert_eq!(unsettled(known, &[0], false), None);
        assert!(unsettled(known, &[], false).is_some_and(|why| why.contains("\"pay\" was asked, and answered")), "this run never came to it");
        assert!(unsettled(known, &[0], true).is_some());
        assert!(unsettled(&all, &[0, 1, 2], false).is_some_and(|why| why.contains("nobody knows whether it did it") && why.contains("\"pay\" was asked, and answered")));
        assert_eq!(unsettled(&[asked_there("a", "pay", "9.00", true, Heard::Refusal { message: "[402] no".into() }), asked_there("a", "pay", "is it on", false, Heard::Nothing)], &[], true), None);
        // The same question, whatever order its parts are written in.
        assert_eq!(print("pay", Way::Post, "/charges", &json!({ "a": 1, "b": 2 })), print("pay", Way::Post, "/charges", &serde_json::from_str("{\"b\":2,\"a\":1}").unwrap()));
        assert_ne!(print("pay", Way::Post, "/charges", &json!({ "a": 1 })), print("pay", Way::Put, "/charges", &json!({ "a": 1 })));
    }

    #[test]
    fn the_origin_passes_a_question_on_to_whoever_was_enrolled_for_it_and_to_the_same_one_again() {
        let node = |key: &str, scope: &str, asks: &[&str]| Enrolled { name: key.into(), key: key.into(), scopes: vec![scope.into()], alone: None, asks: asks.iter().map(|one| one.to_string()).collect(), left: Default::default() };
        let nodes = [node("b", "main", &["printer"]), node("a", "main", &["printer", "pay"]), node("c", "main", &[]), node("d", "annex", &["printer"])];
        let whom = |through: Option<&str>, had: Option<&str>, idempotent: bool| whom(&nodes, "main", "printer", through, had, idempotent);
        assert_eq!(whom(None, None, false), ["a", "b"]);
        // What changes something has the name it would have here, and what looks has none to go by.
        let pass = |way: Way| passed(Some("once:a#0.1"), "main/slips", 0, "main", way, "printer", &json!({ "idempotent": true }), "/jobs", &Value::Null, "look-1");
        assert_eq!((pass(Way::Post).name, pass(Way::Get).name, pass(Way::Get).idempotent), (name("once:a#0.1", "main/slips", 0), "look-1".to_string(), true));
        // In the building of whoever asks there is one.
        assert_eq!(whom(Some("b"), None, false), ["b", "a"]);
        assert_eq!(whom(Some("c"), None, false), ["a", "b"]);
        // It may have printed it, and nobody else is to print it again.
        assert_eq!(whom(Some("a"), Some("b"), false), ["b"]);
        assert_eq!(whom(Some("a"), Some("b"), true), ["b", "a"]);
    }

    #[test]
    fn a_composition_that_would_give_a_device_a_key_is_refused() {
        let said = |to: Value| miswritten(&json!({ "outside": { "of": to } }), &json!({ "embed": true }), &Value::Null).map(|no| (no.code, no.message));
        let (url, secret) = ("https://of.example", json!({ "$secret": "of/key" }));
        for fine in [json!({}), json!({ "idempotent": true }), json!({ "url": url, "embed": true }), json!({ "url": url, "embed": { "when": ["house-device"] }, "publicKey": "pk_live_made_up_1" }), json!({ "url": url, "key": secret, "idempotent": true, "embed": false }), json!({ "embed": { "url": "http://printer.local" } }), json!({ "tcp": "log:1", "password": secret })] {
            assert_eq!(said(fine.clone()), None, "{fine}");
        }
        for (to, code) in [
            (json!({ "url": url, "embed": true, "key": secret }), "SECRET_OFF_ORIGIN"), (json!({ "url": url, "embed": { "when": ["a"] }, "headers": { "x-of": secret } }), "SECRET_OFF_ORIGIN"), (json!({ "url": url, "embed": true, "key": "made-up" }), "TYPED_KEY"),
            (json!({ "url": url, "publicKey": format!("sk_{}_made_up_1", "live") }), "TYPED_KEY"), (json!({ "url": url, "publicKey": secret }), "BAD_OUTSIDE"), (json!({ "url": url, "publicKey": "pk", "key": secret }), "BAD_OUTSIDE"),
            (json!({ "url": url, "embed": "any" }), "BAD_OUTSIDE"), (json!({ "embed": true }), "BAD_OUTSIDE"), (json!({ "url": url, "embed": true, "auth": "signed" }), "BAD_OUTSIDE"), (json!({ "tcp": "log:1", "embed": true }), "BAD_OUTSIDE"),
            (json!({ "url": url, "idempotent": "yes" }), "BAD_OUTSIDE"), (json!({ "key": secret }), "BAD_OUTSIDE"),
        ] {
            let (had, message) = said(to.clone()).unwrap_or_default();
            assert!(had == code && message.starts_with("\"of\" in") || had == "TYPED_KEY" && code == had, "{to}: {had} {message}");
            assert!(!message.contains("made_up") && !message.contains("made-up"), "{message}");
        }
        // A key that anybody may see is sent as one is, in the clear as well.
        let sent = asked("a#0.1", "b", 0, "of", &json!({ "url": "http://of.example", "publicKey": "pk_1", "auth": "x-key" }), "/", &json!({})).unwrap();
        assert_eq!(sent.headers, [("x-key".to_string(), "pk_1".to_string())].into());
    }

    #[test]
    fn an_operator_says_which_systems_a_machine_asks() {
        assert_eq!(asks(&json!(["printer", "payments", "printer"])), Ok(vec!["payments".to_string(), "printer".to_string()]));
        assert_eq!([asks(&Value::Null), asks(&json!([])), asks(&json!(["the reading room's printer"]))], [Ok(vec![]), Ok(vec![]), Ok(vec!["the reading room's printer".to_string()])]);
        for odd in [json!("printer"), json!({ "printer": true }), json!([7]), json!([""]), json!([" printer"]), json!(["a,b"]), json!(["a\nb"]), json!(["a".repeat(101)]), json!((0..51).map(|n| format!("printer-{n}")).collect::<Vec<_>>())] {
            assert!(asks(&odd).is_err(), "{odd}");
        }
    }

    #[test]
    fn what_is_set_on_a_machine_is_checked_and_no_key_is_in_what_is_said_of_it() {
        let file = json!({ "printer": { "url": "http://10.0.0.7:9100" }, "payments": { "url": "https://api.payments.example/v1", "key": "made-up-1", "auth": "x-api-key", "headers": { "x-version": "2026-12-01" }, "encoding": "form" }, "room": { "url": "http://room.internal", "key": "made-up-2", "auth": "bearer" } });
        let set = own(&file).unwrap();
        assert_eq!(set.keys().collect::<Vec<_>>(), ["payments", "printer", "room"]);
        // It is asked as it is said there.
        let sent = question(Some("once:a#0.1"), "main/slips", 0, Way::Post, "payments", &set["payments"], "/charges", &json!({ "fee": 5 })).unwrap();
        assert_eq!((sent.url.as_str(), sent.body.as_deref(), sent.headers["x-api-key"].as_str()), ("https://api.payments.example/v1/charges", Some("fee=5"), "made-up-1"));
        assert_eq!([own(&Value::Null), own(&json!({}))], [Ok(Default::default()), Ok(Default::default())]);

        let (url, key) = ("https://of.example", "made-up-3");
        for (to, says) in [
            (json!("https://made-up-3"), "is said as an object"), (json!({}), "has no address"), (json!({ "key": key }), "has no address"), (json!({ "url": "10.0.0.7:9100" }), "has no address"), (json!({ "url": "tcp://10.0.0.7:9100" }), "has no address"), (json!({ "url": "https://" }), "has no address"),
            (json!({ "url": "https://of.example/?key=made-up-3" }), "has no address"), (json!({ "url": "https://me:made-up-3@of.example" }), "has no address"), (json!({ "url": "https://of.example\n" }), "has no address"),
            (json!({ "url": url, "key": 7 }), "has a \"key\""), (json!({ "url": url, "key": "" }), "has a \"key\""), (json!({ "url": url, "key": null }), "has a \"key\""), (json!({ "url": url, "key": { "$secret": "made-up-3" } }), "has a \"key\""), (json!({ "url": url, "key": "made-up-3\n" }), "has a \"key\""),
            // In the clear a key goes no further than this machine and the network it is in, as everywhere.
            (json!({ "url": "http://10.0.0.7", "key": key }), "is asked with a key, and its address is not https"), (json!({ "url": "http://of.example", "key": key }), "is asked with a key, and its address is not https"),
            (json!({ "url": url, "auth": "signed" }), "cannot be asked with a signature"), (json!({ "url": url, "key": key, "auth": "signed" }), "cannot be asked with a signature"), (json!({ "url": url, "auth": "bearer" }), "has no \"key\""), (json!({ "url": url, "key": key, "auth": true }), "says in \"auth\""), (json!({ "url": url, "key": key, "auth": "a b" }), "is not a header"),
            (json!({ "url": url, "headers": ["made-up-3"] }), "has \"headers\""), (json!({ "url": url, "headers": { "x-version": 7 } }), "has \"headers\""), (json!({ "url": url, "headers": { "Idempotency-Key": key } }), "may not be asked with the header"),
            (json!({ "url": url, "encoding": "xml" }), "has an \"encoding\""), (json!({ "url": url, "password": key }), "means nothing here"), (json!({ "url": url, "embed": true }), "means nothing here"), (json!({ "url": url, "idempotent": true }), "means nothing here"),
        ] {
            let why = own(&json!({ "printer": { "url": "http://10.0.0.7:9100" }, "of": to })).unwrap_err();
            assert!(why.contains("\"of\" ") && why.contains(says) && !why.contains("made-up"), "{to}: {why}");
        }
        assert!(own(&json!([])).is_err() && own(&json!("made-up-3")).is_err_and(|why| !why.contains("made-up")) && own(&json!({ "a,b": { "url": url } })).is_err());
    }

    #[test]
    fn a_key_is_named_and_not_written_out() {
        let of = |to: Value| typed(&json!({ "outside": { "books": { "url": "https://books" }, "provider": to } }));
        for (to, what) in [(json!({ "key": "sk_1" }), "the key of \"provider\""), (json!({ "password": "p_3" }), "the password of \"provider\""), (json!({ "headers": { "X-Api-Key": "k_2" } }), "the header \"X-Api-Key\" of \"provider\"")] {
            let why = of(to).unwrap();
            assert!(why.starts_with(what) && why.contains("$secret") && !["sk_1", "p_3", "k_2"].iter().any(|key| why.contains(key)), "{why}");
        }
        let secret = json!({ "$secret": "pay/key" });
        for fine in [json!({ "key": secret }), json!({ "password": secret, "user": "me" }), json!({ "headers": { "x-api-key": secret, "anthropic-version": "2023-06-01" } }), json!({ "auth": "signed" }), json!({ "auth": "x-api-key", "key": secret })] {
            assert_eq!(of(fine), None);
        }
        assert_eq!([typed(&Value::Null), typed(&json!({ "outside": ["log"] }))], [None, None]);
    }

    #[test]
    fn nothing_that_looks_like_a_key_goes_where_a_component_is_embedded() {
        let (key, nowhere) = (json!({ "maps": { "apiKey": "made-up-1" } }), Value::Null);
        let said = |config: &Value, manifest: Value, embed: &Value| miswritten(config, &manifest, embed).map(|no| no.code);
        for embedded in [json!({ "embed": true }), json!({ "embed": { "when": ["is-staff"] } })] {
            let no = miswritten(&key, &embedded, &nowhere).unwrap();
            assert!(no.code == "TYPED_KEY" && no.message.contains("\"maps.apiKey\"") && !no.message.contains("made-up"), "{no:?}");
            // The composition holds it back: no device is given it.
            assert_eq!(said(&key, embedded, &json!(false)), None);
        }
        assert_eq!([said(&key, json!({}), &nowhere), said(&key, json!({ "embed": false }), &nowhere)], [None, None]);
        // One that names a secret stays at the origin, and may have any setting: so does the name itself.
        assert_eq!([said(&json!({ "key": { "$secret": "maps/provider-key-1" } }), json!({ "embed": true }), &nowhere), said(&json!({ "of": { "$secret": "a" }, "apiKey": "made-up-1" }), json!({ "embed": true }), &nowhere)], [None, None]);
        // Written out for a system outside it is refused wherever the component runs.
        let provider = json!({ "outside": { "provider": { "url": "https://pay", "key": "sk_1" } } });
        assert_eq!([said(&provider, json!({}), &nowhere), said(&provider, json!({ "embed": true }), &json!(false))].map(|code| code.unwrap()), ["TYPED_KEY", "TYPED_KEY"]);
    }

    #[test]
    fn a_component_is_connected_only_where_its_composition_allows() {
        let to = json!({ "tcp": "log-1.example:9092", "hosts": ["*.example:9092", "10.0.0.7:9092"], "tls": true });
        let at = |at: &str| line("log", &to, at);
        let line_at = |addresses: &[&str], tls| Line { addresses: addresses.iter().map(|a| a.to_string()).collect(), tls, through: None, user: None, mechanism: None };
        assert_eq!(at("").unwrap(), line_at(&["log-1.example:9092"], true));
        for there in ["log-1.example:9092", "log-2.example:9092", "a.b.example:9092", "10.0.0.7:9092"] {
            assert_eq!(at(there).unwrap().addresses, [there]);
        }
        for elsewhere in ["log-2.example:22", "example:9092", ".example:9092", "evil-example:9092", "10.0.0.8:9092", "log-2.example", "log-2.example:0"] {
            assert!(at(elsewhere).unwrap_err().starts_with("[403]"), "{elsewhere}");
        }
        assert_eq!(line("log", &json!({ "tcp": ["a:1", "b:2", "nowhere"] }), "").unwrap(), line_at(&["a:1", "b:2"], false));
        for nowhere in [json!({ "url": "https://log.example" }), json!({ "tcp": [] }), json!({ "tcp": "log" })] {
            assert!(line("log", &nowhere, "").unwrap_err().starts_with("[503]"), "{nowhere}");
        }
        // Whose certificate is believed, and who signs in: the component is told the name, and not the password.
        let named = line("log", &json!({ "tcp": "a:1", "tls": "own", "user": "reader", "password": "made-up", "mechanism": "SCRAM-SHA-256" }), "").unwrap();
        assert_eq!((named.tls, named.through.as_ref().is_some_and(|it| it.own && it.certificate.is_none()), named.user.as_deref(), named.mechanism.as_deref()), (true, true, Some("reader"), Some("SCRAM-SHA-256")));
        assert!(!json!(named).to_string().contains("made-up"));
        assert!(line("log", &json!({ "tcp": "a:1", "tls": "ours" }), "").unwrap_err().starts_with("[503]"));
    }

    const SHOWN: &str = "-----BEGIN CERTIFICATE-----\nmade-up\n-----END CERTIFICATE-----\n-----BEGIN PRIVATE KEY-----\nmade-up\n-----END PRIVATE KEY-----\n";

    /// What a system is asked with, one after the other, by whoever goes by [`next`]: each time it takes none of these. `now`, `before`: what secrets are, and were.
    fn tried(what: &str, to: &Value, now: &Value, before: &Value) -> Vec<String> {
        let of = |all: &Value| serde_json::from_value::<BTreeMap<String, Value>>(all.clone()).unwrap();
        let (now, before, mut not, mut all) = (of(now), of(before), Untaken::default(), Vec::new());
        let mut to_now = registry::fill(to, &now);
        while let Ok(q) = question(Some("r#1.1"), "main/loans", 0, Way::Changes, "texts", &to_now, "/messages", &json!({ "to": "Ada" })) {
            let one = if what == "key" { q.key.unwrap() } else { q.tls.unwrap().certificate.unwrap() };
            all.push(one.clone());
            if what == "key" { &mut not.keys } else { &mut not.certificates }.push(one);
            let Some(next) = next("texts", to, &now, &before, &not) else { break };
            assert!(!all.iter().any(|one| next.says.contains(one)), "no key is in a log: {}", next.says);
            to_now = next.to;
        }
        all
    }

    #[test]
    fn a_key_that_is_not_taken_is_followed_by_what_it_was_before_and_then_by_the_next_of_the_list() {
        let (one, two, url) = (json!({ "$secret": "texts/key" }), json!({ "$secret": "texts/backup-key" }), "https://texts.example");
        for what in ["key", "certificate"] {
            let all = |said: &Value, now: Value, before: Value| tried(what, &json!({ "url": url, what: said }), &now, &before);
            let (now, before) = (json!({ "texts/key": "new", "texts/backup-key": "other" }), json!({ "texts/key": "old" }));
            assert_eq!(all(&one, now.clone(), json!({})), ["new"]);
            assert_eq!(all(&one, now.clone(), before.clone()), ["new", "old"]);
            assert_eq!(all(&json!([one, two]), now.clone(), before.clone()), ["new", "old", "other"]);
            assert_eq!(all(&json!([two, one]), now.clone(), json!({ "texts/key": "old", "texts/backup-key": null })), ["other", "new", "old"]);
            // None is asked twice, whatever it is called, and one that nobody has set yet is passed over.
            assert_eq!(all(&json!([one, two]), json!({ "texts/key": "new", "texts/backup-key": "old" }), before.clone()), ["new", "old"]);
            assert_eq!(all(&json!([one, two]), json!({ "texts/key": null, "texts/backup-key": "other" }), json!({})), ["other"]);
            assert_eq!(all(&json!([one, two]), json!({}), json!({})), [""; 0]);
        }
        // Whoever asks while the key is changed goes on with the new one, and not with what it was asked with.
        let (now, before) = (BTreeMap::from([("texts/key".into(), json!("new"))]), BTreeMap::from([("texts/key".into(), json!("old"))]));
        let on = next("texts", &json!({ "url": url, "key": one }), &now, &before, &Untaken { keys: vec!["old".into()], ..Default::default() }).unwrap();
        assert_eq!((&on.to["key"], &on.to["url"]), (&json!("new"), &json!(url)));
    }

    #[test]
    fn it_is_the_same_question_with_another_key_and_a_line_says_which() {
        let (to, now, before) = (json!({ "url": "https://texts.example", "key": { "$secret": "texts/key" } }), BTreeMap::from([("texts/key".to_string(), json!("new"))]), BTreeMap::from([("texts/key".to_string(), json!("old"))]));
        let first = asked("r#1.1", "main/loans", 0, "texts", &registry::fill(&to, &now), "/messages", &json!({ "to": "Ada" })).unwrap();
        assert_eq!((first.untaken_at, first.key.as_deref()), (Some(401), Some("new")));
        let again = next("texts", &to, &now, &before, &Untaken { keys: vec!["new".into()], certificates: vec![] }).unwrap();
        assert_eq!(again.says, "\"texts\" does not take the key it is asked with, \"texts/key\": it is asked again with what \"texts/key\" was before it was changed");
        let second = asked("r#1.1", "main/loans", 0, "texts", &again.to, "/messages", &json!({ "to": "Ada" })).unwrap();
        assert_eq!((&second.name, &second.url, &second.body, &second.headers["authorization"][..]), (&first.name, &first.url, &first.body, "Bearer old"));
        // In the file of a machine they are written out, and have no names.
        let file = |to: Value| next("printer", &to, &BTreeMap::new(), &BTreeMap::new(), &Untaken { keys: vec!["new".into()], certificates: vec![] }).map(|it| (it.to["key"].clone(), it.says));
        assert_eq!(file(json!({ "url": "https://printer.example", "key": ["new", "old"] })), Some((json!("old"), "\"printer\" does not take the key it is asked with, number 1 of its list: it is asked again with number 2 of its list".into())));
        assert_eq!((file(json!({ "url": "https://printer.example", "key": "new" })), file(json!({ "url": "https://printer.example", "key": ["new"] }))), (None, None));
        // Without a key there is none that could be refused, and what anybody may see is none.
        for open in [json!({ "url": "https://texts.example" }), json!({ "url": "https://texts.example", "publicKey": "pk" })] {
            let q = asked("r#1.1", "main/loans", 0, "texts", &open, "/messages", &Value::Null).unwrap();
            assert_eq!((q.untaken_at, q.key), (None, None));
        }
    }

    #[test]
    fn another_key_goes_with_the_certificate_that_was_taken() {
        let to = json!({ "url": "https://texts.example", "key": ["new", "old"], "certificate": ["A", "B"] });
        let after = |keys: &[&str], certificates: &[&str]| {
            let of = |all: &[&str]| all.iter().map(|one| one.to_string()).collect();
            let next = next("texts", &to, &BTreeMap::new(), &BTreeMap::new(), &Untaken { keys: of(keys), certificates: of(certificates) })?;
            let q = asked("r#1.1", "main/loans", 0, "texts", &next.to, "/messages", &Value::Null).unwrap();
            Some((q.key.unwrap(), q.tls.unwrap().certificate.unwrap()))
        };
        assert_eq!((after(&[], &["A"]), after(&["new"], &[]), after(&["new"], &["A"])), (Some(("new".into(), "B".into())), Some(("old".into(), "A".into())), Some(("old".into(), "B".into()))));
        assert_eq!((after(&["new", "old"], &["A"]), after(&["new"], &["A", "B"])), (None, None));
    }

    #[test]
    fn a_list_of_keys_names_secrets_in_a_composition_and_has_them_written_out_in_a_file_of_a_machine() {
        let (a, b, url) = (json!({ "$secret": "texts/key" }), json!({ "$secret": "texts/previous-key" }), "https://texts.example");
        let refused = |to: Value| miswritten(&json!({ "outside": { "texts": to } }), &json!({}), &Value::Null).map(|it| it.code);
        for what in ["key", "certificate"] {
            assert_eq!((refused(json!({ "url": url, what: [a, b] })), refused(json!({ "url": url, what: [a] }))), (None, None));
            for (no, code) in [(json!([a, "sk_1"]), "TYPED_KEY"), (json!([]), "BAD_OUTSIDE"), (json!([a, null]), "BAD_OUTSIDE"), (json!([a, 7]), "BAD_OUTSIDE"), (json!([a, [b]]), "BAD_OUTSIDE"), (json!([a, a, a, a, a]), "BAD_OUTSIDE")] {
                assert_eq!(refused(json!({ "url": url, what: no })).as_deref(), Some(code), "{what}: {no}");
            }
            assert_eq!(refused(json!({ "tcp": "log:1", "tls": true, what: [a, b] })).as_deref(), Some("BAD_OUTSIDE"));
        }
        // What is written out is not said again.
        assert!(!miswritten(&json!({ "outside": { "texts": { "url": url, "key": [a, "sk_1"] } } }), &json!({}), &Value::Null).unwrap().message.contains("sk_1"));
        let file = |to: Value| own(&json!({ "texts": to })).map(|_| ());
        assert_eq!((file(json!({ "url": url, "key": ["new", "old"], "auth": "x-key" })), file(json!({ "url": url, "certificate": [SHOWN, SHOWN] }))), (Ok(()), Ok(())));
        for no in [json!({ "url": url, "key": [] }), json!({ "url": url, "key": ["new", ""] }), json!({ "url": url, "key": ["new", null] }), json!({ "url": url, "key": ["new", ["old"]] }), json!({ "url": "http://texts.example", "key": ["new", "old"] }), json!({ "url": url, "certificate": [SHOWN, "none"] })] {
            let why = file(no.clone()).unwrap_err();
            assert!(!why.contains("new") || why.contains("new line"), "{no}: {why}");
        }
    }

    #[test]
    fn a_system_is_shown_the_certificate_that_a_secret_has_and_only_where_that_is_encrypted() {
        let ask = |to: Value| asked("once:a#0.1", "main/fees", 0, "bank", &to, "/payments", &json!({}));
        let (url, secret) = ("https://bank.example", json!({ "$secret": "bank/certificate" }));
        assert_eq!(ask(json!({ "url": url, "certificate": SHOWN })).unwrap().tls, Some(Tls { certificate: Some(SHOWN.into()), own: false }));
        assert_eq!(ask(json!({ "url": url, "tls": "own" })).unwrap().tls, Some(Tls { certificate: None, own: true }));
        // It may be asked with a key as well, and goes out as ever where nothing is said.
        let both = ask(json!({ "url": url, "certificate": SHOWN, "key": "k", "tls": "own" })).unwrap();
        assert!(both.tls.is_some_and(|tls| tls.own && tls.certificate.is_some()) && both.headers["authorization"] == "Bearer k");
        assert_eq!([json!({ "url": url }), json!({ "url": url, "tls": true })].map(|to| ask(to).unwrap().tls), [None, None]);
        // One that is not kept is not left out: that would ask as nobody. (`fill` leaves nothing in its place.)
        assert!(ask(json!({ "url": url, "certificate": null })).unwrap_err().starts_with("[503] the certificate that \"bank\""));
        for no in [json!({ "url": "http://bank.internal", "certificate": SHOWN }), json!({ "url": "http://localhost", "tls": "own" }), json!({ "url": url, "tls": "ours" })] { assert!(ask(no.clone()).unwrap_err().starts_with("[503]"), "{no}"); }
        let to = |to: Value| line("log", &to, "");
        assert_eq!(to(json!({ "tcp": "log:1", "tls": true, "certificate": SHOWN })).unwrap().through, Some(Tls { certificate: Some(SHOWN.into()), own: false }));
        assert_eq!(to(json!({ "tcp": "log:1", "tls": true })).unwrap().through, None);
        for no in [json!({ "tcp": "log:1", "certificate": SHOWN }), json!({ "tcp": "log:1", "tls": true, "certificate": null })] { assert!(to(no.clone()).unwrap_err().starts_with("[503]"), "{no}"); }

        // What a composition may say of it.
        let said = |to: Value| miswritten(&json!({ "outside": { "bank": to } }), &json!({ "embed": true }), &Value::Null);
        for fine in [json!({ "url": url, "certificate": secret }), json!({ "url": url, "certificate": secret, "tls": "own", "key": secret }), json!({ "tcp": "log:1", "certificate": secret, "tls": true }), json!({ "tcp": "log:1", "tls": false }), json!({ "url": url, "tls": "own" }), json!({ "url": secret, "certificate": secret }), json!({ "url": url, "certificate": secret, "publicKey": "library" })] {
            assert_eq!(said(fine.clone()), None, "{fine}");
        }
        for (no, code) in [
            (json!({ "url": url, "certificate": SHOWN }), "TYPED_KEY"), (json!({ "url": url, "certificate": "bank/certificate" }), "TYPED_KEY"), (json!({ "url": url, "certificate": secret, "embed": true }), "SECRET_OFF_ORIGIN"), (json!({ "url": url, "tls": "own", "embed": true }), "BAD_OUTSIDE"),
            (json!({ "url": "http://bank.example", "certificate": secret }), "BAD_OUTSIDE"), (json!({ "url": "http://bank.example", "tls": "own" }), "BAD_OUTSIDE"), (json!({ "tcp": "log:1", "certificate": secret }), "BAD_OUTSIDE"), (json!({ "url": url, "certificate": true }), "BAD_OUTSIDE"),
            (json!({ "url": url, "tls": "ours" }), "BAD_OUTSIDE"), (json!({ "certificate": secret }), "BAD_OUTSIDE"),
        ] {
            let why = said(no.clone()).unwrap_or_else(|| panic!("{no}"));
            assert!(why.code == code && !why.message.contains("made-up"), "{no}: {why:?}");
        }
        // And in a server's own file, where it stands written out.
        assert!(own(&json!({ "bank": { "url": url, "certificate": SHOWN, "tls": "own" } })).is_ok());
        for no in [json!({ "url": url, "certificate": "made-up" }), json!({ "url": url, "certificate": secret }), json!({ "url": "http://bank.internal", "certificate": SHOWN }), json!({ "url": url, "tls": "ours" })] {
            let why = own(&json!({ "bank": no })).unwrap_err();
            assert!(!why.contains("made-up"), "{why}");
        }
    }

    #[test]
    fn a_signed_question_needs_no_key_and_goes_in_the_clear_to_nobody_far_away() {
        let ask = |to: Value| asked("once:a#0.1", "main/panel", 0, "store", &to, "/look", &json!({}));
        assert!(ask(json!({ "url": "https://store.example/store/_steer", "auth": "signed" })).unwrap().signed);
        assert!(ask(json!({ "url": "http://store.internal/store/_steer", "auth": "signed" })).unwrap().signed);
        assert!(ask(json!({ "url": "http://store.example/store/_steer", "auth": "signed" })).is_err());
        assert!(ask(json!({ "url": "https://store.example", "auth": "signed", "key": "k" })).is_err(), "one or the other");
        assert!(ask(json!({ "url": "https://store.example", "headers": { "X-Appd-Component": "mission/main/other" } })).is_err(), "who asks is the host's to say");
    }

    #[test]
    fn a_key_is_not_sent_in_the_clear_to_anyone_far_away() {
        let ask = |url: &str, key: Value| asked("once:a#0.1", "shop/payments", 0, "provider", &json!({ "url": url, "key": key }), "/charges", &json!({}));
        assert_eq!(ask("https://pay.example/v1/", json!("k")).unwrap(), Question { name: name("once:a#0.1", "shop/payments", 0), method: "POST".into(), url: "https://pay.example/v1/charges".into(), headers: [("authorization".to_string(), "Bearer k".to_string())].into(), body: Some("{}".into()), content_type: Some("application/json".into()), signed: false, looks: false, same: true, tls: None, untaken_at: Some(401), key: Some("k".into()) });
        for near in ["http://127.0.0.1:8789/v1", "http://localhost:8789", "http://provider.localhost:8789", "http://pay.internal"] {
            assert!(ask(near, json!("k")).is_ok(), "{near}");
        }
        for far in ["http://pay.example", "http://localhost.evil.example", "http://evil-localhost", "http://notinternal", "ftp://localhost", "//localhost", "http://a@localhost", "", "http://localhost?x=", "http://localhost:80@evil.example"] {
            assert!(ask(far, json!("k")).unwrap_err().starts_with("[503]"), "{far}");
        }
        // A key that is configured and not there is not left out: that would ask as nobody.
        assert!(ask("https://pay.example", Value::Null).is_err());
        assert!(asked("a#0.1", "b", 0, "open", &json!({ "url": "http://weather.example" }), "/now", &json!({})).unwrap().headers.is_empty());
    }

    #[test]
    fn a_system_says_which_header_its_key_goes_in_and_what_else_it_is_asked_with() {
        let to = json!({ "url": "https://api.anthropic.example", "key": "k", "auth": "x-api-key", "headers": { "Anthropic-Version": "2023-06-01" } });
        let sent = asked("a#0.1", "b", 0, "model", &to, "/v1/messages", &json!({})).unwrap();
        assert_eq!(sent.headers, [("anthropic-version".to_string(), "2023-06-01".to_string()), ("x-api-key".to_string(), "k".to_string())].into());
        // The headers that say who is asking, or under which name, are not the system's to set.
        for header in ["Authorization", "idempotency-key", "content-type", "x bad"] {
            assert!(asked("a#0.1", "b", 0, "model", &json!({ "url": "https://m.example", "headers": { header: "x" } }), "/", &json!({})).is_err(), "{header}");
        }
        assert!(asked("a#0.1", "b", 0, "model", &json!({ "url": "https://m.example", "key": "k", "auth": "a b" }), "/", &json!({})).is_err());
    }

    #[test]
    fn no_answer_is_not_a_refusal() {
        assert_eq!(heard(Way::Changes, 201, Some(r#"{"id":"ch_1"}"#)), Heard::Answer { value: json!({ "status": 201, "body": { "id": "ch_1" } }) });
        assert_eq!(heard(Way::Changes, 402, Some(r#"{"error":{"message":"the card was declined"}}"#)), Heard::Refusal { message: "[402] the card was declined".into() });
        assert_eq!(heard(Way::Changes, 404, Some("<html>")), Heard::Refusal { message: "[404] it was refused, without a reason".into() });
        for status in [408, 409, 425, 429, 500, 502, 504] {
            assert_eq!(heard(Way::Changes, status, Some("{}")), Heard::Nothing);
        }
        assert_eq!(heard(Way::Looks, 503, Some("{}")), Heard::Nothing);
        assert_eq!(heard(Way::Changes, 200, None), Heard::Refusal { message: "[502] it answered with more than 4 MB".into() });
    }
}
