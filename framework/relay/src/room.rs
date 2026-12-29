//! A process never gives back the memory of the components it has loaded. Where it is held to a limit, by its container or by an operator, the keeper
//! (framework/server/keeper.sh) goes by that. Where nobody set one, several on one machine each believe that three quarters of it are theirs. So there one
//! also leaves, and an empty one takes its place, once the machine itself runs short: before the system ends a program of its own choice.
//!
//! What is short may be another program's doing, and then it helps nobody if ours come and go. So only one that has something to give back leaves, and one
//! after another: whoever leaves says so in the file in which whoever starts does (key.rs), and only one of them can write there at a time.
use serde_json::{Value, json};

use crate::copy::Bucket;
use crate::gone::signed_in;
use crate::key::AT;

/// The machine is short when less than one part in so many of its memory can be had.
const SHORT: u64 = 10;
/// How long one has to have run, and how many times what it had right after its start it has to hold, to have anything to give back.
const RAN: u64 = 600;
const GROWN: u64 = 2;
/// How long after somebody left or started the next one may leave, in milliseconds. And how long one that left is waited for: it may have been taken away.
const APART: u64 = 60_000;
const GIVEN_UP: u64 = 600_000;

/// What the keeper knows of the process it watches.
pub struct Process {
    /// What it holds, and what it held right after its start, in MB.
    pub holds: u64,
    pub began_with: u64,
    /// For how many seconds it has run.
    pub ran: u64,
}

/// Whether the machine is short of memory and this one could give some back. `meminfo`: what is in /proc/meminfo.
#[must_use]
pub fn would_help(meminfo: &str, it: &Process) -> bool {
    let kb = |name: &str| meminfo.lines().find_map(|line| line.strip_prefix(name)?.split_whitespace().next()?.parse::<u64>().ok());
    let short = matches!((kb("MemAvailable:"), kb("MemTotal:")), (Some(left), Some(all)) if left < all / SHORT);
    short && it.ran >= RAN && it.began_with > 0 && it.holds >= it.began_with * GROWN
}

/// Whether whoever runs at this address may leave now (in milliseconds), as far as the others are concerned. If so, the bucket says so to the next.
pub async fn may_leave<B: Bucket>(bucket: &B, address: &str, now: u64) -> Result<bool, B::Error> {
    let Some((body, version)) = bucket.get(AT).await? else { return Ok(false) };
    let Ok(Value::Object(mut said)) = serde_json::from_slice(&body) else { return Ok(false) };
    let since = said.get("started_ms").and_then(Value::as_u64).map_or(u64::MAX, |at| now.abs_diff(at));
    if since < APART {
        return Ok(false);
    }
    if let Some(left) = said.get("left").and_then(Value::as_str).filter(|left| *left != address && since < GIVEN_UP) {
        if !signed_in(bucket, now).await?.iter().any(|at| at.as_deref() == Some(left)) {
            return Ok(false);
        }
    }
    said.insert("started_ms".into(), json!(now));
    said.insert("left".into(), json!(address));
    bucket.swap(AT, Value::Object(said).to_string().into_bytes(), Some(version)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const MACHINE: &str = "MemTotal:       32000000 kB\nMemFree:          200000 kB\nMemAvailable:    ";
    fn helps(available: u64, holds: u64, began_with: u64, ran: u64) -> bool {
        would_help(&format!("{MACHINE}{available} kB\nBuffers:  1 kB\n"), &Process { holds, began_with, ran })
    }

    #[test]
    fn one_leaves_only_where_the_machine_is_short_and_it_has_something_to_give_back() {
        assert!(helps(3_100_000, 4_000, 800, 7_200));
        assert!(!helps(3_300_000, 4_000, 800, 7_200), "a tenth is left");
        assert!(!helps(3_100_000, 1_500, 800, 7_200), "it has hardly grown: something else takes the memory");
        assert!(!helps(3_100_000, 4_000, 800, 599), "it started a moment ago, and would come and go");
        assert!(!helps(3_100_000, 4_000, 0, 7_200), "what it began with is not known");
        assert!(!would_help("", &Process { holds: 4_000, began_with: 800, ran: 7_200 }), "nor what the machine has");
    }
}
