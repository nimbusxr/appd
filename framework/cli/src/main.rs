//! The command `appd`: builds components, runs a host, manages applications. One program: what it runs is in it (carried.rs), but for
//! workerd, which lies beside it.
mod args;
mod ask;
mod carried;
mod composition;
mod dev;
mod edit;
mod host;
mod json;
mod make;
#[cfg(test)]
mod make_tests;
mod places;
mod says;
mod voice;

use args::Args;
use ask::{api, asked, now_ms, part, patiently, query, Application, Done, Though, Wrong};
use json::{map, say, Json};
use make::out;
use std::fs;
use std::process::ExitCode;

fn print(what: &Json) -> Done<ExitCode> { out(&what.pretty()); Ok(ExitCode::SUCCESS) }
/// The name of an artifact, or of whatever it is called instead.
fn name_of<'a>(args: &'a Args, artifact: &'a str) -> &'a str { args.flag("as").unwrap_or_else(|| artifact.split('@').next().unwrap_or(artifact)) }
/// Something said of a part, where the host said it.
fn told(it: &Json, name: &str) -> Option<Json> { it.entries().iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()) }
/// A length of time as people write it, in milliseconds.
fn lasting(text: &str) -> Done<u64> {
    let unit = match text.chars().last() { Some('s') => 1000, Some('m') => 60_000, Some('h') => 3_600_000, Some('d') => 86_400_000, _ => 0 };
    let n = text.get(..text.len().saturating_sub(1)).filter(|n| unit > 0 && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).and_then(|n| n.parse::<u64>().ok());
    n.and_then(|n| n.checked_mul(unit)).ok_or_else(|| format!("\"{text}\" is not a length of time: 90s, 30m, 12h or 7d").into())
}

