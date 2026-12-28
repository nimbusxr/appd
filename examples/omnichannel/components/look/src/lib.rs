//! Where the other teams' components ask how their panels look. The design team's component.
//!
//! It draws nothing: it hands the panel to the drawing (`../drawing`) that is there for this person. All that asks it depends on it, so it is
//! small and hardly ever changes. What changes is the drawing, on which nobody depends.
use appd::{entries, hand_on, refuse, unknown, Request, Result};

appd::component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Look", "draw") => match entries("look.ui", "drawing")?.first() {
            Some(drawing) => hand_on(r, "look.ui", drawing, "draw"),
            None => refuse(404, "there is no drawing"),
        },
        _ => unknown(r),
    }
}
