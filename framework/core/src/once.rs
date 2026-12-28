//! A change that is to happen once however often it is asked for.
//!
//! A client that got no answer does not know whether what it asked for was done: the process
//! may have died before it, after it, or half way. So it names each change with a key of its
//! own (`Idempotency-Key`) and asks again with the same one. The key counts only for who sent
//! it and where: somebody else's key is another key. And a key is for one request: the same
//! key with other contents is a mistake, and is refused.
//!
//! What was decided the first time is kept by the hosts and handed out again: the answer, if
//! there was one; and if there was none, whatever the request had been given and had done by
//! then (framework/host/src/changes.ts, and the entities in framework/host/src/shim.js.txt).
//!
//! For a day. After it nobody waits for the answer any more, and what is left of a change is a few
//! bytes ([`Past`]): which one it was, what it asked for and how it ended. That is enough to do
//! nothing twice.
use crate::data::Answer;
use crate::sign;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Once {
    /// The request, as the ledger knows it.
    pub id: String,
    /// What it asks for: the same id with another of these is another request.
    pub print: String,
}

/// What the ledger has written down about a request.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Begun {
    pub print: String,
    /// When it was first begun, and when its newest run was (0: that run is known to be over).
    pub first: u64,
    pub began: u64,
    /// When that run last asked a system outside (0: it did not, as far as is known).
    pub asked: u64,
    pub ended: bool,
}

/// What to do about a request that has arrived.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Standing {
    /// Never heard of: run it.
    New,
    /// Begun, and whatever ran it is gone: run it again, as it ran.
    Again,
    /// Answered: that is the answer.
    Done,
    /// Another run began a moment ago and may be about to answer.
    Running,
    /// The same key, for something else.
    Other,
    /// Begun so long ago that what it had done by then is no longer remembered: whether to do
    /// it is a person's to say.
    Lost,
}

/// How long a run is left alone before another may begin. Two at once do no harm (they are
/// handed the same things, and each thing is done once); this only saves the work. And whoever asks again
/// may do so because what ran it died: they are waiting.
const RUNNING_MS: u64 = 1_000;
/// The same after it asked a system outside. That may take its time, and two that ask it the same at once may hear
/// different answers.
const ASKING_MS: u64 = 5_000;
/// How long after it was begun a request can be gone on with. The entities remember what was
/// done for longer than this.
pub const RESUMED_MS: u64 = 24 * 3_600_000;
/// How long whatever a change's runs asked something of keeps what it said to them: longer than there may be a run.
pub const SAID_KEPT_MS: u64 = RESUMED_MS + 2 * 3_600_000;

pub fn standing(known: Option<&Begun>, print: &str, now: u64) -> Standing {
    let lately = |at: u64, ms: u64| at > 0 && now.saturating_sub(at) < ms;
    match known {
        None => Standing::New,
        Some(k) if k.print != print => Standing::Other,
        Some(k) if k.ended => Standing::Done,
        Some(k) if lately(k.began, RUNNING_MS) || (k.began > 0 && lately(k.asked, ASKING_MS)) => Standing::Running,
        Some(k) if now.saturating_sub(k.first) > RESUMED_MS => Standing::Lost,
        Some(_) => Standing::Again,
    }
}

/// How a change ended, to be remembered after its day.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum End {
    /// What it was answered with.
    Answered(u16),
    /// It came to nothing, so many times, and all of it was undone.
    Nothing(u32),
    /// It was begun and never finished, and nobody knows how far it got.
    HalfDone,
    /// It was made at a node and kept for a person, who has dealt with it.
    Settled,
}

/// A change whose day is over, as a host has it written down.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Aged {
    pub id: String,
    pub print: String,
    pub end: End,
}

/// What is left of it, in as few bytes as will do: hosts keep one for each change of a month.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Past {
    /// Which it was. Of a billion, no two are the same in twelve bytes but once in a hundred billion times.
    pub id: Vec<u8>,
    /// What it asked for, in four.
    pub print: i32,
    /// How it ended, as one number. An answer is its status, counted from 200: the two that nearly all have come
    /// to 0 and 1, which take no room where hosts keep them (SQLite's record format has a type for each).
    pub how: i32,
}
const HALF_DONE: i32 = -1_000;
const SETTLED: i32 = -1_001;
const NOTHING: i32 = -2_000;

/// What names a change once its day is over.
pub fn short(id: &str) -> Vec<u8> {
    sign::sha256(id.as_bytes())[..12].to_vec()
}
fn short_print(print: &str) -> i32 {
    let [a, b, c, d, ..] = sign::sha256(print.as_bytes());
    i32::from_be_bytes([a, b, c, d])
}

