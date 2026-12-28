# ADR 20: The edge has a host of its own, in Rust, and it is one host for a store and a phone

Status: accepted; the interpreter it names is superseded by ADR 55. The service worker it set aside is where
this same host runs in a browser since ADR 83

**In the context of** an application that has to go on working where the origin cannot be
reached, in a store whose link is down and on a phone with no reception,
**facing** an origin host that is workerd, which runs on neither a phone nor a small machine in
a back office as a library,
**we decided for** a second host, `framework/edge/` (`appd-edge`): one Rust crate that is a program for a
store's machine and a static library an app links, running the same WebAssembly artifacts in an
interpreter (wasmi) over SQLite,
**and neglected** porting the origin host to Rust first, a JavaScript runtime on the device, and
a web-only answer (a service worker),
**to achieve** one implementation of the offline behaviour for every place that is not the
origin, with nothing on the device that can run code its composition did not place there,
**accepting** two hosts that must agree on the component boundary and the request path, and an
interpreter that is slower than workerd's compiler,
**because** the component boundary is a message (ADR 3) and components are WebAssembly only (ADR
1), so a second host is five imported functions and a dispatch table, not a second platform.

## Detail

The edge host implements the same five guest imports as the origin's shim, the same host
operations (`info`, `now`, `uuid`, `subject`, `call`, `entries`, `invokeEntry`, `entity`,
`state.*`), the same route matching and the same reach rules for variants. It reuses the
engine's own view types for the published composition, so it reads exactly what the origin
publishes.

It uses an interpreter on purpose. A phone's operating system does not let an app generate
machine code, and a store's machine should not need to. wasmi is built with its loop dispatch
(`portable-dispatch`): its default relies on the compiler turning calls into jumps, which it did
not do for the iOS simulator, and every instruction then deepened the stack until the app died.
Each call is metered (fuel), capped in memory (64 MB) and in depth (24).

One process can hold any number of nodes (`/@{node}/...`), which is how the acceptance scenarios
stand in for many stores and phones with one service. A phone runs one, inside the app,
listening on the loopback address only.

The origin host stays workerd. What both hosts decide has since been moved to one Rust crate
that both run (ADR 30), so "two hosts that must agree" is now two fronts around one core.
