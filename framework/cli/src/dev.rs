//! Runs the application in this folder while it is being written. Whenever a file is saved, what that is part of is built and published under the
//! version it has, and the composition is applied. What cannot be built or applied is said, and what ran before goes on.
use crate::args::Args;
use crate::ask::{url, Application, Done, Though, Wrong};
use crate::json::Json;
use crate::places::{checkout, here, is_left, keep, left, resolved, within};
use crate::voice::{building, say};
use crate::{carried, composition, host, make, says};
use notify::{Config, Event, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime};

/// A file as it was last seen. What is in it is looked at only where the rest is not what it was: editors, and builds too, write some that end as they were.
#[derive(Clone, PartialEq)]
struct Seen { folder: bool, bytes: u64, at: Option<SystemTime>, inode: u64, holds: Option<[u8; 32]> }
/// Where the host keeps what it has (`--data`), from this folder if it is in it: what it writes there is nobody's saving.
fn kept_in(said: Option<&str>) -> PathBuf {
    let whole = said.map_or_else(PathBuf::new, |it| resolved(Path::new(it)));
    whole.strip_prefix(here()).ok().filter(|it| !it.as_os_str().is_empty()).map_or_else(|| whole.clone(), PathBuf::from)
}
/// Whether a path is in that. (One of nothing is in no folder, though each path begins with it.)
fn is_kept(data: &Path, path: &Path) -> bool { !data.as_os_str().is_empty() && path.starts_with(data) }
/// What is in this folder, apart from what tools leave there and what the host keeps.
fn look(were: &BTreeMap<PathBuf, Seen>, data: &Path) -> BTreeMap<PathBuf, Seen> {
    use std::os::unix::fs::MetadataExt;
    within(Path::new("."), &left).into_iter().filter(|(path, _)| !is_kept(data, path)).map(|(path, is)| {
        let mut it = Seen { folder: is.is_dir(), bytes: if is.is_dir() { 0 } else { is.len() }, at: is.modified().ok().filter(|_| !is.is_dir()), inode: is.ino(), holds: None };
        match were.get(&path) {
            Some(was) if (was.folder, was.bytes, was.at, was.inode) == (it.folder, it.bytes, it.at, it.inode) => it = was.clone(),
            Some(_) if !it.folder => it.holds = fs::read(&path).ok().map(|bytes| appd_core::sign::sha256(&bytes)),
            _ => {}
        }
        (path, it)
    }).collect()
}
/// Those that are not what they were, each with whether it was there before.
fn news(were: &BTreeMap<PathBuf, Seen>, are: &BTreeMap<PathBuf, Seen>) -> BTreeMap<PathBuf, bool> {
    let same = |a: &Seen, b: &Seen| if a.folder || b.folder { a.folder == b.folder } else { (a.bytes, a.at, a.inode) == (b.bytes, b.at, b.inode) || (a.holds.is_some() && a.holds == b.holds) };
    let mut all: BTreeMap<PathBuf, bool> = are.iter().filter(|(path, it)| !were.get(*path).is_some_and(|was| same(was, it))).map(|(path, _)| (path.clone(), were.contains_key(path))).collect();
    all.extend(were.keys().filter(|path| !are.contains_key(*path)).map(|path| (path.clone(), true)));
    all
}

