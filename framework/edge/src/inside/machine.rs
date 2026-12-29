//! What runs a component where this is a module itself: whoever runs this one. A component is a module
//! beside it, with a memory of its own and the same five functions it has everywhere, which the host
//! gives it and hands on to here.
//!
//! In a browser it is run at once; in workerd each has an isolate of its own. Neither lets us stop one
//! that never ends, or whose memory grows and grows, as wasmtime does elsewhere: so its code is made to
//! count what it does, and to end itself (framework/core/src/limits.rs).
use super::{begin_as, give, handed, taken, waiting, Given};
use crate::runtime::Call;
use appd_core::limits;
use appd_engine::Share;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Weak};

#[link(wasm_import_module = "host")]
extern "C" {
    /// Have a module ready, under a name for just this code: its number, or below zero what is wrong with it (`taken`).
    fn compile(name: *const u8, name_len: usize, at: *const u8, len: usize) -> i32;
    fn forget(module: i32);
    /// Run it once with this input, for this call, in so many million steps: its output, or below zero
    /// why there is none.
    fn run_module(module: i32, call: u32, input: *const u8, len: usize, steps: u32) -> i32;
}
fn said(number: i32) -> Result<i32, String> {
    if number < 0 { Err(String::from_utf8_lossy(&taken(-number)).into_owned()) } else { Ok(number) }
}

struct Module(i32);
impl Drop for Module {
    fn drop(&mut self) {
        unsafe { forget(self.0) }
    }
}
/// A component that can be run.
#[derive(Clone)]
pub struct Ready(Arc<Module>);

/// Nothing is kept here: a browser and workerd look after what they compiled themselves.
pub enum Kept {}
impl Kept {
    pub fn next(&self) -> u64 {
        match *self {}
    }
    pub fn only<'a>(&self, _: u64, _: impl Iterator<Item = &'a str>) {
        match *self {}
    }
    pub fn nothing(&self) {
        match *self {}
    }
}
pub fn kept(_: &str, _: &str, _: &crate::sign::Key) -> Option<Arc<Kept>> {
    None
}
pub fn is_kept(_: &Ready) -> (bool, bool) {
    (false, false)
}
pub fn keep(_: bool, _: u64, _: &str, _: &Ready, kept: &Kept) {
    match *kept {}
}

thread_local! {
    static COMPILED: RefCell<HashMap<String, Weak<Module>>> = RefCell::default();
    /// Whose calls are being run, by the call they are part of, the innermost last: a component's call
    /// ends before the one it is in.
    static CALLS: RefCell<HashMap<u32, Vec<Arc<Call>>>> = RefCell::default();
}

/// The component with this digest, ready to run, where it may take this.
pub fn prepared(_: bool, digest: &str, wasm: &[u8], may: Share, _: Option<&Kept>, _: bool) -> Result<Ready, String> {
    let name = format!("{digest}|{}", limits::kind(may));
    if let Some(module) = COMPILED.with(|all| all.borrow().get(&name).and_then(Weak::upgrade)) {
        return Ok(Ready(module));
    }
    let wasm = limits::limited(wasm, may)?;
    let module = Arc::new(Module(said(unsafe { compile(name.as_ptr(), name.len(), wasm.as_ptr(), wasm.len()) })?));
    COMPILED.with(|all| {
        let mut all = all.borrow_mut();
        all.retain(|_, module| module.strong_count() > 0);
        all.insert(name, Arc::downgrade(&module));
    });
    Ok(Ready(module))
}

/// One request to a component: a fresh instance is given `input`, and what it puts out is the answer.
pub fn run(ready: &Ready, call: Call, input: Vec<u8>, may: Share) -> Result<Vec<u8>, String> {
    let me = super::call();
    CALLS.with(|calls| calls.borrow_mut().entry(me).or_default().push(Arc::new(call)));
    let output = said(waiting(|| unsafe { run_module(ready.0 .0, me, input.as_ptr(), input.len(), may.steps) }));
    CALLS.with(|calls| {
        let mut calls = calls.borrow_mut();
        let empty = calls.get_mut(&me).is_none_or(|mine| { mine.pop(); mine.is_empty() });
        if empty {
            calls.remove(&me);
        }
    });
    output.map(taken)
}

/// The component that is run for this call asks for something.
#[no_mangle]
pub extern "C" fn asked(part_of: u32, at: *mut u8, len: usize) -> *mut Given {
    begin_as(part_of);
    let request = handed(at, len);
    let call = CALLS.with(|calls| calls.borrow().get(&part_of).and_then(|mine| mine.last().cloned())).expect("only a component that runs asks for something");
    give(call.asked(&request))
}
