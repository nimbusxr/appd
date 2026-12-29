//! A shell: the screens other components fill. appd's default one; an application may install
//! it, change it, or put its own in its place (anything that provides the same operations and
//! says `"implements": { "screens": ... }` is a shell to every component and every client).
//!
//! It owns nothing of the application's business, no screen, and nothing of how one is drawn. It
//! provides its screens as a capability with three operations: `screen`, a place with an
//! address, which has one owner; `panel`, a part of one screen; and `nav`, a way in to one.
//! Every team's components register theirs (`appd::screens`), and each time a screen is drawn the
//! shell asks them to describe their parts for whoever is looking. So what a screen shows is
//! what is installed: a panel is there while its component is, a variant's panel is there for
//! that variant's audience, and a component that fails to describe its panel loses that panel
//! and no other. A panel for a screen nobody has declared waits (the engine keeps it from the
//! shell), and is there when the screen is.
//!
//! One artifact, named by how it is installed. As "desk" it provides `desk.ui` and serves
//! `/desk` and everything under it; as "office" beside it, `office.ui` and `/office`.
//!
//! Whose a screen is says how much room there is around its parts (`gap` between them, `padding` around all), and a panel whether it
//! goes to the edge all the same (`edge`). The shell only passes both on.
//!
//! A panel or a way in may say that it is the same on every screen (`alike`). It is then told nothing of the one somebody is on.
//!
//! An address under it is a screen, as the screen's owner declared it ("note/:id"); the
//! screen's name is that without its parameters ("note"). It answers whoever asks (a web
//! page, a native app, a test) with what that screen is made of right now, in JSON. What draws
//! it is no part of this: a browser is given the web files the composition names for the shell
//! (`web`, ADR 84), and an app on a phone has its own. With `?panel=<id>` it is one panel of it, and with `&part=blocks` only what that shows.
//! Its `head` is what the page of that screen says of itself to whoever draws nothing (ADR 132): the host writes it into the page.
//!
//! A fourth operation, `tool`, is a route of the scope offered to assistants (ADR 61). The shell
//! lists them at `tools/<name>`, for whoever uses it: appd's MCP address, the page (to the
//! browser's assistant) and the app (to Siri and Gemini) all read that list.
//!
//! Its configuration, any of which may be left out:
//!
//! * `brand`: what the application is called; the name the shell is installed under, unless given
//! * `tagline`: a line to go with that
//! * `mark`: its picture, as a `data:` address, drawn on the accent; the brand's first letter, unless given
//! * `accent`: its colour, written as "#0b3b8c". Anything else, a name like "green" for one, counts as not said
//! * `theme`: its other colours, and how its letters look, by the words that building blocks have for them:
//!   `{ "ink": "#1a1a1a", "paper": "light-dark(#fff, #111)", "textStyle": { "title": { "fontFamily": "serif" } } }`
//! * `layout`: "narrow" for a screen in a hand, "beside" for one with a wide part beside
//! * `media`: where its pictures are served from
//! * `home`: the screen at the shell's own address; "home", unless given
//! * `shown`: the screen for what another device showed; "shown", unless given
//! * `signIn`: the screen to sign in on. Nobody is shown any other, or offered a tool, until they have. Left out,
//!   someone new is given a session of their own by the scope's `identity`, so what they do can be kept for them
//! * `place`: true when panels want to know where the device is
//! * `assistants`: for how long somebody's assistant stays let in, unused and at all;
//!   `{ "keep": "30d", "ends": "365d" }`, unless given
//! * `releases`: true, and a screen, each of its panels and each way in says which `release` of its component it is
//!   from, by name and version: to each person, of the one they are given. Left out, nobody is told
//!
//! What the application is called and how it is dressed the shell only passes on, to whatever draws it.
//!
//! Of this and of each panel it says a `version`, which goes by all that is in it. Whoever asks again says what they have (`?have=shell=<version>|<component>#<panel>=<version>`),
//! and of what is still so they are told that it is the `same`, and not what it is.
//!
//! Who somebody is, is the application's business: an application that installs no `identity` has a shell all the same.
//! There everybody who looks is nobody in particular, and is given no session.
use appd::*;
use serde::{Deserialize, Serialize};

mod ways;

component!(handle);

const SLOTS: [&str; 7] = ["announce", "strip", "hero", "main", "side", "wide", "foot"];

fn capability() -> String {
    format!("{}.ui", installed_as())
}

fn brand() -> String {
    let brand = text(&config()["brand"]);
    if brand.is_empty() { installed_as() } else { brand }
}

