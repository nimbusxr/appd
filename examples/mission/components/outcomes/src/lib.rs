//! Mission Control's own team: the screens that hold everything together, and how it hangs together.
//! It knows no application, no team and no outcome. Teams put theirs here by registering them:
//!
//! | registered as | what it is | it says |
//! | --- | --- | --- |
//! | `application` | one that is watched | `seen`, `places`, `look` |
//! | `business` | what the company wants for people, month by month | `now` |
//! | `product` | what one team can move, week by week; `moves` which of those | `now` |
//! | `technical` | what a service promises; `serves` which of a team's | `now`, `decide` |
//! | `trial` | something new that some people have; `meant` for which outcomes | `now`, `check`, `decide` |
//! | `stream` | how many are left at each step of the way | `now` |
//! | `decision` | the buttons some people have for one of these | `buttons` |
//!
//! Each points at what is above it, so whoever is above need not know them. An outcome's page is its
//! own component's; what belongs around it (`page`) it asks for here.
//!
//! Who may decide what is not known here either. A team's `decisions` are there for its people and
//! for nobody else, so what needs whoever is looking is whatever they have buttons for.
use appd::*;
use appd::screens::{Panel, Way};
use mission::{a_box, head, thread};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Mission control" };
const LAYERS: [&str; 4] = ["business", "product", "technical", "trial"];
/// So many decisions are kept.
const KEPT: usize = 40;

fn screen(layer: &str, id: &str) -> Value {
    screens::to(&if layer == "trial" { format!("product/trial/{id}") } else { format!("{layer}/{id}") }, &[])
}
fn by_order(mut all: Vec<Entry>) -> Vec<Entry> {
    all.sort_by_key(|e| int(&e.data["order"]));
    all
}
fn names(entry: &Entry, what: &str, id: &str) -> bool {
    list(&entry.data[what]).iter().any(|name| name == id)
}

/// Everything that is registered, and what of it was asked for so far.
struct All {
    layers: [Vec<Entry>; 4],
    applications: Vec<Entry>,
    seen: Map<String, Value>,
    now: Map<String, Value>,
}

