//! What this program carries (build.rs): the host that workerd runs, what an application starts with, and what a component or a web
//! app is given when it is built.
use crate::ask::Done;
use crate::places::kept;
use std::fs;
use std::path::PathBuf;

include!(concat!(env!("OUT_DIR"), "/carried.rs"));

/// This program was built with all of it.
pub fn whole() -> Done<()> {
    if WHOLE { Ok(()) } else { Err("this program was built without the host it is to run: node framework/cli/build.mjs builds both".into()) }
}
/// Puts what workerd reads where it can read it, and says where that is. Another version's is taken away: whoever runs that has read it.
pub fn host() -> Done<PathBuf> {
    whole()?;
    let all = kept("host");
    let at = all.join(FINGERPRINT);
    if at.exists() { return Ok(at); }
    // It is there whole or not at all, though several are started at once.
    let own = all.join(format!("{FINGERPRINT}.{}", std::process::id()));
    let said = |e: std::io::Error| format!("{}: {e}", own.display());
    for (name, bytes) in HOST {
        let file = own.join(name);
        fs::create_dir_all(file.parent().unwrap_or(&own)).and_then(|()| fs::write(&file, bytes)).map_err(said)?;
    }
    if let Err(e) = fs::rename(&own, &at) {
        let _ = fs::remove_dir_all(&own);
        if !at.exists() { return Err(format!("{}: {e}", at.display()).into()); }
    }
    for old in fs::read_dir(&all).into_iter().flatten().flatten().filter(|old| !old.file_name().to_string_lossy().starts_with(FINGERPRINT)) { let _ = fs::remove_dir_all(old.path()); }
    Ok(at)
}
