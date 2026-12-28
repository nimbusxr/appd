//! Stock: what this center holds, where, and of which batch. The stock control team's component.
//!
//! holder/{id} is something that things are in: a pallet or a carton, under the number on its
//! label (the SSCC, which others call its licence plate), which has a place it stands `at`; or a
//! place itself, a pick shelf, the lane where things wait for their truck, the place for what may
//! not be sent. It says how many of each batch are in it. item/{sku} says which pallets and
//! cartons a thing is in.
//!
//! Both are settled by merge, because they say what people did with their hands: somebody in an
//! aisle with no signal takes what is there, and nobody can refuse that afterwards. Two people who
//! could not reach each other can both take the last one; the count then goes below zero, which
//! somebody should go and count.
//!
//! promises/{sku} is not. A promise is a plan (so many of this pallet are for that shipment), and
//! a plan is made in one place: what somebody planned with no connection is planned again at the
//! origin, and nothing is left of it where the origin plans otherwise.
//!
//! Configuration: `items` ({ sku, name, code }), `faces` (pick shelves, one thing each: { place,
//! sku, min, max }), `bulk` (places for whole pallets), `doors` (where trucks stand) and `aside`
//! (where goes what may not be sent).
use appd::*;

component!(handle);

/// Between a truck and a place, coming in: it is stock, and nothing is picked from it.
const DOCK: &str = "dock";
/// Between a place and a truck, going out.
const LANE: &str = "lane";
/// On a truck that left.
const GONE: &str = "gone";

/// A thing, by its sku or the code printed on it.
fn item(said: &str) -> Result {
    match list(&config()["items"]).into_iter().find(|i| text(&i["sku"]) == said || text(&i["code"]) == said) {
        Some(found) => Ok(found),
        None => refuse(404, format!("nothing here is called \"{said}\"")),
    }
}

fn face(is: impl Fn(&Value) -> bool) -> Option<Value> {
    list(&config()["faces"]).into_iter().find(|f| is(f))
}

fn key(goods: &Value) -> String {
    format!("{} {}", text(&goods["sku"]), text(&goods["batch"]))
}

/// What is in something, and where it stands (a place stands nowhere).
fn on_holder(r: &Request) -> Result {
    let mut what = state::get("what").unwrap_or(json!({}));
    match r.method.as_str() {
        "get" => {}
        // It is here, with this in it. Said twice, it is still here once.
        "arrive" => {
            for goods in list(r.arg(1)) {
                what[key(&goods)] = json!({ "sku": goods["sku"], "batch": goods["batch"], "best": goods["best"], "came": goods["came"], "first": goods["count"] });
            }
            state::put("what", &what);
            state::put("at", r.arg(0));
        }
        "stand" => state::put("at", r.arg(0)),
        "change" => {
            let (goods, by) = (r.arg(0), int(r.arg(1)));
            if what[key(goods)].is_null() {
                what[key(goods)] = json!({ "sku": goods["sku"], "batch": goods["batch"], "best": goods["best"], "came": goods["came"], "first": 0 });
                state::put("what", &what);
            }
            let n = format!("n:{}", key(goods));
            state::put(&n, &json!(state::get(&n).map(|v| int(&v)).unwrap_or(0) + by));
        }
        _ => return unknown(r),
    }
    let goods: Vec<Value> = what.as_object().into_iter().flatten().map(|(key, g)| {
        let count = int(&g["first"]) + state::get(&format!("n:{key}")).map(|v| int(&v)).unwrap_or(0);
        json!({ "sku": g["sku"], "batch": g["batch"], "best": g["best"], "came": g["came"], "count": count, "full": int(&g["first"]) == count })
    }).collect();
    Ok(json!({ "id": r.id, "at": state::get("at"), "goods": goods }))
}

/// Which pallets and cartons a thing is in.
fn on_item(r: &Request) -> Result {
    let mut within = state::get("in").unwrap_or(json!({}));
    match r.method.as_str() {
        "in" => {}
        "add" if within[text(r.arg(0))].is_null() => { within[text(r.arg(0))] = json!(true); state::put("in", &within); }
        "add" => {}
        "drop" => { within.as_object_mut().map(|all| all.remove(&text(r.arg(0)))); state::put("in", &within); }
        _ => return unknown(r),
    }
    Ok(json!(within.as_object().into_iter().flatten().map(|(id, _)| id).collect::<Vec<_>>()))
}

