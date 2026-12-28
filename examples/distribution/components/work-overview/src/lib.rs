//! The floor team's part of the office's screen: how much of each kind of work is waiting, and
//! how much is being done. It owns the screen, and the other teams put their parts on it.
use appd::*;
use appd::screens::{Panel, Way};
use std::collections::BTreeMap;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Floor" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("home", "Today")?;
            FACE.nav(Way::new("today").label("Today").to("home").icon("home"))?;
            FACE.panel(Panel::new("work").screen("home").entrypoint("Work").title("Work on the floor").slot("side").order(20))?;
            Ok(Value::Null)
        }
        ("Work", "render") => {
            let mut kinds: BTreeMap<String, (i64, i64)> = BTreeMap::new();
            // (What a kind is called, where whoever looks can do it themselves; its own name where not.)
            let titles = list(&call("work", "kinds", json!([]))?);
            let title = |kind: &str| titles.iter().find(|k| k["kind"] == kind).map(|k| text(&k["title"])).unwrap_or_else(|| { let words = kind.replace('-', " "); words[..1].to_uppercase() + &words[1..] });
            for row in list(&call("work", "open", json!([]))?) {
                let of = kinds.entry(text(&row["kind"])).or_default();
                if row["by"].is_null() { of.0 += 1 } else { of.1 += 1 }
            }
            if kinds.is_empty() {
                return screens::show(vec![pieces::quiet("Nothing is waiting")]);
            }
            screens::show(vec![pieces::table(&["Kind", "Waiting", "Being done"], kinds.into_iter().map(|(kind, (waiting, doing))| vec![json!(title(&kind)), json!(waiting.to_string()), json!(doing.to_string())]).collect())])
        }
        _ => unknown(r),
    }
}
