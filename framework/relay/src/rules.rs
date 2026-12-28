//! What a follower answers, without a disk, a wire or a clock in it: the same file runs in the
//! simulation of workerd's that fails everything at random (framework/relay/workerd/).
//!
//! An object's changes come in sessions, one for each leader it has had, and in a session each
//! part continues the one before: `from` and `to` are places between two frames of workerd's log
//! (`frames.capnp`). A part is, byte for byte, the file workerd would put in the bucket.
//!
//!   take   keep a part. It also says how far the bucket is (`stored`): what is before that is
//!          forgotten.
//!   seal   another leader takes the object over: nothing more is taken from those before it, and
//!          it hears what they left here.
//!
//! Nobody votes. A leader has its answer when enough followers took a part, and whoever takes over
//! asks so many that one of them was among those.
//!
//! With one region that is all: whoever leads a session opened it, so the bucket has every one
//! before it. With two, each has a bucket. The leader writes to the one where the cell is at home;
//! the followers see to it that the other has the same, and keep a part until both do. So what a
//! follower keeps has to be enough for a bucket that has nothing yet:
//!
//!   begin  what a session starts from, the whole object as of then. With it, and the parts after
//!          it, the sessions before are not needed any more. A leader that deleted something of the
//!          object says up to where (`gone`): what was deleted is in what the session started from
//!          so far, or in the parts since, and is out of the other region's bucket once that starts
//!          from something later and has been rid of what came before it.
//!   claim  the cell moves to the other region. Nothing more is taken from where it was. What is
//!          here goes to the other region's bucket, and then the cell can start there.
use std::collections::{BTreeMap, HashMap, VecDeque};

/// The epochs of a term begin here, above all those of the terms before: a leader of an earlier
/// one that still writes to a bucket writes where nobody looks any more. A session's number has
/// 32 bits: that is 4,095 terms, with a million epochs of an object in each.
pub const fn first_epoch(term: u64) -> u64 {
    term << 20
}

/// How many files a follower puts after a session's start before it asks for a new start: whoever
/// starts the object there has to read them all. (Fewer in tests, where it is to happen often.)
const LONG: usize = if cfg!(test) { 2 } else { 50 };

/// How often a bucket is asked again to delete what nobody reads any more: a minute after it failed, then
/// after twice as long each time. One that lets nobody delete anything is not asked for ever.
const SWEEPS: u32 = 5;

/// A run of an object's changes. `B` is where its bytes are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part<B> {
    pub from: u32,
    pub to: u32,
    /// When it came, in seconds.
    pub at: u64,
    pub body: B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It is here, or the buckets have it.
    Got,
    /// It is here, and the other region's bucket has a long log by now: begin again.
    Long,
    /// Somebody else has taken the object over, or the cell is at home elsewhere.
    Sealed,
    /// Something between what is here and this is missing: send everything the bucket lacks, or,
    /// with two regions, begin again.
    Gap,
}

#[derive(Clone, Debug)]
struct Session<B> {
    /// What it starts from, while a bucket lacks it.
    base: Option<Part<B>>,
    /// Each begins where an earlier one ends, or before that.
    parts: VecDeque<Part<B>>,
    /// Everything up to here is in `base` and `parts`, or in the buckets.
    end: u32,
    /// How far each region's bucket is. None: it lacks what the session starts from.
    there: Vec<Option<u32>>,
    /// The newest start that somebody put in the other region's bucket, and how many files after it.
    start: u32,
    files: usize,
    /// The frame it starts from, as this follower was told last.
    began: u32,
    /// The regions whose bucket could not be rid of what came before that.
    sweeps: Vec<Option<Sweep>>,
}

/// What came before `began` is to be deleted from a bucket, `at` some time, after so many times in vain.
#[derive(Clone, Copy, Debug)]
struct Sweep {
    at: u64,
    tried: u32,
}

impl<B> Session<B> {
    fn new(base: Option<Part<B>>, end: u32, there: Vec<Option<u32>>) -> Self {
        let sweeps = vec![None; there.len()];
        Self { base, parts: VecDeque::new(), end, there, start: 0, files: 0, began: 0, sweeps }
    }

    /// Up to where every bucket has it.
    fn safe(&self) -> Option<u32> {
        self.there.iter().copied().min().flatten()
    }

