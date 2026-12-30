//! The processes of one place say who they are to each other with one secret, WORKERD_CLUSTER_KEY. One that was given another is
//! refused by the others, and refuses them: each says that it is ready, and whatever one of them has to ask another is
//! answered 503. So before one starts (framework/server/keeper.sh) it compares its key with that of whoever is signed in,
//! by a fingerprint in the bucket they share, and does not start beside others that have another (ADR 131).
//!
//! The same holds for the systems outside that they ask by themselves (outside.rs). All of them are one node, which is in one of them at a time: had
//! they different addresses or keys for these, it would depend on that which printer prints and who is paid.
//!
//! It goes by who is signed in now: where all are gone, in order or not, the next one may bring a new key.
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

use crate::copy::Bucket;
use crate::gone::signed_in;

/// Where the fingerprint is, and when somebody last started with that key.
pub(crate) const AT: &str = "key.json";
/// Several may start at once, and only one of them writes at a time.
const TRIES: usize = 4;
/// How long whoever said that it starts may take until it is signed in, in milliseconds.
const STARTS: u64 = 20_000;

/// What all of them have to have alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alike {
    Key,
    Outside,
}
/// Whether one may start, with what it was given.
#[derive(Debug, PartialEq, Eq)]
pub enum May {
    Start,
    /// Others are signed in that were given another: at these addresses, as far as one can read.
    NotBeside(Alike, Vec<String>),
    /// Somebody with another began a moment ago, and may be signed in soon.
    NotYet(Alike),
}

/// What only somebody with this key can say of something, in short.
fn fingerprint(key: &[u8], of: &[&[u8]]) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("a key of any length will do");
    of.iter().for_each(|part| mac.update(part));
    mac.finalize().into_bytes().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Whether whoever is about to run at this address may start now (in milliseconds). If so, the bucket says so to the next. `outside`: the systems that it
/// asks by itself, as outside.rs reads them, if it has any. (Those of an earlier appd have none, and say nothing of it.)
pub async fn may_start<B: Bucket>(bucket: &B, address: &str, key: &[u8], outside: Option<&str>, now: u64) -> Result<May, B::Error> {
    let mine = fingerprint(key, &[b"appd: which key the processes here have"]);
    let asks = json!(outside.map(|said| fingerprint(key, &[b"appd: which systems outside the processes here ask\n", said.as_bytes()])));
    for _ in 0..TRIES {
        let (said, version) = bucket.get(AT).await?.map_or((Value::Null, None), |(body, version)| (serde_json::from_slice(&body).unwrap_or(Value::Null), Some(version)));
        let since = said["started_ms"].as_u64().map_or(u64::MAX, |at| now.abs_diff(at));
        let other = if said["key"] != *mine { Alike::Key } else { Alike::Outside };
        if said["key"] == *mine && said["outside"] == asks {
            // It is said already, for as long as this one may take.
            if since < STARTS / 2 {
                return Ok(May::Start);
            }
        } else if said["key"].is_string() {
            let others: Vec<_> = signed_in(bucket, now).await?.into_iter().filter(|at| at.as_deref() != Some(address)).collect();
            if !others.is_empty() {
                return Ok(May::NotBeside(other, others.into_iter().flatten().collect()));
            }
            if since < STARTS {
                return Ok(May::NotYet(other));
            }
        }
        // Who left last because its machine was short of memory (room.rs) is still waited for.
        let mut says = json!({ "key": mine, "started_ms": now });
        if !asks.is_null() {
            says["outside"] = asks.clone();
        }
        if said["left"].is_string() {
            says["left"] = said["left"].clone();
        }
        if bucket.swap(AT, says.to_string().into_bytes(), version).await? {
            return Ok(May::Start);
        }
    }
    Ok(May::NotYet(Alike::Key))
}
