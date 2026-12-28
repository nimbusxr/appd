//! What goes along with a finger, and with how far somebody scrolled, on a shell installed as "desk". Each screen has one of them and
//! nothing besides, in the SDK's own blocks:
//!
//!   sheet      "Open" brings a sheet that is dragged down by its upper end, "Pull here", as far as "Down to here"
//!   leaf/:id   "Leaf 1", and a sheet over it, from which "To the next leaf" leads to the same screen of another
//!   question   "Throw it away" asks first, and there is no way around the question
//!   rows       Two rows that are swiped to the left, as far as "Out here with the light one". The heavy one stays: it is refused
//!   corner     One more that is swiped, "The old one", with a button of its own for whoever has a mouse: `pieces::blocks::swiped`
//!   cards      Eight, one beside the other, and each says when it is cut off at the right. Below stands whether one is at the beginning or at the end
//!   long       A long page, with a word at its upper edge that is seen only once somebody scrolled. Above it, shortcuts that are
//!              seen only while the keys are at one of them
//!   days       A line of seven days that one slides along. Above it stands the one under the finger
//!   view       Two boxes in three dimensions, of which one takes one, a thing of a kind that no app knows, and a piece that this app has not got
//!   scan       What the camera sees, with a word over it. Whatever code it reads is sent, and what came of that stands on the screen
//!   card       A card with a name of its own, which opens when it is pressed, and a button on it that does something else
//!   lamp       A lamp of the app's own behind a door. It burns while the door is open
//!   shelf      One of three shelves to choose, and a button after them
//!   book       What a book is called and where it stands, each with something in it to begin with, and a slip in it to throw away
//!   owner      A note and a key that are thrown away once the device asked for its owner. What it asks for is what the app is to answer: "yes" and "no"
use appd::{blocks::{text, *}, screens::*, *};

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Test" };
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

fn button(label: &str, press: impl Into<Press>) -> Block {
    text(label).press(press).role(Role::Button)
}
fn gone(name: &str) -> Press {
    post(format!("/things/{name}/gone"), json!({})).done("Gone")
}
fn is_there(name: &str) -> Result<bool> {
    Ok(entity("thing", name, "gone", json!([]))? != true)
}

fn sheet() -> Block {
    let sheet = column([text("Pull here"), text("Down to here")])
        .style(style! { height: 400, justify_content: SpaceBetween, align_self: End, background: "line" })
        .drag(down("sheet", [stop(0, ""), stop(1, "Close")]).of_size())
        .follow(follow! { translate_y: along("sheet").of_size() });
    column([button("Open", put("sheet", 0)), over([sheet]).label("A sheet").close(put("sheet", 1)).value("sheet", 1).show(below("sheet", 1))])
}

fn leaf(id: &str) -> Block {
    let next = id.parse().unwrap_or(0) + 1;
    let sheet = column([text("It lies over the leaf"), text("To the next leaf").press(to("leaf", &[("id", &next.to_string())]))]).style(style! { height: 400, align_self: End, background: "line" });
    column([text(format!("Leaf {id}")), button("Open", put("sheet", true)), over([sheet]).label("A sheet").close(put("sheet", false)).show(equals("sheet", true))])
}

fn question() -> Block {
    let ask = column([text("Is it to go?"), button("Yes", gone("paper")), button("No", put("ask", false))]).style(style! { align_self: Center, justify_self: Center, background: "line" });
    column([button("Throw it away", put("ask", true)), over([ask]).label("Is it to go?").show(equals("ask", true))])
}

fn swiped(name: &str) -> Block {
    let row = column([text(format!("The {name} one"))])
        .style(style! { height: 60, background: "line" })
        .drag(across(name, [stop(0, ""), stop(-1, format!("Take the {name} one away")).press(gone(name))]).of_size())
        .follow(follow! { translate_x: along(name).of_size() });
    crossed([text(format!("Out here with the {name} one")), column([row]).style(style! { width: 200 })])
}
fn crossed(children: [Block; 2]) -> Block {
    row(children).style(style! { justify_content: SpaceBetween })
}