/// The application's colour, when it said one.
fn accent() -> Option<String> {
    let said = text(&config()["accent"]);
    (said.len() == 7 && said.starts_with('#') && said[1..].chars().all(|c| c.is_ascii_hexdigit())).then_some(said)
}

/// The application's mark, when it gave one: the picture itself, so it is there with no connection.
fn mark() -> Option<String> {
    let said = text(&config()["mark"]);
    let written = |c: char| c.is_ascii_alphanumeric() || "+/=:;,.-".contains(c);
    (said.starts_with("data:image/") && said.chars().all(written)).then_some(said)
}

/// How it wants its screens laid out, when it says so.
fn layout() -> Option<String> {
    Some(text(&config()["layout"])).filter(|said| word(said))
}

fn home() -> String {
    let home = text(&config()["home"]);
    if home.is_empty() { "home".to_string() } else { home }
}

/// The screen for what somebody's own device showed this one: its address, and what was shown.
fn shown() -> String {
    let shown = text(&config()["shown"]);
    if shown.is_empty() { "shown".to_string() } else { shown }
}

/// The screen everyone signs in on first, where the shell is for people who have.
fn sign_in() -> Option<String> {
    Some(text(&config()["signIn"])).filter(|screen| !screen.is_empty())
}

fn word(of: &str) -> bool {
    !of.is_empty() && of.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// The `screen` operation's hook. A screen says where it is, and is named by that.
fn screen(registration: &Value) -> Result {
    let (name, data) = (text(&registration["id"]), &registration["data"]);
    let at = text(&data["at"]);
    let parts: Vec<&str> = at.split('/').collect();
    if !parts.iter().all(|part| word(part.strip_prefix(':').unwrap_or(part))) {
        return refuse(422, format!("a screen says where it is under the shell, in fixed parts and parameters, lower case, like \"order/:id/return/:line\": not \"{at}\""));
    }
    let named = screens::screen_name(&at);
    if named.is_empty() {
        return refuse(422, format!("a screen's address has a fixed part, which names it: \"{at}\" has none"));
    }
    if named != name {
        return refuse(422, format!("the screen at \"{at}\" is \"{named}\", its address without the parameters: not \"{name}\""));
    }
    let params: Vec<&str> = parts.iter().filter_map(|part| part.strip_prefix(':')).collect();
    if params.iter().enumerate().any(|(i, param)| params[..i].contains(param)) {
        return refuse(422, format!("the screen {name} names each of its parameters once: not \"{at}\""));
    }
    let mut kept = json!({ "at": at, "params": params, "title": data["title"], "team": data["team"] });
    for room in ["gap", "padding"] {
        match &data[room] {
            Value::Null => {}
            Value::Number(n) if n.as_f64().is_some_and(|n| n >= 0.0) => kept[room] = data[room].clone(),
            other => return refuse(422, format!("the {room} of the screen {name} is a number, 0 or more: not {other}")),
        }
    }
    Ok(kept)
}

/// The `panel` operation's hook.
fn panel(registration: &Value) -> Result {
    let data = &registration["data"];
    let (screen, slot) = (text(&data["screen"]), text(&data["slot"]));
    if screen.is_empty() {
        return refuse(422, "a panel is on a screen: name it, or \"*\" for every screen");
    }
    if !SLOTS.contains(&slot.as_str()) {
        return refuse(422, format!("a panel is in the slot {}, not \"{slot}\"", SLOTS.join(", ")));
    }
    if registration["callable"] != json!(true) {
        return refuse(422, "a panel needs a handler that renders it");
    }
    // On every screen it is on none in particular: it refers to no screen, and waits for none.
    let on = if screen == "*" { json!({ "every": true }) } else { json!(screen) };
    Ok(json!({ "screen": on, "slot": slot, "order": int(&data["order"]), "title": data["title"], "edge": data["edge"] == json!(true), "alike": data["alike"] == json!(true), "team": data["team"] }))
}

/// The `nav` operation's hook.
fn nav(registration: &Value) -> Result {
    let data = &registration["data"];
    if text(&data["label"]).is_empty() || text(&data["to"]).is_empty() {
        return refuse(422, "a way in needs a label and the screen it goes to");
    }
    Ok(json!({ "label": data["label"], "icon": data["icon"], "to": data["to"], "order": int(&data["order"]), "alike": data["alike"] == json!(true), "team": data["team"] }))
}

/// The `tool` operation's hook. Whether the input schema is one appd can check is appd's to
/// say (framework/core/src/tools.rs): here, that the tool is whole.
fn tool(registration: &Value) -> Result {
    let (name, data) = (text(&registration["id"]), &registration["data"]);
    if name.is_empty() || name.len() > 64 || !name.starts_with(|c: char| c.is_ascii_lowercase()) || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return refuse(422, format!("a tool's name is lower case letters, digits and underscores, beginning with a letter: not \"{name}\""));
    }
    if text(&data["description"]).trim().is_empty() {
        return refuse(422, format!("the tool {name} says what it does"));
    }
    if !["GET", "QUERY", "POST", "PUT", "PATCH", "DELETE"].contains(&text(&data["method"]).as_str()) || !text(&data["path"]).starts_with('/') {
        return refuse(422, format!("the tool {name} is a route of this scope: a method and a path"));
    }
    if text(&data["input"]["type"]) != "object" {
        return refuse(422, format!("the tool {name} takes an object: its input is {{ \"type\": \"object\", ... }}"));
    }
    Ok(json!({ "description": data["description"], "method": data["method"], "path": data["path"], "input": data["input"], "acts": data["acts"] == json!(true), "team": data["team"] }))
}

