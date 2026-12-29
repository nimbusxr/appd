//! What runs a component on a node: wasmtime.
//!
//! An enrolled node compiles a component to its own machine code, once, the first time it has
//! it. A phone's operating system lets no app make machine code, so there the same compiler
//! makes a code for an interpreter (Pulley, wasmtime's own): slower, and the same in every
//! other way. Both run whatever the origin runs, components in languages with a garbage
//! collector and exceptions included.
//!
//! A component is compiled before it is trusted with anything: what it may import was checked
//! when it was published, and is checked again here, because only the five functions below exist.
pub use crate::kept::Kept;
use crate::runtime::Call;
use appd_engine::Share;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use wasmtime::{Caller, Config, Engine, Error, InstancePre, Linker, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, Trap};

/// How long one call may take before it is stopped, whatever it waits for: a runaway loop ends,
/// it does not hang the device.
const LONGEST: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_millis(50);
/// How much of the thread's stack one instance may use. Components call each other up to
/// `runtime::DEPTH` deep, on one thread (`http::STACK`).
const STACK: usize = 512 * 1024;
/// How many compiled components are kept.
const KEPT: usize = 256;

/// What one instance is given: whose call it is, and where the host's answers wait for it.
struct Ctx {
    call: Call,
    input: Vec<u8>,
    result: Vec<u8>,
    output: Option<Vec<u8>>,
    limits: StoreLimits,
}

/// A component that can be run.
#[derive(Clone)]
pub struct Ready {
    code: InstancePre<Ctx>,
    /// It was not compiled here: an earlier start had kept it.
    again: bool,
    /// The next one finds it kept.
    kept: Arc<AtomicBool>,
}

struct Machine {
    engine: Engine,
    /// wasmtime's version, what it compiles for and with which settings: what another made is no use here.
    name: [u8; 8],
    linker: Linker<Ctx>,
    /// digest -> the component, compiled; the one used longest ago is first to go.
    compiled: Mutex<HashMap<String, (u64, Ready)>>,
}

/// Whether the devices of this process stand in for phones: see `stand_in_for_phones`.
static PHONES: AtomicBool = AtomicBool::new(false);
/// A node on somebody's own node, in a process that is not on one, runs components as a phone has
/// to: so what is tried here is what a phone does.
pub fn stand_in_for_phones() {
    PHONES.store(true, Relaxed);
}
/// The engine that compiles for this machine, or the one that interprets.
fn machine(enrolled: bool) -> Result<&'static Machine, String> {
    static MACHINES: [OnceLock<Result<Machine, String>>; 2] = [OnceLock::new(), OnceLock::new()];
    let interpret = cfg!(target_os = "ios") || (!enrolled && PHONES.load(Relaxed));
    MACHINES[interpret as usize].get_or_init(|| start(interpret).map_err(|e| format!("{e:#}"))).as_ref().map_err(Clone::clone)
}

fn start(interpret: bool) -> Result<Machine, Error> {
    let mut config = Config::new();
    config.wasm_gc(true).wasm_function_references(true).wasm_exceptions(true).epoch_interruption(true).max_wasm_stack(STACK);
    if interpret {
        config.target(if cfg!(target_pointer_width = "64") { "pulley64" } else { "pulley32" })?;
        // Nor may an app set aside gigabytes of addresses for each memory, or rely on being
        // told of a fault: every access is checked as it is made.
        config.signals_based_traps(false).memory_reservation(0).memory_guard_size(0).memory_reservation_for_growth(1024 * 1024);
    }
    let engine = Engine::new(&config)?;
    let mut linker = Linker::new(&engine);
    link(&mut linker)?;
    let clock = engine.clone();
    std::thread::Builder::new().name("appd-clock".into()).spawn(move || loop {
        std::thread::sleep(TICK);
        clock.increment_epoch();
    })?;
    let mut name = DefaultHasher::new();
    engine.precompile_compatibility_hash().hash(&mut name);
    Ok(Machine { engine, name: name.finish().to_be_bytes(), linker, compiled: Mutex::default() })
}

