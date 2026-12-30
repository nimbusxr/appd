//! Guest SDK for components.
//!
//! A component is a WebAssembly module with one export, `appd_handle`, and five imports from the
//! module `appd`. Everything it can do to the world goes through [`host`]: one JSON request out,
//! one JSON answer back. This crate wraps that in ordinary functions. Nothing here is specific
//! to Rust; any language that compiles to WebAssembly can implement the same handful of calls.
use serde::{de::DeserializeOwned, ser::SerializeMap, Deserialize, Serialize};
pub use serde_json::{json, Map, Value};
/// Something in JSON that is handed on without being read: a field of this type, in what is read and in what is written
/// ([`own`], [`call_as`], [`answer_with`], [`respond_with`]). [`unread`] makes one.
pub use serde_json::value::RawValue as Unread;
use serde_json::value::RawValue;
use std::{cell::{OnceCell, RefCell}, sync::OnceLock};

pub mod blocks;
pub mod screens;

mod abi {
    #[link(wasm_import_module = "appd")]
    extern "C" {
        pub fn input_len() -> u32;
        pub fn input_read(ptr: *mut u8);
        pub fn output(ptr: *const u8, len: u32);
        pub fn call(ptr: *const u8, len: u32) -> u32;
        pub fn result_read(ptr: *mut u8);
    }
}

/// A refusal or failure. All of it travels across components, and reaches whoever asked a route: `status` becomes the
/// HTTP status there.
#[derive(Debug, Clone)]
pub struct Error {
    /// What went wrong, in words for whoever asked.
    pub message: String,
    /// The HTTP status it was refused with, if any.
    pub status: Option<u16>,
    /// Which parts of what was sent are wrong, and why ([`Refusal::at`]).
    pub fields: Vec<(String, String)>,
    /// The reason as a word ([`Refusal::why`]).
    pub why: Option<String>,
}

/// What a handler returns, and so does most of what can be asked: a value, or an [`Error`].
pub type Result<T = Value> = core::result::Result<T, Error>;

impl Error {
    /// A failure that has no status.
    pub fn new(message: impl Into<String>) -> Self {
        Error { message: message.into(), status: None, fields: Vec::new(), why: None }
    }
    /// A refusal with a status. [`refuse`] returns one.
    pub fn status(status: u16, message: impl Into<String>) -> Self {
        Error { status: Some(status), ..Error::new(message) }
    }
    /// Is this the host saying that what was asked for is out of reach: the component runs on
    /// an enrolled node or a device that is cut off, and what it called does not run there?
    /// Whoever asked decides what that means. Most things should fail; a few (cash is in the
    /// drawer) are true anyway.
    pub fn offline(&self) -> bool {
        self.status == Some(503) && self.message.starts_with("offline:")
    }
    /// Is this the host saying that a system outside was asked to do something, did not answer, and nobody knows whether it
    /// did it ([`outside`])? It may be done, so nobody asks again by themselves: whoever asked is told, and can look.
    pub fn unknown(&self) -> bool {
        self.status == Some(504) && self.message.starts_with("unknown:")
    }
    /// What the host tells of an error.
    fn told(error: &Value) -> Self {
        let fields = error["fields"].as_object().into_iter().flatten().map(|(part, reason)| (part.clone(), text(reason))).collect();
        Error { fields, why: error["why"].as_str().map(String::from), ..Error::parse(error["message"].as_str().unwrap_or("host error")) }
    }
    /// Its status is in front of its words, "[409] Ada has it".
    fn parse(text: &str) -> Self {
        let b = text.as_bytes();
        if b.len() > 6 && b[0] == b'[' && b[4] == b']' && b[5] == b' ' {
            if let Ok(status) = text[1..4].parse::<u16>() {
                return Error::status(status, &text[6..]);
            }
        }
        Error::new(text)
    }
}

/// What a call found, or `None` when it is not there for whoever asks: it does not exist, they
/// may not see it, or it does not run here and cannot be reached. Any other failure stays an
/// error: a panel that returns it is shown as not available and asked for again, where hiding it
/// would say there is nothing to show.
pub fn found(answer: Result) -> Result<Option<Value>> {
    match answer {
        Ok(value) => Ok(Some(value)),
        Err(e) if matches!(e.status, Some(403 | 404)) || e.offline() => Ok(None),
        Err(e) => Err(e),
    }
}

/// Shorthand for refusing with a status: `return refuse(409, "Ada has it")`. It can say more: [`Refusal`].
pub fn refuse<T>(status: u16, message: impl Into<String>) -> Result<T> {
    Err(Error::status(status, message))
}

/// What a refusal can say besides its words, if its status is one of 400 to 499:
/// `return refuse(422, "That does not work").at("due", "Not before today").why("too-soon")`.
///
/// Whoever asked is told, a person's app or another component, and a component that hands a refusal on with `?` hands on all of
/// it. The names in it are those of whoever refused. Where the request in between calls them otherwise, say so:
/// `call("lending", "extend", json!([loan, http.body["until"]])).rename("due", "until")?`. A component can add what it knows as
/// well, `.why("held")?`. What went right, or broke, stays as it is. In all it is at most 64 KB.
pub trait Refusal {
    /// Which part of what was sent is wrong, and why, so that an app can show the reason where it belongs. The name is
    /// the one in the request's body; for what is inside something, "reader.email" or "copies.0". Once for each part.
    fn at(self, part: impl Into<String>, reason: impl Into<String>) -> Self;
    /// The reason as a word, "too-soon", so that an app can offer something else without reading the text.
    fn why(self, word: impl Into<String>) -> Self;
    /// What was wrong with one part is said of another: it has that name in the request that is being answered. What is
    /// inside it goes along: with "reader" as "borrower", "reader.email" is "borrower.email".
    fn rename(self, part: &str, to: &str) -> Self;
}
impl Refusal for Error {
    fn at(mut self, part: impl Into<String>, reason: impl Into<String>) -> Self {
        self.fields.push((part.into(), reason.into()));
        self
    }
    fn why(self, word: impl Into<String>) -> Self {
        Error { why: Some(word.into()), ..self }
    }
    fn rename(mut self, part: &str, to: &str) -> Self {
        for (name, _) in &mut self.fields {
            if let Some(inside) = name.strip_prefix(part).filter(|inside| inside.is_empty() || inside.starts_with('.')) {
                *name = format!("{to}{inside}");
            }
        }
        self
    }
}
impl<T> Refusal for Result<T> {
    fn at(self, part: impl Into<String>, reason: impl Into<String>) -> Self {
        self.map_err(|e| e.at(part, reason))
    }
    fn why(self, word: impl Into<String>) -> Self {
        self.map_err(|e| e.why(word))
    }
    fn rename(self, part: &str, to: &str) -> Self {
        self.map_err(|e| e.rename(part, to))
    }
}

