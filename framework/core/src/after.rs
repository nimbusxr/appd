//! What is run because a record changed: `after` of a kind, in a manifest (ADR 116).
//!
//! A component says of a kind of its records which of its entrypoints is run after one of them was changed. Nobody asks for
//! that and nobody hears what it answers. After every change a run begins that sees it, whatever breaks down meanwhile; one at
//! a time for each record; and again until it succeeds. So it goes by how the record is when it runs, and not by what
//! somebody did to it: changes that come before a run begins share it.
//!
//! What is owed of that is kept by the record's own host ([`Owed`]), which stores it before it stores the change itself. What
//! becomes of it when a change comes ([`changed`]) and when a run is over ([`ran`]) is said here.
//!
//! A run is a change like any other (once.rs), with a name that is another each time: "after:main/loan/7:1798272000000". If
//! what ran it died it is gone on with under the same name, and what it had done by then is not done twice.
//!
//! An enrolled node that is cut off keeps the same note of what is owed for what is changed there, and makes these runs itself.
//! What one did there is a guess like everything else, until the node sends it after the change it followed. A run at the origin
//! that a node made already waits for that ([`Brought`]), and is made with the times and ids it was given there: so it does the
//! same, once. One for which none waits is dropped, as the origin made its own ([`brings`]).
use crate::counts::{self, Counted};
use crate::data::{allows, no_route, not_allowed, part, Asked, Published, Routed, Who};
use crate::replay::Touched;
use appd_engine::{Afterwards, EpisodeView, Lifecycle};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// Where a record's host asks for it, within a scope: "/_after/<kind>/<id>". No host answers that to anybody from outside.
pub const AFTER: &str = "/_after/";
/// What the names of such runs begin with.
pub const NAMED: &str = "after:";

/// As it may stand in the name of a change, and in an address: there everything but these has a meaning somewhere.
fn plain(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
/// "library/main/loan/7": its scope, its kind and its id.
pub fn parts(record: &str) -> (&str, &str, &str) {
    let mut parts = record.splitn(4, '/').skip(1);
    (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""))
}
/// What the names of all runs after changes of this record begin with.
fn of(scope: &str, kind: &str, id: &str) -> String {
    format!("{NAMED}{}/{}/{}:", plain(scope), plain(kind), plain(id))
}

/// What is owed of runs after a record's changes, as its host keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Owed {
    /// Which run it is: a number, of which no two runs after changes of the record have the same.
    pub n: u64,
    /// When that one is to begin, or to be asked for again. None: it is over, and none is owed.
    pub at: Option<u64>,
    /// The record was changed when that one may have begun: another follows it.
    pub more: bool,
    /// How many have failed since the last that did not.
    pub failed: u32,
    /// When the host is to look after the record in any case: its time may be over by then (entity.rs).
    pub over: Option<u64>,
    /// A node that was cut off has made that one already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub brought: Option<Brought>,
    /// And the one that follows it (`more`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub next: bool,
}

impl Owed {
    /// The nth is owed, at this time.
    pub fn new(n: u64, at: u64) -> Owed {
        Owed { n, at: Some(at), more: false, failed: 0, over: None, brought: None, next: false }
    }
}

/// What became of a run that a node made already.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Brought {
    /// The node is about to send it, and until then it does not begin.
    Waits,
    /// It came, in the request of this id, and goes on.
    Goes(String),
}
/// A run waits so long for the node that made it already, and is made without it then. While nothing is wrong it comes in a
/// moment: it is sent as soon as the origin has the change it followed.
const BRINGS_MS: u64 = 30_000;

