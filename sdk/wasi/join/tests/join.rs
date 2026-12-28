//! What comes out is a component like any other, or a reason why it cannot be one.
use appd_wasi_join::{join, needs};
use wasmparser::{Parser, Payload, Validator, WasmFeatures};

/// As much of an adapter as the joiner needs: the real one (sdk/wasi/adapter) is joined to modules
/// in six languages, and run, by the acceptance tests.
const ADAPTER: &str = r#"(module
  (import "guest" "load" (func $load (param i32 i32 i32)))
  (import "guest" "store" (func $store (param i32 i32 i32)))
  (import "appd" "call" (func $call (param i32 i32) (result i32)))
  (import "appd" "result_read" (func $read (param i32)))
  (memory (export "memory") 1)
  (global $time (mut i64) (i64.const 7))
  (func (export "begin") (param i32 i32))
  (func (export "end"))
  (func (export "used") (result i32) (i32.const 5))
  (func (export "appd_call") (param i32 i32) (result i32) (call $call (local.get 0) (local.get 1)))
  (func (export "appd_result_read") (param i32) (call $read (local.get 0)))
  (func (export "clock_time_get") (param i32 i64 i32) (result i32)
    (i64.store (i32.const 16) (global.get $time))
    (call $store (local.get 2) (i32.const 16) (i32.const 8))
    (i32.const 0))
  (data (i32.const 32) "adapter"))"#;

fn joined(component: &str) -> Result<Vec<u8>, String> {
    join(&wat::parse_str(component).unwrap(), &wat::parse_str(ADAPTER).unwrap())
}
/// What a module asks for, and what it offers.
fn seen(wasm: &[u8]) -> (Vec<String>, Vec<String>) {
    let (mut asks, mut offers) = (vec![], vec![]);
    for payload in Parser::new(0).parse_all(wasm) {
        match payload.unwrap() {
            Payload::ImportSection(s) => asks.extend(s.into_imports().map(|i| i.unwrap()).map(|i| format!("{}.{}", i.module, i.name))),
            Payload::ExportSection(s) => offers.extend(s.into_iter().map(|e| e.unwrap().name.to_string())),
            _ => {}
        }
    }
    (asks, offers)
}

#[test]
fn what_comes_out_asks_for_nothing_but_the_five() {
    let out = joined(r#"(module
      (type $t (func (param i32) (result i32)))
      (import "wasi_snapshot_preview1" "clock_time_get" (func $clock (param i32 i64 i32) (result i32)))
      (import "wasi_snapshot_preview1" "path_open" (func $open (param i32 i32) (result i32)))
      (import "appd" "output" (func $output (param i32 i32)))
      (import "env" "abort" (func $abort (param i32 i32 i32 i32)))
      (memory (export "memory") 0)
      (table 1 funcref)
      (global $n (mut i32) (i32.const 3))
      (func $twice (type $t) (i32.mul (local.get 0) (i32.const 2)))
      (elem (i32.const 0) $twice)
      (func (export "_initialize") (global.set $n (call_indirect (type $t) (global.get $n) (i32.const 0))))
      (func (export "secret"))
      (func (export "appd_handle")
        (drop (call $clock (i32.const 0) (i64.const 1) (i32.const 8)))
        (if (i32.eqz (call $open (i32.const 0) (i32.const 0))) (then (call $abort (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0))))
        (call $output (i32.const 8) (i32.const 8)))
      (data (i32.const 0) "component"))"#).unwrap();
    // One memory: Safari runs no module that has two.
    Validator::new_with_features(WasmFeatures::all() & !WasmFeatures::MULTI_MEMORY).validate_all(&out).unwrap();
    let (mut asks, offers) = seen(&out);
    asks.sort();
    assert_eq!(asks, ["appd.call", "appd.output", "appd.result_read"]);
    assert_eq!(offers, ["memory", "appd_handle", "appd_used"]);
    assert!(!needs(&out).unwrap(), "joined once, it needs no more");
}

