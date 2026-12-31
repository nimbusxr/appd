//! The file with the systems outside, on several servers that are one node (src/outside.rs): random histories of three servers and the bucket they share, with
//! a clock of their own. Everything that is asked of the bucket takes a while, and anything may happen meanwhile. `SEEDS=20000 cargo test -p appd-relay --test outside`
//! tries more of them.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

use appd_relay::copy::Bucket;
use appd_relay::key::{May, may_start};
use appd_relay::outside::{OwnFile, Set, begins, looks, read, unsure};
use serde_json::{Value, json};

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

/// A bucket that takes a while for each question, before it does anything and after it did.
#[derive(Clone, Default)]
struct Store(Rc<RefCell<BTreeMap<String, (Vec<u8>, u64)>>>, Rc<RefCell<u64>>);
struct Later(bool);
impl Future for Later {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if std::mem::replace(&mut self.0, true) { Poll::Ready(()) } else { Poll::Pending }
    }
}
impl Store {
    fn put(&self, key: &str, body: Vec<u8>) {
        *self.1.borrow_mut() += 1;
        self.0.borrow_mut().insert(key.into(), (body, *self.1.borrow()));
    }
    fn read(&self, key: &str) -> Value {
        self.0.borrow().get(key).map_or(Value::Null, |(body, _)| serde_json::from_slice(body).unwrap())
    }
}
impl Bucket for Store {
    type Error = Infallible;
    type Version = u64;
    async fn get(&self, key: &str) -> Result<Option<(Vec<u8>, u64)>, Infallible> {
        Later(false).await;
        let got = self.0.borrow().get(key).cloned();
        Later(false).await;
        Ok(got)
    }
    async fn create(&self, key: &str, body: Vec<u8>) -> Result<(), Infallible> {
        self.swap(key, body, None).await.map(|_| ())
    }
    async fn swap(&self, key: &str, body: Vec<u8>, was: Option<u64>) -> Result<bool, Infallible> {
        Later(false).await;
        let same = self.0.borrow().get(key).map(|(_, version)| *version) == was;
        if same {
            self.put(key, body);
        }
        Later(false).await;
        Ok(same)
    }
    async fn list(&self, prefix: &str) -> Result<Vec<String>, Infallible> {
        Later(false).await;
        Ok(self.0.borrow().keys().filter(|key| key.starts_with(prefix)).cloned().collect())
    }
    async fn delete(&self, key: &str) -> Result<(), Infallible> {
        self.0.borrow_mut().remove(key);
        Ok(())
    }
}

