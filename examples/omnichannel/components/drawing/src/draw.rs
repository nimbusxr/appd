use super::*;

/// The bag, four tiles, a parcel, and a code in front of a camera.
const SIGNS: [(&str, &str); 4] = [
    ("bag", "M5 8h14l-1 12H6zM9 8V6a3 3 0 016 0v2"),
    ("grid", "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"),
    ("box", "M3 8l9-4 9 4v9l-9 4-9-4zM3 8l9 4 9-4M12 12v9"),
    ("scan", "M4 8V5a1 1 0 011-1h3M16 4h3a1 1 0 011 1v3M20 16v3a1 1 0 01-1 1h-3M8 20H5a1 1 0 01-1-1v-3M4 12h16"),
];

fn sign(name: &str, size: f64, color: &str) -> Option<Block> {
    let (_, lines) = SIGNS.iter().find(|(sign, _)| *sign == name)?;
    Some(path(*lines, [0, 0, 24, 24]).role(Role::RoleNone).style(style! { width: size, height: size, stroke: color, stroke_width: 1.7, stroke_linecap: Round }))
}

impl Look {
    pub fn draw(&self, name: &str, says: &mut Value) -> Option<Block> {
        Some(match name {
            "eyebrow" => eyebrow(says, "soft"),
            "title" => text(words(says)).role(Role::Heading).style(style! { font_size: 34, font_weight: 700, line_height: 1.12, letter_spacing: -1 }).when(max_width(380), style! { font_size: 28 }),
            "words" => paragraph(says),
            "quiet" => quiet(says),
            "facts" => column(list(says).iter().map(fact).collect::<Vec<_>>()).style(style! { gap: 6 }),
            "photo" => photo(says).style(style! { aspect_ratio: 1, border_radius: 20 }),
            "price" => price(says),
            "cards" => cards(says),
            "tiles" => tiles(says),
            "links" => links(says),
            "banner" => banner(says),
            "announcement" => announcement(says),
            "button" => button(text(words(says)), self.corner),
            "other" => other(says, self.corner),
            "link" => link(says).style(style! { font_weight: 600, align_self: Start }),
            "aside" => link(says).style(style! { text_style: Caption, color: "soft" }),
            "count" => count(says),
            "options" => options(says),
            "notice" => notice(says),
            "scan" => scan(self, says),
            "field" => field(says),
            "detail" => row([text(words(&says["label"])).style(style! { flex: 1 }), text(words(&says["is"]))]).style(style! { gap: 16, line_height: 1.5 }),
            "tag" => tag(says),
            "steps" => steps(says),
            "code" => code(says),
            "entry" => entry(self, says),
            "sum" => sum(says),
            "total" => total(says),
            "nothing" => nothing(says),
            _ => return None,
        })
    }
}

fn eyebrow(says: &Value, color: &str) -> Block {
    text(words(says).to_uppercase()).label(words(says)).style(style! { font_size: 12.5, font_weight: 600, line_height: 1.5, letter_spacing: 1.1, color: color })
}

fn paragraph(says: &Value) -> Block {
    text(words(says)).style(style! { text_style: Body, line_height: 1.5 })
}

fn link(says: &Value) -> Block {
    text(words(says)).style(style! { text_decoration: TextDecoration::Underline }).when(Pressed, style! { opacity: 0.6 })
}

fn photo(of: &Value) -> Block {
    image(words(&of["key"])).label(words(&of["alt"])).style(style! { background: words(&of["tint"]) })
}

fn fact(words: &Value) -> Block {
    let point = row([]).role(Role::RoleNone).style(style! { width: 5, height: 5, margin_top: 10, margin_left: 3, border_radius: 2.5, background: "ink" });
    row([point, paragraph(words).style(style! { flex: 1 })]).style(style! { gap: 12 })
}

fn cents(amount: &Value) -> Block {
    money(int(amount) as f64 / 100.0, "USD").style(style! { font_variant_numeric: Numerals::TabularNums })
}

fn price(of: &Value) -> Block {
    let now = cents(&of["now"]).style(style! { font_size: 26, font_weight: 600 });
    let mut parts = match of["was"].as_i64() {
        Some(was) if was > int(&of["now"]) => vec![cents(&of["was"]).style(style! { font_size: 19, color: "soft", text_decoration: TextDecoration::LineThrough }), now.style(style! { color: "danger" })],
        _ => vec![now],
    };
    let why = words(&of["why"]);
    if !why.is_empty() {
        parts.push(text(why).style(style! { font_size: 13.5, font_weight: 500, color: "danger" }));
    }
    row(parts).style(style! { gap: 10, align_items: Baseline, flex_wrap: Wrap::Wrap })
}

