//! The pieces Hartwell's screens are made of: those of the UI library it uses, and its own, which
//! its web app (`../web`) and its app on a phone draw. A price is the shop's idea; so is its floor.
pub use appd_pieces::*;

use appd::{json, Value};

/// A price: what it costs now and, when that is less than usual, what it was.
pub fn price(now: i64, was: Option<i64>) -> Value {
    match was {
        Some(was) if was > now => json!({ "now": money(now), "was": money(was) }),
        _ => json!({ "now": money(now) }),
    }
}

/// A place in three dimensions. `place` holds the `floor` (`{ w, d }`, in metres), its
/// `fixtures` (`{ x, z, w, d, h, label, color, goal }`), the `door`, `you` (`{ x, z }`), the
/// `path` to walk (points `[x, z]`), a `title` and `note`, and `toward` (`{ label, note }`).
pub fn map(place: Value) -> Value {
    json!({ "map": place })
}

/// An amount in cents, as a person reads it: 1875 is "$18.75".
pub fn money(cents: i64) -> String {
    format!("{}${}.{:02}", if cents < 0 { "-" } else { "" }, cents.abs() / 100, cents.abs() % 100)
}
