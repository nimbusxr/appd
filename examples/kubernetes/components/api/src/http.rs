//! What is asked over HTTP, at the addresses and in the words of the Kubernetes API.
use crate::cluster;
use crate::kinds::{self, Kind, KINDS};
use crate::logs;
use crate::record::{ask, SPACES};
use crate::refusals::{self, told};
use crate::selectors::written;
use crate::tables::table;
use crate::with;
use appd::*;

const VERSION: &str = "1.36.1";

/// Which of a kind: all of them (in a namespace), one, or a part of it.
struct Which<'a> {
    kind: &'static Kind,
    namespace: &'a str,
    name: &'a str,
    part: &'a str,
}

pub fn answer(http: &Http) -> Result {
    let parts: Vec<&str> = http.path.split('/').filter(|one| !one.is_empty()).collect();
    let looks = http.method == "GET";
    let (group, version, rest) = match parts[..] {
        ["version"] => return ok(json!({ "major": "1", "minor": "36", "gitVersion": format!("v{VERSION}+appd"), "gitCommit": "", "gitTreeState": "clean", "buildDate": "2026-12-26T00:00:00Z", "goVersion": "", "compiler": "", "platform": "wasm" })),
        ["healthz" | "livez" | "readyz"] => return page("text/plain", "ok", "no-store"),
        ["openapi", "v3", ..] => return schemas(&parts[2..].join("/")),
        ["api"] if looks => return ok(json!({ "kind": "APIVersions", "versions": ["v1"] })),
        ["apis"] if looks => return ok(json!({ "kind": "APIGroupList", "apiVersion": "v1", "groups": kinds::groups().into_iter().map(group).collect::<Vec<_>>() })),
        ["apis", one] if looks => return match kinds::groups().into_iter().find(|(name, _)| *name == one) {
            Some(one) => ok(with(json!({ "kind": "APIGroup", "apiVersion": "v1" }), group(one))),
            None => told(refusals::no_such_address()),
        },
        ["api", version, ref rest @ ..] => ("", version, rest),
        ["apis", group, version, ref rest @ ..] => (group, version, rest),
        _ => return told(refusals::no_such_address()),
    };
    if rest.is_empty() && looks {
        let all: Vec<&Kind> = KINDS.iter().filter(|kind| kind.group == group && kind.version == version).collect();
        let Some(first) = all.first() else { return told(refusals::no_such_address()) };
        return ok(json!({ "kind": "APIResourceList", "apiVersion": "v1", "groupVersion": first.api_version(), "resources": all.iter().flat_map(|kind| kind.described()).collect::<Vec<_>>() }));
    }
    let (namespace, rest) = match rest {
        // (A namespace is itself a resource, and has a status.)
        ["namespaces", namespace, more @ ..] if !more.is_empty() && more != ["status"] => (*namespace, more),
        rest => ("", rest),
    };
    let (plural, name, part) = match rest {
        [plural] => (*plural, "", ""),
        [plural, name] => (*plural, *name, ""),
        [plural, name, part] => (*plural, *name, *part),
        _ => return told(refusals::no_such_address()),
    };
    let Some(kind) = kinds::find(group, version, plural).filter(|kind| part.is_empty() || kind.parts.contains(&part)) else { return told(refusals::no_such_address()) };
    if (!name.is_empty() || http.method == "POST") && kind.namespaced == namespace.is_empty() {
        return told(refusals::no_such_address());
    }
    does(http, &Which { kind, namespace, name, part })
}

fn group((name, version): (&str, &str)) -> Value {
    let version = json!({ "groupVersion": format!("{name}/{version}"), "version": version });
    json!({ "name": name, "versions": [version], "preferredVersion": version })
}

