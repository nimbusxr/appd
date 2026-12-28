//! How a refusal is said, so that `kubectl` prints what it would print of any cluster.
use crate::kinds::Kind;
use appd::*;

/// What is wrong with a field: which, what kind of wrong, and in words.
pub struct Cause {
    pub field: String,
    pub reason: &'static str,
    pub message: String,
}
impl Cause {
    pub fn required(field: impl Into<String>, message: &str) -> Cause {
        Cause { field: field.into(), reason: "FieldValueRequired", message: format!("Required value{}{message}", if message.is_empty() { "" } else { ": " }) }
    }
    pub fn invalid(field: impl Into<String>, value: &Value, message: impl AsRef<str>) -> Cause {
        Cause { field: field.into(), reason: "FieldValueInvalid", message: format!("Invalid value: {value}: {}", message.as_ref()) }
    }
    pub fn unsupported(field: impl Into<String>, value: &Value, of: &[&str]) -> Cause {
        Cause { field: field.into(), reason: "FieldValueNotSupported", message: format!("Unsupported value: {value}: supported values: {}", of.iter().map(|one| format!("\"{one}\"")).collect::<Vec<_>>().join(", ")) }
    }
}

/// A refusal on its way from the record to whoever asked. It is the `Status` of the Kubernetes API.
pub type Refused<T> = core::result::Result<T, Value>;

fn status(code: u16, reason: &str, message: impl Into<String>, details: Value) -> Value {
    json!({ "kind": "Status", "apiVersion": "v1", "metadata": {}, "status": "Failure", "message": message.into(), "reason": reason, "details": details, "code": code })
}
fn of(kind: &Kind, name: &str) -> Value {
    json!({ "name": name, "group": kind.group, "kind": kind.plural })
}
pub fn not_there(kind: &Kind, name: &str) -> Value {
    status(404, "NotFound", format!("{} not found", kind.one(name)), of(kind, name))
}
pub fn already_there(kind: &Kind, name: &str) -> Value {
    status(409, "AlreadyExists", format!("{} already exists", kind.one(name)), of(kind, name))
}
pub fn changed_since(kind: &Kind, name: &str) -> Value {
    status(409, "Conflict", format!("Operation cannot be fulfilled on {}: the object has been modified; please apply your changes to the latest version and try again", kind.one(name)), of(kind, name))
}
pub fn conflict(kind: &Kind, name: &str, why: &str) -> Value {
    status(409, "Conflict", format!("Operation cannot be fulfilled on {}: {why}", kind.one(name)), of(kind, name))
}
pub fn forbidden(kind: &Kind, name: &str, why: &str) -> Value {
    status(403, "Forbidden", format!("{} is forbidden: {why}", kind.one(name)), of(kind, name))
}
pub fn invalid(kind: &Kind, name: &str, causes: Vec<Cause>) -> Value {
    let group = if kind.group.is_empty() { String::new() } else { format!(".{}", kind.group) };
    let all: Vec<String> = causes.iter().map(|c| format!("{}: {}", c.field, c.message)).collect();
    let said = if let [one] = &all[..] { one.clone() } else { format!("[{}]", all.join(", ")) };
    let causes: Vec<Value> = causes.into_iter().map(|c| json!({ "reason": c.reason, "message": c.message, "field": c.field })).collect();
    status(422, "Invalid", format!("{}{group} \"{name}\" is invalid: {said}", kind.kind), json!({ "name": name, "group": kind.group, "kind": kind.kind, "causes": causes }))
}
pub fn bad_request(message: impl Into<String>) -> Value {
    status(400, "BadRequest", message, json!({}))
}
pub fn expired(message: impl Into<String>) -> Value {
    status(410, "Expired", message, json!({}))
}
pub fn no_such_address() -> Value {
    status(404, "NotFound", "the server could not find the requested resource", json!({}))
}
pub fn not_allowed() -> Value {
    status(405, "MethodNotAllowed", "the server does not allow this method on the requested resource", json!({}))
}
pub fn unsupported_media(message: impl Into<String>) -> Value {
    status(415, "UnsupportedMediaType", message, json!({}))
}

/// The answer to whoever asked over HTTP.
pub fn told(refusal: Value) -> Result {
    respond(refusal["code"].as_u64().unwrap_or(500) as u16, refusal)
}
/// The error for whoever asked from another component.
pub fn raised(refusal: Value) -> Error {
    Error::status(refusal["code"].as_u64().unwrap_or(500) as u16, text(&refusal["message"]))
}
