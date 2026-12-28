//! Records as Kafka stores them and hands them out: in batches, each compressed as its producer wished.
use crate::codec::Reader;
use appd::{int, list, text, Result, Value};
use std::io::Read;

pub struct Record<'a> {
    pub offset: i64,
    /// Milliseconds since 1970: when its producer made it, or the broker took it.
    pub time: i64,
    pub key: Option<&'a [u8]>,
    pub value: Option<&'a [u8]>,
    headers: &'a [u8],
}
impl<'a> Record<'a> {
    pub fn headers(&self) -> Result<Vec<(&'a [u8], Option<&'a [u8]>)>> {
        let mut from = Reader::new(self.headers);
        (0..from.zigzag()?).map(|_| Ok((part(&mut from)?.unwrap_or_default(), part(&mut from)?))).collect()
    }
}
/// What is in a batch, for whoever goes through them.
pub enum Found<'a> {
    /// `packed`: how its producer compressed it.
    Record(Record<'a>, Option<&'static str>),
    /// A batch that cannot be read: its first offset, how many records are in it, when, how it is compressed, and why.
    Unreadable { offset: i64, many: i64, time: i64, packed: &'static str, why: String },
}

const PACKED: [&str; 5] = ["", "gzip", "snappy", "lz4", "zstd"];

/// Every record in `bytes` from the offset `from` on, until `each` says no. A broker sends whole batches as they were stored: so the first may begin
/// earlier, and the last may be cut off. Gives the offset to go on from.
pub fn records(bytes: &[u8], from: i64, mut each: impl FnMut(Found) -> Result<bool>) -> Result<i64> {
    let (mut all, mut next) = (Reader::new(bytes), from);
    while bytes.len() - all.at > 61 {
        let base = all.i64()?;
        let size = all.i32()? as usize;
        if bytes.len() - all.at < size { break; }
        let mut batch = Reader::new(all.take(size)?);
        batch.take(4 + 1 + 4)?; // the leader's epoch, the format, the checksum
        let kind = batch.i16()?;
        let last = base + i64::from(batch.i32()?);
        let (first_time, last_time) = (batch.i64()?, batch.i64()?);
        batch.take(8 + 2 + 4)?; // by which producer
        let many = batch.i32()?;
        // One that was looked at already, or the mark at the end of a transaction.
        if last < from || kind & 0x20 != 0 { next = next.max(last + 1); continue; }
        let packed = (kind & 7 != 0).then(|| PACKED.get(kind as usize & 7).copied().unwrap_or("something unknown"));
        let unpacked;
        if let Some(how) = packed {
            match unpack(how, &batch.bytes[batch.at..]) {
                Ok(bytes) => { unpacked = bytes; batch = Reader::new(&unpacked); }
                Err(why) => {
                    if !each(Found::Unreadable { offset: base, many: many.into(), time: last_time, packed: how, why })? { return Ok(next); }
                    next = last + 1;
                    continue;
                }
            }
        }
        for _ in 0..many {
            let size = batch.zigzag()? as usize;
            let mut one = Reader::new(batch.take(size)?);
            one.i8()?;
            let after = one.zigzag()?;
            let offset = base + one.zigzag()?;
            if offset < from { continue; }
            let (key, value) = (part(&mut one)?, part(&mut one)?);
            // (The broker's clock counts where the topic says so: then all of a batch have the time it came in.)
            let time = if kind & 8 != 0 { last_time } else { first_time + after };
            if !each(Found::Record(Record { offset, time, key, value, headers: &one.bytes[one.at..] }, packed))? { return Ok(next); }
            next = offset + 1;
        }
        next = next.max(last + 1);
    }
    Ok(next)
}

fn part<'a>(from: &mut Reader<'a>) -> Result<Option<&'a [u8]>> { match from.zigzag()? { n if n < 0 => Ok(None), n => Ok(Some(from.take(n as usize)?)) } }

/// No batch is larger than this when it is unpacked: a few bytes can say that they are gigabytes.
const MOST: usize = 32 << 20;

type Unpacked = core::result::Result<Vec<u8>, String>;
fn unpack(how: &str, bytes: &[u8]) -> Unpacked {
    match how {
        "gzip" => gzip(bytes),
        "snappy" => snappy(bytes),
        "lz4" => lz4(bytes),
        "zstd" => {
            let mut out = Vec::new();
            let from = ruzstd::decoding::StreamingDecoder::new(bytes).map_err(|e| e.to_string())?;
            from.take(MOST as u64 + 1).read_to_end(&mut out).map_err(|e| e.to_string())?;
            fits(Vec::new(), &out)
        }
        _ => Err(format!("It is compressed with {how}, which cannot be read here yet")),
    }
}

fn gzip(bytes: &[u8]) -> Unpacked {
    let short = || "It ends too early".to_string();
    let flags = match bytes { [0x1f, 0x8b, 8, flags, ..] => *flags, _ => return Err("It does not begin as gzip does".into()) };
    // Behind ten bytes, what was said about the file it was made of, if there was one.
    let mut at = 10;
    if flags & 4 != 0 { at += 2 + bytes.get(at..at + 2).map(|n| usize::from(n[0]) | usize::from(n[1]) << 8).ok_or_else(short)?; }
    for flag in [8, 16] { if flags & flag != 0 { at += 1 + bytes.get(at..).and_then(|rest| rest.iter().position(|b| *b == 0)).ok_or_else(short)?; } }
    if flags & 2 != 0 { at += 2; }
    miniz_oxide::inflate::decompress_to_vec_with_limit(bytes.get(at..).ok_or_else(short)?, MOST).map_err(|e| e.to_string())
}

