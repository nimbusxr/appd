//! What is changed in Kafka goes through here, all of it: no other component uses `kafka.changes`.
//!
//! Before anything is done, everybody who has a **rule** is asked. A rule is a component of its own, which registers with `register("changes", "rule", …)` and answers `says` with nothing, or with
//! something for whoever wants the change to read: `{ "text": …, "team": whose word that is }`. It may stop it (`"refuses": true`), or have somebody else agree to it first (`"agree": "platform"`, a group that person is in).
//!
//! **What waits for somebody** is worked out anew once they agree, since that may be hours later. Each component that changes something registers for that (`"does"`), and is asked for the same once more.
//! After seven days it waits no longer.
//!
//! What was done, what was refused and what Kafka did not take is written down, each with who wanted it and who agreed (`log.rs`).
//!
//! **Each is done once.** What Kafka is to be asked is written down first, with the line `begun`. Where a host dies after that, the change is run again: it finds the line, and asks
//! the same once more, which comes to nothing new. That a topic is there already, or gone already, then means that it was done. A broker knows messages it has by the number of who sent them, and
//! forgets that number after a day (`producer.id.expiration.ms`). So what is still `begun` after twenty hours is not asked for again: nobody knows whether it was done, and that is said. Where a
//! cluster is set up to forget sooner than that, messages could be there twice.
use appd::*;
use kafka::{came_to, refuse_fields, told, went, Went};
use log::{all, lines};
use std::collections::BTreeSet;

mod log;

component!(handle);

const WAITS_MS: u64 = 7 * 86_400_000;
const AGAIN_MS: u64 = 20 * 3_600_000;

fn handle(request: &Request) -> Result {
    match request.target() {
        (_, "does") => {
            let who = who()?;
            let line = does(&text(request.arg(0)), &text(request.arg(1)), &text(request.arg(2)), request.arg(3), &who)?;
            Ok(if line.is_null() { line } else { shown(line, &who) })
        }
        (_, "says") => {
            let (cluster, id, work) = (text(request.arg(0)), text(request.arg(1)), request.arg(3));
            let waits = if work["agrees"] == true { lines(&cluster, &id, "known", json!([id]))?["line"].take() } else { Value::Null };
            Ok(json!(says(&wanted(&cluster, &id, &text(request.arg(2)), work, &who()?, &waits))?))
        }
        ("Over", _) => { for cluster in list(&call("kafka", "names", json!([]))?) { log::over(&text(&cluster), now() - WAITS_MS, now() - AGAIN_MS)?; } ok(Value::Null) }
        ("entity:log", _) => log::log(request),
        _ => kafka::answers(request, |what, cluster, with| match what {
            "get" => Ok(shown(known(cluster, with)?["line"].take(), &who()?)),
            "agree" => agree(cluster, with),
            "refuse" => refused(cluster, with),
            _ => {
                let (mut all, who) = (all(cluster, with)?, who()?);
                for line in all["changes"].as_array_mut().into_iter().flatten() { *line = shown(line.take(), &who); }
                Ok(all)
            }
        }),
    }
}

/// Who is asking, as it is written down: null where nobody signs in.
fn who() -> Result {
    let Some(id) = subject() else { return Ok(Value::Null) };
    let known = found(call("identity", "profile", json!([id])))?.unwrap_or_default();
    Ok(json!({ "id": id, "name": known["name"].as_str().unwrap_or(&id), "groups": list(&known["groups"]) }))
}
fn is_in(who: &Value, groups: &Value) -> bool { list(&who["groups"]).iter().any(|group| list(groups).contains(group)) }
/// "platform", or "platform and payments".
fn named(groups: &Value) -> String { list(groups).iter().map(text).collect::<Vec<_>>().join(" and ") }

fn has_agreed(line: &Value, who: &Value) -> bool { !who.is_null() && list(&line["agreed"]).iter().any(|one| one["id"] == who["id"]) }

/// What somebody may do with a change that waits. Whoever wanted it may take it back.
fn may(line: &Value, who: &Value) -> &'static [&'static str] {
    if line["outcome"] != "waits" || who.is_null() { return &[]; }
    if line["by"]["id"] == who["id"] { &["refuse"] } else if is_in(who, &line["agree"]) { &["agree", "refuse"] } else { &[] }
}
fn shown(mut line: Value, who: &Value) -> Value { line["may"] = json!(may(&line, who)); line }

/// The line for something that is wanted, before anybody was asked about it: by whoever asks, or by somebody else to whom they agree (`waits`).
fn wanted(cluster: &str, id: &str, what: &str, work: &Value, who: &Value, waits: &Value) -> Value {
    let mut line = json!({ "id": id, "at": now(), "by": who, "because": work["asked"]["because"], "cluster": cluster, "what": what, "on": work["on"], "with": work["with"], "before": work["before"], "did": work["did"],
        "says": [], "agree": [], "agreed": [], "outcome": "begun", "why": null });
    if !waits.is_null() {
        let mut agreed = list(&waits["agreed"]);
        agreed.push(json!({ "id": who["id"], "name": who["name"], "groups": who["groups"], "at": now() }));
        for of in ["at", "by", "because"] { line[of] = waits[of].clone(); }
        line["agreed"] = json!(agreed);
    }
    line
}

