//! Where a cell is at home, for whoever runs its processes (framework/server/keeper.sh): it asks the followers,
//! and has the cell move when nobody is at home any more.
//!
//!   appd-relay home     here <term> ready      start, or go on
//!                      here <term> settling   its bucket does not have everything yet
//!                      there <region>         not here: whoever runs ends
//!                      unknown                most followers are out of reach
//!
//! A cell moves when most of its followers have heard nobody for a while, and back to the region it
//! prefers once that has been there again for a while and has caught up. Whoever is first to ask
//! most of them for the next term has it, for its region; the others of that region agree.
use std::time::Duration;

use serde::Deserialize;

use crate::http::signature;

/// How many seconds nobody speaks for a cell until it moves. A process that is started again speaks
/// after two.
const SILENT: u64 = 8;
/// How long the region it prefers has been there when it goes back.
const BACK: u64 = 15;

/// What a follower says of itself (`/v1/status`).
#[derive(Clone, Debug, Deserialize)]
pub struct Said {
    pub who: String,
    term: u64,
    home: String,
    quiet: u64,
    there: u64,
    unsettled: usize,
    /// How many objects each region's bucket has waited for longer than it should.
    behind: std::collections::HashMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    Here { term: u64, ready: bool },
    There(String),
    Unknown,
    /// Ask the followers to have it here from this term on.
    Claim(u64),
}

/// `said`: what each follower says, if it answers.
pub fn decide(me: &str, prefers: &str, said: &[Option<Said>]) -> Where {
    let most = said.len() / 2 + 1;
    let there: Vec<&Said> = said.iter().flatten().collect();
    if there.len() < most {
        return Where::Unknown;
    }
    let count = |of: &dyn Fn(&Said) -> bool| there.iter().filter(|s| of(s)).count();
    let term = there.iter().map(|s| s.term).max().unwrap_or(0);
    if term == 0 {
        return if me == prefers && there.len() == said.len() { Where::Claim(1) } else { Where::Unknown };
    }
    // Both may have asked for it: whom more of them know has it, or the one that it prefers.
    let knows = |region: &str| count(&|s| s.term == term && s.home == region);
    let newest = there.iter().filter(|s| s.term == term);
    let home = newest.map(|s| s.home.as_str()).max_by_key(|home| (knows(home), *home == prefers)).expect("somebody said it");
    let know = knows(home);
    if home == me {
        let missed = count(&|s| s.term < term) > 0;
        return match know >= most {
            true => Where::Here { term, ready: count(&|s| s.term == term && s.home == me && s.unsettled == 0) >= most },
            false => Where::Claim(if missed { term } else { term + 1 }),
        };
    }
    let silent = count(&|s| s.quiet >= SILENT) >= most;
    let back = me == prefers && know == said.len() && count(&|s| s.quiet < SILENT && s.there >= BACK && s.behind.get(me).is_none_or(|&n| n == 0)) == said.len();
    if silent || back { Where::Claim(term + 1) } else { Where::There(home.to_owned()) }
}

/// The cell's followers, and who asks.
pub struct Cell {
    /// Who each is, and its address.
    pub followers: Vec<(String, String)>,
    pub key: Vec<u8>,
    pub region: String,
    pub prefers: String,
}

impl Cell {
    async fn ask(&self, http: &reqwest::Client) -> Vec<Option<Said>> {
        let asked = self.followers.iter().map(|(who, url)| async move {
            let said: Said = serde_json::from_slice(&http.get(format!("{url}/v1/status")).send().await.ok()?.bytes().await.ok()?).ok()?;
            // Another one is there now: it knows nothing of what this one had.
            (said.who == *who).then_some(said)
        });
        futures::future::join_all(asked).await
    }

