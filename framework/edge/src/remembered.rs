//! What components said on this node to somebody who only looked, and all they were told before they said it (ADR 138).
//!
//! The rule is the origin's (ADR 106, framework/host/src/remembered.ts, which says why it holds): a component knows what it
//! is asked, and what it is told when it asks something itself. So what it asked the last time is asked once more, for
//! whoever looks now and in the same order, and where every answer is as it was, so is what it says. Which version runs,
//! who is asking, which conditions hold and what a record holds are looked up each time.
//!
//! What is this node's own: it is in memory only, and it is one person's. As soon as somebody else looks, or nobody who is
//! signed in, all of it goes, and so it does when they sign out and when the device needs its memory. What is still being
//! worked out by then is not kept (`since`). So only an app on a phone asks for it: a computer goes from one person to the next, and
//! a building's server is asked by many at once. It goes as well where the composition is another, as it is part of what runs (`Exec`).
//!
//! A component asks others in the middle, which may be remembered as well: nothing is locked while somebody is asked.
use crate::os::Mutex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// What a component asked, or was told, as text.
pub type Text = Arc<str>;
/// There is room for so many bytes, where a node remembers at all: whoever starts it asks for it.
pub const ROOM: usize = 8 * 1024 * 1024;
/// What is around each piece of text: an estimate, in bytes.
const EACH: usize = 200;
/// One run may take this part of all there is room for.
const PART: usize = 16;
/// One in so many runs although it need not, once there were more of them.
const COMPARED: u32 = 512;

/// Something a component is asked by somebody who only looks: which one (`episode`), its build, within which record
/// (`entity`), and all that it is asked, as it reads it.
pub struct Asked<'a> {
    pub episode: &'a str,
    pub build: &'a str,
    pub entity: Option<&'a str>,
    /// The entrypoint and method.
    pub what: &'a str,
    pub request: &'a str,
    /// Since when it is asked: what `whose` or `now` said as the request came in.
    pub since: u64,
}

/// How a component was run.
pub struct Ran {
    pub said: Result<Text, String>,
    /// What it asked and was told, one after the other.
    pub steps: Vec<(Text, Text)>,
    /// It asked for something that is another each time, changed something, or broke: what it said is not to be said again.
    pub never: bool,
}

enum What {
    Asks { question: Text, next: HashMap<Text, u64> },
    Says { said: Result<Text, String>, used: u64 },
}
struct Part {
    /// What led here: the part before, or what was asked (`None`), and what the component was told there.
    up: Option<u64>,
    by: Text,
    /// Which request this belongs to.
    of: Arc<str>,
    bytes: usize,
    what: What,
}

#[derive(Default)]
struct Kept {
    whose: Option<Option<String>>,
    /// How often all of it went.
    gone: u64,
    first: HashMap<Arc<str>, u64>,
    parts: HashMap<u64, Part>,
    /// Every end there is, by when it was used last.
    ends: BTreeMap<u64, u64>,
    /// How often something was said again, by component and method.
    again: HashMap<String, u32>,
    /// The builds that did not say the same when they were told the same.
    unlike: HashSet<String>,
    bytes: usize,
    count: u64,
}

pub struct Remembered {
    most: usize,
    kept: Mutex<Kept>,
}

impl Remembered {
    /// `most`: how many bytes there is room for. None: nothing is remembered.
    pub fn new(most: usize) -> Remembered {
        Remembered { most, kept: Mutex::default() }
    }
    /// Somebody looks, from now on. What was said to anybody else goes.
    pub fn whose(&self, person: &Option<String>) -> u64 {
        let mut kept = self.kept.lock().unwrap();
        if kept.whose.as_ref() != Some(person) {
            kept.empty();
            kept.whose = Some(person.clone());
        }
        kept.gone
    }
    /// It is not known yet who looks: that is what is asked.
    pub fn now(&self) -> u64 {
        self.kept.lock().unwrap().gone
    }
    /// All of it goes: whoever it was said to left, or the device needs its memory.
    pub fn forget(&self) {
        self.kept.lock().unwrap().empty();
    }
    /// How many bytes, and of how many answers.
    pub fn holds(&self) -> (usize, usize) {
        let kept = self.kept.lock().unwrap();
        (kept.bytes, kept.ends.len())
    }

