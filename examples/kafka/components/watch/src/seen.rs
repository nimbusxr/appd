//! What is kept of a cluster, and what one more look changes about it. Nothing here asks anybody for anything.
//!
//! Kafka says how things are, and nothing of how they were. So whether a group stands still, how fast it reads and since when it is behind is known only to
//! whoever looked before, and wrote it down. It is written every minute, so only that is kept which the next look needs or a screen shows: of each topic and each group how far it
//! was altogether, and single partitions only where a group is more than a minute behind.
//!
//! What is another at every look is in one row for all (`numbers`). What seldom changes has a row for each topic and each group (`topic <name>`, `group <name>`), which is then not written again.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const MINUTE: i64 = 60_000;
/// The lag of a group is kept as it was every five minutes, for six hours.
pub const SLICE_MS: i64 = 300_000;
pub const SLICES: i64 = 72;
/// The time of so many messages is looked up for one look, at most: it has to be over before the next one.
const LOOKED_UP: usize = 60;

/// One look at a cluster.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Look { pub at: i64, pub topics: BTreeMap<String, TopicSeen>, pub groups: BTreeMap<String, GroupSeen>, /** Some brokers did not answer: of the groups they look after nothing is known this time. */ pub partly: bool,
    /// The connectors that have failed, by the Kafka Connect they are in, each with what there is to say of it. (One that did not answer is not named.)
    pub connects: BTreeMap<String, BTreeMap<String, String>> }
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TopicSeen {
    /// How far its partitions go, added up. None: one of them has nobody who could say.
    pub sum: Option<i64>,
    /// Is there anything in it?
    pub any: bool,
    /// How long messages stay, if time decides that. Said only of topics that somebody has not read to the end.
    pub keep: Option<i64>,
    /// So many partitions, so many of them with no leader, and so many with fewer copies up to date than they should have.
    pub of: usize, pub offline: usize, pub short: usize,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GroupSeen {
    pub kind: String, pub state: String, pub members: usize, /** Who they are, as one number. */ pub who: u64,
    /// How far it is in all it reads, added up, and in how many partitions that is.
    pub sum: i64, pub partitions: usize,
    pub topics: BTreeMap<String, Unread>,
}
/// What of a topic a group has yet to read.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Unread {
    pub lag: Option<i64>,
    /// About how long ago the first unread message came in, where all of them came in during the last minute.
    pub near: i64,
    /// Where it has not read what was there a minute ago: from which offset it goes on, and how many it has yet to read.
    pub late: BTreeMap<i64, (i64, i64)>,
    /// So many were deleted before it read them.
    pub lost: i64,
}

/// All that is kept, but for the lag of the last hours.
#[derive(Default, Clone)]
pub struct Kept { pub now: Now, pub topics: BTreeMap<String, Topic>, pub groups: BTreeMap<String, Group>, /** Which connectors have failed, since when, and what there is to say of it. */ pub connects: BTreeMap<String, BTreeMap<String, (i64, String)>> }
/// When the last look was, the one before it, and the first of all.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Now { pub at: i64, pub before: i64, pub since: i64 }
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Topic {
    /// How far it goes, and when the last one came in, to the minute (if none did since somebody looks: the time that the newest one has). In `numbers` while something comes in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
    /// How many came in between the last two looks.
    #[serde(skip)]
    pub more: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep: Option<i64>,
    pub of: usize,
    /// How many partitions, and since when.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offline: Option<(usize, i64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<(usize, i64)>,
}
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Group {
    pub kind: String, pub state: String, /** Since when it is in this state. */ pub since: i64, pub members: usize,
    pub who: u64, /** How often it was others who are in it, since it stands somewhere. */ pub restarts: u32,
    pub partitions: usize,
    pub topics: BTreeMap<String, Reads>,
    /// How far it is altogether, how many it read between the last two looks, and about how long ago the first unread message came in where it is less than a minute behind.
    #[serde(skip)]
    pub sum: i64,
    #[serde(skip)]
    pub read: Option<i64>,
    #[serde(skip)]
    pub near: i64,
}
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Reads {
    #[serde(skip)]
    pub lag: Option<i64>,
    #[serde(skip_serializing_if = "zero")]
    pub lost: i64,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub late: BTreeMap<i64, Late>,
}
fn zero(n: &i64) -> bool { *n == 0 }
/// A partition where a group is more than a minute behind. There may be many, so they are written without the names.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(from = "(i64, i64, i64, Option<i64>, Option<i64>)", into = "(i64, i64, i64, Option<i64>, Option<i64>)")]
pub struct Late {
    /// From where it goes on, and how many it read since the look before.
    pub at: i64, pub read: i64,
    /// Since when it is behind, and since when it has not moved.
    pub since: i64, pub stands: Option<i64>,
    /// The time of the first message it has not read.
    pub time: Option<i64>,
}
impl From<(i64, i64, i64, Option<i64>, Option<i64>)> for Late { fn from((at, read, since, stands, time): (i64, i64, i64, Option<i64>, Option<i64>)) -> Late { Late { at, read, since, stands, time } } }
impl From<Late> for (i64, i64, i64, Option<i64>, Option<i64>) { fn from(l: Late) -> Self { (l.at, l.read, l.since, l.stands, l.time) } }

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Numbers {
    /// How far each topic goes and how many came in, where some did.
    topics: BTreeMap<String, (i64, i64)>,
    /// `sum`, `read` and `near` of each group, and the lag in each of its topics, in the order of their names.
    groups: BTreeMap<String, (i64, Option<i64>, i64, Vec<Option<i64>>)>,
}
pub type Rows = BTreeMap<String, Value>;

