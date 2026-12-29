//! A bridge with a toll, on a shell installed as "desk". The toll is paid at an office outside, which the composition names (`office`): this is
//! about a press that takes somebody there, and what they come back with.
//!
//!   bridge        Who is there, and what they paid so far. "Pay the toll" asks for the address of the office first, since each toll has one of its
//!                 own; who paid is let across without going there again. "Show a pass" knows the address: they leave at once, and
//!                 whose pass it is they are from then on. "Pay somewhere odd" leads to no page at all
//!   across/:name  The other side, where a pass leads
//!
//! `GET /crossings/:who` says how often somebody asked for an address, and with what they came back.
use appd::{blocks::{text, *}, screens::*, text as words, *};

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Test" };

fn button(label: &str, press: Press) -> Block {
    text(label).press(press).role(Role::Button)
}
fn office() -> String {
    words(&config()["office"])
}
fn crossing(who: &str, does: &str, with: Value) -> Result {
    entity("crossing", who, does, json!([with]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen("bridge", "The bridge")?;
            DESK.screen("across/:name", "Across")?;
            DESK.panel(Panel::new("bridge").screen("bridge").entrypoint("Bridge"))?;
            DESK.panel(Panel::new("across").screen("across").entrypoint("Across"))?;
            Ok(Value::Null)
        }
        ("Bridge", _) => {
            let Some(me) = subject() else { return hide() };
            let paid = crossing(&me, "is", Value::Null)?["paid"] == true;
            let came = |more: Value| with(more, "came", chosen("came"));
            show(column([
                text(format!("Here is {me}")),
                text(if paid { "The toll is paid" } else { "The toll is not paid" }),
                button("Pay the toll", post("/tolls", came(json!({ "of": "the bridge" }))).done("You may cross").visiting("{address}", "came")),
                button("Show a pass", post("/passes", came(json!({}))).session("name").go("across/{name}").visiting(format!("{}/pass?of=bridge&back={{back}}", office()), "came")),
                button("Pay somewhere odd", post("/tolls", came(json!({}))).visiting("javascript:document.title='odd'", "came")),
            ]))
        }
        ("Across", _) => show(text(format!("Welcome across, {}", subject().unwrap_or_default()))),
        ("Pay", _) => {
            let (me, came) = (subject().unwrap_or_default(), r.http().body["came"].clone());
            // Nobody is back yet: where they come back to goes to the office, as it does where somebody else's page takes the money.
            if came["said"].is_null() {
                let asked = crossing(&me, "asks", Value::Null)?;
                return if asked["paid"] == true { ok(json!({ "paid": true })) } else { ok(json!({ "address": format!("{}/toll?of={}&back={}", office(), words(&asked["asked"]), written(&words(&came["at"]))) })) };
            }
            if came["said"]["paid"] != "yes" {
                return refuse(422, "The toll was not paid");
            }
            created(crossing(&me, "pays", came["said"].clone())?)
        }
        ("Pass", _) => match words(&r.http().body["came"]["said"]["name"]) {
            name if name.is_empty() => refuse(422, "That is no pass"),
            name => ok(json!({ "name": name })),
        },
        ("Crossing", _) => ok(crossing(&r.http().param("who"), "is", Value::Null)?),
        ("entity:crossing", does) => {
            let mut is = state::get("is").unwrap_or(json!({ "asked": 0, "paid": false }));
            match does {
                "asks" => is["asked"] = json!(int(&is["asked"]) + 1),
                "pays" => { is["paid"] = json!(true); is["said"] = r.arg(0).clone(); }
                _ => return Ok(is),
            }
            state::put("is", &is);
            Ok(is)
        }
        _ => unknown(r),
    }
}

/// A text in an address.
fn written(said: &str) -> String {
    said.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
