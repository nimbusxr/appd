# ADR 30: What a host decides is one Rust crate, and both hosts run it

Status: accepted

**In the context of** two hosts, workerd at the origin and `appd-edge` on a store's machine or a
phone, that must agree on what happens to a request,
**facing** the same rules written twice, in TypeScript and in Rust, and found to differ only
when a scenario happened to cross the difference,
**we decided for** one crate, `framework/core/` (`appd-core`), of pure functions for everything a host
decides: which route serves a request and as whom, what a component may ask of the world and
what that resolves to, whose an entity is, what a node may be given, what a replayed request may
do, how records merge, what a signature covers. The edge host links it; the origin loads it as
WebAssembly, with the composition engine inside, and its TypeScript is what workerd requires
and nothing more: Durable Objects for storage, entrypoints for isolation, `fetch` for the front,
**and neglected** keeping the origin's logic in TypeScript and testing the two hosts against each
other, and replacing workerd with a Rust server (ADR 1 stands: workerd is the sandbox),
**to achieve** one place where a rule is written and tested, and a host that can be replaced
without the rules moving,
**accepting** a JSON call across the WebAssembly boundary for every decision at the origin, and
a generated TypeScript file (`framework/host/src/core.gen.ts`) that must be regenerated when a type changes,
**because** the project's owner asked for the origin's core in Rust, and the edge host had shown
that the core is small.

## Detail

The core has no I/O, no clock and no randomness. A host passes the time in, and 32 random bytes
where a key or a seal needs them. The origin's secret key never enters the core by itself: the
registry's Durable Object holds it and asks the core to sign a message or open a seal.

At the origin the core keeps one thing between calls: the published composition of each
application it has been shown (the newest 48). Asked about one it no longer has it answers
`UNLOADED`, and the host shows it again. So a request is decided without sending the composition
across the boundary each time.

`mise run bindings` writes `framework/host/src/engine.gen.ts` and `framework/host/src/core.gen.ts` from the Rust
types; a test fails when either is stale, and the host's type check fails when the host no
longer agrees with them.

What is still the host's own: storage (Durable Objects and their SQLite at the origin, one
SQLite file at a node), running a component (an isolate at the origin, an interpreter at a
node), the network, and the order things are done in. The supervisor that drives the engine's
reconciliation is TypeScript around the engine, as before.

Measured: `dist/core.wasm` is 1.65 MB with the engine in it, and has no imports.