    fn told(&mut self, region: usize, to: u32) {
        // A bucket that does not reach what this starts from lacks what is between, which only the
        // start has: to have put less there is to have put nothing.
        if self.base.as_ref().is_some_and(|b| b.to > to) {
            return;
        }
        self.there[region] = self.there[region].max(Some(to));
        let Some(safe) = self.safe() else { return };
        self.end = self.end.max(safe);
        self.parts.retain(|p| p.to > safe);
        self.base.take_if(|b| b.to <= safe);
    }

    fn lacks(&self, region: usize) -> bool {
        match self.there[region] {
            None => self.base.is_some() || !self.parts.is_empty(),
            Some(to) => self.parts.back().is_some_and(|p| p.to > to),
        }
    }
}

/// When an object is to be woken. Its own storage says so too, but nobody reads that before it is
/// asked for: whoever goes on in the other region finds it in an index in the bucket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alarm {
    /// In milliseconds since 1970.
    pub at: u64,
    /// The object's name, if it has one, in hex.
    pub name: String,
}

#[derive(Clone, Debug)]
struct Object<B> {
    /// Sessions before this one are over.
    sealed: u64,
    touched: u64,
    sessions: BTreeMap<u64, Session<B>>,
    alarm: Option<Alarm>,
    /// What this follower put in each region's bucket of that.
    rings: Vec<Option<Alarm>>,
}

/// Where a cell is at home, as far as a follower heard. Each move begins another term.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Home {
    pub term: u64,
    pub region: usize,
    /// When somebody there last spoke, and since when without a pause.
    pub heard: u64,
    pub since: u64,
}

/// A pause, in seconds: whoever is at home speaks several times in each.
const PAUSE: u64 = 4;

#[derive(Clone, Debug)]
pub struct Rules<B> {
    objects: HashMap<String, Object<B>>,
    regions: usize,
    /// The region this follower is in, if it is in one: it keeps that one's bucket.
    pub region: Option<usize>,
    pub home: Home,
}

impl<B> Default for Rules<B> {
    fn default() -> Self {
        Self::new(1)
    }
}

impl<B> Rules<B> {
    pub fn new(regions: usize) -> Self {
        Self { objects: HashMap::new(), regions, region: None, home: Home::default() }
    }
}

/// What a leader sends: which session of which object it leads, and how far the bucket is.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub object: &'a str,
    pub session: u64,
    pub stored: u32,
}

/// What a region's bucket lacks of an object, in the order it has to be put there.
#[derive(Clone, Debug)]
pub struct Job<B> {
    pub object: String,
    pub session: u64,
    pub base: Option<Part<B>>,
    pub parts: Vec<Part<B>>,
    /// Whether the bucket does not name this session yet.
    pub name: bool,
    /// The frame the session starts from, as far as this follower knows.
    pub began: u32,
    /// Whether only what came before that is left to be deleted.
    pub sweep: bool,
    /// The alarm, and the one the bucket has from this follower, if that is another.
    pub alarm: Option<Alarm>,
    pub was: Option<Alarm>,
}

impl<B> Job<B> {
    /// Since when the first of it waits here.
    pub fn since(&self) -> Option<u64> {
        self.base.iter().chain(&self.parts).next().map(|p| p.at)
    }
}

impl<B: Clone> Rules<B> {
    fn object(&mut self, object: &str, now: u64) -> &mut Object<B> {
        let regions = self.regions;
        let o = self.objects.entry(object.to_owned()).or_insert_with(|| Object { sealed: 0, touched: now, sessions: BTreeMap::new(), alarm: None, rings: vec![None; regions] });
        o.touched = now;
        o
    }

    fn over(&self, object: &str, session: u64) -> bool {
        self.objects.get(object).is_some_and(|o| session < o.sealed || o.sessions.keys().next_back().is_some_and(|&newest| session < newest))
    }

    /// How far each region's bucket is with a session that is new here.
    fn there(&self, stored: u32) -> Vec<Option<u32>> {
        (0..self.regions).map(|r| (r == self.home.region).then_some(stored)).collect()
    }

    /// The session starts from `base`, all of the object as of `frame` (None: nothing), which the
    /// bucket at home has. Something of it was deleted before `gone`: no other start will do.
    pub fn begin(&mut self, place: Place<'_>, (frame, gone): (u32, u32), now: u64, base: impl FnOnce() -> Option<B>) -> Answer {
        let there = self.there(place.stored.max(frame));
        self.begin_at(place, (frame, gone), there, now, base)
    }

