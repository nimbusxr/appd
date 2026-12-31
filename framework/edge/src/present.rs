//! Showing who someone is to a node that cannot ask the origin, and being shown.
//!
//! What a presentation is, and when it is to be believed, is the core's (framework/core/src/present.rs).
//! This is what the two devices do with it. Neither needs the other's address, or any network:
//! what passes between them is a text ("code"), and how it gets across is the application's business.
//!
//!   POST .../{scope}/_present        on somebody's own node, as them, once they said yes: { "for": { scope, method, path, body },
//!                                    "agrees": the sentence they said yes to, "holds": "10m", "records":
//!                                    ["{scope}/{kind}/{id}"], "id"? }. Answers with the text to hand over.
//!   GET  .../{scope}/_present        what they showed lately, and what came of each
//!   POST .../{scope}/_read           { "code" }: what another device handed over. An enrolled node
//!                                    is shown who someone is; somebody's own node is given a slip.
//!   GET  .../{scope}/_shown/{id}     on an enrolled node: what was shown, the sentence that was agreed to, and the slip to
//!                                    give for it. For the app, which draws the sentence; no component is told it.
//!
//! A request made for the person then says what they showed in `x-appd-presented`: the id of
//! something this node was shown, or the whole of it. The node checks it, runs the request,
//! keeps the presentation with the request in its outbox, and gives the person a slip: its
//! own signed word on what it did, for their device to check and keep.
use crate::node::{token_of, DEVICE_WAITS, Node};
use crate::runtime::{now_ms, Exec, Response};
use crate::sign;
use crate::store::{Offer, Queued, Seen};
use appd_core::data::{self, Asking};
use appd_core::nodes::Enrolled;
use appd_core::present::{self, Handed, Presentation, Purpose, Shown, Slip, Vouched, Withdrawn};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

/// How often an enrolled node asks for the origin's word that it is one, at the least.
const ANEW_MS: u64 = 10 * 60_000;
/// How long an enrolled node keeps what people showed it.
const KEEP_MS: u64 = 24 * 3600_000;

/// What someone's device showed for a request: as it is sent on, and as it was checked.
#[derive(Clone)]
pub struct Shows {
    pub text: String,
    pub shown: Shown,
}

/// A request someone's device agreed to, as it was made.
pub struct Done<'a> {
    pub scope: &'a str,
    pub method: &'a str,
    pub status: u16,
    pub answer: &'a Value,
    /// Its id here; empty when the origin ran it.
    pub request: &'a str,
    pub settled: bool,
}

pub fn not_shown(reason: impl Into<String>) -> Response {
    Response::error(403, "NOT_PRESENTED", reason)
}

impl Node {
    /// What a node answers by itself, whether the origin can be reached or not: what passes between two devices, and what became
    /// of what whoever is asking did here (`_changes`). None: the request is an ordinary one.
    pub(crate) fn between(&self, method: &str, scope: &str, path: &str, session: &Value, body: &[u8]) -> Option<Response> {
        let mut parts = path.trim_matches('/').split('/');
        let (what, rest) = (parts.next().unwrap_or(""), parts.next());
        let said = || serde_json::from_slice::<Value>(body).unwrap_or(Value::Null);
        Some(match (method, what, rest) {
            (_, "_present" | "_read" | "_shown" | "_changes", _) if self.shut().is_some() => self.shut()?,
            ("POST", "_present", None) => self.show(scope, session, &said()).unwrap_or_else(|refused| *refused),
            ("GET", "_present", None) => self.showed(scope, session).unwrap_or_else(|refused| *refused),
            ("POST", "_read", None) => {
                let code = said()["code"].as_str().unwrap_or("").to_string();
                let read = if let Some(p) = present::read::<Presentation>(&code) {
                    self.be_shown(scope, session, p)
                } else if let Some(handed) = present::read::<Handed>(&code) {
                    self.take_slip(scope, session, &code, handed)
                } else {
                    Ok(Response::error(422, "NOT_A_CODE", "that is nothing that one device hands another"))
                };
                read.unwrap_or_else(|refused| *refused)
            }
            ("GET", "_shown", Some(id)) => self.was_shown(scope, session, id).unwrap_or_else(|refused| *refused),
            ("GET", "_changes", None) => self.changes(scope, session).unwrap_or_else(|refused| *refused),
            (_, "_present" | "_read" | "_shown" | "_changes", _) => Response::error(404, "NOT_FOUND", "no such operation of a node's"),
            _ => return None,
        })
    }

