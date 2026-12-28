//! A screen on a shell installed as "desk" that changes. On it is a card that can be pressed as a whole, has a button of its own, and
//! shows the sum somebody chose: "Another one" chooses one. Once "Wipe it" was pressed, a part that no app has is in the place of a text.
//! What the screen is about is said for its page, too.
use appd::{blocks::{text, *}, screens::*, *};

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Test" };

fn board(wiped: bool) -> Block {
    let card = column([text(chosen("sum")), text("Keep it").press(put("kept", true)).role(Role::Button)]).press(put("seen", true)).role(Role::Button).key("card");
    let below = if wiped { piece("a-part-no-app-has", json!({})) } else { text("Written with chalk") };
    let another = text("Another one").press(put("sum", "Three and three is six")).role(Role::Button);
    let wipe = text("Wipe it").press(post("/wiped", json!({})).done("Wiped")).role(Role::Button);
    column([card, below.key("below"), another, wipe]).value("sum", "Two and two is four")
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen("board", "Board")?;
            DESK.panel(Panel::new("board").screen("board").entrypoint("Board"))?;
            Ok(Value::Null)
        }
        ("Board", _) => show_headed("Sums", Head::new().description("A sum in chalk"), board(entity("board", "one", "wiped", json!([]))? == true)),
        // POST /wiped
        ("Wipe", _) => ok(entity("board", "one", "wipe", json!([]))?),
        ("entity:board", "wiped") => Ok(state::get("wiped").unwrap_or(json!(false))),
        ("entity:board", "wipe") => {
            state::put("wiped", &json!(true));
            Ok(json!({ "wiped": true }))
        }
        _ => unknown(r),
    }
}
