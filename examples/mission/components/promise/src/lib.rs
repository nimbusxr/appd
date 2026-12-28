//! One thing a service promises, and how much room is left before the promise breaks: "the checkout
//! answers within a second, 999 times of a thousand". What may go wrong in 28 days is a budget. While
//! some of it is left nobody has to be woken; when an hour uses up what two days are for, somebody has
//! to act, and is told which version does it, whoever's version that is.
//!
//! How long answers take, and which fail, the application measures itself (ADR 82). No team does
//! anything for that.
//!
//! Configuration: `title`, `team`, `app` (what the watched application is installed as here), `of`
//! ("<scope>/<component>", or several), `within` (milliseconds), or `late` (for what is done with no
//! connection: how soon it is to arrive), or neither (that it goes through at all), `target` (99.9),
//! `serves` (which product outcomes rest on it), `by` (who acts), `before` (`{ answers, missed }`
//! of the days before anything was heard), `order`.
use appd::*;
use appd::screens::Panel;
use mission::*;

component!(handle);

/// For how long somebody who said so is on it.
const TAKEN: i64 = 4 * 3_600_000;

/// A new version that some people have, beneath what was promised, and how it does for them.
struct Tried {
    component: String,
    variant: String,
    percent: i64,
    next: Share,
    rest: Share,
}
/// "new shipping (next)": what people call it.
fn new(component: &str, variant: &str) -> String {
    format!("new {} ({variant})", component.rsplit('/').next().unwrap_or_default())
}
impl Tried {
    fn name(&self) -> String { new(&self.component, &self.variant) }
    fn harms(&self) -> bool { self.next.of >= ENOUGH && self.rest.of >= ENOUGH && apart(&self.next, &self.rest) < -3.0 }
}

fn tried(seen: &Value, promise: &Value) -> Vec<Tried> {
    let mut all = Vec::new();
    for (component, runs) in seen["releases"].as_object().into_iter().flatten() {
        for (variant, v) in runs["variants"].as_object().into_iter().flatten() {
            let (next, rest) = arms(component, variant, runs);
            let side = |arm: &str| Answers::sum(seen, promise, |t| Answers::read(&t["arms"][component][arm], promise), "hour").share();
            let one = Tried { component: component.clone(), variant: variant.clone(), percent: int(&v["percent"]), next: side(&next), rest: side(&rest) };
            if one.next.of + one.rest.of > 0 { all.push(one); }
        }
    }
    all.sort_by(|a, b| b.harms().cmp(&a.harms()));
    all
}

fn now_(seen: &Value, kept: &Value) -> Value {
    let config = config();
    let budget = Budget::of(seen, &config, int(&kept["fixed"]["at"]), today());
    let (left, target) = (budget.now(), format!("{}%", config["target"]));
    let mut now = json!({ "value": format!("{left}%"), "left": format!("{left}%"), "short": format!("{left}% left"), "kept": budget.month.percent(), "target": target, "order": left, "burning": budget.burning, "course": { "points": budget.left.iter().map(|n| n.round()).collect::<Vec<_>>(), "every": "day", "low": 0, "high": 100, "after": "%", "alert": budget.burning, "sample": !config["before"].is_null() }, "marks": [] });
    if budget.month.all == 0 {
        for key in ["value", "left", "kept"] { now[key] = json!("–"); }
        now["short"] = json!("Nothing yet");
        now["line"] = json!("Nothing was asked of it in 28 days");
        now["course"]["points"] = json!([]);
        return now;
    }
    let pace = match budget.gone_in { Some(n) => format!("gone in {n} hour{} at this pace", if n == 1 { "" } else { "s" }), None => "and the promise is broken for this month".into() };
    let is_taken = now_ms() - int(&kept["taken"]) < TAKEN;
    now["line"] = json!(if budget.burning { format!("of the budget left, {pace}") } else if left == 0 { "of the budget left: the promise is broken for this month".into() } else { format!("of the budget left. Kept {} of the time, and the target is {target}", budget.month.percent()) });
    if budget.burning {
        let mark = if is_taken { json!({ "text": "Being handled", "tone": "hint" }) } else { json!({ "text": "Act now", "tone": "alert" }) };
        now["marks"] = json!([mark]);
        now["need"] = json!({ "title": format!("{}: not for {} of 100", text(&config["title"]), said(100.0 - budget.hour.share().of_100())), "text": format!("{}. {}", text(&config["by"]), if budget.gone_in.is_some() { format!("The budget is {pace}") } else { "The budget is gone".into() }), "mark": mark, "order": 10 });
        let mut choices: Vec<Value> = tried(seen, &config).iter().filter(|t| t.harms()).map(|t| choice(&format!("Pull back the {}", t.name()), "primary", json!({ "do": "pull", "component": t.component, "variant": t.variant }))).collect();
        if !is_taken { choices.push(choice("I'm on it", "plain", json!({ "do": "take" }))); }
        now["choices"] = json!(choices);
    } else if now_ms() - int(&kept["fixed"]["at"]) < DAY {
        now["marks"] = json!([{ "text": "Recovering", "tone": "hint" }]);
    }
    now
}

fn now_ms() -> i64 {
    minute() as i64
}

