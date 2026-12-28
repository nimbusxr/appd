//! The outbound team's part of the office's screen: what has not left yet, how far it is and when
//! it should go; and a screen for each shipment.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Outbound" };

fn tone(state: &str) -> &'static str {
    match state { "loaded" | "on its way" => "good", "checking" => "warn", _ => "info" }
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            FACE.screen("shipment/:id", "")?;
            FACE.panel(Panel::new("shipments").screen("home").entrypoint("Shipments").title("Going out").order(20))?;
            FACE.panel(Panel::new("shipment").screen("shipment").entrypoint("Shipment"))?;
            Ok(Value::Null)
        }
        ("Shipments", "render") => {
            let mut open = list(&call("shipments", "open", json!([]))?);
            if open.is_empty() {
                return screens::show(vec![pieces::quiet("Everything has left")]);
            }
            open.sort_by_key(|s| int(&s["due"]));
            screens::show(vec![pieces::items(open.iter().map(|s| {
                let (short, waiting): (i64, i64) = list(&s["lines"]).iter().fold((0, 0), |(a, b), l| (a + int(&l["short"]), b + int(&l["waiting"])));
                let (state, late) = (text(&s["state"]), int(&s["due"]) < minute() as i64);
                let mut row = pieces::item(format!("{} to {}", text(&s["id"]), text(&s["to"])));
                let mut note = vec![if late { format!("Was to leave {}", pieces::when(int(&s["due"]))) } else { format!("Leaves {}", pieces::when(int(&s["due"]))) }];
                if waiting > 0 { note.push(format!("{waiting} waiting to be brought down")); }
                if short > 0 { note.push(format!("{short} short")); }
                row["note"] = json!(note.join(". "));
                row["tagTone"] = json!(if late || short > 0 { "warn" } else { tone(&state) });
                row["tag"] = json!(state);
                row["to"] = screens::to("shipment", &[("id", &text(&s["id"]))]);
                row
            }).collect())])
        }
        ("Shipment", "render") => {
            let s = call("shipments", "get", json!([asked.id]))?;
            let mut blocks = vec![
                pieces::eyebrow(format!("To {}", text(&s["to"]))),
                pieces::title(asked.id.clone()),
                pieces::notice(tone(&text(&s["state"])), if s["left"].is_null() { format!("{}. Leaves {}", capital(&text(&s["state"])), pieces::when(int(&s["due"]))) } else { format!("Left {}", pieces::ago(int(&s["left"]))) }),
                pieces::table(&["Thing", "Batch", "How many", "From", "In", "State"], list(&s["parts"]).iter().map(|p| vec![p["name"].clone(), p["batch"].clone(), json!(int(&p["quantity"]).to_string()), p["place"].clone(), json!(text(&p["unit"])), p["at"].clone()]).collect()),
            ];
            let wants: Vec<Value> = list(&s["lines"]).into_iter().filter(|l| int(&l["short"]) + int(&l["waiting"]) > 0).collect();
            for l in &wants {
                if int(&l["waiting"]) > 0 { blocks.push(pieces::notice("info", format!("{} × {} waiting to be brought down", int(&l["waiting"]), text(&l["name"])))); }
                if int(&l["short"]) > 0 { blocks.push(pieces::notice("warn", format!("{} × {} are nowhere here", int(&l["short"]), text(&l["name"])))); }
            }
            if s["left"].is_null() && (!wants.is_empty() || list(&s["parts"]).iter().any(|p| p["at"] == "asked")) {
                blocks.push(screens::with(screens::action_then("Send it with what there is", "POST", format!("/shipments/{}/rest", asked.id), Value::Null, "Nobody looks for the rest any more."), "style", json!("plain")));
            }
            screens::show_titled(asked.id, blocks)
        }
        _ => unknown(r),
    }
}

fn capital(words: &str) -> String {
    let mut all = words.chars();
    all.next().map(|first| first.to_uppercase().collect::<String>() + all.as_str()).unwrap_or_default()
}
