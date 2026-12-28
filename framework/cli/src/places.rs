//! Where things are: what appd keeps for whoever builds an application, what came with this program, and the files somebody means.
use crate::ask::{set, Done};
use crate::carried;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Something of what appd keeps for whoever builds an application. That is in a folder `.appd` beside it: what their host has, the key they manage
/// it with, what was built. A host has it where it is started (`keep`); whatever else is run goes by the nearest, from where it is run upwards.
pub fn kept(what: &str) -> PathBuf {
    let here = here();
    here.ancestors().map(|at| at.join(".appd")).find(|at| at.exists()).unwrap_or_else(|| here.join(".appd")).join(what)
}
/// Makes that folder, if it is not there. Git leaves it alone: there is a key in it.
pub fn keep(at: &Path) -> Done<()> {
    let ignored = at.join(".gitignore");
    fs::create_dir_all(at).and_then(|()| if ignored.exists() { Ok(()) } else { fs::write(ignored, "*\n") }).map_err(|e| format!("{}: {e}", at.display()).into())
}
pub fn here() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}
/// A path from here, without `.` and `..` in it.
pub fn resolved(path: &Path) -> PathBuf {
    resolved_from(&here(), path)
}
pub fn resolved_from(from: &Path, path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in from.join(path).components() {
        match part { Component::CurDir => {} Component::ParentDir => { out.pop(); } part => out.push(part) }
    }
    out
}
/// A path as whoever runs this would write it.
pub fn near(path: &Path) -> String {
    let whole = resolved(path);
    match whole.strip_prefix(here()) { Ok(it) if it.as_os_str().is_empty() => ".".into(), Ok(it) => it.display().to_string(), Err(_) => whole.display().to_string() }
}
/// Puts a file there whole, so that nobody reads half of it.
pub fn put(at: &Path, what: &[u8]) -> Done<()> {
    let own = PathBuf::from(format!("{}.{}", at.display(), std::process::id()));
    fs::write(&own, what).and_then(|()| fs::rename(&own, at)).map_err(|e| format!("{}: {e}", at.display()).into())
}

/// Where appd itself is being worked on: the checkout whose `framework/cli/appd` started this. Nobody else has one.
pub fn checkout() -> Option<PathBuf> {
    set("APPD_CHECKOUT").map(PathBuf::from)
}
/// What came with this program lies in `lib` beside it.
fn beside() -> PathBuf {
    std::env::current_exe().and_then(fs::canonicalize).ok().and_then(|it| Some(it.parent()?.join("lib"))).unwrap_or_default()
}
/// The program that runs the host. APPD_WORKERD names another.
pub fn workerd() -> Done<PathBuf> {
    if let Some(at) = set("APPD_WORKERD") { return Ok(at.into()); }
    // (In a checkout it is where npm put it, by the names npm has for a system and its processor.)
    let named = format!("node_modules/@cloudflare/workerd-{}-{}/bin/workerd", if cfg!(target_os = "macos") { "darwin" } else { "linux" }, if cfg!(target_arch = "aarch64") { "arm64" } else { "64" });
    let at = checkout().map_or_else(|| beside().join("workerd"), |at| at.join(named));
    if at.exists() { return Ok(at); }
    Err(format!("workerd belongs beside this program, and is not at {}: take what you downloaded as a whole, or name workerd {} in APPD_WORKERD", at.display(), carried::WORKERD).into())
}
/// Where what an application's team builds with finds what came with appd: esbuild, and the SDK for web apps with what draws in React.
pub fn ours() -> Vec<(&'static str, String)> {
    let (tools, modules) = checkout().map_or_else(|| (beside().join("bin"), beside().join("node_modules")), |at| (at.join("node_modules/.bin"), at.join("node_modules")));
    let with = |ours: &Path, name| set(name).map_or(ours.display().to_string(), |theirs| format!("{}:{theirs}", ours.display()));
    vec![("PATH", with(&tools, "PATH")), ("NODE_PATH", modules.display().to_string())]
}

