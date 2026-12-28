//! What Mission Control's components share: the pieces its web app draws beside the usual ones
//! (../../web), and how to read the numbers of an application it watches. No part of appd.
//!
//! | piece | what it is |
//! | --- | --- |
//! | `head` | a screen's title, with a line under it and a state over it |
//! | `outcomes` | outcomes side by side, each a number, its course and what moves it |
//! | `ledger` | many outcomes in rows, which can be narrowed to some |
//! | `trials` | what is being tried, side by side |
//! | `thread` | how one outcome hangs together with those of the other layers |
//! | `boxes` | lists beside each other |
//! | `sides` | what a trial does, for each side |
//! | `presses` | buttons, and a line under them |
//! | `needs` | what waits for somebody |
//! | `stream` | how many are left at each step of the way |
use std::collections::BTreeMap;

use appd::{int, json, list, minute, text, Value};

pub fn head(title: &str, words: &str, over: Value) -> Value {
    json!({ "head": { "title": title, "text": words, "over": over } })
}

pub fn thread(cells: Vec<Value>) -> Value {
    json!({ "thread": cells })
}

pub fn boxes(all: Vec<Value>) -> Value {
    json!({ "boxes": all })
}

/// One of [`boxes`]: a list, or a line where there is none.
pub fn a_box(title: &str, rows: Vec<Value>, none: &str) -> Value {
    json!({ "title": title, "rows": rows, "none": none })
}

/// What can be decided, for whoever may (`buttons`, of their team's `decisions`); for everybody else,
/// who does. Null where whoever may cannot now: their team's buttons are not on this device, and it has
/// no connection.
pub fn presses(buttons: &Value, who: &str, note: &str) -> Value {
    let cut_off = buttons.is_null();
    let buttons = list(buttons);
    let who = if cut_off { "It can be decided once there is a connection.".into() } else if buttons.is_empty() && !who.is_empty() { format!("Only {who} can decide this.") } else { String::new() };
    let notes: Vec<String> = [who, note.to_string()].into_iter().filter(|n| !n.is_empty()).collect();
    json!({ "presses": { "buttons": buttons, "notes": notes } })
}

/// Something that can be decided about an outcome: what the button says, and what it means there.
pub fn choice(label: &str, style: &str, what: Value) -> Value {
    json!({ "label": label, "style": style, "what": what })
}

/// The course of a number: its points until now, how far apart they are, and its aim.
pub fn course(points: &[f64], aim: Option<f64>, every: &str) -> Value {
    json!({ "points": points.iter().map(|p| (p * 100.0).round() / 100.0).collect::<Vec<_>>(), "aim": aim, "every": every })
}

/// One outcome in full, across its own page.
pub fn wide(title: &str, whose: &Value, now: &Value) -> Value {
    json!({ "outcomes": [{ "title": title, "whose": whose, "value": now["value"], "line": now["line"], "course": now["course"], "wide": true }] })
}

/// The first letter small: a title within a sentence.
pub fn within(title: &str) -> String {
    let mut letters = title.chars();
    letters.next().map(|first| first.to_lowercase().chain(letters).collect()).unwrap_or_default()
}

/// A number as people say it: 62, 7.9.
pub fn said(n: f64) -> String {
    let n = (n * 10.0).round() / 10.0;
    if (n - n.round()).abs() < 0.05 || n.abs() >= 20.0 { format!("{:.0}", n) } else { format!("{n:.1}") }
}

pub fn numbers(v: &Value) -> Vec<f64> {
    list(v).iter().filter_map(Value::as_f64).collect()
}

fn strings(v: &Value) -> Vec<String> {
    list(v).iter().map(text).collect()
}

pub fn ago(at: i64) -> String {
    let some = |n: i64, what: &str| format!("{n} {what}{} ago", if n == 1 { "" } else { "s" });
    match (minute() as i64 - at).max(0) / 1000 {
        0..=59 => "just now".into(),
        s @ 60..=3599 => some(s / 60, "minute"),
        s @ 3600..=86_399 => some(s / 3600, "hour"),
        s => some(s / 86_400, "day"),
    }
}

