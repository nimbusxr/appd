//! How long answers took (ADR 82).
//!
//! Whoever answers a request measures it: the origin's host, or an enrolled node by itself. The
//! time falls into one of a few steps, the same everywhere and always, so what one process
//! measured and what another did can be added up, and "how many within a second" is exact. A
//! host gathers what it answered by the minute (`gathered`) and hands it over now and then. It
//! is kept by the minute, by the hour and by the day at once (`spread`), each for as long as
//! anybody looks at it that closely, so that a month is read as days (`cover`).
//!
//! appd has no word for a promise that something is quick, or for how much of one is left. Those
//! are an application's, and it works them out from these numbers.
use std::collections::BTreeMap;

use appd_engine::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::counts::Counted;

/// The steps of an answer's time, in milliseconds. What took longer than the last is beyond all.
/// What is kept is how many fell into each, in this order: they can be added to at the end, and
/// never changed.
pub const STEPS: [u64; 13] = [10, 20, 50, 100, 200, 300, 500, 1000, 2000, 3000, 5000, 10_000, 30_000];
/// The steps of how long something took to arrive that was done with no connection: 1, 5 and 15
/// minutes, 1, 4 and 12 hours, 1 and 7 days.
pub const LATE: [u64; 8] = [60_000, 300_000, 900_000, 3_600_000, 14_400_000, 43_200_000, 86_400_000, 604_800_000];

const MINUTE_MS: u64 = 60_000;
const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;
/// How closely it is kept, and for how long, in minutes: by the minute for 6 hours, by the hour
/// for 35 days, by the day for 400.
const KEPT: [(u64, u64); 3] = [(1, 6 * HOUR), (HOUR, 35 * DAY), (DAY, 400 * DAY)];
/// A node may be away for a month, and what it did before that is not added any more.
pub const NODE_MS: u64 = 30 * DAY * MINUTE_MS;
/// Where a node answered, beside the regions of the origin.
pub const NODES: &str = "nodes";

/// One request that was answered.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Measured {
    /// When.
    pub at: u64,
    /// The component that served it, and what the request was given of what is split.
    pub counted: Counted,
    /// The address as its manifest writes it: "GET /notes/:id".
    pub address: String,
    /// Where it was answered: a region of the origin, or [`NODES`].
    pub place: String,
    pub status: u16,
    /// How long that took whoever asked. For what was done with no connection (`late`), how long
    /// it took to arrive.
    pub ms: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub late: bool,
}

/// How many fell into each step, for one address: of those that were answered, refused and
/// failed, and of those that arrived late ([`LATE`]). The steps at the end with none are left out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Fell {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub answered: Vec<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub late: Vec<u64>,
}

/// What one component answered in one stretch of time at one place, by address. As with counts,
/// there is a row for all of it (`split` is empty) and one more for each side of what is split.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Row {
    /// How long the stretch is, in minutes (1, 60 or 1440), and the minute it begins with.
    pub span: u64,
    pub minute: u64,
    pub by: String,
    pub version: String,
    pub split: String,
    pub arm: String,
    pub place: String,
    pub what: BTreeMap<String, Fell>,
}
type Which = (u64, u64, String, String, String, String, String);

fn put(into: &mut Vec<u64>, step: usize, n: u64) {
    if into.len() <= step {
        into.resize(step + 1, 0);
    }
    into[step] = into[step].saturating_add(n);
}
fn join(mine: &mut Fell, theirs: &Fell) {
    for (into, from) in [(&mut mine.answered, &theirs.answered), (&mut mine.refused, &theirs.refused), (&mut mine.failed, &theirs.failed), (&mut mine.late, &theirs.late)] {
        for (step, n) in from.iter().enumerate().filter(|(_, n)| **n > 0) {
            put(into, step, *n);
        }
    }
}
fn step(steps: &[u64], ms: u64) -> usize {
    steps.iter().position(|step| ms <= *step).unwrap_or(steps.len())
}

