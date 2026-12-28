//! Store mode. The store experience team's component, in a store.
//!
//! When a shopper's own phone is inside this store, the shop on it becomes this store's too:
//! a banner that says where they are, a map of the floor with them on it, and, on a product's
//! screen, the aisle it is in, how many are on the shelf and the way there. Step outside and
//! all of it is gone. Nothing switches a mode on: the store's panels are on the shop's
//! screens like any others, and each answers "not here" unless the person looking is.
//!
//! Where the shopper is comes from their device, which the shell passes on with each screen.
//! The store knows where its own floor is on the earth (`origin`, the position of its door,
//! and `bearing`, the direction its back wall faces), so a position becomes a spot on the
//! floor plan. A real store would refine it with shelf beacons; this one takes the device's
//! word.
//!
//! Other components of the store draw on its floor through `store.floor`: `between` gives the
//! map from one person to another, as each one's device said where they are.
//!
//! Configuration: `name`; `origin` (`lat`, `lng`) and `bearing` in degrees; and optionally
//! `floor` (`w`, `d` in metres), `door` (`x`, `z`) and `fixtures` (each `id`, `label`,
//! `department`, `x`, `z`, `w`, `d`, `h`, `color`). Without them it is a plan of 30 by 20
//! metres with two aisles for each department, the registers and the pickup desk.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Store experience" };
/// The walkway that runs from the door to the back wall, between the two blocks of aisles.
const SPINE: f64 = 14.0;

fn name() -> String {
    let name = text(&config()["name"]);
    if name.is_empty() { scope() } else { name }
}

fn num(v: &Value, otherwise: f64) -> f64 {
    v.as_f64().unwrap_or(otherwise)
}

fn floor() -> (f64, f64) {
    (num(&config()["floor"]["w"], 30.0), num(&config()["floor"]["d"], 20.0))
}

fn door() -> (f64, f64) {
    (num(&config()["door"]["x"], 15.0), num(&config()["door"]["z"], floor().1))
}

fn fixtures() -> Vec<Value> {
    let configured = list(&config()["fixtures"]);
    if !configured.is_empty() {
        return configured;
    }
    vec![
        json!({ "id": "A1", "label": "A1 Clothing", "department": "clothing", "x": 2, "z": 2, "w": 10, "d": 2.4, "h": 1.7, "color": "#d9cdbd" }),
        json!({ "id": "A2", "label": "A2 Clothing", "department": "clothing", "x": 2, "z": 6.6, "w": 10, "d": 2.4, "h": 1.7, "color": "#d9cdbd" }),
        json!({ "id": "A3", "label": "A3 Electronics", "department": "electronics", "x": 2, "z": 11.2, "w": 10, "d": 2.4, "h": 1.7, "color": "#c5cedb" }),
        json!({ "id": "B1", "label": "B1 Home", "department": "home", "x": 16, "z": 2, "w": 12, "d": 2.4, "h": 1.7, "color": "#e0d3c0" }),
        json!({ "id": "B2", "label": "B2 Kitchen", "department": "home", "x": 16, "z": 6.6, "w": 12, "d": 2.4, "h": 1.7, "color": "#e0d3c0" }),
        json!({ "id": "B3", "label": "B3 Outdoors", "department": "outdoors", "x": 16, "z": 11.2, "w": 12, "d": 2.4, "h": 1.7, "color": "#c9d6c3" }),
        json!({ "id": "REG", "label": "Registers", "x": 2, "z": 16.4, "w": 7, "d": 1.6, "h": 1.0, "color": "#b9c0c9" }),
        json!({ "id": "PICKUP", "label": "Pickup desk", "x": 21, "z": 16.4, "w": 7, "d": 1.6, "h": 1.0, "color": "#b9c0c9" }),
    ]
}