/// A component's libraries hand out memory as they like, and none may meet with the adapter's.
#[test]
fn a_component_that_asks_for_more_memory_gets_what_it_would_have() {
    let out = joined(r#"(module
      (import "wasi_snapshot_preview1" "clock_time_get" (func $clock (param i32 i64 i32) (result i32)))
      (import "appd" "output" (func $output (param i32 i32)))
      (memory (export "memory") 1 7)
      (func $all_empty (param $from i32) (param $to i32) (result i32)
        (loop $next
          (if (i64.ne (i64.load (local.get $from)) (i64.const 0)) (then (return (i32.const 0))))
          (local.set $from (i32.add (local.get $from) (i32.const 8)))
          (br_if $next (i32.lt_u (local.get $from) (local.get $to))))
        (i32.const 1))
      ;; Grown by so many pages: after those it had, empty, and what it had is as it was.
      (func $more (param $pages i32)
        (local $had i32)
        (local.set $had (memory.size))
        (if (i32.ne (memory.grow (local.get $pages)) (local.get $had)) (then (unreachable)))
        (if (i32.ne (memory.size) (i32.add (local.get $had) (local.get $pages))) (then (unreachable)))
        (if (i32.eqz (local.get $pages)) (then (return)))
        (if (i32.eqz (call $all_empty (i32.shl (local.get $had) (i32.const 16)) (i32.shl (memory.size) (i32.const 16)))) (then (unreachable)))
        (memory.fill (i32.shl (local.get $had) (i32.const 16)) (i32.const 255) (i32.shl (local.get $pages) (i32.const 16)))
        (if (i32.ne (i32.load8_u (i32.sub (i32.shl (local.get $had) (i32.const 16)) (i32.const 1))) (i32.const 255)) (then (unreachable))))
      (func $time (result i64)
        (drop (call $clock (i32.const 0) (i64.const 1) (i32.const 8)))
        (i64.load (i32.const 8)))
      (func (export "appd_handle")
        (memory.fill (i32.const 0) (i32.const 255) (i32.const 65536))
        (if (i64.ne (call $time) (i64.const 7)) (then (unreachable)))
        (call $more (i32.const 1)) (call $more (i32.const 0)) (call $more (i32.const 3))
        ;; There is no more than it said it would ever need, for the adapter's being there.
        (if (i32.ne (memory.grow (i32.const 3)) (i32.const -1)) (then (unreachable)))
        (call $more (i32.const 2))
        ;; What the adapter was built with is still what it has.
        (if (i64.ne (call $time) (i64.const 7)) (then (unreachable)))
        (call $output (i32.const 0) (memory.size))))"#).unwrap();
    let engine = wasmtime::Engine::default();
    let mut store = wasmtime::Store::new(&engine, 0);
    let mut linker = wasmtime::Linker::<i32>::new(&engine);
    linker.func_wrap("appd", "output", |mut to: wasmtime::Caller<'_, i32>, _: i32, pages: i32| *to.data_mut() = pages).unwrap();
    linker.func_wrap("appd", "call", |_: i32, _: i32| 0).unwrap();
    linker.func_wrap("appd", "result_read", |_: i32| ()).unwrap();
    let it = linker.instantiate(&mut store, &wasmtime::Module::new(&engine, &out).unwrap()).unwrap();
    it.get_typed_func::<(), ()>(&mut store, "appd_handle").unwrap().call(&mut store, ()).unwrap();
    assert_eq!(*store.data(), 7);
    // The adapter's own word on what of a system was used.
    assert_eq!(it.get_typed_func::<(), i32>(&mut store, "appd_used").unwrap().call(&mut store, ()).unwrap(), 5);
    let memory = it.get_memory(&mut store, "memory").unwrap();
    assert_eq!(memory.size(&store), 8);
    // What it was given to begin with has gone along to the end.
    assert_eq!(&memory.data(&store)[(7 << 16) + 32..][..7], b"adapter");
}

#[test]
fn a_component_that_asks_for_no_system_is_left_as_it_is() {
    let plain = wat::parse_str(r#"(module (import "appd" "input_len" (func (result i32))) (memory (export "memory") 1) (func (export "appd_handle")))"#).unwrap();
    assert!(!needs(&plain).unwrap());
}

#[test]
fn what_cannot_be_a_component_is_said() {
    let wasi = r#"(import "wasi_snapshot_preview1" "clock_time_get" (func (param i32 i64 i32) (result i32)))"#;
    for (module, why) in [
        (format!(r#"(module {wasi} (memory (export "memory") 1))"#), "does not export appd_handle"),
        (format!(r#"(module {wasi} (memory (export "memory") 1) (func (export "appd_handle") (param i32)))"#), "not a function that takes nothing"),
        (format!(r#"(module {wasi} (memory 1) (func (export "appd_handle")))"#), "does not export its memory"),
        (format!(r#"(module {wasi} (import "env" "fetch" (func)) (memory (export "memory") 1) (func (export "appd_handle")))"#), "it imports env.fetch"),
        (format!(r#"(module {wasi} (import "appd" "exec" (func)) (memory (export "memory") 1) (func (export "appd_handle")))"#), "it imports appd.exec"),
        (r#"(component)"#.to_string(), "component model"),
    ] {
        let said = joined(&module).unwrap_err();
        assert!(said.contains(why), "{module}: {said}");
    }
}
