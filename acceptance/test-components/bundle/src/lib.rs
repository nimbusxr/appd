//! Made of other components and nothing else: installs each of its configured `pieces`
//! (`{ "name", "artifact", "config" }`) as a child of its own. A piece may be a bundle too.
//! With `"secret"` it tries to give a piece the secret of that name, whether or not it was given that itself.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for piece in list(&config()["pieces"]) {
                let config = match piece["secret"].as_str() { Some(name) => json!({ "key": { "$secret": name } }), None => piece["config"].clone() };
                install(&text(&piece["name"]), &text(&piece["artifact"]), config)?;
            }
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}
