//! What was written with a schema of the registry, as JSON: Avro, Protobuf, and JSON Schema. Such a key or value begins with a zero and the number of its schema (four bytes), as Confluent's libraries and all that go by them write it.
use appd::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The number of the schema, and what was written with it.
pub fn by(bytes: &[u8]) -> Option<(i64, &[u8])> { match bytes { [0, a, b, c, d, rest @ ..] => Some((i64::from(u32::from_be_bytes([*a, *b, *c, *d])), rest)), _ => None } }

/// The schemas that were asked for while this request is handled: hardly ever more than one or two.
pub struct Schemas<'a> { cluster: &'a str, known: RefCell<BTreeMap<i64, Option<Rc<Schema>>>> }
pub struct Schema { pub about: Value, types: Types }
enum Types { Avro(Value, BTreeMap<String, Value>), Protobuf(Files), Json }

impl Schema {
    pub fn kind(&self) -> &'static str { match self.types { Types::Avro(..) => "avro", Types::Protobuf(_) => "protobuf", Types::Json => "json-schema" } }
}
impl<'a> Schemas<'a> {
    pub fn of(cluster: &'a str) -> Self { Schemas { cluster, known: Default::default() } }

    /// What it says, and by which schema. None: it only looks as if it had one, or nobody can say which that is.
    pub fn read(&self, bytes: &[u8]) -> Option<(Rc<Schema>, core::result::Result<Value, String>)> {
        let (id, rest) = by(bytes)?;
        let schema = self.known.borrow_mut().entry(id).or_insert_with(|| schema(self.cluster, id).ok().flatten().map(Rc::new)).clone()?;
        let mut from = Bytes { all: rest, at: 0, items: 0 };
        let is = match &schema.types {
            Types::Json => serde_json::from_slice(rest).map_err(|e| format!("This is no JSON: {e}")),
            Types::Avro(of, names) => from.avro(of, names, "", 0),
            Types::Protobuf(files) => from.message_of(files).and_then(|name| from.protobuf(files, &name, rest.len(), 0)),
        };
        Some((schema, is))
    }
}

fn schema(cluster: &str, id: i64) -> Result<Option<Schema>> {
    let Some(about) = found(call("schemas", "schema", json!([cluster, { "id": id }])))? else { return Ok(None) };
    let types = match about["kind"].as_str() {
        Some("protobuf") => { let mut files = Files::default(); for file in list(&about["files"]) { files.add(&kafka::unbase64(&text(&file))); } files.settle(); Types::Protobuf(files) }
        Some("json-schema") => Types::Json,
        _ => {
            let mut names = BTreeMap::new();
            for one in list(&about["others"]).iter().map(text).chain([text(&about["text"])]) { named(&parse(&one), "", &mut names); }
            Types::Avro(parse(&text(&about["text"])), names)
        }
    };
    Ok(Some(Schema { about: json!({ "id": id, "subject": about["subject"], "version": about["version"] }), types }))
}

/// What is read, from the front. `items`: how many there were in lists so far, since a few bytes can say that they are millions.
struct Bytes<'a> { all: &'a [u8], at: usize, items: usize }
type Read<T> = core::result::Result<T, String>;
const DEEP: usize = 64;
const ITEMS: usize = 200_000;

impl<'a> Bytes<'a> {
    fn take(&mut self, many: usize) -> Read<&'a [u8]> {
        let some = self.at.checked_add(many).and_then(|end| self.all.get(self.at..end)).ok_or("It ends too early: it was written with another schema")?;
        self.at += many;
        Ok(some)
    }
    fn fixed<const N: usize>(&mut self) -> Read<[u8; N]> { Ok(self.take(N)?.try_into().unwrap()) }
    fn varint(&mut self) -> Read<u64> {
        let mut all = 0u64;
        for shift in (0..70).step_by(7) {
            let byte = self.take(1)?[0];
            all |= u64::from(byte & 127).checked_shl(shift).unwrap_or(0);
            if byte < 128 { return Ok(all); }
        }
        Err("A number in it has no end".into())
    }
    fn long(&mut self) -> Read<i64> { let n = self.varint()?; Ok((n >> 1) as i64 ^ -((n & 1) as i64)) }
    fn block(&mut self) -> Read<&'a [u8]> { let many = self.long()?; self.take(usize::try_from(many).map_err(|_| "A length in it is less than nothing")?) }
    fn one_more(&mut self) -> Read<()> { self.items += 1; if self.items > ITEMS { Err(format!("There are more than {ITEMS} items in it")) } else { Ok(()) } }
}

