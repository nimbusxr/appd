//! What needs somebody, first on the office's screen: the assurance team's part of it, and a
//! screen for each one, where somebody makes it theirs and closes it.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Assurance" };

/// What somebody is called.
fn name(who: &Value) -> Result<String> {
    let name = text(&call("identity", "profile", json!([who]))?["name"]);
    Ok(if name.is_empty() { "somebody".into() } else { name })
}

/// How it stands, in a few words.
fn stands(it: &Value) -> Result<String> {
    let due = pieces::ago(int(&it["due"]));
    Ok(match () {
        _ if it["wrong"] == json!(true) => format!("Found {due}"),
        _ if it["over"] == json!(true) => format!("Was due {due}, and has happened since"),
        _ if it["by"].is_null() => format!("Was due {due}"),
        // They have it, and whether they are at it nobody here can say.
        _ if int(&it["heard"]) < int(&it["due"]) => format!("Was due {due}. Last heard from {} {}", name(&it["by"])?, pieces::ago(int(&it["heard"]))),
        _ => format!("Was due {due}. {} is on it", name(&it["by"])?),
    })
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            FACE.screen("issue/:id", "")?;
            FACE.panel(Panel::new("issues").screen("home").entrypoint("Issues").title("Needs somebody"))?;
            FACE.panel(Panel::new("issue").screen("issue").entrypoint("Issue"))?;
            Ok(Value::Null)
        }
        ("Issues", "render") => {
            let open = list(&call("assurance", "open", json!([]))?);
            if open.is_empty() {
                return screens::show(vec![pieces::notice("good", "Everything promised has happened, or is not due yet")]);
            }
            screens::show(vec![pieces::items(open.iter().map(|it| {
                let mut row = pieces::item(text(&it["what"]));
                row["note"] = json!(stands(it)?);
                (row["tag"], row["tagTone"]) = if it["owner"].is_null() { (json!("Nobody has it"), json!("warn")) } else { (json!(name(&it["owner"])?), json!("info")) };
                row["to"] = screens::to("issue", &[("id", &text(&it["id"]))]);
                Ok(row)
            }).collect::<Result<Vec<Value>>>()?)])
        }
        ("Issue", "render") => {
            let Some(it) = list(&call("assurance", "open", json!([]))?).into_iter().find(|it| it["id"] == json!(asked.id)) else {
                return screens::show_titled("Closed", vec![pieces::empty("box", "This is closed", ""), pieces::link("Back to today", screens::to("home", &[]))]);
            };
            let mut blocks = vec![pieces::eyebrow(text(&it["team"])), pieces::title(text(&it["what"])), pieces::quiet(stands(&it)?)];
            if it["owner"].is_null() {
                blocks.push(screens::action_then("I will see to it", "POST", format!("/issues/{}/take", asked.id), Value::Null, "It is yours."));
            } else {
                blocks.push(pieces::notice("info", format!("{} sees to it", name(&it["owner"])?)));
            }
            blocks.push(pieces::field("did", "What was done about it", "text"));
            blocks.push(screens::with(screens::with(screens::action_then("Close it", "POST", format!("/issues/{}/close", asked.id), json!({ "did": screens::chosen("did") }), "Closed."), "style", json!("plain")), "go", json!("home")));
            screens::show_titled("Needs somebody", blocks)
        }
        _ => unknown(r),
    }
}
