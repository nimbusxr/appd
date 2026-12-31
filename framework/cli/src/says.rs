//! What an application is, in words: for whoever asks without `--json`.
use crate::ask::{now_ms, Done};
use crate::json::Json;

/// Columns, each as wide as its widest cell; the last one is left as it is.
pub fn columns(rows: &[Vec<String>]) -> Vec<String> {
    let mut widths = vec![];
    for row in rows {
        widths.resize(widths.len().max(row.len()), 0);
        for (i, cell) in row.iter().enumerate() { widths[i] = widths[i].max(cell.chars().count()); }
    }
    let cell = |row: &Vec<String>, i: usize| if i == row.len() - 1 { row[i].clone() } else { format!("{}{}", row[i], " ".repeat(widths[i] - row[i].chars().count())) };
    rows.iter().map(|row| (0..row.len()).map(|i| cell(row, i)).collect::<Vec<_>>().join("   ").trim_end().to_string()).collect()
}
fn set_in(by: &str, rows: Vec<String>) -> Vec<String> { rows.into_iter().map(|line| format!("{by}{line}")).collect() }
fn many(n: usize, one: &str, more: &str) -> String { format!("{n} {}", if n == 1 { one } else { more }) }
fn components_of(n: usize) -> String { many(n, "component", "components") }
/// How many of these are so.
fn whole(it: &Json) -> usize { it.number() as usize }

/// Which component an entry is, and where: "main/loans".
fn entry(f: &Json) -> &str { f.at("entry").str() }
/// The components of an application, a line for each: whether it runs, and why where it does not. `only`: of those that run, no more than this one (`""`: none).
pub fn components(fibers: &Json, outcome: &Json, only: Option<&str>) -> Vec<String> {
    let mut all: Vec<&Json> = fibers.list().iter().filter(|f| f.at("status").str() != "retired" && only.is_none_or(|only| entry(f) == only || f.at("status").str() != "active")).collect();
    all.sort_by(|a, b| entry(a).cmp(entry(b)));
    let mut rows: Vec<Vec<String>> = all.into_iter().map(|f| {
        let waits = f.at("waitingFor").list();
        let how = if !f.at("failure").is_null() { format!("failed: {}", f.at("failure").at("message").said()) }
            else if !waits.is_empty() { format!("waits for {}", waits.iter().map(|need| format!("{} {}: what runs offers {}", need.at("name").said(), need.at("range").said(), need.at("found").text().unwrap_or("none"))).collect::<Vec<_>>().join("; ")) }
            else { f.at("status").said() };
        vec![format!("  {}", entry(f)), f.at("artifact").said(), how]
    }).collect();
    if let Some(only) = only.filter(|only| !only.is_empty() && !rows.iter().any(|row| row[0][2..] == **only)) { rows.push(vec![format!("  {only}"), String::new(), "removed".into()]); }
    let mut out = columns(&rows);
    out.extend(outcome.at("warnings").list().iter().map(|warning| format!("warning: {}", warning.said())));
    out
}

