//! Who the readers are. Whoever opens the library for the first time is given a card and is its holder from then on: this sample has nothing to
//! sign in with, and the names are made up. The card is the reader's own: their device holds a copy that the origin signed, and can show it to
//! somebody who cannot ask the origin.
use appd::*;
use sha2::{Digest, Sha256};

component!(handle);

const NAMES: [&str; 6] = ["Anne Elliot", "Dorothea Brooke", "Lucy Snowe", "Margaret Hale", "Jane Eyre", "Maggie Tulliver"];

/// Whose card a session goes with. The session itself is written down nowhere.
fn holder(session: &str) -> String {
    let digest = Sha256::digest(session.as_bytes());
    format!("reader-{}", digest[..6].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Identity", "resolve") => {
            let session = text(r.arg(0));
            let known = session.starts_with("card-");
            Ok(json!({ "subject": if known { json!(holder(&session)) } else { Value::Null }, "closed": false }))
        }
        // A session for somebody who has none: they are a reader from now on.
        ("Identity", "visitor") => {
            let session = format!("card-{}{}", uuid(), uuid());
            let me = holder(&session);
            entity("card", &me, "begin", json!([]))?;
            Ok(json!({ "subject": me, "token": session }))
        }
        // What stands on somebody's card. A device that was shown one knows it as well.
        ("Readers", "card") => entity("card", &text(r.arg(0)), "read", json!([])),
        ("entity:card", "begin") => {
            let n = r.id.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
            state::put("card", &json!({ "name": NAMES[n as usize % NAMES.len()], "number": format!("{:05}", n % 100_000) }));
            Ok(Value::Null)
        }
        ("entity:card", "read") => Ok(state::get("card").unwrap_or(Value::Null)),
        _ => unknown(r),
    }
}
