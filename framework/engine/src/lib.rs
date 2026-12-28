//! The composition engine.
//!
//! Pure functions over a JSON state: no I/O, no clock, no randomness, no host. The core (framework/core/)
//! carries it wherever a host needs it.
//!
//!   types      the data model
//!   calculus   the rules: insert, retire, remove, begin, register, finish, leave, divert, unload
//!   desired    the declarative layer: a desired composition and the steps that reconcile to it
//!   audience   who gets which variant of a split component: one pure function per request
//!   views      read-only projections: snapshot, structure, status
//!   api        all of it behind one JSON request and answer, at work on one application, for hosts
//!   bindings   that interface as TypeScript declarations, for hosts written in it
pub mod api;
pub mod audience;
#[cfg(not(target_arch = "wasm32"))]
pub mod bindings;
pub mod calculus;
pub mod desired;
pub mod semver;
pub mod types;
pub mod views;

pub use desired::*;
pub use types::*;
pub use views::*;
