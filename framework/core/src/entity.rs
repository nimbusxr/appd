//! Whose a business entity is, and when its time is over.
//!
//! An entity's identity and stored state belong to its host. Its behaviour belongs to whichever
//! component currently implements its kind. Ownership is fenced by episode number, which only
//! grows: once a newer episode of the owning component has touched an entity, an older one is
//! refused. That is what stops a stale version of a component from writing to state a newer
//! version has taken over.
//!
//! Variants of one component run at the same time and work on the same entities, so the entity
//! passes back and forth between them. The fence is therefore kept per variant: a variant is
//! refused only once a newer episode of that same variant has been here, and an episode that
//! has already left the composition is refused once anything newer has.
//!
//! An entity ends when its component has deleted everything in it, or when the time its kind stays
//! (`keep` in a manifest) has passed since it last changed. Then its host deletes all that was ever
//! kept of it. It wakes itself for that, and nobody who asks for an entity waits for it. What an
//! entity's operations said to a change stays until that cannot be gone on with any more: without it,
//! one would be done a second time, to a new entity of the same name.
use crate::data::Published;
use crate::once::SAID_KEPT_MS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Who last took ownership of an entity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Owner {
    pub seq: u64,
    pub episode: String,
    pub artifact: String,
    pub schema: u32,
    /// entry -> the newest episode of it that has touched this entity.
    pub fences: BTreeMap<String, u64>,
}

/// The episode that wants to operate on an entity.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Claimant {
    pub episode: String,
    pub entry: String,
    pub seq: u64,
    /// "name@version".
    pub artifact: String,
    /// The schema this episode stores the kind at, and the older ones it can read.
    pub schema: u32,
    pub reads: Vec<u32>,
    /// How long the kind stays, by this episode: see `EntityDecl::keep`. In seconds.
    #[serde(default)]
    #[ts(optional)]
    pub keep: Option<u32>,
    /// Still part of the composition, or only finishing work.
    pub live: bool,
    /// "kind/id", for messages.
    pub entity: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Owned {
    /// The owner from now on. None: it is this episode's already, and nothing changes.
    pub owner: Option<Owner>,
    /// Another episode held the entity until now: whatever it has running there is stopped.
    pub superseded: bool,
    pub keeps: Keeps,
}

/// How long what is kept of an entity stays, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Keeps {
    /// What an operation said, for a change that may still be gone on with (once.rs).
    pub said: u64,
    /// Where its kind has an end: that the entity changed is noted this often at most, so that most changes
    /// write nothing more for it. What is noted is until when it may have changed, then: so it never ends early.
    pub noted: Option<u64>,
    /// So long after a change that is noted it ends.
    pub ends: Option<u64>,
}

const HOUR_MS: u64 = 3_600_000;

fn keeps(seconds: Option<u32>) -> Keeps {
    let ms = seconds.map(|s| u64::from(s) * 1_000);
    let noted = ms.map(|ms| (ms / 10).min(HOUR_MS));
    Keeps { said: SAID_KEPT_MS, noted, ends: ms.zip(noted).map(|(ms, noted)| ms + noted) }
}

/// What is there of an entity.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Found {
    /// Whether its component has anything stored in it.
    pub any: bool,
    /// Whether there is a record of who wrote what (merge.rs), which says what was deleted as well.
    pub record: bool,
    /// Until when it may have changed, as far as that was noted.
    pub changed: Option<u64>,
    /// When an operation last said something that was kept.
    pub said: Option<u64>,
}

/// What is to become of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Fate {
    /// It stays, and there is nothing to come back for.
    Stays,
    /// It is looked at again then.
    Until { at: u64 },
    /// Everything in it is deleted now, and it is looked at again then: what its operations said still counts.
    Ends { at: u64 },
    /// All of it goes.
    Goes,
}

/// Nobody implements its kind now. Somebody may again, and say how long it stays.
const NOBODYS_MS: u64 = 30 * 24 * HOUR_MS;

/// How long it stays is what the components say that implement its kind now, whatever they said when
/// it was written. Where versions run beside each other, the longest holds.
pub fn fate(composition: &Published, scope: &str, kind: &str, found: &Found, now: u64) -> Fate {
    let implemented: Vec<_> = composition.snapshot.episodes.values().filter(|e| e.scope == scope).filter_map(|e| e.entities.get(kind)).collect();
    // A copy that comes back from a node is settled by what the record says was deleted.
    let empty = !found.any && !(found.record && (implemented.is_empty() || implemented.iter().any(|e| e.merge.is_some())));
    if !empty {
        if implemented.is_empty() {
            return Fate::Until { at: now + NOBODYS_MS };
        }
        // (Settled by merge, it has no end: desired.rs in the engine.)
        let Some(longest) = implemented.iter().map(|e| e.keep).collect::<Option<Vec<_>>>().and_then(|all| all.into_iter().max()) else { return Fate::Stays };
        let at = found.changed.unwrap_or(now) + u64::from(longest) * 1_000;
        if at > now {
            return Fate::Until { at };
        }
    }
    match found.said.map(|at| at + SAID_KEPT_MS).filter(|at| *at > now) {
        Some(at) if empty => Fate::Until { at },
        Some(at) => Fate::Ends { at },
        None => Fate::Goes,
    }
}

