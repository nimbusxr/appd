//! Assurance: that what was promised happens, on time and right. The assurance team's component.
//! That team does none of the work.
//!
//! It does not go through anybody's records. The teams whose work it watches each answer one
//! question (`promises`: what is still to happen, and by when), and what is late becomes an issue:
//! somebody makes it theirs, and it stays open until somebody closes it and says what was done,
//! also when the thing itself happened after all.
//!
//! Nobody knows what somebody without a signal is doing. A job that is late and is held by such a
//! person is said to be just that: nothing was heard from them since.
//!
//! An issue's id follows from what was promised and by when, and the record is settled by merge: a
//! machine in the building that is cut off and the origin can find the same one, and it is one.
//! It is written down here once a minute; whoever looks sees at once what is late by now.
use appd::*;

component!(handle);

/// How long one that was closed is kept.
const KEPT: i64 = 7 * 86_400_000;

fn on_issues(r: &Request) -> Result {
    let of = |key: &str| state::get(key).unwrap_or(json!({}));
    let put = |key: &str, id: &Value, value: &Value| { let mut all = of(key); all[text(id)] = value.clone(); state::put(key, &all); };
    match r.method.as_str() {
        "all" => {}
        "put" => put(&text(r.arg(0)), r.arg(1), r.arg(2)),
        "forget" => for key in ["found", "owner", "closed", "over"] {
            let mut all = of(key);
            if all.as_object_mut().and_then(|all| all.remove(&text(r.arg(0)))).is_some() { state::put(key, &all); }
        },
        _ => return unknown(r),
    }
    Ok(json!({ "found": of("found"), "owner": of("owner"), "closed": of("closed"), "over": of("over") }))
}

fn kept(method: &str, args: Value) -> Result {
    entity("issues", "all", method, args)
}

/// What is late by now, or went wrong, as its team says it.
fn late() -> Result<Vec<Value>> {
    let mut all = Vec::new();
    let mut add = |team: &str, promise: &Value| {
        if int(&promise["due"]) < now() as i64 {
            all.push(json!({ "id": screens::version(&json!([team, promise["id"], promise["due"]])), "team": team, "what": promise["what"], "due": promise["due"], "by": promise["by"], "heard": promise["heard"] }));
        }
    };
    for promise in list(&call("shipments", "promises", json!([]))?) { add("Outbound", &promise); }
    for promise in list(&call("receiving", "promises", json!([]))?) { add("Inbound", &promise); }
    for promise in list(&call("work", "promises", json!([]))?) { add("Floor", &promise); }
    for gone in list(&call("loading", "missed", json!([]))?) {
        let id = screens::version(&json!([gone["unit"], gone["sku"], gone["batch"], gone["held"]]));
        all.push(json!({ "id": id, "team": "Stock control", "due": gone["held"], "wrong": true,
            "what": format!("{} of {} left for {} with {} × {} of batch {}, which is on hold. Have it stopped there", text(&gone["unit"]), text(&gone["shipment"]), text(&gone["to"]), int(&gone["quantity"]), text(&gone["name"]), text(&gone["batch"])) }));
    }
    Ok(all)
}

/// The issues that are open: those written down, and what is late since.
fn open() -> Result<Vec<Value>> {
    let (kept, late) = (kept("all", json!([]))?, late()?);
    let mut all: Vec<Value> = late.clone();
    for (id, it) in kept["found"].as_object().into_iter().flatten() {
        if !late.iter().any(|l| l["id"] == json!(id)) { let mut it = it.clone(); it["over"] = json!(it["raised"].is_null()); all.push(it); }
    }
    all.retain(|it| kept["closed"][text(&it["id"])].is_null());
    for it in all.iter_mut() { it["owner"] = kept["owner"][text(&it["id"])].clone(); }
    all.sort_by_key(|it| (it["wrong"] != json!(true), it["over"] == json!(true), int(&it["due"]), text(&it["id"])));
    Ok(all)
}

fn look() -> Result {
    let kept_now = kept("all", json!([]))?;
    let late = late()?;
    for it in late.iter().filter(|it| kept_now["found"][text(&it["id"])].is_null()) {
        kept("put", json!(["found", it["id"], it]))?;
    }
    for (id, closed) in kept_now["closed"].as_object().into_iter().flatten() {
        if now() as i64 - int(&closed["at"]) > KEPT && !late.iter().any(|l| l["id"] == json!(id)) { kept("forget", json!([id]))?; }
    }
    Ok(Value::Null)
}

/// One that is open, written down if it was not yet.
fn one(id: &str) -> Result {
    let Some(it) = open()?.into_iter().find(|it| it["id"] == json!(id)) else { return refuse(404, "that is closed, or never was") };
    kept("put", json!(["found", id, it]))?;
    Ok(it)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:issues", _) => on_issues(r),
        ("Look", _) => look(),
        ("Assurance", "open") => Ok(json!(open()?)),
        // Something a check found, in the words of whoever checked: its own id, whose it is, what.
        ("Assurance", "raise") => {
            let (id, now) = (screens::version(&json!([r.arg(0)])), now());
            kept("put", json!(["found", id, { "id": id, "team": r.arg(1), "what": r.arg(2), "due": now, "raised": true, "wrong": true }]))?;
            Ok(json!(id))
        }
        ("All", _) => ok(json!({ "issues": open()? })),
        ("Take", _) => {
            let (id, me) = (r.http().param("id"), subject());
            let it = one(&id)?;
            if !it["owner"].is_null() && it["owner"] != json!(me) {
                return refuse(409, "somebody has taken that on already");
            }
            kept("put", json!(["owner", id, me]))?;
            ok(json!({ "id": id, "owner": me }))
        }
        ("Close", _) => {
            let (id, did) = (r.http().param("id"), text(&r.http().body["did"]));
            if did.trim().is_empty() {
                return refuse(422, "say what was done about it");
            }
            one(&id)?;
            let closed = json!({ "by": subject(), "at": now(), "did": did });
            kept("put", json!(["closed", id, closed]))?;
            ok(closed)
        }
        _ => unknown(r),
    }
}