/// Hears that something may have changed below a folder. What it was, `look` finds out: a system says too much and too little about that, each in its own way.
struct Watch { at: PathBuf, data: PathBuf, wake: Sender<()>, wakes: Receiver<()>, system: Option<RecommendedWatcher>, seen: HashSet<PathBuf> }
impl Watch {
    fn of(at: &Path, data: &Path) -> Watch {
        let (at, (wake, wakes)) = (resolved(at), channel());
        let (root, theirs, wakes_it) = (at.clone(), data.to_path_buf(), wake.clone());
        // (Where it says no more than that something happened somewhere, that may be here.)
        let is_news = move |it: &Event| it.paths.is_empty() || it.need_rescan() || it.paths.iter().any(|path| path.strip_prefix(&root).map_or(true, |it| !is_left(it) && !is_kept(&theirs, it)));
        let system = RecommendedWatcher::new(move |it: notify::Result<Event>| if it.map_or(true, |it| is_news(&it)) { let _ = wakes_it.send(()); }, Config::default().with_event_kinds(EventKindMask::CORE)).ok();
        let mut it = Watch { at, data: data.into(), wake, wakes, system, seen: HashSet::new() };
        it.watches();
        it
    }
    /// A Mac tells of all that is below a folder. Linux tells of each folder by itself, and only of so many: those that nobody looks at are left out,
    /// and those that are new are looked for whenever something happened. Whether there were any.
    fn watches(&mut self) -> bool {
        let Some(system) = &mut self.system else { return false };
        let below = cfg!(target_os = "macos");
        if below && !self.seen.is_empty() { return false; }
        let folders: HashSet<PathBuf> = std::iter::once(self.at.clone()).chain(within(&self.at, &left).into_iter().filter(|(path, is)| is.is_dir() && !below && !is_kept(&self.data, path)).map(|(path, _)| self.at.join(path))).collect();
        // (One that went and came again is another, so each is said again. One that went meanwhile is none.)
        let all = folders.iter().all(|path| system.watch(path, if below { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive }).is_ok() || !path.exists());
        let new = folders.iter().any(|path| !self.seen.contains(path));
        self.seen = folders;
        if !all { self.system = None; }
        new
    }
    /// Waits until something may have changed, and for the moment in which more does.
    fn next(&mut self) {
        // (A system that tells nothing: some disks that belong to another machine, or too many folders for it.)
        if self.system.is_none() { return std::thread::sleep(Duration::from_millis(500)); }
        let _ = self.wakes.recv();
        let end = Instant::now() + Duration::from_millis(250);
        while Instant::now() < end && self.wakes.recv_timeout(Duration::from_millis(50)).is_ok() {}
        // (What was put into a new folder before it was watched is looked for once more.)
        if self.watches() { let _ = self.wake.send(()); }
    }
}

/// What is known of the application from one round to the next.
struct Dev {
    file: String,
    called: Option<String>,
    /// The folders that were built as they are now, and those of them that could not be.
    done: BTreeSet<PathBuf>,
    broken: BTreeSet<PathBuf>,
    /// The composition as it was applied, and whether what it says now was refused.
    applied: Option<Said>,
    refused: bool,
}
#[derive(Clone)]
struct Said { name: String, desired: Json, text: String }

fn inside(dir: &Path, path: &Path) -> bool { let (dir, path) = (resolved(dir), resolved(path)); path != dir && path.starts_with(dir) }
/// The name an artifact has, without its version.
fn name_of(one: &str) -> &str { one.split('@').next().unwrap_or(one) }
fn took(from: Instant) -> String { format!("({:.1} s)", from.elapsed().as_secs_f64()) }