impl All {
    fn new() -> Result<All> {
        let layer = |name: &str| Ok::<_, Error>(by_order(entries("outcomes", name)?));
        Ok(All { layers: [layer(LAYERS[0])?, layer(LAYERS[1])?, layer(LAYERS[2])?, layer(LAYERS[3])?], applications: layer("application")?, seen: Map::new(), now: Map::new() })
    }
    fn of(&self, layer: &str) -> &[Entry] {
        &self.layers[LAYERS.iter().position(|l| *l == layer).unwrap_or(0)]
    }
    fn some(&self, layer: &str, which: impl Fn(&Entry) -> bool) -> Vec<Entry> {
        self.of(layer).iter().filter(|e| which(e)).cloned().collect()
    }
    /// What was heard of an application, of the components somebody here is about.
    fn seen(&mut self, app: &str) -> &Value {
        if !self.seen.contains_key(app) {
            let mut reads: Vec<Value> = self.layers.iter().flatten().filter(|e| e.data["app"] == app).flat_map(|e| list(&e.data["reads"])).collect();
            reads.sort_by_key(text);
            reads.dedup();
            let seen = match self.applications.iter().find(|e| e.id == app) {
                Some(entry) => invoke_entry("outcomes", entry, "seen", json!([reads])).unwrap_or(json!({})),
                None => json!({}),
            };
            self.seen.insert(app.to_string(), seen);
        }
        &self.seen[app]
    }
    /// Of that, what this one reads: all it is handed.
    fn heard(&mut self, entry: &Entry) -> Value {
        match text(&entry.data["app"]) {
            none if none.is_empty() => Value::Null,
            app => mission::only(self.seen(&app), &entry.data["reads"]),
        }
    }
    /// What an outcome says of itself. One that fails keeps nobody from seeing the others.
    fn now(&mut self, layer: &str, entry: &Entry) -> Value {
        let key = format!("{layer}/{}", entry.id);
        if let Some(had) = self.now.get(&key) {
            return had.clone();
        }
        let seen = self.heard(entry);
        let said = invoke_entry("outcomes", entry, "now", json!([seen])).unwrap_or_else(|e| {
            log(format!("{key}: {}", e.message));
            json!({})
        });
        self.now.insert(key, said.clone());
        said
    }
    /// Is a promise beneath it being broken right now?
    fn at_risk(&mut self, product: &str) -> bool {
        self.some("technical", |e| names(e, "serves", product)).iter().any(|e| self.now("technical", e)["burning"] == json!(true))
    }
    /// The promises beneath a team's outcome, those first that somebody has to see to.
    fn beneath(&mut self, product: &str) -> Vec<Entry> {
        let mut these = self.some("technical", |e| names(e, "serves", product));
        these.sort_by_key(|e| self.now("technical", e)["burning"] != json!(true));
        these
    }
    fn marks(&mut self, layer: &str, entry: &Entry) -> Vec<Value> {
        let now = self.now(layer, entry);
        let mut marks = list(&now["marks"]);
        if layer == "product" {
            if now["slipping"] == json!(true) { marks.push(json!({ "text": "Slipping", "tone": "down" })); }
            if self.at_risk(&entry.id) { marks.push(json!({ "text": "At risk", "tone": "hint" })); }
        }
        marks
    }
    /// An outcome as a line on the page of another.
    fn row(&mut self, layer: &str, entry: &Entry) -> Value {
        let (now, marks) = (self.now(layer, entry), self.marks(layer, entry));
        let note = if layer == "trial" { now["says"].clone() } else { entry.data["team"].clone() };
        json!({ "title": entry.data["title"], "note": note, "value": now["short"], "marks": marks, "to": screen(layer, &entry.id) })
    }
    fn rows(&mut self, layer: &str, which: &[Entry]) -> Vec<Value> {
        which.iter().map(|e| self.row(layer, e)).collect()
    }
    fn trials(&mut self) -> Vec<Value> {
        let mut cards: Vec<Value> = self.of("trial").to_vec().iter().map(|e| {
            let now = self.now("trial", e);
            json!({ "title": e.data["title"], "mark": now["mark"], "text": now["says"], "to": screen("trial", &e.id) })
        }).collect();
        // A version somebody lets run there of which nobody here said what it is for.
        for app in self.applications.clone() {
            let releases = self.seen(&app.id)["releases"].clone();
            for (component, runs) in releases.as_object().into_iter().flatten() {
                for (variant, v) in runs["variants"].as_object().into_iter().flatten() {
                    if self.of("trial").iter().any(|t| t.data["app"] == app.id && t.data["component"] == *component && t.data["variant"] == *variant) { continue }
                    let name = component.rsplit('/').next().unwrap_or(component);
                    cards.push(json!({ "title": format!("{} {name}, {variant}", text(&app.data["title"])), "mark": { "text": format!("For {} of 100 people", int(&v["percent"])) }, "text": "Nobody has said who this is for" }));
                }
            }
        }
        cards
    }
    /// The three an outcome hangs together with: what it is for, and what it rests on.
    fn thread(&mut self, layer: &str, me: &Entry) -> Value {
        let (business, product, technical) = match layer {
            "business" => {
                let products = self.some("product", |e| names(e, "moves", &me.id));
                let technical = self.some("technical", |t| products.iter().any(|p| names(t, "serves", &p.id)));
                (vec![me.clone()], products, technical)
            }
            "product" => (self.some("business", |b| names(me, "moves", &b.id)), vec![me.clone()], self.beneath(&me.id)),
            _ => {
                let products = self.some("product", |p| names(me, "serves", &p.id));
                (self.some("business", |b| products.iter().any(|p| names(p, "moves", &b.id))), products, vec![me.clone()])
            }
        };
        let cells = [("business", "Business", business, "Nobody has said"), ("product", "Product", product, "No team is given this one"), ("technical", "Technical", technical, "Follows from the others")];
        thread(cells.into_iter().map(|(at, label, these, none)| {
            if at == layer { return json!({ "layer": label, "text": me.data["title"], "here": true }); }
            // From the top one sees how many there are; from anywhere else, the first of them.
            if layer == "business" && !these.is_empty() {
                let wrong = these.iter().filter(|e| if at == "product" { self.now(at, e)["slipping"] == json!(true) } else { self.now(at, e)["burning"] == json!(true) }).count();
                let (words, more) = if at == "product" { ("outcome", if wrong > 0 { format!("{wrong} slipping") } else { "None slipping".into() }) } else { ("promise", if wrong > 0 { format!("{wrong} needs someone") } else { "All kept".into() }) };
                let n = these.len();
                return json!({ "layer": label, "text": format!("{n} {words}{} {}", if n == 1 { "" } else { "s" }, if at == "product" { "move it" } else { "beneath it" }), "more": more, "to": screens::to(at, &[]) });
            }
            let Some(first) = these.first() else { return json!({ "layer": label, "text": none }) };
            let risk = layer == "technical" && at == "product" && self.at_risk(&first.id);
            let more = if risk { "At risk".to_string() } else if these.len() > 1 { format!("and {} more", these.len() - 1) } else { String::new() };
            json!({ "layer": label, "text": first.data["title"], "more": more, "to": screen(at, &first.id) })
        }).collect())
    }
}

