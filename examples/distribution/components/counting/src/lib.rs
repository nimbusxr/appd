//! Counting: somebody goes and counts one batch in one place. The stock control team's component.
//!
//! Whoever counts is not told what the books say, or they would find just that. As many as the
//! books say, and it is done. If not, nothing changes yet: the difference waits for a supervisor
//! (count-desk), who takes it over or has it counted again. What is taken over is the difference
//! and not the number, so what was taken from the shelf meanwhile stays taken.
//!
//! A count is asked for when stock doubts itself: somebody found fewer than it said, or it says
//! fewer than none. Anybody may ask for one as well.
use appd::*;

component!(handle);

fn ask(place: &str, goods: &Value) -> Result {
    let item = call("stock", "item", json!([goods["sku"]]))?;
    call("work", "add", json!(["count",
        { "say": format!("Count {} at {place}", text(&item["name"])), "place": place, "sku": goods["sku"], "name": item["name"], "batch": goods["batch"] },
        2, { "id": format!("count-{place}-{}-{}", text(&goods["sku"]), text(&goods["batch"])) }]))
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "count", json!({ "title": "Count" }), Some("Counting"))?;
            register("stock", "when-doubted", "counting", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        // differences/open: what was counted and was not what the books say.
        ("entity:differences", method) => {
            let mut open = state::get("open").unwrap_or(json!({}));
            let had = open[text(r.arg(0))].clone();
            match method {
                "put" => open[text(r.arg(0))] = r.arg(1).clone(),
                "drop" => { open.as_object_mut().map(|all| all.remove(&text(r.arg(0)))); }
                _ => return Ok(json!(open.as_object().map(|all| all.values().cloned().collect::<Vec<_>>()).unwrap_or_default())),
            }
            state::put("open", &open);
            Ok(had)
        }
        ("Hears", "doubted") => ask(&text(&r.arg(0)["place"]), r.arg(0)),
        ("Differences", "all") => entity("differences", "open", "all", json!([])),
        ("Differences", "put") => entity("differences", "open", "put", json!([r.arg(0), r.arg(1)])),
        // A supervisor's word on one: the books follow the count, or it is counted again.
        ("Differences", "settle") => {
            let it = entity("differences", "open", "drop", json!([r.arg(0)]))?;
            if it.is_null() {
                return refuse(404, "that is settled already");
            }
            undo("Differences", "put", json!([r.arg(0), it]))?;
            if r.arg(1) == &json!(true) { call("stock", "correct", json!([it["place"], it, it["by"]]))?; } else { ask(&text(&it["place"]), &it)?; }
            Ok(it)
        }
        ("All", _) => ok(json!({ "differences": entity("differences", "open", "all", json!([]))? })),
        ("Count", _) => {
            let place = text(&r.http().body["place"]);
            let mut asked = Vec::new();
            for goods in list(&call("stock", "in", json!([place]))?["goods"]) {
                asked.push(ask(&place, &goods)?);
            }
            if asked.is_empty() { refuse(409, format!("there is nothing in {place} to count")) } else { created(json!({ "counts": asked })) }
        }
        ("Counting", "show") => {
            call("stock", "where", json!([about["sku"]]))?;
            Ok(json!([
                pieces::eyebrow(format!("At {}", text(&about["place"]))),
                pieces::title(format!("Count {}", text(&about["name"]))),
                pieces::notice("info", format!("Only batch {}", text(&about["batch"]))),
                pieces::field("quantity", "How many are there", "number"),
                screens::action_then("That is how many", "POST", format!("/work/{}/done", text(&task["id"])), json!({ "quantity": screens::chosen("quantity") }), "{say}"),
            ]))
        }
        ("Counting", "done") => {
            let said = &r.arg(1)["quantity"];
            let Some(n) = said.as_i64().or_else(|| text(said).trim().parse().ok()).filter(|n| *n >= 0) else {
                return refuse(422, "say how many there are: none, or more");
            };
            let place = text(&about["place"]);
            let rows = list(&call("stock", "in", json!([place]))?["goods"]);
            let had = rows.iter().find(|g| g["sku"] == about["sku"] && g["batch"] == about["batch"]).map(|g| int(&g["count"])).unwrap_or(0);
            if n != had {
                let it = json!({ "id": task["id"], "place": place, "sku": about["sku"], "name": about["name"], "batch": about["batch"], "counted": n, "by": n - had, "who": subject(), "at": now() });
                undo("Differences", "settled", json!([task["id"]]))?;
                entity("differences", "open", "put", json!([task["id"], it]))?;
            }
            Ok(json!({ "agrees": n == had, "say": if n == had { "That is what the books say." } else { "That is not what the books say. A supervisor looks at it." } }))
        }
        ("Differences", "settled") => entity("differences", "open", "drop", json!([r.arg(0)])),
        _ => unknown(r),
    }
}