impl Dev {
    fn round(&mut self, saved: &BTreeMap<PathBuf, bool>, all: &BTreeMap<PathBuf, Seen>) -> Done<()> {
        let from = Instant::now();
        let mut mended = std::mem::take(&mut self.refused);
        // Read now, and not once all is built: what is saved meanwhile, here and in the folders, belongs together, and comes next.
        let read = composition::said_in(&self.file, self.called.as_deref());
        let mut folders: BTreeSet<PathBuf> = all.iter().filter(|(path, it)| !it.folder && path.file_name().is_some_and(|name| name == "component.json" || name == "web.json")).map(|(path, _)| path.parent().filter(|it| !it.as_os_str().is_empty()).unwrap_or(Path::new(".")).to_path_buf()).collect();
        // (Whoever has appd's clone in the same folder does not write that.)
        if let Some(checkout) = checkout().filter(|checkout| !inside(checkout, &here())) { folders.retain(|dir| !inside(&checkout, dir)); }
        // A file that is in none of them may be part of any: of a crate that two of them share. (Not one that is new: nothing went by it.)
        let others: Vec<&PathBuf> = saved.keys().filter(|path| resolved(path) != resolved(Path::new(&self.file))).collect();
        let any = others.iter().any(|path| saved[*path] && !folders.iter().any(|dir| inside(dir, path)));
        // Each stands for itself: one that cannot be built keeps no other waiting. It is tried again whenever something is saved, since what is wrong with it may be in another folder.
        let wanted: Vec<PathBuf> = folders.into_iter().filter(|dir| any || !self.done.contains(dir) || self.broken.contains(dir) || others.iter().any(|path| inside(dir, path))).collect();
        let mut fresh: Vec<String> = vec![];
        if !wanted.is_empty() {
            let names: Vec<String> = others.iter().map(|path| path.display().to_string()).collect();
            let why = if names.is_empty() { String::new() } else { format!("{} changed: ", make::in_words(&names, 2)) };
            let (built, mut failed) = make::build(&wanted, true, &building(&wanted, &why))?;
            for (artifact, said) in make::publish_each(&built, None) {
                match said {
                    Ok(it) => if it.at("created").is_true() { fresh.push(format!("{}@{}", it.at("artifact").at("name").said(), it.at("artifact").at("version").said())) },
                    Err(e) => failed.push((artifact.dir.clone(), e.message)),
                }
            }
            for dir in &wanted {
                self.done.insert(dir.clone());
                if failed.iter().any(|(it, _)| it == dir) { self.broken.insert(dir.clone()); } else { mended |= self.broken.remove(dir); }
            }
            make::not_built(&failed).iter().for_each(|line| say(line));
        }
        let outcome = read.and_then(|(name, desired)| {
            let text = desired.to_string();
            if self.applied.as_ref().map(|it| &it.text) != Some(&text) || !fresh.is_empty() { return self.release(Said { name, desired, text }, &fresh, from); }
            if mended || !wanted.is_empty() { say(&format!("{name} is {}as it was {}", if mended { "in order again, " } else { "" }, took(from))); }
            Ok(())
        });
        if let Err(e) = outcome {
            say(&e.message);
            self.refused = true;
            // What was built is seen all the same: in the application as it was.
            if let Some(it) = self.applied.clone().filter(|_| !fresh.is_empty()) { self.release(it, &fresh, from).unwrap_or_else(|e| say(&e.message)); }
        }
        Ok(())
    }
    /// Makes the application what a composition says, with what was built, and says what is new.
    fn release(&mut self, it: Said, fresh: &[String], from: Instant) -> Done<()> {
        let app = Application(it.name.clone());
        // What somebody tried things out with does not stand in their way, where it would keep a release from everybody: it is theirs alone. Nor does
        // it that something stops: half of what they write is not there yet.
        let (mut against, mut though): (HashMap<String, Wrong>, Though) = (HashMap::new(), Though::default());
        let outcome = loop {
            match app.reconcile(&it.desired, &though) {
                Ok(it) => break it,
                Err(e) if !against.contains_key(&e.code) && ["UNREADABLE", "WOULD_STOP"].contains(&e.code.as_str()) => {
                    if e.code == "UNREADABLE" { though.force = true; } else { though.stop = Some(match e.detail.at("stops") { Json::List(all) => all.iter().map(Json::said).collect::<Vec<_>>().join(","), one => one.said() }); }
                    against.insert(e.code.clone(), e);
                }
                Err(e) => return Err(format!("{} was not applied: {}", self.file, e.message).into()),
            }
        };
        // It uses what its composition names, and what its components install, in the version they name.
        let status = app.status()?;
        let fibers = status.at("fibers");
        let running: Vec<&str> = fibers.list().iter().map(|f| f.at("artifact").str()).collect();
        let runs = |one: &str| it.text.contains(&format!("\"{one}\"")) || running.contains(&one);
        let instead = |one: &str| {
            let begins = format!("{}@", name_of(one));
            let said = it.text.split('"').find(|word| word.starts_with(&begins) && word.len() > begins.len());
            said.or_else(|| running.iter().copied().find(|it| it.starts_with(&begins))).map(String::from)
        };
        let used: Vec<&str> = fresh.iter().filter(|one| runs(one)).map(|one| name_of(one)).collect();
        let was = self.applied.as_ref().map(|it| it.text.clone());
        let mut lines: Vec<String> = vec![];
        if was.is_none() { lines.push(format!("{} is at {}/{}", it.name, url(), it.name)); }
        else if was.as_ref() != Some(&it.text) { lines.push(format!("{} is as {} says now", it.name, self.file)); }
        else if !used.is_empty() { lines.push(format!("{} has the new {}", it.name, used.join(", "))); }
        if !self.refused {
            for one in fresh.iter().filter(|one| !runs(one)) {
                match instead(one) { Some(it) => lines.push(format!("{one} was built, and what runs is {it}")), None if was.is_some() => lines.push(format!("{} does not name {} yet", self.file, name_of(one))), None => {} }
            }
        }
        if against.contains_key("UNREADABLE") { lines.push("appd apply would refuse this, for what is stored here already (see the warning). To begin with nothing stored: appd dev --fresh".into()); }
        if let Some(e) = against.get("WOULD_STOP") { lines.push(format!("appd apply would refuse this: {}", e.detail.at("why").list().iter().map(Json::said).collect::<Vec<_>>().join(" "))); }
        if !lines.is_empty() {
            let what = lines.remove(0);
            let mut all = vec![format!("{what} {}", took(from))];
            all.extend(lines.iter().map(|one| format!("  {one}")));
            all.extend(says::components(fibers, &outcome, (was.as_ref() == Some(&it.text)).then_some("")));
            say(&all.join("\n"));
        }
        self.applied = Some(it);
        Ok(())
    }
}

