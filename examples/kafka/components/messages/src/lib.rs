//! What is in a topic: read from any place in it, forwards or backwards, and searched.
//!
//! It is connected to the cluster itself, since a search goes through millions of records of which nobody but this component need hear. There it only looks:
//! what is sent goes the way of all changes.
//!
//! Nobody waits long: whoever asks is answered after a second with what was found, how far that is, and a place to go on from (`next`). Where a broker is away, the partitions it leads are `missing`, and
//! the others are shown: that is when somebody most wants to look.
use appd::*;
use kafka::{error, records, refuse_fields, Cluster, Found, Told, ANY};
use std::collections::{BTreeMap, BTreeSet};

mod filter;
mod send;
mod shown;
mod written;
use filter::Filter;
use shown::{message, unreadable, SHOWN};
use written::Schemas;

component!(handle);

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("messages"); }
    kafka::answers(request, |what, cluster, with| match what {
        "get" => one(cluster, &text(&with["topic"]), number(with, "partition")?, number(with, "offset")?),
        "send" => send::send(cluster, &text(&with["topic"]), with),
        // For whoever sends messages as a change of its own: what Kafka is to be asked, and where they go.
        "asks" => { let made = send::made(cluster, &text(&with["topic"]), with)?; Ok(json!({ "sent": made.sent, "asks": made.asks })) }
        "shape" => shape(cluster, &text(&with["topic"]), with),
        "times" => times(cluster, &list(&with["messages"])),
        _ => some(cluster, &text(&with["topic"]), with),
    })
}
/// Over HTTP a number comes as text.
fn number(with: &Value, name: &str) -> Result<i64> {
    with[name].as_i64().or_else(|| with[name].as_str()?.parse().ok()).map_or_else(|| refuse(422, format!("\"{name}\" has to be a whole number")), Ok)
}

/// It answers after so long, whatever it found.
const WORKS_MS: u64 = 1_000;
/// So much is asked for at once, of all partitions together, of one, and of one at first, where nothing is searched for and little will do.
const ROUND: i64 = 8 << 20;
const EACH: i64 = 1 << 20;
const FIRST: i64 = 64 << 10;

/// One partition, and how far in it we are.
struct Part {
    id: i64, leader: i64,
    /// The first offset there is, and the next there will be.
    first: i64, end: i64,
    /// What is being read now: from `at` until `to`. Backwards, a piece at a time is read forwards: it began at `from`.
    from: i64, at: i64, to: i64,
    /// Those found in it. Going back they count only once a piece was read to its end.
    piece: Vec<Hit>,
    /// It could not be read further.
    away: bool,
    /// There is more, and the last answer had no room for it (`fetch`).
    waits: bool,
    /// The time so far, never against the direction, whatever the clocks of the producers said: so what is put in the order of this is in the order of its offsets too.
    time: Option<i64>,
}
struct Hit { partition: i64, offset: i64, order: i64, shown: Value }

impl Part {
    /// All there is of a partition from `at` on.
    fn new(id: i64, leader: i64, (first, end): (i64, i64), at: i64) -> Part { Part { id, leader, first, end, from: at, at, to: end, piece: Vec::new(), away: false, waits: false, time: None } }
    fn done(&self, back: bool) -> bool { if back { self.to <= self.first && self.at >= self.to } else { self.at >= self.to } }
    /// Goes on with the piece before this one, of so many records.
    fn before(&mut self, many: i64) { self.to = self.from; self.from = (self.to - many).max(self.first); self.at = self.from; }
}

fn some(name: &str, topic: &str, with: &Value) -> Result {
    let started = now();
    let mut cluster = Cluster::of(name);
    let filter = Filter::of(with)?;
    let limit = if with["limit"].is_null() { 50 } else { number(with, "limit")?.clamp(1, 500) } as usize;
    // How much of a long key or value is shown.
    let letters = if text(&with["whole"]) == "true" { usize::MAX } else if with["letters"].is_null() { SHOWN } else { number(with, "letters")?.clamp(1, 100_000) as usize };
    // As it is, and not read by its schema: for whoever sends it on.
    let schemas = (text(&with["raw"]) != "true").then(|| Schemas::of(name));
    let (parts, away, back) = places(&mut cluster, topic, with, limit as i64)?;
    page(&mut |asks| cluster.ask(asks), topic, (parts, away, back), started, &filter, schemas.as_ref(), limit, letters)
}