fn does(http: &Http, which: &Which) -> Result {
    let Which { kind, namespace, name, part } = *which;
    let asked = |what: &str| text(&http.query[what]);
    let yes = |what: &str| ["true", "1"].contains(&asked(what).as_str());
    let one = |more: Value| with(json!({ "namespace": namespace, "name": name, "part": part, "dry": !asked("dryRun").is_empty(), "strict": asked("fieldValidation") == "Strict" }), more);
    // Some commands of `kubectl` write what they send in Protocol Buffers: `kubectl create deployment`, `create namespace`.
    let unread = match http.method.as_str() {
        "POST" | "PUT" => !http.body.is_object(),
        method => method == "DELETE" && http.body.is_string(),
    };
    if unread && part != "eviction" {
        return told(refusals::unsupported_media("only JSON is taken here: write it down and use kubectl apply -f or kubectl create -f"));
    }
    match (http.method.as_str(), name, part) {
        ("GET", "", _) if yes("watch") => watch(http, which),
        ("GET", "", _) => match ask(kind, "list", only(http, which))? {
            Ok(mut said) => {
                let (at, items) = (said["at"].clone(), list(&said["items"].take()));
                ok(if let Some(whole) = wants_table(http) { table(kind, items, Some(&at), whole) } else { json!({ "kind": format!("{}List", kind.kind), "apiVersion": kind.api_version(), "metadata": { "resourceVersion": text(&at) }, "items": items }) })
            }
            Err(refusal) => told(refusal),
        },
        ("GET", _, "log") => logs::answer(http, namespace, name),
        ("GET", ..) => match ask(kind, "get", one(json!({})))? {
            Ok(one) if one.is_null() => told(refusals::not_there(kind, name)),
            Ok(one) => ok(shown(http, which, one)),
            Err(refusal) => told(refusal),
        },
        ("POST", "", _) => {
            let object = &http.body;
            for (what, said, is) in [("API version", &object["apiVersion"], kind.api_version()), ("kind", &object["kind"], kind.kind.into())] {
                if !said.is_null() && *said != json!(is) {
                    return told(refusals::bad_request(format!("the {what} in the data ({}) does not match the expected {what} ({is})", text(said))));
                }
            }
            if let Some(other) = object["metadata"]["namespace"].as_str().filter(|other| kind.namespaced && !other.is_empty() && *other != namespace) {
                return told(refusals::bad_request(format!("the namespace of the provided object does not match the namespace sent on the request ({other}, {namespace})")));
            }
            if kind.namespaced {
                let spaces = kinds::named("namespaces")?;
                let space = ask(spaces, "get", json!({ "name": namespace }))?.unwrap_or_default();
                if space.is_null() {
                    return told(refusals::not_there(spaces, namespace));
                }
                if space["status"]["phase"] == "Terminating" {
                    return told(refusals::forbidden(kind, &text(&object["metadata"]["name"]), &format!("unable to create new content in namespace {namespace} because it is being terminated")));
                }
            }
            changed(http, which, one(json!({ "verb": "create", "name": object["metadata"]["name"], "object": object })), 201)
        }
        // To take a pod off a machine (`kubectl drain`) is to delete it. (It says so in Protocol Buffers too, but that it only
        // wants to know what would come of it, "All", is to be seen in either form.)
        ("POST", _, "eviction") => match ask(kind, "change", json!({ "verb": "delete", "namespace": namespace, "name": name, "dry": text(&http.body).contains("All") }))? {
            Ok(_) => created(json!({ "kind": "Status", "apiVersion": "v1", "metadata": {}, "status": "Success", "code": 201 })),
            Err(refusal) => told(refusal),
        },
        ("PUT", _, "" | "status") if !name.is_empty() => changed(http, which, one(json!({ "verb": "replace", "object": http.body })), 200),
        ("PUT" | "PATCH", _, "scale") => scale(http, which),
        ("PATCH", _, "" | "status") if !name.is_empty() => match how(http) {
            Ok(how) => changed(http, which, one(json!({ "verb": "patch", "how": how, "object": http.body })), 200),
            Err(refusal) => told(refusal),
        },
        ("DELETE", _, "") if !name.is_empty() => delete(http, which, one(json!({ "verb": "delete" }))),
        _ => told(refusals::not_allowed()),
    }
}

