//! A follower that is killed, loses the end of its log, or its whole disk; and what it puts in the
//! bucket when nobody tells it anything.
use std::path::PathBuf;
use std::time::Duration;

use appd_relay::copy::{Bucket, copy, log_key, snapshot_key};
use appd_relay::gone::{Left, gone, who_is_left};
use appd_relay::key::{Alike, May, may_start};
use appd_relay::room::may_leave;
use appd_relay::relay::{Begin, Relay};
use appd_relay::rules::{Alarm, Answer, Place, first_epoch};
use appd_relay::upload::{self, Region, everywhere};
use object_store::memory::InMemory;
use object_store::path::Path;
use object_store::{Attribute, AttributeValue, Attributes, ObjectStoreExt, PutOptions};

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("appd-relay-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }
    fn logs(&self) -> Vec<PathBuf> {
        let mut logs: Vec<_> = std::fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "log")).collect();
        logs.sort();
        logs
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const O: &str = "do/ns/o";
fn at(session: u64, stored: u32) -> Place<'static> {
    Place { object: O, session, stored }
}
/// A session starts from that, as of `frame`; what was deleted before `gone` is not in it.
fn from(frame: u32, gone: u32, whole: Option<&'static [u8]>) -> Option<Begin<'static>> {
    Some(Begin { frame, gone, whole })
}
async fn left(relay: &Relay, epoch: u64, session: u64) -> Vec<(u32, u32, Vec<u8>)> {
    relay.seal(O, epoch, session).await.unwrap().into_iter().map(|p| (p.from, p.to, p.body)).collect()
}

#[tokio::test]
async fn killed_and_started_again_it_has_what_it_said_it_has() {
    let dir = Dir::new("again");
    let relay = Relay::open(&dir.0, 1).unwrap();
    let who = relay.who.clone();
    assert_eq!(relay.take(at(1, 0), None, (0, 3), b"abc").await, Answer::Got);
    assert_eq!(relay.take(at(1, 0), None, (3, 4), b"d").await, Answer::Got);
    drop(relay);

    let relay = Relay::open(&dir.0, 1).unwrap();
    assert_eq!(relay.who, who);
    assert_eq!(relay.take(at(1, 0), None, (4, 6), b"ef").await, Answer::Got);
    assert_eq!(left(&relay, 2, 1).await, [(0, 3, b"abc".to_vec()), (3, 4, b"d".to_vec()), (4, 6, b"ef".to_vec())]);
    drop(relay);

    // And it still does not listen to the leader before.
    let relay = Relay::open(&dir.0, 1).unwrap();
    assert_eq!(relay.take(at(1, 0), None, (6, 7), b"g").await, Answer::Sealed);
}

#[tokio::test]
async fn half_a_line_at_the_end_is_what_nobody_was_told_of() {
    let dir = Dir::new("torn");
    let relay = Relay::open(&dir.0, 1).unwrap();
    relay.take(at(1, 0), None, (0, 3), b"abc").await;
    relay.take(at(1, 0), None, (3, 4), b"d").await;
    drop(relay);
    let log = dir.logs().pop().unwrap();
    let whole = std::fs::read(&log).unwrap();
    // Wherever in the second line it was cut.
    let first = whole.len() - (whole.len() - 2) / 2;
    for cut in first..whole.len() {
        std::fs::write(&log, &whole[..cut]).unwrap();
        let relay = Relay::open(&dir.0, 1).unwrap();
        assert_eq!(left(&relay, 2, 1).await, [(0, 3, b"abc".to_vec())], "cut at {cut} of {}", whole.len());
        drop(relay);
        for later in dir.logs().into_iter().filter(|l| *l != log) {
            std::fs::remove_file(later).unwrap();
        }
    }
}

/// Whoever has the folder next does not meet somebody who still writes there.
#[tokio::test]
async fn one_that_was_closed_has_written_everything_and_writes_no_more() {
    let dir = Dir::new("closed");
    let relay = Relay::open(&dir.0, 1).unwrap();
    relay.take(at(1, 0), None, (0, 3), b"abc").await;
    drop(relay);
    // Started again, it writes down once more what has to stay known, and nobody waits for that.
    for before in 1..5 {
        drop(Relay::open(&dir.0, 1).unwrap());
        let logs = dir.logs();
        assert_eq!(logs.len(), before + 1);
        assert!(std::fs::metadata(&logs[before]).unwrap().len() > 0);
    }
}

#[tokio::test]
async fn one_whose_disk_was_lost_is_another_follower() {
    let dir = Dir::new("lost");
    let who = Relay::open(&dir.0, 1).unwrap().who.clone();
    std::fs::remove_dir_all(&dir.0).unwrap();
    assert_ne!(Relay::open(&dir.0, 1).unwrap().who, who);
    // A log without a name is nobody's.
    let relay = Relay::open(&dir.0, 1).unwrap();
    relay.take(at(1, 0), None, (0, 3), b"abc").await;
    drop(relay);
    std::fs::remove_file(dir.0.join("id")).unwrap();
    assert!(Relay::open(&dir.0, 1).is_err());
}

#[tokio::test]
async fn files_are_given_back_and_who_was_taken_over_stays_known() {
    let dir = Dir::new("tidy");
    let relay = Relay::open(&dir.0, 1).unwrap();
    relay.seal("do/ns/other", 5, 4).await.unwrap();
    relay.take(at(1, 0), None, (0, 3), b"abc").await;
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    assert_eq!(dir.logs().len(), 2, "what is kept is in the first");
    relay.take(at(1, 3), None, (3, 4), b"d").await;
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    relay.take(at(1, 4), None, (4, 5), b"e").await;
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    relay.take(at(1, 5), None, (5, 5), b"").await;
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    assert_eq!(dir.logs().len(), 1);
    drop(relay);
    let relay = Relay::open(&dir.0, 1).unwrap();
    assert_eq!(relay.take(Place { object: "do/ns/other", session: 4, stored: 0 }, None, (0, 1), b"x").await, Answer::Sealed);
}

/// A part as workerd makes one: some frames, zipped.
fn zip(frames: &[u8]) -> Vec<u8> {
    let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut out, frames).unwrap();
    out.finish().unwrap()
}
fn unzip(file: Option<Vec<u8>>) -> String {
    let mut frames = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(file.unwrap().as_slice()), &mut frames).unwrap();
    frames
}

