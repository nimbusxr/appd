//! What is at the root of a host's address, under `/.well-known/`, where others look for what they need to know of the whole of it
//! (RFC 8615, ADR 132). Some of it this host says itself. The rest are files of the applications, which a composition names and
//! this hands out as they are: appd does not know who reads them, nor what is in them.
//!
//! There is one root for all the applications of a host. So a name is one application's there, and what this host says itself is
//! nobody's. At its own address, `/<app>/.well-known/`, each application has all the files it names, and this host says the same of
//! it as at the root: whoever has a domain for one application has its `/.well-known/` handed on to there.
use crate::carries::ROOT;
use crate::data::parts;
use crate::registry::Problem;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use ts_rs::TS;

/// What an address under `/.well-known/` asks for.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum WellKnown {
    /// Where an assistant that wants to use a shell has to sign in.
    Resource { app: String, scope: String, shell: String },
    /// How it does that, for an application.
    Issuer { app: String },
    /// A file that an application named: this one, or whichever has the name at the root.
    File { app: Option<String>, name: String },
    Nothing,
}

type Says = fn(&[&str]) -> WellKnown;
/// All that this host says itself, by its name: what comes after it in the address, and what that asks for. An answer that is not
/// here is not given, so no application can take the name of one.
const OWN: [(&str, Says); 2] = [
    ("oauth-protected-resource", |rest| match rest {
        [app, scope, "_mcp", shell] => WellKnown::Resource { app: app.to_string(), scope: scope.to_string(), shell: shell.to_string() },
        _ => WellKnown::Nothing,
    }),
    ("oauth-authorization-server", |rest| match rest {
        [app] => WellKnown::Issuer { app: app.to_string() },
        _ => WellKnown::Nothing,
    }),
];

/// `path`: the whole address, as it was sent.
pub fn asked(path: &str) -> WellKnown {
    let all = parts(path).unwrap_or_default();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    let (at, name, rest) = match all.as_slice() {
        [".well-known", name, rest @ ..] => (None, name, rest),
        [app, ".well-known", name, rest @ ..] if !app.starts_with('_') => (Some(*app), name, rest),
        _ => return WellKnown::Nothing,
    };
    match OWN.iter().find(|(own, _)| own == name) {
        Some((_, says)) => match says(rest) {
            WellKnown::Resource { app, .. } | WellKnown::Issuer { app } if at.is_some_and(|at| at != app) => WellKnown::Nothing,
            said => said,
        },
        None if rest.is_empty() && plain(name) => WellKnown::File { app: at.map(str::to_string), name: name.to_string() },
        None => WellKnown::Nothing,
    }
}

const JSON: &str = "application/json";
const TEXT: &str = "text/plain; charset=utf-8";

fn ending(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(_, ending)| ending)
}
/// Can a file be called this? A name is one part of an address, and is written there as it is.
fn plain(name: &str) -> bool {
    let letters = name.starts_with(|c: char| c.is_ascii_alphanumeric()) && name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    letters && name.len() <= 100 && matches!(ending(name), None | Some("json" | "txt"))
}
/// What a file is sent as. Its ending says it. Without one it is JSON if it can be read as that, and text if not, unless it begins
/// as JSON does: then there is a mistake in it, which nobody would see before the file is needed.
fn kind(name: &str, text: &str) -> Result<&'static str, serde_json::Error> {
    let json = serde_json::from_str::<serde::de::IgnoredAny>(text).map(|_| JSON);
    match ending(name) {
        Some("json") => json,
        None if text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}').starts_with(['{', '[']) => json,
        None => Ok(json.unwrap_or(TEXT)),
        Some(_) => Ok(TEXT),
    }
}

/// A file as it is kept and handed out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct KnownFile {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
    /// Is it to be at the root too, and not only at the application's own address?
    pub root: bool,
}

