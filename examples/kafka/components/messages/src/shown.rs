//! Messages as they are shown: bytes that somebody can read.
use crate::written::Schemas;
use appd::*;
use kafka::Record;

/// So much of a long key or value is shown, unless whoever asks says how much.
pub const SHOWN: usize = 2_000;

pub fn message(partition: i64, record: &Record, packed: Option<&str>, letters: usize, schemas: Option<&Schemas>) -> Result {
    let headers: Vec<Value> = record.headers()?.into_iter().map(|(name, value)| {
        let (value, mut header) = (said(value, usize::MAX, None), json!({ "name": String::from_utf8_lossy(name) }));
        header["value"] = value["text"].clone();
        // (As text it says nothing then: it is base64.)
        if value["as"] == "bytes" { header["as"] = json!("bytes"); }
        header
    }).collect();
    Ok(json!({ "partition": partition, "offset": record.offset, "time": record.time, "key": said(record.key, letters, schemas), "value": said(record.value, letters, schemas), "headers": headers, "packed": packed }))
}

/// All the messages of a batch that cannot be read, as one.
pub fn unreadable(partition: i64, offset: i64, many: i64, time: i64, packed: &str, why: &str) -> Value {
    json!({ "partition": partition, "offset": offset, "time": time, "key": said(None, SHOWN, None), "value": { "as": "packed", "text": why, "bytes": null, "cut": false }, "headers": [], "packed": packed, "many": many })
}

/// How the bytes were read (`as`), and what they say.
fn said(bytes: Option<&[u8]>, letters: usize, schemas: Option<&Schemas>) -> Value {
    let Some(bytes) = bytes else { return json!({ "as": "none", "text": null, "bytes": 0, "cut": false }) };
    let mut all = json!({ "bytes": bytes.len() });
    let (kind, mut shown) = match std::str::from_utf8(bytes) {
        Ok(words) if !words.chars().any(|c| c.is_control() && !c.is_whitespace()) => (if is_json(words) { "json" } else { "text" }, words.to_string()),
        _ => match schemas.and_then(|schemas| schemas.read(bytes)) {
            Some((schema, is)) => {
                all["schema"] = schema.about.clone();
                match is { Ok(is) => (schema.kind(), is.to_string()), Err(why) => { all["why"] = json!(why); ("bytes", base64(bytes)) } }
            }
            None => ("bytes", base64(bytes)),
        },
    };
    let cut = shown.len() > letters;
    if cut { shown.truncate((0..=letters).rev().find(|at| shown.is_char_boundary(*at)).unwrap_or(0)); }
    (all["as"], all["text"], all["cut"]) = (json!(kind), json!(shown), json!(cut));
    all
}
/// (A number or a word alone is JSON too, but nobody would say so.)
fn is_json(words: &str) -> bool { words.trim_start().starts_with(['{', '[']) && serde_json::from_str::<serde::de::IgnoredAny>(words).is_ok() }
