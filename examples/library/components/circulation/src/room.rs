//! The reading room of the main library, and where in it a book stands. It is measured in metres: the door is at the front, with z = 4.
use appd::{blocks::*, style};
use pieces::{blocks::title, scene::*};

const SHELVES: [(&str, &str); 6] = [("A to B", "first row, on the left"), ("C to E", "first row, on the right"), ("F to K", "second row, on the left"), ("L to R", "second row, on the right"), ("S to T", "last row, on the left"), ("U to Z", "last row, on the right")];
const FLOOR: [[f64; 2]; 6] = [[-5.5, -4.2], [5.5, -4.2], [5.5, 4.0], [-1.6, 4.0], [-1.6, 2.4], [-5.5, 2.4]];

/// The middle of a shelf on the floor. The first row is the one nearest to the door.
fn place(shelf: usize) -> [f64; 2] {
    [if shelf % 2 == 0 { -3.2 } else { 3.2 }, 1.0 - 2.0 * (shelf / 2) as f64]
}
/// By the last name of whoever wrote it: "Jane Austen, 1817" stands from A to B.
fn shelf(by: &str) -> usize {
    let first = by.split(',').next().and_then(|name| name.split(' ').next_back()).and_then(|last| last.chars().next()).unwrap_or('A');
    SHELVES.iter().rposition(|(letters, _)| letters.starts_with(|from| from <= first)).unwrap_or(0)
}

pub fn room(book: &str, by: &str) -> Block {
    let here = shelf(by);
    let [x, z] = place(here);
    let shelves = (0..SHELVES.len()).map(|n| (n, place(n))).map(|(n, [x, z])| cuboid([3.4, 1.5, 0.5]).at([x, 0.75, z]).color("light-dark(#c9b79c, #7d6c52)").key(n.to_string()).label(SHELVES[n].0).transition(150));
    let name = text(book).style(style! { background: "ink", color: "paper", font_size: 14, font_weight: 600, padding_x: 10, padding_y: 5, border_radius: 99, margin_bottom: 6 });
    let things = [
        shape(FLOOR, 0.2).at([0.0, -0.1, 0.0]).color("light-dark(#efebe3, #2a2823)"),
        cylinder(0.9, 0.7).at([3.6, 0.35, 2.9]).color("light-dark(#ffffff, #57534a)"),
        dashes([[0.0, 0.05, 4.0], [0.0, 0.05, z + 0.8], [x * 0.7, 0.05, z + 0.8]], 0.12, 0.3).color("accent"),
        sphere(0.2).at([0.0, 0.2, 4.0]).color("accent"),
        standing(name).at([x, 1.5, z]).key("book").transition(700),
    ];
    let view = scene("shelf", things.into_iter().chain(shelves)).chosen("accent").view(18, 48).labels(["Turn left", "Turn right", "From higher up", "From lower down", "Closer", "Further away"]);
    let says = SHELVES.iter().enumerate().map(|(n, (letters, place))| text(format!("{letters}: {place}")).show(equals("shelf", n.to_string())));
    column([
        title("In the reading room"),
        view.drawn().label(format!("The reading room, and the shelf with {book}")).fallback(column([])).style(style! { height: 320, border_radius: 24, border_width: 1, border_color: "line", overflow: Hidden }),
        column(says.collect::<Vec<_>>()),
    ])
    .value("shelf", here.to_string())
    .style(style! { gap: 12 })
}