    /// The same for one that was here before this follower was started again: it had been taken then.
    pub fn begin_again(&mut self, place: Place<'_>, frame: u32, there: Vec<Option<u32>>, at: u64, base: impl FnOnce() -> Option<B>) {
        self.begin_at(place, (frame, frame), there, at, base);
    }

    fn begin_at(&mut self, place: Place<'_>, (frame, gone): (u32, u32), there: Vec<Option<u32>>, now: u64, base: impl FnOnce() -> Option<B>) -> Answer {
        let Place { object, session, .. } = place;
        if self.over(object, session) {
            return Answer::Sealed;
        }
        let part = |body| Part { from: frame, to: frame, at: now, body };
        let o = self.object(object, now);
        // One that was on its way for long is older than what came after it.
        if let Some(s) = o.sessions.get_mut(&session).filter(|s| frame <= s.end) {
            let newer = Some(frame) > s.safe() && s.base.as_ref().is_none_or(|b| frame > b.to);
            let stale = s.began < gone && gone <= frame;
            if newer || stale || s.files >= LONG {
                s.base = base().map(part);
                s.parts.retain(|p| p.to > frame);
                s.sweeps = vec![None; there.len()];
                s.there = there;
                s.files = 0;
                s.began = frame;
            }
            return Answer::Got;
        }
        o.sessions.clear();
        o.sessions.insert(session, Session { began: frame, ..Session::new(base().map(part), frame, there) });
        Answer::Got
    }

    /// Keep the changes from `from` to `to`, whose bytes `body` puts somewhere if they are new.
    /// None to keep (`from == to`): only what the bucket has is news.
    pub fn take(&mut self, place: Place<'_>, (from, to): (u32, u32), now: u64, body: impl FnOnce() -> B) -> Answer {
        let Place { object, session, stored } = place;
        if self.over(object, session) {
            return Answer::Sealed;
        }
        let (regions, home, there) = (self.regions, self.home.region, self.there(stored));
        // Only whoever keeps that bucket needs the new start. The others ask when that one did not.
        let long = if self.region.is_some_and(|r| r != home) { LONG } else { 2 * LONG };
        let o = self.object(object, now);
        if regions == 1 {
            o.sessions.retain(|&s, _| s >= session);
            o.sessions.entry(session).or_insert_with(|| Session::new(None, stored, there));
        }
        let Some(s) = o.sessions.get_mut(&session) else {
            return Answer::Gap;
        };
        s.told(home, stored);
        if from < to && to > s.end {
            if from > s.end {
                return Answer::Gap;
            }
            s.parts.push_back(Part { from, to, at: now, body: body() });
            s.end = to;
        }
        if s.files >= long { Answer::Long } else { Answer::Got }
    }

    /// How far each region's bucket is with a session, for whoever writes that down.
    pub fn stored(&self, object: &str, session: u64) -> Option<&[Option<u32>]> {
        Some(&self.objects.get(object)?.sessions.get(&session)?.there)
    }

    /// A part that was here before this follower was started again, `there` being how far the
    /// buckets were when it came. What came before it and is not here any more, they had.
    pub fn again(&mut self, (object, session): (&str, u64), (from, to): (u32, u32), there: &[Option<u32>], at: u64, body: B) {
        let o = self.object(object, at);
        o.sessions.retain(|&s, _| s >= session);
        let s = o.sessions.entry(session).or_insert_with(|| Session::new(None, from, vec![None; there.len()]));
        for (region, to) in there.iter().enumerate() {
            if let Some(to) = to {
                s.told(region, *to);
            }
        }
        if to > s.end {
            s.parts.push_back(Part { from, to, at, body });
            s.end = to;
        }
    }

    /// Take nothing more from leaders before `epoch`. What is left here of `session`.
    pub fn seal(&mut self, object: &str, epoch: u64, session: u64, now: u64) -> Vec<Part<B>> {
        let o = self.object(object, now);
        o.sealed = o.sealed.max(epoch);
        o.sessions.get(&session).map(|s| s.parts.iter().cloned().collect()).unwrap_or_default()
    }

