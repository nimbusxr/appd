//! A node inside a program that runs JavaScript: what `framework/edge/` is everywhere else, as a WebAssembly
//! module of its own. In a browser's worker (ADR 83), and in workerd on an edge server (ADR 87).
//!
//! Whoever runs it (module.ts beside this) hands this module what it has: a clock, randomness, the
//! network, something to run components in, and the pages of the database it kept. It calls what is
//! exported below.
//!
//! There are no threads. While a call waits, for the network say, it is put aside and another may begin
//! before it goes on (JSPI). Three things follow. Each call has a piece of memory of its own for its
//! stack, which is put back when it goes on, and a number, by which it is known what it holds
//! (`waiting`). What only one may have at a time is waited for as a thread would (`os::Held`). And
//! nothing waits for the network while it has the database.
//!
//! In a browser a component runs without a pause. In workerd it runs in an isolate of its own, and the
//! call that needs it waits for it, with all it holds.
pub mod machine;
pub mod os;
pub mod seal;
pub mod sign;
pub mod wire;

use crate::front;
use crate::node::{Incoming, Node};
use crate::runtime::Response;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

#[link(wasm_import_module = "host")]
extern "C" {
    fn stack() -> usize;
    fn stack_back(at: usize);
    fn size(what: i32) -> usize;
    fn take(what: i32, into: *mut u8);
}

/// Something the host has for this module, taken over by it.
fn taken(what: i32) -> Vec<u8> {
    let mut all = vec![0; unsafe { size(what) }];
    unsafe { take(what, all.as_mut_ptr()) };
    all
}

thread_local! {
    /// The call that is going on, and the last that began.
    static CALL: Cell<u32> = const { Cell::new(0) };
    static CALLS: Cell<u32> = const { Cell::new(0) };
}
pub(crate) fn call() -> u32 {
    CALL.with(Cell::get)
}
/// A call begins.
fn begin() {
    let new = CALLS.with(|last| { last.set(last.get().wrapping_add(1).max(1)); last.get() });
    CALL.with(|now| now.set(new));
}

/// What was put aside for something else to be done goes on, in part: this is still that call.
fn begin_as(call: u32) {
    CALL.with(|now| now.set(call));
}

/// Do something that this call may be put aside for, whatever it holds.
#[track_caller]
fn waiting<T>(wait: impl FnOnce() -> T) -> T {
    os::let_go_of_all();
    let (at, me) = (unsafe { stack() }, call());
    let out = wait();
    unsafe { stack_back(at) };
    CALL.with(|now| now.set(me));
    out
}
/// The same, for what may take long.
fn paused<T>(wait: impl FnOnce() -> T) -> T {
    assert!(!node().is_some_and(|node| node.db.is_mine()), "nothing waits for the network while it has the database");
    waiting(wait)
}

/// Bytes for the host: it copies them, and says so with `done`.
#[repr(C)]
pub struct Given {
    at: *const u8,
    len: usize,
    bytes: Vec<u8>,
}
fn give(bytes: Vec<u8>) -> *mut Given {
    Box::into_raw(Box::new(Given { at: bytes.as_ptr(), len: bytes.len(), bytes }))
}
/// # Safety
/// `given` came from this module, and is not used after.
#[no_mangle]
pub unsafe extern "C" fn done(given: *mut Given) {
    drop(Box::from_raw(given).bytes);
}
/// Room for bytes from the host, which are then this module's (`handed`).
#[no_mangle]
pub extern "C" fn room(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}
fn handed(at: *mut u8, len: usize) -> Vec<u8> {
    // SAFETY: made by `room` with this length, and handed over.
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)) }.into_vec()
}

/// A head in JSON and a body as it is, in one piece.
fn parcel(head: &Value, body: &[u8]) -> Vec<u8> {
    let head = head.to_string();
    [&(head.len() as u32).to_le_bytes()[..], head.as_bytes(), body].concat()
}
fn opened(mut all: Vec<u8>) -> (Value, Vec<u8>) {
    let head = u32::from_le_bytes([all[0], all[1], all[2], all[3]]) as usize;
    let body = all.split_off(4 + head);
    (serde_json::from_slice(&all[4..]).unwrap_or(Value::Null), body)
}
fn answered(response: Response) -> *mut Given {
    let response = response.shown();
    let mut headers = response.headers;
    headers.push(("content-type".into(), response.content_type));
    give(parcel(&json!({ "status": response.status, "headers": headers }), &response.body))
}

struct Kept {
    node: Arc<Node>,
    /// Word that what a page shows may be stale.
    said: Receiver<String>,
    /// Of each piece of the database, a sum of it as the host has it, and the database's own count
    /// of how often it was written.
    sums: Vec<u64>,
    writes: Option<u32>,
}
thread_local! { static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) }; }

fn node() -> Option<Arc<Node>> {
    KEPT.with(|kept| kept.borrow().as_ref().map(|kept| kept.node.clone()))
}

