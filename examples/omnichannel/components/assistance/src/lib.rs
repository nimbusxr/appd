//! Call for assistance: a shopper asks for help with something, and a conversation opens between
//! them and the staff of the store they are in. The service team's component, in the shop.
//!
//! Each call is a durable object of its own (`assistance/{id}`): what was said, by whom, and
//! whether someone is on the way. Each store's open calls are one more (`assistance-board/{store}`).
//! Everything that shows a call reads it, so every screen that has it open is told when it
//! changes: the shopper's phone, and the handhelds of the store's staff.
//!
//! It knows nothing about stores but their names. A store's own component puts the button on the
//! shopper's screen while they are inside (assistance-desk), and its staff answer through the
//! `assistance` capability.
//!
//! While someone is on the way, the shopper and they can find each other: each device says
//! where it is while the call is open on it (a `follow` block), and the call keeps the two
//! positions, for those two only. They are gone when the member of staff is with the shopper,
//! or the call is withdrawn. Drawing them on the store's floor is the store's to do.
//!
//! A shopper's own assistant can open a call for them: it is a tool (`call_for_assistance`),
//! the same route as the button (ADR 61).
use appd::*;
use appd::screens::Panel;

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Service" };

/// One call's state, in its entity.
fn on_call(r: &Request) -> Result {
    let mut call = state::get("call").unwrap_or(Value::Null);
    match r.method.as_str() {
        "get" => {}
        "open" if call.is_null() => call = r.arg(0).clone(),
        "open" => {}
        "say" if !call.is_null() => call["messages"].as_array_mut().map(|m| m.push(r.arg(0).clone())).unwrap_or(()),
        "status" if !call.is_null() => {
            call["status"] = r.arg(0).clone();
            call["staff"] = r.arg(1).clone();
            // Where they were is for finding each other, and nothing else.
            if !matches!(text(&call["status"]).as_str(), "open" | "coming") {
                call.as_object_mut().map(|c| c.remove("where"));
            }
        }
        // Where one of the two is: "shopper", or "staff".
        "here" if matches!(text(&call["status"]).as_str(), "open" | "coming") => {
            call["where"][text(r.arg(0))] = json!({ "lat": r.arg(1), "lng": r.arg(2) });
        }
        "say" | "status" | "here" => {}
        _ => return unknown(r),
    }
    if call.is_null() {
        return refuse(404, format!("no call for assistance {}", r.id));
    }
    state::put("call", &call);
    Ok(call)
}

/// A store's open calls, oldest first.
fn on_board(r: &Request) -> Result {
    let mut ids = state::get("ids").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "list" => return Ok(json!(ids)),
        "add" if !ids.contains(r.arg(0)) => ids.push(r.arg(0).clone()),
        "add" => {}
        "remove" => ids.retain(|id| id != r.arg(0)),
        _ => return unknown(r),
    }
    state::put("ids", &json!(ids));
    Ok(json!(ids))
}

/// A position someone's device gave: `{ lat, lng }`.
fn position(at: &Value) -> Result<(f64, f64)> {
    match (at["lat"].as_f64(), at["lng"].as_f64()) {
        (Some(lat), Some(lng)) if lat.abs() <= 90.0 && lng.abs() <= 180.0 => Ok((lat, lng)),
        _ => refuse(400, "a position is a lat and a lng"),
    }
}

fn message(from: &str, who: &str, words: impl Into<String>) -> Value {
    json!({ "from": from, "who": who, "text": words.into() })
}

/// A shopper's call: opened, and on the store's board.
fn ask(body: &Value) -> Result {
    let Some(me) = subject().filter(|me| !me.starts_with("vis_")) else {
        return refuse(401, "sign in to call for assistance");
    };
    let store = text(&body["store"]);
    if store.is_empty() {
        return refuse(400, "a call for assistance is made in a store");
    }
    let product = call("catalog", "find", json!([body["sku"]]))?;
    let customer = call("identity", "profile", json!([me]))?;
    let name = text(&customer["name"]);
    // The call's id: the one the shopper's device made for it (so asking again is the same
    // call), or one made here.
    let id = match text(&body["reference"]) { given if given.is_empty() => uuid(), given => given };
    if let Ok(had) = entity("assistance", &id, "get", json!([])) {
        if had["customer"]["id"] != json!(me) {
            return refuse(409, format!("call for assistance {id} is someone else's"));
        }
        return ok(had);
    }
    let opened = json!({
        "id": id,
        "store": store,
        "storeName": body["storeName"],
        "product": { "sku": product["sku"], "name": product["name"], "picture": product["picture"] },
        "customer": { "id": me, "name": name },
        "status": "open",
        "staff": null,
        "messages": [message("shopper", &name, format!("Can someone help me with the {}?", text(&product["name"])))],
    });
    entity("assistance", &id, "open", json!([opened]))?;
    entity("assistance-board", &store, "add", json!([id]))?;
    undo("Assistance", "withdraw", json!([store, id]))?;
    ok(entity("assistance", &id, "say", json!([message("store", "Hartwell", "We have told the staff. Someone will be with you shortly.")]))?)
}

