//! How Hartwell looks. The design team's component.
//!
//! The other teams' components say what is on their panels, and name what is drawn here: a price, a button, a line of the bag (`../../look`
//! has the names). They ask `../look` while they run, with the whole panel, and get it back drawn, in building blocks that every app has.
//! So what is changed here is changed on every screen, on the web and on the phones, and no team and no app is released for it.
//!
//! Nobody depends on this one. So a new look can be given to a part of the people first, and no other component stops where this one does.
use appd::{blocks::*, config, int, json, list, register, style, text as words, unknown, Request, Result, Value};

mod draw;

appd::component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("look.ui", "drawing", "drawing", Value::Null, Some("Draw")).map(|()| Value::Null),
        // A panel: what is on it, one below the other.
        ("Draw", "draw") => {
            let look = Look { corner: config()["corner"].as_f64().unwrap_or(ROUND) };
            Ok(column(look.all(r.arg(0).clone())).style(style! { gap: 16 }).into())
        }
        _ => unknown(r),
    }
}

/// What a composition may say otherwise: `"config": { "corner": 4 }`.
struct Look {
    /// How round a button is.
    corner: f64,
}
const ROUND: f64 = 26.0;

impl Look {
    fn all(&self, blocks: Value) -> Vec<Block> {
        look::named(blocks, &|name, says| self.draw(name, says))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The SDK knows how to ask a host, and nobody here does: there is none.
    #[no_mangle]
    extern "C" fn call(_: *const u8, _: u32) -> u32 { unreachable!() }
    #[no_mangle]
    extern "C" fn result_read(_: *mut u8) { unreachable!() }

    fn draw(block: Block) -> Value {
        json!(Look { corner: ROUND }.all(json!([block]))[0])
    }

    #[test]
    fn everything_that_has_a_name_is_drawn_here_and_where_this_component_is_not() {
        let (photo, press) = (json!({ "key": "products/tee", "alt": "A tee", "tint": "#e6dedf" }), || put("a", 1));
        let card = || look::Card { picture: photo.clone(), name: "a".into(), price: Some((1, Some(2))), flag: "a".into(), press: press(), ..Default::default() };
        let all = [
            look::eyebrow("a"), look::title("a"), look::words("a"), look::quiet("a"), look::facts(&["a".into()]), look::photo(&photo), look::price(1, Some(2), "a"),
            look::button("a", press()), look::link("a", press()), look::aside("a", press()), look::count(1, "a", press(), press()),
            look::entry(&photo, [look::title("a")], [look::cents(1)]), look::sum("a", -1, "ecommerce/sale"), look::total("a", 1), look::nothing("bag", "a", "a"),
            look::options("a", "a", [("a".into(), "a".into(), text("a"))]), look::notice("info", text("a")), look::other("a", press()), look::scan("a", post("/a", Value::Null)), look::tag("good", "a"), look::steps([("a".into(), text("a"), true)]), look::code("a", "a"), look::cards([card()]), look::tiles([card()]), look::links([("a".into(), true, press())]),
            look::banner("season", "a", "a", "a", "a", press()), piece("announcement", json!({ "title": "a", "words": "a", "call": "a", "press": press() })),
        ];
        for drawn in [json!(Look { corner: ROUND }.all(json!(all))), json!(look::plainly(json!(all)))] {
            let drawn = drawn.to_string();
            // What every app has itself: a camera, and whose component an amount is from.
            let left = drawn.split(r#""piece":{"name":""#).skip(1).filter_map(|piece| piece.split('"').next()).find(|name| !["scanner", "by"].contains(name));
            assert_eq!(left, None, "left as it was");
        }
    }

    #[test]
    fn what_a_team_says_beside_a_name_goes_on_the_drawing() {
        let plain = draw(look::button("Buy", put("a", 1)));
        let theirs = draw(column([look::button("Buy", put("a", 1)).label("Buy a tee").style(style! { opacity: 0.5 }).when(Disabled, style! { opacity: 0.1 })]));
        let theirs = &theirs["column"]["children"][0];
        assert_eq!((&theirs["press"], &theirs["label"]), (&json!({ "put": { "a": 1 } }), &json!("Buy a tee")));
        assert_eq!((&theirs["style"]["opacity"], &theirs["style"]["color"]), (&json!(0.5), &plain["style"]["color"]));
        assert_eq!(theirs["states"].as_array().map(Vec::len), plain["states"].as_array().map(|states| states.len() + 1));
    }

    #[test]
    fn a_piece_of_the_apps_own_stays_and_so_does_a_name_that_only_a_later_version_draws() {
        let map = json!(piece("map", json!({ "at": [1, 2] })));
        assert_eq!(draw(map.clone().into()), map);
    }
}
