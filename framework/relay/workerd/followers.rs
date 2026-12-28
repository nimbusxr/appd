// SPDX-License-Identifier: Apache-2.0
// Part of appd (https://github.com/nimbusxr/appd), built into its workerd. It is not Cloudflare's.

//! Followers: machines nearby that say they have a commit before the bucket
//! does, as the Storage Relay Service's do.
//!
//! A commit goes to every follower as it is captured, and is acknowledged
//! once `need` of them have it on disk; the bucket gets it later, in larger
//! batches (`leader.rs`). A follower forgets what it is told the bucket has,
//! and puts there itself what nobody told it about.
//!
//! The object's leader record names the followers its epoch writes to
//! (`Followed`). Whoever takes the object over first has so many of them
//! stop listening to the epochs before its own that any `need` include one
//! of those, and replays what they hold over what the bucket has. An old
//! leader that still writes then finds too few who listen; it goes by the
//! bucket, and by leader.json, as without followers.
//!
//! A follower is named by its disk: one that lost it is another, which
//! cannot answer for what the first one had. An object whose followers are
//! gone or back for a while goes on with those that are there, once the
//! bucket has all it had (`Leaders::refollow`).
//!
//! With two regions, each with a bucket, the followers are in both and in a
//! third place, and the nodes of one region lead every object: the cluster is
//! at home there. They write to their region's bucket; the followers see to
//! it that the other has the same, and keep a commit until both do. So a
//! follower has to have something whole: an epoch `Begin`s with the object as
//! it was then. And the bucket here is no longer enough to acknowledge
//! anything: if too few followers answer, a commit waits for them. When the
//! other region's bucket has a long log of an object, a follower asks for a
//! new start: that is all of the object, over what may be a long line, so it
//! goes beside the commits, which do not wait for it. When the
//! cluster moves, followers stop listening to the region it was in, and whose
//! nodes start in the other (`framework/relay/src/home.rs`) have them all from its
//! bucket, at the epochs of another term (`epochs`).
//!
//! With `--multithreaded` each thread leads objects of its own, and writes to
//! the followers itself (`Followers`). What is known of them, and of the
//! objects' alarms, is the process's (`SharedFollowers`): one thread asks who
//! they are and tells the others that one is back, and whichever thread finds
//! that one does not answer says so to all.
//!
//! Set by `WORKERD_CLUSTER_FOLLOWERS`, their URLs, separated by spaces or commas;
//! `WORKERD_CLUSTER_FOLLOWERS_KEY`, the secret they share; and
//! `WORKERD_CLUSTER_FOLLOWERS_NEED`, how many of them acknowledge a commit, by
//! default most. `WORKERD_CLUSTER_FOLLOWERS_GONE` names followers whose disks
//! will never be back: whoever sets it says that what only they had, if
//! anything, is lost, and objects start without hearing from them. With two
//! regions also by `WORKERD_CLUSTER_HOME`, the one this node is in, and
//! `WORKERD_CLUSTER_TERM`, since when the cluster is at home there; followers
//! are then each `<who>@<url>`.

use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use bytes::Bytes;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use serde::Deserialize;
use serde::Serialize;
use tokio::sync::watch;

use crate::Epoch;
use crate::Error;
use crate::Result;
use crate::Sequence;
use crate::hex;
use crate::hmac_sha256;
use crate::http::Http;
use crate::http::HttpResponse;
use crate::http::Payload;
use crate::sha256;

/// How long a follower has to answer, and to send the next piece of one.
const TIMEOUT: (Duration, Duration) = (Duration::from_secs(1), Duration::from_secs(5));
/// How often followers are asked who they are.
const MEET_EVERY: Duration = Duration::from_millis(500);
/// How long the bucket may be behind the followers, and by how much.
const UPLOAD_AFTER: Duration = Duration::from_secs(10);
const UPLOAD_BYTES: usize = 16 << 20;
/// How long followers stay as they are before objects change theirs.
const SETTLE: Duration = Duration::from_secs(5);

/// The followers an epoch writes to, as its leader record names them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    /// How many acknowledge a commit.
    pub need: usize,
    /// Each as `<who>@<url>`.
    pub by: Vec<String>,
}

impl Followed {
    /// How many must have stopped listening so that none of `need` others
    /// is left to acknowledge, nor had a commit nobody tells of.
    fn quorum(&self) -> usize {
        (self.by.len() + 1).saturating_sub(self.need)
    }
}

/// Frames of an object's session, from one place between two to another, as
/// the file the bucket would have of them.
#[derive(Clone, Debug)]
pub struct Part {
    pub from: Sequence,
    pub to: Sequence,
    pub bytes: Bytes,
}