/// What is spoken for: { "<who for>": { from, batch, quantity } }.
fn on_promises(r: &Request) -> Result {
    let mut all = state::get("all").unwrap_or(json!({}));
    let had = all[text(r.arg(0))].clone();
    match r.method.as_str() {
        "all" => return Ok(all),
        "put" => all[text(r.arg(0))] = r.arg(1).clone(),
        "drop" => { all.as_object_mut().map(|all| all.remove(&text(r.arg(0)))); }
        _ => return unknown(r),
    }
    state::put("all", &all);
    Ok(had)
}

fn holder(id: &str, method: &str, args: Value) -> Result {
    entity("holder", id, method, args)
}

/// What a holder is to whoever looks for something: a "face" is picked from, a pallet in "bulk"
/// goes whole or refills one, and what is on the "dock", in the "lane", at a "door", "aside" or
/// "gone" is not there to be sent.
fn is(id: &str, at: &str) -> &'static str {
    let (conf, place) = (config(), if at.is_empty() { id } else { at });
    match place {
        DOCK => "dock",
        LANE => "lane",
        GONE => "gone",
        _ if conf["aside"] == json!(place) => "aside",
        _ if list(&conf["bulk"]).contains(&json!(place)) => "bulk",
        _ if list(&conf["doors"]).contains(&json!(place)) => "door",
        _ => "face",
    }
}

/// Everything there is of a thing: one row for each batch in each pallet, carton and place. A
/// pallet nobody has taken anything from is `full`.
fn told(sku: &str) -> Result {
    let (item, conf) = (item(sku)?, config());
    let promises = entity("promises", sku, "all", json!([]))?;
    let promised = |from: &str, batch: &Value| promises.as_object().into_iter().flatten().filter(|(_, p)| p["from"] == json!(from) && p["batch"] == *batch).map(|(_, p)| int(&p["quantity"])).sum::<i64>();
    let mut ids: Vec<String> = list(&conf["faces"]).iter().filter(|f| f["sku"] == item["sku"]).map(|f| text(&f["place"])).collect();
    ids.extend([LANE.to_string(), text(&conf["aside"])]);
    ids.extend(list(&entity("item", sku, "in", json!([]))?).iter().map(text));
    let mut rows = Vec::new();
    for id in ids.iter().filter(|id| !id.is_empty()) {
        let it = holder(id, "get", json!([]))?;
        let (at, is) = (text(&it["at"]), is(id, &text(&it["at"])));
        for goods in list(&it["goods"]).iter().filter(|g| g["sku"] == item["sku"]) {
            let promised = promised(id, &goods["batch"]);
            if is != "gone" && (goods["count"] != json!(0) || promised > 0) {
                rows.push(json!({ "from": id, "place": if at.is_empty() { id } else { &at }, "is": is, "batch": goods["batch"], "best": goods["best"], "came": goods["came"], "count": goods["count"], "full": goods["full"], "promised": promised }));
            }
        }
    }
    let free = rows.iter().filter(|row| row["is"] == "bulk" || row["is"] == "face").map(|row| int(&row["count"]) - int(&row["promised"])).sum::<i64>();
    Ok(json!({ "sku": item["sku"], "name": item["name"], "total": rows.iter().map(|row| int(&row["count"])).sum::<i64>(), "free": free, "rows": rows }))
}

fn all() -> Result<Vec<Value>> {
    list(&config()["items"]).iter().map(|i| told(&text(&i["sku"]))).collect()
}

/// The pick shelf of a thing, and how many are on it.
fn face_of(sku: &str) -> Result {
    let Some(mut f) = face(|f| text(&f["sku"]) == sku) else { return Ok(Value::Null) };
    f["have"] = json!(list(&holder(&text(&f["place"]), "get", json!([]))?["goods"]).iter().map(|g| int(&g["count"])).sum::<i64>());
    Ok(f)
}

