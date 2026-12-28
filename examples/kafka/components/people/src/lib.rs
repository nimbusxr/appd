//! Who people are here, and in which groups: as the composition says it. A company that has a sign-in of its own already puts a component in this place that goes by that, and nothing else changes:
//! the others ask for `identity`, and know an id, a name and groups.
//!
//! Configuration: `people`, each by what they sign in as, with their `name`, a `password` (best the name of a secret) and the `groups` they are in. A program has a `key` in the place of the
//! password, or besides: what it sends along each time.
//!
//! Nobody without a session gets to anything here but the way to sign in. Who is taken out of the composition is nobody from then on, whatever session they have. A session is kept by the
//! SHA-256 of its token, for 30 days since it began.
use appd::*;
use sha2::{Digest, Sha256};

component!(handle);

/// So many may be wrong within a minute. Then nobody signs in by this name until it is over, not with the right password either.
const GUESSES: i64 = 5;
const MINUTE: i64 = 60_000;

fn handle(request: &Request) -> Result {
    match request.target() {
        ("Identity", "resolve") => Ok(json!({ "subject": whose(&text(request.arg(0)))?, "closed": true })),
        ("Identity", "profile") => Ok(about(&text(request.arg(0)))),
        ("Identity", "visitor") => refuse(403, "Sign in first"),
        ("SignIn", _) => sign_in(&request.http().body),
        ("SignOut", _) => { end(&request.http().body["session"])?; ok(json!({ "token": "" })) }
        ("Me", _) => ok(about(&subject().unwrap_or_default())),
        ("entity:session", "get") => Ok(json!(state::get("subject"))),
        ("entity:session", "start") => { state::put("subject", request.arg(0)); Ok(Value::Null) }
        ("entity:session", "end") => { state::delete("subject"); Ok(Value::Null) }
        // How many there were in the minute that began with the first.
        ("entity:guesses", "another") => {
            let (now, known) = (int(request.arg(0)), state::get("guesses").unwrap_or_default());
            let guesses = if now - int(&known["since"]) < MINUTE { json!({ "since": known["since"], "many": int(&known["many"]) + 1 }) } else { json!({ "since": now, "many": 1 }) };
            state::put("guesses", &guesses);
            Ok(guesses["many"].clone())
        }
        ("entity:guesses", "right") => { state::delete("guesses"); Ok(Value::Null) }
        _ => unknown(request),
    }
}

fn hash(of: &str) -> String { Sha256::digest(of.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect() }
/// Compared by their hashes: how long that takes says nothing about how much of it was right.
fn same(said: &str, is: &Value) -> bool { is.as_str().is_some_and(|is| !is.is_empty() && hash(is) == hash(said)) }

fn people() -> Map<String, Value> { config()["people"].as_object().cloned().unwrap_or_default() }
fn about(id: &str) -> Value { people().get(id).map_or(Value::Null, |person| json!({ "id": id, "name": person["name"].as_str().unwrap_or(id), "groups": list(&person["groups"]) })) }

/// Who has this session, or this key.
fn whose(token: &str) -> Result {
    if token.is_empty() { return Ok(Value::Null); }
    let people = people();
    if let Some((id, _)) = people.iter().find(|(_, person)| same(token, &person["key"])) { return Ok(json!(id)); }
    let subject = entity("session", &hash(token), "get", json!([]))?;
    Ok(if people.contains_key(&text(&subject)) { subject } else { Value::Null })
}

fn sign_in(body: &Value) -> Result {
    let (login, password) = (text(&body["login"]).trim().to_lowercase(), text(&body["password"]));
    // (By a name that nobody has it goes the same way, and nobody finds out who there is.)
    let guesses = hash(&login);
    if int(&entity("guesses", &guesses, "another", json!([now()]))?) > GUESSES { return refuse(429, format!("There were {GUESSES} wrong passwords for \"{login}\" within a minute. Try again when it is over")); }
    let Some(id) = people().into_iter().find(|(id, person)| id.to_lowercase() == login && same(&password, &person["password"])).map(|(id, _)| id) else { return refuse(401, "That name and password do not match") };
    entity("guesses", &guesses, "right", json!([]))?;
    end(&body["session"])?;
    let token = format!("{}{}", uuid(), uuid()).replace('-', "");
    entity("session", &hash(&token), "start", json!([id]))?;
    created(json!({ "token": token, "account": about(&id) }))
}
fn end(session: &Value) -> Result { match session.as_str().filter(|token| !token.is_empty()) { Some(token) => entity("session", &hash(token), "end", json!([])), None => Ok(Value::Null) } }
