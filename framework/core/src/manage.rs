//! Who may manage this host, and what of it (ADR 88).
//!
//! Every request of the management API is signed with a key: as HTTP Message Signatures say
//! (RFC 9421), with Ed25519. The host is started with the public keys of its operators; started
//! with none, it lets nobody manage it. From then on an operator says who else is one, and who is no
//! longer (`change`, ADR 160). An operator may do everything. A team that an application trusts (see
//! `registry`) may release its own components there with the key it signs them with, and nothing else.
//!
//! What cannot sign carries a token instead: a statement signed with such a key, good for an
//! hour at most, for all that key may do or for less.
use crate::method::looks;
use crate::registry::Problem;
use crate::sign;
use crate::tools::unb64url;
use appd_engine::{desired::stable, ArtifactRef, EntrySpec, Json};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// How far the clocks of whoever signs and of this host may be apart, and how long a request
/// that was overheard is of use. One that changes something is of none: its nonce is known.
const SLACK_S: i64 = 60;
/// The longest a token is good for.
const TOKEN_S: i64 = 3600;
/// What a signature for this API says it is for, so that one made for another is none here.
const TAG: &str = "appd-manage";
const TOKEN: &str = "appd-manage+jwt";

/// A request of the management API, before anything of its body is read.
#[derive(Clone, Debug, Default, Deserialize, TS)]
pub struct Managing {
    pub method: String,
    pub scheme: String,
    /// The host it was sent to, with its port.
    pub authority: String,
    /// The path and the query as they were sent, the query without its "?".
    pub path: String,
    pub query: String,
    /// Its headers, by their names in small letters.
    pub headers: BTreeMap<String, String>,
    /// It has a body.
    pub body: bool,
}

/// The key of a team an application trusts.
#[derive(Clone, Debug, Deserialize, TS)]
pub struct TeamKey {
    pub app: String,
    pub team: String,
    pub key: String,
}

/// Whoever manages this host, by the key they hold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Manager {
    /// What the operator that named the key calls it.
    pub who: String,
    pub key: String,
    /// The applications that trust it, where it is a team's. None: it is an operator's.
    pub team: Option<Vec<String>>,
    /// It may only look, as its token says.
    pub look: bool,
    /// It is only for this application, as its token says.
    pub app: Option<String>,
    /// What this request alone was signed with. None: it was not signed, but carried a token.
    pub nonce: Option<String>,
    /// What the body has to come to, if it was signed.
    pub digest: Option<BodyDigest>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct BodyDigest {
    /// As WebCrypto calls it: "SHA-256" or "SHA-512".
    pub algorithm: String,
    /// In base64.
    pub value: String,
}

/// What a request comes to.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Known {
    Manager { manager: Manager },
    /// Signed with a key that is no operator's. It may be a team's: ask again with those.
    Stranger,
    Refused { code: String, message: String },
}

fn refused<T>(code: &str, message: impl Into<String>) -> Result<T, Known> {
    Err(Known::Refused { code: code.into(), message: message.into() })
}

/// The operators' keys, as the host was started with them: "<name>=<public key>", with commas
/// or white space between them.
fn operators(said: &str) -> Result<Vec<(String, String)>, Known> {
    let all = said.split(|c: char| c == ',' || c.is_whitespace()).filter(|one| !one.is_empty());
    let read: Option<Vec<_>> = all.map(|one| one.split_once('=').filter(|(name, key)| !name.is_empty() && sign::unb64(key).is_some_and(|k| k.len() == 32)).map(|(name, key)| (name.to_string(), key.to_string()))).collect();
    read.map_or_else(|| refused("LOCKED", "nobody can manage this host: APPD_OPERATORS is not a list of <name>=<public key>"), Ok)
}

/// Who asks this. `changed`: what was changed about who the operators are since. `teams`: every team an application here trusts,
/// once that is known.
pub fn known(asked: &Managing, started: &str, changed: &Operators, teams: Option<&[TeamKey]>, now_ms: u64) -> Known {
    read(asked, started, changed, teams, (now_ms / 1000) as i64).unwrap_or_else(|refusal| refusal)
}

fn read(asked: &Managing, started: &str, changed: &Operators, teams: Option<&[TeamKey]>, now: i64) -> Result<Known, Known> {
    let operators = changed.with(operators(started)?);
    if operators.is_empty() {
        return refused("LOCKED", if changed.removed.is_empty() { "nobody can manage this host: it was started without an operator's key (APPD_OPERATORS)" } else { "nobody can manage this host: every operator's key that it was started with (APPD_OPERATORS) was removed since. Start it with a new one" });
    }
    let mut manager = match (asked.headers.get("signature-input"), asked.headers.get("authorization")) {
        (Some(input), _) => signed(asked, input, now)?,
        (None, Some(authorization)) => token(authorization, now)?,
        (None, None) => return refused("NOT_SIGNED", "a request of the management API is signed with an operator's or a team's key, or carries a token made with one"),
    };
    if let Some(one) = operators.into_iter().find(|one| one.key == manager.key) {
        manager.who = one.name;
        return Ok(Known::Manager { manager });
    }
    let Some(teams) = teams else { return Ok(Known::Stranger) };
    let its: Vec<&TeamKey> = teams.iter().filter(|t| t.key == manager.key).collect();
    let Some(first) = its.first() else {
        return match changed.removed.get(&manager.key) {
            Some(gone) => refused("REMOVED_KEY", format!("this key was \"{}\"'s, who is no operator any more: \"{}\" removed it", gone.name, gone.by)),
            None => refused("UNKNOWN_KEY", "this key is no operator's, and no team's that an application here trusts"),
        };
    };
    manager.who = first.team.clone();
    manager.team = Some(its.iter().map(|t| t.app.clone()).collect());
    Ok(Known::Manager { manager })
}

// ------------------------------------------------------------------ who the operators are

/// What was changed about who the operators are since this host was first started, with signed commands. It is kept once for all of
/// its servers, and counts before what stands in the environment of any of them: whoever was removed stays removed though they are named there.
/// A key that is named there and was never removed counts, so somebody who was locked out gets in again with a new one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Operators {
    /// Who was added, by name.
    #[serde(default)]
    pub added: BTreeMap<String, Added>,
    /// Who was removed, by key: a name can be given again.
    #[serde(default)]
    pub removed: BTreeMap<String, Removed>,
    /// How this was before the last change, until the next one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before: Option<Before>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Added {
    pub key: String,
    pub at: u64,
    /// Which operator did it: what they are called, and with which key.
    pub by: String,
    pub by_key: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Removed {
    pub name: String,
    pub at: u64,
    pub by: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Before {
    pub added: BTreeMap<String, Added>,
    pub removed: BTreeMap<String, Removed>,
    /// The change since, in words: "add robin".
    pub did: String,
}

/// An operator, as somebody who looks is told. `added`: when and by whom, if it was not started with them.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Operator {
    pub name: String,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub by: Option<String>,
}
/// Who the operators are, who is none any more, and which change can be taken back.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct AllOperators {
    pub operators: Vec<Operator>,
    pub removed: Vec<Gone>,
    pub last: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Gone {
    pub name: String,
    pub key: String,
    pub at: u64,
    pub by: String,
}

impl Operators {
    /// All of them. `started`: whom the server that is asked was started with.
    fn with(&self, started: Vec<(String, String)>) -> Vec<Operator> {
        let mut all: Vec<Operator> = self.added.iter().map(|(name, one)| Operator { name: name.clone(), key: one.key.clone(), at: Some(one.at), by: Some(one.by.clone()) }).collect();
        for (name, key) in started {
            if !self.removed.contains_key(&key) && !all.iter().any(|one| one.key == key) {
                all.push(Operator { name, key, at: None, by: None });
            }
        }
        all
    }
}

