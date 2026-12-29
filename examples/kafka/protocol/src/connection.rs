//! One connection to a broker: a question sent, an answer read, and signing in where the composition says as whom (`user`, `password`). The password is
//! not told to any component: the host does the step that takes it (ADR 121).
use crate::codec::{Reader, Writer};
use crate::messages::Message;
use crate::Told;
use appd::{connect, int, json, list, text, Error, Line, Result, Value};

/// How this application can sign in, the best first.
const WAYS: [&str; 3] = ["SCRAM-SHA-512", "SCRAM-SHA-256", "PLAIN"];

/// Said of an answer that did not come whole.
pub(crate) const HALFWAY: &str = ", in the middle of an answer";
/// No answer is larger, as Kafka takes no question that is; and so much of one is read at once.
const MOST: usize = 100 << 20;
const PART: usize = 1 << 20;

pub(crate) fn send(line: &Line, message: &Message, asked: &Value) -> Result<()> {
    let mut out = Writer { out: vec![0; 4], compact: message.compact() };
    out.out.extend(message.key.to_be_bytes());
    out.out.extend(message.version.to_be_bytes());
    out.out.extend(1i32.to_be_bytes());
    out.out.extend(4i16.to_be_bytes());
    out.out.extend(b"appd");
    if message.compact() { out.out.push(0); }
    out.fields(&message.asked(), asked);
    let size = (out.out.len() as u32 - 4).to_be_bytes();
    out.out[..4].copy_from_slice(&size);
    line.send(&out.out)
}

pub(crate) fn hear(line: &Line, message: &Message) -> Result<Told> {
    let size: [u8; 4] = line.read(4)?.try_into().map_err(|_| Error::new("four bytes are four bytes"))?;
    // It does not understand the question, and says so as TLS does (an alert): it expected that.
    if size.starts_with(&[21, 3]) { return Err(Error::status(502, format!("{} takes encrypted connections only: say \"tls\" in the composition", line.at))); }
    let size = u32::from_be_bytes(size) as usize;
    if size > MOST { return Err(Error::status(502, format!("{} is no broker of a Kafka cluster: it answers with something else", line.at))); }
    // (However little is asked for, a broker sends the first batch of messages whole. So an answer may be larger than what is read at once.)
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size { bytes.extend(line.read((size - bytes.len()).min(PART)).map_err(|e| Error { message: format!("{}{HALFWAY}", e.message), ..e })?); }
    let mut from = Reader { bytes: &bytes, at: 4, compact: message.compact() };
    if message.compact() && message.name != "ApiVersions" { from.at += 1; }
    let is = from.fields(&message.told())?;
    Ok(Told { is, bytes })
}

/// Connects, and signs in if the composition says as whom. `by`: how this cluster takes that, once it is known. Unless the composition says it (`mechanism`), it is the
/// best way that both know: a broker that does not take the one it is asked for says which it takes, and hangs up.
pub(crate) fn connected(cluster: &str, at: &str, by: &mut Option<String>) -> Result<Line> {
    // (A component that has connections of its own hears nothing else of it: the composition names no such system.)
    let line = connect(cluster, at).map_err(|e| if e.status == Some(503) && e.message.starts_with("no system ") { Error::status(404, format!("There is no cluster \"{cluster}\"")) } else { e })?;
    let Some(user) = &line.user else { return Ok(line) };
    let way = line.mechanism.clone().or_else(|| by.clone()).unwrap_or_else(|| WAYS[0].into());
    let (handshake, authenticate) = (known("SaslHandshake")?, known("SaslAuthenticate")?);
    // (Where the broker is told the password itself, the composition says this too: nothing of a component's comes before a password.)
    if way == "PLAIN" { told_the_password(&line)?; } else { send(&line, handshake, &json!({ "mechanism": way }))?; }
    let told = hear(&line, handshake)?.is;
    let takes: Vec<String> = list(&told["mechanisms"]).iter().map(text).collect();
    if takes.is_empty() { return Err(Error::status(502, format!("{} lets nobody sign in: it takes everybody, and \"user\" is not for this address, or this is the wrong port", line.at))); }
    if int(&told["errorCode"]) != 0 {
        let next = WAYS.iter().find(|way| takes.iter().any(|takes| takes == *way)).filter(|_| line.mechanism.is_none() && by.is_none());
        let Some(next) = next else { return Err(Error::status(502, format!("{} lets people sign in by {} only, and not by {}", line.at, takes.join(" or "), if line.mechanism.is_some() { way } else { WAYS.join(" or ") }))) };
        *by = Some(next.to_string());
        return connected(cluster, at, by);
    }
    let heard = || {
        let told = hear(&line, authenticate)?.is;
        if int(&told["errorCode"]) == 0 { return Ok(text(&told["authBytes"])); }
        let others: Vec<&str> = takes.iter().map(String::as_str).filter(|takes| *takes != way && WAYS.contains(takes)).collect();
        let hint = if line.mechanism.is_some() || others.is_empty() { String::new() } else { format!(", by {way}. If it was made for {}, say so in the composition: \"mechanism\"", others.join(" or ")) };
        Err(Error::status(502, format!("The password for \"{user}\" was refused by {}{hint}", line.at)))
    };
    match way.as_str() {
        "PLAIN" => { told_the_password(&line)?; heard()?; }
        _ => line.prove(&way, |said| { send(&line, authenticate, &json!({ "authBytes": said }))?; heard() })?,
    }
    *by = Some(way);
    Ok(line)
}
/// The next of the two messages with which Kafka is told a password (`says` in the composition).
fn told_the_password(line: &Line) -> Result<()> {
    line.password().map_err(|e| if e.message.contains("\"says\"") { Error { message: format!("{}. For Kafka it has two entries, which are in this console's README, to be copied", e.message), ..e } } else { e })
}
fn known(name: &str) -> Result<&'static Message> { Message::of(name).ok_or_else(|| Error::new(name)) }
