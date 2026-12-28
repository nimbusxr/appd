use super::*;

const HILL: &str = "M0 60 C 40 20 80 90 130 50 S 220 30 300 70 L 300 120 L 0 120 Z";

/// A sky with a hill in front of it, and what the book is called.
pub fn painted(book: &Value, height: i32, letters: i32) -> Result<Block> {
    let title = appd::text(&book["title"]);
    if title.is_empty() {
        return refuse(422, "a book has a title");
    }
    let sky = Gradient { colors: list(&book["sky"]).iter().map(appd::text).collect(), angle: Some(160.0) };
    Ok(layers([
        column([]).style(style! { gradient: sky }),
        path(HILL, [0, 0, 300, 120])
            .fit(Fill)
            .style(style! { height: height / 2, left: 0, right: 0, bottom: 0, fill: "#ffffff22" }),
        column([
            text(title).role(Role::Heading).style(style! { font_size: letters, font_weight: 700, letter_spacing: -0.6 }),
            text(appd::text(&book["by"])).style(style! { font_size: 15, opacity: 0.8 }),
        ])
        .style(style! { left: 20, right: 20, bottom: 18, gap: 4, color: "#ffffff" }),
    ])
    .style(style! { height: height, border_radius: 24, overflow: Hidden }))
}