/// What an epoch starts from, for a follower to have all of the object: its
/// snapshot as of `frame`, `None` if there is nothing of it yet. Something
/// was deleted before `gone`, which an earlier start has.
#[derive(Clone, Debug)]
pub struct Begin {
    pub frame: Sequence,
    pub gone: Sequence,
    pub bytes: Option<Bytes>,
}

/// What a follower had of an object when that went idle here.
#[derive(Clone, Debug)]
pub struct Had {
    who: String,
    to: Sequence,
    /// What it began from.
    from: Sequence,
}

/// When an object is to be woken, `None` once that was cleared, and its
/// name: what `alarms.rs` indexes in the bucket here. With two regions the
/// followers index it in the other one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alarm {
    pub at_ms: Option<u64>,
    pub name: Vec<u8>,
}

/// What comes with a part: the session of the object it is of, how far the
/// bucket is, and the object's alarm, if this node ever heard of one.
#[derive(Clone, Debug)]
pub struct Place {
    pub object: String,
    pub session: Epoch,
    pub stored: Sequence,
    pub alarm: Option<Alarm>,
}

/// Where the cluster is at home, of two regions, and since which term.
#[derive(Clone, Debug)]
pub struct Home {
    pub term: u64,
    pub region: String,
}

/// What a follower says to a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Got,
    /// It has it, and what it wrote to the other bucket is long: begin again.
    Long,
    /// A later leader had it stop listening.
    Sealed,
    /// It lacks something before the part: send all that the bucket lacks.
    Gap,
    /// It is not the follower meant: that one's disk is gone.
    Other,
}

#[async_trait::async_trait(?Send)]
pub trait Follower {
    /// Who this is.
    async fn who(&self) -> Result<String>;
    /// Keep `part` of the session, which starts from `begin` if that is
    /// said.
    async fn take(
        &self,
        who: &str,
        place: &Place,
        begin: Option<Begin>,
        part: Part,
    ) -> Result<Answer>;
    /// Stop listening to epochs before `before`; what it has of `session`.
    async fn seal(
        &self,
        who: &str,
        object: &str,
        before: Epoch,
        session: Epoch,
    ) -> Result<Vec<Part>>;
}

/// One of the followers this node writes to, as all its threads know it.
struct Peer {
    url: String,
    up: AtomicBool,
    known: Mutex<Known>,
}

struct Known {
    /// Who answered there last.
    who: Option<String>,
    /// When `Peer::up` or `who` last changed.
    since: Instant,
}

impl Peer {
    /// Never held across an `.await`.
    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn up(&self) -> bool {
        self.up.load(Ordering::Acquire)
    }

    /// Whether it changed.
    fn set_up(&self, up: bool) -> bool {
        let changed = self.up.swap(up, Ordering::AcqRel) != up;
        if changed {
            self.known().since = Instant::now();
        }
        changed
    }
}

type Dial = Box<dyn Fn(&str) -> Rc<dyn Follower>>;

/// What the threads of this process share of its followers; none unless
/// configured.
pub struct SharedFollowers {
    peers: Vec<Peer>,
    need: usize,
    /// The secret they share, without which none is reached.
    key: Option<Vec<u8>>,
    /// Those whose disks will never be back.
    pub gone: Vec<String>,
    /// What an acknowledgement waits to be uploaded at most.
    pub upload_after: Duration,
    pub settle: Duration,
    /// With two regions, where the cluster is.
    pub home: Option<Home>,
    /// Something could not be had, and is to be tried again.
    failed: AtomicBool,
    /// Counts how often some follower was back, or something was to be tried
    /// again: each thread looks for itself how far it has seen.
    back: watch::Sender<u64>,
    /// The alarms objects set or came with here, by object.
    alarms: Mutex<HashMap<String, Alarm>>,
}

/// The followers, as one thread reaches them.
pub struct Followers {
    shared: Arc<SharedFollowers>,
    /// To each of `SharedFollowers::peers`.
    lines: Vec<Rc<dyn Follower>>,
    /// Reaches a follower some other node's configuration named.
    dial: Dial,
    /// Wakes `Leaders::follow` on this thread.
    pub wake: tokio::sync::Notify,
    /// How far this thread has seen `SharedFollowers::back`.
    seen: RefCell<watch::Receiver<u64>>,
}

impl Deref for Followers {
    type Target = SharedFollowers;

    fn deref(&self) -> &SharedFollowers {
        &self.shared
    }
}