/// What a composition says is to be there: each file by its name, with what is in it, or with that as its `text` and `"root": false`
/// where it is to be at the application's own address only. It may say nothing of it.
pub fn files(said: &Value) -> Result<BTreeMap<String, KnownFile>, Problem> {
    let no = |message: String| Err(Problem { code: "BAD_WELL_KNOWN".into(), message });
    let mut all = BTreeMap::new();
    if said.is_null() {
        return Ok(all);
    }
    let Some(said) = said.as_object() else { return no("\"wellKnown\" has the text of each file by its name".into()) };
    for (name, said) in said {
        let (text, root) = match said {
            Value::Object(said) if said.keys().all(|key| key == "text" || key == "root") => (said.get("text").unwrap_or(&Value::Null), said.get("root").unwrap_or(&Value::Bool(true))),
            said => (said, &Value::Bool(true)),
        };
        let (Value::String(text), Value::Bool(root)) = (text, root) else {
            return no(format!("\"wellKnown\" has the text of each file by its name, and \"{name}\" is no text, nor a \"text\" with \"root\", true or false"));
        };
        if OWN.iter().any(|(own, _)| own == name) {
            return no(format!("\"/.well-known/{name}\" is what appd says itself: no application can take it"));
        }
        if !plain(name) {
            return no(format!("\"{name}\" cannot be under /.well-known/: a name is letters, digits, \"-\", \"_\" and \".\", and ends with .json, .txt, or nothing"));
        }
        if text.len() > ROOT {
            return no(format!("\"{name}\" is {} bytes long: a file under /.well-known/ has at most {ROOT}", text.len()));
        }
        let kind = match kind(name, text) {
            Ok(kind) => kind,
            Err(e) => return no(format!("\"{name}\" is not JSON: {e}")),
        };
        all.insert(name.clone(), KnownFile { kind: kind.into(), text: text.clone(), root: *root });
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn put(name: &str, text: &str) -> Result<BTreeMap<String, KnownFile>, Problem> {
        files(&json!({ name: text }))
    }

    #[test]
    fn a_composition_may_say_nothing_of_it() {
        assert!(files(&Value::Null).unwrap().is_empty() && files(&json!({})).unwrap().is_empty());
        for said in [json!("a"), json!(["a"]), json!({ "a": { "b": 1 } }), json!({ "a": null }), json!({ "a": {} }), json!({ "a": { "text": "{}", "root": "no" } }), json!({ "a": { "text": "{}", "rot": false } })] {
            assert_eq!(files(&said).unwrap_err().code, "BAD_WELL_KNOWN", "{said}");
        }
    }

    #[test]
    fn an_application_names_a_file_and_it_is_handed_out_as_it_is() {
        let json = " {\"a\":\n1}";
        for (name, text, kind) in [("links.json", json, JSON), ("app-links", json, JSON), ("proof", "7B227\n", TEXT), ("empty", "", TEXT), ("security.txt", json, TEXT)] {
            assert_eq!(put(name, text).unwrap()[name], KnownFile { kind: kind.into(), text: text.into(), root: true });
            assert_eq!(asked(&format!("/.well-known/{name}")), WellKnown::File { app: None, name: name.into() });
            assert_eq!(asked(&format!("/library/.well-known/{name}")), WellKnown::File { app: Some("library".into()), name: name.into() });
        }
    }

    #[test]
    fn a_file_may_be_at_the_applications_own_address_only() {
        for (said, root) in [(json!({ "text": "{}" }), true), (json!({ "text": "{}", "root": true }), true), (json!({ "text": "{}", "root": false }), false)] {
            assert_eq!(files(&json!({ "a": said })).unwrap()["a"], KnownFile { kind: JSON.into(), text: "{}".into(), root });
        }
    }

    #[test]
    fn at_an_applications_own_address_this_host_says_of_it_what_it_says_at_the_root() {
        for path in ["/.well-known/oauth-protected-resource/a/main/_mcp/desk", "/.well-known/oauth-authorization-server/a"] {
            assert_eq!(asked(&format!("/a{path}")), asked(path), "{path}");
            assert_ne!(asked(path), WellKnown::Nothing, "{path}");
            // And nothing of another, nor where no application can be.
            for at in ["b", "_a", "_admin"] {
                assert_eq!(asked(&format!("/{at}{path}")), WellKnown::Nothing, "{at}{path}");
            }
        }
    }

    #[test]
    fn what_this_host_says_itself_is_nobodys_to_take() {
        assert_eq!(asked("/.well-known/oauth-protected-resource/a/main/_mcp/desk"), WellKnown::Resource { app: "a".into(), scope: "main".into(), shell: "desk".into() });
        assert_eq!(asked("/.well-known/oauth-authorization-server/a"), WellKnown::Issuer { app: "a".into() });
        for (own, _) in OWN {
            assert!(put(own, "{}").unwrap_err().message.contains("appd says itself"));
            // Nor is it looked for among the files, whatever comes after it.
            for more in ["", "/a", "/a/b", "/a/main/_mcp/desk", "/a/main/_mcp/desk/more"] {
                assert!(!matches!(asked(&format!("/.well-known/{own}{more}")), WellKnown::File { .. }), "{own}{more}");
            }
        }
    }

    #[test]
    fn a_name_is_one_plain_part_of_an_address() {
        for name in ["", ".", "..", ".hidden", "a/b", "../a", "a%2Fb", "a%2e.json", "a b", "a\\b", "é.json", "a.html", "a.json/", "a?b", &"a".repeat(101)] {
            assert_eq!(put(name, "{}").unwrap_err().code, "BAD_WELL_KNOWN", "{name}");
        }
        for path in ["/.well-known", "/.well-known/", "/.well-known/a/b", "/.well-known/a%2Fb", "/.well-known/%2e%2e", "/.well-known/a.html", "/x/y/.well-known/a", "/_x/.well-known/a", "/x/.well-known", "/x/.well-known/a/b", "/x/.well-known/a%2Fb", "/.well-known/%ff"] {
            assert_eq!(asked(path), WellKnown::Nothing, "{path}");
        }
    }

    #[test]
    fn what_begins_as_json_and_is_none_is_refused_and_told_where_it_breaks_off() {
        for (text, at) in [("{ \"apps\": [ \"library\", ] }", "line 1 column 24"), ("\n[1,\n 2", "line 3 column 2"), ("\u{feff}{}", "line 1 column 1")] {
            let why = put("app-links", text).unwrap_err().message;
            assert!(why.contains("\"app-links\" is not JSON") && why.ends_with(at), "{why}");
        }
        // What is called text may begin as it likes, and so may a token that begins with something else.
        assert!(put("a.txt", "{ no").is_ok() && put("proof", "a{ no").is_ok());
    }

    #[test]
    fn what_is_too_long_or_is_not_what_it_is_called_is_refused() {
        assert!(put("a.txt", &"x".repeat(ROOT)).is_ok());
        assert!(put("a.txt", &"x".repeat(ROOT + 1)).unwrap_err().message.contains("at most"));
        assert!(put("a.json", "{ \"a\": }").unwrap_err().message.contains("is not JSON"));
    }
}