/// A region's bucket, in memory.
fn region(name: &str) -> Region {
    Region { name: name.into(), store: Box::new(InMemory::new()), prefix: Path::from("cell") }
}
async fn read(region: &Region, key: &str) -> Option<Vec<u8>> {
    region.get(key).await.unwrap().map(|(body, _)| body)
}

#[tokio::test]
async fn what_nobody_spoke_of_again_it_puts_in_the_bucket_itself() {
    let dir = Dir::new("upload");
    let relay = Relay::open(&dir.0, 1).unwrap();
    let here = region("here");
    relay.take(at(1, 0), None, (0, 3), &zip(b"abc")).await;
    relay.take(at(1, 0), None, (0, 4), &zip(b"abcd")).await;
    relay.take(at(1, 0), None, (4, 5), &zip(b"e")).await;
    assert_eq!(upload::round(&relay, 0, &here, None, 30).await.0, [], "there is time yet");
    // The leader had put one there, and was gone before it could say so.
    here.create("do/ns/o/log/ze/a3", b"theirs".to_vec()).await.unwrap();
    let (placed, wrong) = upload::round(&relay, 0, &here, None, 0).await;
    assert!(wrong.is_none());
    assert_eq!((placed.last(), relay.holds().0), (Some(&(O.into(), 1, (0, 5), 1)), 0));
    assert_eq!(read(&here, "do/ns/o/log/ze/a3").await.unwrap(), b"theirs");
    assert_eq!(unzip(read(&here, "do/ns/o/log/ze/a5").await), "abcde", "one file for two that continue each other");
    assert_eq!(read(&here, "do/ns/o/leader.json").await, None, "that is for whoever leads it");
}

const E: u64 = first_epoch(1);

/// With two regions, the first at home.
async fn two(dir: &Dir) -> Relay {
    let relay = Relay::open(&dir.0, 2).unwrap();
    assert!(relay.claim(1, 0).await);
    relay
}