    /// What a component says to somebody who only looks. `answers`: what it is told of something it asks. `runs`: it is run, and
    /// handed what it asked the last time and is told now, for as long as it asks the same.
    pub fn call(&self, asked: Asked<'_>, answers: impl Fn(&Text) -> Text, runs: impl FnOnce(Vec<(Text, Text)>) -> Ran) -> Result<Text, String> {
        let holds = |kept: &Kept| self.most > 0 && kept.gone == asked.since;
        let remembers = { let kept = self.kept.lock().unwrap(); holds(&kept) && !kept.unlike.contains(asked.build) };
        if !remembers {
            return runs(Vec::new()).said;
        }
        let of: Arc<str> = format!("{}\n{}\n{}", asked.episode, asked.entity.unwrap_or(""), asked.request).into();
        let mut handed: Vec<(Text, Text)> = Vec::new();
        let mut at = self.kept.lock().unwrap().first.get(&of).copied();
        while let Some(part) = at {
            let question = match self.kept.lock().unwrap().parts.get(&part).map(|part| &part.what) {
                Some(What::Asks { question, .. }) => question.clone(),
                _ => break,
            };
            let told = answers(&question);
            // (It may have gone meanwhile.)
            at = match self.kept.lock().unwrap().parts.get(&part).map(|part| &part.what) {
                Some(What::Asks { next, .. }) => next.get(&told).copied(),
                _ => None,
            };
            handed.push((question, told));
        }
        if let Some(said) = at.and_then(|end| self.kept.lock().unwrap().says(end, format!("{} {}", asked.episode, asked.what))) {
            return said;
        }
        let ran = runs(handed);
        let mut kept = self.kept.lock().unwrap();
        if !ran.never && holds(&kept) && kept.keeps(&of, &ran, self.most).is_err() {
            crate::os::say(&format!("a build of {} did not say the same when it was told the same: it always runs from now on", asked.episode));
            kept.never(asked.build);
        }
        ran.said
    }
}

impl Kept {
    /// What it says there, unless it is one that is to run all the same: the first few, and then ever fewer.
    fn says(&mut self, end: u64, what: String) -> Option<Result<Text, String>> {
        self.count += 1;
        let now = self.count;
        let Some(Part { what: What::Says { said, used }, .. }) = self.parts.get_mut(&end) else { return None };
        let said = said.clone();
        self.ends.remove(&std::mem::replace(used, now));
        self.ends.insert(now, end);
        let n = self.again.entry(what).or_default();
        *n = n.wrapping_add(1);
        let compares = *n & n.wrapping_add(1) == 0 || n.is_multiple_of(COMPARED);
        (!compares).then_some(said)
    }

