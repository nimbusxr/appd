//! Answers a condition, for the tests of what depends on one. Configured with a list (`allow`), it
//! goes by who is asking; with `devices`, by the name of the device they ask from. Without, it goes by a switch anyone turns (`PUT /{name}`), which has to
//! do with neither people nor devices. Told to (`fails`), it answers with an error.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:switch", "turn") => {
            state::put("on", r.arg(0));
            Ok(r.arg(0).clone())
        }
        ("entity:switch", "get") => Ok(state::get("on").unwrap_or(json!(false))),
        ("Door", "holds") => {
            let (asked, config) = (r.condition(), config());
            if config["fails"] == true {
                return refuse(500, "this doorkeeper is asleep");
            }
            if let Some(devices) = config["devices"].as_array() {
                return holds(asked.device.and_then(|device| device.name).is_some_and(|name| devices.contains(&json!(name))));
            }
            match config["allow"].as_array() {
                Some(allow) => holds(asked.subject.is_some_and(|who| allow.contains(&json!(who)))),
                None => holds(entity("switch", &asked.name, "get", json!([]))? == true),
            }
        }
        ("Turn", _) => ok(json!({ "on": entity("switch", &installed_as(), "turn", json!([r.http().body["on"]]))? })),
        ("Look", _) => ok(json!({ "on": entity("switch", &installed_as(), "get", json!([]))? })),
        // Somebody goes through, while it is on. No device lets them through by itself.
        ("Pass", _) => match entity("switch", &installed_as(), "get", json!([]))? == true {
            true => ok(json!({ "passed": true })),
            false => refuse(409, "this door is shut"),
        },
        _ => unknown(r),
    }
}
