//! The context: the single mediator between a component and everything outside it.
//!
//! Every request a component makes of the world arrives at its host, and is decided here:
//! checked against the published composition, and turned into the one thing the host must do.
//! A component cannot name another component; it names a capability it declared, and that is
//! resolved through its episode's committed view. An episode that has left the composition is
//! refused: that is revocation.
//!
//! A request also carries who it is for. Where a component runs in several variants, or for an
//! audience only, a request is shown only its own side of that component, and `who` goes on
//! with every call, so the next component sees the same side.
use crate::after;
use crate::circles;
use crate::counts::{self, Counted};
use crate::data::{allows, assigned, find, knows, reaches, told, Published, Who, NOT_ALLOWED};
use crate::method::looks;
use crate::outside::{self, Way};
use crate::tools::{self, Tool};
use appd_engine::calculus::cap_key;
use appd_engine::{unanswered, EpisodeView, Json, TableEntry};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use ts_rs::TS;

/// What a host does for a component that asked for something.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Step {
    /// Nothing more to do: this is the answer.
    Value { value: Json },
    /// Call this entrypoint of this episode's component.
    Invoke { episode: String, entrypoint: String, method: String, args: Json, who: Who },
    /// Operate on a business entity, with the behaviour of this episode's component. `merge`:
    /// the entity is settled by merge, and this is how each key of it merges. `carried`: this
    /// request already ran at a node that carries what it did to this entity; if the origin
    /// holds what the entity answered there, that is the answer, and nothing is done here.
    #[serde(rename_all = "camelCase")]
    Entity { name: String, episode: String, kind: String, id: String, live: bool, method: String, args: Json, who: Who, merge: Option<BTreeMap<String, String>>, carried: bool },
    /// A business obligation that keeps this component serving while it drains, taken on or
    /// given up. It is the origin's to keep.
    Hold { entry: String, id: String },
    Release { entry: String, id: String },
    /// The time or a new id, for a request that is being run again as it ran at an enrolled
    /// node: what this component (`by`) was given there, or nothing for "make one". Each
    /// component's are kept apart: one that runs here and could not run there (it is embedded
    /// nowhere) takes nothing that was another's.
    /// `within`: asked for within an entity's operation, which may be running elsewhere.
    Input { replay: Option<String>, kind: String, by: String, within: bool },
    /// The next number of a sequence: the scope's one counter of that name. For a request
    /// being run again as it ran at an enrolled node: the number it was given there, if that
    /// node was leased it.
    Sequence { key: String, replay: Option<String> },
    /// Ask a system outside, under a name that is the same in every run of the request (see
    /// `outside`): `by` is who asks, and `to` the system as configured, its secrets by name. Without a
    /// `run`: a GET, which has no name and changes nothing.
    /// `component`: who asks, by the name another application knows it by, whichever variant of
    /// it this is; `person`: whoever used it.
    /// `scope`: the component's. `at_origin`: the origin has an address for the system. If not, it passes the question on to a machine that has one.
    /// `looks`: nothing is changed there ([`Way::looks`]).
    Outside { run: Option<String>, by: String, scope: String, at_origin: bool, component: String, person: Option<String>, system: String, to: Json, way: Way, looks: bool, path: String, body: Json },
    /// Open a connection to a system outside that does not speak HTTP (ADR 115): to `at`, or to where its composition says it is.
    Connect { system: String, to: Json, at: String },
    /// Something this component counts happened, `amount` times. It is kept if the request comes
    /// to something, with the news that it did. Without a `run`, at a node: the origin counts it,
    /// when it runs the request again.
    Count { run: Option<String>, name: String, amount: u32, counted: Counted },
    /// Something happened that others are to hear of. It is kept if the request comes to something, in the same step as
    /// the news that it did. Without a `run`, at a node: the origin keeps it, when it runs the request again.
    Event { run: Option<String>, event: Event },
    /// This run, which is one after a record was changed, is to be followed by another in so many seconds.
    Again { run: String, seconds: u32 },
    /// Which assistants whoever this is for let in to this scope; or (`cut`) one of them is let in no more.
    Assistants { scope: String, subject: String, cut: Option<String> },
    /// Should this request come to nothing, call this component so, to undo what it did.
    Undo { run: Option<String>, by: String, entrypoint: String, method: String, args: Json, who: Who },
}

/// What a component says happened, as others are told: `by` whom, by the name another application knows it by,
/// whichever variant of it this is; `kind`, what it was (`loan.returned`); `key`, what it was about, the same for all
/// that happens to one thing; and what there is to say of it, as JSON.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Event {
    pub by: String,
    pub kind: String,
    pub key: String,
    pub data: String,
}
/// How much there is to say of one, at most.
const EVENT_BYTES: usize = 64 << 10;

/// A value as text: text as it is, nothing as nothing, and all else as JSON.
pub fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn table(p: &Published, me: &EpisodeView, capability: &str, now: u64) -> Result<String, String> {
    if me.provides.contains_key(capability) {
        return Ok(cap_key(&me.scope, capability));
    }
    let provider = me.view.get(capability).and_then(|t| p.episode(&t.episode, now)).ok_or_else(|| format!("{} neither provides nor requires capability \"{capability}\"", me.entry))?;
    Ok(cap_key(&provider.scope, capability))
}

/// What is registered at a capability's key for whoever asks: the entries that reach them,
/// of components they may use (`when`), less the ones that wait. An entry waits while something it refers to is not there for this
/// person (`Operation::refers`): a part of a screen whose screen is offered to someone else
/// waits for everyone it is not offered to.
pub fn there<'a>(p: &'a Published, who: &Who, key: &str) -> Vec<&'a TableEntry> {
    let reached: Vec<&TableEntry> = p.snapshot.tables.get(key).map(Vec::as_slice).unwrap_or_default().iter()
        .filter(|e| p.snapshot.episodes.get(&e.episode).is_some_and(|ep| reaches(who, ep, e.phase) && allows(who, ep)))
        .collect();
    if reached.iter().all(|e| e.refers.is_empty()) {
        return reached;
    }
    let waits = unanswered(&reached.iter().map(|e| (e.op.as_str(), e.id.as_str(), e.refers.as_slice())).collect::<Vec<_>>());
    reached.into_iter().zip(waits).filter(|(_, waits)| waits.is_empty()).map(|(e, _)| e).collect()
}

