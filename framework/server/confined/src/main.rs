//! Starts a program that can do only what it was started for (ADR 90): it reads and writes under the
//! paths named here, starts no other program, and has the system calls of `calls.rs`.
//!
//!   appd-confined [--read <path>]... [--write <path>]... -- <program> [<argument>]...
//!
//! It becomes the program, under the same process id. None of it can be undone from inside, and it
//! holds for whatever the program starts. `--try` in place of a program: tries what a program should
//! not be able to do, and says what came of it.
#[cfg(target_os = "linux")]
mod calls;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod filter;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
fn main() {
    let (mut read, mut write, mut of) = (vec![], vec![], std::env::args().skip(1));
    let program: Vec<String> = loop {
        match of.next().as_deref() {
            Some("--read") => read.extend(of.next()),
            Some("--write") => write.extend(of.next()),
            Some("--try") => break vec![],
            Some("--") => break of.by_ref().collect(),
            _ => end("appd-confined [--read <path>]... [--write <path>]... -- <program> [<argument>]..."),
        }
    };
    if program.is_empty() {
        // Held to what a program is held to: this one itself, whose code is another to try to start.
        let itself = std::env::current_exe().unwrap_or_else(|why| end(&why.to_string()));
        let code = std::fs::read(&itself).unwrap_or_else(|why| end(&why.to_string()));
        linux::confine(&read, &write, itself.to_str()).unwrap_or_else(|why| end(&why));
        println!("{}", linux::tried(&code));
    } else {
        linux::confine(&read, &write, program.first().map(String::as_str)).unwrap_or_else(|why| end(&why));
        end(&linux::become_it(&program));
    }
}

#[cfg(target_os = "linux")]
fn end(why: &str) -> ! {
    eprintln!("[confined] {why}");
    std::process::exit(2)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("[confined] this is for Linux");
    std::process::exit(2)
}