/// Who they are, for somebody who looks.
pub fn operators_are(started: &str, changed: &Operators) -> AllOperators {
    let mut all = changed.with(operators(started).unwrap_or_default());
    all.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.key.cmp(&b.key)));
    let removed = changed.removed.iter().map(|(key, one)| Gone { name: one.name.clone(), key: key.clone(), at: one.at, by: one.by.clone() }).collect();
    AllOperators { operators: all, removed, last: changed.before.as_ref().map(|before| before.did.clone()) }
}

/// What an operator asks to have changed about it.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Change {
    Add { name: String, key: String },
    Remove { name: String },
    /// Take the last change back.
    Back,
}
/// What came of it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Changed {
    /// This is to be kept. None: it was so already.
    pub keep: Option<Operators>,
    /// What was done, in words.
    pub did: String,
    /// Who is an operator now because whoever was removed had added them. If the key was in somebody else's hands, one of these may be theirs.
    pub theirs: Vec<String>,
}

/// Do it, if whoever asks (`by`, a key) is an operator at this very moment, and still is one afterwards. So there is always one, and that is
/// one whose key somebody has: they just used it. Of two who remove each other the first one stays.
pub fn change(started: &str, had: &Operators, by: &str, change: &Change, now: u64) -> Result<Changed, Problem> {
    let no = |code: &str, message: String| Err(Problem { code: code.into(), message });
    let started = || operators(started).unwrap_or_default();
    let all = had.with(started());
    let Some(me) = all.iter().find(|one| one.key == by) else { return no("FORBIDDEN", "whoever asks this was removed a moment ago, and is no operator any more".into()) };
    let so = |did: String| Ok(Changed { keep: None, did, theirs: vec![] });
    let mut next = Operators { before: None, ..had.clone() };
    let (did, mut theirs) = match change {
        Change::Add { name, key } => {
            if name.is_empty() || name.len() > 80 || !name.chars().all(|c| c.is_ascii_graphic() && !matches!(c, ',' | '=' | '/')) {
                return no("BAD_OPERATOR", "an operator's name has 1 to 80 letters, digits and signs, and no space, comma, slash or \"=\"".into());
            }
            if !sign::is_key(key) {
                return no("BAD_OPERATOR", "an operator's key is the public half of an Ed25519 key, in base64, as `appd keygen` prints it".into());
            }
            match all.iter().find(|one| one.name == *name || one.key == *key) {
                Some(one) if one.name == *name && one.key == *key => return so(format!("\"{name}\" is an operator already")),
                Some(one) if one.name == *name => return no("EXISTS", format!("\"{name}\" is an operator with another key: add this one under another name, and then remove \"{name}\"")),
                Some(one) => return no("EXISTS", format!("this key is \"{}\"'s already", one.name)),
                None => {}
            }
            next.removed.remove(key);
            next.added.insert(name.clone(), Added { key: key.clone(), at: now, by: me.name.clone(), by_key: by.into() });
            (format!("add {name}"), vec![])
        }
        Change::Remove { name } => {
            let its: Vec<&Operator> = all.iter().filter(|one| one.name == *name).collect();
            if its.is_empty() {
                return no("NOT_FOUND", format!("no operator is called \"{name}\""));
            }
            if its.len() == all.len() {
                return no("LAST_OPERATOR", format!("\"{name}\" is the only operator, and without one nobody could manage this host: add another one first"));
            }
            if its.iter().any(|one| one.key == by) {
                return no("OWN_KEY", format!("you ask this with \"{name}\"'s own key: another operator removes it, with theirs, so that whoever is left is known to have one"));
            }
            next.added.remove(name);
            for one in &its {
                next.removed.insert(one.key.clone(), Removed { name: name.clone(), at: now, by: me.name.clone() });
            }
            (format!("remove {name}"), next.added.iter().filter(|(_, one)| its.iter().any(|gone| gone.key == one.by_key)).map(|(name, _)| name.clone()).collect())
        }
        Change::Back => {
            let Some(before) = &had.before else { return no("NOTHING_BEFORE", "there is nothing to take back: only the last change can be, and once".into()) };
            next = Operators { added: before.added.clone(), removed: before.removed.clone(), before: None };
            (format!("not {}", before.did), vec![])
        }
    };
    let now_are = next.with(started());
    if !now_are.iter().any(|one| one.key == by) {
        return no("OWN_KEY", format!("\"{}\" would be no operator after that, and it is their key that you ask this with", me.name));
    }
    theirs.retain(|name| now_are.iter().any(|one| one.name == *name));
    if *change != Change::Back {
        next.before = Some(Before { added: had.added.clone(), removed: had.removed.clone(), did: did.clone() });
    }
    Ok(Changed { keep: Some(next), did, theirs })
}

// ------------------------------------------------------------------ a signed request (RFC 9421)

fn signed(asked: &Managing, input: &str, now: i64) -> Result<Manager, Known> {
    const FORM: &str = "the signature is not one as RFC 9421 writes it";
    let bad = |message: &str| Known::Refused { code: "BAD_SIGNATURE".into(), message: message.into() };
    let mut inputs = Fields::read(input);
    let mut found = None;
    while let Some(label) = inputs.key() {
        let list = inputs.after('=').then(|| inputs.list()).flatten().ok_or_else(|| bad(FORM))?;
        if list.params.iter().any(|(name, value)| name == "tag" && *value == Item::Text(TAG.into())) && found.is_none() {
            found = Some((label, list));
        }
        inputs.next();
    }
    if !inputs.over() {
        return Err(bad(FORM));
    }
    let (label, list) = found.ok_or_else(|| bad(&format!("no signature here says it is for this: it needs tag=\"{TAG}\"")))?;
    let mut signatures = Fields::read(asked.headers.get("signature").map(String::as_str).unwrap_or(""));
    let mut signature = None;
    while let Some(name) = signatures.key() {
        let Some(Item::Bytes(bytes)) = signatures.after('=').then(|| signatures.item()).flatten() else { return Err(bad(FORM)) };
        if name == label {
            signature = Some(bytes);
        }
        signatures.next();
    }
    let signature = signature.ok_or_else(|| bad("the signature that is described is not there"))?;

    let (mut created, mut expires, mut key, mut nonce) = (None, None, None, None);
    for (name, value) in &list.params {
        match (name.as_str(), value) {
            ("created", Item::Number(at)) => created = Some(*at),
            ("expires", Item::Number(at)) => expires = Some(*at),
            ("keyid", Item::Text(id)) => key = Some(id.clone()),
            ("nonce", Item::Text(n)) => nonce = Some(n.clone()),
            ("tag", Item::Text(_)) => {}
            ("alg", Item::Text(alg)) if alg == "ed25519" => {}
            ("alg", _) => return Err(bad("the one algorithm here is ed25519")),
            _ => return Err(bad(&format!("nothing here reads \"{name}\" of a signature as it is written"))),
        }
    }
    let (Some(created), Some(key)) = (created, key) else { return Err(bad("a signature says when it was made (created) and with which key (keyid)")) };

    // All that says what is asked has to be signed, or it could be changed on the way.
    let covers = |name: &str| list.items.iter().any(|item| item == name);
    let whole = covers("@target-uri") || (covers("@authority") && covers("@path") && (asked.query.is_empty() || covers("@query")));
    if !covers("@method") || !whole {
        return Err(bad("the signature has to cover \"@method\", \"@authority\", \"@path\" and, where there is one, \"@query\""));
    }
    if asked.body && !covers("content-digest") {
        return Err(bad("the signature has to cover \"content-digest\", and that the body"));
    }
    let looks = looks(&asked.method);
    if !looks && !nonce.as_ref().is_some_and(|n| (16..=200).contains(&n.len())) {
        return Err(bad("what changes something is signed with a nonce of its own, of 16 characters or more"));
    }
    let base = base(asked, &list).map_err(|why| bad(&why))?;
    if !sign::verify(&key, &base, &sign::b64(&signature)) {
        return Err(bad("this is not that key's signature of this request"));
    }
    if (now - created).abs() > SLACK_S || expires.is_some_and(|at| at <= now) {
        return refused("STALE", "this was signed too long ago, or by a clock that differs from this host's: a signature is good for a minute");
    }
    let digest = if covers("content-digest") { Some(digest(&asked.headers["content-digest"]).ok_or_else(|| bad("\"content-digest\" is a sha-256 or a sha-512 of the body, as RFC 9530 writes it"))?) } else { None };
    Ok(Manager { who: String::new(), key, team: None, look: false, app: None, nonce, digest })
}