impl SharedFollowers {
    pub fn new(urls: &[String], need: usize) -> Self {
        let peer = |named: &String| {
            let (who, url) = match named.split_once('@') {
                Some((who, url)) => (Some(who.to_owned()), url),
                None => (None, named.as_str()),
            };
            let since = Instant::now();
            Peer {
                url: url.to_owned(),
                up: AtomicBool::new(false),
                known: Mutex::new(Known { who, since }),
            }
        };
        Self {
            peers: urls.iter().map(peer).collect(),
            need,
            key: None,
            gone: Vec::new(),
            upload_after: UPLOAD_AFTER,
            settle: SETTLE,
            home: None,
            failed: AtomicBool::new(false),
            back: watch::Sender::new(0),
            alarms: Mutex::default(),
        }
    }

    /// As `env`, the process's environment, sets them.
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Result<Self> {
        let var = |name: &str| env(name).filter(|v| !v.trim().is_empty());
        // Not its own followers, but an object's earlier epochs may have
        // some, which only the key reaches.
        let Some(key) = var("WORKERD_CLUSTER_FOLLOWERS_KEY") else {
            return match var("WORKERD_CLUSTER_FOLLOWERS") {
                None => Ok(Self::new(&[], 0)),
                Some(_) => Err(Error::Config("set WORKERD_CLUSTER_FOLLOWERS_KEY".into())),
            };
        };
        let key = key.trim().as_bytes().to_vec();
        if key.len() < 32 {
            return Err(Error::Config(
                "WORKERD_CLUSTER_FOLLOWERS_KEY must be at least 32 bytes".into(),
            ));
        }
        let list = |name: &str| -> Vec<String> {
            let list = var(name).unwrap_or_default();
            let words = list.split([' ', ',']).filter(|word| !word.is_empty());
            words.map(|w| w.trim_end_matches('/').to_owned()).collect()
        };
        let urls = list("WORKERD_CLUSTER_FOLLOWERS");
        let need = match var("WORKERD_CLUSTER_FOLLOWERS_NEED") {
            None => urls.len() / 2 + 1,
            Some(need) => (need.trim().parse().ok())
                .filter(|n| (1..=urls.len()).contains(n))
                .ok_or_else(|| {
                    Error::Config(format!(
                        "WORKERD_CLUSTER_FOLLOWERS_NEED={need}: from 1 to the {} there are",
                        urls.len()
                    ))
                })?,
        };
        let home = match (var("WORKERD_CLUSTER_HOME"), var("WORKERD_CLUSTER_TERM")) {
            (None, None) => None,
            (Some(region), Some(term)) => {
                let term = (term.trim().parse().ok()).filter(|t| (1..1 << 12).contains(t));
                let term = term.filter(|_| urls.iter().all(|f| f.contains('@')));
                let region = region.trim().to_owned();
                Some(Home {
                    term: term.ok_or_else(|| {
                        Error::Config(
                            "WORKERD_CLUSTER_TERM: from 1 to 4095, and each of \
                             WORKERD_CLUSTER_FOLLOWERS as <who>@<url>"
                                .into(),
                        )
                    })?,
                    region,
                })
            }
            _ => {
                return Err(Error::Config(
                    "set both WORKERD_CLUSTER_HOME and WORKERD_CLUSTER_TERM".into(),
                ));
            }
        };
        Ok(Self {
            home,
            key: Some(key),
            gone: list("WORKERD_CLUSTER_FOLLOWERS_GONE"),
            ..Self::new(&urls, need)
        })
    }

    pub fn any(&self) -> bool {
        !self.peers.is_empty()
    }

    /// The first epoch of this term, and of the next: no leader of another
    /// has one like those between.
    pub fn epochs(&self) -> (Epoch, Epoch) {
        match &self.home {
            Some(home) => (home.term << 20, (home.term + 1) << 20),
            None => (0, Epoch::MAX),
        }
    }

    /// The followers an epoch that opens now writes to: those that answer.
    /// None if too few do: it goes by the bucket. With two regions, all.
    pub fn now(&self) -> Option<Followed> {
        let named = |p: &Peer| Some(format!("{}@{}", p.known().who.as_deref()?, p.url));
        let all = self.home.is_some();
        let up = self.peers.iter().filter(|p| all || p.up());
        let by: Vec<_> = up.filter_map(named).collect();
        (self.any() && by.len() >= self.need).then_some(Followed {
            need: self.need,
            by,
        })
    }

