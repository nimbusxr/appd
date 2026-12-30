//! The edge host.
//!
//! The origin (workerd, `framework/host/`) runs every component of an application. This runs the ones that
//! are embedded somewhere else as well: on a node the operator enrolled, or on somebody's own node. It is
//! one codebase for both: a program (`appd-edge`) for a machine, and a library an app links.
//!
//!   sign      Ed25519 signatures, the same messages the origin signs and checks
//!   store     what a node keeps, in SQLite
//!   runtime   running components: WebAssembly in an interpreter, and the request path
//!   node      a node: through the origin while it can be reached, by itself otherwise
//!   first     asking another node before the origin, and being asked
//!   together  several changes in one request
//!   outside   asking systems outside, such as the printer beside a server in a building
//!   times     how long the answers took that a node gave by itself
//!   present   showing who someone is to a node that cannot ask the origin, and being shown
//!   front     what is asked of a node itself, by whoever looks after it
//!   http      a port to ask it at: the same paths the origin answers, and those
//!   follows   an answer that goes on, for whoever asks there
//!   wire      reaching the origin: HTTPS, and plain HTTP no further than this machine
//!   machine   what a component runs in: wasmtime
//!   os        the clock, randomness and threads of the machine it is on
//!   ffi       the function an app calls
//!
//! In a browser (ADR 83) and in workerd on an edge server (ADR 87) it is the same, but for what those
//! give in place of a system: `inside/` has a `machine`, an `os`, a `sign`, a `seal` and a `wire` of its
//! own, and what the program around it calls.
#[cfg(any(test, target_arch = "wasm32"))]
mod brief;
mod first;
#[cfg(not(target_arch = "wasm32"))]
mod follows;
mod front;
pub mod node;
mod outside;
pub mod present;
mod remembered;
pub mod runtime;
pub mod store;
mod times;
mod together;
mod told;
mod waits;

#[cfg(not(target_arch = "wasm32"))]
pub mod ffi;
#[cfg(not(target_arch = "wasm32"))]
pub mod http;
#[cfg(not(target_arch = "wasm32"))]
mod kept;
#[cfg(not(target_arch = "wasm32"))]
mod listen;
#[cfg(not(target_arch = "wasm32"))]
pub mod machine;
#[cfg(not(target_arch = "wasm32"))]
mod os;
#[cfg(not(target_arch = "wasm32"))]
pub mod sign;
#[cfg(not(target_arch = "wasm32"))]
pub mod wire;
#[cfg(not(target_arch = "wasm32"))]
use appd_core::seal;

#[cfg(target_arch = "wasm32")]
pub mod inside;
#[cfg(target_arch = "wasm32")]
use inside::{machine, os, seal, sign, wire};
