//! A guest book, for what somebody hears of what they pressed. It puts two screens on a shell installed as "desk":
//! "home", with four panels, and one for each line, "line/:n".
//!
//!   sign      Two fields and two buttons: "Sign" stays on the screen, "Sign and read it" goes to the line. A name of
//!             one letter is refused, at its field; so is a line that says nothing. "Find" only looks, for the line of
//!             that name, and goes there. "Will it do?" only looks too, at all of the line as it is typed, which is in no
//!             address ("QUERY"). "Read a badge" signs with the name that is read, and the line that is typed.
//!   ink       A choice in a panel of its own, which signing in the other panel sends along.
//!   letters   A, B and C each add their letter, each time they are pressed ("each"). "Slowly" adds a Z after a second
//!             and a half ("ms" in the composition says otherwise), "Slowly, aside" a Y, and nobody waits for that one
//!             ("aside"). Over them stand the letters in the order they came in.
//!   lines     Every line, with a button that strikes it out.
//!   people    Only where the composition says `"people": true`, beside "greeter", for whom a name is who somebody is: it says who
//!             is here, "Come in" signs in whoever is written there, and "What did I do here?" says what this device did for
//!             whoever is signed in.
//!
//! GET /book says what is in it. Published twice: "roaming-guestbook" runs on devices too. With no connection a letter
//! is written there, a line is kept until there is one ("queue"), and nothing can be struck out ("never").
use appd::screens::{action, chosen, show, to, with, Asked, Face, Panel};
use appd::*;

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Test" };

fn book(operation: &str, with: Value) -> Result {
    entity("guestbook", "guests", operation, json!([with]))
}

/// What the book itself does.
fn kept(r: &Request) -> Result {
    let (mut lines, letters) = (list(&state::get("lines").unwrap_or_default()), text(&state::get("letters").unwrap_or_default()));
    match r.method.as_str() {
        "read" => Ok(json!({ "lines": lines, "letters": letters })),
        "letter" => {
            let letters = letters + &text(r.arg(0));
            state::put("letters", &json!(letters));
            Ok(json!({ "letters": letters }))
        }
        "sign" => {
            let line = with(r.arg(0).clone(), "n", json!(lines.last().map_or(0, |last| int(&last["n"])) + 1));
            lines.push(line.clone());
            state::put("lines", &json!(lines));
            Ok(line)
        }
        "strike" => {
            let Some(at) = lines.iter().position(|line| text(&line["n"]) == text(r.arg(0))) else { return refuse(404, "that line is struck out already") };
            let line = lines.remove(at);
            state::put("lines", &json!(lines));
            Ok(line)
        }
        _ => unknown(r),
    }
}

