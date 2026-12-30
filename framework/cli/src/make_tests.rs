//! What holds of several components that are built at once. A workspace of a few crates that use nothing, in a folder that goes
//! afterwards. (It needs cargo.)
use crate::json::Json;
use crate::make::{build, not_built, Told};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

const WORDS: &str = "\n[dependencies]\nwords = { path = \"../words\" }\n";
const FULL: &str = "pub fn many() -> i32 { if cfg!(feature = \"many\") { 1 } else { 0 } }\n";
fn save(name: &str, text: &str) {
    if let Some(at) = PathBuf::from(name).parent() { fs::create_dir_all(at).unwrap(); }
    fs::write(name, text).unwrap();
}
/// A component whose one function says a number. `uses`: what its Cargo.toml has besides.
fn component(name: &str, says: &str, uses: &str) {
    save(&format!("{name}/Cargo.toml"), &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n{uses}"));
    save(&format!("{name}/src/lib.rs"), &format!("#[no_mangle]\npub extern \"C\" fn says() -> i32 {{\n    {says}\n}}\n"));
    save(&format!("{name}/component.json"), &format!("{{ \"name\": \"{name}\", \"version\": \"1.0.0\" }}"));
}
fn says(module: &[u8]) -> i32 {
    let engine = wasmtime::Engine::default();
    let mut store = wasmtime::Store::new(&engine, ());
    let it = wasmtime::Instance::new(&mut store, &wasmtime::Module::new(&engine, module).unwrap(), &[]).unwrap();
    it.get_typed_func::<(), i32>(&mut store, "says").unwrap().call(&mut store, ()).unwrap()
}
#[derive(Debug, Default)]
struct Built { says: Vec<(String, i32)>, wrong: Vec<String>, said: String, left: Vec<usize>, modules: Vec<Vec<u8>> }
/// Builds these: what each says, by its name and version, and why the others were not built; and what was told meanwhile.
fn built(dirs: &[&str]) -> Built {
    let heard = Mutex::new((String::new(), vec![]));
    let dirs: Vec<PathBuf> = dirs.iter().map(PathBuf::from).collect();
    let (all, failed) = build(&dirs, false, &|told| match told { Told::Text(text) => heard.lock().unwrap().0 += text, Told::Left(left) => heard.lock().unwrap().1.push(left) }).unwrap();
    let modules: Vec<Vec<u8>> = all.iter().map(|one| fs::read(&one.file).unwrap()).collect();
    let (said, left) = heard.into_inner().unwrap();
    Built { says: all.iter().zip(&modules).map(|(one, module)| (format!("{}@{}", one.name, one.version), says(module))).collect(), wrong: not_built(&failed), said, left, modules }
}
fn are(all: &[(&str, i32)]) -> Vec<(String, i32)> { all.iter().map(|(name, n)| (name.to_string(), *n)).collect() }

/// (One after the other, in one test: they are about one folder, and this program is in it.)
#[test]
fn several_that_are_built_at_once() {
    let at = std::env::temp_dir().join(format!("appd-build-{}", std::process::id()));
    fs::create_dir_all(&at).unwrap();
    std::env::set_current_dir(fs::canonicalize(&at).unwrap()).unwrap();
    save("Cargo.toml", "[workspace]\nresolver = \"2\"\nmembers = [\"words\", \"books\", \"loans\", \"holds\", \"cards\"]\n");
    save("words/Cargo.toml", "[package]\nname = \"words\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[features]\nmany = []\n");
    save("words/src/lib.rs", FULL);
    component("books", "words::many()", WORDS);
    component("loans", "10 + words::many()", "\n[dependencies]\nwords = { path = \"../words\", features = [\"many\"] }\n");
    component("holds", "20 + words::many()", WORDS);
    component("cards", "if cfg!(feature = \"new\") { 31 } else { 30 }", "\n[features]\nnew = []\n");
    save("cards/component.new.json", r#"{ "name": "cards", "version": "2.0.0", "build": { "features": ["new"] } }"#);

    each_is_what_it_is_when_it_is_built_alone();
    a_further_version_is_built_from_the_same_code();
    one_that_does_not_compile_keeps_no_other_from_being_built();
    what_is_wrong_with_something_that_several_use_is_said_once();
    one_that_is_no_member_of_the_workspace_is_told_so();
    a_workspace_that_cannot_be_read_is_said_once();
    the_first_thing_that_is_wrong_is_said_in_a_line_with_its_place();

    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    fs::remove_dir_all(&at).unwrap();
}
/// (Cargo gives what several use the features that any of them asks for: all that ask for others would say so.)
fn each_is_what_it_is_when_it_is_built_alone() {
    assert_eq!(built(&["books", "loans", "holds"]).says, are(&[("books@1.0.0", 0), ("loans@1.0.0", 11), ("holds@1.0.0", 20)]));
    let all = ["books", "loans", "holds", "cards"];
    let together = built(&all).modules;
    let alone: Vec<Vec<u8>> = all.iter().flat_map(|dir| built(&[dir]).modules).collect();
    assert!(together.len() == 5 && together == alone);
}
fn a_further_version_is_built_from_the_same_code() {
    let it = built(&["cards", "books"]);
    assert_eq!((it.says, it.left), (are(&[("cards@1.0.0", 30), ("cards@2.0.0", 31), ("books@1.0.0", 0)]), vec![1, 0]));
}
fn one_that_does_not_compile_keeps_no_other_from_being_built() {
    component("holds", "20 + words::few()", WORDS);
    let first = built(&["books", "holds", "loans"]);
    assert_eq!(first.says, are(&[("books@1.0.0", 0), ("loans@1.0.0", 11)]));
    assert_eq!(first.wrong, ["holds was not built: cannot find function `few` in crate `words` (holds/src/lib.rs:3:17)"]);
    assert!(first.said.contains("20 + words::few()"));
    // What the compiler wrote is there once. That it is still so is said each time.
    let again = built(&["holds"]);
    assert_eq!((again.wrong, again.said.as_str()), (first.wrong, ""));
    component("holds", "20 + words::many()", WORDS);
    assert!(built(&["holds"]).wrong.is_empty());
}
fn what_is_wrong_with_something_that_several_use_is_said_once() {
    save("words/src/lib.rs", "pub fn many() -> i32 { none }\n");
    let it = built(&["books", "holds", "cards"]);
    save("words/src/lib.rs", FULL);
    assert_eq!(it.says, are(&[("cards@1.0.0", 30), ("cards@2.0.0", 31)]));
    assert_eq!(it.wrong, ["books and holds were not built: cannot find value `none` in this scope (words/src/lib.rs:1:24)"]);
    assert_eq!(it.said.matches("error[").count(), 1);
}
fn one_that_is_no_member_of_the_workspace_is_told_so() {
    component("notes", "40", WORDS);
    let it = built(&["books", "notes", "holds"]);
    assert_eq!(it.says, are(&[("books@1.0.0", 0), ("holds@1.0.0", 20)]));
    assert!(it.wrong.join("\n").starts_with("notes was not built: current package believes it's in a workspace when it's not"), "{:?}", it.wrong);
}
fn a_workspace_that_cannot_be_read_is_said_once() {
    save("Cargo.toml", "[workspace]\nresolver = \"2\"\nmembers = [\"words\", \"books\", \"loans\", \"holds\", \"cards\", \"fees\"]\n");
    save("fees/Cargo.toml", "[package]\nname = \"fees\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n");
    let it = built(&["books", "loans", "holds"]);
    assert_eq!((it.says, it.wrong), (vec![], vec!["books, loans and holds were not built: can't find library `fees`, rename file to `src/lib.rs` or specify lib.path (fees/Cargo.toml)".to_string()]));
    component("fees", "50", "");
    assert_eq!(built(&["books", "fees"]).says, are(&[("books@1.0.0", 0), ("fees@1.0.0", 50)]));
}
/// (As these compilers write it.)
fn the_first_thing_that_is_wrong_is_said_in_a_line_with_its_place() {
    let kotlin = format!("e: file://{}/notes/src/Main.kt:5:3 Unresolved reference 'x'.\n\nFAILURE: Build failed with an exception.\n", std::env::current_dir().unwrap().display());
    for (text, wrong) in [
        ("# notes\n./main.go:4:2: declared and not used: x\n", "declared and not used: x (notes/main.go:4:2)"),
        (&kotlin, "Unresolved reference 'x'. (notes/src/Main.kt:5:3)"),
        ("main.c:1:5: warning: unused variable 'y'\nmain.c:3:25: error: use of undeclared identifier 'x'\n", "use of undeclared identifier 'x' (notes/main.c:3:25)"),
        ("✘ [ERROR] Expected \";\" but found \"b\"\n\n    app.tsx:1:8:\n      1 │ const a b = 1;\n", "Expected \";\" but found \"b\" (notes/app.tsx:1:8)"),
        ("app.tsx(1,9): error TS1005: ',' expected.\n", "',' expected. (notes/app.tsx:1:9)"),
        ("\x1b[31merror\x1b[0m: it is red\n", "it is red"),
        ("it is a Tuesday\n", "it is a Tuesday"),
        ("", "sh ended with 3"),
    ] {
        save("notes/said.txt", text);
        save("notes/component.json", &Json::read(r#"{ "name": "notes", "version": "1.0.0", "build": { "command": "cat said.txt >&2; exit 3" } }"#).unwrap().to_string());
        assert_eq!(built(&["notes"]).wrong, [format!("notes was not built: {wrong}")]);
    }
}