/// Rows, each there once.
#[derive(Default)]
struct Sum(BTreeMap<Which, BTreeMap<String, Fell>>);
impl Sum {
    fn at(&mut self, row: &Row, span: u64, minute: u64) -> &mut BTreeMap<String, Fell> {
        self.0.entry((span, minute, row.by.clone(), row.version.clone(), row.split.clone(), row.arm.clone(), row.place.clone())).or_default()
    }
    fn add(&mut self, row: &Row, span: u64, minute: u64) {
        let into = self.at(row, span, minute);
        for (address, fell) in &row.what {
            join(into.entry(address.clone()).or_default(), fell);
        }
    }
    fn rows(self) -> Vec<Row> {
        self.0.into_iter().map(|((span, minute, by, version, split, arm, place), what)| Row { span, minute, by, version, split, arm, place, what }).collect()
    }
}

/// These rows, and what was measured since, added up: one row for each component, minute, place
/// and side.
pub fn gathered(rows: &[Row], measured: &[Measured]) -> Vec<Row> {
    let mut sum = Sum::default();
    for row in rows {
        sum.add(row, row.span, row.minute);
    }
    for one in measured {
        let mut fell = Fell::default();
        match one.status {
            _ if one.late => put(&mut fell.late, step(&LATE, one.ms), 1),
            ..400 => put(&mut fell.answered, step(&STEPS, one.ms), 1),
            400..500 => put(&mut fell.refused, step(&STEPS, one.ms), 1),
            _ => put(&mut fell.failed, step(&STEPS, one.ms), 1),
        }
        let sides = one.counted.arms.iter().map(|(split, arm)| (split.as_str(), arm.as_str()));
        for (split, arm) in [("", "")].into_iter().chain(sides) {
            let row = Row { by: one.counted.by.clone(), version: one.counted.version.clone(), split: split.into(), arm: arm.into(), place: one.place.clone(), ..Row::default() };
            join(sum.at(&row, 1, one.at / MINUTE_MS).entry(one.address.clone()).or_default(), &fell);
        }
    }
    sum.rows()
}

/// Since which minute it is kept by stretches of this length. Always where a longer one begins,
/// so that what is no longer kept closely is there whole in the next.
pub fn since(span: u64, now: u64) -> u64 {
    let (at, longer) = KEPT.iter().enumerate().find(|(_, (s, _))| *s == span).map_or((KEPT.len() - 1, DAY), |(i, _)| (i, KEPT.get(i + 1).map_or(DAY, |(s, _)| *s)));
    let minute = (now / MINUTE_MS).saturating_sub(KEPT[at].1);
    minute - minute % longer
}

/// Rows as they are kept, each by the minute, the hour and the day it belongs to, and which of
/// those kept already are over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Spread {
    pub rows: Vec<Row>,
    pub over: Vec<Over>,
}
/// Those of this length that begin before this minute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Over {
    pub span: u64,
    pub before: u64,
}
pub fn spread(rows: &[Row], now: u64) -> Spread {
    let mut sum = Sum::default();
    for row in rows {
        for (span, _) in KEPT.iter().filter(|(span, _)| *span >= row.span.max(1)) {
            let minute = row.minute - row.minute % span;
            if minute >= since(*span, now) {
                sum.add(row, *span, minute);
            }
        }
    }
    Spread { rows: sum.rows(), over: KEPT.iter().map(|(span, _)| Over { span: *span, before: since(*span, now) }).collect() }
}

/// A node's own rows while it cannot hand them over: the origin will not look at a minute that is
/// hours ago, so from then on they are kept by the hour.
pub fn settled(rows: &[Row], now: u64) -> Vec<Row> {
    let mut sum = Sum::default();
    for row in rows {
        let span = if row.span <= 1 && row.minute < since(1, now) { HOUR } else { row.span.max(1) };
        sum.add(row, span, row.minute - row.minute % span);
    }
    sum.rows()
}