/// Who signs, and what they say; or what is wrong with it.
fn line(http: &Http) -> Result<(String, String)> {
    let (name, says) = (http.text("name")?, http.text("says")?);
    if name.trim().chars().count() < 2 {
        return refuse(422, "Nobody is called that").at("name", "At least two letters").why("too-short");
    }
    Ok((name, says))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen("home", "Guest book")?;
            DESK.screen("line/:n", "A line")?;
            for (order, panel, title) in [(10, "Signing", "Sign"), (20, "Ink", ""), (30, "Letters", "Letters"), (40, "Lines", "Lines")] {
                DESK.panel(Panel::new(&panel.to_lowercase()).screen("home").entrypoint(panel).title(title).order(order))?;
            }
            if config()["people"] == true {
                DESK.panel(Panel::new("people").screen("home").entrypoint("People").order(50))?;
            }
            DESK.panel(Panel::new("line").screen("line").entrypoint("Line"))?;
            Ok(Value::Null)
        }
        ("entity:guestbook", _) => kept(r),
        ("Book", _) => ok(book("read", Value::Null)?),
        ("Check", _) => {
            let (_, says) = line(&r.http())?;
            ok(json!({ "letters": says.chars().count() }))
        }
        ("Sign", _) => {
            let http = r.http();
            let (name, says) = line(&http)?;
            created(book("sign", json!({ "name": name, "says": says, "ink": http.body["ink"] }))?)
        }
        ("Find", _) => match list(&book("read", Value::Null)?["lines"]).into_iter().find(|line| line["name"] == r.http().query["name"]) {
            Some(line) => ok(line),
            None => refuse(404, "Nobody of that name has signed").at("name", "Not in the book"),
        },
        ("Strike", _) => ok(book("strike", json!(r.http().param("n")))?),
        ("Letter", _) => {
            sleep(int(&r.http().body["after"]) as u64);
            ok(book("letter", json!(r.http().text("letter")?))?)
        }
        ("In", _) => ok(json!({ "token": r.http().text("name")? })),
        ("People", "render") => show(vec![
            pieces::text(format!("{} is here", subject().unwrap_or_else(|| "Nobody".into()))),
            pieces::field("who", "Who", "text"),
            with(action("Come in", "POST", "/in", json!({ "name": chosen("who") })), "session", json!("token")),
            with(action("What did I do here?", "GET", "/_changes", Value::Null), "done", json!("You did: {changes.0.path}")),
        ]),
        ("Signing", "render") => {
            let sign = |label: &str| with(action(label, "POST", "/lines", json!({ "name": chosen("name"), "says": chosen("says"), "ink": chosen("ink/colour") })), "done", json!("Thank you, {name}"));
            let find = action("Find", "GET", "/lines", json!({ "name": chosen("name") }));
            let check = action("Will it do?", "QUERY", "/lines", json!({ "name": chosen("name"), "says": chosen("says") }));
            let badge = pieces::scan("Read a badge", "POST", "/lines", json!({ "name": chosen("code"), "says": chosen("says"), "ink": chosen("ink/colour") }));
            show(vec![pieces::field("name", "Name", "text"), pieces::field("says", "Line", "text"), sign("Sign"), with(sign("Sign and read it"), "go", json!("line/{n}")), with(check, "done", json!("That will do: {letters} letters")), with(find, "go", json!("line/{n}")), with(badge, "done", json!("Thank you, {name}"))])
        }
        ("Ink", "render") => show(vec![pieces::choice("colour", "Ink", ["blue", "black"].map(|ink| pieces::option(ink, ink, "")).into())]),
        ("Letters", "render") => {
            let (letters, ms) = (text(&book("read", Value::Null)?["letters"]), if config()["ms"].is_null() { 1500 } else { int(&config()["ms"]) });
            let each = |letter: &str| with(action(letter, "POST", "/letters", json!({ "letter": letter })), "each", json!(true));
            let slowly = |label: &str, letter: &str| action(label, "POST", "/letters", json!({ "letter": letter, "after": ms }));
            show(vec![pieces::text(if letters.is_empty() { "None yet".into() } else { letters }), each("A"), each("B"), each("C"), slowly("Slowly", "Z"), with(slowly("Slowly, aside", "Y"), "aside", json!(true))])
        }
        ("Lines", "render") => show(vec![pieces::items(list(&book("read", Value::Null)?["lines"]).iter().map(|line| {
            let (n, name) = (text(&line["n"]), text(&line["name"]));
            let strike = with(action("Strike out", "DELETE", format!("/lines/{n}"), Value::Null), "name", json!(format!("Strike out {name}")));
            with(with(with(pieces::item(name), "note", line["says"].clone()), "to", to("line", &[("n", &n)])), "remove", strike["action"].clone())
        }).collect())]),
        ("Line", "render") => {
            let n = Asked::of(r.arg(0)).id;
            match list(&book("read", Value::Null)?["lines"]).iter().find(|line| text(&line["n"]) == n) {
                Some(line) => screens::show_titled(text(&line["name"]), vec![pieces::text(text(&line["says"])), pieces::quiet(format!("In {} ink", text(&line["ink"])))]),
                None => show(vec![pieces::text("That line is struck out")]),
            }
        }
        _ => unknown(r),
    }
}
