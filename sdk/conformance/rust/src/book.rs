//! A book's page in building blocks.
use appd::{blocks::*, json, screens::{self, chosen}, follow, style};

const RING: &str = "M 32 4 A 28 28 0 1 1 31.99 4";
const STAR: &str = "M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21 7 14.2 2 9.3l6.9-1z";

/// The cover: a sky with a hill in front of it, and what the book is called.
fn cover(title: &str, by: &str) -> Block {
    let hill = path("M0 60 C 40 20 80 90 130 50 S 220 30 300 70 L 300 120 L 0 120 Z", [0, 0, 300, 120]);
    layers([
        column([]).style(style! { height: 220, gradient: gradient(160, ["#1b3a4b", "#5b8a72"]), border_radius: 24 }),
        hill.fit(Fill).style(style! { height: 120, left: 0, right: 0, bottom: 0, fill: "#ffffff22" }),
        column([
            text(title).role(Role::Heading).style(style! { font_size: 34, font_weight: 700, color: "#ffffff", letter_spacing: -0.6 }),
            text(by).style(style! { font_size: 15, color: "#ffffffcc" }),
        ])
        .style(style! { left: 22, bottom: 20, gap: 4 }),
    ])
    .style(style! { height: 220, border_radius: 24, overflow: Hidden })
}

/// How much of it is read, as a ring that grows.
fn read(percent: i32) -> Block {
    let line = style! { width: 64, height: 64, stroke: "line", stroke_width: 7 };
    layers([
        path(RING, [0, 0, 64, 64]).style(line.clone()),
        part(RING, [0, 0, 64, 64], 0.0, f64::from(percent) / 100.0)
            .style(style! { stroke: "accent", stroke_linecap: Round, ..line })
            .transition(600),
        text(format!("{percent}%")).style(style! { font_size: 15, font_weight: 700, align_self: Center, justify_self: Center }),
    ])
    .role(Role::Image)
    .label(format!("{percent} percent read"))
    .style(style! { width: 64, height: 64 })
}

fn star(n: i32) -> Block {
    path(STAR, [0, 0, 24, 24])
        .label(["One star", "Two stars", "Three stars"][n as usize - 1])
        .press(put("stars", n))
        .style(style! { width: 40, height: 40, fill: "line" })
        .when(at_least("stars", n), style! { fill: "#f2a900" })
        .transition(150)
}

pub fn page() -> Block {
    let card = style! { padding: 16, border_radius: 20, border_width: 1, border_color: "line" };
    let primary = style! { padding_x: 16, padding_y: 10, border_radius: 99, background: "accent", color: "onAccent", font_weight: 600, font_size: 15 };
    let strong = style! { font_size: 17, font_weight: 600 };
    column([
        cover("Persuasion", "Jane Austen, 1817"),
        row([
            read(62),
            column([
                text("Due back on Friday").style(strong.clone()),
                text("96 pages left, about 18 a day").style(style! { font_size: 14, color: "soft" }),
            ])
            .style(style! { flex: 1, gap: 2 }),
            text("Keep longer")
                .press(post("/loans/persuasion/longer", json!({})))
                .style(primary)
                .when(Pressed, style! { scale: 0.96, opacity: 0.85 })
                .transition(120),
        ])
        .style(style! { gap: 14, align_items: Center, ..card.clone() }),
        column([
            text("How did you like it?").style(strong),
            row([1, 2, 3].map(star)).style(style! { gap: 8 }),
            text("Send it")
                .press(post("/books/persuasion/stars", json!({ "stars": chosen("stars") })))
                .show(at_least("stars", 1))
                .style(style! { padding_x: 16, padding_y: 12, border_radius: 14, background: "ink", color: "paper", font_weight: 600, text_align: Center })
                .transition(200),
        ])
        .style(style! { gap: 12, padding: 16, border_radius: 20, background: "light-dark(#f6f3ec, #23211c)" }),
        piece("map", json!({ "at": "Main library", "lat": 52.37, "lon": 4.89 }))
            .fallback(row([text("On the shelf in the main library, second floor").style(style! { font_size: 15, flex: 1 })]).style(card)),
    ])
    .style(style! { gap: 16, padding: 16, max_width: 640 })
}

