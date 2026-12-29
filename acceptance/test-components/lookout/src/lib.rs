//! Asks a system outside whatever it is told to, once or as often as it is told, and says what it heard
//! last. Told to wait, it does so before it asks, or after: a test can take its host away between the two. Told that
//! it only looks, it goes on without an answer, and says that it had none.
//!
//! Or it asks as it is told to, with a method (ADR 126), and says all that it heard, also where it only looks itself. `looks=true`: it says that what it asks
//! changes nothing there, whatever the method.
//!
//! Or it is connected to a system (ADR 115), says what it is told to, line by line, and hears so many bytes. `"within": true`: a record of
//! its own does that, and may not.
//!
//! Or it signs in there (ADR 121) and says all that it was told on the way. What a system would have answered is part of what it is asked: `salt` and `rounds`.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Ask", _) => {
            let asked = &r.http().body;
            let (system, path) = (text(&asked["system"]), text(&asked["path"]));
            if asked["looks"] == json!(true) {
                return match outside_look(&system, &path, asked["body"].clone()) {
                    Err(e) if e.status == Some(504) => ok(json!({ "heard": "nobody" })),
                    heard => ok(heard?["body"].clone()),
                };
            }
            sleep(int(&asked["before"]) as u64);
            for _ in 1..int(&asked["times"]) {
                outside(&system, &path, asked["body"].clone())?;
            }
            let heard = outside(&system, &path, asked["body"].clone())?;
            sleep(int(&asked["ms"]) as u64);
            created(heard["body"].clone())
        }
        ("Http", _) => {
            let http = r.http();
            let (asked, looks) = if http.method == "GET" { (http.query, true) } else { (http.body, false) };
            sleep(int(&asked["before"]) as u64);
            // (What stands in an address is text.)
            let (method, system, path, body) = (asked["method"].as_str().unwrap_or("GET"), text(&asked["system"]), text(&asked["path"]), asked["body"].as_str().map_or(asked["body"].clone(), parse));
            let heard = if asked["looks"] == "true" { outside_http_look(method, &system, &path, body) } else { outside_http(method, &system, &path, body) }?;
            sleep(int(&asked["ms"]) as u64);
            if looks { ok(json!({ "heard": heard })) } else { created(json!({ "heard": heard })) }
        }
        ("Say", _) => {
            let asked = &r.http().body;
            if asked["within"] == json!(true) { return ok(entity("notes", "all", "say", json!([asked]))?); }
            created(say(asked)?)
        }
        ("SignIn", _) => created(sign_in(&r.http().body)?),
        ("entity:notes", _) => say(r.arg(0)),
        _ => unknown(r),
    }
}

fn say(asked: &Value) -> Result {
    let line = connect(&text(&asked["system"]), &text(&asked["at"]))?;
    line.send(list(&asked["say"]).iter().map(|l| text(l) + "\r\n").collect::<String>().as_bytes())?;
    Ok(json!({ "heard": String::from_utf8_lossy(&line.read(int(&asked["hear"]) as usize)?) }))
}

fn sign_in(asked: &Value) -> Result {
    let (line, by) = (connect(&text(&asked["system"]), "")?, text(&asked["by"]));
    if let Some(first) = asked["first"].as_str() { line.send(first.as_bytes())?; }
    if by == "PLAIN" { line.password("kafka")?; return Ok(json!({ "said": "the password" })); }
    let mut told = vec![];
    let ended = line.prove(&by, |said| {
        told.push(said.to_string());
        Ok(match said.split_once(",r=") {
            Some(("n,,n=reader", nonce)) => format!("r={nonce}more,s={},i={}", text(&asked["salt"]), int(&asked["rounds"])),
            _ => "v=bm90IGl0".into(),
        })
    });
    Ok(json!({ "config": config(), "at": line.at, "user": line.user, "told": told, "ended": ended.err().map(|e| e.message) }))
}