/// A file that names one system, at this address; "" is none.
fn file(at: &str) -> OwnFile {
    if at.is_empty() { OwnFile::default() } else { OwnFile { print: at.into(), systems: [("printer".to_owned(), json!({ "url": format!("http://{at}") }))].into() } }
}
const FILES: [&str; 4] = ["", "a", "b", "c"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Is {
    /// Nothing runs there, and whoever starts it asks whether it may.
    Off,
    /// It was started, and signs in at this time.
    Starts(u64),
    In,
}
enum Did {
    May(Result<May, String>),
    Looked,
}
struct Server {
    address: String,
    file: Result<OwnFile, String>,
    folder: Rc<RefCell<Option<Set>>>,
    is: Is,
    /// Until when whoever died there is taken to run.
    lease: u64,
    does: Option<(u64, Pin<Box<dyn Future<Output = Did>>>)>,
    /// It started though the bucket did not say by which one the others go.
    blind: bool,
}

struct Place {
    seed: u64,
    dice: Dice,
    bucket: Store,
    now: u64,
    servers: Vec<Server>,
    /// Which one all went by, one after another, and up to where the node has come.
    counted: Vec<String>,
    node: (Option<usize>, Option<String>, usize),
    asked: usize,
}
impl Place {
    fn new(seed: u64) -> Place {
        let servers = (1..=3).map(|n| Server { address: format!("10.0.0.{n}:7000"), file: Ok(file("a")), folder: Rc::default(), is: Is::Off, lease: 0, does: None, blind: false }).collect();
        Place { seed, dice: Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1), bucket: Store::default(), now: 1_000_000, servers, counted: vec![String::new()], node: (None, None, 0), asked: 0 }
    }
    fn signs(&self, i: usize, until: u64) {
        self.bucket.put(&format!("nodes/{i}.json"), json!({ "address": self.servers[i].address, "expires_ms": until }).to_string().into_bytes());
    }
    /// One thing happens. `calm`: nothing breaks, and nobody writes a file.
    fn step(&mut self, calm: bool) {
        self.now += 1 + self.dice.below(200) as u64;
        let i = self.dice.below(3);
        if !calm {
            match self.dice.below(400) {
                0..=4 => self.servers[i].file = if self.dice.one_in(6) { Err("the file is no JSON".into()) } else { Ok(file(FILES[self.dice.below(4)])) },
                // The same on each, one after another.
                5..=7 => { let which = file(FILES[self.dice.below(4)]); for server in &mut self.servers { if self.dice.below(4) > 0 { server.file = Ok(which.clone()); } } }
                8..=9 if self.servers[i].is != Is::Off => self.dies(i),
                _ => {}
            }
        }
        self.goes_on(i);
        self.node_asks();
    }
    fn dies(&mut self, i: usize) {
        // Whoever saw it end says so, or its lease has to be over first. Its container is there still, or another is in its place.
        let until = if self.dice.one_in(2) { 0 } else { self.now + 20_000 };
        if self.servers[i].is == Is::In {
            self.signs(i, until);
            self.servers[i].lease = until;
        }
        if self.dice.one_in(2) {
            self.servers[i].folder = Rc::default();
        }
        (self.servers[i].is, self.servers[i].does, self.servers[i].blind) = (Is::Off, None, false);
    }
    fn goes_on(&mut self, i: usize) {
        if let Is::Starts(at) = self.servers[i].is {
            if self.now >= at {
                self.servers[i].is = Is::In;
                self.signs(i, u64::MAX);
            }
        }
        let (bucket, now, server) = (self.bucket.clone(), self.now, &mut self.servers[i]);
        let Some((since, mut does)) = server.does.take() else {
            let (me, read, folder) = (server.address.clone(), server.file.clone(), server.folder.clone());
            let starts = server.is == Is::Off;
            server.does = Some((now, Box::pin(async move {
                let had = folder.borrow().clone();
                let mut keeps = |set: &Set| *folder.borrow_mut() = Some(set.clone());
                let read = read.as_ref().map_err(String::as_str);
                if !starts {
                    let Ok(_) = looks(&bucket, &me, read, &had.unwrap_or_default(), &mut keeps, now).await;
                    return Did::Looked;
                }
                let had = had.unwrap_or_default();
                keeps(&unsure(&me, read.ok(), &had));
                let Ok(may) = may_start(&bucket, &me, b"one", now).await;
                if may != May::Start {
                    return Did::May(Ok(may));
                }
                let Ok(may) = begins(&bucket, &me, read, &had, &mut keeps, now).await;
                Did::May(may)
            })));
            return;
        };
        // Whoever asked waits for three seconds.
        let late = now - since > 3_000;
        let did = if late { Poll::Pending } else { does.as_mut().poll(&mut Context::from_waker(futures::task::noop_waker_ref())) };
        let soon = now + 200 + self.dice.next() % 12_000;
        match did {
            Poll::Ready(Did::May(Ok(May::Start))) => (server.is, server.blind) = (Is::Starts(soon), false),
            Poll::Ready(Did::May(_)) => {}
            // (Its file may be another than the one by which the others go, and it does not have that one.)
            Poll::Ready(Did::Looked) => server.blind &= server.folder.borrow().as_ref().is_none_or(|set| set.now.is_none()),
            // (It starts all the same.)
            Poll::Pending if late && server.is == Is::Off => (server.is, server.blind) = (Is::Starts(soon), true),
            Poll::Pending if late => {}
            Poll::Pending => server.does = Some((since, does)),
        }
        let used = self.bucket.read("key.json")["outside"].as_str().unwrap_or_default().to_owned();
        if self.counted.last() != Some(&used) {
            // Every server that is signed in has it.
            for one in self.servers.iter().filter(|one| one.is == Is::In && !one.blind) {
                let folder = one.folder.borrow().clone().unwrap();
                assert!(used.is_empty() || folder.now.iter().chain(&folder.next).any(|file| file.print == used), "seed {}: {} has not {used:?}: {folder:?}", self.seed, one.address);
            }
            self.counted.push(used);
        }
    }
    /// The node is in one of the servers that are signed in, and asks its printer.
    fn node_asks(&mut self) {
        let (at, last, came) = &mut self.node;
        if at.is_none_or(|i| self.servers[i].is != Is::In || self.dice.one_in(300)) {
            let all: Vec<_> = (0..3).filter(|i| self.servers[*i].is == Is::In).collect();
            *at = (!all.is_empty()).then(|| all[self.dice.below(all.len())]);
        }
        let Some(i) = *at else { return };
        let folder = self.servers[i].folder.borrow().clone().unwrap();
        assert!(folder.now.is_some() || self.servers[i].blind, "seed {}: it goes by none", self.seed);
        let Some(by) = folder.by(last.as_deref()) else { return };
        assert_eq!(*by, file(&by.print));
        // One that counted, and never one before that.
        let which = self.counted.iter().skip(*came).position(|print| *print == by.print);
        *came += which.unwrap_or_else(|| panic!("seed {}: the node goes by {:?} at {}, after {:?} and {:?}", self.seed, by.print, self.servers[i].address, self.counted, self.counted[*came]));
        *last = Some(by.print.clone());
        self.asked += 1;
    }
    fn stands(&self) -> String {
        self.servers.iter().map(|one| format!("\n{} {:?} {:?} {:?}", one.address, one.is, one.file, one.folder.borrow())).collect::<String>() + &self.bucket.read("key.json").to_string()
    }
}

