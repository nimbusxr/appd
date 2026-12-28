//! A starter package of building blocks: a button that looks like one, a sheet, a carousel. Each is a function over [`appd::blocks`] and no more
//! than that, so any app draws them as they are, and a team that wants its own look writes its own, or copies one of these and changes it.
//!
//! The colours are words of the application's theme: `ink`, `soft`, `paper`, `line`, `accent`, `onAccent`, and `danger` for what was refused
//! and what takes something away.
use appd::{blocks::*, follow, style};

type Children = Vec<Block>;

/// What is said first, in large letters.
pub fn title(words: impl Into<Text>) -> Block {
    text(words).role(Role::Heading).style(style! { text_style: Title })
}

/// Something to press, which looks like it: `button("Borrow", post("/loans", json!({ "book": "emma" })))`.
pub fn button(label: impl Into<Text>, press: impl Into<Press>) -> Block {
    text(label)
        .press(press)
        .role(Role::Button)
        .style(style! { text_style: Headline, color: "onAccent", background: "accent", padding_x: 18, padding_y: 11, border_radius: 12, align_self: Start })
        .when(Pressed, style! { opacity: 0.8 })
        .when(Sending, style! { opacity: 0.5 })
        .transition(120)
}

/// Something to type, what it is called above it, and below it why it was refused.
pub fn field(name: &str, label: &str) -> Block {
    column([
        text(label).role(Role::RoleNone).style(style! { text_style: Caption, color: "soft" }),
        input(name)
            .label(label)
            .style(style! { padding: 12, border_radius: 12, border_width: 1, border_color: "line" })
            .when(Focused, style! { border_color: "accent" })
            .when(Refused, style! { border_color: "danger" }),
        refusal(name).style(style! { text_style: Caption, color: "danger" }),
    ])
    .style(style! { gap: 6 })
}

/// A sheet that comes up from the lower edge of the screen, over everything else, and is dragged down again. It is there while the value
/// `name` is less than 1: `button("Lend it", put("lend", 0))` opens it, and `put("lend", 1)` closes it.
pub fn sheet(name: &str, label: &str, children: impl Into<Children>) -> Block {
    let mut parts = vec![row([]).style(style! { width: 40, height: 5, border_radius: 3, background: "line", align_self: Center })];
    parts.extend(children.into());
    let sheet = column(parts)
        .style(style! { flex: 1, max_width: 560, padding: 20, padding_top: 10, padding_bottom: 32, gap: 16, border_radius: 28, background: "paper", box_shadow: shadow(-6, 30) })
        .drag(down(name, [stop(0, ""), stop(1, "Close")]).of_size())
        .follow(follow! { translate_y: along(name).of_size() });
    over([dark().follow(follow! { opacity: between(name, [0, 1], [0.45, 0.0]) }), row([sheet]).style(style! { align_self: End, justify_content: Center })])
        .label(label)
        .close(put(name, 1))
        .value(name, 1)
        .show(below(name, 1))
}

/// A question in the middle of the screen, over everything else. It is there while the value `name` is `true`: `button("Remove it",
/// put("sure", true))` opens it, and `put("sure", false)` closes it.
pub fn dialog(name: &str, label: &str, children: impl Into<Children>) -> Block {
    let dialog = column(children).style(style! { align_self: Center, justify_self: Center, max_width: 420, margin: 24, padding: 24, gap: 16, border_radius: 24, background: "paper", box_shadow: shadow(6, 30) });
    over([dark().style(style! { opacity: 0.45 }), dialog]).label(label).close(put(name, false)).show(equals(name, true)).transition(150)
}

fn dark() -> Block {
    row([]).role(Role::RoleNone).style(style! { background: "#000000" })
}
fn shadow(y: i32, blur: i32) -> Shadow {
    Shadow { x: None, y: Some(y.into()), blur: Some(blur.into()), color: "#00000033".into() }
}

/// One beside the other, each so wide: `264`, or `"80%"` of the row. It stops at each. What is all in sight is as large as it is, and what is only
/// coming in is smaller and fainter. Dots below say how far one is: the first at the beginning, the last at the end. Where all of them are in sight at
/// once there are none.
pub fn carousel(name: &str, width: impl Given<Option<Width>>, children: impl Into<Children>) -> Block {
    let (children, width) = (children.into(), width.given());
    let far = 1.0 / (children.len().max(2) - 1) as f64;
    let dots = (0..children.len()).map(|n| {
        let (from, to) = ((n as f64 - 0.5) * far, (n as f64 + 0.5) * far);
        row([]).style(style! { width: 8, height: 8, border_radius: 4, background: "ink" }).follow(follow! { opacity: between(name, [from, from, to, to], [0.25, 1.0, 1.0, 0.25]) })
    });
    let dots = row(dots.collect::<Vec<_>>()).role(Role::RoleNone).style(style! { gap: 8, justify_content: Center }).show(at_least(name, 0));
    // (A place around each that does not grow smaller: that is where it stops.)
    let coming = |to: f64| between("block/sight", [0, 1], [1.0, to]);
    let all = children.into_iter().map(|child| column([column([child]).follow(follow! { scale: coming(0.92), opacity: coming(0.6) })]).style(style! { width: width.clone() }));
    column([scroll(Direction::Row, all.collect::<Vec<_>>()).progress(name).snap().style(style! { gap: 12 }), dots]).style(style! { gap: 12 })
}

