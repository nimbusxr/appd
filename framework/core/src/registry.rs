//! What the origin checks before it keeps something: a component artifact, and an
//! application's word on which teams it trusts.
use crate::browsers::WEB;
use crate::data::Answer;
use crate::inspect::inspect;
use crate::outside;
use crate::sign;
use appd_engine::semver::parse_version;
use appd_engine::{valid_name, Limits, Manifest, Share};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Problem {
    pub code: String,
    pub message: String,
}

fn fail<T>(code: &str, message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem { code: code.into(), message: message.into() })
}

/// An artifact that is in order: what is said of it on the list, and what its code is kept under.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Artifact {
    pub name: String,
    pub version: String,
    /// The fingerprint of its manifest, a line's end, and its binary (sign.rs, `digest`).
    pub digest: String,
    /// Its manifest as that text.
    pub manifest: String,
    /// How many bytes its binary is.
    pub bytes: usize,
    /// The team's public key, where they signed it.
    pub signer: Option<String>,
    pub signature: Option<String>,
}

/// What is already published under a name and version.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Existing {
    pub digest: String,
    pub signer: Option<String>,
}

/// Whether an artifact is new on the list, and who signed it: now, or before.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Listed {
    pub created: bool,
    pub signer: Option<String>,
    /// The version that the build which had this one until now is listed under from now on.
    pub before: Option<String>,
}

/// What a manifest may say. `build` is for whoever builds it.
const SAID: [&str; 18] = ["name", "version", "build", "when", "embed", "requires", "optional", "provides", "routes", "entities", "activate", "drain", "warm", "sequences", "counts", "every", "claims", "description"];

/// One file of an artifact made of files. They follow one another, in the order of their names.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct File {
    /// Its media type, as it is served.
    #[serde(rename = "type")]
    pub kind: String,
    pub bytes: usize,
}

/// The files a manifest says there are, if they are ones that can be served, and as many bytes
/// as were sent: the web app a browser is given (ADR 84). Nothing in it runs here.
fn files(manifest: &Value, bytes: &[u8]) -> Result<(), String> {
    if let Some(key) = manifest.as_object().and_then(|m| m.keys().find(|key| !["name", "version", "files", "description"].contains(&key.as_str()))) {
        return Err(format!("nothing reads \"{key}\" in the manifest of web files: what it may say is name, version, files and description"));
    }
    let said: BTreeMap<String, File> = serde_json::from_value(manifest["files"].clone()).map_err(|e| format!("\"files\" says of each file its type and how many bytes it is: {e}"))?;
    if !said.contains_key("index.html") {
        return Err("web files begin with an index.html: the page a browser is given".into());
    }
    let fine = |part: &str| !part.is_empty() && !part.starts_with('.') && part.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if let Some(name) = said.keys().find(|name| !name.split('/').all(fine)) {
        return Err(format!("\"{name}\" is not a file's name here: letters, digits, dots, dashes and underscores, in folders if need be"));
    }
    if let Some((name, _)) = said.iter().find(|(_, file)| file.kind.is_empty() || !file.kind.chars().all(|c| c.is_ascii_graphic() || c == ' ')) {
        return Err(format!("\"{name}\" does not say what type it is"));
    }
    let all = said.values().try_fold(0usize, |sum, file| sum.checked_add(file.bytes));
    if all != Some(bytes.len()) { Err(format!("the files are {} bytes in all, and {} were sent", all.unwrap_or(usize::MAX), bytes.len())) } else { Ok(()) }
}

/// A file of a web app, as a browser is given it: the answer without its body, and where in the
/// bytes of the artifact that is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct WebFile {
    pub answer: Answer,
    pub from: usize,
    pub to: usize,
}