/// What the component is being asked to do.
pub struct Request {
    /// "call", "activate" or "entity".
    pub kind: String,
    /// For "call" and "activate": which of the component's entrypoints is addressed.
    pub entrypoint: String,
    /// For "entity": the entity kind, and its id.
    pub entity: String,
    pub id: String,
    /// Which operation is asked for. What it is given is [`arg`](Request::arg).
    pub method: String,
    target: String,
    /// What it is given, as it was sent, and once somebody looks at it.
    sent: Option<Box<RawValue>>,
    args: OnceCell<Vec<Value>>,
    /// An answer that is written already: by whoever it was handed on to ([`hand_on`]), or with [`respond_with`].
    handed: RefCell<Option<Vec<u8>>>,
}

impl Request {
    /// What is addressed, for a `match`: `("activate", _)`, `("Catalog", "get")` for a call to an
    /// entrypoint, `("entity:loan", "extend")` for an operation on an entity.
    pub fn target(&self) -> (&str, &str) {
        (&self.target, &self.method)
    }
    /// One of the arguments; null when there are not that many.
    pub fn arg(&self, index: usize) -> &Value {
        let read = || self.sent.as_ref().and_then(|sent| serde_json::from_str(sent.get()).ok()).unwrap_or_default();
        self.args.get_or_init(read).get(index).unwrap_or(&Value::Null)
    }
    /// For whoever answers a condition (`("IsEditor", "holds")`): what is asked.
    pub fn condition(&self) -> Condition {
        let (r, said) = (self.arg(0), |v: &Value| v.as_str().map(str::to_string));
        let device = Some(&r["device"]).filter(|d| d.is_object()).map(|d| Device { key: text(&d["key"]), name: said(&d["name"]), registered: d["registered"] == true });
        Condition { name: text(&r["condition"]), scope: text(&r["scope"]), session: said(&r["session"]), subject: said(&r["subject"]), device }
    }
    /// For a route handler: the HTTP request it received.
    pub fn http(&self) -> Http {
        let r = self.arg(0);
        // (A host from before it said `under` has only the one text.)
        let under = r["under"].as_array().map_or_else(|| text(&r["params"]["*"]).split('/').filter(|part| !part.is_empty()).map(str::to_string).collect(), |parts| parts.iter().map(text).collect());
        Http { method: text(&r["method"]), path: text(&r["path"]), params: r["params"].clone(), under, query: r["query"].clone(), body: r["body"].clone(), content_type: text(&r["type"]), accept: text(&r["accept"]), follows: text(&r["follows"]) }
    }
}

/// A condition this component answers: does it hold for whoever is asking, on the device they
/// ask from? Another component named it in its manifest (`when`, `embed`), and is not run, or
/// not embedded, unless this one says yes. It is asked at the origin; and on a device that is
/// cut off, if this component is embedded there.
pub struct Condition {
    /// The name this component provides it under.
    pub name: String,
    /// The scope it is asked for: not always the one this component is installed in.
    pub scope: String,
    /// The session of whoever asks, if they have one.
    pub session: Option<String>,
    /// Their account, as the scope's identity component said it.
    pub subject: Option<String>,
    /// The device they ask from, if it carries the application.
    pub device: Option<Device>,
}

/// The device somebody asks from.
pub struct Device {
    /// Its public key: no other device has it.
    pub key: String,
    /// What the operator called it, if they registered it.
    pub name: Option<String>,
    /// Whether the operator registered it.
    pub registered: bool,
}

/// The answer to a condition. Anything else, an error included, is a no.
pub fn holds(yes: bool) -> Result {
    Ok(Value::Bool(yes))
}

/// The request that a route received.
pub struct Http {
    /// Its method, and its address under the component's scope.
    pub method: String,
    pub path: String,
    /// What stood in the address where the route has a name: "book" in "/loans/:book".
    pub params: Value,
    /// For a route that ends in "*": what is under its address, part by part. A name may have a "/" in it, so do not
    /// take `param("*")` apart, which is the same in one piece.
    pub under: Vec<String>,
    /// What followed the question mark.
    pub query: Value,
    /// What was sent with it, as JSON; null when nothing was.
    pub body: Value,
    /// What the body is, as its `content-type` header said; empty when it did not.
    pub content_type: String,
    /// The forms of answer the asker takes, as its `accept` header said; empty when it did not.
    pub accept: String,
    /// Where an answer goes on ([`going_on`]) and this is asked again for the rest of it: up to where they were told. Empty the
    /// first time.
    pub follows: String,
}

