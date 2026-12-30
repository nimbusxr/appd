//! How long a node waits for an answer, and what it says meanwhile.
//!
//! A line that is slow and one that is dead look the same until something comes. So there are two limits: one for all of an
//! answer, and one for how long nothing of it may come. Whatever a node does to catch up it does one after the other, so a
//! question that only the first limit ends (one answer that was lost is enough) keeps it from telling the origin anything for
//! a minute, while the line works and nobody sees why. (A run of all scenarios on a very busy machine had that; what lost the
//! answer there is not known.)
//!
//! And whoever passes a question on waits shorter for the answer than whoever asked them: or it is they who are taken for
//! gone, and not whoever they asked. So a node says how long the answer may take (`told`), whatever it asks, and whoever is
//! asked goes by what is left of that, however many they ask in turn.
use crate::node::Node;
use crate::os::{self, Instant};
use appd_core::told::TOLD;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::Duration;

/// How long this node waits for the origin when nobody is waiting here.
pub(crate) const WAITS: Duration = Duration::from_secs(15);
/// How long for everything there is to arrive over a slow line: the code of every component embedded here, say.
const ARRIVES: Duration = Duration::from_secs(60);
/// And how long nothing of it may come, before it is asked for again: as long as any other answer has. (Under load the longest
/// was 1.2 seconds.) In a test of this a second is enough.
const SILENT: Duration = if cfg!(test) { Duration::from_secs(1) } else { WAITS };
/// A question of more than this may take that long itself to get there, and neither workerd nor a browser says how much of it
/// has: for the answer to one it waits as long as for all of it. (64 kB in 15 seconds is a line of 35 kbit/s.)
const LONG: usize = 64 << 10;
/// An answer that takes longer than this is late, and the node says so: it is no failure yet, but nothing else goes on.
const LATE: Duration = if cfg!(test) { Duration::from_millis(300) } else { Duration::from_secs(5) };

/// How long an answer is waited for.
#[derive(Clone, Copy)]
pub(crate) struct Within {
    pub(crate) whole: Duration,
    /// How long nothing of it may come.
    pub(crate) silent: Duration,
    /// Since when, where whoever asked this node waits for it.
    since: Option<Instant>,
    /// How long it may take whoever is asked, where they pass it on.
    theirs: Option<[Duration; 2]>,
    /// Nobody waits here: it is this node that asks (told.rs).
    pub(crate) by_itself: bool,
    /// How long it may take until there is a connection, where that is longer than usual. (Inside a JavaScript program nobody says when
    /// there is one: it is in all the rest.)
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) connects: Option<Duration>,
    /// A server that is told to leave lets this come to its end (`for_what_is_done`).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) stays: bool,
}
impl From<Duration> for Within {
    fn from(whole: Duration) -> Within {
        Within { whole, silent: whole, since: None, theirs: None, by_itself: false, connects: None, stays: false }
    }
}
impl Within {
    /// For somebody who does something when they are asked, and nobody could say afterwards whether they did.
    pub(crate) fn for_what_is_done(whole: Duration) -> Within {
        Within { stays: true, ..whole.into() }
    }
    /// For an answer that may be long, to a question of so many bytes. `anew`: whoever asks has nothing to run yet. It can do
    /// nothing else meanwhile, and an origin that needs longer for the first answer would be asked for it for ever.
    pub(crate) fn for_much(question: usize, anew: bool) -> Within {
        Within { silent: if anew || question > LONG { ARRIVES } else { SILENT }, ..ARRIVES.into() }
    }
    /// The same, asked of somebody who passes it on, and is waited for so much longer than they wait themselves. They hand on
    /// what they have when it is all there, so that nothing comes of it before says nothing. Where somebody waits for this node
    /// already it takes no longer in all than they said, and whoever is asked has so much less.
    pub(crate) fn through(self, more: Duration) -> Within {
        let whole = if self.since.is_some() { self.left().whole } else { self.whole + more };
        let theirs = whole.saturating_sub(more);
        Within { whole, silent: whole, theirs: Some([theirs, self.silent.min(theirs)]), ..self }
    }
    /// Nobody waits for it but the node itself, for so long at least. `slowly`: and for the connection as well, which takes no
    /// longer than a moment otherwise, or a line that is dead would keep it from everything else.
    pub(crate) fn by_itself(self, least: Duration, slowly: bool) -> Within {
        let silent = self.silent.max(least);
        Within { whole: self.whole.max(least), silent, by_itself: true, connects: slowly.then_some(silent), ..self }
    }
    /// What is left of it now.
    pub(crate) fn left(self) -> Within {
        let whole = self.since.map_or(self.whole, |since| self.whole.saturating_sub(since.elapsed()));
        Within { whole, silent: self.silent.min(whole), ..self }
    }
    /// What whoever is asked is told of it.
    pub(crate) fn told(self) -> Value {
        json!(self.theirs.unwrap_or([self.whole, self.silent]).map(|time| time.as_millis() as u64))
    }
    /// The same, as it was said just now. (One that runs an earlier version does not say it: it waits a minute for some, as was
    /// done then.)
    pub(crate) fn said(told: &Value) -> Within {
        let time = |n: usize| told[n].as_u64().map_or(ARRIVES, Duration::from_millis).min(ARRIVES);
        Within { silent: time(1), since: Some(Instant::now()), ..time(0).into() }
    }
}

