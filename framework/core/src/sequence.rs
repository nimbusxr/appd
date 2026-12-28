//! Numbers handed out in order: the next ticket's, the next case's.
//!
//! A component's manifest names the numbers it hands out (`sequences`), and a scope's numbers of
//! one name are one component's (the engine holds it to that, as it does a route). The host
//! keeps the counter; a component asks for the next.
//!
//! One counter cannot be asked by a node that cannot reach it. So the origin gives an enrolled
//! node a block of numbers ahead of time, and writes down which node holds which block. The
//! node hands them out while it is cut off. A number is then something the request was given
//! where it ran, like the time: when the request is run again at the origin it gets the same
//! number, provided that node was leased it. A number nobody leased the node is refused,
//! and the request with it.
//!
//! What is given up: numbers from two places no longer say which came first, and a block a
//! node never uses is a gap. What is kept: no number is handed out twice.
use crate::nodes::{embedded, Holder, ToSign};
use crate::data::Published;
use crate::sign;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Some numbers of one sequence, given to one node: `from` up to but not including `to`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Block {
    /// The sequence: "{scope}/sequence:{name}".
    pub key: String,
    pub from: u64,
    pub to: u64,
}

/// The sequences a node may be leased numbers of, and how many at a time: those of the
/// components embedded on it whose teams said so. An enrolled node only: a node nobody
/// enrolled is anyone's, and would be handed numbers to throw away.
pub fn sequences(p: &Published, holder: &Holder) -> BTreeMap<String, u32> {
    if holder.scopes.is_none() {
        return BTreeMap::new();
    }
    p.snapshot.episodes.values().filter(|ep| embedded(ep, holder.scopes.as_deref(), &holder.held))
        .flat_map(|ep| ep.sequences.iter().filter(|(_, lease)| **lease > 0).map(|(name, lease)| (appd_engine::calculus::sequence_key(&ep.scope, name), *lease)))
        .collect()
}

/// Of those, the ones a node should ask for more of: it has under half a block left.
pub fn low(sequences: &BTreeMap<String, u32>, left: &BTreeMap<String, u64>) -> Vec<String> {
    sequences.iter().filter(|(key, lease)| left.get(*key).copied().unwrap_or(0) * 2 < **lease as u64).map(|(key, _)| key.clone()).collect()
}

/// The origin's word that these numbers are this node's to hand out.
pub fn lease(app: &str, node: &str, blocks: &[Block]) -> ToSign {
    let payload = json!({ "app": app, "node": node, "blocks": blocks }).to_string();
    ToSign { message: sign::lease_message(&payload), payload }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_asks_for_more_when_it_has_under_half_a_block_left() {
        let sequences = BTreeMap::from([("shop/sequence:orders".to_string(), 20u32), ("shop/sequence:receipts".to_string(), 20u32)]);
        let left = BTreeMap::from([("shop/sequence:orders".to_string(), 10u64), ("shop/sequence:receipts".to_string(), 9u64)]);
        assert_eq!(low(&sequences, &left), vec!["shop/sequence:receipts".to_string()]);
        assert_eq!(low(&sequences, &BTreeMap::new()).len(), 2);
    }
}