impl Http {
    /// One of `params`; empty when the route has no such name.
    pub fn param(&self, name: &str) -> String {
        text(&self.params[name])
    }
    /// A text that has to be in the body under this name: `let book = http.text("book")?;`. Whoever
    /// leaves it out, or sends something else there, is refused with 422 and told which it is ([`Refusal::at`]).
    /// (`text(&http.body["note"])` is for one that may be missing: it is empty then.)
    pub fn text(&self, name: &str) -> Result<String> {
        match self.said(name)? {
            Value::String(said) => Ok(said.clone()),
            _ => refuse(422, format!("\"{name}\" has to be text")).at(name, "This has to be text"),
        }
    }
    /// The same of a whole number. Whoever typed "three" or "1,000", which is a thousand to one person and one to another, is told how to write it.
    pub fn int(&self, name: &str) -> Result<i64> {
        self.said(name)?.as_i64().map_or_else(|| refuse(422, format!("\"{name}\" has to be a whole number")).at(name, "Write a whole number in digits only, like 1000"), Ok)
    }
    fn said(&self, name: &str) -> Result<&Value> {
        Some(&self.body[name]).filter(|said| !said.is_null() && **said != "").map_or_else(|| refuse(422, format!("\"{name}\" is missing")).at(name, "This is missing"), Ok)
    }
    /// Did a browser ask, to show a person a page? Anything else that asks (a script, an app,
    /// a program) is answered with data. So one address is a page and what the page is made of.
    pub fn wants_page(&self) -> bool {
        self.accept.split(',').any(|form| form.trim().split(';').next().is_some_and(|kind| kind.trim().eq_ignore_ascii_case("text/html")))
    }
}

/// A 200 response with a JSON body.
pub fn ok(body: Value) -> Result {
    Ok(object([("status", 200.into()), ("body", body)]))
}

/// A 201 response with a JSON body: something is there now that was not.
pub fn created(body: Value) -> Result {
    Ok(object([("status", 201.into()), ("body", body)]))
}

/// A response with another status, and a JSON body.
pub fn respond(status: u16, body: Value) -> Result {
    Ok(object([("status", status.into()), ("body", body)]))
}

/// The same with a body of any type, written from where its parts are: for a large one, and for one with something [`Unread`] in it.
/// Return this as it is.
pub fn respond_with(r: &Request, status: u16, body: &impl Serialize) -> Result {
    #[derive(Serialize)]
    struct Response<'a, T> {
        status: u16,
        body: &'a T,
    }
    answer_with(r, &Response { status, body })
}

/// What a call is answered, of any type, written from where its parts are: for a large one, and for one with something [`Unread`] in it.
/// Return this as it is.
pub fn answer_with(r: &Request, answer: &impl Serialize) -> Result {
    #[derive(Serialize)]
    struct Answer<'a, T> {
        ok: &'a T,
    }
    r.handed.replace(Some(serde_json::to_vec(&Answer { ok: answer }).map_err(|e| Error::new(e.to_string()))?));
    Ok(Value::Null)
}

/// Written once, and from then on handed on as it is.
pub fn unread(what: &impl Serialize) -> Result<Box<Unread>> {
    serde_json::value::to_raw_value(what).map_err(|e| Error::new(e.to_string()))
}

/// A page, for whoever opens this address in a browser (`wants_page`): something to print, say. It is shown, and
/// no script in it is run (ADR 94): what draws an application is its web app.
pub fn html(page: impl Into<String>) -> Result {
    Ok(json!({ "status": 200, "html": page.into() }))
}

/// A 200 response that is text of some other kind: a stylesheet, a script, an image drawn as
/// SVG. `keep` says how long a client may keep it, as a `cache-control` value.
pub fn page(kind: &str, text: impl Into<String>, keep: &str) -> Result {
    Ok(json!({ "status": 200, "type": kind, "text": text.into(), "cache": keep }))
}

/// An answer that goes on: whoever asked stays, and this component is asked the same again, with `follows` in the request, as soon
/// as something has changed that it went by. What it answers then, which may be nothing (empty), is sent after this. `kind` is what the
/// text is ("application/json" for lines of JSON), and `follows` up to where they were told, in 4 KB at most. It ends after half an hour,
/// and when a device loses its connection or has it back: whoever wants more asks again.
pub fn going_on(kind: &str, text: impl Into<String>, follows: impl Into<String>) -> Result {
    Ok(json!({ "status": 200, "type": kind, "text": text.into(), "follows": follows.into() }))
}

/// Text as JSON; null when it is not.
pub fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// A whole number; 0 when it is none.
pub fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

/// What is in a list; nothing when it is none.
pub fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

/// Words as they are, anything else as JSON writes it, and nothing for null.
pub fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// An object with these in it. They are moved there, where `json!` makes a copy of all it is given.
fn object<const N: usize>(parts: [(&str, Value); N]) -> Value {
    Value::Object(parts.into_iter().map(|(name, value)| (name.into(), value)).collect())
}