/// What whoever is asking may decide: "trial/no-rush".
fn theirs() -> Result<Vec<Entry>> {
    entries("outcomes", "decision")
}

fn find(all: &All, about: &str) -> Result<(String, Entry)> {
    let (layer, id) = about.split_once('/').unwrap_or_default();
    match all.of(layer).iter().find(|e| e.id == id) {
        Some(entry) if LAYERS.contains(&layer) => Ok((layer.to_string(), entry.clone())),
        _ => refuse(404, format!("there is no \"{about}\"")),
    }
}

/// What belongs around an outcome on its own page: `now`, what it says of itself; `seen`, what was
/// heard of what it reads; the thread; the lines of what moves it, what is being tried for it and
/// what it depends on; and the buttons, for whoever has them.
fn page(about: &str) -> Result {
    let mut all = All::new()?;
    let (layer, me) = find(&all, about)?;
    let now = all.now(&layer, &me);
    let (moved, tried, rests) = match layer.as_str() {
        "business" => (all.some("product", |e| names(e, "moves", &me.id)), vec![], vec![]),
        "product" => (vec![], all.some("trial", |e| names(e, "meant", &me.id)), all.beneath(&me.id)),
        "trial" => (all.some("product", |e| names(&me, "meant", &e.id)), vec![], vec![]),
        _ => (vec![], vec![], vec![]),
    };
    let buttons = match theirs()?.iter().find(|d| d.id == about) {
        Some(theirs) if !list(&now["choices"]).is_empty() => match invoke_entry("outcomes", theirs, "buttons", json!([about, now["choices"]])) {
            Err(e) if e.offline() => Value::Null,
            said => said?,
        },
        _ => json!([]),
    };
    let thread = if layer == "trial" { Value::Null } else { all.thread(&layer, &me) };
    let seen = all.heard(&me);
    Ok(json!({ "now": now, "seen": seen, "thread": thread, "moved": all.rows("product", &moved), "tried": all.rows("trial", &tried), "rests": all.rows("technical", &rests), "buttons": buttons }))
}

