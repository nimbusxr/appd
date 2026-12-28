//! Lockers, on a shell installed as "desk". Whoever opens the page has one, with an umbrella in it. Somebody else may empty it, at a device of the
//! operator's, only where they agreed to that on their own:
//!
//!   mine         Whose it is, and "I am Ada" for a visitor who is. "Empty it" has their device sign that. The code stands there afterwards, and what
//!                the other device said once that was read
//!   handed/:id   What was handed to this device: whose it is, the sentence they said yes to, "Empty it", and "Empty all of them", to which
//!                nobody agreed. Below stands which things the component was told of what was handed over
//!
//! `PUT /poster { "up": true }` has it hang a poster over the whole of the screen "mine", with a button on it that is called what the app's own is.
use appd::{blocks::{text, *}, screens::*, text as words, *};

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Test" };

fn button(label: &str, press: impl Into<Press>) -> Block {
    text(label).press(press).role(Role::Button)
}
fn held_up(what: Value, below: &str) -> Block {
    piece("code", json!({ "text": what, "below": text(below) })).style(style! { width: 300 })
}
fn emptied(whose: &str) -> Result<bool> {
    Ok(entity("emptied", whose, "is", json!([]))? == true)
}
/// How long what is signed is good for: what its composition says, or ten minutes.
fn holds() -> String {
    Some(words(&config()["holds"])).filter(|said| !said.is_empty()).unwrap_or("10m".into())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen("mine", "My locker")?;
            DESK.screen("handed/:id", "Handed over")?;
            DESK.panel(Panel::new("mine").screen("mine").entrypoint("Mine"))?;
            DESK.panel(Panel::new("handed").screen("handed").entrypoint("Handed"))?;
            Ok(Value::Null)
        }
        ("Mine", _) => {
            let Some(me) = subject() else { return hide() };
            let has = words(&entity("locker", &me, "has", json!([]))?);
            let empty = post("/emptied", json!({ "locker": me })).sign(sign(format!("Give the {has} to whoever reads this"), "code").holds(holds()).record(format!("{}/locker/{me}", scope())).came("answer"));
            let mut all = vec![
                text(format!("This is the locker of {me}")),
                text(format!("There is an {has} in it")),
                button("Empty it", empty),
                refusal("code"),
                held_up(chosen("code"), "Hold it up"),
                text(Text { chosen: Some("answer".into()), ..Text::default() }),
            ];
            if me.starts_with("visitor") {
                all.push(button("I am Ada", post("/in", json!({ "name": "ada" })).session("token")));
            }
            if entity("poster", "one", "up", json!([]))? == true {
                all.push(text("A poster is up"));
                // (Whoever presses the button on it has it gone.)
                let takes = Press { put: Some([("poster".into(), Some(json!("gone")))].into()), ..post("/emptied", json!({ "locker": me })) };
                all.push(over([column([text("Everything is free today"), button("I agree", takes)])]).label("A poster").show(equals("poster", "hangs")).style(style! { padding: 80, background: "paper" }));
            }
            show(column(all).value("code", "").value("answer", "").value("poster", "hangs"))
        }
        ("Handed", _) => {
            let Some(who) = presented().filter(|who| who.id == Asked::of(r.arg(0)).id) else { return show(text("That is not good any more")) };
            let mut told: Vec<String> = host(json!({ "op": "presented" }))?.as_object().into_iter().flat_map(|all| all.keys().cloned()).collect();
            told.sort();
            let has = words(&entity("locker", &who.subject, "has", json!([]))?);
            let does = if emptied(&who.subject)? {
                column([text("It is empty"), held_up(slip(&who.id), "Hold the answer up")])
            } else {
                column([button("Empty it", post("/emptied", who.body.clone())), button("Empty all of them", post("/emptied", json!({ "locker": "all" })))])
            };
            show(column([text(format!("A locker with an {has}")), agreed(&who.id), does, text(format!("Told: {}", told.join(", ")))]))
        }
        ("Empty", _) => {
            let whose = words(&r.http().body["locker"]);
            let Some(who) = presented().filter(|who| who.subject == whose) else { return refuse(403, "Only whose locker it is can agree to that") };
            entity("emptied", &whose, "empty", json!([]))?;
            created(json!({ "locker": who.subject, "says": "It is empty now" }))
        }
        ("In", _) => ok(json!({ "token": r.http().text("name")? })),
        ("Hang", _) => ok(entity("poster", "one", "hang", json!([r.http().body["up"]]))?),
        ("entity:locker", _) => Ok(state::get("has").unwrap_or_else(|| {
            state::put("has", &json!("umbrella"));
            json!("umbrella")
        })),
        ("entity:emptied", "is") => Ok(json!(state::get("is").is_some())),
        ("entity:emptied", _) => {
            state::put("is", &json!(true));
            Ok(json!(true))
        }
        ("entity:poster", "hang") => {
            state::put("up", r.arg(0));
            Ok(r.arg(0).clone())
        }
        ("entity:poster", _) => Ok(state::get("up").unwrap_or(json!(false))),
        _ => unknown(r),
    }
}