/// `page`: it is asked for as a page of the application, and is asked for again each time (it says
/// which files are the current ones). A file never changes under its address, and is kept. A script may be
/// a page's worker (ADR 83), and then looks after the scope it is asked for in, and nothing beyond it.
pub fn web_file(manifest: &Value, name: &str, page: bool) -> Option<WebFile> {
    let said: BTreeMap<String, File> = serde_json::from_value(manifest["files"].clone()).ok()?;
    let from = said.iter().take_while(|(before, _)| before.as_str() < name).map(|(_, file)| file.bytes).sum();
    let file = said.get(name)?;
    let answer = Answer { status: 200, content_type: file.kind.clone(), body: String::new(), headers: WEB.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect() };
    let answer = if page { answer.with("cache-control", "no-cache").with("vary", "accept") } else { answer.with("cache-control", "public, max-age=31536000, immutable") };
    let answer = if file.kind.starts_with("text/javascript") { answer.with("service-worker-allowed", "../".repeat(name.matches('/').count() + 2)) } else { answer };
    Some(WebFile { answer, from, to: from + file.bytes })
}

/// What a page says of itself to whoever runs no script (a search engine, or somebody's messenger that shows what is behind a
/// link): `head` in what its address answers as JSON (ADR 132). `at`: the whole address of the scope, for a picture that
/// is within it. All of it is text of a component's and none of it can become a tag of its own. Nothing here knows what
/// `meta` is for. But nobody sends the browser elsewhere with it or says what the page may do: that is the host's to say.
pub fn head(said: &Value, at: &str) -> String {
    let plain = |value: &Value| value.as_str().map(|text| text.split(|c: char| c.is_whitespace() || c.is_control()).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")).filter(|text| !text.is_empty());
    let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let image = plain(&said["image"]).and_then(|image| match () {
        _ if image.starts_with("https://") || image.starts_with("http://") => Some(image),
        _ if image.starts_with('/') && !image.starts_with("//") => Some(format!("{at}{image}")),
        _ => None,
    });
    let (title, description) = (plain(&said["title"]), plain(&said["description"]));
    let theirs: Vec<(&str, String, String)> = said["meta"].as_array().into_iter().flatten().filter_map(|one| {
        let (kind, name) = ["name", "property"].into_iter().find_map(|kind| Some((kind, plain(&one[kind])?)))?;
        (!name.eq_ignore_ascii_case("referrer")).then_some((kind, name, plain(&one["content"])?))
    }).collect();
    let ours = [("name", "description", &description), ("property", "og:title", &title), ("property", "og:description", &description), ("property", "og:image", &image)];
    let ours = ours.into_iter().filter(|(_, name, _)| !theirs.iter().any(|(_, theirs, _)| theirs.eq_ignore_ascii_case(name))).filter_map(|(kind, name, said)| Some((kind, name.to_string(), said.clone()?)));
    let title = title.iter().map(|title| format!("<title>{}</title>", safe(title))).collect::<String>();
    title + &ours.chain(theirs.iter().cloned()).map(|(kind, name, said)| format!("<meta {kind}=\"{}\" content=\"{}\">", safe(&name), safe(&said))).collect::<String>()
}

/// The page, which names its files as if they were beside it, told where they are; and behind that, before anything the
/// page says itself (of two titles the first counts), what [`head`] made for it.
pub fn based(page: &str, base: &str, head: &str) -> String {
    let low = page.to_ascii_lowercase();
    // Behind this tag, and not behind one whose name only begins like it ("<header>").
    let behind = |tag: &str| {
        let at = low.match_indices(tag).map(|(at, _)| at + tag.len()).find(|&at| low[at..].starts_with(|c: char| c == '>' || c.is_ascii_whitespace()))?;
        low[at..].find('>').map(|end| at + end + 1)
    };
    // (A page may leave out its head, and its html as well. Before its doctype nothing may stand.)
    let at = ["<head", "<html", "<!doctype"].into_iter().find_map(behind).unwrap_or(0);
    format!("{}<base href=\"{base}\">{head}{}", &page[..at], &page[at..])
}

/// Check what someone asks to publish at /artifacts/{name}/{version}: a manifest and one
/// WebAssembly binary (in base64), and nothing else; or, where the manifest lists `files`, those.
/// A team may sign what it publishes: `signer` and `signature` beside the manifest and binary.
/// That goes by nothing but what was sent. Whether it may be there is [`listed`].
pub fn artifact(name: &str, version: &str, body: &Value) -> Result<Artifact, Problem> {
    let web = !body["manifest"]["files"].is_null();
    let (manifest, Some(wasm)) = (&body["manifest"], body[if web { "files" } else { "wasm" }].as_str()) else {
        return fail("BAD_COMPONENT", "expected { \"manifest\": {...}, \"wasm\": \"<base64>\" }");
    };
    if !manifest.is_object() {
        return fail("BAD_COMPONENT", "expected { \"manifest\": {...}, \"wasm\": \"<base64>\" }");
    }
    let (said, at) = (manifest["name"].as_str().unwrap_or(""), manifest["version"].as_str().unwrap_or(""));
    if said != name || at != version {
        return fail("BAD_MANIFEST", format!("manifest says {said}@{at}, the address says {name}@{version}"));
    }
    if !valid_name(name) || parse_version(version).is_none() {
        return fail("BAD_MANIFEST", "a manifest needs a name (lowercase letters, digits, dots, dashes) and a version like 1.0.0");
    }
    // Said wrong, or in a word nobody reads, a condition would be one that nobody applies: a
    // component that says `wehn` would be anyone's to use, and its team would not know.
    let read = if web { Ok(()) } else { serde_json::from_value::<Manifest>(manifest.clone()).map(|_| ()).map_err(|e| e.to_string()) };
    let read = read.and_then(|_| manifest.as_object().and_then(|m| m.keys().find(|key| !web && !SAID.contains(&key.as_str()))).map_or(Ok(()), |key| Err(format!("nothing reads \"{key}\" in a manifest: what it may say is {}", SAID.join(", ")))));
    if let Err(problem) = read {
        return fail("BAD_MANIFEST", format!("{name}@{version}: {problem}"));
    }
    let Some(bytes) = sign::unb64(wasm) else { return fail("BAD_COMPONENT", format!("{name}@{version}: the binary is not base64")) };
    if let Some(problem) = if web { files(manifest, &bytes).err() } else { inspect(&bytes).or_else(|| crate::limits::limited(&bytes, Share { memory: Limits::MOST_MEMORY, ..Share::default() }).err()) } {
        return fail("BAD_COMPONENT", format!("{name}@{version}: {problem}"));
    }
    let canonical = sign::canonical(manifest);
    let signed = match (body["signer"].as_str(), body["signature"].as_str()) {
        (Some(signer), Some(signature)) => {
            if !sign::verify(signer, &sign::artifact_message(name, version, &canonical, &bytes), signature) {
                return fail("BAD_SIGNATURE", format!("the signature given for {name}@{version} is not that key's signature of this manifest and binary"));
            }
            Some((signer.to_string(), signature.to_string()))
        }
        _ => None,
    };
    let (signer, signature) = signed.unzip();
    Ok(Artifact { name: name.into(), version: version.into(), digest: sign::digest(&canonical, &bytes), manifest: canonical, bytes: bytes.len(), signer, signature })
}

/// What it comes to that somebody publishes one, given what the list has under its name and version. Versions are
/// immutable: the same name and version with other contents is refused. The same contents again are nothing new,
/// except that a team may now have signed them.
///
/// `development`: on a host that was started for it, somebody is still writing that version. There it is the build that was published last. The one
/// before may still run, and stays on the list: under a version that nobody can publish, or name in a composition.
pub fn listed(new: &Artifact, existing: Option<&Existing>, development: bool) -> Result<Listed, Problem> {
    let other = existing.filter(|had| had.digest != new.digest);
    if other.is_some() && !development {
        return fail("IMMUTABLE", format!("{}@{} is already published with different contents; publish a new version", new.name, new.version));
    }
    Ok(Listed {
        created: existing.is_none() || other.is_some(),
        signer: new.signer.clone().or_else(|| existing.filter(|_| other.is_none()).and_then(|had| had.signer.clone())),
        before: other.map(|had| format!("{}-{}", new.version, had.digest.get(..12).unwrap_or(&had.digest))),
    })
}

/// Which teams an application trusts, and which origin, signed by its operator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Trust {
    pub app: String,
    pub version: u64,
    pub origin: String,
    pub teams: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Signed {
    pub payload: String,
    pub signer: String,
    pub signature: String,
}

/// Check a trust document before it is kept. The first document's signer is the application's
/// operator from then on; a later one must be theirs too, name this origin, and be newer.
pub fn trust(app: &str, envelope: &Value, origin: &str, had: Option<&Signed>) -> Result<Trust, Problem> {
    let (Some(payload), Some(signer), Some(signature)) = (envelope["payload"].as_str(), envelope["signer"].as_str(), envelope["signature"].as_str()) else {
        return fail("BAD_SIGNATURE", "a trust document is { payload, signer, signature }, signed by the operator's key");
    };
    if !sign::verify(signer, &sign::trust_message(payload), signature) {
        return fail("BAD_SIGNATURE", "a trust document is { payload, signer, signature }, signed by the operator's key");
    }
    let Ok(said) = serde_json::from_str::<Value>(payload) else { return fail("BAD_TRUST", "the signed payload is not JSON") };
    if said["app"] != json!(app) {
        return fail("BAD_TRUST", format!("this document is for \"{}\", not \"{app}\"", said["app"].as_str().unwrap_or("")));
    }
    if said["origin"] != json!(origin) {
        return fail("BAD_TRUST", "this document names another origin's key; ask this host for its key first");
    }
    let Ok(doc) = serde_json::from_value::<Trust>(said) else {
        return fail("BAD_TRUST", "a trust document says { \"app\", \"version\", \"origin\", \"teams\": { \"<team>\": \"<key>\" } }");
    };
    if let Some(had) = had {
        if had.signer != signer {
            return fail("UNTRUSTED", format!("\"{app}\" already has an operator, and this document is signed by someone else"));
        }
        let before = serde_json::from_str::<Trust>(&had.payload).map(|t| t.version).unwrap_or(0);
        if doc.version <= before {
            return fail("STALE", format!("\"{app}\" already has trust document {before}; a new one needs a higher version"));
        }
    }
    Ok(doc)
}

/// The names of the secrets a configuration asks for. A secret is written
/// `{ "$secret": "name" }`; its value is kept by the origin and given only to a component
/// running there. A component whose configuration names one is embedded nowhere, and the engine
/// refuses a composition that asks for it.
pub fn secrets(config: &Value, out: &mut Vec<String>) {
    match config {
        Value::Array(items) => items.iter().for_each(|item| secrets(item, out)),
        Value::Object(map) => match map.get("$secret").and_then(Value::as_str) {
            Some(name) => out.push(name.to_string()),
            None => map.values().for_each(|value| secrets(value, out)),
        },
        _ => {}
    }
}

/// Which of these components are given a secret that was changed, and the number of the last such change. `turns`: of each secret that was, by its name.
/// One that is only for a system outside is nothing to the component: whoever asks there looks it up each time.
pub fn renewed(configs: &BTreeMap<String, Value>, turns: &BTreeMap<String, u64>) -> BTreeMap<String, u64> {
    configs.iter().filter_map(|(key, config)| {
        let mut names = Vec::new();
        secrets(&outside::given(config), &mut names);
        names.iter().filter_map(|name| turns.get(name)).max().map(|turn| (key.clone(), *turn))
    }).collect()
}

/// A configuration with its secrets filled in; one the origin does not have is null.
pub fn fill(config: &Value, values: &BTreeMap<String, Value>) -> Value {
    match config {
        Value::Array(items) => Value::Array(items.iter().map(|item| fill(item, values)).collect()),
        Value::Object(map) => match map.get("$secret").and_then(Value::as_str) {
            Some(name) => values.get(name).cloned().unwrap_or(Value::Null),
            None => Value::Object(map.iter().map(|(key, value)| (key.clone(), fill(value, values))).collect()),
        },
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Key;

    #[test]
    fn script_is_not_a_component() {
        assert_eq!(artifact("cart", "1.0.0", &json!({ "manifest": { "name": "cart", "version": "1.0.0" }, "js": "x" })).unwrap_err().code, "BAD_COMPONENT");
        assert_eq!(artifact("cart", "1.0.0", &json!({ "manifest": { "name": "bag", "version": "1.0.0" }, "wasm": "" })).unwrap_err().code, "BAD_MANIFEST");
        assert_eq!(artifact("Cart", "1.0.0", &json!({ "manifest": { "name": "Cart", "version": "1.0.0" }, "wasm": "" })).unwrap_err().code, "BAD_MANIFEST");
    }

    #[test]
    fn a_version_never_changes_and_may_be_signed_later() {
        let page = |text: &str, key: Option<&Key>| {
            let manifest = json!({ "version": "1.0.0", "name": "reader", "files": { "index.html": { "type": "text/html", "bytes": text.len() } } });
            let mut body = json!({ "files": sign::b64(text.as_bytes()), "manifest": manifest });
            if let Some(key) = key {
                body["signer"] = json!(key.public());
                body["signature"] = json!(key.sign(&sign::artifact_message("reader", "1.0.0", &sign::canonical(&manifest), text.as_bytes())));
            }
            artifact("reader", "1.0.0", &body).unwrap()
        };
        let (team, first) = (Key::from_seed([6; 32]), page("a", None));
        // What it is kept under is the fingerprint of what is kept: the manifest as text, a line's end, and the rest.
        assert_eq!(first.digest, sign::sha256hex(format!("{}\na", first.manifest).as_bytes()));
        assert_eq!(listed(&first, None, false), Ok(Listed { created: true, signer: None, before: None }));
        let had = |of: &Artifact| Existing { digest: of.digest.clone(), signer: of.signer.clone() };
        assert_eq!(listed(&page("b", None), Some(&had(&first)), false).unwrap_err().code, "IMMUTABLE");
        let signed = page("a", Some(&team));
        assert_eq!(listed(&signed, Some(&had(&first)), false), Ok(Listed { created: false, signer: Some(team.public()), before: None }));
        assert_eq!(listed(&first, Some(&had(&signed)), false), Ok(Listed { created: false, signer: Some(team.public()), before: None }));
        // While it is being written, on a host for that, it is what was published last. Nobody signed that because they signed the one before, which
        // is listed under a version that is none.
        let before = format!("1.0.0-{}", &first.digest[..12]);
        assert!(parse_version(&before).is_none());
        assert_eq!(listed(&page("b", None), Some(&had(&signed)), true), Ok(Listed { created: true, signer: None, before: Some(before) }));
        assert_eq!(listed(&first, Some(&had(&signed)), true), Ok(Listed { created: false, signer: Some(team.public()), before: None }));
    }

    #[test]
    fn a_trust_document_is_the_operators_and_only_grows() {
        let (operator, other) = (Key::from_seed([4; 32]), Key::from_seed([5; 32]));
        let doc = |key: &Key, version: u64| {
            let payload = json!({ "app": "shop", "version": version, "origin": "o", "teams": { "cart": "k" } }).to_string();
            json!({ "signature": key.sign(&sign::trust_message(&payload)), "signer": key.public(), "payload": payload })
        };
        let first = doc(&operator, 1);
        assert_eq!(trust("shop", &first, "o", None).unwrap().version, 1);
        let had = serde_json::from_value::<Signed>(first.clone()).unwrap();
        assert_eq!(trust("shop", &first, "o", Some(&had)).unwrap_err().code, "STALE");
        assert_eq!(trust("shop", &doc(&other, 2), "o", Some(&had)).unwrap_err().code, "UNTRUSTED");
        assert_eq!(trust("shop", &doc(&operator, 2), "elsewhere", Some(&had)).unwrap_err().code, "BAD_TRUST");
        assert_eq!(trust("shop", &doc(&operator, 2), "o", Some(&had)).unwrap().version, 2);
    }

    #[test]
    fn a_component_is_given_a_changed_secret_anew_where_it_is_given_that_one() {
        let secret = |name: &str| json!({ "$secret": name });
        let configs = BTreeMap::from([
            ("main/mail#1".to_string(), json!({ "from": "desk", "keys": [{ "sign": secret("mail/key") }, secret("mail/other")] })),
            ("main/loans#2".to_string(), json!({ "salt": secret("loans/salt") })),
            ("main/pay#3".to_string(), json!({ "outside": { "bank": { "url": "https://bank.example", "headers": { "authorization": secret("mail/key") } } } })),
            ("main/plain#4".to_string(), json!(null)),
        ]);
        let turns = |all: &[(&str, u64)]| all.iter().map(|(name, turn)| (name.to_string(), *turn)).collect::<BTreeMap<_, _>>();
        assert_eq!(renewed(&configs, &turns(&[])), turns(&[]));
        assert_eq!(renewed(&configs, &turns(&[("mail/key", 7), ("nobodys", 9)])), turns(&[("main/mail#1", 7)]));
        assert_eq!(renewed(&configs, &turns(&[("mail/key", 7), ("mail/other", 4), ("loans/salt", 5)])), turns(&[("main/mail#1", 7), ("main/loans#2", 5)]));
    }

    #[test]
    fn a_secret_is_named_and_filled_in() {
        let config = json!({ "provider": { "key": { "$secret": "payments/key" } }, "list": [{ "$secret": "other" }] });
        let mut names = Vec::new();
        secrets(&config, &mut names);
        assert_eq!(names, vec!["other", "payments/key"]);
        let filled = fill(&config, &BTreeMap::from([("payments/key".to_string(), json!("sk_1"))]));
        assert_eq!(filled, json!({ "provider": { "key": "sk_1" }, "list": [null] }));
    }

    #[test]
    fn a_page_is_told_where_its_files_are_before_it_names_one() {
        for (before, after) in [
            ("<!doctype html><html lang=\"en\"><head>", "<title>Books</title></head><header>Books</header>"),
            ("<!DOCTYPE html>\n<html>\n<HEAD data-x=\"1\">", "\n<link rel=\"stylesheet\" href=\"app.css\">"),
            ("<!doctype html><html lang=\"en\">", "<link rel=\"stylesheet\" href=\"app.css\"><header>Books</header>"),
            ("<!doctype html>", "<title>Books</title><script src=\"app.js\"></script>"),
            ("", "<p>the first</p>"),
        ] {
            assert_eq!(based(&format!("{before}{after}"), "../_web/d/", ""), format!("{before}<base href=\"../_web/d/\">{after}"));
            assert_eq!(based(&format!("{before}{after}"), "../_web/d/", "<title>Emma</title>"), format!("{before}<base href=\"../_web/d/\"><title>Emma</title>{after}"));
        }
    }

    const AT: &str = "https://books.example/library/main";

    #[test]
    fn a_page_says_what_it_is_of_before_any_script_runs() {
        let said = json!({ "title": "Moby-Dick", "description": "A whale,\n  and a captain", "image": "/covers/moby-dick.jpg", "meta": [{ "property": "og:type", "content": "book" }, { "name": "author", "content": "Herman Melville" }] });
        assert_eq!(head(&said, AT), "<title>Moby-Dick</title><meta name=\"description\" content=\"A whale, and a captain\"><meta property=\"og:title\" content=\"Moby-Dick\">\
            <meta property=\"og:description\" content=\"A whale, and a captain\"><meta property=\"og:image\" content=\"https://books.example/library/main/covers/moby-dick.jpg\">\
            <meta property=\"og:type\" content=\"book\"><meta name=\"author\" content=\"Herman Melville\">");
        // What it says itself of something stands, and is not said twice.
        let own = json!({ "title": "Moby-Dick", "meta": [{ "property": "OG:Title", "content": "The whale" }] });
        assert_eq!(head(&own, AT), "<title>Moby-Dick</title><meta property=\"OG:Title\" content=\"The whale\">");
        // A picture elsewhere has its whole address. One of which nobody could say where it is, is left out.
        let shown = |image: &str| head(&json!({ "image": image }), AT);
        assert_eq!(shown("https://pictures.example/1.jpg"), "<meta property=\"og:image\" content=\"https://pictures.example/1.jpg\">");
        for nowhere in ["moby-dick", "//elsewhere.example/1.jpg", "javascript:alert(1)", "data:image/png;base64,AA", " "] {
            assert_eq!(shown(nowhere), "", "{nowhere}");
        }
    }

    #[test]
    fn nothing_a_component_says_of_a_page_becomes_a_tag_of_its_own() {
        let bad = "</title><script>alert(1)</script>\" onload='x' <!-- & \0";
        let said = head(&json!({ "title": bad, "description": bad, "image": format!("/{bad}"), "meta": [{ "name": bad, "content": bad }, { "property": bad, "content": bad }] }), AT);
        // What is ours of it: one title, and six tags with two values each.
        assert_eq!(said.matches('<').count(), 2 + 6, "{said}");
        assert_eq!(said.matches('"').count(), 6 * 4, "{said}");
        assert!(!said.contains('\0'));
        assert_eq!(head(&json!({ "title": "R&D &lt;3" }), AT), "<title>R&amp;D &amp;lt;3</title><meta property=\"og:title\" content=\"R&amp;D &amp;lt;3\">");
    }

    #[test]
    fn a_page_is_sent_nowhere_and_given_no_rule_by_what_is_said_of_it() {
        for (meta, why) in [
            (json!({ "http-equiv": "refresh", "content": "0;url=https://elsewhere.example" }), "it has no name"),
            (json!({ "charset": "utf-7" }), "it has no name"),
            (json!({ "name": "Referrer", "content": "unsafe-url" }), "it would say what a browser tells of this page to others"),
            (json!({ "name": "author" }), "it says nothing"),
            (json!({ "name": ["a"], "content": "b" }), "its name is no text"),
            (json!("<script>"), "it is no such thing"),
        ] {
            assert_eq!(head(&json!({ "meta": [meta] }), AT), "", "{why}");
        }
        // Beside a name, any other word is not passed on.
        assert_eq!(head(&json!({ "meta": [{ "name": "a", "content": "b", "http-equiv": "refresh" }] }), AT), "<meta name=\"a\" content=\"b\">");
        for nothing in [json!(null), json!("Moby-Dick"), json!([]), json!({}), json!({ "title": 7, "meta": {} })] {
            assert_eq!(head(&nothing, AT), "");
        }
    }

    /// A browser lets a script look after the addresses beside it and no others, unless it is told: a web
    /// app's lies in /{app}/{scope}/_web/{digest}/, and is for /{app}/{scope}/.
    #[test]
    fn a_script_of_a_web_app_may_look_after_its_scope() {
        let manifest = json!({ "files": { "app.css": { "bytes": 1, "type": "text/css" }, "deep/w.js": { "bytes": 2, "type": "text/javascript" }, "worker.js": { "bytes": 3, "type": "text/javascript; charset=utf-8" } } });
        let allowed = |name: &str| web_file(&manifest, name, false).unwrap().answer.headers.get("service-worker-allowed").cloned();
        assert_eq!(allowed("worker.js").as_deref(), Some("../../"));
        assert_eq!(allowed("deep/w.js").as_deref(), Some("../../../"));
        assert_eq!(allowed("app.css"), None);
    }
}