fn cards() -> Block {
    let card = |n: i32| {
        let cut = text(format!("Card {n} is cut off")).follow(follow! { opacity: between("block/sight", [0.0, 0.01], [0, 1]) });
        column([text(format!("Card {n}")), cut]).style(style! { width: 210, height: 200, background: "line" })
    };
    let first = text("At the beginning").show(at_least("cards", 0).and(below("cards", 0.01)));
    column([scroll(Direction::Row, (1..=8).map(card).collect::<Vec<_>>()).progress("cards").snap().style(style! { gap: 12 }), first, text("At the end").show(at_least("cards", 1))])
}

fn long() -> Block {
    let ways = row([button("The first lines", put("lines", 10)), button("All lines", put("lines", 60))]).label("Shortcuts").style(style! { gap: 8, max_height: 0, overflow: Hidden });
    let mut all = vec![ways.when(Focused, style! { max_height: 80 }), text("Still here").sticky().follow(follow! { opacity: between("screen/top", [100, 200], [0, 1]) })];
    all.extend((1..=60).map(|n| text(format!("Line {n}")).style(style! { height: 40 }).show(at_least("lines", n))));
    column(all).value("lines", 60)
}

fn days() -> Block {
    let at = |day: usize| day as f64 / 6.0;
    let half = at(1) / 2.0;
    let which = (0..7).map(|day| text(format!("{} on {}", day + 1, DAYS[day])).show(at_least("day", at(day) - half).and(below("day", at(day) + half))));
    let stops: Vec<Stop> = (0..7).map(|day| stop(at(day), DAYS[day])).collect();
    let line = row([]).style(style! { width: 2, background: "ink" });
    column([
        layers(which.collect::<Vec<_>>()),
        layers([row([line]).follow(follow! { translate_x: along("day").of_size() })])
            .label("The days")
            .value("day", 1)
            .style(style! { height: 100, overflow: Hidden })
            .drag(across("day", stops).of_size().jump()),
    ])
}

fn view() -> Block {
    let things = json!([
        { "box": { "size": [6, 0.2, 4] }, "at": [0, -0.1, 0] },
        { "box": { "size": [1, 1, 1] }, "at": [-1.5, 0.5, 0], "key": "left", "label": "The left box", "color": "accent" },
        { "box": { "size": [1, 1, 1] }, "at": [1.5, 0.5, 0], "key": "right", "label": "The right box", "color": "accent" },
        { "smoke": { "from": 1 }, "key": "smoke", "label": "The smoke" },
        { "block": { "text": { "value": "Over the left one" } }, "at": [-1.5, 1, 0] },
    ]);
    let which = |box_: &str| text(format!("It is the {box_} one")).show(equals("box", box_));
    column([
        piece("scene", json!({ "name": "box", "chosen": "danger", "things": things })).label("Two boxes").on("pressed", post("/boxes/taken", json!({ "box": chosen("box") })).done("You took {which}")).style(style! { height: 300 }),
        which("left"),
        which("right"),
        button("Choose", put("box", "right")).label("Choose the right box"),
        piece("nobody", json!({})).fallback(text("Without that piece")),
    ])
}

fn scan() -> Block {
    let camera = piece("scanner", json!({ "name": "code", "formats": ["ean_13"], "over": text("Hold it here").style(style! { color: "paper" }) }))
        .on("found", post("/codes/read", json!({ "code": chosen("code") })).done("The camera read {code}"));
    column([camera.fallback(text("There is no camera here"))])
}

fn card() -> Block {
    let said = |name: &str| text(format!("It is {name}")).show(equals(name, true));
    let card = column([text("Emma"), row([text("Jane Austen"), button("Save", put("saved", true))]).style(style! { justify_content: SpaceBetween })])
        .style(style! { padding: 20, gap: 12, background: "line" })
        .press(put("open", true))
        .label("Emma, on a shelf");
    column([card, said("open"), said("saved")])
}