pub const DAY: i64 = 86_400_000;

/// Days since 1970 of a time as appd writes it ("2026-12-23T00:00:00.000Z").
pub fn day_of(at: &str) -> i64 {
    let part = |from: usize, to: usize| at.get(from..to).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let (y, m, d) = (part(0, 4), part(5, 7), part(8, 10));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Milliseconds since 1970 of such a time.
fn time_of(at: &str) -> i64 {
    let part = |from: usize, to: usize| at.get(from..to).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    day_of(at) * DAY + ((part(11, 13) * 60 + part(14, 16)) * 60 + part(17, 19)) * 1000
}

pub fn today() -> i64 {
    minute() as i64 / DAY
}

/// Which components a count, or a list of them, is of: one, or several that are added up.
fn places(what: &Value) -> Vec<String> {
    if what["of"].is_array() { strings(&what["of"]) } else { vec![text(&what["of"])] }
}

/// All the components a configuration names in its counts and promises: what has to be heard of
/// the application before it can be answered.
pub fn reads(config: &Value) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut look = vec![config];
    while let Some(v) = look.pop() {
        if !v["of"].is_null() { all.extend(places(v)); }
        if let Some(name) = v["component"].as_str() { all.push(name.into()); }
        match v {
            Value::Object(o) => look.extend(o.values()),
            Value::Array(l) => look.extend(l),
            _ => {}
        }
    }
    all.sort();
    all.dedup();
    all
}

/// Of what was heard, what is about these components ([`reads`]). Whoever asks about one of them is
/// handed that one: what was heard of all of them, in twelve weeks, is a lot to carry about.
pub fn only(seen: &Value, reads: &Value) -> Value {
    let mut out = json!({ "heard": seen["heard"], "silent": seen["silent"], "refused": seen["refused"], "releases": seen["releases"], "counts": {}, "times": {}, "hour": {} });
    let names = strings(reads);
    for part in ["counts", "times", "hour"] {
        for (name, said) in seen[part].as_object().into_iter().flatten().filter(|(name, _)| names.iter().any(|n| n == base(name))) {
            out[part][name] = said.clone();
        }
    }
    out
}

/// What was counted there, and out of how many: `{ of: "<scope>/<component>", count, per: { of,
/// count } }`. `of` may be several, and so may `count`: they are added up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub done: i64,
    pub of: i64,
}
/// What was counted under this name by a component, whichever of its versions counted it: appd keeps
/// what one that is tried counted under that one's own name ("shop/shipping~next").
fn counted<'a>(seen: &'a Value, of: &'a str, name: &'a str) -> impl Iterator<Item = &'a Value> {
    seen["counts"].as_object().into_iter().flatten().filter(move |(by, _)| base(by) == of).map(move |(_, names)| &names[name])
}
/// The component of which this is a version that is tried, or itself.
fn base(component: &str) -> &str {
    component.split_once('~').map_or(component, |(of, _)| of)
}

impl Share {
    fn read(outcome: &Value, one: impl Fn(&str, &str) -> i64) -> Share {
        let all = |what: &Value| -> i64 {
            let names = if what["count"].is_array() { strings(&what["count"]) } else { vec![text(&what["count"])] };
            places(what).iter().map(|of| names.iter().map(|name| one(of, name)).sum::<i64>()).sum()
        };
        Share { done: all(outcome), of: all(&outcome["per"]) }
    }
    /// Between two days, both included.
    pub fn between(seen: &Value, outcome: &Value, from: i64, to: i64) -> Share {
        Share::read(outcome, |of, name| {
            counted(seen, of, name).flat_map(|c| c["when"].as_object().into_iter().flatten()).filter(|(at, _)| (from..=to).contains(&day_of(at))).map(|(_, n)| int(n)).sum()
        })
    }
    /// Of the people who were given one side of a component that is split.
    pub fn arm(seen: &Value, outcome: &Value, component: &str, arm: &str) -> Share {
        Share::read(outcome, |of, name| counted(seen, of, name).map(|c| int(&c["arms"][component][arm])).sum())
    }
    pub fn less(&self, was: &Value) -> Share {
        Share { done: (self.done - int(&was["done"])).max(0), of: (self.of - int(&was["of"])).max(0) }
    }
    pub fn kept(&self) -> Value {
        json!({ "done": self.done, "of": self.of })
    }
    pub fn of_100(&self) -> f64 {
        if self.of > 0 { self.done as f64 * 100.0 / self.of as f64 } else { 0.0 }
    }
}

