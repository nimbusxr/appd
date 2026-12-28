//! Loading: what is ready goes on a truck, and the truck leaves. The transport team's component.
//! It hears from the outbound team's that all of a shipment is ready, knows which door the truck
//! for its destination stands at, and asks for it to be loaded there: the door is scanned, then
//! every pallet and carton.
//!
//! A truck leaves whether or not anybody can reach the origin, because nothing here could hold it.
//! So the door looks at every batch on it against the holds it knows of, says how old that is
//! (`heard`), and whoever sends it off decides.
//!
//! departures/{month} is what each truck took with it. A truck that left has left, whatever the
//! origin makes of the rest of what was done with no signal, so this is settled by merge and
//! refused by nobody. What of it holds a batch that is on hold is `missed`: it has to be stopped
//! where it went. That is worked out whenever it is looked at, so it does not matter which came
//! first, the hold or the truck.
//!
//! Configuration: `doors`, { "<door>": "<where its trucks go>" }; `heard`, { "<sku>": <minutes> },
//! for goods this center does not send on older news than that. None, unless it says so.
use appd::*;

component!(handle);

/// door/{door}: what was put on the truck that stands there, { unit, shipment }.
fn on_door(r: &Request) -> Result {
    let mut on = state::get("on").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "on" => return Ok(json!(on)),
        "load" => { on.retain(|u| u["unit"] != r.arg(0)["unit"]); on.push(r.arg(0).clone()); }
        "unload" => on.retain(|u| u["unit"] != *r.arg(0)),
        "is" => on = list(r.arg(0)),
        _ => return unknown(r),
    }
    state::put("on", &json!(on));
    Ok(json!(on))
}

/// Thirty days each; a truck is looked for in this one and the one before.
fn month() -> u64 {
    now() / (30 * 86_400_000)
}

fn missed() -> Result<Vec<Value>> {
    let held = call("holds", "all", json!([]))?["batches"].clone();
    let mut missed = Vec::new();
    if held.as_object().map_or(true, |held| held.is_empty()) { return Ok(missed) }
    for month in [month(), month() - 1] {
        // (No truck left in a month: a device has no record of it.)
        let Some(trucks) = found(entity("departures", &month.to_string(), "all", json!([])))? else { continue };
        for truck in trucks.as_object().into_iter().flatten().map(|(_, truck)| truck) {
            for unit in list(&truck["units"]) {
                for goods in list(&unit["goods"]) {
                    let batch = &held[format!("{} {}", text(&goods["sku"]), text(&goods["batch"]))];
                    if batch.is_null() { continue }
                    missed.push(json!({ "shipment": unit["shipment"], "unit": unit["unit"], "door": truck["door"], "to": truck["to"], "left": truck["at"], "sku": goods["sku"], "name": batch["name"], "batch": goods["batch"], "quantity": goods["count"], "why": batch["why"], "held": batch["at"] }));
                }
            }
        }
    }
    missed.sort_by_key(|m| (int(&m["left"]), text(&m["unit"])));
    Ok(missed)
}

fn doors() -> Map<String, Value> {
    config()["doors"].as_object().cloned().unwrap_or_default()
}

/// A door, and what is on the truck that stands there. Whatever somebody carried off since
/// stands somewhere else by now, and is not on it.
fn door(name: &str) -> Result {
    let Some(to) = doors().get(name).cloned() else { return refuse(404, format!("there is no door \"{name}\"")) };
    let (mut units, mut waits) = (Vec::new(), Vec::new());
    for on in list(&entity("door", name, "on", json!([]))?) {
        let it = call("stock", "in", json!([on["unit"]]))?;
        if it["at"] != json!(name) { continue }
        let held = call("holds", "check", json!([it["goods"]]))?;
        units.push(json!({ "unit": on["unit"], "shipment": on["shipment"], "goods": it["goods"], "held": held }));
    }
    let mut ids: Vec<Value> = units.iter().map(|u| u["shipment"].clone()).collect();
    ids.dedup();
    for id in &ids {
        let it = call("shipments", "get", json!([id]))?;
        if it["state"] != "loaded" { waits.push(json!({ "shipment": id, "state": it["state"], "missing": list(&it["parts"]).iter().filter(|p| p["at"] != "loaded").map(|p| if p["unit"].is_null() { json!(format!("{} × {}", int(&p["quantity"]), text(&p["name"]))) } else { p["unit"].clone() }).collect::<Vec<_>>() })); }
    }
    Ok(json!({ "door": name, "to": to, "units": units, "shipments": ids, "waits": waits, "heard": call("holds", "all", json!([]))?["heard"] }))
}