/// Java's producers cut what they compress into pieces, each with its length before it; others compress it as one.
fn snappy(bytes: &[u8]) -> Unpacked {
    let one = |bytes: &[u8]| match snap::raw::decompress_len(bytes) {
        Ok(size) if size > MOST => Err(too_much()),
        _ => snap::raw::Decoder::new().decompress_vec(bytes).map_err(|e| e.to_string()),
    };
    let Some(pieces) = bytes.strip_prefix(b"\x82SNAPPY\0") else { return one(bytes) };
    let (mut from, mut out) = (Reader::new(pieces), Vec::new());
    from.i64().map_err(|e| e.message)?; // two versions
    while from.at < pieces.len() {
        let piece = from.i32().and_then(|size| from.take(size as usize)).map_err(|e| e.message)?;
        out = fits(out, &one(piece)?)?;
    }
    Ok(out)
}

/// The frame around lz4's blocks. The crate reads it too, if it may bring another crate for the checksum in it; the one that Kafka puts
/// around all of a batch says the same.
fn lz4(bytes: &[u8]) -> Unpacked {
    let short = || "It ends too early".to_string();
    let (flags, size) = match bytes { [4, 0x22, 0x4d, 0x18, flags, size, ..] => (*flags, 1usize << (8 + 2 * (size >> 4 & 7))), _ => return Err("It does not begin as lz4 does".into()) };
    let is = |bit: u8| flags & bit != 0;
    let (mut at, mut out) = (7 + if is(8) { 8 } else { 0 } + if is(1) { 4 } else { 0 }, Vec::new());
    loop {
        let length = u32::from_le_bytes(bytes.get(at..at + 4).ok_or_else(short)?.try_into().unwrap());
        if length == 0 { return Ok(out); }
        let (plain, length) = (length >> 31 == 1, (length & 0x7fff_ffff) as usize);
        let block = bytes.get(at + 4..).and_then(|rest| rest.get(..length)).ok_or_else(short)?;
        at += 4 + length + if is(16) { 4 } else { 0 };
        // A block may go back to what stood in those before it.
        let before = if is(32) { &[][..] } else { &out[out.len().saturating_sub(65_536)..] };
        let more = if plain { block.to_vec() } else { lz4_flex::block::decompress_with_dict(block, size, before).map_err(|e| e.to_string())? };
        out = fits(out, &more)?;
    }
}

fn fits(mut out: Vec<u8>, more: &[u8]) -> Unpacked {
    if out.len() + more.len() > MOST { return Err(too_much()); }
    out.extend(more);
    Ok(out)
}
fn too_much() -> String { format!("Unpacked it is more than {} MB", MOST >> 20) }

/// Records to be sent, as Kafka stores them (`all`). Each has a `time`, a `key` and a `value` (text, `{ "base64": … }`, or null) and `headers` (`[{ "name", "value" }]`).
/// `by`: the producer, as Kafka named it (`InitProducerId`). It knows a batch it has from the same one, for a day unless it is set up otherwise (`producer.id.expiration.ms`), so
/// what is sent twice is there once.
pub fn batch(sent: &Value) -> Vec<u8> {
    fn zigzag(out: &mut Vec<u8>, n: i64) { let mut n = (n << 1 ^ n >> 63) as u64; while n > 127 { out.push(n as u8 | 128); n >>= 7; } out.push(n as u8); }
    fn part(out: &mut Vec<u8>, value: &Value) {
        match bytes(value) { None => zigzag(out, -1), Some(bytes) => { zigzag(out, bytes.len() as i64); out.extend(bytes); } }
    }
    let (records, mut all) = (list(&sent["all"]), Vec::new());
    let time = |r: Option<&Value>| r.map_or(0, |r| int(&r["time"])).to_be_bytes();
    all.extend(0i16.to_be_bytes()); // it is not compressed
    all.extend((records.len() as i32 - 1).to_be_bytes());
    all.extend(time(records.first()));
    all.extend(time(records.last()));
    all.extend(int(&sent["by"]["producerId"]).to_be_bytes());
    all.extend((int(&sent["by"]["producerEpoch"]) as i16).to_be_bytes());
    all.extend(0i32.to_be_bytes()); // the first batch this producer sends there, and the only one
    all.extend((records.len() as i32).to_be_bytes());
    for (n, record) in records.iter().enumerate() {
        let mut one = vec![0];
        zigzag(&mut one, int(&record["time"]) - int(&records[0]["time"]));
        zigzag(&mut one, n as i64);
        part(&mut one, &record["key"]);
        part(&mut one, &record["value"]);
        let headers = list(&record["headers"]);
        zigzag(&mut one, headers.len() as i64);
        for header in headers { part(&mut one, &header["name"]); part(&mut one, &header["value"]); }
        zigzag(&mut all, one.len() as i64);
        all.extend(one);
    }
    let mut out = vec![0; 8]; // the broker says which offset it has
    out.extend((all.len() as i32 + 9).to_be_bytes());
    out.extend((-1i32).to_be_bytes());
    out.push(2);
    out.extend(crc32c::crc32c(&all).to_be_bytes());
    out.extend(all);
    out
}

/// A key or a value as it was typed: the bytes that are sent.
pub fn bytes(value: &Value) -> Option<Vec<u8>> {
    match value {
        Value::Null => None,
        Value::Object(_) => Some(unbase64(&text(&value["base64"]))),
        _ => Some(text(value).into()),
    }
}
pub fn unbase64(text: &str) -> Vec<u8> {
    let bits: Vec<u32> = text.bytes().filter_map(|b| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".iter().position(|l| *l == b)).map(|n| n as u32).collect();
    bits.chunks(4).flat_map(|four| { let n = four.iter().enumerate().fold(0, |all, (i, n)| all | n << (18 - 6 * i)); (0..four.len().saturating_sub(1)).map(move |i| (n >> (16 - 8 * i)) as u8) }).collect()
}