/// What was asked and is not answered yet: of whom, what, and since when.
pub(crate) struct Awaited {
    whom: String,
    what: String,
    since: Instant,
}
/// It is waited for as long as there is one of these.
pub(crate) struct Awaits<'a>(&'a Node, u64);
impl Drop for Awaits<'_> {
    fn drop(&mut self) {
        let Some(it) = self.0.awaited.lock().unwrap().remove(&self.1) else { return };
        let took = it.since.elapsed();
        // Said once, until an answer comes in time again.
        if !self.0.late.swap(took > LATE, Ordering::SeqCst) && took > LATE {
            os::say(&format!("[{}] waited {} s for an answer of {}: {}", self.0.name, took.as_secs(), it.whom, it.what));
        }
    }
}

/// What a node asks for by itself, in words. What somebody here asks for has limits of its own, and they are told.
fn about(path: &str, headers: &[(String, String)]) -> Option<String> {
    const DONE: &str = "what was done here";
    if headers.iter().any(|(name, _)| name == "x-appd-replay") {
        return Some(DONE.into());
    }
    let what = path.split_once("/_edge/")?.1.split(['/', '?']).next()?;
    let known = match what {
        "bundle" => "which components run here",
        "enrolment" => "whether this node is enrolled",
        "grant" => "who somebody is",
        "lease" => "numbers to hand out",
        "replica" => "the copies kept here",
        "became" => "what became of what was done here",
        "relay" => "what is carried for other nodes",
        "times" => "how long answers took here",
        TOLD => DONE,
        other => other,
    };
    Some(known.into())
}

impl Node {
    /// This is asked now, and answered once what is given back is gone.
    pub(crate) fn awaits(&self, whom: &str, path: &str, headers: &[(String, String)]) -> Option<Awaits<'_>> {
        let what = about(path, headers)?;
        let n = self.questions.fetch_add(1, Ordering::SeqCst);
        self.awaited.lock().unwrap().insert(n, Awaited { whom: whom.into(), what, since: Instant::now() });
        Some(Awaits(self, n))
    }
    /// What it has waited for too long, if anything: the one it has waited for longest.
    pub(crate) fn waits_for(&self) -> Option<String> {
        let awaited = self.awaited.lock().unwrap();
        let (longest, it) = awaited.values().map(|it| (it.since.elapsed(), it)).max_by_key(|(since, _)| *since)?;
        (longest > LATE).then(|| format!("{} has not answered for {} s: {}", it.whom, longest.as_secs(), it.what))
    }
}