// ---- Avro

/// The records, enums and fixed types in a schema, by their full name: others of its types say only that.
fn named(schema: &Value, space: &str, all: &mut BTreeMap<String, Value>) {
    match schema {
        Value::Array(some) => for one in some { named(one, space, all); },
        Value::Object(_) => {
            let mut space = space.to_string();
            if matches!(schema["type"].as_str(), Some("record" | "enum" | "fixed" | "error")) {
                let name = full(&text(&schema["name"]), schema["namespace"].as_str().unwrap_or(&space));
                space = name.rsplit_once('.').map_or(String::new(), |(space, _)| space.to_string());
                all.insert(name, schema.clone());
            }
            for field in list(&schema["fields"]) { named(&field["type"], &space, all); }
            for of in ["items", "values", "type"] { if !schema[of].is_string() { named(&schema[of], &space, all); } }
        }
        _ => {}
    }
}
fn full(name: &str, space: &str) -> String { if name.contains('.') || space.is_empty() { name.into() } else { format!("{space}.{name}") } }

impl Bytes<'_> {
    fn avro(&mut self, schema: &Value, names: &BTreeMap<String, Value>, space: &str, deep: usize) -> Read<Value> {
        if deep > DEEP { return Err("It is too deep".into()); }
        if let Value::Array(some) = schema {
            let which = self.long()?;
            return self.avro(some.get(which as usize).ok_or("It is none of the types that it may be: it was written with another schema")?, names, space, deep + 1);
        }
        let kind = schema.as_str().or(schema["type"].as_str());
        Ok(match kind {
            Some("null") => Value::Null,
            Some("boolean") => json!(self.take(1)?[0] != 0),
            Some("int" | "long") => json!(self.long()?),
            Some("float") => json!(f32::from_le_bytes(self.fixed()?).to_string().parse::<f64>().ok()),
            Some("double") => json!(f64::from_le_bytes(self.fixed()?)),
            Some("string") => json!(String::from_utf8_lossy(self.block()?)),
            Some("bytes") => { let bytes = self.block()?; bytes_of(schema, bytes) }
            Some("fixed") => { let bytes = self.take(int(&schema["size"]) as usize)?; bytes_of(schema, bytes) }
            Some("enum") => { let which = self.long()?; schema["symbols"].get(which as usize).cloned().ok_or("It is no value of its enum: it was written with another schema")? }
            Some("array") => {
                let mut all = vec![];
                self.blocks(|from| { all.push(from.avro(&schema["items"], names, space, deep + 1)?); Ok(()) })?;
                json!(all)
            }
            Some("map") => {
                let mut all = Map::new();
                self.blocks(|from| { let name = String::from_utf8_lossy(from.block()?).into_owned(); all.insert(name, from.avro(&schema["values"], names, space, deep + 1)?); Ok(()) })?;
                Value::Object(all)
            }
            Some("record" | "error") => {
                let name = full(&text(&schema["name"]), schema["namespace"].as_str().unwrap_or(space));
                let space = name.rsplit_once('.').map_or("", |(space, _)| space);
                let mut all = Map::new();
                for field in schema["fields"].as_array().into_iter().flatten() { all.insert(text(&field["name"]), self.avro(&field["type"], names, space, deep + 1)?); }
                Value::Object(all)
            }
            Some(name) => { let of = names.get(&full(name, space)).or(names.get(name)).ok_or_else(|| format!("Its schema says nothing of \"{name}\""))?; self.avro(of, names, space, deep + 1)? }
            // `{ "type": { "type": "array", … } }`
            None => self.avro(&schema["type"], names, space, deep + 1)?,
        })
    }
    /// Lists come in pieces, each with how many it has, until one has none. (Less than nothing: then how many bytes it has stands there too.)
    fn blocks(&mut self, mut each: impl FnMut(&mut Self) -> Read<()>) -> Read<()> {
        loop {
            let many = self.long()?;
            if many == 0 { return Ok(()); }
            if many < 0 { self.long()?; }
            for _ in 0..many.unsigned_abs() { self.one_more()?; each(self)?; }
        }
    }
}
fn bytes_of(schema: &Value, bytes: &[u8]) -> Value {
    if schema["logicalType"] != "decimal" || bytes.len() > 16 || bytes.is_empty() { return json!(base64(bytes)); }
    let mut whole = if bytes[0] > 127 { [255u8; 16] } else { [0; 16] };
    whole[16 - bytes.len()..].copy_from_slice(bytes);
    let (n, scale) = (i128::from_be_bytes(whole), int(&schema["scale"]) as usize);
    let digits = format!("{:0>1$}", n.unsigned_abs(), scale + 1);
    let (before, after) = digits.split_at(digits.len() - scale);
    // (As text: a number of JSON has fewer digits than this may have.)
    json!(format!("{}{before}{}{after}", if n < 0 { "-" } else { "" }, if scale > 0 { "." } else { "" }))
}

