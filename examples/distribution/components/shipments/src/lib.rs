//! Shipments: what goes out, to whom, by when. The outbound team's component.
//!
//! Somebody asks for things to be sent. Which of what is there goes is `allocation`'s to say, and
//! it is promised to the shipment at once, part by part: so many of one batch, from one place.
//! Each part is somebody's work. When a place turns out to hold fewer than the count said, or a
//! batch is put on hold, the rest is looked for again; what is only on pallets is asked to be
//! brought down first (`waiting`), and what is nowhere is `short`: the shipment goes without it.
//!
//! A part goes from `asked` to `picked`, `packed` into a unit (a carton; a whole pallet is one
//! already), perhaps `checking`, then `ready`, and `loaded`. This component does none of that and
//! knows nothing of cartons, checks, doors or trucks. It tells whoever registered: `when-picked`,
//! that what is loose is there to be packed; `when-packed`, that a unit was made, and whoever
//! answers "wait" has it wait until they have cleared it; `when-ready`, that all of it can go.
//!
//! What people did is taken as done. Somebody with no signal may pick a part that was given up
//! meanwhile, because its batch was put on hold: when that is heard of, the part is the shipment's
//! again (it was `lost`, and is remembered), and whatever was found instead of it is not wanted.
//! If the goods are still in the building, being told of the hold again takes them away, but not
//! within a moment of the first time (`ARRIVING`): what the same person did after that (packed it,
//! sent the truck off) may be arriving just then, and is done too.
//!
//! Configuration: `lead`, how many minutes before a shipment is due its goods should be picked (60).
use appd::*;

component!(handle);

/// How long what somebody did with no signal is given to arrive, once some of it has.
const ARRIVING: i64 = 45_000;

fn parts(it: &Value) -> Vec<Value> {
    list(&it["parts"])
}

/// How far it is: as far as the part of it that is the least far.
fn state_of(it: &Value) -> &'static str {
    if !it["left"].is_null() { return "on its way" }
    let (parts, any) = (parts(it), |is: &str| parts(it).iter().any(|p| p["at"] == is));
    match () {
        _ if any("asked") || list(&it["lines"]).iter().any(|l| int(&l["waiting"]) > 0) => "picking",
        _ if any("picked") => "packing",
        _ if any("checking") => "checking",
        _ if any("ready") => "ready",
        _ if parts.is_empty() => "nothing to send",
        _ => "loaded",
    }
}

fn on_shipment(r: &Request) -> Result {
    let mut it = state::get("shipment").unwrap_or(Value::Null);
    match r.method.as_str() {
        "ask" if !it.is_null() => return refuse(409, format!("shipment {} is there already", r.id)),
        "ask" => it = r.arg(0).clone(),
        "forget" => { state::delete("shipment"); return Ok(Value::Null); }
        _ if it.is_null() => return refuse(404, format!("there is no shipment {}", r.id)),
        "get" => {}
        // Put all of it back as it was.
        "was" => it = r.arg(0).clone(),
        // Parts as they are now, in place of those with the same ids; one with nothing in it goes.
        "parts" => {
            let (mut all, mut lost) = (parts(&it), list(&it["lost"]));
            for part in list(r.arg(0)) {
                let was = all.iter().find(|p| p["id"] == part["id"]).cloned();
                all.retain(|p| p["id"] != part["id"]);
                lost.retain(|p| p["id"] != part["id"]);
                if int(&part["quantity"]) > 0 { all.push(part); } else { lost.extend(was.filter(|p| p["at"] == "asked")); }
            }
            it["lost"] = json!(lost);
            all.sort_by_key(|p| (text(&p["sku"]), text(&p["place"]), text(&p["id"])));
            it["parts"] = json!(all);
        }
        // Of one of its lines: how many wait to be brought down, are nowhere, are not wanted any more.
        "line" => {
            if let Some(line) = it["lines"].as_array_mut().and_then(|all| all.iter_mut().find(|l| l["sku"] == *r.arg(0))) {
                for (key, value) in r.arg(1).as_object().into_iter().flatten() { line[key] = value.clone(); }
            }
        }
        "leave" => { it["left"] = r.arg(0).clone(); it["door"] = r.arg(1).clone(); }
        _ => return unknown(r),
    }
    it["state"] = json!(state_of(&it));
    if r.method != "get" { state::put("shipment", &it); }
    Ok(it)
}

/// The shipments that have not left: shipment-board/open.
fn on_board(r: &Request) -> Result {
    let mut ids = state::get("ids").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "list" => return Ok(json!(ids)),
        "add" if !ids.contains(r.arg(0)) => ids.push(r.arg(0).clone()),
        "add" => {}
        "remove" => ids.retain(|id| id != r.arg(0)),
        _ => return unknown(r),
    }
    state::put("ids", &json!(ids));
    Ok(json!(ids))
}