    /// What has been here since before `before` without anybody saying that `region`'s bucket has it.
    pub fn due(&self, region: usize, before: u64) -> Vec<Job<B>> {
        let mut due = Vec::new();
        for (name, o) in &self.objects {
            for (&session, s) in &o.sessions {
                let (lacks, sweep) = (s.lacks(region), s.sweeps[region].is_some_and(|sweep| sweep.at <= before));
                if !lacks && !sweep {
                    continue;
                }
                let from = s.there[region];
                let parts = s.parts.iter().filter(|p| lacks && from.is_none_or(|from| p.to > from));
                let (alarm, was) = (&o.alarm, &o.rings[region]);
                let job = Job {
                    object: name.clone(),
                    session,
                    base: s.base.clone().filter(|_| from.is_none()),
                    parts: parts.cloned().collect(),
                    name: lacks && from.is_none(),
                    began: s.began,
                    sweep,
                    alarm: alarm.clone().filter(|_| alarm != was),
                    was: was.clone().filter(|_| alarm != was),
                };
                if sweep || job.since().is_some_and(|at| at <= before) {
                    due.push(job);
                }
            }
        }
        due
    }

    /// `region`'s bucket has `session`, from `began` up to `through`, in `files` more files: this
    /// follower put it there, or another says that it did.
    pub fn placed(&mut self, (object, session): (&str, u64), region: usize, (began, through): (u32, u32), files: usize) {
        // One that was told of an earlier start put it there after that one.
        if let Some(s) = self.objects.get_mut(object).and_then(|o| o.sessions.get_mut(&session)).filter(|s| began >= s.began) {
            s.told(region, through);
            // One that was told of a later start made the log short for all.
            if began > s.start {
                (s.start, s.files) = (began, 0);
            }
            s.files += files;
        }
    }

    /// `region`'s bucket was asked to delete what came before the start that `job` said, and it did,
    /// or did not.
    pub fn swept(&mut self, job: &Job<B>, region: usize, now: u64, done: bool) {
        let session = self.objects.get_mut(&job.object).and_then(|o| o.sessions.get_mut(&job.session));
        if let Some(s) = session.filter(|s| s.began == job.began) {
            let tried = s.sweeps[region].map_or(0, |sweep| sweep.tried) + 1;
            s.sweeps[region] = (!done && tried <= SWEEPS).then(|| Sweep { at: now + (60 << (tried - 1)), tried });
        }
    }

    /// The object is to be woken then, as of `to` in `session`. Whether that is news. It changes with
    /// what the object writes, so it is in a bucket once what came with it is.
    pub fn alarm(&mut self, (object, session): (&str, u64), to: u32, alarm: Option<Alarm>) -> bool {
        let Some(o) = self.objects.get_mut(object) else { return false };
        // Not from one that was long on its way.
        let newest = o.sessions.last_key_value().is_some_and(|(&s, of)| s == session && to >= of.end);
        let news = newest && o.alarm != alarm;
        if news {
            o.alarm = alarm;
        }
        news
    }

    /// One that was here before this follower was started again.
    pub fn alarm_again(&mut self, object: &str, alarm: Option<Alarm>) {
        if let Some(o) = self.objects.get_mut(object) {
            o.alarm = alarm;
        }
    }

    /// `region`'s bucket has the alarm that `job` said.
    pub fn rings(&mut self, job: &Job<B>, region: usize) {
        if job.alarm != job.was && let Some(o) = self.objects.get_mut(&job.object) {
            o.rings[region].clone_from(&job.alarm);
        }
    }

    /// Forget objects nothing is kept of: those not heard of since `quiet`, and those that were
    /// taken over once not heard of since `sealed`, when a leader from before that has long ended.
    pub fn forget(&mut self, quiet: u64, sealed: u64) {
        let kept = |s: &Session<B>| s.base.is_some() || !s.parts.is_empty() || s.sweeps.iter().any(Option::is_some);
        self.objects.retain(|_, o| o.sessions.values().any(kept) || o.touched >= if o.sealed > 0 { sealed } else { quiet });
    }

    /// Every object that was taken over, by which epoch, and when it was last heard of.
    pub fn seals(&self) -> impl Iterator<Item = (&str, u64, u64)> {
        self.objects.iter().filter(|(_, o)| o.sealed > 0).map(|(name, o)| (name.as_str(), o.sealed, o.touched))
    }

