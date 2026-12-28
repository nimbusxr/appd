//! Work: what there is to do on the floor, and who is doing it. The floor team's component.
//!
//! It knows no kind of work. A team that has work for people registers a kind of it (`kind`,
//! which has one owner), with a handler that is asked: `show`, what somebody doing it needs to
//! see, and `done`, that they say it is finished. A kind that is done in several steps (scan the
//! shelf, then the batch) says so (`"steps": true`) and is asked `step` first, each time: it
//! answers what is known `so` far, or nothing when that was the last of it. A new kind of work
//! arrives with the component that brings it, and people are given it from then on.
//!
//! People are only ever given kinds their own request can reach: a component that names a
//! condition (somebody certified to drive a lift, say) is not there for anyone it does not hold
//! for, and neither is its work. Nothing here checks that.
//!
//! task/{id} is one piece of work. task-board/open is what is waiting or being done, the most
//! urgent first and then what is due first; it is the one place that says whose something is, so
//! nobody is given what somebody else has. heard/all is when each person last did something
//! here: of somebody whose handheld has no signal, that is all anybody can know.
use appd::*;

component!(handle);

fn on_task(r: &Request) -> Result {
    let mut task = state::get("task").unwrap_or(Value::Null);
    match r.method.as_str() {
        "look" => return Ok(task),
        "get" => {}
        "open" => task = r.arg(0).clone(),
        "finish" if text(&task["state"]) == "done" => return refuse(409, "that is already done"),
        "finish" => { task["state"] = json!("done"); task["by"] = r.arg(0).clone(); task["finished"] = r.arg(1).clone(); }
        "reopen" => { task["state"] = json!("open"); task["finished"] = Value::Null; }
        "so" => task["so"] = r.arg(0).clone(),
        "drop" if task["state"] != "open" => return Ok(Value::Null),
        "drop" => { let was = task.clone(); task["state"] = json!("dropped"); state::put("task", &task); return Ok(was); }
        "forget" => { state::delete("task"); return Ok(Value::Null); }
        _ => return unknown(r),
    }
    if task.is_null() {
        return refuse(404, "there is no such work");
    }
    state::put("task", &task);
    Ok(task)
}

fn on_board(r: &Request) -> Result {
    let mut rows = state::get("rows").map(|v| list(&v)).unwrap_or_default();
    let answer = match r.method.as_str() {
        "list" => return Ok(json!(rows)),
        "add" => {
            rows.retain(|row| row["id"] != r.arg(0)["id"]);
            rows.push(r.arg(0).clone());
            // (What was asked for in one go stays in the order it was asked for.)
            rows.sort_by_key(|row| (int(&row["urgent"]), int(&row["due"]), int(&row["at"])));
            Value::Null
        }
        // Something for this person: what they already have, or the first that nobody has. `first`
        // is what their screen showed as next, so that somebody who took it with no connection is
        // given that one again when the request is run at the origin, if it is still there.
        "take" => {
            let (kinds, me, first, but) = (list(r.arg(0)), r.arg(1), r.arg(2), list(r.arg(3)));
            let can = |row: &Value| kinds.contains(&row["kind"]) && !but.contains(&row["id"]);
            let at = rows.iter().position(|row| can(row) && row["by"] == *me)
                .or_else(|| rows.iter().position(|row| can(row) && row["by"].is_null() && row["id"] == *first))
                .or_else(|| rows.iter().position(|row| can(row) && row["by"].is_null()));
            match at { Some(at) => { rows[at]["by"] = me.clone(); rows[at]["id"].clone() } None => Value::Null }
        }
        // Whoever finishes something has it, or nobody has.
        "remove" => {
            if let Some(at) = rows.iter().position(|row| row["id"] == *r.arg(0)) {
                if !rows[at]["by"].is_null() && !r.arg(1).is_null() && rows[at]["by"] != *r.arg(1) {
                    return refuse(409, "somebody else is doing that");
                }
                rows.remove(at)
            } else { Value::Null }
        }
        "back" => {
            if let Some(row) = rows.iter_mut().find(|row| row["id"] == *r.arg(0) && row["by"] == *r.arg(1)) { row["by"] = Value::Null; }
            Value::Null
        }
        _ => return unknown(r),
    };
    state::put("rows", &json!(rows));
    Ok(answer)
}

/// When each person was last heard from.
fn on_heard(r: &Request) -> Result {
    if r.method == "from" {
        state::put(&format!("p:{}", text(r.arg(0))), r.arg(1));
    }
    Ok(json!(state::list("p:").into_iter().map(|(who, at)| (who.trim_start_matches("p:").to_string(), at)).collect::<Map<String, Value>>()))
}