pub fn past(aged: &Aged) -> Past {
    let how = match aged.end {
        End::Answered(status) => i32::from(status) - 200,
        End::Nothing(times) => NOTHING - i32::try_from(times).unwrap_or(i32::MAX / 2),
        End::HalfDone => HALF_DONE,
        End::Settled => SETTLED,
    };
    Past { id: short(&aged.id), print: short_print(&aged.print), how }
}

/// What a change is to whoever asks for it again, when only that is left of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Recalled {
    pub standing: Standing,
    /// What they are told, if it is not to be run.
    pub said: Option<Answer>,
    /// The same for a node that sends one it made: "applied", "refused" or "settled".
    pub state: String,
    /// How often it was tried before, where it may be tried again.
    pub attempt: u32,
}

/// `print`: what is asked for now. None: a node sends what it made, and that is known by its id.
pub fn recalled(past: &Past, print: Option<&str>) -> Recalled {
    let told = |standing, state: &str, said| Recalled { standing, said: Some(said), state: state.into(), attempt: 0 };
    if print.is_some_and(|print| short_print(print) != past.print) {
        return Recalled { standing: Standing::Other, said: None, state: "refused".into(), attempt: 0 };
    }
    match past.how {
        HALF_DONE => told(Standing::Lost, "refused", Answer::error(409, "HALF_DONE", "this was begun and never finished, and how far it got is no longer known: a person has to look")),
        SETTLED => told(Standing::Done, "settled", Answer::error(409, "SETTLED", "this was made on a device and kept for a person, who has dealt with it")),
        how if how <= NOTHING => Recalled { standing: Standing::New, said: None, state: String::new(), attempt: (NOTHING - how).unsigned_abs() },
        how => {
            let status = u16::try_from(how + 200).unwrap_or(500);
            match status {
                // (These come with no body, whatever is asked for.)
                204 | 205 => told(Standing::Done, "applied", Answer { body: String::new(), ..Answer::json(status, &json!(null)) }),
                ..400 => told(Standing::Done, "applied", Answer::json(status, &json!({ "done": true }))),
                _ => told(Standing::Done, "refused", Answer::error(status, "REFUSED", "this was refused when it was first asked for, over a day ago: why is no longer known")),
            }
        }
    }
}

/// What a change that an enrolled node passes on is to be given: the time, what its ids are made
/// of, and one number of each sequence the node has a block of.
///
/// The origin may carry the change out and the answer be lost on the way. The node cannot tell
/// that from a change that never arrived, and somebody is waiting: it carries the change out
/// itself. The two must not be two changes. So what a run is given is settled before either begins,
/// and both make the same one: the number somebody was told is the number that is written down,
/// whichever of them they heard.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Promised {
    pub at: u64,
    pub seed: String,
    pub numbers: BTreeMap<String, Vec<u64>>,
}

/// How far a node's clock may be from the origin's for its time to be taken.
const CLOCKS_MS: u64 = 60_000;

/// A promise as it arrived, if it is from a node the operator enrolled for this scope. Anyone
/// else's is ignored: the change is given what any other is.
pub fn promised(text: &str, node: &str, scope: &str, key: &str, signature: &str, enrolled: Option<&[String]>, now: u64) -> Option<Promised> {
    let text = String::from_utf8(sign::unb64(text)?).ok()?;
    if !enrolled?.iter().any(|s| s == scope) || !sign::verify(node, &sign::promise_message(scope, key, &text), signature) {
        return None;
    }
    let promise: Promised = serde_json::from_str(&text).ok()?;
    Some(Promised { at: if promise.at.abs_diff(now) > CLOCKS_MS { now } else { promise.at }, ..promise })
}

/// The nth id a component is given under a promise, in the shape of a UUID. Only who has the
/// seed can tell it beforehand: the node and the origin.
pub fn promised_id(seed: &str, at: u64, by: &str, n: usize) -> String {
    v7(at, &sign::sha256(format!("appd-id\n{seed}\n{by}\n{n}").as_bytes()))
}