/// What is in a list that nobody else needs.
fn items(v: Value) -> Vec<Value> {
    match v {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

/// One request to the host. Every other function in this crate is a wrapper around this.
pub fn host(request: Value) -> Result {
    told(&asked(&request)?)
}

/// Asks something of a component: `whom` is what the request says of which one it is.
fn component<const N: usize>(op: &str, whom: [(&str, &str); N], method: &str, args: impl Serialize) -> Result {
    told(&asked_of(op, whom, method, args)?)
}
fn asked_of<const N: usize>(op: &str, whom: [(&str, &str); N], method: &str, args: impl Serialize) -> Result<Vec<u8>> {
    /// (Written from where it is. With `json!` all of `args` would be copied first.)
    struct Asks<'a, A, const N: usize>(&'a str, [(&'a str, &'a str); N], &'a str, A);
    impl<A: Serialize, const N: usize> Serialize for Asks<'_, A, N> {
        fn serialize<S: serde::Serializer>(&self, to: S) -> core::result::Result<S::Ok, S::Error> {
            let mut request = to.serialize_map(Some(N + 3))?;
            request.serialize_entry("op", self.0)?;
            self.1.iter().try_for_each(|(name, whom)| request.serialize_entry(name, whom))?;
            request.serialize_entry("method", self.2)?;
            request.serialize_entry("args", &self.3)?;
            request.end()
        }
    }
    asked(&Asks(op, whom, method, args))
}

fn asked(request: &impl Serialize) -> Result<Vec<u8>> {
    let bytes = serde_json::to_vec(request).map_err(|e| Error::new(e.to_string()))?;
    let n = unsafe { abi::call(bytes.as_ptr(), bytes.len() as u32) } as usize;
    let mut answer = vec![0u8; n];
    if n > 0 {
        unsafe { abi::result_read(answer.as_mut_ptr()) };
    }
    Ok(answer)
}

fn told(answer: &[u8]) -> Result {
    said::<Value>(answer).map(Option::unwrap_or_default)
}
/// What the host answers, read as whatever it is to be.
fn said<T: DeserializeOwned>(answer: &[u8]) -> Result<Option<T>> {
    #[derive(Deserialize)]
    struct Answer<T> {
        ok: Option<T>,
        error: Option<Value>,
    }
    let Answer { ok, error } = serde_json::from_slice(answer).map_err(|e| Error::new(e.to_string()))?;
    error.map_or(Ok(ok), |error| Err(Error::told(&error)))
}

/// The same, where nothing is an answer as well.
fn read<T: DeserializeOwned>(answer: &[u8]) -> Result<T> {
    match said(answer)? {
        Some(answer) => Ok(answer),
        None => serde_json::from_value(Value::Null).map_err(|e| Error::new(e.to_string())),
    }
}

/// Use a capability this component requires: `call("catalog", "copies", json!(["north", "42"]))`.
pub fn call(capability: &str, method: &str, args: impl Serialize) -> Result {
    component("call", [("capability", capability)], method, args)
}

/// As [`call`], and the answer is read as what it is to be: [`Unread`], where it is only handed on.
///
/// ```ignore
/// let cover: Box<Unread> = call_as("cover.ui", "draw", [&book])?;
/// answer_with(r, &json!({ "title": book["title"], "cover": cover }))
/// ```
pub fn call_as<T: DeserializeOwned>(capability: &str, method: &str, args: impl Serialize) -> Result<T> {
    read(&asked_of("call", [("capability", capability)], method, args)?)
}

/// Asks another entrypoint of this component: itself and nobody else, in the version that is running. For one that puts much
/// together: what an entrypoint answers is remembered by itself, so where one part has changed, only that part is made again.
///
/// ```ignore
/// #[derive(Deserialize)]
/// struct Shelf { books: u32, drawn: Box<Unread> }
/// let shelf: Shelf = own("Shelf", "drawn", ["north"])?;
/// ```
///
/// What is read as [`Unread`] is not looked at here. Hand it on where this component wrote it itself, or where whoever gets it looks
/// at all of it, as the shell does with what is on a panel.
pub fn own<T: DeserializeOwned>(entrypoint: &str, method: &str, args: impl Serialize) -> Result<T> {
    read(&asked_of("own", [("entrypoint", entrypoint)], method, args)?)
}

/// Something another component registered with a capability.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// What the host knows it by.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The component that registered it.
    pub owner: String,
    /// The operation it was registered with, and the id it was given.
    pub operation: String,
    pub id: String,
    /// What was said with it.
    pub data: Value,
    /// Whether it named a handler that can be asked, with [`invoke_entry`].
    pub callable: bool,
    /// The release of that component which registered it. Where two run side by side, the one that
    /// whoever asks is given.
    #[serde(deserialize_with = "or_none")]
    pub release: Release,
}

/// The host says `null` where it doesn't know one.
fn or_none<'a, T: Deserialize<'a> + Default, D: serde::Deserializer<'a>>(said: D) -> std::result::Result<T, D::Error> {
    Option::deserialize(said).map(Option::unwrap_or_default)
}

/// A release of a component.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Release {
    /// The name it is published under, which need not be the one it is installed as.
    pub name: String,
    /// Which version of it.
    pub version: String,
}

/// What has been registered with a capability this component provides or requires.
pub fn entries(capability: &str, operation: &str) -> Result<Vec<Entry>> {
    registered(json!({ "op": "entries", "capability": capability, "operation": operation }))
}

/// As [`entries`], but only those where one property of what was said with them is this: `entries_where("desk.ui", "panel", "screen", "book")`.
/// Where many are registered and few are needed, the others are not even sent.
pub fn entries_where(capability: &str, operation: &str, property: &str, is: impl Into<Value>) -> Result<Vec<Entry>> {
    let is = is.into();
    let mut found = registered(json!({ "op": "entries", "capability": capability, "operation": operation, "where": property, "is": is }))?;
    // (An app on somebody's device may be older than this question, and sends them all.)
    found.retain(|entry| entry.data[property] == is);
    Ok(found)
}
/// (Read as what they are, and not as any JSON first: there may be many.)
fn registered(question: Value) -> Result<Vec<Entry>> {
    said(&asked(&question)?).map(Option::unwrap_or_default)
}

/// Call the component behind a registration made with a capability this component provides.
pub fn invoke_entry(capability: &str, entry: &Entry, method: &str, args: impl Serialize) -> Result {
    component("invokeEntry", [("capability", capability), ("ref", &entry.reference)], method, args)
}

/// As [`invoke_entry`], and the answer is read as what it is to be, as [`call_as`] does.
pub fn invoke_entry_as<T: DeserializeOwned>(capability: &str, entry: &Entry, method: &str, args: impl Serialize) -> Result<T> {
    read(&asked_of("invokeEntry", [("capability", capability), ("ref", &entry.reference)], method, args)?)
}

/// Hands on what this component was asked, all of it, to the one behind a registration, as its `method`. What that one says is the answer:
/// return this as it is. Neither is read here, which is for a component that only decides who answers.
///
/// ```ignore
/// ("Cover", "draw") => match entries("cover.ui", "drawing")?.first() {
///     Some(drawing) => hand_on(r, "cover.ui", drawing, "draw"),
///     None => refuse(404, "nobody draws covers"),
/// }
/// ```
pub fn hand_on(r: &Request, capability: &str, entry: &Entry, method: &str) -> Result {
    let answer = asked_of("invokeEntry", [("capability", capability), ("ref", &entry.reference)], method, &r.sent)?;
    if !answer.starts_with(b"{\"ok\":") {
        return told(&answer);
    }
    r.handed.replace(Some(answer));
    Ok(Value::Null)
}

