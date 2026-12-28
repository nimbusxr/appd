//! Accounts: who people are. The login team's component.
//!
//! It provides the capability `identity`, which makes it the scope's identity component: the
//! router asks it whose session a request carries (`resolve`) before anything else sees the
//! request, and believes nothing the request says about itself. Everyone else learns who is
//! asking from the host (`appd::subject()`), never from a caller.
//!
//! A subject is an opaque id: `acct_…` for someone with an account, `vis_…` for a visitor who
//! has not signed in (a shell asks for one, so that a visitor can fill a bag). Nothing is
//! stored under a name, an email or a token: an account is found by the SHA-256 of its login,
//! a session by the SHA-256 of its token.
//!
//! Nothing is stored for a visitor either. Most people who open a page only look, and so does every program that reads
//! the web: a record for each would never be asked for again. A visitor's token says by itself whose it is. The id is
//! made of the token's hash, so whoever has the token is that visitor, and nobody gets from the id to the token.
//!
//! Signing in turns a visitor into an account. Components that keep something for visitors
//! register with `on-sign-in` and are told `{ from, to }`, so the bag someone filled before
//! signing in is theirs afterwards; this component knows nothing about bags.
//!
//! Installed in a store's scope with `{ "kind": "staff" }` it is the staff's sign-in instead:
//! the same component, another scope, other people. A staff scope is closed: the router lets
//! nobody without a session reach anything there except the routes marked open.
//!
//! Configuration: `kind` ("customer" by default, or "staff"), and `people`, accounts that
//! exist from the start, each `{ id, login, name, salt, hash }`: staff on a store's rota,
//! or the customers of a demonstration. A person may also have a `keyHash`, the SHA-256
//! of a standing token for a program that acts as them (a test, a script that stocks the
//! shelves). No password, PIN or token is ever written down here as it is: the configuration
//! goes to every device this component is embedded on, and `hash.mjs` makes what goes in it.
//! `rounds` is how many times a password is hashed (600,000 unless it says otherwise). A phone,
//! where components are interpreted, takes nine seconds over that many: a scope whose people sign
//! in there says fewer, and what is given up is written in docs/limitations.md.
use hmac::Hmac;
use appd::*;
use sha2::{Digest, Sha256};

component!(handle);

const TAKEN: &str = "there is already an account with that email";

/// How many times a password is hashed, which is what guessing one costs whoever has the hashes:
/// as often as OWASP asks for with this function, or as the configuration says. It is kept beside
/// the hash of each account made here, so it can change.
fn rounds(kept: &Value) -> u32 {
    kept.as_u64().or(config()["rounds"].as_u64()).and_then(|n| u32::try_from(n).ok()).unwrap_or(600_000)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The name something is stored under: never the login or the token itself.
fn key_of(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))[..40].to_string()
}

/// What a visitor's token begins with.
const VISITOR: &str = "visitor-";

/// Somebody's secret: 244 bits of chance.
fn secret() -> String {
    format!("{}{}", uuid().replace('-', ""), uuid().replace('-', ""))
}

/// Which visitor a token is of, if it is a visitor's.
fn visitor(token: &str) -> Option<String> {
    let of = token.strip_prefix(VISITOR)?;
    (of.len() == 64 && of.bytes().all(|b| b.is_ascii_hexdigit())).then(|| format!("vis_{}", &key_of(token)[..32]))
}

fn fresh(prefix: &str) -> String {
    format!("{prefix}_{}", &uuid().replace('-', "")[..16])
}

fn hash(password: &str, salt: &str, rounds: u32) -> String {
    let mut out = [0u8; 32];
    let _ = pbkdf2::pbkdf2::<Hmac<Sha256>>(password.as_bytes(), salt.as_bytes(), rounds, &mut out);
    hex(&out)
}

/// Whether two hashes are the same, in a time that says nothing about where they differ.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && !a.is_empty() && a.bytes().zip(b.bytes()).fold(0, |all, (x, y)| all | (x ^ y)) == 0
}

