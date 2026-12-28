//! What a component counts, and whose side of what was running it falls on.
//!
//! A component says that something happened (`count`); the host keeps the number with the news
//! that the request is over, so it is counted once however often the request is run. With it
//! goes which version of every split component the request was given: the one that counts is
//! seldom the one that was changed.
use std::collections::BTreeMap;

use appd_engine::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::data::{Published, Who};

/// Split component -> the side a request was given: "main/notes~next@2.0.0", or "none" where it
/// was offered none.
pub type Arms = BTreeMap<String, String>;

/// Who served a request, or counted something in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Counted {
    pub by: String,
    pub version: String,
    pub arms: Arms,
}

pub fn arms(p: &Published, who: &Who) -> Arms {
    who.chosen.iter().map(|(family, given)| {
        let version = p.snapshot.episodes.values().filter(|ep| ep.entry == given.arm).max_by_key(|ep| ep.seq).map(|ep| ep.artifact.version.as_str()).unwrap_or("?");
        (family.clone(), if given.offered { format!("{}@{version}", given.arm) } else { "none".to_string() })
    }).collect()
}

/// What a node says a request was given where it ran. By the time the origin runs it again that
/// version may be gone, and what came of it is not another's doing. It is the node's word, about
/// what it did itself: that much, and no more, it can get wrong.
pub fn said(given: &Json) -> Option<Arms> {
    let plain = |s: &str| !s.is_empty() && s.len() <= 200 && s.chars().all(|c| c.is_ascii_graphic());
    let arms: Arms = given["arms"].as_object()?.iter().filter_map(|(family, arm)| Some((family.clone(), arm.as_str()?.to_string()))).filter(|(family, arm)| plain(family) && plain(arm)).take(64).collect();
    (!arms.is_empty()).then_some(arms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use appd_engine::audience::Assigned;
    use serde_json::json;

    #[test]
    fn a_count_says_which_side_of_what_was_split_it_falls_on() {
        let ep = |entry: &str, seq: u64, version: &str| (format!("{entry}#{seq}"), json!({
            "key": format!("{entry}#{seq}"), "entry": entry, "scope": "main", "name": entry, "family": "main/news", "arm": entry,
            "seq": seq, "state": "active", "artifact": { "name": "news", "version": version, "digest": "d" }, "config": null, "view": {}, "provides": {}, "entities": {},
        }));
        let episodes: serde_json::Map<String, Json> = [ep("main/news", 1, "1.0.0"), ep("main/news~next", 2, "2.0.0"), ep("main/news~next", 3, "2.0.1")].into_iter().collect();
        let p: Published = serde_json::from_value(json!({ "episodes": episodes, "routes": {}, "tables": {}, "splits": {}, "generation": 1, "grace": {} })).unwrap();
        let given = |arm: &str, offered: bool| Who { chosen: [("main/news".to_string(), Assigned { arm: arm.into(), offered })].into(), ..Who::default() };
        assert_eq!(arms(&p, &given("main/news", true))["main/news"], "main/news@1.0.0");
        assert_eq!(arms(&p, &given("main/news~next", true))["main/news"], "main/news~next@2.0.1", "the one that runs now");
        assert_eq!(arms(&p, &given("main/news", false))["main/news"], "none");
        assert!(arms(&p, &Who::default()).is_empty(), "nothing is split");
    }

    #[test]
    fn what_a_node_says_it_ran_is_names_and_nothing_else() {
        assert_eq!(said(&json!({ "now": {}, "arms": { "main/news": "main/news~next@2.0.0" } })).unwrap().len(), 1);
        assert_eq!(said(&json!({ "arms": { "main/news": 7, "a b": "c", "main/x": "two words" } })), None);
        assert_eq!(said(&json!({ "now": {} })), None);
    }
}
