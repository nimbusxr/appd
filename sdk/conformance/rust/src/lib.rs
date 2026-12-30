//! Uses everything the Rust SDK has, once. `check.mjs` compares what it asks and answers with
//! what the same component in the other languages does.
use appd::*;

mod book;
mod starter;

component!(handle);

fn why(e: Error) -> Value {
    json!({ "message": e.message, "status": e.status, "offline": e.offline(), "unknown": e.unknown(), "fields": e.fields.into_iter().collect::<std::collections::BTreeMap<_, _>>(), "why": e.why })
}
fn or_why(answer: Result) -> Value {
    answer.unwrap_or_else(why)
}

fn of(path: &str, names: &[(&str, &str)]) -> Value {
    or_why(address(path, names).map(Value::from))
}

fn hosts() -> Result {
    let entry = &entries("board", "note")?[0];
    let tool = &tools::offered("shop.ui")?;
    let let_in = assistants::list()?;
    let who = presented().unwrap();
    register("board", "note", "n1", json!({ "says": "<b>&" }), Some("Note"))?;
    register("board", "note", "n2", json!({}), None)?;
    install("child", "child@1.0.0", json!({ "a": 1 }))?;
    hold("h1")?;
    release("h1")?;
    count("sold", 3)?;
    event("loan.returned", "l1", json!({ "book": "b1" }))?;
    again(60)?;
    undo("Undo", "back", json!(["x", 1]))?;
    sleep(5);
    log("a line");
    Ok(json!({
        "call": call("stock", "level", json!(["é", 2, null, true, { "a": [1] }]))?, "bare": call("stock", "all", json!([]))?,
        "entity": entity("bag", "b1", "add", json!(["tee"]))?,
        "entry": [entry.reference, entry.owner, entry.operation, entry.id, entry.data, entry.callable, entry.release.name, entry.release.version], "invoked": invoke_entry("board", entry, "draw", json!([1]))?, "some": entries_where("board", "note", "says", "hi")?.len(), "none": entries_where("board", "note", "says", json!({ "a": [1] }))?.len(),
        "config": config(), "scope": scope(), "name": installed_as(), "subject": subject(),
        "presented": [who.id, who.subject, who.known_in, who.scope, who.method, who.path, who.body, who.records],
        "now": now(), "minute": minute(), "uuid": uuid(), "sequence": sequence("orders")?,
        "outside": outside("bank", "/charge", json!({ "cents": 5 }))?, "look": outside_look("bank", "/rate", Value::Null)?, "put": outside_http("PUT", "bank", "/limits/ada", json!({ "cents": 7 }))?, "get": outside_http("GET", "bank", "/limits/ada", Value::Null)?, "check": outside_http_look("PUT", "bank", "/limits/check", json!({ "cents": 7 }))?,
        "unanswered": [or_why(outside("printer", "/slips", json!({ "n": 1 }))), or_why(outside("mail", "/letters", json!({ "n": 1 }))), or_why(outside_look("slow", "/rate", Value::Null)), or_why(found(outside("printer", "/slips", json!({ "n": 2 }))).map(|_| json!("found")))],
        "tools": tool.iter().map(|t| json!([t.name, t.description, t.input, t.acts, t.team])).collect::<Vec<_>>(),
        "used": tools::look("shop.ui", "find", &json!({ "q": "tee" }))?, "refused": or_why(tools::look("shop.ui", "refuse", &json!({}))), "wordless": or_why(tools::look("shop.ui", "wordless", &json!({}))),
        "assistants": let_in.iter().map(|a| json!([a.id, a.name, a.address, a.shell, a.acts, a.since, a.used, a.ends])).collect::<Vec<_>>(), "cut": [assistants::cut_off("q1")?, assistants::cut_off("q9")?],
        "missing": or_why(call("stock", "missing", json!([]))), "away": or_why(call("stock", "away", json!([]))), "broken": or_why(call("stock", "broken", json!([]))),
        "found": [found(call("stock", "level", json!([1])))?, found(call("stock", "missing", json!([])))?, found(call("stock", "away", json!([])))?, found(call("stock", "hidden", json!([])))?, or_why(found(call("stock", "broken", json!([]))).map(|_| json!("found")))],
    }))
}