/// Operate on a durable business entity of a kind this component implements.
pub fn entity(kind: &str, id: &str, method: &str, args: impl Serialize) -> Result {
    component("entity", [("kind", kind), ("id", id)], method, args)
}

/// During activation: perform one of a provider's operations. The runtime records the resulting
/// entry as this component's and removes it when this component leaves.
pub fn register(capability: &str, operation: &str, id: &str, data: Value, handler: Option<&str>) -> Result<()> {
    host(json!({ "op": "register", "capability": capability, "operation": operation, "id": id, "data": data, "handler": handler })).map(|_| ())
}

/// During activation: install another component as a child of this one. Its configuration may name a secret, or a system outside, only as this
/// component's own does: which there are for a component, the composition says.
pub fn install(name: &str, artifact: &str, config: Value) -> Result<()> {
    host(json!({ "op": "install", "name": name, "artifact": artifact, "config": config })).map(|_| ())
}

/// Record a business obligation: while any is held, a draining component keeps serving.
pub fn hold(id: &str) -> Result<()> {
    host(json!({ "op": "hold", "id": id })).map(|_| ())
}

/// What [`hold`] recorded is done with.
pub fn release(id: &str) -> Result<()> {
    host(json!({ "op": "release", "id": id })).map(|_| ())
}

/// Who this component is: app, scope, name, entry, artifact and its configuration. An instance only ever runs for one
/// component, installed once: this is asked for once, and stays as it is for as long as the instance is there.
pub fn info() -> &'static Value {
    static INFO: OnceLock<Value> = OnceLock::new();
    match INFO.get() {
        Some(known) => known,
        None => host(json!({ "op": "info" })).map_or(&Value::Null, |said| INFO.get_or_init(|| said)),
    }
}

/// The configuration that the composition gives this component.
pub fn config() -> &'static Value {
    &info()["config"]
}

/// The scope this component is installed in.
pub fn scope() -> String {
    text(&info()["scope"])
}

/// The name this component is installed under in its scope: what "$name" in its manifest
/// stands for. An artifact installed twice under two names is two components, and each
/// provides and serves under its own.
pub fn installed_as() -> String {
    let name = text(&info()["name"]);
    let own = name.rsplit('>').next().unwrap_or(&name);
    own.split('~').next().unwrap_or(own).to_string()
}

/// Who the request being handled is from, as the scope's identity component said where the
/// request entered: an account, a visitor. None when nobody is identified.
/// A caller cannot set it, so it is what a component checks before it shows or changes
/// something that belongs to someone.
pub fn subject() -> Option<String> {
    host(json!({ "op": "subject" })).ok().and_then(|v| v.as_str().map(str::to_string)).filter(|s| !s.is_empty())
}

/// Someone who is there, and whose own device showed who they are for the request being handled:
/// whoever something is done for, when `subject` names the one who does it.
pub struct Presented {
    /// What they agreed to has this id, and is good for one request.
    pub id: String,
    /// Their account, as the identity component they signed in with knows them.
    pub subject: String,
    /// The scope they signed in to. The host has checked that its people are this component's
    /// business: they are of its own scope, or of one it is given something from.
    pub known_in: String,
    /// The one request they agreed to: its scope, method, path and whole body.
    pub scope: String,
    pub method: String,
    pub path: String,
    pub body: Value,
    /// The names of the records their device showed ("{app}/{scope}/{kind}/{id}").
    pub records: Vec<String>,
}

/// Who showed who they are for this request. The host has checked it: that the account is
/// signed in on that device is the origin's word, and that they agreed to this request, and no
/// other, is the device's. None: nobody did. What they may have done to what is whose is for
/// the component to check, against its own records.
pub fn presented() -> Option<Presented> {
    let said = host(json!({ "op": "presented" })).ok().filter(|v| !v.is_null())?;
    Some(Presented {
        id: text(&said["id"]), subject: text(&said["subject"]), known_in: text(&said["scope"]), scope: text(&said["for"]["scope"]), method: text(&said["for"]["method"]), path: text(&said["for"]["path"]), body: said["for"]["body"].clone(),
        records: list(&said["records"]).iter().map(text).collect(),
    })
}

/// When the request is handled, in milliseconds since 1970: the same if it is run again.
pub fn now() -> u64 {
    host(json!({ "op": "now" })).ok().and_then(|v| v.as_u64()).unwrap_or(0)
}

const MINUTE: u64 = 60_000;
/// The same, at the start of its minute. Ask for this where a minute is near enough: what only
/// looks and asks for the exact time has to run for everybody who looks, and with this at most
/// once a minute for each thing it is asked.
pub fn minute() -> u64 {
    let at = host(json!({ "op": "now", "to": MINUTE })).ok().and_then(|v| v.as_u64()).unwrap_or(0);
    at - at % MINUTE
}

/// An id that nothing else has: the same if the request is run again.
pub fn uuid() -> String {
    host(json!({ "op": "uuid" })).map(|v| text(&v)).unwrap_or_default()
}

/// Something this component's manifest says it counts (`counts`) happened, `amount` times: a
/// book was lent, 3 came back. The host counts it once however often the request is
/// run, and not at all if the request comes to nothing; and it knows which versions of what is
/// being rolled out the person had. Only a change is counted, and not from within an entity.
pub fn count(name: &str, amount: u32) -> Result<()> {
    host(json!({ "op": "count", "name": name, "amount": amount })).map(|_| ())
}

/// Something happened that others are to hear of: `event("loan.returned", &loan, json!({ "book": book }))`. `kind` is what
/// it was, `key` what it was about: the same for all that happens to one thing. The host keeps it in the same step
/// in which the change is over: both are there or neither, and it is there once however often the request is run.
/// Two events may arrive in another order than they happened: where that matters, let the record count its own changes,
/// and say that number in `data`.
/// Whoever hears of it is told what is in `data`, and nothing else of this component's. Only in a change, and not from
/// within an entity. This does not wait for the host: what cannot be told so (no key, or more than 64 KB) ends the component later.
pub fn event(kind: &str, key: &str, data: Value) -> Result<()> {
    host(json!({ "op": "event", "kind": kind, "key": key, "data": data })).map(|_| ())
}

