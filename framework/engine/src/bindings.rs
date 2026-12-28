//! The engine's interface as TypeScript, generated from the Rust types.
//!
//! The host is TypeScript and talks to the engine in JSON. Rather than describing that JSON a
//! second time by hand, the host imports the declarations produced here
//! (`framework/host/src/engine.gen.ts`). A test fails when that file is out of date, and the host's type
//! check fails when the host no longer agrees with it.
use crate::api::{Request, Results};
use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::{Config, TypeVisitor, TS};

struct Collect<'a> {
    config: &'a Config,
    seen: BTreeSet<TypeId>,
    /// type name -> declaration
    declarations: BTreeMap<String, String>,
}

impl TypeVisitor for Collect<'_> {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        // Only a named type has a declaration; anything else (a list, a map, an option) is
        // written out where it is used, and only what it is made of needs visiting.
        if T::output_path().is_some() {
            let declaration = format!("{}export {}", T::docs().unwrap_or_default(), T::decl(self.config));
            self.declarations.insert(T::ident(self.config), declaration);
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

/// Every type that crosses between the engine and a host, as one TypeScript module.
pub fn typescript() -> String {
    module::<Request, Results>("engine")
}

/// What `framework/{whose}` can be asked and what it answers, with every type these are made of.
pub fn module<Request: TS + 'static, Results: TS + 'static>(whose: &str) -> String {
    // Sequence numbers are far below 2^53, and JSON.parse reads them as numbers anyway.
    let config = Config::new().with_large_int("number");
    let mut all = Collect { config: &config, seen: BTreeSet::new(), declarations: BTreeMap::new() };
    all.visit::<Request>();
    all.visit::<Results>();
    let mut out = format!("// Generated from the {whose}'s Rust types (framework/{whose}/src/bindings.rs). Do not edit:\n// change the Rust type and run `mise run bindings`.\n");
    for declaration in all.declarations.values() {
        out.push('\n');
        out.push_str(declaration.trim_end());
        out.push('\n');
    }
    out
}