/// Who is handed the time or an id: a component, or a component within an entity's operation.
pub fn asker(entry: &str, who: &Who) -> String {
    who.within.as_ref().map_or_else(|| entry.to_string(), |entity| format!("{entry}|{entity}"))
}

/// Decide one request a component made. `episode` is the episode the component is; `from` is
/// who the request it is handling is for.
///
/// What `call`, `own`, `invokeEntry` and `entries` come to is asked for again and again, and a host may remember it for as long as the
/// composition stays (`stepOf` in framework/host/src/context.ts). It goes by the composition, by which component asks and for what,
/// and by `chosen` and `holds` of whoever the request is for: by nothing else of them, by the time only where something that has left is
/// involved, and `args` and `who` are handed on as they came. Two tests below hold that: change it here, and there.
pub fn step(p: &Published, app: &str, episode: &str, from: Option<&Who>, request: &Value, now: u64) -> Result<Step, String> {
    let me = p.episode(episode, now).ok_or_else(|| format!("revoked: {episode} is no longer part of the composition"))?;
    let who = assigned(p, from);
    let args = || request.get("args").filter(|a| !a.is_null()).cloned().unwrap_or_else(|| json!([]));
    match request["op"].as_str().unwrap_or("") {
        "input" => Ok(Step::Input { replay: who.replay.clone(), kind: text(&request["kind"]), by: asker(&me.entry, &who), within: who.within.is_some() }),

        // Who the request is for, as the scope's identity component said where it entered: an
        // account, a visitor, or nobody. A component cannot be told otherwise by a caller.
        "subject" => Ok(Step::Value { value: json!(who.subject) }),

        // Whoever the request is made for, if they are there and showed who they are: their
        // account, what they agreed to, and the names of the records their device showed.
        // Checked by the host; a caller cannot set it. Only for a component that has to do with
        // the people of the scope that account is from: to any other, nobody is there.
        "presented" => Ok(Step::Value { value: json!(who.presented.filter(|shown| knows(p, me, &shown.scope, now))) }),

        // Use a capability this component declared.
        "call" => {
            let capability = text(&request["capability"]);
            let target = me.view.get(&capability).ok_or_else(|| if me.without.contains(&capability) { format!("[404] nobody offers \"{capability}\" here") } else { format!("{} does not require capability \"{capability}\"", me.entry) })?;
            // (A node is not told of what is not for whoever uses it: nodes.rs, `bundle`.)
            let hidden = || format!("[403] \"{capability}\": {NOT_ALLOWED}");
            if target.episode.is_empty() {
                return Err(hidden());
            }
            let provider = p.episode(&target.episode, now).ok_or_else(|| format!("capability \"{capability}\" is unavailable"))?;
            if !allows(&who, provider) {
                return Err(hidden());
            }
            Ok(Step::Invoke { episode: provider.key.clone(), entrypoint: target.entrypoint.clone(), method: text(&request["method"]), args: args(), who })
        }

        // Ask another entrypoint of its own (ADR 137): itself and nobody else, in the version that is asking, also where others are given
        // another one. Nobody else can: a component is reached at what it provides, serves or registered.
        "own" => Ok(Step::Invoke { episode: me.key.clone(), entrypoint: text(&request["entrypoint"]), method: text(&request["method"]), args: args(), who }),

        // Read what has been registered with a capability this component provides or requires: all of it, or only where one
        // property of the data (`where`) is this (`is`), so that whoever has many is not sent them all for the few they need.
        "entries" if me.without.contains(&text(&request["capability"])) => Ok(Step::Value { value: json!([]) }),
        "entries" => {
            let key = table(p, me, &text(&request["capability"]), now)?;
            let (operation, property) = (request["operation"].as_str(), request["where"].as_str());
            // (Which release registered it: the one that whoever asks is given, where there are two.)
            let release = |e: &TableEntry| p.snapshot.episodes.get(&e.episode).map(|ep| json!({ "name": ep.artifact.name, "version": ep.artifact.version }));
            let entries = there(p, &who, &key).into_iter()
                .filter(|e| operation.is_none_or(|op| e.op == op) && property.is_none_or(|name| e.data[name] == request["is"]))
                .map(|e| json!({ "ref": format!("{}|{}|{}", e.owner, e.op, e.id), "owner": e.owner, "operation": e.op, "id": e.id, "data": e.data, "callable": e.handler.is_some(), "release": release(e) }))
                .collect();
            Ok(Step::Value { value: Value::Array(entries) })
        }

        // A provider calls back the component behind one of its registrations.
        "invokeEntry" => {
            let capability = text(&request["capability"]);
            if !me.provides.contains_key(&capability) {
                return Err(format!("{} does not provide capability \"{capability}\"", me.entry));
            }
            let reference = text(&request["ref"]);
            let table = cap_key(&me.scope, &capability);
            let entry = p.callable(&table, now).find(|e| format!("{}|{}|{}", e.owner, e.op, e.id) == reference)
                .ok_or_else(|| format!("no registration {reference} with \"{capability}\""))?;
            let handler = entry.handler.as_ref().ok_or_else(|| format!("registration {reference} has no handler to call"))?;
            let owner = p.episode(&entry.episode, now).filter(|ep| reaches(&who, ep, entry.phase) && allows(&who, ep)).ok_or_else(|| format!("registration {reference} is no longer available"))?;
            Ok(Step::Invoke { episode: owner.key.clone(), entrypoint: handler.clone(), method: text(&request["method"]), args: args(), who })
        }

        // Operate on a business entity of a kind this component implements.
        "entity" => {
            let kind = text(&request["kind"]);
            if !me.entities.contains_key(&kind) {
                return Err(format!("{} does not implement entity kind \"{kind}\"", me.entry));
            }
            let id = text(&request["id"]);
            let merge = me.entities[&kind].merge.clone();
            let carried = merge.is_some() && who.replay.is_some() && who.undoes.is_none() && who.carried.contains(&me.scope);
            let name = format!("{app}/{}/{kind}/{id}", me.scope);
            // It does one operation after another: whoever is in it already would wait for themselves.
            let is_in: Vec<&str> = who.around.iter().chain(&who.within).map(String::as_str).collect();
            if let Some(refused) = circles::round(&is_in, &name) {
                return Err(refused);
            }
            let who = Who { around: is_in.into_iter().map(str::to_string).collect(), within: Some(name.clone()), ..who };
            Ok(Step::Entity { name, episode: me.key.clone(), kind, id, live: p.live(episode), method: text(&request["method"]), args: args(), who, merge, carried })
        }

        // The next of the numbers this component hands out.
        "sequence" => {
            let name = text(&request["name"]);
            if !me.sequences.contains_key(&name) {
                return Err(format!("{} does not hand out numbers \"{name}\": its manifest says which it does", me.entry));
            }
            Ok(Step::Sequence { key: appd_engine::calculus::sequence_key(&me.scope, &name), replay: who.replay.clone() })
        }

        // Something happened that this component said it counts. Only a change is kept until it is
        // over and run once in the end, so only a change is counted; and an entity's operation
        // may run in another process than the request it is part of.
        "count" if who.within.is_some() => Err("an entity counts nothing: the component does, before or after".into()),
        "count" if who.look.is_some() => Err("[405] only a change is counted, and this request only looks".into()),
        "count" => {
            let name = text(&request["name"]);
            if !me.counts.contains_key(&name) {
                return Err(format!("{} does not count \"{name}\": its manifest says what it counts", me.entry));
            }
            let amount = request["amount"].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or("what is counted is a whole number, not below 0")?;
            let counted = Counted { by: me.entry.clone(), version: me.artifact.version.clone(), arms: counts::arms(p, &who) };
            Ok(Step::Count { run: who.replay, name, amount, counted })
        }

        // Something happened that others are to hear of. As with a count: if the request comes to something, and once.
        "event" if who.within.is_some() => Err("an entity tells of no event: the component does, before or after".into()),
        "event" if who.look.is_some() => Err("[405] an event is something that changed, and this request only looks".into()),
        "event" if who.undoes.is_some() => Err("what is undone tells of no event: what it undoes was told to nobody".into()),
        "event" => {
            let (kind, key, data) = (text(&request["kind"]), text(&request["key"]), request["data"].to_string());
            if kind.is_empty() || kind.len() > 100 || !kind.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b)) {
                return Err(format!("\"{kind}\" is no kind of event: it has 1 to 100 letters, digits, dots, - and _, as in \"loan.returned\""));
            }
            if key.is_empty() || key.len() > 200 {
                return Err(format!("the event {kind} has to say what it is about, in 1 to 200 characters"));
            }
            if data.len() > EVENT_BYTES {
                return Err(format!("the event {kind} says {} KB, and may say {}: say where the rest is", data.len() >> 10, EVENT_BYTES >> 10));
            }
            Ok(Step::Event { run: who.replay, event: Event { by: me.family.clone(), kind, key, data } })
        }

        // What is run because a record was changed asks to be run again after a while (after.rs).
        "again" if who.within.is_some() => Err("an entity asks for no other run: the component does, before or after".into()),
        "again" => {
            let run = who.replay.filter(|run| run.starts_with(after::NAMED)).ok_or("[405] only what is run after a record was changed (\"after\" in a manifest) asks to be run again")?;
            let seconds = request["seconds"].as_u64().filter(|s| (1..=after::LONGEST_S).contains(s)).and_then(|s| u32::try_from(s).ok()).ok_or("[422] when to run it again is a number of seconds, from 1 to 30 days")?;
            Ok(Step::Again { run, seconds })
        }

        // A system outside is asked to change something only for a change that is kept until it is over; and none is from
        // within an entity's operation, which would keep everybody else who wants it waiting.
        "outside" | "undo" if who.within.is_some() => Err("an entity asks nothing of the outside and promises no undoing: the component does, before or after".into()),
        "outside" => {
            let (system, path, way) = (text(&request["system"]), text(&request["path"]), Way::of(request)?);
            if !way.looks() && who.replay.is_none() {
                return Err("[405] only a change asks something of the outside that may change something there, and this request only looks".into());
            }
            let to = outside::place(&me.config, &system, &path)?;
            Ok(Step::Outside { run: who.replay.filter(|_| way.named()), by: me.entry.clone(), scope: me.scope.clone(), at_origin: outside::at_origin(&to), component: format!("{app}/{}", me.family), person: who.subject, system, to, way, looks: way.looks(), path, body: request["body"].clone() })
        }
        // One that speaks a protocol of its own may be asked by who only looks as well: what a question does there is known to
        // the component that writes it, and to nobody here. So nothing said there is done once and no more, either: a
        // change that is run again says it again.
        "connect" if who.within.is_some() => Err("an entity asks nothing of the outside: the component does, before or after".into()),
        "connect" => {
            let system = text(&request["system"]);
            Ok(Step::Connect { to: outside::place(&me.config, &system, "/")?, system, at: text(&request["at"]) })
        }
        "undo" => Ok(Step::Undo { run: who.replay.clone(), by: me.entry.clone(), entrypoint: text(&request["entrypoint"]), method: text(&request["method"]), args: args(), who }),

        // Use one of a shell's tools as whoever this request is for: the application's own
        // assistant does (ADR 64). Which shells' tools a component is handed is its composition's
        // to say (`tools` in its configuration). A tool is one the shell offers this person; its
        // input is checked as an outside assistant's is; and what is done is the tool's own
        // route, asked as that person. Only a tool that looks: one that changes something is
        // the person's own to press, and no component presses it for them.
        "tool" => {
            let (shell, name, input) = (text(&request["shell"]), text(&request["name"]), &request["input"]);
            if !me.config["tools"].as_array().is_some_and(|handed| handed.iter().any(|s| s.as_str() == Some(shell.as_str()))) {
                return Err(format!("[403] {} is not handed the tools of \"{shell}\": its composition says which it is, in \"tools\"", me.entry));
            }
            if who.subject.is_none() {
                return Err("[401] a tool is used as someone: sign in first".into());
            }
            let key = table(p, me, &shell, now)?;
            let scope = key.strip_suffix(&format!("/cap:{shell}")).unwrap_or_default().to_string();
            let offered: Vec<Tool> = there(p, &who, &key).into_iter()
                .filter(|e| e.op == "tool")
                .filter_map(|e| serde_json::from_value(json!({ "name": e.id, "description": e.data["description"], "method": e.data["method"], "path": e.data["path"], "input": e.data["input"], "acts": e.data["acts"] == json!(true) })).ok())
                .collect();
            let Some(tool) = tools::offered(&offered).into_iter().find(|t| t.name == name) else {
                return Err(format!("[404] there is no tool \"{name}\""));
            };
            if tool.acts || !looks(&tool.method) {
                return Err(format!("[403] {name} changes something: that is the person's own to do, by pressing it, and no component does it for them"));
            }
            tools::check(&tool.input, input).map_err(|wrong| format!("[422] {wrong}"))?;
            let call = tools::request_of(tool, input, Value::Null).map_err(|wrong| format!("[422] {wrong}"))?;
            let (path, query) = call.path.split_once('?').unwrap_or((call.path.as_str(), ""));
            let Some((route, ep, found)) = find(p, &who, &call.method, &scope, path, now) else {
                return Err(format!("[404] nothing in scope \"{scope}\" serves {} {path}", call.method));
            };
            // What was put into it may be where somebody else serves something, who offered that to no assistant.
            if tools::strays(&[tool.path.clone()], &route.path, path) {
                return Err(format!("[422] what was put into {name} leads to something that is not it"));
            }
            if !allows(&who, ep) {
                return Err(format!("[403] {NOT_ALLOWED}"));
            }
            let args = json!([told(route, &found, &call.method, path, query, call.body.map_or(Value::Null, |body| serde_json::from_str(&body).unwrap_or_default()), None)]);
            Ok(Step::Invoke { episode: ep.key.clone(), entrypoint: route.entrypoint.clone(), method: "fetch".into(), args, who })
        }

        // Which assistants somebody let in, and one of them let in no more (ADR 109): for them to see and to decide, where
        // a component shows them. Which component of a scope is handed that is its composition's to say.
        "assistants" | "cutOff" => {
            if me.config["assistants"] != json!(true) {
                return Err(format!("[403] {} is not handed the assistants that people let in: its composition says which is, with \"assistants\": true", me.entry));
            }
            if who.within.is_some() {
                return Err("an entity asks nothing about assistants: the component does, before or after".into());
            }
            let cut = (request["op"] == json!("cutOff")).then(|| text(&request["id"]));
            if cut.is_some() && who.look.is_some() {
                return Err("[405] only a change cuts an assistant off, and this request only looks".into());
            }
            match who.subject {
                Some(subject) => Ok(Step::Assistants { scope: me.scope.clone(), subject, cut }),
                None if cut.is_none() => Ok(Step::Value { value: json!([]) }),
                None => Err("[401] an assistant is cut off by whoever let it in: sign in first".into()),
            }
        }

        "hold" => Ok(Step::Hold { entry: me.entry.clone(), id: text(&request["id"]) }),
        "release" => Ok(Step::Release { entry: me.entry.clone(), id: text(&request["id"]) }),

        other => Err(format!("unknown context operation \"{other}\"")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use appd_engine::audience::Assigned;

    /// A board with a page that is offered in two arms, a note on that page, a note on a page
    /// nobody has, and a note that is on no page in particular.
    fn board() -> Published {
        let ep = |entry: &str, family: &str| json!({
            "key": format!("{entry}#1"), "entry": entry, "scope": "main", "name": entry, "family": family, "arm": entry,
            "seq": 1, "state": "active", "artifact": { "name": entry, "version": "1.0.0", "digest": "d" }, "config": null, "view": {}, "provides": {}, "entities": {},
        });
        let episodes: serde_json::Map<String, Value> = [ep("main/news", "main/news"), ep("main/news~next", "main/news"), ep("main/weather", "main/weather")].into_iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep)).collect();
        let entry = |owner: &str, op: &str, id: &str, refers: Value| json!({ "owner": owner, "op": op, "id": id, "data": {}, "handler": null, "episode": format!("{owner}#1"), "phase": "offer", "refers": refers });
        let on = |page: &str| json!([{ "field": "page", "op": "page", "id": page }]);
        let table = json!([
            entry("main/news~next", "page", "news", json!([])),
            entry("main/weather", "note", "forecast", on("news")),
            entry("main/weather", "note", "lost", on("nowhere")),
            entry("main/weather", "note", "everywhere", json!([])),
        ]);
        serde_json::from_value(json!({ "episodes": episodes, "routes": {}, "tables": { "main/cap:board": table }, "splits": {}, "generation": 1, "grace": {} })).unwrap()
    }

    fn given(arm: &str) -> Who {
        Who { chosen: [("main/news".to_string(), Assigned { arm: arm.to_string(), offered: true })].into(), ..Who::default() }
    }

    #[test]
    fn whom_somebody_let_in_is_for_the_component_that_is_handed_it() {
        let mut p = board();
        let ada = Who { subject: Some("ada".into()), ..Who::default() };
        let asks = |p: &Published, who: &Who, request: Value| step(p, "library", "main/news#1", Some(who), &request, 0);
        assert!(asks(&p, &ada, json!({ "op": "assistants" })).unwrap_err().starts_with("[403] main/news is not handed the assistants"));
        p.snapshot.episodes.get_mut("main/news#1").unwrap().config = json!({ "assistants": true });
        let said = |step: Result<Step, String>| serde_json::to_value(step.unwrap()).unwrap();
        assert_eq!(said(asks(&p, &ada, json!({ "op": "assistants" }))), json!({ "do": "assistants", "scope": "main", "subject": "ada", "cut": null }));
        assert_eq!(said(asks(&p, &ada, json!({ "op": "cutOff", "id": "q1" })))["cut"], "q1");
        // Whoever only looks changes nothing, and nobody let nobody in.
        let looks = Who { look: Some("l".into()), ..ada.clone() };
        assert!(asks(&p, &looks, json!({ "op": "cutOff", "id": "q1" })).unwrap_err().starts_with("[405]"));
        assert_eq!(said(asks(&p, &Who::default(), json!({ "op": "assistants" }))), json!({ "do": "value", "value": [] }));
        assert!(asks(&p, &Who::default(), json!({ "op": "cutOff", "id": "q1" })).unwrap_err().starts_with("[401]"));
    }

    #[test]
    fn whoever_asks_for_some_registrations_is_given_those_and_what_waits_is_left_out_as_before() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().provides.insert("board".into(), serde_json::from_value(json!({ "entrypoint": "Board" })).unwrap());
        let table = p.snapshot.tables.get_mut("main/cap:board").unwrap();
        for (entry, page) in table.iter_mut().zip([json!("news"), json!("news"), json!("news"), json!({ "every": true })]) {
            entry.data = json!({ "page": page });
        }
        let asks = |more: Value| {
            let mut request = json!({ "op": "entries", "capability": "board", "operation": "note" });
            request.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            let said = serde_json::to_value(step(&p, "library", "main/news#1", None, &request, 0).unwrap()).unwrap();
            said["value"].as_array().unwrap().iter().map(|e| text(&e["id"])).collect::<Vec<_>>()
        };
        for (more, given) in [
            // (The note that is lost says so as well, and waits for its page.)
            (json!({ "where": "page", "is": "news" }), vec!["forecast"]), (json!({ "where": "page", "is": { "every": true } }), vec!["everywhere"]),
            (json!({ "where": "page", "is": "new" }), vec![]), (json!({ "where": "by", "is": "ada" }), vec![]), (json!({}), vec!["forecast", "everywhere"]),
        ] {
            assert_eq!(asks(more.clone()), given, "{more}");
        }
    }

    #[test]
    fn what_nobody_offers_is_not_found_by_whoever_can_do_without_it() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().without = vec!["archive".into()];
        let asks = |request: Value| step(&p, "library", "main/news#1", None, &request, 0).map(|step| serde_json::to_value(step).unwrap());
        assert_eq!(asks(json!({ "op": "call", "capability": "archive", "method": "find" })).unwrap_err(), "[404] nobody offers \"archive\" here");
        assert_eq!(asks(json!({ "op": "entries", "capability": "archive" })).unwrap()["value"], json!([]));
        // Another it never said it uses.
        assert_eq!(asks(json!({ "op": "call", "capability": "safe", "method": "open" })).unwrap_err(), "main/news does not require capability \"safe\"");
    }

    #[test]
    fn what_a_component_asks_itself_goes_to_itself_in_the_version_that_asks() {
        let mut p = board();
        let asks = |p: &Published, episode: &str, who: &Who, now: u64| step(p, "app", episode, Some(who), &json!({ "op": "own", "entrypoint": "Page", "method": "set", "args": [1] }), now);
        // Whichever of the two this person is given: a request may be running in the other one already.
        for arm in ["main/news", "main/news~next"] {
            for episode in ["main/news#1", "main/news~next#1"] {
                let who = Who { subject: Some("ada".into()), generation: 1, ..given(arm) };
                let said = asks(&p, episode, &who, 0);
                assert!(matches!(&said, Ok(Step::Invoke { episode: to, entrypoint, method, args, who: on }) if to == episode && entrypoint == "Page" && method == "set" && args == &json!([1]) && on == &who), "{said:?}");
            }
        }
        // One that was replaced finishes with itself what it began, and not with the one that came after it.
        let old = p.snapshot.episodes.remove("main/news#1").unwrap();
        p.snapshot.episodes.insert("main/news#2".into(), EpisodeView { key: "main/news#2".into(), ..old.clone() });
        p.grace.insert("main/news#1".into(), crate::data::Graced { episode: old, expires_at: 100, registered: Default::default() });
        assert!(matches!(asks(&p, "main/news#1", &given("main/news"), 99), Ok(Step::Invoke { episode, .. }) if episode == "main/news#1"));
        assert!(asks(&p, "main/news#1", &given("main/news"), 100).unwrap_err().starts_with("revoked"));
    }

    #[test]
    fn a_record_that_asks_itself_by_way_of_its_component_is_refused_as_by_any_other_way() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().entities.insert("page".into(), serde_json::from_value(json!({ "schema": 1, "reads": [] })).unwrap());
        let turns = |who: &Who| step(&p, "app", "main/news#1", Some(who), &json!({ "op": "entity", "kind": "page", "id": "one", "method": "turn" }), 0);
        let Ok(Step::Entity { who: within, .. }) = turns(&given("main/news")) else { panic!("it is asked") };
        let Ok(Step::Invoke { who: on, .. }) = step(&p, "app", "main/news#1", Some(&within), &json!({ "op": "own", "entrypoint": "Page", "method": "turn" }), 0) else { panic!("its component is asked") };
        assert!(turns(&on).unwrap_err().starts_with("[508]"), "{:?}", turns(&on));
    }

    #[test]
    fn an_entry_waits_for_whoever_is_not_offered_what_it_refers_to() {
        let p = board();
        let ids = |who: &Who| there(&p, who, "main/cap:board").into_iter().map(|e| e.id.as_str()).collect::<Vec<_>>();
        // Someone in the new page's audience has the page and the note on it.
        assert_eq!(ids(&given("main/news~next")), ["news", "forecast", "everywhere"]);
        // Someone outside it has neither: the note is not shown on a page they do not have.
        assert_eq!(ids(&given("main/news")), ["everywhere"]);
        // A note on a page nobody has is there for nobody.
        assert!(!ids(&given("main/news~next")).contains(&"lost"));
    }

    #[test]
    fn an_entry_says_which_release_registered_it_for_whoever_asks() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().provides.insert("board".into(), serde_json::from_value(json!({ "entrypoint": "Board" })).unwrap());
        // A component whose name here is not its artifact's, in two releases that register the same.
        for (episode, version) in [("main/news#1", "1.0.0"), ("main/news~next#1", "1.1.0")] {
            p.snapshot.episodes.get_mut(episode).unwrap().artifact = serde_json::from_value(json!({ "name": "bulletin", "version": version, "digest": version })).unwrap();
        }
        let table = p.snapshot.tables.get_mut("main/cap:board").unwrap();
        let first = TableEntry { owner: "main/news".into(), episode: "main/news#1".into(), ..table[0].clone() };
        table.insert(0, first);
        let releases = |arm: &str| {
            let who = Who { generation: 1, ..given(arm) };
            let said = serde_json::to_value(step(&p, "library", "main/news#1", Some(&who), &json!({ "op": "entries", "capability": "board", "operation": null }), 0).unwrap()).unwrap();
            said["value"].as_array().unwrap().iter().map(|e| (e["id"].clone(), e["release"].clone())).collect::<Vec<_>>()
        };
        let bulletin = |version: &str| (json!("news"), json!({ "name": "bulletin", "version": version }));
        let weather = |id: &str| (json!(id), json!({ "name": "main/weather", "version": "1.0.0" }));
        assert_eq!(releases("main/news"), [bulletin("1.0.0"), weather("forecast"), weather("everywhere")]);
        // Whoever is given the second early is told that it is the second, and of no other.
        assert_eq!(releases("main/news~next"), [bulletin("1.1.0"), weather("forecast"), weather("everywhere")]);
    }

    #[test]
    fn what_a_component_had_registered_can_be_called_for_as_long_as_it_can() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().provides.insert("board".into(), serde_json::from_value(json!({ "entrypoint": "Board" })).unwrap());
        p.snapshot.tables.get_mut("main/cap:board").unwrap()[3].handler = Some("Note".into());
        let who = Who { generation: 1, ..given("main/news") };
        let call = |p: &Published, now: u64| step(p, "app", "main/news#1", Some(&who), &json!({ "op": "invokeEntry", "capability": "board", "ref": "main/weather|note|everywhere", "method": "", "args": [] }), now);
        assert!(matches!(call(&p, 0), Ok(Step::Invoke { episode, .. }) if episode == "main/weather#1"));
        // It leaves, and may finish what is under way until 100.
        let (episode, mut table) = (p.snapshot.episodes.remove("main/weather#1").unwrap(), p.snapshot.tables.remove("main/cap:board").unwrap());
        let left = table.split_off(1);
        p.snapshot.tables.insert("main/cap:board".into(), table);
        p.grace.insert("main/weather#1".into(), crate::data::Graced { episode, expires_at: 100, registered: [("main/cap:board".to_string(), left)].into() });
        assert!(matches!(call(&p, 99), Ok(Step::Invoke { episode, .. }) if episode == "main/weather#1"));
        assert!(call(&p, 100).unwrap_err().contains("no registration"));
        // Nobody finds it any more.
        assert!(there(&p, &who, "main/cap:board").is_empty());
    }

    /// The three that a host remembers, as the board asks them and as the weather does, which was given the board.
    fn remembered() -> (Published, Vec<(&'static str, Value)>) {
        let mut p = board();
        let provided = |entrypoint: &str| serde_json::from_value(json!({ "entrypoint": entrypoint })).unwrap();
        p.snapshot.episodes.get_mut("main/news#1").unwrap().provides.insert("board".into(), provided("Board"));
        p.snapshot.episodes.get_mut("main/weather#1").unwrap().view.insert("board".into(), serde_json::from_value(json!({ "episode": "main/news#1", "entrypoint": "Board" })).unwrap());
        for entry in p.snapshot.tables.get_mut("main/cap:board").unwrap() {
            entry.handler = Some("Note".into());
        }
        // What only some may use, and what is only for those a condition holds for.
        p.snapshot.episodes.get_mut("main/news~next#1").unwrap().when.push("main/cap:member".into());
        let asked = vec![
            ("main/weather#1", json!({ "op": "call", "capability": "board", "method": "pinned", "args": ["a", 1] })),
            ("main/news~next#1", json!({ "op": "own", "entrypoint": "Page", "method": "set", "args": ["a", 1] })),
            ("main/weather#1", json!({ "op": "entries", "capability": "board", "operation": "note" })),
            ("main/news#1", json!({ "op": "entries", "capability": "board", "operation": null })),
            ("main/news#1", json!({ "op": "invokeEntry", "capability": "board", "ref": "main/weather|note|everywhere", "method": "render", "args": [{ "b": 2 }] })),
            ("main/news#1", json!({ "op": "invokeEntry", "capability": "board", "ref": "main/news~next|page|news", "method": "render", "args": [] })),
        ];
        (p, asked)
    }
    /// What it came to but for what is only handed on.
    fn came_to(said: Result<Step, String>) -> Value {
        let mut said = said.map_or_else(|refused| json!({ "refused": refused }), |step| serde_json::to_value(step).unwrap());
        for handed_on in ["args", "who"] {
            said.as_object_mut().unwrap().remove(handed_on);
        }
        said
    }

    #[test]
    fn what_a_host_remembers_goes_by_two_things_of_whoever_asks() {
        let (p, asked) = remembered();
        let mut different = std::collections::BTreeSet::new();
        for arm in ["main/news", "main/news~next"] {
            for holds in [vec![], vec!["main/cap:member".to_string()]] {
                let one = Who { generation: 1, holds: holds.clone(), ..given(arm) };
                // Every field by its name: whoever adds one says here whether what is remembered goes by it.
                let other = Who {
                    chosen: one.chosen.clone(), holds, generation: 1,
                    subject: Some("ada".into()), watch: Some("0abc/1".into()), replay: Some("once:1#1.x".into()), look: Some("7".into()), carried: vec!["main".into()], followed: vec!["app/main/note/1".into()],
                    undoes: Some("once:0".into()), presented: Some(crate::present::Presenter { subject: "ada".into(), scope: "main".into(), ..Default::default() }), within: Some("app/main/note/1".into()), around: vec!["app/main/note/0".into()],
                };
                for (episode, request) in &asked {
                    let first = came_to(step(&p, "app", episode, Some(&one), request, 0));
                    assert_eq!(first, came_to(step(&p, "app", episode, Some(&other), request, u64::MAX)), "{request}");
                    let mut otherwise = request.clone();
                    otherwise["args"] = json!(["something else"]);
                    assert_eq!(first, came_to(step(&p, "app", episode, Some(&one), &otherwise, 0)), "{request}");
                    different.insert(first.to_string());
                }
            }
        }
        // (And they do go by these two: it is not that everybody is told the same.)
        assert!(different.len() > asked.len(), "{different:?}");
    }

    #[test]
    fn what_a_host_remembers_is_handed_on_with_what_came_with_it() {
        let (p, asked) = remembered();
        let who = Who { generation: 1, subject: Some("ada".into()), look: Some("7".into()), ..given("main/news") };
        for (episode, request) in asked.iter().filter(|(_, request)| request["op"] != "entries") {
            if let Ok(Step::Invoke { args, who: on, .. }) = step(&p, "app", episode, Some(&who), request, 0) {
                assert_eq!((&args, &on), (&request["args"], &who));
            }
        }
        let nothing = step(&p, "app", "main/weather#1", Some(&who), &json!({ "op": "call", "capability": "board", "method": "pinned" }), 0);
        assert!(matches!(nothing, Ok(Step::Invoke { args, .. }) if args == json!([])));
    }

    #[test]
    fn what_is_put_into_a_tool_leads_nowhere_but_to_that_tool() {
        let mut p = board();
        let news = p.snapshot.episodes.get_mut("main/news#1").unwrap();
        news.provides.insert("board".into(), serde_json::from_value(json!({ "entrypoint": "Board" })).unwrap());
        news.config = json!({ "tools": ["board"] });
        let input = json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] });
        let tool = json!({ "owner": "main/weather", "op": "tool", "id": "a_note", "handler": null, "episode": "main/weather#1", "phase": "offer", "refers": [], "data": { "description": "A note", "method": "GET", "path": "/notes/{id}", "input": input } });
        p.snapshot.tables.get_mut("main/cap:board").unwrap().push(serde_json::from_value(tool).unwrap());
        let served = |path: &str, entrypoint: &str| serde_json::from_value(json!({ "method": "GET", "path": path, "episode": "main/weather#1", "entrypoint": entrypoint, "phase": "service", "open": false })).unwrap();
        p.snapshot.routes.insert("main".into(), vec![served("/notes/all", "All"), served("/notes/:id", "One"), served("/notes", "List")]);
        let who = Who { subject: Some("robin".into()), generation: 1, ..given("main/news") };
        let used = |id: &str| step(&p, "app", "main/news#1", Some(&who), &json!({ "op": "tool", "shell": "board", "name": "a_note", "input": { "id": id } }), 0);
        assert!(matches!(used("7"), Ok(Step::Invoke { entrypoint, .. }) if entrypoint == "One"));
        for id in ["all", "", ".."] {
            assert!(used(id).unwrap_err().starts_with("[422]"), "{id:?}");
        }
    }

    #[test]
    fn only_what_is_run_after_a_record_was_changed_asks_to_be_run_again() {
        let p = board();
        let asks = |who: &Who, seconds: Value| step(&p, "library", "main/news#1", Some(who), &json!({ "op": "again", "seconds": seconds }), 0);
        let after = Who { replay: Some("after:main/note/7:5#0.ab".into()), ..Who::default() };
        assert_eq!(serde_json::to_value(asks(&after, json!(60)).unwrap()).unwrap(), json!({ "do": "again", "run": "after:main/note/7:5#0.ab", "seconds": 60 }));
        for wrong in [json!(0), json!(-1), json!(1.5), json!("60"), json!(null), json!(31 * 24 * 3_600)] {
            assert!(asks(&after, wrong).unwrap_err().starts_with("[422]"));
        }
        for other in [Who::default(), Who { replay: Some("once:abc#0.ab".into()), ..Who::default() }, Who { look: Some("l".into()), ..Who::default() }] {
            assert!(asks(&other, json!(60)).unwrap_err().starts_with("[405]"));
        }
        assert!(asks(&Who { within: Some("library/main/note/7".into()), ..after }, json!(60)).unwrap_err().contains("before or after"));
    }

    #[test]
    fn a_component_counts_what_its_manifest_says_and_only_in_a_change() {
        let mut p = board();
        p.snapshot.episodes.get_mut("main/weather#1").unwrap().counts.insert("seen".into(), "Forecasts seen".into());
        let change = Who { replay: Some("r#0.a".into()), generation: 1, ..given("main/news~next") };
        let ask = |who: &Who, name: &str, amount: Value| step(&p, "app", "main/weather#1", Some(who), &json!({ "op": "count", "name": name, "amount": amount }), 0);
        let Ok(Step::Count { run, name, amount, counted }) = ask(&change, "seen", json!(2)) else { panic!("it is counted") };
        assert_eq!((run.as_deref(), name.as_str(), amount), (Some("r#0.a"), "seen", 2));
        assert_eq!((counted.by.as_str(), counted.arms["main/news"].as_str()), ("main/weather", "main/news~next@1.0.0"), "whose side it is on is another component's");
        assert!(ask(&change, "sold", json!(1)).unwrap_err().contains("does not count \"sold\""));
        assert!(ask(&change, "seen", json!(-1)).is_err());
        assert!(ask(&Who { replay: None, ..change.clone() }, "seen", json!(1)).is_ok(), "a change at a node has no run of its own");
        assert!(ask(&Who { look: Some(String::new()), ..change.clone() }, "seen", json!(1)).unwrap_err().starts_with("[405]"), "it only looks");
        assert!(ask(&Who { within: Some("app/main/tally/first".into()), ..change.clone() }, "seen", json!(1)).is_err());
    }

    #[test]
    fn a_component_tells_of_what_happened_only_in_a_change() {
        let p = board();
        let change = Who { replay: Some("r#0.a".into()), generation: 1, ..given("main/news~next") };
        let ask = |who: &Who, kind: &str, key: &str, data: Value| step(&p, "app", "main/weather#1", Some(who), &json!({ "op": "event", "kind": kind, "key": key, "data": data }), 0);
        let Ok(Step::Event { run, event }) = ask(&change, "rain.began", "oslo", json!({ "mm": 3 })) else { panic!("it is told") };
        assert_eq!((run.as_deref(), event.by.as_str(), event.kind.as_str(), event.key.as_str(), event.data.as_str()), (Some("r#0.a"), "main/weather", "rain.began", "oslo", "{\"mm\":3}"));
        for (kind, key) in [("", "oslo"), ("rain began", "oslo"), ("rain.began", "")] {
            assert!(ask(&change, kind, key, json!({})).is_err(), "{kind:?} of {key:?}");
        }
        assert!(ask(&change, "rain.began", "oslo", json!("x".repeat(EVENT_BYTES))).unwrap_err().contains("64"));
        assert!(ask(&Who { replay: None, ..change.clone() }, "rain.began", "oslo", json!({})).is_ok(), "a change at a node has no run of its own");
        assert!(ask(&Who { look: Some(String::new()), ..change.clone() }, "rain.began", "oslo", json!({})).unwrap_err().starts_with("[405]"), "it only looks");
        assert!(ask(&Who { undoes: Some("r".into()), ..change.clone() }, "rain.began", "oslo", json!({})).is_err());
        assert!(ask(&Who { within: Some("app/main/tally/first".into()), ..change }, "rain.began", "oslo", json!({})).is_err());
    }

    #[test]
    fn a_request_is_in_every_record_it_was_asked_from_and_comes_back_to_none_of_them() {
        let mut p = board();
        for entry in ["main/news#1", "main/weather#1"] {
            p.snapshot.episodes.get_mut(entry).unwrap().entities.insert("page".into(), serde_json::from_value(json!({ "schema": 1, "reads": [] })).unwrap());
        }
        let asks = |who: &Who, episode: &str, id: &str| match step(&p, "app", episode, Some(who), &json!({ "op": "entity", "kind": "page", "id": id, "method": "read" }), 0) {
            Ok(Step::Entity { who, .. }) => Ok(who),
            other => Err(other.unwrap_err()),
        };
        let nowhere = Who { generation: 1, ..given("main/news") };
        let first = asks(&nowhere, "main/news#1", "a").unwrap();
        assert_eq!((first.within.as_deref(), first.around.len()), (Some("app/main/page/a"), 0));
        // It asks another component, and that one a record of its own.
        let second = asks(&first, "main/weather#1", "b").unwrap();
        assert_eq!((second.within.as_deref(), second.around.as_slice()), (Some("app/main/page/b"), ["app/main/page/a".to_string()].as_slice()));
        assert_eq!(asker("main/weather", &second), "main/weather|app/main/page/b", "what is handed out goes by the innermost");
        let third = asks(&second, "main/news#1", "c").unwrap();
        assert_eq!(third.around, ["app/main/page/a", "app/main/page/b"]);
        assert_eq!(asks(&third, "main/news#1", "a").unwrap_err(), "[508] round: page/a asks page/b, which asks page/c, which asks page/a");
        assert_eq!(asks(&third, "main/news#1", "c").unwrap_err(), "[508] round: page/c asks itself");
        // One that has answered may be asked as often as anybody likes.
        assert!(asks(&first, "main/weather#1", "b").is_ok() && asks(&nowhere, "main/news#1", "a").is_ok());
        // From a host of the version before, which says only the innermost.
        assert_eq!(asks(&Who { around: vec![], ..third.clone() }, "main/news#1", "a").unwrap().around, ["app/main/page/c"]);
    }

    #[test]
    fn a_component_that_may_not_be_used_is_not_there_for_others_to_use_either() {
        let mut p = board();
        let when = vec!["main/cap:member".to_string()];
        {
            let news = p.snapshot.episodes.get_mut("main/news~next#1").unwrap();
            news.when = when.clone();
            news.provides.insert("headlines".into(), serde_json::from_value(json!({ "entrypoint": "Headlines" })).unwrap());
        }
        p.snapshot.episodes.get_mut("main/weather#1").unwrap().view.insert("headlines".into(), serde_json::from_value(json!({ "episode": "main/news~next#1", "entrypoint": "Headlines" })).unwrap());
        p.snapshot.episodes.get_mut("main/news#1").unwrap().provides.insert("board".into(), serde_json::from_value(json!({ "entrypoint": "Board" })).unwrap());
        p.snapshot.tables.get_mut("main/cap:board").unwrap()[0].handler = Some("Page".into());
        let member = Who { holds: when, ..given("main/news~next") };
        let anyone = given("main/news~next");
        // What it put on the board is not there, nor what waits for that.
        let ids = |who: &Who| there(&p, who, "main/cap:board").into_iter().map(|e| e.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids(&member), ["news", "forecast", "everywhere"]);
        assert_eq!(ids(&anyone), ["everywhere"]);
        // Asked for by name, or used as a capability, it is refused.
        let entry = json!({ "op": "invokeEntry", "capability": "board", "ref": "main/news~next|page|news", "method": "draw" });
        assert!(step(&p, "app", "main/news#1", Some(&member), &entry, 0).is_ok());
        assert!(step(&p, "app", "main/news#1", Some(&anyone), &entry, 0).unwrap_err().contains("no longer available"));
        let call = json!({ "op": "call", "capability": "headlines", "method": "list" });
        assert!(step(&p, "app", "main/weather#1", Some(&member), &call, 0).is_ok());
        assert!(step(&p, "app", "main/weather#1", Some(&anyone), &call, 0).unwrap_err().starts_with("[403] "));
        // On a node that was not told of it, the same.
        p.snapshot.episodes.get_mut("main/weather#1").unwrap().view.get_mut("headlines").unwrap().episode = String::new();
        assert!(step(&p, "app", "main/weather#1", Some(&anyone), &call, 0).unwrap_err().starts_with("[403] "));
    }
}