/// The store's beacons: where each is on the floor. A phone that hears one knows which part
/// of the store it is in. (Here a phone says where it is by its own positioning, and the
/// beacons are part of the plan: docs/limitations.md.)
fn beacons() -> Vec<Value> {
    let configured = list(&config()["beacons"]);
    if !configured.is_empty() {
        return configured;
    }
    vec![
        json!({ "id": "door", "x": 15, "z": 19.2 }),
        json!({ "id": "A1", "x": 12.7, "z": 3.2 }),
        json!({ "id": "A2", "x": 12.7, "z": 7.8 }),
        json!({ "id": "A3", "x": 12.7, "z": 12.4 }),
        json!({ "id": "B1", "x": 15.3, "z": 3.2 }),
        json!({ "id": "B2", "x": 15.3, "z": 7.8 }),
        json!({ "id": "B3", "x": 15.3, "z": 12.4 }),
        json!({ "id": "registers", "x": 5.5, "z": 15.6 }),
        json!({ "id": "pickup", "x": 24.5, "z": 15.6 }),
    ]
}

/// A position on the earth as a spot on this store's floor, if it is inside the store.
fn inside(place: Option<(f64, f64)>) -> Option<(f64, f64)> {
    let (lat, lng) = place?;
    let origin = &config()["origin"];
    let (lat0, lng0) = (origin["lat"].as_f64()?, origin["lng"].as_f64()?);
    // Metres east and north of the door.
    let east = (lng - lng0) * 111_320.0 * lat0.to_radians().cos();
    let north = (lat - lat0) * 110_540.0;
    // Turned so that "into the store" is up the plan.
    let bearing = num(&config()["bearing"], 0.0).to_radians();
    let across = east * bearing.cos() - north * bearing.sin();
    let into = east * bearing.sin() + north * bearing.cos();
    let (w, d) = floor();
    let (door_x, door_z) = door();
    let (x, z) = (door_x + across, door_z - into);
    (x >= -1.0 && x <= w + 1.0 && z >= -1.0 && z <= d + 1.0).then_some((x.clamp(0.3, w - 0.3), z.clamp(0.3, d - 0.3)))
}

/// Where a product is: its fixture, and the spot in the walkway in front of it.
fn shelf(product: &Value) -> Option<(Value, (f64, f64))> {
    let department = text(&product["department"]);
    let all = list(&call("catalog", "list", json!([])).ok()?);
    let fellows: Vec<&Value> = all.iter().filter(|p| text(&p["department"]) == department).collect();
    let index = fellows.iter().position(|p| p["sku"] == product["sku"])?;
    let aisles: Vec<Value> = fixtures().into_iter().filter(|f| text(&f["department"]) == department).collect();
    if aisles.is_empty() {
        return None;
    }
    // The department's products are spread along its aisles, in the order of the range.
    let per = fellows.len().div_ceil(aisles.len()).max(1);
    let fixture = aisles[(index / per).min(aisles.len() - 1)].clone();
    let along = ((index % per) as f64 + 0.5) / per as f64;
    let spot = (num(&fixture["x"], 0.0) + num(&fixture["w"], 0.0) * along, num(&fixture["z"], 0.0) + num(&fixture["d"], 0.0) + 0.9);
    Some((fixture, spot))
}

fn round(v: f64) -> Value {
    json!((v * 10.0).round() / 10.0)
}

/// The way from one spot to another: along the walkways, by the spine.
fn way(from: (f64, f64), to: (f64, f64)) -> (Vec<Value>, f64) {
    let points = if (from.1 - to.1).abs() < 0.5 { vec![from, to] } else { vec![from, (SPINE, from.1), (SPINE, to.1), to] };
    let length = points.windows(2).map(|p| ((p[1].0 - p[0].0).powi(2) + (p[1].1 - p[0].1).powi(2)).sqrt()).sum();
    (points.iter().map(|(x, z)| json!([round(*x), round(*z)])).collect(), length)
}

