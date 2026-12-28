//! Something new that some people have, for so long as was agreed beforehand. A team tries it because
//! it may do people good, and nobody knows yet: that it costs something at first is no reason to take
//! it back the same afternoon. What is agreed as well is when it goes too far. Then it ends itself,
//! with nobody looking.
//!
//! It judges by the people who were given it against those who were not (ADR 76), whoever's numbers
//! those are.
//!
//! Configuration: `title`, `team`, `app` (what the watched application is installed as here),
//! `component` and `variant` there, `days`, `meant` (which product outcomes it is to move), `by`
//! (who decides), `customers` and `crew`: `{ outcome, says }`, what is counted for each side
//! (`{n}` of a hundred with it, `{m}` without), `unknown` (what will not be known for a while),
//! `limit`: `{ least, after }` (it ends when fewer than so many of a hundred customers get there; not
//! on the word of fewer people than `after`), `says`: `{ better, same, worse }`, in a sentence.
use appd::*;
use appd::screens::Panel;
use mission::*;

component!(handle);

struct Trial {
    config: &'static Value,
    component: String,
    variant: String,
}

impl Trial {
    fn new() -> Trial {
        let config = config();
        Trial { component: text(&config["component"]), variant: text(&config["variant"]), config }
    }
    fn title(&self) -> String { text(&self.config["title"]) }
    fn days(&self) -> i64 { int(&self.config["days"]) }
    /// Those who have it, and everybody else, as far as this side is counted.
    fn counted(&self, seen: &Value, arms: &Value, side: &str) -> (Share, Share) {
        let of = |arm: &Value| Share::arm(seen, &self.config[side]["outcome"], &self.component, &text(arm));
        (of(&arms[0]), of(&arms[1]))
    }
    fn side(&self, seen: &Value, kept: &Value, side: &str) -> (Share, Share) {
        let (next, rest) = self.counted(seen, &kept["arms"], side);
        (next.less(&kept["was"][side][0]), rest.less(&kept["was"][side][1]))
    }
    /// All that was counted until now, so that the same trial can begin again and start from nothing.
    fn all(&self, seen: &Value, arms: &Value) -> Value {
        let both = |side| { let (next, rest) = self.counted(seen, arms, side); json!([next.kept(), rest.kept()]) };
        json!({ "customers": both("customers"), "crew": both("crew") })
    }
    fn says(&self, seen: &Value, kept: &Value, side: &str) -> String {
        if self.config[side].is_null() { return "Nothing is counted for them.".into(); }
        let (next, rest) = self.side(seen, kept, side);
        if next.of < ENOUGH || rest.of < ENOUGH { return format!("Too early to say. {} people so far.", next.of); }
        text(&self.config[side]["says"]).replace("{n}", &said(next.of_100())).replace("{m}", &said(rest.of_100()))
    }
    /// Fewer customers get there than was agreed, and it is not for want of asking enough of them.
    fn past(&self, seen: &Value, kept: &Value) -> bool {
        let limit = &self.config["limit"];
        let Some(least) = limit["least"].as_f64() else { return false };
        let (next, _) = self.side(seen, kept, "customers");
        let error = (least * (100.0 - least) / next.of.max(1) as f64).sqrt();
        next.of >= int(&limit["after"]).max(ENOUGH) && next.of_100() < least - 2.0 * error
    }
    fn steer(&self, seen: &Value, what: Value) -> Result {
        outside("watched", &steered(&self.component, &self.variant, &seen["releases"][&self.component]), what)
    }
}

fn runs(kept: &Value) -> bool {
    !kept["began"].is_null() && kept["ended"].is_null()
}