/// What is signed: a line for everything the signature covers, and one that says so.
fn base(asked: &Managing, list: &List) -> Result<String, String> {
    let mut out = String::new();
    let mut had = BTreeSet::new();
    for name in &list.items {
        if !had.insert(name) {
            return Err(format!("the signature covers \"{name}\" twice"));
        }
        let authority = || {
            let whole = asked.authority.to_ascii_lowercase();
            let usual = if asked.scheme == "https" { ":443" } else { ":80" };
            whole.strip_suffix(usual).map(String::from).unwrap_or(whole)
        };
        let path = if asked.path.is_empty() { "/" } else { &asked.path };
        let query = if asked.query.is_empty() { String::new() } else { format!("?{}", asked.query) };
        let value = match name.as_str() {
            "@method" => asked.method.clone(),
            "@scheme" => asked.scheme.clone(),
            "@authority" => authority(),
            "@path" => path.to_string(),
            "@query" => format!("?{}", asked.query),
            "@request-target" => format!("{path}{query}"),
            "@target-uri" => format!("{}://{}{path}{query}", asked.scheme, authority()),
            other if other.starts_with('@') => return Err(format!("nothing here knows \"{other}\" of a request")),
            field => asked.headers.get(field).ok_or_else(|| format!("the signature covers \"{field}\", which is not there"))?.trim().to_string(),
        };
        if !value.chars().all(|c| c == ' ' || c.is_ascii_graphic()) {
            return Err(format!("\"{name}\" holds what cannot be signed"));
        }
        out.push_str(&format!("{}: {value}\n", text(name)));
    }
    out.push_str(&format!("\"@signature-params\": {}", list.written()));
    Ok(out)
}

fn digest(said: &str) -> Option<BodyDigest> {
    let mut fields = Fields::read(said);
    let mut found = None;
    while let Some(name) = fields.key() {
        let Some(Item::Bytes(bytes)) = fields.after('=').then(|| fields.item()).flatten() else { return None };
        let known = match name.as_str() { "sha-256" => Some(("SHA-256", 32)), "sha-512" => Some(("SHA-512", 64)), _ => None };
        if let Some((algorithm, _)) = known.filter(|(_, long)| bytes.len() == *long && found.is_none()) {
            found = Some(BodyDigest { algorithm: algorithm.into(), value: sign::b64(&bytes) });
        }
        fields.next();
    }
    if fields.over() { found } else { None }
}

// ---- structured fields (RFC 9651), as far as signatures and digests use them

#[derive(Clone, Debug, PartialEq)]
enum Item {
    Number(i64),
    Text(String),
    Bytes(Vec<u8>),
}

/// What a signature covers, in its order, and what else it says.
#[derive(Clone, Debug)]
struct List {
    items: Vec<String>,
    params: Vec<(String, Item)>,
}

fn text(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

impl List {
    fn written(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|i| text(i)).collect();
        let params: String = self.params.iter().map(|(name, value)| match value {
            Item::Number(n) => format!(";{name}={n}"),
            Item::Text(t) => format!(";{name}={}", text(t)),
            Item::Bytes(b) => format!(";{name}=:{}:", sign::b64(b)),
        }).collect();
        format!("({}){params}", items.join(" "))
    }
}

struct Fields<'a> {
    rest: &'a str,
    /// Something in it could not be read.
    odd: bool,
}

