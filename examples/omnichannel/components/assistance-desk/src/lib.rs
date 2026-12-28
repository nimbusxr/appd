//! A store's side of call for assistance. The store experience team's component, in a store.
//!
//! On the shopper's phone, while they are inside the store: a button on a product, to call for
//! someone. It sends the call to the shop's `assistance` (the shopper's screen is the shop's),
//! saying which store it is from. On the handhelds of the store's staff: the store's open calls,
//! and each call's conversation, with "On my way" and a reply. Those go to the shop's
//! component through the `assistance` capability the store imports, as the member of staff.
//!
//! While someone is on the way, both see the other on the store's floor (`store.floor`, the
//! store guide's): the shopper on their phone, the member of staff on their handheld. Each
//! device says where it is while the call is open on it; the one on the way says "I'm with
//! them" when they are, and the positions are gone.
//!
//! Configuration: `name`, what the store is called; `origin` ({ lat, lng }), its door, and
//! `radius`, in metres, how near it a phone is in the store.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const HANDHELD: screens::Face = screens::Face { shell: "handheld.ui", team: "Store experience" };
const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Store experience" };

fn store() -> String {
    let name = text(&config()["name"]);
    if name.is_empty() { scope() } else { name }
}

/// Whether a phone at `place` is in this store.
fn inside(place: Option<(f64, f64)>) -> bool {
    let (Some((lat, lng)), Some(lat0), Some(lng0)) = (place, config()["origin"]["lat"].as_f64(), config()["origin"]["lng"].as_f64()) else { return false };
    let east = (lng - lng0) * 111_320.0 * lat0.to_radians().cos();
    let north = (lat - lat0) * 110_540.0;
    (east * east + north * north).sqrt() <= config()["radius"].as_f64().unwrap_or(40.0)
}

/// The member of staff asking, by name.
fn me() -> Result<String> {
    let Some(me) = subject() else { return refuse(401, "staff sign in") };
    Ok(text(&call("identity", "profile", json!([me]))?["name"]))
}