/// Whoever asks the brokers.
type Ask<'a> = dyn FnMut(&[(i64, &str, Value)]) -> Vec<Result<Told>> + 'a;

/// Reads on until there are so many that nothing comes before them, or the time is over.
#[allow(clippy::too_many_arguments)]
fn page(ask: &mut Ask, topic: &str, (mut parts, mut away, back): (Vec<Part>, Away, bool), started: u64, filter: &Filter, schemas: Option<&Schemas>, limit: usize, letters: usize) -> Result {
    let never: String = away.keys().map(|id| format!(",{id}:?")).collect();
    let ends = format!("on {}", places_text(&parts, |p| p.end));
    let began: Vec<i64> = parts.iter().map(|p| if back { p.to } else { p.at }).collect();
    // The other way from where this begins.
    let other = if back { format!("on {}", places_text(&parts, |p| p.to)) } else { format!("back {}", places_text(&parts, |p| p.at)) };

    let (mut found, mut looked, mut bytes): (Vec<Hit>, i64, i64) = (Vec::new(), 0, 0);
    let mut first = true;
    let sure = loop {
        let reads: Vec<usize> = (0..parts.len()).filter(|n| !parts[*n].away && !parts[*n].done(back)).collect();
        // Whatever is still to be read comes after this, in the order it is shown: so what was found before it has its place.
        let sure = reads.iter().map(|n| parts[*n].time.unwrap_or(if back { i64::MAX } else { i64::MIN })).reduce(|a, b| if back { a.max(b) } else { a.min(b) }).unwrap_or(if back { i64::MIN } else { i64::MAX });
        let enough = found.iter().filter(|hit| if back { hit.order >= sure } else { hit.order <= sure }).count() >= limit;
        if reads.is_empty() || enough || (!first && now() - started > WORKS_MS && reads.iter().all(|n| parts[*n].time.is_some())) { break sure; }
        let each = if first && !filter.any() { FIRST } else { (ROUND / reads.len() as i64).clamp(FIRST, EACH) };
        first = false;
        for (n, told) in fetch(ask, topic, &parts, &reads, each) {
            let part = &mut parts[n];
            let told = match told { Ok(told) => told, Err(e) => { part.away = true; away.insert(part.id, e); continue } };
            part.waits = told.is_none();
            let Some((told, from, to)) = told else { continue };
            let (before, was) = (part.at, looked);
            let (mut time, mut hits, mut begins) = (part.time.filter(|_| !back), std::mem::take(&mut part.piece), part.from);
            part.at = records(&told[from..to], part.at, |one| {
                let (offset, many, at) = match &one { Found::Record(r, _) => (r.offset, 1, r.time), Found::Unreadable { offset, many, time, .. } => (*offset, *many, *time) };
                if offset >= part.to { return Ok(false); }
                begins = begins.min(offset); // a batch that cannot be read stands for all that is in it
                looked += many;
                time = Some(if back { at } else { time.map_or(at, |t: i64| t.max(at)) });
                let shown = match &one {
                    Found::Record(record, packed) => if filter.takes(record, schemas)? { Some(message(part.id, record, *packed, letters, schemas)?) } else { None },
                    Found::Unreadable { offset, many, time, packed, why } => Some(unreadable(part.id, *offset, *many, *time, packed, why)),
                };
                if let Some(shown) = shown { hits.push(Hit { partition: part.id, offset, order: time.unwrap_or(at), shown }); }
                Ok(true)
            })?;
            (bytes, part.from) = (bytes + (to - from) as i64, begins);
            if part.at == before { part.at = part.to; } // nothing is left there: it was compacted away
            if !back { part.time = time; found.extend(hits); continue; }
            // How many records go into one piece, if they are as large as these.
            let fits = (EACH * (looked - was).max(1) / ((to - from) as i64).max(1)).max(1);
            if part.at < part.to {
                part.piece = hits;
                if part.to - part.at > fits { part.piece.clear(); part.from = part.to - fits; part.at = part.from; }
                continue;
            }
            let mut latest = part.time.unwrap_or(i64::MAX);
            for hit in hits.iter_mut().rev() { latest = latest.min(hit.order); hit.order = latest; }
            part.time = Some(latest.min(time.unwrap_or(latest)));
            found.extend(hits);
            part.before(if filter.any() { fits } else { limit as i64 });
        }
    };

    if parts.iter().all(|p| p.away) && found.is_empty() { all_away(&away)?; }
    found.sort_by_key(|hit| if back { (-hit.order, hit.partition, -hit.offset) } else { (hit.order, hit.partition, hit.offset) });
    let rest = found.split_off(found.iter().take(limit).take_while(|hit| if back { hit.order >= sure } else { hit.order <= sure }).count());
    // It goes on with the first that is not shown, and else where it has got to.
    let goes = |p: &Part| {
        let mine = rest.iter().filter(|hit| hit.partition == p.id).map(|hit| hit.offset);
        if back { mine.max().map_or(p.to, |offset| offset + 1) } else { mine.min().unwrap_or(p.at) }
    };
    let left: i64 = parts.iter().filter(|p| !p.away).map(|p| if back { goes(p) - p.first } else { p.end - goes(p) }).map(|n| n.max(0)).sum();
    // As far as the next answer goes on from: what was read beyond that is read again by it, and counted there.
    let through: i64 = parts.iter().zip(&began).map(|(p, began)| (goes(p) - began).abs()).sum();
    Ok(json!({
        "messages": found.into_iter().map(|hit| hit.shown).collect::<Vec<_>>(),
        "next": format!("{} {}", if back { "back" } else { "on" }, places_text(&parts, goes)) + &never, "more": left > 0, "other": other + &never, "live": ends + &never, "missing": told(&away),
        "looked": { "records": through, "left": left, "all": parts.iter().map(|p| p.end - p.first).sum::<i64>(), "bytes": bytes, "ms": now() - started, "at": parts.iter().filter_map(|p| p.time).reduce(|a, b| if back { a.min(b) } else { a.max(b) }) },
    }))
}
fn places_text(parts: &[Part], at: impl Fn(&Part) -> i64) -> String { parts.iter().map(|p| format!("{}:{}", p.id, at(p))).collect::<Vec<_>>().join(",") }

