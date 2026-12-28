//! What is said of a view in three dimensions arrives as it was meant.
use appd::{blocks::text, json, Value};
use appd_pieces::scene::*;

#[test]
fn a_view_says_its_things() {
    let view = scene(
        "place",
        [
            cuboid([4.0, 1.6, 0.6]).at([3.0, 0.8, -2.0]).turned(90).color("#d8dee6").key("k-7").label("Novels").transition(900),
            cylinder(0.4, 1.2).rotate([0, 30, 90]).opacity(0.5),
            dashes([[0.0, 0.0, 8.0], [3.0, 0.0, -2.0]], 0.2, 0.6),
            shape([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], 2).fallback(sphere(1)),
            standing(text("Emma")).at([3, 2, -2]),
        ],
    );
    let said: Value = serde_json::to_value(view.chosen("accent").view(30, 50).labels(["Left", "Right", "Up", "Down", "Closer", "Further"]).drawn()).unwrap();
    let says = &said["piece"]["says"];
    assert_eq!(said["piece"]["name"], "scene");
    assert_eq!(says["things"][0], json!({ "box": { "size": [4.0, 1.6, 0.6] }, "at": [3.0, 0.8, -2.0], "rotate": 90.0, "color": "#d8dee6", "key": "k-7", "label": "Novels", "transition": 900.0 }));
    assert_eq!(says["things"][1]["rotate"], json!([0.0, 30.0, 90.0]));
    assert_eq!(says["things"][2]["line"]["dash"], json!(0.6));
    assert_eq!(says["things"][3]["fallback"]["sphere"], json!({ "radius": 1.0 }));
    assert_eq!(says["things"][4], json!({ "block": { "text": { "value": "Emma" } }, "at": [3.0, 2.0, -2.0] }));
    assert_eq!(says["view"], json!({ "turn": 30.0, "tilt": 50.0, "labels": { "left": "Left", "right": "Right", "up": "Up", "down": "Down", "closer": "Closer", "further": "Further" } }));
}
