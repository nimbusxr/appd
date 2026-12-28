//! Answers a condition: is whoever asks one of these people? What for is the name it is installed
//! under ("in-shipping-team"). Configuration: `people`, their account ids.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Member", "holds") => holds(r.condition().subject.is_some_and(|who| list(&config()["people"]).contains(&json!(who)))),
        _ => unknown(r),
    }
}