/// What the rules say about it, each with whose word that is.
fn says(line: &Value) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    for rule in entries("changes", "rule")? {
        // One that cannot say is no yes.
        let said = invoke_entry("changes", &rule, "says", json!([line])).map_err(|e| Error::status(503, format!("The rule \"{}\" has to be asked before this, and does not answer: {}", rule.id, e.message)))?;
        if !said.is_null() { all.push(json!({ "text": said["text"], "refuses": said["refuses"] == true, "agree": said["agree"], "team": said["team"], "by": rule.id, "release": { "name": rule.release.name, "version": rule.release.version } })); }
    }
    Ok(all)
}

/// How one has ended that is asked for again, if it has.
fn ended_as(known: &Value) -> Option<Result> {
    let line = &known["line"];
    match line["outcome"].as_str() {
        // (What Kafka was to be asked is kept for as long as it may be asked again.)
        Some("begun") if known["asks"].is_null() => Some(Err(Error::status(504, text(&line["why"])))),
        Some("done") => Some(Ok(line.clone())),
        Some("refused" | "failed") => Some(Err(Error::status(int(&line["status"]) as u16, text(&line["why"])))),
        _ => None,
    }
}

/// `what` is done (`topics.set`), as it was worked out (`kafka::Work`), if nobody has anything against it: for whoever wants it, or for somebody who agrees to one that waits (`agrees`).
/// Null: it could not be worked out, and was not begun before either.
fn does(cluster: &str, id: &str, what: &str, work: &Value, who: &Value) -> Result {
    let agrees = work["agrees"] == true;
    let mut known = lines(cluster, id, "known", json!([id, work]))?;
    if agrees && known["line"]["outcome"] != "waits" && !has_agreed(&known["line"], who) { return no_longer(&known["line"], id); }
    if let Some(ended) = ended_as(&known) { return ended; }
    if known["line"]["outcome"] != "begun" {
        let waits = known["line"].take();
        // (Whoever is run again finds that it waits.)
        if !waits.is_null() && (!agrees || has_agreed(&waits, who)) { return Ok(waits); }
        if !work["no"].is_null() { return Ok(Value::Null); }
        if agrees {
            may_agree(&waits, who)?;
            if waits["what"] != what || known["asked"] != work["asked"] { return refuse(409, "This is something else than what was asked for"); }
        }
        let mut line = wanted(cluster, id, what, work, who, &waits);
        let said = says(&line)?;
        line["says"] = json!(said);
        if let Some(no) = said.iter().find(|one| one["refuses"] == true) { return ended(cluster, line, "refused", Some(Error::status(403, text(&no["text"])))); }
        let agree: BTreeSet<&str> = said.iter().filter_map(|one| one["agree"].as_str()).filter(|group| !list(&line["agreed"]).iter().any(|one| is_in(one, &json!([group])))).collect();
        if !agree.is_empty() {
            line["agree"] = json!(agree);
            if who.is_null() { let no = format!("Somebody else has to agree to this, of {}, and nobody signs in here", named(&line["agree"])); return ended(cluster, line, "refused", Some(Error::status(403, no))); }
            line["outcome"] = json!("waits");
            return lines(cluster, id, "waits", json!([line, work["asked"]]));
        }
        known = lines(cluster, id, "begin", json!([line, work["asks"]]))?;
        if let Some(ended) = ended_as(&known) { return ended; }
    }
    let (mut line, asks) = (known["line"].take(), list(&known["asks"]));
    // Of each: whether it was asked for before and nobody heard the end of it. It may have been done then, whatever is said of it now.
    let (mut unsure, mut done, mut last) = (vec![known["first"] != true; asks.len()], 0, None);
    for wait in [0, 300, 1_500] {
        if wait > 0 { sleep(wait); }
        let said = call("kafka.changes", "ask", json!([cluster, [], asks]));
        let answers = match &said { Ok(said) => list(&said["answers"]), Err(_) => vec![] };
        let all: Vec<Went> = match said {
            Err(e) if matches!(e.status, Some(400..=499)) => vec![Went::Not(e)],
            Err(e) => { unsure.fill(true); vec![Went::Unsure(e)] }
            Ok(_) => asks.iter().zip(&answers).zip(&unsure).map(|((asked, told), unsure)| went(&text(&asked["message"]), told, *unsure)).collect(),
        };
        done = 0;
        for (n, one) in all.iter().enumerate() { match one { Went::Done => { done += 1; unsure[n] = false; } Went::Unsure(_) => unsure[n] = true, _ => {} } }
        came_to(&mut line["did"], &asks, &answers);
        match all.into_iter().reduce(|a, b| match (a, b) { (Went::Done, b) => b, (a @ Went::Not(_), _) => a, (_, b @ Went::Not(_)) => b, (a @ Went::Unsure(_), _) => a, (a, Went::Done) => a, (_, b) => b }).unwrap_or(Went::Done) {
            Went::Done => return ended(cluster, line, "done", None),
            Went::Not(e) => { last = Some(e); break; }
            Went::Later(e) | Went::Unsure(e) => last = Some(e),
        }
    }
    let nobody_knows = unsure.contains(&true);
    if done > 0 && last.is_some() { line["part"] = json!({ "done": done, "of": asks.len() }); }
    let last = last.map(|e| match (done, nobody_knows) {
        (0, false) => e,
        (0, true) => Error::status(504, format!("Nobody knows whether this was done: Kafka was asked for it and did not answer. Now it says: {}", e.message)),
        (_, false) => Error::status(e.status.unwrap_or(502), format!("Only a part of this was done, and the rest was not: {}", e.message)),
        (_, true) => Error::status(504, format!("A part of this was done. Nobody knows whether the rest was: Kafka was asked for it and did not answer. Now it says: {}", e.message)),
    });
    ended(cluster, line, if nobody_knows { "begun" } else { "failed" }, last)
}

