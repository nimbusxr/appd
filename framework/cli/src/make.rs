//! Building components and web apps into artifacts, and publishing them.
use crate::ask::{api, patiently, set, Done, Wrong};
use crate::carried;
use crate::json::{map, say, Json};
use crate::places::{checkout, keep, kept, matching, near, ours, put, resolved, resolved_from, within};
use appd_core::sign::{self, Key};
use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// What whoever builds something hears meanwhile: what compilers say, and how many folders are left whenever one is done.
pub enum Told<'a> { Text(&'a str), Left(usize) }
pub type Tell<'a> = &'a (dyn Fn(Told) + Sync);

/// Something that was built: a component's module, or the files of a web app one after the other. `sum`: what `file` has in it then, in one short text.
#[derive(Clone, Debug)]
pub struct Artifact { pub dir: PathBuf, pub name: String, pub version: String, pub manifest: Json, pub file: PathBuf, pub web: bool, pub sum: String }

/// The components in a folder, or the one a path names; a web app (web.json) is found the same way. A path may be a pattern (`apps/*/components`).
pub fn crates(target: &str) -> Done<Vec<PathBuf>> {
    let one = |at: &Path| at.join("component.json").exists() || at.join("web.json").exists();
    let found = matching(target);
    if found.is_empty() { return Err(format!("there is no {}", crate::ask::path(target).display()).into()); }
    let mut all = vec![];
    for dir in found {
        if one(&dir) { all.push(dir); continue; }
        let mut inside: Vec<PathBuf> = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().map(|it| it.path()).filter(|at| one(at)).collect();
        inside.sort();
        all.extend(inside);
    }
    Ok(all)
}
pub fn all_crates(targets: &[String]) -> Done<Vec<PathBuf>> {
    targets.iter().map(|target| crates(target)).collect::<Done<Vec<_>>>().map(|all| all.concat())
}