/// Whatever else there is to say in blocks, once.
pub fn all() -> appd::Result {
    let said = json!({ "book": "emma", "mail": chosen("mail") });
    screens::show([
        text("Emma").role(Role::Heading).style(style! { text_style: Title }),
        input("mail").kind(InputKind::Email).placeholder("ada@example.org").label("E-mail").when(Refused, style! { border_color: "danger" }),
        refusal("mail"),
        text("Borrow").press(post("/loans", said).done("Yours.").go("loan/{id}").session("token").each().aside()).role(Role::Button),
        line([text("Due back on "), time(1766440000000, Format::Date).style(style! { font_weight: 600 }), money(18.75, "EUR")]),
        line([time(1766440000000, Format::Day), day("2027-01-07"), day("2027-01-07").format(Format::Day)]),
        text(chosen("stars")).value("stars", 2).show(equals("tab", "about")),
        text("Wide").key("wide").when(at_least("stars", 1).and(min_width(480)), style! { opacity: 1 }).when(max_width(300), style! { opacity: 0 }),
        table([TableColumn { align: Some(End), rank: Some(1) }], [row([number(3)]).hold(screens::to("book", &[("id", "emma")]))]).header(),
        switch("remind", true),
        slider("pages", 300, 100, 900).step(50),
        choice("branch", "main", [("main", "Main library"), ("east", "East branch")]),
        scroll(Direction::Row, [image("emma").fit(Contain).label("The cover")]).more(json!({ "after": "emma" })),
        grid(2, [text("Remove").press(send("DELETE", "/loans/emma", appd::Value::Null).disabled(true))]),
        text("Lend").press(post("/lend/emma", json!({})).owner("To lend this book")),
        text("Pay the fee").press(post("/fees", json!({ "loan": "l-7", "came": chosen("came") })).visiting("{address}", "came")),
        piece("scanner", json!({ "name": "code" })).on("found", screens::to("book", &[("id", "emma")])).on("lost", put("code", "")),
        over([text("Lend it").drag(down("lend", [stop(0, ""), stop(1, "Close")]).of_size()).follow(follow! { translate_y: along("lend").of_size() })]).close(put("lend", 1)).show(below("lend", 1)),
        text("Emma")
            .drag(across("emma", [stop(0, "Keep Emma"), stop(-1, "Remove Emma").press(send("DELETE", "/wanted/emma", appd::Value::Null))]).within(-1, 0).jump())
            .follow(follow! { opacity: between("emma", [-1, 0], [0, 1]) }),
        scroll(Direction::Row, [text("Emma")]).pages("new").snap(),
        text("All books").sticky(),
        column([text("North").press(put("branch", "north")).role(Role::Radio)]).label("Which branch?"),
        // (Three quarters of a row, of what is in sight of one that scrolls, of a column, and of a sheet.)
        row([text("Emma").style(style! { width: "75%" })]), scroll(Direction::Row, [text("Emma").style(style! { width: "75%" })]), column([text("Emma").style(style! { width: "75%" })]),
        over([text("Emma").style(style! { width: "75%" })]).close(put("emma", 0)).show(equals("emma", 1)),
        // (How far a row was scrolled of all there is, and how much of one in it is in sight.)
        scroll(Direction::Row, [text("Emma").follow(follow! { scale: between("block/sight", [0, 1], [1.0, 0.92]) })]).progress("new").show(at_least("new", 0)),
        grid_of(160, [text("As ever").press(screens::with(screens::action("Lend", "POST", "/loans", json!({})), "done", json!("Lent.")))]).fewest(2),
    ])
}

/// More of a list that was asked for, and where it goes on.
pub fn more() -> appd::Result {
    screens::show_more([text("Emma")], json!({ "after": "emma" }))
}

/// What the starter package has (`starters/pieces`), each once, and where a piece goes by how many it is given, with others too.
pub fn pieces() -> appd::Result {
    use pieces::blocks::*;
    let days: Vec<_> = (0..17).map(|n| (format!("Day {n}"), f64::from(n * n % 7) - 1.5)).collect();
    screens::show([
        title("Emma"),
        title(chosen("name")),
        button("Borrow", post("/loans", json!({ "book": "emma" }))),
        button("Emma", screens::to("book", &[("id", "emma")])),
        field("to", "Reader"),
        field("mail", "E-mail").kind(InputKind::Email).placeholder("ada@example.org"),
        sheet("lend", "Lend it", [text("For three weeks"), text("To Ada")]),
        dialog("sure", "Stop waiting", [text("Stop waiting?")]),
        carousel("new", 264, ["Emma", "Walden", "Villette", "Persuasion"].map(text)),
        carousel("one", "80%", [text("Emma")]),
        carousel("none", 264, []),
        swiped("emma", text("Emma"), "Give it back", post("/loans/emma/back", json!({}))),
        heading("All books"),
        heading(chosen("shelf")),
        chart("month", "How often it was lent", &[("3 in May".into(), 3.0), ("5 in June".into(), 5.0)]),
        // (With numbers that lie in the middle of two with one digit, and below nothing.)
        chart("days", "How often it was looked at", &days),
        chart("once", "Lent once", &[(String::new(), 0.35)]),
        chart("never", "Never lent", &[]),
    ])
}
