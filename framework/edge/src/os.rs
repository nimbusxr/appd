//! What a node needs of the machine it is on: the time, randomness, files, and threads that wait.
//! (Inside another program: inside/os.rs.)
use crate::store::private;
use rusqlite::Connection;
use std::sync::TryLockError;
pub use std::sync::{Condvar, Mutex, MutexGuard, RwLock};
pub use std::time::Instant;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How many requests to the origin are under way at once, when there is much to send or to fetch.
pub fn at_once() -> usize {
    8
}
/// Do this so many times over, all at the same time.
pub fn together(times: usize, work: &(dyn Fn() + Sync)) {
    std::thread::scope(|scope| {
        for _ in 1..times {
            scope.spawn(work);
        }
        work();
    });
}

/// Something that takes long goes on by itself, and may be in somebody's way: it waits for as long as it is.
pub fn give_way(to: impl Fn() -> bool) {
    while to() {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// (In a test nothing begins because time went by: what is waited for there has to happen.)
const A_FEW_SECONDS: Duration = Duration::from_secs(if cfg!(test) { 3_600 } else { 5 });
/// Do this beside everything else, as soon as `when` says so, and after a few seconds whatever it says.
pub fn beside(when: impl Fn() -> bool + Send + 'static, work: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().stack_size(crate::http::STACK).spawn(move || {
        let since = Instant::now();
        while !when() && since.elapsed() < A_FEW_SECONDS {
            std::thread::sleep(Duration::from_millis(50));
        }
        work();
    });
}

/// How long what is held here goes without asking the origin whether there is anything new.
pub fn fresh_ms() -> u64 {
    5_000
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn random(into: &mut [u8]) -> Result<(), String> {
    getrandom::fill(into).map_err(|e| e.to_string())
}

/// One line for whoever runs this program.
pub fn say(line: &str) {
    eprintln!("{line}");
}

/// A component asked to wait.
pub fn rest(time: Duration) -> Result<(), String> {
    std::thread::sleep(time);
    Ok(())
}

/// Let go of what is held until something changed, and take it again.
pub fn wait<'a, T>(changed: &Condvar, _: &'a Mutex<T>, held: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
    changed.wait(held).unwrap_or_else(|e| e.into_inner())
}

/// What one thread has at a time, and may take again while it has it.
pub type Held<T> = parking_lot::ReentrantMutex<T>;

/// One at a time.
#[derive(Default)]
pub struct Turn(Mutex<()>);
impl Turn {
    pub fn take(&self) -> MutexGuard<'_, ()> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// The same, if it comes within this time.
    pub fn take_within(&self, time: Duration) -> Option<MutexGuard<'_, ()>> {
        let began = Instant::now();
        loop {
            match self.0.try_lock() {
                Ok(it) => return Some(it),
                Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
                Err(TryLockError::WouldBlock) if began.elapsed() >= time => return None,
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    }
    pub fn is_taken(&self) -> bool {
        self.0.try_lock().is_err()
    }
}

/// Open the database kept in this file, which only whoever runs this program can read.
pub fn database(path: &str) -> rusqlite::Result<Connection> {
    let path = std::path::Path::new(path);
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    // (What SQLite keeps beside it, it makes the same.)
    let _ = private(path);
    Connection::open(path)
}
