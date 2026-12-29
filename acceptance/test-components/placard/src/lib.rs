//! Puts on a shell installed as "desk" whatever its configuration says: screens of its own,
//! panels that say one line, ways in.
//!
//!   { "screens": [{ "at": "ticket/:id", "title": "Ticket" }],
//!     "panels":  [{ "id": "ticket", "screen": "ticket", "slot": "main", "says": "Ticket {id}" }],
//!     "ways":    [{ "id": "tickets", "label": "Tickets", "to": "tickets" }],
//!     "tools":   [{ "name": "placard", "does": "What a placard says", "path": "/placards/{id}" }] }
//!
//! In what a panel says, {name} is the screen's parameter of that name. One with "alike" is the same on every screen. One with "placard": "lift" says what somebody
//! last wrote on that placard, with a PUT of /placards/lift. One with "forever" says nothing: it never stops computing.
//! One with "drawn" says it in a building block 48 high, for the apps that draw nothing else. One with "rows": 60 is a list of so many,
//! the last one first, or of as many as somebody last wrote on its placard. One with "breaks" breaks down, and one with "pauses" waits for so many milliseconds first. What "head" has in it the
//! panel says of the screen's page, word for word.
//! Published under five manifests: "placard" claims the screens "home", "tickets", "ticket" and "ticket/reply", in 1.0.0 and
//! in 1.1.0, which differ in nothing but the number; "rival" claims
//! "ticket" as well; "guest" claims none, and so can only add to other components' screens; "roaming-placard" claims "home",
//! "tickets" and "ticket", and runs on devices too. "placard" serves /placards/:id, which it may offer as a tool, and for nobody's
//! assistant what its team noted about one, /placards/:id/notes, and all there are, /placards/all.
//! At /assistants whoever asks sees which assistants they let in, and cuts one off with a DELETE of /assistants/:id,
//! if the composition hands it that ("assistants": true).
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const DESK: screens::Face = screens::Face { shell: "desk.ui", team: "Test" };

/// The names a link or a button is about, as the SDK takes them.
fn named<T>(with: &Value, then: impl FnOnce(&[(&str, &str)]) -> T) -> T {
    let with: Vec<(String, String)> = with.as_object().into_iter().flatten().map(|(name, value)| (name.clone(), text(value))).collect();
    then(&with.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect::<Vec<_>>())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for screen in list(&config()["screens"]) {
                DESK.screen(&text(&screen["at"]), &text(&screen["title"]))?;
            }
            // A panel's handler is named after the panel, so it knows which one it is asked for.
            for panel in list(&config()["panels"]) {
                let (id, screen, slot) = (text(&panel["id"]), text(&panel["screen"]), text(&panel["slot"]));
                let one = Panel::new(&id).screen(&screen).entrypoint(&id).slot(&slot).order(int(&panel["order"]));
                DESK.panel(if panel["alike"] == true { one.alike() } else { one })?;
            }
            // A tool is given what its address leaves open, as text.
            for tool in list(&config()["tools"]) {
                let open: Vec<String> = text(&tool["path"]).split('/').filter_map(|part| Some(part.strip_prefix('{')?.strip_suffix('}')?.to_string())).collect();
                let each: Value = open.iter().map(|name| (name.clone(), json!({ "type": "string" }))).collect();
                DESK.tool(&text(&tool["name"]), &text(&tool["does"]), "GET", &text(&tool["path"]), json!({ "type": "object", "properties": each, "required": open }), false)?;
            }
            for way in list(&config()["ways"]) {
                DESK.nav(Way::new(&text(&way["id"])).label(&text(&way["label"])).to(&text(&way["to"])).icon("box").order(int(&way["order"])))?;
            }
            Ok(Value::Null)
        }
        ("Placard", _) => ok(json!({ "placard": r.http().param("id") })),
        ("Write", _) => ok(json!({ "says": entity("placard", &r.http().param("id"), "write", json!([r.http().body["says"]]))? })),
        ("entity:placard", method) => {
            if method == "write" {
                state::put("says", r.arg(0));
            }
            Ok(state::get("says").unwrap_or_default())
        }
        ("All", _) => ok(json!({ "placards": "all there are, for the team" })),
        ("Notes", _) => ok(json!({ "placard": r.http().param("id"), "notes": "for the team" })),
        ("Assistants", _) => ok(json!({ "assistants": assistants::list()?.iter().map(|a| json!({
            "id": a.id, "name": a.name, "address": a.address, "shell": a.shell, "acts": a.acts, "since": a.since, "used": a.used, "ends": a.ends,
        })).collect::<Vec<_>>() })),
        ("CutOff", _) => ok(json!({ "cut": assistants::cut_off(&r.http().param("id"))? })),
        (panel, "render") => {
            let asked = screens::Asked::of(r.arg(0));
            let Some(mine) = list(&config()["panels"]).into_iter().find(|p| text(&p["id"]) == panel) else { return screens::hide() };
            while mine["forever"] == true {
                core::hint::black_box(&mine);
            }
            if mine["breaks"] == true {
                return Err(Error::new("asked to break"));
            }
            if int(&mine["pauses"]) > 0 {
                sleep(int(&mine["pauses"]) as u64);
            }
            let written = text(&mine["placard"]);
            let mut says = if written.is_empty() { text(&mine["says"]) } else { text(&entity("placard", &written, "read", json!([]))?) };
            for (name, value) in asked.params.as_object().into_iter().flatten() {
                says = says.replace(&format!("{{{name}}}"), &text(value));
            }
            if mine["drawn"] == true {
                return screens::show(blocks::text(says).style(style! { height: 48 }));
            }
            if int(&mine["rows"]) > 0 {
                let row = |n: i64| blocks::text(format!("Row {n}")).key(format!("row-{n}")).style(style! { height: 48 });
                return screens::show(blocks::column((1..=says.parse().unwrap_or(int(&mine["rows"]))).rev().map(row).collect::<Vec<_>>()));
            }
            // "links": [{ "label": "Reply", "screen": "ticket/reply", "with": { "id": "T-7", "n": "1" } }]
            let mut blocks = vec![pieces::text(says)];
            for link in list(&mine["links"]) {
                blocks.push(pieces::link(text(&link["label"]), named(&link["with"], |with| screens::to(&text(&link["screen"]), with))));
            }
            // "buttons": [{ "label": "Hand it over", "path": "/placards/:id", "with": { "id": "T-7" }, "sends": { "to": "Ada" } }]
            for button in list(&mine["buttons"]) {
                blocks.push(screens::action(text(&button["label"]), "POST", named(&button["with"], |with| address(&text(&button["path"]), with))?, button["sends"].clone()));
            }
            let shown = screens::show(blocks)?;
            Ok(if mine["head"].is_null() { shown } else { screens::with(shown, "head", mine["head"].clone()) })
        }
        _ => unknown(r),
    }
}
