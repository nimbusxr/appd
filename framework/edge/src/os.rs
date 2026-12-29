//! What a node needs of the machine it is on: the time, randomness, files, and threads that wait.
//! (Inside another program: inside/os.rs.)
use crate::store::private;
use rusqlite::Connection;
use std::sync::TryLockError;
pub use std::sync::{Condvar, Mutex, MutexGuard, RwLock};
pub use std::time::Instant;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A program is on the device of whoever uses it. (inside/os.rs has the edge server.)
pub fn server() -> bool {
    false
}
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

/// Something that takes long is in nobody's way here: it has threads of its own, which come last (`Thread`).
pub fn give_way() {}

/// A thread that does what nobody waits for yet. The system gives it what everybody else on this machine leaves of the processors: a phone
/// keeps its fast ones for what somebody sees.
pub struct Thread(usize);
impl Thread {
    /// This one, from now on.
    #[cfg(target_vendor = "apple")]
    pub fn comes_last() -> Thread {
        // SAFETY: both are about the thread that calls them.
        unsafe {
            libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0);
            Thread(libc::pthread_self() as usize)
        }
    }
    #[cfg(not(target_vendor = "apple"))]
    pub fn comes_last() -> Thread {
        // SAFETY: it says the number of the thread that calls it.
        let me = Thread(unsafe { libc::gettid() } as usize);
        me.nice(10);
        me
    }
    #[cfg(not(target_vendor = "apple"))]
    fn nice(&self, to: i32) {
        // SAFETY: a number that is no thread any more is refused.
        unsafe { libc::setpriority(libc::PRIO_PROCESS, self.0 as _, to) };
    }
    /// Does a thread that comes last come sooner again when somebody waits for it? Linux lets a program only be less in the way, never
    /// more, unless it was allowed to; on Android every app is.
    pub fn may_hurry() -> bool {
        #[cfg(target_vendor = "apple")]
        return true;
        #[cfg(not(target_vendor = "apple"))]
        std::thread::spawn(|| {
            let me = Thread::comes_last();
            me.nice(0);
            // SAFETY: it asks for a number.
            unsafe { libc::getpriority(libc::PRIO_PROCESS, me.0 as _) == 0 }
        }).join().unwrap_or(false)
    }
    /// Somebody waits for what it does, for as long as this is kept: it comes when their own would.
    #[cfg(target_vendor = "apple")]
    pub fn hurries(&self) -> impl Drop + Send {
        extern "C" {
            fn pthread_override_qos_class_start_np(thread: libc::pthread_t, class: libc::qos_class_t, relative: libc::c_int) -> *mut libc::c_void;
            fn pthread_override_qos_class_end_np(started: *mut libc::c_void) -> libc::c_int;
        }
        struct Hurry(usize);
        impl Drop for Hurry {
            fn drop(&mut self) {
                // SAFETY: it was started below, and is ended once.
                unsafe { pthread_override_qos_class_end_np(self.0 as _) };
            }
        }
        // SAFETY: these threads never end.
        Hurry(unsafe { pthread_override_qos_class_start_np(self.0 as _, libc::qos_class_t::QOS_CLASS_USER_INITIATED, 0) } as usize)
    }
    #[cfg(not(target_vendor = "apple"))]
    pub fn hurries(&self) -> impl Drop + Send {
        struct Hurry(Thread);
        impl Drop for Hurry {
            fn drop(&mut self) {
                self.0.nice(10);
            }
        }
        self.nice(0);
        Hurry(Thread(self.0))
    }
}

/// (In a test nothing begins because time went by: what is waited for there has to happen.)
const A_FEW_SECONDS: Duration = Duration::from_secs(if cfg!(test) { 3_600 } else { 5 });
/// Do this beside everything else, as soon as `when` says so, and after a few seconds whatever it says.
pub fn beside(when: impl Fn() -> bool + Send + 'static, work: impl FnOnce() + Send + 'static) {
    let _goes_on = std::thread::Builder::new().stack_size(crate::http::STACK).spawn(move || {
        let since = Instant::now();
        while !when() && since.elapsed() < A_FEW_SECONDS {
            std::thread::sleep(Duration::from_millis(50));
        }
        work();
    });
    #[cfg(test)]
    BESIDE.with(|all| all.borrow_mut().extend(_goes_on.ok()));
}
#[cfg(test)]
thread_local! { static BESIDE: std::cell::RefCell<Vec<std::thread::JoinHandle<()>>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// Until all is over that this test had done beside it. (It goes on after the node is gone for which it is done.)
#[cfg(test)]
pub(crate) fn until_nothing_goes_on_beside() {
    for one in BESIDE.with(std::cell::RefCell::take) {
        one.join().unwrap();
    }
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