/// Fewer than this say nothing about the rest.
pub const ENOUGH: i64 = 10;

/// Twelve weeks of a share, the last one until today. What was heard counts; a week of which
/// nothing was heard is what `before` says it was (eleven numbers, the oldest first), and left out
/// where that says nothing.
pub fn weeks(seen: &Value, outcome: &Value, before: &[f64], today: i64) -> (Vec<f64>, Share) {
    let week = |back: i64| Share::between(seen, outcome, today - 6 - 7 * back, today - 7 * back);
    let this = week(0);
    let mut points: Vec<f64> = (1..12).rev().filter_map(|back| {
        let then = week(back);
        if then.of >= ENOUGH { return Some(then.of_100()); }
        before.len().checked_sub(back as usize).and_then(|i| before.get(i)).copied()
    }).collect();
    if this.of > 0 { points.push(this.of_100()); }
    (points, this)
}

/// The names under which appd counts the two sides of a component one version of which is tried.
pub fn arms(component: &str, variant: &str, runs: &Value) -> (String, String) {
    let version = |artifact: &Value| text(artifact).rsplit('@').next().unwrap_or_default().to_string();
    (format!("{component}~{variant}@{}", version(&runs["variants"][variant]["artifact"])), format!("{component}@{}", version(&runs["artifact"])))
}

/// Which of a component's versions this is there, and the path it is steered at. One that its scope
/// has from a template is steered there.
pub fn steered(component: &str, variant: &str, runs: &Value) -> String {
    let (scope, name) = component.split_once('/').unwrap_or_default();
    let scope = if runs["from"].is_null() { scope.to_string() } else { text(&runs["from"]) };
    format!("/{scope}/{name}/{variant}")
}

/// So many answers, and how many of them were not as promised: `within` so many milliseconds; for
/// what was done with no connection, there within `late` milliseconds; or, where neither is said,
/// that it went through at all.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Answers {
    pub all: i64,
    pub missed: i64,
}
impl Answers {
    pub fn read(took: &Value, promise: &Value) -> Answers {
        let in_time = |t: &Value, ms: &Value| int(&t["within"][int(ms).to_string()]);
        if !promise["late"].is_null() {
            let all = int(&took["late"]["total"]);
            return Answers { all, missed: all - in_time(&took["late"], &promise["late"]) };
        }
        let (answered, failed) = (int(&took["answered"]["total"]), int(&took["failed"]["total"]));
        let good = if promise["within"].is_null() { answered } else { in_time(&took["answered"], &promise["within"]) };
        Answers { all: answered + failed, missed: answered + failed - good }
    }
    /// Of each component the promise is about, what one part of what was heard says.
    pub fn sum(seen: &Value, promise: &Value, each: impl Fn(&Value) -> Answers, part: &str) -> Answers {
        places(promise).iter().map(|of| each(&seen[part][of])).fold(Answers::default(), Answers::and)
    }
    pub fn and(self, more: Answers) -> Answers {
        Answers { all: self.all + more.all, missed: self.missed + more.missed }
    }
    pub fn share(&self) -> Share {
        Share { done: self.all - self.missed, of: self.all }
    }
    /// "99.92%": never said to be all of them when it was not.
    pub fn percent(&self) -> String {
        let hundredths = (self.all - self.missed) * 10_000 / self.all.max(1);
        if hundredths % 100 == 0 { format!("{}%", hundredths / 100) } else { format!("{}.{:02}%", hundredths / 100, hundredths % 100) }
    }
}