/// What is said to a system that does not speak HTTP. (The bytes that come have no text in them.)
fn lines() -> Result {
    let (line, quiet) = (connect("log", "")?, connect("quiet", "quiet-2.example:5432")?);
    let both = [&line, &quiet].map(|l| json!([l.at, l.user, l.mechanism]));
    let every: Vec<u8> = (0..=255).collect();
    for many in [0, 1, 2, 3, 256] { line.send(&every[..many])?; }
    let told = std::cell::RefCell::new(vec![]);
    let hands = |answer: &'static str| { let told = &told; move |said: &str| { told.borrow_mut().push(format!("{answer} {said}")); Ok(if said.starts_with("n,,") { "r=abcd,s=c2FsdA==,i=4096" } else { answer }.to_string()) } };
    let done = |answer: Result<()>| or_why(answer.map(|_| json!("done")));
    let read = |line: &Line, many| or_why(line.read(many).map(Value::from));
    ok(json!({
        "lines": both,
        "read": [read(&line, 0), read(&line, 5), read(&line, 256), read(&line, 1001), read(&quiet, 5)],
        "proved": [done(line.prove("SCRAM-SHA-256", hands("v=ok"))), done(line.prove("SCRAM-SHA-512", hands("v=no"))), done(line.prove("SCRAM-SHA-256", |_| refuse(502, "it hung up"))), done(quiet.prove("SCRAM-SHA-256", hands("v=ok")))],
        "password": [done(line.password()), done(quiet.password())], "told": told.take(),
        "sent": done(quiet.send(b"x")), "away": or_why(connect("away", "").map(|_| Value::Null)), "nowhere": or_why(connect("nowhere", "").map(|_| Value::Null)),
    }))
}

fn screens() -> Result {
    use screens::*;
    const FACE: Face = Face { shell: "shop.ui", team: "Tests" };
    FACE.screen("order/:id/return/:line", "Return")?;
    FACE.screen_with("cover", "Cover", Room { gap: 24, padding: 16 })?;
    FACE.panel(Panel::new("p").screen("home").entrypoint("Panel"))?;
    FACE.panel(Panel::new("q").screen("home").entrypoint("Panel").title("A panel").slot("side").order(20).edge())?;
    FACE.nav(Way::new("n").label("Home").to("home"))?;
    FACE.nav(Way::new("m").label("Bag").to("bag").icon("bag").order(2).entrypoint("Badge"))?;
    FACE.tool("find", "Finds", "GET", "/find/{q}", json!({ "type": "object" }), false)?;
    let head = Head::new().title("All there is").description("Two lines").image("/covers/all.jpg").name("robots", "noindex").property("og:type", "book");
    show_headed("All", head, vec![
        json!({ "text": "a" }), with(with(json!({ "card": { "title": "b" } }), "note", json!("c")), "nothing", Value::Null), with(json!({ "title": "d" }), "note", json!("e")),
        action("Go", "POST", "/go", json!({ "size": chosen("size") })), with(action("Bare", "DELETE", "/go", Value::Null), "done", json!("Gone")),
        offer("Add", "shop", "add", json!({ "sku": "tee" }), "/told"),
        json!({ "link": { "to": to("product", &[("sku", "tee")]) } }), renew("/fresh", 1), follow("/here", "says so"),
    ])
}

fn asked(r: &Request) -> Result {
    let (h, a) = (r.http(), screens::Asked::of(r.arg(1)));
    let c = Request::condition(r);
    created(json!({
        "target": r.target().0, "method": r.method, "http": [h.method, h.path, h.param("id"), h.param("none"), h.under, h.query, h.body, h.content_type, h.accept, h.follows, h.wants_page()],
        "asked": [a.screen, a.id, a.param("sku"), a.scope, a.place.map(|(lat, lng)| json!([lat, lng]))],
        "condition": [c.name, c.scope, c.session, c.subject, c.device.map(|d| json!([d.key, d.name, d.registered]))],
    }))
}

