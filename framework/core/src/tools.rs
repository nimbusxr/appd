//! Tools offered to assistants (ADR 61), and how an assistant outside is let in (ADR 62).
//!
//! A tool is a route of a shell's scope, described: a component registers it with the shell,
//! the shell lists it, and this decides everything else, once, for every host:
//!
//!   * what an MCP message to `/{app}/{scope}/_mcp` is answered with, or which request it makes
//!     (`message`), and what that request's answer is, said to the assistant (`result`);
//!   * whether a token appd signed lets its bearer in (`access`), and onto which routes
//!     (`ways`, `strays`): only those a tool calls, and those of tools that act only with `act`;
//!   * the input a tool is given, against its schema (`check`);
//!   * the OAuth 2.1 sign-in that gives an assistant such a token: the client it says it is,
//!     the request, the code and PKCE, the tokens, the documents that describe them.
//!
//! Nothing here is random and nothing is kept: the host gives the ids and keeps whom somebody let
//! in (`assistants`), and nothing of an assistant that nobody has let in (`waiting`). The key tokens
//! are signed with is the host's secret `mcp/token-key`.
use crate::assistants::{long, Stays};
use crate::context::text;
use crate::data::{self, parts, Answer};
use crate::sign::sha256;
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use ts_rs::TS;

/// The versions of MCP spoken here, newest first.
pub const VERSIONS: [&str; 4] = ["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26"];
/// How long an access token lasts.
pub const ACCESS_SECONDS: u64 = 600;
/// The scopes: `read` uses tools that only read, `act` those that change something too.
pub const SCOPES: [&str; 2] = ["read", "act"];

/// A tool, as its shell lists it.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub method: String,
    pub path: String,
    pub input: Json,
    #[serde(default)]
    pub acts: bool,
}

// ---- schemas

/// Whether appd can check input against `schema`: an object whose properties are strings,
/// numbers, integers and booleans, with `required`, `enum`, lengths and bounds. A tool with any
/// other schema is not offered.
pub fn schema_ok(schema: &Value) -> Result<(), String> {
    let Some(top) = schema.as_object() else { return Err("the input is a JSON schema".into()) };
    if top.get("type") != Some(&json!("object")) {
        return Err("the input is an object".into());
    }
    for key in top.keys() {
        if !["type", "properties", "required", "additionalProperties", "description", "title"].contains(&key.as_str()) {
            return Err(format!("\"{key}\" is not checked here"));
        }
    }
    let properties = top.get("properties").and_then(Value::as_object).cloned().unwrap_or_default();
    for (name, p) in &properties {
        let Some(p) = p.as_object() else { return Err(format!("{name} is described by a schema")) };
        let kind = p.get("type").and_then(Value::as_str).unwrap_or("");
        if !["string", "number", "integer", "boolean"].contains(&kind) {
            return Err(format!("{name} is a string, a number, an integer or a boolean"));
        }
        for key in p.keys() {
            if !["type", "description", "title", "enum", "minLength", "maxLength", "minimum", "maximum"].contains(&key.as_str()) {
                return Err(format!("{name}: \"{key}\" is not checked here"));
            }
        }
    }
    for r in top.get("required").and_then(Value::as_array).cloned().unwrap_or_default() {
        if !r.as_str().is_some_and(|r| properties.contains_key(r)) {
            return Err(format!("{r} is required but not described"));
        }
    }
    Ok(())
}

/// What is wrong with `input` for `schema`, if anything. Properties it does not describe are
/// refused: a model that invents one is told so, rather than having it ignored.
pub fn check(schema: &Value, input: &Value) -> Result<(), String> {
    let Some(given) = input.as_object() else { return Err("the arguments are an object".into()) };
    let properties = schema["properties"].as_object().cloned().unwrap_or_default();
    for r in schema["required"].as_array().cloned().unwrap_or_default() {
        let r = r.as_str().unwrap_or("");
        if given.get(r).is_none_or(Value::is_null) {
            return Err(format!("{r} is required"));
        }
    }
    for (name, value) in given {
        let Some(p) = properties.get(name) else { return Err(format!("there is no argument \"{name}\"")) };
        if value.is_null() {
            continue;
        }
        let fits = match p["type"].as_str().unwrap_or("") {
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "integer" => value.is_i64() || value.is_u64(),
            _ => value.is_number(),
        };
        if !fits {
            return Err(format!("{name} is {}", p["type"].as_str().unwrap_or("")));
        }
        if let Some(allowed) = p["enum"].as_array() {
            if !allowed.contains(value) {
                return Err(format!("{name} is one of {}", Value::Array(allowed.clone())));
            }
        }
        if let Some(s) = value.as_str() {
            let n = s.chars().count() as u64;
            if p["minLength"].as_u64().is_some_and(|m| n < m) || p["maxLength"].as_u64().is_some_and(|m| n > m) {
                return Err(format!("{name} is too short or too long"));
            }
        }
        if let Some(x) = value.as_f64() {
            if p["minimum"].as_f64().is_some_and(|m| x < m) || p["maximum"].as_f64().is_some_and(|m| x > m) {
                return Err(format!("{name} is out of bounds"));
            }
        }
    }
    Ok(())
}

// ---- the request a tool makes

/// What a call of a tool asks of its scope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ToolCall {
    /// The JSON-RPC id of the call.
    pub id: Json,
    pub method: String,
    /// The path, with its query.
    pub path: String,
    pub body: Option<String>,
}

