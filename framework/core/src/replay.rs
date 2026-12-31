//! A request someone made at a node while it was cut off, arriving at the origin.
//!
//! It goes through the same route, as the same person, and is checked exactly as if it had been
//! made at the origin: what the node computed in the meantime is not looked at. If it cannot be
//! applied it is kept as a claim, never dropped: a component refused it, or broke down over it each
//! time, or the person who made it is no longer who the session says.
use crate::after;
use crate::counts::{self, Arms};
use crate::data::{ask_again, identity, line, params, parts, Answer, Asking, Published, EVERY};
use crate::nodes::{self, Enrolled, NodeAsked};
use crate::once;
use crate::outside::AskedOutside;
use crate::sign;
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// The stored records a request touched at the node that ran it, and whether it wrote each.
/// Not those that are settled by merge: they come out the same in any order.
pub type Touched = BTreeMap<String, bool>;

/// Which of the requests that wait have to be over before each of them is sent, by their places
/// in the order they were made. One that touched what another had written saw what that one did,
/// and one that wrote what another had looked at came after it looked: at the origin it is the
/// same. The others have nothing to do with each other, and need not wait for each other: what
/// two people did, each with things of their own. Where it is not known what a request touched, it keeps its place among
/// all of them.
pub fn behind(requests: &[Option<Touched>]) -> Vec<Vec<usize>> {
    #[derive(Default)]
    struct Last<'a> { wrote: BTreeMap<&'a str, usize>, looked: BTreeMap<&'a str, Vec<usize>>, all: Option<usize> }
    let mut last = Last::default();
    requests.iter().enumerate().map(|(i, touched)| {
        let Some(touched) = touched else {
            let after = last.all.unwrap_or(0)..i;
            last = Last { all: Some(i), ..Last::default() };
            return after.collect();
        };
        let mut after: BTreeSet<usize> = last.all.into_iter().collect();
        for (name, wrote) in touched {
            after.extend(last.wrote.get(name.as_str()));
            if *wrote {
                after.extend(last.looked.remove(name.as_str()).unwrap_or_default());
                last.wrote.insert(name, i);
            } else {
                last.looked.entry(name).or_default().push(i);
            }
        }
        after.into_iter().collect()
    }).collect()
}

/// What arrived, beside the request itself.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Replayed {
    pub id: String,
    /// The node's public key.
    pub node: Option<String>,
    /// When the node says the request was made.
    pub made_at: u64,
    pub method: String,
    /// The path as it was signed: "/{app}/{scope}/..." with its query.
    pub path: String,
    pub body: String,
    pub signature: String,
    /// The clock readings and ids the request was given where it first ran, in base64.
    pub inputs: String,
    /// What somebody's own node showed for it, as the node sent it (framework/core/src/present.rs).
    pub presented: String,
    /// The origin's own word on who made it, for that node: an envelope, in base64.
    pub grant: String,
    /// Who the node says made it, where there is no grant.
    pub claimed: Option<String>,
    /// The records after whose change the node that sends it has made a run already, as a list in base64. Nobody signed
    /// that: it only says what comes next, and whoever sends it may be another than the one that made the request.
    pub followed: String,
}

