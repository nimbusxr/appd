//! What is kept, as others are told of it, and what of it somebody should look at.
use crate::seen::{Group, Kept, Late, Reads, SLICES, SLICE_MS};
use appd::{json, Map, Value};
use std::collections::BTreeMap;

/// The lag there was at the first look in each five minutes, by when that was: of every group, or of each partition one group reads.
pub type Past<T> = BTreeMap<i64, BTreeMap<String, T>>;

/// From when on something is worth a look, and which topics have what somebody could not handle.
pub struct Limits { pub stuck: i64, pub late: i64, pub loses: i64, pub failed: Vec<String> }

impl Kept {
    /// The last six hours, five minutes at a time. `one` is asked for each time that somebody looked; null: nobody did.
    fn six_hours<T>(&self, past: &Past<T>, one: impl Fn(i64, &BTreeMap<String, T>) -> Option<i64>) -> Value {
        let last = self.now.at / SLICE_MS;
        (last - SLICES + 1..=last).map(|slice| past.get(&slice).and_then(|all| one(slice, all))).collect::<Vec<_>>().into()
    }
    fn group_behind(&self, group: &Group) -> Option<i64> { group.late().filter_map(|(_, _, late)| self.behind(late)).chain(group.lag().map(|_| group.near)).max() }
    /// When the first message goes that a group has not read, if time lets it go.
    fn loses_at(&self, topic: &str, reads: &Reads) -> Option<i64> { Some(reads.late.values().filter_map(|late| late.time).min()? + self.topics.get(topic)?.keep?) }
    fn stuck(&self, group: &Group, limits: &Limits) -> Option<Value> {
        let (since, topic, partition, late) = group.late().filter_map(|(topic, p, late)| Some((late.stands?, topic, p, late))).min_by_key(|(since, ..)| *since)?;
        (group.state != "empty" && self.now.at - since >= limits.stuck).then(|| json!({ "topic": topic, "partition": partition, "offset": late.at, "since": since, "restarts": group.restarts }))
    }

    /// That a group loses messages of a topic, or will.
    fn losing(&self, topic: &str, reads: &Reads, limits: &Limits) -> Option<Value> {
        let since = reads.late.values().map(|late| late.since).min();
        if reads.lost > 0 { return Some(json!({ "how": "lost", "since": since, "says": format!("{} messages of {topic} were deleted before it read them", grouped(reads.lost)) })); }
        let at = self.loses_at(topic, reads).filter(|at| at - self.now.at < limits.loses)?;
        Some(json!({ "how": "losing", "since": since, "at": at, "says": format!("Messages of {topic} will be deleted before it has read them") }))
    }

    fn of_group(&self, group: &Group, limits: &Limits) -> Vec<Value> {
        let mut all = Vec::new();
        if let Some(stuck) = self.stuck(group, limits) {
            let again = match group.restarts { 0 => String::new(), 1 => ", although its members were started again".into(), n => format!(", although its members were started again {n} times") };
            all.push(json!({ "how": "stuck", "since": stuck["since"], "says": format!("It does not get past message {} in partition {} of {}{again}", grouped(appd::int(&stuck["offset"])), stuck["partition"], appd::text(&stuck["topic"])) }));
        }
        all.extend(group.topics.iter().filter_map(|(topic, reads)| self.losing(topic, reads, limits)));
        let lag = group.lag().unwrap_or(0);
        if group.state == "empty" && lag > 0 { all.push(json!({ "how": "stopped", "since": group.since, "says": format!("Nobody is in it, and {} messages wait", grouped(lag)) })); }
        if group.state == "rebalancing" && self.now.at > group.since { all.push(json!({ "how": "rebalancing", "since": group.since, "says": "Its members are still dividing the partitions among themselves, and nobody reads meanwhile" })); }
        if all.is_empty() && self.group_behind(group).is_some_and(|ms| ms > limits.late) { all.push(json!({ "how": "late", "since": group.late().map(|(_, _, late)| late.since).min(), "says": "It reads, but is far behind" })); }
        all
    }

    fn of_topic(&self, name: &str, groups: &[(&String, &Group)], limits: &Limits) -> Vec<Value> {
        let (topic, mut all) = (&self.topics[name], Vec::new());
        if let Some((many, since)) = topic.offline { all.push(json!({ "how": "offline", "since": since, "says": format!("{many} of {} partitions have no leader: nobody can read them or write to them", topic.of) })); }
        // (While a broker starts again this is so for a moment. It is worth a look if it is still so at the next.)
        if let Some((many, since)) = topic.short.filter(|(_, since)| *since < self.now.at) { all.push(json!({ "how": "copies", "since": since, "says": format!("{many} of {} partitions have fewer copies up to date than they should", topic.of) })); }
        for (group, about) in groups { if let Some(mut one) = self.losing(name, &about.topics[name], limits) { one["group"] = json!(group); all.push(one); } }
        let failed = |of: &String| match of.split_once('*') { Some((begins, ends)) => name.len() >= begins.len() + ends.len() && name.starts_with(begins) && name.ends_with(ends), None => name == of };
        if let Some(last) = topic.last.filter(|last| self.now.at - last < 86_400_000 && limits.failed.iter().any(failed)) { all.push(json!({ "how": "failed", "since": last, "says": "Here is what somebody could not handle, and more came in the last day" })); }
        all
    }