/// The partitions that cannot be read now, and why.
type Away = BTreeMap<i64, Error>;
fn told(away: &Away) -> Vec<Value> { away.iter().map(|(id, e)| json!({ "partition": id, "why": e.message })).collect() }
/// Where there is no other, that is all there is to say.
fn all_away(away: &Away) -> Result<()> { away.values().next().map_or(Ok(()), |e| Err(e.clone())) }

/// Which partitions are read, from where, which cannot be, and whether backwards.
fn places(cluster: &mut Cluster, topic: &str, with: &Value, limit: i64) -> Result<(Vec<Part>, Away, bool)> {
    let wanted: Option<Vec<i64>> = match &with["partitions"] { Value::Null => None, Value::Array(all) => Some(all.iter().map(int).collect()), all => Some(text(all).split(',').filter_map(|n| n.trim().parse().ok()).collect()) };
    let after = text(&with["after"]);
    let from = text(&with["from"]);
    let (back, places) = match after.split_once(' ') {
        Some((way, places)) => (way == "back", Some(places.split(',').filter_map(|one| { let (id, at) = one.split_once(':')?; Some((id.parse().ok()?, at.parse().ok())) }).collect::<BTreeMap<i64, Option<i64>>>())),
        None => (from.is_empty() || from == "newest", None),
    };
    // Asked for by time: where the first of that time is.
    let since = match from.split_once(':') { Some(("time", at)) if places.is_none() => Some(at.parse::<i64>().map_err(|_| Error::status(422, "\"from\" has a time in milliseconds since 1970"))?), _ => None };
    let offset = match from.split_once(':') { Some(("offset", at)) => Some(at.parse::<i64>().map_err(|_| Error::status(422, "\"from\" has an offset, a whole number"))?), _ => None };
    let (mut led, mut away) = led(cluster, topic, |id| wanted.as_ref().is_none_or(|w| w.contains(&id)) && places.as_ref().is_none_or(|p| p.contains_key(&id)))?;
    // (Whoever goes on is told so again, and is not shown some of it out of its place.)
    led.retain(|(id, _)| match places.as_ref().map(|p| p[id]) { Some(None) => { away.insert(*id, Error::status(503, "It could not be read when this began: begin anew")); false } _ => true });
    let mut ends = offsets(cluster, topic, &mut led, &mut away, &[Some(-2), Some(-1), since].into_iter().flatten().collect::<Vec<_>>())?;
    let since = if since.is_some() { ends.pop() } else { None };
    let (last, first) = (ends.pop().unwrap_or_default(), ends.pop().unwrap_or_default());
    let mut parts: Vec<Part> = led.into_iter().map(|(id, leader)| {
        let (first, end) = (first.get(&id).copied().unwrap_or(0), last.get(&id).copied().unwrap_or(0));
        let start = places.as_ref().and_then(|p| p[&id]).or(offset).or(since.as_ref().map(|s| s.get(&id).copied().filter(|n| *n >= 0).unwrap_or(end))).unwrap_or(if back { end } else { first }).clamp(first, end);
        let mut part = Part::new(id, leader, (first, end), start);
        if back { part.before(limit); }
        part
    }).collect();
    parts.sort_by_key(|p| p.id);
    Ok((parts, away, back))
}

