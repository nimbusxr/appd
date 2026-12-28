//! What was counted and is not what the books say, and what a supervisor makes of it. The stock
//! control team's component, there for supervisors only (`"when": ["supervisor"]`): who is one is
//! answered by whatever the application installs under that name.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Stock control" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.panel(Panel::new("differences").screen("stock").entrypoint("Differences").title("Counts to look at").slot("side"))?;
            Ok(Value::Null)
        }
        ("Differences", "render") => {
            let all = list(&call("counting", "all", json!([]))?);
            if all.is_empty() {
                return screens::show(vec![pieces::quiet("Every count agreed with the books")]);
            }
            let mut blocks = Vec::new();
            for it in &all {
                let (id, by) = (text(&it["id"]), int(&it["by"]));
                blocks.push(pieces::lines(vec![pieces::line(format!("{}, batch {}", text(&it["name"]), text(&it["batch"])), format!("{}: counted {}, {} {} than the books", text(&it["place"]), int(&it["counted"]), by.abs(), if by < 0 { "fewer" } else { "more" }), format!("{by:+}"))]));
                blocks.push(screens::with(screens::action("Take it over", "POST", format!("/differences/{id}/accept"), Value::Null), "name", json!(format!("Take over the count of {} at {}", text(&it["name"]), text(&it["place"])))));
                blocks.push(screens::with(screens::with(screens::action("Count again", "POST", format!("/differences/{id}/again"), Value::Null), "style", json!("quiet")), "name", json!(format!("Count {} at {} again", text(&it["name"]), text(&it["place"])))));
            }
            screens::show(blocks)
        }
        ("Accept", _) => ok(call("counting", "settle", json!([r.http().param("id"), true]))?),
        ("Again", _) => ok(call("counting", "settle", json!([r.http().param("id"), false]))?),
        _ => unknown(r),
    }
}
