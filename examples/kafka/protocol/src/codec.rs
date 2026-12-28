//! Kafka's messages as JSON, and back. What fields a message has is said in `messages.rs`, in a short notation, so nothing here
//! knows any of them:
//!
//! ```text
//! name:i32          a field and what it is: i8 i16 u16 i32 i64 bool text uuid, and records (`records.rs`)
//! name:text?        it may be null
//! name:i32=-1       what it is where nobody says (else 0, false, empty or null)
//! name:[{ … }]      a list, here of something that has fields itself
//! name:<…>          bytes that hold a message of their own, written the old way
//! name:bytes        bytes that are text: what is said to sign in
//! #1 name:…         a field with a number, which is there only if somebody says it
//! ```
use crate::records::{batch, unbase64};
use appd::{json, Error, Map, Result, Value};

pub(crate) enum Kind { Bool, I8, I16, U16, I32, I64, Text, Bytes, Uuid, Records, List(Box<Kind>), Fields(Vec<Field>), Within(Vec<Field>) }
pub(crate) struct Field { name: &'static str, kind: Kind, null: bool, tag: Option<u32>, usual: Value }

/// Reads the notation.
pub(crate) fn fields(text: &'static str) -> Vec<Field> { list(&mut Notation { text, at: 0 }, 0) }
struct Notation { text: &'static str, at: usize }
impl Notation {
    fn now(&self) -> u8 { self.text.as_bytes().get(self.at).copied().unwrap_or(0) }
    fn is(&mut self, letter: u8) -> bool { let is = self.now() == letter; self.at += usize::from(is); is }
    fn word(&mut self) -> &'static str {
        let from = self.at;
        while self.now().is_ascii_alphanumeric() || self.now() == b'-' { self.at += 1; }
        &self.text[from..self.at]
    }
}
fn list(from: &mut Notation, end: u8) -> Vec<Field> {
    let mut all = Vec::new();
    loop {
        while from.is(b' ') {}
        if from.now() == end { from.at += 1; return all; }
        let tag = from.is(b'#').then(|| from.word().parse().unwrap_or(0));
        from.is(b' ');
        let name = from.word();
        from.is(b':');
        let kind = kind(from);
        let null = from.is(b'?');
        let usual = if from.is(b'=') { let word = from.word(); word.parse::<i64>().map_or(json!(word == "true"), |n| json!(n)) } else { Value::Null };
        all.push(Field { name, kind, null, tag, usual });
    }
}
fn kind(from: &mut Notation) -> Kind {
    if from.is(b'[') { let each = kind(from); from.is(b']'); return Kind::List(Box::new(each)); }
    if from.is(b'{') { return Kind::Fields(list(from, b'}')); }
    if from.is(b'<') { return Kind::Within(list(from, b'>')); }
    match from.word() { "bool" => Kind::Bool, "i8" => Kind::I8, "i16" => Kind::I16, "u16" => Kind::U16, "i32" => Kind::I32, "i64" => Kind::I64, "uuid" => Kind::Uuid, "records" => Kind::Records, "text" => Kind::Text, "bytes" => Kind::Bytes, other => unreachable!("{other} is nothing a field can be") }
}

/// Writes a message. `compact`: as Kafka writes nearly all of them by now, with short numbers for how long something is and with tagged fields.
pub(crate) struct Writer { pub out: Vec<u8>, pub compact: bool }
impl Writer {
    pub fn varint(&mut self, mut n: u32) { while n > 127 { self.out.push(n as u8 | 128); n >>= 7; } self.out.push(n as u8); }
    /// How many there are of what follows; none: there is not even an empty one.
    fn many(&mut self, n: Option<usize>, short: bool) {
        if self.compact { self.varint(n.map_or(0, |n| n as u32 + 1)); }
        else if short { self.out.extend(n.map_or(-1, |n| n as i16).to_be_bytes()); }
        else { self.out.extend(n.map_or(-1, |n| n as i32).to_be_bytes()); }
    }
    pub fn text(&mut self, text: Option<&str>) { self.many(text.map(str::len), true); self.out.extend(text.unwrap_or("").as_bytes()); }
    pub fn fields(&mut self, fields: &[Field], from: &Value) {
        for field in fields.iter().filter(|f| f.tag.is_none()) { self.put(field, &from[field.name]); }
        // (What has a number is said by nobody here, and is then as Kafka takes it to be.)
        if self.compact { self.out.push(0); }
    }
    fn put(&mut self, field: &Field, value: &Value) {
        let value = if value.is_null() { &field.usual } else { value };
        self.one(&field.kind, value, field.null);
    }
    fn one(&mut self, kind: &Kind, value: &Value, null: bool) {
        let n = value.as_i64().unwrap_or(0);
        match kind {
            Kind::Bool => self.out.push(u8::from(value == &json!(true))),
            Kind::I8 => self.out.push(n as u8),
            Kind::I16 | Kind::U16 => self.out.extend((n as i16).to_be_bytes()),
            Kind::I32 => self.out.extend((n as i32).to_be_bytes()),
            Kind::I64 => self.out.extend(n.to_be_bytes()),
            Kind::Uuid => self.out.extend(value.as_str().map_or(vec![0; 16], |id| unbase64(&id.replace('-', "+").replace('_', "/")))),
            Kind::Text => self.text(value.as_str().or(if null { None } else { Some("") })),
            Kind::Bytes => { let said = value.as_str().unwrap_or(""); self.many(Some(said.len()), false); self.out.extend(said.as_bytes()); }
            Kind::Records => { let records = batch(value); self.many(Some(records.len()), false); self.out.extend(records); }
            Kind::List(each) => {
                let items = value.as_array();
                self.many(items.map(Vec::len).or(if null { None } else { Some(0) }), false);
                for item in items.into_iter().flatten() { self.one(each, item, false); }
            }
            Kind::Fields(fields) => self.fields(fields, value),
            Kind::Within(_) => self.many(None, false), // nobody here sends one
        }
    }
}

/// Reads an answer, or a batch of records, from its beginning to its end.
pub struct Reader<'a> { pub bytes: &'a [u8], pub at: usize, pub(crate) compact: bool }
impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> { Reader { bytes, at: 0, compact: false } }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let part = self.bytes.get(self.at..).and_then(|rest| rest.get(..n)).ok_or_else(|| Error::status(502, "What Kafka answered ends too early"))?;
        self.at += n;
        Ok(part)
    }
    pub fn i8(&mut self) -> Result<i8> { Ok(self.take(1)?[0] as i8) }
    pub fn i16(&mut self) -> Result<i16> { Ok(i16::from_be_bytes(self.take(2)?.try_into().unwrap())) }
    pub fn i32(&mut self) -> Result<i32> { Ok(i32::from_be_bytes(self.take(4)?.try_into().unwrap())) }
    pub fn i64(&mut self) -> Result<i64> { Ok(i64::from_be_bytes(self.take(8)?.try_into().unwrap())) }
    pub fn varint(&mut self) -> Result<u64> {
        let (mut n, mut shift) = (0u64, 0);
        loop {
            let byte = self.take(1)?[0];
            n |= u64::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 || shift > 63 { return Ok(n); }
        }
    }
    /// A number that may be below zero, as records have them.
    pub fn zigzag(&mut self) -> Result<i64> { let n = self.varint()?; Ok((n >> 1) as i64 ^ -((n & 1) as i64)) }
    fn many(&mut self, short: bool) -> Result<Option<usize>> {
        let n = if self.compact { self.varint()? as i64 - 1 } else if short { self.i16()?.into() } else { self.i32()?.into() };
        Ok(usize::try_from(n).ok())
    }
    pub fn text(&mut self) -> Result<Option<String>> { Ok(match self.many(true)? { None => None, Some(n) => Some(String::from_utf8_lossy(self.take(n)?).into_owned()) }) }
    pub(crate) fn fields(&mut self, fields: &[Field]) -> Result<Value> {
        let mut all = Map::new();
        for field in fields.iter().filter(|f| f.tag.is_none()) { all.insert(field.name.into(), self.one(&field.kind)?); }
        if self.compact {
            for _ in 0..self.varint()? {
                let (tag, size) = (self.varint()? as u32, self.varint()? as usize);
                let mut one = Reader { bytes: &self.bytes[..self.at + size.min(self.bytes.len() - self.at)], at: self.at, compact: true };
                if let Some(field) = fields.iter().find(|f| f.tag == Some(tag)) { all.insert(field.name.into(), one.one(&field.kind)?); }
                self.take(size)?;
            }
        }
        Ok(Value::Object(all))
    }
    fn one(&mut self, kind: &Kind) -> Result<Value> {
        Ok(match kind {
            Kind::Bool => json!(self.i8()? != 0),
            Kind::I8 => json!(self.i8()?),
            Kind::I16 => json!(self.i16()?),
            Kind::U16 => json!(self.i16()? as u16),
            Kind::I32 => json!(self.i32()?),
            Kind::I64 => json!(self.i64()?),
            Kind::Text => json!(self.text()?),
            Kind::Bytes => { let size = self.many(false)?.unwrap_or(0); json!(String::from_utf8_lossy(self.take(size)?)) }
            Kind::Uuid => json!(uuid(self.take(16)?)),
            // Where in the answer they are: they are read there, and not made JSON first.
            Kind::Records => { let size = self.many(false)?.unwrap_or(0); let from = self.at; self.take(size)?; json!([from, self.at]) }
            Kind::List(each) => match self.many(false)? {
                None => Value::Null,
                Some(many) => { let mut all = Vec::with_capacity(many.min(10_000)); for _ in 0..many { all.push(self.one(each)?); } Value::Array(all) }
            },
            Kind::Fields(fields) => self.fields(fields)?,
            // Members write this for each other, and Kafka hands it on unread: what is no consumer's, as of a worker of Kafka Connect, is not known here, and the rest of the answer is.
            Kind::Within(fields) => match self.many(false)? { Some(size) if size > 0 => Reader::new(self.take(size)?).fields(fields).unwrap_or(Value::Null), _ => Value::Null },
        })
    }
}

/// As Kafka writes them: 22 letters.
fn uuid(bytes: &[u8]) -> String {
    let letter = |n: u32| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"[n as usize & 63] as char;
    let bits = |i: usize| (0..6).fold(0u32, |all, k| { let at = i * 6 + k; all << 1 | bytes.get(at / 8).map_or(0, |byte| u32::from(byte >> (7 - at % 8) & 1)) });
    (0..22).map(|i| letter(bits(i))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_members_write_for_each_other_may_be_of_another_kind() {
        let member = fields("inside:<version:i16 topics:[text]> after:i32");
        let read = |inside: &[u8]| Reader::new(&[&(inside.len() as i32).to_be_bytes()[..], inside, &7i32.to_be_bytes()].concat()).fields(&member).unwrap();
        assert_eq!(read(&[0, 1, 0, 0, 0, 1, 0, 2, b'h', b'i']), json!({ "inside": { "version": 1, "topics": ["hi"] }, "after": 7 }));
        // (A worker of Kafka Connect: its version, and where it is reached.)
        assert_eq!(read(&[0, 1, 0, 21, b'h', b't', b't', b'p']), json!({ "inside": null, "after": 7 }));
    }
}
