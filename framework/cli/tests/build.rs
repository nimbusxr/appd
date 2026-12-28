//! What holds of components that have the same name and are in different folders, which `appd` builds in one place. The command is run
//! as somebody runs it, in a folder that goes afterwards. (It needs cargo.)
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

/// Where what cargo makes of a crate lies: each in a folder of its own, or, up to some version of cargo, the modules of all in one. It
/// can still be asked for the second. (A cargo that knows that word no more does the first twice.)
const OLDER: (&str, &str) = ("__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT", "1");
const BOTH: [&[(&str, &str)]; 2] = [&[], &[OLDER]];

struct Folder(PathBuf);
impl Drop for Folder { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Folder {
    fn new() -> Folder {
        static NO: AtomicUsize = AtomicUsize::new(0);
        let at = std::env::temp_dir().join(format!("appd-twins-{}-{}", std::process::id(), NO.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&at).unwrap();
        Folder(fs::canonicalize(at).unwrap())
    }
    fn save(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    fn library(&self, at: &str, says: &str) { self.save(&format!("{at}/src/lib.rs"), &format!("pub fn many() -> i32 {{ {says} }}\n")); }
    /// A crate that others use, whose one function says a number.
    fn pieces(&self, at: &str, says: &str) {
        self.save(&format!("{at}/Cargo.toml"), "[package]\nname = \"pieces\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        self.library(at, says);
    }
    /// The component `loans`, whose one function says a number. `more`: what its Cargo.toml has besides.
    fn loans(&self, at: &str, says: &str, more: &str) {
        self.save(&format!("{at}/Cargo.toml"), &format!("[package]\nname = \"loans\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n{more}"));
        self.save(&format!("{at}/component.json"), r#"{ "name": "loans", "version": "1.0.0" }"#);
        self.save(&format!("{at}/src/lib.rs"), &format!("#[no_mangle]\npub extern \"C\" fn says() -> i32 {{\n    {says}\n}}\n"));
    }
    /// Everything in a folder is as if it had been written an hour ago.
    fn old(&self, at: &str) {
        fn each(at: &Path, then: SystemTime) {
            for one in fs::read_dir(at).unwrap().flatten() {
                if one.path().is_dir() { each(&one.path(), then) } else { fs::File::options().write(true).open(one.path()).unwrap().set_modified(then).unwrap() }
            }
        }
        each(&self.0.join(at), SystemTime::now() - Duration::from_secs(3600));
    }
    /// The same folder once more, with the times that its files have.
    fn copy(&self, from: &str, to: &str) { assert!(Command::new("cp").args(["-Rp", from, to]).current_dir(&self.0).status().unwrap().success()); }
    fn appd(&self, args: &[&str], with: &[(&str, &str)]) -> (bool, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut it = Command::new(env!("CARGO_BIN_EXE_appd"));
        for name in ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", OLDER.0] { it.env_remove(name); }
        let said = it.args(args).current_dir(&self.0).stdin(Stdio::null()).env("APPD_CHECKOUT", fs::canonicalize(root).unwrap()).envs(with.iter().copied()).output().unwrap();
        (said.status.success(), String::from_utf8_lossy(&[said.stdout, said.stderr].concat()).into())
    }
    /// Builds what is in a folder: its module, and what that says.
    fn module(&self, at: &str, with: &[(&str, &str)]) -> Vec<u8> {
        let (well, said) = self.appd(&["build", at], with);
        assert!(well, "{said}");
        fs::read(self.0.join(".appd/artifacts/loans-1.0.0.wasm")).unwrap()
    }
    fn says(&self, at: &str, with: &[(&str, &str)]) -> i32 {
        let engine = wasmtime::Engine::default();
        let mut store = wasmtime::Store::new(&engine, ());
        let it = wasmtime::Instance::new(&mut store, &wasmtime::Module::new(&engine, self.module(at, with)).unwrap(), &[]).unwrap();
        it.get_typed_func::<(), i32>(&mut store, "says").unwrap().call(&mut store, ()).unwrap()
    }
}
const PIECES: &str = "\n[dependencies]\npieces = { path = \"../pieces\" }\n";
const BELOW: &str = "\n[dependencies]\npieces = { path = \"pieces\" }\n";
const BOTH_OF_THEM: &str = "[workspace]\nresolver = \"2\"\nmembers = [\"loans\", \"pieces\"]\n";

#[test]
fn a_copy_with_a_line_changed_is_another_component() {
    for with in BOTH {
        let it = Folder::new();
        it.loans("one/loans", "1", "");
        it.old("one");
        assert_eq!(it.says("one/loans", with), 1);
        it.copy("one", "two");
        it.loans("two/loans", "2", "");
        assert_eq!(it.says("two/loans", with), 2);
        // Its files are older than what was built last, of the other.
        assert_eq!(it.says("one/loans", with), 1);
        assert_eq!(it.says("two/loans", with), 2);
        // And one whose files were older from the beginning.
        it.copy("one", "three");
        it.loans("three/loans", "3", "");
        it.old("three");
        assert_eq!(it.says("three/loans", with), 3);
    }
}
#[test]
fn so_is_one_that_uses_a_crate_of_its_workspace() {
    for with in BOTH {
        let it = Folder::new();
        it.save("one/Cargo.toml", BOTH_OF_THEM);
        it.loans("one/loans", "10 + pieces::many()", PIECES);
        it.pieces("one/pieces", "1");
        it.old("one");
        assert_eq!(it.says("one/loans", with), 11);
        it.copy("one", "two");
        it.library("two/pieces", "2");
        assert_eq!(it.says("two/loans", with), 12);
        assert_eq!(it.says("one/loans", with), 11);
        it.copy("one", "three");
        it.library("three/pieces", "3");
        it.old("three");
        assert_eq!(it.says("three/loans", with), 13);
    }
}
/// (Cargo does not count these crates as the workspace's own.)
#[test]
fn so_is_one_that_is_in_no_workspace_and_has_a_crate_below_it() {
    for with in BOTH {
        let it = Folder::new();
        for (at, says) in [("one", "1"), ("two", "2")] {
            it.loans(&format!("{at}/loans"), "10 + pieces::many()", BELOW);
            it.pieces(&format!("{at}/loans/pieces"), says);
            it.old(at);
        }
        assert_eq!((it.says("one/loans", with), it.says("two/loans", with), it.says("one/loans", with)), (11, 12, 11));
    }
}
#[test]
fn so_is_one_that_a_workspace_leaves_out() {
    for with in BOTH {
        let it = Folder::new();
        it.save("Cargo.toml", "[workspace]\nresolver = \"2\"\nmembers = [\"pieces\"]\nexclude = [\n    \"one\", # the first\n    \"two/\",\n]\n");
        it.pieces("pieces", "0");
        for (at, says) in [("one", "1"), ("two", "2")] {
            it.loans(&format!("{at}/loans"), says, "");
            it.old(at);
        }
        assert_eq!((it.says("one/loans", with), it.says("two/loans", with), it.says("one/loans", with)), (1, 2, 1));
    }
}
#[test]
fn one_that_uses_a_crate_which_its_workspace_leaves_out() {
    for with in BOTH {
        let it = Folder::new();
        for (at, says) in [("one", "1"), ("two", "2")] {
            it.save(&format!("{at}/Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"loans\"]\nexclude = [\"pieces\"]\n");
            it.loans(&format!("{at}/loans"), "10 + pieces::many()", PIECES);
            it.pieces(&format!("{at}/pieces"), says);
            it.old(at);
        }
        assert_eq!((it.says("one/loans", with), it.says("two/loans", with), it.says("one/loans", with)), (11, 12, 11));
    }
}
/// (A version is published once: somebody else, or a machine that has this in another folder, has to come to the same.)
#[test]
fn the_same_code_is_the_same_module_in_whatever_folder() {
    let (it, elsewhere) = (Folder::new(), Folder::new());
    for at in [&it, &elsewhere] {
        at.save("one/Cargo.toml", BOTH_OF_THEM);
        at.loans("one/loans", "10 + pieces::many()", PIECES);
        at.pieces("one/pieces", "std::env::args().count() as i32");
    }
    it.copy("one", "two");
    let first = it.module("one/loans", &[]);
    assert!(first == it.module("two/loans", &[]) && first == elsewhere.module("one/loans", &[]) && first == elsewhere.module("one/loans", &[OLDER]));
}

/// (Whoever signs one of them builds it from its folder, and a host has it as the program carries it.)
#[test]
fn what_an_application_starts_with_is_what_is_built_of_its_folder() {
    let (it, root) = (Folder::new(), fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap());
    let (well, said) = it.appd(&["build", &root.join("framework/defaults").display().to_string()], &[]);
    assert!(well, "{said}");
    let carried: Vec<_> = fs::read_dir(root.join("dist/defaults")).unwrap().flatten().filter(|it| it.path().extension().is_some_and(|end| end == "wasm")).collect();
    assert!(!carried.is_empty());
    for one in carried { assert!(fs::read(one.path()).unwrap() == fs::read(it.0.join(".appd/artifacts").join(one.file_name())).unwrap(), "{:?} is another", one.file_name()); }
}

/// Something that somebody has around their compiler: it writes down what it is asked for.
fn around(it: &Folder, name: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let (script, log) = (it.0.join(name), it.0.join(format!("{name}.log")));
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, format!("#!/bin/sh\necho \"$*\" >> \"{}\"\nexec \"$@\"\n", log.display())).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    script.display().to_string()
}
/// Which crates it compiled since it was asked last.
fn compiled(it: &Folder, name: &str) -> Vec<String> {
    let log = it.0.join(format!("{name}.log"));
    let all = fs::read_to_string(&log).unwrap_or_default();
    let _ = fs::remove_file(log);
    let mut all: Vec<String> = all.lines().filter_map(|line| line.split("--crate-name ").nth(1)?.split(' ').next()).filter(|it| *it != "___").map(String::from).collect();
    all.sort();
    all
}
#[test]
fn what_has_not_changed_is_not_compiled_again_and_what_somebody_has_around_the_compiler_stays() {
    for with in BOTH {
        let it = Folder::new();
        for at in ["one", "two"] {
            it.save(&format!("{at}/Cargo.toml"), BOTH_OF_THEM);
            it.loans(&format!("{at}/loans"), "10 + pieces::many()", PIECES);
            it.pieces(&format!("{at}/pieces"), "1");
        }
        let (every, own) = (around(&it, "it's/every"), around(&it, "it's/own"));
        let with = [with, &[("RUSTC_WRAPPER", every.as_str()), ("RUSTC_WORKSPACE_WRAPPER", own.as_str())]].concat();
        let heard = || (compiled(&it, "it's/every"), compiled(&it, "it's/own"));
        let (both, none) = (vec!["loans".to_string(), "pieces".into()], Vec::<String>::new());
        for at in ["one/loans", "two/loans"] { it.module(at, &with); assert_eq!(heard(), (both.clone(), both.clone()), "{at}"); }
        for at in ["one/loans", "two/loans", "one/loans"] { it.module(at, &with); assert_eq!(heard(), (none.clone(), none.clone()), "{at}"); }
        // One that is gone is missed by nobody.
        fs::remove_dir_all(it.0.join("two")).unwrap();
        it.library("one/pieces", "2");
        it.module("one/loans", &with);
        assert_eq!(heard(), (both.clone(), both), "one/loans");
        // Nothing of it lies among what somebody wrote.
        let mut there: Vec<String> = fs::read_dir(it.0.join("one")).unwrap().flatten().map(|it| it.file_name().to_string_lossy().into()).collect();
        there.sort();
        assert_eq!(there, ["Cargo.lock", "Cargo.toml", "loans", "pieces"]);
    }
}
#[test]
fn it_stays_where_cargos_own_settings_say_it_too() {
    let it = Folder::new();
    around(&it, "tools/own");
    it.loans("one/loans", "1", "");
    it.save(".cargo/config.toml", "[build]\nrustc-workspace-wrapper = \"tools/own\" # ours\n");
    it.module("one/loans", &[]);
    assert_eq!(compiled(&it, "tools/own"), ["loans"]);
}

#[test]
fn a_module_is_published_only_for_the_folder_that_it_was_built_from() {
    let it = Folder::new();
    for (at, says) in [("one", "1"), ("two", "2")] { it.loans(&format!("{at}/loans"), says, ""); }
    // (Nobody listens there: what is asked is whether it comes that far.)
    let nobody = [("APPD_URL", "http://127.0.0.1:9"), ("APPD_WAIT", "0")];
    it.module("one/loans", &[]);
    it.module("two/loans", &[]);
    let (well, said) = it.appd(&["publish", "one/loans", "--built"], &nobody);
    assert!(!well && said.contains("loans@1.0.0 was last built from two/loans, and not from one/loans: appd build one/loans"), "{said}");
    let (well, said) = it.appd(&["build", "one/loans", "two/loans"], &[]);
    assert!(!well && said.contains("two/loans was not built: loans@1.0.0 is what one/loans/component.json says it is as well, and two need two names or two versions"), "{said}");
    // (The same one said twice is one.)
    let (well, said) = it.appd(&["build", "one/loans", "one/*"], &[]);
    assert!(well, "{said}");
}