/// The record ("library/main/loan/7") was changed, in the run `run` if that has a name. `followed`: the records after whose change
/// the node which sent this has made a run already. `begun`: the run that is owed may have begun. None: that changes nothing of
/// what is owed.
pub fn changed(owed: Option<&Owed>, begun: bool, run: Option<&str>, followed: &[String], record: &str, now: u64) -> Option<Owed> {
    let (scope, kind, id) = parts(record);
    // It knows what it does itself.
    if run.is_some_and(|run| run.starts_with(&of(scope, kind, id))) {
        return None;
    }
    let brought = followed.iter().any(|name| name == record);
    let new = |n: u64, over: Option<u64>| Owed { over, brought: brought.then_some(Brought::Waits), ..Owed::new(n, if brought { now + BRINGS_MS } else { now }) };
    let Some(was) = owed else { return Some(new(now, None)) };
    let Some(at) = was.at else { return Some(new(now.max(was.n + 1), was.over)) };
    let waits = was.brought == Some(Brought::Waits) && at > now;
    let goes = matches!(was.brought, Some(Brought::Goes(_)));
    // (While it waits for a node it has not begun, whatever its host remembers.)
    let is = if goes || (begun && !waits) {
        if was.more && (was.next || !brought) {
            return None;
        }
        Owed { at: Some(if goes { at } else { at.min(now) }), more: true, brought: was.brought.clone().filter(|_| goes), next: brought, ..was.clone() }
    } else if brought {
        Owed { at: Some(now + BRINGS_MS), brought: Some(Brought::Waits), ..was.clone() }
    } else if waits {
        return None;
    } else {
        // It waits for its time, and has no reason to any more.
        Owed { at: Some(at.min(now)), brought: None, ..was.clone() }
    };
    (is != *was).then_some(is)
}

/// Whether a run that a node brings is made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Brings {
    /// It is owed, and is made now. `owed`: what is owed from then on.
    Run { owed: Owed },
    /// The one before it is not over.
    Later,
    /// It is dropped: what it followed has not been changed here, or the run after that has been made.
    No,
}

/// A node that was cut off brings a run it made after a change of the record, in the request `by`.
pub fn brings(owed: Option<&Owed>, by: &str, begun: bool, now: u64) -> Brings {
    let Some((was, at)) = owed.and_then(|owed| Some((owed, owed.at?))) else { return Brings::No };
    let mine = match &was.brought {
        // It is sent again: nobody heard what came of it.
        Some(Brought::Goes(id)) => id == by,
        Some(Brought::Waits) => at > now || !begun,
        None if !was.next => return Brings::No,
        None => false,
    };
    if mine { Brings::Run { owed: Owed { at: Some(now + BRINGS_MS), brought: Some(Brought::Goes(by.to_string())), ..was.clone() } } } else { Brings::Later }
}

/// For each of the requests that a node made and has yet to send, in that order: the records after whose change it made a run too,
/// which it sends later. `made`: what each touched, and whether it changed that; and the record whose run it is, if it is one.
pub fn followed(made: &[(Option<Touched>, Option<String>)]) -> Vec<Vec<String>> {
    let mut later = BTreeSet::new();
    let mut said: Vec<Vec<String>> = made.iter().rev().map(|(touched, run)| {
        let changed = touched.iter().flatten().filter(|(_, wrote)| **wrote).map(|(name, _)| name).chain(run);
        let out: BTreeSet<&String> = changed.filter(|name| later.contains(*name)).collect();
        let out = out.into_iter().cloned().collect();
        later.extend(run.clone());
        out
    }).collect();
    said.reverse();
    said
}

/// What came of asking for a run.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Ran {
    /// It did what it had to. `again`: it asked to be run again after so many seconds.
    Done { again: Option<u32> },
    Failed,
    /// It goes on, or could not be reached: how it ended is not known yet.
    Unknown,
    /// There is nobody to run it right now.
    Nobody,
    /// Whoever has the kind now asks for no such run.
    Dropped,
}