    fn origin_key(&self) -> Result<String, Box<Response>> {
        self.db.lock().meta("origin-key").ok_or_else(|| Box::new(Response::error(503, "OFFLINE", "this device has not met the origin yet, so it cannot tell the origin's word from anyone's")))
    }

    // ------------------------------------------------------------------ somebody's own node

    /// The person this device's session is, and the origin's word on it, for others to read.
    fn passed(&self, scope: &str, session: &Value) -> Result<(String, Vouched), Box<Response>> {
        let token = self.granted_as(scope, session);
        let held = || self.db.lock().grant(scope, &token).filter(|g| g.expires > self.time());
        let (mut granted, mut unheard) = (held(), false);
        if granted.as_ref().is_none_or(|g| g.pass.is_none()) && self.online() {
            unheard = self.grant(scope, session, DEVICE_WAITS).is_err();
            granted = held();
        }
        // (Whose session it is, the origin did not say: it was asked just now, or cannot be. They may well be signed in.)
        if granted.is_none() && (unheard || !self.online()) && !token_of(session).is_empty() {
            return Err(Box::new(data::untold(&Asking { untold: true, alone: !unheard, ..Asking::default() }).into()));
        }
        let Some(subject) = granted.as_ref().and_then(|g| g.subject.clone()) else {
            return Err(Box::new(Response::error(401, "SIGN_IN", "sign in first: only someone this device knows can show who they are")));
        };
        let pass = granted.and_then(|g| g.pass).ok_or_else(|| Box::new(Response::error(409, "NO_PASS", "this device holds nothing of the origin's that says who you are: it has to reach the origin once, signed in")))?;
        Ok((subject, pass))
    }