/// Says what became of a change to an application. `only`: of the components that run, no more than this one.
fn changed(args: &Args, name: &str, outcome: Json, only: Option<&str>) -> Done<ExitCode> {
    if args.is("json") { return print(&outcome); }
    let status = Application(name.into()).status()?;
    let mut all = vec![format!("{name} is at {}/{name}", ask::url())];
    all.extend(says::components(status.at("fibers"), &outcome, only));
    out(&all.join("\n"));
    Ok(ExitCode::SUCCESS)
}
/// What waits for a person. Or what became of some of it, carried out again one after the other.
fn claims(args: &Args) -> Done<ExitCode> {
    let at = format!("/_admin/apps/{}/claims", args.word(0)?);
    let all = || asked("GET", &at, None)?.ok();
    if !args.is("again") { return print(&all()?); }
    let ids: Vec<String> = match (args.flag("again"), args.flag("component")) {
        (Some(id), _) => vec![id.into()],
        (None, None) => return Err("--again <claim id>, or --again --component <name>".into()),
        (None, Some(component)) => all()?.at("claims").list().iter().filter(|claim| { let its = claim.at("component").str(); claim.at("state").str() == "failed" && (its == component || its.split_once('/').is_some_and(|(_, name)| name == component)) }).map(|claim| claim.at("id").said()).collect(),
    };
    let mut became = vec![];
    for id in ids {
        let r = patiently(|| api("POST", &format!("{at}/{}/again", part(&id)), None))?;
        became.push(match r.ok() {
            Ok(it) => map([("id", say(id)), ("component", told(&it, "component")), ("state", told(&it, "state")), ("status", told(&it, "status")), ("reason", told(&it, "reason"))]),
            Err(e) => map([("id", say(id)), ("error", say(e.message))]),
        });
    }
    let whole = became.iter().all(|it| it.at("state").str() == "applied");
    let _ = print(&map([("claims", say(became))]))?;
    Ok(if whole { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn run(args: &Args) -> Done<ExitCode> {
    let word = |no: usize| args.word(no);
    let app = || Ok::<_, Wrong>(Application(word(0)?.into()));
    let of = |path: &str| Ok::<_, Wrong>(format!("/_admin/apps/{}{path}", word(0)?));
    let answered = |method: &str, path: &str, body: Option<&Json>| print(&asked(method, path, body)?.ok()?);
    let text = |name: &str| args.flag(name).map(Json::from);
    let read = |file: &str| std::fs::read_to_string(file).map_err(|e| Wrong::from(format!("{file}: {e}")));
    let though = || Though { force: args.is("force"), stop: args.flag("stop").map(String::from), was: None };
    let config = || args.flag("config").map(|said| Json::read(said).map_err(|e| format!("--config is JSON: {e}"))).transpose();
    // Who something is offered to; nothing where neither is said.
    let audience = || Ok::<_, Wrong>(if args.is("percent") || args.is("subjects") { Some(map([("percent", say(args.number("percent")?.unwrap_or(0.0))), ("subjects", say(args.list("subjects")))])) } else { None });
    let since = || Ok::<_, Wrong>(now_ms() - (args.number("minutes")?.unwrap_or(60.0) * 60_000.0) as u64);

    // (Only a command that runs a host takes it.)
    if let Some(port) = args.number("port")? { ask::at_port(port)?; }
    match args.command.as_str() {
        "serve" => host::serve(args)?,
        "dev" => dev::dev(args)?,
        "build" => {
            let dirs = make::all_crates(&args.rest)?;
            let built = make::build_all(&dirs, &voice::building(&dirs, ""))?;
            return print(&built.iter().map(|a| format!("{}@{}", a.name, a.version)).collect::<Vec<_>>().into());
        }
        "publish" => {
            let key = match (args.flag("key"), ask::set("APPD_KEY")) { (Some(file), _) => Some(ask::read_key(&ask::path(file))?.into()), (None, Some(_)) => Some(ask::mine()?), _ => None };
            // (What appd comes with has a name instead of a path: a host in production is given it like anything else.)
            let (mut ours, mut theirs) = (vec![], vec![]);
            for target in &args.rest { if make::comes_with_appd(target)? { ours.push(target.clone()) } else { theirs.push(target.clone()) } }
            let dirs = make::all_crates(&theirs)?;
            let mut all = if args.is("built") { dirs.iter().map(|dir| make::last_built(dir)).collect::<Done<Vec<_>>>()?.concat() } else { make::build_all(&dirs, &voice::building(&dirs, ""))? };
            let only = args.list("only");
            if args.is("only") { all.retain(|artifact| only.contains(&artifact.name)); ours.retain(|name| only.contains(name)); }
            let mut said = make::publish_defaults(Some(&ours), key.as_deref())?;
            said.extend(make::publish_all(&all, key.as_deref())?);
            let published: Vec<Json> = said.iter().map(|o| map([("artifact", say(format!("{}@{}", o.at("artifact").at("name").said(), o.at("artifact").at("version").said()))), ("digest", told(o.at("artifact"), "digest")), ("bytes", told(o, "bytes")), ("created", told(o, "created")), ("signer", told(o, "signer")), ("everywhere", told(o, "everywhere"))])).collect();
            return print(&map([("published", say(published))]));
        }
        "keygen" => {
            let file = ask::path(word(0)?);
            let made = !file.exists();
            let key = if made {
                let (key, all) = ask::new_key()?;
                if let Some(at) = file.parent() { fs::create_dir_all(at).map_err(|e| format!("{}: {e}", at.display()))?; }
                ask::write_key(&file, &all)?;
                key.public()
            } else { ask::public_in(&file)? };
            return print(&map([("key", say(key)), ("file", say(word(0)?)), ("made", say(made))]));
        }
        "trust" => {
            let key = ask::read_key(&ask::path(args.flag("key").ok_or("whose word it is: --key <operator file>")?))?;
            // A team is named with its key file or with its public key.
            let mut teams = Json::Map(vec![]);
            for (team, said) in &args.teams { let file = ask::path(said); teams.put(team, if file.exists() { ask::public_in(&file)? } else { said.clone() }); }
            let origin = asked("GET", "/_admin/key", None)?.ok()?;
            // Each document replaces the last: one version higher, unless told otherwise.
            let version = match args.number("version")? { Some(n) => n as u64, None => { let had = asked("GET", &of("/trust")?, None)?; if had.status == 404 { 1 } else { had.ok()?.at("version").number() as u64 + 1 } } };
            return answered("PUT", &of("/trust")?, Some(&ask::trust(&key, word(0)?, version, origin.at("key"), teams)));
        }
        "token" => out(&ask::token(&*ask::mine()?, args.number("minutes")?.unwrap_or(15.0), args.is("look-only"), args.flag("app"))?),
        "asked" => {
            let said = asked("GET", &if args.rest.is_empty() { "/_admin/asked".into() } else { of("/asked")? }, None)?.ok()?;
            return print(said.at("asked"));
        }
        "enrol" => {
            // The node's key, as given, or as the edge host that runs the node says it is.
            let key = match (args.flag("key"), args.flag("node")) {
                (Some(key), _) => Some(key.into()),
                (None, Some(node)) => Some(told(&ask::send("GET", &format!("{}/_edge/nodes/{}", node.trim_end_matches('/'), word(1)?), &[], None)?.body, "key").ok_or_else(|| Wrong::from(format!("{node} has no node \"{}\"", args.rest[1])))?),
                _ => None,
            };
            let alone = args.flag("offline-for").map(lasting).transpose()?.map(Json::from);
            let asks = args.list("asks");
            let it = asked("PUT", &of(&format!("/nodes/{}", word(1)?))?, Some(&map([("key", key), ("scopes", say(args.list("scopes"))), ("alone", alone), ("asks", say(asks.clone()).filter(|_| !asks.is_empty()))])))?.ok()?;
            // (An earlier appd leaves out what it does not know.)
            if !asks.is_empty() && it.at("asks").is_null() { return Err(format!("the host runs an earlier appd, which knows no --asks: \"{}\" is enrolled, and asks nothing outside by itself. Enrol it again once the host has a new one", word(1)?).into()); }
            return print(&it);
        }
        "unenrol" => return answered("DELETE", &of(&format!("/nodes/{}{}", word(1)?, args.flag("by").map_or(String::new(), |by| format!("?by={}", part(by)))))?, None),
        "secret" => match args.flag("from") {
            Some(file) => ask::provide(file)?,
            None => {
                let (name, back) = (word(0)?, args.is("back"));
                let file = args.flag("file");
                if back && (args.rest.len() > 1 || file.is_some()) { return Err(format!("either a value for \"{name}\", or --back for the one it had before").into()); }
                let value = || -> Done<String> { match file { Some(file) => read(file), None => word(1).map(String::from) } };
                let body = if back { map([("back", say(true))]) } else { map([("value", say(value()?))]) };
                let it = asked(if back { "POST" } else { "PUT" }, &format!("/_admin/secrets/{name}"), Some(&body))?.ok()?;
                let later: Vec<&str> = it.at("later").list().iter().map(Json::str).collect();
                if !later.is_empty() { eprintln!("[appd] not reached yet, and told as soon as it can be: {}", later.join(", ")); }
                return print(&it);
            }
        },
        // The authorities of the operator's own (ADR 161).
        "authorities" => return answered("GET", "/_admin/authorities", None),
        "authority" => return match (word(0).unwrap_or(""), args.is("back")) {
            ("", true) => answered("POST", "/_admin/authorities", Some(&map([("back", say(true))]))),
            ("add", false) => {
                let (file, text) = (word(1)?, read(word(1)?)?);
                // (It is for whoever vouches with it, and nobody else ever needs it.)
                if text.contains("PRIVATE KEY-----") { return Err(format!("there is a private key in {file}, and nothing was sent: an authority is its certificate alone").into()); }
                let name = args.flag("name").or_else(|| std::path::Path::new(file).file_stem()?.to_str()).unwrap_or("");
                answered("PUT", &format!("/_admin/authorities/{}", part(name)), Some(&map([("certificate", say(text))])))
            }
            ("remove", false) => answered("DELETE", &format!("/_admin/authorities/{}", part(word(1)?)), None),
            _ => Err("appd authority add <file> [--name <name>], appd authority remove <name>, or appd authority --back".into()),
        },
        // Who may manage the host. A key is given as it is, or by a file with one.
        "operator" => return match (word(0)?, word(1)?) {
            ("add", name) => {
                let said = args.flag("key").ok_or("the public half of their key: --key <public key or key file>")?;
                let file = ask::path(said);
                let key = if file.is_file() { ask::public_in(&file)? } else { said.into() };
                answered("PUT", &format!("/_admin/operators/{}", part(name)), Some(&map([("key", say(key))])))
            }
            ("remove", name) => answered("DELETE", &format!("/_admin/operators/{}", part(name)), None),
            (other, _) => Err(format!("an operator is added or removed, and \"{other}\" is neither").into()),
        },
        "operators" => return if args.is("back") { answered("POST", "/_admin/operators", Some(&map([("back", say(true))]))) } else { answered("GET", "/_admin/operators", None) },
        "times" => return answered("GET", &of(&format!("/times{}", query([("from", Some(since()?.to_string())), ("step", Some(args.flag("step").unwrap_or("0").into())), ("within", args.flag("within").map(String::from))])))?, None),
        "counts" => return answered("GET", &of(&format!("/counts?from={}&step={}", since()?, args.number("step")?.unwrap_or(0.0)))?, None),
        "steerers" => return answered("GET", &of("/steerers")?, None),
        "let-in" => {
            // Its host's key, as given, or as the host where that application runs says it is.
            let component = args.flag("component").ok_or("which component is let in: --component <app/scope/component>")?;
            let key = match text("key") { Some(key) => Some(key), None => told(&asked("GET", &format!("/_admin/apps/{}/key", component.split('/').next().unwrap_or("")), None)?.ok()?, "key") };
            return answered("PUT", &of(&format!("/steerers/{}", word(1)?))?, Some(&map([("key", key), ("component", say(component)), ("look", say(args.list("look"))), ("steer", say(args.list("steer"))), ("nodes", say(args.list("nodes")))])));
        }
        "shut-out" => return answered("DELETE", &of(&format!("/steerers/{}", word(1)?))?, None),
        "claims" => return claims(args),
        "settle" => {
            let how = match (args.is("stands"), args.is("undo")) { (true, true) => return Err("either --stands or --undo".into()), (true, _) => say("stands"), (_, true) => say("undo"), _ => None };
            return answered("POST", &of(&format!("/claims/{}/settle", word(1)?))?, Some(&map([("by", text("by")), ("how", how)])));
        }
        "withdraw" => return answered("POST", &of("/passes/withdraw")?, Some(&map([("subject", text("subject")), ("node", text("node")), ("by", text("by"))]))),
        // A composition file as the management API takes it: YAML's short form written out.
        "composition" => return print(&composition::read(word(0)?).map_err(|e| format!("{}: {}", args.rest[0], e.message))?),
        "get" => {
            let it = edit::get(word(0)?)?;
            if args.is("json") { return print(&it); }
            out(composition::written(&it)?.trim_end());
        }
        "edit" => match edit::edit(word(0)?, &though())? {
            Some(outcome) => return changed(args, word(0)?, outcome, None),
            None => out("nothing was changed"),
        },
        "apply" => {
            let file = args.rest.first().cloned().map_or_else(composition::here, Ok)?;
            let (name, desired) = composition::said_in(&file, args.flag("as"))?;
            return changed(args, &name, Application(name.clone()).reconcile(&desired, &though())?, None);
        }
        "install" => {
            let (scope, artifact) = (word(1)?, word(2)?);
            let it = app()?.ask("POST", &format!("/scopes/{scope}/components{}", though().said()), Some(&map([("artifact", say(artifact)), ("name", text("as")), ("config", config()?), ("audience", audience()?)])))?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{}", name_of(args, artifact))));
        }
        // Another version of it. What is not said of it here stays as it is, and so does which component it is: it may be installed under another name than its own.
        "replace" => {
            let (scope, name, version) = (word(1)?, word(2)?, word(3)?);
            let status = app()?.status()?;
            let artifact = status.at("fibers").list().iter().find(|f| f.at("scope").str() == scope && f.at("name").str() == name).map_or(name, |f| f.at("artifact").str().split('@').next().unwrap_or(name));
            let it = app()?.ask("PATCH", &format!("/scopes/{scope}/components/{name}{}", though().said()), Some(&map([("artifact", say(format!("{artifact}@{version}"))), ("config", config()?)])))?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{name}")));
        }
        "remove" => {
            let (scope, name) = (word(1)?, word(2)?);
            let it = app()?.ask("DELETE", &format!("/scopes/{scope}/components/{name}{}", Though { stop: None, ..though() }.said()), None)?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{name}")));
        }
        "variant" => {
            let (scope, name, variant, artifact) = (word(1)?, word(2)?, word(3)?, word(4)?);
            let it = app()?.ask("PUT", &format!("/scopes/{scope}/components/{name}/variants/{variant}{}", though().said()), Some(&map([("artifact", say(artifact)), ("config", config()?), ("audience", audience()?)])))?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{name}~{variant}")));
        }
        "promote" => {
            let (scope, name, variant) = (word(1)?, word(2)?, word(3)?);
            let it = app()?.ask("POST", &format!("/scopes/{scope}/components/{name}/variants/{variant}/promote{}", Though { force: false, ..though() }.said()), None)?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{name}")));
        }
        "unvariant" => {
            let (scope, name, variant) = (word(1)?, word(2)?, word(3)?);
            let it = app()?.ask("DELETE", &format!("/scopes/{scope}/components/{name}/variants/{variant}"), None)?;
            return changed(args, word(0)?, it, Some(&format!("{scope}/{name}")));
        }
        "assignment" => return print(&app()?.ask("GET", &format!("/assignment{}", args.flag("subject").map_or(String::new(), |it| format!("?subject={}", part(it)))), None)?),
        "status" => return print(&app()?.status()?),
        "structure" => return print(&app()?.ask("GET", "/structure", None)?),
        "embeds" => {
            let it = app()?.ask("GET", "/embeds", None)?;
            if args.is("json") { return print(&it); }
            out(&says::embeds(&it, args.rest.get(1).map(String::as_str))?);
        }
        "wiring" => {
            let it = app()?.ask("GET", "/wiring", None)?;
            if args.is("json") { return print(&it); }
            out(&says::wiring(&it, word(0)?, args.rest.get(1).map(String::as_str), args.rest.get(2).map(String::as_str), args.is("waiting")));
        }
        // An application as somebody's own device is given it, for an app that brings it along and does everything by itself
        // (`carried` in framework/edge/src/node.rs).
        "carry" => {
            let ((key, _), path, file) = (ask::new_key()?, format!("/{}/_edge/bundle", word(0)?), word(1)?);
            let body = map([("enrolled", say(false)), ("pages", say(false)), ("says", say("appd carry"))]).to_string();
            let time = now_ms();
            let headers = [("x-appd-node", key.public()), ("x-appd-time", time.to_string()), ("x-appd-signature", key.sign(&appd_core::sign::node_message(time, "POST", &path, body.as_bytes())))];
            let it = ask::send("POST", &format!("{}{path}", ask::url()), &headers, Some(body))?.ok()?;
            fs::write(file, it.to_string()).map_err(|e| format!("{file}: {e}"))?;
        }
        "artifacts" => return answered("GET", "/_admin/artifacts", None),
        // (Every command that the usage text names is above: args.rs lets no other through.)
        other => return Err(format!("nothing is done for {other}").into()),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let first = all.first().map_or("", String::as_str);
    if ["--version", "-V", "version"].contains(&first) { out(&format!("appd {} (workerd {})", carried::VERSION, carried::WORKERD)); return ExitCode::SUCCESS; }
    if ["", "--help", "-h", "help"].contains(&first) { out(&args::usage()); return ExitCode::SUCCESS; }
    if let Some(about) = all.iter().skip(1).any(|it| it == "--help" || it == "-h").then(|| args::about(first)).flatten() { out(&format!("usage: appd <command>\n\n{about}")); return ExitCode::SUCCESS; }
    let args = match Args::read(all) { Ok(args) => args, Err(e) => { eprintln!("appd: {}", e.message); return ExitCode::from(2); } };
    run(&args).unwrap_or_else(|e| {
        eprintln!("appd: {}", e.message);
        // (What would stop is in the message.)
        if !e.detail.is_null() && e.code != "WOULD_STOP" { eprintln!("{}", e.detail.pretty()); }
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_of_time_is_read() {
        assert_eq!((lasting("90s").ok(), lasting("7d").ok()), (Some(90_000), Some(604_800_000)));
        for odd in ["", "s", "7", "7w", "-7d", "1.5h", "é"] { assert!(lasting(odd).is_err(), "{odd}"); }
    }
}