fn now_(seen: &Value, kept: &Value) -> Value {
    let it = Trial::new();
    let (title, days, by) = (it.title(), it.days(), text(&it.config["by"]));
    let mut now = json!({ "marks": [] });
    let (mark, says) = if kept["began"].is_null() {
        (json!({ "text": "Not begun" }), "Nobody has it yet".to_string())
    } else if !kept["ended"].is_null() {
        match kept["ended"]["why"].as_str().unwrap_or_default() {
            "limit" => (json!({ "text": "✕ Past its limit", "tone": "alert" }), "Too few customers got there, so it ended itself".to_string()),
            "everybody" => (json!({ "text": "Decided" }), "Everybody has it now".into()),
            "back" => (json!({ "text": "Decided" }), "Back to the old way".into()),
            "early" => (json!({ "text": "Ended early" }), "Ended before we knew whether it helps".into()),
            _ => (json!({ "text": "Over" }), "It does not run any more".into()),
        }
    } else {
        let day = (now_ms() - int(&kept["began"])) / DAY + 1;
        let ready = day > days;
        let (next, rest) = it.side(seen, kept, "customers");
        let sure = next.of >= ENOUGH && rest.of >= ENOUGH;
        let how = if !sure { "early" } else { match apart(&next, &rest) { z if z < -3.0 => "worse", z if z > 3.0 => "better", _ => "same" } };
        let says = if how == "early" { format!("Too early to say. {} people so far", next.of) } else { text(&it.config["says"][how]) };
        now["how"] = json!(how);
        now["choices"] = json!(if ready {
            vec![choice("Give it to everybody", "primary", json!("give")), choice("Go back to the old way", "plain", json!("back"))]
        } else if kept["goes_on"].is_null() {
            vec![choice(&format!("Go on until day {days}"), "primary", json!("go on")), choice("End it now", "plain", json!("end"))]
        } else {
            vec![choice("End it now", "plain", json!("end"))]
        });
        if ready {
            now["need"] = json!({ "title": format!("{title} has run its {days} days"), "text": format!("{by}. Give it to everybody, or go back"), "mark": { "text": "Decide", "tone": "ink" }, "order": 20 });
        } else if how == "worse" && kept["goes_on"].is_null() {
            now["need"] = json!({ "title": format!("{title} is worse for customers"), "text": format!("{by}. Go on until day {days}, or end it"), "mark": { "text": "This week", "tone": "hint" }, "order": 30 });
        }
        (if ready { json!({ "text": "Ready to decide", "tone": "ink" }) } else { json!({ "text": format!("Day {day} of {days}") }) }, says)
    };
    if mark["tone"].is_null() { now["short"] = mark["text"].clone(); } else { now["marks"] = json!([mark]); }
    now["mark"] = mark;
    now["says"] = json!(says);
    now
}

fn now_ms() -> i64 {
    minute() as i64
}

fn end(me: &str, it: &Trial, seen: &Value, why: &str) -> Result {
    let kept = entity(me, "now", "get", json!([]))?;
    entity(me, "now", "end", json!([{ "why": why, "at": now() }, it.all(seen, &kept["arms"])]))
}

/// It begins when it runs there, and is over when it does not any more, whoever did that. And it
/// ends when it is past what was agreed.
fn check(me: &str, seen: &Value) -> Result {
    let (it, kept) = (Trial::new(), entity(me, "now", "get", json!([]))?);
    let there = &seen["releases"][&it.component];
    if there.is_null() || seen["silent"] == json!(true) {
        return Ok(Value::Null);
    }
    let there_now = !there["variants"][&it.variant].is_null();
    match (there_now, runs(&kept)) {
        // What was heard may be from just before it ended.
        (true, false) if int(&seen["heard"]) > int(&kept["ended"]["at"]) + 5_000 => {
            let (next, rest) = arms(&it.component, &it.variant, there);
            if entity(me, "now", "begin", json!([now(), [next, rest]]))? == json!(true) {
                call("outcomes", "wrote", json!([it.config["by"], format!("Began {}, for {} of 100 people", it.title(), int(&there["variants"][&it.variant]["percent"]))]))?;
            }
        }
        (false, true) => {
            if end(me, &it, seen, "gone")? == json!(true) {
                call("outcomes", "wrote", json!([it.config["by"], format!("{} does not run any more", it.title())]))?;
            }
        }
        (true, true) if it.past(seen, &kept) => {
            it.steer(seen, json!({ "do": "pull", "seen": there["variants"][&it.variant]["seen"] }))?;
            if end(me, &it, seen, "limit")? == json!(true) {
                call("outcomes", "wrote", json!(["Agreed limit", format!("Ended {} by itself", it.title())]))?;
            }
        }
        _ => {}
    }
    Ok(Value::Null)
}