    /// It has run, and was told all this. Where it took this course before, it has to have ended as it did now.
    fn keeps(&mut self, of: &Arc<str>, ran: &Ran, most: usize) -> Result<(), ()> {
        let length = |said: &Result<Text, String>| said.as_ref().map_or_else(|why| why.len(), |said| said.len());
        if of.len() + length(&ran.said) + ran.steps.iter().map(|(question, told)| question.len() + told.len()).sum::<usize>() > most / PART {
            return Ok(());
        }
        let (mut up, mut by): (Option<u64>, Text) = (None, "".into());
        for (question, told) in &ran.steps {
            let at = match self.after(of, up, &by) {
                Some(at) => at,
                None => self.puts(of, up, &by, EACH + question.len(), What::Asks { question: question.clone(), next: HashMap::new() }),
            };
            if !matches!(&self.parts[&at].what, What::Asks { question: before, .. } if before == question) {
                return Err(());
            }
            (up, by) = (Some(at), told.clone());
        }
        match self.after(of, up, &by).map(|at| &self.parts[&at].what) {
            Some(What::Says { said, .. }) if *said == ran.said => return Ok(()),
            Some(_) => return Err(()),
            None => {}
        }
        self.count += 1;
        let now = self.count;
        let end = self.puts(of, up, &by, EACH + length(&ran.said), What::Says { said: ran.said.clone(), used: now });
        self.ends.insert(now, end);
        while self.bytes > most {
            let Some((_, oldest)) = self.ends.pop_first() else { break };
            self.drop(oldest);
        }
        Ok(())
    }
    fn after(&self, of: &Arc<str>, up: Option<u64>, by: &Text) -> Option<u64> {
        match up {
            None => self.first.get(of).copied(),
            Some(up) => match &self.parts[&up].what {
                What::Asks { next, .. } => next.get(by).copied(),
                What::Says { .. } => None,
            },
        }
    }
    fn puts(&mut self, of: &Arc<str>, up: Option<u64>, by: &Text, bytes: usize, what: What) -> u64 {
        self.count += 1;
        let at = self.count;
        // What was asked first counts with the request it belongs to.
        let bytes = bytes + by.len() + if up.is_none() { EACH + of.len() } else { 0 };
        match up.and_then(|up| self.parts.get_mut(&up)) {
            Some(Part { what: What::Asks { next, .. }, .. }) => { next.insert(by.clone(), at); }
            _ => { self.first.insert(of.clone(), at); }
        }
        self.bytes += bytes;
        self.parts.insert(at, Part { up, by: by.clone(), of: of.clone(), bytes, what });
        at
    }
    /// Takes away one end, and what led to nothing else.
    fn drop(&mut self, end: u64) {
        let mut at = Some(end);
        while let Some(part) = at.and_then(|at| self.parts.remove(&at)) {
            self.bytes -= part.bytes;
            at = part.up;
            match at.and_then(|up| self.parts.get_mut(&up)) {
                Some(Part { what: What::Asks { next, .. }, .. }) => {
                    next.remove(&part.by);
                    if !next.is_empty() {
                        return;
                    }
                }
                _ => {
                    self.first.remove(&part.of);
                }
            }
        }
    }
    /// (A build is told by its fingerprint, and what is kept by its episode: all of it goes, which costs one run each.)
    fn never(&mut self, build: &str) {
        self.unlike.insert(build.into());
        self.empty();
    }
    fn empty(&mut self) {
        let (whose, unlike) = (self.whose.take(), std::mem::take(&mut self.unlike));
        *self = Kept { whose, unlike, count: self.count, gone: self.gone + 1, ..Kept::default() };
    }
}

#[cfg(test)]
mod tests {
    //! Applications that are made up: what their components ask is drawn by lot, and so is who looks at what, when a record changes, when
    //! one is not here any more (the device was cut off before it came) and when the device needs its memory. Each answer has to be the one
    //! that the same component gives where nothing is remembered. `SEEDS=20000 cargo test -p appd-edge remembered`.
    use super::*;
    use std::cell::{Cell, RefCell};