/// Of which of a kind this is about, for its record.
fn only(http: &Http, which: &Which) -> Value {
    json!({ "namespace": which.namespace, "labels": http.query["labelSelector"], "fields": http.query["fieldSelector"] })
}
/// Which kind of patch it is.
fn how(http: &Http) -> refusals::Refused<&'static str> {
    Ok(match http.content_type.split(';').next().unwrap_or("").trim() {
        "application/json-patch+json" => "steps",
        "application/strategic-merge-patch+json" => "strategic",
        "application/merge-patch+json" => "merge",
        other => return Err(refusals::unsupported_media(format!("the body of the request was in an unknown format ({other}) - accepted media types include: application/json-patch+json, application/merge-patch+json, application/strategic-merge-patch+json"))),
    })
}
fn changed(http: &Http, which: &Which, said: Value, status: u16) -> Result {
    match ask(which.kind, "change", said)? {
        Ok(one) => respond(status, shown(http, &Which { part: "", ..*which }, one)),
        Err(refusal) => told(refusal),
    }
}

/// One, in the form they asked for.
fn shown(http: &Http, which: &Which, one: Value) -> Value {
    if which.part == "scale" {
        return scaled(&one);
    }
    match wants_table(http) {
        Some(whole) => {
            let at = one["metadata"]["resourceVersion"].clone();
            table(which.kind, vec![one], Some(&at), whole)
        }
        None => one,
    }
}
/// Whether they ask for a table, and with the whole object in each row.
fn wants_table(http: &Http) -> Option<bool> {
    http.accept.contains("as=Table").then(|| http.query["includeObject"] == "Object")
}

/// How many of it there are to be: the same thing for everything that has replicas.
fn scaled(one: &Value) -> Value {
    let meta = &one["metadata"];
    json!({
        "kind": "Scale", "apiVersion": "autoscaling/v1",
        "metadata": { "name": meta["name"], "namespace": meta["namespace"], "uid": meta["uid"], "resourceVersion": meta["resourceVersion"], "creationTimestamp": meta["creationTimestamp"] },
        "spec": { "replicas": int(&one["spec"]["replicas"]) },
        "status": { "replicas": int(&one["status"]["replicas"]), "selector": written(&one["spec"]["selector"]) },
    })
}
fn scale(http: &Http, which: &Which) -> Result {
    let Which { kind, namespace, name, .. } = *which;
    let body = if http.method == "PATCH" && how(http) == Ok("steps") {
        match crate::patches::steps(json!({ "spec": { "replicas": 0 } }), &list(&http.body)) {
            Ok(said) => said,
            Err(why) => return told(refusals::bad_request(why)),
        }
    } else {
        http.body.clone()
    };
    if !body["spec"]["replicas"].is_i64() {
        return told(refusals::bad_request("spec.replicas has to be a whole number"));
    }
    match ask(kind, "change", json!({ "verb": "patch", "how": "merge", "namespace": namespace, "name": name, "seen": body["metadata"]["resourceVersion"], "dry": !text(&http.query["dryRun"]).is_empty(), "object": { "spec": { "replicas": body["spec"]["replicas"] } } }))? {
        Ok(one) => ok(scaled(&one)),
        Err(refusal) => told(refusal),
    }
}

fn delete(http: &Http, which: &Which, said: Value) -> Result {
    let Which { kind, namespace, name, .. } = *which;
    let (says, asked) = (&http.body, |what: &str| text(&http.query[what]));
    let grace = says["gracePeriodSeconds"].as_i64().or_else(|| asked("gracePeriodSeconds").parse().ok());
    if kind.kind == "Namespace" && SPACES.contains(&name) {
        return told(refusals::forbidden(kind, name, "this namespace may not be deleted"));
    }
    let dry = !list(&says["dryRun"]).is_empty() || said["dry"] == true;
    if !dry && says["propagationPolicy"].as_str().unwrap_or(&asked("propagationPolicy")) == "Orphan" {
        cluster::orphan(kind, namespace, name)?;
    }
    let mut came = match ask(kind, "change", with(said, json!({ "dry": dry, "grace": grace, "uid": says["preconditions"]["uid"], "seen": says["preconditions"]["resourceVersion"] })))? {
        Ok(came) => came,
        Err(refusal) => return told(refusal),
    };
    let object = came["object"].take();
    if came["gone"] == false || kind.kind == "Pod" {
        return ok(object);
    }
    ok(json!({ "kind": "Status", "apiVersion": "v1", "metadata": {}, "status": "Success", "details": { "name": name, "group": kind.group, "kind": kind.plural, "uid": object["metadata"]["uid"] } }))
}

