//! Made of other components and nothing else: installs each of its configured `pieces`
//! (`{ "name", "artifact", "config" }`) as a child of its own. A piece may be a bundle too.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for piece in list(&config()["pieces"]) {
                install(&text(&piece["name"]), &text(&piece["artifact"]), piece["config"].clone())?;
            }
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}
