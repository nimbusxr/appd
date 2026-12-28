//! Pins to a noticeboard whatever its configuration says: `{ "pin": [{ "operation": "note",
//! "id": "forecast", "data": { "page": "news" } }] }`. Published under five manifests:
//! "pinner" claims nothing, nor does its 2.0.0, which needs a board in version 2, nor "roaming-pinner", which may be embedded, and
//! "news-desk" and "gazette" each claim the page "news". Asked for a note it pinned with `"says": "..."`, it says that.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for pin in list(&config()["pin"]) {
                register("board", &text(&pin["operation"]), &text(&pin["id"]), pin["data"].clone(), pin["says"].as_str().map(|_| "Says"))?;
            }
            Ok(Value::Null)
        }
        ("Says", id) => Ok(list(&config()["pin"]).iter().find(|pin| text(&pin["id"]) == id).map(|pin| pin["says"].clone()).unwrap_or_default()),
        _ => unknown(r),
    }
}
