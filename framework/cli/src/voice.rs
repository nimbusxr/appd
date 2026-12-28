//! What this command says while it works. How far something has come stands there until the next is said, in a terminal; in a file it
//! is said every five seconds.
use crate::make::{in_words, Told};
use crate::places::near;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

struct Voice { passes: bool, lately: Option<Instant> }
static VOICE: Mutex<Voice> = Mutex::new(Voice { passes: false, lately: None });

fn terminal() -> bool { std::io::stderr().is_terminal() }
fn wide() -> usize {
    let mut size = libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: the call writes a `winsize` into one of ours.
    let is = unsafe { libc::ioctl(2, libc::TIOCGWINSZ, &mut size) } == 0;
    if is && size.ws_col > 1 { size.ws_col as usize } else { 100 }
}
fn write(voice: &mut Voice, text: &str) {
    let _ = write!(std::io::stderr(), "{}{text}", if voice.passes { "\r\x1b[K" } else { "" });
    voice.passes = false;
}
pub fn say(what: &str) { speak(what, false); }
fn speak(what: &str, passing: bool) {
    let mut voice = VOICE.lock().unwrap();
    let terminal = terminal();
    if passing && !terminal && voice.lately.is_some_and(|then| then.elapsed().as_secs() < 5) { return; }
    let line = format!("[appd] {what}");
    if passing && terminal { write(&mut voice, &line.chars().take(wide() - 1).collect::<String>()); } else { write(&mut voice, &format!("{line}\n")); }
    voice.passes = passing && terminal;
    voice.lately = Some(Instant::now());
}
/// What somebody else says meanwhile, as it is.
pub fn aside(text: &str) { write(&mut VOICE.lock().unwrap(), text); }
/// Says at once what is built now, and why, and then how much of it is left: whoever builds it tells that.
pub fn building(dirs: &[PathBuf], why: &str) -> impl Fn(Told) + Sync {
    let names: Vec<String> = dirs.iter().map(|dir| near(dir)).collect();
    let it = format!("{why}building {}", if dirs.len() > 3 { format!("{} components", dirs.len()) } else { in_words(&names, usize::MAX) });
    if !dirs.is_empty() { speak(&it, terminal()); }
    move |told| match told { Told::Left(0) => aside(""), Told::Left(left) => speak(&format!("{it}, {left} left"), true), Told::Text(text) => aside(text) }
}
