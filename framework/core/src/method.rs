//! What a request's method says of it (ADR 130). This is the one place that says so: every host asks here.
//!
//! GET, HEAD and QUERY only look. Nothing changes by them, so they need no key, are not kept to be sent later, and whoever
//! hears no answer may ask again. QUERY (RFC 10008) is a GET with a body: for what is too long for an address, or is not to be
//! in one, since addresses are written down in logs and in a browser's history. Whatever goes by the address of what only
//! looks therefore goes by its body too.
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
pub struct Means {
    /// It only looks. Anything else is a change.
    pub looks: bool,
    /// It has a body that is read.
    pub carries: bool,
}

pub fn means(method: &str) -> Means {
    let carries = !matches!(method, "GET" | "HEAD");
    Means { looks: !carries || method == QUERY, carries }
}
pub fn looks(method: &str) -> bool {
    means(method).looks
}
const QUERY: &str = "QUERY";

/// What a request's body says, as a component is told it. JSON where it is JSON, and otherwise the text. For a QUERY the
/// standard has whoever asks say which of them it is, and nobody guess. Err: they did not, or it is not that.
pub fn content(method: &str, kind: Option<&str>, body: &str) -> Result<Value, &'static str> {
    let json = || serde_json::from_str(body);
    if method != QUERY {
        return Ok(if body.is_empty() { Value::Null } else { json().unwrap_or_else(|_| Value::String(body.to_string())) });
    }
    let kind = kind.unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    match kind.as_str() {
        "" => Err("a QUERY says what its body is, in its content-type"),
        _ if body.is_empty() => Ok(Value::Null),
        kind if kind == "application/json" || kind.ends_with("+json") => json().map_err(|_| "the body is not JSON, and its content-type says that it is"),
        _ => Ok(Value::String(body.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_query_only_looks_and_has_a_body() {
        let of = |method: &str| { let Means { looks, carries } = means(method); (looks, carries) };
        assert_eq!([of("GET"), of("HEAD"), of("QUERY")], [(true, false), (true, false), (true, true)]);
        // Whatever nobody knows here may change something.
        assert_eq!([of("POST"), of("PUT"), of("PATCH"), of("DELETE"), of("query"), of("BREW")], [(false, true); 6]);
    }

    #[test]
    fn what_a_query_asks_is_what_it_says_it_is() {
        assert_eq!(content("QUERY", Some("application/json; charset=utf-8"), "{\"a\":1}"), Ok(json!({ "a": 1 })));
        assert_eq!(content("QUERY", Some("Application/Schema+JSON"), "[1]"), Ok(json!([1])));
        // It is not taken for JSON because it looks like it.
        assert_eq!(content("QUERY", Some("text/plain"), "{\"a\":1}"), Ok(json!("{\"a\":1}")));
        assert_eq!(content("QUERY", Some("application/json"), ""), Ok(Value::Null));
        assert!(content("QUERY", None, "{}").is_err() && content("QUERY", Some(" "), "").is_err() && content("QUERY", Some("application/json"), "{").is_err());
        // Of a change nobody was ever asked.
        assert_eq!([content("POST", None, "7"), content("POST", Some("application/json"), "{"), content("POST", None, "")], [Ok(json!(7)), Ok(json!("{")), Ok(Value::Null)]);
    }
}