/// Text as a part of an address, or of a form.
pub(crate) fn encode(text: &str) -> String {
    text.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

/// The request a tool makes with `input`, which has been checked. An error says what of it can
/// stand in no address.
pub fn request_of(tool: &Tool, input: &Value, id: Json) -> Result<ToolCall, String> {
    let mut rest: Map<String, Value> = input.as_object().cloned().unwrap_or_default();
    rest.retain(|_, v| !v.is_null());
    let path: Vec<String> = tool.path.split('/').map(|part| match part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
        Some(name) => match rest.remove(name).map(|v| text(&v)).unwrap_or_default().as_str() {
            // Whoever reads an address takes these for nothing at all, or for the part before.
            none @ ("" | "." | "..") => Err(format!("{name} cannot be \"{none}\"")),
            said => Ok(encode(said)),
        },
        None => Ok(part.to_string()),
    }).collect::<Result<_, _>>()?;
    let mut path = path.join("/");
    let body = if tool.method == "GET" || tool.method == "DELETE" {
        let query: Vec<String> = rest.iter().map(|(k, v)| format!("{}={}", encode(k), encode(&text(v)))).collect();
        if !query.is_empty() {
            path = format!("{path}?{}", query.join("&"));
        }
        None
    } else {
        Some(Value::Object(rest).to_string())
    };
    Ok(ToolCall { id, method: tool.method.clone(), path, body })
}

/// Whether a token is one an assistant was given: a session is never three parts with dots. Whoever
/// sends one asks for the person who let them in, and is not that person.
pub fn assistants(token: &str) -> bool {
    token.split('.').count() == 3
}

/// Where a request made with an assistant's token may lead, or why nowhere.
#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
pub struct Led {
    /// The addresses of the tools it can be for ("/notes/{id}"). See [`strays`].
    pub ways: Vec<String>,
    pub refused: Option<String>,
}

/// By its address alone: only where one of the scope's tools goes, and where that tool acts, only with `act`.
pub fn ways(tools: &[Tool], scopes: &[String], method: &str, path: &str) -> Led {
    let refused = |why: String| Led { ways: vec![], refused: Some(why) };
    let Some(given) = parts(path) else { return refused("this address cannot be read".into()) };
    let there: Vec<&Tool> = tools.iter().filter(|tool| tool.method == method && leads(&tool.path, &given, None)).collect();
    let Some(first) = there.first() else { return refused("an assistant's token is good for the scope's tools, and this is none of them".into()) };
    let ways: Vec<String> = there.iter().filter(|tool| !tool.acts || scopes.iter().any(|s| s == "act")).map(|tool| tool.path.clone()).collect();
    if ways.is_empty() {
        return refused(format!("{} changes something: the person did not let this assistant do that", first.name));
    }
    Led { ways, refused: None }
}

/// Whether what is served at `route` is something that none of these tools leads to.
///
/// The address does not say. What goes into a tool's "/notes/{id}" is the assistant's to choose, and
/// "/notes/all" may be somebody else's, who offered it to no assistant. So what a tool leaves open of
/// its address, the route it comes to leaves open too.
pub fn strays(ways: &[String], route: &str, path: &str) -> bool {
    let given = parts(path).unwrap_or_default();
    !ways.iter().any(|way| leads(way, &given, Some(route)))
}

/// Whether an address is one of a tool's and, where it is known what is served there, whether that is.
fn leads(tool: &str, given: &[String], route: Option<&str>) -> bool {
    fn pieces(path: &str) -> Vec<&str> {
        path.split('/').filter(|part| !part.is_empty()).collect()
    }
    let (own, served) = (pieces(tool), route.map(pieces));
    own.len() == given.len() && own.iter().zip(given).enumerate().all(|(at, (own, given))| match own.starts_with('{') && own.ends_with('}') {
        // (A route that is shorter than the address is one of everything under it.)
        true => served.as_ref().and_then(|route| route.get(at)).is_none_or(|part| part.starts_with(':') || *part == "*"),
        false => own == given,
    })
}

// ---- MCP

/// What an MCP message comes to: an answer now, or a request to make first (`call`), whose
/// answer `result` turns into the reply.
#[derive(Debug, Default, Serialize, TS)]
pub struct McpStep {
    pub reply: Option<Answer>,
    pub call: Option<ToolCall>,
}

fn rpc(id: &Value, result: Value) -> Answer {
    Answer::json(200, &json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn rpc_error(id: &Value, code: i64, message: impl Into<String>) -> Answer {
    Answer::json(200, &json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } }))
}

/// How a tool is described to an assistant.
pub fn described(tool: &Tool) -> Value {
    json!({
        "name": tool.name,
        "description": tool.description,
        "inputSchema": tool.input,
        "annotations": { "readOnlyHint": !tool.acts, "destructiveHint": tool.acts, "idempotentHint": false, "openWorldHint": false },
    })
}

/// The tools an assistant is offered: those whose schema can be checked here.
pub fn offered(tools: &[Tool]) -> Vec<&Tool> {
    tools.iter().filter(|t| schema_ok(&t.input).is_ok()).collect()
}

