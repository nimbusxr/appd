//! One thing the company wants for people, month by month. Leaders say what it is and set its aim.
//!
//! How customers and team members find it is asked of them, not counted by a computer: the numbers
//! are given here (`months`), by whoever asks them.
//!
//! Configuration: `title`, `whose` ("customers", "team", or neither), `months` (twelve numbers, the
//! last one now), `unit`, `aim`, `review` (when leaders look at it again), `next` (the aims there are
//! to choose from for the next quarter, where that is to be decided), `by` (who decides),
//! `first` (is it on the first screen), `order`.
use appd::*;
use appd::screens::Panel;
use mission::*;

component!(handle);

fn now_(kept: &Value) -> Value {
    let config = config();
    let (months, unit) = (numbers(&config["months"]), text(&config["unit"]));
    let (first, last) = (months.first().copied().unwrap_or(0.0), months.last().copied().unwrap_or(0.0));
    let direction = if last > first { "up from" } else if last < first { "down from" } else { "as it was at" };
    let mut now = json!({
        "value": said(last), "unit": unit, "short": format!("{} {unit}", said(last)),
        "line": format!("{unit}, {direction} {}", said(first)),
        "course": course(&months, config["aim"].as_f64(), "month"),
        "sample": true,
    });
    if kept["aim"].is_null() && !numbers(&config["next"]).is_empty() {
        now["need"] = json!({ "title": format!("{} has no aim for next quarter", text(&config["title"])), "text": format!("{}. {}", text(&config["by"]), text(&config["review"])), "mark": { "text": "This month", "tone": "hint" }, "order": 40 });
        let aim = int(&config["aim"]);
        now["choices"] = numbers(&config["next"]).iter().enumerate().map(|(i, n)| {
            let n = *n as i64;
            choice(&if n == aim { format!("Keep {n}") } else { format!("Aim for {n}") }, if i == 0 { "primary" } else { "plain" }, json!({ "aim": n }))
        }).collect();
    }
    now
}

fn handle(r: &Request) -> Result {
    let me = installed_as();
    let kept = || entity(&me, "now", "get", json!([]));
    match r.target() {
        ("activate", _) => {
            let (config, screen) = (config(), format!("business/{me}"));
            let face = screens::Face { shell: "office.ui", team: "Leaders" };
            face.screen(&screen, &text(&config["title"]))?;
            face.panel(Panel::new(&me).screen(&screen).entrypoint("Page"))?;
            register("outcomes", "business", &me, json!({ "title": config["title"], "whose": config["whose"], "first": config["first"], "order": config["order"], "by": config["by"] }), Some("Outcome"))?;
            Ok(Value::Null)
        }
        (kind, "get") if kind.starts_with("entity:") => Ok(state::get("kept").unwrap_or(json!({}))),
        (kind, "aim") if kind.starts_with("entity:") => {
            state::put("kept", &json!({ "aim": r.arg(0) }));
            Ok(Value::Null)
        }
        ("Outcome", "now") => Ok(now_(&kept()?)),
        ("Outcome", "decide") => {
            let aim = r.arg(0)["aim"].clone();
            if !numbers(&config()["next"]).iter().any(|n| *n as i64 == int(&aim)) {
                return refuse(422, "that is none of the aims there are to choose from");
            }
            if !kept()?["aim"].is_null() {
                return refuse(409, "the aim for next quarter is set");
            }
            entity(&me, "now", "aim", json!([aim]))?;
            Ok(json!({ "wrote": format!("Set next quarter's aim for {} at {}", text(&config()["title"]), int(&aim)) }))
        }
        ("Kept", _) => ok(kept()?),
        ("Page", "render") => {
            let (config, page, kept) = (config(), call("outcomes", "page", json!([format!("business/{me}")]))?, kept()?);
            let unit = text(&config["unit"]);
            let next = if !kept["aim"].is_null() {
                json!({ "title": "Next quarter", "text": format!("The aim is {} {unit}.", int(&kept["aim"])) })
            } else if numbers(&config["next"]).is_empty() {
                json!({ "title": "Next quarter", "text": format!("The aim stays at {} {unit}. {}", int(&config["aim"]), text(&config["review"])) })
            } else {
                let asks = presses(&page["buttons"], &within(&text(&config["by"])), "");
                json!({ "title": "Next quarter", "text": format!("There is no aim yet. This quarter's is {}.", int(&config["aim"])), "presses": asks["presses"] })
            };
            screens::show(vec![page["thread"].clone(), wide(&text(&config["title"]), &config["whose"], &page["now"]), boxes(vec![a_box("What moves it", list(&page["moved"]), "No team is given this one. It follows from the others."), next])])
        }
        _ => unknown(r),
    }
}