/// `followed`: a node brought that run, and has made the next one of the record already too.
pub fn ran(owed: &Owed, how: Ran, followed: bool, now: u64) -> Owed {
    let another = |at: Option<u64>, failed: u32| {
        let (at, brought) = (if owed.more { Some(now) } else { at }, followed || (owed.more && owed.next));
        Owed { n: now.max(owed.n + 1), at: if brought { Some(at.unwrap_or(now).max(now + BRINGS_MS)) } else { at }, more: false, failed, over: owed.over, brought: brought.then_some(Brought::Waits), next: false }
    };
    match how {
        Ran::Done { again } => another(again.map(|seconds| now + u64::from(seconds) * 1_000), 0),
        // (Where the record was changed meanwhile, that may be what it takes.)
        Ran::Failed => another(Some(now + wait(owed.failed + 1)), owed.failed + 1),
        Ran::Unknown => Owed { at: Some(now + UNKNOWN_MS), ..owed.clone() },
        Ran::Nobody => Owed { at: Some(now + wait(owed.failed + 1)), failed: owed.failed + 1, ..owed.clone() },
        Ran::Dropped => Owed { at: None, more: false, failed: 0, brought: None, next: false, ..owed.clone() },
    }
}
/// As long as a run is left alone before another of the same change may begin (once.rs), and a little.
const UNKNOWN_MS: u64 = 1_100;
/// How long to wait after so many that failed: 2 s, 4 s, 8 s, and in the end 17 minutes.
fn wait(failed: u32) -> u64 {
    1_000 << failed.clamp(1, 10)
}
/// For how long a run may put off the next one.
pub const LONGEST_S: u64 = 30 * 24 * 3_600;

/// What a record's host is to have run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Run {
    /// The change of this name, asked for at this address within the scope.
    Run { name: String, path: String },
    Nobody,
    Dropped,
}

/// What the nth run after changes of a record is called.
pub fn name(record: &str, n: u64) -> String {
    let (scope, kind, id) = parts(record);
    format!("{}{n}", of(scope, kind, id))
}

pub fn run(p: &Published, scope: &str, kind: &str, id: &str, n: u64) -> Run {
    match whose(p, scope, kind) {
        Some((_, Some(_))) => Run::Run { name: name(&format!("/{scope}/{kind}/{id}"), n), path: format!("{AFTER}{}/{}", plain(kind), plain(id)) },
        Some((_, None)) => Run::Dropped,
        None => Run::Nobody,
    }
}

/// Who runs it at a node that is cut off, if anybody does there.
pub fn there<'a>(p: &'a Published, scope: &str, kind: &str) -> Option<&'a EpisodeView> {
    whose(p, scope, kind).filter(|(_, after)| after.is_some_and(|after| after.offline.is_none())).map(|(ep, _)| ep)
}

/// Who runs it: the component itself, as nobody asks, so there is nobody to be on a side of one that is split. Only what
/// just one of its variants says, that one does.
fn whose<'a>(p: &'a Published, scope: &str, kind: &str) -> Option<(&'a EpisodeView, Option<&'a Afterwards>)> {
    let mut all: Vec<_> = p.snapshot.episodes.values().filter(|ep| ep.scope == scope && ep.state == Lifecycle::Active).filter_map(|ep| Some((ep, ep.entities.get(kind)?.after.as_ref()))).collect();
    all.sort_by_key(|(ep, after)| (after.is_none(), ep.arm != ep.family));
    all.into_iter().next()
}

/// "/_after/loan/7": which record that is about.
pub fn asked(path: &str) -> Option<(String, String)> {
    let (kind, id) = path.strip_prefix(AFTER)?.split_once('/')?;
    Some((part(kind)?, part(id)?))
}

