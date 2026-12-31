//! The systems outside that the servers of a building ask by themselves, with their addresses and keys: a file that the operator puts on each of them,
//! `outside.json`. What may be in it `own` says, in framework/core/src/outside.rs. It is read here, before a server starts and every second while one runs
//! (framework/server/keeper.sh), and nobody has to stop one to change it (ADR 159).
//!
//! The servers of a place are one node, which is in one of them at a time: had they different addresses or keys, it would depend on that which printer prints
//! and who is paid. So each says in the bucket they share which file it has, by a fingerprint, beside that of the key (key.rs). All go by the one before
//! until every server that is signed in has the new one, and then all go by that. Whoever sees first that they do writes it down.
//!
//! One that hears of that a moment later does no harm: a server has both files by then, and the node knows by which it went last (`Set::by`, in the core).
//!
//! What a server goes by is handed to it in a file in memory (`Set`), which it reads again every second (framework/host/src/server.ts).
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;

pub use appd_core::outside::{OwnFile, Set};
use appd_core::{outside::own, sign::canonical};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::copy::Bucket;
use crate::gone::signed_in;
use crate::key::{AT, May, STARTS, fingerprint, said};

/// Several may write at once, and only one of them does at a time.
const TRIES: usize = 8;

/// What the file says. Or why no server goes by it, in words with no key in them.
pub fn read(file: &str, key: &[u8]) -> Result<OwnFile, String> {
    if matches!(std::fs::metadata(file), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Ok(OwnFile::default());
    }
    let cannot = |e: std::io::Error| format!("{file} cannot be read: {e}. It has to belong to the user that appd runs as (10001), or to its group");
    let mode = std::fs::metadata(file).map_err(cannot)?.permissions().mode();
    // (Its group may read it: that is how Kubernetes hands a file to somebody who is not root.)
    if mode & 0o007 != 0 {
        return Err(format!("everybody on this machine may read {file} or write to it, and it is for keys: chmod o= takes that away"));
    }
    // (Where JSON breaks off is said by line and column, and never with what is there.)
    let said: Value = serde_json::from_slice(&std::fs::read(file).map_err(cannot)?).map_err(|e| format!("{file} is no JSON: {e}"))?;
    let systems = own(&said).map_err(|why| format!("{file}: {why}"))?;
    // (One that has run out is no reason not to go by it: whoever asks that system is told so.)
    for (system, to) in &systems {
        if let Some(text) = to["certificate"].as_str() {
            appd_tls::certificate::pair(text).map_err(|why| format!("{file}: the \"certificate\" of \"{system}\": {why}"))?;
        }
    }
    let print = if systems.is_empty() { String::new() } else { fingerprint(key, &[b"appd: which systems outside the processes here ask\n", canonical(&json!(systems)).as_bytes()]) };
    Ok(OwnFile { print, systems })
}

/// What a server says of itself in that record: which file it has, and when it began.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct Has {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    outside: String,
    since: u64,
    /// What is in the file there now is not in order. (What is wrong with it that server says itself.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    wrong: bool,
}
type Servers = BTreeMap<String, Has>;

fn has(said: &Value) -> Servers {
    serde_json::from_value(said["has"].clone()).unwrap_or_default()
}
/// By which one all go. (An earlier appd says so in the same place, and nothing where there is none.)
fn used(said: &Value) -> String {
    said["outside"].as_str().unwrap_or_default().to_owned()
}
fn record(mut said: Value, used: &str, has: &Servers) -> Vec<u8> {
    (said["outside"], said["has"]) = (json!(used), json!(has));
    if used.is_empty() {
        said.as_object_mut().expect("it is one").remove("outside");
    }
    said.to_string().into_bytes()
}
/// The servers that are to have a file before all go by it: those that are signed in, and those that began a moment ago. None: whose record that is
/// nobody can read.
async fn there<B: Bucket>(bucket: &B, me: &str, has: &Servers, now: u64) -> Result<Vec<Option<String>>, B::Error> {
    let mut all = signed_in(bucket, now).await?;
    all.extend(has.iter().filter(|(at, one)| at.as_str() == me || now.abs_diff(one.since) < STARTS).map(|(at, _)| Some(at.clone())));
    all.sort();
    all.dedup();
    Ok(all)
}
/// Of these, who has which. Servers of an earlier appd do not say it: they go by the file that they were started with.
fn kept(has: &Servers, there: &[Option<String>]) -> Servers {
    has.iter().filter(|(at, _)| there.contains(&Some((*at).clone()))).map(|(at, one)| (at.clone(), one.clone())).collect()
}

