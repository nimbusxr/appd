//! What a component that was built for a system finds instead of one.
//!
//! The standard libraries of Go, Kotlin, C#, Swift and others expect a system that tells the
//! time and gives out randomness, and the modules their compilers make ask for one by the names
//! of WASI (`wasi_snapshot_preview1`). A component has no system. So before such a module is
//! published this one is joined to it (`sdk/wasi/join`), and what comes out asks for the same five
//! functions as any other component, and for nothing else: the check a host makes of a
//! component is the same, and so is the sandbox.
//!
//!   the time        the request's: what the host says it was when the request began, the same
//!                   when the request is run again. It moves on by a microsecond each time it
//!                   is looked at, and by as long as the component sleeps
//!   randomness      a stream that follows from an id the host gives the request, likewise
//!   standard output what is written there is logged
//!   what was used   whether the component looked at the time in this request, and whether it took
//!                   randomness, now or ever: a host that remembers what it said goes by that
//!   everything else there are no files, no arguments, no variables and no network: the joiner
//!                   answers all of those with "not permitted"
//!
//! What this module keeps lies in the component's memory, past the end of what the component is
//! told there is, and is moved when that grows: an address here is not one there. It reads and
//! writes what is the component's through the functions below, which the joiner supplies.
#![no_std]
#![allow(static_mut_refs)]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[link(wasm_import_module = "guest")]
extern "C" {
    /// Copy what is the component's to here, and back.
    fn load(theirs: u32, ours: *mut u8, len: u32);
    fn store(theirs: u32, ours: *const u8, len: u32);
    /// The address something here has for the host.
    fn place(ours: *const u8) -> u32;
}
#[link(wasm_import_module = "appd")]
extern "C" {
    // These go by addresses as the host knows them, which are the component's.
    fn call(theirs: u32, len: u32) -> u32;
    fn result_read(theirs: u32);
}

const OK: i32 = 0;
const BADF: i32 = 8;
const INVAL: i32 = 28;

/// One request at a time is handled by an instance, so this is one request's.
struct Now {
    /// `TIME`, `DICE` and `EVER`: what of this the component used.
    used: u32,
    /// Is a request being handled? A module may run before the first one, while it is made.
    during: bool,
    /// In nanoseconds.
    time: u64,
    stream: Stream,
    /// The component has asked the host for something and not read the answer yet.
    unread: bool,
    said: [u8; SAID],
    len: usize,
}
const SAID: usize = 4096;
/// It looked at a clock in this request.
const TIME: u32 = 1;
/// It took randomness in this request; `EVER`: in this one or one before, since it was started. Go
/// takes some once and has the order of its maps from it, Kotlin its `Random`: without asking again.
const DICE: u32 = 2;
const EVER: u32 = 4;
static mut NOW: Now = Now { used: 0, during: false, time: 0, stream: Stream { key: [0; 8], at: 0, block: [0; 16], left: 0 }, unread: false, said: [0; SAID], len: 0 };
fn now() -> &'static mut Now {
    unsafe { &mut NOW }
}

// ------------------------------------------------------------------ asking the host

/// What an answer to this module can be at most: a number, an id.
const ANSWER: usize = 256;
/// The longest question: a line to log, with every byte of it escaped.
const QUESTION: usize = SAID * 6 + 64;
static mut ASK: [u8; QUESTION] = [0; QUESTION];

/// Ask the host for something, and read what it answers.
fn ask(len: usize, answer: &mut [u8; ANSWER]) -> usize {
    unsafe {
        let n = call(place(ASK.as_ptr()), len as u32) as usize;
        // An answer is read whole or not at all.
        if n > ANSWER {
            return 0;
        }
        result_read(place(answer.as_mut_ptr()));
        n
    }
}
fn question(text: &[u8]) -> usize {
    unsafe { ASK[..text.len()].copy_from_slice(text) };
    text.len()
}
fn number(text: &[u8]) -> u64 {
    text.iter().filter(|b| b.is_ascii_digit()).fold(0u64, |n, b| n.wrapping_mul(10).wrapping_add(u64::from(b - b'0')))
}

// ------------------------------------------------------------------ randomness