/// Each of several, drawn.
fn each(all: &mut Value, draw: impl Fn(&mut Value) -> Block) -> Vec<Block> {
    all.as_array_mut().into_iter().flatten().map(draw).collect()
}

/// A photo that comes a little nearer when somebody points at what it is of, and what lies on it.
fn cover(of: &Value, wide: f64, on: Option<Block>) -> Block {
    let photo = photo(&of["picture"]).label("").style(style! { aspect_ratio: wide }).when(Hover, style! { scale: 1.035 }).transition(500);
    layers([photo].into_iter().chain(on).collect::<Vec<_>>()).style(style! { border_radius: 14, overflow: Hidden })
}

fn cards(all: &mut Value) -> Block {
    let cards = each(all, |of| {
        let flag = Some(words(&of["flag"])).filter(|flag| !flag.is_empty()).map(|flag| {
            text(flag).style(style! { align_self: Start, justify_self: Start, margin: 12, padding_x: 10, padding_y: 5, border_radius: 14, font_size: 12, font_weight: 600, line_height: 1.5, color: "#ffffff", background: "danger" })
        });
        let mut about = vec![
            text(words(&of["name"])).role(Role::Heading).style(style! { font_size: 15.5, font_weight: 600, line_height: 1.3 }),
            text(words(&of["note"])).style(style! { font_size: 13.5, line_height: 1.5, color: "soft" }),
        ];
        about.extend(of["now"].is_i64().then(|| small_price(of)));
        column([cover(of, 0.8, flag), column(about).style(style! { gap: 2 })]).press(Press::from(of["press"].take())).style(style! { gap: 12, padding_bottom: 10 })
    });
    grid_of(260, cards).fewest(2).style(style! { gap: 22 }).when(max_width(868), style! { gap: 14 })
}

fn small_price(of: &Value) -> Block {
    let now = cents(&of["now"]).style(style! { font_weight: 600 });
    row(match of["was"].as_i64() {
        Some(was) if was > int(&of["now"]) => vec![cents(&of["was"]).style(style! { color: "soft", text_decoration: TextDecoration::LineThrough }), now.style(style! { color: "danger" })],
        _ => vec![now],
    })
    .style(style! { gap: 7, line_height: 1.5 })
}

fn tiles(all: &mut Value) -> Block {
    let tiles = each(all, |of| {
        let about = column([
            text(words(&of["name"])).role(Role::Heading).style(style! { font_size: 19, font_weight: 700, line_height: 1.3 }),
            text(words(&of["note"])).style(style! { font_size: 13.5, line_height: 1.5, color: "#ffffffd9" }),
        ]);
        let about = about.style(style! { align_self: End, gap: 2, padding_x: 18, padding_top: 40, padding_bottom: 16, color: "#ffffff", gradient: gradient(0, ["#00000099", "#00000000"]) });
        cover(of, 1.25, Some(about)).press(Press::from(of["press"].take()))
    });
    grid_of(240, tiles).style(style! { gap: 18 })
}

fn banner(of: &mut Value) -> Block {
    let (ground, opens) = match words(&of["kind"]).as_str() {
        "deal" => ("danger", false),
        "store" => ("#083528", false),
        _ => ("#1b1b1b", true),
    };
    let title = text(words(&of["title"])).role(Role::Heading).style(style! { font_weight: 700, line_height: 1.05, letter_spacing: -1, font_size: if opens { 52 } else { 30 } });
    let about = column([
        eyebrow(&of["eyebrow"], "#ffffffd9"),
        if opens { title.when(max_width(868), style! { font_size: 36 }) } else { title },
        text(words(&of["words"])).style(style! { font_size: 18, line_height: 1.5, max_width: 510, color: "#ffffffeb" }),
        text(words(&of["call"])).style(style! { align_self: Start, margin_top: 8, padding_x: 22, padding_y: 12, border_radius: 24, line_height: 1.5, font_weight: 600, color: "#111111", background: "#ffffff" }),
    ]);
    let about = about.style(style! { align_self: End, max_width: 620, gap: 12 });
    let (about, least) = if opens { (about.style(style! { padding_x: 48, padding_y: 44 }).when(max_width(868), style! { padding_x: 22, padding_y: 26 }), 420) } else { (about.style(style! { padding_x: 30, padding_y: 26 }), 0) };
    // So that the words can be read on any photo.
    let photo = opens.then(|| [photo(&of["picture"]).label(""), row([]).role(Role::RoleNone).style(style! { gradient: gradient(90, ["#0000009e", "#00000063", "#0000001a", "#00000000"]) })]);
    layers(photo.into_iter().flatten().chain([about]).collect::<Vec<_>>())
        .press(Press::from(of["press"].take()))
        .style(style! { min_height: least, border_radius: 22, overflow: Hidden, color: "#ffffff", background: ground })
        .when(max_width(868), style! { min_height: least.min(340), border_radius: 18 })
}

