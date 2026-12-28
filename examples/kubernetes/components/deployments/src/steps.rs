//! How far a rolling update may go in one step, and how many pods each replica set gets when a deployment is made larger or
//! smaller while one goes on. The rules are those of Kubernetes' own controller (`pkg/controller/deployment`: `rolling.go`, `sync.go`).
use appd::*;

/// What a deployment wants.
#[derive(Clone, Copy, Debug)]
pub struct Wants {
    pub replicas: i64,
    /// How many more there may be meanwhile, and how many fewer that answer.
    pub surge: i64,
    pub unavailable: i64,
}
/// A replica set, as far as that matters.
#[derive(Clone, Copy, Debug, Default)]
pub struct Set {
    /// How many it was told to have, and how many of its pods can answer.
    pub wants: i64,
    pub available: i64,
    /// Of what size the deployment was when it was told that, and how many there were to be at most.
    pub of: i64,
    pub most: i64,
}

impl Wants {
    pub fn of(deployment: &Value) -> Self {
        let (spec, rolling) = (&deployment["spec"], &deployment["spec"]["strategy"]["rollingUpdate"]);
        let replicas = int(&spec["replicas"]).max(0);
        if spec["strategy"]["type"] == "Recreate" {
            return Wants { replicas, surge: 0, unavailable: replicas };
        }
        // "25%" of 3 is one more, and none fewer.
        let share = |said: &Value, up: i64| match said.as_str().and_then(|said| said.strip_suffix('%')).and_then(|n| n.parse::<i64>().ok()) {
            Some(percent) => (percent * replicas + up) / 100,
            None => int(said),
        };
        let (surge, unavailable) = (share(&rolling["maxSurge"], 99), share(&rolling["maxUnavailable"], 0));
        Wants { replicas, surge, unavailable: if surge == 0 && unavailable == 0 { 1 } else { unavailable }.min(replicas) }
    }
    /// The most there may be.
    pub fn most(&self) -> i64 {
        if self.replicas > 0 { self.replicas + self.surge } else { 0 }
    }
    /// How many the new set may have, where there are already so many of all.
    pub fn next(&self, new: i64, all: i64) -> i64 {
        if new > self.replicas { self.replicas } else { new + (self.replicas + self.surge - all).clamp(0, self.replicas - new) }
    }
}

/// One step of a rolling update: which of the sets are to have how many now. `sets` are in the order in which they were made.
/// Each step changes a set, its pods follow, and that has the next step taken.
pub fn step(wants: Wants, sets: &[Set], new: usize) -> Vec<(usize, i64)> {
    let (all, up): (i64, i64) = (sets.iter().map(|set| set.wants).sum(), sets.iter().map(|set| set.available).sum());
    let next = wants.next(sets[new].wants, all);
    if next != sets[new].wants {
        return vec![(new, next)];
    }
    let (least, mut to) = (wants.replicas - wants.unavailable, sets.iter().map(|set| set.wants).collect::<Vec<_>>());
    // What the new one has and cannot answer yet does not take the place of an old one.
    let most = all - least - (sets[new].wants - sets[new].available);
    if most <= 0 {
        return Vec::new();
    }
    // Those go first that cannot answer anyway; then as many that can as are not missed.
    let mut left = most;
    for old in (0..sets.len()).filter(|n| *n != new) {
        let gone = (sets[old].wants - sets[old].available).clamp(0, left);
        to[old] -= gone;
        left -= gone;
    }
    let mut spare = (up - least).max(0);
    for old in (0..sets.len()).filter(|n| *n != new) {
        let gone = to[old].min(spare);
        to[old] -= gone;
        spare -= gone;
    }
    to.into_iter().enumerate().filter(|(n, to)| *to != sets[*n].wants).collect()
}