/// What Kafka has to be asked besides: when the newest message of these topics came in, and of when these messages are (topic, partition, offset).
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Wanted { pub last: Vec<String>, pub first: Vec<(String, i64, i64)> }
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Told { pub last: BTreeMap<String, i64>, pub first: Vec<(String, i64, i64, i64)> }

impl Kept {
    /// As it is written down, by the names of the rows.
    pub fn rows(&self) -> Rows {
        let (mut rows, mut numbers) = (Rows::from([("now".into(), json!(self.now))]), Numbers::default());
        for (name, topic) in &self.topics {
            let mut topic = topic.clone();
            if let (Some(sum), Some(more @ 1..)) = (topic.sum, topic.more) { numbers.topics.insert(name.clone(), (sum, more)); (topic.sum, topic.last) = (None, None); }
            rows.insert(format!("topic {name}"), json!(topic));
        }
        for (name, group) in &self.groups {
            numbers.groups.insert(name.clone(), (group.sum, group.read, group.near, group.topics.values().map(|reads| reads.lag).collect()));
            rows.insert(format!("group {name}"), json!(group));
        }
        rows.insert("numbers".into(), json!(numbers));
        if !self.connects.is_empty() { rows.insert("connects".into(), json!(self.connects)); }
        rows
    }
    /// Another release may have written something of it in another way. Then all of it begins anew, also since when somebody looks: or a group that stands still since yesterday would be said to do so
    /// since this release.
    pub fn of(rows: &Rows) -> Kept { Kept::read(rows).unwrap_or_default() }
    fn read(rows: &Rows) -> serde_json::Result<Kept> {
        fn read<T: serde::de::DeserializeOwned + Default>(row: Option<&Value>) -> serde_json::Result<T> { row.map_or(Ok(T::default()), |row| serde_json::from_value(row.clone())) }
        let (now, numbers): (Now, Numbers) = (read(rows.get("now"))?, read(rows.get("numbers"))?);
        let mut kept = Kept { now, connects: read(rows.get("connects"))?, ..Default::default() };
        for (at, row) in rows {
            if let Some(name) = at.strip_prefix("topic ") {
                let mut topic: Topic = read(Some(row))?;
                topic.more = topic.sum.map(|_| 0);
                if let Some((sum, more)) = numbers.topics.get(name) { (topic.sum, topic.more, topic.last) = (Some(*sum), Some(*more), Some(kept.now.at)); }
                kept.topics.insert(name.into(), topic);
            } else if let Some(name) = at.strip_prefix("group ") {
                let mut group: Group = read(Some(row))?;
                if let Some((sum, read, near, lags)) = numbers.groups.get(name) {
                    (group.sum, group.read, group.near) = (*sum, *read, *near);
                    for (reads, lag) in group.topics.values_mut().zip(lags) { reads.lag = *lag; }
                }
                kept.groups.insert(name.into(), group);
            }
        }
        Ok(kept)
    }