/// One message to the MCP address. `version`: the `MCP-Protocol-Version` header, if sent.
/// `tools`: the scope's, for `tools/` methods. `scopes`: what the token lets its bearer do.
pub fn message(text: &str, version: Option<&str>, tools: Option<&[Tool]>, scopes: &[String], challenge: &str) -> McpStep {
    let reply = |a| McpStep { reply: Some(a), call: None };
    if let Some(v) = version {
        if !VERSIONS.contains(&v) {
            return reply(Answer::error(400, "BAD_VERSION", format!("MCP {v} is not spoken here: {}", VERSIONS.join(", "))));
        }
    }
    let Ok(message) = serde_json::from_str::<Value>(text) else { return reply(rpc_error(&Value::Null, -32700, "this is not JSON")) };
    if message.is_array() {
        return reply(rpc_error(&Value::Null, -32600, "one message at a time"));
    }
    let id = message["id"].clone();
    let method = message["method"].as_str().unwrap_or("");
    if message["jsonrpc"] != json!("2.0") || method.is_empty() {
        // A response, or nothing at all: there is nothing to answer.
        return reply(Answer { status: if id.is_null() { 202 } else { 400 }, content_type: "application/json".into(), body: String::new(), headers: BTreeMap::new() });
    }
    // A notification is heard, and not answered.
    if message.get("id").is_none() {
        return reply(Answer { status: 202, content_type: "application/json".into(), body: String::new(), headers: BTreeMap::new() });
    }
    let params = &message["params"];
    match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or("");
            let spoken = if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] };
            reply(rpc(&id, json!({
                "protocolVersion": spoken,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "appd", "version": "1.0.0" },
                "instructions": "These are the tools of one application, as the person who let you in. A tool that changes something says so: ask them first.",
            })))
        }
        "ping" => reply(rpc(&id, json!({}))),
        "tools/list" => reply(rpc(&id, json!({ "tools": offered(tools.unwrap_or(&[])).into_iter().map(described).collect::<Vec<_>>() }))),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let all = tools.unwrap_or(&[]);
            let Some(tool) = offered(all).into_iter().find(|t| t.name == name) else {
                return reply(rpc_error(&id, -32602, format!("there is no tool \"{name}\"")));
            };
            if tool.acts && !scopes.iter().any(|s| s == "act") {
                let mut refused = Answer::error(403, "INSUFFICIENT_SCOPE", format!("{name} changes something: the person did not let this assistant do that"));
                refused.headers.insert("www-authenticate".into(), format!("Bearer error=\"insufficient_scope\", scope=\"read act\", {challenge}"));
                return reply(refused);
            }
            let input = if params["arguments"].is_null() { json!({}) } else { params["arguments"].clone() };
            match check(&tool.input, &input).and_then(|()| request_of(tool, &input, id.clone())) {
                Err(wrong) => reply(rpc(&id, json!({ "content": [{ "type": "text", "text": wrong }], "isError": true }))),
                Ok(call) => McpStep { reply: None, call: Some(call) },
            }
        }
        _ => reply(rpc_error(&id, -32601, format!("{method} is not done here"))),
    }
}

/// A tool used by the person themselves, through their page or their app (WebMCP, Siri,
/// Gemini): the request it makes, or why it cannot. Their own session may do what they may.
#[derive(Debug, Default, Serialize, TS)]
pub struct Use {
    pub call: Option<ToolCall>,
    pub refused: Option<Answer>,
}

pub fn use_tool(tools: &[Tool], name: &str, input: &Value) -> Use {
    let Some(tool) = offered(tools).into_iter().find(|t| t.name == name) else {
        return Use { call: None, refused: Some(Answer::error(404, "NO_TOOL", format!("there is no tool \"{name}\""))) };
    };
    match check(&tool.input, input).and_then(|()| request_of(tool, input, Value::Null)) {
        Err(wrong) => Use { call: None, refused: Some(Answer::error(422, "BAD_INPUT", wrong)) },
        Ok(call) => Use { call: Some(call), refused: None },
    }
}

/// A tool the person pressed, where a component of the scope offered it to them (the
/// application's own assistant, ADR 64): the route of that scope which is told what came of it,
/// as the person, and what it is told. `tell` is that route's path, as the offer named it; None
/// where it names no route of the scope's components (the host's own doors begin with `_`).
pub fn told(tell: &str, tool: &str, input: &Value, status: u16, answer: &str) -> Option<ToolCall> {
    let plain = tell.len() <= 160 && tell.starts_with('/') && !tell.starts_with("/_") && !tell.contains("//") && !tell.split('/').any(|part| matches!(part, "." | ".."))
        && tell.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.' | '~'));
    if !plain {
        return None;
    }
    let said: Value = serde_json::from_str(answer).unwrap_or(Value::Null);
    Some(ToolCall { id: Value::Null, method: "POST".into(), path: tell.to_string(), body: Some(json!({ "tool": tool, "input": input, "status": status, "answer": said }).to_string()) })
}

/// What the request a tool made came to, as the assistant is told it.
pub fn result(id: &Value, status: u16, body: &str) -> Answer {
    let said: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    if status >= 400 {
        let why = said["error"]["message"].as_str().map(String::from).unwrap_or_else(|| if body.is_empty() { format!("refused ({status})") } else { body.to_string() });
        return rpc(id, json!({ "content": [{ "type": "text", "text": why }], "isError": true }));
    }
    let structured = if said.is_object() { said.clone() } else { json!({ "result": said }) };
    rpc(id, json!({ "content": [{ "type": "text", "text": structured.to_string() }], "structuredContent": structured, "isError": false }))
}

// ---- tokens

type HmacSha256 = Hmac<sha2::Sha256>;

pub(crate) fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

pub(crate) fn unb64url(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(text).ok()
}

fn mac(key: &str, what: &str) -> Option<HmacSha256> {
    if key.len() < 32 {
        return None;
    }
    let mut m = HmacSha256::new_from_slice(key.as_bytes()).ok()?;
    m.update(what.as_bytes());
    Some(m)
}

/// The signature of this text. None: the key is too short to sign with.
pub(crate) fn signed(key: &str, what: &str) -> Option<String> {
    Some(b64url(&mac(key, what)?.finalize().into_bytes()))
}

/// Whether this is the signature of that text.
pub(crate) fn is_signed(key: &str, what: &str, signature: &str) -> bool {
    mac(key, what).zip(unb64url(signature)).is_some_and(|(m, signature)| m.verify_slice(&signature).is_ok())
}