// ---- Protobuf

/// The messages and enums of some `.proto` files, as the registry hands them out: a file is a message of Protobuf's own (`FileDescriptorProto`). By full name, with a dot in front.
#[derive(Default)]
struct Files { messages: BTreeMap<String, Message>, enums: BTreeMap<String, BTreeMap<i64, String>>, /** Of the last file, those on top and what is in them, in their order. */ top: Vec<String>, inside: BTreeMap<String, Vec<String>> }
#[derive(Default)]
struct Message { fields: BTreeMap<u64, Field>, pairs: bool }
#[derive(Clone)]
struct Field { name: String, many: bool, kind: u64, of: String }

/// What stands in a message: the number of a field, and a number or bytes.
enum Part<'a> { Number(u64), Bytes(&'a [u8]) }
impl<'a> Bytes<'a> {
    fn part(&mut self) -> Read<(u64, Part<'a>)> {
        let key = self.varint()?;
        Ok((key >> 3, match key & 7 {
            0 => Part::Number(self.varint()?),
            1 => Part::Number(u64::from_le_bytes(self.fixed()?)),
            2 => { let many = self.varint()?; Part::Bytes(self.take(usize::try_from(many).map_err(|_| "A length in it is too large")?)?) }
            5 => Part::Number(u32::from_le_bytes(self.fixed()?).into()),
            _ => return Err("It has a part of a kind that cannot be read: it was written with another schema".into()),
        }))
    }
}
/// All parts of a description. (One that cannot be read describes nothing.)
fn parts(bytes: &[u8]) -> Vec<(u64, Part<'_>)> {
    let (mut from, mut all) = (Bytes { all: bytes, at: 0, items: 0 }, Vec::new());
    while from.at < bytes.len() { match from.part() { Ok(part) => all.push(part), Err(_) => break } }
    all
}
fn word(bytes: &[u8]) -> String { String::from_utf8_lossy(bytes).into_owned() }

