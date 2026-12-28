//! How the components of this application talk to Kafka: over a connection the composition allows them (`connect`), in Kafka's own protocol.
//!
//! `messages.rs` says which messages there are and what is in them, `codec.rs` makes JSON of them and back, `records.rs` reads and writes
//! what is stored in a topic, and `connection.rs` signs in where a cluster wants to know who is there. Nothing here knows what it is shown for.
mod codec;
mod connection;
mod errors;
mod groups;
mod messages;
mod records;

pub use errors::{error, fault, no, went, Went, UNASKED};
pub use groups::{groups, Group};
pub use records::{batch, bytes, records, unbase64, Found, Record};

use appd::{call, Error, int, json, Line, list, Map, Refusal, register, Request, respond, Result, text, uuid, Value};
use connection::{connected, hear, send};
use messages::Message;
use std::collections::BTreeMap;

/// Whichever broker: the first that the composition names.
pub const ANY: i64 = -1;

/// A cluster, for one request: the connections there are to its brokers. One that did not answer is not tried again: whoever is there does so in a moment, and whoever is not would be waited for with every question.
pub struct Cluster { name: String, lines: BTreeMap<i64, Result<Line>>, at: BTreeMap<i64, String>, by: Option<String>, pub controller: i64 }

/// An answer. `bytes`: all of it as it came, for whoever reads the records in it.
pub struct Told { pub is: Value, pub bytes: Vec<u8> }

impl Cluster {
    /// `name`: what the composition calls it.
    pub fn of(name: &str) -> Cluster { Cluster { name: name.into(), lines: BTreeMap::new(), at: BTreeMap::new(), by: None, controller: ANY } }

    /// Does this question change anything in Kafka? Some may be asked only to hear whether it would do it.
    pub fn changes(message: &str, asked: &Value) -> bool {
        match message.strip_prefix("HTTP ") {
            Some(method) => !only_asks(method, asked["path"].as_str().unwrap_or("")),
            None => Message::of(message).is_none_or(|m| m.changes) && asked["validateOnly"] != true,
        }
    }

    pub fn one(&mut self, to: i64, message: &str, asked: Value) -> Result<Value> { self.ask(&[(to, message, asked)]).remove(0).map(|told| told.is) }

    /// Asks several brokers at once, and one of them several things. The answers are in the order of the questions; one that cannot be reached is an answer like
    /// the others, since the rest may be worth showing.
    pub fn ask(&mut self, questions: &[(i64, &str, Value)]) -> Vec<Result<Told>> {
        let sent: Vec<Result<(i64, &Message)>> = questions.iter().map(|(to, name, asked)| {
            let message = Message::of(name).ok_or_else(|| Error::new(format!("\"{name}\" is no message of Kafka's that is known here")))?;
            send(self.line(*to)?, message, asked)?;
            Ok((*to, message))
        }).collect();
        // Each broker answers in the order it was asked.
        sent.into_iter().map(|sent| { let (to, message) = sent?; hear(self.line(to)?, message) }).collect()
    }

    fn line(&mut self, to: i64) -> Result<&Line> {
        if !self.lines.contains_key(&to) {
            let at = match to { ANY => "", _ => self.at.get(&to).ok_or_else(|| Error::status(503, format!("Broker {to} is not there")))? };
            self.lines.insert(to, connected(&self.name, at, &mut self.by).map_err(|e| Error { why: Some(errors::UNASKED.into()), ..e }));
        }
        self.lines[&to].as_ref().map_err(Error::clone)
    }

    /// Which brokers there are, and all topics or some, as Kafka's `Metadata` says it. Has to be asked before a broker is asked by its number.
    pub fn metadata(&mut self, topics: Option<&[String]>) -> Result<Value> {
        let named = topics.map(|names| names.iter().map(|name| json!({ "name": name })).collect::<Vec<_>>());
        let ask = |all: &mut Cluster| all.one(ANY, "Metadata", json!({ "topics": named }));
        // One that took the connection and then said nothing: the next that the composition names may know more. (The host does not wait for the same one again.)
        let said = match ask(self) { Err(e) if e.status == Some(504) && matches!(self.lines.remove(&ANY), Some(Ok(_))) => ask(self).map_err(|_| e), said => said }.map_err(|e| self.unasked(e))?;
        self.controller = int(&said["controllerId"]);
        self.at = list(&said["brokers"]).iter().map(|b| (int(&b["nodeId"]), format!("{}:{}", text(&b["host"]), int(&b["port"])))).collect();
        Ok(said)
    }
    pub fn brokers(&self) -> Vec<i64> { self.at.keys().copied().collect() }
    /// A broker that hangs up at the first question does not say why. It does that where it wants to know who is there, and is not told.
    fn unasked(&self, e: Error) -> Error {
        if e.status != Some(502) || e.message.ends_with(connection::HALFWAY) || !matches!(self.lines.get(&ANY), Some(Ok(line)) if line.user.is_none()) { return e; }
        Error::status(502, format!("{}. It may want somebody to sign in: \"user\" and \"password\" in the composition say who", e.message))
    }