pub fn dev(args: &Args) -> Done<()> {
    keep(Path::new(".appd"))?;
    carried::whole()?;
    let file = args.rest.first().cloned().map_or_else(composition::here, Ok)?;
    let secrets = args.flag("secrets").map(String::from);
    let mut dev = Dev { file, called: args.flag("as").map(String::from), done: BTreeSet::new(), broken: BTreeSet::new(), applied: None, refused: false };
    let data = kept_in(args.flag("data"));
    host::hosting(args, &[("APPD_DEV_BUILDS", "1")], move |_| {
        make::publish_defaults(None, None)?;
        if let Some(file) = &secrets { crate::ask::provide(file)?; }
        crate::ask::opened()?;
        let mut watch = Watch::of(Path::new("."), &data);
        let mut were = look(&BTreeMap::new(), &data);
        dev.round(&BTreeMap::new(), &were)?;
        // One round after the other. What is saved during one waits for its end, and is one round then, however much it is.
        loop {
            // (What cargo wrote down for itself is no news.)
            for (path, it) in look(&were, &data) { if path.file_name().is_some_and(|name| name == "Cargo.lock") { were.insert(path, it); } }
            watch.next();
            let are = look(&were, &data);
            let saved = news(&were, &are);
            were = are;
            if !saved.is_empty() { dev.round(&saved, &were).unwrap_or_else(|e| say(&e.message)); }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(bytes: u64, inode: u64, holds: Option<u8>) -> Seen { Seen { folder: false, bytes, at: None, inode, holds: holds.map(|n| [n; 32]) } }
    #[test]
    fn a_file_is_news_where_it_is_not_what_it_was() {
        let all = |of: &[(&str, Seen)]| of.iter().map(|(name, it)| (PathBuf::from(name), it.clone())).collect::<BTreeMap<_, _>>();
        let were = all(&[("same", seen(1, 1, None)), ("written again", seen(1, 1, Some(7))), ("saved", seen(1, 1, Some(7))), ("never read", seen(1, 1, None)), ("gone", seen(1, 1, None))]);
        let are = all(&[("same", seen(1, 1, None)), ("written again", seen(1, 2, Some(7))), ("saved", seen(1, 2, Some(8))), ("never read", seen(1, 2, Some(7))), ("new", seen(1, 1, None))]);
        let said: Vec<(String, bool)> = news(&were, &are).into_iter().map(|(path, was)| (path.display().to_string(), was)).collect();
        assert_eq!(said, [("gone".into(), true), ("never read".into(), true), ("new".into(), false), ("saved".into(), true)]);
    }
    #[test]
    fn what_the_host_keeps_is_left_out_wherever_that_is() {
        let within = |said: Option<&str>, path: &str| is_kept(&kept_in(said), Path::new(path));
        assert!(within(Some("stored"), "stored/one") && within(Some("./a/../stored/"), "stored/one") && within(Some(&here().join("stored").display().to_string()), "stored/one"));
        assert!(!within(Some("stored"), "stored-books/one") && !within(Some("."), "books/one") && !within(Some("/elsewhere"), "books/one") && !within(None, "books/one"));
    }
    #[test]
    fn it_hears_of_a_file_in_a_folder_that_was_not_there() {
        let at = std::env::temp_dir().join(format!("appd-watch-{}", std::process::id()));
        for folder in ["target", "stored/files"] { fs::create_dir_all(at.join(folder)).unwrap(); }
        let mut watch = Watch::of(&at, Path::new("stored"));
        let (said, hears) = channel();
        std::thread::spawn(move || while { watch.next(); said.send(()).is_ok() } {});
        let news = |within: u64| hears.recv_timeout(Duration::from_millis(within)).is_ok();
        while news(500) {}
        fs::create_dir(at.join("books")).unwrap();
        assert!(news(5000));
        while news(500) {}
        fs::write(at.join("books/one"), "1").unwrap();
        assert!(news(5000));
        while news(500) {}
        // What tools leave is no news, nor what the host keeps.
        for file in ["target/one", "stored/files/one"] { fs::write(at.join(file), "1").unwrap(); }
        assert!(!news(1000));
        fs::remove_dir_all(&at).unwrap();
    }
}