/// Open the node: what it is (front.rs; and `name`, `key`, `server`), and its database as the host kept it.
#[no_mangle]
pub extern "C" fn open(at: *mut u8, len: usize) -> *mut Given {
    begin();
    std::panic::set_hook(Box::new(|why| os::say(&why.to_string())));
    let (said, image) = opened(handed(at, len));
    os::keep_image(image);
    os::serve(said["server"] == json!(true));
    let name = said["name"].as_str().unwrap_or("browser");
    // What was asked is no node, or the one that is kept here is another.
    let opened = front::config(&said).map_err(|why| ("BAD_NODE", why)).and_then(|config| Node::open(name, config, Some("inside")).map_err(|why| ("NO_NODE", why))).map(|node| {
        let (tell, said) = channel();
        node.watch(tell);
        KEPT.with(|kept| *kept.borrow_mut() = Some(Kept { node, said, sums: Vec::new(), writes: None }));
    });
    let (code, problem) = opened.err().unzip();
    give(json!({ "code": code, "problem": problem }).to_string().into_bytes())
}

/// Answer a request: through the origin while it can be reached, here otherwise.
#[no_mangle]
pub extern "C" fn handle(at: *mut u8, len: usize) -> *mut Given {
    begin();
    let (said, body) = opened(handed(at, len));
    let text = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let incoming = Incoming { method: text("method"), path: text("path"), query: text("query"), headers: serde_json::from_value(said["headers"].clone()).unwrap_or_default(), body };
    answered(node().map_or_else(|| Response::error(503, "OFFLINE", "nothing is kept here"), |node| node.handle(&incoming)))
}

/// What was asked with these headers goes on: the number it is known by until `ends`, or what whoever asked is told, where
/// they have too many open. In JSON.
#[no_mangle]
pub extern "C" fn goes_on(at: *mut u8, len: usize) -> *mut Given {
    begin();
    let (said, _) = opened(handed(at, len));
    let incoming = Incoming { method: "GET".into(), path: said["path"].as_str().unwrap_or_default().into(), query: String::new(), headers: serde_json::from_value(said["headers"].clone()).unwrap_or_default(), body: Vec::new() };
    match node().map(|node| node.begins(&incoming)) {
        Some(Err(no)) => answered(no),
        begun => give(parcel(&json!({ "n": begun.and_then(Result::ok) }), &[])),
    }
}
/// That answer is over.
#[no_mangle]
pub extern "C" fn ends(n: u32) {
    if let Some(node) = node() {
        node.ends(n);
    }
}

/// How much a request to this address may carry, and what one is told that carries more. In JSON.
#[no_mangle]
pub extern "C" fn carries(at: *mut u8, len: usize) -> *mut Given {
    let path = String::from_utf8(handed(at, len)).unwrap_or_default();
    give(json!(appd_core::carries::carries(&path)).to_string().into_bytes())
}

/// What a request with this method may do, and has with it. In JSON.
#[no_mangle]
pub extern "C" fn means(at: *mut u8, len: usize) -> *mut Given {
    let method = String::from_utf8(handed(at, len)).unwrap_or_default();
    give(json!(appd_core::method::means(&method)).to_string().into_bytes())
}

/// What a page of another address is told that has a browser ask this (`front::stranger`): { method, path,
/// headers }, in JSON; nothing for anybody else. No node has to be open for it.
#[no_mangle]
pub extern "C" fn stranger(at: *mut u8, len: usize) -> *mut Given {
    let said: Value = serde_json::from_slice(&handed(at, len)).unwrap_or(Value::Null);
    let headers: Vec<(String, String)> = serde_json::from_value(said["headers"].clone()).unwrap_or_default();
    front::stranger(said["method"].as_str().unwrap_or(""), said["path"].as_str().unwrap_or(""), &headers).map_or_else(|| give(Vec::new()), answered)
}
/// Is this a host as a request may say it? No node has to be open for it.
#[no_mangle]
pub extern "C" fn is_host(at: *mut u8, len: usize) -> bool {
    std::str::from_utf8(&handed(at, len)).is_ok_and(appd_core::data::is_host)
}
/// What goes with every answer that does not say itself what a browser may do with it, as this module puts it
/// with its own: for what its host answers by itself. Headers, in JSON.
#[no_mangle]
pub extern "C" fn browsers() -> *mut Given {
    give(json!(appd_core::browsers::SHOWN).to_string().into_bytes())
}

/// What is asked of the node itself, by whoever looks after it (`front::control`).
#[no_mangle]
pub extern "C" fn control(at: *mut u8, len: usize) -> *mut Given {
    begin();
    let (said, body) = opened(handed(at, len));
    let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let node = node().expect("it was opened");
    answered(front::control(&node, said["method"].as_str().unwrap_or("GET"), said["what"].as_str(), &body))
}

