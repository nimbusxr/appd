//! A process that died cannot tell anybody. Its peers wait until its lease is over, twenty seconds, before they take what it had:
//! for all they know it still runs, and shows it to people. So whoever saw it end (framework/server/keeper.sh) says so in its
//! place, as workerd does when it leaves in order (its `cluster/registry.rs`, `deregister`): its record in the
//! bucket says that its lease is over (ADR 103). Like the rules this runs in the simulation too.
//!
//! Said of a process that still runs, nothing that was confirmed would be lost: a save needs the followers or the bucket, and
//! both know who leads (the simulation tries that as well). But it would go on answering whoever only looks, from what it
//! remembers. So this is for who knows that nobody is there.
use serde_json::{Value, json};

use crate::copy::Bucket;

/// A renewal that was on its way when it died may arrive between our reading and our writing. It sends no other.
const TRIES: usize = 4;

/// Nobody runs at this address any more. Signs out the nodes that did, and answers which they were.
pub async fn gone<B: Bucket>(bucket: &B, address: &str) -> Result<Vec<String>, B::Error> {
    let all = bucket.list("nodes/").await?;
    let out = futures::future::try_join_all(all.iter().map(|key| sign_out(bucket, key, address))).await?;
    Ok(out.into_iter().flatten().collect())
}

/// Who is signed in when one of them leaves.
#[derive(Debug, PartialEq, Eq)]
pub enum Left {
    /// Another: it takes over, and has to hear of that first.
    Another,
    /// Only the one that leaves, and it has not put everything in the bucket yet.
    Itself,
    /// Nobody any more. Whoever left has nothing left to do.
    Nobody,
}

/// Who is signed in now (in milliseconds), if whoever runs at this address leaves. A record that nobody can read counts as somebody's.
pub async fn who_is_left<B: Bucket>(bucket: &B, address: &str, now: u64) -> Result<Left, B::Error> {
    let all = signed_in(bucket, now).await?;
    Ok(if all.is_empty() { Left::Nobody } else if all.iter().all(|at| at.as_deref() == Some(address)) { Left::Itself } else { Left::Another })
}

/// At which addresses somebody is signed in now: none for one whose record nobody can read.
pub(crate) async fn signed_in<B: Bucket>(bucket: &B, now: u64) -> Result<Vec<Option<String>>, B::Error> {
    let all = bucket.list("nodes/").await?;
    let records = futures::future::try_join_all(all.iter().map(|key| bucket.get(key))).await?;
    let read = records.into_iter().flatten().map(|(body, _)| serde_json::from_slice(&body).unwrap_or(Value::Null));
    let now = read.filter(|record: &Value| record["expires_ms"].as_u64().is_none_or(|until| until > now));
    Ok(now.map(|record| record["address"].as_str().map(str::to_owned)).collect())
}

async fn sign_out<B: Bucket>(bucket: &B, key: &str, address: &str) -> Result<Option<String>, B::Error> {
    for _ in 0..TRIES {
        let Some((body, version)) = bucket.get(key).await? else { break };
        let Ok(mut record) = serde_json::from_slice::<Value>(&body) else { break };
        if record["address"] != address || record["expires_ms"] == 0 {
            break;
        }
        // A node counts what it writes there: S3 knows a version by its contents, and no two may have the same.
        let write = record["write"].as_u64().unwrap_or(0) + 1;
        (record["expires_ms"], record["draining"], record["write"]) = (json!(0), json!(true), json!(write));
        if bucket.swap(key, record.to_string().into_bytes(), Some(version)).await? {
            return Ok(record["node"].as_str().map(str::to_owned));
        }
    }
    Ok(None)
}
