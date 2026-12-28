use super::*;
use appd::{int, list, style, text as words};
use pieces::blocks;

/// The panel as it is without the design team: with the letters and the colours of the device and of the starter package.
pub fn plainly(panel: Value) -> Block {
    column(named(panel, &plain)).style(style! { gap: 12 })
}

pub fn plain(name: &str, says: &mut Value) -> Option<Block> {
    Some(match name {
        "eyebrow" | "words" | "quiet" => text(words(says)).style(style! { text_style: Body }),
        "notice" => Block::from(says["words"].take()).style(style! { text_style: Headline }),
        "title" => blocks::title(words(says)),
        "facts" => column(list(says).iter().map(|fact| text(words(fact))).collect::<Vec<_>>()).style(style! { gap: 6 }),
        "photo" => photo(says).style(style! { aspect_ratio: 1 }),
        "price" => {
            let before = says["was"].as_i64().map(|was| cents(was).style(style! { text_decoration: TextDecoration::LineThrough }));
            row(before.into_iter().chain([cents(int(&says["now"])).style(style! { text_style: Title }), text(words(&says["why"]))]).collect::<Vec<_>>()).style(style! { gap: 8, align_items: Baseline, flex_wrap: Wrap::Wrap })
        }
        "cards" | "tiles" => {
            let cards = says.as_array_mut()?.iter_mut().map(|card| {
                let mut about = vec![photo(&card["picture"]).style(style! { aspect_ratio: 1 }), text(words(&card["name"])).style(style! { text_style: Headline }), text(words(&card["note"])), text(words(&card["flag"]))];
                about.extend(plain("price", &mut json!({ "now": card["now"], "was": card["was"] })).filter(|_| card["now"].is_i64()));
                column(about).press(Press::from(card["press"].take())).style(style! { gap: 6 })
            });
            grid_of(240, cards.collect::<Vec<_>>()).fewest(2).style(style! { gap: 16 })
        }
        "banner" | "announcement" => {
            let words = ["eyebrow", "title", "words", "call"].iter().map(|part| words(&says[*part])).filter(|words| !words.is_empty()).map(text);
            let words = column(words.collect::<Vec<_>>()).style(style! { gap: 4 });
            if says["press"].is_null() { words } else { words.press(Press::from(says["press"].take())) }
        }
        "links" => {
            let links = says.as_array_mut()?.iter_mut().map(|link| text(words(&link["name"])).press(Press::from(link["press"].take())).style(style! { text_decoration: TextDecoration::Underline }));
            scroll(Direction::Row, links.collect::<Vec<_>>()).style(style! { gap: 24 })
        }
        "button" | "other" => blocks::button(words(says), Press::default()),
        "link" | "aside" => text(words(says)).style(style! { text_decoration: TextDecoration::Underline }),
        "count" => {
            let (of, many) = (words(&says["of"]), text(words(&says["quantity"])));
            let mut press = |sign: &str, more: &str| blocks::button(sign, Press::from(says[more].take())).label(format!("One {more} {of}"));
            row([press("−", "fewer"), many, press("+", "more")]).style(style! { gap: 12, align_items: Center })
        }
        "entry" => {
            let said = ["about", "end"].into_iter().flat_map(|part| named(says[part].take(), &plain)).collect::<Vec<_>>();
            row([photo(&says["picture"]).style(style! { width: 72, height: 72 }), column(said).style(style! { flex: 1, gap: 6 })]).style(style! { gap: 16 })
        }
        "scan" => {
            let (label, press) = (words(&says["label"]), Press::from(says["press"].take()));
            column([blocks::field("code", "Code").press(press.clone()), blocks::button(label, press)]).style(style! { gap: 8 })
        }
        "field" => blocks::field(&words(&says["name"]), &words(&says["label"])),
        "detail" => row([text(words(&says["label"])).style(style! { flex: 1 }), text(words(&says["is"]))]).style(style! { gap: 16 }),
        "tag" => text(words(&says["words"])).style(style! { text_style: Headline }),
        "steps" => column(list(says).iter().map(|step| row([text(format!("{} {}", if step["done"] == true { "✓" } else { "·" }, words(&step["name"]))), Block::from(step["note"].clone())]).style(style! { gap: 8 })).collect::<Vec<_>>()).style(style! { gap: 6 }),
        // (Without the design team there is no drawing of a code. What it says can be typed.)
        "code" => column([text(words(&says["of"])).style(style! { text_style: Title }), text(words(&says["words"]))]).style(style! { gap: 6 }),
        "options" => {
            let (name, title) = (words(&says["name"]), says["title"].take());
            let options = says["all"].as_array_mut()?.iter_mut().map(|one| {
                let value = words(&one["value"]);
                row([text(words(&one["label"])).style(style! { flex: 1 }), Block::from(one["hint"].take())])
                    .press(put(name.as_str(), value.as_str()))
                    .role(Role::Radio)
                    .style(style! { gap: 12, padding: 12, border_width: 1, border_color: "line", border_radius: 8 })
                    .when(equals(name.as_str(), value), style! { border_color: "ink" })
            });
            let title = words(&title);
            let all = [text(title.as_str()).role(Role::RoleNone).style(style! { text_style: Headline })].into_iter().chain(options);
            column(all.collect::<Vec<_>>()).label(title).style(style! { gap: 8 })
        }
        "sum" | "total" => row([text(words(&says["label"])).style(style! { flex: 1 }), cents(int(&says["amount"]))]).style(style! { gap: 16 }),
        "nothing" => column([blocks::title(words(&says["title"])), text(words(&says["words"]))]).style(style! { gap: 6 }),
        _ => return None,
    })
}

fn photo(of: &Value) -> Block {
    image(words(&of["key"])).label(words(&of["alt"]))
}
