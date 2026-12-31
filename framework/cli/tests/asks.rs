//! What the command does with what a host answers. The host is made up: it says what a test has it say, and remembers what it was asked.
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The commands that ask a host to do or to say something, each as somebody types it. `{key}` is a key file, `{file}` one that is not there yet.
const ASKS: [&str; 38] = [
    "publish shell", "trust library --key {key} --team books={key}", "asked", "asked library", "enrol library desk --key K --scopes main", "unenrol library desk", "secret library/door 1234", "secret library/door --back", "secret --from secrets.json", "operator add robin --key {key}", "operator remove robin", "operators --back", "counts library", "times library", "authority add ours.pem", "authority remove ours", "authority --back", "secret library/door --file ours.pem",
    "let-in library reading --component reading/main/watched", "shut-out library reading", "steerers library", "claims library", "claims library --again c1", "settle library c1", "withdraw library --subject ada", "apply library.yaml", "install library main loans@1.0.0",
    "replace library main loans 1.0.1", "remove library main loans", "variant library main loans next loans@1.0.1 --percent 5", "promote library main loans next", "unvariant library main loans next", "assignment library", "status library", "structure library",
    "embeds library", "wiring library", "carry library {file}",
];
/// Those that only look.
const LOOKS: [&str; 14] = ["artifacts", "operators", "asked", "asked library", "counts library", "times library", "steerers library", "claims library", "assignment library", "status library", "structure library", "embeds library --json", "wiring library --json", "authorities"];
/// Those that ask no host, or run one.
const ALONE: [&str; 6] = ["dev", "serve", "build", "keygen", "token", "composition"];