/// Whether this is the account's password. Where there is no such account the work is done all
/// the same: how long the answer takes says nothing about who has one.
fn opens(password: &str, account: Option<&Value>) -> bool {
    let kept = account.unwrap_or(&Value::Null);
    same(&hash(password, &text(&kept["salt"]), rounds(&kept["rounds"])), &text(&kept["hash"]))
}

fn staff() -> bool {
    text(&config()["kind"]) == "staff"
}

fn configured() -> Vec<Value> {
    list(&config()["people"])
}

fn login_of(body: &Value) -> String {
    text(&body["login"]).trim().to_lowercase()
}

/// What others may know of an account.
fn public(account: &Value) -> Value {
    json!({ "id": account["id"], "name": account["name"], "login": account["login"], "kind": if staff() { "staff" } else { "customer" } })
}

fn on_account(r: &Request) -> Result {
    match r.method.as_str() {
        "get" => Ok(state::get("account").unwrap_or(Value::Null)),
        "create" => {
            if state::get("account").is_some() {
                return refuse(409, TAKEN).at("login", TAKEN);
            }
            state::put("account", r.arg(0));
            Ok(r.arg(0).clone())
        }
        _ => unknown(r),
    }
}

fn on_login(r: &Request) -> Result {
    match r.method.as_str() {
        "get" => Ok(state::get("account").unwrap_or(Value::Null)),
        // The first to claim a login has it.
        "claim" => match state::get("account") {
            Some(taken) => Ok(json!({ "account": taken, "claimed": false })),
            None => {
                state::put("account", r.arg(0));
                Ok(json!({ "account": r.arg(0), "claimed": true }))
            }
        },
        _ => unknown(r),
    }
}