fn board(method: &str, args: Value) -> Result {
    entity("task-board", "open", method, args)
}

fn me() -> Result {
    subject().map(|s| json!(s)).ok_or(Error::status(401, "sign in first"))
}

/// As `me`, of somebody who is doing something: they were heard from.
fn doing() -> Result {
    let me = me()?;
    entity("heard", "all", "from", json!([me, now()]))?;
    Ok(me)
}

/// The kinds of work whoever is asking can do.
fn kinds() -> Result<Vec<Entry>> {
    entries("work", "kind")
}

/// A piece of work, with what its kind shows whoever does it. None: this device has the list it
/// is on, and was cut off before it had the thing itself.
fn whole(row: &Value, kinds: &[Entry]) -> Result<Option<Value>> {
    let Some(kind) = kinds.iter().find(|k| k.id == text(&row["kind"])) else { return Ok(None) };
    let Some(task) = found(entity("task", &text(&row["id"]), "get", json!([])))? else { return Ok(None) };
    let Some(shown) = found(invoke_entry("work", kind, "show", json!([task])))? else { return Ok(None) };
    Ok(Some(json!({ "task": task, "title": kind.data["title"], "shown": shown })))
}

/// The work somebody has now; and what they would be given next.
fn mine() -> Result {
    let (me, kinds, rows) = (me()?, kinds()?, list(&board("list", json!([]))?));
    let can = |row: &&Value| kinds.iter().any(|k| k.id == text(&row["kind"]));
    let waiting: Vec<&Value> = rows.iter().filter(|row| row["by"].is_null()).filter(can).collect();
    let mut mine = match rows.iter().filter(can).find(|row| row["by"] == me) {
        Some(row) => whole(row, &kinds)?,
        None => None,
    }.unwrap_or(json!({ "task": Value::Null }));
    mine["waiting"] = json!(waiting.len());
    mine["next"] = json!(waiting.first().map(|row| row["id"].clone()));
    Ok(mine)
}

/// The next few things somebody could be given, whole. A handheld reads this ahead while it has
/// a signal (`warm`, in the manifest), and with it everything those pieces of work are about: so
/// whoever walks into an aisle without one has the next hour's work with them.
const AHEAD: usize = 10;
fn ahead() -> Result {
    let (me, kinds) = (me()?, kinds()?);
    let rows = list(&board("list", json!([]))?);
    let mine = rows.iter().filter(|row| row["by"].is_null() || row["by"] == me).filter(|row| kinds.iter().any(|k| k.id == text(&row["kind"])));
    Ok(json!(mine.take(AHEAD).filter_map(|row| whole(row, &kinds).transpose()).collect::<Result<Vec<Value>>>()?))
}

/// Give whoever asks something to do. Where this device is cut off it passes over what it does
/// not have with it.
fn next(first: &Value) -> Result {
    let (me, kinds) = (doing()?, kinds()?);
    let can: Vec<&String> = kinds.iter().map(|k| &k.id).collect();
    let mut without: Vec<Value> = Vec::new();
    loop {
        let id = board("take", json!([can, me, first, without]))?;
        if id.is_null() {
            return mine();
        }
        let row = list(&board("list", json!([]))?).into_iter().find(|row| row["id"] == id).unwrap_or(Value::Null);
        if whole(&row, &kinds)?.is_some() {
            return mine();
        }
        board("back", json!([id, me]))?;
        without.push(id);
    }
}

fn done(id: &str, body: &Value) -> Result {
    let me = doing()?;
    let task = entity("task", id, "get", json!([]))?;
    let Some(kind) = kinds()?.into_iter().find(|k| k.id == text(&task["kind"])) else {
        return refuse(403, "that is not work you can do");
    };
    if list(&board("list", json!([]))?).iter().any(|row| row["id"] == json!(id) && !row["by"].is_null() && row["by"] != me) {
        return refuse(409, "somebody else is doing that");
    }
    if kind.data["steps"] == json!(true) && text(&task["state"]) != "done" {
        let so = invoke_entry("work", &kind, "step", json!([task, body]))?;
        if !so.is_null() {
            entity("task", id, "so", json!([so]))?;
            undo("Work", "so", json!([id, task["so"]]))?;
            return Ok(json!({ "task": id, "kind": task["kind"], "say": so["say"], "so": so }));
        }
    }
    entity("task", id, "finish", json!([me, now()]))?;
    undo("Work", "reopen", json!([id]))?;
    let row = board("remove", json!([id, me]))?;
    if !row.is_null() {
        undo("Work", "restore", json!([row]))?;
    }
    let answer = invoke_entry("work", &kind, "done", json!([task, body]))?;
    count("done", 1)?;
    if now() as i64 <= int(&task["due"]) { count("in-time", 1)?; }
    // (`say`: what whoever did it should be told, in the words of the team whose kind it is.)
    Ok(json!({ "done": id, "kind": task["kind"], "say": answer["say"], "answer": answer }))
}