    /// Which broker looks after each of these groups.
    pub fn coordinators(&mut self, groups: &[String]) -> Result<BTreeMap<String, i64>> {
        let said = self.one(ANY, "FindCoordinator", json!({ "keyType": 0, "coordinatorKeys": groups }))?;
        list(&said["coordinators"]).iter().map(|c| match error(&c["errorCode"], &c["errorMessage"]) { Some(e) => Err(e), None => Ok((text(&c["key"]), int(&c["nodeId"]))) }).collect()
    }
}

/// What a component is asked, by another component (`call("topics", "get", [cluster, { … }])`) or over HTTP: what to do, with which cluster, and all
/// that was said with it. What it answers is the same for both.
pub fn answers(request: &Request, does: impl Fn(&str, &str, &Value) -> Result) -> Result {
    if request.method != "fetch" { return does(&request.method, &text(request.arg(0)), request.arg(1)); }
    let http = request.http();
    let mut said = Map::new();
    for part in [http.query, http.body, http.params] { if let Value::Object(part) = part { said.extend(part); } }
    let cluster = said.remove("cluster").map(|c| text(&c)).unwrap_or_default();
    let answer = does(&request.entrypoint, &cluster, &Value::Object(said))?;
    // (What somebody else has to agree to first has not been done yet.)
    respond(if answer["change"]["outcome"] == "waits" { 202 } else { 200 }, answer)
}
/// For the activation of a component that changes something (`part`: "topics" does `topics.set`): it is asked for the same once more when somebody has agreed to it.
pub fn does(part: &str) -> Result { register("changes", "does", part, Value::Null, Some(part)).map(|()| Value::Null) }

/// A question for the component that is connected to the cluster: to a broker by its number, `null` for any, `"all"`, `"controller"`, or
/// `{ "group": … }` for whoever looks after that group.
pub fn question(to: impl Into<Value>, message: &str, asked: Value) -> Value { json!({ "to": to.into(), "message": message, "asked": asked }) }

/// A question over HTTP, for what is beside the cluster: `to` is "schemas", its Schema Registry, or "connect:main", a Kafka Connect by the name the composition gives it. It is asked of the same
/// component, and the answer is the body. (Either all that is asked at once is of this kind, or nothing.)
pub fn http(to: impl Into<Value>, method: &str, path: &str, body: Value) -> Value { question(to, &format!("HTTP {method}"), json!({ "path": path, "body": body })) }
/// Some questions there are put with a POST or a PUT, and change nothing: does this schema fit, is it there already, what is wrong with these settings.
fn only_asks(method: &str, path: &str) -> bool {
    match method {
        "GET" => true,
        "POST" => path.starts_with("/compatibility/") || path.strip_prefix("/subjects/").is_some_and(|subject| !subject.contains(['/', '?'])),
        "PUT" => path.starts_with("/connector-plugins/") && path.ends_with("/config/validate"),
        _ => false,
    }
}
/// A name as it stands in a path, whatever is in it.
pub fn in_path(name: &str) -> String { name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect() }

/// What it says: of the brokers and of these topics (`null`: all), and to each question.
pub struct Said { pub metadata: Value, answers: Vec<Value> }
pub fn look(cluster: &str, topics: Value, questions: Vec<Value>) -> Result<Said> {
    let mut said = call("kafka", "look", json!([cluster, topics, questions]))?;
    Ok(Said { metadata: said["metadata"].take(), answers: list(&said["answers"]) })
}
impl Said {
    /// The next answer. One that was asked of all brokers has a list, by `all`.
    pub fn next(&mut self) -> Result<Value> { read(self.answers.remove(0)) }
    pub fn all(&mut self) -> Vec<(i64, Result<Value>)> { list(&self.answers.remove(0)).into_iter().map(|one| (int(&one["broker"]), read(one))).collect() }
}
fn read(mut answer: Value) -> Result<Value> {
    match answer.get("refused") { Some(no) => Err(errors::refusal(no)), None => Ok(answer["is"].take()) }
}