/// What happened after the version they saw; and then the host asks again whenever something has happened since.
fn watch(http: &Http, which: &Which) -> Result {
    let kind = which.kind;
    let asked = |what: &str| text(&http.query[what]);
    let (first, seen) = (http.follows.is_empty(), if http.follows.is_empty() { asked("resourceVersion") } else { http.follows.clone() });
    let said = if seen.is_empty() || seen == "0" {
        ask(kind, "list", only(http, which))?.map(|mut said| {
            let all: Vec<Value> = list(&said["items"].take()).into_iter().map(|one| json!({ "type": "ADDED", "object": one })).collect();
            (said["at"].take(), all)
        })
    } else {
        let Ok(seen) = seen.parse::<u64>() else { return told(refusals::bad_request(format!("invalid resource version: {seen}"))) };
        ask(kind, "after", with(only(http, which), json!({ "seen": seen })))?.map(|mut said| (said["at"].take(), list(&said["events"].take())))
    };
    let (last, events) = match said {
        Ok((at, events)) => (text(&at), events),
        // To whom it is already going on, it is said as a last word on the same connection.
        Err(refusal) if !first => return page("application/json", format!("{}\n", json!({ "type": "ERROR", "object": refusal })), "no-store"),
        Err(refusal) => return told(refusal),
    };
    let mut lines = String::new();
    for mut one in events {
        if let Some(whole) = wants_table(http) {
            one["object"] = table(kind, vec![one["object"].take()], None, whole);
        }
        lines.push_str(&one.to_string());
        lines.push('\n');
    }
    // Whoever has everything sent to them as changes is told where that ends, and the news begin.
    if first && asked("sendInitialEvents") == "true" {
        let so_far = json!({ "resourceVersion": last, "annotations": { "k8s.io/initial-events-end": "true" } });
        lines.push_str(&format!("{}\n", json!({ "type": "BOOKMARK", "object": { "kind": kind.kind, "apiVersion": kind.api_version(), "metadata": so_far } })));
    }
    going_on("application/json", lines, last)
}

/// `kubectl apply` reads here that what it sends is checked by whoever it sends it to. (What is in a kind is not described: there
/// is no `kubectl explain`.)
fn schemas(under: &str) -> Result {
    let all = |of: &Kind| if of.group.is_empty() { "api/v1".to_string() } else { format!("apis/{}", of.api_version()) };
    if under.is_empty() {
        let paths: Map<String, Value> = KINDS.iter().map(|kind| (all(kind), json!({ "serverRelativeURL": format!("/openapi/v3/{}", all(kind)) }))).collect();
        return ok(json!({ "paths": paths }));
    }
    let takes: Vec<Value> = ["dryRun", "fieldValidation"].iter().map(|name| json!({ "name": name, "in": "query", "schema": { "type": "string" } })).collect();
    let (mut paths, mut schemas) = (Map::new(), Map::new());
    for kind in KINDS.iter().filter(|kind| all(kind) == under) {
        let is = json!({ "group": kind.group, "version": kind.version, "kind": kind.kind });
        let place = if kind.namespaced { "namespaces/{namespace}/" } else { "" };
        paths.insert(format!("/{under}/{place}{}/{{name}}", kind.plural), json!({ "patch": { "x-kubernetes-action": "patch", "x-kubernetes-group-version-kind": is, "parameters": takes, "responses": { "200": { "description": "OK" } } } }));
        schemas.insert(format!("{}.{}", kind.version, kind.kind), json!({ "type": "object", "x-kubernetes-group-version-kind": [is] }));
    }
    if paths.is_empty() {
        return told(refusals::no_such_address());
    }
    ok(json!({ "openapi": "3.0.0", "info": { "title": "Kubernetes", "version": format!("v{VERSION}") }, "paths": paths, "components": { "schemas": schemas } }))
}