/// Rows of one length to read: from this minute up to, and without, that one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Piece {
    pub span: u64,
    pub from: u64,
    pub until: u64,
}
/// What to read for a stretch of time: the longest rows that fit into it, and no longer than
/// `most` minutes. Long ago only long ones are left, and one that is partly in it is all in it.
pub fn cover(from: u64, until: u64, most: Option<u64>, now: u64) -> Vec<Piece> {
    let least = |minute: u64| if minute < since(HOUR, now) { DAY } else if minute < since(1, now) { HOUR } else { 1 };
    let (last, first) = (until.min(now) / MINUTE_MS, (from / MINUTE_MS).max(since(DAY, now)));
    let (mut at, end, most) = (first - first % least(first), last + 1, most.unwrap_or(DAY));
    let mut pieces: Vec<Piece> = Vec::new();
    while at < end {
        let least = least(at);
        let span = [DAY, HOUR, 1].into_iter().find(|span| at % span == 0 && (*span == least || (*span > least && *span <= most && at + span <= end))).unwrap_or(least);
        match pieces.last_mut().filter(|piece| piece.span == span) {
            Some(piece) => piece.until = at + span,
            None => pieces.push(Piece { span, from: at, until: at + span }),
        }
        at += span;
    }
    pieces
}

/// How many there were, and how many of them within each step (or within the one asked for), by
/// its milliseconds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Waited {
    pub total: u64,
    pub within: BTreeMap<String, u64>,
}
/// By how it ended. What there was none of is left out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Took {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub answered: Option<Waited>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refused: Option<Waited>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failed: Option<Waited>,
    /// What was done with no connection, by how long it took to arrive.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub late: Option<Waited>,
}
/// What one component answered: all of it, and by version, address, place and side. `when`: and
/// in each step of time that was asked for, by when it begins.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Times {
    #[serde(flatten)]
    pub all: Took,
    pub versions: BTreeMap<String, Took>,
    pub addresses: BTreeMap<String, Took>,
    pub places: BTreeMap<String, Took>,
    pub arms: BTreeMap<String, BTreeMap<String, Took>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub when: Option<BTreeMap<u64, Took>>,
}

/// Is this a time appd can say how many were within? Between two steps it would be a guess.
pub fn limit(within: Option<u64>) -> Result<(), String> {
    match within {
        Some(ms) if !STEPS.contains(&ms) => Err(format!("how many were answered within {ms} ms is not known: times are kept in steps, and it is known for {} ms", STEPS.map(|s| s.to_string()).join(", "))),
        _ => Ok(()),
    }
}

fn took(fell: &Fell, within: Option<u64>) -> Took {
    let waited = |steps: &[u64], fell: &[u64], only: Option<u64>| {
        let total: u64 = fell.iter().sum();
        let mut so_far = 0;
        let mut within = BTreeMap::new();
        for (i, step) in steps.iter().enumerate() {
            so_far += fell.get(i).copied().unwrap_or(0);
            if only.is_none_or(|only| only == *step) {
                within.insert(step.to_string(), so_far);
            }
        }
        (total > 0).then_some(Waited { total, within })
    };
    Took { answered: waited(&STEPS, &fell.answered, within), refused: waited(&STEPS, &fell.refused, within), failed: waited(&STEPS, &fell.failed, within), late: waited(&LATE, &fell.late, None) }
}

/// Rows of a stretch of time without when they were, or only which `step` minutes they were in
/// (and then all of a component together). What was summed is summed again with more, so that no
/// more than some of them have to be read at once. `look`: the components whoever asks may look
/// at, if that is not all of them. Nothing is said of any other, also not that a number is split
/// by one. Where only longer stretches are left than a step, one is said for all of its time.
pub fn summed(rows: &[Row], step: Option<u64>, look: Option<&[String]>) -> Vec<Row> {
    let sees = |entry: &str| look.is_none_or(|look| crate::steer::sees(look, entry));
    let mut sum = Sum::default();
    for row in rows.iter().filter(|row| sees(&row.by) && (row.split.is_empty() || (step.is_none() && sees(&row.split)))) {
        match step.map(|step| step.max(1)) {
            None => sum.add(row, 0, 0),
            Some(step) => {
                let of = Row { by: row.by.clone(), ..Row::default() };
                let slot = sum.at(&of, 0, row.minute - row.minute % step).entry(String::new()).or_default();
                row.what.values().for_each(|fell| join(slot, fell));
            }
        }
    }
    sum.rows()
}