    /// One more look. What is no longer there goes.
    pub fn add(&mut self, look: Look) -> Wanted {
        let before = self.now.at;
        self.now = Now { at: look.at, before, since: if self.now.since == 0 { look.at } else { self.now.since } };
        let lasts = |now: usize, was: Option<(usize, i64)>| (now > 0).then(|| (now, was.map_or(look.at, |(_, since)| since)));
        let (was_topics, was_groups) = (std::mem::take(&mut self.topics), std::mem::take(&mut self.groups));
        let (mut wanted, mut late): (Wanted, Vec<(i64, String, i64, i64)>) = Default::default();
        for (name, seen) in look.topics {
            // (One that goes less far than before was deleted and made again.)
            let was = was_topics.get(&name).filter(|was| seen.sum.is_none() || was.sum <= seen.sum);
            let more = seen.sum.zip(was.and_then(|was| was.sum)).map(|(now, then)| now - then);
            let last = if more > Some(0) { Some(look.at) } else { was.and_then(|was| was.last) };
            if last.is_none() && seen.any { wanted.last.push(name.clone()); }
            self.topics.insert(name, Topic { sum: seen.sum.or(was.and_then(|was| was.sum)), more, last, keep: seen.keep.or(was.and_then(|was| was.keep)), of: seen.of,
                offline: lasts(seen.offline, was.and_then(|w| w.offline)), short: lasts(seen.short, was.and_then(|w| w.short)) });
        }
        for (connect, failed) in look.connects {
            let was = self.connects.remove(&connect).unwrap_or_default();
            if !failed.is_empty() { self.connects.insert(connect, failed.into_iter().map(|(name, why)| { let since = was.get(&name).map_or(look.at, |(since, _)| *since); (name, (since, why)) }).collect()); }
        }
        if look.partly { self.groups = was_groups.iter().filter(|(name, _)| !look.groups.contains_key(*name)).map(|(name, was)| (name.clone(), was.clone())).collect(); }
        for (name, seen) in look.groups {
            let was = was_groups.get(&name);
            let (mut stands, near) = (false, seen.topics.values().map(|unread| unread.near).max().unwrap_or(0));
            let topics = seen.topics.into_iter().map(|(topic, unread)| {
                let was = was.and_then(|was| was.topics.get(&topic));
                let each = unread.late.into_iter().map(|(p, (at, lag))| {
                    let mut now = Late { at, since: look.at, ..Default::default() };
                    if let Some(was) = was.and_then(|was| was.late.get(&p)) {
                        (now.since, now.read) = (was.since, (at - was.at).max(0));
                        if was.at == at { (now.stands, now.time) = (was.stands.or(Some(before)), was.time); stands = true; }
                    }
                    if now.time.is_none() { late.push((lag, topic.clone(), p, at)); }
                    (p, now)
                }).collect();
                (topic, Reads { lag: unread.lag, lost: unread.lost, late: each })
            }).collect();
            self.groups.insert(name, Group {
                since: was.filter(|was| was.state == seen.state).map_or(look.at, |was| was.since), kind: seen.kind, state: seen.state, members: seen.members, who: seen.who,
                restarts: if stands { was.map_or(0, |was| was.restarts + u32::from(was.who != seen.who)) } else { 0 },
                // (It may have begun to read something else meanwhile, or have been moved back.)
                read: was.filter(|was| was.partitions == seen.partitions && seen.partitions > 0).map(|was| seen.sum - was.sum).filter(|read| *read >= 0),
                sum: seen.sum, partitions: seen.partitions, near, topics,
            });
        }
        // Those with the most to read first. Several groups may be at the same place.
        late.sort_by(|a, b| b.cmp(a));
        let mut first: Vec<(String, i64, i64)> = Vec::new();
        for (_, topic, partition, offset) in late { let one = (topic, partition, offset); if first.len() < LOOKED_UP && !first.contains(&one) { first.push(one); } }
        wanted.first = first;
        wanted
    }

