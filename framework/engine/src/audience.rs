//! Who gets which variant.
//!
//! A component can be offered to part of the traffic, and can run in several variants at once.
//! The calculus keeps every variant running as a fiber of its own; this module decides, for one
//! request, which of them that request reaches. The decision is a function of the request's
//! subject and of the arms on offer, and of nothing else: no state, no clock, no randomness.
//! The same subject therefore gets the same answer on every request and on every host.
//!
//! A request is assigned one arm per split component, once, where it enters. The assignment
//! travels with the request, so every component it passes through sees the same side.
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// One running variant of a split component, as the data path sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Arm {
    /// The variant's entry, e.g. "main/notes~next"; the component's own for its base.
    pub entry: String,
    /// Who it is offered to; everyone when absent.
    pub audience: Option<Audience>,
    /// On its way out: offered to nobody, still finishing what it started.
    pub leaving: bool,
}

/// What one request gets of one split component.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Assigned {
    /// The arm that serves this request.
    pub arm: String,
    /// Whether the request is in that arm's audience. Outside it, the request is offered
    /// nothing new, and still reaches whatever the arm keeps for work already started.
    pub offered: bool,
}

/// family -> its arms, in the order they are tried: variants by name, then the component itself.
pub type Splits = BTreeMap<String, Vec<Arm>>;
/// family -> what this request gets of it.
pub type Assignment = BTreeMap<String, Assigned>;

/// Where a subject falls for one arm, 0 to 99. The arm is part of the hash, so two splits do
/// not pick the same people; the share is not, so raising it keeps everyone already inside.
pub fn bucket(arm: &str, subject: &str) -> u32 {
    // FNV-1a over "arm\0subject", then a finalizer so that the low bits are well mixed.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in arm.bytes().chain(std::iter::once(0)).chain(subject.bytes()) {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    (h % 100) as u32
}

pub fn includes(audience: &Audience, arm: &str, subject: Option<&str>) -> bool {
    subject.is_some_and(|s| audience.subjects.iter().any(|x| x == s) || bucket(arm, s) < audience.percent)
}

fn choose(arms: &[Arm], subject: Option<&str>) -> Option<Assigned> {
    let staying = || arms.iter().filter(|a| !a.leaving);
    if let Some(arm) = staying().find(|a| a.audience.as_ref().is_none_or(|who| includes(who, &a.entry, subject))) {
        return Some(Assigned { arm: arm.entry.clone(), offered: true });
    }
    // In nobody's audience: offered nothing, served by the component itself, or failing that by
    // whatever is still there.
    staying().next_back().or(arms.last()).map(|arm| Assigned { arm: arm.entry.clone(), offered: false })
}

