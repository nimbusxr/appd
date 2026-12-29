//! What a node needs of the machine it is on, from whoever runs this module.
use rusqlite::{Connection, MAIN_DB};
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::ops::{Deref, DerefMut};
use std::sync::LockResult;
use std::time::Duration;

#[link(wasm_import_module = "host")]
extern "C" {
    /// The time by the clock on the wall, and by one that only goes forward, in milliseconds.
    fn now() -> f64;
    fn since() -> f64;
    fn fill(into: *mut u8, len: usize);
    fn log(line: *const u8, len: usize);
    fn nap(ms: u32);
    /// Wait until somebody let go of something (`free`), and say that somebody did.
    fn freed();
    fn free();
    /// Call `part` with this so many times, all at the same time, and wait for all of it.
    fn together_of(times: u32, work: *const ());
}

thread_local! { static SERVER: Cell<bool> = const { Cell::new(false) }; }
/// This is a server's: people wait for it, and it is there all the time.
pub fn serve(server: bool) {
    SERVER.with(|it| it.set(server));
}
pub fn server() -> bool {
    SERVER.with(Cell::get)
}

/// How many requests to the origin go at the same time while a node catches up. In a browser they go
/// one after the other: each has a stack of its own, and a phone has other things to do.
pub fn at_once() -> usize {
    if server() { 8 } else { 1 }
}

thread_local! { static LATER: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) }; }
/// Nothing goes on beside anything else here: it is done at the end of the next round (`tick`).
pub fn beside(_: impl Fn() -> bool + 'static, work: impl FnOnce() + 'static) {
    LATER.with(|later| later.borrow_mut().push(Box::new(work)));
}
pub(super) fn what_was_left_for_later() {
    for work in LATER.with(RefCell::take) {
        work();
    }
}
/// Something that takes long is in everybody's way: whoever asked something meanwhile goes on first.
pub fn give_way() {
    super::paused(|| unsafe { nap(0) });
}

/// What several calls do at the same time.
struct Work<'a>(&'a (dyn Fn() + Sync));
/// Do this so many times over, all at the same time: one of them goes on where another waits.
pub fn together(times: usize, work: &(dyn Fn() + Sync)) {
    if times < 2 {
        return work();
    }
    let work = Work(work);
    super::paused(|| unsafe { together_of(times as u32, (&raw const work).cast()) });
}
/// # Safety
/// `work` is what `together` is waiting for.
#[no_mangle]
unsafe extern "C" fn part(work: *const ()) {
    super::begin();
    ((*work.cast::<Work>()).0)();
}

/// How long what is held here goes without asking the origin whether there is anything new. Longer in a
/// browser: many look in for a moment and never come back.
pub fn fresh_ms() -> u64 {
    if server() { 5_000 } else { 60_000 }
}

pub fn now_ms() -> u64 {
    unsafe { now() as u64 }
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Instant(f64);
impl Instant {
    pub fn now() -> Instant {
        Instant(unsafe { since() })
    }
    pub fn elapsed(&self) -> Duration {
        Duration::from_secs_f64((unsafe { since() } - self.0).max(0.0) / 1000.0)
    }
}

pub fn random(into: &mut [u8]) -> Result<(), String> {
    unsafe { fill(into.as_mut_ptr(), into.len()) };
    Ok(())
}

pub fn say(line: &str) {
    unsafe { log(line.as_ptr(), line.len()) }
}

/// A component asked to wait. In a browser the whole worker would.
pub fn rest(time: Duration) -> Result<(), String> {
    if !server() {
        return Err("[503] offline: nothing waits in a browser".into());
    }
    super::waiting(|| unsafe { nap(time.as_millis() as u32) });
    Ok(())
}

// What is held for a moment and never while a call is put aside: another call that needed it then could
// not wait for it. That nobody does is checked wherever a call may be put aside (`super::waiting`,
// `Held::lock`), not only when two of them meet.
thread_local! { static BRIEFLY: Cell<u32> = const { Cell::new(0) }; }
#[track_caller]
pub(super) fn let_go_of_all() {
    assert_eq!(BRIEFLY.with(Cell::get), 0, "what is held for a moment is let go of before a call is put aside");
}
pub struct Brief<G>(G);
impl<G> Brief<G> {
    fn new(it: G) -> LockResult<Brief<G>> {
        BRIEFLY.with(|n| n.set(n.get() + 1));
        Ok(Brief(it))
    }
}
impl<G> Drop for Brief<G> {
    fn drop(&mut self) {
        BRIEFLY.with(|n| n.set(n.get() - 1));
    }
}
impl<G: Deref> Deref for Brief<G> {
    type Target = G::Target;
    fn deref(&self) -> &G::Target {
        &self.0
    }
}
impl<G: DerefMut> DerefMut for Brief<G> {
    fn deref_mut(&mut self) -> &mut G::Target {
        &mut self.0
    }
}

/// `std::sync::Mutex`, where there is one thread.
#[derive(Default)]
pub struct Mutex<T>(RefCell<T>);
/// `std::sync::RwLock`, where there is one thread.
#[derive(Default)]
pub struct RwLock<T>(RefCell<T>);
// SAFETY: this module has one thread.
unsafe impl<T> Sync for Mutex<T> {}
unsafe impl<T> Sync for RwLock<T> {}
pub type MutexGuard<'a, T> = Brief<RefMut<'a, T>>;
impl<T> Mutex<T> {
    pub const fn new(it: T) -> Mutex<T> {
        Mutex(RefCell::new(it))
    }
    #[track_caller]
    pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
        Brief::new(self.0.borrow_mut())
    }
}
impl<T> RwLock<T> {
    pub const fn new(it: T) -> RwLock<T> {
        RwLock(RefCell::new(it))
    }
    #[track_caller]
    pub fn read(&self) -> LockResult<Brief<Ref<'_, T>>> {
        Brief::new(self.0.borrow())
    }
    #[track_caller]
    pub fn write(&self) -> LockResult<Brief<RefMut<'_, T>>> {
        Brief::new(self.0.borrow_mut())
    }
}