/// A promise is about so many days.
pub const MONTH: i64 = 28;

/// How a promise stands: over 28 days, and right now.
pub struct Budget {
    pub month: Answers,
    /// The last hour, or since it was put right.
    pub hour: Answers,
    /// How much of what may go wrong in 28 days is left, 0 to 100, day by day; the last is now.
    pub left: Vec<f64>,
    /// At the pace of the last hour nothing is left after so many hours.
    pub gone_in: Option<i64>,
    /// It is being used up so fast that somebody has to act.
    pub burning: bool,
}
impl Budget {
    /// `promise`: `{ of, within | late, target, before: { answers, missed } }`, where `before` is what
    /// is said of the days nothing was heard of. `fixed`: when somebody last put it right.
    pub fn of(seen: &Value, promise: &Value, fixed: i64, today: i64) -> Budget {
        let allowed = 1.0 - promise["target"].as_f64().unwrap_or(99.0) / 100.0;
        let day = |d: i64| Answers::sum(seen, promise, |t| t["when"].as_object().into_iter().flatten().filter(|(at, _)| day_of(at) == d).map(|(_, took)| Answers::read(took, promise)).fold(Answers::default(), Answers::and), "times");
        let days: Vec<Answers> = (today - MONTH + 1..=today).map(day).collect();
        let before = Answers { all: int(&promise["before"]["answers"]), missed: int(&promise["before"]["missed"]) };
        let month = days.iter().copied().fold(before, Answers::and);
        let may = month.all as f64 * allowed;
        let mut used = 0.0;
        let left = days.iter().enumerate().map(|(i, d)| {
            used += d.missed as f64 + if i < 27 { before.missed as f64 / 27.0 } else { 0.0 };
            if may > 0.0 { (100.0 - used * 100.0 / may).max(0.0) } else { 100.0 }
        }).collect();
        let mut slots: BTreeMap<i64, Answers> = BTreeMap::new();
        for of in places(promise) {
            for (at, took) in seen["hour"][&of]["when"].as_object().into_iter().flatten().filter(|(at, _)| time_of(at) >= fixed) {
                let slot = slots.entry(time_of(at)).or_default();
                *slot = slot.and(Answers::read(took, promise));
            }
        }
        let hour = slots.values().copied().fold(Answers::default(), Answers::and);
        // As those who run services do it: somebody is called when an hour uses up what two hundredths
        // of the month are for (28 * 24 / 50), not for one or two answers, and not for what is over: the
        // last answers have to be as bad.
        let last = slots.values().rev().scan(Answers::default(), |had, slot| (had.all < 2 * ENOUGH).then(|| { *had = had.and(*slot); *had })).last().unwrap_or_default();
        let fast = |a: Answers| a.missed as f64 / a.all.max(1) as f64 / allowed > 13.4;
        let rest = may - month.missed as f64;
        Budget { month, hour, left, gone_in: (hour.missed > 0 && rest > 0.0).then(|| (rest / hour.missed as f64).ceil() as i64), burning: hour.missed >= 3 && fast(hour) && fast(last) }
    }
    pub fn now(&self) -> i64 {
        self.left.last().copied().unwrap_or(100.0).round() as i64
    }
}

