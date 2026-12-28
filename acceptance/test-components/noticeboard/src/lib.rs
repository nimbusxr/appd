//! A noticeboard, for the tests of how components hook into each other. It knows nothing of
//! screens or shops: it has pages, each one team's (`page`, one owner for each id), and notes that
//! anyone pins to a page (`note`, which names its page). It
//! serves everything under /board, and says there what it has been given for whoever asks. With
//! `?after=1500` it looks which notes there are, waits that long, and only then asks whoever pinned
//! them what they say: a window in which somebody who pinned one can leave.
use appd::*;

component!(handle);

fn ids(operation: &str) -> Result<Vec<String>> {
    let mut all: Vec<String> = entries("board", operation)?.into_iter().map(|e| e.id).collect();
    all.sort();
    Ok(all)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        // The `page` operation's hook: a page says what its address holds.
        ("Board", "page") => {
            let data = &r.arg(0)["data"];
            if text(&data["path"]).is_empty() {
                return refuse(422, "a page says its path");
            }
            Ok(data.clone())
        }
        ("About", _) => ok(json!({ "about": "a board anyone pins to" })),
        ("Under", _) if !text(&r.http().query["after"]).is_empty() => {
            let notes = entries("board", "note")?;
            sleep(text(&r.http().query["after"]).parse().unwrap_or(0));
            let said = notes.iter().filter(|note| note.callable).map(|note| Ok(json!({ "id": note.id, "says": invoke_entry("board", note, &note.id, json!([]))? }))).collect::<Result<Vec<_>>>()?;
            ok(json!({ "said": said, "notes": ids("note")? }))
        }
        ("Under", _) => ok(json!({ "under": r.http().param("*"), "pages": ids("page")?, "notes": ids("note")? })),
        _ => unknown(r),
    }
}