    pub async fn look(&self) -> Result<Where, reqwest::Error> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(1)).build()?;
        let mut found = decide(&self.region, &self.prefers, &self.ask(&http).await);
        // Until its processes speak for it, this does.
        if let Where::Claim(term) | Where::Here { term, ready: false } = found {
            let claims = self.followers.iter().map(|(who, url)| {
                let target = format!("/v1/home?id={who}&term={term}&home={}", self.region);
                let signed = signature(&self.key, "POST", &target, b"");
                http.post(format!("{url}{target}")).header("authorization", signed).send()
            });
            futures::future::join_all(claims).await;
            // Whoever had it, the followers say now.
            found = match decide(&self.region, &self.prefers, &self.ask(&http).await) {
                Where::Claim(_) => Where::Unknown,
                found => found,
            };
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(term: u64, home: &str, quiet: u64, there: u64) -> Option<Said> {
        Some(Said { who: String::new(), term, home: home.into(), quiet, there, unsettled: 0, behind: [("east".into(), 0), ("west".into(), 0)].into() })
    }
    fn east(all: &[Option<Said>]) -> Where {
        decide("east", "east", all)
    }
    fn west(all: &[Option<Said>]) -> Where {
        decide("west", "east", all)
    }
    const READY: Where = Where::Here { term: 1, ready: true };

    #[test]
    fn it_begins_where_it_prefers_to_be() {
        let new = [said(0, "east", 0, 0), said(0, "east", 0, 0), said(0, "east", 0, 0)];
        assert_eq!((east(&new), west(&new)), (Where::Claim(1), Where::Unknown));
        let on = [said(1, "east", 0, 9), said(1, "east", 0, 9), said(0, "east", 0, 0)];
        assert_eq!((east(&on), west(&on)), (READY, Where::There("east".into())));
    }

    #[test]
    fn it_moves_when_most_have_heard_nobody_for_a_while() {
        let gone = [None, said(1, "east", SILENT, 0), said(1, "east", SILENT, 0)];
        assert_eq!(west(&gone), Where::Claim(2));
        // One of them may only be out of reach of where it is.
        assert_eq!(west(&[None, said(1, "east", SILENT, 0), said(1, "east", 1, 50)]), Where::There("east".into()));
        assert_eq!(east(&[said(1, "east", 0, 50), None, None]), Where::Unknown, "alone nobody is at home");
    }

    #[test]
    fn it_starts_once_its_bucket_has_what_most_of_them_had() {
        let mut moved = [said(2, "west", 0, 0), said(2, "west", 0, 0), said(1, "east", 60, 0)];
        assert_eq!(west(&moved), Where::Here { term: 2, ready: true });
        moved[0].as_mut().unwrap().unsettled = 3;
        assert_eq!(west(&moved), Where::Here { term: 2, ready: false });
        // Asked by too few so far: the rest are asked too.
        assert_eq!(west(&[said(2, "west", 0, 0), said(1, "east", 60, 0), None]), Where::Claim(2));
    }

    #[test]
    fn one_region_has_a_term_that_both_asked_for() {
        let two = [said(2, "west", 0, 0), said(2, "east", 0, 0), said(2, "west", 0, 0)];
        assert_eq!((east(&two), west(&two)), (Where::There("west".into()), Where::Here { term: 2, ready: true }));
        // One each, and the third is away, or has not heard of it.
        let even = [said(2, "west", 0, 0), said(2, "east", 0, 0), None];
        assert_eq!((east(&even), west(&even)), (Where::Claim(3), Where::There("east".into())));
        let even = [said(2, "west", 0, 0), said(2, "east", 0, 0), said(1, "east", 0, 0)];
        assert_eq!((east(&even), west(&even)), (Where::Claim(2), Where::There("east".into())));
    }

    #[test]
    fn it_goes_back_once_everybody_has_been_there_for_a_while() {
        let mut all = [said(2, "west", 0, BACK), said(2, "west", 1, 90), said(2, "west", 0, 90)];
        assert_eq!(east(&all), Where::Claim(3));
        assert_eq!(west(&all), Where::Here { term: 2, ready: true });
        all[0].as_mut().unwrap().behind.insert("east".into(), 1);
        assert_eq!(east(&all), Where::There("west".into()), "it has not caught up");
        all[0] = said(2, "west", 0, BACK - 1);
        assert_eq!(east(&all), Where::There("west".into()));
        all[0] = None;
        assert_eq!(east(&all), Where::There("west".into()));
    }
}