    /// Whether something is still to be deleted from a bucket, which let nobody do it yet.
    pub fn sweeping(&self) -> bool {
        self.objects.values().flat_map(|o| o.sessions.values()).any(|s| s.sweeps.iter().any(Option::is_some))
    }

    pub fn parts(&self) -> impl Iterator<Item = &Part<B>> {
        self.objects.values().flat_map(|o| o.sessions.values()).flat_map(|s| s.base.iter().chain(&s.parts))
    }

    // ---------------------------------------------------------------- where the cell is at home

    /// Somebody speaks for the cell where it is at home in `term`. Whether it still is: one that
    /// missed a move hears of it here.
    pub fn hear(&mut self, term: u64, region: usize, now: u64) -> bool {
        if term < self.home.term || region >= self.regions {
            return false;
        }
        if term > self.home.term {
            self.home = Home { term, region, heard: now, since: now };
        }
        if now > self.home.heard + PAUSE {
            self.home.since = now;
        }
        self.home.heard = now;
        region == self.home.region
    }

    /// The cell is to be at home in `region` from `term` on. The first to ask for a term has it, and
    /// asks again until somebody there speaks for it.
    pub fn claim(&mut self, term: u64, region: usize, now: u64) -> bool {
        if region >= self.regions || term < self.home.term {
            return false;
        }
        if term > self.home.term {
            self.home = Home { term, region, heard: now, since: now };
        }
        let has = region == self.home.region;
        if has {
            self.home.heard = now;
        }
        has
    }

    /// How many objects the bucket at home lacks something of from before the cell was there. Until
    /// there are none, at enough followers, nobody may start.
    pub fn unsettled(&self) -> usize {
        let before = first_epoch(self.home.term);
        let left = |o: &&Object<B>| o.sessions.range(..before).any(|(_, s)| s.lacks(self.home.region));
        self.objects.values().filter(left).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(session: u64, stored: u32) -> Place<'static> {
        Place { object: "o", session, stored }
    }
    fn runs(parts: &[Part<u32>]) -> Vec<(u32, u32)> {
        parts.iter().map(|p| (p.from, p.to)).collect()
    }

    #[test]
    fn what_was_taken_is_there_for_whoever_takes_over() {
        let mut f = Rules::default();
        assert_eq!(f.take(at(1, 0), (0, 3), 0, || 1), Answer::Got);
        assert_eq!(f.take(at(1, 0), (3, 5), 0, || 2), Answer::Got);
        assert_eq!(runs(&f.seal("o", 2, 1, 0)), [(0, 3), (3, 5)]);
        // Asked twice, or by one after the next: the same again.
        assert_eq!(runs(&f.seal("o", 3, 1, 0)), [(0, 3), (3, 5)]);
    }

    #[test]
    fn nothing_is_taken_from_a_leader_after_the_next_one_asked() {
        let mut f = Rules::default();
        f.seal("o", 2, 1, 0);
        assert_eq!(f.take(at(1, 0), (0, 3), 0, || 1), Answer::Sealed);
        assert_eq!(f.take(at(2, 0), (0, 3), 0, || 1), Answer::Got);
        // Nor once somebody later leads it, whom nobody here was asked by.
        assert_eq!(f.take(at(4, 0), (0, 0), 0, || 1), Answer::Got);
        assert_eq!(f.take(at(2, 0), (3, 4), 0, || 1), Answer::Sealed);
    }

    #[test]
    fn a_part_that_does_not_reach_back_is_not_taken() {
        let mut f = Rules::default();
        assert_eq!(f.take(at(1, 0), (2, 3), 0, || 1), Answer::Gap);
        // Unless the bucket has what is before it.
        assert_eq!(f.take(at(1, 2), (2, 3), 0, || 1), Answer::Got);
        assert_eq!(f.take(at(1, 2), (4, 5), 0, || 1), Answer::Gap);
        assert_eq!(runs(&f.seal("o", 2, 1, 0)), [(2, 3)]);
    }

    #[test]
    fn what_the_bucket_has_is_forgotten_and_what_it_has_half_of_is_not() {
        let mut f = Rules::default();
        f.take(at(1, 0), (0, 3), 0, || 1);
        f.take(at(1, 0), (3, 6), 0, || 2);
        assert_eq!(f.take(at(1, 4), (0, 0), 0, || 0), Answer::Got);
        assert_eq!(runs(&f.seal("o", 2, 1, 0)), [(3, 6)]);
        // The next leader opened its session: the bucket has all of the one before.
        f.take(at(2, 0), (0, 0), 0, || 0);
        assert_eq!(f.parts().count(), 0);
    }

