//! How a follower puts in a bucket what it lacks (`rules::Job`), in an order in which the bucket has
//! something whole at every moment: whoever starts an object there reads `leader.json` for the last
//! session, then that session's snapshot and log. Like the rules this runs in the simulation too.
use std::io::{Read, Write};

use crate::rules::{Alarm, Job, Part};

/// What is asked of a bucket. Versions are for conditional writes.
#[allow(async_fn_in_trait)]
pub trait Bucket {
    type Error;
    type Version;
    async fn get(&self, key: &str) -> Result<Option<(Vec<u8>, Self::Version)>, Self::Error>;
    /// Put it there, unless there is one.
    async fn create(&self, key: &str, body: Vec<u8>) -> Result<(), Self::Error>;
    /// Put it there if what is there is still `was` (None: nothing). Whether it was, as far as that
    /// is known.
    async fn swap(&self, key: &str, body: Vec<u8>, was: Option<Self::Version>) -> Result<bool, Self::Error>;
    async fn list(&self, prefix: &str) -> Result<Vec<String>, Self::Error>;
    async fn delete(&self, key: &str) -> Result<(), Self::Error>;
}

/// Numbers in a key sort as numbers do: in hex, with their length before them. Sessions, and the
/// places of snapshots, from the newest to the oldest.
fn ascending(n: u64) -> String {
    let hex = format!("{n:x}");
    format!("{}{hex}", char::from(b'a' + hex.len() as u8 - 1))
}
fn flip(hex: &str) -> String {
    hex.chars().map(|c| char::from_digit(15 - c.to_digit(16).unwrap_or(0), 16).unwrap_or('0')).collect()
}
fn descending(n: u64) -> String {
    let hex = format!("{n:x}");
    format!("{}{}", char::from(b'z' + 1 - hex.len() as u8), flip(&hex))
}
fn number(word: &str, falling: bool) -> Option<u64> {
    let digits = word.get(1..)?;
    u64::from_str_radix(&if falling { flip(digits) } else { digits.to_owned() }, 16).ok()
}

/// Where workerd has the part of `session` that ends at `to` (its `cluster/log.rs`).
pub fn log_key(object: &str, session: u64, to: u32) -> String {
    format!("{object}/log/{}/{}", descending(session), ascending(to.into()))
}
/// And the whole object as of `frame`.
pub fn snapshot_key(object: &str, session: u64, frame: u32) -> String {
    format!("{object}/snapshot/{}/{}", descending(session), descending(frame.into()))
}

/// Where workerd looks for who is to be woken (its `cluster/alarms.rs`): `who` is the node that put
/// it there. One that has no record of its own is dead, and the living share what it has.
fn alarm_key(who: &str, object: &str, at: u64) -> String {
    format!("alarms/{who}/{}/{}/{}", ascending(at), object.trim_start_matches("do/"), ascending(1))
}

/// What a file gets to at least, if there is so much to put there, in bytes.
const FILE: usize = 8 << 20;

/// Parts of which each begins where the one before ends, as one: each is a run of frames, zipped. An
/// object that is written ten times a second would else have as many files. As they are, if one can't
/// be read: that is for whoever starts the object to say.
fn join(run: Vec<(u32, Vec<u8>)>) -> Vec<(u32, Vec<u8>)> {
    let joined = || {
        let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        for (_, part) in &run {
            let mut frames = Vec::new();
            flate2::read::GzDecoder::new(part.as_slice()).read_to_end(&mut frames).ok()?;
            out.write_all(&frames).ok()?;
        }
        Some((run.last()?.0, out.finish().ok()?))
    };
    match run.len() {
        0 | 1 => run,
        _ => joined().map_or(run, |file| vec![file]),
    }
}