/// One line at the very top, on a dark ground that is the app's.
fn announcement(of: &mut Value) -> Block {
    let mut parts = vec![text(words(&of["words"]))];
    let loud = words(&of["title"]);
    if !loud.is_empty() {
        parts.insert(0, text(loud).style(style! { font_weight: 600 }));
        parts.push(text(words(&of["call"])).press(Press::from(of["press"].take())).style(style! { margin_left: 8, text_decoration: TextDecoration::Underline }));
    }
    row(parts).style(style! { gap: 4, justify_content: Center, flex_wrap: Wrap::Wrap, text_align: Center, font_size: 13.5, line_height: 1.5, color: "#ffffff" })
}

fn links(all: &mut Value) -> Block {
    let links = each(all, |of| {
        let here = of["here"] == true;
        let line = row([]).role(Role::RoleNone).style(style! { height: 2, background: if here { "ink" } else { "#00000000" } }).when(Hover, style! { background: "ink" });
        column([text(words(&of["name"])), line]).press(Press::from(of["press"].take())).style(style! { padding_top: 2, gap: 2, color: if here { "ink" } else { "soft" } }).when(Hover, style! { color: "ink" })
    });
    scroll(Direction::Row, links).style(style! { gap: 26, padding_bottom: 12, font_size: 14.5, line_height: 1.5 })
}

fn quiet(says: &Value) -> Block {
    paragraph(says).style(style! { color: "soft" }).when(max_width(600), style! { font_size: 15 })
}

fn other(says: &Value, corner: f64) -> Block {
    button(text(words(says)), corner)
        .style(style! { align_self: Start, padding_y: 11.5, font_size: 15, border_width: 1.5, border_color: "accent", color: "accent", background: "paper" })
        .when(Hover, style! { background: "#f4f3f1", opacity: 1 })
}

fn button(says: Block, corner: f64) -> Block {
    says.role(Role::Button)
        .style(style! { font_weight: 600, line_height: 1.25, text_align: Center, color: "onAccent", background: "accent", padding_x: 22, padding_y: 16, border_radius: corner })
        .when(Hover, style! { opacity: 0.88 })
        .when(Pressed, style! { scale: 0.98 })
        .when(Sending, style! { opacity: 0.6 })
        .transition(120)
}

fn count(of: &mut Value) -> Block {
    let what = words(&of["of"]);
    let mut one = |sign: &str, more: &str| {
        text(sign)
            .label(format!("One {more} {what}"))
            .press(Press::from(of[more].take()))
            .role(Role::Button)
            .style(style! { width: 38, height: 36, font_size: 18, line_height: 2, text_align: Center, border_radius: 18 })
            .when(Hover, style! { background: "line" })
            .when(Sending, style! { opacity: 0.5 })
    };
    let (fewer, more) = (one("−", "fewer"), one("+", "more"));
    let many = text(words(&of["quantity"])).style(style! { min_width: 26, text_align: Center, font_weight: 600, font_variant_numeric: Numerals::TabularNums });
    row([fewer, many, more])
        .style(style! { align_items: Center, align_self: Start, margin_top: 6, border_width: 1.5, border_color: "line", border_radius: 20 })
}