    #[test]
    fn the_same_again_is_taken_once() {
        let mut f = Rules::default();
        f.take(at(1, 0), (0, 3), 0, || 1);
        assert_eq!(f.take(at(1, 0), (0, 3), 0, || panic!("it is here")), Answer::Got);
        assert_eq!(f.take(at(1, 0), (0, 5), 0, || 2), Answer::Got);
        assert_eq!(runs(&f.seal("o", 2, 1, 0)), [(0, 3), (0, 5)]);
    }

    #[test]
    fn what_nobody_said_the_bucket_has_is_this_followers_to_put_there() {
        let mut f = Rules::default();
        f.take(at(1, 0), (0, 3), 10, || 1);
        f.take(at(1, 0), (3, 5), 20, || 2);
        assert!(f.due(0, 9).is_empty());
        let due = f.due(0, 10);
        assert_eq!((due.len(), runs(&due[0].parts), due[0].name), (1, vec![(0, 3), (3, 5)], false));
        f.placed(("o", 1), 0, (0, 5), 2);
        assert!(f.due(0, 99).is_empty());
        // It goes on from there.
        assert_eq!(f.take(at(1, 0), (5, 6), 30, || 3), Answer::Got);
    }

    #[test]
    fn a_seal_is_remembered_longer_than_an_object_nothing_is_kept_of() {
        let mut f = Rules::<u32>::default();
        f.take(at(1, 0), (0, 0), 10, || 0);
        f.forget(11, 0);
        assert_eq!(f.objects.len(), 0);
        f.seal("o", 2, 1, 10);
        f.forget(11, 10);
        assert_eq!(f.seals().collect::<Vec<_>>(), [("o", 2, 10)]);
        f.forget(11, 11);
        assert_eq!(f.seals().count(), 0);
    }

    const E: u64 = first_epoch(1);
    /// Of two regions, the first at home.
    fn two() -> Rules<u32> {
        let mut f = Rules::new(2);
        assert!(f.claim(1, 0, 0));
        f
    }
    fn job(f: &Rules<u32>, region: usize) -> Option<(Option<u32>, Vec<(u32, u32)>, bool)> {
        let mut due = f.due(region, 99);
        assert!(due.len() < 2);
        due.pop().map(|j| (j.base.map(|b| b.body), runs(&j.parts), j.name))
    }

    #[test]
    fn with_two_regions_a_part_is_kept_until_both_buckets_have_it() {
        let mut f = two();
        assert_eq!(f.take(at(E, 0), (0, 3), 0, || 1), Answer::Gap, "nobody said what it starts from");
        assert_eq!(f.begin(at(E, 0), (0, 0), 0, || Some(7)), Answer::Got);
        assert_eq!(f.take(at(E, 0), (0, 3), 0, || 1), Answer::Got);
        assert_eq!(f.take(at(E, 3), (3, 5), 0, || 2), Answer::Got);
        assert_eq!(job(&f, 0), Some((None, vec![(3, 5)], false)));
        assert_eq!(job(&f, 1), Some((Some(7), vec![(0, 3), (3, 5)], true)));
        f.placed(("o", E), 1, (0, 3), 2);
        assert_eq!(runs(&f.seal("o", E + 1, E, 0)), [(3, 5)]);
        assert_eq!(job(&f, 1), Some((None, vec![(3, 5)], false)));
        assert_eq!(f.parts().count(), 1);
    }

    #[test]
    fn what_a_session_starts_from_stands_for_those_before_it() {
        let mut f = two();
        f.begin(at(E, 0), (0, 0), 0, || None);
        f.take(at(E, 0), (0, 3), 0, || 1);
        // That the next one is there says nothing yet about the other bucket.
        assert_eq!(f.take(at(E + 1, 0), (0, 0), 0, || 0), Answer::Gap);
        assert_eq!(job(&f, 1), Some((None, vec![(0, 3)], true)));
        f.begin(at(E + 1, 0), (0, 0), 0, || Some(8));
        assert_eq!(job(&f, 1), Some((Some(8), vec![], true)));
        assert_eq!(f.begin(at(E, 0), (0, 0), 0, || panic!("it is over")), Answer::Sealed);
    }

