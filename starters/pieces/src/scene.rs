//! A view in three dimensions, for an app that has the piece `scene` (`@nimbusxr/appd-pieces/scene` on the web). Metres; y is up, x to the right, and z
//! towards whoever looks.
//!
//! ```ignore
//! scene("shelf", [cuboid([4, 1.6, 0.6]).at([3, 0.8, -2]).color("#d8dee6").key("k-7").label("Novels, A to K")])
//!     .chosen("accent")
//!     .view(30, 50)
//!     .drawn()
//!     .fallback(text("The third shelf on the right"))
//! ```
//!
//! What can be said is in `scene.schema.json`, and these types are generated from it (`mise run types`).
use appd::blocks::Block;

#[path = "scene.gen.rs"]
#[allow(clippy::all)]
mod generated;
pub use generated::*;

/// What is in it. Where the `key` of what was pressed stands on the screen: `name`.
pub fn scene(name: impl Into<String>, things: impl IntoIterator<Item = Thing>) -> Scene {
    Scene { name: Some(name.into()), chosen: None, things: things.into_iter().collect(), view: None }
}
const NOTHING: Thing = Thing { at: None, block: None, thing_box: None, color: None, cylinder: None, fallback: None, key: None, label: None, line: None, opacity: None, rotate: None, shape: None, sphere: None, transition: None };

/// So wide, high and deep.
pub fn cuboid(size: [impl Into<f64>; 3]) -> Thing {
    Thing { thing_box: Some(Cuboid { size: size.map(Into::into).into() }), ..NOTHING }
}
pub fn sphere(radius: impl Into<f64>) -> Thing {
    Thing { sphere: Some(Sphere { radius: radius.into() }), ..NOTHING }
}
/// It stands. One that lies is turned: `.rotate([0, 0, 90])`.
pub fn cylinder(radius: impl Into<f64>, height: impl Into<f64>) -> Thing {
    Thing { cylinder: Some(Cylinder { radius: radius.into(), height: height.into() }), ..NOTHING }
}
/// An outline on the floor, x and z for each corner, pulled up.
pub fn shape(points: impl IntoIterator<Item = [f64; 2]>, height: impl Into<f64>) -> Thing {
    Thing { shape: Some(Shape { points: points.into_iter().map(Into::into).collect(), height: height.into() }), ..NOTHING }
}
/// A way through points, so thick.
pub fn line(points: impl IntoIterator<Item = [f64; 3]>, width: impl Into<f64>) -> Thing {
    Thing { line: Some(Line { points: points.into_iter().map(Into::into).collect(), width: Some(width.into()), dash: None }), ..NOTHING }
}
/// In pieces so long, with half as much between them.
pub fn dashes(points: impl IntoIterator<Item = [f64; 3]>, width: impl Into<f64>, dash: impl Into<f64>) -> Thing {
    let mut thing = line(points, width);
    thing.line.as_mut().unwrap().dash = Some(dash.into());
    thing
}
/// A block that stands upright on its place, equally large from wherever one looks.
pub fn standing(block: Block) -> Thing {
    Thing { block: serde_json::to_value(block).ok(), ..NOTHING }
}

impl Thing {
    /// Where its middle is.
    pub fn at(self, at: [impl Into<f64>; 3]) -> Self {
        Thing { at: Some(at.map(Into::into).into()), ..self }
    }
    /// So many degrees around the upright axis.
    pub fn turned(self, degrees: impl Into<f64>) -> Self {
        Thing { rotate: Some(Rotate::Double(degrees.into())), ..self }
    }
    /// So many degrees around x, y and z: z first, then x, and the upright axis last.
    pub fn rotate(self, degrees: [impl Into<f64>; 3]) -> Self {
        Thing { rotate: Some(Rotate::DoubleArray(degrees.map(Into::into).into())), ..self }
    }
    pub fn color(self, color: impl Into<String>) -> Self {
        Thing { color: Some(color.into()), ..self }
    }
    pub fn opacity(self, opacity: impl Into<f64>) -> Self {
        Thing { opacity: Some(opacity.into()), ..self }
    }
    /// Which one it is. What has a key can be pressed.
    pub fn key(self, key: impl Into<String>) -> Self {
        Thing { key: Some(key.into()), ..self }
    }
    /// What it is called, for whoever hears the screen or goes by keys.
    pub fn label(self, label: impl Into<String>) -> Self {
        Thing { label: Some(label.into()), ..self }
    }
    /// Said again at another place, or larger, or in another colour, it goes there in so many milliseconds, with all of that at once. It needs
    /// a key. For what stays where it is and is only chosen, 150 is long enough: with more it answers late to a touch.
    pub fn transition(self, milliseconds: impl Into<f64>) -> Self {
        Thing { transition: Some(milliseconds.into()), ..self }
    }
    /// What is there in an app that does not know this kind of thing.
    pub fn fallback(self, thing: Thing) -> Self {
        Thing { fallback: Some(Box::new(thing)), ..self }
    }
}
impl Scene {
    /// The colour of whatever is chosen.
    pub fn chosen(self, color: impl Into<String>) -> Self {
        Scene { chosen: Some(color.into()), ..self }
    }
    /// From where one looks at first, in degrees: around to the right, and from above.
    pub fn view(self, turn: impl Into<f64>, tilt: impl Into<f64>) -> Self {
        let labels = self.view.and_then(|view| view.labels);
        Scene { view: Some(View { turn: Some(turn.into()), tilt: Some(tilt.into()), labels }), ..self }
    }
    /// What the buttons for looking around are called: left, right, up, down, closer and further away.
    pub fn labels(self, [left, right, up, down, closer, further]: [&str; 6]) -> Self {
        let [left, right, up, down, closer, further] = [left, right, up, down, closer, further].map(|name| Some(name.into()));
        let (turn, tilt) = self.view.map_or((None, None), |view| (view.turn, view.tilt));
        Scene { view: Some(View { turn, tilt, labels: Some(Labels { left, right, up, down, closer, further }) }), ..self }
    }
    /// The block that shows it. Say what an app without the piece draws, with [`Block::fallback`].
    pub fn drawn(self) -> Block {
        let mut says = serde_json::to_value(self).unwrap_or_default();
        for thing in says["things"].as_array_mut().into_iter().flatten().filter_map(|thing| thing.as_object_mut()) {
            thing.retain(|_, value| !value.is_null());
        }
        appd::blocks::piece("scene", says)
    }
}