#[tokio::test]
async fn it_fills_the_other_regions_bucket_with_all_it_takes_to_start_there() {
    let dir = Dir::new("other");
    let relay = two(&dir).await;
    let (east, west) = (region("east"), region("west"));
    west.create("do/ns/o/leader.json", br#"{"node":"somebody","epoch":7,"from":7}"#.to_vec()).await.unwrap();
    for old in [log_key(O, 7, 4), snapshot_key(O, 7, 0), snapshot_key(O, E, 2), log_key(O, E, 3)] {
        west.create(&old, b"old".to_vec()).await.unwrap();
    }
    assert_eq!(relay.take(at(E, 0), None, (0, 3), b"abc").await, Answer::Gap);
    assert_eq!(relay.take(at(E, 3), from(3, 0, Some(b"whole")), (3, 5), &zip(b"de")).await, Answer::Got);
    // Killed, it knows as much as before.
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    assert_eq!(relay.take(at(E, 3), None, (5, 6), &zip(b"f")).await, Answer::Got);
    assert_eq!(upload::round(&relay, 1, &west, Some(0), 30).await.0, [], "that is for the one who is there");
    assert!(relay.claim(2, 1).await);
    assert_eq!(relay.home().1, 1);
    let (placed, wrong) = upload::round(&relay, 1, &west, Some(0), 30).await;
    assert!(wrong.is_none());
    assert_eq!((placed, relay.home().1), (vec![(O.into(), E, (3, 6), 1)], 0));
    assert_eq!(read(&west, "do/ns/o/leader.json").await.unwrap(), format!(r#"{{"node":"","epoch":{E},"from":{E}}}"#).as_bytes());
    assert_eq!(read(&west, &snapshot_key(O, E, 3)).await.unwrap(), b"whole");
    let mut there = west.list("do/ns/o/").await.unwrap();
    there.sort();
    let mut all = vec!["do/ns/o/leader.json".to_owned(), snapshot_key(O, E, 3), log_key(O, E, 6)];
    all.sort();
    assert_eq!(there, all, "what nobody reads any more is gone");
    // The region it was in before has to have the rest as well before anything is forgotten.
    assert_eq!(relay.holds().0, 2);
    assert_eq!(upload::round(&relay, 0, &east, None, 0).await.0.len(), 1);
    assert_eq!(relay.holds().0, 0);
}

/// Everything in a region's bucket, unzipped where it is zipped.
async fn all(region: &Region) -> String {
    let mut all = String::new();
    for key in region.list("do/").await.unwrap() {
        let body = read(region, &key).await.unwrap();
        let mut frames = Vec::new();
        let zipped = std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(body.as_slice()), &mut frames).is_ok();
        all += &format!("{key} {}\n", String::from_utf8_lossy(if zipped { &frames } else { &body }));
    }
    all
}

#[tokio::test]
async fn what_was_deleted_leaves_the_other_regions_bucket() {
    let dir = Dir::new("deleted");
    let relay = two(&dir).await;
    let west = region("west");
    relay.take(at(E, 0), from(0, 0, Some(b"a secret")), (0, 3), &zip(b"and another secret")).await;
    upload::round(&relay, 1, &west, Some(1), 0).await;
    upload::round(&relay, 1, &west, None, 0).await;
    assert_eq!(all(&west).await.matches("secret").count(), 2);
    // It was deleted by the frame that ends at 5, and more was written after that.
    relay.take(at(E, 3), None, (3, 6), &zip(b"deleted, more")).await;
    upload::round(&relay, 1, &west, None, 0).await;
    assert_eq!(all(&west).await.matches("secret").count(), 2, "that it was deleted does not delete it");
    assert_eq!(relay.take(at(E, 6), from(6, 5, Some(b"what is left")), (6, 6), b"").await, Answer::Got);
    // Killed before it did anything about it, it knows as much as before.
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    upload::round(&relay, 1, &west, None, 0).await;
    let there = all(&west).await;
    assert!(!there.contains("secret") && there.contains("what is left") && !there.contains("deleted"), "{there}");
    assert!(relay.due(1, 0).is_empty());
}

/// How often a word is in its log, unzipped where it is zipped.
fn logged(dir: &Dir, word: &str) -> usize {
    let count = |bytes: &[u8]| bytes.windows(word.len()).filter(|at| *at == word.as_bytes()).count();
    let unzipped = |bytes: &[u8]| {
        let mut frames = Vec::new();
        let _ = std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(bytes), &mut frames);
        count(&frames)
    };
    let zipped = |log: &[u8]| (0..log.len()).filter(|&i| log[i..].starts_with(&[0x1f, 0x8b, 8])).map(|i| unzipped(&log[i..])).sum::<usize>();
    dir.logs().iter().map(|log| std::fs::read(log).unwrap()).map(|log| count(&log) + zipped(&log)).sum()
}
const BY_AGE: (u64, Duration) = (u64::MAX, Duration::ZERO);
const NOT_YET: (u64, Duration) = (u64::MAX, Duration::MAX);

#[tokio::test]
async fn what_was_deleted_leaves_its_own_log_too() {
    let dir = Dir::new("log");
    let relay = two(&dir).await;
    let west = region("west");
    relay.seal("do/ns/other", 5, 4).await.unwrap();
    relay.take(at(E, 0), from(0, 0, Some(b"a secret")), (0, 3), &zip(b"and another secret")).await;
    relay.tidy_at(BY_AGE.0, BY_AGE.1).await.unwrap();
    assert_eq!(logged(&dir, "secret"), 2, "the other region has not got it yet");
    // It was deleted, and nobody writes anything after that.
    relay.take(at(E, 6), from(6, 5, Some(b"what is left")), (6, 6), b"").await;
    relay.tidy_at(NOT_YET.0, NOT_YET.1).await.unwrap();
    assert_eq!((logged(&dir, "secret"), logged(&dir, "what is left"), relay.holds().0), (0, 1, 1));
    upload::round(&relay, 1, &west, None, 0).await;
    relay.tidy_at(BY_AGE.0, BY_AGE.1).await.unwrap();
    assert_eq!((logged(&dir, "what is left"), dir.logs().len()), (0, 1), "both have it");
    // One that hears nothing leaves its disk in peace.
    let logs = dir.logs();
    relay.tidy_at(BY_AGE.0, BY_AGE.1).await.unwrap();
    assert_eq!(dir.logs(), logs);
    // Started again it needs none of the files from before, and still knows who was taken over.
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    relay.tidy_at(NOT_YET.0, NOT_YET.1).await.unwrap();
    assert!(dir.logs().len() == 1 && dir.logs() != logs);
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    assert_eq!(relay.take(Place { object: "do/ns/other", session: 4, stored: 0 }, None, (0, 1), b"x").await, Answer::Sealed);
    assert_eq!(relay.home().0.term, 1);
}

#[tokio::test]
async fn what_a_bucket_could_not_be_rid_of_is_known_to_one_that_is_started_again() {
    let dir = Dir::new("stubborn");
    let relay = two(&dir).await;
    let west = region("west");
    relay.take(at(E, 0), from(0, 0, Some(b"a secret")), (0, 3), &zip(b"and another secret")).await;
    upload::round(&relay, 1, &west, None, 0).await;
    relay.take(at(E, 6), from(6, 5, Some(b"what is left")), (6, 6), b"").await;
    // The bucket takes what is left, and does not delete what came before it.
    let job = relay.due(1, 0).remove(0);
    west.create(&snapshot_key(O, E, 6), b"what is left".to_vec()).await.unwrap();
    relay.placed((&job.object, job.session), 1, (job.began, 6), 1);
    relay.swept(&job, 1, false);
    assert_eq!(relay.holds().0, 0);
    relay.tidy_at(BY_AGE.0, BY_AGE.1).await.unwrap();
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    upload::round(&relay, 1, &west, None, 0).await;
    let there = all(&west).await;
    assert!(!there.contains("secret") && there.contains("what is left"), "{there}");
    relay.tidy_at(NOT_YET.0, NOT_YET.1).await.unwrap();
    assert_eq!(logged(&dir, "secret"), 0);
}

#[tokio::test]
async fn one_that_was_away_for_long_brings_nothing_back() {
    let dir = Dir::new("away");
    let relay = two(&dir).await;
    let (east, west) = (region("east"), region("west"));
    relay.take(at(E, 0), from(0, 0, Some(b"a secret")), (0, 3), &zip(b"and another secret")).await;
    relay.take(at(E, 0), None, (3, 7), &zip(b"news")).await;
    // Meanwhile the leader deleted that, and the others brought both buckets up to date without it.
    for there in [&east, &west] {
        there.create("do/ns/o/leader.json", format!(r#"{{"node":"n","epoch":{E},"from":{E}}}"#).into_bytes()).await.unwrap();
        there.create(&snapshot_key(O, E, 5), b"what is left".to_vec()).await.unwrap();
    }
    for (r, there) in [&east, &west].into_iter().enumerate() {
        let job = relay.due(r, 0).remove(0);
        let placed = |to, files| relay.placed((&job.object, job.session), r, (job.began, to), files);
        copy(there, &relay.who, &job, true, |p| relay.read(p), placed).await.unwrap();
        let there = all(there).await;
        assert!(!there.contains("secret") && there.contains("news"), "{there}");
    }
    assert_eq!(relay.holds().0, 0, "both have what they lacked");
    // And nothing at all of a session that is over.
    relay.take(at(E, 7), None, (7, 8), &zip(b"late")).await;
    let next = format!(r#"{{"node":"n","epoch":{0},"from":{0}}}"#, E + 1).into_bytes();
    east.store.put(&Path::from("cell/v1/do/ns/o/leader.json"), next.into()).await.unwrap();
    let job = relay.due(0, 0).remove(0);
    copy(&east, &relay.who, &job, true, |p| relay.read(p), |to, files| relay.placed((&job.object, job.session), 0, (job.began, to), files)).await.unwrap();
    assert!(!all(&east).await.contains("late") && relay.due(0, 0).is_empty());
}

#[tokio::test]
async fn an_object_that_starts_from_nothing_again_leaves_nothing_either() {
    let dir = Dir::new("nothing");
    let relay = two(&dir).await;
    let west = region("west");
    relay.take(at(E, 0), from(0, 0, Some(b"a secret")), (0, 3), &zip(b"and another secret")).await;
    upload::round(&relay, 1, &west, None, 0).await;
    relay.take(at(E + 1, 0), from(0, 0, None), (0, 1), &zip(b"new")).await;
    upload::round(&relay, 1, &west, None, 0).await;
    let there = all(&west).await;
    assert!(!there.contains("secret") && there.contains("new"), "{there}");
}

#[tokio::test]
async fn a_bucket_that_names_a_later_session_keeps_it() {
    let dir = Dir::new("later");
    let relay = two(&dir).await;
    let west = region("west");
    let theirs = format!(r#"{{"node":"n","epoch":{0},"from":{0}}}"#, first_epoch(2)).into_bytes();
    west.create("do/ns/o/leader.json", theirs.clone()).await.unwrap();
    relay.take(at(E, 0), from(0, 0, None), (0, 3), b"abc").await;
    let (placed, wrong) = upload::round(&relay, 1, &west, None, 0).await;
    assert!(wrong.is_none());
    assert_eq!((placed.len(), read(&west, "do/ns/o/leader.json").await.unwrap()), (1, theirs));
}

#[tokio::test]
async fn started_again_it_knows_where_the_cell_went() {
    let dir = Dir::new("home");
    let relay = two(&dir).await;
    assert!(relay.hear(3, 1).await, "it missed that the cell moved");
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    relay.tidy_at(1, Duration::MAX).await.unwrap();
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    assert!(!relay.claim(3, 0).await && !relay.hear(1, 0).await && relay.claim(4, 0).await);
}

#[tokio::test]
async fn one_that_was_claimed_and_never_opened_is_not_in_the_way() {
    let dir = Dir::new("claimed");
    let relay = two(&dir).await;
    let west = region("west");
    west.create("do/ns/o/leader.json", format!(r#"{{"node":"n","epoch":{},"from":3}}"#, first_epoch(2)).into_bytes()).await.unwrap();
    west.create(&log_key(O, 3, 4), b"old".to_vec()).await.unwrap();
    relay.take(at(E, 2), from(2, 0, Some(b"whole")), (2, 3), b"c").await;
    upload::round(&relay, 1, &west, None, 0).await;
    // What was before is gone, so it has to start from here.
    assert_eq!(read(&west, &log_key(O, 3, 4)).await, None);
    assert_eq!(read(&west, "do/ns/o/leader.json").await.unwrap(), format!(r#"{{"node":"","epoch":{},"from":{E}}}"#, first_epoch(2)).as_bytes());
}

#[tokio::test]
async fn who_is_to_be_woken_is_where_the_other_region_looks() {
    let dir = Dir::new("alarm");
    let relay = two(&dir).await;
    let west = region("west");
    let at_ = |at| Some(Some(Alarm { at, name: "6f".into() }));
    relay.take_with(at(E, 0), from(0, 0, None), (0, 3), b"abc", at_(0x1234)).await;
    drop(relay);
    let relay = Relay::open(&dir.0, 2).unwrap();
    let key = |at: &str| format!("alarms/{}/{at}/ns/o/a1", relay.who);
    upload::round(&relay, 1, &west, None, 0).await;
    assert_eq!(read(&west, &key("d1234")).await.unwrap(), b"o");
    // It sets another, and in the end none.
    relay.take_with(at(E, 3), None, (3, 4), b"d", at_(0x2345)).await;
    upload::round(&relay, 1, &west, None, 0).await;
    assert_eq!((read(&west, &key("d1234")).await, read(&west, &key("d2345")).await.unwrap()), (None, b"o".to_vec()));
    relay.take_with(at(E, 4), None, (4, 5), b"e", Some(None)).await;
    upload::round(&relay, 1, &west, None, 0).await;
    assert_eq!(west.list("alarms/").await.unwrap(), [""; 0]);
}

#[tokio::test]
async fn a_file_that_one_region_has_is_brought_to_the_other_as_it_was() {
    let (regions, file) = ([region("east"), region("west")], "services/r2/builds/9f3c");
    let at = Path::from(format!("cell/v1/{file}"));
    everywhere(&regions, file).await.unwrap();
    assert!(regions[0].store.head(&at).await.is_err());
    let noted = || (Attribute::Metadata("workerd-r2".into()), AttributeValue::from("{\"checksums\":{}}"));
    let as_workerd = PutOptions { attributes: Attributes::from_iter([noted()]), ..PutOptions::default() };
    regions[1].store.put_opts(&at, "a build".into(), as_workerd).await.unwrap();
    for _ in 0..2 {
        everywhere(&regions, file).await.unwrap();
        let got = regions[0].store.get(&at).await.unwrap();
        assert_eq!(got.attributes.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>(), [noted()]);
        assert_eq!(got.bytes().await.unwrap(), "a build");
    }
}

/// What a process has in the bucket about itself (workerd's `cluster/registry.rs`).
fn node(name: &str, address: &str, expires_ms: u64, write: u64) -> Vec<u8> {
    format!(r#"{{"node":"{name}","address":"{address}","expires_ms":{expires_ms},"instance":18446744073709551615,"draining":false,"write":{write}}}"#).into_bytes()
}
async fn record(region: &Region, name: &str) -> serde_json::Value {
    serde_json::from_slice(&read(region, &format!("nodes/{name}.json")).await.unwrap()).unwrap()
}

#[tokio::test]
async fn who_died_is_signed_out_and_nobody_else() {
    let here = region("here");
    for (name, address, until, write) in [("dead", "10.0.0.1:7000", 9_000, 7), ("before", "10.0.0.1:7000", 0, 3), ("alive", "10.0.0.2:7000", 9_000, 5)] {
        here.create(&format!("nodes/{name}.json"), node(name, address, until, write)).await.unwrap();
    }
    here.create("nodes/broken.json", b"{".to_vec()).await.unwrap();
    assert_eq!(gone(&here, "10.0.0.1:7000").await.unwrap(), ["dead"]);
    // As workerd says it when it leaves by itself: the write that counts is the one with the higher number.
    let said = serde_json::json!({ "node": "dead", "address": "10.0.0.1:7000", "expires_ms": 0, "instance": u64::MAX, "draining": true, "write": 8 });
    assert_eq!(record(&here, "dead").await, said);
    assert_eq!((record(&here, "before").await["write"].as_u64(), record(&here, "alive").await["expires_ms"].as_u64()), (Some(3), Some(9_000)));
    assert!(gone(&here, "10.0.0.1:7000").await.unwrap().is_empty(), "once is enough");
}

#[tokio::test]
async fn one_that_leaves_waits_for_nobody_only_where_nobody_else_is_signed_in() {
    let here = region("here");
    let is = async |now| who_is_left(&here, "10.0.0.1:7000", now).await.unwrap();
    assert_eq!(is(5_000).await, Left::Nobody, "nobody ever was");
    // Itself, one that ran there before it, and one that died at another address some time ago.
    for (name, address, until) in [("leaves", "10.0.0.1:7000", 9_000), ("before", "10.0.0.1:7000", 0), ("dead", "10.0.0.2:7000", 4_000)] {
        here.create(&format!("nodes/{name}.json"), node(name, address, until, 1)).await.unwrap();
    }
    assert_eq!(is(5_000).await, Left::Itself);
    assert_eq!(is(3_999).await, Left::Another, "for all anybody knew, that one still ran");
    gone(&here, "10.0.0.1:7000").await.unwrap();
    assert_eq!(is(5_000).await, Left::Nobody);
    here.create("nodes/broken.json", b"{".to_vec()).await.unwrap();
    assert_eq!(is(5_000).await, Left::Another, "who that is nobody knows");
}

#[tokio::test]
async fn whoever_has_another_key_does_not_start_beside_others_and_may_once_they_are_gone() {
    let here = region("here");
    let may = async |address, key: &str, now| may_start(&here, address, key.as_bytes(), None, now).await.unwrap();
    let (first, second) = ("10.0.0.1:7000", "10.0.0.2:7000");
    assert_eq!(may(first, "one", 100_000).await, May::Start, "nobody ever was here");
    assert_eq!(may(second, "another", 101_000).await, May::NotYet(Alike::Key), "the first is not signed in yet");
    assert_eq!(may(second, "one", 101_000).await, May::Start);
    here.create("nodes/a.json", node("a", first, 200_000, 1)).await.unwrap();
    assert_eq!(may(second, "another", 150_000).await, May::NotBeside(Alike::Key, vec![first.into()]));
    assert_eq!(may(second, "one", 150_000).await, May::Start);
    // That one never came, and the first is gone for good, without a word: its lease is over.
    assert_eq!(may(second, "another", 200_001).await, May::Start);
    assert_eq!(may(first, "one", 200_002).await, May::NotYet(Alike::Key), "now it is the other way round");
    let said = String::from_utf8(read(&here, "key.json").await.unwrap()).unwrap();
    assert!(!said.contains("another"), "the bucket has a fingerprint, not the key: {said}");
}

#[tokio::test]
async fn whoever_asks_other_systems_outside_does_not_start_beside_others_either() {
    let here = region("here");
    let may = async |address, asks: Option<&str>, now| may_start(&here, address, b"one", asks, now).await.unwrap();
    let (first, second) = ("10.0.0.1:7000", "10.0.0.2:7000");
    let (printer, moved) = (r#"{"printer":{"url":"http://10.0.0.7:9100"}}"#, r#"{"printer":{"key":"made-up-1","url":"https://printer.example"}}"#);
    assert_eq!(may(first, Some(printer), 100_000).await, May::Start);
    assert_eq!([may(second, Some(moved), 101_000).await, may(second, None, 101_000).await], [May::NotYet(Alike::Outside), May::NotYet(Alike::Outside)]);
    assert_eq!(may(second, Some(printer), 101_000).await, May::Start);
    here.create("nodes/a.json", node("a", first, 200_000, 1)).await.unwrap();
    for asks in [Some(moved), None] {
        assert_eq!(may(second, asks, 150_000).await, May::NotBeside(Alike::Outside, vec![first.into()]));
    }
    // A key that is another one is said first: with that nothing else can be compared.
    assert_eq!(may_start(&here, second, b"another", Some(printer), 150_000).await.unwrap(), May::NotBeside(Alike::Key, vec![first.into()]));
    // All were stopped to change it.
    assert_eq!(may(second, Some(moved), 200_001).await, May::Start);
    let said = String::from_utf8(read(&here, "key.json").await.unwrap()).unwrap();
    assert!(!["printer", "http", "made-up"].iter().any(|word| said.contains(word)), "the bucket has a fingerprint and no more: {said}");
    // One without any starts beside those of an earlier appd, which say nothing of it; and leaves nothing that they would not have written.
    assert_eq!(may(first, None, 300_000).await, May::Start);
    assert!(!String::from_utf8(read(&here, "key.json").await.unwrap()).unwrap().contains("outside"));
}

/// A file with this in it, which these may read.
fn file(name: &str, text: &str, mode: u32) -> String {
    use std::os::unix::fs::PermissionsExt;
    let at = std::env::temp_dir().join(format!("appd-outside-{}-{name}.json", std::process::id()));
    std::fs::write(&at, text).unwrap();
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(mode)).unwrap();
    at.display().to_string()
}

#[test]
fn the_file_with_the_systems_outside_is_read_by_nobody_else_and_no_key_in_it_is_said() {
    let fine = r#"{ "printer": { "url": "http://10.0.0.7:9100" }, "payments": { "url": "https://api.payments.example", "key": "made-up-1" } }"#;
    let read = |name: &str, text: &str, mode: u32| { let at = file(name, text, mode); let said = appd_relay::outside::read(&at); std::fs::remove_file(at).unwrap(); said };
    let said = read("fine", fine, 0o600).unwrap();
    assert!(said.is_some());
    // It says the same in whatever order it is written.
    assert_eq!(read("turned", r#"{"payments":{"key":"made-up-1","url":"https://api.payments.example"},"printer":{"url":"http://10.0.0.7:9100"}}"#, 0o440).unwrap(), said);
    for (name, text, mode, says) in [
        ("everybody", fine, 0o644, "everybody on this machine"), ("written", fine, 0o602, "everybody on this machine"), ("broken", "{ \"payments\": { \"key\": \"made-up-1\" ", 0o600, "is no JSON"), ("bare", "made-up-1", 0o600, "is no JSON"),
        ("clear", r#"{ "payments": { "url": "http://10.0.0.8", "key": "made-up-1" } }"#, 0o600, "its address is not https"),
    ] {
        let why = read(name, text, mode).unwrap_err();
        assert!(why.contains(says) && why.contains(&format!("{name}.json")) && !why.contains("made-up"), "{name}: {why}");
    }
    // There need not be one, nor anything in it.
    assert_eq!([appd_relay::outside::read("/nowhere/outside.json").unwrap(), read("empty", "{}", 0o600).unwrap()], [None, None]);
}

#[tokio::test]
async fn of_several_with_different_keys_that_start_at_once_one_key_wins() {
    let here = region("here");
    let all = futures::future::join_all([("10.0.0.1:7000", "one"), ("10.0.0.2:7000", "two"), ("10.0.0.3:7000", "three")].map(|(address, key)| may_start(&here, address, key.as_bytes(), None, 100_000))).await;
    assert_eq!(all.into_iter().filter(|may| *may.as_ref().unwrap() == May::Start).count(), 1);
}

#[tokio::test]
async fn where_the_machine_is_short_of_memory_one_leaves_after_another() {
    let here = region("here");
    let (first, second, third) = ("10.0.0.1:7000", "10.0.0.2:7000", "10.0.0.3:7000");
    let may = async |address, now| may_leave(&here, address, now).await.unwrap();
    let signed_in = async |name: &str, address: &str, until| here.create(&format!("nodes/{name}.json"), node(name, address, until, 1)).await.unwrap();
    assert!(!may(first, 100_000).await, "nobody said that it started here");
    assert_eq!(may_start(&here, first, b"one", None, 100_000).await.unwrap(), May::Start);
    assert!(!may(second, 159_999).await, "somebody started a moment ago");
    // All of them at once, and one goes.
    let all = futures::future::join_all([first, second, third].map(|address| may_leave(&here, address, 160_000))).await;
    assert_eq!(all.into_iter().filter(|may| *may.as_ref().unwrap()).count(), 1);
    let left = serde_json::from_slice::<serde_json::Value>(&read(&here, "key.json").await.unwrap()).unwrap()["left"].as_str().unwrap().to_owned();
    let others: Vec<_> = [first, second, third].into_iter().filter(|at| *at != left).collect();
    assert!(!may(others[0], 219_999).await);
    // Its place is still empty. Another one that starts meanwhile is not the one that is waited for.
    signed_in("other", others[0], 900_000).await;
    assert!(!may(others[0], 220_000).await);
    assert_eq!(may_start(&here, others[0], b"one", None, 230_000).await.unwrap(), May::Start);
    assert!(!may(others[1], 300_000).await);
    signed_in("back", &left, 900_000).await;
    assert!(may(others[1], 300_000).await);
    // That one never comes back: somebody took it away. After ten minutes nobody waits for it any more.
    assert!(!may(others[0], 899_999).await);
    assert!(may(others[0], 900_000).await);
}

/// A bucket in which a renewal that the dead had sent arrives before each of the first writes.
struct Late(Region, std::cell::Cell<u64>);
impl Bucket for Late {
    type Error = object_store::Error;
    type Version = object_store::UpdateVersion;
    async fn get(&self, key: &str) -> Result<Option<(Vec<u8>, Self::Version)>, Self::Error> {
        self.0.get(key).await
    }
    async fn create(&self, key: &str, body: Vec<u8>) -> Result<(), Self::Error> {
        self.0.create(key, body).await
    }
    async fn swap(&self, key: &str, body: Vec<u8>, was: Option<Self::Version>) -> Result<bool, Self::Error> {
        if self.1.get() > 0 {
            let (_, now) = self.0.get(key).await?.unwrap();
            assert!(self.0.swap(key, node("dead", "10.0.0.1:7000", 99_000, 100 - self.1.get()), Some(now)).await?);
            self.1.set(self.1.get() - 1);
        }
        self.0.swap(key, body, was).await
    }
    async fn list(&self, prefix: &str) -> Result<Vec<String>, Self::Error> {
        self.0.list(prefix).await
    }
    async fn delete(&self, key: &str) -> Result<(), Self::Error> {
        self.0.delete(key).await
    }
}

#[tokio::test]
async fn a_renewal_that_was_on_its_way_does_not_bring_the_dead_back() {
    let here = Late(region("here"), std::cell::Cell::new(2));
    here.create("nodes/dead.json", node("dead", "10.0.0.1:7000", 9_000, 7)).await.unwrap();
    assert_eq!(gone(&here, "10.0.0.1:7000").await.unwrap(), ["dead"]);
    let now = record(&here.0, "dead").await;
    assert_eq!((now["expires_ms"].as_u64(), now["write"].as_u64()), (Some(0), Some(100)));
}
