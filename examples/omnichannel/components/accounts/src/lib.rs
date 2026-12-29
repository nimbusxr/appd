//! Accounts: who people are. The login team's component.
//!
//! It provides the capability `identity`, which makes it the scope's identity component: the
//! router asks it whose session a request carries (`resolve`) before anything else sees the
//! request, and believes nothing the request says about itself. Everyone else learns who is
//! asking from the host (`appd::subject()`), never from a caller.
//!
//! A subject is an opaque id: `acct_…` for someone with an account, `vis_…` for a visitor who
//! has not signed in (a shell asks for one, so that a visitor can fill a bag). Nothing is
//! stored under a name, an email or a token: an account is found by the SHA-256 of what the
//! provider calls somebody, a session by the SHA-256 of its token.
//!
//! Customers sign in at a provider outside, on its page (provider.rs), and this shop has no
//! password of theirs: none is typed into it, sent to it or kept by it. Whoever comes from there
//! for the first time has an account from then on. Whose it is says the provider's own name for
//! them (`iss` and `sub`) and never their email, which may be somebody else's one day.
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
//! nobody without a session reach anything there except the routes marked open. They have a badge
//! and a PIN, for they sign in with no connection too, where no provider can be asked.
//!
//! Configuration:
//! - `kind`: "customer" by default, or "staff".
//! - `people`, who have an account from the start: staff on a store's rota, `{ id, login, name, salt, hash }`,
//!   or the customers of a demonstration, `{ id, login, name, sub }`. A person may also have a `keyHash`,
//!   the SHA-256 of a standing token for a program that acts as them (a test, a script that stocks the
//!   shelves). No PIN or token is ever written down here as it is: the configuration goes to every
//!   device this component is embedded on, and `hash.mjs` makes what goes in it.
//! - `provider`, where customers sign in: `issuer`, `client` (what it calls this shop), `authorize` (the address of
//!   its page), and `token` and `keys`, two paths of the system `outside.provider`, which has the key to it.
//! - `secret`, 32 characters of chance or more, of which each try to sign in is made: a secret of the origin's.
mod provider;

use hmac::Hmac;
use appd::*;
use sha2::{Digest, Sha256};

component!(handle);

/// How many times a PIN is hashed. A handheld, where components are interpreted, takes a second over it. What
/// guessing one costs whoever has the hashes, and why it is no more, is in docs/limitations.md.
const ROUNDS: u32 = 60_000;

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

fn hash(pin: &str, salt: &str) -> String {
    let mut out = [0u8; 32];
    let _ = pbkdf2::pbkdf2::<Hmac<Sha256>>(pin.as_bytes(), salt.as_bytes(), ROUNDS, &mut out);
    hex(&out)
}

/// Whether two hashes are the same, in a time that says nothing about where they differ.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && !a.is_empty() && a.bytes().zip(b.bytes()).fold(0, |all, (x, y)| all | (x ^ y)) == 0
}

/// Whether this is the person's PIN. Where there is no such person the work is done all
/// the same: how long the answer takes says nothing about who works here.
fn opens(pin: &str, person: Option<&Value>) -> bool {
    let kept = person.unwrap_or(&Value::Null);
    same(&hash(pin, &text(&kept["salt"])), &text(&kept["hash"]))
}

fn staff() -> bool {
    text(&config()["kind"]) == "staff"
}

fn configured() -> Vec<Value> {
    list(&config()["people"])
}

/// What others may know of an account.
fn public(account: &Value) -> Value {
    json!({ "id": account["id"], "name": account["name"], "login": account["login"], "kind": if staff() { "staff" } else { "customer" } })
}

fn on_account(r: &Request) -> Result {
    match r.method.as_str() {
        "get" => {}
        // Whoever comes from the provider, for the first time or again: they are called what it calls them by now.
        "arrives" => {
            let mut account = r.arg(0).clone();
            account["since"] = state::get("account").map_or(json!(now()), |before| before["since"].clone());
            state::put("account", &account);
        }
        _ => return unknown(r),
    }
    Ok(state::get("account").unwrap_or(Value::Null))
}

/// Which account somebody has whom the provider knows. The first one that is asked for it stays theirs.
fn on_login(r: &Request) -> Result {
    match r.method.as_str() {
        "claim" => {
            let theirs = state::get("account").unwrap_or(r.arg(0).clone());
            state::put("account", &theirs);
            Ok(theirs)
        }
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

/// Staff, with a badge and a PIN.
fn on_shift(body: &Value) -> Result {
    let badge = text(&body["login"]);
    let person = configured().into_iter().find(|p| text(&p["login"]) == badge.trim());
    if !opens(&text(&body["password"]), person.as_ref()) {
        return refuse(401, "that badge and PIN do not match");
    }
    created(signed_in(&person.unwrap_or_default(), &body["session"])?)
}

/// A customer, back from the provider.
fn arrives(body: &Value) -> Result {
    let Some(me) = subject() else { return refuse(401, "start a session first") };
    let who = provider::arrived(&body["came"], &me)?;
    let account = match configured().into_iter().find(|p| p["sub"] == who["sub"]) {
        Some(person) => person,
        None => {
            let id = text(&entity("login", &key_of(&format!("{}\n{}", text(&who["iss"]), text(&who["sub"]))), "claim", json!([fresh("acct")]))?);
            // (An address that the provider does not say they can read may be anybody's.)
            let login = if who["email_verified"] == true { text(&who["email"]) } else { String::new() };
            let name = [text(&who["name"]), text(&who["preferred_username"]), login.split('@').next().unwrap_or_default().to_string(), "Customer".into()];
            let name = name.iter().map(|name| name.trim()).find(|name| !name.is_empty()).unwrap_or_default();
            entity("account", &id, "arrives", json!([{ "id": id, "login": login, "name": name }]))?
        }
    };
    created(signed_in(&account, &body["session"])?)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:account", _) => on_account(r),
        ("entity:login", _) => on_login(r),
        ("entity:session", _) => on_session(r),
        ("entity:try", _) => provider::on_try(r),
        ("entity:keys", _) => provider::on_keys(r),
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
        // The login team's screen's: the address where a customer signs in, for whoever looks at it.
        ("Identity", "way") => match subject() {
            Some(me) if !staff() => provider::way(&me),
            _ => refuse(403, "customers sign in there, once they have a session"),
        },
        // Anyone's: what may be known of a subject. Nothing of a visitor.
        ("Identity", "profile") => {
            let id = text(r.arg(0));
            if id.starts_with("vis_") || id.is_empty() {
                return Ok(Value::Null);
            }
            let found = account(&id)?;
            Ok(if found.is_null() { Value::Null } else { public(&found) })
        }
        ("SignIn", _) if staff() => on_shift(&r.http().body),
        ("SignIn", _) => arrives(&r.http().body),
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