/// Has what is run after a record was changed (`after` of a kind, in the manifest) run once more, so many seconds after it is
/// over, or sooner if the record is changed before that. Only such a run can ask for it.
pub fn again(seconds: u32) -> Result<()> {
    host(json!({ "op": "again", "seconds": seconds })).map(|_| ())
}

/// The next number of a sequence this component's manifest names (`sequences`): the next
/// ticket's, say. The host keeps the one counter. No number is handed out twice. Where
/// the manifest lets an enrolled node hand them out while it is cut off, numbers from two places
/// do not say which came first, and some are never used.
pub fn sequence(name: &str) -> Result<u64> {
    host(json!({ "op": "sequence", "name": name })).and_then(|v| v.as_u64().ok_or_else(|| Error::new(format!("the host gave no number for \"{name}\""))))
}

/// An address with names in it, for the `path` of a button or of a system outside: `address("/authors/:author/books",
/// &[("author", "Ada/Bea")])?` is "/authors/Ada%2FBea/books", and the route "/authors/:author/books" is told "Ada/Bea". What
/// `format!` makes of the same is the address of something else.
///
/// After a "?" as well: "/books?by=:author". What is only known at the screen is left open: ("id", "{id}").
/// There is no address for something called "", "." or "..": that is refused (422), and so is a name that is not given.
pub fn address(path: &str, names: &[(&str, &str)]) -> Result<String> {
    let (mut whole, mut asks) = (String::new(), false);
    for piece in path.split_inclusive(['/', '?', '=', '&']) {
        let (part, end) = piece.split_at(piece.trim_end_matches(['/', '?', '=', '&']).len());
        match part.strip_prefix(':') {
            None => whole += part,
            Some(name) => match names.iter().find(|(one, _)| *one == name) {
                Some((_, said)) if asks || !matches!(*said, "" | "." | "..") => said.bytes().for_each(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'{' | b'}' => whole.push(b as char),
                    _ => whole += &format!("%{b:02X}"),
                }),
                Some((_, said)) => return refuse(422, format!("there is no address for something called \"{said}\"")),
                None => return refuse(422, format!("\"{path}\" needs \"{name}\"")),
            },
        }
        whole += end;
        asks |= end == "?";
    }
    Ok(whole)
}

/// Ask a system outside, one this application does not run: charge a card, book a parcel, send a
/// message. `system` is a name; where it is, and the key it is asked with, the composition says
/// (`"outside": { "<system>": { "url": "...", "key": { "$secret": "..." } } }`), and this
/// component is told neither. The answer is its `status` and `body`; a refusal is an error with
/// its status.
///
/// The host has written down the request this is for before any of it ran, and asks under a name
/// that follows from it: if whatever runs this dies, it is run again and the same question is
/// asked under the same name, so it is done once. If the system does not answer, this component
/// does not hear of it: it is run again later.
///
/// The code is the same wherever this component runs. Where the origin cannot be reached, or cannot reach the system itself, a server
/// in a building or a device asks, if it may. Then two errors say what became of it. [`Error::offline`]: it was certainly not
/// asked. [`Error::unknown`]: it was, and may have done it, so tell the person, and do not ask again by yourself.
pub fn outside(system: &str, path: &str, body: Value) -> Result {
    host(json!({ "op": "outside", "system": system, "path": path, "body": body }))
}

/// As [`outside`], for a question that changes nothing there. If nobody answers, this component
/// is told so (an error with status 504) and goes on with what it has: nobody asks again later. So a request that only looks may
/// use it too.
pub fn outside_look(system: &str, path: &str, body: Value) -> Result {
    host(json!({ "op": "outside", "system": system, "path": path, "body": body, "looks": true }))
}

/// As [`outside`], for a system that goes by the method (`"GET"`, `"POST"`, `"PUT"` or `"DELETE"`) and by the status it
/// answers with: `outside_http("PUT", "registry", "/config/orders", json!({ "compatibility": "FULL" }))`.
///
/// Take `outside` where something is to happen once and a refusal is an error, `outside_look` where a POST only asks, and this
/// one for everything that speaks of things by their address, as most systems do.
///
/// The answer is the `status` and the `body` of whatever the system said, a 404 or a 409 too. `GET` changes nothing, has no
/// body, and may be used by a request that only looks: if nobody answers it, this component is told so (504). With the
/// others it is as with `outside`: the same question is asked again under the same name until it is answered, which 408, 425, 429 and
/// 5xx are not. So the second `DELETE` may hear a 404, because the first one worked: both mean that it is gone.
///
/// What stands in the path is encoded (`/books/War%20and%20Peace`).
pub fn outside_http(method: &str, system: &str, path: &str, body: Value) -> Result {
    host(json!({ "op": "outside", "method": method, "system": system, "path": path, "body": body }))
}

/// As [`outside_http`], for a `"POST"` or a `"PUT"` that changes nothing there, because the system wants a body for a question:
/// `outside_http_look("POST", "registry", "/compatibility/orders", schema)`.
///
/// It is as with `GET`: a request that only looks may use it, it is asked twice at most, and if nobody answers, this component is told
/// so (504). appd cannot know whether something changes there, and believes this component. If something does, it happens as often
/// as somebody looks.
pub fn outside_http_look(method: &str, system: &str, path: &str, body: Value) -> Result {
    host(json!({ "op": "outside", "method": method, "system": system, "path": path, "body": body, "looks": true }))
}

/// A connection to a system outside that does not speak HTTP: a database, a broker. It is there for as long as this component
/// handles its request.
pub struct Line {
    line: i64,
    /// Where it goes to.
    pub at: String,
    /// Whom to sign in as there, if the composition says so, and in which way if it says that too: see [`Line::prove`].
    pub user: Option<String>,
    pub mechanism: Option<String>,
}