/// A block that is swiped away to the left. What lies under it says so, `label`, and from half of the way on that letting go does it. Where
/// the press is refused, the block comes back. For whoever has no finger on it a button that does the same comes into its upper corner, where
/// the mouse is, or the focus of the keys.
pub fn swiped(name: &str, block: Block, label: &str, press: impl Into<Press>) -> Block {
    // (So far beside the block the button is otherwise, cut off, where a finger does not get at it.)
    const BESIDE: i32 = 240;
    let press = press.into();
    let under = row([text(label).role(Role::RoleNone).style(style! { color: "paper", font_weight: 600, opacity: 0.6 }).when(below(name, -0.5), style! { opacity: 1.0, scale: 1.08 }).transition(120)]);
    // (It is called what the stop is called, or there would be two buttons for one thing.)
    let instead = button(label, press.clone()).style(style! { top: 10, right: 10, max_width: BESIDE - 20, font_size: 15, padding_x: 14, padding_y: 8, background: "danger", color: "paper" });
    let there = style! { margin_right: 0, padding_right: 0 };
    let both = layers([block, instead]).style(style! { margin_right: -BESIDE, padding_right: BESIDE }).when(Hover, there.clone()).when(Focused, there).transition(200);
    layers([
        under
            .style(style! { justify_content: End, align_items: Center, padding_x: 20, border_radius: 24, background: "danger" })
            .follow(follow! { opacity: between(name, [-0.02, 0.0], [1.0, 0.0]) }),
        // (What lies under it is not seen through it.)
        column([both])
            .style(style! { background: "paper", overflow: Hidden })
            .drag(across(name, [stop(0, ""), stop(-1, label).press(press)]).of_size())
            .follow(follow! { translate_x: along(name).of_size() }),
    ])
    .style(style! { overflow: Hidden })
}

/// A title that stays at the upper edge while the screen is scrolled, and is smaller there. Its panel goes to the
/// [`edge`](appd::screens::Panel::edge).
pub fn heading(words: impl Into<Text>) -> Block {
    // (It becomes smaller around its middle, and so it moves by half of what it loses.)
    let title = title(words).style(style! { text_style: LargeTitle, width: 300 });
    column([title.follow(follow! { scale: between("screen/top", [0, 72], [1.0, 0.6]), translate_x: between("screen/top", [0, 72], [0, -60]) })])
        .sticky()
        .style(style! { top: -56, height: 112, justify_content: End, padding: 16, background: "paper" })
}

/// A line through these numbers, from edge to edge, that one slides along: what stands above it is what the one under the finger is called.
pub fn chart(name: &str, label: &str, points: &[(String, f64)]) -> Block {
    let last = (points.len().max(2) - 1) as f64;
    let most = points.iter().map(|(_, n)| *n).fold(1.0, f64::max);
    let line: Vec<String> = points.iter().enumerate().map(|(i, (_, n))| format!("{:.1} {:.1}", i as f64 * 300.0 / last, 96.0 - n / most * 88.0)).collect();
    let half = |i: usize, by: f64| (i as f64 + by) / last;
    let words = points.iter().enumerate().map(|(i, (words, _))| text(words.as_str()).role(Role::RoleNone).style(style! { justify_self: End }).show(at_least(name, half(i, -0.5)).and(below(name, half(i, 0.5)))));
    let stops: Vec<Stop> = points.iter().enumerate().map(|(i, (words, _))| stop(half(i, 0.0), words.as_str())).collect();
    column([
        row([text(label).style(style! { text_style: Headline, flex: 1 }), layers(words.collect::<Vec<_>>())]),
        layers([
            path(format!("M{}", line.join("L")), [0, 0, 300, 100]).fit(Fill).style(style! { stroke: "accent", stroke_width: 1.5 }),
            row([row([]).style(style! { width: 2, border_radius: 1, background: "ink" })]).follow(follow! { translate_x: along(name).of_size() }),
        ])
        .label(label)
        .value(name, 1)
        // (The line is in a row as wide as all of it, which stands out where that is moved. And a finger a little beside the chart is on its first
        // or last point.)
        .style(style! { height: 140, overflow: Hidden, margin_x: -8, padding_x: 8 })
        .drag(across(name, stops).of_size().jump()),
    ])
    .style(style! { gap: 12 })
}