/// What an entry holds, in a few words: its plain values, and no more than fits on a line.
fn brief(data: &Json) -> String {
    let said = match data {
        Json::Null => return String::new(),
        Json::Map(all) => all.iter().filter(|(_, v)| !matches!(v, Json::Null | Json::Map(_) | Json::List(_)) && v.text() != Some("")).map(|(k, v)| format!("{k} {}", v.said())).collect::<Vec<_>>().join(", "),
        Json::List(all) => all.iter().enumerate().filter(|(_, v)| !matches!(v, Json::Null | Json::Map(_) | Json::List(_)) && v.text() != Some("")).map(|(k, v)| format!("{k} {}", v.said())).collect::<Vec<_>>().join(", "),
        other => return other.said(),
    };
    if said.chars().count() > 72 { format!("{}…", said.chars().take(71).collect::<String>()) } else { said }
}
/// The wiring of an application as text: one block for each component. `waiting`: only what is not there yet.
pub fn wiring(it: &Json, app: &str, scope: Option<&str>, component: Option<&str>, waiting: bool) -> String {
    let waits: Vec<&Json> = it.at("waiting").list().iter().filter(|w| scope.is_none_or(|s| w.at("scope").str() == s) && component.is_none_or(|c| w.at("component").str() == c)).collect();
    if waiting {
        if waits.is_empty() { return "nothing waits".into(); }
        return columns(&waits.iter().map(|w| vec![format!("{}/{}", w.at("scope").said(), w.at("component").said()), w.at("what").said(), "waits".into(), w.at("why").said()]).collect::<Vec<_>>()).join("\n");
    }
    let mut out = vec![];
    for (name, components) in it.at("scopes").entries().iter().filter(|(name, _)| scope.is_none_or(|s| s == name)) {
        out.push(name.clone());
        for (called, c) in components.entries().iter().filter(|(called, _)| component.is_none_or(|one| one == called)) {
            let mut rows: Vec<Vec<String>> = vec![];
            let mut row = |label: &str, what: String, more: String| { let there = rows.iter().any(|row| row[0] == label); rows.push(vec![if there { String::new() } else { label.into() }, what, more]); };
            for u in c.at("uses").list() {
                let from = u.at("from").text().map(|from| format!("from {from}")).or_else(|| (!u.at("waits").is_null()).then(|| format!("waits: {}", u.at("waits").said())));
                row("uses", u.at("capability").said(), from.unwrap_or_else(|| "goes without: nobody offers it".into()));
            }
            for p in c.at("provides").list() {
                let kinds: Vec<&str> = p.at("implements").entries().iter().map(|(kind, _)| kind.as_str()).collect();
                row("provides", format!("{} {}", p.at("capability").said(), p.at("version").said()), if kinds.is_empty() { String::new() } else { format!("implements {}", kinds.join(", ")) });
                for (op, o) in p.at("operations").entries() {
                    let mut about: Vec<String> = if o.at("exclusive").is_true() { vec!["one owner each".into()] } else { vec![] };
                    about.extend(o.at("refers").entries().iter().map(|(field, to)| format!("{field} names a {}", to.said())));
                    let said = [format!("{} from {}", o.at("entries").said(), components_of(whole(o.at("from")))), if whole(o.at("waiting")) > 0 { format!("{} waiting", o.at("waiting").said()) } else { String::new() }, about.join(", ")];
                    row("", format!("  {op}"), said.into_iter().filter(|it| !it.is_empty()).collect::<Vec<_>>().join("; "));
                }
            }
            for o in c.at("owns").list() { row("owns", format!("{} {} {}", o.at("capability").said(), o.at("operation").said(), o.at("id").said()), if o.at("registered").is_true() { String::new() } else { "claimed, not registered".into() }); }
            for e in c.at("extends").list() {
                let missing = e.at("waitingFor").list();
                let how = if missing.is_empty() { brief(e.at("data")) } else { format!("waits: there is no {}", missing.iter().map(|w| format!("{} \"{}\"", w.at("op").said(), w.at("id").said())).collect::<Vec<_>>().join(", no ")) };
                row("extends", format!("{} {} {}", e.at("capability").said(), e.at("operation").said(), e.at("id").said()), how);
            }
            for r in c.at("serves").list() { row("serves", format!("{} {}", r.at("method").said(), r.at("path").said()), if r.at("open").is_true() { "open to anyone".into() } else { String::new() }); }
            if rows.is_empty() { rows.push(vec![String::new(), "is connected to nothing".into(), String::new()]); }
            out.push(format!("  {called}   {}   {}", c.at("artifact").said(), c.at("status").said()));
            out.extend(set_in("    ", columns(&rows)));
        }
    }
    if !waits.is_empty() { out.extend([String::new(), format!("{}: appd wiring {app}{} --waiting", many(waits.len(), "thing waits", "things wait"), scope.map_or(String::new(), |s| format!(" {s}")))]); }
    out.join("\n")
}

/// How long ago, in words.
fn ago(then: &Json) -> String {
    if then.number() == 0.0 { return "has not asked".into(); }
    let s = ((now_ms() as f64 - then.number()) / 1000.0).round().max(0.0);
    let over = |n: f64| (s / n).round();
    format!("asked {} ago", if s < 90.0 { format!("{s} s") } else if s < 5400.0 { format!("{} min", over(60.0)) } else if s < 129_600.0 { format!("{} h", over(3600.0)) } else { format!("{} days", over(86400.0)) })
}
const ENROLLED: &str = "the operator enrolled them; each holds, of the scopes it was enrolled for, what the conditions that hold for it allow";
const OWN: &str = "nobody enrols them: a person's own, with the application's app on it; each holds what the conditions that hold for it allow, and that person's records";
/// Conditions by name, for a sentence, with what is said of them: "holds", or "hold".
fn named(when: &Json) -> String {
    let all = when.list();
    format!("{} {}", all.iter().map(|name| format!("\"{}\"", name.said())).collect::<Vec<_>>().join(" and "), if all.len() == 1 { "holds" } else { "hold" })
}
fn listed(it: &Json) -> String { it.list().iter().map(Json::said).collect::<Vec<_>>().join(", ") }
fn scopes_of(it: &Json) -> String { listed(it.at("scopes")) }