fn tell(operation: &str, method: &str, what: Value) -> Result<()> {
    for listener in entries("stock", operation)? {
        invoke_entry("stock", &listener, method, json!([what]))?;
    }
    Ok(())
}

/// Whoever fills shelves hears when one is running low: once it is, each time.
fn low(sku: &str) -> Result<()> {
    let f = face_of(sku)?;
    if !f.is_null() && int(&f["have"]) < int(&f["min"]) { tell("when-low", "low", f) } else { Ok(()) }
}

/// So many of one batch, into or out of something.
fn change(id: &str, goods: &Value, by: i64) -> Result {
    let now = holder(id, "change", json!([goods, by]))?;
    undo("Stock", "unchange", json!([id, goods, -by]))?;
    Ok(list(&now["goods"]).into_iter().find(|g| key(g) == key(goods)).unwrap_or(Value::Null))
}

fn handle(r: &Request) -> Result {
    let (first, second) = (text(r.arg(0)), text(r.arg(1)));
    match r.target() {
        ("entity:holder", _) => on_holder(r),
        ("entity:item", _) => on_item(r),
        ("entity:promises", _) => on_promises(r),
        ("Stock", "items") => Ok(config()["items"].clone()),
        ("Stock", "item") => item(&first),
        ("Stock", "all") => Ok(json!(all()?)),
        ("Stock", "where") => told(&first),
        ("Stock", "face") => face_of(&first),
        ("Stock", "aside") => Ok(config()["aside"].clone()),
        // A pallet, a carton or a place, and what is in it.
        ("Stock", "in") => {
            let it = holder(&first, "get", json!([]))?;
            let place = face(|f| text(&f["place"]) == first).is_some() || config()["aside"] == json!(first) || first == LANE;
            if it["at"].is_null() && !place { refuse(404, format!("there is no {first} here")) } else { Ok(it) }
        }
        // The counts that cannot be right.
        ("Stock", "below") => Ok(json!(all()?.iter().flat_map(|i| list(&i["rows"]).into_iter().filter(|row| int(&row["count"]) < 0).map(|row| json!({ "place": row["from"], "sku": i["sku"], "name": i["name"], "batch": row["batch"], "count": row["count"] })).collect::<Vec<_>>()).collect::<Vec<_>>())),

        // What people do. A pallet or a carton is here, with this in it: [{ sku, batch, best, came, count }].
        ("Stock", "arrive") => {
            for goods in list(r.arg(2)) {
                entity("item", &text(&goods["sku"]), "add", json!([first]))?;
            }
            undo("Stock", "unstand", json!([first, GONE]))?;
            holder(&first, "arrive", json!([if second.is_empty() { DOCK } else { &second }, r.arg(2)]))
        }
        // It stands somewhere else now.
        ("Stock", "stand") => {
            if !["bulk", "aside", "lane", "door"].contains(&is("", &second)) || second.is_empty() {
                return refuse(422, format!("{} is not a place for a pallet", if second.is_empty() { "that" } else { &second }));
            }
            let was = holder(&first, "get", json!([]))?;
            undo("Stock", "unstand", json!([first, was["at"]]))?;
            let now = holder(&first, "stand", json!([second]))?;
            for goods in list(&now["goods"]).iter().filter(|_| is("", &second) == "bulk") {
                low(&text(&goods["sku"]))?;
            }
            Ok(now)
        }
        // Out of one, into another: `from`, `to`, { sku, batch }, how many.
        ("Stock", "move") => {
            let (goods, n) = (r.arg(2), int(r.arg(3)));
            let whole = list(&holder(&first, "get", json!([]))?["goods"]).into_iter().find(|g| key(g) == key(goods));
            let known = whole.is_some();
            let goods = whole.unwrap_or(goods.clone());
            let left = change(&first, &goods, -n)?;
            change(&second, &goods, n)?;
            if is(&second, "") == "face" && face(|f| text(&f["place"]) == second).is_none() {
                entity("item", &text(&goods["sku"]), "add", json!([second]))?;
            }
            if known && int(&left["count"]) < 0 {
                tell("when-doubted", "doubted", json!({ "place": first, "sku": goods["sku"], "batch": goods["batch"], "count": left["count"] }))?;
            }
            if n > 0 && face(|f| text(&f["place"]) == first).is_some() {
                low(&text(&goods["sku"]))?;
            }
            Ok(left)
        }
        // Whoever stands there says there are no more. Answers how many the books had left.
        ("Stock", "empty") => {
            let goods = r.arg(1);
            let left = list(&holder(&first, "get", json!([]))?["goods"]).iter().find(|g| key(g) == key(goods)).map(|g| int(&g["count"])).unwrap_or(0);
            if left != 0 {
                change(&first, goods, -left)?;
                tell("when-doubted", "doubted", json!({ "place": first, "sku": goods["sku"], "batch": goods["batch"], "count": left }))?;
            }
            Ok(json!(left))
        }
        // It is not where it should be: somebody should look, and count.
        ("Stock", "doubt") => {
            for goods in list(&holder(&first, "get", json!([]))?["goods"]).iter().filter(|g| int(&g["count"]) != 0) {
                tell("when-doubted", "doubted", json!({ "place": first, "sku": goods["sku"], "batch": goods["batch"], "count": goods["count"] }))?;
            }
            Ok(Value::Null)
        }
        // Somebody counted, and it was accepted: so many more (or fewer) than the books say.
        ("Stock", "correct") => change(&first, r.arg(1), int(r.arg(2))),
        // These left, on a truck: whatever is in them is not here any more.
        ("Stock", "leave") => {
            for id in list(r.arg(0)).iter().map(text) {
                let it = holder(&id, "get", json!([]))?;
                undo("Stock", "unleave", json!([id, it["at"], it["goods"]]))?;
                holder(&id, "stand", json!([GONE]))?;
                for goods in list(&it["goods"]) { entity("item", &text(&goods["sku"]), "drop", json!([id]))?; }
            }
            Ok(Value::Null)
        }
        ("Stock", "unleave") => {
            for goods in list(r.arg(2)) { entity("item", &text(&goods["sku"]), "add", json!([first]))?; }
            holder(&first, "stand", json!([r.arg(1)]))
        }
        ("Stock", "unstand") => holder(&first, "stand", json!([r.arg(1)])),
        ("Stock", "unchange") => holder(&first, "change", json!([r.arg(1), r.arg(2)])),

        // What is planned. So many of a batch in one holder are for somebody: `who for`, sku, { from, batch, quantity }.
        ("Stock", "promise") => {
            undo("Stock", "release", json!([first, second]))?;
            entity("promises", &second, "put", json!([first, r.arg(2)]))
        }
        ("Stock", "release") => {
            let had = entity("promises", &second, "drop", json!([first]))?;
            if !had.is_null() { undo("Stock", "promise", json!([first, second, had]))?; }
            Ok(had)
        }
        ("Stock", "promised") => Ok(entity("promises", &second, "all", json!([]))?[&first].clone()),
        // Where a pallet from the dock should go: an empty place, and not one that a pallet which
        // came before it is on its way to. Any, if there is none.
        ("Stock", "suggest") => {
            let rows: Vec<Value> = all()?.iter().flat_map(|i| list(&i["rows"])).collect();
            let of = |is: &str, key: &str| rows.iter().filter(|row| row["is"] == is).map(|row| text(&row[key])).collect::<std::collections::BTreeSet<_>>();
            let (taken, coming, bulk) = (of("bulk", "place"), of("dock", "from"), list(&config()["bulk"]));
            let before = coming.iter().filter(|id| **id != first).count();
            Ok(bulk.iter().filter(|p| !taken.contains(&text(p))).nth(before).or(bulk.first()).cloned().unwrap_or(Value::Null))
        }

        ("All", _) => ok(json!({ "items": all()? })),
        ("Where", _) => ok(told(&text(&item(&r.http().param("sku"))?["sku"]))?),
        ("Holder", _) => {
            let it = holder(&r.http().param("id"), "get", json!([]))?;
            if it["at"].is_null() && list(&it["goods"]).is_empty() { refuse(404, format!("there is no {} here", r.http().param("id"))) } else { ok(it) }
        }
        _ => unknown(r),
    }
}