/// What waits for somebody, the most urgent first: theirs, and what is somebody else's.
fn needs(all: &mut All, only_theirs: bool) -> Result<(Vec<Value>, Vec<Value>)> {
    let theirs: Vec<String> = theirs()?.into_iter().map(|d| d.id).collect();
    let (mut mine, mut others) = (Vec::new(), Vec::new());
    for layer in LAYERS {
        for entry in all.of(layer).to_vec() {
            let is_theirs = theirs.contains(&format!("{layer}/{}", entry.id));
            if only_theirs && !is_theirs { continue }
            let need = all.now(layer, &entry)["need"].clone();
            if need.is_null() { continue }
            let label = if layer == "trial" { "Product".to_string() } else { format!("{}{}", layer[..1].to_uppercase(), &layer[1..]) };
            let line = json!({ "layer": label, "title": need["title"], "text": need["text"], "mark": need["mark"], "order": need["order"], "to": screen(layer, &entry.id) });
            if is_theirs { mine.push(line) } else { others.push(line) }
        }
    }
    mine.sort_by_key(|n| int(&n["order"]));
    others.sort_by_key(|n| int(&n["order"]));
    Ok((mine, others))
}

/// Ask each application how it is, and each trial whether it is over. With no connection nobody is.
fn look() -> Result {
    for entry in entries("outcomes", "application")? {
        match invoke_entry("outcomes", &entry, "look", json!([false])) {
            Err(e) if e.offline() => return Err(e),
            Err(e) => log(format!("{}: {}", entry.id, e.message)),
            Ok(_) => {}
        }
    }
    let mut all = All::new()?;
    for entry in all.of("trial").to_vec() {
        let seen = all.heard(&entry);
        if let Err(e) = invoke_entry("outcomes", &entry, "check", json!([seen])) {
            log(format!("{}: {}", entry.id, e.message));
        }
    }
    Ok(json!({}))
}

fn wrote(by: &str, what: &str) -> Result {
    entity("decided", "all", "add", json!([{ "by": by, "what": what, "at": now() }]))
}