/// What was established before the request is run.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    /// The clock readings and ids to hand out again. Taken only from a node the operator
    /// enrolled for this scope: then what was made there, a session or a record, is made at the
    /// origin the same. A device's are ignored.
    pub inputs: Option<Json>,
    /// Someone is named as having made it, by a grant or by the node's word.
    pub vouched: bool,
    /// By a grant: the origin's own word.
    pub granted: bool,
    pub made_as: Option<String>,
    /// The scopes the node that ran it was enrolled for: see [`crate::data::Who::carried`].
    pub carried: Vec<String>,
    /// Which versions it was given where it ran (framework/core/src/counts.rs).
    #[serde(default)]
    #[ts(optional)]
    pub arms: Option<Arms>,
    /// The node whose copies of the records settled by merge carry what it did. Several may have done
    /// it, none of them knowing of the others: the first that says so here is the one whose count
    /// stands, and whoever sends it after that hears which one that is, and takes its own back.
    pub counted: Option<String>,
    /// See [`crate::data::Who::followed`].
    pub followed: Vec<String>,
    /// It is what is run after a record was changed: its kind and its id (after.rs).
    #[serde(default)]
    #[ts(optional)]
    pub after: Option<(String, String)>,
    /// It says that somebody showed who they are to a node the operator did not enrol for this scope, or no longer does.
    pub disbelieved: bool,
    /// It asked a system outside to change something that the node was not enrolled to ask, or no longer is: which one.
    #[serde(default)]
    #[ts(optional)]
    pub strayed: Option<String>,
    /// It came to nothing there, after it had asked a system outside to change something: why a person has to look (`outside::unsettled`).
    #[serde(default)]
    #[ts(optional)]
    pub unsettled: Option<String>,
}

pub fn open(r: &Replayed, app: &str, scope: &str, origin: &str, enrolled: Option<&Enrolled>) -> Result<Opened, Answer> {
    if !once::made_at_a_node(&r.id) {
        return Err(Answer::error(400, "BAD_REPLAY", "a request made at a node has an id as nodes make them"));
    }
    let given = sign::unb64(&r.inputs).and_then(|bytes| String::from_utf8(bytes).ok()).unwrap_or_default();
    let signed = r.node.as_deref().is_some_and(|node| !node.is_empty() && sign::verify(node, &sign::replay_message(&r.id, r.made_at, &r.method, &r.path, &r.body, &given, &r.presented), &r.signature));
    if !signed {
        return Err(Answer::error(400, "BAD_REPLAY", "a request made at a node is signed by that node"));
    }
    // (Of a scope that was taken from it, what it did before it heard of that.)
    let worked_in = enrolled.map(|node| node.worked_in(r.made_at)).unwrap_or_default();
    let here = worked_in.iter().any(|s| s == scope);
    // An enrolled node wakes its components itself while it is cut off, and runs what follows a change. Nobody's own device does.
    let within = r.path.splitn(4, '/').nth(3).map(|path| format!("/{path}")).unwrap_or_default();
    let after = after::asked(&within);
    if !here && (after.is_some() || within.starts_with(EVERY)) {
        return Err(Answer::error(403, "NOT_ENROLLED", "only a machine the operator enrolled for this scope runs this"));
    }
    let followed = sign::unb64(&r.followed).filter(|_| here).and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    let disbelieved = !r.presented.is_empty() && !here;
    let mut inputs = (!given.is_empty() && here).then(|| serde_json::from_str::<Value>(&given).ok()).flatten();
    // What it says a system outside told it is believed of those that it was enrolled to ask. What only looked is asked again here;
    // what may have changed something there is for a person to look at.
    let said = serde_json::from_str::<Value>(&given).ok().and_then(|given| given.get("outside").cloned()).unwrap_or_else(|| json!([]));
    let read = serde_json::from_value::<Vec<AskedOutside>>(said).map_err(|_| "a system outside".to_string());
    let (known, others): (Vec<AskedOutside>, Vec<AskedOutside>) = read.clone().unwrap_or_default().into_iter().partition(|asked| here && enrolled.is_some_and(|node| node.asks.contains(&asked.system)));
    let strayed = read.err().or(others.into_iter().find(|asked| asked.changes).map(|asked| asked.system));
    let mut unsettled = None;
    if let Some(inputs) = inputs.as_mut().and_then(Value::as_object_mut) {
        unsettled = inputs.remove("unsettled").and_then(|why| why.as_str().map(str::to_string));
        inputs.remove("outside");
        if !known.is_empty() {
            inputs.insert("outside".into(), json!(known));
        }
    }
    let arms = serde_json::from_str::<Value>(&given).ok().and_then(|given| counts::said(&given));
    // Who the node says made it: the origin's own grant, for that node.
    let grant = sign::unb64(&r.grant).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|envelope| {
        let (by, grant) = nodes::granted(&envelope, app, scope, r.node.as_deref()?)?;
        (by == origin).then_some(grant)
    });
    let claimed = r.claimed.clone().filter(|c| !c.is_empty());
    let counted = inputs.as_ref().and_then(|given| given["counted"].as_str().map(str::to_string).or(r.node.clone()));
    let carried = if inputs.is_some() { worked_in } else { Vec::new() };
    Ok(match grant {
        Some(grant) => Opened { inputs, vouched: true, granted: true, made_as: grant["subject"].as_str().map(str::to_string), carried, arms, counted, followed, after, disbelieved, strayed, unsettled },
        None => Opened { inputs, vouched: claimed.is_some(), granted: false, made_as: claimed, carried, arms, counted, followed, after, disbelieved, strayed, unsettled },
    })
}