fn shipment(id: &str, method: &str, args: Value) -> Result {
    entity("shipment", id, method, args)
}

/// Change a shipment, and have it as it was if the request comes to nothing.
fn change(id: &str, method: &str, args: Value) -> Result {
    undo("Shipments", "was", json!([id, shipment(id, "get", json!([]))?]))?;
    shipment(id, method, args)
}

fn tell(operation: &str, method: &str, what: &Value) -> Result<Vec<Value>> {
    entries("shipments", operation)?.iter().map(|listener| invoke_entry("shipments", listener, method, json!([what]))).collect()
}

/// Whoever comes next hears of it, however often: they ask for their work once.
fn settle(id: &str) -> Result {
    let it = shipment(id, "get", json!([]))?;
    match text(&it["state"]).as_str() {
        "packing" => { tell("when-picked", "picked", &it)?; }
        "ready" => { tell("when-ready", "ready", &it)?; }
        _ => {}
    }
    Ok(it)
}

/// Find goods for whatever a shipment still wants, and ask for them to be picked. Done again
/// whenever something changed, it only adds what is missing.
fn plan(id: &str) -> Result {
    let it = shipment(id, "get", json!([]))?;
    let lead = if config()["lead"].is_null() { 60 } else { int(&config()["lead"]) };
    let mut added = Vec::new();
    for line in list(&it["lines"]) {
        let (sku, has) = (text(&line["sku"]), parts(&it).iter().filter(|p| p["sku"] == line["sku"]).map(|p| int(&p["quantity"])).sum::<i64>());
        let wants = int(&line["quantity"]) - int(&line["without"]) - has;
        let found = if wants > 0 { call("allocation", "choose", json!([sku, wants]))? } else { json!({ "picks": [], "waiting": 0, "missing": 0 }) };
        for pick in list(&found["picks"]) {
            let (part, whole) = (format!("pick-{}", uuid()), pick["whole"] == json!(true));
            call("stock", "promise", json!([part, sku, { "from": pick["from"], "batch": pick["batch"], "quantity": pick["quantity"] }]))?;
            let say = if whole { format!("Bring pallet {} for {id}", text(&pick["from"])) } else { format!("Pick {} × {} for {id}", int(&pick["quantity"]), text(&line["name"])) };
            call("work", "add", json!([if whole { "pick-pallet" } else { "pick" },
                { "say": say, "shipment": id, "part": part, "to": it["to"], "sku": sku, "name": line["name"], "batch": pick["batch"], "quantity": pick["quantity"], "from": pick["from"], "place": pick["place"] },
                0, { "id": part, "due": int(&it["due"]) - lead * 60_000 }]))?;
            added.push(json!({ "id": part, "sku": sku, "name": line["name"], "batch": pick["batch"], "best": pick["best"], "quantity": pick["quantity"], "from": pick["from"], "place": pick["place"], "whole": whole, "at": "asked" }));
        }
        if int(&found["waiting"]) > 0 {
            call("refill", "ask", json!([sku, found["waiting"]]))?;
        }
        if line["waiting"] != found["waiting"] || line["short"] != found["missing"] {
            change(id, "line", json!([sku, { "waiting": found["waiting"], "short": found["missing"] }]))?;
        }
    }
    if !added.is_empty() {
        change(id, "parts", json!([added]))?;
    }
    settle(id)
}

/// These parts are not this shipment's any more.
fn lose(id: &str, parts: &[Value]) -> Result<()> {
    for part in parts.iter().filter(|p| p["at"] == "asked") {
        call("stock", "release", json!([part["id"], part["sku"]]))?;
        call("work", "drop", json!([part["id"]]))?;
    }
    if !parts.is_empty() {
        change(id, "parts", json!([parts.iter().map(|p| json!({ "id": p["id"], "quantity": 0 })).collect::<Vec<_>>()]))?;
    }
    Ok(())
}

/// Goods that were wanted are to be found again. If it is not ready to be packed or loaded any more,
/// whoever asked for that work does not want it either, until they are told again.
fn replace(id: &str, parts: &[Value]) -> Result {
    lose(id, parts)?;
    let it = plan(id)?;
    if it["state"] != "packing" { tell("when-picked", "not", &it)?; }
    if it["state"] != "ready" { tell("when-ready", "not", &it)?; }
    Ok(it)
}

/// Goods that were wanted are not any more: the shipment goes without them.
fn without(id: &str, parts: &[Value]) -> Result<()> {
    for part in parts {
        let line = list(&shipment(id, "get", json!([]))?["lines"]).into_iter().find(|l| l["sku"] == part["sku"]).unwrap_or(Value::Null);
        change(id, "line", json!([part["sku"], { "without": int(&line["without"]) + int(&part["quantity"]) }]))?;
    }
    lose(id, parts)
}

