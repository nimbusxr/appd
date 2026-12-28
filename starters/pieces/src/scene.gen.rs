use serde::{Serialize, Deserialize};

/// What a component tells the piece `scene`, a view in three dimensions. Metres; y is up, x
/// to the right, and z towards whoever looks. All of it is in sight at first, whatever its
/// size
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    /// The colour of whatever has the key that stands under `name`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,

    /// Where the key of what was pressed stands on the screen
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub things: Vec<Thing>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<View>,
}

/// One thing in it. It has one of `box`, `sphere`, `cylinder`, `shape`, `line` and `block`.
/// What an app does not know is left out, or its `fallback` is there
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thing {
    /// Where its middle is. Left out: at 0, 0, 0
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Vec<f64>>,

    /// Any block. It stands upright with the middle of its lower edge at the place, equally
    /// large from wherever one looks
    pub block: Option<serde_json::Value>,

    #[serde(rename = "box")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thing_box: Option<Cuboid>,

    /// As in the style of a block. Left out: `line`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,

    /// It stands
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cylinder: Option<Cylinder>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<Box<Thing>>,

    /// Which one it is. What has a key can be pressed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// What it is called, for whoever hears the screen or goes by keys
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    /// A way through points, so thick; with `dash` in pieces that long, and half as much between
    /// them
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Line>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,

    /// In degrees: around the upright axis; or around x, y and z, of which z is done first, then
    /// x, and the upright axis last
    pub rotate: Option<Rotate>,

    /// An outline on the floor, pulled up. Its points are counted from `at`, which is in the
    /// middle of its height. It has no holes and does not cross itself
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sphere: Option<Sphere>,

    /// Said again, what has the same key and is of the same kind goes there in so many
    /// milliseconds: its place, its size, how it is turned and its colour alike. What is new
    /// beside others comes in, in that time. Give what only changes its colour, as when it is
    /// chosen, a short one (150), or it answers late to a touch
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,
}

/// It stands
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cylinder {
    pub height: f64,

    pub radius: f64,
}

/// A way through points, so thick; with `dash` in pieces that long, and half as much between
/// them
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Line {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dash: Option<f64>,

    pub points: Vec<Vec<f64>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
}

/// In degrees: around the upright axis; or around x, y and z, of which z is done first, then
/// x, and the upright axis last
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Rotate {
    DoubleArray(Vec<f64>),

    Double(f64),
}

/// An outline on the floor, pulled up. Its points are counted from `at`, which is in the
/// middle of its height. It has no holes and does not cross itself
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shape {
    pub height: f64,

    pub points: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sphere {
    pub radius: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cuboid {
    pub size: Vec<f64>,
}

/// From where one looks at first, in degrees
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    /// What the buttons for looking around are called. One that has no name is not there
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Labels>,

    /// 0 from the side, 90 straight down
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tilt: Option<f64>,

    /// Around the upright axis, to the right
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<f64>,
}

/// What the buttons for looking around are called. One that has no name is not there
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Labels {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closer: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub further: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
}
