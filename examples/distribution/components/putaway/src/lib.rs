//! Putting away: a pallet on the dock goes to a place for whole pallets, and keeps its number
//! there. The inbound team's component.
//!
//! A pallet goes up with a lift, so its manifest says `"when": ["lift-certified"]`: whether
//! somebody may drive one is answered by whatever the application installs under that name. This
//! component does not ask, and is not there for anyone it does not hold for, so the floor team's
//! component never gives them this work.
//!
//! Where to is a suggestion. The place that is scanned is where the pallet is. Only a batch that
//! was put on hold meanwhile has one place to go.
use appd::*;

component!(handle);

/// Is its batch on hold, as far as is known here? Then: where such a thing goes.
fn aside(about: &Value) -> Result<Option<String>> {
    if list(&call("holds", "check", json!([[about]]))?).is_empty() { return Ok(None) }
    Ok(Some(text(&call("stock", "aside", json!([]))?)))
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "put-away", json!({ "title": "Put away" }), Some("PutAway"))?;
            Ok(Value::Null)
        }
        ("PutAway", "show") => {
            // Looked at so that whoever does this with no signal has it with them.
            call("stock", "in", json!([about["pallet"]]))?;
            call("stock", "where", json!([about["sku"]]))?;
            let aside = aside(about)?;
            let to = aside.clone().unwrap_or(text(&about["to"]));
            Ok(json!([
                pieces::eyebrow(format!("Pallet {}", text(&about["pallet"]))),
                pieces::title(format!("{} × {}", int(&about["quantity"]), text(&about["name"]))),
                pieces::notice(if aside.is_some() { "warn" } else { "info" }, if aside.is_some() { format!("Batch {} is on hold. From the dock to {to}", text(&about["batch"])) } else { format!("From the dock to {to}") }),
                pieces::scan("Scan the place", "POST", format!("/work/{}/done", text(&task["id"])), Value::Null),
                pieces::quiet(if aside.is_some() { "Nothing of this batch may be sent." } else { "Any place for pallets will do if that one is full. Scan the one it is in." }),
            ]))
        }
        ("PutAway", "done") => {
            let place = text(&r.arg(1)["code"]);
            if let Some(aside) = aside(about)?.filter(|aside| *aside != place) {
                return refuse(409, format!("batch {} is on hold: take it to {aside}", text(&about["batch"])));
            }
            let came = list(&call("stock", "in", json!([about["pallet"]]))?["goods"]).first().map(|g| int(&g["came"])).unwrap_or(0);
            call("stock", "stand", json!([about["pallet"], place]))?;
            count("pallets", 1)?;
            let seconds = ((now() as i64 - came) / 1000).clamp(1, 30 * 86_400);
            count("seconds", seconds as u32)?;
            if seconds <= 3600 { count("within-the-hour", 1)?; }
            Ok(json!({ "place": place }))
        }
        _ => unknown(r),
    }
}
