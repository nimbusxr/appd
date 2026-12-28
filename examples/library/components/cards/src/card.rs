use super::*;
#[cfg(not(feature = "sun"))]
use hill::painted;
#[cfg(feature = "sun")]
use sun::painted;

pub fn cover(book: &Value) -> Result<Block> {
    painted(book, 220, 34)
}

pub fn card(book: &Value) -> Result<Block> {
    let mut parts = vec![painted(book, 150, 24)?];
    if let Some(due) = book["due"].as_str() {
        parts.push(line([text("Due back on "), day(due)]).style(style! { text_style: Caption, color: "soft" }));
    }
    Ok(column(parts).style(style! { gap: 8 }).when(Pressed, style! { scale: 0.98 }).transition(120))
}