    /// The followers for an epoch that has `followed` now, or is `unsure`
    /// whether it has, if it should go on with others. None while they come
    /// and go: what changes an object's followers costs two requests to the
    /// bucket.
    pub fn instead_of(
        &self,
        followed: Option<&Followed>,
        unsure: bool,
    ) -> Option<Option<Followed>> {
        let now = self.now();
        let settled = || (self.peers.iter()).all(|p| p.known().since.elapsed() >= self.settle);
        ((unsure || now.as_ref() != followed) && settled()).then_some(now)
    }

    /// Whether enough of `followed` began from after `gone`, by what they `had`.
    pub fn begun(&self, followed: &Followed, had: &[Had], gone: Sequence) -> bool {
        let begun = || had.iter().filter(|h| h.from >= gone).count();
        self.home.is_none() || gone == 0 || begun() >= followed.need
    }

    /// Whether one of `followed` is no more, as far as is known here.
    pub fn replaced(&self, followed: &Followed) -> bool {
        followed.by.iter().any(|name| {
            let (who, url) = name.split_once('@').unwrap_or_default();
            let peer = self.peers.iter().find(|p| p.url == url);
            peer.is_none_or(|p| p.known().who.as_ref().is_some_and(|known| known != who))
        })
    }

    fn alarms(&self) -> MutexGuard<'_, HashMap<String, Alarm>> {
        self.alarms.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// An object's alarm, set or cleared: before the commit that has it
    /// earlier, and after the one that has it later.
    pub fn set_alarm(&self, object: String, name: Option<&[u8]>, at_ms: Option<u64>) {
        if self.home.is_some() {
            let name = name.unwrap_or_default().to_vec();
            self.alarms().insert(object, Alarm { at_ms, name });
        }
    }

    /// The object's alarm, if this node ever heard of one.
    pub fn alarm(&self, object: &str) -> Option<Alarm> {
        self.alarms().get(object).cloned()
    }

    /// As when a request to its `i`th did not arrive.
    #[cfg(test)]
    pub fn unheard(&self, i: usize) {
        self.peers[i].set_up(false);
    }
}

impl Followers {
    /// Of `shared`, each reached as `dial` does.
    pub fn over(shared: Arc<SharedFollowers>, dial: Dial) -> Self {
        Self {
            lines: shared.peers.iter().map(|p| dial(&p.url)).collect(),
            dial,
            wake: tokio::sync::Notify::new(),
            seen: RefCell::new(shared.back.subscribe()),
            shared,
        }
    }

    /// Of `shared`, over connections of this thread's own.
    pub fn open(shared: Arc<SharedFollowers>) -> Result<Self> {
        let Some(key) = shared.key.clone() else {
            let nobody = |url: &str| Rc::new(Nobody(url.to_owned())) as Rc<dyn Follower>;
            return Ok(Self::over(shared, Box::new(nobody)));
        };
        let http = Http::new().map_err(|e| Error::Config(e.to_string()))?;
        let home = shared.home.clone();
        let dial = move |url: &str| {
            Rc::new(Relay {
                http: http.clone(),
                url: url.to_owned(),
                key: key.clone(),
                home: home.clone(),
            }) as Rc<dyn Follower>
        };
        Ok(Self::over(shared, Box::new(dial)))
    }

    #[cfg(test)]
    pub fn none() -> Self {
        Self::open(Arc::new(SharedFollowers::new(&[], 0))).unwrap()
    }

    /// For another thread of this process.
    pub fn shared(&self) -> Arc<SharedFollowers> {
        Arc::clone(&self.shared)
    }

    /// Ask them who they are: an epoch that names one that is no more has
    /// one fewer to lose.
    pub async fn meet(&self) {
        let back = &Cell::new(false);
        let asks: FuturesUnordered<_> = (self.peers.iter().zip(&self.lines))
            .map(|(p, line)| async move {
                match line.who().await {
                    Ok(who) => {
                        let before = p.known().who.clone();
                        if self.home.is_some() && before.as_ref().is_some_and(|w| *w != who) {
                            // Only whoever moves clusters says who follows them.
                            if p.set_up(false) {
                                tracing::warn!("cluster: follower {} is another now: {who}", p.url);
                            }
                            return;
                        }
                        if before.as_ref() != Some(&who) {
                            tracing::info!("cluster: follower {} is {who}", p.url);
                            let mut known = p.known();
                            known.who = Some(who);
                            known.since = Instant::now();
                        }
                        if p.set_up(true) {
                            back.set(true);
                        }
                    }
                    Err(e) => {
                        if p.set_up(false) {
                            tracing::warn!("cluster: follower {}: {e}", p.url);
                        }
                    }
                }
            })
            .collect();
        asks.collect::<()>().await;
        if self.failed.swap(false, Ordering::AcqRel) || back.get() {
            self.back.send_modify(|times| *times += 1);
        }
    }