impl Files {
    fn add(&mut self, file: &[u8]) {
        let parts = parts(file);
        let space = parts.iter().find_map(|(n, part)| match part { Part::Bytes(name) if *n == 2 => Some(format!(".{}", word(name))), _ => None }).unwrap_or_default();
        self.top.clear();
        for (n, part) in &parts { match part { Part::Bytes(is) if *n == 4 => { let name = self.message(&space, is); self.top.push(name); } Part::Bytes(is) if *n == 5 => self.choice(&space, is), _ => {} } }
    }
    fn message(&mut self, space: &str, bytes: &[u8]) -> String {
        let parts = parts(bytes);
        let name = format!("{space}.{}", parts.iter().find_map(|(n, part)| match part { Part::Bytes(name) if *n == 1 => Some(word(name)), _ => None }).unwrap_or_default());
        let mut message = Message::default();
        for (n, part) in &parts {
            let Part::Bytes(is) = part else { continue };
            match n {
                2 => { let (number, field) = field(is); message.fields.insert(number, field); }
                3 => { let inner = self.message(&name, is); self.inside.entry(name.clone()).or_default().push(inner); }
                4 => self.choice(&name, is),
                7 => message.pairs = self::parts(is).iter().any(|(n, part)| *n == 7 && matches!(part, Part::Number(1))),
                _ => {}
            }
        }
        self.messages.insert(name.clone(), message);
        name
    }
    fn choice(&mut self, space: &str, bytes: &[u8]) {
        let (mut name, mut values) = (String::new(), BTreeMap::new());
        for (n, part) in parts(bytes) {
            match part { Part::Bytes(is) if n == 1 => name = word(is), Part::Bytes(is) if n == 2 => {
                let (mut called, mut number) = (String::new(), 0);
                for (n, part) in parts(is) { match part { Part::Bytes(is) if n == 1 => called = word(is), Part::Number(is) if n == 2 => number = is as i64, _ => {} } }
                values.entry(number).or_insert(called);
            } _ => {} }
        }
        self.enums.insert(format!("{space}.{name}"), values);
    }
    /// The registry leaves the name of a type as it stands in the `.proto` file: `Why`, `Bounced.Why` or `shop.v1.Money`, and one with a dot in front is whole. It is looked for as Protobuf's compiler does,
    /// from where it stands outwards.
    fn settle(&mut self) {
        let mut whole = Vec::new();
        for (message, is) in &self.messages {
            for (number, field) in is.fields.iter().filter(|(_, field)| !field.of.is_empty() && !field.of.starts_with('.')) {
                let mut around = message.as_str();
                let found = loop {
                    let name = format!("{around}.{}", field.of);
                    if self.enums.contains_key(&name) || self.messages.contains_key(&name) || self.known(&name).is_some() { break name; }
                    match around.rfind('.') { Some(dot) => around = &around[..dot], None => break name }
                };
                whole.push((message.clone(), *number, found));
            }
        }
        for (message, number, name) in whole {
            let is_enum = self.enums.contains_key(&name);
            if let Some(field) = self.messages.get_mut(&message).and_then(|is| is.fields.get_mut(&number)) { (field.kind, field.of) = (if is_enum { 14 } else { 11 }, name); }
        }
    }
    /// Of Google's own messages, which every compiler of Protobuf knows, those that are met most.
    fn known(&self, name: &str) -> Option<Message> {
        let one = |fields: &[(u64, &str, u64)]| Some(Message { pairs: false, fields: fields.iter().map(|(n, name, kind)| (*n, Field { name: name.to_string(), many: false, kind: *kind, of: String::new() })).collect() });
        match name.strip_prefix(".google.protobuf.")? {
            "Timestamp" | "Duration" => one(&[(1, "seconds", 3), (2, "nanos", 5)]),
            "DoubleValue" => one(&[(1, "value", 1)]), "FloatValue" => one(&[(1, "value", 2)]), "Int64Value" => one(&[(1, "value", 3)]), "UInt64Value" => one(&[(1, "value", 4)]),
            "Int32Value" => one(&[(1, "value", 5)]), "UInt32Value" => one(&[(1, "value", 13)]), "BoolValue" => one(&[(1, "value", 8)]), "StringValue" => one(&[(1, "value", 9)]), "BytesValue" => one(&[(1, "value", 12)]),
            _ => None,
        }
    }
}
fn field(bytes: &[u8]) -> (u64, Field) {
    let (mut number, mut field) = (0, Field { name: String::new(), many: false, kind: 0, of: String::new() });
    for (n, part) in parts(bytes) {
        match (n, part) { (1, Part::Bytes(is)) => field.name = word(is), (3, Part::Number(is)) => number = is, (4, Part::Number(is)) => field.many = is == 3, (5, Part::Number(is)) => field.kind = is, (6, Part::Bytes(is)) => field.of = word(is), _ => {} }
    }
    (number, field)
}