    #[test]
    fn a_start_that_was_long_on_its_way_undoes_nothing() {
        let mut f = two();
        f.begin(at(E, 9), (9, 0), 0, || Some(7));
        f.take(at(E, 9), (9, 12), 0, || 1);
        assert_eq!(f.begin(at(E, 4), (4, 0), 0, || panic!("it is older than what is here")), Answer::Got);
        assert_eq!(job(&f, 1), Some((Some(7), vec![(9, 12)], true)));
        // A later one shortens the log.
        assert_eq!(f.begin(at(E, 12), (12, 0), 0, || Some(9)), Answer::Got);
        assert_eq!(job(&f, 1), Some((Some(9), vec![], true)));
        // And one from after what is missing here makes up for it.
        assert_eq!(f.take(at(E, 12), (15, 16), 0, || 3), Answer::Gap);
        f.begin(at(E, 15), (15, 0), 0, || Some(5));
        assert_eq!(f.take(at(E, 12), (15, 16), 0, || 3), Answer::Got);
        assert_eq!(job(&f, 1), Some((Some(5), vec![(15, 16)], true)));
    }

    #[test]
    fn a_start_from_before_something_was_deleted_is_replaced() {
        let mut f = two();
        f.begin(at(E, 0), (0, 0), 0, || Some(7));
        f.take(at(E, 0), (0, 3), 0, || 1);
        f.placed(("o", E), 1, (0, 3), 1);
        // The last of these frames deletes something. Both buckets have that, and what was deleted too.
        f.take(at(E, 3), (3, 3), 0, || 0);
        assert_eq!(job(&f, 1), None);
        assert_eq!(f.begin(at(E, 3), (3, 0), 0, || panic!("nobody said that something was deleted")), Answer::Got);
        assert_eq!(f.begin(at(E, 3), (3, 3), 0, || Some(8)), Answer::Got);
        assert_eq!(job(&f, 1), Some((Some(8), vec![], true)));
        assert_eq!(f.begin(at(E, 3), (3, 3), 0, || panic!("it is here")), Answer::Got);
        // Another put it there, and had not heard of the new start.
        f.placed(("o", E), 1, (0, 3), 1);
        assert!(job(&f, 1).is_some());
        f.placed(("o", E), 1, (3, 3), 0);
        assert_eq!(job(&f, 1), None);
    }

    #[test]
    fn a_bucket_that_deletes_nothing_is_not_asked_for_ever() {
        let mut f = two();
        f.begin(at(E, 0), (0, 0), 0, || Some(7));
        let first = f.due(1, 0).remove(0);
        f.placed(("o", E), 1, (0, 0), 0);
        f.swept(&first, 1, 0, false);
        let mut now = 0;
        for minutes in [1, 2, 4, 8, 16] {
            assert!(f.due(1, now + 60 * minutes - 1).is_empty());
            now += 60 * minutes;
            let again = f.due(1, now).remove(0);
            assert!(again.sweep && again.base.is_none() && again.parts.is_empty() && !again.name);
            f.swept(&again, 1, now, false);
        }
        assert!(f.due(1, u64::MAX).is_empty());
        // One that did it is not asked again.
        f.begin(at(E + 1, 0), (0, 0), now, || Some(8));
        let next = f.due(1, now).remove(0);
        f.placed(("o", E + 1), 1, (0, 0), 0);
        f.swept(&next, 1, now, false);
        f.swept(&next, 1, now, true);
        assert!(f.due(1, u64::MAX).is_empty());
    }

    #[test]
    fn an_alarm_goes_where_what_set_it_goes() {
        let mut f = Rules::new(2);
        f.claim(1, 0, 0);
        let (s, at_9) = (first_epoch(1), Some(Alarm { at: 9, name: String::new() }));
        f.begin(at(s, 0), (0, 0), 0, || None);
        f.take(at(s, 0), (0, 3), 0, || 1);
        assert!(f.alarm(("o", s), 3, at_9.clone()));
        let job = f.due(1, 0).remove(0);
        assert_eq!((&job.alarm, &job.was), (&at_9, &None));
        f.rings(&job, 1);
        f.placed(("o", s), 1, (0, 3), 1);
        f.take(at(s, 0), (3, 5), 0, || 2);
        // One that was sent before that, and one after.
        assert!(!f.alarm(("o", s), 3, None) && f.alarm(("o", s), 5, None));
        let job = f.due(1, 0).remove(0);
        assert_eq!((&job.alarm, &job.was), (&None, &at_9));
        f.rings(&job, 1);
        f.placed(("o", s), 1, (0, 5), 1);
        f.take(at(s, 0), (5, 6), 0, || 3);
        assert_eq!(f.due(1, 0)[0].was, None);
    }