/// ChaCha20, keyed with the id the host gave this request.
struct Stream {
    key: [u32; 8],
    at: u64,
    block: [u32; 16],
    left: usize,
}
impl Stream {
    fn new(seed: &[u8]) -> Stream {
        let mut key = [0x9e37_79b9u32; 8];
        for (i, b) in seed.iter().enumerate() {
            let word = &mut key[(i / 4) % 8];
            *word = word.rotate_left(8) ^ u32::from(*b);
        }
        Stream { key, at: 0, block: [0; 16], left: 0 }
    }
    fn refill(&mut self) {
        let mut s = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574, 0, 0, 0, 0, 0, 0, 0, 0, self.at as u32, (self.at >> 32) as u32, 0, 0];
        s[4..12].copy_from_slice(&self.key);
        let first = s;
        let mut quarter = |a: usize, b: usize, c: usize, d: usize| {
            s[a] = s[a].wrapping_add(s[b]);
            s[d] = (s[d] ^ s[a]).rotate_left(16);
            s[c] = s[c].wrapping_add(s[d]);
            s[b] = (s[b] ^ s[c]).rotate_left(12);
            s[a] = s[a].wrapping_add(s[b]);
            s[d] = (s[d] ^ s[a]).rotate_left(8);
            s[c] = s[c].wrapping_add(s[d]);
            s[b] = (s[b] ^ s[c]).rotate_left(7);
        };
        for _ in 0..10 {
            quarter(0, 4, 8, 12);
            quarter(1, 5, 9, 13);
            quarter(2, 6, 10, 14);
            quarter(3, 7, 11, 15);
            quarter(0, 5, 10, 15);
            quarter(1, 6, 11, 12);
            quarter(2, 7, 8, 13);
            quarter(3, 4, 9, 14);
        }
        for (word, was) in s.iter_mut().zip(first) {
            *word = word.wrapping_add(was);
        }
        (self.block, self.at, self.left) = (s, self.at + 1, 64);
    }
    fn byte(&mut self) -> u8 {
        if self.left == 0 {
            self.refill();
        }
        self.left -= 1;
        let i = 63 - self.left;
        (self.block[i / 4] >> (i % 4 * 8)) as u8
    }
}

// ------------------------------------------------------------------ what the joiner calls