/// Assign a request its arm of every split component. `previous` is what the request was given
/// where it entered: it keeps that for as long as the arm is still there, so a request sees one
/// side from start to finish even when the composition changes under it.
pub fn assign(splits: &Splits, subject: Option<&str>, previous: &Assignment) -> Assignment {
    let mut out = Assignment::new();
    for (family, arms) in splits {
        let kept = previous.get(family).and_then(|was| arms.iter().find(|a| a.entry == was.arm).map(|arm| Assigned { arm: arm.entry.clone(), offered: was.offered && !arm.leaving }));
        if let Some(chosen) = kept.or_else(|| choose(arms, subject)) {
            out.insert(family.clone(), chosen);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm(entry: &str, percent: Option<u32>, subjects: &[&str]) -> Arm {
        Arm { entry: entry.to_string(), audience: percent.map(|p| Audience { percent: p, subjects: subjects.iter().map(|s| s.to_string()).collect() }), leaving: false }
    }

    fn split(arms: Vec<Arm>) -> Splits {
        BTreeMap::from([("shop/pickup".to_string(), arms)])
    }

    fn got(splits: &Splits, subject: Option<&str>) -> (String, bool) {
        let a = assign(splits, subject, &Assignment::new()).remove("shop/pickup").unwrap();
        (a.arm, a.offered)
    }

    #[test]
    fn a_share_takes_about_that_share_of_subjects() {
        for percent in [1, 10, 50, 90] {
            let inside = (0..20_000).filter(|i| bucket("shop/pickup~next", &format!("shopper-{i}")) < percent).count();
            let expected = 200 * percent as usize;
            assert!(inside.abs_diff(expected) < expected / 5 + 60, "{percent}%: {inside} of 20000");
        }
    }

    #[test]
    fn raising_a_share_keeps_everyone_who_was_inside() {
        let (small, large) = (split(vec![arm("shop/pickup~next", Some(10), &[]), arm("shop/pickup", None, &[])]), split(vec![arm("shop/pickup~next", Some(40), &[]), arm("shop/pickup", None, &[])]));
        for i in 0..2000 {
            let subject = format!("shopper-{i}");
            if got(&small, Some(&subject)).0 == "shop/pickup~next" {
                assert_eq!(got(&large, Some(&subject)).0, "shop/pickup~next");
            }
        }
    }

    #[test]
    fn two_splits_do_not_pick_the_same_people() {
        let both = (0..5000).filter(|i| {
            let s = format!("shopper-{i}");
            bucket("shop/pickup~next", &s) < 50 && bucket("shop/promo~next", &s) < 50
        }).count();
        assert!((1000..1500).contains(&both), "{both} of 5000 are in both halves");
    }

    #[test]
    fn the_first_variant_whose_audience_matches_wins_and_the_base_takes_the_rest() {
        let splits = split(vec![arm("shop/pickup~a", Some(0), &["ada"]), arm("shop/pickup~b", Some(100), &[]), arm("shop/pickup", None, &[])]);
        assert_eq!(got(&splits, Some("ada")), ("shop/pickup~a".to_string(), true));
        assert_eq!(got(&splits, Some("bob")), ("shop/pickup~b".to_string(), true));
        // No subject is in no audience, whatever its share.
        assert_eq!(got(&splits, None), ("shop/pickup".to_string(), true));
    }

    #[test]
    fn outside_every_audience_a_request_is_served_and_offered_nothing() {
        let splits = split(vec![arm("shop/pickup", Some(0), &["ada"])]);
        assert_eq!(got(&splits, Some("ada")), ("shop/pickup".to_string(), true));
        assert_eq!(got(&splits, Some("bob")), ("shop/pickup".to_string(), false));
        assert_eq!(got(&splits, None), ("shop/pickup".to_string(), false));
    }

    #[test]
    fn a_leaving_arm_is_offered_to_nobody_and_serves_only_when_nothing_else_does() {
        let mut old = arm("shop/pickup~old", None, &[]);
        old.leaving = true;
        assert_eq!(got(&split(vec![arm("shop/pickup", None, &[]), old.clone()]), Some("ada")), ("shop/pickup".to_string(), true));
        assert_eq!(got(&split(vec![old]), Some("ada")), ("shop/pickup~old".to_string(), false));
    }

    #[test]
    fn a_request_keeps_its_arm_while_the_arm_is_there() {
        let before = split(vec![arm("shop/pickup~next", Some(0), &["ada"]), arm("shop/pickup", None, &[])]);
        let entered = assign(&before, Some("ada"), &Assignment::new());
        // The audience changes under the request: it stays where it was.
        let narrowed = split(vec![arm("shop/pickup~next", Some(0), &[]), arm("shop/pickup", None, &[])]);
        assert_eq!(assign(&narrowed, Some("ada"), &entered)["shop/pickup"].arm, "shop/pickup~next");
        assert_eq!(assign(&narrowed, Some("ada"), &Assignment::new())["shop/pickup"].arm, "shop/pickup");
        // The variant is gone: the request moves to what is left.
        let gone = split(vec![arm("shop/pickup", Some(0), &[])]);
        assert_eq!(assign(&gone, Some("ada"), &entered)["shop/pickup"], Assigned { arm: "shop/pickup".to_string(), offered: false });
    }
}