fn all() -> Result {
    doors().keys().map(|name| door(name)).collect::<Result<Vec<Value>>>().map(|all| json!(all))
}

fn depart(name: &str) -> Result {
    let on = door(name)?;
    let units = list(&on["units"]);
    if units.is_empty() {
        return refuse(409, format!("there is nothing on the truck at {name}"));
    }
    if let Some(held) = units.iter().find(|u| !list(&u["held"]).is_empty()) {
        return refuse(409, format!("{} holds batch {} of {}, which is on hold: take it off first", text(&held["unit"]), text(&held["held"][0]["batch"]), text(&held["held"][0]["name"])));
    }
    if let Some(waits) = list(&on["waits"]).first() {
        return refuse(409, format!("{} is not all on it: {} is missing", text(&waits["shipment"]), list(&waits["missing"]).iter().map(text).collect::<Vec<_>>().join(", ")));
    }
    let minutes = (now() as i64 - int(&on["heard"])) / 60_000;
    for goods in units.iter().flat_map(|u| list(&u["goods"])) {
        let most = &config()["heard"][text(&goods["sku"])];
        if !most.is_null() && minutes > int(most) {
            return refuse(409, format!("{} goes out only on news of holds that is no older than {} minutes", text(&call("stock", "item", json!([goods["sku"]]))?["name"]), int(most)));
        }
    }
    undo("Loading", "is", json!([name, entity("door", name, "on", json!([]))?]))?;
    entity("door", name, "is", json!([[]]))?;
    let truck = json!({ "door": name, "to": on["to"], "at": now(), "by": subject(), "units": units.iter().map(|u| json!({ "unit": u["unit"], "shipment": u["shipment"], "goods": u["goods"] })).collect::<Vec<_>>() });
    undo("Loading", "stayed", json!([month(), format!("{name}-{}", now())]))?;
    entity("departures", &month().to_string(), "left", json!([format!("{name}-{}", now()), truck]))?;
    call("stock", "leave", json!([units.iter().map(|u| u["unit"].clone()).collect::<Vec<_>>()]))?;
    for id in list(&on["shipments"]) {
        call("shipments", "leave", json!([id, name]))?;
    }
    Ok(json!({ "door": name, "to": on["to"], "left": on["shipments"], "units": units.iter().map(|u| u["unit"].clone()).collect::<Vec<_>>(), "heard": on["heard"] }))
}

/// A unit comes off the truck: to one side if it may not be sent, and something else is found for
/// the shipment; else back to the lane, and the shipment goes without it.
fn off(name: &str, unit: &str) -> Result {
    let Some(found) = list(&door(name)?["units"]).into_iter().find(|u| u["unit"] == json!(unit)) else {
        return refuse(404, format!("{unit} is not on the truck at {name}"));
    };
    let held = !list(&found["held"]).is_empty();
    let to = if held { text(&call("stock", "aside", json!([]))?) } else { "lane".to_string() };
    undo("Loading", "is", json!([name, entity("door", name, "on", json!([]))?]))?;
    entity("door", name, "unload", json!([unit]))?;
    call("stock", "stand", json!([unit, to]))?;
    call("shipments", "off", json!([found["shipment"], unit, held]))?;
    Ok(json!({ "unit": unit, "to": to, "shipment": found["shipment"] }))
}

