//! The processes of one place say who they are to each other with one secret, WORKERD_CLUSTER_KEY. One that was given another is
//! refused by the others, and refuses them: each says that it is ready, and whatever one of them has to ask another is
//! answered 503. So before one starts (framework/server/keeper.sh) it compares its key with that of whoever is signed in,
//! by a fingerprint in the bucket they share, and does not start beside others that have another (ADR 131).
//!
//! It goes by who is signed in now: where all are gone, in order or not, the next one may bring a new key. (Which systems outside they ask by themselves is
//! in the same record: outside.rs.)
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
pub(crate) const STARTS: u64 = 20_000;

/// Whether one may start, with what it was given.
#[derive(Debug, PartialEq, Eq)]
pub enum May {
    Start,
    /// Others are signed in that were given another: at these addresses, as far as one can read.
    NotBeside(Vec<String>),
    /// Somebody with another began a moment ago, and may be signed in soon.
    NotYet,
}

/// What only somebody with this key can say of something, in short.
pub(crate) fn fingerprint(key: &[u8], of: &[&[u8]]) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("a key of any length will do");
    of.iter().for_each(|part| mac.update(part));
    mac.finalize().into_bytes().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// What the bucket says of this place, and which version of it that is.
pub(crate) async fn said<B: Bucket>(bucket: &B) -> Result<(Value, Option<B::Version>), B::Error> {
    Ok(bucket.get(AT).await?.map_or((Value::Null, None), |(body, version)| (serde_json::from_slice(&body).unwrap_or(Value::Null), Some(version))))
}

/// Whether whoever is about to run at this address may start now (in milliseconds). If so, the bucket says so to the next.
pub async fn may_start<B: Bucket>(bucket: &B, address: &str, key: &[u8], now: u64) -> Result<May, B::Error> {
    let mine = fingerprint(key, &[b"appd: which key the processes here have"]);
    for _ in 0..TRIES {
        let (said, version) = said(bucket).await?;
        let since = said["started_ms"].as_u64().map_or(u64::MAX, |at| now.abs_diff(at));
        let same = said["key"] == *mine;
        if same {
            // It is said already, for as long as this one may take.
            if since < STARTS / 2 {
                return Ok(May::Start);
            }
        } else if said["key"].is_string() {
            let others: Vec<_> = signed_in(bucket, now).await?.into_iter().filter(|at| at.as_deref() != Some(address)).collect();
            if !others.is_empty() {
                return Ok(May::NotBeside(others.into_iter().flatten().collect()));
            }
            if since < STARTS {
                return Ok(May::NotYet);
            }
        }
        // Who left last because its machine was short of memory (room.rs) is still waited for. The rest was said with that key.
        let mut says = if same { said } else { json!({ "left": said["left"] }) };
        (says["key"], says["started_ms"]) = (json!(mine), json!(now));
        if says["left"].is_null() {
            says.as_object_mut().expect("it is one").remove("left");
        }
        if bucket.swap(AT, says.to_string().into_bytes(), version).await? {
            return Ok(May::Start);
        }
    }
    Ok(May::NotYet)
}
