//! Data model of the composition engine. Everything here is plain JSON, so the whole state can
//! be persisted after every step and reloaded after a crash.
//!
//! Vocabulary follows "A Programming Paradigm for Spatiotemporal Composability"
//! (arXiv:2608.25512): a *component* is a triple (requires d, provides p, effect function e);
//! a *fiber* is one instantiation of a component; an *episode* is one activation of a fiber.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use ts_rs::TS;

pub type Json = Value;
/// A committed or target view: requirement key -> provider fiber id.
pub type View = BTreeMap<String, String>;

fn one() -> u32 {
    1
}

/// How much of the machine a component may take for one request, where its composition says
/// something else than a host does by itself (framework/core/src/limits.rs). Left out: what the host does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// How long it may compute, in millions of steps. A step is about one instruction of its compiled code, such as adding two
    /// numbers: 2,000 million of them take about a tenth of a second. What it waits for is not counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub steps: Option<u32>,
    /// How much memory an instance of it may have, in megabytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub memory: Option<u32>,
}

impl Limits {
    /// What a component may take that its composition says nothing of. About a tenth of a second.
    /// Hardly anything takes a fortieth of it. Checking a password as slowly as OWASP asks for takes
    /// 12,100 million: what does that is given more in the composition.
    pub const STEPS: u32 = 2_000;
    pub const MEMORY: u32 = 64;
    /// The most a composition may say. (One that has more than `STEPS` is put aside now and then, and the others go first.)
    pub const MOST_STEPS: u32 = 100_000;
    pub const MOST_MEMORY: u32 = 512;
}

/// What a component may take for one request: what its composition says, or else what a host does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub struct Share {
    /// In millions.
    pub steps: u32,
    /// In megabytes.
    pub memory: u32,
}
impl From<Option<Limits>> for Share {
    fn from(said: Option<Limits>) -> Self {
        let said = said.unwrap_or_default();
        Share { steps: said.steps.unwrap_or(Limits::STEPS), memory: said.memory.unwrap_or(Limits::MEMORY) }
    }
}
impl Default for Share {
    fn default() -> Self {
        None.into()
    }
}

/// How many answers that go on may be open at once (framework/core/src/follows.rs), where a composition says
/// something else than a host does by itself. Whoever asks for one more is refused, and nothing that is open ends for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Follows {
    /// For each who asks: 100 where nothing is said. Somebody who is signed in counts as who they are, and
    /// somebody who is not by the address they ask from, if what stands before appd says it
    /// (`X-Forwarded-For`). Whoever nothing is known of counts only among all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub each: Option<u32>,
    /// For all of them together: 4,000 where nothing is said. The server of a building and a device count
    /// their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub all: Option<u32>,
}
impl Follows {
    /// As many as one connection should have at least, by the standard for HTTP/2 (RFC 9113).
    pub const EACH: u32 = 100;
    /// One takes up to 175 KB of the instance that has it: 700 MB for all of these.
    pub const ALL: u32 = 4_000;
    /// The most a composition may say, of either.
    pub const MOST: u32 = 1_000_000;
}

/// How many answers that go on may be open: what the composition says, or else what a host does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Room {
    pub each: u32,
    pub all: u32,
}
impl From<Option<Follows>> for Room {
    fn from(said: Option<Follows>) -> Self {
        let said = said.unwrap_or_default();
        Room { each: said.each.unwrap_or(Follows::EACH), all: said.all.unwrap_or(Follows::ALL) }
    }
}
impl Default for Room {
    fn default() -> Self {
        None.into()
    }
}

/// Whether something may be: `true`, or `{ "when": [...] }`, and then only while every
/// condition named there holds.
///
/// A condition is a name an application made up ("is-admin", "company-device", "daylight").
/// Whether it holds is answered by a component of the application, which provides a capability
/// of that name: the host asks it, and it says yes or no. The engine gives a condition no
/// meaning. Nobody answers, or the answer fails: it does not hold.
///
/// Once a composition is resolved, what stands here are the conditions' capability keys
/// ("main/cap:is-admin") in place of their names.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(untagged)]
pub enum Allow {
    Plain(bool),
    When { when: Vec<String> },
}