/// The partitions of a topic that `which` says yes to, each with the broker that leads it, and those that nobody leads.
fn led(cluster: &mut Cluster, topic: &str, which: impl Fn(i64) -> bool) -> Result<(Vec<(i64, i64)>, Away)> {
    let told = cluster.metadata(Some(&[topic.to_string()]))?["topics"][0].take();
    if let Some(e) = error(&told["errorCode"], &Value::Null) { return Err(e); }
    let (led, away): (Vec<_>, Vec<_>) = list(&told["partitions"]).iter().map(|p| (int(&p["partitionIndex"]), int(&p["leaderId"]))).filter(|(id, _)| which(*id)).partition(|(_, leader)| *leader >= 0);
    Ok((led, away.into_iter().map(|(id, _)| (id, Error::status(503, format!("Partition {id} has no leader right now, so nobody can say what is in it")))).collect()))
}

/// For each of these times the offset of the first message since then, by partition (-1: there is none). The time -2 is the beginning of a partition, and -1 its end.
/// Those of which that cannot be said are away. An error: it can be said of none.
fn offsets(cluster: &mut Cluster, topic: &str, led: &mut Vec<(i64, i64)>, away: &mut Away, times: &[i64]) -> Result<Vec<BTreeMap<i64, i64>>> {
    let leaders: BTreeSet<i64> = led.iter().map(|(_, leader)| *leader).collect();
    let all: &[(i64, i64)] = led;
    let asks: Vec<(i64, &str, Value)> = times.iter().flat_map(|time| leaders.iter().map(move |leader| {
        let partitions: Vec<Value> = all.iter().filter(|(_, by)| by == leader).map(|(id, _)| json!({ "partitionIndex": id, "timestamp": time })).collect();
        (*leader, "ListOffsets", json!({ "replicaId": -1, "topics": [{ "name": topic, "partitions": partitions }] }))
    })).collect();
    let mut told = cluster.ask(&asks).into_iter();
    let all = times.iter().map(|_| {
        let mut all = BTreeMap::new();
        for (leader, told) in leaders.iter().zip(told.by_ref()) {
            match told {
                Err(e) => for (id, _) in led.iter().filter(|(_, by)| by == leader) { away.entry(*id).or_insert_with(|| e.clone()); },
                Ok(told) => for p in list(&told.is["topics"][0]["partitions"]) {
                    match error(&p["errorCode"], &Value::Null) { Some(e) => { away.insert(int(&p["partitionIndex"]), e); } None => { all.insert(int(&p["partitionIndex"]), int(&p["offset"])); } }
                },
            }
        }
        all
    }).collect();
    led.retain(|(id, _)| !away.contains_key(id));
    if led.is_empty() { all_away(away)?; }
    Ok(all)
}