/// A UUIDv7 (RFC 9562): the time it was made, in milliseconds, then `rest`. Ids made anywhere,
/// at the origin, on an enrolled node or on a phone with no connection, need no one to hand
/// them out, and sort in the order they were made.
pub fn v7(at: u64, rest: &[u8]) -> String {
    let mut b = [0u8; 16];
    b[..6].copy_from_slice(&at.to_be_bytes()[2..]);
    b[6..].copy_from_slice(&rest[..10]);
    b[6] = (b[6] & 0x0f) | 0x70;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

/// What a request asks for, bound to its id: a node that sends it later says the id, not the key.
pub fn print(id: &str, method: &str, path: &str, body: &str) -> String {
    sign::sha256hex(json!([id, method, path, body]).to_string().as_bytes())[..40].to_string()
}

/// `token`: the session the request carries, or "".
pub fn once(scope: &str, token: &str, key: &str, method: &str, path: &str, body: &str) -> Option<Once> {
    let key = key.trim();
    if key.is_empty() || key.len() > 200 {
        return None;
    }
    let id = format!("once:{}", &sign::sha256hex(json!([scope, token, key]).to_string().as_bytes())[..40]);
    Some(Once { print: print(&id, method, path, body), id })
}

/// Is this how nodes name what is made at them: by its sender's key, as `once` does, or with an id of their own (`v7`)? A run of a change,
/// what is undone of it and each time of what is run every so often have names of the host's, which begin with the change's or say
/// when it is due: a node could otherwise give what it sends one of those.
pub fn made_at_a_node(id: &str) -> bool {
    let hex = |part: &str, n: usize| part.len() == n && part.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let parts: Vec<&str> = id.split('-').collect();
    id.strip_prefix("once:").is_some_and(|key| hex(key, 40)) || (parts.len() == 5 && parts.iter().zip([8, 4, 4, 4, 12]).all(|(part, n)| hex(part, n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_names_what_is_made_at_it_and_nothing_else() {
        let (keyed, own) = (once("shop", "ada", "k1", "POST", "/orders", "{}").unwrap().id, v7(1_700_000_000_000, &[0xab; 10]));
        assert!(made_at_a_node(&keyed) && made_at_a_node(&own));
        let theirs = |id: &str| [format!("{id}#0.1a2b3c4d"), format!("{id}#"), format!("{id}~0~9bc4c0829d0817f8.0"), format!("{id}~"), format!("{id} "), format!("{id}0"), id.to_uppercase()];
        for id in theirs(&keyed).into_iter().chain(theirs(&own)).chain(["", "once:", "every:main/_every/Audit:29000000", "unnamed:0d6b1f1e-5a55-4c1b-9a53-3f5f7f2f9b11"].map(String::from)) {
            assert!(!made_at_a_node(&id), "{id}");
        }
    }

    #[test]
    fn a_key_is_its_senders_own_and_for_one_request() {
        let ask = |token: &str, key: &str, body: &str| once("shop", token, key, "POST", "/orders", body).unwrap();
        let first = ask("ada", "k1", "{}");
        assert_eq!(first.id, ask("ada", " k1 ", "{}").id);
        assert_ne!(first.id, ask("maya", "k1", "{}").id);
        assert_ne!(first.id, ask("ada", "k2", "{}").id);
        // The same key for something else is known as the same request, asking for something else.
        let other = ask("ada", "k1", "{\"quantity\":2}");
        assert_eq!(first.id, other.id);
        assert_ne!(first.print, other.print);
        // A node that sends it later knows the id, and comes to the same.
        assert_eq!(first.print, print(&first.id, "POST", "/orders", "{}"));
        assert!(once("shop", "ada", "  ", "POST", "/orders", "{}").is_none());
        assert!(once("shop", "ada", &"k".repeat(201), "POST", "/orders", "{}").is_none());
    }

    #[test]
    fn a_request_is_run_until_it_is_answered() {
        let begun = |first, began, ended| Begun { print: "p".into(), first, began, asked: 0, ended };
        let day = RESUMED_MS;
        assert_eq!(standing(None, "p", 10), Standing::New);
        assert_eq!(standing(Some(&begun(1, 1, true)), "q", 10), Standing::Other);
        assert_eq!(standing(Some(&begun(1, 1, true)), "p", 10 * day), Standing::Done);
        assert_eq!(standing(Some(&begun(9_100, 9_100, false)), "p", 10_000), Standing::Running);
        assert_eq!(standing(Some(&begun(9_000, 0, false)), "p", 10_000), Standing::Again);
        assert_eq!(standing(Some(&begun(1, 1, false)), "p", 1_001), Standing::Again);
        // One that asked a system outside is left alone for longer: but not where it is known to be over.
        let asked = |began| Begun { asked: 3_000, ..begun(1, began, false) };
        assert_eq!((standing(Some(&asked(1)), "p", 7_900), standing(Some(&asked(1)), "p", 8_000)), (Standing::Running, Standing::Again));
        assert_eq!(standing(Some(&asked(0)), "p", 3_100), Standing::Again);
        assert_eq!(standing(Some(&begun(1, 0, false)), "p", day + 2), Standing::Lost);
    }

    #[test]
    fn after_a_day_it_is_known_that_there_was_one_and_how_it_ended() {
        let left = |end| past(&Aged { id: "once:1".into(), print: "p".into(), end });
        let again = |end, print: &str| recalled(&left(end), Some(print));
        // The two answers that nearly all have take no room.
        assert_eq!([200, 201, 409].map(|status| left(End::Answered(status)).how), [0, 1, 209]);
        assert_eq!((left(End::HalfDone).id, left(End::HalfDone).id.len()), (short("once:1"), 12));
        assert_ne!(short("once:1"), short("once:2"));
        for end in [End::Answered(201), End::Nothing(3), End::HalfDone, End::Settled] {
            // The same key for something else is refused as before.
            assert_eq!((again(end, "q").standing, again(end, "q").said), (Standing::Other, None));
        }
        let said = |end| { let r = again(end, "p"); (r.standing, r.said.map(|s| (s.status, serde_json::from_str(&s.body).unwrap_or(json!(null)))), r.state) };
        assert_eq!(said(End::Answered(201)), (Standing::Done, Some((201, json!({ "done": true }))), "applied".into()));
        assert_eq!(said(End::Answered(204)), (Standing::Done, Some((204, json!(null))), "applied".into()));
        let (standing, refused, state) = said(End::Answered(409));
        assert_eq!((standing, refused.as_ref().map(|(status, body)| (*status, body["error"]["code"].clone())), state.as_str()), (Standing::Done, Some((409, json!("REFUSED"))), "refused"));
        assert_eq!((said(End::HalfDone).0, said(End::HalfDone).2.as_str()), (Standing::Lost, "refused"));
        assert_eq!((said(End::Settled).0, said(End::Settled).2.as_str()), (Standing::Done, "settled"));
        // What came to nothing may be tried again, and is another attempt: never one that has been.
        let nothing = again(End::Nothing(3), "p");
        assert_eq!((nothing.standing, nothing.said, nothing.attempt), (Standing::New, None, 3));
        // A node that sends what it made says its id, and that is all that is compared.
        assert_eq!(recalled(&left(End::Answered(200)), None).state, "applied");
    }

    #[test]
    fn a_promise_counts_only_from_a_node_enrolled_for_the_scope() {
        let (node, other) = (sign::Key::from_seed([7; 32]), sign::Key::from_seed([8; 32]));
        let promise = Promised { at: 1_000_000, seed: "s".into(), numbers: BTreeMap::from([("shop/sequence:orders".to_string(), vec![41])]) };
        let text = serde_json::to_string(&promise).unwrap();
        let (sent, signature) = (sign::b64(text.as_bytes()), node.sign(&sign::promise_message("shop", "k", &text)));
        let scopes = ["shop".to_string()];
        let read = |by: &str, scope: &str, key: &str, enrolled: Option<&[String]>, now| promised(&sent, by, scope, key, &signature, enrolled, now);
        assert_eq!(read(&node.public(), "shop", "k", Some(&scopes), 1_000_500), Some(promise));
        assert_eq!(read(&node.public(), "shop", "k", None, 1_000_500), None);
        assert_eq!(read(&other.public(), "shop", "k", Some(&scopes), 1_000_500), None);
        assert_eq!(read(&node.public(), "shop", "another", Some(&scopes), 1_000_500), None);
        // Its clock is an hour off: the rest of it stands.
        assert_eq!(read(&node.public(), "shop", "k", Some(&scopes), 4_600_000).unwrap().at, 4_600_000);
    }

    #[test]
    fn both_runs_make_the_same_ids_and_no_two_are_alike() {
        let id = promised_id("seed", 1, "shop/orders", 0);
        assert_eq!(id, promised_id("seed", 1, "shop/orders", 0));
        assert_eq!((id.len(), &id[14..15]), (36, "7"));
        // The time comes first: ids made later sort after.
        assert!(promised_id("seed", 1_765_000_000_000, "shop/orders", 0) < promised_id("seed", 1_765_000_000_001, "shop/orders", 0));
        assert!(promised_id("seed", 1_765_000_000_000, "shop/orders", 0).starts_with("019af232-b200-7"));
        assert!(id != promised_id("seed", 1, "shop/orders", 1) && id != promised_id("seed", 1, "shop/cart", 0) && id != promised_id("dees", 1, "shop/orders", 0));
    }
}