/// The tools of this shell, for whoever asks. A shell people sign in on first offers nothing to
/// someone who has not.
fn tools() -> Result {
    if sign_in().is_some() && subject().is_none() {
        return ok(json!({ "brand": brand(), "tools": [], "assistants": config()["assistants"] }));
    }
    let mut all = entries(&capability(), "tool")?;
    all.sort_by(|a, b| a.id.cmp(&b.id));
    ok(json!({ "brand": brand(), "assistants": config()["assistants"], "tools": all.iter().map(|t| json!({
        "name": t.id, "description": t.data["description"], "method": t.data["method"], "path": t.data["path"],
        "input": t.data["input"], "acts": t.data["acts"], "team": t.data["team"], "from": t.owner,
    })).collect::<Vec<_>>() }))
}

/// Says of a part of a screen which release of its component it is from, if this shell is to say so.
fn released(part: &mut Value, entry: &Entry) {
    if config()["releases"] == json!(true) {
        part["release"] = json!({ "name": entry.release.name, "version": entry.release.version });
    }
}

/// What the client already has: "shell=version|owner#panel=version|owner#panel=version".
fn have(q: &Value) -> Vec<(String, String)> {
    text(&q["have"]).split('|').filter_map(|pair| pair.rsplit_once('=').map(|(key, v)| (key.to_string(), v.to_string()))).collect()
}

/// What an address says to a screen declared at `pattern`: its parameters, or None when the
/// address is not that screen's. Parameters at the end of a pattern may be left off.
fn told(pattern: &str, parts: &[String]) -> Option<Map<String, Value>> {
    let pattern: Vec<&str> = pattern.split('/').collect();
    if parts.len() > pattern.len() || pattern[parts.len()..].iter().any(|part| !part.starts_with(':')) {
        return None;
    }
    let mut params = Map::new();
    for (part, said) in pattern.iter().zip(parts) {
        match part.strip_prefix(':') {
            Some(name) => { params.insert(name.to_string(), json!(said)); }
            None if part == said => {}
            None => return None,
        }
    }
    Some(params)
}

/// Which screen an address under the shell is, and what its parameters are. Of the declared
/// screens the address fits, the one that fixes most of it; then the shortest; then by name,
/// so the answer never depends on what was declared first. None when nothing declared is
/// there. The shell's own address is its `home`.
fn at(under: &[String], screens: &[Entry]) -> Option<(String, Value)> {
    if under.is_empty() {
        let home = home();
        return screens.iter().any(|s| s.id == home).then(|| (home, json!({})));
    }
    screens.iter()
        .filter_map(|s| told(&text(&s.data["at"]), under).map(|params| (s, params)))
        .min_by_key(|(s, _)| (usize::MAX - s.id.split('/').count(), text(&s.data["at"]).split('/').count(), s.id.clone()))
        .map(|(s, params)| (s.id.clone(), Value::Object(params)))
}