/// It is written down how it ended, and whoever wanted it is told.
fn ended(cluster: &str, mut line: Value, outcome: &str, why: Option<Error>) -> Result {
    line["outcome"] = json!(outcome);
    if let Some(e) = &why { (line["why"], line["status"]) = (json!(e.message), json!(e.status.unwrap_or(502))); }
    let id = text(&line["id"]);
    // (What another run has begun meanwhile is not refused any more.)
    let line = lines(cluster, &id, if outcome == "refused" { "refuse" } else { "end" }, json!([line]))?;
    match why { Some(e) if line["outcome"] != "done" => Err(e), _ => Ok(line) }
}

// ---- What waits for somebody.

fn known(cluster: &str, with: &Value) -> Result {
    let id = text(&with["change"]);
    let known = lines(cluster, &id, "known", json!([id]))?;
    if known["line"].is_null() { no_longer(&Value::Null, &id) } else { Ok(known) }
}
fn no_longer<T>(line: &Value, id: &str) -> Result<T> {
    if line.is_null() { refuse(404, format!("There is no change {id}")) } else { refuse(409, format!("This does not wait any more: it is {}", text(&line["outcome"]))) }
}
fn may_agree(line: &Value, who: &Value) -> Result<()> {
    if may(line, who).contains(&"agree") { return Ok(()); }
    let of = named(&line["agree"]);
    refuse(403, if line["by"]["id"] == who["id"] { format!("You want this yourself: somebody else of {of} has to agree") } else { format!("Somebody of {of} has to agree to this, and you are not in there") })
}

/// Somebody else agrees. Whoever worked it out does so again, as things are by now, and it goes the way of every change. (Tried only, it says what it would come to.)
fn agree(cluster: &str, with: &Value) -> Result {
    let (known, who, id) = (known(cluster, with)?, who()?, text(&with["change"]));
    let line = &known["line"];
    if line["outcome"] != "waits" { return if has_agreed(line, &who) { Ok(told(line.clone())) } else { no_longer(line, &id) }; }
    may_agree(line, &who)?;
    let what = text(&line["what"]);
    let (part, does) = what.split_once('.').unwrap_or_default();
    let Some(whose) = entries("changes", "does")?.into_iter().find(|one| one.id == part) else { return refuse(503, format!("Nobody here does \"{what}\" any more")) };
    let mut asked = known["asked"].clone();
    (asked["agrees"], asked["try"]) = (json!(id), with["try"].clone());
    invoke_entry("changes", &whose, does, json!([cluster, asked]))
}

fn refused(cluster: &str, with: &Value) -> Result {
    let (mut line, who, why) = (known(cluster, with)?["line"].take(), who()?, text(&with["why"]).trim().to_string());
    if line["outcome"] == "waits" {
        if !may(&line, &who).contains(&"refuse") { return refuse(403, format!("Somebody of {} may refuse this, and you are not in there", named(&line["agree"]))); }
        let own = line["by"]["id"] == who["id"];
        if why.is_empty() && !own { return refuse_fields(422, "This was not refused", [("why", "Whoever wants it reads this, so say why")]); }
        (line["outcome"], line["status"], line["refusedBy"]) = (json!("refused"), json!(403), who.clone());
        line["why"] = json!(if why.is_empty() { "Taken back" } else { &why });
        line = lines(cluster, &text(&line["id"]), "refuse", json!([line]))?;
    }
    // (Where this is run again, it finds what it did.)
    if line["outcome"] != "refused" || line["refusedBy"]["id"] != who["id"] { return no_longer(&line, ""); }
    Ok(json!({ "change": shown(line, &who) }))
}