fn handle(r: &Request) -> Result {
    let me = installed_as();
    let kept = || entity(&me, "now", "get", json!([]));
    match r.target() {
        ("activate", _) => {
            let (it, screen) = (Trial::new(), format!("product/trial/{me}"));
            let face = screens::Face { shell: "office.ui", team: Box::leak(text(&it.config["team"]).into_boxed_str()) };
            face.screen(&screen, &it.title())?;
            face.panel(Panel::new(&me).screen(&screen).entrypoint("Page"))?;
            let c = &it.config;
            register("outcomes", "trial", &me, json!({ "title": c["title"], "team": c["team"], "app": c["app"], "component": c["component"], "variant": c["variant"], "meant": c["meant"], "by": c["by"], "order": c["order"], "reads": reads(c) }), Some("Trial"))?;
            Ok(Value::Null)
        }
        (kind, "get") if kind.starts_with("entity:") => Ok(state::get("kept").unwrap_or(json!({}))),
        // Two people look at the same moment: it begins once, and ends once.
        (kind, "begin") if kind.starts_with("entity:") => {
            let had = state::get("kept").unwrap_or(json!({}));
            if runs(&had) { return Ok(json!(false)); }
            state::put("kept", &json!({ "began": r.arg(0), "arms": r.arg(1), "was": had["all"] }));
            Ok(json!(true))
        }
        (kind, "end") if kind.starts_with("entity:") => {
            let mut had = state::get("kept").unwrap_or(json!({}));
            if !runs(&had) { return Ok(json!(false)); }
            had["ended"] = r.arg(0).clone();
            had["all"] = r.arg(1).clone();
            state::put("kept", &had);
            Ok(json!(true))
        }
        (kind, "go on") if kind.starts_with("entity:") => {
            let mut had = state::get("kept").unwrap_or(json!({}));
            had["goes_on"] = r.arg(0).clone();
            state::put("kept", &had);
            Ok(Value::Null)
        }
        ("Kept", _) => ok(kept()?),
        ("Trial", "now") => Ok(now_(r.arg(0), &kept()?)),
        ("Trial", "check") => check(&me, r.arg(0)),
        ("Trial", "decide") => {
            let (what, seen, it, had) = (text(r.arg(0)), r.arg(1), Trial::new(), kept()?);
            let there = &seen["releases"][&it.component];
            if !runs(&had) || there["variants"][&it.variant].is_null() {
                return refuse(409, "it does not run any more");
            }
            let pull = json!({ "do": "pull", "seen": there["variants"][&it.variant]["seen"] });
            let wrote = match what.as_str() {
                "go on" => { entity(&me, "now", "go on", json!([now()]))?; format!("{} goes on until day {}", it.title(), it.days()) }
                "end" => { it.steer(seen, pull)?; end(&me, &it, seen, "early")?; format!("Ended {} early", it.title()) }
                "back" => { it.steer(seen, pull)?; end(&me, &it, seen, "back")?; format!("Went back from {}", it.title()) }
                "give" => { it.steer(seen, json!({ "do": "promote", "seen": there["seen"] }))?; end(&me, &it, seen, "everybody")?; format!("Gave {} to everybody", it.title()) }
                _ => return refuse(422, "that is not one of the things that can be decided"),
            };
            Ok(json!({ "wrote": wrote }))
        }
        ("Page", "render") => {
            let (it, page, kept) = (Trial::new(), call("outcomes", "page", json!([format!("trial/{me}")]))?, kept()?);
            let (now, seen) = (&page["now"], &page["seen"]);
            let mut blocks = vec![head(&it.title(), &text(&now["says"]), now["mark"].clone())];
            let limit = &it.config["limit"]["least"];
            if !kept["began"].is_null() {
                blocks.push(json!({ "sides": [
                    { "title": "For customers", "whose": "customers", "text": it.says(seen, &kept, "customers") },
                    { "title": "We don't know yet", "text": it.config["unknown"] },
                    { "title": "For team members", "whose": "team", "text": it.says(seen, &kept, "crew") },
                ] }));
                let note = if limit.is_null() { String::new() } else if runs(&kept) { format!("It ends by itself once it is sure that fewer than {limit} of 100 customers get there.") } else if kept["ended"]["why"] == "limit" { format!("The team agreed on it beforehand: below {limit} of 100, everybody goes back to the old way.") } else { String::new() };
                let who = if runs(&kept) { within(&text(&it.config["by"])) } else { String::new() };
                blocks.push(presses(&page["buttons"], &who, &note));
            }
            if !list(&page["moved"]).is_empty() {
                blocks.push(pieces::title("What it is meant to move"));
                blocks.push(boxes(vec![a_box("", list(&page["moved"]), "")]));
            }
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