impl Allow {
    /// The conditions that must hold, if it may be at all.
    pub fn conditions(&self) -> Option<&[String]> {
        match self {
            Allow::Plain(true) => Some(&[]),
            Allow::Plain(false) => None,
            Allow::When { when } => Some(when),
        }
    }
    /// The same said as it is written: `true` where there is no condition.
    pub fn of(mut when: Vec<String>) -> Allow {
        when.sort();
        when.dedup();
        if when.is_empty() { Allow::Plain(true) } else { Allow::When { when } }
    }
    pub(crate) fn read(value: &Json) -> Result<Allow, String> {
        const FORM: &str = "it is true, or { \"when\": [\"<condition>\", ...] } naming what must hold";
        match value {
            Json::Bool(yes) => Ok(Allow::Plain(*yes)),
            // Anything else in there would be a limit someone meant and nobody applied.
            Json::Object(map) if map.len() == 1 && map.contains_key("when") => match names(&map["when"]) {
                Some(when) if !when.is_empty() => Ok(Allow::When { when }),
                _ => Err(format!("\"when\" names no condition: {FORM}")),
            },
            other => Err(format!("{other} says nothing about where or when: {FORM}")),
        }
    }
}

fn names(value: &Json) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_string)).collect()
}

impl<'de> Deserialize<'de> for Allow {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Allow, D::Error> {
        Allow::read(&Json::deserialize(from)?).map_err(serde::de::Error::custom)
    }
}

/// Whose own a record is, for a copy that is given to the person it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Own {
    /// The person whose id the entity's id is.
    Subject,
    /// The person the entity's own state names: see [`EntityDecl::owner`].
    Owner,
}

/// Who may hold a copy of a record away from the origin: see [`EntityDecl::copy`].
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(untagged)]
pub enum Copying {
    Own(Own),
    Allow(Allow),
}

impl<'de> Deserialize<'de> for Copying {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Copying, D::Error> {
        match Json::deserialize(from)? {
            Json::String(word) if word == "subject" => Ok(Copying::Own(Own::Subject)),
            Json::String(word) if word == "owner" => Ok(Copying::Own(Own::Owner)),
            other => Allow::read(&other).map(Copying::Allow).map_err(|why| serde::de::Error::custom(format!("{why}; or, for a record that is a person's own, \"subject\" or \"owner\""))),
        }
    }
}

/// What a component artifact declares about itself. Read without running its code.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Manifest {
    /// Its name: lowercase letters, digits, dots and dashes.
    pub name: String,
    /// Its version, as three numbers: "1.0.0". What was published under one never changes. Only a host
    /// that `appd dev` started takes what was saved last under the same number.
    pub version: String,
    /// What it needs of other components: the capability's name -> which versions of it will do
    /// ("^1.0.0"). It waits until all of them are there, and stops when one goes.
    #[serde(default)]
    pub requires: BTreeMap<String, String>,
    /// What it can do without, written as `requires` is. Where a component is installed that offers it, it waits for that one
    /// as for anything it requires. Where none is, it runs all the same: a call is answered with a 404, a list of what was added
    /// there is empty, and what it adds itself is added once somebody offers it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub optional: BTreeMap<String, String>,
    /// What it offers other components: a capability's name -> its version, the entrypoint that
    /// answers for it, and what others may add to it.
    #[serde(default)]
    pub provides: BTreeMap<String, Provided>,
    /// The addresses it answers. A second component of the same scope that says the same address
    /// is refused, before anything of it runs.
    #[serde(default)]
    pub routes: Vec<Route>,
    /// The kinds of record it keeps. Only this component reads and changes them; others ask it.
    #[serde(default)]
    pub entities: BTreeMap<String, EntityDecl>,
    /// The entrypoint that is run once when the component starts, to add to what other components
    /// offer. What it added is taken away again when the component goes.
    pub activate: Option<String>,
    /// `true`: when it is removed it goes on answering until all is finished that it said it still
    /// has to do.
    #[serde(default)]
    pub drain: bool,
    /// What must hold each time this component is used, wherever it runs: the conditions, by
    /// name (see [`Allow`]). Left out: nothing. The component does no checking itself: the host
    /// asks before it runs, and asks again at the origin for what was done at a node.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
    /// Whether this component may be embedded: copied to a device, so that it goes on
    /// answering when the origin cannot be reached. Its team says so. `true`: to any device.
    /// With `when`: only to one those conditions hold for. Left out: it runs at the origin only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub embed: Option<Allow>,
    /// What a node this component is embedded on reads ahead, so that it holds a copy of what
    /// the component will need when the origin cannot be reached: paths of its own routes,
    /// where ":subject" stands for whoever is using the node.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warm: Vec<String>,
    /// The numbers this component hands out in order (the next ticket's, say): name ->
    /// how they are handed out. One counter for each, kept by the host, shared by every
    /// variant of the component.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sequences: BTreeMap<String, Sequence>,
    /// What this component counts: name -> what it is, for people to read ("Notes written").
    /// The host keeps the numbers, by when, by the version that counted, and by which version
    /// of every split component the person who made the request was given.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<String, String>,
    /// What is to be run of this component with nobody asking: entrypoint -> how often ("30s",
    /// "1m", "6h", "1d"). It is for what nobody would come and ask about: that something did
    /// not happen. The host runs it as nobody, once each time, for as long as the component is
    /// installed; times that passed while nothing ran are not made up for. The first time comes within one
    /// interval. When in the interval it is differs from application to application, and stays the same: "1m" does not
    /// mean the full minute, nor "1d" midnight.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub every: BTreeMap<String, Every>,
    /// The entries this component owns among what others add to a capability, where the
    /// operation allows one owner for each id (`exclusive`): capability ->
    /// operation -> ids. A claim is held like a route: a second claimant is refused, whole,
    /// before anything runs. Registering such an entry without claiming it is refused too.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub claims: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

