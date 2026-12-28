//! Records that wait for each other.
//!
//! A record does one operation after another. One that asks another record waits for the answer, and whoever wants
//! it meanwhile waits for both. Two things can come of that which would never end.
//!
//! A request comes back to a record it is in: the record would have to answer before it is done with what it was
//! asked first. Every request carries the records it is in (`Who::around` and `Who::within`), so that is seen before
//! anybody waits, and is refused (`round`). It is the component's fault, and is the same however often it is asked: the
//! request comes to nothing, whatever the components on the way make of that.
//!
//! Two requests cross: each is in the record that the other one waits for. Neither has done anything wrong, and there is
//! nothing to be seen of it in either of them. So whoever has waited for some seconds, and is in other records
//! meanwhile, looks for it (`crossing`): it asks these records who waits there, then the records those are in, and so on. If
//! somebody among them is in the record it waits for itself, they wait for each other in a ring. Everybody in the ring finds the
//! same one, and knows which of them gives way. Its host tells it to ask again, and the others go on.
//!
//! What is found is so, although each record is asked at another moment. Whoever looks waits all that time, so
//! everybody who is found waiting for them waits as well until the look is over, and so does whoever waits for those.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// How a request is refused that comes back to a record it is in. Hosts know it by this wherever it has been through: it ends
/// every component on its way (`run` in framework/host/src/shim.js.txt, `Call::asked` in framework/edge/src/runtime.rs).
pub const ROUND: &str = "[508] round: ";

/// "<kind>/<id>" of a record's name, and the scope before it where not all of these are of the same.
fn said(records: &[&str]) -> Vec<String> {
    let parts: Vec<(&str, &str)> = records.iter().map(|name| name.split_once('/').map_or(*name, |(_, rest)| rest).split_once('/').unwrap_or(("", name))).collect();
    let one = parts.iter().all(|(scope, _)| *scope == parts[0].0);
    parts.into_iter().map(|(scope, rest)| if one { rest.to_string() } else { format!("{scope}/{rest}") }).collect()
}

/// A request that is in these records, the outermost first, is about to ask this one. If it is in it: how it is refused.
pub fn round(records: &[&str], asks: &str) -> Option<String> {
    let from = records.iter().position(|name| *name == asks)?;
    let way = said(&records[from..]);
    Some(match way.as_slice() {
        [itself] => format!("{ROUND}{itself} asks itself"),
        [first, then @ ..] => format!("{ROUND}{first} asks {}, which asks {first}", then.join(", which asks ")),
        [] => unreachable!("it is in the record it asks"),
    })
}

/// An operation on a record that was asked for from within others, and has not begun.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct InLine {
    /// It is part of a change. Whoever only looks has done nothing yet that would have to be done again.
    pub changes: bool,
    /// Another one for each run of a request, by chance: so that it is not the same request that gives way each time.
    pub name: String,
    /// The records that its request is in, the outermost first, and last the one it waits for.
    pub records: Vec<String>,
}
impl InLine {
    fn at(&self) -> &str {
        self.records.last().map_or("", String::as_str)
    }
    fn is_in(&self) -> &[String] {
        &self.records[..self.records.len().saturating_sub(1)]
    }
}

/// What whoever looks for a ring does next.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Crossing {
    /// Ask these who waits there, and come back.
    Unseen { records: Vec<String> },
    /// There is one. `gives`: whoever looked is the one to give way. `way`: how it goes round.
    Ring { gives: bool, way: String },
    /// There is none.
    None,
}