/// The units of a shipment that can go on the truck.
fn ready(it: &Value) -> Vec<Value> {
    let mut units: Vec<Value> = list(&it["parts"]).iter().filter(|p| p["at"] == "ready").map(|p| p["unit"].clone()).collect();
    units.sort_by_key(text);
    units.dedup();
    units
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "load", json!({ "title": "Load", "steps": true }), Some("Load"))?;
            register("shipments", "when-ready", "load", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        ("entity:door", _) => on_door(r),
        ("entity:departures", method) => {
            let mut trucks = state::get("trucks").unwrap_or(json!({}));
            match method {
                "left" => { trucks[text(r.arg(0))] = r.arg(1).clone(); state::put("trucks", &trucks); }
                "stayed" => { trucks.as_object_mut().map(|all| all.remove(&text(r.arg(0)))); state::put("trucks", &trucks); }
                _ => {}
            }
            Ok(trucks)
        }
        ("Loading", "all") => all(),
        ("Loading", "missed") => Ok(json!(missed()?)),
        ("Loading", "stayed") => entity("departures", &text(r.arg(0)), "stayed", json!([r.arg(1)])),
        ("Loading", "is") => entity("door", &text(r.arg(0)), "is", json!([r.arg(1)])),
        ("Hears", "not") => call("work", "drop", json!([format!("load-{}", text(&r.arg(0)["id"]))])),
        ("Hears", "ready") => {
            let it = r.arg(0);
            let door = doors().into_iter().find(|(_, to)| *to == it["to"]).map(|(door, _)| door);
            call("work", "add", json!(["load", { "say": format!("Load {}", text(&it["id"])), "shipment": it["id"], "to": it["to"], "door": door }, 0, { "id": format!("load-{}", text(&it["id"])), "due": int(&it["due"]) - 15 * 60_000 }]))
        }
        ("Load", "show") => {
            let it = call("shipments", "get", json!([about["shipment"]]))?;
            let (done, at, units) = (format!("/work/{}/done", text(&task["id"])), text(&task["so"]["door"]), ready(&it));
            if !about["door"].is_null() { door(&text(&about["door"]))?; }
            let mut blocks = vec![pieces::eyebrow(format!("To {}", text(&about["to"]))), pieces::title(format!("Load {}", text(&about["shipment"])))];
            if at.is_empty() {
                blocks.push(pieces::notice("info", if about["door"].is_null() { "No door has a truck going there. Ask the office for one".to_string() } else { format!("Onto the truck at {}", text(&about["door"])) }));
                blocks.push(pieces::scan("Scan the door", "POST", done, Value::Null));
            } else {
                blocks.push(pieces::scan("Scan a pallet or a carton", "POST", done.clone(), Value::Null));
                blocks.push(pieces::items(units.iter().map(|unit| {
                    let goods: Vec<String> = list(&it["parts"]).iter().filter(|p| p["unit"] == *unit).map(|p| format!("{} × {}", int(&p["quantity"]), text(&p["name"]))).collect();
                    let mut row = pieces::item(text(unit));
                    row["note"] = json!(goods.join(", "));
                    row["action"] = screens::with(screens::action("It is not here", "POST", done.clone(), json!({ "without": unit })), "name", json!(format!("{} is not here", text(unit))))["action"].clone();
                    row
                }).collect()));
            }
            Ok(json!(blocks))
        }
        ("Load", "step") => {
            let (code, without, id) = (text(&r.arg(1)["code"]), &r.arg(1)["without"], text(&about["shipment"]));
            let Some(at) = task["so"]["door"].as_str() else {
                return match doors().get(&code) {
                    None => refuse(422, format!("there is no door \"{code}\"")),
                    Some(to) if *to != about["to"] => refuse(409, format!("the truck at {code} goes to {}, and this is for {}", text(to), text(&about["to"]))),
                    Some(_) => Ok(json!({ "door": code })),
                };
            };
            let it = call("shipments", "get", json!([id]))?;
            // Nobody can find it: the shipment goes without, and stock control looks for it.
            if !without.is_null() {
                call("stock", "doubt", json!([without]))?;
                call("shipments", "off", json!([id, without, false]))?;
            } else {
                if !ready(&it).contains(&json!(code)) {
                    return refuse(409, format!("{code} does not go with {id}"));
                }
                undo("Loading", "is", json!([at, entity("door", at, "on", json!([]))?]))?;
                entity("door", at, "load", json!([{ "unit": code, "shipment": id }]))?;
                call("stock", "stand", json!([code, at]))?;
                call("shipments", "loaded", json!([id, code]))?;
            }
            Ok(if ready(&call("shipments", "get", json!([id]))?).is_empty() { Value::Null } else { json!({ "door": at }) })
        }
        ("Load", "done") => Ok(json!({ "door": task["so"]["door"], "shipment": call("shipments", "get", json!([about["shipment"]]))?["state"] })),
        ("Doors", _) => ok(json!({ "doors": all()?, "missed": missed()? })),
        ("Off", _) => ok(off(&r.http().param("door"), &text(&r.http().body["code"]))?),
        ("Depart", _) => ok(depart(&r.http().param("door"))?),
        _ => unknown(r),
    }
}
