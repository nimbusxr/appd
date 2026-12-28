# ADR 1: workerd is the substrate; components are WebAssembly only

Status: accepted

**In the context of** running components written by many teams inside one application,
**facing** a substrate, workerd, whose own documentation says it is not a hardened sandbox,
**we decided for** workerd as the substrate with components that are core WebAssembly modules
only: each may import nothing but the five `appd` functions, runs in a V8 isolate with no network
and one binding, and the whole host is meant to run inside an outer OS or VM sandbox
**and neglected** executing author-supplied JavaScript, and building a runtime of our own,
**to achieve** dynamic code loading, Durable Objects, facets and alarms from workerd, with a
component that can reach nothing it was not handed,
**accepting** that the outer sandbox is designed and not built here, and that a component must
be written in a language that compiles to wasm,
**because** a wasm module is confined by the same V8 sandbox the web relies on, and what it
imports can be checked statically when it is published.

## Detail

workerd gives dynamic code loading, Durable Objects, facets and alarms. Its own documentation
says it is not a hardened sandbox. The position taken: a component is a core wasm module that
can import only the five `appd` functions (checked statically at publish), runs in a V8 isolate
with no network (`globalOutbound: null`) and one binding, and the whole host is meant to run
inside an outer OS or VM sandbox. The outer sandbox is not built here. Author-supplied
JavaScript is never executed.