/// The node that asked another for this request, where that other one had to decide it by itself:
/// its key, if it signed the request about when it was made. `text`: what it signed it with, as the
/// node that ran it sends it on, `{ key, time, signature }` in base64. What depends on a device
/// depends on that one, and the numbers it had been given are its own.
pub fn asked_by(text: &str, r: &Replayed) -> Option<String> {
    let said: Value = serde_json::from_slice(&sign::unb64(text)?).ok()?;
    let asked = NodeAsked { key: said["key"].as_str()?.into(), time: said["time"].as_u64()?, method: r.method.clone(), path: r.path.clone(), body: r.body.clone(), signature: said["signature"].as_str()?.into() };
    nodes::signed(&asked, r.made_at).then_some(asked.key)
}

/// A request that is not run, and kept as a claim. "held": whoever made it is not who is asking now; it is looked at again
/// when it is sent again. "refused": nobody will be.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Held {
    pub state: String,
    pub status: u16,
    pub answer: String,
    pub reason: String,
}

/// Whether who is asking now is who made it. What was made with nobody signed in is so for whoever is not signed in now
/// either. While it cannot be told who is asking, it is nobody's.
pub fn theirs(made_as: Option<&str>, asking: &Asking) -> bool {
    !asking.untold && asking.subject.as_deref() == made_as
}

/// Who the node says made it counts for nothing unless whoever is asking now is that person. While that cannot be
/// told it is kept as well: the node sends it again.
pub fn held(opened: &Opened, asking: &Asking) -> Option<Held> {
    // A person shows who they are to a node that the operator enrolled for the scope. Anyone else who says they were
    // shown something is not believed.
    if opened.disbelieved {
        let reason = "only a machine the operator enrolled for this scope can be shown who someone is";
        return Some(Held { state: "refused".into(), status: 403, answer: Answer::error(403, "NOT_ENROLLED", reason).body, reason: reason.into() });
    }
    if let Some(system) = &opened.strayed {
        let reason = format!("\"{system}\" was asked to change something there, by a machine that the operator did not enroll to ask it: look what was done");
        return Some(Held { state: "refused".into(), status: 403, answer: Answer::error(403, "NOT_ENROLLED", &reason).body, reason });
    }
    if let Some(why) = &opened.unsettled {
        return Some(Held { state: "refused".into(), status: 409, answer: Answer::error(409, "UNSETTLED", why).body, reason: why.clone() });
    }
    if asking.untold {
        let answer = ask_again();
        return Some(Held { state: "held".into(), status: answer.status, answer: answer.body, reason: "who made it could not be told when it arrived".into() });
    }
    if !opened.vouched || theirs(opened.made_as.as_deref(), asking) {
        return None;
    }
    Some(Held {
        state: "held".into(),
        status: 401,
        answer: line(&json!({ "error": { "code": "SIGN_IN", "message": "this was done by someone who is not signed in now; it is kept until they sign in again or someone settles it" } })),
        reason: format!("made as {}{}, who is not signed in now", opened.made_as.as_deref().unwrap_or("nobody"), if opened.granted { "" } else { " (the node's word)" }),
    })
}

