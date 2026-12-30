//! The systems outside that the servers of a building ask by themselves, with their addresses and keys: a file that the operator puts on each of them,
//! `outside.json`. What may be in it `own` says, in framework/core/src/outside.rs. It is read here before a server starts
//! (framework/server/keeper.sh), so that whoever wrote it finds in the log what is wrong with it. The server reads it itself, and is handed nothing from here.
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;

use appd_core::{outside::own, sign::canonical};
use serde_json::{Value, json};

/// What it says, as a text that is the same for two files that say the same; nothing where there is no such file. Or why no server starts with it, in
/// words with no key in them.
pub fn read(file: &str) -> Result<Option<String>, String> {
    if matches!(std::fs::metadata(file), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Ok(None);
    }
    let cannot = |e: std::io::Error| format!("{file} cannot be read: {e}. It has to belong to the user that appd runs as (10001), or to its group");
    let mode = std::fs::metadata(file).map_err(cannot)?.permissions().mode();
    // (Its group may read it: that is how Kubernetes hands a file to somebody who is not root.)
    if mode & 0o007 != 0 {
        return Err(format!("everybody on this machine may read {file} or write to it, and it is for keys: chmod o= takes that away"));
    }
    // (Where JSON breaks off is said by line and column, and never with what is there.)
    let said: Value = serde_json::from_slice(&std::fs::read(file).map_err(cannot)?).map_err(|e| format!("{file} is no JSON: {e}"))?;
    let all = own(&said).map_err(|why| format!("{file}: {why}"))?;
    Ok((!all.is_empty()).then(|| canonical(&json!(all))))
}