/// How many messages came in when, between two times (the last day) and in so many steps (144). Kafka finds the first message since a time by itself, so none is read here.
fn shape(name: &str, topic: &str, with: &Value) -> Result {
    let or = |name: &str, usual: i64| if with[name].is_null() { Ok(usual) } else { number(with, name) };
    let to = or("to", now() as i64)?;
    let (from, slices) = (or("from", to - 86_400_000)?, or("slices", 144)?.clamp(1, 200));
    if from >= to { return refuse_fields(422, "There is nothing to count", [("from", "This has to be before the end")]); }
    let step = (to - from + slices - 1) / slices;
    let mut cluster = Cluster::of(name);
    let (mut led, mut away) = led(&mut cluster, topic, |_| true)?;
    let mut times: Vec<i64> = (0..=slices).map(|n| from + n * step).collect();
    times.push(-1);
    let mut offsets = offsets(&mut cluster, topic, &mut led, &mut away, &times)?;
    let ends = offsets.pop().unwrap_or_default();
    let since = |n: usize, id: &i64| offsets[n].get(id).copied().filter(|at| *at >= 0).unwrap_or(ends[id]);
    let records: Vec<i64> = (0..slices as usize).map(|n| led.iter().map(|(id, _)| (since(n + 1, id) - since(n, id)).max(0)).sum()).collect();
    Ok(json!({ "from": from, "to": to, "step": step, "records": records, "missing": told(&away) }))
}

/// Of when these messages are (topic, partition, offset): null of one that cannot be read.
fn times(name: &str, messages: &[Value]) -> Result {
    let mut cluster = Cluster::of(name);
    let topics: BTreeSet<String> = messages.iter().map(|m| text(&m[0])).collect();
    let told = cluster.metadata(Some(&topics.into_iter().collect::<Vec<_>>()))?;
    let leaders: BTreeMap<(String, i64), i64> = list(&told["topics"]).iter().flat_map(|t| list(&t["partitions"]).into_iter().map(|p| ((text(&t["name"]), int(&p["partitionIndex"])), int(&p["leaderId"]))).collect::<Vec<_>>()).collect();
    // (However little is asked for, a broker sends the first batch whole.)
    let asks: Vec<(i64, &str, Value)> = messages.iter().map(|m| (leaders.get(&(text(&m[0]), int(&m[1]))).copied().unwrap_or(ANY), "Fetch",
        json!({ "minBytes": 0, "maxBytes": EACH, "topics": [{ "topic": m[0], "partitions": [{ "partition": m[1], "fetchOffset": m[2], "partitionMaxBytes": 1 }] }], "rackId": "" }))).collect();
    Ok(cluster.ask(&asks).into_iter().zip(messages).map(|(told, message)| {
        let (told, mut time) = (told.ok()?, None);
        let at = &told.is["responses"][0]["partitions"][0]["records"];
        records(&told.bytes[int(&at[0]) as usize..int(&at[1]) as usize], int(&message[2]), |one| { time = Some(match one { Found::Record(record, _) => record.time, Found::Unreadable { time, .. } => time }); Ok(false) }).ok()?;
        time
    }).collect::<Vec<_>>().into())
}

type Bytes = (std::rc::Rc<Vec<u8>>, usize, usize);
/// What each of these partitions has next, as it is stored (`held`). Those that wait are asked for first, and for more.
fn fetch(ask: &mut Ask, topic: &str, parts: &[Part], which: &[usize], each: i64) -> Vec<(usize, Result<Option<Bytes>>)> {
    let mut by: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
    let mut which = which.to_vec();
    which.sort_by_key(|n| !parts[*n].waits);
    for n in &which { let p = &parts[*n]; by.entry(p.leader).or_default().push(json!({ "partition": p.id, "fetchOffset": p.at, "partitionMaxBytes": if p.waits { EACH } else { each } })); }
    let leaders: Vec<i64> = by.keys().copied().collect();
    let asks: Vec<(i64, &str, Value)> = by.into_iter().map(|(leader, partitions)| (leader, "Fetch", json!({ "minBytes": 0, "maxBytes": ROUND, "topics": [{ "topic": topic, "partitions": partitions }], "rackId": "" }))).collect();
    let mut all = Vec::new();
    for (leader, told) in leaders.into_iter().zip(ask(&asks)) {
        let told = match told.and_then(|told| error(&told.is["errorCode"], &Value::Null).map_or(Ok(told), Err)) {
            Ok(told) => told,
            Err(e) => { all.extend(which.iter().filter(|n| parts[**n].leader == leader).map(|n| (*n, Err(e.clone())))); continue }
        };
        let (bytes, said) = (std::rc::Rc::new(told.bytes), list(&told.is["responses"][0]["partitions"]));
        let asked: Vec<usize> = which.iter().copied().filter(|n| parts[*n].leader == leader).collect();
        for (n, held) in held(&asked.iter().map(|n| parts[*n].id).collect::<Vec<_>>(), &said) { all.push((asked[n], held.map(|held| held.map(|(from, to)| (bytes.clone(), from, to))))); }
    }
    all
}

