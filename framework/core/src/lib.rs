//! The host core.
//!
//! Everything a host decides about a request, a node or an artifact, as pure functions: no
//! I/O, no clock, no randomness (a host passes the time and its random bytes in). Two hosts
//! run it. The origin (workerd) loads it as a WebAssembly module with no imports and asks it
//! in JSON; what is left around it there is the JavaScript workerd requires, which stores,
//! sends and calls, and decides nothing. The edge host (an enrolled node, somebody's own node)
//! links it and calls it directly. A rule written here is therefore the same rule in both.
//!
//!   data       a business request: who gets which route, and what the answer looks like
//!   carries    how much of a request or an answer is taken in
//!   browsers   what a browser is told with every answer
//!   follows    up to where somebody was told, where an answer goes on
//!   context    what a running component may ask of the world, and what the host does then
//!   circles    records that would wait for each other for good
//!   after      what is run because a record changed
//!   conditions what must hold before a component is used, and who says whether it does
//!   outside    what is asked of a system this host does not run
//!   tools      what an assistant is offered and may do, and how one outside is let in
//!   wellknown  what is at the root of a host's address, and whose
//!   assistants whom somebody let in, and what becomes of a pass
//!   entity     whose a stored business entity is
//!   replay     a request made at a node while it was cut off, judged at the origin
//!   present    what one device shows another with no connection between them
//!   once       a change that happens once however often it is asked for
//!   together   several changes in one request, done one after the other
//!   told       what a node decided without the origin, several changes in one request
//!   merge      records settled by merge: how copies written apart come together
//!   nodes      what the origin gives a node, and to which node
//!   registry   what is checked before an artifact or a trust document is kept
//!   limits     how much of the machine a component may take for one request
//!   manage     who may manage this host, and what of it
//!   steer      what a component of another application may see of releases here, and change
//!   counts     what components counted
//!   times      how long answers took
//!   inspect    a component binary's imports and exports, read without compiling it
//!   seal       something only one key's holder can read: what a node carries for another
//!   sequence   numbers handed out in order, and the blocks of them an enrolled node is leased
//!   sign       signatures, digests and canonical JSON
//!   api        all of it behind one JSON request/answer function, for the workerd host
//!   bindings   that interface as TypeScript declarations
//!
//! The module also carries the composition engine (`appd-engine`), so the origin loads one
//! WebAssembly module for both.
pub mod after;
pub mod api;
pub mod assistants;
pub mod authorities;
#[cfg(not(target_arch = "wasm32"))]
pub mod bindings;
pub mod browsers;
pub mod carries;
pub mod circles;
pub mod conditions;
pub mod context;
pub mod counts;
pub mod data;
pub mod entity;
pub mod follows;
pub mod inspect;
pub mod limits;
pub mod manage;
pub mod merge;
pub mod method;
pub mod nodes;
pub mod once;
pub mod outside;
pub mod passwords;
pub mod present;
pub mod refusals;
pub mod registry;
pub mod replay;
pub mod seal;
pub mod sequence;
pub mod sign;
pub mod steer;
pub mod times;
pub mod together;
pub mod told;
pub mod tools;
pub mod wellknown;

/// The WebAssembly interface: no imports, and these exports.
///
///   core_alloc(len) -> ptr       room for a request
///   core_call(ptr, len) -> len   answer the request written there; returns the answer's length
///   core_open(ptr, len) -> 0     take in the state of one application, as `core_written` had it (nothing: an
///                                empty one), for this instance's composition engine; else as `core_call`: why not
///   core_ask(ptr, len) -> len    answer a request to that engine as `core_call` does
///   core_written() -> len        the state it holds now; returns its length
///   core_limited(ptr, len, steps, megabytes) -> len   a component's code, held to its limits (limits.rs);
///                                below zero, how long the reason is that it cannot be
///   core_result() -> ptr         where that answer is
#[cfg(feature = "module")]
mod wasm {
    use appd_engine::api::Held;
    use std::cell::RefCell;

    thread_local! {
        static ANSWER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
    }

    #[no_mangle]
    pub extern "C" fn core_alloc(len: u32) -> *mut u8 {
        let mut buffer = Vec::<u8>::with_capacity(len as usize);
        let ptr = buffer.as_mut_ptr();
        std::mem::forget(buffer);
        ptr
    }

    fn keep(answer: Vec<u8>) -> u32 {
        let length = answer.len() as u32;
        ANSWER.with(|slot| *slot.borrow_mut() = answer);
        length
    }

    /// # Safety
    /// `ptr` must come from `core_alloc(len)` and hold `len` initialised bytes.
    #[no_mangle]
    pub unsafe extern "C" fn core_call(ptr: *mut u8, len: u32) -> u32 {
        let request = Vec::from_raw_parts(ptr, len as usize, len as usize);
        keep(crate::api::dispatch_bytes(&request))
    }

    /// # Safety
    /// As `core_call`.
    #[no_mangle]
    pub unsafe extern "C" fn core_open(ptr: *mut u8, len: u32) -> u32 {
        let written = Vec::from_raw_parts(ptr, len as usize, len as usize);
        match Held::open(&written) {
            Ok(held) => { HELD.with(|slot| *slot.borrow_mut() = Some(held)); 0 }
            Err(why) => keep(why.to_string().into_bytes()),
        }
    }

    /// # Safety
    /// As `core_call`.
    #[no_mangle]
    pub unsafe extern "C" fn core_ask(ptr: *mut u8, len: u32) -> u32 {
        let request = Vec::from_raw_parts(ptr, len as usize, len as usize);
        keep(HELD.with(|slot| slot.borrow_mut().as_mut().expect("core_open comes first").ask(&request)))
    }

    #[no_mangle]
    pub extern "C" fn core_written() -> u32 {
        keep(HELD.with(|slot| slot.borrow_mut().as_mut().expect("core_open comes first").written().to_vec()))
    }

    /// # Safety
    /// As `core_call`.
    #[no_mangle]
    pub unsafe extern "C" fn core_limited(ptr: *mut u8, len: u32, steps: u32, megabytes: u32) -> i32 {
        let code = Vec::from_raw_parts(ptr, len as usize, len as usize);
        match crate::limits::limited(&code, appd_engine::Share { steps, memory: megabytes }) {
            Ok(code) => keep(code) as i32,
            Err(why) => -(keep(why.into_bytes()) as i32),
        }
    }

    #[no_mangle]
    pub extern "C" fn core_result() -> *const u8 {
        ANSWER.with(|slot| slot.borrow().as_ptr())
    }
}
