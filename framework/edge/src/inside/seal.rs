//! Sealing is for what one node hands another. A browser reaches no other node, so nothing is ever
//! sealed for it, and it can open nothing. A server's node is asked by every device around it.
use super::sign::Key;
use appd_core::seal;
pub use appd_core::seal::{answer, seal};

pub fn public(key: &Key) -> String {
    match key {
        Key::Own(key) => seal::public(key),
        Key::Browsers(_) => String::new(),
    }
}
pub fn unseal(key: &Key, sealed: &str) -> Option<Vec<u8>> {
    match key {
        Key::Own(key) => seal::unseal(key, sealed),
        Key::Browsers(_) => None,
    }
}
pub fn answer_key(key: &Key, id: &str) -> String {
    match key {
        Key::Own(key) => seal::answer_key(key, id),
        Key::Browsers(_) => String::new(),
    }
}
pub fn read_answer<'a>(key: &Key, ids: impl Iterator<Item = &'a str>, sealed: &str) -> Option<Vec<u8>> {
    match key {
        Key::Own(key) => seal::read_answer(key, ids, sealed),
        Key::Browsers(_) => None,
    }
}