/// How often, as a manifest writes it: "1m", or with what a node does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
pub enum Every {
    Each(String),
    With {
        each: String,
        /// What an enrolled node the component is embedded on does while it cannot reach the
        /// origin. Left out: it runs it too, there. "never": it does not.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        offline: Option<String>,
    },
}

/// The same, read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Wake {
    pub seconds: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offline: Option<String>,
}

impl Every {
    pub fn read(&self) -> Result<Wake, String> {
        let (each, offline) = match self {
            Every::Each(each) => (each, None),
            Every::With { each, offline } => (each, offline.clone()),
        };
        if offline.as_deref().is_some_and(|said| said != "never") {
            return Err("what a node that is cut off does is \"offline\": \"never\", or left out".into());
        }
        match seconds(each).filter(|n| *n <= 86_400) {
            Some(seconds) => Ok(Wake { seconds, offline }),
            None => Err(format!("\"{each}\" is not how often: \"30s\", \"1m\", \"6h\", at most \"1d\"")),
        }
    }
}

/// A length of time as a manifest writes it: "30s", "1m", "6h", "30d".
pub fn seconds(said: &str) -> Option<u32> {
    let by = match said.chars().last()? { 's' => 1, 'm' => 60, 'h' => 3_600, 'd' => 86_400, _ => return None };
    said[..said.len() - 1].parse::<u32>().ok()?.checked_mul(by).filter(|n| *n > 0)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Sequence {
    /// How many numbers an enrolled node is given at a time, to hand out while it cannot reach
    /// the origin. Left out or 0: none, and the component cannot number anything there. Two
    /// places then hand out numbers at once, so numbers no longer say which came first, and a
    /// node that never uses its block leaves a gap.
    #[serde(default)]
    pub lease: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Provided {
    /// The version of what is offered, which need not be the component's own.
    pub version: String,
    /// What the component's code is asked under when another component calls it.
    pub entrypoint: String,
    /// What other components may add to it: a name -> how that is held. Whoever lists what was
    /// added is told of each which component added it, and which release of that component:
    /// where two run side by side, the one that whoever asks is given.
    #[serde(default)]
    pub operations: BTreeMap<String, Operation>,
    /// The contracts this capability implements: contract name -> what that contract asks a
    /// provider to say about itself. A capability's name says which one it is; this says what
    /// kind of thing it is, so that whoever looks for "something people can use" or "something
    /// that offers tools" finds it without knowing its name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub implements: BTreeMap<String, Json>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Route {
    /// The HTTP method: `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, or `QUERY`: it only looks, as `GET` does, and has
    /// a body, for what is too long for an address or is not to be in one.
    pub method: String,
    /// The address under the scope's. A part that begins with a colon stands for anything, and
    /// the code is told what it was: "/loans/:book". `*` at the end stands for all that follows.
    pub path: String,
    /// What the component's code is asked under when a request comes for this address.
    pub entrypoint: String,
    /// Service unless said otherwise: the route stays while the component drains, and is open
    /// to everyone. An offer route goes when the component starts leaving, and is open only to
    /// the audience the component is offered to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub phase: Option<Phase>,
    /// Anyone may ask, signed in or not, even where the scope's identity component lets only
    /// people it knows in: the way to sign in, and the page that asks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub open: Option<bool>,
    /// What a node that cannot reach the origin does with a request for this route. Left out:
    /// it runs the route if the component is embedded on the node, and refuses otherwise. "queue":
    /// it does not run it, and keeps the request to send when the origin is back. "never": it
    /// refuses, even where the component is embedded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offline: Option<String>,
    /// "offline": where this route is run without the origin, it is run only for a person who
    /// is there and agreed to it: their own device showed who they are (the origin's signed
    /// word) and signed its consent to this route, and the request carries that. The origin
    /// checks it again when the request reaches it. Left out: nothing of the kind is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub presented: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct EntityDecl {
    /// The number of the form its state is in. Raise it when a new version of the component writes
    /// something that an older one could not read.
    #[serde(default = "one")]
    pub schema: u32,
    /// Older numbers this version can still read.
    #[serde(default)]
    pub reads: Vec<u32>,
    /// Which device may hold a copy of an entity of this kind. Left out: none. `true`: any
    /// whose own requests reach the entity. With `when`: only one those conditions hold for.
    /// Or, for a record that is a person's own: "subject", a node the operator enrolled and one
    /// of the person whose id the entity's id is; "owner", the first and one of the person the
    /// entity's own state names (see `owner`). A copy that is a person's own is signed by the
    /// origin for their node, so it can show it to someone who cannot ask the origin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub copy: Option<Copying>,
    /// For `copy: "owner"`: where the entity's state names the person it belongs to, as a
    /// state key and a path into its value: "note.author.id".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owner: Option<String>,
    /// Where an entity of this kind may begin while the origin cannot be reached. Left out:
    /// only at the origin, and a node that holds no copy of one says it is not there. `true`:
    /// at any node. With `when`: at one those conditions hold for. A node cannot tell an entity
    /// that was never made from one it was not given, so this is for kinds whose ids are made
    /// where the entity begins (a session, a draft), not ones people look up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub begin: Option<Allow>,
    /// Left out: an entity of this kind has one authority, the origin, and what a node writes
    /// to its copy is a guess until the origin has run the same request. Given: the kind is
    /// settled by merge instead. Every node the operator enrolled writes its own copy, copies
    /// are exchanged in any order between any of them, and all arrive at the same record. It
    /// says, for each key of the entity's state, how two copies of it come together: counter,
    /// fields, last, most, least or union; "*" is every key not named (left out: last). A
    /// merge cannot refuse, so two nodes that cannot reach each other can both lend the last
    /// copy of a book: this is for records where being briefly wrong is better than waiting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge: Option<BTreeMap<String, String>>,
    /// How long an entity of this kind stays after its last change: "10m", "6h", "30d". Then all of
    /// it is deleted, and its copies when the nodes that hold one next ask. Looking at one does not
    /// count. Left out: it stays until the component deletes everything in it. Where versions of the
    /// component that run beside each other do not say the same, the longest holds. Not for a kind
    /// that is settled by merge: a node that is cut off may still be writing to its copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub keep: Option<String>,
    /// What is run after an entity of this kind was changed: an entrypoint of this component, asked by nobody, with
    /// `{ "kind", "id" }`. It is run at least once after every change, whatever breaks down meanwhile, one at a time for each
    /// entity, and again until it succeeds. Changes that come before it begins share one, and what it changes in
    /// the entity itself is followed by none. An enrolled node that is cut off runs it for what was changed there, unless
    /// it is `{ "run": …, "offline": "never" }`; what was changed on somebody's own device is followed by it at the origin, once that
    /// has arrived. Not for a kind that is settled by merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub after: Option<After>,
}

/// What is run after a record was changed, as a manifest writes it: "Advance", or with what a node does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
pub enum After {
    Run(String),
    With {
        run: String,
        /// What an enrolled node the component is embedded on does while it cannot reach the origin. Left
        /// out: it runs it too, there. "never": it does not.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        offline: Option<String>,
    },
}

/// The same, read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Afterwards {
    pub run: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offline: Option<String>,
}

impl After {
    pub fn read(&self) -> Result<Afterwards, String> {
        let (run, offline) = match self {
            After::Run(run) => (run, None),
            After::With { run, offline } => (run, offline.clone()),
        };
        match offline.as_deref() {
            None | Some("never") => Ok(Afterwards { run: run.clone(), offline }),
            Some(_) => Err("what a node that is cut off does is \"offline\": \"never\", or left out".into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Withdrawn as soon as the registrant starts leaving. Seen only by the registrant's audience.
    Offer,
    /// Stays until the registrant has finished leaving, so work in progress can complete,
    /// whoever completes it.
    Service,
}

/// An operation a provider lets consumers perform on its capability while they activate.
/// Each performance adds one entry of its own to the capability's table; the inverse removes it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Operation {
    /// `offer` or `service`; see `phase` of a route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Phase>,
    /// Run the provider's method of the same name to validate and normalise each registration.
    #[serde(default)]
    pub hook: bool,
    /// One owner for each id. Left out: every component's entry is its own, and two may use
    /// the same id. Given: an id is one component's, which claims it in its manifest
    /// (`claims`); its variants share it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclusive: bool,
    /// Entries of this operation refer to entries of another operation of the same capability:
    /// a field of the entry's data -> the operation whose entry of that id it names. Where the
    /// field holds text, the entry waits while no such entry is there: it is kept, it is not
    /// listed to the provider, and the wiring says what it waits for. Where the field holds
    /// anything else, the entry refers to nothing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub refers: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct ArtifactRef {
    pub name: String,
    pub version: String,
    pub digest: String,
}

/// Who a component, or one variant of it, is offered to. A request carries a subject (an
/// account, a session); a subject is in the audience when it is listed, or when a stable hash
/// of it falls inside the share. A request with no subject is in no audience.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Audience {
    /// Share of all subjects, 0 to 100. Raising it keeps everyone who was already inside.
    #[serde(default)]
    pub percent: u32,
    /// Subjects that are always inside.
    #[serde(default)]
    pub subjects: Vec<String>,
}

/// Another version or configuration of a component, running beside it for part of the traffic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct VariantSpec {
    /// Which component, and which version of it.
    pub artifact: ArtifactRef,
    pub manifest: Manifest,
    /// Its own settings, in place of the component's.
    #[serde(default)]
    pub config: Json,
    /// Who gets this variant.
    pub audience: Audience,
}

/// One entry of a declarative composition: "this scope runs this artifact".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct EntrySpec {
    /// Which component, and which version of it.
    pub artifact: ArtifactRef,
    pub manifest: Manifest,
    /// The settings its code is given. A system that it asks is under `outside`, by the name its code has for it: the address (`url`), and
    /// the name of the key it is asked with (`"key": { "$secret": "texts/key" }`), or a list of up to four, which are tried in this order
    /// where the system does not take one. The code is told neither. A system without an address, `"printer": {}`, is asked by a server that
    /// was enrolled to ask it, and has the address in a file of its own.
    ///
    /// Three more things can be said of such a system. `publicKey`, in place of `key`, is a key that anybody may see, written out.
    /// `embed` has devices ask it by themselves while they have no connection: `true`, `{ "when": ["<condition>", ...] }` for those a
    /// condition holds for, or `{ "url": "http://printer.local", "when": [...] }` where they find it at another address. One with a `key` is
    /// asked by no device. `"idempotent": true` says that it does a thing once, however often it is asked with the same
    /// `Idempotency-Key`: so it is asked again where nobody knows whether it was done.
    #[serde(default)]
    pub config: Json,
    /// Offered to these subjects only; to everyone when left out. Changing it restarts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub audience: Option<Audience>,
    /// Variants by name. A request gets the first variant, in name order, whose audience it is
    /// in; otherwise the component itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variants: BTreeMap<String, VariantSpec>,
    /// What must hold besides, in this application, each time this component is used: added to
    /// what its team says (`when` in its manifest), never in place of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
    /// Holds this component back from where its team says it may be embedded
    /// (`embed` in its manifest): `false`, and it runs at the origin only; `{ "when": [...] }`, and
    /// those conditions must hold too. Left out: it is embedded wherever its team says. Changing
    /// it restarts nothing at the origin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub embed: Option<Allow>,
    /// How much of the machine it may take for one request, where that is more or less than
    /// usual. Changing it restarts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limits: Option<Limits>,
    /// The web app a browser is given at this component's addresses: an artifact of its own, made
    /// of files. The component answers what their page then asks for. Changing it restarts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web: Option<ArtifactRef>,
}