fn options(of: &mut Value) -> Block {
    let (name, title) = (words(&of["name"]), words(&of["title"]));
    // (Heard as the name of the group.)
    let about = text(title.as_str()).role(Role::RoleNone).style(style! { font_weight: 600 });
    let options = each(&mut of["all"], |one| {
        let chosen = || equals(name.as_str(), one["value"].clone());
        let point = row([]).role(Role::RoleNone).style(style! { width: 10, height: 10, border_radius: 5, background: "accent" }).show(chosen());
        let round = row([point]).role(Role::RoleNone).style(style! { width: 18, height: 18, border_width: 1.5, border_color: "soft", border_radius: 9, align_items: Center, justify_content: Center });
        let round = round.when(chosen(), style! { border_color: "accent" });
        let label = text(words(&one["label"])).style(style! { flex: 1 });
        let (press, chosen) = (put(name.as_str(), one["value"].clone()), chosen());
        row([round, label, Block::from(one["hint"].take()).style(style! { font_size: 14.5, color: "soft", text_align: End })])
            .press(press)
            .role(Role::Radio)
            .style(style! { align_items: Center, gap: 12, padding_x: 16, padding_y: 14, border_width: 1.5, border_color: "line", border_radius: 12 })
            .when(chosen, style! { border_width: 2.5, border_color: "accent", padding_x: 15, padding_y: 13 })
    });
    column([about].into_iter().chain(options).collect::<Vec<_>>()).label(title).style(style! { gap: 10, line_height: 1.5 })
}

/// A sheet over the screen, with what the camera sees in it while it is open, and a place to type.
fn scan(look: &Look, of: &mut Value) -> Block {
    let (label, press) = (words(&of["label"]), Press::from(of["press"].take()));
    let camera = piece("scanner", json!({ "name": "code" })).on("found", press.clone()).fallback(row([])).style(style! { height: 260, border_radius: 14, overflow: Hidden });
    let typed = field(&mut json!({ "name": "code", "label": "Code", "press": press }));
    let ways = row([other(&json!("Cancel"), look.corner).press(put("scanning", false)), button(text("Use code"), look.corner).press(press)]).style(style! { gap: 10, align_items: Center, justify_content: End });
    let about = text(label.as_str()).role(Role::Heading).style(style! { font_size: 22, font_weight: 700, line_height: 1.2 });
    let sheet = column([about, camera, quiet(&json!("Point the camera at the code, or type it.")), typed, ways]).style(style! { flex: 1, max_width: 440, margin: 16, padding: 24, gap: 14, border_radius: 22, background: "paper" });
    let shade = row([]).role(Role::RoleNone).style(style! { background: "#00000080" });
    let sheet = over([shade, row([sheet]).style(style! { align_self: Center, justify_content: Center })]);
    let opens = row(sign("scan", 18.0, "onAccent").into_iter().chain([text(label.as_str())]).collect::<Vec<_>>()).style(style! { gap: 8, align_items: Center, justify_content: Center });
    column([
        button(opens, look.corner).press(put("scanning", true)),
        sheet.label(label).close(put("scanning", false)).show(equals("scanning", true)).transition(160),
    ])
}

fn field(of: &mut Value) -> Block {
    let name = words(&of["name"]);
    let mut typed = json!({ "input": { "name": name } });
    if of["kind"].is_string() {
        typed["input"]["kind"] = of["kind"].take();
    }
    let typed = Block::from(typed).label(words(&of["label"])).press(Press::from(of["press"].take()));
    column([
        text(words(&of["label"])).role(Role::RoleNone).style(style! { font_size: 13.5, font_weight: 600, line_height: 1.5 }),
        typed
            .style(style! { padding_x: 14, padding_y: 12, border_width: 1.5, border_color: "line", border_radius: 12, line_height: 1.5, background: "paper" })
            .when(Focused, style! { border_color: "accent" })
            .when(Refused, style! { border_color: "danger" }),
        refusal(&name).style(style! { font_size: 13, line_height: 1.5, color: "danger" }),
    ])
    .style(style! { gap: 6 })
}

/// The letters, and what is behind them, of what is good, is to be looked at, or is only to be known.
fn tones(kind: &Value) -> (&'static str, &'static str) {
    match words(kind).as_str() {
        "good" => ("#075e3a", "#e7f5ee"),
        "warn" => ("#8a4b08", "#fff4e5"),
        "info" => ("#1e3a8a", "#eef3ff"),
        _ => ("#444444", "#f4f3f1"),
    }
}

fn tag(of: &Value) -> Block {
    let (color, background) = tones(&of["kind"]);
    text(words(&of["words"])).style(style! { align_self: Start, padding_x: 10, padding_y: 4, border_radius: 14, font_size: 12.5, font_weight: 600, line_height: 1.5, color: color, background: background })
}