/// What a token is given for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Grant {
    /// The grant's id: what the person cuts off, and what every token of it names.
    pub grant: String,
    pub subject: String,
    pub client: String,
    pub scopes: Vec<String>,
    /// The MCP address it is for.
    pub resource: String,
}

/// An access token for `grant`, signed with `key`, good for so many `seconds`. `jti`: an id of its own, from the host.
pub fn sign_token(key: &str, issuer: &str, grant: &Grant, jti: &str, seconds: u64, now_ms: u64) -> Option<String> {
    let now = now_ms / 1000;
    let header = b64url(br#"{"alg":"HS256","typ":"at+jwt"}"#);
    let claims = b64url(json!({
        "iss": issuer, "sub": grant.subject, "aud": grant.resource, "client_id": grant.client, "scope": grant.scopes.join(" "),
        "grant": grant.grant, "jti": jti, "iat": now, "exp": now + seconds,
    }).to_string().as_bytes());
    Some(format!("{header}.{claims}.{}", signed(key, &format!("{header}.{claims}"))?))
}

/// Who a token is from and what it may do, or why it is not believed.
#[derive(Debug, Default, Serialize, TS)]
pub struct Admitted {
    pub grant: Option<Grant>,
    /// 401, with the challenge that says where to be let in.
    pub refused: Option<Answer>,
}

/// The `WWW-Authenticate` parameters that say where an assistant is let in.
pub fn challenge(metadata: &str) -> String {
    format!("resource_metadata=\"{metadata}\"")
}

/// Whether `authorization` carries a token appd signed for `resource`, still good at `now_ms`.
pub fn access(authorization: Option<&str>, key: &str, issuer: &str, resource: &str, metadata: &str, now_ms: u64) -> Admitted {
    let refuse = |error: Option<&str>, why: &str| {
        let mut a = Answer::error(401, "UNAUTHORIZED", why);
        let said = match error {
            Some(e) => format!("Bearer error=\"{e}\", scope=\"read act\", {}", challenge(metadata)),
            None => format!("Bearer scope=\"read act\", {}", challenge(metadata)),
        };
        a.headers.insert("www-authenticate".into(), said);
        Admitted { grant: None, refused: Some(a) }
    };
    let token = authorization.and_then(|a| a.split_once(' ')).filter(|(s, _)| s.eq_ignore_ascii_case("bearer")).map(|(_, t)| t.trim()).unwrap_or("");
    if token.is_empty() {
        return refuse(None, "an assistant is let in by the person first: see the resource metadata");
    }
    let parts: Vec<&str> = token.split('.').collect();
    let Some(m) = mac(key, token.rsplit_once('.').map_or("", |(said, _)| said)) else { return refuse(Some("invalid_token"), "this application lets no assistant in") };
    if parts.len() != 3 {
        return refuse(Some("invalid_token"), "this is not a token of ours");
    }
    let header: Value = unb64url(parts[0]).and_then(|h| serde_json::from_slice(&h).ok()).unwrap_or(Value::Null);
    // Only this key signs tokens, and only access tokens: a `typ` of JWT is one too.
    if header["alg"] != json!("HS256") || !(header["typ"].is_null() || header["typ"] == json!("at+jwt") || header["typ"] == json!("JWT")) {
        return refuse(Some("invalid_token"), "this is not a token of ours");
    }
    if !unb64url(parts[2]).is_some_and(|signature| m.verify_slice(&signature).is_ok()) {
        return refuse(Some("invalid_token"), "this is not a token of ours");
    }
    let claims: Value = unb64url(parts[1]).and_then(|c| serde_json::from_slice(&c).ok()).unwrap_or(Value::Null);
    let now = now_ms / 1000;
    let audience_fits = claims["aud"] == json!(resource) || claims["aud"].as_array().is_some_and(|a| a.contains(&json!(resource)));
    if claims["iss"] != json!(issuer) || !audience_fits {
        return refuse(Some("invalid_token"), "this token is for somewhere else");
    }
    if !claims["exp"].as_u64().is_some_and(|exp| exp > now) || claims["iat"].as_u64().is_some_and(|iat| iat > now + 60) {
        return refuse(Some("invalid_token"), "this token has expired");
    }
    let scopes: Vec<String> = claims["scope"].as_str().unwrap_or("").split(' ').filter(|s| SCOPES.contains(s)).map(String::from).collect();
    let subject = claims["sub"].as_str().unwrap_or("");
    if subject.is_empty() || !scopes.iter().any(|s| s == "read") {
        return refuse(Some("invalid_token"), "this token lets its bearer do nothing");
    }
    Admitted {
        grant: Some(Grant { grant: claims["grant"].as_str().unwrap_or("").into(), subject: subject.into(), client: claims["client_id"].as_str().unwrap_or("").into(), scopes, resource: resource.into() }),
        refused: None,
    }
}

// ---- the sign-in

/// What a client says it is, in its Client ID Metadata Document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Client {
    pub id: String,
    pub name: String,
    pub redirects: Vec<String>,
}

