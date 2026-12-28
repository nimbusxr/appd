//! What one component is told when another refuses it (ADR 128).
//!
//! A refusal has words and a status, and may say more: which parts of what was sent are wrong, each with its reason
//! (`fields`), and the reason as a word (`why`). On its way it is one text, "[409] Ada has it", through processes,
//! records, what is kept of a change and what is remembered. What more it says goes in that text too, after `MORE`, and
//! is taken off where somebody is told: a component, by the host it runs on, and whoever asked a route (`refusal` in
//! data.rs). A component that knows nothing of it hears the words and the status, as ever.
//!
//! `refused` and `told` in framework/host/src/shim.js.txt are the same, where a component runs in workerd.
use serde_json::{json, Map, Value};

/// Between the words and the rest. No words have it in them: it is taken out of what a component says.
const MORE: char = '\u{1e}';
/// How much a refusal may be, in all. It is kept with the change it answers, and in the record that refused.
pub const REFUSES: usize = 64_000;
/// The same, as whoever hears of one that is more is told.
pub const REFUSES_SAID: &str = "64 KB";

/// A component's `error`, as it goes on its way. Only a refusal (400 to 499) says more than its words: what is broken
/// has nothing to say about what was sent.
pub fn refused(error: &Value) -> String {
    let words = plain(error["message"].as_str().unwrap_or("component error"));
    let status = error["status"].as_u64();
    let mut text = status.map_or(words.clone(), |status| format!("[{status}] {words}"));
    let mut more = Map::new();
    if let Some(why) = error["why"].as_str() {
        more.insert("why".into(), why.into());
    }
    let fields: Map<String, Value> = error["fields"].as_object().into_iter().flatten().filter(|(_, reason)| reason.is_string()).map(|(part, reason)| (part.clone(), reason.clone())).collect();
    if !fields.is_empty() {
        more.insert("fields".into(), fields.into());
    }
    if matches!(status, Some(400..=499)) && !more.is_empty() {
        text.push(MORE);
        text += &Value::Object(more).to_string();
    }
    if text.len() > REFUSES { format!("it refused with more than {REFUSES_SAID}") } else { text }
}

/// The words alone, with the status before them: for a log, and for every rule that goes by them.
pub fn words(text: &str) -> &str {
    text.split(MORE).next().unwrap_or(text)
}

/// Words that somebody else wrote: nothing in them is taken for more than words.
pub fn plain(words: &str) -> String {
    words.replace(MORE, " ")
}

/// What more it says: `why` and `fields`, if it does.
pub fn more(text: &str) -> Map<String, Value> {
    text.split_once(MORE).and_then(|(_, more)| serde_json::from_str(more).ok()).unwrap_or_default()
}

/// The same, as a component is told it.
pub fn told(text: &str) -> Value {
    let mut error = more(text);
    error.insert("message".into(), words(text).into());
    json!({ "error": error })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_arrives_as_it_was_said() {
        let said = json!({ "message": "That does not work", "status": 422, "fields": { "due": "Not before \"today\"", "reader.email": "é\u{1e}?" }, "why": "too-soon" });
        let text = refused(&said);
        assert_eq!(told(&text), json!({ "error": { "message": "[422] That does not work", "fields": said["fields"], "why": "too-soon" } }));
        assert_eq!(words(&text), "[422] That does not work");
        // Handed on by whoever was told it, it is the same again.
        let error = &told(&text)["error"];
        assert_eq!(refused(&json!({ "message": "That does not work", "status": 422, "fields": error["fields"], "why": error["why"] })), text);
    }

    #[test]
    fn one_that_says_no_more_is_what_it_always_was() {
        for (said, text) in [
            (json!({ "message": "Ada has it", "status": 409 }), "[409] Ada has it"),
            (json!({ "message": "Ada has it", "status": 409, "fields": {}, "why": null }), "[409] Ada has it"),
            (json!({ "message": "it broke", "status": null }), "it broke"),
            (json!({}), "component error"),
            // Neither is said of what is broken, or cannot be reached; nor is anything else but reasons.
            (json!({ "message": "it broke", "why": "x", "fields": { "a": "b" } }), "it broke"),
            (json!({ "message": "offline: away", "status": 503, "why": "x" }), "[503] offline: away"),
            (json!({ "message": "no", "status": 400, "why": 5, "fields": { "a": { "b": "c" } } }), "[400] no"),
        ] {
            assert_eq!(refused(&said), text);
            assert_eq!(told(text), json!({ "error": { "message": text } }));
        }
    }

    #[test]
    fn nobody_says_more_by_way_of_the_words() {
        let text = refused(&json!({ "message": "Nobody is called x\u{1e}{\"why\":\"y\"}", "status": 404 }));
        assert_eq!(told(&text), json!({ "error": { "message": "[404] Nobody is called x {\"why\":\"y\"}" } }));
    }

    #[test]
    fn one_that_is_too_large_is_a_fault_and_carries_nothing() {
        for (part, reason) in [("a", "é".repeat(REFUSES / 2)), ("é".repeat(REFUSES / 2).as_str(), "a".into())] {
            assert_eq!(refused(&json!({ "message": "no", "status": 422, "fields": { part: reason } })), "it refused with more than 64 KB");
        }
        assert_eq!(refused(&json!({ "message": "x".repeat(REFUSES), "status": 422 })), "it refused with more than 64 KB");
        assert_eq!(refused(&json!({ "message": "x".repeat(REFUSES - 6), "status": 422 })).len(), REFUSES);
        assert_eq!(REFUSES_SAID, format!("{} KB", REFUSES / 1000));
    }
}
