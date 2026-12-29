//! What holds of the command while it runs a host. It is started as somebody starts it, on two ports that nobody has, in a folder
//! that goes afterwards.
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn nap(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }
fn folder() -> PathBuf {
    static NO: AtomicUsize = AtomicUsize::new(0);
    let at = std::env::temp_dir().join(format!("appd-test-{}-{}", std::process::id(), NO.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(&at).unwrap();
    fs::canonicalize(at).unwrap()
}
/// Whether nobody listens there. (Asked, and not tried by listening: on a Mac a program that another test starts in that moment would inherit the
/// listener, and keep it for as long as it runs.)
fn nobody(port: u16) -> bool { TcpStream::connect(("127.0.0.1", port)).is_err() }
/// A port that nobody has, nor the one below it. It is none of those that a system gives to whoever asks for any (from 32768 on, or 49152): between here
/// and the start of a host it could give the same one to somebody else. No two of these tests get the same.
fn free() -> u16 {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let first = std::process::id() as usize % 100 * 100;
    loop {
        let port = 20_001 + ((first + 2 * NEXT.fetch_add(1, Ordering::Relaxed)) % 10_000) as u16;
        if nobody(port) && nobody(port - 1) { return port; }
    }
}
/// The command, running in a folder.
struct Appd { it: Child, at: PathBuf, port: u16, all: Arc<Mutex<String>>, pages: Vec<TcpStream> }
impl Appd {
    fn run(at: &Path, args: &[&str]) -> Appd {
        let port = free();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut it = Command::new(env!("CARGO_BIN_EXE_appd")).args(args).args(["--port", &port.to_string()]).current_dir(at).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped())
            .env("APPD_CHECKOUT", fs::canonicalize(root).unwrap()).env_remove("APPD_URL").env_remove("APPD_ADMIN_URL").env_remove("APPD_KEY").spawn().unwrap();
        let (all, mut from) = (Arc::new(Mutex::new(String::new())), it.stderr.take().unwrap());
        let hears = all.clone();
        std::thread::spawn(move || { let mut some = [0; 4096]; while let Ok(n) = from.read(&mut some) { if n == 0 { break; } hears.lock().unwrap().push_str(&String::from_utf8_lossy(&some[..n])); } });
        Appd { it, at: at.into(), port, all, pages: vec![] }
    }
    fn until(&mut self, mut what: impl FnMut(&mut Appd) -> bool) {
        let end = Instant::now() + Duration::from_secs(60);
        while !what(self) {
            assert!(Instant::now() < end && self.it.try_wait().unwrap().is_none(), "that did not happen; it said:\n{}", self.all.lock().unwrap());
            nap(20);
        }
    }
    fn times(&self, words: &str) -> usize { self.all.lock().unwrap().matches(words).count() }
    /// Once it has said this.
    fn said(&mut self, words: &str) { self.until(|it| it.times(words) > 0); }
    /// Once a page of it has these words.
    fn shows(&mut self, desk: &str, words: &str) {
        let url = format!("http://127.0.0.1:{}/library/main/{desk}", self.port);
        self.until(|_| ureq::get(&url).header("accept", "text/html").call().ok().and_then(|mut it| it.body_mut().read_to_string().ok()).is_some_and(|text| text.contains(words)));
    }
    fn save(&self, name: &str, text: &str) {
        let file = self.at.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    /// Somebody has a page open: a connection that stays until one side ends it, or the test is over.
    fn page(&mut self) -> bool {
        let Ok(mut to) = TcpStream::connect(("127.0.0.1", self.port)) else { return false };
        to.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let ask = format!("GET /library/main/_watch HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: AAAAAAAAAAAAAAAAAAAAAA==\r\n\r\n", self.port);
        let mut some = [0; 12];
        let open = to.write_all(ask.as_bytes()).is_ok() && to.read_exact(&mut some).is_ok() && &some == b"HTTP/1.1 101";
        self.pages.push(to);
        open
    }
    fn signal(&self, signal: libc::c_int) {
        // SAFETY: it is a child of ours whose end nobody has asked about.
        unsafe { libc::kill(self.it.id() as libc::pid_t, signal); }
    }
    /// It has ended, and has let go of its ports. What it ended with.
    fn ended(&mut self) -> i32 {
        let code = self.it.wait().unwrap().code().unwrap();
        assert!(nobody(self.port) && nobody(self.port - 1));
        code
    }
}
impl Drop for Appd {
    fn drop(&mut self) {
        if self.it.try_wait().is_ok_and(|it| it.is_none()) { self.signal(libc::SIGTERM); let _ = self.it.wait(); }
        let _ = fs::remove_dir_all(&self.at);
    }
}
/// An application that is being written, with these files.
fn written(files: &[(&str, &str)]) -> Appd {
    let at = folder();
    for (name, text) in files { fs::create_dir_all(at.join(name).parent().unwrap()).unwrap(); fs::write(at.join(name), text).unwrap(); }
    Appd::run(&at, &["dev", "--threads", "1"])
}

#[test]
fn a_host_that_was_ended_has_let_go_of_its_port_though_a_page_is_still_open() {
    for signal in [libc::SIGINT, libc::SIGTERM] {
        let mut it = Appd::run(&folder(), &["serve", "--no-publish", "--threads", "1"]);
        it.said("host ready");
        assert!(it.page());
        it.signal(signal);
        assert_eq!(it.ended(), 0);
    }
}
#[test]
fn a_host_whose_command_failed_has_let_go_of_its_port_though_a_page_is_still_open() {
    // It fails once the page is open: where it reads its secrets there is nothing for so long, and then something else.
    let at = folder();
    assert!(Command::new("mkfifo").arg(at.join("secrets")).status().unwrap().success());
    let mut it = Appd::run(&at, &["serve", "--no-publish", "--threads", "1", "--secrets", "secrets"]);
    it.until(Appd::page);
    fs::write(at.join("secrets"), "no secrets").unwrap();
    assert_eq!(it.ended(), 1);
}
#[test]
fn a_host_that_dies_is_started_again_and_ends_with_the_command() {
    let mut it = Appd::run(&folder(), &["serve", "--threads", "1"]);
    it.said("host ready");
    let pid = fs::read_to_string(it.at.join(format!(".appd/host-{}.pid", it.port))).unwrap();
    assert!(Command::new("kill").args(["-9", &pid]).status().unwrap().success());
    it.said("host exited (SIGKILL); restarting");
    it.until(Appd::page);
    it.signal(libc::SIGTERM);
    assert_eq!(it.ended(), 0);
}
#[test]
fn an_application_is_brought_up_to_date_whenever_something_of_it_is_saved_and_nobody_gives_it_another_version() {
    // (A shell and the pages it is drawn with: there is nothing to compile.)
    let mut it = written(&[("library.yaml", "application: library\ncomponents:\n  desk: { artifact: shell@1.0.0, web: pages@1.0.0 }\n"), ("pages/web.json", r#"{ "name": "pages", "version": "1.0.0", "files": "." }"#), ("pages/index.html", "<p>the first</p>")]);
    it.said("library is at");
    it.shows("desk", "the first");
    it.save("pages/index.html", "<p>the second</p>");
    it.said("pages/index.html changed: building pages");
    it.shows("desk", "the second");
    // What cannot be built, or applied, is said. What ran before goes on.
    it.save("pages/web.json", "{");
    it.said("pages was not built: pages/web.json");
    // (And keeps nothing else waiting.)
    it.save("signs/index.html", "<p>a sign</p>");
    it.save("signs/web.json", r#"{ "name": "signs", "version": "1.0.0", "files": "." }"#);
    it.said("library.yaml does not name signs yet");
    it.save("library.yaml", "application: library\ncomponents:\n  desk: { artifact: shell@7.0.0 }\n");
    it.save("pages/web.json", r#"{ "name": "pages", "version": "1.0.0", "files": "." }"#);
    it.said("library.yaml was not applied: artifact shell@7.0.0 has not been published");
    it.shows("desk", "the second");
    it.save("library.yaml", "application: library\ncomponents:\n  office: { artifact: shell@1.0.0, web: pages@1.0.0 }\n");
    it.shows("office", "the second");
    // One that has another version than the one that runs is not taken for it.
    it.save("pages/web.json", r#"{ "name": "pages", "version": "1.1.0", "files": "." }"#);
    it.said("pages@1.1.0 was built, and what runs is pages@1.0.0");
    // And it ends as `appd serve` does.
    assert!(it.page());
    it.signal(libc::SIGINT);
    assert_eq!(it.ended(), 0);
}
#[test]
fn what_is_half_written_keeps_nothing_else_from_being_seen_and_is_tried_again_whenever_anything_is_saved() {
    let library = "application: library\ncomponents:\n  desk: { artifact: shell@1.0.0, web: pages@1.0.0 }\n  board: { artifact: shell@1.0.0, web: signs@1.0.0 }\n";
    let mut it = written(&[("library.yaml", library), ("pages/web.json", r#"{ "name": "pages", "version": "1.0.0", "files": "." }"#), ("pages/index.html", "<p>the beginning</p>"),
        ("signs/web.json", r#"{ "name": "signs", "version": "1.0.0", "build": "mkdir -p dist && echo '<p>a sign</p>' > dist/index.html && sleep 1" }"#)]);
    // What is saved while something else is built is seen as well.
    it.said("building pages and signs");
    nap(300);
    it.save("pages/index.html", "<p>the first</p>");
    it.said("library is at");
    it.shows("desk", "the first");
    // Two are saved, and one of them cannot be built: it waits for a file that is in the other's folder.
    it.save("signs/web.json", r#"{ "name": "signs", "version": "1.0.0", "build": "mkdir -p dist && cp ../pages/words.html dist/index.html || { echo 'signs.txt:3:7: there are no words'; exit 1; }" }"#);
    it.save("pages/index.html", "<p>the second</p>");
    it.said("signs was not built: there are no words (signs/signs.txt:3:7)");
    it.shows("desk", "the second");
    it.shows("board", "a sign");
    it.save("pages/words.html", "<p>new words</p>");
    it.shows("board", "new words");
    // A composition that names what is not there yet is not applied. What was built is seen in the application as it was.
    it.save("library.yaml", &format!("{library}  cards: 1.0.0\n"));
    it.save("pages/index.html", "<p>the third</p>");
    it.said("library.yaml was not applied: artifact cards@1.0.0 has not been published");
    it.shows("desk", "the third");
    it.save("library.yaml", library);
    it.said("library is in order again, as it was");
}
/// (Nobody asks these anything, so their code may be any component's: the shell's.)
fn compiled(more: &str) -> String { format!(r#"{{ "version": "1.0.0", "build": {{ "command": "cp '{}/../../dist/defaults/shell-1.0.0.wasm' \"$OUT\"" }}, {more} }}"#, env!("CARGO_MANIFEST_DIR")) }
#[test]
fn what_somebody_stored_while_they_tried_things_out_does_not_stand_in_their_way_and_they_are_told_what_a_release_would_be_refused_for() {
    let notes = |kind: &str| compiled(&format!(r#""name": "notes", "entities": {{ "note": {kind} }}"#));
    let mut it = written(&[("library.yaml", "application: library\ncomponents:\n  notes: 1.0.0\n"), ("notes/component.json", &notes(r#"{ "schema": 1 }"#))]);
    it.said("library is at");
    it.save("notes/component.json", &notes(r#"{ "schema": 2 }"#));
    it.said("library has the new notes");
    it.said("appd apply would refuse this");
    it.said("warning: notes@1.0.0 cannot read every \"note\" there is in scope \"main\": some may still be at schema 1");
    // It runs all the same, and once it can read them there is nothing to say.
    it.save("notes/component.json", &notes(r#"{ "schema": 2, "reads": [1] }"#));
    it.until(|it| it.times("library has the new notes") == 2);
    assert_eq!(it.times("appd apply would refuse this"), 1);
}
#[test]
fn what_stops_while_an_application_is_being_written_stops_and_they_are_told_that_a_release_would_be_refused_for_it() {
    let books = |version: &str| compiled(&format!(r#""name": "books", "provides": {{ "books": {{ "version": "{version}", "entrypoint": "Books" }} }}"#));
    let mut it = written(&[("library.yaml", "application: library\ncomponents:\n  books: 1.0.0\n  loans: 1.0.0\n"), ("books/component.json", &books("1.0.0")), ("loans/component.json", &compiled(r#""name": "loans", "requires": { "books": "^1.0.0" }"#))]);
    it.said("library is at");
    it.save("books/component.json", &books("2.0.0"));
    it.said("library has the new books");
    it.said("appd apply would refuse this: loans in scope \"main\" would stop: loans@1.0.0 requires \"books\" ^1.0.0, and books@1.0.0 provides 2.0.0.");
    it.said("loans@1.0.0   waits for books ^1.0.0: what runs offers 2.0.0");
    // It is there again once the other can be used by it, and nothing is said of what waited before.
    it.save("books/component.json", &books("1.1.0"));
    it.until(|it| it.times("library has the new books") == 2);
    assert_eq!(it.times("appd apply would refuse this"), 1);
}

#[test]
fn what_appd_comes_with_is_published_by_its_name_and_a_folder_of_that_name_comes_first() {
    let at = folder();
    let mut host = Appd::run(&at, &["serve", "--no-publish", "--threads", "1"]);
    host.said(&format!("the other commands find this host with APPD_URL=http://127.0.0.1:{}\n", host.port));
    host.said("host ready");
    let publish = |name: &str| {
        let it = Command::new(env!("CARGO_BIN_EXE_appd")).args(["publish", name]).current_dir(&at).env("APPD_CHECKOUT", fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap())
            .env("APPD_URL", format!("http://127.0.0.1:{}", host.port)).env_remove("APPD_ADMIN_URL").env_remove("APPD_KEY").output().unwrap();
        (it.status.success(), format!("{}{}", String::from_utf8_lossy(&it.stdout), String::from_utf8_lossy(&it.stderr)))
    };
    let (ok, said) = publish("shell");
    assert!(ok && said.contains("\"shell@1.0.0\"") && !said.contains("registered-device"), "{said}");
    let (ok, said) = publish("shelf");
    assert!(!ok && said.contains("there is no") && said.contains("shelf"), "{said}");
    fs::create_dir(at.join("shell")).unwrap();
    let (ok, said) = publish("shell");
    assert!(ok && !said.contains("shell@1.0.0"), "{said}");
}
