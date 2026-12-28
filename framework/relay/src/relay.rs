//! The rules over the disk: a follower that can be started again.
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::disk::{At, Disk, Line, There};
use crate::rules::{Alarm, Answer, Home, Job, Part, Place, Rules};

/// How large the log's file grows before the next is begun.
const FILE: u64 = 64 << 20;
/// How long an object is remembered that nothing is kept of. With two regions, one that is not
/// remembered has to be sent whole when it is written again.
const QUIET: [u64; 2] = [60, 3600];
/// How long it is remembered that an object was taken over. The leader before that lost its lease
/// within seconds; and one that stood still for longer looks at its lease before it believes us.
const SEALS: u64 = 3600;
/// How long a file of the log is written to at most: what was deleted since is in it until it goes.
const OLD: Duration = Duration::from_secs(30);

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

pub struct Relay {
    rules: Mutex<Rules<At>>,
    disk: Arc<Disk>,
    regions: usize,
    /// Who this is: another, once its disk was lost.
    pub who: String,
}

/// What comes with a part that begins a session: the object as of `frame`, none if there is nothing
/// of it yet. What was deleted of it before `gone` is to be in no bucket.
#[derive(Clone, Copy, Debug)]
pub struct Begin<'a> {
    pub frame: u32,
    pub gone: u32,
    pub whole: Option<&'a [u8]>,
}

impl Relay {
    pub fn open(dir: &Path, regions: usize) -> io::Result<Self> {
        let mut rules = Rules::new(regions);
        let (disk, who) = Disk::open(dir, |line, body| match line {
            Line::Take { object, session, from, to, there, at, .. } => {
                rules.again((object, session), (from, to), there.regions(), at, body);
            }
            Line::Begin { object, session, frame, there, at, whole, .. } => {
                let place = Place { object, session, stored: 0 };
                rules.begin_again(place, frame, there.regions().to_vec(), at, || whole.then_some(body));
            }
            Line::Seal { object, epoch, at } => {
                rules.seal(object, epoch, 0, at);
            }
            Line::Home { term, region } => {
                rules.claim(term, region, 0);
            }
            Line::Alarm { object, wake, name } => rules.alarm_again(object, Some(Alarm { at: wake, name: name.to_owned() }).filter(|a| a.at > 0)),
        })?;
        // Whoever is there has time to speak.
        (rules.home.heard, rules.home.since) = (now(), now());
        let relay = Self { rules: Mutex::new(rules), disk, regions, who };
        if relay.disk.file() > 0 {
            relay.carry_over(&relay.rules());
        }
        Ok(relay)
    }

    /// The same, in one of the regions: it keeps the bucket there.
    pub fn within(self, region: Option<usize>) -> Self {
        self.rules().region = region;
        self
    }

    fn rules(&self) -> MutexGuard<'_, Rules<At>> {
        self.rules.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Keep a part, and what its session starts from if that is said with it. "Got it" is said once
    /// it is on the disk.
    pub async fn take(&self, place: Place<'_>, begin: Option<Begin<'_>>, span: (u32, u32), body: &[u8]) -> Answer {
        self.take_with(place, begin, span, body, None).await
    }

    /// `alarm`: when the object is to be woken, if anybody said so, as of then.
    pub async fn take_with(&self, place: Place<'_>, begin: Option<Begin<'_>>, (from, to): (u32, u32), body: &[u8], alarm: Option<Option<Alarm>>) -> Answer {
        let (at, Place { object, session, stored }) = (now(), place);
        let (answer, rings) = {
            let mut rules = self.rules();
            let home = rules.home.region;
            let there = |known: Option<&[Option<u32>]>, to: u32| {
                let told = |r: usize| (r == home).then_some(to);
                There::new(&(0..self.regions).map(|r| known.and_then(|k| k[r]).max(told(r))).collect::<Vec<_>>())
            };
            let mut answer = begin.map_or(Answer::Got, |Begin { frame, gone, whole }| {
                rules.begin(place, (frame, gone), at, || {
                    let line = Line::Begin { object, session, frame, there: there(None, stored.max(frame)), at, whole: whole.is_some(), body: whole.unwrap_or_default() };
                    let kept = self.disk.add(&line);
                    whole.is_some().then_some(kept)
                })
            });
            if answer == Answer::Got {
                let there = there(rules.stored(object, session), stored);
                answer = rules.take(place, (from, to), at, || self.disk.add(&Line::Take { object, session, from, to, there, at, body }));
            }
            // In the file of what came with it, so it is there for as long.
            let rings = matches!(answer, Answer::Got | Answer::Long)
                && alarm.is_some_and(|alarm| {
                    let (wake, name) = alarm.as_ref().map_or((0, String::new()), |a| (a.at, a.name.clone()));
                    let news = rules.alarm((object, session), to, alarm);
                    if news {
                        self.disk.add(&Line::Alarm { object, wake, name: &name });
                    }
                    news
                });
            (answer, rings)
        };
        // One that was here already may have come a moment ago.
        if matches!(answer, Answer::Got | Answer::Long) && (from < to || begin.is_some() || rings) {
            self.disk.safe().await;
        }
        answer
    }