fn conversation(chat: &Value) -> Value {
    pieces::items(list(&chat["messages"]).iter().map(|m| {
        let mut item = pieces::item(text(&m["who"]));
        item["note"] = m["text"].clone();
        match text(&m["from"]).as_str() {
            "assistant" => { item["tag"] = json!("Assistant"); item["tagTone"] = json!("info"); }
            "shopper" => { item["tag"] = json!("Customer"); item["tagTone"] = json!("warn"); }
            _ => {}
        }
        item
    }).collect())
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            HANDHELD.screen("call/:id", "")?;
            HANDHELD.nav(Way::new("calls").label("Calls").to("home").icon("user").order(5).entrypoint("Waiting"))?;
            HANDHELD.panel(Panel::new("calls").screen("home").entrypoint("Board").title("Calls for assistance").order(5))?;
            HANDHELD.panel(Panel::new("call").screen("call").entrypoint("Call"))?;
            SHOP.panel(Panel::new("call-for-assistance").screen("product").entrypoint("Button").slot("side").order(45))?;
            SHOP.panel(Panel::new("find-each-other").screen("assist").entrypoint("Meet").title("Finding each other").slot("side"))?;
            HANDHELD.panel(Panel::new("find-the-shopper").screen("call").entrypoint("Find").title("Finding them").slot("side"))?;
            Ok(Value::Null)
        }
        ("Waiting", "badge") => {
            let open = list(&call("assistance", "open", json!([scope()]))?).iter().filter(|c| text(&c["status"]) == "open").count();
            Ok(if open > 0 { json!({ "badge": open }) } else { json!({}) })
        }
        ("Board", "render") => {
            let calls = list(&call("assistance", "open", json!([scope()]))?);
            if calls.is_empty() {
                return screens::hide();
            }
            screens::show(vec![pieces::items(calls.iter().map(|chat| {
                let coming = text(&chat["status"]) == "coming";
                let mut item = pieces::item(format!("{} · {}", text(&chat["customer"]["name"]), text(&chat["product"]["name"])));
                item["picture"] = chat["product"]["picture"].clone();
                item["note"] = list(&chat["messages"]).last().map(|m| m["text"].clone()).unwrap_or(Value::Null);
                item["tag"] = json!(if coming { format!("{} going", text(&chat["staff"])) } else { "Waiting".to_string() });
                item["tagTone"] = json!(if coming { "good" } else { "warn" });
                item["to"] = json!(format!("call/{}", text(&chat["id"])));
                item
            }).collect())])
        }
        ("Call", "render") => {
            let Ok(chat) = call("assistance", "get", json!([asked.id])) else {
                return screens::show(vec![pieces::empty("user", "No call with that number", ""), pieces::link("Calls", "home")]);
            };
            let mut blocks = vec![
                pieces::eyebrow(format!("{} needs help", text(&chat["customer"]["name"]))),
                pieces::title(text(&chat["product"]["name"])),
                conversation(&chat),
            ];
            if text(&chat["status"]) == "open" {
                blocks.push(screens::with(screens::action_then("On my way", "POST", format!("/calls/{}/coming", asked.id), Value::Null, "They have been told you are coming."), "style", json!("primary wide")));
            }
            blocks.push(pieces::field("text", "Reply", "text"));
            blocks.push(screens::with(screens::action("Send", "POST", format!("/calls/{}/say", asked.id), json!({ "text": screens::chosen("text") })), "name", json!("Send a reply")));
            screens::show_titled(format!("Call · {}", text(&chat["customer"]["name"])), blocks)
        }
        ("Coming", _) => ok(call("assistance", "coming", json!([r.http().param("id"), me()?]))?),
        ("Here", _) => {
            let h = r.http();
            ok(call("assistance", "here", json!([h.param("id"), me()?, h.body]))?)
        }
        ("With", _) => ok(call("assistance", "with", json!([r.http().param("id"), me()?]))?),
        // On the shopper's phone: who is coming, and where they are on this store's floor.
        ("Meet", "render") => {
            let Some(chat) = found(call("assistance", "get", json!([asked.id])))? else { return screens::hide() };
            if text(&chat["store"]) != scope() || text(&chat["status"]) != "coming" {
                return screens::hide();
            }
            let staff = text(&chat["staff"]);
            let plan = call("store.floor", "between", json!([chat["where"]["shopper"], chat["where"]["staff"], staff]))?;
            screens::show(vec![pieces::map(plan)])
        }
        // On the handheld of the one on the way: the shopper, and the way to them.
        ("Find", "render") => {
            let Some(chat) = found(call("assistance", "get", json!([asked.id])))? else { return screens::hide() };
            if text(&chat["store"]) != scope() || text(&chat["status"]) != "coming" || text(&chat["staff"]) != me()? {
                return screens::hide();
            }
            let shopper = text(&chat["customer"]["name"]);
            let plan = call("store.floor", "between", json!([chat["where"]["staff"], chat["where"]["shopper"], shopper]))?;
            screens::show(vec![
                pieces::map(plan),
                screens::follow(format!("/calls/{}/here", asked.id), format!("{shopper} can see where you are until you are with them.")),
                screens::with(screens::action_then("I'm with them", "POST", format!("/calls/{}/with", asked.id), Value::Null, "The call is answered."), "style", json!("primary wide")),
            ])
        }
        ("Say", _) => {
            let h = r.http();
            let words = text(&h.body["text"]);
            if words.trim().is_empty() {
                return refuse(400, "say something");
            }
            ok(call("assistance", "say", json!([h.param("id"), me()?, words]))?)
        }
        // On the shopper's phone, on a product, while they are in this store.
        ("Button", "render") => {
            if !inside(asked.place) || asked.id.is_empty() {
                return screens::hide();
            }
            // A call they have open for it already, from this button or by their own assistant.
            let mine = subject().and_then(|me| list(&call("assistance", "open", json!([scope()])).ok()?).into_iter().find(|c| {
                c["customer"]["id"] == json!(me) && text(&c["product"]["sku"]) == asked.id && matches!(text(&c["status"]).as_str(), "open" | "coming")
            }));
            if let Some(chat) = mine {
                let words = if text(&chat["status"]) == "coming" { format!("{} is on the way to you.", text(&chat["staff"])) } else { "You called for assistance. The staff have been told.".to_string() };
                return screens::show(vec![pieces::notice("good", words), pieces::link("See your call", format!("assist/{}", text(&chat["id"])))]);
            }
            let mut button = screens::action("Call for assistance", "POST", "/assist", json!({ "sku": asked.id, "store": scope(), "storeName": store() }));
            button = screens::with(button, "go", json!("assist/{id}"));
            button = screens::with(button, "style", json!("plain"));
            screens::show(vec![pieces::quiet(format!("Can't find it, or need a hand? Someone at {} can come to you.", store())), button])
        }
        _ => unknown(r),
    }
}
