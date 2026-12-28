//! Up to where somebody was told, where an answer goes on.
//!
//! A component that is asked for what happens says with its answer where it left off, in words of its own: the number of
//! the last thing it told, say. When something has changed it is asked the same again, with that (framework/host/src/follows.ts,
//! framework/edge/src/follows.rs).
//!
//! It counts only where it was said. A node that cannot reach the origin numbers what happens there by itself, and the origin
//! numbers it anew when it hears of it: the 41st thing here is another there, and whoever went on from it would miss
//! something. So it is said with who said it, and nobody else goes on from there: the answer ends, and whoever asked begins again.
//!
//! Each open one takes memory of the instance that has it, so there are so many and no more: of each who asks, and in all.
//! Whoever has them counts them (framework/host/src/watch.ts, framework/edge/src/follows.rs). Who counts as one is said here.
use crate::data::{part, Answer};
use crate::sign::sha256hex;
use crate::tools::encode;
use appd_engine::Room;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use ts_rs::TS;

/// The header it is in: of the answer, and of the question for the rest.
pub const FOLLOWS: &str = "x-appd-follows";
/// How long it may be. It says up to where somebody was told, and not what.
pub const LONGEST: usize = 4 * 1024;

/// As that header has it. `at`: the key of the node that answers by itself; nothing at the origin.
pub fn told(at: &str, up_to: &str) -> String {
    format!("{at}:{}", encode(up_to))
}
/// And as the component said it, if it said so here.
pub fn here(at: &str, told: &str) -> Option<String> {
    part(told.strip_prefix(at)?.strip_prefix(':')?)
}

/// Who wants an answer that goes on, and for how many there is room.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Follower {
    /// The same for all that count as one, and it says nothing of who that is. None: nothing tells them from
    /// others, and they count among all.
    pub whose: Option<String>,
    pub room: Room,
}
/// `subject`: as whom they are signed in. `session`: the one they carry, where it is not known whose that is. `from`: the
/// addresses they were asked for from, one after another (`X-Forwarded-For`). The last was written by what stands
/// before this host, and the others by whoever liked.
pub fn follower(room: Room, subject: Option<&str>, session: &str, from: &str) -> Follower {
    let from = address(from.rsplit(',').next().unwrap_or(""));
    let whose = [("subject", subject.unwrap_or("")), ("session", session), ("address", &from)].into_iter().find(|(_, who)| !who.is_empty());
    Follower { whose: whose.map(|(what, who)| sha256hex(format!("{what}:{who}").as_bytes())), room }
}
/// Whom an address is of: of the long ones a household has 2^64, and the first half says which household.
fn address(said: &str) -> String {
    let said = said.trim();
    match said.parse::<IpAddr>().or_else(|_| said.parse::<SocketAddr>().map(|at| at.ip())).map(|ip| ip.to_canonical()) {
        Ok(IpAddr::V6(ip)) => format!("{:x?}", &ip.segments()[..4]),
        Ok(ip) => ip.to_string(),
        Err(_) => String::new(),
    }
}
/// In how many seconds there may be room again: somebody who has left is noticed so long after, when nothing happens.
const AGAIN: &str = "15";
/// What somebody is told who wants one more. None: it goes on. `mine`: how many they have open, `all`: how many there are.
pub fn one_more(room: Room, mine: u32, all: u32) -> Option<Answer> {
    let why = if mine >= room.each {
        format!("you have {mine} answers open that go on, and may have {}: ask again when one of them is over", room.each)
    } else if all >= room.all {
        format!("this application has {} answers open that go on, and there is no room for more: ask again in some seconds", room.all)
    } else {
        return None;
    };
    Some(Answer::error(429, "TOO_MANY", why).with("retry-after", AGAIN))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somebody_counts_as_one_wherever_they_ask_from_and_whoever_is_not_known_by_where_they_ask_from() {
        let whose = |subject: Option<&str>, session: &str, from: &str| follower(Room::default(), subject, session, from).whose;
        let ada = whose(Some("ada"), "", "203.0.113.7");
        assert!(ada.as_ref().is_some_and(|said| said.len() == 64 && !said.contains("ada")));
        assert_eq!(whose(Some("ada"), "another-session", "198.51.100.1"), ada);
        assert_ne!(whose(Some("maya"), "", "203.0.113.7"), ada);
        // Nobody is taken for somebody whose name is what they carry.
        assert!(whose(None, "ada", "").is_some_and(|said| Some(said) != ada));
        // What whoever asks wrote themselves comes first, and counts for nothing.
        let from = |said: &str| whose(None, "", said);
        assert_eq!(from("made-up, 10.0.0.1, 203.0.113.7"), from("203.0.113.7"));
        assert_eq!((from("203.0.113.7:51234"), from("::ffff:203.0.113.7")), (from("203.0.113.7"), from("203.0.113.7")));
        assert_ne!(from("203.0.113.8"), from("203.0.113.7"));
        // One household, and the one next door.
        assert_eq!(from("2001:db8:0:1::7"), from("2001:db8:0:1:ffff::9"));
        assert_ne!(from("2001:db8:0:2::7"), from("2001:db8:0:1::7"));
        assert_eq!([from(""), from("unknown"), from("203.0.113.7, ")], [None, None, None]);
    }

    #[test]
    fn there_is_room_for_so_many_of_each_and_in_all() {
        let room = Room { each: 2, all: 3 };
        let told = |mine, all| one_more(room, mine, all).map(|answer| (answer.status, answer.headers["retry-after"].clone(), answer.body.contains("you have 2")));
        assert_eq!([told(0, 0), told(1, 2)], [None, None]);
        assert_eq!([told(2, 2), told(3, 9)].map(|said| said.map(|(status, again, _)| (status, again))), [(); 2].map(|_| Some((429, "15".to_string()))));
        assert_eq!((told(2, 3).unwrap().2, told(0, 3).unwrap().2), (true, false));
    }

    #[test]
    fn up_to_where_somebody_was_told_counts_only_where_it_was_said() {
        let (node, other) = ("kQ3+/8=", "kQ3");
        for up_to in ["41", "", ":", r#"{"book":"emma","to":"Zoë 🙂\r\n"}"#] {
            for at in ["", node, other] {
                let said = told(at, up_to);
                assert!(said.bytes().all(|b| b.is_ascii_graphic()), "{said}");
                assert_eq!(["", node, other].map(|by| here(by, &said)), ["", node, other].map(|by| (by == at).then(|| up_to.to_string())), "{said}");
            }
        }
        // What somebody made up is nobody's.
        assert_eq!((here("", "41"), here("", ":%zz"), here(node, "")), (None, None, None));
    }
}