/// Where in an answer the messages are of each partition that was asked for, in the order they were. Nothing from there to there: there is nothing. None: there may be something, and there was no
/// room for it. A broker sends nothing of a partition whose next batch is larger than what is asked for, or than what is left of the whole answer, and does not say so. Only the first in the list
/// that has anything is always given one batch, however large. So where nothing comes, only the order tells what that means.
fn held(asked: &[i64], said: &[Value]) -> Vec<(usize, Result<Option<(usize, usize)>>)> {
    let mut first = true;
    asked.iter().enumerate().filter_map(|(n, id)| {
        let p = said.iter().find(|p| int(&p["partitionIndex"]) == *id)?;
        let (from, to) = (int(&p["records"][0]) as usize, int(&p["records"][1]) as usize);
        let held = match error(&p["errorCode"], &Value::Null) { Some(e) => Err(e), None if from == to && !first => Ok(None), None => Ok(Some((from, to))) };
        first &= from == to;
        Some((n, held))
    }).collect()
}

/// One message, all of it.
fn one(name: &str, topic: &str, partition: i64, offset: i64) -> Result {
    let mut cluster = Cluster::of(name);
    let told = cluster.metadata(Some(&[topic.to_string()]))?["topics"][0].take();
    if let Some(e) = error(&told["errorCode"], &Value::Null) { return Err(e); }
    let Some(leader) = list(&told["partitions"]).iter().find(|p| int(&p["partitionIndex"]) == partition).map(|p| int(&p["leaderId"])) else { return refuse(404, format!("\"{topic}\" has no partition {partition}")) };
    let part = Part::new(partition, if leader < 0 { ANY } else { leader }, (offset, offset + 1), offset);
    let mut found = None;
    for (_, told) in fetch(&mut |asks| cluster.ask(asks), topic, &[part], &[0], EACH) {
        let Some((told, from, to)) = told? else { continue };
        records(&told[from..to], offset, |one| {
            found = match &one {
                Found::Record(record, packed) if record.offset == offset => Some(message(partition, record, *packed, usize::MAX, Some(&Schemas::of(name)))?),
                Found::Unreadable { offset, many, time, packed, why } => Some(unreadable(partition, *offset, *many, *time, packed, why)),
                _ => None,
            };
            Ok(false)
        })?;
    }
    found.map_or_else(|| refuse(404, format!("There is nothing at offset {offset} of partition {partition}: it was deleted, or not written yet")), Ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    // What is asked of a host here has no answer: it is midnight in 1970 all the time, and so nothing is over too early.
    #[no_mangle]
    extern "C" fn call(_: *const u8, _: u32) -> u32 { 0 }
    #[no_mangle]
    extern "C" fn result_read(_: *mut u8) {}

    /// A partition: its batches, each with the offset after it, and where it ends.
    struct Kept { batches: Vec<(i64, Vec<u8>)>, end: i64 }
    fn kept(id: i64, batches: i64, messages: i64, letters: usize) -> Kept {
        let one = |n: i64| {
            // (All partitions are written to at the same time, one a little after the other.)
            let all: Vec<Value> = (0..messages).map(|m| json!({ "time": 1_000_000 + (n * messages + m) * 100 + id, "key": Value::Null, "value": "x".repeat(letters), "headers": [] })).collect();
            let mut batch = kafka::batch(&json!({ "by": Value::Null, "all": all }));
            batch[..8].copy_from_slice(&(n * messages).to_be_bytes());
            ((n + 1) * messages, batch)
        };
        Kept { batches: (0..batches).map(one).collect(), end: batches * messages }
    }
    /// What a broker sends, as Kafka has it since 0.10.1 (KIP-74): of each partition no more than was asked for, the last batch cut off where that is, and nothing if not even one fits;
    /// but one batch whole of the first that has anything.
    fn answers(kept: &[Kept], asked: &Value) -> Result<Told> {
        let (mut bytes, mut said, mut room) = (Vec::new(), Vec::new(), int(&asked["maxBytes"]) as usize);
        for p in list(&asked["topics"][0]["partitions"]) {
            let from = bytes.len();
            let kept = &kept[int(&p["partition"]) as usize];
            let next: Vec<&Vec<u8>> = kept.batches.iter().filter(|(after, _)| *after > int(&p["fetchOffset"])).map(|(_, batch)| batch).collect();
            if let Some(one) = next.first() {
                let most = room.min(int(&p["partitionMaxBytes"]) as usize);
                let all: Vec<u8> = next.iter().flat_map(|batch| batch.iter().copied()).collect();
                if one.len() <= most { bytes.extend(&all[..most.min(all.len())]); } else if from == 0 { bytes.extend(*one); }
            }
            room = room.saturating_sub(bytes.len() - from);
            said.push(json!({ "partitionIndex": p["partition"], "errorCode": 0, "records": [from, bytes.len()] }));
        }
        Ok(Told { is: json!({ "errorCode": 0, "responses": [{ "partitions": said }] }), bytes })
    }

    /// One page of a topic at three brokers, and how often they were asked for it.
    fn page_of(kept: &[Kept], at: &[i64], back: bool, limit: usize) -> (Value, usize) {
        let mut times = 0;
        let parts = kept.iter().enumerate().map(|(id, kept)| { let mut part = Part::new(id as i64, id as i64 % 3, (0, kept.end), at[id]); if back { part.before(limit as i64); } part }).collect();
        let mut ask = |asks: &[(i64, &str, Value)]| { times += 1; assert!(times < 1_000, "it does not get on"); asks.iter().map(|(_, _, asked)| answers(kept, asked)).collect() };
        let said = page(&mut ask, "loans", (parts, Away::new(), back), 0, &Filter::of(&json!({})).unwrap(), None, limit, 1).unwrap();
        (said, times)
    }

    /// Twelve partitions at three brokers, not all as long, and one with nothing in it: read to the end page by page, from both sides.
    fn read_through(messages: i64, letters: usize) {
        let kept: Vec<Kept> = (0..12).map(|id| kept(id, if id == 7 { 0 } else { 1 + id % 3 }, messages, letters)).collect();
        let all: BTreeSet<(i64, i64)> = kept.iter().enumerate().flat_map(|(id, kept)| (0..kept.end).map(move |offset| (id as i64, offset))).collect();
        for back in [false, true] {
            let mut at: Vec<i64> = kept.iter().map(|kept| if back { kept.end } else { 0 }).collect();
            let (mut seen, mut looked, mut last) = (BTreeSet::new(), 0, None);
            loop {
                let (said, _) = page_of(&kept, &at, back, 500);
                for one in list(&said["messages"]) {
                    assert!(seen.insert((int(&one["partition"]), int(&one["offset"]))), "twice: {one}");
                    let time = int(&one["time"]);
                    assert!(last.is_none_or(|last| if back { time <= last } else { time >= last }), "out of its place: {one}");
                    last = Some(time);
                }
                looked += int(&said["looked"]["records"]);
                if said["more"] != true { break; }
                for one in text(&said["next"]).split_once(' ').unwrap().1.split(',') { let (id, to) = one.split_once(':').unwrap(); at[id.parse::<usize>().unwrap()] = to.parse().unwrap(); }
            }
            assert_eq!(all.difference(&seen).count(), 0, "missing, back: {back}");
            assert_eq!((seen.len(), looked), (all.len(), all.len() as i64));
        }
    }

    #[test]
    fn each_message_comes_once_where_a_batch_is_more_than_is_asked_for_at_first() {
        // As a busy topic has them: 110 KB each.
        read_through(370, 290);
    }
    #[test]
    fn each_message_comes_once_where_a_batch_is_more_than_is_ever_asked_for() {
        read_through(3, 500_000);
    }
    #[test]
    fn a_partition_does_not_wait_until_a_long_one_is_read_to_its_end() {
        // Both at the same broker, and each of its answers has room for one batch.
        let kept = [kept(0, 12, 3, 500_000), kept(1, 0, 3, 1), kept(2, 0, 3, 1), kept(3, 1, 3, 500_000)];
        let (said, times) = page_of(&kept, &[0; 4], false, 2);
        assert_eq!(list(&said["messages"]).iter().map(|m| int(&m["partition"])).collect::<Vec<_>>(), [0, 3]);
        assert!(times < 4, "asked {times} times");
    }
}
