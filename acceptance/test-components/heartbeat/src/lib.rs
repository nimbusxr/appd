//! Test only: counts how often it was run with nobody asking. `beat` is run wherever the
//! component is; `home` at the origin and nowhere else. What it says to being run is an answer
//! like any other, so that whoever got somebody to run it would see that.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let counted = |what: &str| state::get(what).map(|n| int(&n)).unwrap_or(0);
    match r.target() {
        ("entity:beats", "add") => {
            let what = text(r.arg(0));
            state::put(&what, &json!(counted(&what) + 1));
            Ok(json!({ what.clone(): counted(&what) }))
        }
        // (`elsewhere`: what of it was not done by the origin's own clock, which runs both each time.)
        ("entity:beats", _) => Ok(json!({ "beat": counted("beat"), "home": counted("home"), "elsewhere": counted("beat") - counted("home") })),
        ("Beat", _) => ok(entity("beats", "all", "add", json!(["beat"]))?),
        ("Home", _) => ok(entity("beats", "all", "add", json!(["home"]))?),
        ("Beats", _) => ok(entity("beats", "all", "get", json!([]))?),
        _ => unknown(r),
    }
}
