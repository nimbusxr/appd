//! One thing people can do, or have, that a team can move by what it makes: week by week, out of a
//! hundred who might have. The team installs it under a name of its own, as often as it has any.
//!
//! What it is counted by is in the application it is about (`counts`, ADR 76). There it is counted
//! once for each time it happened, whatever was asked again, and also what was done with no
//! connection and arrived later.
//!
//! Configuration: `title`, `team`, `whose` ("customers" or "team"), `app` (what the watched
//! application is installed as here), `outcome`: `{ of: "<scope>/<component>", count, per: { of,
//! count } }` (`of` may be several), `aim`, `moves` (which business outcomes), `before` (the eleven
//! weeks before this one, where nothing was heard of them), `order`.
use appd::*;
use appd::screens::Panel;
use mission::*;

component!(handle);

fn now_(seen: &Value) -> Value {
    let config = config();
    let (points, this) = weeks(seen, &config["outcome"], &numbers(&config["before"]), today());
    let aim = config["aim"].as_f64().unwrap_or(100.0);
    let mut now = json!({ "unit": "of 100", "course": course(&points, Some(aim), "week"), "aim": said(aim), "slipping": false });
    now["course"]["sample"] = json!(!numbers(&config["before"]).is_empty());
    let first = points.first().copied().unwrap_or(0.0);
    if this.of == 0 {
        now["value"] = json!("–");
        now["short"] = json!("Nothing yet");
        now["line"] = json!(format!("Nothing was counted this week. {} looks after it", text(&config["team"])));
        return now;
    }
    let value = this.of_100();
    // It goes the wrong way: by more than a half in twelve weeks, and not on the word of a few.
    now["slipping"] = json!(points.len() > 1 && this.of >= ENOUGH && (value - first) * (aim - first).signum() < -0.5);
    now["value"] = json!(said(value));
    now["short"] = json!(format!("{} of 100", said(value)));
    now["line"] = json!(if points.len() > 1 { format!("of 100. It was {}. {} looks after it", said(first), text(&config["team"])) } else { format!("of 100. {} looks after it", text(&config["team"])) });
    now["counted"] = this.kept();
    now
}

fn handle(r: &Request) -> Result {
    let me = installed_as();
    match r.target() {
        ("activate", _) => {
            let (config, screen) = (config(), format!("product/{me}"));
            let face = screens::Face { shell: "office.ui", team: Box::leak(text(&config["team"]).into_boxed_str()) };
            face.screen(&screen, &text(&config["title"]))?;
            face.panel(Panel::new(&me).screen(&screen).entrypoint("Page"))?;
            register("outcomes", "product", &me, json!({ "title": config["title"], "team": config["team"], "whose": config["whose"], "app": config["app"], "moves": config["moves"], "order": config["order"], "reads": reads(&config["outcome"]) }), Some("Outcome"))?;
            Ok(Value::Null)
        }
        ("Outcome", "now") => Ok(now_(r.arg(0))),
        ("Page", "render") => {
            let (config, page) = (config(), call("outcomes", "page", json!([format!("product/{me}")]))?);
            screens::show(vec![page["thread"].clone(), wide(&text(&config["title"]), &config["whose"], &page["now"]), boxes(vec![a_box("Being tried", list(&page["tried"]), "Nothing right now."), a_box("What it depends on", list(&page["rests"]), "Nobody has made a promise for it.")])])
        }
        _ => unknown(r),
    }
}