fn seeds() -> u64 {
    std::env::var("SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(400)
}

#[test]
fn all_servers_go_by_one_file_whatever_happens_to_them_and_by_the_new_one_once_each_has_it() {
    let (mut asked, mut counted) = (0, 0);
    for seed in 1..=seeds() {
        let mut place = Place::new(seed);
        for _ in 0..6_000 {
            place.step(false);
        }
        // Everything is well again, and the same file is on each.
        let last = file(FILES[1 + place.dice.below(3)]);
        place.servers.iter_mut().for_each(|one| one.file = Ok(last.clone()));
        let well = |place: &Place| place.servers.iter().all(|one| one.is == Is::In && one.folder.borrow().as_ref().is_some_and(|set| *set == Set { now: Some(last.clone()), ..Set::default() }));
        let mut steps = 0;
        while !well(&place) {
            place.step(true);
            steps += 1;
            assert!(steps < 6_000, "seed {seed}: they do not come to go by {:?}: {}", last.print, place.stands());
        }
        assert_eq!(place.node.1.is_some(), place.asked > 0);
        (asked, counted) = (asked + place.asked, counted + place.counted.len());
    }
    assert!(asked as u64 > 1_000 * seeds() && counted as u64 > 5 * seeds(), "too little happened: {asked}, {counted}");
}

/// What is asked of a bucket here is over at once.
fn done<T>(asked: impl Future<Output = Result<T, Infallible>>) -> T {
    let Ok(said) = futures::executor::block_on(async { let mut asked = std::pin::pin!(asked); std::future::poll_fn(|cx| { cx.waker().wake_by_ref(); asked.as_mut().poll(cx) }).await });
    said
}
const ONE: &str = "10.0.0.1:7000";
const TWO: &str = "10.0.0.2:7000";
fn signed_in(bucket: &Store, address: &str, until: u64) {
    bucket.put(&format!("nodes/{address}.json"), json!({ "address": address, "expires_ms": until }).to_string().into_bytes());
}
fn start(bucket: &Store, me: &str, read: Result<&OwnFile, &str>, had: &Set, now: u64) -> (Result<May, String>, Set) {
    let mut set = Set::default();
    let may = done(begins(bucket, me, read, had, &mut |kept| set = kept.clone(), now));
    (may, set)
}
fn look(bucket: &Store, me: &str, read: Result<&OwnFile, &str>, had: &Set, now: u64) -> Set {
    done(looks(bucket, me, read, had, &mut |_| {}, now))
}

#[test]
fn whoever_is_waited_for_is_named_and_so_is_what_is_wrong_with_a_file() {
    let (bucket, a, b) = (Store::default(), file("a"), file("b"));
    let goes_by = |one: &OwnFile| Set { now: Some(one.clone()), ..Set::default() };
    let starts = |me, now| { let (may, set) = start(&bucket, me, Ok(&a), &Set::default(), now); assert_eq!((may, &set), (Ok(May::Start), &goes_by(&a))); signed_in(&bucket, me, u64::MAX); set };
    let (first, second) = (starts(ONE, 100_000), starts(TWO, 101_000));

    // The new one is on the first only. Both say so, and go by the one before.
    let waits = Some(format!("a new outside.json is on {ONE}, and not on {TWO} yet: until it is, all of them go by the one before"));
    let first = look(&bucket, ONE, Ok(&b), &first, 200_000);
    assert_eq!(first, Set { now: Some(a.clone()), next: vec![b.clone()], problem: waits.clone() });
    assert_eq!(look(&bucket, TWO, Ok(&a), &second, 200_000), Set { problem: waits, ..goes_by(&a) });
    // There is another on the second, and then one that is in no order.
    let second = look(&bucket, TWO, Ok(&file("c")), &second, 201_000);
    assert_eq!(second.problem, Some(format!("there are different new files outside.json on {ONE}, {TWO}: until all servers here have the same, they go by the one before")));
    let second = look(&bucket, TWO, Err("the file is no JSON"), &second, 202_000);
    assert_eq!(second, Set { problem: Some(format!("on {TWO} the file is no JSON. Until it is in order, it goes on with the last one that was")), ..goes_by(&a) });
    // (What it is stands there. The others say only where.)
    let first = look(&bucket, ONE, Ok(&b), &first, 202_500);
    assert_eq!(first.problem, Some(format!("a new outside.json is on {ONE}, and not in order on {TWO}: until it is, all of them go by the one before")));
    let back = look(&bucket, ONE, Ok(&a), &first, 202_600);
    assert_eq!(back, Set { problem: Some(format!("the new outside.json on {TWO} is not in order: until it is, all servers here go by the one before")), ..goes_by(&a) });
    let first = look(&bucket, ONE, Ok(&b), &back, 202_700);
    // It is there now. Whoever sees that first goes by it, and the other hears of it.
    assert_eq!(look(&bucket, TWO, Ok(&b), &second, 203_000), goes_by(&b));
    assert_eq!(look(&bucket, ONE, Ok(&b), &first, 204_000), goes_by(&b));
    // A server whose lease is over is waited for no more. Nor is one alone.
    signed_in(&bucket, TWO, 205_000);
    assert_eq!(look(&bucket, ONE, Ok(&a), &goes_by(&b), 206_000), goes_by(&a));
    assert!(bucket.read("key.json")["has"][TWO].is_null());
}

#[test]
fn one_that_starts_beside_others_starts_by_the_one_that_they_go_by_or_not_at_all() {
    let (bucket, a, b) = (Store::default(), file("a"), file("b"));
    let had = Set { now: Some(a.clone()), ..Set::default() };
    assert_eq!(start(&bucket, ONE, Ok(&a), &Set::default(), 100_000), (Ok(May::Start), had.clone()));
    // The first is not signed in yet, and then it is. What runs in the other's place never had the file before.
    assert_eq!(start(&bucket, TWO, Ok(&b), &Set::default(), 101_000).0, Ok(May::NotYet));
    signed_in(&bucket, ONE, 300_000);
    assert_eq!(start(&bucket, TWO, Ok(&b), &Set::default(), 150_000).0, Ok(May::NotBeside(vec![ONE.into()])));
    assert_eq!(start(&bucket, TWO, Err("the file is no JSON"), &Set::default(), 150_000).0, Err("the file is no JSON".into()));
    // Its program only ended, and what it went by is there still.
    let (may, set) = start(&bucket, TWO, Ok(&b), &had, 151_000);
    assert_eq!((may, set.now, set.next), (Ok(May::Start), Some(a.clone()), vec![b.clone()]));
    let (may, set) = start(&bucket, TWO, Err("the file is no JSON"), &had, 152_000);
    assert_eq!((may, set.now, set.problem.is_some()), (Ok(May::Start), Some(a.clone()), true));
    // All are gone: what the next one has counts.
    assert_eq!(start(&bucket, TWO, Ok(&b), &Set::default(), 300_001), (Ok(May::Start), Set { now: Some(b), ..Set::default() }));
}

#[test]
fn those_of_an_earlier_appd_are_waited_for_and_what_they_wrote_down_counts() {
    let (bucket, a, b) = (Store::default(), file("a"), file("b"));
    // As 0.1.3 writes it: by which one it goes, and nothing of who has which.
    bucket.put("key.json", json!({ "key": "k", "outside": "a", "started_ms": 1_000 }).to_string().into_bytes());
    signed_in(&bucket, TWO, u64::MAX);
    let (may, set) = start(&bucket, ONE, Ok(&a), &Set::default(), 100_000);
    assert_eq!((may, &set), (Ok(May::Start), &Set { now: Some(a.clone()), ..Set::default() }));
    signed_in(&bucket, ONE, u64::MAX);
    let set = look(&bucket, ONE, Ok(&b), &set, 200_000);
    assert_eq!((set.now, set.problem), (Some(a), Some(format!("a new outside.json is on {ONE}, and not on {TWO} yet: until it is, all of them go by the one before"))));
    // One of that kind starts again, and leaves out what it does not know. The next time that is said again.
    bucket.put("key.json", json!({ "key": "k", "outside": "a", "started_ms": 201_000 }).to_string().into_bytes());
    look(&bucket, ONE, Ok(&b), &Set { now: Some(file("a")), next: vec![b.clone()], problem: None }, 202_000);
    assert_eq!(bucket.read("key.json"), json!({ "key": "k", "outside": "a", "started_ms": 201_000, "has": { ONE: { "outside": "b", "since": 202_000 } } }));
}

/// A file with this in it, which these may read.
fn on_disk(name: &str, text: &str, mode: u32) -> String {
    use std::os::unix::fs::PermissionsExt;
    let at = std::env::temp_dir().join(format!("appd-outside-{}-{name}.json", std::process::id()));
    std::fs::write(&at, text).unwrap();
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(mode)).unwrap();
    at.display().to_string()
}