/// Whether a version that stores a kind in the form `schema`, and says that it `reads` these others, can read what is in this one.
pub fn can_read(schema: u32, reads: &[u32], form: u32) -> bool {
    form == schema || reads.contains(&form)
}

pub fn own(owner: Option<&Owner>, by: &Claimant) -> Result<Owned, String> {
    let keeps = keeps(by.keep);
    let Some(owner) = owner else {
        let fences = BTreeMap::from([(by.entry.clone(), by.seq)]);
        return Ok(Owned { owner: Some(Owner { seq: by.seq, episode: by.episode.clone(), artifact: by.artifact.clone(), schema: by.schema, fences }), superseded: false, keeps });
    };
    if owner.episode == by.episode {
        return Ok(Owned { owner: None, superseded: false, keeps });
    }
    let mut fences = owner.fences.clone();
    let newest = fences.values().copied().max().unwrap_or(0);
    if by.seq < fences.get(&by.entry).copied().unwrap_or(0) || (!by.live && by.seq < newest) {
        return Err(format!("fenced: {} now belongs to {} ({}); {} is stale", by.entity, owner.episode, owner.artifact, by.episode));
    }
    if !can_read(by.schema, &by.reads, owner.schema) {
        return Err(format!("{} is stored at schema {}, which {} (schema {}) does not declare it can read", by.entity, owner.schema, by.artifact, by.schema));
    }
    fences.insert(by.entry.clone(), by.seq);
    // It is in the form it was stored in until this one stores something (`stores` in framework/host/src/entity.ts): one that only
    // looks changes nothing for the version before it, should that come back.
    Ok(Owned { owner: Some(Owner { seq: by.seq, episode: by.episode.clone(), artifact: by.artifact.clone(), schema: owner.schema, fences }), superseded: true, keeps })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by(episode: &str, seq: u64, live: bool) -> Claimant {
        Claimant { episode: episode.into(), entry: episode.split('#').next().unwrap().into(), seq, artifact: "cart@1.0.0".into(), schema: 1, reads: vec![], keep: None, live, entity: "cart/ada".into() }
    }

    #[test]
    fn a_stale_episode_is_fenced_out() {
        let first = own(None, &by("shop/cart#1", 1, true)).unwrap().owner.unwrap();
        let second = own(Some(&first), &by("shop/cart#2", 2, true)).unwrap();
        assert!(second.superseded);
        let owner = second.owner.unwrap();
        assert!(own(Some(&owner), &by("shop/cart#1", 1, false)).unwrap_err().starts_with("fenced: cart/ada"));
        assert!(own(Some(&owner), &by("shop/cart#2", 2, true)).unwrap().owner.is_none());
    }

    #[test]
    fn variants_pass_an_entity_back_and_forth() {
        let base = own(None, &by("shop/cart#1", 1, true)).unwrap().owner.unwrap();
        let variant = own(Some(&base), &by("shop/cart~next#2", 2, true)).unwrap().owner.unwrap();
        assert!(own(Some(&variant), &by("shop/cart#1", 1, true)).is_ok());
    }

    #[test]
    fn an_entity_is_in_the_form_it_was_stored_in_whoever_looks_at_it() {
        let first = own(None, &by("shop/cart#1", 1, true)).unwrap().owner.unwrap();
        let next = Claimant { schema: 2, reads: vec![1], ..by("shop/cart#2", 2, true) };
        let mut looked = own(Some(&first), &next).unwrap().owner.unwrap();
        assert_eq!((looked.episode.as_str(), looked.schema), ("shop/cart#2", 1));
        assert!(own(Some(&looked), &by("shop/cart#3", 3, true)).is_ok());
        looked.schema = next.schema; // it stored something
        assert_eq!(own(Some(&looked), &by("shop/cart#3", 3, true)).unwrap_err(), "cart/ada is stored at schema 2, which cart@1.0.0 (schema 1) does not declare it can read");
    }

    /// A composition in which these implement "loan", each with how long it says one stays.
    fn composition(kept: &[(&str, Option<u32>)]) -> Published {
        let episodes: BTreeMap<String, serde_json::Value> = kept.iter().enumerate().map(|(i, (scope, keep))| {
            let mut loan = serde_json::json!({ "schema": 1, "reads": [] });
            if let Some(keep) = keep { loan["keep"] = (*keep).into(); }
            let entry = format!("{scope}/loans{i}");
            (format!("{entry}#1"), serde_json::json!({ "key": format!("{entry}#1"), "entry": entry, "scope": scope, "name": "loans", "family": entry, "arm": entry, "seq": 1, "state": "active",
                "artifact": { "name": "loans", "version": "1.0.0", "digest": "d" }, "config": null, "view": {}, "provides": {}, "entities": { "loan": loan } }))
        }).collect();
        serde_json::from_value(serde_json::json!({ "episodes": episodes, "tables": {}, "routes": {}, "splits": {}, "generation": 1, "grace": {} })).unwrap()
    }
    const DAY: u64 = 24 * HOUR_MS;

    #[test]
    fn an_entity_whose_kind_has_an_end_goes_that_long_after_it_last_changed() {
        let month = composition(&[("main", Some(30 * 86_400))]);
        let changed = |at| Found { any: true, record: false, changed: Some(at), said: Some(at) };
        let end = 30 * DAY;
        assert_eq!(fate(&month, "main", "loan", &changed(0), 0), Fate::Until { at: end });
        assert_eq!(fate(&month, "main", "loan", &changed(DAY), end), Fate::Until { at: end + DAY });
        assert_eq!(fate(&month, "main", "loan", &changed(0), end), Fate::Goes);
        // When it changed nobody noted: from now on, then.
        assert_eq!(fate(&month, "main", "loan", &Found { changed: None, ..changed(0) }, 5), Fate::Until { at: 5 + end });
        // That it changed is noted once an hour, or in a tenth of the time.
        assert_eq!(keeps(Some(30 * 86_400)), Keeps { said: SAID_KEPT_MS, noted: Some(HOUR_MS), ends: Some(end + HOUR_MS) });
        assert_eq!(keeps(Some(60)), Keeps { said: SAID_KEPT_MS, noted: Some(6_000), ends: Some(66_000) });
        // What its operations said stays for longer than such an entity.
        let minute = composition(&[("main", Some(60))]);
        assert_eq!(fate(&minute, "main", "loan", &changed(0), 60_000), Fate::Ends { at: SAID_KEPT_MS });
        assert_eq!(fate(&minute, "main", "loan", &Found { said: None, ..changed(0) }, 60_000), Fate::Goes);
    }

    #[test]
    fn how_long_is_what_the_composition_says_now_and_the_longest_of_it() {
        let old = Found { any: true, record: false, changed: Some(0), said: None };
        let asked = |kept: &[(&str, Option<u32>)]| fate(&composition(kept), "main", "loan", &old, 40 * DAY);
        assert_eq!(asked(&[("main", Some(86_400))]), Fate::Goes);
        assert_eq!(asked(&[("main", Some(86_400)), ("main", Some(90 * 86_400))]), Fate::Until { at: 90 * DAY });
        assert_eq!(asked(&[("main", Some(86_400)), ("main", None)]), Fate::Stays);
        assert_eq!(asked(&[("branch", Some(86_400))]), Fate::Until { at: 70 * DAY }, "nobody has it in this scope");
        assert_eq!(asked(&[]), Fate::Until { at: 70 * DAY });
    }

    #[test]
    fn an_empty_entity_goes_once_no_change_to_it_can_be_gone_on_with() {
        let (none, some) = (composition(&[]), composition(&[("main", None)]));
        let empty = Found { any: false, record: false, changed: Some(0), said: Some(HOUR_MS) };
        for composition in [&none, &some] {
            assert_eq!(fate(composition, "main", "loan", &empty, DAY), Fate::Until { at: 27 * HOUR_MS });
            assert_eq!(fate(composition, "main", "loan", &empty, 27 * HOUR_MS), Fate::Goes);
            assert_eq!(fate(composition, "main", "loan", &Found { said: None, ..empty }, 0), Fate::Goes);
        }
        // One that is settled by merge says what was deleted, to a node that comes back: it stays. Not
        // where the kind is settled that way no more.
        let recorded = Found { record: true, ..empty };
        assert_eq!(fate(&some, "main", "loan", &recorded, 27 * HOUR_MS), Fate::Goes);
        assert_eq!(fate(&none, "main", "loan", &recorded, 0), Fate::Until { at: 30 * DAY });
        let mut merged = some;
        for e in merged.snapshot.episodes.values_mut() {
            e.entities.get_mut("loan").unwrap().merge = Some(BTreeMap::new());
        }
        assert_eq!(fate(&merged, "main", "loan", &recorded, 27 * HOUR_MS), Fate::Stays);
    }
}