fn owner(id: &str) -> Result {
    let chat = entity("assistance", id, "get", json!([]))?;
    if subject().map_or(true, |me| json!(me) != chat["customer"]["id"]) {
        return refuse(404, format!("no call for assistance {id}"));
    }
    Ok(chat)
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("entity:assistance", _) => on_call(r),
        ("entity:assistance-board", _) => on_board(r),
        ("activate", _) => {
            SHOP.screen("assist/:id", "")?;
            SHOP.panel(Panel::new("assistance").screen("assist").entrypoint("Chat"))?;
            SHOP.tool("call_for_assistance", "Call a member of staff over to the person, in the store they are in, to help them with a product. Use it when they ask for help in a store. Answers the call, with its id and what has been said.", "POST", "/assist",
                json!({ "type": "object", "properties": {
                    "store": { "type": "string", "description": "The store they are in: store-001 is Hartwell Mission Street", "minLength": 1, "maxLength": 64 },
                    "storeName": { "type": "string", "description": "The store's name, as people say it: Hartwell Mission Street", "maxLength": 100 },
                    "sku": { "type": "string", "description": "The product's SKU, from find_product", "minLength": 1, "maxLength": 64 },
                }, "required": ["store", "sku"] }), true)?;
            Ok(Value::Null)
        }
        // The staff's side, for a store's own component.
        ("Assistance", "open") => {
            let mut calls = Vec::new();
            for id in list(&entity("assistance-board", &text(r.arg(0)), "list", json!([]))?) {
                calls.push(entity("assistance", &text(&id), "get", json!([]))?);
            }
            Ok(json!(calls))
        }
        ("Assistance", "get") => entity("assistance", &text(r.arg(0)), "get", json!([])),
        ("Assistance", "say") => entity("assistance", &text(r.arg(0)), "say", json!([message("staff", &text(r.arg(1)), text(r.arg(2)))])),
        ("Assistance", "coming") => {
            let (id, who) = (text(r.arg(0)), text(r.arg(1)));
            entity("assistance", &id, "status", json!(["coming", who]))?;
            entity("assistance", &id, "say", json!([message("staff", &who, "I'm on my way.")]))
        }
        // Where the member of staff on the way is: only they say it.
        ("Assistance", "here") => {
            let (id, who) = (text(r.arg(0)), text(r.arg(1)));
            let chat = entity("assistance", &id, "get", json!([]))?;
            if text(&chat["status"]) != "coming" || text(&chat["staff"]) != who {
                return refuse(409, "only the one on the way says where they are");
            }
            let (lat, lng) = position(r.arg(2))?;
            entity("assistance", &id, "here", json!(["staff", lat, lng]))
        }
        // The member of staff is with the shopper: the call is answered.
        ("Assistance", "with") => {
            let (id, who) = (text(r.arg(0)), text(r.arg(1)));
            let chat = entity("assistance", &id, "get", json!([]))?;
            if text(&chat["staff"]) != who {
                return refuse(409, "only the one on the way can say they are there");
            }
            entity("assistance-board", &text(&chat["store"]), "remove", json!([id]))?;
            entity("assistance", &id, "status", json!(["with", who]))?;
            entity("assistance", &id, "say", json!([message("staff", &who, "I'm with you.")]))
        }
        ("Assistance", "withdraw") => {
            entity("assistance-board", &text(r.arg(0)), "remove", json!([r.arg(1)]))?;
            entity("assistance", &text(r.arg(1)), "status", json!(["withdrawn", null]))
        }
        ("Ask", _) => ask(&r.http().body),
        ("Get", _) => ok(owner(&r.http().param("id"))?),
        ("Here", _) => {
            let h = r.http();
            owner(&h.param("id"))?;
            let (lat, lng) = position(&h.body)?;
            ok(entity("assistance", &h.param("id"), "here", json!(["shopper", lat, lng]))?)
        }
        ("Say", _) => {
            let h = r.http();
            let chat = owner(&h.param("id"))?;
            let words = text(&h.body["text"]);
            if words.trim().is_empty() {
                return refuse(400, "say something");
            }
            ok(entity("assistance", &h.param("id"), "say", json!([message("shopper", &text(&chat["customer"]["name"]), words)]))?)
        }
        ("Chat", "render") => {
            let Ok(chat) = owner(&asked.id) else {
                return screens::show_titled("Assistance", vec![pieces::empty("user", "No call for assistance here", "")]);
            };
            let mut blocks = vec![pieces::eyebrow(format!("Assistance · {}", text(&chat["storeName"]))), pieces::title(format!("Help with the {}", text(&chat["product"]["name"])))];
            blocks.push(pieces::items(list(&chat["messages"]).iter().map(|m| {
                let mut item = pieces::item(text(&m["who"]));
                item["note"] = m["text"].clone();
                match text(&m["from"]).as_str() {
                    "staff" => { item["tag"] = json!("Staff"); item["tagTone"] = json!("good"); }
                    _ => {}
                }
                item
            }).collect()));
            match text(&chat["status"]).as_str() {
                "coming" => blocks.push(pieces::notice("good", format!("{} is on the way.", text(&chat["staff"])))),
                "with" => blocks.push(pieces::notice("good", format!("{} is with you.", text(&chat["staff"])))),
                _ => {}
            }
            if matches!(text(&chat["status"]).as_str(), "open" | "coming") {
                blocks.push(screens::follow(format!("/assist/{}/here", asked.id), "The store's staff can see where you are in the store until someone is with you."));
            }
            blocks.push(pieces::field("text", "Message", "text"));
            blocks.push(screens::with(screens::action("Send", "POST", format!("/assist/{}/say", asked.id), json!({ "text": screens::chosen("text") })), "name", json!("Send a message")));
            screens::show_titled("Assistance", blocks)
        }
        _ => unknown(r),
    }
}
