//! What some people decide: the buttons on the pages of the outcomes and trials that are theirs. A
//! team installs it for its own, and the composition says for whom it holds (`when`). It is not
//! there for anybody else: they have no buttons, and nothing on the list of what needs them.
//!
//! What there is to decide, the outcome or the trial says. This hands on what was pressed.
//!
//! It is not embedded, so with no connection there are no buttons: what was right to do then may be
//! wrong by the time it arrives.
//!
//! Configuration: `about`, what they decide: "trial/no-rush", "technical/checkout-in-time".
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let me = installed_as();
    match r.target() {
        ("activate", _) => {
            for about in list(&config()["about"]) {
                register("outcomes", "decision", &text(&about), Value::Null, Some("Decision"))?;
            }
            Ok(Value::Null)
        }
        // A button for each thing that can be decided right now.
        ("Decision", "buttons") => Ok(list(r.arg(1)).iter().map(|c| {
            json!({ "label": c["label"], "style": c["style"], "method": "POST", "path": format!("/{me}/press"), "body": { "about": r.arg(0), "what": c["what"] }, "done": "Done" })
        }).collect()),
        ("Press", _) => {
            let asked = r.http().body;
            if !list(&config()["about"]).contains(&asked["about"]) {
                return refuse(403, "that is not yours to decide");
            }
            ok(call("outcomes", "decide", json!([asked["about"], asked["what"]]))?)
        }
        _ => unknown(r),
    }
}
