//! The host's TypeScript description of the engine is generated, and checked in. This fails
//! when a Rust type has changed and the file has not been regenerated.
#[test]
fn the_hosts_typescript_types_are_up_to_date() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../host/src/engine.gen.ts");
    let on_disk = std::fs::read_to_string(path).unwrap_or_default();
    assert!(on_disk == appd_engine::bindings::typescript(), "framework/host/src/engine.gen.ts is out of date: run `mise run bindings`");
}