/// As whom a claim is carried out again, for somebody who looks after the application: as whoever made it. That is who
/// the origin vouched for on that node, or else who it was told was asking when the request arrived (`told`). What only the
/// node says of it counts for no more now than it did then: [`held`] says so again.
pub fn again_as(opened: &Opened, told: Option<&str>) -> Option<String> {
    if opened.granted { opened.made_as.clone() } else { told.map(str::to_string) }
}

/// How often what serves a request may break down over it. Nobody sends it again after that: it is a claim. (A node
/// waits a little longer each time, a second at first and a minute in the end: this is over in two minutes.)
const TIMES: u32 = 8;
/// Is it run again after it broke down, as it did `before` that?
pub fn once_more(before: u32) -> bool {
    before + 1 < TIMES
}

/// What became of a request that was run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Closed {
    /// "applied"; one of the three that make a claim of it, "refused", "held" and "failed"; or "again": what serves
    /// it broke down, which is no answer. The node is not told that anything became of it, and sends it again.
    pub state: String,
    /// Why it is a claim, for whoever settles it.
    pub reason: Option<String>,
    /// What whoever made it is told, where that is not what the component said.
    pub answer: Option<String>,
}

/// `by`: which component answered. `failed`: how often it broke down over this before; none: it was answered for good
/// when it was first sent, and is not run again.
pub fn close(status: u16, answer: &str, by: Option<&str>, failed: Option<u32>) -> Closed {
    let said = serde_json::from_str::<Value>(answer).ok().and_then(|a| a["error"]["message"].as_str().map(str::to_string));
    let (state, reason, answer) = match status {
        ..400 => ("applied", None, None),
        401 => ("held", said, None),
        ..500 => ("refused", said, None),
        _ if failed.is_some_and(once_more) => ("again", None, None),
        _ => {
            let (by, times) = (by.unwrap_or("what serves it"), failed.map(|before| format!(" {} times", before + 1)).unwrap_or_default());
            let told = json!({ "error": { "code": "COMPONENT_ERROR", "message": "this could not be done, as what does it broke down; it is kept until someone settles it" } });
            ("failed", Some(format!("{by} failed{times}: {}", said.unwrap_or_else(|| format!("HTTP {status}")))), Some(line(&told)))
        }
    };
    Closed { state: state.into(), reason, answer }
}

