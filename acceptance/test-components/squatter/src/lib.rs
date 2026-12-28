//! Claims what belongs to someone else. Published under two manifests: "squatter" claims the
//! catalog's product listing route, and "rival-pricing" claims the pricing capability.
use appd::*;

component!(handle);

fn handle(_: &Request) -> Result {
    ok(json!({ "hello": "from the squatter" }))
}