/// The deployment has another size than when its sets were told theirs. Whoever is alone gets all of it; while an update goes on
/// each gets its share, so that it is no more risky than it was.
pub fn resize(wants: Wants, sets: &[Set], new: Option<usize>) -> Vec<(usize, i64)> {
    let mut active: Vec<usize> = (0..sets.len()).filter(|n| sets[*n].wants > 0).collect();
    match active[..] {
        [] => return new.or(sets.len().checked_sub(1)).map(|only| (only, wants.replicas)).into_iter().collect(),
        [only] => return vec![(only, wants.replicas)],
        _ => {}
    }
    if new.is_some_and(|new| sets[new].wants == wants.replicas && sets[new].of == wants.replicas && sets[new].available == wants.replicas) {
        return active.into_iter().filter(|n| Some(*n) != new).map(|n| (n, 0)).collect();
    }
    let add = wants.most() - active.iter().map(|n| sets[*n].wants).sum::<i64>();
    // The largest first; of two alike the newer gets more, and the older loses more.
    active.sort_by_key(|n| (-sets[*n].wants, if add > 0 { -(*n as i64) } else { *n as i64 }));
    let mut added = 0;
    let mut to: Vec<(usize, i64)> = active.iter().map(|n| {
        let set = &sets[*n];
        let share = if wants.replicas == 0 { -set.wants } else { (set.wants * wants.most() * 2 + set.most.max(1)) / (set.most.max(1) * 2) - set.wants };
        let share = if add > 0 { share.clamp(0, add - added) } else { share.clamp(add - added, 0) };
        added += share;
        (*n, set.wants + share)
    }).collect();
    if let Some(first) = to.first_mut() {
        first.1 = (first.1 + add - added).max(0);
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wants(replicas: i64, surge: Value, unavailable: Value) -> Wants {
        Wants::of(&json!({ "spec": { "replicas": replicas, "strategy": { "type": "RollingUpdate", "rollingUpdate": { "maxSurge": surge, "maxUnavailable": unavailable } } } }))
    }

    #[test]
    fn a_share_is_rounded_so_that_an_update_can_go_on_and_nobody_is_missed() {
        let of = |w: Wants| (w.surge, w.unavailable);
        assert_eq!(of(wants(3, json!("25%"), json!("25%"))), (1, 0));
        assert_eq!(of(wants(10, json!("25%"), json!("25%"))), (3, 2));
        assert_eq!(of(wants(3, json!(0), json!("25%"))), (0, 1));
        assert_eq!(of(wants(2, json!(1), json!(5))), (1, 2));
    }

    #[test]
    fn three_pods_are_replaced_one_by_one() {
        let w = wants(3, json!("25%"), json!("25%"));
        let set = |wants, available| Set { wants, available, of: 3, most: 4 };
        assert_eq!(step(w, &[set(3, 3), set(0, 0)], 1), [(1, 1)]);
        // The new one does not answer yet: nothing goes.
        assert_eq!(step(w, &[set(3, 3), set(1, 0)], 1), []);
        assert_eq!(step(w, &[set(3, 3), set(1, 1)], 1), [(0, 2)]);
        assert_eq!(step(w, &[set(2, 2), set(1, 1)], 1), [(1, 2)]);
        // One that cannot answer is no loss.
        assert_eq!(step(w, &[set(3, 1), set(1, 1)], 1), [(0, 2)]);
        assert_eq!(step(w, &[set(0, 0), set(3, 3)], 1), []);
    }

    #[test]
    fn a_deployment_that_grows_in_the_middle_of_an_update_grows_everywhere() {
        // (The example in Kubernetes' documentation: 10 become 15 while 8 old ones and 5 new ones are there.)
        let w = wants(15, json!(3), json!(2));
        let to = resize(w, &[Set { wants: 8, available: 8, of: 10, most: 13 }, Set { wants: 5, available: 0, of: 10, most: 13 }], Some(1));
        assert_eq!(to, [(0, 11), (1, 7)]);
        assert_eq!(resize(wants(5, json!(1), json!(0)), &[Set::default(), Set { wants: 3, available: 3, of: 3, most: 4 }], Some(1)), [(1, 5)]);
        assert_eq!(resize(wants(0, json!(1), json!(0)), &[Set { wants: 2, available: 2, of: 3, most: 4 }, Set { wants: 2, available: 1, of: 3, most: 4 }], Some(1)), [(0, 0), (1, 0)]);
    }

    /// Whatever comes up when and falls over in between: there are never more than there may be, an update takes none away that is
    /// missed, and it comes to its end.
    #[test]
    fn an_update_never_takes_away_who_is_missed_and_comes_to_its_end() {
        let mut dice = 7u64;
        let mut roll = |n: u64| {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            dice % n
        };
        let told = |sets: &mut Vec<Set>, to: Vec<(usize, i64)>, w: Wants| {
            for (n, to) in to {
                sets[n].wants = to;
                sets[n].available = sets[n].available.min(to);
            }
            for set in sets.iter_mut() {
                (set.of, set.most) = (w.replicas, w.most());
            }
        };
        for round in 0..2_000 {
            let (mut size, surge, unavailable) = (1 + roll(12) as i64, roll(4) as i64, roll(4) as i64);
            let mut w = wants(size, json!(surge), json!(unavailable));
            let mut sets = vec![Set { wants: size, available: size, of: size, most: w.most() }, Set::default()];
            let (mut turns, mut may) = (0, w.most());
            loop {
                let new = sets.len() - 1;
                if sets[new].wants == size && sets[new].available == size && sets[..new].iter().all(|set| set.wants == 0) {
                    break;
                }
                turns += 1;
                assert!(turns < 1_000, "round {round}: it stands still at {sets:?}");
                match if turns < 40 { roll(12) } else { 11 } {
                    // Another version before this one is done, another size, or one falls over.
                    0 if sets.len() < 5 => sets.push(Set::default()),
                    1 => {
                        size = 1 + roll(12) as i64;
                        w = wants(size, json!(surge), json!(unavailable));
                        let to = resize(w, &sets, Some(new));
                        told(&mut sets, to, w);
                        may = sets.iter().map(|set| set.wants).sum::<i64>().max(w.most());
                    }
                    2 => {
                        let n = roll(sets.len() as u64) as usize;
                        sets[n].available = (sets[n].available - 1).max(0);
                    }
                    _ => {
                        let n = roll(sets.len() as u64) as usize;
                        sets[n].available = (sets[n].available + 1).min(sets[n].wants);
                    }
                }
                let (new, up): (usize, i64) = (sets.len() - 1, sets.iter().map(|set| set.available).sum());
                let to = step(w, &sets, new);
                told(&mut sets, to, w);
                let (all, still): (i64, i64) = (sets.iter().map(|set| set.wants).sum(), sets.iter().map(|set| set.available).sum());
                assert!(all <= may, "round {round}: more than there may be: {sets:?} {w:?}");
                assert!(still >= up.min(size - w.unavailable), "round {round}: {up} could answer, {still} are left: {sets:?} {w:?}");
            }
        }
    }
}