/// A piece of work, from the team whose kind it is: its kind, what it is about, how urgent (0
/// before 1), and { id, due }. Under an id of its team's own it is asked for once, however often
/// they ask, until it is done.
fn add(kind: &Value, about: &Value, urgent: &Value, more: &Value) -> Result {
    let id = if more["id"].is_null() { uuid() } else { text(&more["id"]) };
    if text(&entity("task", &id, "look", json!([]))?["state"]) == "open" {
        return Ok(json!(id));
    }
    let (at, due) = (now(), if more["due"].is_null() { json!(now() + 86_400_000) } else { more["due"].clone() });
    entity("task", &id, "open", json!([{ "id": id, "kind": kind, "about": about, "state": "open", "by": Value::Null, "due": due, "at": at }]))?;
    undo("Work", "forget", json!([id]))?;
    board("add", json!([{ "id": id, "kind": kind, "about": about["say"], "urgent": int(urgent), "due": due, "at": at, "by": Value::Null }]))?;
    Ok(json!(id))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:task", _) => on_task(r),
        ("entity:task-board", _) => on_board(r),
        ("entity:heard", _) => on_heard(r),
        ("Work", "add") => add(r.arg(0), r.arg(1), r.arg(2), r.arg(3)),
        // Is it asked for, and not done yet?
        ("Work", "has") => Ok(json!(text(&entity("task", &text(r.arg(0)), "look", json!([]))?["state"]) == "open")),
        ("Work", "forget") => { board("remove", json!([r.arg(0)]))?; entity("task", &text(r.arg(0)), "forget", json!([])) }
        // Its team does not want it done any more, and nobody is given it from now on. Somebody
        // who has it and has not heard may do it all the same. What is done is done: it is
        // finished like any other, and its team is told and makes of it what it can.
        ("Work", "drop") => {
            let task = entity("task", &text(r.arg(0)), "drop", json!([]))?;
            let row = board("remove", json!([r.arg(0)]))?;
            if !task.is_null() { undo("Work", "undrop", json!([task, row]))?; }
            Ok(task)
        }
        ("Work", "undrop") => {
            if !r.arg(1).is_null() { board("add", json!([r.arg(1)]))?; }
            entity("task", &text(&r.arg(0)["id"]), "open", json!([r.arg(0)]))
        }
        ("Work", "reopen") => entity("task", &text(r.arg(0)), "reopen", json!([])),
        ("Work", "so") => entity("task", &text(r.arg(0)), "so", json!([r.arg(1)])),
        ("Work", "restore") => board("add", json!([r.arg(0)])),
        ("Work", "open") => board("list", json!([])),
        ("Work", "kinds") => Ok(json!(kinds()?.iter().map(|k| json!({ "kind": k.id, "title": k.data["title"] })).collect::<Vec<_>>())),
        ("Work", "mine") => mine(),
        // What is to be done and by when, and when whoever has it was last heard from.
        ("Work", "promises") => {
            let heard = entity("heard", "all", "get", json!([]))?;
            Ok(json!(list(&board("list", json!([]))?).iter().map(|row| json!({
                "id": row["id"], "what": row["about"], "due": row["due"], "by": row["by"], "heard": heard[text(&row["by"])],
            })).collect::<Vec<_>>()))
        }
        // All of it, each piece whole. A machine in the building that decides for everybody while its
        // way out is gone reads this ahead as whoever happens to use it, and then has the work of
        // people who can do other kinds with it too.
        ("Open", _) => {
            let rows = list(&board("list", json!([]))?);
            for row in &rows { found(entity("task", &text(&row["id"]), "get", json!([])))?; }
            ok(json!({ "open": rows }))
        }
        ("Mine", _) => ok(mine()?),
        ("Ahead", _) => ok(json!({ "ahead": ahead()? })),
        ("Next", _) => {
            let mine = next(&r.http().body["first"])?;
            count("asked", 1)?;
            if !mine["task"].is_null() { count("given", 1)?; }
            ok(mine)
        }
        ("Done", _) => {
            let h = r.http();
            ok(done(&h.param("id"), &h.body)?)
        }
        ("Back", _) => {
            board("back", json!([r.http().param("id"), doing()?]))?;
            ok(mine()?)
        }
        _ => unknown(r),
    }
}