    /// Show who this device's person is, for one request they agreed to.
    fn show(&self, scope: &str, session: &Value, said: &Value) -> Result<Response, Box<Response>> {
        let (subject, pass) = self.passed(scope, session)?;
        let agreed = present::agreement(said).map_err(|why| Box::new(Response::error(400, "BAD_REQUEST", why)))?;
        let id = said["id"].as_str().map(str::to_string).unwrap_or_else(sign::uuid);
        if !present::is_id(&id) {
            return Err(Box::new(Response::error(400, "BAD_REQUEST", "an id is letters, digits and dashes")));
        }
        let origin = self.origin_key()?;
        let names: Vec<&str> = said["records"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(Value::as_str).collect();
        let copies = || -> Result<Vec<Vouched>, String> {
            let db = self.db.lock();
            names.iter().map(|name| db.vouched(&format!("{}/{name}", self.config.app), &subject).ok_or_else(|| name.to_string())).collect()
        };
        // (Copies come a moment after a screen was opened, and somebody may press before that.)
        let records = copies().or_else(|name| if self.online() && self.sync().is_ok() { copies() } else { Err(name) });
        let records = records.map_err(|name| Box::new(Response::error(409, "NO_COPY", format!("this device holds no copy of {name} that the origin signed for you"))))?;
        let now = now_ms();
        let consent = present::consent(&self.config.app, &id, &pass, &records, &agreed, now);
        let presentation = Presentation { pass, records, consent: Vouched { signature: self.key.sign(&consent.message), payload: consent.payload } };
        // What nobody would believe is not shown: the person is told why, here and now.
        let shown = present::check(&presentation, &self.config.app, &origin, now).map_err(|reason| Box::new(Response::error(409, "NOT_GOOD", reason)))?;
        if !self.db.lock().put_offer(&Offer { id: id.clone(), subject, purpose: json!(agreed.purpose), made: shown.made, expires: shown.expires, slip: None }) {
            return Err(Box::new(Response::error(409, "USED", format!("\"{id}\" was shown before: what is shown is good for one request"))));
        }
        self.tell();
        Ok(Response::json(201, &json!({ "id": id, "for": agreed.purpose, "agrees": agreed.agrees, "made": shown.made, "expires": shown.expires, "code": present::code(&presentation) })))
    }

    /// What this device's person showed lately, and what came of each.
    fn showed(&self, scope: &str, session: &Value) -> Result<Response, Box<Response>> {
        let (subject, _) = self.passed(scope, session)?;
        let offers = self.db.lock().offers(&subject);
        Ok(Response::json(200, &json!({ "presentations": offers.into_iter().map(|o| json!({ "id": o.id, "for": o.purpose, "made": o.made, "expires": o.expires, "slip": o.slip })).collect::<Vec<_>>() })))
    }

    /// Read the slip an enrolled node shows: is it the word of a machine the operator
    /// enrolled, on something this person showed from this device?
    fn take_slip(&self, scope: &str, session: &Value, code: &str, handed: Handed) -> Result<Response, Box<Response>> {
        let (subject, _) = self.passed(scope, session)?;
        let origin = self.origin_key()?;
        let Some((slip, by)) = present::read_slip(&handed, &origin, &self.config.app, now_ms()) else {
            return Err(Box::new(Response::error(403, "NOT_A_SLIP", "that is not the word of a node the operator enrolled")));
        };
        let db = self.db.lock();
        let offer = db.offers(&subject).into_iter().find(|o| o.id == slip.consent && slip.subject == subject);
        let asked = offer.and_then(|o| serde_json::from_value::<Purpose>(o.purpose).ok()).filter(|p| p.scope == slip.scope && p.method.eq_ignore_ascii_case(&slip.method) && p.path == slip.path);
        if asked.is_none() {
            return Err(Box::new(Response::error(409, "NOT_YOURS", "that is about something that was not shown from this device")));
        }
        let kept = json!({ "consent": slip.consent, "by": by.name, "request": slip.request, "status": slip.status, "says": slip.says, "settled": slip.settled, "at": slip.at, "code": code });
        db.answer_offer(&slip.consent, &kept);
        drop(db);
        self.tell();
        Ok(Response::json(201, &json!({ "slip": kept })))
    }

    // ------------------------------------------------------------------ an enrolled node

    /// The origin's word that the operator enrolled this machine, while it lasts.
    pub(crate) fn enrolment(&self) -> Option<(Vouched, Enrolled)> {
        let db = self.db.lock();
        let (origin, said) = (db.meta("origin-key")?, serde_json::from_str::<Vouched>(&db.meta("enrolment")?).ok()?);
        let node = present::enrolled(&said, &origin, &self.config.app, self.time()).filter(|node| node.key == self.key.public())?;
        Some((said, node))
    }

    /// Ask the origin for that word again, long before it runs out: it is also how long this
    /// machine goes on by itself, from when it last reached the origin. One that is no longer
    /// enrolled is told so, and loses it.
    pub(crate) fn renew_enrolment(&self) -> Result<(), String> {
        if !self.config.enrolled() {
            return Ok(());
        }
        let said = |said: &Vouched| -> (u64, u64) {
            let v: Value = serde_json::from_str(&said.payload).unwrap_or(Value::Null);
            (v["issued"].as_u64().unwrap_or(0), v["expires"].as_u64().unwrap_or(0))
        };
        // (Nor is one of any use that says other scopes than it holds since.)
        let holds = self.exec.read().unwrap().as_ref().and_then(|exec| exec.holder.scopes.clone());
        if self.enrolment().filter(|(_, me)| holds.as_ref().is_none_or(|holds| *holds == me.scopes)).map(|(word, _)| said(&word)).is_some_and(|(issued, expires)| self.time() < issued + (expires.saturating_sub(issued) / 20).min(ANEW_MS)) {
            return Ok(());
        }
        let answer = self.asks(&format!("/{}/_edge/enrolment", self.config.app), "{}", DEVICE_WAITS)?;
        let word = serde_json::from_value::<Vouched>(answer.json());
        let db = self.db.lock();
        match (answer.status, word) {
            (200, Ok(vouched)) => {
                // The origin has just said what time it is.
                self.is_at(said(&vouched).0);
                db.set_meta("enrolment", &json!(vouched).to_string());
            }
            (403, _) => db.set_meta("enrolment", ""),
            _ => {}
        }
        Ok(())
    }

    /// Which passes the origin says were withdrawn lately. Never an older list than the last.
    pub(crate) fn take_withdrawn(&self, said: &Value) {
        let (Ok(said), db) = (serde_json::from_value::<Vouched>(said.clone()), self.db.lock()) else { return };
        let Some(origin) = db.meta("origin-key") else { return };
        if !sign::verify(&origin, &sign::withdrawn_message(&said.payload), &said.signature) {
            return;
        }
        let v: Value = serde_json::from_str(&said.payload).unwrap_or(Value::Null);
        let had: Value = db.meta("withdrawn").and_then(|w| serde_json::from_str(&w).ok()).unwrap_or(Value::Null);
        if v["app"] == json!(self.config.app) && v["node"] == json!(self.key.public()) && v["at"].as_u64() >= had["at"].as_u64() {
            db.set_meta("withdrawn", &said.payload);
        }
    }

    fn withdrawn(&self, shown: &Shown) -> Option<u64> {
        let said: Value = self.db.lock().meta("withdrawn").and_then(|w| serde_json::from_str(&w).ok())?;
        serde_json::from_value::<Withdrawn>(said["withdrawn"].clone()).ok()?.of(shown)
    }

    /// What someone's device showed, checked with what this node knows. `doing`: it is for a
    /// request that does something, so it must not have been used for one already.
    fn believe(&self, p: &Presentation, doing: bool) -> Result<Shown, String> {
        let origin = self.db.lock().meta("origin-key").unwrap_or_default();
        let shown = present::check(p, &self.config.app, &origin, now_ms())?;
        let seen = self.db.lock().seen(&shown.id);
        if seen.as_ref().is_some_and(|seen| seen.device != shown.node) {
            return Err("another device showed something under the same id".into());
        }
        let used = seen.and_then(|seen| seen.request).filter(|_| doing);
        match present::standing(&shown, self.withdrawn(&shown), used.as_deref(), "") {
            Some(problem) => Err(problem),
            None => Ok(shown),
        }
    }

    /// Someone shows this machine, which the operator enrolled, who they are. It is checked here, against the
    /// origin's key, with nobody to ask; and kept, for the request that is then made for them.
    fn be_shown(&self, scope: &str, session: &Value, p: Presentation) -> Result<Response, Box<Response>> {
        let refuse = |response: Response| Box::new(response);
        let Some(exec) = self.exec.read().unwrap().clone() else {
            return Err(refuse(Response::error(503, "OFFLINE", "this machine has not been given anything to run yet")));
        };
        // Who someone is, is for whoever signed in here: not for whoever picked the machine up.
        let who = self.signed_in(&exec, scope, session, None, false)?;
        if who.alone {
            return Err(refuse(data::untold(&who).into()));
        }
        if who.subject.is_none() {
            return Err(refuse(Response::error(401, "SIGN_IN", "sign in first")));
        }
        if !self.enrolment().is_some_and(|(_, me)| me.scopes.iter().any(|s| s == scope)) {
            return Err(refuse(Response::error(403, "NOT_ENROLLED", "only a machine the operator enrolled for this scope can be shown who someone is")));
        }
        let shown = self.believe(&p, true).map_err(|reason| refuse(not_shown(reason)))?;
        if shown.purpose.scope != scope {
            return Err(refuse(Response::error(409, "ELSEWHERE", format!("this was shown for {}, and this is {scope}", shown.purpose.scope))));
        }
        if !exec.knows(&shown) {
            return Err(refuse(not_shown(format!("the account that was shown is one of \"{}\", and those mean nothing here", shown.scope))));
        }
        self.db.lock().put_seen(&Seen { id: shown.id.clone(), device: shown.node.clone(), text: present::header(&p), at: now_ms(), request: None, slip: None });
        Ok(Response::json(201, &json!({ "shown": told(&shown) })))
    }

    /// What was shown here, and the slip to give for it once something was done.
    fn was_shown(&self, scope: &str, session: &Value, id: &str) -> Result<Response, Box<Response>> {
        let exec = self.exec.read().unwrap().clone();
        let who = exec.map(|exec| self.signed_in(&exec, scope, session, None, false)).transpose()?;
        if let Some(who) = who.as_ref().filter(|who| who.alone) {
            return Err(Box::new(data::untold(who).into()));
        }
        if who.is_none_or(|who| who.subject.is_none()) {
            return Err(Box::new(Response::error(401, "SIGN_IN", "sign in first")));
        }
        let seen = self.db.lock().seen(id).filter(|seen| !seen.text.is_empty());
        let Some((seen, shown)) = seen.and_then(|seen| {
            let origin = self.db.lock().meta("origin-key")?;
            let shown = present::check(&present::read(&seen.text)?, &self.config.app, &origin, seen.at).ok()?;
            (shown.purpose.scope == scope).then_some((seen, shown))
        }) else {
            return Err(Box::new(Response::error(404, "NOT_FOUND", "nothing was shown here under that id")));
        };
        let mut out = told(&shown);
        out["done"] = json!(seen.request.is_some());
        out["slip"] = json!(seen.slip.map(|code| json!({ "code": code })));
        Ok(Response::json(200, &out))
    }

    /// What a request says was shown for it: the id of something this node was shown, or the
    /// whole of it.
    pub(crate) fn shows(&self, said: &str, doing: bool) -> Result<Shows, String> {
        let seen = self.db.lock().seen(said);
        let text = seen.map(|seen| seen.text).unwrap_or_else(|| said.to_string());
        let p: Presentation = present::read(&text).ok_or("what was shown is not here: it has to be shown again")?;
        let shown = self.believe(&p, doing)?;
        Ok(Shows { text: present::header(&p), shown })
    }

    /// The same for a request that waits here to be sent: as it stood when it was made.
    pub(crate) fn showed_for(&self, q: &Queued) -> Option<Shows> {
        let origin = self.db.lock().meta("origin-key")?;
        let shown = present::check(&present::read(&q.presented)?, &self.config.app, &origin, q.made_at).ok()?;
        Some(Shows { text: q.presented.clone(), shown })
    }

    /// Hold the copies that were shown, where this node has no newer ones of its own.
    pub(crate) fn hold_shown(&self, exec: &Exec, shows: &Shows) {
        let db = self.db.lock();
        let synced = db.meta("synced").and_then(|at| at.parse().ok()).unwrap_or(0);
        for r in shows.shown.records.iter().filter(|r| exec.may_be_shown(&r.name)) {
            db.take_shown(&r.name, r.schema, &r.state.iter().map(|s| (s.key.clone(), s.value.clone())).collect::<Vec<_>>(), r.at, synced);
        }
    }

    /// Something was done on the strength of what was shown: that consent is used, and the
    /// person is given this machine's word on what it did.
    pub(crate) fn did(&self, shows: &Shows, done: &Done) {
        let shown = &shows.shown;
        {
            let db = self.db.lock();
            db.put_seen(&Seen { id: shown.id.clone(), device: shown.node.clone(), text: shows.text.clone(), at: now_ms(), request: None, slip: None });
            db.use_seen(&shown.id, if done.request.is_empty() { "origin" } else { done.request });
        }
        let Some((enrolment, _)) = self.enrolment() else { return };
        let says = done.answer["says"].as_str().unwrap_or("Done.").to_string();
        let slip = present::slip(&Slip {
            app: self.config.app.clone(), consent: shown.id.clone(), request: done.request.to_string(), subject: shown.subject.clone(), scope: done.scope.to_string(), method: done.method.to_string(),
            path: shown.purpose.path.clone(), status: done.status, says, settled: done.settled, at: now_ms(),
        });
        let handed = Handed { key: self.key.public(), slip: Vouched { signature: self.key.sign(&slip.message), payload: slip.payload }, enrolment };
        self.db.lock().give_slip(&shown.id, &present::code(&handed));
    }

    /// Keep what came with the origin's copies: its signature on what is this device's
    /// person's own, so they can show it. A copy that comes without one is nobody's to show any more.
    pub(crate) fn take_vouched(&self, entities: &[Value]) {
        let db = self.db.lock();
        for e in entities {
            let Some(name) = e["name"].as_str() else { continue };
            let vouched = serde_json::from_value::<Vouched>(e["vouched"].clone()).ok();
            let said: Value = vouched.as_ref().and_then(|v| serde_json::from_str(&v.payload).ok()).unwrap_or(Value::Null);
            let theirs = said["subject"].as_str().filter(|_| said["name"] == json!(name) && said["node"] == json!(self.key.public()));
            db.put_vouched(name, theirs.zip(vouched.as_ref()));
        }
        db.forget_seen(now_ms().saturating_sub(KEEP_MS));
    }

    /// When this node last took the origin's copies.
    pub(crate) fn synced(&self) {
        let now = now_ms();
        self.last_sync.store(now, Ordering::SeqCst);
        self.db.lock().set_meta("synced", &now.to_string());
    }
}

/// What was shown, as the machine it was shown to says it to the app on it.
fn told(shown: &Shown) -> Value {
    json!({ "id": shown.id, "subject": shown.subject, "for": shown.purpose, "agrees": shown.agrees, "records": shown.records.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), "made": shown.made, "expires": shown.expires })
}