/// What was summed, as whoever asks is shown it: for each component, by its entry. `steps`: the
/// same, summed step by step.
pub fn shown(rows: &[Row], steps: Option<&[Row]>, within: Option<u64>) -> BTreeMap<String, Times> {
    #[derive(Default)]
    struct Adding {
        all: Fell,
        versions: BTreeMap<String, Fell>,
        addresses: BTreeMap<String, Fell>,
        places: BTreeMap<String, Fell>,
        arms: BTreeMap<String, BTreeMap<String, Fell>>,
        when: BTreeMap<u64, Fell>,
    }
    let mut out: BTreeMap<&str, Adding> = BTreeMap::new();
    for row in rows {
        let one = out.entry(&row.by).or_default();
        for (address, fell) in &row.what {
            if row.split.is_empty() {
                for into in [&mut one.all, one.versions.entry(row.version.clone()).or_default(), one.addresses.entry(address.clone()).or_default(), one.places.entry(row.place.clone()).or_default()] {
                    join(into, fell);
                }
            } else {
                join(one.arms.entry(row.split.clone()).or_default().entry(row.arm.clone()).or_default(), fell);
            }
        }
    }
    for row in steps.into_iter().flatten() {
        let slot = out.entry(&row.by).or_default().when.entry(row.minute * MINUTE_MS).or_default();
        row.what.values().for_each(|fell| join(slot, fell));
    }
    let each = |by: BTreeMap<String, Fell>| by.into_iter().map(|(name, fell)| (name, took(&fell, within))).collect::<BTreeMap<_, _>>();
    let when = |when: BTreeMap<u64, Fell>| steps.map(|_| when.into_iter().map(|(at, fell)| (at, took(&fell, within))).collect());
    out.into_iter().map(|(by, one)| (by.to_string(), Times { all: took(&one.all, within), versions: each(one.versions), addresses: each(one.addresses), places: each(one.places), arms: one.arms.into_iter().map(|(split, arms)| (split, each(arms))).collect(), when: when(one.when) })).collect()
}

/// What an enrolled node measured while it answered by itself, as it hands it over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Handed {
    /// Whoever numbers them: the node, and the storage it numbers them in.
    pub who: String,
    pub n: u64,
    pub rows: Vec<Row>,
}
/// How many rows are handed over at once.
pub const AT_ONCE: usize = 2000;

