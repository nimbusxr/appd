//! Store fulfillment: the back-room work of putting an order together in a store. It keeps one
//! task per order (fulfillment/{orderId}) and tells whoever registered as a listener when staff
//! mark a task ready. It does not know what the order is for.
//!
//! Each task is a record of its own, since two people work on two orders at the same time and neither is to wait
//! for the other. What is looked at together is kept together as well: the store's board has every open task as it was
//! left, so a screen that lists forty orders asks one record and not forty.
use appd::*;

component!(handle);

fn on_entity(r: &Request) -> Result {
    let mut task = state::get("task").unwrap_or(Value::Null);
    let changes = int(&task["changes"]) + 1;
    match r.method.as_str() {
        "get" if !task.is_null() => return Ok(task),
        "get" => {}
        "open" => task = json!({ "orderId": r.id, "lines": r.arg(0), "status": "to-pick", "opened": now() }),
        // One of a line's items is in the bag: found on the shelf, scanned.
        "pick" if !task.is_null() => {
            let sku = text(r.arg(0));
            let Some(line) = task["lines"].as_array_mut().and_then(|lines| lines.iter_mut().find(|l| text(&l["sku"]) == sku)) else {
                return refuse(409, format!("order {} has no \"{sku}\"", r.id));
            };
            if int(&line["picked"]) >= int(&line["quantity"]) {
                return refuse(409, format!("order {} already has all of its \"{sku}\"", r.id));
            }
            line["picked"] = json!(int(&line["picked"]) + 1);
        }
        "pick" => {}
        "status" if !task.is_null() => task["status"] = r.arg(0).clone(),
        "status" => {}
        _ => return unknown(r),
    }
    if task.is_null() {
        return refuse(404, format!("no fulfillment task for order {}", r.id));
    }
    task["changes"] = json!(changes);
    state::put("task", &task);
    Ok(task)
}

fn is_open(task: &Value) -> bool {
    !matches!(text(&task["status"]).as_str(), "handed-over" | "withdrawn")
}

/// How many tasks that are over the board still knows.
const OVER: usize = 50;

/// The store's board: the entity fulfillment-board/open.
fn on_board(r: &Request) -> Result {
    let mut tasks: Vec<Value> = state::list("task:").into_iter().map(|(_, task)| task).collect();
    tasks.sort_by_key(|task| int(&task["opened"]));
    match r.method.as_str() {
        // The open ones, oldest first.
        "list" => Ok(json!(tasks.into_iter().filter(is_open).collect::<Vec<_>>())),
        // Two things that happen to a task at the same moment may be told here the other way round, so the later one
        // stands, by their number. For that a task that is over is kept a while longer.
        "put" => {
            let (task, kept) = (r.arg(0), |task: &Value| format!("task:{}", text(&task["orderId"])));
            if state::get(&kept(task)).is_some_and(|had| int(&had["changes"]) >= int(&task["changes"])) {
                return Ok(Value::Null);
            }
            state::put(&kept(task), task);
            if !is_open(task) {
                for old in tasks.iter().filter(|other| !is_open(other)).rev().skip(OVER) {
                    state::delete(&kept(old));
                }
            }
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}

/// Something happens to a task, and the store's board shows it.
fn happens(id: &str, what: &str, args: Value) -> Result {
    let task = entity("fulfillment", id, what, args)?;
    entity("fulfillment-board", "open", "put", json!([task]))?;
    Ok(task)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:fulfillment", _) => on_entity(r),
        ("entity:fulfillment-board", _) => on_board(r),
        ("Fulfillment", "open") => {
            let task = happens(&text(r.arg(0)), "open", json!([r.arg(1)]))?;
            undo("Fulfillment", "withdraw", json!([r.arg(0)]))?;
            Ok(task)
        }
        ("Fulfillment", "withdraw") => happens(&text(r.arg(0)), "status", json!(["withdrawn"])),
        ("Fulfillment", "board") => entity("fulfillment-board", "open", "list", json!([])),
        ("Fulfillment", "get") => entity("fulfillment", &text(r.arg(0)), "get", json!([])),
        ("Fulfillment", "pick") => happens(&text(r.arg(0)), "pick", json!([r.arg(1)])),
        ("Fulfillment", "close") => happens(&text(r.arg(0)), "status", json!(["handed-over"])),
        ("GetTask", _) => ok(entity("fulfillment", &r.http().param("orderId"), "get", json!([]))?),
        ("MarkReady", _) => {
            let id = r.http().param("orderId");
            let task = happens(&id, "status", json!(["ready"]))?;
            for listener in entries("store.fulfillment", "listener")? {
                invoke_entry("store.fulfillment", &listener, "taskReady", json!([{ "orderId": id }]))?;
            }
            ok(task)
        }
        _ => unknown(r),
    }
}
