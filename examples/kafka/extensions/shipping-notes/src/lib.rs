//! The shipping team's: a word on the page of a topic of theirs, for whoever looks at it. What it says is in the composition.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "console.ui", team: "Shipping" };

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => FACE.panel(Panel::new("notes").screen("cluster/topic").entrypoint("Notes").title("Word on a topic").slot("hero").order(20)).map(|_| Value::Null),
        ("Notes", "render") => {
            let note = &config()["notes"][screens::Asked::of(request.arg(0)).param("topic")];
            screens::show(if note.is_null() { vec![] } else { vec![json!({ "note": note })] })
        }
        _ => unknown(request),
    }
}