/// Every part that is in this unit is now so.
fn unit_is(id: &str, unit: &Value, at: &str) -> Result {
    let now: Vec<Value> = parts(&shipment(id, "get", json!([]))?).into_iter().filter(|p| p["unit"] == *unit).map(|mut p| { p["at"] = json!(at); p }).collect();
    if now.is_empty() { refuse(404, format!("{} is not part of {id}", text(unit))) } else { change(id, "parts", json!([now])) }
}

/// A unit was made of these parts. Whoever wants to look at it first says "wait".
fn made(id: &str, unit: &Value, of: Vec<Value>) -> Result {
    let now: Vec<Value> = of.into_iter().map(|mut p| { p["unit"] = unit.clone(); p["at"] = json!("ready"); p }).collect();
    change(id, "parts", json!([now]))?;
    if tell("when-packed", "packed", &json!({ "shipment": id, "unit": unit, "parts": now }))?.iter().any(|said| said["wait"] == json!(true)) {
        unit_is(id, unit, "checking")?;
    }
    settle(id)
}

fn ask(body: &Value) -> Result {
    let (id, to, mut lines) = (text(&body["id"]), text(&body["to"]), Vec::new());
    if id.is_empty() || to.is_empty() || list(&body["lines"]).is_empty() {
        return refuse(422, "a shipment has an id, somewhere to go, and at least one thing in it");
    }
    for line in list(&body["lines"]) {
        let (item, quantity) = (call("stock", "item", json!([line["sku"]]))?, int(&line["quantity"]));
        if quantity < 1 {
            return refuse(422, format!("how many of {}: at least one", text(&item["name"])));
        }
        lines.push(json!({ "sku": item["sku"], "name": item["name"], "quantity": quantity, "without": 0, "waiting": 0, "short": 0 }));
    }
    // Not said by when: by the end of the day after.
    let due = if body["due"].is_null() { now() as i64 + 86_400_000 } else { int(&body["due"]) };
    shipment(&id, "ask", json!([{ "id": id, "to": to, "due": due, "asked": now(), "lines": lines, "parts": [], "left": Value::Null }]))?;
    undo("Shipments", "forget", json!([id]))?;
    entity("shipment-board", "open", "add", json!([id]))?;
    let it = plan(&id)?;
    if it["state"] == "nothing to send" { refuse(409, "there is none of that here to send") } else { Ok(it) }
}

fn open() -> Result<Vec<Value>> {
    list(&entity("shipment-board", "open", "list", json!([]))?).iter().map(|id| shipment(&text(id), "get", json!([]))).collect()
}

fn is_of(part: &Value, batch: &Value) -> bool {
    part["sku"] == batch["sku"] && part["batch"] == batch["batch"]
}