/// What a file of JSON says. Where it is none, whoever reads that is told which file it is.
fn read(file: &Path) -> Done<Json> {
    fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|text| Json::read(&text)).map_err(|e| format!("{}: {e}", near(file)).into())
}
/// The manifests in a folder: of its web app, or of its component and each further version that is built from the same code.
fn manifests_in(dir: &Path) -> Done<Vec<String>> {
    let is = |name: &str| name.strip_suffix(".json").is_some_and(|it| { let (what, more) = it.split_once('.').map_or((it, None), |(a, b)| (a, Some(b))); ["component", "web"].contains(&what) && more.is_none_or(|m| !m.is_empty() && m.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')) });
    let mut all: Vec<String> = fs::read_dir(dir).map_err(|e| format!("{}: {e}", near(dir)))?.flatten().map(|it| it.file_name().to_string_lossy().to_string()).filter(|name| is(name)).collect();
    all.sort();
    if all.iter().any(|name| name == "web.json") { all.retain(|name| name.starts_with("web")); }
    Ok(all)
}

struct Job { dir: PathBuf, file: String, how: Json, manifest: Json, base: PathBuf }
impl Job {
    /// The same may be built twice at once: each writes files of its own, and puts them in place whole.
    fn own(&self) -> PathBuf { format!("{}.{}", self.base.display(), std::process::id()).into() }
    fn features(&self) -> Vec<String> { self.how.at("features").list().iter().map(Json::said).collect() }
    /// Puts what was built where whoever publishes it finds it, with what it says of itself, and from where it is.
    fn leaves(&self, manifest: Json, bytes: &[u8], web: bool) -> Done<Artifact> {
        let beside = |end: &str| PathBuf::from(format!("{}.{end}", self.base.display()));
        let (file, sum) = (beside(if web { "web" } else { "wasm" }), sign::sha256hex(bytes));
        put(&file, bytes)?;
        put(&beside("json"), format!("{}\n", manifest.pretty()).as_bytes())?;
        put(&beside("from"), format!("{}\n{sum}\n", lies(&self.dir)).as_bytes())?;
        Ok(Artifact { dir: self.dir.clone(), name: manifest.at("name").str().into(), version: manifest.at("version").str().into(), manifest, file, web, sum })
    }
}
/// Where a folder is from the one that `.appd` is in: the same wherever all of that is moved to.
fn lies(dir: &Path) -> String {
    let whole = |at: &Path| fs::canonicalize(at).unwrap_or_else(|_| resolved(at));
    let (dir, home) = (whole(dir), whole(&kept("")));
    dir.strip_prefix(home.parent().unwrap_or(&home)).unwrap_or(&dir).display().to_string()
}
#[derive(Default)]
struct State { built: Vec<Option<Artifact>>, failed: HashMap<PathBuf, String>, open: HashMap<PathBuf, usize> }

/// Builds the components and web apps in these folders into artifacts: for each manifest, <name>-<version>.wasm (or .web) and .json.
/// Rust, Go and Kotlin are built as what is in the folder says (Cargo.toml, go.mod, build.gradle.kts). Any other language says how in its
/// manifest (`build.command`, which leaves a module at $OUT), and so may these if they want to.
/// One that cannot be built keeps no other from it: what there is now, and the folders of the others, each with why.
/// `again`: the same are built again soon, as in `appd dev`, so a tool that takes long to start stays for the next time.
pub fn build(dirs: &[PathBuf], again: bool, told: Tell) -> Done<(Vec<Artifact>, Vec<(PathBuf, String)>)> {
    let artifacts = kept("artifacts");
    keep(artifacts.parent().unwrap_or(Path::new(".")))?;
    fs::create_dir_all(&artifacts).map_err(|e| format!("{}: {e}", artifacts.display()))?;
    let state = Mutex::new(State::default());
    let fails = |dir: &Path, why: String| { state.lock().unwrap().failed.entry(dir.into()).or_insert(why); };
    let mut jobs = vec![];
    for dir in dirs {
        match manifests_in(dir) { Ok(files) => jobs.extend(files.into_iter().map(|file| (dir.clone(), file))), Err(e) => fails(dir, e.message) }
    }
    {
        let mut state = state.lock().unwrap();
        state.built = vec![None; jobs.len()];
        for (dir, _) in &jobs { *state.open.entry(dir.clone()).or_default() += 1; }
    }
    let over = |dir: &Path, why: Option<String>| {
        if let Some(why) = why { fails(dir, why); }
        let left = { let mut state = state.lock().unwrap(); let n = state.open.get_mut(dir).map_or(1, |n| { *n -= 1; *n }); if n == 0 { state.open.remove(dir); Some(state.open.len()) } else { None } };
        if let Some(left) = left { told(Told::Left(left)); }
    };
    let is_built = |no: usize, it: Artifact| state.lock().unwrap().built[no] = Some(it);

    let (mut calls, mut others): (Vec<Vec<Crate>>, Vec<(usize, Job, bool)>) = (vec![], vec![]);
    let mut names: HashMap<PathBuf, PathBuf> = HashMap::new();
    for (no, (dir, file)) in jobs.into_iter().enumerate() {
        let web = file.starts_with("web");
        let job = read(&dir.join(&file)).and_then(|mut manifest| {
            let how = manifest.take("build");
            for what in ["name", "version"] { if manifest.at(what).str().is_empty() { return Err(format!("{} says no \"{what}\"", near(&dir.join(&file))).into()); } }
            let base = artifacts.join(format!("{}-{}", manifest.at("name").str(), manifest.at("version").str()));
            Ok(Job { dir: dir.clone(), file: file.clone(), how, manifest, base })
        });
        let job = match job { Ok(job) => job, Err(e) => { over(&dir, Some(e.message)); continue } };
        // (Each is left under its name and version, so of two that have the same the one would be published for the other.)
        let says = resolved(&dir.join(&file));
        let first = names.entry(job.base.clone()).or_insert_with(|| says.clone());
        if *first != says { over(&dir, Some(format!("{}@{} is what {} says it is as well, and two need two names or two versions", job.manifest.at("name").str(), job.manifest.at("version").str(), near(first)))); continue; }
        let there = |what: &str| dir.join(what).exists();
        if web || !job.how.at("command").is_null() || !there("Cargo.toml") || there("go.mod") || there("build.gradle.kts") { others.push((no, job, web)); continue; }
        // (The same crate with other features ends in the same place, so that is another call.)
        let features = job.features();
        if let Some(same) = calls.iter_mut().flatten().find(|c| c.dir == dir && c.features == features) { same.jobs.push((no, job)); continue; }
        let nth = calls.iter().flatten().filter(|c| c.dir == dir).count();
        match Crate::in_folder(&dir, features, nth) {
            Ok(mut one) => { one.jobs.push((no, job)); match calls.iter_mut().find(|call| call[0].asks == one.asks && call[0].nth == nth) { Some(call) => call.push(one), None => calls.push(vec![one]) } }
            Err(e) => over(&dir, Some(e.message)),
        }
    }
    let finish = |no: usize, job: &Job, module: Vec<u8>| -> Done<()> {
        is_built(no, job.leaves(job.manifest.clone(), &joined(module)?, false)?);
        Ok(())
    };
    std::thread::scope(|side| {
        side.spawn(|| for call in &calls {
            let done = |one: &Crate| one.jobs.iter().for_each(|(_, job)| over(&job.dir, None));
            for (one, made) in modules(call, told, &done) {
                for (no, job) in &one.jobs {
                    match &made { Ok(module) => if let Err(e) = finish(*no, job, module.clone()) { fails(&job.dir, e.message) }, Err(why) => over(&job.dir, Some(why.clone())) }
                }
            }
        });
        for (no, job, web) in &others {
            let made = if *web { build_web(job, told).map(|it| is_built(*no, it)) } else { otherwise(job, again, told).and_then(|module| finish(*no, job, module)) };
            over(&job.dir, made.err().map(|e| e.message));
        }
    });
    let mut state = state.into_inner().unwrap();
    let failed = dirs.iter().filter_map(|dir| Some((dir.clone(), state.failed.remove(dir)?))).collect();
    Ok((state.built.into_iter().flatten().collect(), failed))
}
/// The same for whoever goes on only with all of them.
pub fn build_all(dirs: &[PathBuf], told: Tell) -> Done<Vec<Artifact>> {
    let (built, failed) = build(dirs, false, told)?;
    if failed.is_empty() { Ok(built) } else { Err(not_built(&failed).join("\n").into()) }
}
/// Which could not be built, and why: in a line for all of which the same is true.
pub fn not_built(failed: &[(PathBuf, String)]) -> Vec<String> {
    let mut whys: Vec<(&String, Vec<String>)> = vec![];
    for (dir, why) in failed {
        match whys.iter_mut().find(|(w, _)| *w == why) { Some((_, dirs)) => dirs.push(near(dir)), None => whys.push((why, vec![near(dir)])) }
    }
    whys.into_iter().map(|(why, dirs)| format!("{} {} not built: {why}", in_words(&dirs, 6), if dirs.len() == 1 { "was" } else { "were" })).collect()
}
/// Several, as one says them: "a, b and c", and of many the first few.
pub fn in_words(all: &[String], most: usize) -> String {
    let mut some: Vec<String> = all.to_vec();
    if all.len() > most { some.truncate(most - 1); some.push(format!("{} more", all.len() - most + 1)); }
    let last = some.pop().unwrap_or_default();
    if some.is_empty() { last } else { format!("{} and {last}", some.join(", ")) }
}
/// What was last built of the components or web apps in a folder: for whoever publishes what somebody else built.
pub fn last_built(dir: &Path) -> Done<Vec<Artifact>> {
    manifests_in(dir)?.iter().map(|file| {
        let said = read(&dir.join(file))?;
        let (name, version) = (said.at("name").said(), said.at("version").said());
        let base = kept("artifacts").join(format!("{name}-{version}"));
        let manifest = PathBuf::from(format!("{}.json", base.display()));
        if !manifest.exists() { return Err(format!("{name}@{version} has not been built: appd build {}", near(dir)).into()); }
        let from = fs::read_to_string(format!("{}.from", base.display())).unwrap_or_default();
        let (from, sum) = from.trim_end().split_once('\n').unwrap_or_default();
        if from != lies(dir) { return Err(format!("{name}@{version} was last built from {}, and not from {}: appd build {}", if from.is_empty() { "somewhere else" } else { from }, near(dir), near(dir)).into()); }
        let manifest = read(&manifest)?;
        let web = !manifest.at("files").is_null();
        Ok(Artifact { dir: dir.into(), name, version, file: format!("{}.{}", base.display(), if web { "web" } else { "wasm" }).into(), manifest, web, sum: sum.into() })
    }).collect()
}

/// The kinds of files a web app has, by how their names end.
const KINDS: [(&str, &str); 13] = [("html", "text/html; charset=utf-8"), ("js", "text/javascript; charset=utf-8"), ("css", "text/css; charset=utf-8"), ("json", "application/json"), ("webmanifest", "application/manifest+json"), ("wasm", "application/wasm"),
    ("svg", "image/svg+xml"), ("png", "image/png"), ("jpg", "image/jpeg"), ("webp", "image/webp"), ("ico", "image/x-icon"), ("woff2", "font/woff2"), ("txt", "text/plain; charset=utf-8")];
/// Packs a web app into its artifact (ADR 84): the files of a folder as they are, with no code in it
/// that a host runs. web.json says its name, its version, the folder they are in (`files`), how
/// they are made (`build`, a command run there first), with whatever tools its team likes, and whether
/// it goes on in a browser that has no connection (`offline`). What came with appd that command finds
/// too, where its folder has none of its own: esbuild, @nimbusxr/appd-web, @nimbusxr/appd-react.
fn build_web(job: &Job, told: Tell) -> Done<Artifact> {
    let mut about = job.manifest.clone();
    let files = about.take("files").text().unwrap_or("dist").to_string();
    let offline = about.take("offline");
    let from = job.dir.join(files);
    if let Some(build) = job.how.text().filter(|it| !it.is_empty()) { run("sh", &["-c", build], &job.dir, &ours(), told)?; }
    let all = || within(&from, &|_| false).into_iter().filter(|(_, is)| is.is_file()).map(|(path, _)| path.to_string_lossy().to_string()).collect::<Vec<_>>();
    if !from.is_dir() { return Err(format!("there is no folder {}, where {} says the files are", near(&from), job.file).into()); }
    if !matches!(offline, Json::Null | Json::Bool(false)) { goes_on(&from, all)?; }
    // In the order of their names, compared byte by byte, as whoever serves them takes them apart.
    let mut names = all();
    names.sort();
    let (mut bytes, mut listed) = (vec![], Json::Map(vec![]));
    for name in names {
        let one = fs::read(from.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        let kind = KINDS.iter().find(|(end, _)| name.rsplit('.').next() == Some(end)).map_or("application/octet-stream", |(_, kind)| kind);
        listed.put(&name, map([("type", say(kind)), ("bytes", say(one.len() as u64))]));
        bytes.extend(one);
    }
    about.put("files", listed);
    job.leaves(about, &bytes, true)
}
/// Makes a web app one that goes on with no connection (ADR 83): puts among its files what a browser runs in the place of an edge host, and the worker
/// around it. A web app without these is online only, and the same otherwise.
fn goes_on(to: &Path, all: impl Fn() -> Vec<String>) -> Done<()> {
    carried::whole()?;
    let page = to.join("index.html");
    let said = fs::read_to_string(&page).map_err(|e| format!("a web app that goes on with no connection has a page {}: {e}", near(&page)))?;
    // The page says that it has a worker, so that no other page asks for one that is not there.
    const LINK: &str = r#"<link rel="appd-worker" href="worker.js">"#;
    if !said.contains(LINK) { put(&page, { let (begins, rest) = said.split_at(head(&said)); format!("{begins}{LINK}{rest}") }.as_bytes())?; }
    put(&to.join("node.wasm"), carried::NODE)?;
    let files: Vec<String> = all().into_iter().filter(|name| name != "worker.js").collect();
    put(&to.join("worker.js"), &[format!("var FILES={};\n", Json::from(files)).as_bytes(), carried::WORKER].concat())
}
/// Up to where a page has said what stands before the first thing in its head.
fn head(page: &str) -> usize {
    let mut at = page.len() - page.trim_start().len();
    for tag in ["<!doctype", "<html", "<head"] {
        let rest = &page[at..];
        let begins = rest.get(..tag.len()).is_some_and(|it| it.eq_ignore_ascii_case(tag)) && rest[tag.len()..].starts_with(|c: char| c == '>' || c.is_whitespace());
        if let Some(end) = rest.find('>').filter(|_| begins) { at += end + 1; at += page[at..].len() - page[at..].trim_start().len(); }
    }
    at
}

/// What is made in a folder, with nobody else making anything there until it has been read. (The lock goes with whoever held it.)
fn alone<T>(folder: &Path, make: impl FnOnce() -> Done<T>) -> Done<T> {
    let at = folder.join("building.lock");
    let lock = fs::create_dir_all(folder).and_then(|()| File::options().write(true).create(true).truncate(false).open(&at)).map_err(|e| format!("{}: {e}", at.display()))?;
    lock.lock().map_err(|e| format!("{}: {e}", at.display()))?;
    make()
}
/// Runs a program to its end. Where it fails, that is why: the first thing it says is wrong.
fn run(program: &str, args: &[&str], at: &Path, env: &[(&'static str, String)], told: Tell) -> Done<()> {
    let mut it = Command::new(program).args(args).current_dir(at).envs(env.iter().map(|(a, b)| (a, b))).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| not_there(program, &e))?;
    let all = Mutex::new(String::new());
    let (out, err) = (it.stdout.take(), it.stderr.take());
    std::thread::scope(|side| {
        side.spawn(|| if let Some(from) = out { hear(from, |text| { all.lock().unwrap().push_str(text); told(Told::Text(text)); }) });
        if let Some(from) = err { hear(from, |text| { all.lock().unwrap().push_str(text); told(Told::Text(text)); }) }
    });
    let ended = it.wait().map_err(|e| format!("{program}: {e}"))?;
    if ended.success() { return Ok(()); }
    let why = in_short(&all.into_inner().unwrap(), at);
    Err(if why.is_empty() { format!("{program} ended with {}", how(ended)) } else { why }.into())
}
/// What somebody writes, as it comes, and never half a character.
fn hear(mut from: impl Read, mut each: impl FnMut(&str)) {
    let (mut some, mut left) = ([0; 8192], vec![]);
    while let Ok(n) = from.read(&mut some) {
        if n == 0 { break; }
        left.extend_from_slice(&some[..n]);
        let whole = match std::str::from_utf8(&left) { Err(e) if e.error_len().is_none() => e.valid_up_to(), _ => left.len() };
        if whole > 0 { each(&String::from_utf8_lossy(&left[..whole])); left.drain(..whole); }
    }
    if !left.is_empty() { each(&String::from_utf8_lossy(&left)); }
}
/// How a program ended, in a word.
pub fn how(ended: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    ended.code().map_or_else(|| ended.signal().map_or("nothing".into(), |n| match n { 1 => "SIGHUP".into(), 2 => "SIGINT".into(), 6 => "SIGABRT".into(), 9 => "SIGKILL".into(), 11 => "SIGSEGV".into(), 15 => "SIGTERM".into(), n => format!("signal {n}") }), |code| code.to_string())
}
/// What is missing, and where whoever has to have it finds it.
fn not_there(program: &str, e: &std::io::Error) -> String {
    if e.kind() != std::io::ErrorKind::NotFound { return format!("{program}: {e}"); }
    let from = match program {
        "cargo" => " A component in Rust is built with Rust: https://rustup.rs",
        "go" => " A component in Go is built with Go: https://go.dev/dl",
        "gradle" => " A component in Kotlin is built with Gradle: https://gradle.org/install",
        _ => "",
    };
    format!("{program} is not in PATH: is it installed?{from}")
}
/// What a compiler wrote, without what a terminal is told of its colors.
fn bare_text(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(i) = rest.find('\x1b') {
        out += &rest[..i];
        rest = &rest[i + 1..];
        rest = if let Some(it) = rest.strip_prefix('[') { it.find(|c: char| ('@'..='~').contains(&c)).map_or("", |n| &it[n + 1..]) }
            else if let Some(it) = rest.strip_prefix(']') { it.find(['\x07', '\x1b']).map_or("", |n| it[n..].strip_prefix("\x1b\\").unwrap_or_else(|| it[n..].strip_prefix('\x07').unwrap_or(&it[n..]))) }
            else { rest.get(1..).unwrap_or("") };
    }
    out + rest
}
/// What is wrong, in a line, of all that a compiler wrote: what it says of the first place it names, and that place. Where it names none, the last cause that cargo gives.
pub fn in_short(text: &str, from: &Path) -> String {
    let whole = bare_text(text);
    let lines: Vec<&str> = whole.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    for (i, line) in lines.iter().enumerate() {
        let Some((at, end, file, row, column)) = place(line) else { continue };
        let said = Some(bare(&format!("{}{}", &line[..at], &line[end..]))).filter(|it| !it.is_empty()).unwrap_or_else(|| if i > 0 { bare(lines[i - 1]) } else { String::new() });
        if !said.to_lowercase().starts_with("warning") { return format!("{said} ({}:{row}:{column})", near(&resolved_from(from, Path::new(file)))); }
    }
    let manifest = ["manifest at `", "failed to read `"].iter().filter_map(|it| whole.find(it).map(|i| (i, i + it.len()))).min().and_then(|(_, i)| whole[i..].split('`').next().filter(|it| !it.is_empty()));
    let last = lines.iter().rposition(|line| *line == "Caused by:").map_or(0, |i| i + 1);
    bare(lines.get(last).unwrap_or(&"")) + &manifest.map_or(String::new(), |it| format!(" ({})", near(Path::new(it))))
}
/// The first place in a file that a line names: from where to where it does, the file, the line in it and the column.
fn place(line: &str) -> Option<(usize, usize, &str, &str, &str)> {
    let digits = |from: usize| { let n = line[from..].bytes().take_while(u8::is_ascii_digit).count(); (n > 0).then(|| &line[from..from + n]) };
    for (i, c) in line.char_indices().filter(|(_, c)| matches!(c, ':' | '(')) {
        let _ = c;
        let Some(row) = digits(i + 1) else { continue };
        let then = i + 1 + row.len();
        if !line[then..].starts_with([':', ',']) { continue; }
        let Some(column) = digits(then + 1) else { continue };
        let begins = line[..i].rfind(|c: char| c.is_whitespace() || ":()".contains(c)).map_or(0, |at| at + line[at..].chars().next().map_or(1, char::len_utf8));
        let mut file = &line[begins..i];
        let Some((name, kind)) = file.rsplit_once('.') else { continue };
        if name.is_empty() || !kind.starts_with(|c: char| c.is_ascii_alphabetic()) || !kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { continue; }
        let mut from = begins;
        if let (Some(rest), true) = (file.strip_prefix("//"), line[..begins].ends_with("file:")) { file = rest; from -= 5; }
        let mut end = then + 1 + column.len();
        if line[end..].starts_with(')') { end += 1; }
        return Some((from, end, file, row, column));
    }
    None
}
/// What is said, without the word for that it is an error.
fn bare(line: &str) -> String {
    let line = line.trim_start_matches(|c: char| !(c.is_ascii_alphanumeric() || "_`'\"(".contains(c)));
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("error]") { return line[6..].trim_start().into(); }
    for word in ["error", "e"] {
        let Some(mut rest) = lower.strip_prefix(word) else { continue };
        let code = |c: char| c.is_ascii_alphanumeric() || c == '_';
        if let Some(it) = rest.strip_prefix('[').and_then(|it| it.split_once(']')).filter(|(it, _)| !it.is_empty() && it.chars().all(code)) { rest = it.1; }
        if let Some(it) = rest.strip_prefix(' ') { let after = it.trim_start_matches(code); if after.len() < it.len() && after.starts_with(':') { rest = after; } }
        if let Some(it) = rest.strip_prefix(':') { return line[line.len() - it.len()..].trim_start().into(); }
    }
    line.into()
}
/// What is in these files and folders, in one short text, apart from what a build leaves there.
fn contents(all: &[PathBuf]) -> String {
    let mut said = vec![];
    for at in all {
        for (path, is) in within(at, &|name| ["build", ".gradle", ".kotlin"].contains(&name)) {
            if is.is_file() { said.extend(path.to_string_lossy().bytes().chain([b'\n'])); said.extend(sign::sha256(&fs::read(at.join(path)).unwrap_or_default())); }
        }
    }
    sign::sha256hex(&said)
}
/// One at a time, whichever components they are of: each builds the SDK with its own, in the SDK's folder, and two of these compilers in one folder break each other.
fn gradle(dir: &Path, again: bool, told: Tell) -> Done<Vec<u8>> {
    // (What a build includes besides, as its settings say: the SDK.)
    let settings = fs::read_to_string(dir.join("settings.gradle.kts")).unwrap_or_default();
    let mut all: Vec<PathBuf> = settings.split("includeBuild(\"").skip(1).filter_map(|it| it.split('"').next()).map(|it| resolved_from(dir, Path::new(it))).collect();
    let shared = all.first().map_or_else(|| dir.join("build"), |sdk| sdk.join("build"));
    all.insert(0, dir.into());
    alone(&shared, || {
        // It takes four seconds to find that nothing is new. So what it was made from is written down beside it.
        let (from, now) = (dir.join("build/appd.from"), contents(&all));
        if fs::read_to_string(&from).ok().as_ref() != Some(&now) {
            // (More than half of the time goes into its start. One that stays ends by itself, ten minutes after it had something to do.)
            let stays = if again { "-Dorg.gradle.daemon.idletimeout=600000" } else { "--no-daemon" };
            run("gradle", &[stays, "-q", "compileProductionExecutableKotlinWasmWasiOptimize"], dir, &[], told)?;
            let _ = fs::write(&from, now);
        }
        let at = dir.join("build/compileSync/wasmWasi/main/productionExecutable/optimized");
        let module = fs::read_dir(&at).into_iter().flatten().flatten().map(|it| it.path()).find(|it| it.extension().is_some_and(|e| e == "wasm"));
        module.and_then(|it| fs::read(it).ok()).ok_or_else(|| format!("gradle left no module in {}", near(&at)).into())
    })
}
/// The module of a component that is not built by cargo, or that says itself how it is built.
fn otherwise(job: &Job, again: bool, told: Tell) -> Done<Vec<u8>> {
    let own = job.own();
    let made = || fs::read(&own).map_err(|e| Wrong::from(format!("no module was left at {}: {e}", own.display())));
    let there = |what: &str| job.dir.join(what).exists();
    let out = own.display().to_string();
    let module = if let Some(command) = job.how.at("command").text() {
        run("sh", &["-c", command], &job.dir, &[("OUT", out.clone())], told).and_then(|()| made())
    } else if there("go.mod") {
        run("go", &["build", "-buildmode=c-shared", "-trimpath", "-ldflags=-s -w", &format!("-tags={}", job.features().join(",")), "-o", &out, "."], &job.dir, &[("GOOS", "wasip1".into()), ("GOARCH", "wasm".into())], told).and_then(|()| made())
    } else if there("build.gradle.kts") {
        return gradle(&job.dir, again, told);
    } else {
        return Err(format!("there is no code in it: no Cargo.toml, go.mod or build.gradle.kts, and {} says no \"build\": {{ \"command\": … }}", job.file).into());
    };
    let _ = fs::remove_file(&own);
    module
}

const WASM: &str = "wasm32-unknown-unknown";
/// A component's crate: where its workspace is, where it is built, and what it asks for (`asks`). Those that ask for the same may be built in one call of cargo. No others: what
/// several use is built in one call with the features that any of them asks for, and one would come out another than it does on its own.
struct Crate { dir: PathBuf, at: PathBuf, name: String, root: PathBuf, manifest: PathBuf, target: PathBuf, asks: String, features: Vec<String>, nth: usize, jobs: Vec<(usize, Job)> }
impl Crate {
    fn in_folder(dir: &Path, features: Vec<String>, nth: usize) -> Done<Crate> {
        let said = |e: std::io::Error| format!("{}: {e}", near(dir));
        let at = fs::canonicalize(dir).map_err(said)?;
        let text = fs::read_to_string(at.join("Cargo.toml")).map_err(said)?;
        let value = |line: &str, name: &str| line.strip_prefix(name).and_then(|it| it.trim_start().strip_prefix('=')).and_then(|it| it.trim_start().strip_prefix('"')?.split_once('"')).map(|(it, _)| it.to_string());
        let name = text.lines().find_map(|line| value(line, "name")).filter(|it| !it.is_empty());
        // (One that says how it is built somewhere below its workspace's root is not asked for from there.)
        let mut own = name.is_none();
        let mut root = None;
        for folder in at.ancestors() {
            if belongs(folder, &at) { root = Some(folder.to_path_buf()); break; }
            own |= [".cargo", "rust-toolchain", "rust-toolchain.toml"].iter().any(|file| folder.join(file).exists());
        }
        let root = root.unwrap_or_else(|| at.clone());
        let mut needs = String::new();
        let mut package = false;
        for line in text.lines().map(|line| line.split('#').next().unwrap_or("").trim()) {
            if line.starts_with('[') { package = line == "[package]"; }
            if package { continue; }
            // Where something is, from wherever that is said.
            let mut rest = line;
            while let Some((before, path)) = rest.split_once("path").and_then(|(before, it)| Some((before, value(&format!("path{it}"), "path")?))) {
                needs += before;
                needs += &resolved_from(&at, Path::new(&path)).display().to_string();
                rest = rest.split_once("path").and_then(|(_, it)| it.split_once('"')?.1.split_once('"')).map_or("", |(_, it)| it);
            }
            needs += rest;
        }
        needs.retain(|c| !c.is_whitespace());
        // (What belongs to appd itself is built where the rest of it is.)
        let target = checkout().filter(|checkout| at.starts_with(checkout)).map_or_else(|| kept("target"), |checkout| checkout.join("target"));
        Ok(Crate { dir: dir.into(), manifest: at.join("Cargo.toml"), asks: format!("{} {needs}", if own { &at } else { &root }.display()), name: name.unwrap_or_default(), at, root, target, features, nth, jobs: vec![] })
    }
}
/// Whether cargo takes a folder for a part of the workspace that has its root in another: it does with each below it, except where that says otherwise (`exclude`). (One that is left out
/// there and named among the members all the same is a part to cargo, and not here: it is built once more than it had to be.)
fn belongs(root: &Path, at: &Path) -> bool {
    let text: String = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default().lines().map(|line| line.split('#').next().unwrap_or("").trim().to_string() + "\n").collect();
    let list = |it: &str| it.trim_start().strip_prefix('=').and_then(|it| it.trim_start().strip_prefix('[')).and_then(|it| it.split(']').next()).unwrap_or("").split(['"', '\'']).skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
    text.lines().any(|line| line.strip_prefix("[workspace").is_some_and(|it| it.starts_with([']', '.']))) && !text.split("exclude").skip(1).flat_map(list).any(|out| at != root && at.starts_with(resolved_from(root, Path::new(&out))))
}
/// What somebody has around the compiler for the crates of a workspace already, as cargo finds it: said in the environment, or in its settings from `at` upwards.
fn theirs(at: &Path) -> Option<String> {
    let whole = |from: &Path, it: String| if it.contains('/') { resolved_from(from, Path::new(&it)).display().to_string() } else { it };
    if let Some(it) = set("RUSTC_WORKSPACE_WRAPPER").or_else(|| set("CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER")) { return Some(whole(at, it)); }
    let home = set("CARGO_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(set("HOME")?).join(".cargo")));
    at.ancestors().map(|it| it.join(".cargo")).chain(home).flat_map(|it| [it.join("config.toml"), it.join("config")]).find_map(|file| {
        let text = fs::read_to_string(&file).ok()?;
        let it = text.lines().find_map(|line| { let line = line.trim_start(); line.strip_prefix("build.").unwrap_or(line).strip_prefix("rustc-workspace-wrapper")?.trim_start().strip_prefix('=')?.split(['"', '\'']).nth(1).map(String::from) })?;
        Some(whole(file.parent()?.parent()?, it)).filter(|it| !it.is_empty())
    })
}
/// What cargo runs in the place of the compiler, for the crates of one workspace.
///
/// All workspaces are built in one place, so that the SDK and whatever else they share is built once. But cargo tells two crates apart by their name, their version and where they are in their
/// workspace, whichever that is, and then goes by the times of their files: the component `loans` of one folder would be handed out for the `loans` of another. The path of what it runs in the
/// place of the compiler counts too, for a workspace's own crates and no others. So each workspace has a file of its own for that.
///
/// The same code still has to be the same module in every folder, as a version is published once: around.sh keeps out of it what depends on the folder.
fn around(target: &Path, root: &Path, at: &Path) -> Done<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let quoted = |it: &str| format!("'{}'", it.replace('\'', "'\\''"));
    let theirs = theirs(at).map_or(String::new(), |it| quoted(&it) + " ");
    let script = include_str!("around.sh").replace("exec THEIRS ", &format!("exec {theirs}")).replace("root=ROOT", &format!("root={}", quoted(&root.display().to_string())));
    let file = target.join("workspaces").join(short(&script));
    if !file.exists() {
        let own = file.with_extension(std::process::id().to_string());
        fs::create_dir_all(target.join("workspaces")).and_then(|()| fs::write(&own, &script)).and_then(|()| fs::set_permissions(&own, fs::Permissions::from_mode(0o755))).and_then(|()| fs::rename(&own, &file)).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(file)
}
/// A name for a file or a folder, by what it is there for.
fn short(of: &str) -> String { sign::sha256hex(of.as_bytes())[..16].into() }
type Made = Result<Vec<u8>, String>;
/// The module of each of these crates, or why there is none. Where cargo takes none of them, each is asked for by itself: so only those are not built that it is about. Where it
/// then says the same, that is of their workspace, which it reads as a whole before it builds anything.
fn modules<'a>(crates: &'a [Crate], told: Tell, done: &(dyn Fn(&Crate) + Sync)) -> Vec<(&'a Crate, Made)> {
    let every: Vec<&Crate> = crates.iter().collect();
    let (all, refused) = cargo(&every, told, done);
    let (Some(why), true) = (refused, crates.len() > 1) else { return all };
    let mut each = vec![];
    for one in crates {
        let (made, refused) = cargo(&[one], told, done);
        if refused.as_ref() == Some(&why) { return all; }
        each.extend(made);
    }
    each
}
/// What was said of a crate, or of a workspace, when it was last built: what is still so is not said again.
static BEFORE: OnceLock<Mutex<HashMap<String, BTreeSet<String>>>> = OnceLock::new();
/// One call of cargo: it builds these crates side by side, and what they share once. `done` hears of each as soon as it is built.
fn cargo<'a>(crates: &[&'a Crate], told: Tell, done: &(dyn Fn(&Crate) + Sync)) -> (Vec<(&'a Crate, Made)>, Option<String>) {
    let first = crates[0];
    // Where a component uses a crate below its workspace's root that is no part of the workspace, what is in `around` does not count for that crate: then all of it is built in a place of its own.
    // (Which these are, cargo says while it builds. From then on that place is there.)
    let (apart, over) = (first.target.join("apart").join(short(&first.root.display().to_string())), Mutex::new(BTreeSet::new()));
    let done = |one: &Crate| if over.lock().unwrap().insert(one.manifest.clone()) { done(one) };
    for target in [&first.target, &apart] {
        if *target == first.target && apart.exists() { continue; }
        match alone(target, || Ok(cargo_alone(crates, target, told, &done))) {
            Ok((.., true)) if *target != apart => {}
            Ok((made, refused, _)) => return (made, refused),
            Err(e) => return (crates.iter().map(|one| (*one, Err(e.message.clone()))).collect(), Some(e.message)),
        }
    }
    unreachable!("the second is the last")
}
/// (Whether there is one that cargo cannot tell apart, besides.)
fn cargo_alone<'a>(crates: &[&'a Crate], target: &Path, told: Tell, done: &(dyn Fn(&Crate) + Sync)) -> (Vec<(&'a Crate, Made)>, Option<String>, bool) {
    use std::io::IsTerminal;
    let (several, first) = (crates.len() > 1, crates[0]);
    let mut command = Command::new("cargo");
    command.args(["build", "--release", "--quiet", "--keep-going", "--target", WASM, if std::io::stderr().is_terminal() { "--message-format=json-diagnostic-rendered-ansi" } else { "--message-format=json" }]);
    if several { for one in crates { command.args(["-p", &one.name]); } }
    let features: Vec<String> = crates.iter().flat_map(|c| c.features.iter().map(|f| if several { format!("{}/{f}", c.name) } else { f.clone() })).collect();
    if !features.is_empty() { command.args(["--features", &features.join(",")]); }
    let root = &first.root;
    let at = if several { root } else { &first.at };
    match around(target, root, at) { Ok(it) => command.env("RUSTC_WORKSPACE_WRAPPER", it), Err(e) => return (crates.iter().map(|one| (*one, Err(e.message.clone()))).collect(), Some(e.message), false) };
    // (Where each crate has no folder of its own yet, as with the versions of cargo before that, a module's file has no hash in its name unless this is said: whatever it says.)
    command.env("__CARGO_DEFAULT_LIB_METADATA", "appd");
    command.current_dir(at).env("CARGO_TARGET_DIR", target).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let before = BEFORE.get_or_init(Mutex::default);
    let mut now: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut say = |what: &str, text: &str, brief: &str| {
        now.entry(what.into()).or_default().insert(brief.into());
        if !before.lock().unwrap().get(what).is_some_and(|had| had.contains(brief)) { told(Told::Text(text)); }
    };
    let (mut made, mut wrong): (HashMap<PathBuf, Vec<u8>>, Vec<(String, String)>) = (HashMap::new(), vec![]);
    let (mut began, mut against, mut ended, mut seen, mut strange) = (false, String::new(), String::new(), vec![], false);
    match command.spawn() {
        Err(e) => against = not_there("cargo", &e),
        Ok(mut it) => {
            let (out, err) = (it.stdout.take(), it.stderr.take());
            std::thread::scope(|side| {
                let heard = side.spawn(|| { let mut all = String::new(); if let Some(from) = err { hear(from, |text| all.push_str(text)); } all });
                // (What a macro prints comes in between.)
                for line in out.into_iter().flat_map(|from| BufReader::new(from).lines()).map_while(Result::ok).filter(|line| line.starts_with('{')) {
                    let Ok(m) = Json::read(&line) else { continue };
                    let manifest = m.at("manifest_path").str().to_string();
                    match m.at("reason").str() {
                        "build-finished" => began = true,
                        "compiler-message" => {
                            let (message, level) = (m.at("message").at("message").str(), m.at("message").at("level").str());
                            if !["error", "warning"].contains(&level) || message.starts_with("aborting due to") || message.ends_with("warning emitted") || message.ends_with("warnings emitted") { continue; }
                            let rendered = m.at("message").at("rendered").str();
                            say(&manifest, rendered, rendered);
                            if level == "error" && !wrong.iter().any(|(of, _)| *of == manifest) { wrong.push((manifest, if rendered.contains("target may not be installed") { format!("Rust cannot build for {WASM} here yet: rustup target add {WASM}") } else { in_short(rendered, root) })); }
                        }
                        "compiler-artifact" => {
                            let of = Path::new(&manifest).parent().unwrap_or(root);
                            strange |= of != root && of.starts_with(root) && m.at("package_id").str().contains("path+file:") && !seen.contains(&manifest) && !belongs(root, of);
                            let wasm = m.at("filenames").list().iter().map(Json::str).find(|file| file.ends_with(".wasm")).map(PathBuf::from);
                            if let (Some(one), Some(wasm)) = (crates.iter().find(|c| c.manifest == Path::new(&manifest)), wasm) {
                                if let Ok(module) = fs::read(wasm) { made.insert(one.manifest.clone(), module); if !strange { done(one); } }
                            }
                            seen.push(manifest);
                        }
                        _ => {}
                    }
                }
                against = heard.join().unwrap_or_default();
            });
            ended = it.wait().map_or_else(|e| e.to_string(), how);
        }
    }
    if !began && against.is_empty() { against = format!("cargo ended with {ended}"); }
    // (What the compiler said is wrong, cargo says once more in its own words.)
    let refusal = if wrong.is_empty() { in_short(&against, root) } else { String::new() };
    let of = root.display().to_string();
    if !refusal.is_empty() && refusal != against { say(&of, &against, &refusal); } else { now.entry(of).or_default(); }
    for manifest in seen { now.entry(manifest).or_default(); }
    before.lock().unwrap().extend(now);
    // One that has no fault of its own uses something that has.
    let theirs: Vec<&str> = wrong.iter().filter(|(manifest, _)| !crates.iter().any(|c| c.manifest == Path::new(manifest))).map(|(_, why)| why.as_str()).collect();
    let shared = if !theirs.is_empty() { theirs.join("; ") } else if !refusal.is_empty() { refusal.clone() } else { "cargo made no module of it: its Cargo.toml has to say crate-type = [\"cdylib\"] under [lib]".into() };
    let all = crates.iter().map(|one| (*one, made.remove(&one.manifest).ok_or_else(|| wrong.iter().find(|(manifest, _)| one.manifest == Path::new(manifest)).map_or(shared.clone(), |(_, why)| why.clone())))).collect();
    (all, (!began).then_some(refusal), strange)
}

/// A component as a host takes it: one that asks for nothing but the five functions of `appd`.
/// Where a language's libraries expect a system (WASI), one that gives them what a component may
/// have is joined to it (sdk/wasi/join).
fn joined(module: Vec<u8>) -> Done<Vec<u8>> {
    let not = |why: String| Wrong::from(format!("this module cannot be made a component: {why}"));
    if !appd_wasi_join::needs(&module).map_err(not)? { return Ok(module); }
    carried::whole()?;
    appd_wasi_join::join(&module, carried::ADAPTER).map_err(not)
}

/// Publishes a built artifact: a manifest and a WebAssembly binary, or the files of a web app. With a team's key, it is published signed.
fn publish(artifact: &Artifact, module: &[u8], key: Option<&Key>) -> Done<Json> {
    let (name, version) = (&artifact.name, &artifact.version);
    let mut said = map([("manifest", Some(artifact.manifest.clone())), (if artifact.web { "files" } else { "wasm" }, say(sign::b64(module)))]);
    if let Some(key) = key {
        said.put("signer", key.public());
        said.put("signature", key.sign(&sign::artifact_message(name, version, &sign::canonical(&artifact.manifest.value()), module)));
    }
    // The same contents published twice are published once.
    let r = patiently(|| api("PUT", &format!("/_admin/artifacts/{name}/{version}"), Some(&said)))?;
    r.ok().map_err(|e| Wrong { message: format!("publishing {name}@{version} failed: {}", e.message.strip_prefix("HTTP ").unwrap_or(&e.message)), ..e })
}
/// What a host said of each, in their order.
pub type Published<'a> = Vec<(&'a Artifact, Done<Json>)>;
/// Each of these, several at a time.
pub fn publish_each<'a>(artifacts: &'a [Artifact], key: Option<&Key>) -> Published<'a> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let said: Mutex<Vec<Option<Done<Json>>>> = Mutex::new(vec![None; artifacts.len()]);
    std::thread::scope(|side| for _ in 0..artifacts.len().min(8) {
        side.spawn(|| while let Some((no, one)) = { let no = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); artifacts.get(no).map(|it| (no, it)) } {
            let it = fs::read(&one.file).map_err(|e| Wrong::from(format!("{}: {e}", one.file.display()))).and_then(|module| {
                if sign::sha256hex(&module) != one.sum { return Err(format!("{}@{} was not published: {} is not what was built from {} any more. Was something else of that name built meanwhile?", one.name, one.version, near(&one.file), near(&one.dir)).into()); }
                publish(one, &module, key)
            });
            said.lock().unwrap()[no] = Some(it);
        });
    });
    artifacts.iter().zip(said.into_inner().unwrap().into_iter().flatten()).collect()
}
pub fn publish_all(artifacts: &[Artifact], key: Option<&Key>) -> Done<Vec<Json>> {
    publish_each(artifacts, key).into_iter().map(|(_, it)| it).collect()
}
/// The components that appd comes with, which this program carries.
fn defaults() -> Done<Vec<(Artifact, &'static [u8])>> {
    carried::DEFAULTS.iter().map(|(manifest, module)| {
        let manifest = Json::read(&String::from_utf8_lossy(manifest))?;
        Ok((Artifact { dir: PathBuf::new(), name: manifest.at("name").str().into(), version: manifest.at("version").str().into(), manifest, file: PathBuf::new(), web: false, sum: String::new() }, *module))
    }).collect()
}
/// Whether this is the name of one of them. What lies at a path of that name comes first.
pub fn comes_with_appd(target: &str) -> Done<bool> {
    Ok(!crate::ask::path(target).exists() && defaults()?.iter().any(|(it, _)| it.name == target))
}
/// Publishes those of these names; every host that `appd serve` runs is given all of them (`None`).
pub fn publish_defaults(only: Option<&[String]>, key: Option<&Key>) -> Done<Vec<Json>> {
    defaults()?.iter().filter(|(it, _)| only.is_none_or(|names| names.contains(&it.name))).map(|(it, module)| publish(it, module, key)).collect()
}

/// Says something on the standard output. Whoever read it may have gone.
pub fn out(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}