    #[test]
    fn a_bucket_that_has_less_than_the_start_has_nothing() {
        let mut f = Rules::new(2);
        f.claim(1, 0, 0);
        let s = first_epoch(1);
        f.begin(at(s, 6), (6, 0), 0, || Some(1));
        // From another follower, which had begun earlier.
        f.placed(("o", s), 1, (0, 3), 1);
        assert!(f.claim(2, 1, 0));
        assert_eq!((f.unsettled(), f.due(1, 0)[0].base.is_some()), (1, true));
    }

    #[test]
    fn a_long_log_in_the_other_bucket_is_made_short() {
        const L: u32 = LONG as u32;
        // One keeps that bucket, and one is somewhere else.
        let (mut f, mut hub) = (two(), two());
        f.region = Some(1);
        for f in [&mut f, &mut hub] {
            f.begin(at(E, 0), (0, 0), 0, || None);
            for to in 1..L {
                f.take(at(E, 0), (to - 1, to), 0, || 1);
            }
            f.placed(("o", E), 1, (0, L - 1), LONG - 1);
            assert_eq!(f.take(at(E, L - 1), (L - 1, L), 0, || 1), Answer::Got);
            f.placed(("o", E), 1, (0, L), 1);
        }
        assert_eq!(f.take(at(E, L - 1), (L, L + 1), 0, || 1), Answer::Long);
        assert_eq!(hub.take(at(E, L - 1), (L, L + 1), 0, || 1), Answer::Got, "the other sees to it");
        // The buckets have more than it starts from by now; the start is put there all the same.
        assert_eq!(f.begin(at(E, L - 1), (L - 1, 0), 0, || Some(7)), Answer::Got);
        assert_eq!(f.take(at(E, L - 1), (L - 1, L + 1), 0, || panic!("it is here")), Answer::Got);
        assert_eq!(job(&f, 1), Some((Some(7), vec![(L - 1, L), (L, L + 1)], true)));
        // Then it is short for whoever hears of it, too. If nobody saw to it, everybody asks.
        let mut alone = hub.clone();
        hub.placed(("o", E), 1, (L - 1, L + 1), 1);
        hub.placed(("o", E), 1, (L - 1, L + 1), LONG);
        alone.placed(("o", E), 1, (0, L + 1), LONG);
        assert_eq!(hub.take(at(E, L), (L + 1, L + 2), 0, || 1), Answer::Got);
        assert_eq!(alone.take(at(E, L), (L + 1, L + 2), 0, || 1), Answer::Long);
    }

    #[test]
    fn a_cell_moves_once_what_is_here_is_in_the_other_bucket() {
        let mut f = two();
        f.begin(at(E, 0), (0, 0), 0, || Some(7));
        f.take(at(E, 0), (0, 3), 0, || 1);
        assert_eq!(f.unsettled(), 0);
        assert!(f.hear(1, 0, 5));
        assert!(f.claim(2, 1, 9));
        assert!(f.claim(2, 1, 9), "asked twice");
        assert!(!f.claim(2, 0, 9), "somebody was first");
        assert!(!f.hear(1, 0, 10), "that was where it was");
        assert_eq!(f.unsettled(), 1);
        f.placed(("o", E), 1, (0, 3), 2);
        assert_eq!(f.unsettled(), 0);
        // The region it left has nothing of the last part yet.
        assert_eq!(job(&f, 0), Some((None, vec![(0, 3)], false)));
        // One that missed the move hears of it from whoever is there.
        let mut g = two();
        assert!(g.hear(2, 1, 9));
        assert!(!g.hear(1, 0, 9));
    }

    #[test]
    fn how_long_somebody_has_been_there() {
        let mut f = two();
        for now in [10, 12, 14] {
            f.hear(1, 0, now);
        }
        assert_eq!((f.home.since, f.home.heard), (10, 14));
        f.hear(1, 0, 30);
        assert_eq!((f.home.since, f.home.heard), (30, 30));
    }
}