/// What changed beneath it: the versions side by side.
fn changed(seen: &Value, kept: &Value, page: &Value) -> Value {
    let (config, title) = (config(), "What changed");
    let in_time = if config["within"].is_null() && config["late"].is_null() { "go through" } else { "in time" };
    let all = tried(seen, &config);
    let row = |who: String, share: &Share| json!({ "title": who, "value": format!("{}% {in_time}", said(share.of_100())) });
    let one = |t: &Tried| row(format!("{}, for {} of 100 people", t.name().replacen('n', "N", 1), t.percent), &t.next);
    // The one that does it, beside everybody else; or all there are, and none stands out.
    let rows = match all.iter().find(|t| t.harms()) {
        Some(t) => vec![one(t), row("Everybody else".into(), &t.rest)],
        None => all.iter().map(one).collect(),
    };
    let fixed = &kept["fixed"];
    let words = if let Some(t) = all.iter().find(|t| t.harms()) {
        format!("It is the {}. For everybody else it is as it was.", t.name())
    } else if page["now"]["burning"] == json!(true) {
        "No new version does it: it is as slow for everybody.".into()
    } else if now_ms() - int(&fixed["at"]) < DAY {
        format!("The {} was pulled back {}.", text(&fixed["what"]), ago(int(&fixed["at"])))
    } else if all.is_empty() {
        "Nothing new is running beneath it.".into()
    } else {
        String::new()
    };
    let mut the = json!({ "title": title, "text": words, "rows": rows });
    if page["now"]["burning"] == json!(true) {
        the["presses"] = presses(&page["buttons"], &within(&text(&config["by"])), "")["presses"].clone();
    }
    the
}

fn place(name: &str) -> String {
    match name { "origin" => "Cloud".into(), "nodes" => "Devices on their own".into(), region => format!("Cloud, {region}") }
}

fn handle(r: &Request) -> Result {
    let me = installed_as();
    let kept = || entity(&me, "now", "get", json!([]));
    match r.target() {
        ("activate", _) => {
            let (config, screen) = (config(), format!("technical/{me}"));
            let face = screens::Face { shell: "office.ui", team: Box::leak(text(&config["team"]).into_boxed_str()) };
            face.screen(&screen, &text(&config["title"]))?;
            face.panel(Panel::new(&me).screen(&screen).entrypoint("Page"))?;
            register("outcomes", "technical", &me, json!({ "title": config["title"], "team": config["team"], "app": config["app"], "serves": config["serves"], "by": config["by"], "order": config["order"], "reads": reads(&config) }), Some("Promise"))?;
            Ok(Value::Null)
        }
        (kind, "get") if kind.starts_with("entity:") => Ok(state::get("kept").unwrap_or(json!({}))),
        (kind, "set") if kind.starts_with("entity:") => {
            let mut kept = state::get("kept").unwrap_or(json!({}));
            kept[text(r.arg(0))] = r.arg(1).clone();
            state::put("kept", &kept);
            Ok(Value::Null)
        }
        ("Kept", _) => ok(kept()?),
        ("Promise", "now") => Ok(now_(r.arg(0), &kept()?)),
        ("Promise", "decide") => {
            let (what, seen, title) = (r.arg(0), r.arg(1), text(&config()["title"]));
            if what["do"] == "take" {
                entity(&me, "now", "set", json!(["taken", now()]))?;
                return Ok(json!({ "wrote": format!("Took it on: {}", within(&title)) }));
            }
            let (component, variant) = (text(&what["component"]), text(&what["variant"]));
            let runs = &seen["releases"][&component];
            let Some(there) = runs["variants"].get(&variant).filter(|_| what["do"] == "pull") else { return refuse(409, "that version does not run any more") };
            outside("watched", &steered(&component, &variant, runs), json!({ "do": "pull", "seen": there["seen"] }))?;
            let name = new(&component, &variant);
            // Whole minutes are measured: the next one is the first that is all without it.
            entity(&me, "now", "set", json!(["fixed", { "at": now(), "what": name }]))?;
            Ok(json!({ "wrote": format!("Pulled back the {name}") }))
        }
        ("Page", "render") => {
            let (config, page, kept) = (config(), call("outcomes", "page", json!([format!("technical/{me}")]))?, kept()?);
            let seen = &page["seen"];
            let mut places: Vec<(String, Answers)> = Vec::new();
            for of in reads(&config) {
                for (name, took) in seen["hour"][&of]["places"].as_object().into_iter().flatten() {
                    let here = Answers::read(took, &config);
                    match places.iter_mut().find(|(n, _)| n == name) { Some((_, had)) => *had = had.and(here), None => places.push((name.clone(), here)) }
                }
            }
            let rows = places.iter().filter(|(_, a)| a.all > 0).map(|(name, a)| json!({ "title": place(name), "value": a.percent() })).collect();
            screens::show(vec![page["thread"].clone(), wide(&text(&config["title"]), &Value::Null, &page["now"]), boxes(vec![changed(seen, &kept, &page), a_box("Where, in the last hour", rows, "Nothing was asked of it in the last hour.")])])
        }
        _ => unknown(r),
    }
}