/// Who is waited for, if some have a new file and others do not, or one that is not in order.
fn waits(used: &str, has: &Servers, there: &[Option<String>]) -> Option<String> {
    let print = |at: &Option<String>| at.as_ref().and_then(|at| has.get(at)).map(|one| one.outside.as_str());
    let (new, old): (Vec<_>, Vec<_>) = there.iter().partition(|at| print(at).is_some_and(|print| print != used));
    let named = |all: &[&Option<String>]| all.iter().map(|at| at.as_deref().unwrap_or("a server whose record nobody can read")).collect::<Vec<_>>().join(", ");
    let (odd, old): (Vec<_>, Vec<_>) = old.into_iter().partition(|at| at.as_ref().and_then(|at| has.get(at)).is_some_and(|one| one.wrong));
    let Some(first) = new.first().map(|at| print(at)) else {
        return (!odd.is_empty()).then(|| format!("the new outside.json on {} is not in order: until it is, all servers here go by the one before", named(&odd)));
    };
    Some(if new.iter().any(|at| print(at) != first) {
        format!("there are different new files outside.json on {}: until all servers here have the same, they go by the one before", named(&new))
    } else {
        let lacks = [(&old, "not on {} yet"), (&odd, "not in order on {}")].into_iter().filter(|(all, _)| !all.is_empty()).map(|(all, how)| how.replace("{}", &named(all))).collect::<Vec<_>>().join(" and ");
        if lacks.is_empty() {
            return None;
        }
        format!("a new outside.json is on {}, and {lacks}: until it is, all of them go by the one before", named(&new))
    })
}

/// What one that is about to start goes by until the bucket has said by which one the others go (`begins`): none but the one that the node went by last. The
/// bucket may not answer, and the server starts all the same.
pub fn unsure(me: &str, read: Option<&OwnFile>, had: &Set) -> Set {
    Set { now: None, next: ahead(&nobody(), had.now.iter().chain(&had.next).chain(read)), problem: Some(format!("by which outside.json the servers here go is not known on {me} yet")) }
}
/// Where it does not have the one by which the others go, all that it has is ahead of this, which has a print that no file has.
fn nobody() -> OwnFile {
    OwnFile { print: "?".into(), ..OwnFile::default() }
}

/// Whether whoever is about to run at this address may start with this file (now, in milliseconds), and what it goes by then. `had`: what whoever ran here
/// before went by, if that is still here. `keeps` puts down what this one goes by, before anybody is told that it has it.
pub async fn begins<B: Bucket>(bucket: &B, me: &str, read: Result<&OwnFile, &str>, had: &Set, keeps: &mut dyn FnMut(&Set), now: u64) -> Result<Result<May, String>, B::Error> {
    // With a file that is not in order one goes on with the last one that was.
    let (mine, wrong) = match read {
        Ok(file) => (file.clone(), None),
        Err(why) => match had.now.as_ref().or(had.next.last()) {
            Some(last) => (last.clone(), Some(goes_on(me, why))),
            None => return Ok(Err(why.to_owned())),
        },
    };
    for _ in 0..TRIES {
        let (said, version) = said(bucket).await?;
        let (mut used, mut has) = (used(&said), has(&said));
        let others: Vec<_> = there(bucket, me, &has, now).await?.into_iter().filter(|at| at.as_deref() != Some(me)).collect();
        // Nobody else is here: all go by what this one has.
        if others.is_empty() {
            used.clone_from(&mine.print);
        }
        let Some(now_by) = known(&used, &mine, had) else {
            let signed: Vec<_> = signed_in(bucket, now).await?.into_iter().filter(|at| at.as_deref() != Some(me)).collect();
            return Ok(Ok(if signed.is_empty() { May::NotYet } else { May::NotBeside(signed.into_iter().flatten().collect()) }));
        };
        let before = told(&has, me, had);
        has.insert(me.to_owned(), Has { outside: mine.print.clone(), since: now, wrong: wrong.is_some() });
        let all: Vec<_> = others.into_iter().chain([Some(me.to_owned())]).collect();
        let problem = wrong.clone().or_else(|| waits(&used, &has, &all));
        // (Whoever is not heard, for the bucket took too long, begins all the same, and the others know nothing of it: `looks` tells them.)
        keeps(&Set { now: None, next: ahead(&nobody(), [&now_by, &mine].into_iter().chain(before)), problem: problem.clone() });
        if bucket.swap(AT, record(said, &used, &kept(&has, &all)), version).await? {
            keeps(&Set { next: ahead(&now_by, [&mine]), now: Some(now_by), problem });
            return Ok(Ok(May::Start));
        }
    }
    Ok(Ok(May::NotYet))
}

