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
use crate::os;
use crate::runtime::Call;
use appd_engine::Share;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::{Relaxed, SeqCst}};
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
/// How large the heap is to begin with that the engine keeps for a component in a language with a garbage collector. From nothing it would grow
/// step by step in each request and be cleared up at each step, and a request took four times as long. The system gives what is used of it,
/// and no more. (A composition can give a component as little as this.)
const HEAP: u64 = 1024 * 1024;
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
    compiled: Mutex<HashMap<String, (u64, Compiled)>>,
}
/// Several nodes in one program may need a component at the same moment: the first compiles it, and the others wait for that.
type Compiled = Arc<One>;
#[derive(Default)]
struct One {
    made: OnceLock<Result<Ready, String>>,
    /// It is compiled ahead; somebody needs it.
    ahead: AtomicBool,
    needed: AtomicBool,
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
    config.wasm_gc(true).wasm_function_references(true).wasm_exceptions(true).epoch_interruption(true).max_wasm_stack(STACK).gc_heap_initial_size(HEAP);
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

/// Compiling takes all processors for seconds, and is done in pieces: whoever comes later stands behind all that came before. So what nobody
/// waits for yet has threads of its own, which come last on this machine.
struct Ahead {
    pool: rayon::ThreadPool,
    threads: Vec<os::Thread>,
    /// How many wait for what is compiled there now.
    hurry: Mutex<(usize, Vec<Box<dyn Send>>)>,
    /// Do these threads come sooner when somebody waits for them? Not each system lets them.
    may_hurry: bool,
}
static AHEAD: OnceLock<Option<Ahead>> = OnceLock::new();
impl Ahead {
    fn get() -> Option<&'static Ahead> {
        AHEAD.get_or_init(|| {
            let pool = rayon::ThreadPoolBuilder::new().build().ok()?;
            let threads = pool.broadcast(|_| os::Thread::comes_last());
            Some(Ahead { pool, threads, hurry: Mutex::default(), may_hurry: os::Thread::may_hurry() })
        }).as_ref()
    }
    /// Somebody waits for it, for as long as this is kept.
    fn hurries(&'static self) -> impl Drop {
        struct Waits(&'static Ahead);
        impl Drop for Waits {
            fn drop(&mut self) {
                let mut hurry = self.0.hurry.lock().unwrap();
                hurry.0 -= 1;
                if hurry.0 == 0 {
                    hurry.1.clear();
                }
            }
        }
        let mut hurry = self.hurry.lock().unwrap();
        hurry.0 += 1;
        if hurry.0 == 1 {
            hurry.1 = self.threads.iter().map(|thread| Box::new(thread.hurries()) as Box<dyn Send>).collect();
        }
        Waits(self)
    }
}

/// The component with this digest, ready to run on this node: one the operator enrolled, or
/// somebody's own. `ahead`: nobody waits for it yet.
pub fn prepared(enrolled: bool, digest: &str, wasm: &[u8], _: Share, kept: Option<&Kept>, ahead: bool) -> Result<Ready, String> {
    compiled(enrolled, digest, wasm, kept, ahead, Ahead::get().is_none_or(|it| it.may_hurry))
}
/// `may_hurry`: what is compiled ahead comes sooner once somebody waits for it. Where it goes on coming last, whoever needs it would wait
/// behind everything that this machine does: they compile it themselves instead, and it is made by whoever is ready first.
fn compiled(enrolled: bool, digest: &str, wasm: &[u8], kept: Option<&Kept>, ahead: bool, may_hurry: bool) -> Result<Ready, String> {
    static USED: AtomicU64 = AtomicU64::new(0);
    static ONE_AHEAD: Mutex<()> = Mutex::new(());
    let (machine, now) = (machine(enrolled)?, USED.fetch_add(1, Relaxed));
    let one = {
        let mut compiled = machine.compiled.lock().unwrap();
        if compiled.len() >= KEPT && !compiled.contains_key(digest) {
            if let Some(oldest) = compiled.iter().min_by_key(|(_, (used, _))| *used).map(|(digest, _)| digest.clone()) {
                compiled.remove(&oldest);
            }
        }
        let (used, one) = compiled.entry(digest.to_string()).or_default();
        *used = now;
        one.clone()
    };
    // (One after the other: whoever needs the one that is compiled there now waits for nothing else.)
    let _next = ahead.then(|| ONE_AHEAD.lock().unwrap());
    // Of whoever compiles it ahead and whoever needs it the second hears of the first: and that one says that there is a hurry.
    if ahead { &one.ahead } else { &one.needed }.store(true, SeqCst);
    let needed = one.needed.load(SeqCst);
    let _hurry = Ahead::get().filter(|_| may_hurry && one.made.get().is_none() && one.ahead.load(SeqCst) && needed).map(Ahead::hurries);
    let alone = ahead && !may_hurry && !needed;
    let own = Ahead::get().filter(|_| ahead && (may_hurry || alone));
    let compile = || {
        #[cfg(test)]
        tests::waits(digest);
        Module::new(&machine.engine, wasm)
    };
    let make = || {
        // SAFETY: what is taken back is run as it is, so it has to be what `keep` wrote: `Kept` hands out nothing else.
        let again = kept.and_then(|kept| kept.code(digest, &machine.name)).and_then(|code| unsafe { Module::deserialize(&machine.engine, code) }.ok());
        let (is_kept, module) = (again.is_some(), again.map_or_else(|| own.map_or_else(compile, |own| own.pool.install(compile)), Ok));
        let code = module.and_then(|module| machine.linker.instantiate_pre(&module)).map_err(|e| format!("{e:#}"))?;
        Ok(Ready { code, again: is_kept, kept: Arc::new(AtomicBool::new(is_kept)) })
    };
    // (Whoever comes while it is made in there waits until it is.)
    let made = if alone && one.made.get().is_none() { let made = make(); one.made.get_or_init(|| made) } else { one.made.get_or_init(make) };
    // (Whoever needs it next tries again.)
    if made.is_err() {
        machine.compiled.lock().unwrap().remove(digest);
    }
    made.clone()
}

/// Where this node keeps what it compiled: in a folder of its own among an app's caches.
pub fn kept(caches: &str, node: &str, key: &crate::sign::Key) -> Option<Arc<Kept>> {
    Some(Arc::new(Kept::new(std::path::Path::new(caches).join(node), key)))
}
/// Had an earlier start kept it, and is it kept for the next one?
pub fn is_kept(ready: &Ready) -> (bool, bool) {
    (ready.again, ready.kept.load(Relaxed))
}
/// Keep what was compiled for the composition with this number for the next start, unless that was done.
pub fn keep(enrolled: bool, number: u64, digest: &str, ready: &Ready, kept: &Kept) {
    // (What this program compiled may be kept by another of its nodes, or have gone since with what this one had.)
    if ready.kept.load(Relaxed) && kept.has(digest) {
        return;
    }
    if let (Ok(machine), Ok(code)) = (machine(enrolled), ready.code.module().serialize()) {
        ready.kept.store(kept.keep(number, digest, &machine.name, code), Relaxed);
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
pub(crate) use tests::{another_start, held, until_there_is_a_hurry};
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
        // It takes every thread there is where it is compiled.
        let (taken, over, goes_on) = (&AtomicU64::new(0), &Mutex::new(false), &std::sync::Condvar::new());
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let _ = may.recv();
                *over.lock().unwrap() = true;
                goes_on.notify_all();
            });
            rayon::broadcast(|it| {
                if taken.fetch_add(1, SeqCst) + 1 == it.num_threads() as u64 {
                    let _ = says.send(());
                }
                drop(goes_on.wait_while(over.lock().unwrap(), |over| !*over).unwrap());
            });
        });
    }

    /// (Only so long where it fails.)
    const SOON: Duration = Duration::from_secs(20);

    /// Another start is another process: here, one that knows nothing of this component any more.
    pub(crate) fn another_start(enrolled: bool, digest: &str) {
        machine(enrolled).unwrap().compiled.lock().unwrap().remove(digest);
    }

    /// Until somebody waits for what is compiled ahead.
    pub(crate) fn until_there_is_a_hurry() {
        let began = std::time::Instant::now();
        while Ahead::get().unwrap().hurry.lock().unwrap().0 == 0 {
            assert!(began.elapsed() < SOON, "nobody said that somebody waits for it");
            std::thread::yield_now();
        }
    }

    /// A component that does nothing: a module that is empty.
    const EMPTY: &[u8] = b"\0asm\x01\0\0\0";
    /// One with four functions that do nothing: there are pieces of it for several threads.
    const PIECES: &[u8] = b"\0asm\x01\0\0\0\x01\x04\x01\x60\0\0\x03\x05\x04\0\0\0\0\x0a\x0d\x04\x02\0\x0b\x02\0\x0b\x02\0\x0b\x02\0\x0b";

    #[test]
    fn the_next_start_takes_back_what_was_compiled_and_compiles_again_what_was_changed() {
        let caches = std::env::temp_dir().join(format!("appd-machine-{}", crate::sign::uuid()));
        let kept = kept(caches.to_str().unwrap(), "a", &crate::sign::Key::from_seed([1; 32])).unwrap();
        let start = || {
            another_start(true, "empty");
            prepared(true, "empty", EMPTY, Share::default(), Some(&kept), false).unwrap()
        };
        let first = start();
        assert_eq!(is_kept(&first), (false, false));
        keep(true, 1, "empty", &first, &kept);
        assert_eq!(is_kept(&first), (false, true));
        assert_eq!(is_kept(&start()), (true, true));
        let file = std::fs::read_dir(caches.join("a")).unwrap().next().unwrap().unwrap().path();
        let mut changed = std::fs::read(&file).unwrap();
        changed[100] ^= 1;
        std::fs::write(&file, changed).unwrap();
        assert_eq!(is_kept(&start()), (false, false));
        std::fs::remove_dir_all(caches).unwrap();
    }

    #[test]
    fn what_two_nodes_need_at_once_is_compiled_once() {
        let (hold, (says, done)) = (held("twice"), channel());
        let asks = || {
            let says = says.clone();
            std::thread::spawn(move || says.send(prepared(true, "twice", EMPTY, Share::default(), None, false).unwrap()).unwrap());
        };
        asks();
        hold.begins.recv().unwrap();
        // The first is still at it, so the second has nothing yet either.
        asks();
        assert!(done.recv_timeout(Duration::from_millis(300)).is_err());
        hold.goes_on.send(()).unwrap();
        assert!(Arc::ptr_eq(&done.recv().unwrap().kept, &done.recv().unwrap().kept));
    }

    #[test]
    fn whoever_needs_a_component_does_not_wait_for_what_nobody_needs_yet() {
        let (hold, (says, done)) = (held("ahead"), channel());
        std::thread::spawn(|| prepared(true, "ahead", EMPTY, Share::default(), None, true));
        hold.begins.recv().unwrap();
        std::thread::spawn(move || says.send(prepared(true, "needed", PIECES, Share::default(), None, false).is_ok()));
        assert_eq!(done.recv_timeout(SOON), Ok(true));
        hold.goes_on.send(()).unwrap();
    }

    #[test]
    fn what_is_compiled_ahead_is_in_a_hurry_once_somebody_needs_it_and_is_not_compiled_twice() {
        let (hold, (says, done)) = (held("both"), channel());
        let asks = |ahead| {
            let says = says.clone();
            std::thread::spawn(move || says.send(compiled(true, "both", PIECES, None, ahead, true).unwrap()).unwrap());
        };
        asks(true);
        hold.begins.recv().unwrap();
        asks(false);
        until_there_is_a_hurry();
        hold.goes_on.send(()).unwrap();
        assert!(Arc::ptr_eq(&done.recv().unwrap().kept, &done.recv().unwrap().kept));
    }

    #[test]
    fn where_what_is_compiled_ahead_goes_on_coming_last_whoever_needs_it_does_not_wait_for_it() {
        let (hold, (says, done)) = (held("last"), channel());
        let asks = |ahead| {
            let says = says.clone();
            std::thread::spawn(move || says.send((ahead, compiled(true, "last", PIECES, None, ahead, false).unwrap())).unwrap());
        };
        asks(true);
        hold.begins.recv().unwrap();
        asks(false);
        let (ahead, needed) = done.recv_timeout(SOON).expect("they waited for what comes last");
        assert!(!ahead);
        hold.goes_on.send(()).unwrap();
        // There is one of it all the same.
        assert!(Arc::ptr_eq(&needed.kept, &done.recv().unwrap().1.kept));
    }
}