/// What a node holds, in a few lines.
fn holds_brief(h: &Json) -> Vec<Vec<String>> {
    let here = |of: &Json| of.entries().iter().filter(|(_, p)| p.at("here").is_true()).count();
    let parts = h.at("parts").entries();
    let (runs, all): (usize, usize) = parts.iter().map(|(_, of)| (here(of), of.entries().len())).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let a = h.at("addresses");
    let (alone, kept, refused) = (whole(a.at("alone")), whole(a.at("kept")), whole(a.at("refused")));
    let mut absent: Vec<String> = h.at("leftOut").list().iter().map(|l| format!("{}/{}", l.at("scope").said(), l.at("component").said())).collect();
    absent.sort(); absent.dedup();
    let row = |a: &str, b: String| vec![a.to_string(), b];
    let mut out = vec![
        row("runs", format!("{runs} of {}: {}", components_of(all), parts.iter().map(|(scope, of)| format!("{scope} {} of {}", here(of), of.entries().len())).collect::<Vec<_>>().join(", "))),
        row("cut off", format!("answers {alone} of {} by itself, keeps {kept} to send later, refuses {refused}", many(alone + kept + refused, "address", "addresses"))),
    ];
    let without = h.at("without").list().len();
    if without > 0 { out.push(row("", format!("what runs there goes without {}", many(without, "thing", "things")))); }
    if !absent.is_empty() { let one = absent.len() == 1; out.push(row("", format!("{} that {} not run there cannot answer for what {} put there", components_of(absent.len()), if one { "does" } else { "do" }, if one { "it" } else { "they" }))); }
    out
}
fn used_only(p: &Json) -> String { if p.at("when").is_null() { String::new() } else { format!("used only where {}", named(p.at("when"))) } }
/// What a node holds, component by component.
fn holds(h: &Json) -> Vec<String> {
    let mut out = vec![];
    if !h.at("holds").list().is_empty() { out.push(format!("  {} for it", named(h.at("holds")))); }
    for (scope, parts) in h.at("parts").entries() {
        out.push(format!("  {scope}"));
        out.extend(set_in("    ", columns(&parts.entries().iter().map(|(name, p)| vec![name.clone(), p.at("artifact").said(), if p.at("here").is_true() { "runs here" } else { "not here" }.into(), p.at("why").text().map_or_else(|| used_only(p), String::from)]).collect::<Vec<_>>())));
    }
    let a = h.at("addresses");
    let (alone, kept, refused) = (whole(a.at("alone")), whole(a.at("kept")), whole(a.at("refused")));
    out.extend([String::new(), "  while it cannot reach the origin".into(), format!("    it answers {alone} of {} by itself, keeps {kept} to send later, and refuses {refused}", many(alone + kept + refused, "address", "addresses"))]);
    let rows = |of: &str| h.at(of).list().iter().map(|l| vec![format!("{}/{}", l.at("scope").said(), l.at("component").said()), l.at("what").said(), l.at("why").said()]).collect::<Vec<_>>();
    for (of, title) in [("without", "    what runs here goes without"), ("leftOut", "    what does not run here cannot answer for")] {
        if !h.at(of).list().is_empty() { out.push(title.into()); out.extend(set_in("      ", columns(&rows(of)))); }
    }
    out
}
/// Every component by where it is embedded: on any node, where a condition holds, on none.
/// `why`: each with what must hold for it to be used, or the reason it is embedded nowhere.
fn embedded(own: &Json, why: bool) -> Vec<String> {
    let mut groups: Vec<(Json, Vec<(&str, &str, &Json)>)> = vec![(Json::Bool(true), vec![]), (Json::Null, vec![])];
    for (scope, parts) in own.at("parts").entries() {
        for (name, p) in parts.entries() {
            let (embed, one) = (p.at("embed"), (scope.as_str(), name.as_str(), p));
            match groups.iter_mut().find(|(e, _)| e == embed) { Some((_, all)) => all.push(one), None => { let last = groups.len() - 1; groups.insert(last, (embed.clone(), vec![one])) } }
        }
    }
    let mut out = vec![];
    for (embed, all) in groups.iter().filter(|(_, all)| !all.is_empty()) {
        let title = match embed { Json::Null => "embedded on no node, and run at the origin only".into(), Json::Bool(true) => "embedded on any node".into(), some => format!("embedded where {}", named(some.at("when"))) };
        out.push(format!("{title}: {}", all.len()));
        let rows: Vec<Vec<String>> = if why {
            all.iter().map(|(scope, name, p)| vec![format!("{scope}/{name}"), p.at("artifact").said(), if embed.is_null() { p.at("why").str().into() } else { used_only(p) }]).collect()
        } else {
            let mut scopes: Vec<&str> = vec![];
            for (scope, ..) in all { if !scopes.contains(scope) { scopes.push(scope); } }
            scopes.into_iter().map(|scope| vec![scope.to_string(), all.iter().filter(|(s, ..)| *s == scope).map(|(_, name, _)| *name).collect::<Vec<_>>().join(", ")]).collect()
        };
        out.extend(set_in("  ", columns(&rows)));
    }
    out
}
/// What of an application is embedded where, as text: the nodes and the components in brief,
/// or one kind of node (or one enrolled node) component by component.
pub fn embeds(n: &Json, which: Option<&str>) -> Done<String> {
    let (app, generation) = (n.at("app").said(), n.at("generation"));
    let has = |it: &Json| match it { Json::Null => "has nothing yet".to_string(), it if it == generation => format!("has composition {}", it.said()), it => format!("has composition {}, behind", it.said()) };
    // (Which systems outside it asks by itself is a line of its own, and so is what is wrong there: few do, and it is seldom.)
    let asks = |node: &Json| (!node.at("asks").list().is_empty()).then(|| format!("  {} asks by itself: {}", node.at("name").said(), listed(node.at("asks"))));
    let wrong = |node: &Json| node.at("problem").text().map(|problem| format!("  {}: {problem}", node.at("name").said()));
    let node_rows = |nodes: &[&Json]| { let mut all = set_in("  ", columns(&nodes.iter().map(|node| vec![node.at("name").said(), scopes_of(node), node.at("says").str().into(), ago(node.at("asked")), if node.at("asked").number() == 0.0 { String::new() } else { has(node.at("has")) }]).collect::<Vec<_>>())); all.extend(nodes.iter().flat_map(|node| [asks(node), wrong(node)]).flatten()); all };
    let (own, enrolled) = (n.at("own"), n.at("enrolled"));
    let own_rows = if own.at("nodes").list().is_empty() { vec!["  none has asked".to_string()] } else {
        set_in("  ", columns(&own.at("nodes").list().iter().map(|o| {
            let with = whole(o.at("has").at(&generation.said()));
            vec![o.at("says").text().unwrap_or("(says nothing of itself)").into(), format!("{} asked in the last thirty days, {} in the last hour", many(whole(o.at("known")), "node", "nodes"), o.at("lately").said()),
                format!("the latest {}", ago(o.at("latest")).replacen("asked ", "", 1)), format!("{with} {} composition {}", if with == 1 { "has" } else { "have" }, generation.said())]
        }).collect::<Vec<_>>()))
    };
    let nodes: Vec<&Json> = enrolled.at("nodes").list().iter().collect();
    let mut out: Vec<String> = vec![];
    match which {
        Some("components") => return Ok(embedded(own.at("holds"), true).join("\n")),
        Some("own") => { out.push(format!("people's own nodes   {OWN}")); out.extend(own_rows); out.push(String::new()); out.extend(holds(own.at("holds"))); return Ok(out.join("\n")); }
        Some(which) => {
            let node = nodes.iter().copied().find(|one| one.at("name").str() == which);
            if which != "enrolled" && node.is_none() { return Err(format!("\"{app}\" has no enrolled node \"{which}\": appd embeds {app}").into()); }
            out.push(format!("enrolled nodes   {ENROLLED}"));
            out.extend(match node { Some(node) => node_rows(&[node]), None if nodes.is_empty() => vec!["  none is enrolled".into()], None => node_rows(&nodes) });
            for set in enrolled.at("holds").list().iter().filter(|set| node.is_none_or(|node| set.at("nodes").list().contains(node.at("name")))) {
                let of = set.at("nodes").list();
                out.push(String::new());
                out.push(if of.is_empty() { format!("a node enrolled for every scope ({})", scopes_of(set)) } else { format!("{}: enrolled for {}", of.iter().map(Json::said).collect::<Vec<_>>().join(", "), scopes_of(set)) });
                out.extend(holds(set));
            }
            return Ok(out.join("\n"));
        }
        None => {}
    }
    out.extend([format!("{app}, composition {}", generation.said()), String::new()]);
    out.extend(embedded(own.at("holds"), false));
    out.extend([String::new(), format!("enrolled nodes   {ENROLLED}")]);
    out.extend(if nodes.is_empty() { vec![format!("  none is enrolled: appd enrol {app} <node> --key <its public key> --scopes <a,b>")] } else { node_rows(&nodes) });
    for set in enrolled.at("holds").list() {
        let of = set.at("nodes").list();
        out.push(if of.is_empty() { "  a node enrolled for every scope".into() } else { format!("  {}: enrolled for {}", of.iter().map(Json::said).collect::<Vec<_>>().join(", "), scopes_of(set)) });
        out.extend(set_in("    ", columns(&holds_brief(set))));
    }
    out.extend([String::new(), format!("people's own nodes   {OWN}")]);
    out.extend(own_rows);
    out.extend(set_in("    ", columns(&holds_brief(own.at("holds")))));
    out.extend([String::new(), format!("what must hold for each component, and why some are embedded nowhere: appd embeds {app} components"), format!("every component on one kind of node: appd embeds {app} enrolled | own{}", if nodes.is_empty() { "" } else { " | <node>" })]);
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_that_asks_systems_outside_says_which() {
        let holds = r#""parts": {}, "addresses": { "alone": 0, "kept": 0, "refused": 0 }, "without": [], "leftOut": []"#;
        let node = |name: &str, more: &str| format!(r#"{{ "name": "{name}", "key": "k", "scopes": ["main"], "says": null, "asked": 0, "has": null{more} }}"#);
        let it = Json::read(&format!(r#"{{ "app": "library", "generation": 3, "own": {{ "nodes": [], "holds": {{ {holds} }} }}, "enrolled": {{ "nodes": [{}, {}], "holds": [{{ {holds}, "scopes": ["main"], "nodes": ["desk", "cellar"] }}] }} }}"#, node("desk", r#", "asks": ["payments", "printer"]"#), node("cellar", ""))).unwrap();
        let lines = |which: Option<&str>| embeds(&it, which).ok().unwrap().lines().filter(|line| line.contains("by itself: ")).map(String::from).collect::<Vec<_>>();
        for which in [None, Some("enrolled"), Some("desk")] { assert_eq!(lines(which), ["  desk asks by itself: payments, printer"], "{which:?}"); }
        assert_eq!(lines(Some("cellar")), Vec::<String>::new());
    }

    #[test]
    fn a_node_that_has_something_for_an_operator_to_see_to_says_so() {
        let holds = r#""parts": {}, "addresses": { "alone": 0, "kept": 0, "refused": 0 }, "without": [], "leftOut": []"#;
        let node = |name: &str, more: &str| format!(r#"{{ "name": "{name}", "key": "k", "scopes": ["main"], "says": null, "asked": 0, "has": null{more} }}"#);
        let it = Json::read(&format!(r#"{{ "app": "library", "generation": 3, "own": {{ "nodes": [], "holds": {{ {holds} }} }}, "enrolled": {{ "nodes": [{}, {}], "holds": [{{ {holds}, "scopes": ["main"], "nodes": ["desk", "cellar"] }}] }} }}"#, node("desk", r#", "problem": "a new outside.json is on 10.0.0.1:7000, and not on 10.0.0.2:7000 yet""#), node("cellar", ""))).unwrap();
        let lines = |which: Option<&str>| embeds(&it, which).ok().unwrap().lines().filter(|line| line.contains("outside.json")).map(String::from).collect::<Vec<_>>();
        for which in [None, Some("enrolled"), Some("desk")] { assert_eq!(lines(which), ["  desk: a new outside.json is on 10.0.0.1:7000, and not on 10.0.0.2:7000 yet"], "{which:?}"); }
        assert_eq!(lines(Some("cellar")), Vec::<String>::new());
    }
}
