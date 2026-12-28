//! How it looks: what lies over the camera's picture, a pin on the map, and the words. Another one of these is a release of this component.
use crate::Branch;
use appd::{blocks::*, style};
use pieces::blocks::*;

/// What lies over the picture: a frame as wide as a label, and what to do.
pub fn over() -> Block {
    layers([
        column([]).style(style! { width: 300, height: 120, align_self: Center, justify_self: Center, border_width: 3, border_color: "#ffffff", border_radius: 16 }),
        text("Hold it over the label on the back").style(style! { align_self: End, justify_self: Center, margin_bottom: 18, padding_x: 14, padding_y: 8, border_radius: 99, background: "#000000aa", color: "#ffffff", font_size: 15 }),
    ])
}

/// The way from the first screen to the camera.
pub fn way(scan: impl Into<Press>) -> Block {
    button("Lend a book", scan).style(style! { padding_y: 14, align_self: Stretch, text_align: Center, border_radius: 16, max_width: 608 })
}

pub fn scan(camera: Block) -> Block {
    column([title("Lend a book"), camera.style(style! { border_radius: 24, max_width: 480 })]).style(style! { gap: 12, max_width: 608 })
}

/// The book that was found. `until`: when it is due, if somebody has it already. With no connection that may not be known.
pub fn offer(mut cover: Vec<Block>, until: Option<String>, lend: Press, others: impl Into<Press>) -> Block {
    let soft = style! { text_style: Caption, color: "soft" };
    cover.push(match until {
        None => column([button("Lend it", lend), text("For three weeks. This device asks for its owner first.").style(soft)]).style(style! { gap: 8 }),
        Some(until) if until.is_empty() => text("You have it").style(style! { text_style: Headline }),
        Some(until) => line([text("You have it, until "), day(until).format(Format::Day)]).style(style! { text_style: Headline }),
    });
    cover.push(text("Where its copies are").press(others).style(style! { color: "accent", text_style: Headline }));
    column(cover).style(style! { gap: 16, max_width: 608 })
}

/// What is pressed to lend a book from its own page.
#[cfg(not(feature = "copies"))]
fn opens(_copies: usize) -> Block {
    button("Lend it", put("lend", 0))
}

/// The same in version 1.1.0: as wide as the book's cover, and with how many copies there are.
#[cfg(feature = "copies")]
fn opens(copies: usize) -> Block {
    let small = style! { font_size: 15, opacity: 0.85 };
    let two = |above: Block, below: &str| column([above, text(below).style(small.clone())]).style(style! { gap: 2 });
    row([
        two(text("Lend it").style(style! { font_size: 22, font_weight: 700 }), "For three weeks").style(style! { flex: 1 }),
        two(text(copies.to_string()).style(style! { font_size: 22, font_weight: 700 }), "on the shelf").style(style! { align_items: End }),
    ])
    .press(put("lend", 0))
    .role(Role::Button)
    .label(format!("Lend it for three weeks, {copies} on the shelf"))
    .style(style! { padding: 18, align_items: Center, border_radius: 6, background: "accent", color: "paper" })
}

/// The way to lend a book from its own page: on which shelves it is, and what is asked comes up in a sheet.
pub fn take(book: &str, on: &[(&Branch, usize)], lend: Press, others: impl Into<Press>) -> Block {
    let soft = style! { text_style: Caption, color: "soft" };
    let names: Vec<_> = on.iter().map(|(branch, _)| branch.name).collect();
    let shelves: Vec<_> = on.iter().map(|(at, copies)| branch(at, *copies)).collect();
    let ask = [title(book), column(shelves).style(style! { gap: 8 }), button("For three weeks", lend), text("This device asks for its owner first.").style(soft)];
    column([
        opens(on.iter().map(|(_, copies)| copies).sum()),
        text(format!("On the shelf: {}", names.join(", "))).press(others).style(style! { color: "accent" }),
        sheet("lend", "Lend it", ask),
    ])
    .style(style! { gap: 12 })
}

/// Every copy is with somebody. `ask`: begins to wait with POST, and stops with DELETE.
pub fn wait(waits: bool, ask: impl Fn(&str) -> Press) -> Block {
    if !waits {
        let says = text("Somebody else has it. The next copy that comes back can be kept for you.");
        return column([says, button("Keep it for me", ask("POST").done("It is kept for you when it comes back"))]).style(style! { gap: 12 });
    }
    let sure = [
        title("Stop waiting?"),
        text("Then the next copy goes to somebody else."),
        row([
            button("Stop waiting", ask("DELETE").done("You are not waiting any more")).style(style! { background: "danger", color: "paper" }),
            button("Keep waiting", put("stop", false)).style(style! { background: "line", color: "ink" }),
        ])
        .style(style! { gap: 8 }),
    ];
    column([
        text("You are waiting for it").style(style! { text_style: Headline }),
        text("The next copy that comes back is kept for you."),
        text("Stop waiting").press(put("stop", true)).role(Role::Button).style(style! { color: "accent" }),
        dialog("stop", "Stop waiting", sure),
    ])
    .style(style! { gap: 6 })
}

pub fn map(map: Block) -> Block {
    map.style(style! { height: 340, border_radius: 24, overflow: Hidden })
}

/// A branch on the map, and how many copies it has.
pub fn pin(branch: &str, copies: usize) -> Block {
    let book = path("M4 5c3-1 6-1 8 1 2-2 5-2 8-1v13c-3-1-6-1-8 1-2-2-5-2-8-1z", [0, 0, 24, 24]).style(style! { width: 18, height: 18, fill: "#ffffff" });
    let pill = row([book, text(copies.to_string()).style(style! { color: "#ffffff", font_weight: 700, font_size: 15 })]);
    let color = if copies > 0 { "#1b3a4b" } else { "#8a8a8a" };
    column([
        pill.style(style! { gap: 6, padding_x: 12, padding_y: 8, align_items: Center, border_radius: 99, background: color }).when(equals("branch", branch), style! { background: "#c2410c" }),
        path("M0 0H14L7 8Z", [0, 0, 14, 8]).style(style! { width: 14, height: 8, align_self: Center, fill: color }).when(equals("branch", branch), style! { fill: "#c2410c" }),
    ])
}

pub fn branch(branch: &Branch, copies: usize) -> Block {
    let says = match copies {
        0 => "None here".to_string(),
        1 => "One copy on the shelf".to_string(),
        n => format!("{n} copies on the shelf"),
    };
    column([text(branch.name).style(style! { text_style: Headline }), text(says), text(branch.open).style(style! { text_style: Caption, color: "soft" })])
        .style(style! { gap: 2, padding: 16, border_radius: 20, border_width: 1, border_color: "line" })
}