    struct Dice(u64);
    impl Dice {
        fn roll(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) % n
        }
    }

    /// What there is besides components: records, some of which are not here, whoever is asking, and the minute.
    struct World {
        records: Vec<Option<u64>>,
        person: Option<String>,
        minute: u64,
        /// What each component asks, one after the other. Which of two it goes on with depends on what it was told.
        components: Vec<Vec<[Ask; 2]>>,
        remembered: Remembered,
        since: Cell<u64>,
        ran: Cell<u64>,
        ids: Cell<u64>,
        answered: RefCell<HashMap<usize, u64>>,
    }
    #[derive(Clone, Copy)]
    enum Ask {
        Record(usize),
        Person,
        Minute,
        /// Another component, about so much.
        Other(usize, u64),
        /// Something that is another each time.
        Id,
    }

    impl World {
        fn made(dice: &mut Dice, most: usize) -> World {
            let (records, many) = (3 + dice.roll(6) as usize, 2 + dice.roll(6) as usize);
            let mut ask = |of: usize| match dice.roll(12) {
                0..=4 => Ask::Record(dice.roll(records as u64) as usize),
                5 => Ask::Person,
                6 => Ask::Minute,
                7 if dice.roll(6) == 0 => Ask::Id,
                // (Only of those that come before it, so that none goes round.)
                _ if of > 0 => Ask::Other(dice.roll(of as u64) as usize, dice.roll(3)),
                _ => Ask::Record(0),
            };
            let components = (0..many).map(|of| (0..1 + of % 4).map(|_| [ask(of), ask(of)]).collect()).collect();
            World { records: vec![Some(0); records], person: None, minute: 0, components, remembered: Remembered::new(most), since: Cell::new(0), ran: Cell::new(0), ids: Cell::new(0), answered: RefCell::default() }
        }
        /// What a component is told of what it asks.
        fn told(&self, question: &str, remembers: bool) -> Text {
            let mut words = question.split(' ');
            let (what, mut n) = (words.next().unwrap(), words.map(|n| n.parse::<u64>().unwrap()));
            match what {
                "record" => self.records[n.next().unwrap() as usize].map_or("it is not here".into(), |it| it.to_string()),
                "person" => format!("{:?}", self.person),
                "minute" => self.minute.to_string(),
                "id" => { self.ids.set(self.ids.get() + 1); format!("|{}", self.ids.get()) }
                _ => match self.asked(n.next().unwrap() as usize, n.next().unwrap(), remembers) { Ok(said) => said.to_string(), Err(why) => format!("refused: {why}") },
            }.into()
        }
        fn runs(&self, component: usize, about: u64, mut handed: std::collections::VecDeque<(Text, Text)>, remembers: bool) -> Ran {
            self.ran.set(self.ran.get() + 1);
            let (mut steps, mut never, mut sum, mut ids) = (Vec::new(), false, about, String::new());
            for asks in &self.components[component] {
                let question: Text = match asks[(sum % 2) as usize] {
                    Ask::Record(n) => format!("record {n}"),
                    Ask::Person => "person".into(),
                    Ask::Minute => "minute".into(),
                    Ask::Id => { never = true; "id".into() }
                    Ask::Other(which, about) => format!("other {which} {about}"),
                }.into();
                let told = match handed.pop_front() {
                    Some((before, told)) if before == question => told,
                    _ => { handed.clear(); self.told(&question, remembers) }
                };
                // (What comes after "|" is the ids that are in it. All else is the same as often as it is run.)
                let (told_so, with) = told.split_once('|').unwrap_or((&told, ""));
                if !with.is_empty() {
                    ids += &format!(" {with}");
                }
                sum = told_so.bytes().fold(sum, |sum, byte| sum.wrapping_mul(31).wrapping_add(byte.into()));
                steps.push((question, told));
            }
            let said = if sum % 7 == 0 { Err(format!("no: {sum}|{ids}")) } else { Ok(format!("{component} says {sum}|{ids}").into()) };
            Ran { said, steps, never }
        }
        fn asked(&self, component: usize, about: u64, remembers: bool) -> Result<Text, String> {
            if !remembers {
                return self.runs(component, about, Default::default(), false).said;
            }
            let (name, request) = (component.to_string(), about.to_string());
            *self.answered.borrow_mut().entry(component).or_default() += 1;
            self.remembered.call(Asked { episode: &name, build: &name, entity: None, what: "says", request: &request, since: self.since.get() }, |question| self.told(question, true), |handed| self.runs(component, about, handed.into(), true))
        }
        /// What is counted is what is there, no more than there is room for, and every part leads somewhere.
        fn holds_together(&self) {
            let kept = self.remembered.kept.lock().unwrap();
            assert_eq!(kept.bytes, kept.parts.values().map(|part| part.bytes).sum::<usize>());
            assert!(kept.bytes <= self.remembered.most, "{} of {}", kept.bytes, self.remembered.most);
            assert_eq!(kept.ends.len(), kept.parts.values().filter(|part| matches!(part.what, What::Says { .. })).count());
            assert!(kept.parts.values().all(|part| !matches!(&part.what, What::Asks { next, .. } if next.is_empty())));
            assert!(kept.parts.values().all(|part| !matches!(&part.what, What::Asks { question, .. } if &**question == "id")), "what is another each time is not worth keeping");
            assert!(kept.first.values().chain(kept.ends.values()).all(|at| kept.parts.contains_key(at)));
        }
    }

    #[test]
    fn what_is_said_again_is_what_would_be_said_now() {
        let seeds = std::env::var("SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
        let (mut ran, mut asked) = (0, 0);
        for seed in 1..=seeds {
            let mut dice = Dice(0x9E37_79B9_7F4A_7C15 ^ (seed * 0x0100_0000_01B3));
            // Some have room for a few answers only.
            let most = if dice.roll(3) == 0 { 40_000 } else { 8 << 20 };
            let mut world = World::made(&mut dice, most);
            for _ in 0..120 {
                match dice.roll(20) {
                    0..=2 => { let n = dice.roll(world.records.len() as u64) as usize; world.records[n] = Some(dice.roll(4)); }
                    // It is not here: the device was cut off before it came, or is not to have it any more.
                    3 => { let n = dice.roll(world.records.len() as u64) as usize; world.records[n] = None; }
                    4 => world.minute += 1,
                    5 => world.person = [None, Some("ada".into()), Some("bo".into())][dice.roll(3) as usize].clone(),
                    6 if dice.roll(4) == 0 => world.remembered.forget(),
                    _ => {
                        let (component, about) = (dice.roll(world.components.len() as u64) as usize, dice.roll(3));
                        world.since.set(world.remembered.whose(&world.person));
                        let (before, ids) = (world.ran.get(), world.ids.get());
                        let said = world.asked(component, about, true).map(|said| said.to_string());
                        ran += world.ran.get() - before;
                        let now = world.asked(component, about, false).map(|said| said.to_string());
                        let parts = |said: &Result<String, String>| { let (said, ids) = said.as_ref().unwrap_or_else(|no| no).split_once('|').unwrap(); (said.to_string(), ids.split_whitespace().map(|id| id.parse::<u64>().unwrap()).collect::<Vec<_>>()) };
                        assert_eq!((said.is_ok(), parts(&said).0), (now.is_ok(), parts(&now).0), "seed {seed}");
                        assert!(parts(&said).1.iter().all(|id| *id > ids), "seed {seed}: an id is a new one each time: {said:?} after {ids}");
                        world.holds_together();
                    }
                }
            }
            asked += world.answered.borrow().values().sum::<u64>();
            assert!(world.remembered.kept.lock().unwrap().unlike.is_empty(), "seed {seed}: each says the same when it is told the same");
        }
        assert!(ran * 3 < asked * 2, "what is not run is what this is for: {ran} runs for {asked} answers");
    }

    #[test]
    fn what_was_said_to_one_person_is_gone_when_another_looks_or_nobody() {
        let kept = Remembered::new(1 << 20);
        let says = |ran: &Cell<u32>| kept.call(Asked { episode: "a", build: "a", entity: None, what: "says", request: "1", since: kept.now() }, |_| "ada".into(), |_| { ran.set(ran.get() + 1); Ran { said: Ok("hello ada".into()), steps: vec![("person".into(), "ada".into())], never: false } });
        let ran = Cell::new(0);
        for person in [Some("ada".to_string()), None] {
            kept.whose(&person);
            says(&ran).unwrap();
            assert_eq!(kept.holds().1, 1);
        }
        kept.whose(&Some("bo".into()));
        assert_eq!((kept.holds(), ran.get()), ((0, 0), 2));
    }

    #[test]
    fn what_is_still_worked_out_when_somebody_leaves_is_not_kept_after_them() {
        let kept = Remembered::new(1 << 20);
        let since = kept.whose(&Some("ada".into()));
        let asked = |request| Asked { episode: "a", build: "a", entity: None, what: "says", request, since };
        let says = |words: &str| Ran { said: Ok(words.into()), steps: Vec::new(), never: false };
        // They sign out while it runs. It is told to whoever asked, and what it asks others for after that is not kept either.
        let said = kept.call(asked("1"), |_| "".into(), |_| {
            kept.forget();
            assert_eq!(kept.call(asked("2"), |_| "".into(), |_| says("theirs")).as_deref(), Ok("theirs"));
            says("hello ada")
        });
        assert_eq!((said.as_deref(), kept.holds()), (Ok("hello ada"), (0, 0)));
        // Somebody else is there already: they are not told it, and it is not among what is theirs.
        kept.whose(&Some("bo".into()));
        assert_eq!(kept.call(asked("1"), |_| "".into(), |_| says("hello again")).as_deref(), Ok("hello again"));
        assert_eq!(kept.holds(), (0, 0));
    }

    #[test]
    fn one_that_does_not_say_the_same_when_it_is_told_the_same_always_runs() {
        let (kept, n) = (Remembered::new(1 << 20), Cell::new(0));
        let mut said = Vec::new();
        for _ in 0..6 {
            let more = || { n.set(n.get() + 1); Ran { said: Ok(n.get().to_string().into()), steps: Vec::new(), never: false } };
            said.push(kept.call(Asked { episode: "a", build: "a", entity: None, what: "says", request: "1", since: kept.now() }, |_| "".into(), |_| more()).unwrap().to_string());
        }
        assert_eq!(said, ["1", "2", "3", "4", "5", "6"], "it is compared the first time it is said again");
    }
}
