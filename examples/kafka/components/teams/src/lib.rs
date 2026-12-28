//! On every screen, a switch that shows what other teams put there. What an answer says of whose each part is comes from the shell; this has the words, and
//! from the composition where one asks each team. Without it nobody sees whose anything is.
use appd::*;
use appd::screens::Panel;
use kafka_pieces::FACE;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => FACE.panel(Panel::new("teams").screen("*").entrypoint("Switch").slot("announce")).map(|_| Value::Null),
        ("Switch", "render") => screens::show(vec![json!({ "teams": {
            "own": FACE.team, "label": "By teams", "title": "Show what teams added", "key": "t", "ask": config()["ask"],
            "says": { "some": "Added to this screen by teams", "none": "No team added anything to this screen", "done": "Done", "team": "Made by", "component": "Component", "release": "Release", "ask": "Ask them" },
        } })]),
        _ => unknown(request),
    }
}
