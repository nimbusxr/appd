//! How much a request may carry, and how much a change may be answered with (ADR 92).
//!
//! Whoever reaches a host can send it anything, and what a host reads it has in memory. If that had no end, one
//! request that has none would take the process from everybody else. So no host keeps more of one than this,
//! nor sets anything aside because it is told how much will come. It is the same with no connection: what a
//! device takes there, the origin takes from it afterwards.
use crate::data::Answer;
use crate::told::TOLD;
use serde::Serialize;
use ts_rs::TS;

/// What people send, what a system outside answers, and what a component answers to a change: 4 MB. A change
/// is kept as one value until it is done with, and its answer for as long as its sender may ask for it again.
/// workerd's store takes 8 MB of one value, and a quote is kept as two characters.
pub const CARRIES: usize = 4 * MB;
/// What nodes tell a host, or each other, of all that they hold, and what a manager puts on a host: 32 MB.
/// workerd hands no more than that from one of its parts to another.
pub const TELLS: usize = 32 * MB;
/// What an application has at the root of a host's address (wellknown.rs), one file: 256 kB. One object keeps them for all
/// applications, and hands one out whole each time.
pub const ROOT: usize = 256_000;
/// How much more is let go by, and not kept, before whoever sends it is cut off: they are to hear why.
pub const PASSES: usize = 32 * MB;
const MB: usize = 1_000_000;
/// CARRIES, as whoever sends more is told.
pub const CARRIES_SAID: &str = "4 MB";

/// What a host goes by while it reads a request.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Carries {
    pub most: usize,
    pub passes: usize,
    pub refusal: Answer,
}

/// For a request to this address, as it was sent.
pub fn carries(path: &str) -> Carries {
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    let most = match (parts.next(), parts.next(), parts.next()) {
        (Some("_mesh" | "_admin"), ..) => TELLS,
        // (Changes, several in one list: no more than one of them may be by itself, and a node makes none that is longer.)
        (_, Some("_edge"), Some(TOLD)) => CARRIES,
        (_, Some("_edge"), _) => TELLS,
        _ => CARRIES,
    };
    Carries { most, passes: PASSES, refusal: Answer::error(413, "TOO_LARGE", format!("a request to this address carries at most {} MB", most / MB)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_can_be_kept_whatever_letters_it_is_made_of() {
        // As one value of workerd's store, with all that is kept beside it.
        let quotes = serde_json::to_string(&"\"".repeat(CARRIES)).unwrap();
        assert!(quotes.len() + 300_000 < 8 << 20, "{}", quotes.len());
        assert_eq!(CARRIES_SAID, format!("{} MB", CARRIES / MB));
    }

    #[test]
    fn nodes_and_managers_say_more_at_once_than_people() {
        for path in ["/shop/_edge/replica", "/_mesh/default", "/_admin/artifacts", "//shop//_edge/relay"] {
            assert_eq!(carries(path).most, TELLS, "{path}");
        }
        // What is written in another way is held to less, never to more.
        for path in ["/shop/main/orders", "/shop/%5Fedge/replica", "/shop/main/_edge", "/shop", "/", "", "/shop/_edge/told"] {
            assert_eq!(carries(path).most, CARRIES, "{path}");
        }
        let refusal = carries("/shop/main/orders").refusal;
        assert_eq!(refusal.status, 413);
        assert!(refusal.body.contains("at most 4 MB"), "{}", refusal.body);
    }
}