impl Bytes<'_> {
    /// Which message of the file it is: its place, and that of the one in it, and so on. A zero alone is the first.
    fn message_of(&mut self, files: &Files) -> Read<String> {
        let no = || "Its schema has no such message".to_string();
        let many = self.long()?;
        let mut name = files.top.get(if many == 0 { 0 } else { self.long()? as usize }).ok_or_else(no)?;
        for _ in 1..many { let at = self.long()? as usize; name = files.inside.get(name).and_then(|inside| inside.get(at)).ok_or_else(no)?; }
        Ok(name.clone())
    }
    /// A message, as Protobuf writes it as JSON, but with the names that stand in the `.proto` file. What it does not say is left out.
    fn protobuf(&mut self, files: &Files, name: &str, until: usize, deep: usize) -> Read<Value> {
        if deep > DEEP { return Err("It is too deep".into()); }
        let own;
        let message = match files.messages.get(name) { Some(message) => message, None => { own = files.known(name).ok_or_else(|| format!("Its schema says nothing of \"{}\"", name.trim_start_matches('.')))?; &own } };
        let mut all = Map::new();
        while self.at < until {
            let (number, part) = self.part()?;
            self.one_more()?;
            let Some(field) = message.fields.get(&number) else { all.insert(number.to_string(), match part { Part::Number(n) => json!(n), Part::Bytes(bytes) => json!(base64(bytes)) }); continue };
            let mut values = Vec::new();
            match part {
                // Numbers in a list stand together, one after the other.
                Part::Bytes(bytes) if field.many && !matches!(field.kind, 9 | 11 | 12) => {
                    let mut from = Bytes { all: bytes, at: 0, items: self.items };
                    while from.at < bytes.len() {
                        from.one_more()?;
                        let n = match field.kind { 1 | 6 | 16 => u64::from_le_bytes(from.fixed()?), 2 | 7 | 15 => u32::from_le_bytes(from.fixed()?).into(), _ => from.varint()? };
                        values.push(number_of(files, field, n));
                    }
                    self.items = from.items;
                }
                Part::Number(n) => values.push(number_of(files, field, n)),
                Part::Bytes(bytes) => values.push(match field.kind {
                    11 => { let mut from = Bytes { all: bytes, at: 0, items: self.items }; let is = from.protobuf(files, &field.of, bytes.len(), deep + 1)?; self.items = from.items; is }
                    9 => json!(word(bytes)),
                    _ => json!(base64(bytes)),
                }),
            }
            if !field.many { for value in values { all.insert(field.name.clone(), value); } continue; }
            let pairs = files.messages.get(&field.of).is_some_and(|of| of.pairs);
            let list = all.entry(field.name.clone()).or_insert_with(|| if pairs { json!({}) } else { json!([]) });
            for mut value in values {
                match list { Value::Object(pairs) => { pairs.insert(text(&value["key"]), value["value"].take()); } Value::Array(items) => items.push(value), _ => {} }
            }
        }
        Ok(Value::Object(all))
    }
}
fn number_of(files: &Files, field: &Field, n: u64) -> Value {
    match field.kind {
        1 => json!(f64::from_bits(n)),
        2 => json!(f32::from_bits(n as u32).to_string().parse::<f64>().ok()),
        3 | 16 => json!(n as i64),
        5 | 15 => json!(n as i32),
        17 | 18 => json!((n >> 1) as i64 ^ -((n & 1) as i64)),
        8 => json!(n != 0),
        14 => files.enums.get(&field.of).and_then(|names| names.get(&(n as i64))).map_or(json!(n as i64), |name| json!(name)),
        _ => json!(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(all: &[u8]) -> Bytes<'_> { Bytes { all, at: 0, items: 0 } }

    /// The descriptions are those of a real registry (cp-schema-registry 8.4.1): the names of types in them are as they stand in the files.
    #[test]
    fn protobuf_is_read_with_the_names_of_its_types_as_they_stand_in_the_file() {
        let mut files = Files::default();
        files.add(b"\n\x07default\x12\x07shop.v1\"|\n\x07Bounced\x12\r\n\x07address\x18\x01(\t\x12\x0e\n\x03why\x18\x02(\x0e2\x03Why\x12\r\n\x05tried\x18\x03 \x03(\t\x12\x08\n\x02at\x18\x04(\x03\"9\n\x03Why\x12\x0b\n\x07UNKNOWN\x10\x00\x12\x13\n\x0fNO_SUCH_ADDRESS\x10\x01\x12\x10\n\x0cMAILBOX_FULL\x10\x02b\x06proto3");
        files.settle();
        let said = b"\x0a\x03a@b\x10\x02\x1a\x03mx1\x1a\x03mx2\x20\x07";
        assert_eq!(bytes(said).protobuf(&files, ".shop.v1.Bounced", said.len(), 0), Ok(json!({ "address": "a@b", "why": "MAILBOX_FULL", "tried": ["mx1", "mx2"], "at": 7 })));

        let mut files = Files::default();
        files.add(b"\n\x07default\x12\x07shop.v1\"$\n\x05Money\x12\x0b\n\x05cents\x18\x01(\x03\x12\x0e\n\x08currency\x18\x02(\tb\x06proto3");
        files.add(b"\n\x07default\x12\x07shop.v1\x1a\x13shop/v1/money.proto\"9\n\x05Label\x12\x0b\n\x05order\x18\x01(\t\x12\r\n\x07carrier\x18\x02(\t\x12\x14\n\x07postage\x18\x03(\x0b2\x05Moneyb\x06proto3");
        files.settle();
        // (A zero alone: the first message of the last file.)
        assert_eq!(bytes(&[0]).message_of(&files), Ok(".shop.v1.Label".into()));
        let said = b"\x0a\x01o\x1a\x07\x08\xac\x02\x12\x02EU";
        assert_eq!(bytes(said).protobuf(&files, ".shop.v1.Label", said.len(), 0), Ok(json!({ "order": "o", "postage": { "cents": 300, "currency": "EU" } })));
        // What was cut off is said, and not made up.
        assert!(bytes(&said[..6]).protobuf(&files, ".shop.v1.Label", 6, 0).is_err());
    }

    #[test]
    fn avro_is_read_as_its_schema_says() {
        let of = json!({ "type": "record", "name": "Score", "namespace": "shop", "fields": [{ "name": "order", "type": "string" }, { "name": "score", "type": "double" },
            { "name": "decision", "type": { "type": "enum", "name": "Decision", "symbols": ["PASS", "HOLD"] } }, { "name": "before", "type": ["null", "Decision"] }, { "name": "reasons", "type": { "type": "array", "items": "string" } }] });
        let mut names = BTreeMap::new();
        named(&of, "", &mut names);
        let mut said = vec![2, b'o'];
        said.extend(0.5f64.to_le_bytes());
        said.extend([2, 2, 0, 2, 4, b'h', b'i', 0]);
        assert_eq!(bytes(&said).avro(&of, &names, "", 0), Ok(json!({ "order": "o", "score": 0.5, "decision": "HOLD", "before": "PASS", "reasons": ["hi"] })));
        assert!(bytes(&said[..5]).avro(&of, &names, "", 0).is_err());
        // (Four thousand million items in five bytes.)
        assert!(bytes(&[0x80, 0x80, 0x80, 0x80, 0x20]).avro(&json!({ "type": "array", "items": "null" }), &names, "", 0).is_err());
    }
}