fn on_session(r: &Request) -> Result {
    match r.method.as_str() {
        "get" => Ok(state::get("session").unwrap_or(Value::Null)),
        "start" => {
            state::put("session", r.arg(0));
            Ok(r.arg(0).clone())
        }
        "end" => {
            state::delete("session");
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}

/// An account by its id: a stored one, or one of the configured people.
fn account(id: &str) -> Result {
    if let Some(person) = configured().into_iter().find(|p| text(&p["id"]) == id) {
        return Ok(person);
    }
    entity("account", id, "get", json!([]))
}

fn start(subject: &str) -> Result<String> {
    let token = secret();
    entity("session", &key_of(&token), "start", json!([{ "subject": subject, "at": now() }]))?;
    Ok(token)
}

/// A session is over. Of a visitor's there is nothing to end.
fn end(token: &str) -> Result {
    if token.is_empty() || visitor(token).is_some() {
        return Ok(Value::Null);
    }
    entity("session", &key_of(token), "end", json!([]))
}

/// A session for an account, in place of the one the request came with. Whoever keeps
/// something for visitors hears that this visitor is now that account.
fn signed_in(account: &Value, old: &Value) -> Result {
    let to = text(&account["id"]);
    if let Some(from) = subject().filter(|s| s.starts_with("vis_")) {
        for listener in entries("identity", "on-sign-in")? {
            // A listener that fails keeps nobody from signing in.
            let _ = invoke_entry("identity", &listener, "signedIn", json!([{ "from": from, "to": to }]));
        }
    }
    end(&text(old))?;
    Ok(json!({ "token": start(&to)?, "account": public(account) }))
}

fn sign_up(body: &Value) -> Result {
    let (login, name, password) = (login_of(body), text(&body["name"]).trim().to_string(), text(&body["password"]));
    if staff() {
        return refuse(403, "staff accounts are made by the store, not here");
    }
    // Whatever is wrong is said at once, each at its field; and in one line, the first of it.
    let wrong = [
        ("login", !login.contains('@') || login.len() < 5, "enter an email address"),
        ("name", name.is_empty(), "enter your name"),
        ("password", password.chars().count() < 8, "choose a password of at least 8 characters"),
    ];
    let mut wrong = wrong.iter().filter(|(_, wrong, _)| *wrong).map(|(part, _, reason)| (*part, *reason)).peekable();
    if let Some((_, first)) = wrong.peek().copied() {
        return wrong.fold(refuse(422, first), |refusal, (part, reason)| refusal.at(part, reason));
    }
    let taken = || refuse(409, TAKEN).at("login", TAKEN);
    if configured().iter().any(|p| text(&p["login"]).to_lowercase() == login) {
        return taken();
    }
    let claim = entity("login", &key_of(&login), "claim", json!([fresh("acct")]))?;
    let id = text(&claim["account"]);
    // (Where a server died in the middle of this, the login may be claimed for an account that was never made: whoever comes then makes it.)
    if claim["claimed"] != json!(true) && !entity("account", &id, "get", json!([]))?.is_null() {
        return taken();
    }
    let (salt, rounds) = (uuid(), rounds(&Value::Null));
    let account = entity("account", &id, "create", json!([{ "id": id, "login": login, "name": name, "salt": salt, "hash": hash(&password, &salt, rounds), "rounds": rounds, "since": now() }]))?;
    created(signed_in(&account, &body["session"])?)
}

fn sign_in(body: &Value) -> Result {
    let (login, password) = (login_of(body), text(&body["password"]));
    let found = match configured().into_iter().find(|p| text(&p["login"]).to_lowercase() == login) {
        Some(person) => Some(person),
        None => {
            let id = text(&entity("login", &key_of(&login), "get", json!([]))?);
            if id.is_empty() { None } else { Some(entity("account", &id, "get", json!([]))?) }
        }
    };
    match found.filter(|account| !account.is_null()) {
        Some(account) if opens(&password, Some(&account)) => created(signed_in(&account, &body["session"])?),
        // With an account the password was wrong, and that took its time already.
        account => {
            if account.is_none() {
                opens(&password, None);
            }
            refuse(401, if staff() { "that badge and PIN do not match" } else { "that email and password do not match" })
        }
    }
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:account", _) => on_account(r),
        ("entity:login", _) => on_login(r),
        ("entity:session", _) => on_session(r),
        // The router's question: whose session is this, and may someone without one come in?
        // A store's staff scope is closed: nobody reaches anything there but the way to sign in.
        ("Identity", "resolve") => {
            let token = text(r.arg(0));
            // A configured person may have a key: a standing token, for a program that acts as them.
            let subject = match configured().into_iter().find(|p| !token.is_empty() && same(&text(&p["keyHash"]), &hex(&Sha256::digest(token.as_bytes())))) {
                Some(person) => person["id"].clone(),
                None if token.is_empty() => Value::Null,
                None if visitor(&token).is_some() => json!(visitor(&token)),
                None => entity("session", &key_of(&token), "get", json!([]))?["subject"].clone(),
            };
            Ok(json!({ "subject": subject, "closed": staff() }))
        }
        // A shell's: a token for someone who has not signed in, to be somebody with from now on.
        ("Identity", "visitor") => {
            if staff() {
                return refuse(403, "staff sign in");
            }
            let token = format!("{VISITOR}{}", secret());
            Ok(json!({ "subject": visitor(&token), "token": token }))
        }
        // Anyone's: what may be known of a subject. Nothing of a visitor.
        ("Identity", "profile") => {
            let id = text(r.arg(0));
            if id.starts_with("vis_") || id.is_empty() {
                return Ok(Value::Null);
            }
            let found = account(&id)?;
            Ok(if found.is_null() { Value::Null } else { public(&found) })
        }
        ("SignUp", _) => sign_up(&r.http().body),
        ("SignIn", _) => sign_in(&r.http().body),
        ("SignOut", _) => {
            end(&text(&r.http().body["session"]))?;
            ok(json!({ "token": "" }))
        }
        ("Me", _) => match subject() {
            Some(me) if !me.starts_with("vis_") => ok(public(&account(&me)?)),
            _ => refuse(401, "nobody is signed in"),
        },
        _ => unknown(r),
    }
}
