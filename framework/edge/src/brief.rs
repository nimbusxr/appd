//! What is held for a moment, and never while a call is put aside.
//!
//! Where a node is a module inside another program there is one thread, and another call that needed it then could not wait for it: the node
//! ends (inside/os.rs). That nobody does is checked wherever a call may be put aside, not only when two of them meet. A program on a device has
//! threads, where that goes well, so its tests check it too (os.rs), or nobody would notice before an edge server runs the same.
use std::cell::Cell;
use std::ops::{Deref, DerefMut};
use std::panic::Location;

thread_local! {
    static HELD: Cell<u32> = const { Cell::new(0) };
    static SINCE: Cell<Option<&'static Location<'static>>> = const { Cell::new(None) };
}

#[track_caller]
pub fn let_go_of_all() {
    let held = HELD.with(Cell::get);
    assert!(held == 0, "what is held for a moment is let go of before a call is put aside: {held}, since {}", SINCE.with(Cell::get).map(Location::to_string).unwrap_or_default());
}

pub struct Brief<G> {
    it: G,
    _one: One,
}
struct One;
impl<G> Brief<G> {
    #[track_caller]
    pub fn new(it: G) -> Brief<G> {
        let here = Location::caller();
        if HELD.with(|n| n.replace(n.get() + 1)) == 0 {
            SINCE.with(|since| since.set(Some(here)));
        }
        Brief { it, _one: One }
    }
    /// It is held no more, or by something else that knows.
    #[cfg(test)]
    pub fn let_go(self) -> G {
        self.it
    }
}
impl Drop for One {
    fn drop(&mut self) {
        HELD.with(|n| n.set(n.get() - 1));
    }
}
impl<G: Deref> Deref for Brief<G> {
    type Target = G::Target;
    fn deref(&self) -> &G::Target {
        &self.it
    }
}
#[cfg(test)]
impl<G: std::fmt::Debug> std::fmt::Debug for Brief<G> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.it.fmt(f)
    }
}
impl<G: DerefMut> DerefMut for Brief<G> {
    fn deref_mut(&mut self) -> &mut G::Target {
        &mut self.it
    }
}