fn steps(all: &Value) -> Block {
    let all = list(all);
    let last = all.len().saturating_sub(1);
    let steps = all.iter().enumerate().map(|(at, of)| {
        let done = of["done"] == true;
        let color = if done { "#0a7a4b" } else { "line" };
        let point = row([]).style(style! { width: 18, height: 18, margin_top: 4, border_width: 2, border_color: color, border_radius: 9, background: if done { color } else { "paper" } });
        // (The line goes on to the next one, however much is said of this.)
        let way = row([]).style(style! { width: 2, flex: 1, background: if at == last { "#00000000" } else { color } });
        let sign = column([point, way]).role(Role::RoleNone).style(style! { width: 30, align_items: Center });
        let about = [text(words(&of["name"])).style(style! { font_weight: 600 }), Block::from(of["note"].clone()).style(style! { font_size: 13.5, color: "soft" })];
        let about = column(about).style(style! { flex: 1, padding_bottom: if at == last { 0 } else { 22 }, color: if done { "ink" } else { "soft" } });
        row([sign, about]).style(style! { gap: 4 })
    });
    column(steps.collect::<Vec<_>>()).style(style! { line_height: 1.5 })
}

/// Drawn here, square by square: no app has to know how.
fn code(of: &Value) -> Block {
    let says = words(&of["of"]);
    let squares = qrcodegen::QrCode::encode_text(&says, qrcodegen::QrCodeEcc::Medium).ok().map(|code| {
        let mut lines = String::new();
        for y in 0..code.size() {
            let mut x = 0;
            while x < code.size() {
                let from = x;
                while code.get_module(x, y) {
                    x += 1;
                }
                if x > from {
                    lines += &format!("M{from} {y}h{0}v1h-{0}z", x - from);
                }
                x += 1;
            }
        }
        path(lines, [-2, -2, code.size() + 4, code.size() + 4]).label(format!("Code {says}")).style(style! { width: 196, height: 196, fill: "#111111" })
    });
    let said = [
        text(says).style(style! { font_family: "monospace", font_size: 15, font_weight: 700, letter_spacing: 1.2 }),
        text(words(&of["words"])).style(style! { font_size: 14.5, line_height: 1.5, color: "soft", text_align: Center }),
    ];
    column(squares.into_iter().chain(said).collect::<Vec<_>>()).style(style! { align_items: Center, gap: 12, padding: 22, background: "#ffffff", border_width: 1.5, border_color: "line", border_radius: 18 })
}

fn notice(of: &mut Value) -> Block {
    let (color, background) = tones(&of["kind"]);
    Block::from(of["words"].take()).style(style! { padding_x: 14, padding_y: 12, border_radius: 12, font_size: 14.5, line_height: 1.5, color: color, background: background })
}

fn entry(look: &Look, of: &mut Value) -> Block {
    let about = column(look.all(of["about"].take())).style(style! { flex: 1, gap: 2 });
    let end = column(look.all(of["end"].take())).style(style! { align_items: End, gap: 8 });
    let photo = photo(&of["picture"]).label("").style(style! { width: 88, height: 88, border_radius: 12 });
    column([row([photo, about, end]).style(style! { gap: 16, align_items: Center, line_height: 1.5 }), line()]).style(style! { gap: 16 }).transition(200)
}

fn line() -> Block {
    row([]).role(Role::RoleNone).style(style! { height: 1, background: "line" })
}

fn sum(of: &Value) -> Block {
    let less = int(&of["amount"]) < 0;
    let color = if less { "danger" } else { "ink" };
    let label = column([text(words(&of["label"])).style(style! { color: color }), piece("by", of["by"].clone())]).style(style! { flex: 1 });
    row([label, cents(&of["amount"]).style(style! { color: color })]).style(style! { gap: 16, align_items: Baseline, line_height: 1.5 })
}

fn total(of: &Value) -> Block {
    let large = style! { font_size: 19, font_weight: 700 };
    let parts = row([text(words(&of["label"])).style(large.clone()).style(style! { flex: 1 }), cents(&of["amount"]).style(large)]).style(style! { gap: 16, line_height: 1.5 });
    column([line(), parts]).style(style! { gap: 14, margin_top: 4 })
}

fn nothing(of: &Value) -> Block {
    let said = [
        text(words(&of["title"])).role(Role::Heading).style(style! { font_size: 22, font_weight: 700, line_height: 1.2, text_align: Center }).when(max_width(600), style! { font_size: 17, font_weight: 600 }),
        text(words(&of["words"])).style(style! { color: "soft", text_align: Center }),
    ];
    column(sign(&words(&of["sign"]), 44.0, "soft").into_iter().chain(said).collect::<Vec<_>>()).style(style! { align_items: Center, gap: 10, padding_y: 56, padding_x: 20 })
}