    /// Take nothing more from leaders before `epoch`, and hand over what is left of `session`.
    pub async fn seal(&self, object: &str, epoch: u64, session: u64) -> io::Result<Vec<Part<Vec<u8>>>> {
        let at = now();
        let parts = {
            let mut rules = self.rules();
            self.disk.add(&Line::Seal { object, epoch, at });
            rules.seal(object, epoch, session, at)
        };
        self.disk.safe().await;
        parts.into_iter().map(|p| Ok(Part { from: p.from, to: p.to, at: p.at, body: self.disk.read(p.body)? })).collect()
    }

    /// Whether whoever speaks for the cell in `term` still does.
    pub async fn hear(&self, term: u64, region: usize) -> bool {
        let (heard, moved) = {
            let mut rules = self.rules();
            let before = rules.home.term;
            (rules.hear(term, region, now()), self.wrote_home(&rules, before))
        };
        if moved {
            self.disk.safe().await;
        }
        heard
    }

    /// The cell is to be at home in `region` from `term` on.
    pub async fn claim(&self, term: u64, region: usize) -> bool {
        let claimed = {
            let mut rules = self.rules();
            let before = rules.home.term;
            let claimed = rules.claim(term, region, now());
            self.wrote_home(&rules, before);
            claimed
        };
        self.disk.safe().await;
        claimed
    }

    fn wrote_home(&self, rules: &Rules<At>, before: u64) -> bool {
        let Home { term, region, .. } = rules.home;
        if term > before {
            self.disk.add(&Line::Home { term, region });
        }
        term > before
    }

    /// Where the cell is at home, and how many objects that region's bucket lacks something of from
    /// before it was.
    pub fn home(&self) -> (Home, usize) {
        let rules = self.rules();
        (rules.home, rules.unsettled())
    }

    /// What `region`'s bucket should have had `after` seconds ago.
    pub fn due(&self, region: usize, after: u64) -> Vec<Job<At>> {
        self.rules().due(region, now().saturating_sub(after))
    }

    /// The bytes of a part, unless somebody said meanwhile that the buckets have it.
    pub fn read(&self, part: &Part<At>) -> Option<Vec<u8>> {
        self.disk.read(part.body).ok()
    }

    pub fn placed(&self, object: (&str, u64), region: usize, span: (u32, u32), files: usize) {
        if region < self.regions {
            self.rules().placed(object, region, span, files);
        }
    }

    /// `region`'s bucket was asked to delete what came before the start that `job` said.
    pub fn swept(&self, job: &Job<At>, region: usize, done: bool) {
        self.rules().swept(job, region, now(), done);
    }

    /// `region`'s bucket has the alarm that `job` said.
    pub fn rings(&self, job: &Job<At>, region: usize) {
        self.rules().rings(job, region);
    }

    /// Give back what is not needed: memory, and files of the log.
    pub async fn tidy(&self) -> io::Result<()> {
        self.tidy_at(FILE, OLD).await
    }

    pub async fn tidy_at(&self, size: u64, old: Duration) -> io::Result<()> {
        let oldest = {
            let mut rules = self.rules();
            rules.forget(now().saturating_sub(QUIET[self.regions - 1]), now().saturating_sub(SEALS));
            if self.disk.size() >= size || self.disk.age().is_some_and(|age| age >= old) {
                self.disk.turn();
                self.carry_over(&rules);
            }
            // What a bucket could not be rid of yet, whoever is started again finds in these files only.
            if rules.sweeping() { 0 } else { rules.parts().map(|p| p.body.file).min().unwrap_or(u64::MAX).min(self.disk.file()) }
        };
        self.disk.safe().await;
        self.disk.drop_before(oldest)
    }

    /// A new file has been begun, and those before it may go. Who was taken over stays known, and where the cell is at home.
    fn carry_over(&self, rules: &Rules<At>) {
        for (object, epoch, at) in rules.seals() {
            self.disk.carry(&Line::Seal { object, epoch, at });
        }
        let Home { term, region, .. } = rules.home;
        self.disk.carry(&Line::Home { term, region });
    }

    /// For whoever looks after it: parts kept, and their bytes.
    pub fn holds(&self) -> (usize, u64) {
        self.rules().parts().fold((0, 0), |(n, bytes), p| (n + 1, bytes + u64::from(p.body.len)))
    }

    /// Since when the oldest of it is here.
    pub fn oldest(&self) -> Option<u64> {
        self.rules().parts().map(|p| p.at).min()
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.disk.close();
    }
}