/// A composition scope (the paper's realm).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct ScopeSpec {
    /// The scope whose components and imports this one has too. What it says itself goes first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// `true`: it is only there for others to extend, and nothing of it runs.
    #[serde(default, rename = "abstract", skip_serializing_if = "std::ops::Not::not")]
    pub is_abstract: bool,
    /// What it uses of other scopes: the scope's name -> the capabilities that are looked for
    /// there and not here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub imports: BTreeMap<String, Vec<String>>,
    /// Its components: the name each has here -> which it is. `loans: loans@1.0.0` is short for
    /// `loans: { artifact: loans@1.0.0 }`, and `loans: 1.0.0` too, where the two names are the same.
    #[serde(default)]
    pub components: BTreeMap<String, EntrySpec>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Desired {
    #[serde(default)]
    pub scopes: BTreeMap<String, ScopeSpec>,
    /// How many answers that go on may be open, where that is more or less than usual. Changing it
    /// restarts nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub follows: Option<Follows>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Requirement {
    pub name: String,
    pub key: String,
    pub range: String,
    /// See [`Manifest::optional`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Cap,
    Route,
    Entity,
    /// Numbers handed out in order: the next ticket's, say.
    Sequence,
    /// An entry of another component's table that has one owner: see [`Manifest::claims`].
    Claim,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Provision {
    pub kind: Kind,
    pub name: String,
    /// Realm-qualified exclusive key, e.g. "main/cap:search".
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operations: Option<BTreeMap<String, Operation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Vec<u32>>,
    /// For a route: offer or service. Absent means service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Phase>,
    /// For a route: whether anyone may ask, signed in or not. Absent means not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    /// For a route: see [`Route::offline`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offline: Option<String>,
    /// For a route: see [`Route::presented`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presented: Option<String>,
    /// For an entity kind: see [`EntityDecl::copy`]. Its conditions are capability keys here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<Copying>,
    /// For an entity kind: see [`EntityDecl::owner`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// For an entity kind: see [`EntityDecl::begin`]. Its conditions are capability keys here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub begin: Option<Allow>,
    /// For an entity kind: see [`EntityDecl::merge`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge: Option<BTreeMap<String, String>>,
    /// For an entity kind: see [`EntityDecl::keep`]. In seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<u32>,
    /// For an entity kind: see [`EntityDecl::after`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Afterwards>,
    /// For a sequence: see [`Sequence::lease`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease: Option<u32>,
    /// For a capability: see [`Provided::implements`]. Absent means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implements: Option<BTreeMap<String, Json>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Lifecycle {
    Inactive,
    Reloading,
    Active,
    Unloading,
}

/// The outcome of an activation that raised. It is bound to the environment it happened in: the
/// committed view of that episode. The same environment is not tried again; a different one is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    pub message: String,
    pub episode: u64,
    pub reverted: usize,
    pub view: View,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fiber {
    /// A fresh atom per instantiation, e.g. "main/notes#12".
    pub id: String,
    /// Stable identity that survives revision, e.g. "main/notes", "main/notes~next"
    /// for a variant, "main/notes>search" for a child.
    pub entry: String,
    pub scope: String,
    pub name: String,
    /// The fiber that instantiated this one, or none for one the orchestrator inserted.
    pub parent: Option<String>,
    pub artifact: ArtifactRef,
    pub config: Json,
    /// Signature of everything a revision can change; differs => a new fiber is needed.
    pub spec: String,
    pub requires: Vec<Requirement>,
    pub provides: Vec<Provision>,
    /// The keys of the conditions that must hold each time it is used. What a component
    /// installs itself is used under its installer's conditions as well as its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
    /// See [`Manifest::counts`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<String, String>,
    /// See [`Manifest::every`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub every: BTreeMap<String, Wake>,
    pub activate: Option<String>,
    pub drain: bool,
    /// Monotone; once retired a fiber never runs again.
    pub retired: bool,
    pub state: Lifecycle,
    /// The committed view. Present iff installed.
    pub view: Option<View>,
    /// Sequence number of the current episode; doubles as a fencing token.
    pub episode: Option<u64>,
    /// Outcome of a failed activation. Withholds re-entry while the fiber's providers are unchanged.
    pub failure: Option<Failure>,
}

/// A tracked effect: one entry of its own in the table at a capability key. Its inverse deletes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub fiber: String,
    pub episode: u64,
    /// The capability key whose table receives the entry.
    pub key: String,
    /// The provider-defined operation that produced the entry.
    pub op: String,
    /// Entry id local to the registering component.
    pub id: String,
    pub data: Json,
    /// Entrypoint of the registering component the provider may call back for this entry.
    pub handler: Option<String>,
    pub phase: Phase,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// Monotone counter for fiber numbers and episodes.
    pub seq: u64,
    pub desired: Desired,
    pub fibers: BTreeMap<String, Fiber>,
    pub effects: Vec<Effect>,
    /// Business obligations that pin a draining component: family -> obligation ids. They belong
    /// to the component, whichever of its variants took them on.
    pub obligations: BTreeMap<String, Vec<String>>,
    /// Every form that records of a kind were ever stored in: the key of the kind -> the number of the form -> the last version
    /// that stored them so. It is never forgotten, not even when the component is gone: a record stays as it was stored until
    /// somebody changes it, however long that takes. None: written down before the engine kept this (`calculus::stored_so_far`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored: Option<Stored>,
    /// The components that may stop by the edit that is under way, as whoever asks for it named them (`desired::keeps_running`).
    /// None: nobody has to name any. It is of one request, and is not written down.
    #[serde(skip)]
    pub may_stop: Option<Vec<String>>,
}