impl<'a> Fields<'a> {
    fn read(all: &'a str) -> Fields<'a> {
        Fields { rest: all.trim_matches(' '), odd: false }
    }
    fn after(&mut self, c: char) -> bool {
        match self.rest.strip_prefix(c) {
            Some(rest) => { self.rest = rest; true }
            None => false,
        }
    }
    fn take(&mut self, fits: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(|c| !fits(c)).unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken
    }
    /// The name of the next member. None: there is none, or what is there is none.
    fn key(&mut self) -> Option<String> {
        if self.odd || !self.rest.starts_with(|c: char| c.is_ascii_lowercase() || c == '*') {
            return None;
        }
        Some(self.take(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-.*".contains(c)).to_string())
    }
    /// On to the next member, past the comma. A comma with nothing after it is a mistake.
    fn next(&mut self) {
        self.take(|c| c == ' ' || c == '\t');
        if self.after(',') {
            self.take(|c| c == ' ' || c == '\t');
            self.odd = self.rest.is_empty();
        } else {
            self.odd = !self.rest.is_empty();
        }
    }
    fn over(&self) -> bool {
        self.rest.is_empty() && !self.odd
    }
    fn item(&mut self) -> Option<Item> {
        if self.after('"') {
            let mut out = String::new();
            let mut chars = self.rest.char_indices();
            while let Some((at, c)) = chars.next() {
                match c {
                    '"' => { self.rest = &self.rest[at + 1..]; return Some(Item::Text(out)); }
                    '\\' => out.push(chars.next().map(|(_, c)| c).filter(|c| matches!(c, '"' | '\\'))?),
                    c if c == ' ' || c.is_ascii_graphic() => out.push(c),
                    _ => return None,
                }
            }
            return None;
        }
        if self.after(':') {
            let bytes = sign::unb64(self.take(|c| c != ':'))?;
            return self.after(':').then_some(Item::Bytes(bytes));
        }
        let number = self.take(|c| c.is_ascii_digit());
        (1..=15).contains(&number.len()).then(|| number.parse().ok().map(Item::Number)).flatten()
    }
    fn list(&mut self) -> Option<List> {
        let mut items = Vec::new();
        if !self.after('(') {
            return None;
        }
        loop {
            self.take(|c| c == ' ');
            if self.after(')') {
                break;
            }
            // One that says more of itself ("@query-param";name="x") is not known here.
            let Some(Item::Text(name)) = self.item() else { return None };
            if !self.rest.starts_with([' ', ')']) {
                return None;
            }
            items.push(name);
        }
        let mut params: Vec<(String, Item)> = Vec::new();
        while self.after(';') {
            self.take(|c| c == ' ');
            let name = self.key()?;
            if !self.after('=') || params.iter().any(|(had, _)| *had == name) {
                return None;
            }
            let value = self.item()?;
            params.push((name, value));
        }
        Some(List { items, params })
    }
}

// ------------------------------------------------------------------ a token

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenHead {
    alg: String,
    typ: String,
    kid: String,
}
/// What a token says. One that says anything else is refused: whoever made it may have meant to
/// hold it to that.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenSays {
    iat: i64,
    exp: i64,
    #[allow(dead_code)]
    jti: Option<String>,
    #[serde(default)]
    look: bool,
    app: Option<String>,
}

fn token(authorization: &str, now: i64) -> Result<Manager, Known> {
    let odd = || Known::Refused { code: "BAD_TOKEN".into(), message: "this is no token made with an operator's or a team's key".into() };
    let token = authorization.split_once(' ').filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer")).map(|(_, token)| token.trim()).ok_or_else(odd)?;
    let parts: Vec<&str> = token.split('.').collect();
    let part = |i: usize| parts.get(i).and_then(|p| unb64url(p)).ok_or_else(odd);
    let (head, says, signature) = (part(0)?, part(1)?, part(2)?);
    let head: TokenHead = serde_json::from_slice(&head).map_err(|_| odd())?;
    if parts.len() != 3 || head.alg != "EdDSA" || head.typ != TOKEN || !sign::verify(&head.kid, &format!("{}.{}", parts[0], parts[1]), &sign::b64(&signature)) {
        return Err(odd());
    }
    let says: TokenSays = serde_json::from_slice(&says).map_err(|e| Known::Refused { code: "BAD_TOKEN".into(), message: format!("a token says iat, exp, jti, look and app, and nothing else: {e}") })?;
    if says.exp <= now {
        return refused("STALE", "this token has run out");
    }
    if says.iat > now + SLACK_S || says.exp.saturating_sub(says.iat) > TOKEN_S {
        return refused("BAD_TOKEN", "a token is good for an hour at most, from when it was made");
    }
    Ok(Manager { who: String::new(), key: head.kid, team: None, look: says.look, app: says.app, nonce: None, digest: None })
}

// ------------------------------------------------------------------ what they may do

/// Why they may not ask this. None: they may. `parts`: its path, after "/_admin".
pub fn may_not(manager: &Manager, method: &str, parts: &[String], query: &str) -> Option<String> {
    let looks = looks(method);
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    if manager.look && !looks {
        return Some("this token is only for looking".into());
    }
    if let Some(app) = &manager.app {
        if parts.first() != Some(&"apps") || parts.get(1) != Some(&app.as_str()) {
            return Some(format!("this token is only for \"{app}\""));
        }
    }
    // A token is somebody's who cannot sign, for an hour at most. Whoever got hold of one is not to make a key of it that stays.
    if parts.first() == Some(&"operators") && !looks && manager.nonce.is_none() {
        return Some("who the operators are is changed with a signature, and not with a token".into());
    }
    let trusted = manager.team.as_ref()?;
    let a_teams = match (parts.as_slice(), method) {
        (["key"] | ["artifacts"], _) if looks => true,
        (["artifacts", _, _], "PUT") => true,
        (["artifacts", _, _], _) => looks,
        (["apps", app, ..], _) if !trusted.iter().any(|t| t == app) => return Some(format!("\"{app}\" does not trust the team \"{}\"", manager.who)),
        (["apps", _], _) => looks,
        (["apps", _, "structure" | "composition" | "wiring" | "embeds" | "counts" | "times" | "assignment" | "trust" | "key"], _) => looks,
        // (By force too: what a version cannot read then is its own. And it may say which components may stop by it, though these are
        // others': it may take its own out as well, and would otherwise be kept from undoing what it released.)
        // (Which of them are its own is said by `not_their_claim`.)
        (["apps", _, "claims"], _) => looks,
        (["apps", _, "claims", _, "again"], "POST") => true,
        (["apps", _, "scopes", _, "components"], "POST") => true,
        (["apps", _, "scopes", _, "components", _], "PUT" | "PATCH") => true,
        // Not by force, which is all that could be said here, however it is written: that gives up what others wait for.
        (["apps", _, "scopes", _, "components", _], "DELETE") => query.is_empty(),
        (["apps", _, "scopes", _, "components", _], _) => looks,
        (["apps", _, "scopes", _, "components", _, "retry"], "POST") => true,
        (["apps", _, "scopes", _, "components", _, "variants", _], "PUT" | "DELETE") => true,
        (["apps", _, "scopes", _, "components", _, "variants", _, "promote"], "POST") => true,
        _ => false,
    };
    (!a_teams).then(|| format!("this is an operator's to do: the team \"{}\" releases its own components, and looks", manager.who))
}

/// Why a claim is not for the team with this key to have carried out again, nor to be told of. None: it is. `signer`: who signed
/// the component that serves it now. A team answers for what its own component refused or broke down over. A claim that waits
/// for whoever made it to sign in ("held") says nothing of a component, and as whom something is done is an operator's to say.
pub fn not_their_claim(key: &str, state: &str, signer: Option<&str>) -> Option<String> {
    if signer != Some(key) {
        return Some("this was asked of a component that this team did not sign".into());
    }
    (state == "held").then(|| "this waits until whoever made it signs in again: that is an operator's to settle".into())
}

/// Why the team with this key may not publish an artifact. None: it may. `signer`: who signed what
/// it sends, if anybody did. `latest`: who signed the latest version there is of that name, if
/// there is one: a name is whoever's released it last, and an operator can give it to another.
pub fn may_not_publish(key: &str, name: &str, signer: Option<&str>, latest: Option<Option<&str>>) -> Option<String> {
    if signer != Some(key) {
        return Some("a team publishes what it signed, with the key it signed it with".into());
    }
    latest.is_some_and(|by| by != Some(key)).then(|| format!("the latest \"{name}\" is not signed by this team: an operator can publish the first one that is"))
}

/// Why a team may not change a component of a composition from what it was to what it would be.
/// None: it may. `signers`: who signed each artifact either names, by its digest.
///
/// It is judged by what differs. Of its own component a team says which version runs, for whom,
/// what runs beside it and how it is configured. What must hold for it to be used, where it may
/// be embedded, which systems outside it reaches and with which secrets is what the operator says.
pub fn not_theirs(key: &str, was: Option<&EntrySpec>, now: Option<&EntrySpec>, signers: &BTreeMap<String, Option<String>>) -> Option<String> {
    let mine = |a: &ArtifactRef| signers.get(&a.digest).and_then(|s| s.as_deref()) == Some(key);
    let another = |a: &ArtifactRef| (!mine(a)).then(|| format!("{}@{} is not signed by this team", a.name, a.version));
    let bare = |spec: Option<&EntrySpec>| spec.map(|s| EntrySpec { web: None, ..s.clone() });
    if bare(was) != bare(now) {
        if let Some(why) = was.iter().chain(now.iter()).find_map(|s| another(&s.artifact)) {
            return Some(why);
        }
        let changed = now.iter().flat_map(|n| &n.variants).filter(|(name, v)| was.and_then(|w| w.variants.get(*name)) != Some(v));
        if let Some(why) = changed.map(|(_, v)| &v.artifact).find_map(another) {
            return Some(why);
        }
    }
    let web = |spec: Option<&EntrySpec>| spec.and_then(|s| s.web.clone());
    if web(was) != web(now) {
        // Where there were none, whose addresses they are for says whether there may be some.
        let before = web(was).or_else(|| was.map(|w| w.artifact.clone()));
        if let Some(why) = before.iter().chain(web(now).iter()).find_map(another) {
            return Some(why);
        }
    }
    // Taken away and added again, it would be without what the operator said of it.
    if was.is_some_and(|w| !w.when.is_empty() || w.embed.is_some() || w.limits.is_some()) && now.is_none() {
        return Some("an operator has said here what must hold for this component, where it is embedded or what it may take: so removing it is an operator's too".into());
    }
    let now = now?;
    if let Some(was) = was {
        if was.when != now.when || was.embed != now.embed {
            return Some("what must hold for this component, and where it is embedded, is for an operator to say here: a team says it in the manifest".into());
        }
    }
    if was.and_then(|w| w.limits) != now.limits {
        return Some("how much of the machine a component may take is for an operator to say".into());
    }
    let had: BTreeSet<String> = was.iter().flat_map(|w| std::iter::once(&w.config).chain(w.variants.values().map(|v| &v.config))).flat_map(reaches).collect();
    let more = std::iter::once(&now.config).chain(now.variants.values().map(|v| &v.config)).flat_map(reaches).find(|r| !had.contains(r))?;
    Some(format!("this would give the component {}, which it does not have: that is for an operator to say", more.split('\n').next().unwrap_or("")))
}

/// What a component would let another one reach that it installs, and may not reach itself, by the configuration of each. None: nothing. Which secrets and
/// systems outside there are for a component is for the composition to say, and what a component installs is no way around that.
pub fn beyond(own: &Json, given: &Json) -> Option<String> {
    let had = reaches(own);
    let more = reaches(given).into_iter().find(|r| !had.contains(r))?;
    Some(format!("it gives a component that it installs {}, which it was not given itself: that is for the composition to say", more.split('\n').next().unwrap_or("")))
}

/// What a configuration lets a component reach: the secrets it names, and the systems outside,
/// each with all that is said of it.
fn reaches(config: &Json) -> Vec<String> {
    let mut secrets = Vec::new();
    crate::registry::secrets(config, &mut secrets);
    let outside = match &config["outside"] {
        Json::Null => vec![],
        Json::Object(all) => all.iter().map(|(name, to)| format!("the system \"{name}\" as it is said here\n{}", stable(to))).collect(),
        odd => vec![format!("systems outside\n{odd}")],
    };
    secrets.into_iter().map(|name| format!("the secret \"{name}\"")).chain(outside).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Key;
    use crate::tools::b64url;
    use serde_json::json;

    const NOW: u64 = 1_800_000_000_000;

    /// What `appd` sends (framework/cli/src/ask.rs), made here.
    fn ask(key: &Key, method: &str, path: &str, query: &str, body: &str, change: impl Fn(&mut Managing)) -> Managing {
        let digest = format!("sha-256=:{}:", sign::b64(&sign::sha256(body.as_bytes())));
        let mut asked = Managing { method: method.into(), scheme: "http".into(), authority: "Host:8786".into(), path: path.into(), query: query.into(), headers: BTreeMap::from([("content-digest".into(), digest)]), body: !body.is_empty() };
        let list = List {
            items: ["@method", "@authority", "@path", "@query", "content-digest"].map(String::from).to_vec(),
            params: vec![("created".into(), Item::Number((NOW / 1000) as i64)), ("keyid".into(), Item::Text(key.public())), ("nonce".into(), Item::Text("0123456789abcdef".into())), ("tag".into(), Item::Text(TAG.into()))],
        };
        let signature = key.sign(&base(&asked, &list).unwrap());
        asked.headers.insert("signature-input".into(), format!("sig={}", list.written()));
        asked.headers.insert("signature".into(), format!("sig=:{signature}:"));
        change(&mut asked);
        asked
    }
    fn code(known: Known) -> String {
        match known {
            Known::Manager { manager } => format!("ok {}", manager.who),
            Known::Stranger => "stranger".into(),
            Known::Refused { code, .. } => code,
        }
    }
    fn operator() -> (Key, String) {
        let key = Key::from_seed([1; 32]);
        let said = format!("night={}", key.public());
        (key, said)
    }

    /// Appendix B.2.6 of RFC 9421: a request somebody else signed, with their words for it.
    #[test]
    fn it_reads_what_the_standard_signs() {
        let header = |name: &str, value: &str| (name.to_string(), value.to_string());
        let asked = Managing {
            method: "POST".into(), scheme: "https".into(), authority: "example.com".into(), path: "/foo".into(), query: "param=Value&Pet=dog".into(), body: true,
            headers: BTreeMap::from([header("date", "Tue, 20 Apr 2021 02:07:55 GMT"), header("content-type", "application/json"), header("content-length", "18")]),
        };
        let mut said = Fields::read(r#"sig-b26=("date" "@method" "@path" "@authority" "content-type" "content-length");created=1618884473;keyid="test-key-ed25519""#);
        assert_eq!(said.key().as_deref(), Some("sig-b26"));
        assert!(said.after('='));
        let list = said.list().unwrap();
        said.next();
        assert!(said.over());
        let base = base(&asked, &list).unwrap();
        assert!(base.ends_with(r#""@signature-params": ("date" "@method" "@path" "@authority" "content-type" "content-length");created=1618884473;keyid="test-key-ed25519""#));
        assert!(sign::verify("JrQLj5P/89iXES9+vFgrIy29clF9CC/oPPsw3c5D0bs=", &base, "wqcAqbmYJ2ji2glfAMaRy4gruYYnx2nEFN2HN6jrnDnQCK1u02Gb04v9EDgwUPiu4A0w6vuQv5lIp5WPpBKRCw=="));
    }

    #[test]
    fn nobody_manages_a_host_that_was_given_no_key() {
        let (key, said) = operator();
        let asked = ask(&key, "GET", "/_admin/artifacts", "", "", |_| {});
        assert_eq!(code(known(&asked, "", &Operators::default(), None, NOW)), "LOCKED");
        assert_eq!(code(known(&asked, " ,", &Operators::default(), None, NOW)), "LOCKED");
        // One that cannot be read locks it, and is not passed over.
        assert_eq!(code(known(&asked, &format!("{said},day=nonsense"), &Operators::default(), None, NOW)), "LOCKED");
        assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW)), "ok night");
        assert_eq!(code(known(&Managing::default(), &said, &Operators::default(), None, NOW)), "NOT_SIGNED");
    }

    #[test]
    fn a_signature_is_for_one_request_and_a_minute() {
        let (key, said) = operator();
        let judge = |change: &dyn Fn(&mut Managing)| code(known(&ask(&key, "PUT", "/_admin/apps/a/composition", "x=1", "{}", change), &said, &Operators::default(), None, NOW));
        assert_eq!(judge(&|_| {}), "ok night");
        assert_eq!(judge(&|a| a.method = "POST".into()), "BAD_SIGNATURE");
        assert_eq!(judge(&|a| a.path = "/_admin/apps/b/composition".into()), "BAD_SIGNATURE");
        assert_eq!(judge(&|a| a.query = "x=2".into()), "BAD_SIGNATURE");
        assert_eq!(judge(&|a| a.authority = "elsewhere:8786".into()), "BAD_SIGNATURE");
        assert_eq!(judge(&|a| { a.headers.insert("content-digest".into(), "sha-256=:AAAA:".into()); }), "BAD_SIGNATURE");
        let asked = ask(&key, "GET", "/_admin/key", "", "", |_| {});
        assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW + 59_000)), "ok night");
        assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW + 61_000)), "STALE");
        assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW - 61_000)), "STALE");
    }

    /// What is asked but not signed could be put there by anybody on the way.
    #[test]
    fn a_signature_covers_all_that_is_asked() {
        let (key, said) = operator();
        let judge = |items: &[&str], params: &[(&str, Item)], method: &str, query: &str, body: bool| {
            let mut asked = Managing { method: method.into(), scheme: "http".into(), authority: "h".into(), path: "/_admin/key".into(), query: query.into(), headers: BTreeMap::from([("content-digest".into(), format!("sha-256=:{}:", sign::b64(&[0; 32])))]), body };
            let mut all = vec![("created".to_string(), Item::Number((NOW / 1000) as i64)), ("keyid".to_string(), Item::Text(key.public()))];
            all.extend(params.iter().map(|(name, value)| (name.to_string(), value.clone())));
            let list = List { items: items.iter().map(|i| i.to_string()).collect(), params: all };
            asked.headers.insert("signature-input".into(), format!("a=(\"@method\");created=1, b={}", list.written()));
            asked.headers.insert("signature".into(), format!("b=:{}:", key.sign(&base(&asked, &list).unwrap_or_default())));
            code(known(&asked, &said, &Operators::default(), None, NOW))
        };
        let tag = ("tag", Item::Text(TAG.into()));
        let nonce = ("nonce", Item::Text("0123456789abcdef".into()));
        assert_eq!(judge(&["@method", "@authority", "@path"], &[tag.clone()], "GET", "", false), "ok night");
        assert_eq!(judge(&["@target-uri", "@method"], &[tag.clone()], "GET", "a=b", false), "ok night");
        assert_eq!(judge(&["@method", "@authority", "@path"], &[], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path"], &[tag.clone()], "GET", "a=b", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@authority", "@path"], &[tag.clone()], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@path"], &[tag.clone()], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path"], &[tag.clone(), nonce.clone()], "PUT", "", true), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path", "content-digest"], &[tag.clone()], "PUT", "", true), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path", "content-digest"], &[tag.clone(), nonce.clone()], "PUT", "", true), "ok night");
        assert_eq!(judge(&["@method", "@method", "@authority", "@path"], &[tag.clone()], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path", "x-absent"], &[tag.clone()], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path"], &[tag.clone(), ("alg", Item::Text("hmac-sha256".into()))], "GET", "", false), "BAD_SIGNATURE");
        assert_eq!(judge(&["@method", "@authority", "@path"], &[tag, ("expires", Item::Number((NOW / 1000) as i64))], "GET", "", false), "STALE");
    }

    #[test]
    fn what_is_not_written_as_it_should_be_is_no_signature() {
        let (key, said) = operator();
        for odd in ["", "sig", "sig=", "sig=()", "sig=(@method)", "sig=(\"@method\";sf)", "sig=(\"@method\"", "sig=(\"a\"),", "sig=(\"a\")x", "=(\"a\")", "sig=(\"a\");created=\"1", "sig=(\"a\");created=1;created=2", "\u{1F600}"] {
            let asked = ask(&key, "GET", "/_admin/key", "", "", |a| { a.headers.insert("signature-input".into(), odd.into()); });
            assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW)), "BAD_SIGNATURE", "{odd}");
        }
    }

    fn made(key: &Key, head: Json, says: Json) -> Managing {
        let url = |value: &Json| b64url(value.to_string().as_bytes());
        let what = format!("{}.{}", url(&head), url(&says));
        let signature = b64url(&sign::unb64(&key.sign(&what)).unwrap());
        Managing { method: "GET".into(), headers: BTreeMap::from([("authorization".into(), format!("Bearer {what}.{signature}"))]), ..Default::default() }
    }

    #[test]
    fn a_token_is_made_with_a_key_and_lasts_an_hour_at_most() {
        let (key, said) = operator();
        let now = NOW / 1000;
        let head = json!({ "alg": "EdDSA", "typ": TOKEN, "kid": key.public() });
        let judge = |head: Json, says: Json| code(known(&made(&key, head, says), &said, &Operators::default(), None, NOW));
        assert_eq!(judge(head.clone(), json!({ "iat": now - 10, "exp": now + 3590 })), "ok night");
        assert_eq!(judge(head.clone(), json!({ "iat": now - 10, "exp": now + 3591 })), "BAD_TOKEN");
        assert_eq!(judge(head.clone(), json!({ "iat": now + 600, "exp": now + 700 })), "BAD_TOKEN");
        assert_eq!(judge(head.clone(), json!({ "iat": now - 10, "exp": now })), "STALE");
        assert_eq!(judge(head.clone(), json!({ "iat": now, "exp": now + 60, "scope": "apps/a" })), "BAD_TOKEN");
        assert_eq!(judge(json!({ "alg": "none", "typ": TOKEN, "kid": key.public() }), json!({ "iat": now, "exp": now + 60 })), "BAD_TOKEN");
        assert_eq!(judge(json!({ "alg": "EdDSA", "typ": "JWT", "kid": key.public() }), json!({ "iat": now, "exp": now + 60 })), "BAD_TOKEN");
        // Somebody else's, which says it is the operator's.
        assert_eq!(code(known(&made(&Key::from_seed([2; 32]), head, json!({ "iat": now, "exp": now + 60 })), &said, &Operators::default(), None, NOW)), "BAD_TOKEN");
    }

    #[test]
    fn a_token_may_do_less_than_its_key() {
        let manager = Manager { who: "night".into(), key: "k".into(), team: None, look: true, app: Some("shop".into()), nonce: None, digest: None };
        let path = |p: &str| p.split('/').map(String::from).collect::<Vec<_>>();
        assert_eq!(may_not(&manager, "GET", &path("apps/shop"), ""), None);
        assert!(may_not(&manager, "PUT", &path("apps/shop/composition"), "").is_some());
        assert!(may_not(&manager, "GET", &path("apps/shop2"), "").is_some());
        assert!(may_not(&manager, "GET", &path("artifacts"), "").is_some());
    }

    /// Whoever got hold of a token has it for an hour, and makes nobody an operator with it.
    #[test]
    fn who_the_operators_are_is_changed_with_a_signature_only() {
        let manager = |nonce: Option<&str>, team: Option<Vec<String>>| Manager { who: "night".into(), key: "k".into(), team, look: false, app: None, nonce: nonce.map(String::from), digest: None };
        let may = |manager: Manager, method: &str, path: &str| may_not(&manager, method, &path.split('/').map(String::from).collect::<Vec<_>>(), "").is_none();
        for (method, path) in [("PUT", "operators/robin"), ("DELETE", "operators/robin"), ("POST", "operators")] {
            assert!(may(manager(Some("n"), None), method, path) && !may(manager(None, None), method, path) && !may(manager(Some("n"), Some(vec!["shop".into()])), method, path), "{method} {path}");
        }
        assert!(may(manager(None, None), "GET", "operators") && !may(manager(None, Some(vec!["shop".into()])), "GET", "operators"));
        // Anything else a token may do as ever.
        assert!(may(manager(None, None), "PUT", "secrets/a"));
    }

    fn named(all: &AllOperators) -> Vec<&str> {
        all.operators.iter().map(|one| one.name.as_str()).collect()
    }

    #[test]
    fn an_operator_says_who_else_is_one_while_the_host_runs() {
        let (ada, robin, eve) = (Key::from_seed([11; 32]), Key::from_seed([12; 32]), Key::from_seed([13; 32]));
        let started = format!("ada={},eve={}", ada.public(), eve.public());
        let add = |name: &str, key: &Key| Change::Add { name: name.into(), key: key.public() };
        let remove = |name: &str| Change::Remove { name: name.into() };
        let does = |had: &Operators, by: &Key, what: &Change| change(&started, had, &by.public(), what, NOW).map_err(|no| no.code);
        let judge = |changed: &Operators, key: &Key| code(known(&ask(key, "GET", "/_admin/key", "", "", |_| {}), &started, changed, Some(&[]), NOW));

        let none = Operators::default();
        assert_eq!((judge(&none, &ada), judge(&none, &robin)), ("ok ada".into(), "UNKNOWN_KEY".into()));
        // Nobody adds themselves.
        assert_eq!(does(&none, &robin, &add("robin", &robin)).unwrap_err(), "FORBIDDEN");
        let done = does(&none, &eve, &add("robin", &robin)).unwrap();
        let with = done.keep.unwrap();
        assert_eq!((done.did.as_str(), judge(&with, &robin)), ("add robin", "ok robin".into()));
        assert_eq!(does(&with, &ada, &add("robin", &robin)).unwrap().keep, None, "it is so already");
        assert_eq!(does(&with, &ada, &add("robin", &Key::from_seed([14; 32]))).unwrap_err(), "EXISTS");
        assert_eq!(does(&with, &ada, &add("day", &robin)).unwrap_err(), "EXISTS");
        for (name, key) in [("", robin.public()), ("a b", robin.public()), ("a=b", robin.public()), ("a/b", robin.public()), ("day", "day".into()), ("day", sign::b64(&[0; 32]))] {
            assert_eq!(does(&with, &ada, &Change::Add { name: name.into(), key }).unwrap_err(), "BAD_OPERATOR", "{name}");
        }

        // The key was in somebody else's hands: whom they had added is said.
        let done = does(&with, &ada, &remove("eve")).unwrap();
        assert_eq!((done.did.as_str(), done.theirs.as_slice()), ("remove eve", ["robin".to_string()].as_slice()));
        let without = done.keep.unwrap();
        assert_eq!((judge(&without, &eve), judge(&without, &robin), judge(&without, &ada)), ("REMOVED_KEY".into(), "ok robin".into(), "ok ada".into()));
        let all = operators_are(&started, &without);
        assert_eq!((named(&all), all.removed[0].name.as_str(), all.last.as_deref()), (vec!["ada", "robin"], "eve", Some("remove eve")));
        // What she still asks comes to nothing, and what she sent before that and is done after it does too.
        assert_eq!(does(&without, &eve, &add("eve-2", &Key::from_seed([15; 32]))).unwrap_err(), "FORBIDDEN");
        assert_eq!(does(&without, &ada, &remove("eve")).unwrap_err(), "NOT_FOUND");

        // Taken back, once.
        let back = does(&without, &robin, &Change::Back).unwrap();
        assert_eq!((back.did.as_str(), judge(back.keep.as_ref().unwrap(), &eve)), ("not remove eve", "ok eve".into()));
        assert_eq!(does(back.keep.as_ref().unwrap(), &robin, &Change::Back).unwrap_err(), "NOTHING_BEFORE");
        assert_eq!(does(&none, &ada, &Change::Back).unwrap_err(), "NOTHING_BEFORE");
        // She was added again by whoever knows better.
        assert_eq!(judge(does(&without, &ada, &add("eve", &eve)).unwrap().keep.as_ref().unwrap(), &eve), "ok eve");
    }

    #[test]
    fn there_is_always_an_operator_left_and_whoever_was_locked_out_starts_it_with_a_new_key() {
        let (ada, robin, new) = (Key::from_seed([11; 32]), Key::from_seed([12; 32]), Key::from_seed([13; 32]));
        let (one, both) = (format!("ada={}", ada.public()), format!("ada={},robin={}", ada.public(), robin.public()));
        let remove = |started: &str, had: &Operators, by: &Key, name: &str| change(started, had, &by.public(), &Change::Remove { name: name.into() }, NOW);
        assert_eq!(remove(&one, &Operators::default(), &ada, "ada").unwrap_err().code, "LAST_OPERATOR");
        assert_eq!(remove(&both, &Operators::default(), &ada, "ada").unwrap_err().code, "OWN_KEY");
        // Two remove each other: whoever comes second is none any more.
        let first = remove(&both, &Operators::default(), &ada, "robin").unwrap().keep.unwrap();
        assert_eq!(remove(&both, &first, &robin, "ada").unwrap_err().code, "FORBIDDEN");
        // Nor is a change taken back with which whoever asks would go.
        let with = change(&one, &Operators::default(), &ada.public(), &Change::Add { name: "robin".into(), key: robin.public() }, NOW).unwrap().keep.unwrap();
        assert_eq!(change(&one, &with, &robin.public(), &Change::Back, NOW).unwrap_err().code, "OWN_KEY");

        // It is started with others: who was removed is out though they are named, and a key that was not seen before counts.
        let judge = |started: &str, key: &Key| code(known(&ask(key, "GET", "/_admin/key", "", "", |_| {}), started, &first, Some(&[]), NOW));
        let named = |key: &Key| format!("somebody={}", key.public());
        assert_eq!((judge(&named(&robin), &robin), judge(&named(&new), &new), judge(&named(&new), &robin)), ("LOCKED".into(), "ok somebody".into(), "REMOVED_KEY".into()));
    }

    /// Whatever is asked, by whomever and in whichever order: there is an operator, and it is whoever changed something last. Who was
    /// removed is out, on every server, until somebody who is one says otherwise.
    #[test]
    fn however_they_add_and_remove_each_other_one_who_has_a_key_is_left() {
        let keys: Vec<Key> = (20..26).map(|n| Key::from_seed([n; 32])).collect();
        let name = |n: usize| format!("op-{n}");
        let started = |those: std::ops::Range<usize>| those.map(|n| format!("{}={}", name(n), keys[n].public())).collect::<Vec<_>>().join(",");
        let mut dice = 7u64;
        let mut roll = |n: usize| { dice = dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (dice >> 33) as usize % n };
        let (mut done, mut backs) = (0, 0);
        for _ in 0..400 {
            let (here, there) = (started(0..1 + roll(4)), started(0..4));
            let mut had = Operators::default();
            for _ in 0..30 {
                let (by, whom) = (&keys[roll(keys.len())], roll(keys.len()));
                let what = match roll(5) { 0 => Change::Back, 1 | 2 => Change::Remove { name: name(whom) }, _ => Change::Add { name: name(whom), key: keys[whom].public() } };
                let is = |changed: &Operators, server: &str, key: &str| operators_are(server, changed).operators.iter().any(|one| one.key == key);
                let was = is(&had, &here, &by.public());
                match change(&here, &had, &by.public(), &what, NOW) {
                    Ok(Changed { keep: Some(next), .. }) => {
                        assert!(was && is(&next, &here, &by.public()), "{what:?}");
                        if let Change::Remove { .. } = what { assert!(!is(&next, &here, &keys[whom].public()) && !is(&next, &there, &keys[whom].public())); }
                        if let Change::Add { .. } = what { assert!(is(&next, &here, &keys[whom].public()) && is(&next, &there, &keys[whom].public())); }
                        if what == Change::Back {
                            let before = had.before.as_ref().unwrap();
                            assert_eq!((&next.added, &next.removed), (&before.added, &before.removed));
                            backs += 1;
                        }
                        done += 1;
                        had = next;
                    }
                    Ok(_) => assert!(was),
                    Err(no) => assert!(was || no.code == "FORBIDDEN"),
                }
                assert!(!operators_are(&here, &had).operators.is_empty());
            }
        }
        assert!(done > 1_000 && backs > 100, "{done} {backs}");
    }

    #[test]
    fn a_teams_key_is_for_the_applications_that_trust_it() {
        let (_, said) = operator();
        let team = Key::from_seed([3; 32]);
        let asked = ask(&team, "GET", "/_admin/apps/shop", "", "", |_| {});
        let teams = [TeamKey { app: "shop".into(), team: "cart".into(), key: team.public() }];
        assert_eq!(code(known(&asked, &said, &Operators::default(), None, NOW)), "stranger");
        assert_eq!(code(known(&asked, &said, &Operators::default(), Some(&[]), NOW)), "UNKNOWN_KEY");
        let Known::Manager { manager } = known(&asked, &said, &Operators::default(), Some(&teams), NOW) else { panic!() };
        assert_eq!((manager.who.as_str(), manager.team.as_deref()), ("cart", Some(&["shop".to_string()][..])));
        let may = |method: &str, path: &str, query: &str| may_not(&manager, method, &path.split('/').map(String::from).collect::<Vec<_>>(), query).is_none();
        for (method, path) in [("GET", "artifacts"), ("PUT", "artifacts/cart/1.0.0"), ("GET", "apps/shop"), ("GET", "apps/shop/wiring"), ("POST", "apps/shop/scopes/main/components"), ("PATCH", "apps/shop/scopes/main/components/cart"), ("PUT", "apps/shop/scopes/main/components/cart/variants/next"), ("POST", "apps/shop/scopes/main/components/cart/variants/next/promote"), ("DELETE", "apps/shop/scopes/main/components/cart"), ("GET", "apps/shop/claims"), ("POST", "apps/shop/claims/c1/again")] {
            assert!(may(method, path, ""), "{method} {path}");
        }
        for (method, path) in [("PUT", "apps/shop/composition"), ("PUT", "apps/shop/trust"), ("PUT", "apps/shop/scopes/main"), ("PUT", "apps/shop/nodes/n"), ("PUT", "apps/shop/steerers/s"), ("POST", "apps/shop/claims/c1/settle"), ("POST", "apps/other/claims/c1/again"), ("POST", "apps/shop/faults"), ("PUT", "secrets/a"), ("GET", "asked"), ("POST", "ready"), ("GET", "apps/other"), ("POST", "apps/other/scopes/main/components"), ("GET", "equivalence")] {
            assert!(!may(method, path, ""), "{method} {path}");
        }
        for query in ["force=true", "%66orce=true", "x=1&force=true", "stop=loans"] {
            assert!(!may("DELETE", "apps/shop/scopes/main/components/cart", query), "{query}");
            assert!(may("PATCH", "apps/shop/scopes/main/components/cart", query), "{query}");
        }
    }

    #[test]
    fn a_team_has_a_claim_carried_out_again_where_its_own_component_said_no_or_broke() {
        for state in ["refused", "failed"] {
            assert_eq!(not_their_claim("me", state, Some("me")), None);
            // Another team's, one that nobody signed, or one that nothing serves any more.
            for signer in [Some("you"), None] {
                assert!(not_their_claim("me", state, signer).is_some(), "{state} {signer:?}");
            }
        }
        assert!(not_their_claim("me", "held", Some("me")).is_some());
    }

    #[test]
    fn a_name_is_whoevers_released_it_last() {
        assert_eq!(may_not_publish("me", "cart", Some("me"), None), None);
        assert_eq!(may_not_publish("me", "cart", Some("me"), Some(Some("me"))), None);
        assert!(may_not_publish("me", "cart", Some("me"), Some(Some("you"))).is_some());
        assert!(may_not_publish("me", "cart", Some("me"), Some(None)).is_some());
        assert!(may_not_publish("me", "cart", None, None).is_some());
        assert!(may_not_publish("me", "cart", Some("you"), None).is_some());
    }

    #[test]
    fn a_team_changes_what_it_signed_and_reaches_no_further() {
        let spec = |artifact: &str, more: Json| -> EntrySpec {
            let mut said = json!({ "artifact": { "name": artifact, "version": "1.0.0", "digest": artifact }, "manifest": { "name": artifact, "version": "1.0.0" } });
            said.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            serde_json::from_value(said).unwrap()
        };
        let web = |name: &str| json!({ "name": name, "version": "1.0.0", "digest": name });
        let signers = BTreeMap::from([("cart", Some("me")), ("cart2", Some("me")), ("pages", Some("me")), ("pages2", Some("me")), ("pay", Some("you")), ("loose", None)].map(|(d, s)| (d.to_string(), s.map(String::from))));
        let may = |was: Option<EntrySpec>, now: Option<EntrySpec>| not_theirs("me", was.as_ref(), now.as_ref(), &signers).is_none();
        let plain = |artifact: &str| spec(artifact, json!({}));
        assert!(may(None, Some(plain("cart"))));
        assert!(!may(None, Some(plain("pay"))));
        assert!(!may(None, Some(plain("loose"))));
        assert!(may(Some(plain("cart")), Some(plain("cart2"))));
        assert!(may(Some(plain("cart")), None));
        assert!(!may(Some(plain("pay")), Some(plain("cart"))));
        assert!(!may(Some(plain("cart")), Some(plain("pay"))));
        assert!(!may(Some(plain("pay")), None));
        // What runs beside it, for whom, and how it is configured.
        let beside = |artifact: &str| spec("cart", json!({ "variants": { "next": { "artifact": { "name": artifact, "version": "2.0.0", "digest": artifact }, "manifest": { "name": artifact, "version": "2.0.0" }, "config": null, "audience": { "percent": 5, "subjects": [] } } } }));
        assert!(may(Some(plain("cart")), Some(beside("cart2"))));
        assert!(!may(Some(plain("cart")), Some(beside("pay"))));
        assert!(may(Some(plain("cart")), Some(spec("cart", json!({ "config": { "label": "Sale" }, "audience": { "percent": 5, "subjects": [] } })))));
        // The pages of another team's component are whoever's they were.
        assert!(may(Some(spec("pay", json!({ "web": web("pages") }))), Some(spec("pay", json!({ "web": web("pages2") })))));
        assert!(!may(Some(plain("pay")), Some(spec("pay", json!({ "web": web("pages") })))));
        assert!(!may(Some(spec("pay", json!({ "web": web("pay") }))), Some(spec("pay", json!({ "web": web("pages") })))));
        // What the operator said of it stays.
        assert!(!may(Some(spec("cart", json!({ "when": ["is-admin"] }))), Some(plain("cart2"))));
        assert!(!may(Some(spec("cart", json!({ "embed": false }))), Some(plain("cart2"))));
        assert!(!may(Some(spec("cart", json!({ "embed": false }))), None));
        assert!(!may(Some(plain("cart")), Some(spec("cart2", json!({ "limits": { "steps": 9000 } })))));
        assert!(may(Some(spec("cart", json!({ "embed": false }))), Some(spec("cart2", json!({ "embed": false })))));
        // Neither a secret nor a system outside that it had not.
        let bank = json!({ "config": { "outside": { "bank": { "url": "https://bank", "key": { "$secret": "bank/key" } } } } });
        assert!(may(Some(spec("cart", bank.clone())), Some(spec("cart2", bank.clone()))));
        assert!(may(Some(spec("cart", bank.clone())), Some(plain("cart2"))));
        assert!(!may(Some(plain("cart")), Some(spec("cart2", bank.clone()))));
        assert!(!may(None, Some(spec("cart", bank.clone()))));
        assert!(!may(Some(spec("cart", bank.clone())), Some(spec("cart", json!({ "config": { "outside": { "bank": { "url": "https://elsewhere", "key": { "$secret": "bank/key" } } } } })))));
        assert!(!may(Some(spec("cart", bank)), Some(spec("cart", json!({ "config": { "note": { "$secret": "other" } } })))));
        // Nor does it have a system told a password in another way.
        let log = |says: &str| spec("cart", json!({ "config": { "outside": { "log": { "tcp": "log:1", "tls": true, "password": { "$secret": "log/key" }, "says": [says] } } } }));
        assert_eq!((may(Some(log("{password}\n")), Some(log("{password}\n"))), may(Some(log("{password}\n")), Some(log("a note: {password}")))), (true, false));
    }

    #[test]
    fn a_component_gives_what_it_installs_no_secret_and_no_system_that_it_was_not_given() {
        let secret = |name: &str| json!({ "$secret": name });
        let own = json!({ "key": secret("books/key"), "outside": { "log": { "tcp": "log:1", "password": secret("log/reader") } } });
        for given in [Json::Null, json!({ "label": "Sale" }), json!({ "sign": secret("books/key") }), json!({ "sign": secret("log/reader") }), own.clone()] {
            assert_eq!(beyond(&own, &given), None, "{given}");
        }
        let elsewhere = json!({ "tcp": "elsewhere:1", "password": secret("log/reader") });
        for (given, what) in [
            (json!({ "sign": secret("other/key") }), "the secret \"other/key\""), (json!({ "deep": [{ "in": secret("other/key") }] }), "the secret \"other/key\""),
            (json!({ "outside": { "log": elsewhere } }), "the system \"log\""), (json!({ "outside": { "bank": { "url": "https://bank", "key": "made-up" } } }), "the system \"bank\""), (json!({ "outside": ["log"] }), "systems outside"),
        ] {
            // (It says what, and nothing that stands there.)
            let why = beyond(&own, &given).unwrap_or_default();
            assert!(why.contains(what) && !["elsewhere:1", "https://bank", "made-up"].iter().any(|said| why.contains(said)), "{given}: {why}");
        }
        assert!(beyond(&Json::Null, &json!({ "sign": secret("books/key") })).is_some());
        // How a system is told a password is part of what is said of it (ADR 152).
        let says = |says: &str| json!({ "outside": { "log": { "tcp": "log:1", "tls": true, "user": "reader", "password": secret("log/reader"), "says": [says] } } });
        assert_eq!((beyond(&says("{password}\n"), &says("{password}\n")), beyond(&says("{password}\n"), &says("a note: {password}")).is_some()), (None, true));
    }
}
