//! Puts into the program what it carries, as `framework/cli/build.mjs` left it in `dist/`: the host that workerd runs, the
//! components every application may begin with (framework/defaults), and what a component or a web app is given when it is built.
//! Where that was never made, the program is built all the same and has nothing: it says so when it is needed.
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..").canonicalize().unwrap();
    let mut out = String::new();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut whole = true;
    let mut embed = |path: PathBuf| -> Option<String> {
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(&path).ok()?;
        for b in &bytes {
            hash = (hash ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
        Some(format!("include_bytes!({:?})", path.display().to_string()))
    };

    // As they lie in the repository: what workerd is started with names the two others by where they are from it.
    out += "pub const HOST: &[(&str, &[u8])] = &[\n";
    for file in ["framework/host/workerd.capnp", "framework/host/own/own.capnp", "dist/host.js", "dist/core.wasm"] {
        match embed(root.join(file)) {
            Some(bytes) => writeln!(out, "    ({file:?}, {bytes}),").unwrap(),
            None => whole = false,
        }
    }
    out += "];\n";
    // Each as it is published: what its manifest says, and its module.
    out += "pub const DEFAULTS: &[(&[u8], &[u8])] = &[\n";
    let defaults = root.join("dist/defaults");
    println!("cargo:rerun-if-changed={}", defaults.display());
    let mut manifests: Vec<PathBuf> = fs::read_dir(&defaults).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    manifests.sort();
    whole &= !manifests.is_empty();
    for manifest in manifests {
        match (embed(manifest.clone()), embed(manifest.with_extension("wasm"))) {
            (Some(said), Some(module)) => writeln!(out, "    ({said}, {module}),").unwrap(),
            _ => whole = false,
        }
    }
    out += "];\n";
    for (name, file) in [("ADAPTER", "dist/adapter.wasm"), ("NODE", "dist/node.wasm"), ("WORKER", "dist/worker.js")] {
        let bytes = embed(root.join(file)).unwrap_or_else(|| { whole = false; "&[]".into() });
        writeln!(out, "pub const {name}: &[u8] = {bytes};").unwrap();
    }
    writeln!(out, "pub const WHOLE: bool = {whole};\npub const FINGERPRINT: &str = \"{hash:016x}\";").unwrap();

    // What it calls itself: the release's name, where one is made; otherwise that it is none.
    println!("cargo:rerun-if-env-changed=APPD_VERSION");
    writeln!(out, "pub const VERSION: &str = {:?};", std::env::var("APPD_VERSION").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "dev".into())).unwrap();
    let lock = root.join("package-lock.json");
    println!("cargo:rerun-if-changed={}", lock.display());
    let said = fs::read_to_string(lock).unwrap_or_default();
    let workerd = said.split("\"node_modules/workerd\"").nth(1).and_then(|it| it.split("\"version\": \"").nth(1)).and_then(|it| it.split('"').next()).unwrap_or("");
    writeln!(out, "pub const WORKERD: &str = {workerd:?};").unwrap();

    let to = Path::new(&std::env::var("OUT_DIR").unwrap()).join("carried.rs");
    fs::write(to, out).unwrap();
}
