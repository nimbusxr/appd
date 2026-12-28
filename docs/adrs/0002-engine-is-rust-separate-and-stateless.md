# ADR 2: The engine is Rust, separate from the host, and stateless

Status: accepted; since ADR 95 it keeps the state between two questions, and an answer carries none

**In the context of** the composition engine and the workerd host around it,
**facing** rules that have to be tested on their own, and a host language that workerd imposes,
**we decided for** an engine that is a Rust crate of pure functions over a JSON state, built
natively and to a wasm module with three exports and no imports, with the host's TypeScript
types generated from the Rust ones
**and neglected** keeping the engine in TypeScript inside the host, where it began, and types
written by hand on the host's side,
**to achieve** an operation that cannot half-apply, an engine any other host can load, and two
sides that cannot drift apart silently,
**accepting** that the whole state crosses the boundary as JSON on every call, and that a
generated file has to be made again whenever a Rust type the host sees changes,
**because** JavaScript is then left only where workerd requires it, and decides nothing.

## Detail

`framework/engine/` is a Rust crate of pure functions over a JSON state. It builds two ways: natively, for
its tests and for any other host, and to a WebAssembly module with three exports and no imports,
which the workerd host loads. One call is one JSON request carrying the state and one JSON
answer carrying the new state; a refused operation answers with an error and no state, so it
cannot half-apply. The interface is declared once, in Rust: an enum of every request and a table
of what each answers with. The host's TypeScript types are generated from those
(`framework/host/src/engine.gen.ts`, by ts-rs, which is not in the wasm build's output), a test fails when
the generated file is stale, and the host is type-checked against it, so the two sides cannot
drift apart silently. JavaScript is left only where workerd requires it (Durable Object classes,
the worker loader, RPC entrypoints, HTTP), about 1,200 lines that decide nothing. The engine
began in TypeScript and was ported; the port had to pass the same rule tests, properties and
acceptance scenarios before the original was deleted.