/// While it runs: say which file it has now, go by the new one once all have it, and say who is waited for. Answers what it goes by from here on.
pub async fn looks<B: Bucket>(bucket: &B, me: &str, read: Result<&OwnFile, &str>, had: &Set, keeps: &mut dyn FnMut(&Set), now: u64) -> Result<Set, B::Error> {
    let (mut had, unsure) = (had.clone(), had.now.is_none());
    for _ in 0..TRIES {
        let (said, version) = said(bucket).await?;
        let (mut used, servers) = (used(&said), has(&said));
        let mut has = servers.clone();
        let mine = match read {
            Ok(file) => Some(file.clone()),
            // (A new one that was in order, and is not any more, counts only if all go by it already.)
            Err(_) => known(&used, &OwnFile::default(), &had).or(had.now.clone()),
        };
        let mut now_by = known(&used, mine.as_ref().unwrap_or(&OwnFile::default()), &had);
        // (One that began without a word to the others is sure of none until they have been told.)
        let sure = now_by.clone().filter(|_| !unsure);
        let next = ahead(sure.as_ref().unwrap_or(&nobody()), now_by.iter().chain(&mine).chain(told(&has, me, &had)));
        had = Set { next, now: sure, problem: had.problem };
        keeps(&had);
        if let Some(mine) = &mine {
            let one = has.entry(me.to_owned()).or_insert(Has { since: now, ..Has::default() });
            one.outside.clone_from(&mine.print);
            one.wrong = read.is_err();
            // (And they wait for it from then on, signed in or not.)
            if unsure {
                one.since = now;
            }
        }
        // (Nobody has another one, and all is said. So it is most of the time, and who is here need not be asked.)
        if read.is_ok() && has == servers && has.values().all(|one| one.outside == used && !one.wrong) && now_by.is_some() {
            had.problem = None;
            keeps(&had);
            return Ok(had);
        }
        let there = there(bucket, me, &has, now).await?;
        has = kept(&has, &there);
        let all_have = |print: &str| there.iter().all(|at| at.as_ref().and_then(|at| has.get(at)).is_some_and(|one| one.outside == print));
        let mut goes = false;
        if let Some(mine) = mine.as_ref().filter(|mine| mine.print != used && all_have(&mine.print)) {
            (used, now_by, goes) = (mine.print.clone(), Some(mine.clone()), true);
        }
        if (goes || has != servers) && !bucket.swap(AT, record(said, &used, &has), version).await? {
            continue;
        }
        let problem = read.err().map(|why| goes_on(me, why)).or_else(|| waits(&used, &has, &there))
            .or_else(|| now_by.is_none().then(|| format!("{me} has another outside.json than the servers here go by: give it the same")));
        let set = Set { next: ahead(now_by.as_ref().unwrap_or(&nobody()), &mine), now: now_by, problem };
        keeps(&set);
        return Ok(set);
    }
    Ok(had)
}

/// The one with this print, if it is here. (One that names no system is everywhere.)
fn known(print: &str, mine: &OwnFile, had: &Set) -> Option<OwnFile> {
    let nothing = OwnFile::default();
    had.now.iter().chain(&had.next).chain([mine, &nothing]).find(|file| file.print == print).cloned()
}
/// What this one said that it has counts until it has said something else, so it is kept until then.
fn told<'a>(has: &Servers, me: &str, had: &'a Set) -> Vec<&'a OwnFile> {
    had.now.iter().chain(&had.next).filter(|file| has.get(me).is_some_and(|one| one.outside == file.print)).collect()
}
/// Those of these that it does not go by yet, each once.
fn ahead<'a>(now: &OwnFile, all: impl IntoIterator<Item = &'a OwnFile>) -> Vec<OwnFile> {
    let mut next: Vec<OwnFile> = Vec::new();
    for file in all {
        if file.print != now.print && next.iter().all(|one| one.print != file.print) {
            next.push((*file).clone());
        }
    }
    next
}
fn goes_on(me: &str, why: &str) -> String {
    format!("on {me} {why}. Until it is in order, it goes on with the last one that was")
}
