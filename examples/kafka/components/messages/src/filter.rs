//! Which messages somebody looks for.
use crate::written::Schemas;
use appd::*;
use kafka::Record;

pub struct Filter { /** Anywhere: in the key, the value or a header. */ text: Vec<u8>, key: Vec<u8>, value: Vec<u8>, headers: Vec<(String, Option<String>)>, fields: Vec<Field> }
struct Field { path: Vec<String>, is: &'static str, to: String }

/// The longer ones first: `>=` begins as `>` does.
const COMPARES: [&str; 7] = ["!=", ">=", "<=", "=", ">", "<", "~"];

impl Filter {
    pub fn of(with: &Value) -> Result<Filter> {
        let all = |name: &str| match &with[name] { Value::Null => vec![], Value::Array(all) => all.iter().map(text).collect(), one => vec![text(one)] };
        let fields = all("field").iter().map(|said| {
            let Some((at, is)) = COMPARES.iter().filter_map(|is| Some((said.find(is)?, *is))).min_by_key(|(at, is)| (*at, 2 - is.len())) else { return refuse(422, format!("\"{said}\" does not compare anything: carrier=dhl, total>100")) };
            Ok(Field { path: said[..at].trim().split('.').map(String::from).collect(), is, to: said[at + is.len()..].trim().to_string() })
        }).collect::<Result<_>>()?;
        let headers = all("header").iter().map(|said| match said.split_once('=') { Some((name, value)) => (name.into(), Some(value.into())), None => (said.clone(), None) }).collect();
        Ok(Filter { text: text(&with["text"]).into(), key: text(&with["key"]).into(), value: text(&with["value"]).into(), headers, fields })
    }
    /// Does it leave anything out?
    pub fn any(&self) -> bool { !(self.text.is_empty() && self.key.is_empty() && self.value.is_empty() && self.headers.is_empty() && self.fields.is_empty()) }

    /// `schemas`: a value that was written with one has fields too.
    pub fn takes(&self, record: &Record, schemas: Option<&Schemas>) -> Result<bool> {
        let (key, value) = (record.key.unwrap_or_default(), record.value.unwrap_or_default());
        if !has(key, &self.key) || !has(value, &self.value) { return Ok(false); }
        if !has(key, &self.text) && !has(value, &self.text) && !record.headers()?.iter().any(|(name, value)| has(name, &self.text) || has(value.unwrap_or_default(), &self.text)) { return Ok(false); }
        if !self.headers.is_empty() {
            let headers = record.headers()?;
            if !self.headers.iter().all(|(name, wanted)| headers.iter().any(|(is, value)| *is == name.as_bytes() && wanted.as_ref().is_none_or(|w| has(value.unwrap_or_default(), w.as_bytes())))) { return Ok(false); }
        }
        if self.fields.is_empty() { return Ok(true); }
        let Some(value) = serde_json::from_slice::<Value>(value).ok().or_else(|| schemas?.read(value)?.1.ok()) else { return Ok(false) };
        Ok(self.fields.iter().all(|field| field.holds(&value)))
    }
}

impl Field {
    /// Of a list any of what is in it may be meant; that something is not so has to be true of all.
    fn holds(&self, value: &Value) -> bool {
        let mut all = Vec::new();
        find(value, &self.path, &mut all);
        if self.is == "!=" { return !all.iter().any(|v| text(v) == self.to); }
        all.iter().any(|v| {
            let (is, numbers) = (text(v), v.as_f64().zip(self.to.parse::<f64>().ok()));
            let order = numbers.map_or_else(|| Some(is.as_str().cmp(&self.to)), |(a, b)| a.partial_cmp(&b));
            match self.is { "=" => is == self.to || numbers.is_some_and(|(a, b)| a == b), "~" => is.contains(&self.to), ">" => order.is_some_and(|o| o.is_gt()), "<" => order.is_some_and(|o| o.is_lt()), ">=" => order.is_some_and(|o| o.is_ge()), _ => order.is_some_and(|o| o.is_le()) }
        })
    }
}
fn find<'a>(value: &'a Value, path: &[String], all: &mut Vec<&'a Value>) {
    match (value, path) {
        (Value::Array(items), _) => items.iter().for_each(|item| find(item, path, all)),
        (_, []) => all.push(value),
        (Value::Object(fields), [name, rest @ ..]) => if let Some(value) = fields.get(name) { find(value, rest, all) },
        _ => {}
    }
}

/// Is this in it? It is asked of every byte that is searched, so it looks for the last letter first, and goes on as far as what stands there allows.
fn has(all: &[u8], wanted: &[u8]) -> bool {
    let Some((last, before)) = wanted.split_last() else { return true };
    let mut at = before.len();
    while let Some(byte) = all.get(at) {
        if byte == last && &all[at - before.len()..at] == before { return true; }
        at += before.iter().rev().position(|b| b == byte).map_or(wanted.len(), |n| n + 1);
    }
    false
}
