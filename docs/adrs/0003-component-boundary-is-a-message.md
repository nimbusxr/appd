# ADR 3: The component boundary is a message, not an object model

Status: accepted

**In the context of** the boundary between a component and its host,
**facing** components that may be written in any language, and a substrate that does not support
the WebAssembly component model,
**we decided for** a message: one export (`appd_handle`), five imports, JSON in and out
**and neglected** the WebAssembly component model, for now, and an object model shared with the
host,
**to achieve** a boundary that any language compiling to wasm can implement and that can be
checked statically,
**accepting** untyped JSON at the boundary and the cost of encoding it (other languages than Rust
came with ADR 54),
**because** the component model would be the better boundary, and can replace this one once the
substrate supports it.

## Detail

One export (`appd_handle`), five imports, JSON in and out. Any language that compiles to wasm can
implement it; Rust is the one that has been. The WebAssembly component model would be a better
boundary once the substrate supports it.