pub type Stored = BTreeMap<String, BTreeMap<u32, String>>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Step {
    Insert { entry: String },
    Retire { fiber: String },
    Remove { fiber: String },
    Begin { fiber: String },
    Leave { fiber: String },
    Divert { fiber: String },
    Unload { fiber: String },
}

impl Step {
    pub fn name(&self) -> &'static str {
        match self {
            Step::Insert { .. } => "insert",
            Step::Retire { .. } => "retire",
            Step::Remove { .. } => "remove",
            Step::Begin { .. } => "begin",
            Step::Leave { .. } => "leave",
            Step::Divert { .. } => "divert",
            Step::Unload { .. } => "unload",
        }
    }
    /// The fiber or entry the step is about.
    pub fn subject(&self) -> &str {
        match self {
            Step::Insert { entry } => entry,
            Step::Retire { fiber } | Step::Remove { fiber } | Step::Begin { fiber } | Step::Leave { fiber } | Step::Divert { fiber } | Step::Unload { fiber } => fiber,
        }
    }
}

/// What happened, for the journal.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: String,
    pub fiber: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EngineError {
    pub code: String,
    pub message: String,
    pub detail: Json,
}

pub type Res<T> = Result<T, EngineError>;

impl EngineError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        EngineError { code: code.to_string(), message: message.into(), detail: Json::Null }
    }
    pub fn with(code: &str, message: impl Into<String>, detail: Json) -> Self {
        EngineError { code: code.to_string(), message: message.into(), detail }
    }
}

pub fn fail<T>(code: &str, message: impl Into<String>) -> Res<T> {
    Err(EngineError::new(code, message))
}