/// How much memory one instance may grow to, and how much its garbage collected heap may.
fn limits(megabytes: u32) -> StoreLimits {
    use appd_core::limits::{TABLE, TABLES};
    StoreLimitsBuilder::new().memory_size(megabytes as usize * 1024 * 1024).instances(1).memories(1).tables(TABLES as usize).table_elements(TABLE as usize).build()
}

/// The component with this digest, ready to run on this node: one the operator enrolled, or
/// somebody's own.
pub fn prepared(enrolled: bool, digest: &str, wasm: &[u8], _: Share, kept: Option<&Kept>) -> Result<Ready, String> {
    static USED: AtomicU64 = AtomicU64::new(0);
    let (machine, now) = (machine(enrolled)?, USED.fetch_add(1, Relaxed));
    if let Some((used, ready)) = machine.compiled.lock().unwrap().get_mut(digest) {
        *used = now;
        return Ok(ready.clone());
    }
    #[cfg(test)]
    tests::waits(digest);
    // SAFETY: what is taken back is run as it is, so it has to be what `keep` wrote: `Kept` hands out nothing else.
    let again = kept.and_then(|kept| kept.code(digest, &machine.name)).and_then(|code| unsafe { Module::deserialize(&machine.engine, code) }.ok());
    let (is_kept, module) = (again.is_some(), again.map_or_else(|| Module::new(&machine.engine, wasm), Ok));
    let code = module.and_then(|module| machine.linker.instantiate_pre(&module)).map_err(|e| format!("{e:#}"))?;
    let ready = Ready { code, again: is_kept, kept: Arc::new(AtomicBool::new(is_kept)) };
    let mut compiled = machine.compiled.lock().unwrap();
    if compiled.len() >= KEPT {
        if let Some(oldest) = compiled.iter().min_by_key(|(_, (used, _))| *used).map(|(digest, _)| digest.clone()) {
            compiled.remove(&oldest);
        }
    }
    compiled.insert(digest.to_string(), (now, ready.clone()));
    Ok(ready)
}

/// Where this node keeps what it compiled: in a folder of its own among an app's caches.
pub fn kept(caches: &str, node: &str, key: &crate::sign::Key) -> Option<Arc<Kept>> {
    Some(Arc::new(Kept::new(std::path::Path::new(caches).join(node), key)))
}
/// Had an earlier start kept it, and is it kept for the next one?
pub fn is_kept(ready: &Ready) -> (bool, bool) {
    (ready.again, ready.kept.load(Relaxed))
}
/// Keep what was compiled for the next start, unless that was done.
pub fn keep(enrolled: bool, digest: &str, ready: &Ready, kept: &Kept) {
    if ready.kept.load(Relaxed) {
        return;
    }
    if let (Ok(machine), Ok(code)) = (machine(enrolled), ready.code.module().serialize()) {
        ready.kept.store(kept.keep(digest, &machine.name, code), Relaxed);
    }
}

/// One request to a component: a fresh instance is given `input`, and what it puts out is the answer.
pub fn run(ready: &Ready, call: Call, input: Vec<u8>, may: Share) -> Result<Vec<u8>, String> {
    let mut store = Store::new(ready.code.module().engine(), Ctx { call, input, result: Vec::new(), output: None, limits: limits(may.memory) });
    store.limiter(|ctx| &mut ctx.limits);
    store.set_epoch_deadline((LONGEST.as_millis() / TICK.as_millis()) as u64);
    let trapped = |e: Error| match e.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => format!("component trapped: it took longer than {} s", LONGEST.as_secs()),
        Some(trap) => format!("component trapped: {trap}"),
        None => format!("component trapped: {e:#}"),
    };
    let instance = ready.code.instantiate(&mut store).map_err(trapped)?;
    instance.get_typed_func::<(), ()>(&mut store, "appd_handle").and_then(|handle| handle.call(&mut store, ())).map_err(trapped)?;
    store.into_data().output.ok_or_else(|| "the component returned no response".to_string())
}

fn memory_of(caller: &mut Caller<'_, Ctx>) -> Result<Memory, Error> {
    caller.get_export("memory").and_then(|it| it.into_memory()).ok_or_else(|| Error::msg("the component does not export its memory"))
}
fn read(caller: &mut Caller<'_, Ctx>, ptr: u32, len: u32) -> Result<Vec<u8>, Error> {
    let memory = memory_of(caller)?;
    let range = ptr as usize..(ptr as usize).saturating_add(len as usize);
    memory.data(&caller).get(range).map(<[u8]>::to_vec).ok_or_else(|| Error::msg("that is outside the component's memory"))
}