/// `std::sync::Condvar`, for calls that are put aside.
#[derive(Default)]
pub struct Condvar(());
impl Condvar {
    pub const fn new() -> Condvar {
        Condvar(())
    }
    pub fn notify_all(&self) {
        let_go();
    }
}
/// Let go of what is held until something may have changed, and take it again.
pub fn wait<'a, T>(_: &Condvar, all: &'a Mutex<T>, held: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
    drop(held);
    until_let_go();
    all.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! { static WAITING: Cell<u32> = const { Cell::new(0) }; }
fn until_let_go() {
    WAITING.with(|n| n.set(n.get() + 1));
    super::waiting(|| unsafe { freed() });
    WAITING.with(|n| n.set(n.get() - 1));
}
fn let_go() {
    if WAITING.with(Cell::get) > 0 {
        unsafe { free() }
    }
}

/// What one call has at a time, and may take again while it has it: a lock, for calls that are put
/// aside where threads would wait. A call that began as something else's (`machine::asked`) is that one.
pub struct Held<T> {
    by: Cell<u32>,
    times: Cell<u32>,
    it: T,
}
// SAFETY: this module has one thread.
unsafe impl<T> Sync for Held<T> {}
unsafe impl<T> Send for Held<T> {}

impl<T> Held<T> {
    pub fn new(it: T) -> Held<T> {
        Held { by: Cell::new(0), times: Cell::new(0), it }
    }
    #[track_caller]
    pub fn lock(&self) -> Holding<'_, T> {
        let me = super::call();
        if !self.is_mine() {
            let_go_of_all();
        }
        while self.times.get() > 0 && self.by.get() != me {
            until_let_go();
        }
        self.by.set(me);
        self.times.set(self.times.get() + 1);
        Holding(self)
    }
    /// The call that is going on has it.
    pub fn is_mine(&self) -> bool {
        self.times.get() > 0 && self.by.get() == super::call()
    }
}
pub struct Holding<'a, T>(&'a Held<T>);
impl<T> Deref for Holding<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0.it
    }
}
impl<T> Drop for Holding<'_, T> {
    fn drop(&mut self) {
        self.0.times.set(self.0.times.get() - 1);
        if self.0.times.get() == 0 {
            let_go();
        }
    }
}

/// One at a time.
pub struct Turn(Held<()>);
impl Default for Turn {
    fn default() -> Turn {
        Turn(Held::new(()))
    }
}
impl Turn {
    pub fn take(&self) -> Holding<'_, ()> {
        self.0.lock()
    }
    /// The same, if it comes within this time.
    pub fn take_within(&self, time: Duration) -> Option<Holding<'_, ()>> {
        let began = Instant::now();
        while self.is_taken() && !self.0.is_mine() {
            if began.elapsed() >= time {
                return None;
            }
            super::waiting(|| unsafe { nap(20) });
        }
        Some(self.take())
    }
    pub fn is_taken(&self) -> bool {
        self.0.times.get() > 0
    }
}

thread_local! { static IMAGE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
/// The database as the host kept it; empty, if it kept none.
pub fn keep_image(image: Vec<u8>) {
    IMAGE.with(|kept| *kept.borrow_mut() = image);
}

/// Open the database the host kept. It is held in memory as it is on disk, one page after the
/// other, so that what changed of it can be kept again (`super::unkept`).
pub fn database(_: &str) -> rusqlite::Result<Connection> {
    let mut image = IMAGE.with(|kept| kept.take());
    let mut db = Connection::open_in_memory()?;
    if image.is_empty() {
        db.execute_batch("CREATE TABLE first (it); DROP TABLE first;")?;
        image = db.serialize(MAIN_DB)?.to_vec();
    }
    db.deserialize_read_exact(MAIN_DB, &image[..], image.len(), false)?;
    Ok(db)
}

// What SQLite itself needs of a system.
#[no_mangle]
extern "C" fn sqlite_wasm_sleep(_: u32) {}
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_now_ms(out: *mut i64) -> i32 {
    *out = now() as i64;
    0
}
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_random(into: *mut u8, len: usize) -> i32 {
    fill(into, len);
    0
}
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_tz_offset(_: i64, out: *mut i32) -> i32 {
    *out = 0;
    0
}