    /// What Kafka said to that.
    pub fn told(&mut self, told: Told) {
        for (topic, time) in told.last { if let Some(topic) = self.topics.get_mut(&topic) { topic.last = Some(time); } }
        for (topic, partition, offset, time) in told.first {
            for late in self.groups.values_mut().filter_map(|g| g.topics.get_mut(&topic)?.late.get_mut(&partition)).filter(|late| late.at == offset) { late.time = Some(time); }
        }
    }

    /// What there is a second, of so many between the last two looks.
    pub fn rate(&self, more: Option<i64>) -> Option<f64> { let ms = self.now.at - self.now.before; more.filter(|_| self.now.before > 0 && ms > 0).map(|n| (n * 10_000 / ms) as f64 / 10.0) }
    /// How long ago the first message came in that a group has not read in this partition.
    pub fn behind(&self, late: &Late) -> Option<i64> { late.time.map(|time| (self.now.at - time).max(0)) }
}
impl Group {
    pub fn late(&self) -> impl Iterator<Item = (&String, i64, &Late)> { self.topics.iter().flat_map(|(topic, reads)| reads.late.iter().map(move |(p, late)| (topic, *p, late))) }
    pub fn lag(&self) -> Option<i64> { self.topics.values().filter_map(|reads| reads.lag).reduce(|a, b| a + b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A group that has yet to read what is there, and does not move, as somebody sees it who looks at `at`.
    fn look(at: i64) -> Look {
        let unread = Unread { lag: Some(9), late: BTreeMap::from([(0, (5, 9))]), ..Default::default() };
        Look { at, groups: BTreeMap::from([("ledger".into(), GroupSeen { state: "stable".into(), sum: 5, partitions: 1, topics: BTreeMap::from([("payments".into(), unread)]), ..Default::default() })]), ..Default::default() }
    }
    fn since(kept: &Kept) -> (i64, i64, Option<i64>) { let late = &kept.groups["ledger"].topics["payments"].late[&0]; (kept.now.since, late.since, late.stands) }

    #[test]
    fn what_was_written_down_is_gone_on_with() {
        let mut rows = Rows::new();
        for at in [1, 2, 3] { let mut kept = Kept::of(&rows); kept.add(look(at * MINUTE)); rows = kept.rows(); }
        assert_eq!(since(&Kept::of(&rows)), (MINUTE, MINUTE, Some(MINUTE)));
    }

    #[test]
    fn a_connector_has_failed_since_somebody_first_saw_it() {
        let at = |at: i64, connects: &[(&str, &[&str])]| Look { at, connects: connects.iter().map(|(connect, failed)| (connect.to_string(), failed.iter().map(|name| (name.to_string(), format!("at {at}"))).collect())).collect(), ..Default::default() };
        let mut rows = Rows::new();
        let mut seen = |look: Look| { let mut kept = Kept::of(&rows); kept.add(look); rows = kept.rows(); kept.connects.into_iter().flat_map(|(connect, all)| all.into_iter().map(move |(name, (since, why))| format!("{connect}/{name} {since} {why}"))).collect::<Vec<_>>() };
        assert_eq!(seen(at(1, &[("a", &["x"]), ("b", &["y"])])), ["a/x 1 at 1", "b/y 1 at 1"]);
        // `b` does not answer: what was known of it still is.
        assert_eq!(seen(at(2, &[("a", &["x", "z"])])), ["a/x 1 at 2", "a/z 2 at 2", "b/y 1 at 1"]);
        assert!(seen(at(3, &[("a", &[]), ("b", &[])])).is_empty());
        assert_eq!(seen(at(4, &[("a", &["x"])])), ["a/x 4 at 4"]);
    }

    #[test]
    fn where_it_cannot_be_read_nothing_is_said_of_before() {
        let mut kept = Kept::default();
        kept.add(look(MINUTE));
        let mut rows = kept.rows();
        // As a release before this one wrote it.
        rows.get_mut("group ledger").unwrap()["topics"]["payments"]["late"]["0"] = json!({ "at": 5, "read": 0, "since": MINUTE });
        let mut kept = Kept::of(&rows);
        assert_eq!((kept.now.at, kept.now.since), (0, 0));
        kept.add(look(9 * MINUTE));
        assert_eq!(since(&kept), (9 * MINUTE, 9 * MINUTE, None));
    }
}