/// The five functions a component may import, and nothing else.
fn link(linker: &mut Linker<Ctx>) -> Result<(), Error> {
    linker.func_wrap("appd", "input_len", |caller: Caller<'_, Ctx>| -> u32 { caller.data().input.len() as u32 })?;
    linker.func_wrap("appd", "input_read", |mut caller: Caller<'_, Ctx>, ptr: u32| -> Result<(), Error> {
        let (memory, input) = (memory_of(&mut caller)?, std::mem::take(&mut caller.data_mut().input));
        Ok(memory.write(&mut caller, ptr as usize, &input)?)
    })?;
    linker.func_wrap("appd", "output", |mut caller: Caller<'_, Ctx>, ptr: u32, len: u32| -> Result<(), Error> {
        let output = read(&mut caller, ptr, len)?;
        caller.data_mut().output = Some(output);
        Ok(())
    })?;
    linker.func_wrap("appd", "call", |mut caller: Caller<'_, Ctx>, ptr: u32, len: u32| -> Result<u32, Error> {
        let request = read(&mut caller, ptr, len)?;
        let answer = caller.data().call.asked(&request);
        let length = answer.len() as u32;
        caller.data_mut().result = answer;
        Ok(length)
    })?;
    linker.func_wrap("appd", "result_read", |mut caller: Caller<'_, Ctx>, ptr: u32| -> Result<(), Error> {
        let (memory, result) = (memory_of(&mut caller)?, std::mem::take(&mut caller.data_mut().result));
        Ok(memory.write(&mut caller, ptr as usize, &result)?)
    })?;
    Ok(())
}

#[cfg(test)]
pub(crate) use tests::held;
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, Receiver, Sender};

    /// The component with this digest is made ready only once a test says so (`goes_on`), and it is said when that begins.
    pub(crate) struct Hold {
        pub(crate) begins: Receiver<()>,
        pub(crate) goes_on: Sender<()>,
    }
    static HELD: Mutex<Vec<(String, Sender<()>, Receiver<()>)>> = Mutex::new(Vec::new());
    pub(crate) fn held(digest: &str) -> Hold {
        let ((says, begins), (goes_on, may)) = (channel(), channel());
        HELD.lock().unwrap().push((digest.into(), says, may));
        Hold { begins, goes_on }
    }
    pub(super) fn waits(digest: &str) {
        let mut all = HELD.lock().unwrap();
        let Some((_, says, may)) = all.iter().position(|(held, ..)| held == digest).map(|at| all.remove(at)) else { return };
        drop(all);
        let _ = says.send(());
        let _ = may.recv();
    }

    /// A component that does nothing: a module that is empty.
    const EMPTY: &[u8] = b"\0asm\x01\0\0\0";

    #[test]
    fn the_next_start_takes_back_what_was_compiled_and_compiles_again_what_was_changed() {
        let caches = std::env::temp_dir().join(format!("appd-machine-{}", std::process::id()));
        let kept = kept(caches.to_str().unwrap(), "a", &crate::sign::Key::from_seed([1; 32])).unwrap();
        // (Another start is another process: here, one that knows of nothing compiled.)
        let start = || {
            machine(true).unwrap().compiled.lock().unwrap().remove("empty");
            prepared(true, "empty", EMPTY, Share::default(), Some(&kept)).unwrap()
        };
        let first = start();
        assert_eq!(is_kept(&first), (false, false));
        keep(true, "empty", &first, &kept);
        assert_eq!(is_kept(&first), (false, true));
        assert_eq!(is_kept(&start()), (true, true));
        let file = std::fs::read_dir(caches.join("a")).unwrap().next().unwrap().unwrap().path();
        let mut changed = std::fs::read(&file).unwrap();
        changed[100] ^= 1;
        std::fs::write(&file, changed).unwrap();
        assert_eq!(is_kept(&start()), (false, false));
        std::fs::remove_dir_all(caches).unwrap();
    }
}