/// Is whoever waits here waited for by whoever they wait for? `seen`: who waits at the records that were asked so far.
pub fn crossing(me: &InLine, seen: &BTreeMap<String, Vec<InLine>>) -> Crossing {
    // Everybody who waits for `me`, near or far, each with whom they wait for and in which record that one is.
    let mut all: Vec<(&InLine, Option<(usize, &str)>)> = vec![(me, None)];
    let (mut been, mut unseen, mut next) = (BTreeSet::new(), Vec::new(), 0);
    while let Some((one, _)) = all.get(next).copied() {
        for record in one.is_in().iter().filter(|record| been.insert(record.as_str())) {
            let Some(there) = seen.get(record) else {
                unseen.push(record.clone());
                continue;
            };
            for waits in there {
                all.push((waits, Some((next, record))));
                if waits.is_in().iter().any(|name| name == me.at()) {
                    return ring(me, &all);
                }
            }
        }
        next += 1;
    }
    if unseen.is_empty() { Crossing::None } else { Crossing::Unseen { records: unseen } }
}
/// The last of these waits for the one it came with, that one for the one before, and so on until `me`, who waits for the last.
fn ring(me: &InLine, all: &[(&InLine, Option<(usize, &str)>)]) -> Crossing {
    let (mut members, mut records, mut at) = (vec![me], vec![me.at()], all.len() - 1);
    while let (one, Some((for_whom, record))) = all[at] {
        members.push(one);
        records.push(record);
        at = for_whom;
    }
    // Whoever only looks gives way before one that changes something. All of them wait for another record.
    let gives = members.iter().min_by_key(|one| (one.changes, &one.name, one.at())).copied();
    let way = said(&records);
    let has: Vec<String> = (0..way.len()).map(|i| format!("one has {} and waits for {}", way[i], way[(i + 1) % way.len()])).collect();
    Crossing::Ring { gives: gives == Some(me), way: has.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(records: &[&str]) -> Vec<String> {
        records.iter().map(|record| format!("library/main/{record}")).collect()
    }

    #[test]
    fn a_request_that_comes_back_hears_how_it_went_round() {
        let says = |within: &[&str], asks: &str| {
            let within = names(within);
            round(&within.iter().map(String::as_str).collect::<Vec<_>>(), &names(&[asks])[0])
        };
        assert_eq!(says(&["loan/emma"], "loan/emma").unwrap(), "[508] round: loan/emma asks itself");
        assert_eq!(says(&["loan/emma", "reader/ada"], "loan/emma").unwrap(), "[508] round: loan/emma asks reader/ada, which asks loan/emma");
        assert_eq!(says(&["loan/emma", "reader/ada", "shelf/12/a"], "loan/emma").unwrap(), "[508] round: loan/emma asks reader/ada, which asks shelf/12/a, which asks loan/emma");
        // Only what goes round is said, not how it got there.
        assert_eq!(says(&["shelf/12", "loan/emma", "reader/ada"], "loan/emma").unwrap(), "[508] round: loan/emma asks reader/ada, which asks loan/emma");
        assert_eq!((says(&[], "loan/emma"), says(&["loan/emma", "reader/ada"], "loan/dune")), (None, None));
        // The same kind and id in another scope is another record.
        let (main, branch) = ("library/main/loan/emma", "library/branch/loan/emma");
        assert_eq!(round(&[main], branch), None);
        assert_eq!(round(&[main, branch], main).unwrap(), "[508] round: main/loan/emma asks branch/loan/emma, which asks main/loan/emma");
    }

    fn waits(name: &str, changes: bool, records: &[&str]) -> InLine {
        InLine { changes, name: name.into(), records: names(records) }
    }
    /// What a look comes to, and how many records were asked for it. Who waits where is what `all` says.
    fn looked(me: &InLine, all: &[InLine]) -> (Crossing, usize) {
        let mut seen = BTreeMap::new();
        loop {
            match crossing(me, &seen) {
                Crossing::Unseen { records } => {
                    assert!(!records.is_empty());
                    for record in records {
                        let there = all.iter().filter(|one| one.at() == record).cloned().collect();
                        assert!(seen.insert(record, there).is_none(), "nobody is asked twice");
                    }
                }
                over => return (over, seen.len()),
            }
        }
    }

    #[test]
    fn of_two_that_cross_one_gives_way_and_both_know_which() {
        let (a, b) = (waits("a", true, &["loan/emma", "reader/ada"]), waits("b", true, &["reader/ada", "loan/emma"]));
        let all = [a.clone(), b.clone(), waits("0", false, &["shelf/1", "reader/ada"])];
        assert_eq!(looked(&a, &all).0, Crossing::Ring { gives: true, way: "one has reader/ada and waits for loan/emma, one has loan/emma and waits for reader/ada".into() });
        assert_eq!(looked(&b, &all).0, Crossing::Ring { gives: false, way: "one has loan/emma and waits for reader/ada, one has reader/ada and waits for loan/emma".into() });
        // Whoever waits for them is in no ring, and only waits.
        assert_eq!(looked(&all[2], &all), (Crossing::None, 1));
        // One that only looks goes before one that changes something, whatever its name.
        let b = waits("b", false, &["reader/ada", "loan/emma"]);
        assert!(matches!(looked(&a, &[a.clone(), b.clone()]).0, Crossing::Ring { gives: false, .. }));
        assert!(matches!(looked(&b, &[a.clone(), b.clone()]).0, Crossing::Ring { gives: true, .. }));
    }

    #[test]
    fn whoever_waits_for_somebody_who_goes_on_is_in_no_ring() {
        // b has what a wants, and wants something that nobody who waits has.
        let (a, b) = (waits("a", true, &["loan/emma", "reader/ada"]), waits("b", true, &["reader/ada", "shelf/1"]));
        assert_eq!((looked(&a, &[a.clone(), b.clone()]).0, looked(&b, &[a.clone(), b.clone()]).0), (Crossing::None, Crossing::None));
    }

    /// Thousands of heaps of requests that are in records and wait for others. Whom each waits for is followed forwards, one after
    /// the other, which is another way than the one `crossing` takes: whoever comes back to themselves is in a ring.
    #[test]
    fn everybody_in_a_ring_finds_it_and_nobody_else_and_one_of_them_gives_way() {
        let mut seed = 7u64;
        let mut roll = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        };
        let (mut rings, mut free) = (0, 0);
        for _ in 0..20_000 {
            let (records, mut has) = (2 + roll(9), BTreeMap::new());
            // Each is in one to three records that nobody else is in, and waits for another one.
            let mut all: Vec<InLine> = Vec::new();
            for who in 0..1 + roll(8) {
                let mut mine: Vec<usize> = Vec::new();
                for _ in 0..1 + roll(3) {
                    let record = roll(records);
                    if !has.contains_key(&record) {
                        has.insert(record, who);
                        mine.push(record);
                    }
                }
                let wants = roll(records);
                if mine.is_empty() || mine.contains(&wants) {
                    mine.iter().for_each(|record| { has.remove(record); });
                    // (Nobody: so that the numbers of the others stay what they are.)
                    all.push(waits("", false, &["nothing/1"]));
                    continue;
                }
                mine.push(wants);
                all.push(waits(&format!("{:04}", roll(10_000)), roll(2) == 0, &mine.iter().map(|record| format!("book/{record}")).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>()));
            }
            let waits_for = |who: usize| has.get(&all[who].at().rsplit('/').next().unwrap().parse::<usize>().unwrap()).copied();
            for me in (0..all.len()).filter(|who| all[*who].records.len() > 1) {
                let (mut ring, mut at) = (vec![me], waits_for(me));
                while let Some(who) = at.filter(|who| *who != me && ring.len() <= all.len()) {
                    ring.push(who);
                    at = waits_for(who);
                }
                let is_in_one = at == Some(me);
                match looked(&all[me], &all).0 {
                    Crossing::Ring { gives, way } => {
                        assert!(is_in_one, "{me} of {all:?}: {way}");
                        assert_eq!(way.matches("one has").count(), ring.len());
                        // Of all in the ring exactly one gives way, and it is one that only looks if there is any.
                        let give: Vec<usize> = ring.iter().copied().filter(|who| matches!(looked(&all[*who], &all).0, Crossing::Ring { gives: true, .. })).collect();
                        assert_eq!((give.len(), give[0] == me), (1, gives), "{all:?}");
                        assert!(!all[give[0]].changes || ring.iter().all(|who| all[*who].changes));
                        rings += 1;
                    }
                    Crossing::None => { assert!(!is_in_one, "{me} of {all:?}"); free += 1; }
                    Crossing::Unseen { .. } => unreachable!(),
                }
            }
        }
        assert!(rings > 5_000 && free > 5_000, "{rings} in a ring, {free} not");
    }
}