/// Whether `id` may be a client's id: an HTTPS address with a path, nothing in it to hide
/// where it goes. On a host started for development (`dev`), plain HTTP to this machine too.
pub fn client_url(id: &str, dev: bool) -> Result<(), String> {
    let rest = if let Some(r) = id.strip_prefix("https://") { r } else if let (true, Some(r)) = (dev, id.strip_prefix("http://")) {
        let host = r.split(['/', ':']).next().unwrap_or("");
        if !(host == "localhost" || host.ends_with(".localhost") || host == "127.0.0.1") {
            return Err("a client's id is an https address".into());
        }
        r
    } else {
        return Err("a client's id is an https address".into());
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if host.is_empty() || host.contains('@') || path.is_empty() || id.contains('#') || path.split('/').any(|s| s == "." || s == "..") || id.len() > 512 {
        return Err("a client's id is an https address with a path, and no user, fragment or dots".into());
    }
    Ok(())
}

/// The client a fetched document describes, if it is that client's.
pub fn client_of(id: &str, document: &Value) -> Result<Client, String> {
    if document["client_id"] != json!(id) {
        return Err("the client's document is for another client".into());
    }
    let name = document["client_name"].as_str().unwrap_or("").trim().to_string();
    let redirects: Vec<String> = document["redirect_uris"].as_array().cloned().unwrap_or_default().iter().filter_map(|r| r.as_str().map(String::from)).collect();
    if name.is_empty() || redirects.is_empty() {
        return Err("the client's document names it and where it may be sent back to".into());
    }
    if document["token_endpoint_auth_method"].as_str().is_some_and(|m| m != "none") {
        return Err("a client here has no secret: its token_endpoint_auth_method is none".into());
    }
    Ok(Client { id: id.into(), name: name.chars().take(80).collect(), redirects })
}

/// An authorization request, checked, waiting for the person.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Pending {
    pub client: Client,
    pub redirect: String,
    pub state: Option<String>,
    pub challenge: String,
    pub scopes: Vec<String>,
    pub resource: String,
}

/// What an authorization request comes to: one to show the person, or an error. Where the
/// redirect is known to be the client's, the error goes back there; otherwise it is shown.
#[derive(Debug, Default, Serialize, TS)]
pub struct Authorizing {
    pub pending: Option<Pending>,
    /// Where to send the browser with the error.
    pub back: Option<String>,
    /// The error, shown here.
    pub shown: Option<String>,
}

/// The query of a URL, decoded.
pub fn query_of(query: &str) -> BTreeMap<String, String> {
    data::query_of(query.trim_start_matches('?'))
}

/// `redirect` with these parameters added to its query.
pub fn redirect_with(redirect: &str, params: &[(&str, &str)]) -> String {
    let added: Vec<String> = params.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect();
    let join = if redirect.contains('?') { '&' } else { '?' };
    format!("{redirect}{join}{}", added.join("&"))
}

/// An authorization request (`query`) from `client`, for one of this application's MCP
/// addresses (`resources`).
pub fn authorize(query: &BTreeMap<String, String>, client: &Client, issuer: &str, resources: &[String]) -> Authorizing {
    let get = |k: &str| query.get(k).cloned().unwrap_or_default();
    let redirect = get("redirect_uri");
    if !client.redirects.contains(&redirect) {
        return Authorizing { shown: Some("the address to send you back to is not one this assistant named".into()), ..Default::default() };
    }
    let state = query.get("state").cloned();
    let back = |error: &str, why: &str| {
        let mut p = vec![("error", error), ("error_description", why), ("iss", issuer)];
        if let Some(s) = &state {
            p.push(("state", s));
        }
        Authorizing { back: Some(redirect_with(&redirect, &p)), ..Default::default() }
    };
    if get("response_type") != "code" {
        return back("unsupported_response_type", "only code");
    }
    let challenge = get("code_challenge");
    if get("code_challenge_method") != "S256" || challenge.len() != 43 || unb64url(&challenge).is_none() {
        return back("invalid_request", "PKCE with S256 is required");
    }
    let resource = get("resource");
    if !resources.contains(&resource) {
        return back("invalid_target", "the resource is one of this application's MCP addresses");
    }
    let asked: Vec<String> = get("scope").split(' ').filter(|s| !s.is_empty()).map(String::from).collect();
    if asked.iter().any(|s| !SCOPES.contains(&s.as_str())) {
        return back("invalid_scope", "the scopes are read and act");
    }
    let mut scopes = vec!["read".to_string()];
    if asked.iter().any(|s| s == "act") || asked.is_empty() {
        scopes.push("act".into());
    }
    Authorizing { pending: Some(Pending { client: client.clone(), redirect, state, challenge, scopes, resource }), ..Default::default() }
}

/// What an assistant asked for, while the person decides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Waiting {
    /// Its own, from the host: with one of these somebody lets an assistant in once.
    pub id: String,
    pub app: String,
    pub scope: String,
    pub pending: Pending,
    /// How long it stays, if they allow it: they are told, and it is what they are told.
    pub stays: Stays,
    /// Until when the person may answer.
    pub until: u64,
}

/// It goes with the page and comes back with the answer, signed. Anybody can ask, so nothing is kept of whoever only
/// does. It is signed as something other than a token, and neither is taken for the other.
pub fn waiting(key: &str, waiting: &Waiting) -> Option<String> {
    let said = b64url(serde_json::to_string(waiting).ok()?.as_bytes());
    Some(format!("{said}.{}", signed(key, &format!("waiting.{said}"))?))
}

/// What came back, if it is as it was sent out for this application, and in time.
pub fn waited(key: &str, app: &str, token: &str, now_ms: u64) -> Option<Waiting> {
    let (said, signature) = token.split_once('.')?;
    let waiting: Waiting = serde_json::from_slice(&unb64url(said)?).ok()?;
    (is_signed(key, &format!("waiting.{said}"), signature) && waiting.app == app && now_ms < waiting.until).then_some(waiting)
}

/// Whether `verifier` is the one `challenge` was made from (PKCE, S256).
pub fn pkce(verifier: &str, challenge: &str) -> bool {
    let fits = (43..=128).contains(&verifier.len()) && verifier.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b));
    fits && b64url(&sha256(verifier.as_bytes())) == challenge
}