    /// Whether some follower was back, or something is to be tried again,
    /// since the last time this thread asked.
    pub fn came_back(&self) -> bool {
        self.seen.borrow_mut().borrow_and_update().has_changed()
    }

    /// Once `wake` is notified, or `came_back` would say so.
    pub async fn woken(&self) {
        let mut seen = self.seen.borrow().clone();
        let back = std::pin::pin!(seen.changed());
        futures::future::select(std::pin::pin!(self.wake.notified()), back).await;
    }

    /// Asks them again and again. Never returns.
    pub async fn meet_loop(&self) {
        loop {
            tokio::time::sleep(MEET_EVERY).await;
            self.meet().await;
        }
    }

    /// Have the followers of `session`'s leader stop listening to it, and
    /// answer what they hold of it that the bucket may lack. List the
    /// bucket only after this: a follower forgets a part once it is there.
    pub async fn recall(
        &self,
        followed: &Followed,
        object: &str,
        before: Epoch,
        session: Epoch,
    ) -> Result<Vec<Part>> {
        let mut asks: FuturesUnordered<_> = (followed.by.iter())
            .filter_map(|name| name.split_once('@'))
            .filter(|(who, _)| !self.gone.iter().any(|gone| gone == who))
            .map(|(who, url)| {
                let known = self.peers.iter().position(|p| p.url == url);
                let follower = known.map_or_else(|| (self.dial)(url), |i| Rc::clone(&self.lines[i]));
                async move { (url, follower.seal(who, object, before, session).await) }
            })
            .collect();
        let gone = |(who, _): &(&str, &str)| self.gone.iter().any(|gone| gone == who);
        let names = followed.by.iter().filter_map(|name| name.split_once('@'));
        let (mut parts, mut answered) = (Vec::new(), names.filter(gone).count());
        while answered < followed.quorum() {
            match asks.next().await {
                Some((_, Ok(held))) => {
                    answered += 1;
                    parts.extend(held);
                }
                Some((url, Err(e))) => tracing::warn!("cluster: {object}: follower {url}: {e}"),
                None => {
                    return Err(Error::Replica(format!(
                        "{object}: {answered} followers of epoch {session} answer, and {} must",
                        followed.quorum()
                    )));
                }
            }
        }
        Ok(parts)
    }
}

/// What one follower has of an object led here.
#[derive(Default)]
struct Reach {
    /// Which of `SharedFollowers::peers`, and who was there as the epoch opened.
    peer: usize,
    who: String,
    /// It has everything up to here; `None` until it says so.
    has: Cell<Option<Sequence>>,
    /// What it began from last.
    from: Cell<Sequence>,
    /// How far it was told the bucket is, `None` before it heard of the
    /// epoch.
    told: Cell<Option<Sequence>>,
    /// A request to it is in flight. Each follower gets an object's commits
    /// one request after another, each with all it lacks.
    busy: Cell<bool>,
    /// A new start is on its way to it, beside the commits.
    begins: Cell<bool>,
    /// The follower meant is no more.
    lost: Cell<bool>,
    /// It asked to begin again.
    long: Cell<bool>,
    /// What it should begin from could not be had: not before the next
    /// `Followers::meet`.
    stuck: Cell<bool>,
}

/// An object led here, as its followers know it.
pub struct Following {
    object: String,
    session: Epoch,
    need: usize,
    reach: Vec<Reach>,
    /// Too few listen: another leader had them stop.
    refused: Cell<bool>,
    /// They keep it for another region's bucket too.
    regions: bool,
}

/// What to send a follower.
pub struct Errand {
    i: usize,
    pub from: Option<Sequence>,
    /// It has nothing the part would continue: begin.
    pub begin: bool,
    /// It has, and asked for a new start: that goes beside the commits.
    pub beside: bool,
    /// The object's alarm, as late as the part's end sets it at most.
    pub alarm: Option<Alarm>,
}

impl Reach {
    /// What says that a request like this one is in flight.
    fn lane(&self, errand: &Errand) -> &Cell<bool> {
        if errand.beside {
            &self.begins
        } else {
            &self.busy
        }
    }
}

