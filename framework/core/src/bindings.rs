//! The core's interface as TypeScript, generated from the Rust types: `framework/host/src/core.gen.ts`.
//! A test fails when that file is out of date, and the host's type check fails when the host
//! no longer agrees with it.
use crate::api::{Request, Results};

pub fn typescript() -> String {
    appd_engine::bindings::module::<Request, Results>("core")
}
