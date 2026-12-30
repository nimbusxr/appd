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
use crate::carries::CARRIES_SAID;
use crate::passwords;
use crate::refusals::plain;
use crate::sign;
use crate::tools::encode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use ts_rs::TS;
use appd_engine::{names_a_secret, typed_key, Json};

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
}

/// `to`: the system as configured, with its secrets filled in. A key is sent in the clear to
/// nobody but this machine and the network it is in. `run`: none for a GET.
pub fn question(run: Option<&str>, by: &str, n: usize, way: Way, system: &str, to: &Value, path: &str, body: &Value) -> Result<Question, String> {
    let url = to["url"].as_str().unwrap_or("").trim_end_matches('/');
    let key = to["key"].as_str().map(String::from);
    let (scheme, rest) = url.split_once("://").unwrap_or(("", ""));
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if !matches!(scheme, "http" | "https") || host.is_empty() || host.contains('@') || url.contains(['?', '#']) {
        return Err(format!("[503] \"{system}\" has no address to be asked at"));
    }
    if to.get("key").is_some_and(|key| !key.is_string()) {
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
    if let Some(key) = key {
        match to["auth"].as_str().unwrap_or("bearer") {
            "bearer" => headers.insert("authorization".into(), format!("Bearer {key}")),
            header if !header.is_empty() && header.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => headers.insert(header.to_ascii_lowercase(), key),
            other => return Err(format!("[503] \"{system}\" takes its key in \"{other}\", which is not a header")),
        };
    }
    Ok(Question { name: run.map(|run| name(run, by, n)).unwrap_or_default(), method: way.method().into(), url: format!("{url}{path}"), headers, body, content_type, signed, looks: way.looks(), same: way.same() })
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
    /// Whose it is, an authority of the operator's own says, and none of those that browsers trust.
    pub own: bool,
    /// Whom the component signs in as, and in which way if the composition says so (passwords.rs). With what, it is not told.
    pub user: Option<String>,
    pub mechanism: Option<String>,
}

/// `to`: the system as configured. It is at one address (`"tcp": "log-1.example:9092"`) or at any of several (a list), and may name others itself, as the
/// members of a cluster do of each other: a component may be connected to those (`at`) that its composition allows (`"hosts": ["*.example:9092"]`).
/// `tls`: `true`, or `"own"`: its certificate is from an authority of the operator's own, whom the host was told of when it was started.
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
    let (own_authority, said) = (to["tls"] == "own", |what: &str| to[what].as_str().map(String::from));
    if !own_authority && !matches!(to["tls"], Value::Null | Value::Bool(_)) {
        return Err(format!("[503] what the composition says about \"{system}\" in \"tls\" is neither true nor \"own\""));
    }
    Ok(Line {
        addresses: if at.is_empty() { own.into_iter().map(String::from).collect() } else { vec![at.into()] },
        tls: own_authority || to["tls"] == true, own: own_authority, user: said("user"), mechanism: said("mechanism"),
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

/// The configuration as a node is told it: of the systems outside the names, and nothing beside them. (Not a list of them, as `given` has:
/// a node with an earlier appd makes that out of this.)
pub fn named(config: &Value) -> Value {
    let mut named = config.clone();
    if let Some(outside) = named.get_mut("outside") {
        *outside = Value::Object(outside.as_object().into_iter().flatten().map(|(system, _)| (system.clone(), json!({}))).collect());
    }
    named
}

/// Is a key written out in what a composition says of the systems outside? Then why it is refused, which has the key nowhere in it. A composition is
/// a file that people send each other, and what it says can be read again: so it names a secret, and `appd secret` keeps what that is.
pub fn typed(config: &Value) -> Option<String> {
    let instead = |what: String, say: String| Some(format!("{what} is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say {say}: {{ $secret: <name> }}"));
    config["outside"].as_object()?.iter().find_map(|(system, to)| {
        if let Some(what) = ["key", "password"].into_iter().find(|what| to[what].is_string()) {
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
    let embedded = !matches!(manifest["embed"], Value::Null | Value::Bool(false)) && *embed != Value::Bool(false);
    // (One that names a secret is at the origin whatever it says.)
    let at = typed_key(config).filter(|_| embedded && !names_a_secret(config))?;
    no("TYPED_KEY", format!("devices are given this component and its configuration, and \"{at}\" in it looks like a key. If it is one, keep it with `appd secret <name> <value>` and say {{ $secret: <name> }}: the component then stays at the origin. If anybody may see it, let its name say so, as \"publicKey\" does"))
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
    fn a_node_is_told_the_names_and_nothing_beside_them() {
        let config = json!({ "theme": "dark", "outside": { "provider": { "url": "https://pay.example/v1/", "key": "sk_1", "headers": { "x-api-key": "k_2" } }, "log": { "tcp": "log:1", "user": "me", "password": "p_3", "says": ["p_4"] } } });
        assert_eq!(named(&config), json!({ "theme": "dark", "outside": { "provider": {}, "log": {} } }));
        // What a component is told there is what it is told here, also by an earlier appd.
        assert_eq!(given(&named(&config)), given(&config));
        assert_eq!([named(&json!({ "theme": "dark" })), named(&Value::Null), named(&json!({ "outside": "sk_1" }))], [json!({ "theme": "dark" }), Value::Null, json!({ "outside": {} })]);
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
        let line_at = |addresses: &[&str], tls| Line { addresses: addresses.iter().map(|a| a.to_string()).collect(), tls, own: false, user: None, mechanism: None };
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
        assert_eq!((named.tls, named.own, named.user.as_deref(), named.mechanism.as_deref()), (true, true, Some("reader"), Some("SCRAM-SHA-256")));
        assert!(!json!(named).to_string().contains("made-up"));
        assert!(line("log", &json!({ "tcp": "a:1", "tls": "ours" }), "").unwrap_err().starts_with("[503]"));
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
        assert_eq!(ask("https://pay.example/v1/", json!("k")).unwrap(), Question { name: name("once:a#0.1", "shop/payments", 0), method: "POST".into(), url: "https://pay.example/v1/charges".into(), headers: [("authorization".to_string(), "Bearer k".to_string())].into(), body: Some("{}".into()), content_type: Some("application/json".into()), signed: false, looks: false, same: true });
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