impl Following {
    /// The epoch `session` of `object`, opened with `followed`. One that
    /// `recovered` another says so to them: they forget what they had.
    pub fn new(
        followers: &Followers,
        followed: &Followed,
        object: String,
        session: Epoch,
        recovered: bool,
    ) -> Self {
        let reach = |name: &String| {
            let (who, url) = name.split_once('@')?;
            let peer = followers.peers.iter().position(|p| p.url == url)?;
            Some(Reach {
                peer,
                who: who.to_owned(),
                told: Cell::new((!recovered).then_some(0)),
                ..Reach::default()
            })
        };
        Self {
            object,
            session,
            need: followed.need,
            reach: followed.by.iter().filter_map(reach).collect(),
            refused: Cell::new(false),
            regions: followers.home.is_some(),
        }
    }

    /// What each follower has, to go on from after the object was idle here.
    pub fn had(&self) -> Vec<Had> {
        let had = |r: &Reach| {
            let to = r.has.get().filter(|_| !r.long.get())?;
            let (who, from) = (r.who.clone(), r.from.get());
            Some(Had { who, to, from })
        };
        self.reach.iter().filter_map(had).collect()
    }

    /// Go on from what `had` said.
    pub fn again(&self, had: &[Had]) {
        for Had { who, to, from } in had {
            for r in self.reach.iter().filter(|r| r.who == *who) {
                r.has.set(Some(*to));
                r.from.set(*from);
            }
        }
    }

    /// Whether enough of them began from after `gone`: they see to it that
    /// what was deleted before that leaves the other region's bucket.
    pub fn begun(&self, gone: Sequence) -> bool {
        let begun = |r: &&Reach| r.has.get().is_some() && r.from.get() >= gone;
        !self.regions || gone == 0 || self.reach.iter().filter(begun).count() >= self.need
    }

    /// Whether a request to one of them is in flight.
    pub fn busy(&self) -> bool {
        self.reach.iter().any(|r| r.busy.get() || r.begins.get())
    }

    /// Too few are left to acknowledge anything: somebody else leads it.
    pub fn superseded(&self) -> bool {
        let left = self.reach.iter().filter(|r| !r.lost.get()).count();
        self.refused.get() || left < self.need
    }

    /// Up to where those that answer have it all, however far others are.
    pub fn everyone(&self, followers: &Followers) -> Sequence {
        let up = |r: &&Reach| !r.lost.get() && followers.peers[r.peer].up();
        let has = self.reach.iter().filter(up).filter_map(|r| r.has.get());
        has.min().unwrap_or(Sequence::MAX)
    }

    /// Try again what could not be had.
    pub fn unstick(&self) {
        self.reach.iter().for_each(|r| r.stuck.set(false));
    }

    /// Whether enough of them can acknowledge now.
    pub fn usable(&self, followers: &Followers) -> bool {
        let up = |r: &&Reach| !r.lost.get() && followers.peers[r.peer].up();
        !self.refused.get() && self.reach.iter().filter(up).count() >= self.need
    }

    pub fn object(&self) -> &str {
        &self.object
    }

    /// Believe its followers no more: from here on it goes by the bucket.
    pub fn refuse(&self) {
        self.refused.set(true);
    }

    /// Up to where `need` of them have the session.
    pub fn acked(&self) -> Option<Sequence> {
        let mut has: Vec<_> = self.reach.iter().map(|r| r.has.get()).collect();
        has.sort_unstable_by(|a, b| b.cmp(a));
        has.get(self.need.checked_sub(1)?).copied().flatten()
    }

    /// What each follower that waits for nothing lacks, the session being
    /// at `last`, the bucket at `stored`, and what is before `floor` no
    /// longer at hand. Something was deleted before `gone`: one that began
    /// before that begins again. Marks them busy.
    pub fn errands(
        &self,
        followers: &Followers,
        last: Sequence,
        stored: Sequence,
        floor: Sequence,
        gone: Sequence,
    ) -> Vec<Errand> {
        let mut errands = Vec::new();
        for (i, r) in self.reach.iter().enumerate() {
            if r.lost.get() || self.refused.get() || !followers.peers[r.peer].up() {
                continue;
            }
            let (has, told) = (r.has.get(), r.told.get());
            let anew = has.is_some() && r.from.get() < gone;
            let begin = self.regions && (anew || has.is_none_or(|has| has < floor));
            let asked = self.regions && r.long.get() && !begin && !r.stuck.get();
            // One after the other: once a bucket has it, the others need none.
            if asked && !self.reach.iter().any(|r| r.begins.get()) {
                r.begins.set(true);
                errands.push(Errand {
                    i,
                    from: None,
                    begin: true,
                    beside: true,
                    alarm: None,
                });
            }
            if r.busy.get() {
                continue;
            }
            let untold = told.is_none_or(|told| told < stored);
            let (from, news) = if self.regions {
                let news = anew || has.map_or(last > 0 || told.is_none(), |has| last > has);
                (has.unwrap_or(0), news)
            } else {
                let from = has.map_or(stored, |has| has.max(stored));
                (from, last > from)
            };
            let begin = news && begin;
            // One that has not begun is told once it has.
            let untold = untold && (!self.regions || has.is_some());
            if (news || untold) && !(begin && r.stuck.get()) {
                r.busy.set(true);
                errands.push(Errand {
                    i,
                    from: news.then_some(from),
                    begin,
                    beside: false,
                    alarm: followers.alarm(&self.object),
                });
            }
        }
        errands
    }