/// Put there what is missing, as `who`. `late`: it waited here for so long that others may have been
/// there since. `read`: the bytes of a part, unless it is not needed any more; `placed`: the bucket has
/// the session up to there, in so many more files. Answers whether what nobody reads any more is
/// deleted, if there was anything.
pub async fn copy<B: Bucket, P>(bucket: &B, who: &str, job: &Job<P>, late: bool, read: impl Fn(&Part<P>) -> Option<Vec<u8>>, mut placed: impl FnMut(u32, usize)) -> Result<Option<bool>, B::Error> {
    let Job { object, session, base, parts, name, began, sweep, alarm, was } = job;
    // Before anything that set it: to be woken for nothing costs little.
    if let Some(Alarm { at, name }) = alarm {
        let byte = |i: usize| name.get(i..i + 2).and_then(|hex| u8::from_str_radix(hex, 16).ok());
        bucket.create(&alarm_key(who, object, *at), (0..name.len()).step_by(2).filter_map(byte).collect()).await?;
    }
    // What is there already may stand for what was deleted since: it is not to come back.
    let there = if late && (base.is_some() || !parts.is_empty()) { reaches(bucket, object, *session).await? } else { None };
    let lacks = |part: &&Part<P>| there.is_none_or(|there| part.to > there);
    if let Some(base) = base.as_ref().filter(lacks) {
        let Some(bytes) = read(base) else { return Ok(None) };
        bucket.create(&snapshot_key(object, *session, base.to), bytes).await?;
    }
    // One after another: that the bucket has a part has to mean that it has those before it. And
    // never over one that is there: the leader's may reach back further than ours.
    let (mut left, mut files) = (&parts[parts.iter().take_while(|p| !lacks(p)).count()..], 0);
    while let Some(first) = left.first() {
        let (mut run, mut size, mut to) = (Vec::new(), 0, first.from);
        while let Some(part) = left.first().filter(|p| p.from == to && size < FILE || run.is_empty()) {
            let Some(bytes) = read(part) else { return Ok(None) };
            size += bytes.len();
            run.push((part.to, bytes));
            (to, left) = (part.to, &left[1..]);
        }
        for (to, file) in join(run) {
            bucket.create(&log_key(object, *session, to), file).await?;
            files += 1;
            if !name {
                placed(to, 1);
            }
        }
    }
    let (last, mut older) = (parts.last().or(base.as_ref()).map(|p| p.to), base.is_some() || *sweep);
    if *name {
        let Some(known) = self::name(bucket, object, *session).await? else { return Ok(None) };
        placed(last.unwrap_or(0), files);
        older |= known;
    } else if let Some(last) = last.filter(|&last| there.is_some_and(|there| last <= there)) {
        placed(last, 0);
    }
    // Whoever is to start here does not wait for this.
    let swept = match older {
        true => Some(self::sweep(bucket, object, *session, *began).await.is_ok()),
        false => None,
    };
    if let Some(was) = was {
        let _ = bucket.delete(&alarm_key(who, object, was.at)).await;
    }
    Ok(swept)
}

/// Up to where nothing of `session` is needed any more, as the bucket has it now: all of it if it
/// starts from a later one, or what is in a snapshot.
async fn reaches<B: Bucket>(bucket: &B, object: &str, session: u64) -> Result<Option<u32>, B::Error> {
    let record = bucket.get(&format!("{object}/leader.json")).await?;
    let record = record.and_then(|(body, _)| serde_json::from_slice::<serde_json::Value>(&body).ok());
    let from = record.and_then(|r| r.get("from")?.as_u64()).unwrap_or(0);
    if from != session {
        return Ok((from > session).then_some(u32::MAX));
    }
    let snapshots = bucket.list(&format!("{object}/snapshot/{}/", descending(session))).await?;
    let frame = |key: &String| u32::try_from(number(key.rsplit('/').next()?, true)?).ok();
    Ok(snapshots.iter().filter_map(frame).max())
}

/// Have the object start from `session`, which nobody leads here, unless it starts from a later one.
/// None if it does neither; else whether the bucket had heard of the object, and may have more of it.
/// Somebody may have claimed a later session without having opened it (`epoch` is past `from`): they
/// find that it changed, and begin again.
async fn name<B: Bucket>(bucket: &B, object: &str, session: u64) -> Result<Option<bool>, B::Error> {
    let key = format!("{object}/leader.json");
    for _ in 0..8 {
        let there = bucket.get(&key).await?;
        let record = there.as_ref().and_then(|(body, _)| serde_json::from_slice::<serde_json::Value>(body).ok());
        let number = |field| record.as_ref().and_then(|r| r.get(field)?.as_u64()).unwrap_or(0);
        if number("from") >= session {
            return Ok(Some(true));
        }
        let (record, known) = (format!("{{\"node\":\"\",\"epoch\":{},\"from\":{session}}}", number("epoch").max(session)), there.is_some());
        if bucket.swap(&key, record.into_bytes(), there.map(|(_, version)| version)).await? {
            return Ok(Some(known));
        }
    }
    Ok(None)
}

/// Delete what nobody reads once the session starts from `frame`.
async fn sweep<B: Bucket>(bucket: &B, object: &str, session: u64, frame: u32) -> Result<(), B::Error> {
    for (kind, falling) in [("log", false), ("snapshot", true)] {
        for key in bucket.list(&format!("{object}/{kind}/")).await? {
            let mut words = key.rsplit('/');
            let (Some(at), Some(of)) = (words.next().and_then(|w| number(w, falling)), words.next().and_then(|w| number(w, true))) else { continue };
            let covered = if falling { at < frame.into() } else { at <= frame.into() };
            if of < session || (of == session && covered) {
                bucket.delete(&key).await?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_where_workerd_looks_for_it() {
        // Seen in a bucket that workerd wrote to.
        assert_eq!(log_key("do/a/b", 1, 0xb2), "do/a/b/log/ze/bb2");
        assert_eq!(log_key("do/a/b", 1, 3), "do/a/b/log/ze/a3");
        assert_eq!(log_key("do/a/b", 0x10, 0x142), "do/a/b/log/yef/c142");
        for n in [0, 1, 15, 16, 0x100000, u64::from(u32::MAX)] {
            assert_eq!((number(&ascending(n), false), number(&descending(n), true)), (Some(n), Some(n)));
        }
    }
}