type Answer = (u16, &'static [(&'static str, &'static str)], &'static str);
/// Not now, and it says so: something is being taken over.
const AWAY: Answer = (503, &[("x-appd-away", "1"), ("retry-after", "0")], r#"{"error":{"code":"MOVING","message":"what this needs cannot be reached right now: ask again in a moment"}}"#);
const DID: Answer = (200, &[], r#"{"claims":[],"asked":[],"fibers":[],"components":{},"version":1,"key":"K"}"#);

/// `sent`: what came with the last request.
struct Host { port: u16, asked: Arc<Mutex<Vec<String>>>, sent: Arc<Mutex<String>>, at: PathBuf }
impl Host {
    /// `says`: what it answers to a request (`GET /path`) that came so many times before.
    fn new(says: impl Fn(&str, usize) -> Answer + Send + Sync + 'static) -> Host {
        let (listener, asked, says) = (TcpListener::bind("127.0.0.1:0").unwrap(), Arc::new(Mutex::new(vec![])), Arc::new(says));
        let port = listener.local_addr().unwrap().port();
        let at = std::env::temp_dir().join(format!("appd-asks-{}-{port}", std::process::id()));
        fs::create_dir_all(&at).unwrap();
        for (file, text) in [("library.yaml", "application: library\ncomponents:\n  loans: loans@1.0.0\n"), ("secrets.json", r#"{ "library/door": "1234" }"#), ("ours.pem", "of the library\n")] { fs::write(at.join(file), text).unwrap(); }
        let sent = Arc::new(Mutex::new(String::new()));
        let host = Host { port, asked: asked.clone(), sent: sent.clone(), at };
        assert!(host.run("keygen key.json").0);
        std::thread::spawn(move || for to in listener.incoming().flatten() { let (asked, sent, says) = (asked.clone(), sent.clone(), says.clone()); std::thread::spawn(move || Host::serves(to, &asked, &sent, &*says)); });
        host
    }
    fn serves(to: TcpStream, asked: &Mutex<Vec<String>>, sent: &Mutex<String>, says: &dyn Fn(&str, usize) -> Answer) {
        let mut from = BufReader::new(to.try_clone().unwrap());
        let mut first = String::new();
        if from.read_line(&mut first).unwrap_or(0) == 0 { return; }
        let mut long = 0;
        loop {
            let mut line = String::new();
            if from.read_line(&mut line).unwrap_or(0) < 3 { break; }
            if let Some(n) = line.to_lowercase().strip_prefix("content-length:") { long = n.trim().parse().unwrap(); }
        }
        let mut body = vec![0; long];
        from.read_exact(&mut body).unwrap();
        *sent.lock().unwrap() = String::from_utf8(body).unwrap();
        let what = first.split(' ').take(2).collect::<Vec<_>>().join(" ").split('?').next().unwrap().to_string();
        let before = { let mut all = asked.lock().unwrap(); all.push(what.clone()); all.iter().filter(|it| **it == what).count() - 1 };
        let (status, headers, body) = says(&what, before);
        let headers: String = headers.iter().map(|(name, value)| format!("{name}: {value}\r\n")).collect();
        let _ = write!(&to, "HTTP/1.1 {status} Said\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{headers}\r\n{body}", body.len());
    }
    /// Whether the command did it, what it printed, and what it said beside that.
    fn run(&self, line: &str) -> (bool, String, String) {
        let (url, key) = (format!("http://127.0.0.1:{}", self.port), self.at.join("key.json").display().to_string());
        let line = line.replace("{key}", &key).replace("{file}", &self.at.join("carried.json").display().to_string());
        let it = Command::new(env!("CARGO_BIN_EXE_appd")).args(line.split(' ')).current_dir(&self.at).stdin(Stdio::null()).env("APPD_URL", &url).env("APPD_ADMIN_URL", &url).env("APPD_KEY", &key).output().unwrap();
        (it.status.success(), String::from_utf8(it.stdout).unwrap(), String::from_utf8(it.stderr).unwrap())
    }
    /// How many times each request came, since somebody asked for that last.
    fn heard(&self) -> HashMap<String, usize> {
        let mut all = HashMap::new();
        for it in self.asked.lock().unwrap().drain(..) { *all.entry(it).or_default() += 1; }
        all
    }
}
impl Drop for Host { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.at); } }

#[test]
fn a_command_that_was_refused_has_failed_and_says_why() {
    let host = Host::new(|_, _| (403, &[], r#"{"error":{"code":"FORBIDDEN","message":"this key may not do that"}}"#));
    let did: Vec<_> = ASKS.iter().chain(&LOOKS).filter_map(|line| {
        let (ok, printed, said) = host.run(line);
        // (What became of each claim is what `claims --again` prints.)
        let shows = if line.contains("--again") { &printed } else { &said };
        (ok || !shows.contains("this key may not do that") && !shows.contains("403") || !line.contains("--again") && !printed.is_empty()).then(|| format!("{line}: {ok}, {printed}{said}"))
    }).collect();
    assert_eq!(did, Vec::<String>::new());
    // A command that is new is in one of these lists.
    let mut known: Vec<&str> = ASKS.iter().chain(&LOOKS).chain(&ALONE).map(|line| line.split(' ').next().unwrap()).collect();
    let mut all: Vec<&str> = include_str!("../src/usage.txt").lines().filter(|line| line.starts_with("  ") && !line.starts_with("   ")).map(|line| line.trim().split(' ').next().unwrap()).collect();
    for them in [&mut known, &mut all] { them.sort(); them.dedup(); }
    assert_eq!(known, all);
}
/// An authority vouches with its key, and nobody else ever needs that.
#[test]
fn a_private_key_beside_an_authoritys_certificate_is_not_sent() {
    let host = Host::new(|_, _| DID);
    assert!(host.run("authority add ours.pem --name library").0 && host.heard() == HashMap::from([("PUT /_admin/authorities/library".to_string(), 1)]) && host.sent.lock().unwrap().contains("of the library"));
    fs::write(host.at.join("both.pem"), "-----BEGIN PRIVATE KEY-----\nmade-up\n-----END PRIVATE KEY-----\n").unwrap();
    let (ok, printed, said) = host.run("authority add both.pem");
    assert!(!ok && printed.is_empty() && said.contains("there is a private key in both.pem, and nothing was sent") && !said.contains("made-up"), "{said}");
    assert_eq!(host.heard(), HashMap::new());
}
#[test]
fn where_nobody_answers_that_is_said_at_once() {
    let mut host = Host::new(|_, _| DID);
    // (A port that was free a moment ago is one that a test beside this may be given meanwhile. This one is given to nobody.)
    host.port = 9;
    let began = Instant::now();
    for line in LOOKS.iter().chain(&["apply library.yaml", "settle library c1", "withdraw library --subject ada", "secret library/door 1234"]) {
        let (ok, printed, said) = host.run(line);
        assert!(!ok && printed.is_empty() && said.contains("nobody answers at"), "{line}: {ok}, {printed}{said}");
    }
    assert!(began.elapsed() < Duration::from_secs(20));
}
#[test]
fn whoever_looks_or_applies_a_composition_waits_where_the_host_is_away_for_a_moment() {
    let host = Host::new(|_, before| if before < 2 { AWAY } else { DID });
    for line in LOOKS.iter().chain(&["apply library.yaml"]) {
        let (ok, printed, said) = host.run(line);
        assert!(ok && !printed.is_empty() && said == "[appd] what this needs cannot be reached right now: waiting\n", "{line}: {ok}, {printed}{said}");
        let heard = host.heard();
        assert!(heard.values().all(|times| *times == 3), "{line}: {heard:?}");
    }
}
#[test]
fn any_other_change_is_asked_for_once_and_so_is_what_goes_wrong_in_another_way() {
    let host = Host::new(|_, _| AWAY);
    for (line, asks) in [("install library main loans@1.0.0", "POST /_admin/apps/library/scopes/main/components"), ("promote library main loans next", "POST /_admin/apps/library/scopes/main/components/loans/variants/next/promote"), ("remove library main loans", "DELETE /_admin/apps/library/scopes/main/components/loans"),
        ("settle library c1", "POST /_admin/apps/library/claims/c1/settle"), ("withdraw library --subject ada", "POST /_admin/apps/library/passes/withdraw"), ("secret library/door 1234", "PUT /_admin/secrets/library/door"), ("secret library/door --back", "POST /_admin/secrets/library/door"),
        ("operator add robin --key K", "PUT /_admin/operators/robin"), ("operator remove robin", "DELETE /_admin/operators/robin"), ("operators --back", "POST /_admin/operators")] {
        let (ok, printed, said) = host.run(line);
        assert!(!ok && printed.is_empty() && said == "appd: what this needs cannot be reached right now: ask again in a moment\n", "{line}: {ok}, {printed}{said}");
        assert_eq!(host.heard(), HashMap::from([(asks.to_string(), 1)]), "{line}");
    }
    // Something on the way there broke, and nobody knows for how long. Or it is refused for a time, by a host that is there.
    const ON_THE_WAY: [Answer; 3] = [(502, AWAY.1, AWAY.2), (504, AWAY.1, AWAY.2), (503, &[("retry-after", "0")], r#"{"error":{"code":"ASK_AGAIN","message":"nobody can say who this is"}}"#)];
    for (no, answer) in ON_THE_WAY.iter().enumerate() {
        let host = Host::new(move |_, _| ON_THE_WAY[no]);
        for line in ["status library", "apply library.yaml"] {
            let (ok, _, said) = host.run(line);
            assert!(!ok && host.heard().values().all(|times| *times == 1), "{line}, {}: {ok}, {said}", answer.0);
        }
    }
}
#[test]
fn an_operator_is_added_with_a_key_or_a_file_that_has_one_and_a_secret_says_who_was_not_told_of_it() {
    let host = Host::new(|_, _| (200, &[], r#"{"secret":"library/door","set":true,"later":["library","archive"]}"#));
    let sent = || host.sent.lock().unwrap().clone();
    let file = fs::read_to_string(host.at.join("key.json")).unwrap();
    assert!(host.run("operator add robin --key key.json").0 && file.contains(&format!("{},", sent().trim_start_matches("{\"key\":").trim_end_matches('}'))), "{}", sent());
    assert!(host.run("operator add robin --key K").0 && sent() == r#"{"key":"K"}"#);
    for (line, why) in [("operator add robin", "--key"), ("operator robin add", "neither"), ("operator remove", "something is missing"), ("secret library/door 1234 --back", "either a value")] {
        let (ok, printed, said) = host.run(line);
        assert!(!ok && printed.is_empty() && said.contains(why) && !said.contains("1234"), "{line}: {printed}{said}");
    }
    assert_eq!(host.heard(), HashMap::from([("PUT /_admin/operators/robin".to_string(), 2)]));
    let (ok, printed, said) = host.run("secret library/door 5678");
    assert!(ok && printed.contains("later") && said == "[appd] not reached yet, and told as soon as it can be: library, archive\n", "{said}");
    assert!(host.run("secret library/door --back").0 && sent() == r#"{"back":true}"#);
}
#[test]
fn a_device_is_enrolled_to_ask_systems_outside_and_an_earlier_host_that_knows_of_none_is_not_believed() {
    // It says again what it was sent, as a host does; and one that is older leaves out what it does not know.
    let host = Host::new(|_, before| (200, &[], if before == 1 { r#"{"node":"desk","scopes":["main"],"asks":["payments","printer"]}"# } else { r#"{"node":"desk","scopes":["main"]}"# }));
    let enrol = |more: &str| host.run(&format!("enrol library desk --key K --scopes main{more}"));
    let sent = || host.sent.lock().unwrap().clone();
    assert!(enrol("").0);
    assert_eq!(sent(), r#"{"key":"K","scopes":["main"]}"#);
    let (ok, printed, _) = enrol(" --asks printer,payments");
    assert!(ok && printed.contains("payments"), "{printed}");
    assert_eq!(sent(), r#"{"key":"K","scopes":["main"],"asks":["printer","payments"]}"#);
    let (ok, printed, said) = enrol(" --asks printer");
    assert!(!ok && printed.is_empty() && said.contains("an earlier appd"), "{printed}{said}");
}