/// Is this a request to the scope's identity component (a badge and a PIN)? What was said to
/// it is not kept. Another version of it that is tried beside it is that component too.
pub fn secret(p: &Published, scope: &str, method: &str, path: &str, now: u64) -> bool {
    let (Some(identity), Some(said)) = (identity(p, scope, now), parts(path.split('?').next().unwrap_or(""))) else { return false };
    let family = |episode: &str| p.snapshot.episodes.get(episode).map(|ep| ep.family.as_str());
    p.snapshot.routes.get(scope).map(Vec::as_slice).unwrap_or_default().iter().any(|route| family(&route.episode) == family(&identity.episode) && params(route, method, &said).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Key;

    const ID: &str = "0d6b1f1e-5a55-4c1b-9a53-3f5f7f2f9b11";
    fn enrolled(scope: &str, asks: &[&str]) -> Enrolled {
        Enrolled { name: "box".into(), key: "k".into(), scopes: vec![scope.into()], alone: None, asks: asks.iter().map(|one| one.to_string()).collect(), left: Default::default() }
    }
    fn replayed(node: &Key, body: &str, inputs: &str) -> Replayed {
        let signature = node.sign(&sign::replay_message(ID, 5, "POST", "/app/shop/x", body, inputs, ""));
        Replayed { id: ID.into(), node: Some(node.public()), made_at: 5, method: "POST".into(), path: "/app/shop/x".into(), body: body.into(), signature, inputs: sign::b64(inputs.as_bytes()), presented: String::new(), grant: String::new(), claimed: Some("ada".into()), followed: String::new() }
    }

    #[test]
    fn requests_wait_only_for_those_they_have_to_do_with() {
        let on = |some: &[(&str, bool)]| Some(some.iter().map(|(name, wrote)| (name.to_string(), *wrote)).collect::<Touched>());
        // Two POS terminals, each opened and then selling; then the second is closed.
        assert_eq!(behind(&[on(&[("pos-1", true)]), on(&[("pos-2", true)]), on(&[("pos-1", true), ("order-a", true)]), on(&[("pos-2", true), ("order-b", true)]), on(&[("pos-2", true)])]), [vec![], vec![], vec![0], vec![1], vec![3]]);
        // Many may look at what one wrote, and whoever writes it next waits for them all.
        assert_eq!(behind(&[on(&[("price", true)]), on(&[("price", false)]), on(&[("price", false)]), on(&[("price", true)]), on(&[("price", false)])]), [vec![], vec![0], vec![0], vec![0, 1, 2], vec![3]]);
        // Nobody knows what the third touched.
        assert_eq!(behind(&[on(&[("a", true)]), on(&[("b", true)]), None, on(&[("c", true)]), None]), [vec![], vec![], vec![0, 1], vec![2], vec![2, 3]]);
    }

    #[test]
    fn a_request_is_signed_by_its_node_and_inputs_count_only_from_an_enrolled_one() {
        let node = Key::from_seed([1; 32]);
        let r = replayed(&node, "{}", r#"{"now":[1]}"#);
        let scopes = enrolled("shop", &[]);
        assert_eq!(open(&r, "app", "shop", "origin", Some(&scopes)).unwrap().inputs, Some(json!({ "now": [1] })));
        assert_eq!(open(&r, "app", "shop", "origin", None).unwrap().inputs, None);
        // It holds the scope no longer. What it did before it can have heard of that is as it was: this was made at 5.
        let left = |until: u64| Enrolled { left: BTreeMap::from([("shop".to_string(), until)]), ..enrolled("other", &[]) };
        let there = open(&r, "app", "shop", "origin", Some(&left(6))).unwrap();
        assert_eq!((there.inputs, there.counted, there.carried), (Some(json!({ "now": [1] })), Some(node.public()), vec!["other".to_string(), "shop".into()]));
        assert_eq!(open(&r, "app", "shop", "origin", Some(&left(5))).unwrap().inputs, None);
        // Whose count stands: the one it names, or its own. Nobody else's device is asked.
        assert_eq!(open(&r, "app", "shop", "origin", Some(&scopes)).unwrap().counted, Some(node.public()));
        assert_eq!(open(&replayed(&node, "{}", r#"{"counted":"another"}"#), "app", "shop", "origin", Some(&scopes)).unwrap().counted.as_deref(), Some("another"));
        assert_eq!(open(&r, "app", "shop", "origin", None).unwrap().counted, None);
        // What it says it ran is taken from any node: it is only about itself.
        let ran = replayed(&node, "{}", r#"{"now":[1],"arms":{"shop/cart":"shop/cart~next@2.0.0"}}"#);
        assert_eq!(open(&ran, "app", "shop", "origin", None).unwrap().arms.unwrap()["shop/cart"], "shop/cart~next@2.0.0");
        let mut changed = r.clone();
        changed.body = "{\"x\":1}".into();
        assert_eq!(open(&changed, "app", "shop", "origin", None).unwrap_err().status, 400);
        // Signed as it should be, but named as the host names what it undoes of another.
        let mut named = r.clone();
        named.id = format!("{ID}~0~9bc4c0829d0817f8.0");
        named.signature = node.sign(&sign::replay_message(&named.id, 5, "POST", "/app/shop/x", "{}", r#"{"now":[1]}"#, ""));
        assert!(open(&named, "app", "shop", "origin", Some(&scopes)).unwrap_err().body.contains("an id as nodes make them"));
    }

    #[test]
    fn what_a_system_outside_said_is_believed_of_whoever_was_enrolled_to_ask_it() {
        let asked = |system: &str, changes: bool| json!({ "by": "shop/slips", "system": system, "print": "p", "changes": changes, "name": "n", "heard": { "is": "answer", "value": { "status": 200, "body": null } } });
        let of = |outside: Value, node: Option<&Enrolled>| open(&replayed(&Key::from_seed([1; 32]), "{}", &json!({ "now": [1], "outside": outside }).to_string()), "app", "shop", "origin", node).unwrap();
        let ada = Asking { subject: Some("ada".into()), closed: true, ..Asking::default() };
        let printer = enrolled("shop", &["printer"]);
        // Another system's answer is not believed. One that only looked is asked again at the origin.
        let opened = of(json!([asked("printer", true), asked("weather", false)]), Some(&printer));
        assert_eq!((&opened.inputs, held(&opened, &ada).is_none()), (&Some(json!({ "now": [1], "outside": [asked("printer", true)] })), true));
        assert_eq!(of(json!([asked("weather", false)]), Some(&printer)).inputs, Some(json!({ "now": [1] })));
        // What may have been done there is not done again, and a person hears of it: also where the machine was enrolled for something else since, or was
        // nobody's, and where it says so in words that are not known here.
        for (outside, node) in [(json!([asked("pay", true)]), Some(&printer)), (json!([asked("printer", true)]), Some(&enrolled("other", &["printer"]))), (json!([asked("printer", true)]), None), (json!([{ "of": "printer" }]), Some(&printer))] {
            let became = held(&of(outside, node), &ada).unwrap();
            assert_eq!((became.state.as_str(), became.status), ("refused", 403), "{became:?}");
        }
    }

    /// The line to the printer broke, say. The node answered no, and has nothing to be done here: somebody looks what the printer did.
    #[test]
    fn what_came_to_nothing_at_a_node_though_something_may_have_been_done_outside_is_a_claim() {
        let brings = |node: Option<&Enrolled>| open(&replayed(&Key::from_seed([1; 32]), "{}", &json!({ "outside": [], "unsettled": "\"printer\" was asked, and nobody knows whether it did it" }).to_string()), "app", "shop", "origin", node).unwrap();
        let became = held(&brings(Some(&enrolled("shop", &["printer"]))), &Asking { subject: Some("ada".into()), closed: true, ..Asking::default() }).unwrap();
        assert_eq!((became.state.as_str(), became.status, became.reason.as_str()), ("refused", 409, "\"printer\" was asked, and nobody knows whether it did it"));
        // Whose word counts for nothing here says nothing with it either.
        assert_eq!(brings(None).unsettled, None);
    }

    #[test]
    fn what_a_node_ran_by_itself_is_taken_from_an_enrolled_one_only() {
        let (node, scopes) = (Key::from_seed([1; 32]), enrolled("shop", &[]));
        let at = |path: &str| {
            let signature = node.sign(&sign::replay_message(ID, 5, "POST", path, "", "", ""));
            Replayed { path: path.into(), signature, body: String::new(), followed: sign::b64(br#"["app/shop/cart/ada"]"#), ..replayed(&node, "", "") }
        };
        let (after, every, cart) = (at("/app/shop/_after/cart/a%2Fb"), at("/app/shop/_every/audit/Audit"), at("/app/shop/x"));
        let opened = open(&after, "app", "shop", "origin", Some(&scopes)).unwrap();
        assert_eq!((opened.after, opened.followed), (Some(("cart".into(), "a/b".into())), vec!["app/shop/cart/ada".to_string()]));
        assert_eq!(open(&every, "app", "shop", "origin", Some(&scopes)).unwrap().after, None);
        for own in [&after, &every] {
            assert_eq!(open(own, "app", "shop", "origin", None).unwrap_err().status, 403);
            assert_eq!(open(own, "app", "shop", "origin", Some(&enrolled("other", &[]))).unwrap_err().status, 403);
        }
        // What comes next is heard from an enrolled one only, too.
        assert!(open(&cart, "app", "shop", "origin", None).unwrap().followed.is_empty());
    }

    #[test]
    fn what_someone_showed_counts_only_at_an_enrolled_node_and_is_covered_by_its_signature() {
        let node = Key::from_seed([1; 32]);
        let mut r = replayed(&node, "{}", "");
        r.presented = "shown".into();
        // Added on the way: the node did not sign it.
        let scopes = enrolled("shop", &[]);
        assert_eq!(open(&r, "app", "shop", "origin", Some(&scopes)).unwrap_err().status, 400);
        r.signature = node.sign(&sign::replay_message(ID, 5, "POST", "/app/shop/x", "{}", "", "shown"));
        let ada = Asking { subject: Some("ada".into()), closed: true, ..Asking::default() };
        let became = |enrolled: Option<&Enrolled>| held(&open(&r, "app", "shop", "origin", enrolled).unwrap(), &ada).map(|held| (held.state, held.status));
        assert_eq!(became(Some(&scopes)), None);
        // Also from a machine that was enrolled for it when it was shown that: what was done there is kept for a person.
        assert_eq!([became(None), became(Some(&enrolled("other", &[])))], [Some(("refused".into(), 403)), Some(("refused".into(), 403))]);
    }

    #[test]
    fn what_somebody_did_is_theirs_and_what_was_done_with_nobody_signed_in_is_theirs_who_are_not_either() {
        let asking = |subject: Option<&str>| Asking { subject: subject.map(str::to_string), closed: true, ..Asking::default() };
        let who = [Some("ada"), Some("emma"), None];
        for made_as in who {
            assert_eq!(who.map(|now| theirs(made_as, &asking(now))), who.map(|now| now == made_as), "{made_as:?}");
            // Whoever cannot be told right now is not nobody.
            assert!(!theirs(made_as, &Asking { untold: true, ..asking(None) }));
        }
    }

    #[test]
    fn who_asked_through_another_is_who_signed_the_request() {
        let (asker, other) = (Key::from_seed([4; 32]), Key::from_seed([1; 32]));
        let r = replayed(&other, "{}", "");
        let proof = |time: u64, body: &str| sign::b64(json!({ "key": asker.public(), "time": time, "signature": asker.sign(&sign::node_message(time, "POST", "/app/shop/x", body.as_bytes())) }).to_string().as_bytes());
        assert_eq!(asked_by(&proof(7, "{}"), &r), Some(asker.public()));
        // Of another request, or of long before: it did not ask for this.
        assert_eq!(asked_by(&proof(7, "{\"x\":1}"), &r), None);
        assert_eq!(asked_by(&proof(5 + 3_600_000, "{}"), &r), None);
        assert_eq!(asked_by("nothing", &r), None);
    }

    #[test]
    fn the_nodes_word_counts_only_if_that_person_is_asking_now() {
        let node = Key::from_seed([1; 32]);
        let opened = open(&replayed(&node, "{}", ""), "app", "shop", "origin", None).unwrap();
        assert!(held(&opened, &Asking { subject: Some("ada".into()), closed: true, ..Asking::default() }).is_none());
        assert!(held(&opened, &Asking { closed: true, ..Asking::default() }).unwrap().reason.contains("the node's word"));
        // Nobody could say who is asking: it is not run, and not put down to somebody who is gone.
        let kept = held(&opened, &Asking { closed: true, untold: true, ..Asking::default() }).unwrap();
        assert!(kept.status == 503 && !kept.reason.contains("signed in"), "{}", kept.reason);
    }

    #[test]
    fn a_grant_is_the_origins_word_for_one_node() {
        let (origin, node) = (Key::from_seed([2; 32]), Key::from_seed([1; 32]));
        let sent = |said: Value, by: &Key| {
            let payload = said.to_string();
            let envelope = json!({ "payload": payload, "key": origin.public(), "signature": by.sign(&sign::grant_message(&payload)) }).to_string();
            Replayed { claimed: Some("mallory".into()), grant: sign::b64(envelope.as_bytes()), ..replayed(&node, "{}", "") }
        };
        let said = json!({ "app": "app", "scope": "shop", "subject": "ada", "node": node.public() });
        let opened = open(&sent(said.clone(), &origin), "app", "shop", &origin.public(), None).unwrap();
        assert!(opened.granted);
        assert_eq!(opened.made_as.as_deref(), Some("ada"));
        assert!(!open(&sent(said.clone(), &origin), "app", "shop", &node.public(), None).unwrap().granted);
        // For another application, scope or node it is no word at all, and neither is what the origin did not sign.
        let other = |part: &str| { let mut said = said.clone(); said[part] = json!("other"); sent(said, &origin) };
        for r in [other("app"), other("scope"), other("node"), sent(said.clone(), &node)] {
            let opened = open(&r, "app", "shop", &origin.public(), None).unwrap();
            assert_eq!((opened.granted, opened.made_as.as_deref()), (false, Some("mallory")));
        }
    }

    #[test]
    fn a_claim_is_carried_out_again_as_who_the_origin_knows_made_it() {
        let opened = |granted, made_as: Option<&str>| Opened { vouched: made_as.is_some(), granted, made_as: made_as.map(str::to_string), ..Opened::default() };
        let again = |opened: &Opened, told: Option<&str>| {
            let asking = Asking { subject: again_as(opened, told), closed: true, ..Asking::default() };
            held(opened, &asking).ok_or(asking.subject)
        };
        // Its session was good when it arrived; or it was not, and the origin had said for this node who they are.
        assert_eq!(again(&opened(false, Some("ada")), Some("ada")).unwrap_err().as_deref(), Some("ada"));
        assert_eq!(again(&opened(true, Some("ada")), None).unwrap_err().as_deref(), Some("ada"));
        assert_eq!(again(&opened(true, Some("ada")), Some("maya")).unwrap_err().as_deref(), Some("ada"));
        // Nobody was named.
        assert_eq!(again(&opened(false, None), None).unwrap_err(), None);
        // Only the node says that it was Ada: whoever has a device could have anything done as anybody.
        for told in [None, Some("maya")] {
            assert!(again(&opened(false, Some("ada")), told).unwrap().reason.contains("the node's word"));
        }
    }

    #[test]
    fn what_became_of_a_request() {
        let became = |status, answer| close(status, answer, Some("loans@1.0.0"), Some(0));
        assert_eq!(became(201, "{}"), Closed { state: "applied".into(), reason: None, answer: None });
        assert_eq!(became(409, r#"{"error":{"message":"out of stock"}}"#), Closed { state: "refused".into(), reason: Some("out of stock".into()), answer: None });
        assert_eq!(became(401, "{}").state, "held");
    }

    #[test]
    fn what_a_component_breaks_down_over_each_time_is_a_claim_that_says_so() {
        let broke = r#"{"error":{"code":"COMPONENT_ERROR","message":"component trapped: unreachable"}}"#;
        for before in 0..7 {
            assert_eq!(close(502, broke, Some("loans@1.0.0"), Some(before)), Closed { state: "again".into(), reason: None, answer: None });
        }
        let failed = close(502, broke, Some("loans@1.0.0"), Some(7));
        assert_eq!((failed.state.as_str(), failed.reason.as_deref()), ("failed", Some("loans@1.0.0 failed 8 times: component trapped: unreachable")));
        // Whoever did it hears what becomes of it, and nothing of how a component breaks.
        let told = failed.answer.unwrap();
        assert!(told.contains("kept until someone settles it") && !told.contains("trapped"), "{told}");
        // It was answered so when it was first sent: it is not run again, whatever that would come to.
        assert_eq!(close(500, "{}", None, None).reason.as_deref(), Some("what serves it failed: HTTP 500"));
    }
}