/// Read it. A node says what it answered itself, in the scopes it was enrolled for, and no more:
/// how late something arrived is the origin's to say, and so is what a region did.
pub fn handed(said: &Json, node: &str, scopes: &[String], now: u64) -> Option<Handed> {
    let plain = |s: &str, longest: usize| s.len() <= longest && s.chars().all(|c| c == ' ' || c.is_ascii_graphic());
    let (who, n) = (said["as"].as_str().filter(|who| !who.is_empty() && plain(who, 64))?, said["n"].as_u64()?);
    let (minute, oldest) = (now / MINUTE_MS, now.saturating_sub(NODE_MS) / MINUTE_MS);
    let mut sum = Sum::default();
    for said in said["rows"].as_array()?.iter().take(AT_ONCE) {
        let Ok(mut row) = serde_json::from_value::<Row>(said.clone()) else { continue };
        let named = [&row.by, &row.version, &row.split, &row.arm].into_iter().all(|name| plain(name, 200)) && row.what.keys().all(|address| plain(address, 200));
        let its = row.by.split_once('/').is_some_and(|(scope, _)| scopes.iter().any(|mine| mine == scope));
        if !named || !its || ![1, HOUR].contains(&row.span) || row.minute < oldest || row.what.len() > 200 {
            continue;
        }
        row.minute = row.minute.min(minute - minute % row.span);
        row.place = NODES.into();
        for fell in row.what.values_mut() {
            fell.late.clear();
            for steps in [&mut fell.answered, &mut fell.refused, &mut fell.failed] {
                steps.truncate(STEPS.len() + 1);
                // (More than a machine can do in an hour is a mistake, and would drown the rest.)
                steps.iter_mut().for_each(|n| *n = (*n).min(10_000_000));
            }
        }
        sum.add(&row, row.span, row.minute);
    }
    Some(Handed { who: format!("{node}/{who}"), n, rows: sum.rows() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: u64 = 1_800_000_000_000;

    fn one(ms: u64, status: u16) -> Measured {
        Measured { at: NOW, counted: Counted { by: "main/orders".into(), version: "1.0.0".into(), arms: BTreeMap::new() }, address: "GET /orders/:id".into(), place: "east".into(), status, ms, late: false }
    }
    fn within(took: &Option<Waited>, ms: u64) -> u64 {
        took.as_ref().map_or(0, |w| w.within[&ms.to_string()])
    }

    #[test]
    fn a_time_that_is_a_step_is_within_it_and_one_more_is_not() {
        let rows = gathered(&[], &[one(1000, 200), one(1001, 200), one(0, 200), one(40_000, 200)]);
        let all = &shown(&rows, None, None)["main/orders"].all;
        assert_eq!((all.answered.as_ref().unwrap().total, within(&all.answered, 10), within(&all.answered, 500), within(&all.answered, 1000), within(&all.answered, 2000), within(&all.answered, 30_000)), (4, 1, 1, 2, 3, 3));
        assert_eq!(all.refused, None, "there was none");
    }

    #[test]
    fn what_was_refused_and_what_failed_have_times_of_their_own() {
        let all = &shown(&gathered(&[], &[one(5, 200), one(5, 409), one(700, 503), one(5, 404)]), None, Some(100))["main/orders"].all;
        assert_eq!((all.answered.as_ref().unwrap().total, all.refused.as_ref().unwrap().total, all.failed.as_ref().unwrap().total), (1, 2, 1));
        assert_eq!((within(&all.refused, 100), within(&all.failed, 100)), (2, 0));
        assert_eq!(all.failed.as_ref().unwrap().within.len(), 1, "only the limit that was asked for");
    }

    #[test]
    fn a_limit_between_two_steps_is_not_guessed() {
        assert!(limit(None).is_ok() && limit(Some(1000)).is_ok());
        assert!(limit(Some(1500)).unwrap_err().contains("1000, 2000"));
    }

    #[test]
    fn whoever_measured_and_in_whatever_order_it_adds_up_to_the_same() {
        let all: Vec<Measured> = (0..60).map(|i| Measured { place: if i % 3 == 0 { "west" } else { "east" }.into(), at: NOW + i * 7_000, ..one(i * 37, if i % 7 == 0 { 500 } else { 200 }) }).collect();
        let at_once = gathered(&[], &all);
        let (a, b) = (gathered(&[], &all[..20]), gathered(&[], &all[20..]));
        assert_eq!(gathered(&[b.clone(), a.clone()].concat(), &[]), at_once);
        assert_eq!(gathered(&a, &all[20..]), at_once);
        assert_eq!(shown(&at_once, None, None)["main/orders"].places["west"].answered.as_ref().unwrap().total + shown(&at_once, None, None)["main/orders"].places["east"].answered.as_ref().unwrap().total, 51);
    }

    #[test]
    fn each_side_of_what_is_split_has_its_own_and_all_of_it_is_there_once() {
        let given = |arm: &str, ms: u64| Measured { counted: Counted { arms: [("main/news".to_string(), arm.to_string())].into(), ..one(ms, 200).counted }, ..one(ms, 200) };
        let rows = gathered(&[], &[given("main/news@1.0.0", 5), given("main/news~next@2.0.0", 900), given("main/news~next@2.0.0", 900)]);
        let times = &shown(&rows, None, None)["main/orders"];
        assert_eq!(times.all.answered.as_ref().unwrap().total, 3);
        assert_eq!((within(&times.arms["main/news"]["main/news@1.0.0"].answered, 100), within(&times.arms["main/news"]["main/news~next@2.0.0"].answered, 100)), (1, 0));
        let (orders, both) = (vec!["main/orders".to_string()], vec!["main/orders".to_string(), "main/news".to_string()]);
        let seen = |look: &[String]| shown(&summed(&rows, None, Some(look)), Some(&summed(&rows, Some(5), Some(look))), None);
        assert!(seen(&orders)["main/orders"].arms.is_empty(), "not even that it is split by one they may not look at");
        assert_eq!((seen(&both)["main/orders"].arms.len(), seen(&both)["main/orders"].when.as_ref().unwrap().len()), (1, 1));
        assert!(seen(&["main/news".to_string()]).is_empty());
    }

    /// Rows as an object of the origin keeps them: spread, and those that are over gone.
    fn keep(kept: Vec<Row>, more: &[Row], now: u64) -> Vec<Row> {
        let Spread { rows, over } = spread(more, now);
        gathered(&[kept, rows].concat(), &[]).into_iter().filter(|row| over.iter().all(|o| o.span != row.span || row.minute >= o.before)).collect()
    }
    fn read(kept: &[Row], from: u64, until: u64, most: Option<u64>, now: u64) -> Vec<Row> {
        cover(from, until, most, now).iter().flat_map(|p| kept.iter().filter(move |row| row.span == p.span && row.minute >= p.from && row.minute < p.until).cloned()).collect()
    }
    const HOUR_MS: u64 = 3_600_000;

    #[test]
    fn everything_is_read_once_whichever_way_it_is_kept_by_then() {
        // One every 10 minutes for 60 days, each handed over when it happened.
        let (mut kept, start, every) = (Vec::new(), NOW - 60 * 24 * HOUR_MS, 10 * MINUTE_MS);
        let mut at = start;
        while at <= NOW {
            kept = if (at - start) % (12 * HOUR_MS) == 0 || at > NOW - 8 * HOUR_MS { keep(kept, &gathered(&[], &[Measured { at, ..one(5, 200) }]), at) } else { gathered(&[kept, spread(&gathered(&[], &[Measured { at, ..one(5, 200) }]), at).rows].concat(), &[]) };
            at += every;
        }
        let count = |from: u64, most: Option<u64>| shown(&read(&kept, from, NOW, most, NOW), None, None)["main/orders"].all.answered.as_ref().unwrap().total;
        assert_eq!(count(NOW - HOUR_MS, None), 7, "the last hour, by the minute");
        assert_eq!(count(start - 9 * 24 * HOUR_MS, None), 60 * 144 + 1, "all of it");
        assert_eq!(count(start - 9 * 24 * HOUR_MS, Some(1)), 60 * 144 + 1, "and as closely as it is still there");
        // Three days by the hour: from the start of the hour it begins in, which is kept whole.
        let by_the_hour = count(NOW - 72 * HOUR_MS, None);
        assert!((432..=438).contains(&by_the_hour), "{by_the_hour}");
        assert!(kept.iter().filter(|row| row.span == 1).count() <= 7 * 6 + 1 && kept.iter().filter(|row| row.span == 60).count() <= 36 * 24 + 1);
    }

    #[test]
    fn a_month_is_read_as_days_and_what_is_asked_step_by_step_no_longer_than_a_step() {
        let pieces = cover(NOW - 28 * 24 * HOUR_MS, NOW, None, NOW);
        let read: u64 = pieces.iter().map(|p| (p.until - p.from) / p.span).sum();
        assert!(read < 28 + 24 + 24 + 60, "{read} rows of a component");
        assert!(pieces.windows(2).all(|two| two[0].until == two[1].from), "nothing twice, and nothing left out");
        assert!(cover(NOW - 28 * 24 * HOUR_MS, NOW, Some(60), NOW).iter().all(|p| p.span <= 60));
        assert!(cover(NOW - 200 * 24 * HOUR_MS, NOW, Some(60), NOW).iter().any(|p| p.span == DAY), "that long ago there are only days");
        assert!(cover(NOW + HOUR_MS, NOW + 2 * HOUR_MS, None, NOW).is_empty());
    }

    #[test]
    fn step_by_step_it_is_said_for_when_each_step_begins() {
        let rows = gathered(&[], &[Measured { at: NOW, ..one(5, 200) }, Measured { at: NOW + 4 * MINUTE_MS, ..one(5, 500) }, Measured { at: NOW + 5 * MINUTE_MS, ..one(5, 200) }]);
        let steps = rows.iter().fold(Vec::new(), |sum, row| summed(&[sum, vec![row.clone()]].concat(), Some(5), None));
        assert_eq!(steps, summed(&rows, Some(5), None), "some at a time, or all at once");
        let when = shown(&[], Some(&steps), Some(10))["main/orders"].when.clone().unwrap();
        assert_eq!(when.keys().copied().collect::<Vec<_>>(), [NOW, NOW + 5 * MINUTE_MS]);
        assert_eq!((when[&NOW].answered.as_ref().unwrap().total, when[&NOW].failed.as_ref().unwrap().total), (1, 1));
    }

    #[test]
    fn late_work_is_kept_by_how_long_it_took_to_arrive_and_was_not_waited_for() {
        let late = |ms: u64| Measured { late: true, ..one(ms, 200) };
        let all = &shown(&gathered(&[], &[late(299_000), late(301_000), late(9 * 86_400_000)]), None, Some(1000))["main/orders"].all;
        assert_eq!(all.answered, None);
        assert_eq!((all.late.as_ref().unwrap().total, within(&all.late, 60_000), within(&all.late, 300_000), within(&all.late, 900_000), within(&all.late, 604_800_000)), (3, 0, 1, 2, 2));
    }

    #[test]
    fn a_node_keeps_what_is_hours_ago_by_the_hour() {
        let rows = settled(&gathered(&[], &[one(5, 200), Measured { at: NOW - 9 * HOUR_MS, ..one(5, 200) }, Measured { at: NOW - 9 * HOUR_MS + MINUTE_MS, ..one(5, 200) }]), NOW);
        assert_eq!(rows.iter().map(|row| row.span).collect::<Vec<_>>(), [1, 60]);
        let spread = spread(&rows, NOW).rows;
        assert_eq!(spread.iter().filter(|row| row.span == 1).count(), 1);
        let days: u64 = spread.iter().filter(|row| row.span == DAY).flat_map(|row| row.what.values()).flat_map(|fell| &fell.answered).sum();
        assert_eq!(days, 3);
    }

    #[test]
    fn a_node_says_what_it_answered_itself_and_no_more() {
        let rows = json!(gathered(&[], &[one(5, 200)]));
        let said = |rows: &Json| json!({ "as": "s1", "n": 4, "rows": rows });
        let good = handed(&said(&rows), "key", &["main".into()], NOW).unwrap();
        assert_eq!((good.who.as_str(), good.n, good.rows.len(), good.rows[0].place.as_str()), ("key/s1", 4, 1, NODES), "it is no region, whatever it says");
        assert!(handed(&said(&rows), "key", &["other".into()], NOW).unwrap().rows.is_empty(), "of a scope it was not enrolled for");
        assert!(handed(&json!({ "n": 4, "rows": rows }), "key", &["main".into()], NOW).is_none(), "nobody numbered it");
        let with = |change: &dyn Fn(&mut Json)| { let mut rows = rows.clone(); change(&mut rows[0]); handed(&said(&rows), "key", &["main".into()], NOW).unwrap().rows };
        assert_eq!(with(&|row| row["minute"] = json!(NOW / MINUTE_MS + 500))[0].minute, NOW / MINUTE_MS, "not later than now");
        assert!(with(&|row| row["minute"] = json!(NOW / MINUTE_MS - 31 * DAY)).is_empty(), "nor longer ago than a node may be away");
        assert!(with(&|row| row["span"] = json!(7)).is_empty());
        assert!(with(&|row| row["by"] = json!("main/or\nders")).is_empty());
        let odd = with(&|row| row["what"] = json!({ "GET /x": { "answered": vec![u64::MAX; 40], "late": [9] } }));
        assert_eq!((odd[0].what["GET /x"].answered.len(), odd[0].what["GET /x"].answered[0], odd[0].what["GET /x"].late.len()), (14, 10_000_000, 0));
    }
}