/// The floor plan, with the shopper on it and, when they are after something, the way there.
fn plan(you: Option<(f64, f64)>, goal: Option<&Value>) -> Value {
    let (w, d) = floor();
    let (door_x, door_z) = door();
    let mut plan = json!({ "title": name(), "note": "Store map", "floor": { "w": w, "d": d }, "door": { "x": door_x, "z": door_z }, "fixtures": fixtures() });
    if let Some((x, z)) = you {
        plan["you"] = json!({ "x": round(x), "z": round(z) });
    }
    if let Some((fixture, spot)) = goal.and_then(shelf) {
        let product = goal.unwrap();
        for f in plan["fixtures"].as_array_mut().into_iter().flatten() {
            if f["id"] == fixture["id"] {
                f["goal"] = json!(true);
            }
        }
        plan["pin"] = json!({ "x": round(spot.0), "z": round(spot.1) });
        let mut note = format!("Aisle {}", text(&fixture["id"]));
        if let Some(from) = you {
            let (path, length) = way(from, spot);
            plan["path"] = json!(path);
            note = format!("{note} · about {} m", length.round() as i64);
        }
        plan["toward"] = json!({ "label": product["name"], "note": note });
    }
    plan
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    let you = inside(asked.place);
    match r.target() {
        ("activate", _) => {
            // "store/boots": the map, with where that product is.
            SHOP.screen("store/:sku", "Store map")?;
            SHOP.nav(Way::new("store").label("Store map").to("store").icon("map").order(70).entrypoint("Here").alike())?;
            SHOP.panel(Panel::new("in-store").screen("home").entrypoint("Welcome").slot("hero").order(5))?;
            SHOP.panel(Panel::new("store-map").screen("store").entrypoint("Map"))?;
            SHOP.panel(Panel::new("in-this-store").screen("product").entrypoint("Shelf").slot("side").order(40))?;
            Ok(Value::Null)
        }
        // In the top bar while the shopper is in the store, and it says so.
        ("Here", "badge") => Ok(if you.is_some() { json!({ "mode": format!("In store · {}", name()) }) } else { Value::Null }),
        ("Welcome", "render") => {
            if you.is_none() {
                return screens::hide();
            }
            look::show(r, [look::banner("store", "You are in", name(), "Find anything on the store map, or scan a shelf tag to see more about it.", "Open the store map", screens::to("store", &[]))])
        }
        ("Map", "render") => {
            if you.is_none() {
                return screens::show_titled("Store map", vec![pieces::empty("map", "You are not in a store right now", "Open this when you are in one, and it shows you the way to anything we sell.")]);
            }
            let goal = if asked.id.is_empty() { None } else { call("catalog", "find", json!([asked.id])).ok() };
            let mut blocks = vec![pieces::map(plan(you, goal.as_ref()))];
            if let Some(product) = &goal {
                blocks.push(pieces::link(format!("Back to {}", text(&product["name"])), format!("product/{}", text(&product["sku"]))));
            }
            blocks.push(pieces::scan_to("Scan a shelf tag", "product/{code}"));
            screens::show_titled("Store map", blocks)
        }
        ("Shelf", "render") => {
            if you.is_none() {
                return screens::hide();
            }
            let Some(product) = found(call("catalog", "find", json!([asked.id])))? else { return screens::hide() };
            let Some((fixture, _)) = shelf(&product) else { return screens::hide() };
            let here = int(&call("store.inventory", "level", json!([product["sku"]]))?["available"]);
            let aisle = text(&fixture["id"]);
            screens::show(vec![
                pieces::eyebrow(format!("In this store · {}", name())),
                if here > 0 { pieces::notice("good", format!("Aisle {aisle} · {here} on the shelf")) } else { pieces::notice("warn", format!("Aisle {aisle} · none on the shelf today")) },
                pieces::link("Show me the way", format!("store/{}", text(&product["sku"]))),
            ])
        }
        // The plan itself, for whatever draws the store from outside: a wall display, a film.
        // Asked with a position (?lat=&lng=), it also says where that is on the floor, and
        // which beacon is nearest; asked for a product (?sku=), where on which shelf it is, the
        // spot the shopper's screen pins. The beacons have an address of their own (/beacons).
        ("Floor", _) => {
            let (w, d) = floor();
            let (door_x, door_z) = door();
            let query = &r.http().query;
            let asked = text(&query["lat"]).parse::<f64>().ok().zip(text(&query["lng"]).parse::<f64>().ok());
            let mut plan = json!({ "name": name(), "origin": config()["origin"], "bearing": num(&config()["bearing"], 0.0), "floor": { "w": w, "d": d }, "door": { "x": door_x, "z": door_z }, "fixtures": fixtures() });
            let sku = text(&query["sku"]);
            if !sku.is_empty() {
                let product = call("catalog", "get", json!([sku]))?;
                if let Some((fixture, (x, z))) = shelf(&product) {
                    plan["pin"] = json!({ "sku": sku, "aisle": fixture["id"], "x": round(x), "z": round(z) });
                }
            }
            if asked.is_some() {
                plan["at"] = match inside(asked) {
                    Some((x, z)) => {
                        let far = |b: &Value| (num(&b["x"], 0.0) - x).powi(2) + (num(&b["z"], 0.0) - z).powi(2);
                        let nearest = beacons().into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).map(|b| b["id"].clone());
                        json!({ "inside": true, "x": round(x), "z": round(z), "nearest": nearest })
                    }
                    None => json!({ "inside": false }),
                };
            }
            ok(plan)
        }
        // The floor from one person to another: `from` and `to` are `{ lat, lng }` or null,
        // `label` who the other one is. The one it is drawn for is `you`; the other is the pin.
        ("Plan", "between") => {
            let at = |v: &Value| inside(v["lat"].as_f64().zip(v["lng"].as_f64()));
            let (from, to) = (at(r.arg(0)), at(r.arg(1)));
            let (w, d) = floor();
            let (door_x, door_z) = door();
            let mut plan = json!({ "title": name(), "note": "Store map", "floor": { "w": w, "d": d }, "door": { "x": door_x, "z": door_z }, "fixtures": fixtures() });
            if let Some((x, z)) = from {
                plan["you"] = json!({ "x": round(x), "z": round(z) });
            }
            let label = text(r.arg(2));
            match (from, to) {
                (_, None) => plan["toward"] = json!({ "label": label, "note": "not on the floor yet" }),
                (None, Some((x, z))) => {
                    plan["pin"] = json!({ "x": round(x), "z": round(z) });
                    plan["toward"] = json!({ "label": label });
                }
                (Some(here), Some(there)) => {
                    plan["pin"] = json!({ "x": round(there.0), "z": round(there.1) });
                    let (path, length) = way(here, there);
                    plan["path"] = json!(path);
                    plan["toward"] = json!({ "label": label, "note": if length < 2.0 { "right by you".to_string() } else { format!("about {} m away", length.round() as i64) } });
                }
            }
            Ok(plan)
        }
        ("Beacons", _) => ok(json!({ "beacons": beacons() })),
        // What is on the shelves, by aisle. A node this component is placed on reads it ahead
        // (`warm` in the manifest): a phone in the store, or the store's own machine, then
        // holds every shelf count and goes on answering when it cannot reach the origin.
        ("Stock", _) => {
            let mut shelves = Vec::new();
            for product in list(&call("catalog", "list", json!([]))?) {
                let level = call("store.inventory", "level", json!([product["sku"]]))?;
                let aisle = shelf(&product).map(|(fixture, _)| fixture["id"].clone()).unwrap_or(Value::Null);
                shelves.push(json!({ "sku": product["sku"], "name": product["name"], "aisle": aisle, "available": level["available"] }));
            }
            ok(json!({ "name": name(), "shelves": shelves }))
        }
        _ => unknown(r),
    }
}