/// The protected resource's metadata (RFC 9728).
pub fn resource_metadata(resource: &str, issuer: &str, name: &str) -> Value {
    json!({ "resource": resource, "authorization_servers": [issuer], "scopes_supported": SCOPES, "bearer_methods_supported": ["header"], "resource_name": name })
}

/// The authorization server's metadata (RFC 8414).
pub fn server_metadata(issuer: &str) -> Value {
    json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/_oauth/authorize"),
        "token_endpoint": format!("{issuer}/_oauth/token"),
        "revocation_endpoint": format!("{issuer}/_oauth/revoke"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "scopes_supported": SCOPES,
        "client_id_metadata_document_supported": true,
        "authorization_response_iss_parameter_supported": true,
    })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// The page where the person lets an assistant in. It is the application's own address, so it
/// reads the session the application's page keeps there, and sends it with the person's answer: no
/// cookie, so no other site can answer for them.
pub fn consent_page(pending: &Pending, stays: Stays, request: &str, brand: &str, app: &str, scope: &str, acting: &[String]) -> Answer {
    // Where someone signs in is the shell whose tools are asked for: what the request is for
    // (".../_mcp/{shell}") names it, and its own address is where its screens start.
    let shell = format!("/{app}/{scope}/{}", escape(pending.resource.trim_end_matches('/').rsplit('/').next().unwrap_or("")));
    let host = pending.redirect.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("");
    let acts = if pending.scopes.iter().any(|s| s == "act") && !acting.is_empty() {
        format!("<p>It will also be able to do these for you, asking you first:</p><ul>{}</ul>", acting.iter().map(|t| format!("<li>{}</li>", escape(t))).collect::<String>())
    } else {
        "<p>It will only be able to look things up.</p>".into()
    };
    let body = format!(r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Let {name} in</title>
<style>body{{font:17px/1.5 system-ui,sans-serif;max-width:32rem;margin:10vh auto;padding:0 20px;color:#111}}h1{{font-size:28px;line-height:1.15}}button{{font:inherit;padding:12px 20px;border-radius:8px;border:0;background:#111;color:#fff;margin-right:8px}}button.no{{background:#eee;color:#111}}.quiet{{color:#555;font-size:15px}}</style></head>
<body><h1>Let {name} use {brand} for you?</h1>
<p class="quiet">It will send you back to <b>{host}</b>.</p>
<p>It will be able to use {brand}'s tools as you.</p>{acts}
<p class="quiet">This ends after {ends}, or once it has not come for {keep}.</p>
<p id="who" class="quiet"></p>
<form id="f"><button id="allow" type="submit">Allow</button><button class="no" id="deny" type="button">Don't allow</button></form>
<script>{{
const key = Object.keys(localStorage).find(k => k.startsWith("appd:{app}/{scope}/") && k.endsWith(":session"));
const session = key ? localStorage.getItem(key) : "";
const who = document.getElementById("who"), allow = document.getElementById("allow");
if (!session) {{ who.innerHTML = 'Sign in to {brand} first, then come back to this page: <a href="{shell}">sign in</a>.'; allow.disabled = true; }}
const answer = async (allowed) => {{
  const r = await fetch("/{app}/_oauth/authorize", {{ method: "POST", headers: {{ "content-type": "application/json", authorization: "Bearer " + session }}, body: JSON.stringify({{ request: "{request}", allow: allowed }}) }});
  const said = await r.json().catch(() => ({{}}));
  if (said.redirect) location.assign(said.redirect); else who.textContent = (said.error && said.error.message) || "That did not work.";
}};
document.getElementById("f").addEventListener("submit", (e) => {{ e.preventDefault(); answer(true); }});
document.getElementById("deny").addEventListener("click", () => answer(false));
addEventListener("storage", () => location.reload());
}}</script></body></html>"#, name = escape(&pending.client.name), brand = escape(brand), host = escape(host), acts = acts, ends = long(stays.ends), keep = long(stays.keep), app = escape(app), scope = escape(scope), request = escape(request));
    let mut headers = BTreeMap::new();
    headers.insert("content-security-policy".into(), "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'".into());
    headers.insert("x-frame-options".into(), "DENY".into());
    headers.insert("cache-control".into(), "no-store".into());
    headers.insert("referrer-policy".into(), "no-referrer".into());
    Answer { status: 200, content_type: "text/html; charset=utf-8".into(), body, headers }
}

/// The page that says an authorization request cannot go on, and why.
pub fn refusal_page(why: &str) -> Answer {
    let mut headers = BTreeMap::new();
    headers.insert("content-security-policy".into(), "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'".into());
    Answer { status: 400, content_type: "text/html; charset=utf-8".into(), body: format!("<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>This cannot go on</title></head><body style=\"font:17px system-ui;max-width:32rem;margin:10vh auto;padding:0 20px\"><h1>This cannot go on</h1><p>{}</p></body></html>", escape(why)), headers }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_pressed_tool_tells_is_a_route_of_the_scope_and_nothing_else() {
        let told_to = |tell: &str| told(tell, "call_for_assistance", &json!({ "sku": "boots" }), 200, r#"{"id":"c1"}"#);
        let call = told_to("/assistant/offers/0193-ab").unwrap();
        assert_eq!((call.method.as_str(), call.path.as_str()), ("POST", "/assistant/offers/0193-ab"));
        assert_eq!(serde_json::from_str::<Value>(&call.body.unwrap()).unwrap(), json!({ "tool": "call_for_assistance", "input": { "sku": "boots" }, "status": 200, "answer": { "id": "c1" } }));
        for not_a_route in ["", "assistant", "/_tools/shop/x", "/_mcp/shop", "/a//b", "/a/../b", "/a?b=1", "/a b", "https://elsewhere.example/a"] {
            assert!(told_to(not_a_route).is_none(), "{not_a_route}");
        }
    }

    const KEY: &str = "a-test-key-that-is-long-enough-to-sign-with";
    const ISS: &str = "http://appd.localhost/hartwell";
    const RES: &str = "http://appd.localhost/hartwell/ecommerce/_mcp";

    fn tools() -> Vec<Tool> {
        vec![
            Tool { name: "store_stock".into(), description: "d".into(), method: "GET".into(), path: "/inventory/{store}/{sku}".into(), acts: false,
                input: json!({ "type": "object", "properties": { "store": { "type": "string", "minLength": 1 }, "sku": { "type": "string" } }, "required": ["store", "sku"] }) },
            Tool { name: "call_for_assistance".into(), description: "d".into(), method: "POST".into(), path: "/assist".into(), acts: true,
                input: json!({ "type": "object", "properties": { "store": { "type": "string" }, "sku": { "type": "string" } }, "required": ["store", "sku"] }) },
        ]
    }

    fn grant(scopes: &[&str]) -> Grant {
        Grant { grant: "g1".into(), subject: "cus_ada".into(), client: "https://claude.example/client".into(), scopes: scopes.iter().map(|s| s.to_string()).collect(), resource: RES.into() }
    }

    #[test]
    fn a_token_is_good_for_its_address_until_it_expires() {
        let t = sign_token(KEY, ISS, &grant(&["read", "act"]), "j1", ACCESS_SECONDS, 1_000_000).unwrap();
        let auth = format!("Bearer {t}");
        assert_eq!(access(Some(&auth), KEY, ISS, RES, "m", 1_000_000).grant.unwrap().subject, "cus_ada");
        assert!(access(Some(&auth), KEY, ISS, "http://appd.localhost/hartwell/store-001/_mcp", "m", 1_000_000).refused.is_some());
        assert!(access(Some(&auth), KEY, ISS, RES, "m", 1_000_000 + ACCESS_SECONDS * 1000).refused.is_some());
        assert!(access(Some(&auth), "another-key-that-is-long-enough-to-sign-with", ISS, RES, "m", 1_000_000).refused.is_some());
        let refused = access(None, KEY, ISS, RES, "https://x/.well-known/oauth-protected-resource", 0).refused.unwrap();
        assert!(refused.headers["www-authenticate"].contains("resource_metadata=\"https://x/.well-known/oauth-protected-resource\""));
    }

    #[test]
    fn a_token_signed_with_none_is_no_token() {
        let claims = b64url(json!({ "iss": ISS, "sub": "x", "aud": RES, "scope": "read act", "exp": u64::MAX }).to_string().as_bytes());
        let forged = format!("{}.{claims}.", b64url(br#"{"alg":"none"}"#));
        assert!(access(Some(&format!("Bearer {forged}")), KEY, ISS, RES, "m", 0).refused.is_some());
    }

    #[test]
    fn input_is_checked_and_becomes_the_route() {
        let t = &tools()[0];
        assert!(check(&t.input, &json!({ "store": "store-001" })).is_err());
        assert!(check(&t.input, &json!({ "store": "", "sku": "boots" })).is_err());
        assert!(check(&t.input, &json!({ "store": "store-001", "sku": "boots", "extra": 1 })).is_err());
        let call = request_of(t, &json!({ "store": "store-001", "sku": "a/b" }), json!(1)).unwrap();
        assert_eq!(call.path, "/inventory/store-001/a%2Fb");
        assert_eq!(request_of(&tools()[1], &json!({ "store": "s", "sku": "boots" }), json!(2)).unwrap().body.unwrap(), r#"{"sku":"boots","store":"s"}"#);
        // Sent as an address, "/inventory/../boots" is "/boots".
        for none in ["", ".", ".."] {
            assert!(request_of(t, &json!({ "store": none, "sku": "boots" }), json!(1)).unwrap_err().starts_with("store cannot be"), "{none:?}");
        }
        assert_eq!(request_of(t, &json!({ "store": "...", "sku": "%2e%2e" }), json!(1)).unwrap().path, "/inventory/.../%252e%252e");
    }

    #[test]
    fn a_token_reaches_only_the_routes_of_tools() {
        let read = vec!["read".to_string()];
        let both = vec!["read".to_string(), "act".to_string()];
        let refused = |scopes: &[String], method: &str, path: &str| ways(&tools(), scopes, method, path).refused;
        assert_eq!(ways(&tools(), &read, "GET", "/inventory/store-001/boots"), Led { ways: vec!["/inventory/{store}/{sku}".into()], refused: None });
        assert!(refused(&read, "PUT", "/inventory/store-001/boots").is_some());
        // However it is written, an address is as long here as it is for whoever finds its route.
        assert!(refused(&read, "GET", "/%69nventory/store-001/a%2Fb").is_none());
        assert!(refused(&read, "GET", "/inventory%2Fstore-001/boots").is_some());
        assert!(refused(&read, "GET", "/inventory/store-001/boots/past").is_some());
        assert!(refused(&read, "GET", "/inventory/store-001/%zz").is_some());
        assert!(refused(&both, "GET", "/orders").is_some());
        assert!(refused(&read, "POST", "/assist").unwrap().contains("changes something"));
        assert!(refused(&both, "POST", "/assist").is_none());
    }

    #[test]
    fn what_a_tool_leaves_open_leads_only_to_what_is_open_there() {
        let strays = |way: &str, route: &str, path: &str| strays(&[way.to_string()], route, path);
        assert!(!strays("/orders/{id}", "/orders/:id", "/orders/all"));
        // Somebody else serves exactly that, or whatever is under it.
        assert!(strays("/orders/{id}", "/orders/all", "/orders/all"));
        assert!(strays("/orders/{id}", "/orders/all/*", "/orders/%61ll"));
        assert!(strays("/orders/{id}/{what}", "/orders/:id/notes", "/orders/7/notes"));
        // It is not where the tool leads at all.
        assert!(strays("/orders/{id}", "/orders", "/orders/"));
        assert!(strays("/orders/{id}", "/:any", "/people"));
        // A tool may well say more than the route it is for.
        assert!(!strays("/orders/{id}/cancel", "/orders/:id/:what", "/orders/7/cancel"));
        assert!(!strays("/site/{section}/{page}", "/site/*", "/site/help/returns"));
        // Each is what it is, and one of them is enough.
        let two = ["/orders/{id}".to_string(), "/orders/all".to_string()];
        assert!(!super::strays(&two, "/orders/all", "/orders/all"));
        assert!(super::strays(&two[..1], "/orders/all", "/orders/all"));
        assert!(super::strays(&[], "/orders/:id", "/orders/7"));
    }

    #[test]
    fn mcp_lists_and_calls_and_refuses_acting_without_act() {
        let list = message(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, None, Some(&tools()), &["read".into()], "c");
        assert!(list.reply.unwrap().body.contains("call_for_assistance"));
        let call = message(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"call_for_assistance","arguments":{"store":"s","sku":"b"}}}"#, None, Some(&tools()), &["read".into()], "c");
        assert_eq!(call.reply.unwrap().status, 403);
        let call = message(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"store_stock","arguments":{"store":"store-001","sku":"boots"}}}"#, None, Some(&tools()), &["read".into()], "c");
        assert_eq!(call.call.unwrap().path, "/inventory/store-001/boots");
        assert_eq!(message(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, None, None, &[], "c").reply.unwrap().status, 202);
        assert_eq!(message("{}", Some("1999-01-01"), None, &[], "c").reply.unwrap().status, 400);
    }

    #[test]
    fn the_sign_in_needs_pkce_and_the_clients_own_address() {
        let client = Client { id: "https://claude.example/client".into(), name: "Claude".into(), redirects: vec!["https://claude.example/back".into()] };
        let verifier = "a".repeat(43);
        let challenge = b64url(&sha256(verifier.as_bytes()));
        let mut q: BTreeMap<String, String> = [("response_type", "code"), ("client_id", client.id.as_str()), ("redirect_uri", "https://claude.example/back"), ("code_challenge", challenge.as_str()), ("code_challenge_method", "S256"), ("resource", RES), ("state", "s1"), ("scope", "read")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let pending = authorize(&q, &client, ISS, &[RES.into()]).pending.unwrap();
        assert_eq!(pending.scopes, vec!["read"]);
        q.insert("redirect_uri".into(), "https://evil.example/".into());
        assert!(authorize(&q, &client, ISS, &[RES.into()]).shown.is_some());
    }

    #[test]
    fn what_an_assistant_asked_for_comes_back_as_it_was_and_in_time() {
        let client = Client { id: "https://assistant.example/client.json".into(), name: "Assistant".into(), redirects: vec!["https://assistant.example/back".into()] };
        let pending = Pending { client, redirect: "https://assistant.example/back".into(), state: Some("s".into()), challenge: "c".into(), scopes: vec!["read".into()], resource: RES.into() };
        let asked = Waiting { id: "w1".into(), app: "library".into(), scope: "main".into(), pending, stays: Stays { keep: 1, ends: 2 }, until: 10_000 };
        let sent = waiting(KEY, &asked).unwrap();
        assert_eq!(waited(KEY, "library", &sent, 9_999), Some(asked.clone()));
        assert_eq!(waited(KEY, "library", &sent, 10_000), None, "too late");
        assert_eq!(waited(KEY, "archive", &sent, 1), None, "another application's");
        assert_eq!(waited("another-key-that-is-long-enough-to-sign-with", "library", &sent, 1), None, "signed by somebody else");
        // Somebody who changes what is asked for, and leaves the signature.
        let more = Waiting { pending: Pending { scopes: vec!["read".into(), "act".into()], ..asked.pending.clone() }, ..asked.clone() };
        let forged = format!("{}.{}", waiting(KEY, &more).unwrap().split_once('.').unwrap().0, sent.split_once('.').unwrap().1);
        assert_eq!(waited(KEY, "library", &forged, 1), None);
        // An access token is not one of these, nor the other way round, though one key signs both.
        let token = sign_token(KEY, ISS, &grant(&["read"]), "j1", ACCESS_SECONDS, 0).unwrap();
        assert_eq!(waited(KEY, "library", &token, 1), None);
        for one in [sent.clone(), format!("waiting.{sent}")] {
            assert!(access(Some(&format!("Bearer {one}")), KEY, ISS, RES, "m", 1).grant.is_none(), "{one}");
        }
        for nothing in ["", ".", "a.b", "a.b.c"] {
            assert_eq!(waited(KEY, "library", nothing, 1), None, "{nothing}");
        }
    }

    #[test]
    fn a_client_id_is_an_https_address() {
        assert!(client_url("https://claude.example/client.json", false).is_ok());
        assert!(client_url("http://claude.example/client.json", false).is_err());
        assert!(client_url("http://assistant.localhost:8086/client.json", true).is_ok());
        assert!(client_url("http://claude.example/client.json", true).is_err());
        assert!(client_url("https://user@claude.example/x", false).is_err());
        assert!(client_url("https://claude.example", false).is_err());
    }
}