/// Connect to a system outside that speaks a protocol of its own. Where it is, the composition says
/// (`"outside": { "<system>": { "tcp": "log-1.example:9092", "tls": true } }`). `at` is empty, or another address that
/// the system named, as the members of a cluster do of each other: the composition says which are allowed
/// (`"hosts": ["*.example:9092"]`). It also says who signs in there, where somebody has to (`"user"`, `"password"`): this
/// component is told the name, and not the password.
///
/// What is said there is known to this component only. So a request that only looks may connect too, and is not to
/// change anything; and what a change says there is said again if the change has to be run again, unless this component
/// makes sure that it is not. Nobody can connect where the application is cut off: that is an error, as when nobody answers.
pub fn connect(system: &str, at: &str) -> Result<Line> {
    let line = host(json!({ "op": "connect", "system": system, "at": at }))?;
    let said = |what: &str| line[what].as_str().map(String::from);
    Ok(Line { line: int(&line["line"]), at: text(&line["at"]), user: said("user"), mechanism: said("mechanism") })
}

impl Line {
    /// Sends these bytes.
    pub fn send(&self, bytes: &[u8]) -> Result<()> {
        host(json!({ "op": "send", "line": self.line, "bytes": base64(bytes) })).map(|_| ())
    }
    /// Waits for so many bytes, for some seconds at most.
    pub fn read(&self, many: usize) -> Result<Vec<u8>> {
        let mut answer = asked(&json!({ "op": "read", "line": self.line, "many": many }))?;
        if answer.first() != Some(&0) {
            return told(&answer).and(Err(Error::new("the host sent no bytes")));
        }
        answer.remove(0);
        Ok(answer)
    }
    /// Signs in with a system that has both sides prove that they know the password: `by` SCRAM-SHA-256 or SCRAM-SHA-512. `hands` gives
    /// it what is said to it, as it wants to have that, and answers with what it says to it. The host works out the proof, and this
    /// component sees that.
    pub fn prove(&self, by: &str, mut hands: impl FnMut(&str) -> Result<String>) -> Result<()> {
        let proof = |said: &str| host(json!({ "op": "proof", "line": self.line, "by": by, "said": said }));
        let first = hands(&text(&proof("")?["say"]))?;
        let last = proof(&first)?;
        if hands(&text(&last["say"]))? != text(&last["expects"]) {
            return Err(Error::status(502, format!("{} does not know the password itself: it is not who it should be", self.at)));
        }
        Ok(())
    }
    /// Has the host tell the system the password itself, where it wants to be told that (PLAIN), over an encrypted connection only. All that the
    /// system hears until then is in the composition (`"says"`, beside `"user"` and `"password"`): each call sends the next message of it, and the
    /// answer to that is this component's to read. It is told no message, and has no say in any.
    ///
    /// Do it before anything else: once this component has sent something on a connection itself, no password is told there any more, and
    /// until the last of these messages is sent it can send nothing.
    pub fn password(&self) -> Result<()> {
        host(json!({ "op": "password", "line": self.line })).map(|_| ())
    }
}

/// Bytes as text (base64): JSON has none.
pub fn base64(bytes: &[u8]) -> String {
    let letter = |n: u32| match (n & 63) as u8 { n @ 0..=25 => b'A' + n, n @ 26..=51 => b'a' + n - 26, n @ 52..=61 => b'0' + n - 52, 62 => b'+', _ => b'/' } as char;
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let three = part.iter().enumerate().fold(0, |all, (i, byte)| all | (*byte as u32) << (16 - 8 * i));
        (0..4).for_each(|i| text.push(if i <= part.len() { letter(three >> (18 - 6 * i)) } else { '=' }));
    }
    text
}

/// What to do should the request being handled come to nothing after all, here or in any
/// component it goes on to: the host calls this component's `entrypoint` with `method` and
/// `args`, the last thing promised first, until it is done. Say it as soon as there is
/// something to undo, and in `args` what was done, by the name the other side gave it: the ids made here
/// are the same when the request is tried anew.
pub fn undo(entrypoint: &str, method: &str, args: Value) -> Result<()> {
    host(json!({ "op": "undo", "entrypoint": entrypoint, "method": method, "args": args })).map(|_| ())
}

/// A shell's tools (ADR 61), for the application's own assistant (ADR 64).
///
/// A component whose composition hands it a shell's tools (`"tools": ["desk.ui"]` in its
/// configuration) reads what that shell offers whoever its request is for, and uses one as
/// that person: the host checks the input against the tool's schema and asks the tool's own
/// route, with that person's rights and no others. Only a tool that looks. One that changes
/// something is the person's own to press: [`screens::offer`] is the button.
pub mod tools {
    use super::{entries, host, json, text, Error, Result, Value};

    /// A tool as its team registered it with the shell.
    pub struct Tool {
        /// What it is called, for [`look`].
        pub name: String,
        /// What it does and when to use it, said to a model.
        pub description: String,
        /// The JSON schema of what it takes.
        pub input: Value,
        /// It changes something: the person presses it themselves.
        pub acts: bool,
        /// Whose it is.
        pub team: String,
    }

    /// What `shell` ("desk.ui") offers whoever this request is for, by name.
    pub fn offered(shell: &str) -> Result<Vec<Tool>> {
        let mut all: Vec<Tool> = entries(shell, "tool")?.into_iter()
            .map(|e| Tool { name: e.id, description: text(&e.data["description"]), input: e.data["input"].clone(), acts: e.data["acts"] == json!(true), team: text(&e.data["team"]) })
            .collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(all)
    }

    /// Use a tool that looks, as the person: what its route answered. A refusal is an error
    /// with its status: the input does not fit (422), there is no such tool (404), the tool
    /// changes something or this component is not handed the shell's tools (403), or the
    /// route's own.
    pub fn look(shell: &str, name: &str, input: &Value) -> Result {
        let out = host(json!({ "op": "tool", "shell": shell, "name": name, "input": input }))?;
        match out["status"].as_u64().unwrap_or(200) as u16 {
            status if status >= 400 => {
                let error = &out["body"]["error"];
                let message = error["message"].as_str().map_or_else(|| format!("{name} was refused ({status})"), String::from);
                Err(Error { status: Some(status), message, ..Error::told(error) })
            }
            _ => Ok(out["body"].clone()),
        }
    }
}