fn lamp() -> Block {
    let door = |label: &str, open: bool| button(label, put("open", open));
    column([door("Open the door", true), door("Close the door", false), column([piece("lamp", json!({}))]).show(equals("open", true))])
}

fn shelf() -> Block {
    let names = ["top", "middle", "lowest"];
    let one = |name: &str| text(format!("The {name} shelf")).press(put("shelf", name)).role(Role::Radio);
    let which = |name: &str| text(format!("It goes on the {name} one")).show(equals("shelf", name));
    let mut all = vec![column(names.map(one)).label("Which shelf is it for?").value("shelf", "middle"), button("Put it there", put("there", true))];
    all.extend(names.map(which));
    column(all)
}

/// The one says beside itself what it begins with, the other around it.
fn book(slip: bool) -> Block {
    let title = input("title").label("Title").value("title", "Emma");
    let place = column([input("place").label("Place")]).value("place", "The middle shelf");
    column([title, place, if slip { button("Throw the slip away", gone("slip")) } else { text("The slip is gone") }])
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for (screen, entrypoint) in [("sheet", "Sheet"), ("question", "Question"), ("rows", "Rows"), ("corner", "Corner"), ("cards", "Cards"), ("long", "Long"), ("days", "Days"), ("view", "View"), ("scan", "Scan"), ("card", "Card"), ("lamp", "Lamp"), ("shelf", "Shelf"), ("book", "Book"), ("owner", "Owner")] {
                DESK.screen(screen, entrypoint)?;
                DESK.panel(Panel::new(screen).screen(screen).entrypoint(entrypoint))?;
            }
            DESK.screen("leaf/:id", "Leaf")?;
            DESK.panel(Panel::new("leaf").screen("leaf").entrypoint("Leaf"))?;
            Ok(Value::Null)
        }
        ("Sheet", _) => show(sheet()),
        ("Leaf", _) => show(leaf(&Asked::of(r.arg(0)).id)),
        ("Question", _) => show(if is_there("paper")? { question() } else { text("The paper is gone") }),
        ("Rows", _) => {
            let mut rows = Vec::new();
            for name in ["light", "heavy"] {
                rows.push(if is_there(name)? { swiped(name) } else { text(format!("The {name} one is gone")) });
            }
            show(rows)
        }
        ("Corner", _) => show(if is_there("old")? {
            pieces::blocks::swiped("old", text("The old one").style(style! { height: 60 }), "Take the old one away", gone("old"))
        } else {
            text("The old one is gone")
        }),
        ("Cards", _) => show(cards()),
        ("Long", _) => show(long()),
        ("Days", _) => show(days()),
        ("View", _) => show(view()),
        ("Scan", _) => show(scan()),
        ("Card", _) => show(card()),
        ("Lamp", _) => show(lamp()),
        ("Shelf", _) => show(shelf()),
        ("Book", _) => show(book(is_there("slip")?)),
        ("Owner", _) => {
            let mut things = Vec::new();
            for (name, says) in [("note", "yes"), ("key", "no")] {
                things.push(if is_there(name)? { button(&format!("Throw the {name} away"), gone(name).owner(says)) } else { text(format!("The {name} is gone")) });
            }
            show(things)
        }
        // POST /things/:name/gone
        ("Gone", _) => match r.http().param("name").as_str() {
            "heavy" => refuse(409, "It is too heavy"),
            name => ok(entity("thing", name, "go", json!([]))?),
        },
        // POST /boxes/taken
        ("Taken", _) => ok(json!({ "which": format!("the {} box", r.http().body["box"].as_str().unwrap_or("missing")) })),
        // POST /codes/read
        ("Read", _) => ok(json!({ "code": r.http().body["code"] })),
        ("entity:thing", "gone") => Ok(state::get("gone").unwrap_or(json!(false))),
        ("entity:thing", "go") => {
            state::put("gone", &json!(true));
            Ok(json!({ "gone": true }))
        }
        _ => unknown(r),
    }
}
