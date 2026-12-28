//! Says who people are, greets them, and has a book they sign. A session is the name of whose it is, so that a test
//! sees who somebody was taken for. It refuses a "stranger", and a "guest" once they said goodbye. And it breaks down when it
//! is asked about some: about those its configuration names (`over`) each time, and about a "hiccup" once, knowing them from
//! then on. Whoever has no session is nobody, or, where its configuration says `visitors`, somebody new whose name begins with "visitor".
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:asked", _) => {
            let before = state::get("before").is_some();
            state::put("before", &json!(true));
            Ok(json!(before))
        }
        ("entity:guest", "leave") => {
            state::put("left", &json!(true));
            Ok(json!("goodbye"))
        }
        ("entity:guest", _) => Ok(json!(state::get("left").is_some())),
        ("entity:book", method) => {
            let mut signed = state::get("signed").map(|v| list(&v)).unwrap_or_default();
            if method == "sign" {
                signed.push(r.arg(0).clone());
                state::put("signed", &json!(signed));
            }
            Ok(json!(signed))
        }
        ("Who", "resolve") => {
            let session = text(r.arg(0));
            if list(&config()["over"]).contains(&json!(session)) || (session.starts_with("hiccup") && entity("asked", &session, "note", json!([]))? != true) {
                panic!("it breaks down over this one");
            }
            if session.starts_with("stranger") || (session.starts_with("guest") && entity("guest", &session, "left", json!([]))? == true) {
                return refuse(404, "nobody here has this session");
            }
            Ok(json!({ "subject": if session.is_empty() { Value::Null } else { json!(session) }, "closed": config()["visitors"] != true }))
        }
        ("Who", "visitor") => {
            let new = format!("visitor-{}", uuid());
            Ok(json!({ "subject": new, "token": new }))
        }
        ("Greet", _) => ok(json!({ "hello": subject() })),
        // A card, of which it asks itself for what is written on it.
        ("Card", _) => ok(json!({ "written": own::<Value>("Pen", "write", ["Welcome"])? })),
        ("Pen", _) => Ok(json!({ "words": format!("{}, {}", text(r.arg(0)), subject().unwrap_or_default()), "signed": entity("book", "one", "all", json!([]))? })),
        ("Leave", _) => ok(json!({ "said": entity("guest", &subject().unwrap_or_default(), "leave", json!([]))? })),
        ("Read", _) => ok(json!({ "signed": entity("book", "one", "all", json!([]))? })),
        ("Sign", _) => created(json!({ "signed": entity("book", "one", "sign", json!([subject()]))? })),
        _ => unknown(r),
    }
}
