//! The Kubernetes API, as far as `kubectl` and the controllers beside this component need it: `kubectl` is not told that it
//! talks to anything else.
//!
//!   http.rs       what is asked over HTTP: which resources there are, one of them, a list, what happens to them
//!   cluster.rs    what the controllers ask, and that they hear of every change
//!   record.rs     the record of all resources of a kind: every change is decided there, in one order
//!   kinds.rs      which kinds there are, and what can be asked of each
//!   shapes.rs     what is in one: what may be said, what is filled in, and what is refused
//!   patches.rs    the three kinds of patch
//!   selectors.rs  labels and fields to select by
//!   tables.rs     what `kubectl get` prints
//!   logs.rs       what the containers say
//!   refusals.rs   how a refusal is said
use appd::*;

mod cluster;
use kubernetes::dates;
mod http;
mod kinds;
mod logs;
mod patches;
mod record;
mod refusals;
mod selectors;
mod shapes;
mod tables;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Api", _) => http::answer(&r.http()),
        ("Logs", _) => logs::take(&r.http()),
        ("Cluster", method) => cluster::asked(method, r),
        ("Tell", _) => cluster::tell(&text(&r.arg(0)["id"])),
        ("entity:resource" | "entity:events", method) => record::does(&r.id, method, r.arg(0)),
        ("entity:log", method) => logs::does(method, r.arg(0)),
        _ => unknown(r),
    }
}

/// Both in one: what is said of something, and what is said of it besides. (Not a patch: a null in it is something said.)
fn with(mut said: Value, more: Value) -> Value {
    if let (Value::Object(all), Value::Object(more)) = (&mut said, more) {
        all.extend(more);
    }
    said
}

/// What is under a path in an object: "spec.nodeName". Null where there is nothing.
fn at<'a>(object: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(object, |at, name| &at[name])
}