/// What another node says to this one, or asks who it is.
#[no_mangle]
pub extern "C" fn mesh(at: *mut u8, len: usize) -> *mut Given {
    begin();
    let (said, body) = opened(handed(at, len));
    let node = node().expect("it was opened");
    answered(front::mesh(&node, said["method"].as_str().unwrap_or("GET"), &body))
}

/// What a machine's own background thread does (`Node::tick`). One at a time: the host sees to that.
#[no_mangle]
pub extern "C" fn tick() {
    begin();
    if let Some(node) = node() {
        node.tick();
    }
    os::what_was_left_for_later();
}

/// What goes on beside that, and may take long (`Node::tells`). One at a time as well.
#[no_mangle]
pub extern "C" fn tells() {
    begin();
    if let Some(node) = node() {
        node.tells();
    }
}

/// What waits for systems outside that this node asks by itself (`Node::errands`). Several at a time.
#[no_mangle]
pub extern "C" fn errands() {
    begin();
    if let Some(node) = node() {
        node.errands();
    }
}

/// What this server goes by of the systems outside, whenever that is another (`Node::hears`): `Set` in framework/core/src/outside.rs, in JSON. Nothing is
/// changed by what is none.
#[no_mangle]
pub extern "C" fn hears(at: *mut u8, len: usize) {
    begin();
    if let Some((node, set)) = node().zip(serde_json::from_slice(&handed(at, len)).ok()) {
        node.hears(&set);
    }
}

/// The server was told to stop: that round ends with what is under way (`Node::stops`).
#[no_mangle]
pub extern "C" fn stops() {
    if let Some(node) = node() {
        node.stops();
    }
}

/// How it is (`Node::status`), and what was said since this was last asked to whoever looks at a page.
#[no_mangle]
pub extern "C" fn status() -> *mut Given {
    begin();
    let status = node().map(|node| node.status());
    give(json!({ "status": status, "said": news() }).to_string().into_bytes())
}
fn news() -> Vec<String> {
    KEPT.with(|kept| kept.borrow().as_ref().map(|kept| kept.said.try_iter().collect()).unwrap_or_default())
}
/// Only what was said, and whether the origin is in reach: asked often, on a server.
#[no_mangle]
pub extern "C" fn said() -> *mut Given {
    begin();
    give(json!({ "reaches": node().is_some_and(|node| node.reaches()), "said": news() }).to_string().into_bytes())
}

/// How large the pieces are in which the database is kept.
const PIECE: usize = 16 * 1024;

/// What of the database the host does not have yet: how long it is, how many pieces of it are new and
/// which, each a u32; and those pieces, one after the other. Nobody is answered before they are kept.
#[no_mangle]
pub extern "C" fn unkept() -> *mut Given {
    begin();
    let mut out: Vec<u8> = Vec::new();
    // (Taken first: another call may have it, and is waited for.)
    let Some(node) = node() else { return give(out) };
    let db = node.db.lock();
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        let Some(Kept { sums, writes, .. }) = kept.as_mut() else { return };
        let mut size = 0i64;
        // SAFETY: the database is one SQLite holds in memory in one piece (`os::database`), and says where;
        // nothing is written to it for as long as this has the lock.
        let image = unsafe {
            let at = rusqlite::ffi::sqlite3_serialize(db.0.handle(), c"main".as_ptr(), &mut size, rusqlite::ffi::SQLITE_SERIALIZE_NOCOPY);
            assert!(!at.is_null(), "the database is not in one piece");
            std::slice::from_raw_parts(at, size as usize)
        };
        // SQLite counts here how often the file was written (its format, 1.3.7).
        let count = image.get(24..28).map(|n| u32::from_be_bytes([n[0], n[1], n[2], n[3]]));
        if count == *writes {
            return;
        }
        *writes = count;
        sums.resize(image.len().div_ceil(PIECE), 0);
        let mut fresh: Vec<u32> = Vec::new();
        for (i, piece) in image.chunks(PIECE).enumerate() {
            let sum = summed(piece);
            if sums[i] != sum {
                sums[i] = sum;
                fresh.push(i as u32);
            }
        }
        out.reserve(8 + fresh.len() * (4 + PIECE));
        for n in [image.len() as u32, fresh.len() as u32].iter().chain(&fresh) {
            out.extend(n.to_le_bytes());
        }
        for i in fresh {
            out.extend(&image[i as usize * PIECE..image.len().min((i as usize + 1) * PIECE)]);
        }
    });
    give(out)
}

/// A sum that tells one content of a piece from another. Not against anybody: what is kept here is
/// the host's own. Never 0, which stands for a piece that was not kept yet.
fn summed(piece: &[u8]) -> u64 {
    let step = |sum: u64, word: u64| (sum ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
    let words = piece.chunks_exact(8);
    let rest = words.remainder().iter().fold(piece.len() as u64, |sum, byte| step(sum, u64::from(*byte)));
    words.fold(rest, |sum, word| step(sum, u64::from_le_bytes(word.try_into().unwrap()))) | 1
}