fn handle(r: &Request) -> Result {
    let id = text(r.arg(0));
    match r.target() {
        ("entity:shipment", _) => on_shipment(r),
        ("entity:shipment-board", _) => on_board(r),
        ("activate", _) => {
            register("refill", "when-filled", "shipments", json!({}), Some("Hears"))?;
            register("holds", "when-held", "shipments", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        // A shelf was filled: whoever waits for what is on it goes on.
        ("Hears", "filled") => {
            for it in open()?.iter().filter(|it| list(&it["lines"]).iter().any(|l| l["sku"] == *r.arg(0) && int(&l["waiting"]) + int(&l["short"]) > 0)) { plan(&text(&it["id"]))?; }
            Ok(Value::Null)
        }
        // A batch may not be sent. What is not picked yet comes from another; what is picked, with
        // everything it was packed with, is replaced.
        ("Hears", "held") => {
            for it in open()? {
                let of: Vec<Value> = parts(&it).into_iter().filter(|p| is_of(p, r.arg(0))).collect();
                let of: Vec<Value> = parts(&it).into_iter().filter(|p| of.iter().any(|o| o["id"] == p["id"] || (!o["unit"].is_null() && o["unit"] == p["unit"]))).collect();
                // (When some of it arrived nobody here can say: when they did it is all it says.)
                if of.iter().any(|p| p["unheard"] == json!(true)) {
                    change(&text(&it["id"]), "parts", json!([of.into_iter().map(|mut p| { p["unheard"] = json!(now()); p }).collect::<Vec<_>>()]))?;
                } else if of.iter().any(|p| now() as i64 - int(&p["unheard"]) < ARRIVING) {
                    continue;
                } else if !of.is_empty() {
                    replace(&text(&it["id"]), &of)?;
                }
            }
            Ok(Value::Null)
        }
        ("Shipments", "get") => shipment(&id, "get", json!([])),
        ("Shipments", "open") => Ok(json!(open()?)),
        ("Shipments", "was") => shipment(&id, "was", json!([r.arg(1)])),
        ("Shipments", "forget") => { entity("shipment-board", "open", "remove", json!([id]))?; shipment(&id, "forget", json!([])) }
        // Which leave when: for whoever watches whether what was promised happens.
        ("Shipments", "promises") => Ok(json!(open()?.iter().map(|it| json!({ "id": it["id"], "what": format!("Shipment {} to {} should have left", text(&it["id"]), text(&it["to"])), "due": it["due"] })).collect::<Vec<_>>())),
        // So many of a part were there: a whole pallet is a unit already.
        ("Shipments", "picked") => {
            let (it, n) = (shipment(&id, "get", json!([]))?, int(r.arg(2)));
            let (now, lost) = (parts(&it), list(&it["lost"]));
            let Some(mut part) = now.iter().chain(&lost).find(|p| p["id"] == *r.arg(1)).cloned().filter(|_| it["left"].is_null()) else {
                return refuse(409, format!("{id} does not want that any more"));
            };
            // It was given up, and somebody who had not heard picked it. Then what is still to be
            // picked in its place is not wanted.
            if lost.contains(&part) {
                part["unheard"] = json!(true);
                lose(&id, &now.into_iter().filter(|p| p["sku"] == part["sku"] && p["at"] == "asked").collect::<Vec<_>>())?;
            }
            let wanted = int(&part["quantity"]);
            call("stock", "release", json!([part["id"], part["sku"]]))?;
            part["quantity"] = json!(n);
            part["at"] = json!("picked");
            change(&id, "parts", json!([[part]]))?;
            if n > 0 && part["whole"] == json!(true) { made(&id, &part["from"], vec![part.clone()])?; }
            if n < wanted || lost.iter().any(|p| p["id"] == part["id"]) { plan(&id) } else { settle(&id) }
        }
        // What was picked loose is in a unit now.
        ("Shipments", "packed") => {
            let ids = list(r.arg(2));
            made(&id, r.arg(1), parts(&shipment(&id, "get", json!([]))?).into_iter().filter(|p| ids.contains(&p["id"])).collect())
        }
        // Whoever had a unit wait has looked at it. Not as it should be: it is to be packed again.
        ("Shipments", "cleared") => {
            if r.arg(2) == &json!(true) { unit_is(&id, r.arg(1), "ready")?; return settle(&id); }
            let of: Vec<Value> = parts(&shipment(&id, "get", json!([]))?).into_iter().filter(|p| p["unit"] == *r.arg(1)).map(|mut p| { p["at"] = json!("picked"); p["unit"] = Value::Null; p }).collect();
            for part in &of { call("stock", "move", json!([r.arg(1), "lane", part, part["quantity"]]))?; }
            change(&id, "parts", json!([of]))?;
            settle(&id)
        }
        ("Shipments", "loaded") => unit_is(&id, r.arg(1), "loaded"),
        // A unit does not go along after all: somebody looks for the same again, or it goes without.
        ("Shipments", "off") => {
            let of: Vec<Value> = parts(&shipment(&id, "get", json!([]))?).into_iter().filter(|p| p["unit"] == *r.arg(1)).collect();
            if r.arg(2) == &json!(true) { replace(&id, &of) } else { without(&id, &of)?; settle(&id) }
        }
        ("Shipments", "leave") => {
            let it = change(&id, "leave", json!([now(), r.arg(1)]))?;
            undo("Shipments", "reopen", json!([id]))?;
            entity("shipment-board", "open", "remove", json!([id]))?;
            count("left", 1)?;
            if now() as i64 <= int(&it["due"]) { count("on-time", 1)?; }
            Ok(it)
        }
        ("Shipments", "reopen") => entity("shipment-board", "open", "add", json!([id])),
        ("Ask", _) => created(ask(&r.http().body)?),
        ("Open", _) => ok(json!({ "shipments": open()? })),
        ("Shipment", _) => ok(shipment(&r.http().param("id"), "get", json!([]))?),
        // Send what there is: nobody looks for the rest any more.
        ("Rest", _) => {
            let id = r.http().param("id");
            let it = shipment(&id, "get", json!([]))?;
            without(&id, &parts(&it).into_iter().filter(|p| p["at"] == "asked").collect::<Vec<_>>())?;
            for line in list(&it["lines"]).iter().filter(|l| int(&l["waiting"]) + int(&l["short"]) > 0) {
                let without = int(&list(&shipment(&id, "get", json!([]))?["lines"]).iter().find(|l| l["sku"] == line["sku"]).cloned().unwrap_or(Value::Null)["without"]);
                change(&id, "line", json!([line["sku"], { "without": without + int(&line["waiting"]) + int(&line["short"]), "waiting": 0, "short": 0 }]))?;
            }
            ok(settle(&id)?)
        }
        _ => unknown(r),
    }
}