    /// What `errand`'s follower should begin from could not be had.
    pub fn put_off(&self, followers: &Followers, errand: &Errand) {
        let r = &self.reach[errand.i];
        r.lane(errand).set(false);
        r.stuck.set(true);
        followers.failed.store(true, Ordering::Release);
    }

    /// Runs an errand: `part`, up to `to`, the bucket being at `stored`,
    /// after `begin`.
    pub async fn run(
        &self,
        followers: &Followers,
        errand: Errand,
        stored: Sequence,
        begin: Option<Begin>,
        part: Part,
    ) {
        let began = begin.as_ref().map(|b| b.frame);
        let r = &self.reach[errand.i];
        let peer = &followers.peers[r.peer];
        let (from, to) = (part.from, part.to);
        // Else what it says of its log is from before its new start. (Whoever
        // was given one gets no other before the next commit, whatever it says.)
        let news = errand.beside || !r.begins.get();
        let place = Place {
            object: self.object.clone(),
            session: self.session,
            stored,
            alarm: errand.alarm.clone(),
        };
        let answer = followers.lines[r.peer]
            .take(&r.who, &place, begin, part)
            .await;
        r.lane(&errand).set(false);
        match answer {
            Ok(answer @ (Answer::Got | Answer::Long)) => {
                r.told.set(r.told.get().max(Some(stored)));
                r.has.set(r.has.get().max(Some(to)));
                r.from.set(r.from.get().max(began.unwrap_or(0)));
                if news {
                    r.long.set(!errand.beside && answer == Answer::Long);
                }
            }
            Ok(Answer::Sealed) => {
                tracing::info!("cluster: {}: {} listens no more", self.object, peer.url);
                if self.regions {
                    // The others may not have been asked to stop.
                    r.lost.set(true);
                } else {
                    self.refuse();
                }
            }
            Ok(Answer::Gap) if self.regions && began.is_none() => r.has.set(None),
            Ok(Answer::Gap) if !self.regions && from > stored => r.has.set(None),
            Ok(Answer::Gap) => r.lost.set(true),
            Ok(Answer::Other) => {
                tracing::warn!("cluster: follower {} lost what it had", peer.url);
                r.lost.set(true);
                // Whoever is there now introduces itself.
                peer.set_up(false);
            }
            // All of an object can take longer than it may, and says nothing
            // of whether somebody is there: that is asked again and again.
            Err(e) if began.is_some() => {
                tracing::warn!("cluster: {}: no start for {}: {e}", self.object, peer.url);
                self.put_off(followers, &errand);
            }
            Err(e) => {
                if peer.set_up(false) {
                    tracing::warn!("cluster: follower {}: {e}", peer.url);
                }
            }
        }
    }
}

/// Whether the bucket should catch up: `waiting` is how long something has
/// waited, `bytes` how much is captured.
pub fn upload_due(followers: &Followers, waiting: Duration, bytes: usize) -> bool {
    waiting >= followers.upload_after || bytes >= UPLOAD_BYTES
}

/// A follower over HTTP.
struct Relay {
    http: Http,
    url: String,
    key: Vec<u8>,
    home: Option<Home>,
}

/// What a large object is sent at, at least, in bytes a second. (Over a long
/// line a receiver may let a hundred kilobytes be under way, and no more.)
const PACE: f64 = (1 << 20) as f64;

impl Relay {
    async fn ask(&self, method: &str, target: &str, body: Bytes) -> Result<HttpResponse> {
        let target = &match &self.home {
            Some(Home { term, region }) => {
                let more = if target.contains('?') { '&' } else { '?' };
                format!("{target}{more}term={term}&home={region}")
            }
            None => target.to_owned(),
        };
        let (answers, pieces) = TIMEOUT;
        let sent = Duration::from_secs_f64(body.len() as f64 / PACE);
        let timeout = (answers + sent, pieces);
        let digest = hex(&sha256(&body));
        let signed = format!("relay v1\n{method}\n{target}\n{digest}");
        let mac = hex(&hmac_sha256(&self.key, signed.as_bytes())?);
        let headers = vec!["authorization".to_owned(), format!("Relay {mac}")];
        let url = format!("{}{target}", self.url);
        let sent = self
            .http
            .open(method.to_owned(), url, headers, Payload::Bytes(body), timeout);
        sent.await.map_err(|e| Error::Http(e.to_string()))
    }