/// A name as one part of an address, whatever is in it: what cannot stand there is written as "%2F" and the like. What a
/// client fills in ("{code}") stays. None: nobody who reads an address takes "." and ".." for a part of it.
fn written(name: &str) -> Option<String> {
    let stands = |b: u8| b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@{}".contains(&b);
    (name != "." && name != "..").then(|| name.bytes().map(|b| if stands(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect())
}

/// Where something leads, as an address under the shell; None when no declared screen is
/// there. It names a screen and what the screen is of (`appd::screens::to`), which becomes the
/// address the screen's owner declared; or it is an address under the shell already
/// ("note/42", or "note/{code}" where a client fills the rest in).
fn leads(to: &Value, screens: &[Entry]) -> Option<String> {
    if let Some(address) = to.as_str() {
        let path = address.split(['?', '#']).next().unwrap_or("");
        let probe: Vec<String> = path.split('/').filter(|part| !part.is_empty()).map(|part| if part.contains('{') { "-" } else { part }.to_string()).collect();
        return at(&probe, screens).map(|_| address.to_string());
    }
    let screen = screens.iter().find(|s| s.id == text(&to["screen"]))?;
    let pattern = text(&screen.data["at"]);
    let pattern: Vec<&str> = pattern.split('/').collect();
    let mut parts: Vec<String> = Vec::new();
    for (i, part) in pattern.iter().enumerate() {
        match part.strip_prefix(':') {
            None => parts.push(part.to_string()),
            Some(name) => {
                let value = text(&to["with"][name]);
                if value.is_empty() {
                    // Parameters at the end may be left off. One in the middle may not.
                    return pattern[i..].iter().all(|rest| rest.starts_with(':')).then(|| parts.join("/"));
                }
                parts.push(written(&value)?);
            }
        }
    }
    Some(parts.join("/"))
}

/// Where a way in leads from here. A screen may need to know of what it is, "branch/:branch/loans": then the way leads to the one
/// of what the present screen is of, from "branch/north/books" to "branch/north/loans", and is not there where that is not known. What
/// an address can do without is left off.
fn way(to: &Value, params: &Value, screens: &[Entry]) -> Option<String> {
    let at = text(&screens.iter().find(|s| s.id == text(to))?.data["at"]);
    let parts: Vec<&str> = at.split('/').collect();
    let needed = parts.iter().rposition(|part| !part.starts_with(':')).map_or(0, |last| last + 1);
    let said = |part: &&str| part.strip_prefix(':').map_or_else(|| Some(part.to_string()), |name| Some(text(&params[name])).filter(|said| !said.is_empty()).and_then(|said| written(&said)));
    parts[..needed].iter().map(said).collect::<Option<Vec<_>>>().map(|parts| parts.join("/"))
}

/// What the screen at an address is made of, for whoever asks.
fn view(under: &[String], q: &Value) -> Result<Shown> {
    let me = subject();
    let capability = capability();
    let screens = entries(&capability, "screen")?;
    let known = have(q);
    let mut shell = json!({ "kind": installed_as(), "brand": brand(), "mark": mark(), "accent": accent(), "theme": config()["theme"], "layout": layout(), "tagline": config()["tagline"], "media": config()["media"], "place": config()["place"], "home": home(), "shown": shown(), "signIn": sign_in() });
    // Most answers are to an app that has this already, and with the application's picture in it, it can be the most of a small one.
    let version = screens::version(&shell);
    if known.iter().any(|(key, v)| key == "shell" && *v == version) {
        shell = json!({ "same": true });
    }
    shell["version"] = version.into();
    // Someone new: a shell for people who have signed in shows them where to, any other gives
    // them a session of their own.
    let mut session = Value::Null;
    let mut found = at(under, &screens);
    if me.is_none() {
        match sign_in() {
            Some(first) => found = screens.iter().any(|s| s.id == first).then(|| (first, json!({}))),
            None => match call("identity", "visitor", json!([])) {
                Ok(given) => session = json!({ "token": given["token"] }),
                // Whoever gives one is not installed, or cannot be asked on a device that is cut off: they look around without.
                Err(nobody) if nobody.offline() || nobody.status == Some(404) => {}
                Err(e) => return Err(e),
            },
        }
    }
    let Some((screen, params)) = found else {
        // Nothing is declared there. What a person is told of that is for whoever draws it to say.
        let whole = json!({
            "error": { "code": "NO_SCREEN", "message": format!("no screen of \"{capability}\" is at \"{}\"", under.join("/")) },
            "shell": shell, "screen": { "name": Value::Null, "id": "", "params": {}, "title": Value::Null }, "who": me, "session": session, "nav": [],
        });
        return Ok(Shown { status: 404, whole, panels: Vec::new() });
    };
    let declared = screens.iter().find(|s| s.id == screen);
    // What the screen is of: the first of its parameters, which most screens have one of.
    let id = declared.and_then(|s| list(&s.data["params"]).first().map(|first| params[text(first)].clone())).unwrap_or(Value::Null);
    let place = match (text(&q["lat"]).parse::<f64>(), text(&q["lng"]).parse::<f64>()) {
        (Ok(lat), Ok(lng)) => json!({ "lat": lat, "lng": lng }),
        _ => Value::Null,
    };
    // One panel may be asked for alone, and then with what it said to go on with where somebody came to the end of its list.
    let only = text(&q["panel"]);
    let more: Value = if only.is_empty() { Value::Null } else { parse(&text(&q["more"])) };
    let asked = json!({ "screen": screen, "id": id, "params": params, "scope": scope(), "place": place, "more": more });
    // What is the same on every screen is told nothing of this one. So it says nothing that holds here only, and what it said
    // on another screen is found again on one that nobody has opened yet.
    let anywhere = json!({ "screen": "", "id": null, "params": {}, "scope": scope(), "place": asked["place"], "more": asked["more"] });
    let told = |entry: &Entry| if entry.data["alike"] == json!(true) { &anywhere } else { &asked };
    let signed_in_only = sign_in().is_some();

    let mut ways = if only.is_empty() { entries(&capability, "nav")? } else { Vec::new() };
    ways.sort_by_key(|e| (int(&e.data["order"]), e.id.clone()));
    let mut navigation = Vec::new();
    for entry in &ways {
        let Some(to) = way(&entry.data["to"], &params, &screens) else { continue };
        let (way, mut entry) = (entry, json!({ "id": entry.id, "from": entry.owner, "team": entry.data["team"], "label": entry.data["label"], "icon": entry.data["icon"], "to": to }));
        released(&mut entry, way);
        if way.callable {
            // An entry with a handler says what it carries now, or that it is not there now.
            match invoke_entry(&capability, way, "badge", [told(way)]) {
                Ok(Value::Null) | Err(_) => continue,
                Ok(said) => {
                    for key in ["badge", "label", "mode"] {
                        if !said[key].is_null() {
                            entry[key] = said[key].clone();
                        }
                    }
                }
            }
        }
        if me.is_some() || !signed_in_only {
            navigation.push(entry);
        }
    }

    let mut found = entries_where(&capability, "panel", "screen", screen.as_str())?;
    if Some(&screen) != sign_in().as_ref() {
        found.extend(entries_where(&capability, "panel", "screen", json!({ "every": true }))?);
    }
    found.retain(|e| only.is_empty() || e.id == only);
    found.sort_by_key(|e| (SLOTS.iter().position(|s| *s == text(&e.data["slot"])), int(&e.data["order"]), e.id.clone()));
    let mut panels: Vec<Panel> = Vec::new();
    // The panels left out because this device is cut off and their component is not on it.
    let mut away: Vec<String> = Vec::new();
    let mut title = Value::Null;
    let mut head = Map::new();
    for entry in &found {
        let mut about = json!({ "id": entry.id, "from": entry.owner, "team": entry.data["team"], "slot": entry.data["slot"], "title": entry.data["title"] });
        if entry.data["edge"] == json!(true) {
            about["edge"] = json!(true);
        }
        released(&mut about, entry);
        // The shell asks itself for each of them, so that each is remembered by itself: where one has changed, the others are not
        // taken apart again, and what they show is handed on unread.
        let Finished { mut screen_title, head: said, version, failed, blocks } = match own::<Option<Finished>>("Panel", "finished", (&entry.reference, told(entry), &about)) {
            Ok(Some(panel)) => panel,
            Ok(None) => continue,
            // Its component does not run on this device, and cannot be reached: left out, and said.
            Err(cut) if cut.offline() => {
                away.push(format!("{}#{}", entry.owner, entry.id));
                continue;
            }
            Err(e) => return Err(e),
        };
        if title.is_null() {
            title = screen_title.take();
        }
        if let Some(said) = said.filter(|_| head.is_empty() && declared.is_some_and(|s| s.owner == entry.owner)) {
            head = said;
        }
        if failed {
            about["failed"] = json!(true);
        }
        // A panel the client already has is named, not sent again.
        let same = known.iter().any(|(key, v)| *key == format!("{}#{}", entry.owner, entry.id) && *v == version);
        if same {
            about["same"] = json!(true);
        }
        panels.push(Panel { about, blocks: (!same).then_some(blocks), version });
    }
    if title.is_null() {
        if let Some(said) = declared.map(|s| &s.data["title"]).filter(|t| !text(t).is_empty()) {
            title = said.clone();
        }
    }
    let mut whole = json!({
        "shell": shell,
        "screen": { "name": screen, "id": id, "params": params, "title": title, "from": declared.map(|s| s.owner.clone()), "team": declared.map(|s| s.data["team"].clone()) },
        "who": me,
        "session": session,
        "nav": navigation,
        "head": headed(head, &title),
    });
    if let Some(declared) = declared {
        for room in ["gap", "padding"] {
            if !declared.data[room].is_null() {
                whole["screen"][room] = declared.data[room].clone();
            }
        }
        released(&mut whole["screen"], declared);
    }
    if !away.is_empty() {
        whole["screen"]["away"] = json!(away);
    }
    Ok(Shown { status: 200, whole, panels })
}

/// What is at an address: a screen and the panels on it, or that there is none.
#[derive(Serialize)]
struct Shown {
    #[serde(skip)]
    status: u16,
    #[serde(flatten)]
    whole: Value,
    panels: Vec<Panel>,
}
#[derive(Serialize)]
struct Panel {
    #[serde(flatten)]
    about: Value,
    /// (Left out where the client has them.)
    #[serde(skip_serializing_if = "Option::is_none")]
    blocks: Option<Box<Unread>>,
    version: String,
}

/// What the shell asks itself for: what one panel shows, as it is sent, and what its component said of the screen.
#[derive(Serialize, Deserialize)]
struct Finished {
    screen_title: Value,
    head: Option<Map<String, Value>>,
    version: String,
    failed: bool,
    blocks: Box<Unread>,
}

/// Has a panel described by its component, makes every way to a screen in it an address, and says which version of it this is. None:
/// it has nothing to show. `about`: what else is said of it.
fn finished(reference: &str, asked: &Value, about: &Value) -> Result<Option<Finished>> {
    let capability = capability();
    let entry = Entry { reference: reference.into(), ..Entry::default() };
    /// What a component answers. What the panel shows is only led ([`ways::led`]), and never made into values here.
    #[derive(Default, Deserialize)]
    struct Described {
        #[serde(default)]
        blocks: Option<Box<Unread>>,
        #[serde(default, rename = "screenTitle")]
        screen_title: Value,
        #[serde(default)]
        head: Value,
    }
    let render = || -> Result<Option<(Described, Box<Unread>)>> {
        let Some(mut said) = invoke_entry_as::<Option<Described>>(&capability, &entry, "render", [asked])? else { return Ok(None) };
        let blocks = match said.blocks.take() {
            Some(blocks) => ways::led(blocks, &entries(&capability, "screen")?)?,
            None => unread(&Value::Null)?,
        };
        Ok(Some((said, blocks)))
    };
    let ((mut said, blocks), failed) = match render() {
        Ok(None) => return Ok(None),
        Ok(Some(said)) => (said, false),
        Err(cut) if cut.offline() => return Err(cut),
        Err(broken) => {
            log(format!("the panel \"{}\" of {} on \"{}\" is empty: {}", text(&about["id"]), text(&about["from"]), text(&asked["screen"]), broken.message));
            ((Described::default(), unread(&json!([]))?), true)
        }
    };
    // Of all that is said here, and not only of what the panel shows: a client that is told "the same" keeps the whole of
    // what it has, so another title or another release is news to it.
    let version = screens::version(&(about, failed, &blocks));
    Ok(Some(Finished { screen_title: said.screen_title, head: said.head.as_object_mut().map(std::mem::take), version, failed, blocks }))
}

/// What the page of a screen says of itself to whoever runs no script (ADR 132): what the component says whose screen it is
/// (`screens::Head`), and what it leaves out. The title is what a person sees above the page, too. A picture that is named as those
/// in panels are is where these are.
fn headed(mut said: Map<String, Value>, title: &Value) -> Value {
    said.entry("title").or_insert_with(|| json!([text(title), brand()].into_iter().filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" · ")));
    let (image, media) = (said.get("image").map(text).unwrap_or_default(), text(&config()["media"]));
    if !image.is_empty() && !image.starts_with('/') && !image.contains("://") && media.contains("://") {
        said.insert("image".into(), json!(format!("{}/{image}", media.trim_end_matches('/'))));
    }
    json!(said)
}

/// One panel of a screen, whole, as `view` has it among the others.
fn one(under: &[String], id: &str, q: &Value) -> Result<Panel> {
    let mut asked = q.clone();
    asked["have"] = Value::Null;
    let panel = view(under, &asked)?.panels.into_iter().find(|panel| text(&panel.about["id"]) == id);
    panel.map_or_else(|| refuse(404, format!("this screen has no panel \"{id}\"")), Ok)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Screen", "screen") => screen(r.arg(0)),
        ("Screen", "panel") => panel(r.arg(0)),
        ("Screen", "nav") => nav(r.arg(0)),
        ("Screen", "tool") => tool(r.arg(0)),
        ("Panel", _) => answer_with(r, &finished(&text(r.arg(0)), r.arg(1), r.arg(2))?),
        ("Tools", _) => tools(),
        ("At", _) => {
            let http = r.http();
            let (under, panel) = (&http.under, text(&http.query["panel"]));
            if panel.is_empty() {
                let shown = view(under, &http.query)?;
                respond_with(r, shown.status, &shown)
            } else if text(&http.query["part"]) == "blocks" {
                // What a panel shows and nothing about it: all a client that has the screen needs to draw it.
                respond_with(r, 200, &one(under, &panel, &http.query)?.blocks)
            } else {
                respond_with(r, 200, &one(under, &panel, &http.query)?)
            }
        }
        _ => unknown(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screens() -> Vec<Entry> {
        [("books", "books"), ("branch", "branch/:branch"), ("branch/loans", "branch/:branch/loans"), ("branch/shelf", "branch/:branch/shelf/:row/:place"), ("branch/member/notes", "branch/:branch/member/:member/notes")]
            .map(|(id, at)| Entry {
                reference: String::new(), owner: "main/library".into(), operation: "screen".into(), id: id.into(), data: json!({ "at": at }), callable: false,
                release: Release { name: "library".into(), version: "1.0.0".into() },
            })
            .into()
    }
    /// Where the way in to that screen leads, seen from one whose address says this.
    fn leads_to(to: &str, said: Value) -> Option<String> { way(&json!(to), &said, &screens()) }

    #[test]
    fn a_screen_says_how_much_room_there_is_around_its_parts() {
        let said = |data: Value| super::screen(&json!({ "id": "loans", "data": data }));
        assert_eq!(said(json!({ "at": "loans", "title": "Loans", "team": "Desk" })).unwrap(), json!({ "at": "loans", "params": [], "title": "Loans", "team": "Desk" }));
        let room = said(json!({ "at": "loans", "title": "Loans", "team": "Desk", "gap": 24, "padding": 0 })).unwrap();
        assert_eq!((&room["gap"], &room["padding"]), (&json!(24), &json!(0)));
        assert!(said(json!({ "at": "loans", "gap": "wide" })).is_err() && said(json!({ "at": "loans", "padding": -4 })).is_err());
    }
    #[test]
    fn a_way_in_leads_to_the_screen_of_what_the_present_one_is_of() {
        assert_eq!(leads_to("branch/loans", json!({ "branch": "north" })).as_deref(), Some("branch/north/loans"));
        assert_eq!(leads_to("branch/loans", json!({ "branch": "south", "member": "7" })).as_deref(), Some("branch/south/loans"));
    }
    // Only an address with nothing in it asks the host, for the first screen: there is none here, and nobody asks.
    #[no_mangle]
    extern "C" fn call(_: *const u8, _: u32) -> u32 { unreachable!() }
    #[no_mangle]
    extern "C" fn result_read(_: *mut u8) { unreachable!() }
    fn led(said: Value) -> Value { parse(ways::led(unread(&said).unwrap(), &screens()).unwrap().get()) }
    #[test]
    fn what_a_component_puts_on_a_screen_is_no_way_to_one() {
        let said = json!([{ "row": { "children": [] }, "values": { "to": "north" }, "press": { "put": { "to": "west", "go": { "screen": "x" } } } }]);
        assert_eq!(led(said.clone()), said);
    }
    #[test]
    fn a_block_that_leads_nowhere_stays_without_its_way_and_one_that_is_only_a_button_does_not() {
        let nowhere = json!({ "to": { "screen": "fines" }, "label": "Fines" });
        assert_eq!(led(json!([{ "text": { "value": "Emma" }, "press": nowhere }])), json!([{ "text": { "value": "Emma" }, "press": { "label": "Fines" } }]));
        assert_eq!(led(json!([{ "text": { "value": "Pay" }, "role": "button", "press": nowhere }])), json!([]));
        assert_eq!(led(json!([{ "text": { "value": "Pay" }, "role": "button", "press": nowhere, "fallback": { "text": { "value": "Pay at the desk" } } }])), json!([{ "text": { "value": "Pay at the desk" } }]));
    }
    #[test]
    fn what_is_there_instead_of_a_button_may_be_a_button_that_leads_nowhere_too() {
        let nowhere = |label: &str, fallback: Value| json!({ "text": { "value": label }, "role": "button", "press": { "to": { "screen": "fines" } }, "fallback": fallback });
        assert_eq!(led(json!([nowhere("Pay", nowhere("Pay here", json!({ "text": { "value": "At the desk" } }))), { "divider": {} }])), json!([{ "text": { "value": "At the desk" } }, { "divider": {} }]));
        assert_eq!(led(json!([nowhere("Pay", nowhere("Pay here", Value::Null)), { "divider": {} }])), json!([{ "divider": {} }]));
    }
    #[test]
    fn what_a_button_sends_is_its_components_and_a_body_elsewhere_is_not() {
        let sends = json!([{ "press": { "body": { "to": { "screen": "fines" } }, "method": "POST", "path": "/loans" } }]);
        assert_eq!(led(sends.clone()), sends);
        assert_eq!(led(json!([{ "body": { "to": { "screen": "books" } }, "path": "/loans" }])), json!([{ "body": { "to": "books" }, "path": "/loans" }]));
    }
    #[test]
    fn where_outside_a_button_takes_somebody_is_no_screen() {
        // (Whatever stands before it, between or after it.)
        let pays = json!({ "press": { "body": { "to": { "screen": "fines" } }, "method": "POST", "path": "/fees", "visit": { "came": "came", "to": "{address}" } }, "fallback": { "text": { "value": "At the desk" } } });
        assert_eq!(led(json!([pays, { "link": { "to": { "screen": "books" } } }])), json!([pays, { "link": { "to": "books" } }]));
        let said = r#"[{"role":"button","press":{"to":{"screen":"fines"},"visit":{"to":"https://pay.example/7"},"path":"/fees","body":{"to":{"screen":"books"}},"method":"POST"},"fallback":{"text":{"value":"At the desk"}}}]"#;
        assert_eq!(led(json!([{ "path": "/fees", "method": "POST", "visit": { "to": "https://pay.example/7" }, "fallback": pays }])), json!([{ "path": "/fees", "method": "POST", "visit": { "to": "https://pay.example/7" }, "fallback": pays }]));
        assert_eq!(parse(ways::led(Unread::from_string(said.into()).unwrap(), &screens()).unwrap().get()), json!([{ "text": { "value": "At the desk" } }]));
        // What is called so and is no button's is like everything else.
        assert_eq!(led(json!([{ "visit": { "to": { "screen": "books" } } }])), json!([{ "visit": { "to": "books" } }]));
    }
    #[test]
    fn a_way_is_found_however_the_text_is_written() {
        // (With room in it, and a letter by its number, as another language may write it.)
        let said = r#" [ { "press" : { "\u0074o" : { "screen" : "books" } , "label" : "to" } } , { "link" : { "to" : { "screen" : "fines" } } } ] "#;
        assert_eq!(parse(ways::led(Unread::from_string(said.trim().into()).unwrap(), &screens()).unwrap().get()), json!([{ "press": { "to": "books", "label": "to" } }]));
    }
    #[test]
    fn a_drawing_that_is_too_deep_is_refused_and_not_followed_to_its_end() {
        let deep = |many: usize| ways::led(Unread::from_string("[".repeat(many) + &"]".repeat(many)).unwrap(), &screens());
        assert!(deep(100).is_ok() && deep(100_000).is_err());
    }
    #[test]
    fn what_a_way_in_is_of_may_be_called_anything() {
        assert_eq!(leads_to("branch/loans", json!({ "branch": "north/west?" })).as_deref(), Some("branch/north%2Fwest%3F/loans"));
    }
    #[test]
    fn a_way_in_is_left_out_where_what_it_needs_is_not_known() {
        assert_eq!(leads_to("branch/loans", json!({})), None);
        assert_eq!(leads_to("branch/member/notes", json!({ "branch": "north" })), None);
    }
    #[test]
    fn a_way_in_to_a_screen_that_needs_nothing_is_there_everywhere() {
        assert_eq!(leads_to("books", json!({})).as_deref(), Some("books"));
        assert_eq!(leads_to("books", json!({ "branch": "north" })).as_deref(), Some("books"));
    }
    #[test]
    fn what_an_address_can_do_without_is_left_off() {
        assert_eq!(leads_to("branch", json!({ "branch": "north" })).as_deref(), Some("branch"));
        assert_eq!(leads_to("branch/shelf", json!({ "branch": "north", "row": "4", "place": "2" })).as_deref(), Some("branch/north/shelf"));
    }
    #[test]
    fn a_way_in_to_a_screen_nobody_declared_is_left_out() {
        assert_eq!(leads_to("branch/fines", json!({ "branch": "north" })), None);
        assert_eq!(leads_to("branch/north/loans", json!({ "branch": "north" })), None);
    }
}
