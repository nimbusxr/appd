//! JSON whose parts stay in the order they were written in: what a person wrote is shown to them as they wrote it, and what a host
//! answered as it did.
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::Number;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(Number),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
static NULL: Json = Json::Null;

impl Json {
    pub fn read(text: &str) -> Result<Json, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }
    /// What is there under a name, or nothing.
    pub fn at(&self, name: &str) -> &Json {
        self.entries().iter().find(|(n, _)| n == name).map_or(&NULL, |(_, v)| v)
    }
    pub fn text(&self) -> Option<&str> {
        match self { Json::Text(text) => Some(text), _ => None }
    }
    /// The text it is, or none.
    pub fn str(&self) -> &str {
        self.text().unwrap_or("")
    }
    pub fn list(&self) -> &[Json] {
        match self { Json::List(all) => all, _ => &[] }
    }
    pub fn entries(&self) -> &[(String, Json)] {
        match self { Json::Map(all) => all, _ => &[] }
    }
    pub fn number(&self) -> f64 {
        match self { Json::Number(n) => n.as_f64().unwrap_or(0.0), _ => 0.0 }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
    pub fn is_true(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    /// Says something under a name, in the place of what was said before.
    pub fn put(&mut self, name: &str, what: impl Into<Json>) {
        if !matches!(self, Json::Map(_)) {
            *self = Json::Map(vec![]);
        }
        if let Json::Map(all) = self {
            match all.iter_mut().find(|(n, _)| n == name) {
                Some((_, v)) => *v = what.into(),
                None => all.push((name.into(), what.into())),
            }
        }
    }
    pub fn take(&mut self, name: &str) -> Json {
        match self {
            Json::Map(all) => all.iter().position(|(n, _)| n == name).map_or(Json::Null, |i| all.remove(i).1),
            _ => Json::Null,
        }
    }
    /// In a few lines, as a person reads it.
    pub fn pretty(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
    pub fn value(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_default()
    }
    /// A value as it is said within a sentence.
    pub fn said(&self) -> String {
        match self { Json::Text(text) => text.clone(), other => other.to_string() }
    }
}
/// In one line.
impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&serde_json::to_string(self).unwrap_or_default())
    }
}
/// What is said, under its names. What is `None` is left out.
pub fn map<const N: usize>(all: [(&str, Option<Json>); N]) -> Json {
    Json::Map(all.into_iter().filter_map(|(name, it)| Some((name.to_string(), it?))).collect())
}
/// Something that is said.
pub fn say(what: impl Into<Json>) -> Option<Json> {
    Some(what.into())
}

impl From<bool> for Json { fn from(it: bool) -> Json { Json::Bool(it) } }
impl From<&str> for Json { fn from(it: &str) -> Json { Json::Text(it.into()) } }
impl From<String> for Json { fn from(it: String) -> Json { Json::Text(it) } }
impl From<u64> for Json { fn from(it: u64) -> Json { Json::Number(it.into()) } }
/// (A whole number has no fraction, as JavaScript writes it.)
impl From<f64> for Json {
    fn from(it: f64) -> Json {
        if it.fract() == 0.0 && it.abs() < 9_007_199_254_740_992.0 { Json::Number((it as i64).into()) } else { Number::from_f64(it).map_or(Json::Null, Json::Number) }
    }
}
impl<T: Into<Json>> From<Vec<T>> for Json { fn from(it: Vec<T>) -> Json { Json::List(it.into_iter().map(Into::into).collect()) } }

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self {
            Json::Null => to.serialize_unit(),
            Json::Bool(it) => to.serialize_bool(*it),
            Json::Number(it) => it.serialize(to),
            Json::Text(it) => to.serialize_str(it),
            Json::List(all) => all.serialize(to),
            Json::Map(all) => {
                let mut map = to.serialize_map(Some(all.len()))?;
                for (name, it) in all {
                    map.serialize_entry(name, it)?;
                }
                map.end()
            }
        }
    }
}
impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Json, D::Error> {
        struct Any;
        impl<'de> Visitor<'de> for Any {
            type Value = Json;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("JSON") }
            fn visit_unit<E>(self) -> Result<Json, E> { Ok(Json::Null) }
            fn visit_bool<E>(self, it: bool) -> Result<Json, E> { Ok(Json::Bool(it)) }
            fn visit_i64<E>(self, it: i64) -> Result<Json, E> { Ok(Json::Number(it.into())) }
            fn visit_u64<E>(self, it: u64) -> Result<Json, E> { Ok(Json::Number(it.into())) }
            fn visit_i128<E>(self, it: i128) -> Result<Json, E> { Ok((it as f64).into()) }
            fn visit_u128<E>(self, it: u128) -> Result<Json, E> { Ok((it as f64).into()) }
            fn visit_f64<E>(self, it: f64) -> Result<Json, E> { Ok(it.into()) }
            fn visit_str<E>(self, it: &str) -> Result<Json, E> { Ok(it.into()) }
            fn visit_string<E>(self, it: String) -> Result<Json, E> { Ok(Json::Text(it)) }
            fn visit_seq<A: SeqAccess<'de>>(self, mut from: A) -> Result<Json, A::Error> {
                let mut all = vec![];
                while let Some(it) = from.next_element()? { all.push(it); }
                Ok(Json::List(all))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut from: A) -> Result<Json, A::Error> {
                let mut all = Json::Map(vec![]);
                while let Some((name, it)) = from.next_entry::<String, Json>()? { all.put(&name, it); }
                Ok(all)
            }
        }
        from.deserialize_any(Any)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_written_stays_in_its_order() {
        let it = Json::read(r#"{"b": 1.0, "a": [true, null, "é\n"], "b": 2, "c": {}, "d": [], "e": 0.25}"#).unwrap();
        assert_eq!(it.to_string(), r#"{"b":2,"a":[true,null,"é\n"],"c":{},"d":[],"e":0.25}"#);
        assert_eq!(it.pretty(), "{\n  \"b\": 2,\n  \"a\": [\n    true,\n    null,\n    \"é\\n\"\n  ],\n  \"c\": {},\n  \"d\": [],\n  \"e\": 0.25\n}");
    }
}
