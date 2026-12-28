//! The floor team's face on a handheld: the one thing you are doing now, or a button that gives
//! you the next. What a piece of work looks like comes from the team whose kind it is.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "handheld.ui", team: "Floor" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("home", "Work")?;
            FACE.nav(Way::new("work").label("Work").to("home").icon("list").entrypoint("Waiting"))?;
            FACE.panel(Panel::new("work").screen("home").entrypoint("Now"))?;
            Ok(Value::Null)
        }
        ("Waiting", "badge") => Ok(json!({ "badge": call("work", "mine", json!([]))?["waiting"] })),
        ("Now", "render") => {
            let mine = call("work", "mine", json!([]))?;
            if mine["task"].is_null() {
                return screens::show(match int(&mine["waiting"]) {
                    0 => vec![pieces::empty("box", "Nothing to do right now", "New work shows up here by itself.")],
                    n => vec![pieces::title("Ready when you are"), pieces::quiet(format!("{n} waiting")), screens::action("Give me the next", "POST", "/work/next", json!({ "first": mine["next"] }))],
                });
            }
            let mut blocks = list(&mine["shown"]);
            blocks.push(screens::with(screens::action("Give it back", "POST", format!("/work/{}/back", text(&mine["task"]["id"])), Value::Null), "style", json!("quiet")));
            screens::show_titled(text(&mine["title"]), blocks)
        }
        _ => unknown(r),
    }
}