/// The assistants that whoever this request is for let in (ADR 62 and 109), for them to see and to decide about.
///
/// Only for a component whose composition hands it that (`"assistants": true` in its configuration). The origin alone
/// knows: at a device that is cut off this is an error that says so ([`Error::offline`]).
pub mod assistants {
    use super::{host, json, list as each, text, Result};

    /// A program that somebody let in, to do things for them.
    pub struct Assistant {
        /// For [`cut_off`].
        pub id: String,
        /// What it calls itself. Anybody can call themselves so: who it is, is its address.
        pub name: String,
        pub address: String,
        /// The shell whose tools it uses ("desk").
        pub shell: String,
        /// It may change something with them, and not only look.
        pub acts: bool,
        /// When it was let in, when it came last (to about ten minutes), and when it has to ask again, however much it is
        /// used: in milliseconds since 1970.
        pub since: u64,
        pub used: u64,
        pub ends: u64,
    }

    /// Those that are let in now.
    pub fn list() -> Result<Vec<Assistant>> {
        Ok(each(&host(json!({ "op": "assistants" }))?).iter().map(|a| Assistant {
            id: text(&a["id"]), name: text(&a["name"]), address: text(&a["address"]), shell: text(&a["shell"]), acts: a["acts"] == json!(true),
            since: a["since"].as_u64().unwrap_or(0), used: a["used"].as_u64().unwrap_or(0), ends: a["ends"].as_u64().unwrap_or(0),
        }).collect())
    }

    /// One of them is let in no more, from this moment on. No: it was not.
    pub fn cut_off(id: &str) -> Result<bool> {
        Ok(host(json!({ "op": "cutOff", "id": id }))? == json!(true))
    }
}

/// Wait, as a slow outside system would make this component wait.
pub fn sleep(ms: u64) {
    let _ = host(json!({ "op": "sleep", "ms": ms }));
}

/// Write a line to the component's log.
pub fn log(message: impl Into<String>) {
    let _ = host(json!({ "op": "log", "message": message.into() }));
}

/// An entity's own durable state. It is there only while the entity handles a request (its kind is
/// "entity"): what anything else of a component wants kept, it gives to an entity ([`entity`]). There is no
/// error to look out for. What cannot be stored or read ends the component there, so it never goes on
/// as if it had been, and whoever called it is told why.
pub mod state {
    use super::{host, items, json, text, Value};

    /// What is kept under a key, if anything is.
    pub fn get(key: &str) -> Option<Value> {
        host(json!({ "op": "state.get", "key": key })).ok().filter(|v| !v.is_null())
    }
    /// Keep a value under a key, in place of what was there.
    pub fn put(key: &str, value: &Value) {
        let _ = host(json!({ "op": "state.put", "key": key, "value": value }));
    }
    /// Keep nothing under a key any more.
    pub fn delete(key: &str) {
        let _ = host(json!({ "op": "state.delete", "key": key }));
    }
    /// Everything that is kept under a key beginning with `prefix`, in the order of the keys.
    pub fn list(prefix: &str) -> Vec<(String, Value)> {
        host(json!({ "op": "state.list", "prefix": prefix })).map(items).unwrap_or_default()
            .into_iter().map(|mut e| (text(&e["key"]), e["value"].take())).collect()
    }
}

#[doc(hidden)]
pub fn __run(handler: fn(&Request) -> Result) {
    let mut input = vec![0u8; unsafe { abi::input_len() } as usize];
    if !input.is_empty() {
        unsafe { abi::input_read(input.as_mut_ptr()) };
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Asked {
        kind: String,
        entrypoint: String,
        entity: String,
        id: String,
        method: String,
        args: Option<Box<RawValue>>,
    }
    let Asked { kind, entrypoint, entity, id, method, args } = serde_json::from_slice(&input).unwrap_or_default();
    let target = match kind.as_str() {
        "activate" => kind.clone(),
        "entity" => format!("entity:{entity}"),
        _ => entrypoint.clone(),
    };
    let request = Request { kind, entrypoint, entity, id, method, target, sent: args, args: OnceCell::new(), handed: RefCell::new(None) };
    let said = handler(&request);
    if let (Ok(Value::Null), Some(answer)) = (&said, request.handed.take()) {
        return unsafe { abi::output(answer.as_ptr(), answer.len() as u32) };
    }
    let (word, response) = match said {
        Ok(value) => ("ok", value),
        Err(Error { message, status, fields, why }) => {
            let fields: serde_json::Map<String, Value> = fields.into_iter().map(|(part, reason)| (part, reason.into())).collect();
            let mut error = json!({ "message": message, "status": status });
            if let Some(why) = why {
                error["why"] = why.into();
            }
            if !fields.is_empty() {
                error["fields"] = fields.into();
            }
            ("error", error)
        }
    };
    let mut bytes = format!("{{\"{word}\":").into_bytes();
    if serde_json::to_writer(&mut bytes, &response).is_err() {
        bytes = b"{\"error\":{\"message\":\"unserializable response\"}".to_vec();
    }
    bytes.push(b'}');
    unsafe { abi::output(bytes.as_ptr(), bytes.len() as u32) };
}

/// Says what handles every request addressed to the component: a function that takes a [`Request`] and returns a
/// [`Result`]. It is the module's one export.
#[macro_export]
macro_rules! component {
    ($handler:path) => {
        #[no_mangle]
        pub extern "C" fn appd_handle() {
            $crate::__run($handler)
        }
    };
}

/// The answer to a request that a component has no handler for: 404.
pub fn unknown(request: &Request) -> Result {
    refuse(404, format!("no {} {}.{}", request.kind, if request.kind == "entity" { &request.entity } else { &request.entrypoint }, request.method))
}