    pub fn topics(&self, limits: &Limits) -> Value {
        let mut readers: BTreeMap<&str, Vec<(&String, &Group)>> = BTreeMap::new();
        for (name, group) in &self.groups { for topic in group.topics.keys() { readers.entry(topic).or_default().push((name, group)); } }
        json!({ "at": self.now.at, "since": self.now.since, "topics": self.topics.iter().map(|(name, topic)| {
            let groups = readers.remove(name.as_str()).unwrap_or_default();
            let lag = groups.iter().filter_map(|(_, group)| group.topics[name].lag).reduce(|a, b| a + b);
            (name.clone(), json!({ "rate": self.rate(topic.more), "last": topic.last, "lag": lag, "groups": groups.iter().map(|(name, _)| name).collect::<Vec<_>>(), "attention": self.of_topic(name, &groups, limits) }))
        }).collect::<Map<_, _>>() })
    }

    fn about(&self, name: &str, group: &Group, limits: &Limits, past: &Past<Option<i64>>) -> Value {
        json!({ "kind": group.kind, "state": group.state, "members": group.members, "lag": group.lag(), "behind": self.group_behind(group), "since": group.late().map(|(_, _, late)| late.since).min(), "rate": self.rate(group.read), "past": self.six_hours(past, |_, groups| groups.get(name).copied().unwrap_or(Some(0))),
            "stuck": self.stuck(group, limits), "losesAt": group.topics.iter().filter_map(|(topic, reads)| self.loses_at(topic, reads)).min(), "attention": self.of_group(group, limits) })
    }
    pub fn groups(&self, limits: &Limits, past: &Past<Option<i64>>) -> Value {
        json!({ "at": self.now.at, "since": self.now.since, "groups": self.groups.iter().map(|(name, group)| (name.clone(), self.about(name, group, limits, past))).collect::<Map<_, _>>() })
    }
    /// One of them, with its partitions. `each`: the lag of every partition, by topic, whenever it was more than a minute behind somewhere.
    pub fn group(&self, name: &str, limits: &Limits, past: &Past<Option<i64>>, each: &Past<Vec<i64>>) -> Value {
        let Some(group) = self.groups.get(name) else { return Value::Null };
        let topics: Map<String, Value> = group.topics.iter().map(|(topic, reads)| {
            let many = each.values().filter_map(|all| all.get(topic)).map(Vec::len).max().unwrap_or(0).max(reads.late.keys().max().map_or(0, |p| *p as usize + 1));
            let partitions = (0..many).map(|p| {
                let late: Option<&Late> = reads.late.get(&(p as i64));
                let past = self.six_hours(past, |slice, groups| match each.get(&slice) { Some(all) => Some(all.get(topic).and_then(|lags| lags.get(p)).copied().unwrap_or(0)), None => (!groups.contains_key(name)).then_some(0) });
                json!({ "behind": late.and_then(|late| self.behind(late)), "since": late.map(|late| late.since), "stands": late.and_then(|late| late.stands), "rate": late.filter(|late| late.since < self.now.at).and_then(|late| self.rate(Some(late.read))), "past": past })
            }).collect();
            (topic.clone(), partitions)
        }).collect();
        let mut about = self.about(name, group, limits, past);
        (about["at"], about["watched"], about["topics"]) = (json!(self.now.at), json!(self.now.since), topics.into());
        about
    }

    pub fn attention(&self, limits: &Limits) -> Value {
        let told = |mut one: Value, of: &str, name: &str| { one[of] = json!(name); one };
        let mut all: Vec<Value> = self.topics.keys().flat_map(|name| self.of_topic(name, &[], limits).into_iter().map(move |one| told(one, "topic", name))).collect();
        all.extend(self.groups.iter().flat_map(|(name, group)| self.of_group(group, limits).into_iter().map(move |one| told(one, "group", name))));
        all.extend(self.connects.iter().flat_map(|(connect, failed)| failed.iter().map(move |(name, (since, says))| json!({ "how": "broken", "connector": name, "connect": connect, "since": since, "says": says }))));
        const WORST: [&str; 10] = ["offline", "broken", "stuck", "lost", "losing", "stopped", "rebalancing", "copies", "late", "failed"];
        all.sort_by_key(|one| (WORST.iter().position(|how| one["how"] == *how), one["since"].as_i64()));
        json!({ "at": self.now.at, "since": self.now.since, "attention": all })
    }
}

/// A number in a sentence: 280,631.
fn grouped(n: i64) -> String {
    let digits = n.to_string();
    digits.bytes().enumerate().flat_map(|(at, digit)| (at > 0 && (digits.len() - at) % 3 == 0).then_some(',').into_iter().chain([digit as char])).collect()
}