/// What tools leave in a folder, and nobody wrote: no component is looked for there, and what changes there is no news.
pub fn left(name: &str) -> bool {
    (name.len() > 1 && name.starts_with('.')) || ["node_modules", "target", "build", "dist"].contains(&name)
}
/// Whether something of what tools leave is part of this path.
pub fn is_left(path: &Path) -> bool {
    path.components().any(|part| matches!(part, Component::Normal(name) if left(&name.to_string_lossy())))
}
/// The files and folders in one, and in those below it, each by its path from there and in the order of their names. `skip`: what is not looked at, by its name.
pub fn within(at: &Path, skip: &dyn Fn(&str) -> bool) -> Vec<(PathBuf, fs::Metadata)> {
    fn look(root: &Path, at: &Path, skip: &dyn Fn(&str) -> bool, all: &mut Vec<(PathBuf, fs::Metadata)>) {
        let mut names: Vec<_> = fs::read_dir(root.join(at)).into_iter().flatten().flatten().map(|it| it.file_name()).filter(|name| !skip(&name.to_string_lossy())).collect();
        names.sort();
        for name in names {
            let path = at.join(name);
            // (A link to a folder is not followed: it may lead back here.)
            let Ok(link) = fs::symlink_metadata(root.join(&path)) else { continue };
            let is = if link.is_symlink() { match fs::metadata(root.join(&path)) { Ok(it) if it.is_file() => it, _ => continue } } else { link };
            let deeper = is.is_dir();
            all.push((path.clone(), is));
            if deeper { look(root, &path, skip, all); }
        }
    }
    let mut all = vec![];
    look(at, Path::new(""), skip, &mut all);
    all
}
/// What a path names that may be a pattern (`apps/*/components`): `*`, `?` and `{a,b}` within a name, `**` for any number of folders.
pub fn matching(pattern: &str) -> Vec<PathBuf> {
    let whole = resolved(Path::new(pattern));
    let mut found = vec![PathBuf::new()];
    for part in whole.components() {
        let name = part.as_os_str().to_string_lossy().to_string();
        found = if name == "**" {
            found.iter().flat_map(|at| std::iter::once(at.clone()).chain(within(at, &|name| name.starts_with('.')).into_iter().filter(|(_, is)| is.is_dir()).map(|(path, _)| at.join(path)))).collect()
        } else if name.contains(['*', '?', '{']) {
            found.iter().flat_map(|at| fs::read_dir(at).into_iter().flatten().flatten().map(|it| it.path()).collect::<Vec<_>>())
                .filter(|path| { let its = path.file_name().unwrap_or_default().to_string_lossy(); (!its.starts_with('.') || name.starts_with('.')) && spread(&name).iter().any(|one| fits(one, &its)) }).collect()
        } else {
            found.into_iter().map(|at| at.join(part)).collect()
        };
    }
    found.retain(|at| at.exists());
    found.sort();
    found.dedup();
    found
}
/// `{a,b}.json` as each of the names it stands for.
fn spread(name: &str) -> Vec<String> {
    let Some((before, rest)) = name.split_once('{') else { return vec![name.into()] };
    let Some((either, after)) = rest.split_once('}') else { return vec![name.into()] };
    either.split(',').flat_map(|one| spread(&format!("{before}{one}{after}"))).collect()
}
fn fits(pattern: &str, name: &str) -> bool {
    match (pattern.chars().next(), name.chars().next()) {
        (None, None) => true,
        (Some('*'), _) => fits(&pattern[1..], name) || name.chars().next().is_some_and(|c| fits(pattern, &name[c.len_utf8()..])),
        (Some('?'), Some(c)) => fits(&pattern[1..], &name[c.len_utf8()..]),
        (Some(a), Some(b)) if a == b => fits(&pattern[a.len_utf8()..], &name[b.len_utf8()..]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_fits_a_pattern() {
        for (pattern, name, is) in [("*", "books", true), ("*.json", "web.json", true), ("*.json", "web.jsonc", false), ("b?oks", "books", true), ("a*c*e", "abcde", true), ("a*c", "abcd", false), ("é*", "ecole", false), ("é*", "élan", true)] {
            assert_eq!(fits(pattern, name), is, "{pattern} {name}");
        }
        assert_eq!(spread("{a,b}{1,2}.json"), ["a1.json", "a2.json", "b1.json", "b2.json"]);
    }
    #[test]
    fn what_tools_leave_is_no_news() {
        for (path, is) in [("books/src/lib.rs", false), ("books/target/x", true), (".appd/data", true), ("web/dist", true), ("distance/x", false), ("./books", false)] { assert_eq!(is_left(Path::new(path)), is, "{path}"); }
    }
}