pub fn route(p: &Published, app: &str, asked: &Asked, who: Who, kind: &str, id: &str) -> Routed {
    let Some((ep, Some(after))) = whose(p, &asked.scope, kind) else { return Routed::Respond { answer: no_route(p, app, asked) } };
    // Asked as nobody: one that is only there for somebody is not there.
    if !allows(&who, ep) {
        return Routed::Respond { answer: not_allowed(p.generation) };
    }
    let served = BTreeMap::from([("x-served-by".to_string(), format!("{}@{}", ep.artifact.name, ep.artifact.version)), ("x-generation".to_string(), p.generation.to_string())]);
    let counted = Counted { by: ep.entry.clone(), version: ep.artifact.version.clone(), arms: counts::arms(p, &who) };
    Routed::Invoke { episode: ep.key.clone(), entrypoint: after.run.clone(), args: vec![json!({ "kind": kind, "id": id })], who, served, counted, address: None, offline: after.offline.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const LOAN: &str = "library/main/loan/7";

    #[test]
    fn a_record_has_a_name_in_the_name_of_a_change_whatever_it_is_called() {
        let ids = ["7", "ada@library.example", "a/b", "a%2Fb", "x#1.2", "x:5", "x~1~2", "ä ö", ""];
        let names: std::collections::BTreeSet<String> = ids.iter().map(|id| of("main", "loan", id)).collect();
        assert_eq!(names.len(), ids.len());
        for id in ids {
            // What takes a change's name apart goes by these (the hosts' changes.ts, runtime.ts and shim.js.txt).
            let name = of("main", "loan", id);
            assert!(!name.contains(['#', '.', '~', '?', ' ']) && name.matches(':').count() == 2, "{name}");
            let Run::Run { path, .. } = run(&library(json!({ "after": { "run": "Remind" } })), "main", "loan", id, 1) else { panic!("it is run") };
            assert_eq!(asked(&path), Some(("loan".to_string(), id.to_string())));
        }
    }

    #[test]
    fn every_change_is_seen_by_a_run_that_begins_after_it() {
        let first = changed(None, false, None, &[], LOAN, 100).unwrap();
        assert_eq!(first, Owed { n: 100, at: Some(100), more: false, failed: 0, over: None, brought: None, next: false });
        // Before it has begun it sees the next change as well. Once it may have, another is owed, and one more is enough.
        assert_eq!(changed(Some(&first), false, None, &[], LOAN, 101), None);
        let more = changed(Some(&first), true, None, &[], LOAN, 102).unwrap();
        assert!(more.more && more.n == first.n);
        assert_eq!(changed(Some(&more), true, None, &[], LOAN, 103), None);
        let then = ran(&more, Ran::Done { again: None }, false, 104);
        assert_eq!((then.n, then.at, then.more), (104, Some(104), false));
        let over = ran(&then, Ran::Done { again: None }, false, 105);
        assert_eq!(over.at, None);
        // What the run does to its own record calls none, and to another record it does.
        let mine = format!("{}104#0.ab", of("main", "loan", "7"));
        assert_eq!(changed(Some(&over), true, Some(&mine), &[], LOAN, 106), None);
        assert!(changed(Some(&over), true, Some(&mine), &[], "library/main/loan/70", 106).is_some());
        assert!(changed(Some(&over), true, Some("once:1#0.ab"), &[], LOAN, 106).is_some());
        // No number is given twice, whatever the clock says.
        assert_eq!(changed(Some(&over), true, None, &[], LOAN, 1).unwrap().n, over.n + 1);
    }

    #[test]
    fn one_that_fails_is_run_again_later_and_later_and_at_once_after_a_change() {
        let mut owed = changed(None, false, None, &[], LOAN, 0).unwrap();
        let mut waits = Vec::new();
        for _ in 0..12 {
            let next = ran(&owed, Ran::Failed, false, owed.at.unwrap());
            waits.push((next.at.unwrap() - owed.at.unwrap()) / 1_000);
            assert!(next.n > owed.n);
            owed = next;
        }
        assert_eq!(waits, [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 1024, 1024]);
        let now = owed.at.unwrap() - 5_000;
        assert_eq!(changed(Some(&owed), false, None, &[], LOAN, now).unwrap().at, Some(now));
        // It was changed while it failed.
        assert_eq!(ran(&Owed { more: true, ..owed.clone() }, Ran::Failed, false, 7).at, Some(7));
        assert_eq!(ran(&owed, Ran::Done { again: None }, false, 7).failed, 0);
    }

    #[test]
    fn one_that_wants_to_be_run_again_is_and_a_change_does_not_wait_for_that() {
        let owed = changed(None, false, None, &[], LOAN, 0).unwrap();
        let later = ran(&owed, Ran::Done { again: Some(60) }, false, 10);
        assert_eq!(later.at, Some(60_010));
        let sooner = changed(Some(&later), false, None, &[], LOAN, 1_000).unwrap();
        assert_eq!((sooner.n, sooner.at), (later.n, Some(1_000)));
        // How it ended is not known: the same is asked for again, and so where there is nobody to run it.
        for how in [Ran::Unknown, Ran::Nobody] {
            let again = ran(&owed, how, false, 10);
            assert!(again.n == owed.n && again.at.unwrap() > 10);
        }
        assert_eq!(ran(&owed, Ran::Dropped, false, 10).at, None);
        // When its time may be over stays noted all the while.
        assert_eq!(ran(&Owed { over: Some(9), ..owed }, Ran::Done { again: None }, false, 10).over, Some(9));
    }

    /// A loan was changed at a node that was cut off, and what follows that was run there. Now it sends both.
    #[test]
    fn a_run_that_a_node_made_already_waits_for_it_and_is_made_once() {
        let followed = [LOAN.to_string()];
        let brought = |owed: &Owed, by: &str, now: u64| match brings(Some(owed), by, true, now) {
            Brings::Run { owed } => owed,
            other => panic!("{other:?}"),
        };
        let waits = changed(None, false, None, &followed, LOAN, 100).unwrap();
        assert_eq!((waits.n, waits.at, &waits.brought), (100, Some(100 + BRINGS_MS), &Some(Brought::Waits)));
        // Whoever changes it meanwhile waits along, also where its host has started anew and remembers nothing.
        assert_eq!(changed(Some(&waits), true, None, &[], LOAN, 101), None);
        // It comes, and comes again as nobody heard what came of it. Another node brings one as well.
        let goes = brought(&waits, "a", 102);
        assert_eq!((goes.n, goes.at), (100, Some(102 + BRINGS_MS)));
        assert_eq!(brought(&goes, "a", 103).n, 100);
        assert_eq!(brings(Some(&goes), "b", true, 103), Brings::Later);
        // What is changed while it goes on is followed by another; and if by that other node, by what that one made.
        let more = changed(Some(&goes), false, None, &[], LOAN, 104).unwrap();
        assert_eq!((more.more, more.next, more.at), (true, false, goes.at));
        assert_eq!(ran(&more, Ran::Done { again: None }, false, 105).at, Some(105));
        let theirs = changed(Some(&more), true, None, &followed, LOAN, 104).unwrap();
        let next = ran(&theirs, Ran::Done { again: None }, false, 105);
        assert_eq!((next.at, &next.brought, next.next), (Some(105 + BRINGS_MS), &Some(Brought::Waits), false));
        assert_eq!(brought(&next, "b", 106).n, next.n);
        // It asked to be run again after a while, and was, there.
        let later = ran(&goes, Ran::Done { again: Some(1) }, true, 105);
        assert_eq!((later.at, &later.brought), (Some(105 + BRINGS_MS), &Some(Brought::Waits)));
        // None is left: it was over, or never began here.
        for owed in [None, Some(ran(&goes, Ran::Done { again: None }, false, 105)), Some(ran(&goes, Ran::Done { again: Some(60) }, false, 105)), changed(None, false, None, &[], LOAN, 100)] {
            assert_eq!(brings(owed.as_ref(), "a", true, 106), Brings::No);
        }
    }

    /// What waits at a node, in the order in which it was done there.
    #[test]
    fn a_node_says_after_which_changes_it_made_a_run_that_comes_later() {
        let of = |wrote: &[&str], looked: &[&str], run: Option<&str>| (Some(wrote.iter().map(|name| (name.to_string(), true)).chain(looked.iter().map(|name| (name.to_string(), false))).collect::<Touched>()), run.map(str::to_string));
        let made = [of(&["a", "b"], &["c"], None), of(&["b", "c"], &["a"], Some("a")), of(&["d"], &[], Some("a")), (None, None), of(&["c"], &[], Some("c")), of(&["a"], &[], None)];
        // The first run of "a" is followed by another of it: it had asked for that.
        assert_eq!(followed(&made), [vec!["a"], vec!["a", "c"], vec![], vec![], vec![], vec![]]);
    }

    /// The line is lost once more before it came.
    #[test]
    fn nothing_waits_for_a_node_for_long() {
        let waits = changed(None, false, None, &[LOAN.to_string()], LOAN, 100).unwrap();
        let late = waits.at.unwrap();
        assert!(matches!(brings(Some(&waits), "a", false, late), Brings::Run { .. }));
        // The host's own has begun, and nothing changes for it.
        assert_eq!(brings(Some(&waits), "a", true, late), Brings::Later);
        let own = changed(Some(&waits), true, None, &[], LOAN, late).unwrap();
        assert_eq!((own.more, &own.brought), (true, &None));
        assert_eq!(brings(Some(&ran(&waits, Ran::Done { again: None }, false, late + 1)), "a", true, late + 2), Brings::No);
        // It came, and whoever made it died: the host goes on with it by itself.
        let Brings::Run { owed: goes } = brings(Some(&waits), "a", true, 101) else { panic!("it is owed") };
        assert_eq!((goes.n, goes.at), (waits.n, Some(101 + BRINGS_MS)));
    }

    fn episode(entry: &str, artifact: &str, loan: Value) -> Value {
        let family = entry.split('~').next().unwrap();
        json!({ "key": format!("{entry}#1"), "entry": entry, "scope": "main", "name": "loans", "family": family, "arm": entry, "seq": 1, "state": "active",
            "artifact": { "name": "loans", "version": artifact, "digest": "d" }, "config": null, "view": {}, "provides": {}, "entities": { "loan": loan } })
    }
    fn kind(more: Value) -> Value {
        let mut kind = json!({ "schema": 1, "reads": [] });
        kind.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        kind
    }
    fn library(more: Value) -> Published {
        composition(vec![episode("main/loans", "1.0.0", kind(more))])
    }
    fn composition(all: Vec<Value>) -> Published {
        let episodes: serde_json::Map<String, Value> = all.into_iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep)).collect();
        serde_json::from_value(json!({ "episodes": episodes, "routes": {}, "tables": {}, "splits": {}, "generation": 1, "grace": {} })).unwrap()
    }

    #[test]
    fn it_is_run_by_whoever_has_the_kind_now() {
        let post = Asked { method: "POST".into(), scope: "main".into(), path: "/_after/loan/a%2Fb".into(), ..Asked::default() };
        let routed = |p: &Published| crate::data::route(p, "library", &post, &Default::default(), Default::default(), 0);
        let p = library(json!({ "after": { "run": "Remind" } }));
        let Routed::Invoke { episode: by, entrypoint, args, who, address, .. } = routed(&p) else { panic!("it is run") };
        assert_eq!((by.as_str(), entrypoint.as_str(), &args[0], who.subject, address), ("main/loans#1", "Remind", &json!({ "kind": "loan", "id": "a/b" }), None, None));
        // Looking at that address runs nothing.
        let look = Asked { method: "GET".into(), ..post.clone() };
        assert!(matches!(crate::data::route(&p, "library", &look, &Default::default(), Default::default(), 0), Routed::Respond { answer } if answer.status == 404));
        // At a node that is cut off as well, unless its team said no.
        let left = library(json!({ "after": { "run": "Remind", "offline": "never" } }));
        assert_eq!([&p, &left].map(|p| there(p, "main", "loan").map(|ep| ep.entry.as_str())), [Some("main/loans"), None]);
        assert!(matches!(routed(&left), Routed::Invoke { offline: Some(never), .. } if never == "never"));
        // A version that asks for none, one that is on its way out, and one of which only a variant asks for it.
        assert_eq!(run(&library(json!({})), "main", "loan", "7", 1), Run::Dropped);
        assert!(matches!(routed(&library(json!({}))), Routed::Respond { answer } if answer.status == 404));
        let mut leaving = episode("main/loans", "1.0.0", kind(json!({ "after": { "run": "Remind" } })));
        leaving["state"] = json!("unloading");
        assert_eq!(run(&composition(vec![leaving]), "main", "loan", "7", 1), Run::Nobody);
        let both = |mine: Value| composition(vec![episode("main/loans", "1.0.0", kind(mine)), episode("main/loans~next", "2.0.0", kind(json!({ "after": { "run": "Warn" } })))]);
        assert!(matches!(routed(&both(json!({ "after": { "run": "Remind" } }))), Routed::Invoke { entrypoint, .. } if entrypoint == "Remind"));
        assert!(matches!(routed(&both(json!({}))), Routed::Invoke { entrypoint, .. } if entrypoint == "Warn"));
    }
}