fn needs(r: &Request) -> Result {
    let http = r.http();
    let all = ["word", "many", "half", "empty", "none", "deep", "other"];
    ok(json!([
        all.map(|name| or_why(http.text(name).map(Value::from))),
        all.map(|name| or_why(http.int(name).map(Value::from))),
    ]))
}

fn kept(r: &Request) -> Result {
    let before = state::get("n").is_some();
    state::put("n", &json!({ "a": [1, "<&>"] }));
    state::delete("m");
    Ok(json!([r.target().0, r.id, before, state::get("n"), state::get("m"), state::list("n").into_iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => Ok(Value::Null),
        ("Hosts", _) => hosts(),
        ("Screens", _) => screens(),
        ("Asked", _) => asked(r),
        ("Needs", _) => needs(r),
        ("Lines", _) => lines(),
        ("Holds", _) => holds(r.condition().subject.is_some()),
        ("Book", _) => Ok(json!(book::page())),
        ("Blocks", _) => book::all(),
        ("MoreBlocks", _) => book::more(),
        ("Pieces", _) => starter::pieces(),
        ("Cards", _) => {
            let books = ["Emma", "Walden", "Villette"].map(Value::from);
            let cards = ["cards", "broken"].iter().flat_map(|how| blocks::drawn_by("card.ui", how, &books, |book| blocks::text(text(book))));
            screens::show(cards.map(|card| card.key("k")).collect::<Vec<_>>())
        }
        ("HeadedBlocks", _) => screens::show_headed("Emma", screens::Head::new().description("By Jane Austen"), blocks::text("Emma")),
        ("NoComparison", _) => screens::show(blocks::text("Emma").show(blocks::equals("shelf", Value::Null))),
        ("DrawEach", _) => blocks::draw_each(r.arg(0), |book| if text(book).is_empty() { refuse(422, "it has a title") } else { Ok(blocks::text(text(book))) }),
        ("Html", _) => html("<p>é</p>"),
        ("Text", _) => page("text/css", "a{}", "max-age=60"),
        ("GoesOn", _) => going_on("application/json", "", "7"),
        ("Hidden", _) => screens::hide(),
        ("Addresses", _) => ok(json!([
            of("/authors/:author/books/:id?by=:author&at=12:30&none=:none", &[("author", "Ada/B é+%?"), ("id", "{id}"), ("none", "")]),
            of("/a:b/:n/", &[("n", "7")]), of("/:n", &[("n", "..")]), of("/:n/x", &[("n", "")]), of("/:n", &[]),
        ])),
        ("Refuses", _) => refuse(409, "sold out"),
        ("SaysMore", _) => refuse(422, "that does <not> work").at("due", "Not before today").at("reader.email", "Not an é-mail address").why("too-soon"),
        ("Because", _) => call("stock", "missing", json!([])).at("n", "Not this one").why("gone"),
        ("Breaks", _) => call("stock", "broken", json!([])).at("n", "Not this one").why("gone"),
        ("HandsOn", _) => call("stock", "extend", json!([])),
        ("Itself", _) => own("Shelf", "drawn", json!(["north", { "é": 1 }])),
        ("Relays", _) => hand_on(r, "board", &entries("board", "note")?[0], "draw"),
        ("Renames", _) => call("stock", "extend", json!([])).rename("due", "until").rename("reader", "borrower"),
        ("Adds", _) => call("stock", "extend", json!([])).at("n", "Not this one").at("due", "Not on a Sunday").why("closed"),
        ("Lacks", _) => r.http().int("n").map(Value::from),
        ("Fails", _) => call("stock", "broken", json!([])),
        ("Passes", _) => call("stock", "missing", json!([])),
        ("entity:bag", "add") => kept(r),
        _ => unknown(r),
    }
}