/// A request begins. `time` and `random`: whether the component can ask for them at all. If it
/// can, they are fetched now, whether or not it does, so that each run of a request asks the
/// host for the same things in the same order. `ahead` tells the host so.
#[no_mangle]
pub extern "C" fn begin(time: u32, random: u32) {
    let (n, mut answer) = (now(), [0; ANSWER]);
    (n.during, n.unread, n.len, n.used) = (true, false, 0, n.used & EVER);
    if time != 0 {
        let len = ask(question(br#"{"op":"now","ahead":true}"#), &mut answer);
        n.time = number(&answer[..len]).wrapping_mul(1_000_000);
    }
    if random != 0 {
        let len = ask(question(br#"{"op":"uuid","ahead":true}"#), &mut answer);
        n.stream = Stream::new(&answer[..len]);
    }
}
#[no_mangle]
pub extern "C" fn end() {
    let n = now();
    n.unread = false;
    say(true);
    n.during = false;
}
/// What of a system the component used: the joined module offers it to its host as `appd_used`.
#[no_mangle]
pub extern "C" fn used() -> u32 {
    now().used
}
/// The component's own questions pass through here, so that what it logs between asking and
/// reading the answer does not take the answer's place.
#[no_mangle]
pub extern "C" fn appd_call(theirs: u32, len: u32) -> u32 {
    let n = unsafe { call(theirs, len) };
    now().unread = true;
    n
}
#[no_mangle]
pub extern "C" fn appd_result_read(theirs: u32) {
    unsafe { result_read(theirs) };
    now().unread = false;
    say(false);
}

// ------------------------------------------------------------------ standard output

/// Log what was written, line by line; `all`: the last line too, though it has no end yet.
fn say(all: bool) {
    let n = now();
    if n.unread || !n.during {
        return;
    }
    while n.len > 0 {
        let end = n.said[..n.len].iter().position(|b| *b == b'\n');
        let Some(end) = end.or((all || n.len == SAID).then_some(n.len)) else { return };
        if end > 0 {
            let mut at = question(br#"{"op":"log","message":""#);
            for b in &n.said[..end] {
                at += escape(*b, at);
            }
            unsafe { ASK[at..at + 2].copy_from_slice(b"\"}") };
            ask(at + 2, &mut [0; ANSWER]);
        }
        let from = (end + 1).min(n.len);
        n.said.copy_within(from..n.len, 0);
        n.len -= from;
    }
}
fn escape(b: u8, at: usize) -> usize {
    let hex = |n: u8| if n < 10 { b'0' + n } else { b'a' + n - 10 };
    let put = |text: &[u8]| unsafe { ASK[at..at + text.len()].copy_from_slice(text) };
    match b {
        b'"' | b'\\' => { put(&[b'\\', b]); 2 }
        0..=31 => { put(&[b'\\', b'u', b'0', b'0', hex(b >> 4), hex(b & 15)]); 6 }
        _ => { put(&[b]); 1 }
    }
}

// ------------------------------------------------------------------ WASI

fn word(theirs: u32) -> u32 {
    let mut b = [0; 4];
    unsafe { load(theirs, b.as_mut_ptr(), 4) };
    u32::from_le_bytes(b)
}
fn put(theirs: u32, bytes: &[u8]) {
    unsafe { store(theirs, bytes.as_ptr(), bytes.len() as u32) };
}

#[no_mangle]
pub extern "C" fn args_sizes_get(count: u32, size: u32) -> i32 {
    put(count, &[0; 4]);
    put(size, &[0; 4]);
    OK
}
#[no_mangle]
pub extern "C" fn args_get(_: u32, _: u32) -> i32 {
    OK
}
#[no_mangle]
pub extern "C" fn environ_sizes_get(count: u32, size: u32) -> i32 {
    args_sizes_get(count, size)
}
#[no_mangle]
pub extern "C" fn environ_get(_: u32, _: u32) -> i32 {
    OK
}
#[no_mangle]
pub extern "C" fn clock_res_get(_: u32, at: u32) -> i32 {
    put(at, &1000u64.to_le_bytes());
    OK
}
#[no_mangle]
pub extern "C" fn clock_time_get(_: u32, _: u64, at: u32) -> i32 {
    let n = now();
    n.used |= TIME;
    n.time += 1000;
    put(at, &n.time.to_le_bytes());
    OK
}
#[no_mangle]
pub extern "C" fn random_get(at: u32, len: u32) -> i32 {
    let (n, mut some) = (now(), [0; 64]);
    n.used |= DICE | EVER;
    let mut done = 0;
    while done < len {
        let m = (len - done).min(64);
        some[..m as usize].iter_mut().for_each(|b| *b = n.stream.byte());
        put(at + done, &some[..m as usize]);
        done += m;
    }
    OK
}
#[no_mangle]
pub extern "C" fn fd_write(fd: u32, parts: u32, count: u32, wrote: u32) -> i32 {
    if fd != 1 && fd != 2 {
        return BADF;
    }
    let (n, mut all) = (now(), 0u32);
    for i in 0..count {
        let (at, len) = (word(parts + i * 8), word(parts + i * 8 + 4));
        let mut done = 0;
        while done < len {
            if n.len == SAID {
                say(false);
                if n.len == SAID {
                    // Nobody is there to hear it, or it has to wait and there is no more room.
                    n.len = 0;
                }
            }
            let m = (len - done).min((SAID - n.len) as u32);
            unsafe { load(at + done, n.said.as_mut_ptr().add(n.len), m) };
            n.len += m as usize;
            done += m;
        }
        all += len;
    }
    say(false);
    put(wrote, &all.to_le_bytes());
    OK
}
/// Standard input has ended.
#[no_mangle]
pub extern "C" fn fd_read(fd: u32, _: u32, _: u32, read: u32) -> i32 {
    if fd != 0 {
        return BADF;
    }
    put(read, &[0; 4]);
    OK
}
/// The three there are: something like a terminal, that can only be written to at its end.
#[no_mangle]
pub extern "C" fn fd_fdstat_get(fd: u32, at: u32) -> i32 {
    if fd > 2 {
        return BADF;
    }
    let mut stat = [0; 24];
    stat[0] = 2;
    stat[2] = if fd == 0 { 0 } else { 1 };
    stat[8] = if fd == 0 { 2 } else { 64 };
    put(at, &stat);
    OK
}
#[no_mangle]
pub extern "C" fn fd_fdstat_set_flags(fd: u32, _: u32) -> i32 {
    if fd > 2 { BADF } else { OK }
}
#[no_mangle]
pub extern "C" fn fd_close(fd: u32) -> i32 {
    if fd > 2 { BADF } else { OK }
}
#[no_mangle]
pub extern "C" fn fd_prestat_get(_: u32, _: u32) -> i32 {
    BADF
}
#[no_mangle]
pub extern "C" fn sched_yield() -> i32 {
    OK
}
/// A component that leaves has failed: its request has no answer.
#[no_mangle]
pub extern "C" fn proc_exit(_: u32) -> ! {
    end();
    core::arch::wasm32::unreachable()
}
/// Wait for the first of these. The time is the only thing there is to wait for; anything that
/// can be read or written can be at once.
#[no_mangle]
pub extern "C" fn poll_oneoff(what: u32, events: u32, count: u32, happened: u32) -> i32 {
    if count == 0 {
        return INVAL;
    }
    let (n, mut wait) = (now(), u64::MAX);
    let due = |i: u32| -> u64 {
        let mut b = [0; 48];
        unsafe { load(what + i * 48, b.as_mut_ptr(), 48) };
        if b[8] != 0 {
            return 0;
        }
        let until = u64::from_le_bytes([b[24], b[25], b[26], b[27], b[28], b[29], b[30], b[31]]);
        if b[40] & 1 != 0 { until.saturating_sub(now().time) } else { until }
    };
    for i in 0..count {
        wait = wait.min(due(i));
    }
    let mut ms = wait / 1_000_000;
    if ms > 0 && n.during && !n.unread {
        ms = ms.min(5000);
        let mut at = question(br#"{"op":"sleep","ms":"#);
        for place in [1000, 100, 10, 1] {
            unsafe { ASK[at] = b'0' + (ms / place % 10) as u8 };
            // A number in JSON does not begin with a nought.
            at += usize::from(ms >= place);
        }
        unsafe { ASK[at] = b'}' };
        ask(at + 1, &mut [0; ANSWER]);
    }
    let mut k = 0;
    for i in 0..count {
        if due(i) <= wait {
            let (mut theirs, mut event) = ([0; 9], [0; 32]);
            unsafe { load(what + i * 48, theirs.as_mut_ptr(), 9) };
            event[..8].copy_from_slice(&theirs[..8]);
            event[10] = theirs[8];
            put(events + k * 32, &event);
            k += 1;
        }
    }
    n.time += wait;
    put(happened, &k.to_le_bytes());
    OK
}