/// How sure it is that one side does worse (below 0) or better: in standard errors of two shares.
/// Beyond 3, chance alone seldom does this, though less seldom to whoever looks again and again.
pub fn apart(next: &Share, rest: &Share) -> f64 {
    let both = (next.done + rest.done) as f64 / (next.of + rest.of).max(1) as f64;
    let error = (both * (1.0 - both) * (1.0 / next.of.max(1) as f64 + 1.0 / rest.of.max(1) as f64)).sqrt();
    if error > 0.0 { (next.of_100() - rest.of_100()) / 100.0 / error } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_read_as_appd_writes_it() {
        assert_eq!(day_of("1970-01-01T00:00:00.000Z"), 0);
        assert_eq!(day_of("2026-12-23T00:00:00.000Z"), 1_798_034_706_853 / DAY);
        assert_eq!(time_of("2026-12-23T14:05:06.000Z"), day_of("2026-12-23") * DAY + 50_706_000);
        assert_eq!(day_of("2028-02-29T00:00:00.000Z") + 1, day_of("2028-03-01T00:00:00.000Z"));
    }

    #[test]
    fn a_share_is_of_the_days_asked_for_and_of_one_side() {
        let seen = json!({ "counts": {
            "shop/checkout": { "placed": { "when": { "2026-12-22T00:00:00.000Z": 5, "2026-12-23T00:00:00.000Z": 6 }, "arms": { "shop/shipping": { "shop/shipping~next@1.0.0": 2 } } } },
            "shop/bag": { "started": { "when": { "2026-12-23T00:00:00.000Z": 9 }, "arms": { "shop/shipping": { "shop/shipping~next@1.0.0": 7 } } } },
            "shop/bag~new": { "started": { "when": { "2026-12-23T00:00:00.000Z": 1 }, "arms": { "shop/shipping": { "shop/shipping~next@1.0.0": 1 } } } },
            "shop/bags": { "started": { "when": { "2026-12-23T00:00:00.000Z": 99 } } } } });
        let outcome = json!({ "of": "shop/checkout", "count": "placed", "per": { "of": "shop/bag", "count": ["started"] } });
        let day = day_of("2026-12-23");
        let share = Share::between(&seen, &outcome, day, day);
        assert_eq!((share.done, share.of, share.of_100()), (6, 10, 60.0));
        let (next, rest) = arms("shop/shipping", "next", &json!({ "artifact": "shipping@1.0.0", "variants": { "next": { "artifact": "shipping@1.0.0" } } }));
        assert_eq!((next.as_str(), rest.as_str()), ("shop/shipping~next@1.0.0", "shop/shipping@1.0.0"));
        let side = Share::arm(&seen, &outcome, "shop/shipping", &next);
        assert_eq!((side.done, side.of), (2, 8));
        assert_eq!(side.less(&json!({ "done": 1, "of": 6 })).of_100(), 50.0);
        assert_eq!(reads(&json!({ "outcome": outcome, "component": "shop/shipping" })), ["shop/bag", "shop/checkout", "shop/shipping"]);
        // Handed only what it reads, whatever else was heard, it says the same.
        let handed = only(&seen, &json!(reads(&outcome)));
        assert_eq!(handed["counts"].as_object().map(|all| all.keys().map(String::as_str).collect::<Vec<_>>()), Some(vec!["shop/bag", "shop/bag~new", "shop/checkout"]));
        assert_eq!(Share::between(&handed, &outcome, day, day), share);
    }

    #[test]
    fn two_places_are_one_number() {
        let day = |n: i64| json!({ "when": { "2026-12-23T00:00:00.000Z": n } });
        let seen = json!({ "counts": { "east/trucks": { "left": day(8), "on-time": day(6) }, "west/trucks": { "left": day(2), "on-time": day(2) } } });
        let of = json!(["east/trucks", "west/trucks"]);
        let outcome = json!({ "of": of, "count": "on-time", "per": { "of": of, "count": "left" } });
        assert_eq!(Share::between(&seen, &outcome, day_of("2026-12-23"), day_of("2026-12-23")), Share { done: 8, of: 10 });
    }

    #[test]
    fn chance_is_told_from_harm() {
        assert!(apart(&Share { done: 7, of: 45 }, &Share { done: 83, of: 115 }) < -3.0);
        assert!(apart(&Share { done: 25, of: 45 }, &Share { done: 71, of: 115 }).abs() < 3.0);
    }

    #[test]
    fn a_promise_is_about_time_or_about_going_through_or_about_arriving() {
        let took = json!({ "answered": { "total": 98, "within": { "1000": 95 } }, "failed": { "total": 2 }, "late": { "total": 4, "within": { "300000": 3 } } });
        assert_eq!(Answers::read(&took, &json!({ "within": 1000 })), Answers { all: 100, missed: 5 });
        assert_eq!(Answers::read(&took, &json!({})), Answers { all: 100, missed: 2 });
        assert_eq!(Answers::read(&took, &json!({ "late": 300_000 })), Answers { all: 4, missed: 1 });
        assert_eq!([Answers { all: 10_000, missed: 8 }.percent(), Answers { all: 100_000, missed: 1 }.percent(), Answers { all: 5, missed: 0 }.percent()], ["99.92%", "99.99%", "100%"]);
    }

    #[test]
    fn a_budget_is_used_up_by_what_was_not_as_promised() {
        let took = |all: i64, good: i64| json!({ "answered": { "total": all, "within": { "1000": good } } });
        let promise = json!({ "of": "shop/checkout", "within": 1000, "target": 99.0, "before": { "answers": 9_000, "missed": 27 } });
        let seen = |slow: i64| json!({ "times": { "shop/checkout": { "when": { "2026-12-23T00:00:00.000Z": took(1000, 1000 - slow) } } },
            "hour": { "shop/checkout": { "when": { "2026-12-23T10:00:00.000Z": took(500, 500), "2026-12-23T10:05:00.000Z": took(500, 500 - slow) } } } });
        let on = |slow, fixed: &str| Budget::of(&seen(slow), &promise, time_of(fixed), day_of("2026-12-23"));
        // Of 10,000 answers 100 may be late. 27 were, before anything was heard.
        let calm = on(0, "1970-01-01T00:00:00.000Z");
        assert_eq!((calm.now(), calm.burning, calm.gone_in, calm.month.percent()), (73, false, None, "99.73%".into()));
        // A little more than promised is no reason to wake anybody.
        assert_eq!((on(20, "1970-01-01T00:00:00.000Z").now(), on(20, "1970-01-01T00:00:00.000Z").burning), (53, false));
        let slow = on(60, "1970-01-01T00:00:00.000Z");
        assert!(!slow.burning && slow.gone_in == Some(1));
        let fast = on(200, "1970-01-01T00:00:00.000Z");
        assert_eq!((fast.now(), fast.burning, fast.gone_in), (0, true, None));
        // Put right at 10:05: what was before that says nothing about now.
        assert!(!on(200, "2026-12-23T10:05:01.000Z").burning);
        // It was slow, and is not any more.
        let over = json!({ "times": {}, "hour": { "shop/checkout": { "when": { "2026-12-23T10:00:00.000Z": took(500, 300), "2026-12-23T10:05:00.000Z": took(12, 12), "2026-12-23T10:10:00.000Z": took(9, 9) } } } });
        assert!(!Budget::of(&over, &promise, 0, day_of("2026-12-23")).burning);
    }

    #[test]
    fn weeks_nothing_was_heard_of_are_what_somebody_says_they_were() {
        let outcome = json!({ "of": "shop/checkout", "count": "placed", "per": { "of": "shop/bag", "count": "started" } });
        let days = |n: i64, before: i64| json!({ "when": { "2026-12-23T00:00:00.000Z": n, "2026-12-10T00:00:00.000Z": before } });
        let seen = json!({ "counts": { "shop/checkout": { "placed": days(6, 30) }, "shop/bag": { "started": days(12, 40) } } });
        let before: Vec<f64> = (0..11).map(f64::from).collect();
        let (points, this) = weeks(&seen, &outcome, &before, day_of("2026-12-23"));
        assert_eq!((points.len(), points[9], points[10], points[11], this.done), (12, 9.0, 75.0, 50.0, 6));
        assert_eq!(weeks(&seen, &outcome, &[], day_of("2026-12-23")).0, [75.0, 50.0]);
    }

    #[test]
    fn numbers_are_said_as_people_say_them() {
        assert_eq!([said(61.97), said(7.94), said(8.0), said(99.6)], ["62", "7.9", "8", "100"]);
        assert_eq!(within("Finish their order"), "finish their order");
    }
}