    /// The body of a 2xx answer.
    async fn read(&self, target: &str, response: HttpResponse) -> Result<Vec<u8>> {
        let Some(mut stream) = response.stream else {
            return Err(unexpected(target, &response));
        };
        let mut body = Vec::new();
        while let Some(chunk) = stream.next().await {
            body.extend_from_slice(&chunk.map_err(Error::Http)?);
        }
        Ok(body)
    }
}

fn unexpected(target: &str, response: &HttpResponse) -> Error {
    let said = String::from_utf8_lossy(&response.body);
    Error::Http(format!("{target}: {} {said}", response.status))
}

#[async_trait::async_trait(?Send)]
impl Follower for Relay {
    async fn who(&self) -> Result<String> {
        let response = self.ask("GET", "/v1/who", Bytes::new()).await?;
        let who = self.read("/v1/who", response).await?;
        String::from_utf8(who)
            .ok()
            .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphanumeric()))
            .ok_or_else(|| Error::Http("/v1/who: not a name".into()))
    }

    async fn take(
        &self,
        who: &str,
        place: &Place,
        begin: Option<Begin>,
        part: Part,
    ) -> Result<Answer> {
        let Place {
            object,
            session,
            stored,
            alarm,
        } = place;
        let Part {
            from,
            to,
            mut bytes,
        } = part;
        let mut target = format!(
            "/v1/{object}?id={who}&session={session}&from={from}&to={to}&stored={stored}"
        );
        if let Some(Alarm { at_ms, name }) = alarm {
            target += &format!("&alarm={}&name={}", at_ms.unwrap_or(0), hex(name));
        }
        if let Some(Begin {
            frame,
            gone,
            bytes: base,
        }) = begin
        {
            let base = base.unwrap_or_default();
            target += &format!("&begin={frame}&gone={gone}&size={}", base.len());
            bytes = [base, bytes].concat().into();
        }
        let mut response = self.ask("PUT", &target, bytes).await?;
        if let Some(mut rest) = response.stream.take() {
            // To its end, which returns the connection to the pool.
            while rest.next().await.is_some() {}
        }
        match response.status {
            200 | 204 => Ok(Answer::Got),
            202 => Ok(Answer::Long),
            409 => Ok(Answer::Sealed),
            412 => Ok(Answer::Gap),
            421 => Ok(Answer::Other),
            _ => Err(unexpected(&target, &response)),
        }
    }

    async fn seal(
        &self,
        who: &str,
        object: &str,
        before: Epoch,
        session: Epoch,
    ) -> Result<Vec<Part>> {
        let target = format!("/v1/{object}?id={who}&before={before}&session={session}");
        let response = self.ask("POST", &target, Bytes::new()).await?;
        let mut rest = Bytes::from(self.read(&target, response).await?);
        let mut parts = Vec::new();
        while !rest.is_empty() {
            let cut = || Error::Http(format!("{target}: cut short"));
            let number = |i: usize| {
                let b = rest.get(4 * i..4 * i + 4)?;
                Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
            };
            let head = (number(0), number(1), number(2));
            let (Some(from), Some(to), Some(len)) = head else {
                return Err(cut());
            };
            let end = 12 + len as usize;
            if rest.len() < end {
                return Err(cut());
            }
            let bytes = rest.slice(12..end);
            rest = rest.slice(end..);
            parts.push(Part { from, to, bytes });
        }
        Ok(parts)
    }
}

/// A follower this node has no key to.
struct Nobody(String);

impl Nobody {
    fn error<T>(&self) -> Result<T> {
        let why = "a follower, and WORKERD_CLUSTER_FOLLOWERS_KEY is not set";
        Err(Error::Config(format!("{}: {why}", self.0)))
    }
}

#[async_trait::async_trait(?Send)]
impl Follower for Nobody {
    async fn who(&self) -> Result<String> {
        self.error()
    }
    async fn take(
        &self,
        _: &str,
        _: &Place,
        _: Option<Begin>,
        _: Part,
    ) -> Result<Answer> {
        self.error()
    }
    async fn seal(&self, _: &str, _: &str, _: Epoch, _: Epoch) -> Result<Vec<Part>> {
        self.error()
    }
}