/// What a change comes to, worked out before anything is done: on which topic or group, with what, how that was `before`, what it comes to (`did`, which is also what
/// whoever wants it is answered), and what Kafka is to be asked. Each question has to come to the same when it is asked twice: it names an offset, and not "500 before".
pub struct Work { pub on: String, pub with: Value, pub before: Value, pub did: Value, pub asks: Vec<Value> }
impl Work {
    pub fn of(on: &str, with: &Value, before: Value, did: Value, asks: Vec<Value>) -> Work {
        let mut with = with.clone();
        if let Some(with) = with.as_object_mut() { with.retain(|name, value| text(value) != on && !["try", "because", "agrees"].contains(&name.as_str())); }
        Work { on: on.into(), with, before, did, asks }
    }
}

/// Changes something, by the component that every change goes through (`changes`). `what`: which change it is (`topics.set`). Tried only (`"try": true`), it is worked out and not
/// done, and everybody who has a rule about it says what they would (`says`).
///
/// `with` may have the reason why somebody wants it (`because`). It may turn out that somebody else has to agree first: then it waits, and is worked out anew when they do, by the same component
/// (`agrees`: which change that is).
///
/// Where a host dies in the middle, all of this is run again, and `work` finds things as the first run left them: the topic is gone that was to be deleted. So `changes` is told
/// what was worked out even if that is a refusal. If it was begun before, that is gone on with, as it was worked out then.
pub fn change(cluster: &str, what: &str, with: &Value, work: impl FnOnce() -> Result<Work>) -> Result {
    let (agrees, mut asked) = (with["agrees"].as_str(), with.clone());
    if let Some(asked) = asked.as_object_mut() { asked.retain(|name, _| name != "try" && name != "agrees"); }
    // (What is wrong with each part is told by a route only. It is in the words as well for whoever agrees, and did not say any of them, and for a component that asks what would come of it.)
    let (id, work) = (agrees.map_or_else(uuid, String::from), work().map_err(|mut no| {
        if (agrees.is_some() || tries(with)) && !no.fields.is_empty() { no.message = format!("{}: {}", no.message, no.fields.iter().map(|(_, why)| why.as_str()).collect::<Vec<_>>().join("; ")); }
        no
    }));
    let of = |work: &Work| json!({ "agrees": agrees.is_some(), "asked": asked, "on": work.on, "with": work.with, "before": work.before, "did": work.did, "asks": work.asks });
    if tries(with) {
        let mut work = work?;
        let says = call("changes", "says", json!([cluster, id, what, of(&work)]))?;
        (work.did["try"], work.did["says"]) = (json!(true), says);
        return Ok(work.did);
    }
    let line = call("changes", "does", json!([cluster, id, what, match &work { Ok(work) => of(work), Err(no) => json!({ "agrees": agrees.is_some(), "no": no.message }) }]))?;
    match work { Err(no) if line.is_null() => Err(no), _ => Ok(told(line)) }
}
/// What is said of a change to whoever wants it, or agrees to it: what it comes to, and its line.
pub fn told(mut line: Value) -> Value {
    let mut did = line["did"].take();
    if let Some(line) = line.as_object_mut() { line.remove("did"); }
    did["change"] = line;
    did
}
/// A refusal of what was sent, with a reason for each part of it that is wrong.
pub fn refuse_fields<T>(status: u16, message: impl Into<String>, wrong: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Result<T> {
    Err(wrong.into_iter().fold(Error::status(status, message), |e, (part, why)| e.at(part, why)))
}

/// Does whoever asks only want to know what would happen?
pub fn tries(with: &Value) -> bool { with["try"] == true || with["try"] == "true" }

/// What is known only once it is done: which offsets the messages have.
pub fn came_to(did: &mut Value, asks: &[Value], answers: &[Value]) {
    for (asked, told) in asks.iter().zip(answers).filter(|(asked, _)| asked["message"] == "Produce") {
        let (partition, first) = (&asked["asked"]["topicData"][0]["partitionData"][0]["index"], told["is"]["responses"][0]["partitionResponses"][0]["baseOffset"].as_i64().filter(|n| *n >= 0));
        for (n, one) in did["sent"].as_array_mut().into_iter().flatten().filter(|one| one["partition"] == *partition).enumerate() { one["offset"] = json!(first.map(|first| first + n as i64)); }
    }
}

/// In which of so many partitions a key belongs, as every producer has it: the hash is Kafka's own (murmur2).
pub fn partition_of(key: &[u8], many: i64) -> i64 {
    const M: u32 = 0x5bd1_e995;
    let mut h = 0x9747_b28c ^ key.len() as u32;
    let mut fours = key.chunks_exact(4);
    for four in &mut fours {
        let k = u32::from_le_bytes([four[0], four[1], four[2], four[3]]).wrapping_mul(M);
        h = h.wrapping_mul(M) ^ (k ^ k >> 24).wrapping_mul(M);
    }
    let rest = fours.remainder();
    if !rest.is_empty() { h = (h ^ rest.iter().rev().fold(0, |all, byte| all << 8 | u32::from(*byte))).wrapping_mul(M); }
    h = (h ^ h >> 13).wrapping_mul(M);
    i64::from((h ^ h >> 15) & 0x7fff_ffff) % many
}

/// The first offset there is of every partition, and the next there will be.
pub type Ends = BTreeMap<String, BTreeMap<i64, (i64, i64)>>;
/// What to ask for them, of topics as the metadata tells of them: two questions for each broker that leads some.
pub fn ends_asked(topics: &[Value]) -> Vec<Value> { [-2, -1].into_iter().flat_map(|time| offsets_asked(topics, time)).collect() }
/// What to ask for the offset of the first message since a time, in each partition. Some times mean something else: -2 the first there is, -1 the next there will be, -3 the one with the latest time.
pub fn offsets_asked(topics: &[Value], time: i64) -> Vec<Value> {
    let mut led: BTreeMap<i64, BTreeMap<String, Vec<i64>>> = BTreeMap::new();
    for topic in topics {
        for partition in list(&topic["partitions"]) {
            if int(&partition["leaderId"]) >= 0 { led.entry(int(&partition["leaderId"])).or_default().entry(text(&topic["name"])).or_default().push(int(&partition["partitionIndex"])); }
        }
    }
    let of = |topics: &BTreeMap<String, Vec<i64>>| json!({ "replicaId": -1, "topics": topics.iter().map(|(name, partitions)| json!({ "name": name, "partitions": partitions.iter().map(|p| json!({ "partitionIndex": p, "timestamp": time })).collect::<Vec<_>>() })).collect::<Vec<_>>() });
    led.iter().map(|(broker, topics)| question(*broker, "ListOffsets", of(topics))).collect()
}
/// What was said to `asked` of them. A partition that nobody told of is not in it.
pub fn ends(said: &mut Said, asked: usize) -> Ends {
    let mut all = Ends::new();
    for n in 0..asked {
        for topic in said.next().map(|told| list(&told["topics"])).unwrap_or_default() {
            let partitions = all.entry(text(&topic["name"])).or_default();
            for p in list(&topic["partitions"]).iter().filter(|p| int(&p["errorCode"]) == 0) {
                let one = partitions.entry(int(&p["partitionIndex"])).or_insert((0, 0));
                if n < asked / 2 { one.0 = int(&p["offset"]) } else { one.1 = int(&p["offset"]) }
            }
        }
    }
    all
}

/// Settings are changed: `set` says to what, `unset` which are to be as they are by default. Of what: Kafka's number for the kind, and the name.
/// `to`: the broker to ask. `now`: the settings there are.
pub fn set(cluster: &str, (kind, on): (i64, &str), to: Value, now: &[Value], with: &Value) -> Result<Work> {
    const NOT: &str = "These settings were not changed";
    let of = |name: &str| now.iter().find(|s| s["name"] == name);
    let set: Vec<(String, Option<String>)> = with["set"].as_object().into_iter().flatten().map(|(name, value)| (name.clone(), Some(text(value)))).chain(list(&with["unset"]).iter().map(|name| (text(name), None))).collect();
    if set.is_empty() { return refuse_fields(422, NOT, [("set", "Nothing was said that is to change")]); }
    let wrong: Vec<(String, &str)> = set.iter().filter_map(|(name, _)| Some((name.clone(), match of(name) { None => "There is no such setting", Some(s) if s["readOnly"] == true => "This is read when the broker starts: it is changed in its file", _ => return None }))).collect();
    if !wrong.is_empty() { return refuse_fields(422, NOT, wrong); }
    let asked = |only: bool| question(to.clone(), "IncrementalAlterConfigs", json!({ "validateOnly": only, "resources": [{ "resourceType": kind, "resourceName": on,
        "configs": set.iter().map(|(name, value)| json!({ "name": name, "configOperation": i64::from(value.is_none()), "value": value })).collect::<Vec<_>>() }] }));
    if let Some(e) = fault(&look(cluster, json!([]), vec![asked(true)])?.next()?) {
        // Kafka names the setting it does not take in what it says.
        let named: Vec<(String, String)> = set.iter().filter(|(name, _)| e.message.contains(name.as_str())).map(|(name, _)| (name.clone(), e.message.clone())).collect();
        return if named.is_empty() { Err(e) } else { refuse_fields(422, NOT, named) };
    }
    let before = Value::Object(set.iter().filter_map(|(name, _)| Some((name.clone(), of(name)?["value"].clone()))).collect());
    let after = Value::Object(set.iter().map(|(name, value)| (name.clone(), value.clone().map_or_else(|| of(name).map_or(Value::Null, |s| s["default"].clone()), |v| json!(v)))).collect());
    Ok(Work::of(on, with, before.clone(), json!({ "before": before, "after": after }), vec![asked(false)]))
}

/// Settings as they are shown, of whatever Kafka's `DescribeConfigs` tells them.
pub fn settings(configs: &Value) -> Vec<Value> {
    const KINDS: [&str; 10] = ["", "boolean", "text", "int", "short", "long", "double", "list", "class", "password"];
    // Where a value comes from: said for this one topic, broker or group; said to a broker while it ran, for one or for all; in the broker's file; nowhere.
    let from = |n: i64| match n { 1 => "topic", 2 | 7 => "broker", 3 => "brokers", 4 => "file", 6 => "group", _ => "default" };
    list(configs).iter().map(|c| {
        let usual = list(&c["synonyms"]).iter().find(|s| int(&s["source"]) == 5).map(|s| s["value"].clone());
        json!({ "name": c["name"], "value": c["value"], "kind": KINDS.get(int(&c["configType"]) as usize).unwrap_or(&""), "from": from(int(&c["configSource"])), "default": usual, "readOnly": c["readOnly"], "secret": c["isSensitive"], "says": c["documentation"].as_str().map(plain) })
    }).collect()
}
/// What Kafka and Connect say of their settings, which they write as HTML, as text: a paragraph has an empty line before it, what is in a list a dash. A `<user>` that is meant as it stands stays.
pub fn plain(html: &str) -> String {
    let (mut told, mut rest) = (String::new(), html);
    while let Some(at) = rest.find('<') {
        told += &rest[..at];
        rest = &rest[at..];
        let tag = rest.find('>').and_then(|end| Some((end + 1, match rest[1..end].split([' ', '\n']).next()?.trim_end_matches('/') {
            "p" | "/p" | "ul" | "/ul" | "ol" | "/ol" | "pre" | "/pre" => "\n\n",
            "br" => "\n",
            "li" => "\n- ",
            "/li" | "a" | "/a" | "code" | "/code" | "i" | "/i" | "em" | "/em" | "b" | "/b" | "strong" | "/strong" => "",
            _ => return None,
        })));
        let (end, is) = tag.unwrap_or((1, "<"));
        told += is;
        rest = &rest[end..];
        if is.starts_with('\n') { rest = rest.trim_start_matches(' '); }
    }
    told += rest;
    // (Somebody at Kafka forgot a semicolon.)
    for (name, is) in [("quot", "\""), ("lt", "<"), ("gt", ">"), ("mdash", "\u{2014}"), ("nbsp", " "), ("#39", "'"), ("amp", "&")] { told = told.replace(&format!("&{name};"), is).replace(&format!("&{name} "), &format!("{is} ")); }
    let mut lines: Vec<&str> = Vec::new();
    for line in told.trim().lines().map(str::trim_end) { if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) { lines.push(line); } }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_kafka_says_of_a_setting_is_text() {
        for (html, text) in [
            ("The rack. Examples: <code>RACK1</code>, <code>us-east-1d</code>", "The rack. Examples: RACK1, us-east-1d"),
            ("In order:</p><ul><li><code>scope</code> first</li><li>then <a href=\"https://kafka.apache.org/#x\">the other</a></li></ul>", "In order:\n\n- scope first\n- then the other"),
            ("One.<br/> Two.<p>Three.</p><p>Four.</p>", "One.\nTwo.\n\nThree.\n\nFour."),
            ("Thus:<pre>Let:\n\n  x = 1\n</pre>Done", "Thus:\n\nLet:\n\n  x = 1\n\nDone"),
            ("the &lt;user&gt; and &lt;client-id&gt quotas, <topic>, a < b &amp;lt; c", "the <user> and <client-id> quotas, <topic>, a < b &lt; c"),
        ] { assert_eq!(super::plain(html), text); }
    }
}