#[test]
fn the_file_is_read_by_nobody_else_and_no_key_in_it_is_said() {
    let fine = r#"{ "printer": { "url": "http://10.0.0.7:9100" }, "payments": { "url": "https://api.payments.example", "key": "made-up-1" } }"#;
    let read = |name: &str, text: &str, mode: u32| { let at = on_disk(name, text, mode); let said = read(&at, b"one"); std::fs::remove_file(at).unwrap(); said };
    let said = read("fine", fine, 0o600).unwrap();
    assert_eq!((said.systems.len(), said.print.len()), (2, 32));
    assert!(!format!("{said:?}").contains("made-up"));
    // It says the same in whatever order it is written, and another key is another file.
    assert_eq!(read("turned", r#"{"payments":{"key":"made-up-1","url":"https://api.payments.example"},"printer":{"url":"http://10.0.0.7:9100"}}"#, 0o440).unwrap(), said);
    assert_ne!(read("other", &fine.replace("made-up-1", "made-up-2"), 0o600).unwrap().print, said.print);
    for (name, text, mode, says) in [
        ("everybody", fine, 0o644, "everybody on this machine"), ("written", fine, 0o602, "everybody on this machine"), ("broken", "{ \"payments\": { \"key\": \"made-up-1\" ", 0o600, "is no JSON"), ("bare", "made-up-1", 0o600, "is no JSON"),
        ("clear", r#"{ "payments": { "url": "http://10.0.0.8", "key": "made-up-1" } }"#, 0o600, "its address is not https"),
    ] {
        let why = read(name, text, mode).unwrap_err();
        assert!(why.contains(says) && why.contains(&format!("{name}.json")) && !why.contains("made-up"), "{name}: {why}");
    }
    // There need not be one, nor anything in it.
    assert_eq!([appd_relay::outside::read("/nowhere/outside.json", b"one").unwrap(), read("empty", "{}", 0o600).unwrap()], [OwnFile::default(), OwnFile::default()]);
    // And the bucket is told a print and no more.
    let bucket = Store::default();
    assert_eq!(start(&bucket, ONE, Ok(&said), &Set::default(), 100_000).0, Ok(May::Start));
    let kept = bucket.read("key.json").to_string();
    assert!(kept.contains(&said.print) && !["printer", "http", "made-up"].iter().any(|word| kept.contains(word)), "{kept}");
}