/// One business outcome in full: its number, its course, and what moves it.
fn large(all: &mut All, entry: &Entry, with_rows: bool) -> Value {
    let now = all.now("business", entry);
    let mut one = json!({ "title": entry.data["title"], "whose": entry.data["whose"], "value": now["value"], "line": now["line"], "course": now["course"], "to": screen("business", &entry.id) });
    if with_rows {
        let moved = all.some("product", |e| names(e, "moves", &entry.id));
        one["rows"] = moved.iter().map(|e| {
            let now = all.now("product", e);
            json!({ "title": e.data["title"], "value": now["value"], "unit": now["unit"], "course": now["course"], "slipping": now["slipping"], "to": screen("product", &e.id) })
        }).collect();
    }
    one
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for (at, title, order) in [("home", "Overview", 10), ("business", "Business", 20), ("product", "Product", 30), ("technical", "Technical", 40)] {
                FACE.screen(at, title)?;
                FACE.nav(Way::new(at).label(title).to(at).order(order))?;
            }
            FACE.screen("needs", "Needs you")?;
            FACE.nav(Way::new("needs").label("Needs you").to("needs").order(90).entrypoint("Waiting"))?;
            FACE.panel(Panel::new("silence").screen("*").entrypoint("Silence").slot("announce"))?;
            FACE.panel(Panel::new("sample").screen("*").entrypoint("Sample").slot("foot"))?;
            FACE.panel(Panel::new("overview").screen("home").entrypoint("Overview"))?;
            FACE.panel(Panel::new("trying").screen("home").entrypoint("Trying").title("What we are trying").order(20))?;
            FACE.panel(Panel::new("stream").screen("home").entrypoint("Stream").order(30))?;
            FACE.panel(Panel::new("business").screen("business").entrypoint("Business"))?;
            FACE.panel(Panel::new("product").screen("product").entrypoint("Product"))?;
            FACE.panel(Panel::new("trying-product").screen("product").entrypoint("Trying").title("What we are trying").order(20))?;
            FACE.panel(Panel::new("technical").screen("technical").entrypoint("Technical"))?;
            FACE.panel(Panel::new("places").screen("technical").entrypoint("Places").title("Where it runs").order(20))?;
            FACE.panel(Panel::new("needs").screen("needs").entrypoint("Needs"))?;
            Ok(Value::Null)
        }

        // ---- for the components that register here -------------------------------------------------
        ("Outcomes", "page") => page(&text(r.arg(0))),
        ("Outcomes", "wrote") => wrote(&text(r.arg(0)), &text(r.arg(1))),
        // Whoever has no buttons for it cannot have it decided by any other way in, either.
        ("Outcomes", "decide") => {
            let about = text(r.arg(0));
            if !theirs()?.iter().any(|d| d.id == about) {
                return refuse(403, "that is not yours to decide");
            }
            let mut all = All::new()?;
            let (_, entry) = find(&all, &about)?;
            let app = text(&entry.data["app"]);
            let seen = all.heard(&entry);
            let done = invoke_entry("outcomes", &entry, "decide", json!([r.arg(1), seen]))?;
            wrote(&text(&entry.data["by"]), &text(&done["wrote"]))?;
            // What the screen shows is from before.
            if let Some(there) = all.applications.iter().find(|a| a.id == app) {
                invoke_entry("outcomes", there, "look", json!([true]))?;
            }
            Ok(done)
        }

        // ---- what is kept, and what is fetched ------------------------------------------------------
        ("entity:decided", "add") => {
            let mut all = vec![r.arg(0).clone()];
            all.extend(list(&state::get("all").unwrap_or(json!([]))));
            all.truncate(KEPT);
            state::put("all", &json!(all));
            Ok(Value::Null)
        }
        ("entity:decided", _) => Ok(state::get("all").unwrap_or(json!([]))),
        ("Decided", _) => ok(json!({ "decided": entity("decided", "all", "get", json!([]))? })),
        ("Look", _) => ok(look()?),
        // Nobody has to be looking for a trial to end when it is past its limit.
        ("Every", _) => look(),

        // ---- the screens ------------------------------------------------------------------------------
        ("Waiting", "badge") => {
            let (mine, _) = needs(&mut All::new()?, true)?;
            Ok(if mine.is_empty() { json!({}) } else { json!({ "badge": mine.len() }) })
        }
        ("Silence", "render") => {
            // Somewhere on every screen: what is shown there is fetched while somebody looks at it.
            let mut blocks = vec![screens::renew("/outcomes/look", 10)];
            for entry in entries("outcomes", "application")? {
                let Ok(places) = invoke_entry("outcomes", &entry, "places", json!([])) else { continue };
                blocks.extend(list(&places).iter().filter(|place| !place["says"].is_null()).map(|place| json!({ "text": place["says"] })));
            }
            screens::show(blocks)
        }
        ("Sample", "render") => match text(&config()["note"]) {
            note if note.is_empty() => screens::hide(),
            note => screens::show(vec![pieces::quiet(note)]),
        },
        ("Overview", "render") => {
            let mut all = All::new()?;
            let first = all.some("business", |e| e.data["first"] == json!(true));
            if first.is_empty() {
                return screens::show(vec![pieces::empty("grid", "Nothing is watched yet", "A team puts its outcome here by installing a component.")]);
            }
            screens::show(vec![json!({ "outcomes": first.iter().map(|e| large(&mut all, e, true)).collect::<Vec<_>>() })])
        }
        ("Trying", "render") => match All::new()?.trials() {
            none if none.is_empty() => screens::show(vec![pieces::quiet("Nothing right now")]),
            cards => screens::show(vec![json!({ "trials": cards })]),
        },
        ("Stream", "render") => {
            let applications = entries("outcomes", "application")?;
            let mut blocks = Vec::new();
            for entry in by_order(entries("outcomes", "stream")?) {
                // It may go through several applications: it is handed what was heard of each.
                let mut seen = Map::new();
                for app in &applications {
                    seen.insert(app.id.clone(), invoke_entry("outcomes", app, "seen", json!([entry.data["reads"]]))?);
                }
                blocks.push(pieces::title(text(&entry.data["title"])));
                blocks.push(json!({ "stream": invoke_entry("outcomes", &entry, "now", json!([seen]))? }));
            }
            if blocks.is_empty() { screens::hide() } else { screens::show(blocks) }
        }
        ("Business", "render") => {
            let mut all = All::new()?;
            let each = all.of("business").to_vec();
            screens::show(vec![head("Business outcomes", "Leaders set the aims and look at them each month", Value::Null), json!({ "outcomes": each.iter().map(|e| large(&mut all, e, false)).collect::<Vec<_>>() })])
        }
        ("Product", "render") => {
            let mut all = All::new()?;
            let mut rows: Vec<Value> = all.of("product").to_vec().iter().map(|e| {
                let (now, marks) = (all.now("product", e), all.marks("product", e));
                json!({ "title": e.data["title"], "team": e.data["team"], "whose": e.data["whose"], "kind": e.data["whose"], "marks": marks, "cells": [{ "course": now["course"], "slipping": now["slipping"] }, now["short"], now["aim"]], "to": screen("product", &e.id) })
            }).collect();
            rows.sort_by_key(|row| list(&row["marks"]).is_empty());
            screens::show(vec![
                head("Product outcomes", "Each team looks after its own, week by week", Value::Null),
                json!({ "ledger": { "columns": ["Outcome", "12 weeks", "Now", "Aim"], "narrow": [0, 2], "kinds": [["", "Everyone"], ["customers", "Customers"], ["team", "Team members"]], "rows": rows } }),
            ])
        }
        ("Technical", "render") => {
            let mut all = All::new()?;
            let mut rows: Vec<Value> = all.of("technical").to_vec().iter().map(|e| {
                let (now, marks) = (all.now("technical", e), all.marks("technical", e));
                json!({ "title": e.data["title"], "team": e.data["team"], "kind": e.data["app"], "marks": marks, "cells": [now["kept"], now["target"], now["left"]], "order": if now["burning"] == json!(true) { -1 } else { int(&now["order"]) }, "to": screen("technical", &e.id) })
            }).collect();
            rows.sort_by_key(|row| int(&row["order"]));
            let kinds = std::iter::once(json!(["", "Everything"])).chain(all.applications.iter().map(|a| json!([a.id, a.data["title"]]))).collect::<Vec<_>>();
            screens::show(vec![
                head("Technical outcomes", "What each service promises, and how much room is left before the promise breaks", Value::Null),
                json!({ "ledger": { "columns": ["Promise", "Kept, 28 days", "Target", "Budget left"], "narrow": [0, 1], "kinds": kinds, "rows": rows } }),
            ])
        }
        ("Places", "render") => {
            let mut cards = Vec::new();
            for entry in by_order(entries("outcomes", "application")?) {
                for place in list(&invoke_entry("outcomes", &entry, "places", json!([]))?) {
                    cards.push(json!({ "title": place["title"], "mark": { "text": place["state"], "tone": if place["wrong"] == json!(true) { "alert" } else { "" } }, "text": place["text"] }));
                }
            }
            screens::show(vec![json!({ "trials": cards })])
        }
        ("Needs", "render") => {
            let (mine, others) = needs(&mut All::new()?, false)?;
            let mut blocks = vec![head("Needs you", if mine.is_empty() { "Nothing needs you now" } else { "Yours to decide, most urgent first" }, Value::Null)];
            if !mine.is_empty() { blocks.push(json!({ "needs": mine })); }
            if !others.is_empty() {
                blocks.push(pieces::title("Others are on these"));
                blocks.push(json!({ "needs": others }));
            }
            let decided: Vec<Value> = list(&entity("decided", "all", "get", json!([]))?).iter().map(|d| json!({ "title": d["what"], "note": d["by"], "value": mission::ago(int(&d["at"])) })).collect();
            blocks.push(pieces::title("What was decided"));
            blocks.push(mission::boxes(vec![a_box("", decided, "Nothing yet.")]));
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
