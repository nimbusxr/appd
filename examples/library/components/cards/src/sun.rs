//! Version 1.1.0: what a book is called stands at the top, and a sun goes down behind its hills.
use super::*;

const SUN: &str = "M50 0A50 50 0 1 1 49.99 0Z";
const FAR: &str = "M0 70 C 50 10 110 60 160 40 S 260 10 300 50 L 300 120 L 0 120 Z";
const NEAR: &str = "M0 90 C 60 50 120 110 190 80 S 270 60 300 80 L 300 120 L 0 120 Z";

pub fn painted(book: &Value, height: i32, letters: i32) -> Result<Block> {
    let title = appd::text(&book["title"]);
    if title.is_empty() {
        return refuse(422, "a book has a title");
    }
    let sky = Gradient { colors: list(&book["sky"]).iter().map(appd::text).collect(), angle: Some(180.0) };
    let hill = |line: &str, high: i32, color: &str| path(line, [0, 0, 300, 120]).fit(Fill).style(style! { height: high, left: 0, right: 0, bottom: 0, fill: color });
    Ok(layers([
        column([]).style(style! { gradient: sky }),
        path(SUN, [0, 0, 100, 100]).style(style! { width: height / 2, height: height / 2, right: 28, bottom: height / 5, fill: "#ffd79a" }),
        hill(FAR, height / 2, "#00000033"),
        hill(NEAR, height / 3, "#00000055"),
        column([
            text(title).role(Role::Heading).style(style! { font_size: letters, font_weight: 700, letter_spacing: -0.6 }),
            text(appd::text(&book["by"])).style(style! { font_size: 15, opacity: 0.8 }),
        ])
        .style(style! { left: 20, right: 20, top: 16, gap: 4, color: "#ffffff" }),
    ])
    .style(style! { height: height, border_radius: 6, overflow: Hidden }))
}
