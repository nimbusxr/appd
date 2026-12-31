//! The core as the workerd host sees it: one request in, one answer out, both JSON.
//!
//!   call      { "op": "...", ...arguments }
//!   answer    { "ok": result }  or  { "error": { code, message } }
//!
//! The core keeps one thing between calls: the published composition of
//! each application it has been shown (`publish`), so that a request is decided against it
//! without sending it again. It keeps the newest few; asked about one it no longer has, it
//! answers UNLOADED, and the host shows it again.
//!
//! `Request` is every operation there is, and `Results` says what each one answers with. The
//! host's TypeScript types are generated from these two (see `bindings`).
use crate::after::{self, Brings, Owed, Ran, Run};
use crate::context::{self, Step};
use crate::data::{self, Answer, Asked, Asking, Entered, Identity, Published, Routed, Who};
use crate::manage::{self, AllOperators, Change, Changed, Known, Manager, Managing, Operators, TeamKey};
use crate::merge::{self, Doc};
use crate::method::{self, Means};
use crate::outside::{self, AskedOutside, Heard, Line, Next, Question, Untaken, Way};
use crate::passwords::{self, Proof, Telling};
use crate::seal;
use crate::sequence::{self, Block};
use crate::entity::{self, Claimant, Fate, Found, Owned, Owner};
use crate::browsers;
use crate::follows::{self, Follower};
use crate::carries::{self, Carries};
use crate::circles::{self, Crossing, InLine};
use crate::conditions::{self, Ask};
use crate::nodes::{self, Copies, Enrolled, Holder, Holding, ToSign};
use crate::present::{self, Presentation, Presenter, Shown, Withdrawn};
use crate::registry::{self, Artifact, Existing, Listed, Problem, Signed, Trust, WebFile};
use crate::once::{self, Aged, Begun, Once, Past, Promised, Recalled, Standing};
use crate::steer::{self, Contact, NodeSeen, Steer, Steerer, SteerAsked, Steering};
use crate::times::{self, Handed, Measured, Piece, Row, Spread, Times};
use crate::replay::{self, Closed, Held, Opened, Replayed};
use crate::sign;
use crate::together::{self, TogetherCame, TogetherRead};
use crate::told::{self, Became, ToldRead};
use crate::authorities::{self, Authority, Certificate};
use crate::assistants::{self, Assistant, Came, LetIn, Pass, Stays};
use crate::tools::{self, Admitted, Authorizing, Client, Grant, Pending, Tool, Waiting};
use crate::wellknown::{self, KnownFile, WellKnown};
use appd_engine::{EntrySpec, Json, Room, Share};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// Everything the origin's host can ask of the core.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    /// Show the core an application's published composition.
    Publish { app: String, published: Published },
    /// What a change goes by that began when `old` was published, now that `now` is. None: what is published now.
    Still { old: Published, now: Published },
    /// How much a request to this address may carry.
    Carries { path: String },
    /// What a request with this method may do, and has with it.
    Means { method: String },
    /// What goes with every answer that does not say itself what a browser may do with it: headers.
    Browsers,
    IsHost { said: String },
    /// Several changes in one request (together.rs): which they are, and what comes of one of them.
    Together { body: String },
    TogetherCame { status: u16, headers: BTreeMap<String, String>, answer: String, took: u64 },
    /// What a node tells this application's origin of what it decided without it (told.rs): which changes these are.
    Told { app: String, body: String },
    /// One of them was answered like this. `is`: what became of it, in a word.
    ToldCame { status: u16, is: Option<String>, headers: BTreeMap<String, String>, answer: String },

    // ---- who is asking
    Token { authorization: Option<String> },
    Identity { app: String, scope: String, now: u64 },
    Asking { said: Json },
    /// The same, where it came back with an error.
    AskingFailed { error: String },
    /// What somebody is told while who they are cannot be.
    AskAgain,
    /// Who a request says it is from, in a scope with no identity component.
    Stated { subject: Option<String> },
    Assigned { app: String, who: Option<Who> },
    /// Who counts as one of those who keep answers open that go on, and for how many there is room. `from`: `X-Forwarded-For`.
    Follower { app: String, subject: Option<String>, from: String },
    OneMore { room: Room, mine: u32, all: u32 },
    /// Which conditions to ask next for whoever asks something of a scope, given what was
    /// answered; none: that was all. `node`: also those that decide what a node holds. `within`: also those that what was published
    /// then depends on (`Still`), for a change that goes by that.
    Asks {
        app: String,
        scope: String,
        node: bool,
        answered: BTreeMap<String, bool>,
        now: u64,
        #[serde(default)]
        #[ts(optional)]
        within: Option<u64>,
    },
    /// The scopes in which anything depends on a condition.
    Conditional { app: String, now: u64 },
    /// What is to be run in this composition with nobody asking, and how often.
    Due { published: Published },
    /// Which time it is of each of these.
    Turns { app: String, due: Vec<data::Due>, now: u64 },

    // ---- a business request
    /// `within`: it goes by what was published then, not by what is now (`Still`).
    Route {
        app: String,
        asked: Asked,
        asking: Asking,
        from: Entered,
        now: u64,
        #[serde(default)]
        #[ts(optional)]
        within: Option<u64>,
    },
    Answer { out: Json, served: BTreeMap<String, String>, changes: bool },
    Refusal { message: String, served: BTreeMap<String, String> },
    /// One request a running component made of the world.
    Context {
        app: String,
        episode: String,
        request: Json,
        who: Option<Who>,
        now: u64,
        #[serde(default)]
        #[ts(optional)]
        within: Option<u64>,
    },
    /// An episode wants to operate on an entity: may it, and whose is the entity then?
    Own { owner: Option<Owner>, by: Claimant },
    /// Somebody waits for an entity, from within others: does whoever they wait for wait for them? `seen`: who waits at
    /// those that were asked so far.
    Crossing { me: InLine, seen: BTreeMap<String, Vec<InLine>> },
    /// An entity was changed, by `run` if that has a name: what is owed from now on of runs after its changes. None: what
    /// was before.
    Changed { owed: Option<Owed>, begun: bool, run: Option<String>, followed: Vec<String>, record: String, now: u64 },
    /// A node brings a run it made after a change of an entity, in the request `by`.
    Brings { owed: Option<Owed>, by: String, begun: bool, now: u64 },
    /// The nth run after changes of an entity: which change that is.
    After { app: String, scope: String, kind: String, id: String, n: u64 },
    /// What is owed once that has come of it.
    Ran { owed: Owed, how: Ran, followed: bool, now: u64 },
    /// Whether a version can read a copy that is in this form.
    CanRead { schema: u32, reads: Vec<u32>, form: u32 },
    /// What becomes of an entity of which this is there.
    Fate { app: String, scope: String, kind: String, found: Found, now: u64 },

    // ---- a request made at a node, sent later
    ReplayOpen { replay: Replayed, app: String, scope: String, origin: String, enrolled: Option<Enrolled> },
    ReplayHeld { opened: Opened, asking: Asking },
    /// The node that asked the one that ran it, by what it signed: its key.
    AskedBy { asked: String, replay: Replayed },
    /// The request a client's key names. None: the key is no key.
    Once { scope: String, token: String, key: String, method: String, path: String, body: String },
    OncePrint { id: String, method: String, path: String, body: String },
    OnceStanding { known: Option<Begun>, print: String, now: u64 },
    OnceMore { before: u32 },
    /// What names a change after its day; what is left of some then; and what one is of which only that is left.
    OnceShort { id: String },
    OncePast { aged: Vec<Aged> },
    OnceRecalled { past: Past, print: Option<String> },
    /// What an enrolled node says a change it passed on is to be given, if it may say so; and
    /// the nth id a component is given under that.
    PromisedHere { promise: String, node: String, scope: String, key: String, signature: String, enrolled: Option<Vec<String>>, now: u64 },
    PromisedId { seed: String, at: u64, by: String, n: usize },
    /// The nth question a component asks outside, as it is sent, and what an answer means.
    OutsideQuestion { run: Option<String>, by: String, n: usize, way: Way, system: String, to: Json, path: String, body: Json },
    /// It did not take the key or the certificate that it was asked with.
    OutsideNext { system: String, to: Json, now: BTreeMap<String, Json>, before: BTreeMap<String, Json>, untaken: Untaken },
    /// The names under which what a run promised to undo is undone.
    UndoneAs { run: String, promises: Vec<outside::Promise> },
    /// What is asked and of whom, in short; whether it was asked already where the request ran first; and what is left of that at the end, which a person has to hear of.
    OutsidePrint { system: String, way: Way, path: String, body: Json },
    OutsideBefore { all: Vec<AskedOutside>, used: Vec<usize>, by: String, system: String, print: String, way: Way, idempotent: bool },
    OutsideLeft { all: Vec<AskedOutside>, used: Vec<usize> },
    /// What nobody knows is said as.
    OutsideUnknown { system: String },
    /// The nth question a component asks outside, for a machine that has the system, since the origin has no address for it. And which machines are asked, in turn.
    OutsidePassed { run: Option<String>, by: String, n: usize, scope: String, way: Way, system: String, to: Json, path: String, body: Json, else_as: String },
    OutsideWhom { nodes: Vec<Enrolled>, scope: String, system: String, through: Option<String>, had: Option<String>, idempotent: bool },
    /// What an operator set on a machine of theirs, read: the names of these systems. (Of the rest nothing is handed on that is not asked for.)
    OutsideOwn { file: Json },
    /// `body`: none if it was more than is taken in.
    OutsideHeard { way: Way, status: u16, body: Option<String> },
    /// Where a component is connected to a system that does not speak HTTP.
    OutsideLine { system: String, to: Json, at: String },
    /// The authorities of an operator's own, with one more, and without one.
    AuthorityAdded { had: Vec<Authority>, name: String, text: String, known: Vec<Certificate> },
    AuthorityRemoved { had: Vec<Authority>, name: String },
    /// What a component says next to sign in there, and the messages with which it is told the password itself, which no component sees.
    PasswordProof { system: String, to: Json, by: String, nonce: String, said: String },
    PasswordPlain { system: String, to: Json, encrypted: bool, nth: usize },
    /// What is wrong with what a configuration says of keys and passwords, and the word for it. None: nothing. `manifest`, `embed`: the component's, and
    /// what its composition says of embedding it.
    Miswritten { config: Json, manifest: Json, embed: Json },
    /// What a host signs of a question (framework/core/src/steer.rs).
    QuestionMessage { asked: SteerAsked },
    /// What an operator says of whoever may steer, read.
    Steerer { said: Json },
    /// Of these components, which may this one look at, and which may it steer? `known`: it is
    /// somebody the operator let in.
    Steering { steerers: Vec<Steerer>, asked: SteerAsked, entries: Vec<String>, now: u64 },
    Steer { body: String },
    /// What was counted, less what whoever asks may not look at.
    SteerShown { look: Vec<String>, counts: Json },
    /// The enrolled nodes somebody may see who was let in: `may` is `Steering.nodes`.
    NodesSeen { may: Vec<String>, enrolled: Vec<Enrolled>, contacts: BTreeMap<String, Contact>, generation: u64 },

    // ---- how long answers took (times.rs)
    /// What was gathered so far and what was measured since, added up.
    TimesGathered { rows: Vec<Row>, measured: Vec<Measured> },
    /// Rows by every length they are kept in, and which of those kept are over.
    TimesSpread { rows: Vec<Row>, now: u64 },
    /// Which rows to read for a stretch of time (at most `most` minutes long each), if how many
    /// were within this limit can be said.
    TimesCover { from: u64, until: u64, most: Option<u64>, within: Option<u64>, now: u64 },
    /// Such rows put together, some at a time, and as whoever asks is shown them. `look`: only
    /// these components.
    TimesSummed { rows: Vec<Row>, step: Option<u64>, look: Option<Vec<String>> },
    TimesShown { rows: Vec<Row>, steps: Option<Vec<Row>>, within: Option<u64> },
    /// What an enrolled node hands over of its own, read.
    TimesHanded { said: Json, node: String, scopes: Vec<String>, now: u64 },
    ReplayClose { status: u16, answer: String, by: Option<String>, failed: Option<u32> },
    ReplaySecret { app: String, scope: String, method: String, path: String, now: u64 },
    /// As whom it is carried out again, for whoever looks after the application. `told`: who was asking when it arrived.
    ReplayAs { opened: Opened, told: Option<String> },
    /// Which component serves each of these now.
    Serving { app: String, asked: Vec<data::Addressed>, now: u64 },

    // ---- nodes
    NodeSigned { asked: nodes::NodeAsked, now: u64 },
    /// A node as its operator says it is to be from now on.
    Enrolling { name: String, said: Json },
    /// The same node, that was enrolled as `had` until now.
    EnrolledAfter { had: Option<Enrolled>, node: Enrolled, now: u64, life_ms: u64 },
    /// The scopes that what it says it did at this time is believed of.
    WorkedIn { node: Enrolled, at: u64 },
    Place { expects: bool, enrolled: Option<Enrolled> },
    /// `key`: the node asking; `nodes`: every node enrolled for the application.
    Wanted { app: String, holder: Holder, key: String, nodes: Vec<Enrolled>, pages: bool },
    /// The word a node is sent that the operator removed.
    Gone { app: String, node: String, now: u64 },
    Bundle { app: String, holder: Holder, trust: Json, artifacts: Vec<Json>, nodes: Vec<Enrolled>, seal: String },
    /// What a node holds of the application, and what it cannot do by itself.
    Holding { app: String, holder: Holder },
    /// The sequences a node may be leased numbers of.
    Sequences { app: String, holder: Holder },
    Lease { app: String, node: String, blocks: Vec<Block> },
    Grant { app: String, scope: String, asking: Asking, node: String, now: u64, life_ms: u64, token: String },
    Copies { app: String, holder: Holder, subjects: Vec<String>, names: Vec<String> },
    /// Of the records a request touched at an enrolled node, those whose copies there carry it.
    Carrying { app: String, scopes: Vec<String>, names: Vec<String> },

    // ---- showing who you are to someone who cannot ask the origin (present.rs)
    /// The origin's word that an account is signed in on a device, for others to be shown.
    Pass { app: String, scope: String, subject: String, node: String, now: u64, life_ms: u64 },
    /// The origin's copy of a record that is a person's own, for their device.
    Record { app: String, name: String, schema: Option<u32>, state: Vec<Stored>, node: String, subject: String, now: u64 },
    /// The origin's word that a node is one the operator enrolled.
    Enrolment { app: String, node: Enrolled, now: u64, life_ms: u64 },
    /// What was withdrawn lately, for an enrolled node.
    Withdrawn { app: String, node: String, withdrawn: Withdrawn, now: u64 },
    /// Whose a record is, as its own state says.
    OwnerOf { state: Vec<Stored>, path: String },
    /// Check what somebody's own node showed, as text, as of `at`.
    Presented { app: String, origin: String, presentation: String, at: u64 },
    /// What only the origin knows of one that checked out: withdrawn since, or used before.
    Standing { shown: Shown, revoked: Option<u64>, used_by: Option<String>, request: String },

    // ---- records settled by merge
    /// Read what a component left in an entity's state as writes by `me`.
    Absorb { doc: Doc, policies: BTreeMap<String, String>, state: Vec<Stored>, me: String, now: u64 },
    /// Take another node's copy into mine.
    Join { mine: Option<Doc>, theirs: Option<Doc>, me: String },
    /// What `me` counted between two states of a record; and the record without that.
    Wrote { before: Doc, after: Doc, me: String },
    TakeBack { doc: Doc, wrote: BTreeMap<String, f64>, me: String },

    // ---- what one node carries for another
    /// What others need to seal something for the holder of this secret.
    SealKey { secret: String },
    Unseal { secret: String, sealed: String },
    /// Seal what became of a request, under the key its node asked for. `salt`: 32 random bytes
    /// (base64) the host supplies.
    SealAnswer { under: String, id: String, text: String, salt: String },
    /// What became of a request another node carried here, for the origin to sign.
    /// `counted`: the node whose count of it stands.
    Outcome { id: String, status: u16, state: Option<String>, answer: String, counted: Option<String> },

    // ---- what the registry keeps
    /// Whether what somebody publishes is in order.
    Artifact { name: String, version: String, body: Json },
    /// Whether that may be on the list. `existing`: what the list has under its name and version. `development`: this host was started for that.
    Listed { artifact: Artifact, existing: Option<Existing>, development: bool },
    /// A file of a web app, by its name; `page`: as a page of the application.
    WebFile { manifest: Json, name: String, page: bool },
    /// Such a page, told where its files are. `head`: what its address says of it to somebody who is not signed in, and `at` where that is.
    Based { page: String, base: String, head: Json, at: String },
    /// What an address under `/.well-known/` asks for, and which files an application may have there.
    WellKnown { path: String },
    KnownFiles { files: Json },
    Trust { app: String, envelope: Json, origin: String, had: Option<Signed> },
    // ---- who manages this host (manage.rs)
    /// Whose this request is. `operators`: as the host was started with them; `teams`: every
    /// team an application here trusts, once somebody asks who is no operator.
    /// `operators`: whom this host was started with; `changed`: what was changed about that since, if anything was.
    Manages { asked: Managing, operators: String, changed: Option<Operators>, teams: Option<Vec<TeamKey>>, now: u64 },
    OperatorsAre { operators: String, changed: Option<Operators> },
    /// `by`: the key of the operator who asks.
    ChangeOperators { operators: String, changed: Option<Operators>, by: String, change: Change, now: u64 },
    /// Why they may not ask this. None: they may.
    MayNotManage { manager: Manager, method: String, parts: Vec<String>, query: String },
    /// Why the team with this key may not publish this. None: it may.
    MayNotPublish { key: String, name: String, signer: Option<String>, known: bool, latest: Option<String> },
    /// Why the team with this key may not change a component like this. None: it may.
    NotTheirs { key: String, was: Option<EntrySpec>, will: Option<EntrySpec>, signers: BTreeMap<String, Option<String>> },
    /// What a component that installs another one would let it reach, and may not reach itself: by the configuration of each. None: nothing.
    Beyond { own: Json, given: Json },
    /// Why a claim is not that team's to have carried out again, nor to be told of. None: it is.
    NotTheirClaim { key: String, state: String, signer: Option<String> },
    /// What a component may take for one request that no composition says anything of.
    Share {},
    /// The name of what a component's code is made into, for one that may take this (limits.rs, `kind`).
    Counted { may: Share },
    /// A key pair from 32 random bytes (base64) the host supplies.
    Keypair { seed: String },
    Sign { secret: String, message: String },
    Secrets { config: Json },
    Fill { config: Json, values: BTreeMap<String, Json> },
    /// `configs`: of the episodes, by their keys. `turns`: the number of the last change of each secret that was changed.
    Renewed { configs: BTreeMap<String, Json>, turns: BTreeMap<String, u64> },
    /// A configuration as its component is given it.
    Given { config: Json },

    // ---- tools, and the assistants let in to use them (ADR 61, 62)
    /// Whether a request's token was signed here for this MCP address, and whose it is.
    ToolsAccess { authorization: Option<String>, key: String, issuer: String, resource: String, metadata: String, now: u64 },
    /// One MCP message, with the scope's tools (for `tools/` methods) and what the token may do.
    ToolsMessage { text: String, version: Option<String>, tools: Option<Vec<Tool>>, scopes: Vec<String>, challenge: String },
    /// What the request a tool made came to, as the assistant is told it.
    ToolsResult { id: Json, status: u16, body: String },
    /// Where a request made with an assistant's token may lead: see [`crate::data::Asking::tools`].
    ToolsWays { tools: Vec<Tool>, scopes: Vec<String>, method: String, path: String },
    /// A tool used by the person themselves, with their own session.
    ToolsUse { tools: Vec<Tool>, name: String, input: Json },
    /// A pressed tool, offered by a component of the scope: the route that is told of it.
    ToolsTold { tell: String, tool: String, input: Json, status: u16, answer: String },
    ToolsSign { key: String, issuer: String, grant: Grant, jti: String, seconds: u64, now: u64 },
    /// What is wrong with a client's id, if anything.
    ToolsClientUrl { id: String, dev: bool },
    ToolsClient { id: String, document: Json },
    ToolsAuthorize { query: String, client: Client, issuer: String, resources: Vec<String> },
    /// What an assistant asked for, signed, for the page to bring back with the person's answer.
    ToolsWaiting { key: String, waiting: Waiting },
    ToolsWaited { key: String, app: String, token: String, now: u64 },
    ToolsResourceMetadata { resource: String, issuer: String, name: String },
    ToolsServerMetadata { issuer: String },
    ToolsConsent { pending: Pending, stays: Stays, request: String, brand: String, app: String, scope: String, acting: Vec<String> },
    ToolsRefusalPage { why: String },
    ToolsRedirect { redirect: String, params: Vec<(String, String)> },
    ToolsQuery { query: String },

    // ---- what becomes of an assistant that somebody let in (ADR 109)
    /// How long it stays, as whoever offers the tools says.
    AssistantStays { said: Json },
    /// Where it is kept whom somebody let in.
    AssistantsPlace { key: String, app: String, scope: String, subject: String },
    AssistantPass { key: String, app: String, pass: Pass },
    AssistantPassed { key: String, app: String, text: String },
    AssistantLetIn { asked: Waiting, subject: String, now: u64 },
    AssistantCame { kept: Option<LetIn>, number: u32, form: String, now: u64 },
    AssistantStands { kept: LetIn, now: u64 },
    AssistantGoes { kept: LetIn },
    AssistantsShown { kept: Vec<LetIn>, now: u64 },
}

/// What each operation answers with, by operation name. It is never built: it is the table
/// that ties an operation to the type of its result, here (see `answer`) and in the host.
#[derive(TS)]
#[ts(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Results {
    publish: (),
    still: Option<Published>,
    carries: Carries,
    means: Means,
    browsers: Vec<(String, String)>,
    is_host: bool,
    together: TogetherRead,
    together_came: TogetherCame,
    told: ToldRead,
    told_came: Became,
    token: String,
    identity: Option<Identity>,
    asking: Asking,
    asking_failed: Asking,
    ask_again: Answer,
    stated: Asking,
    assigned: Who,
    follower: Follower,
    one_more: Option<Answer>,
    asks: Vec<Ask>,
    conditional: Vec<String>,
    due: Vec<data::Due>,
    turns: Vec<data::Turn>,
    route: Routed,
    answer: Answer,
    refusal: Answer,
    context: Step,
    own: Owned,
    crossing: Crossing,
    changed: Option<Owed>,
    brings: Brings,
    after: Run,
    ran: Owed,
    can_read: bool,
    fate: Fate,
    replay_open: Opening,
    replay_held: Option<Held>,
    asked_by: Option<String>,
    once: Option<Once>,
    once_print: String,
    once_standing: Standing,
    once_more: bool,
    once_short: Vec<u8>,
    once_past: Vec<Past>,
    once_recalled: Recalled,
    promised_here: Option<Promised>,
    promised_id: String,
    outside_question: Question,
    outside_heard: Heard,
    outside_next: Option<Next>,
    outside_print: String,
    outside_before: outside::AskedBefore,
    outside_left: Option<String>,
    outside_whom: Vec<String>,
    outside_unknown: String,
    outside_own: Vec<String>,
    outside_passed: outside::Passed,
    undone_as: Vec<String>,
    outside_line: Line,
    authority_added: Vec<Authority>,
    authority_removed: Vec<Authority>,
    password_proof: Proof,
    /// In base64.
    password_plain: Telling,
    miswritten: Option<outside::Miswritten>,
    question_message: String,
    steerer: Steerer,
    steering: Steering,
    steer: Steer,
    steer_shown: Json,
    nodes_seen: Vec<NodeSeen>,
    times_gathered: Vec<Row>,
    times_spread: Spread,
    times_cover: Vec<Piece>,
    times_summed: Vec<Row>,
    times_shown: BTreeMap<String, Times>,
    times_handed: Option<Handed>,
    replay_close: Closed,
    replay_secret: bool,
    replay_as: Option<String>,
    serving: Vec<Option<data::Serving>>,
    node_signed: bool,
    enrolling: Enrolled,
    enrolled_after: Enrolled,
    worked_in: Vec<String>,
    place: Placing,
    wanted: Wanted,
    gone: ToSign,
    holding: Holding,
    bundle: ToSign,
    sequences: BTreeMap<String, u32>,
    lease: ToSign,
    absorb: Doc,
    join: Joined,
    wrote: BTreeMap<String, f64>,
    take_back: Joined,
    seal_key: String,
    unseal: Option<String>,
    seal_answer: Option<String>,
    outcome: ToSign,
    grant: ToSign,
    copies: Copies,
    carrying: Vec<nodes::Copy>,
    pass: ToSign,
    record: ToSign,
    enrolment: ToSign,
    withdrawn: ToSign,
    owner_of: Option<String>,
    presented: Showing,
    standing: Option<String>,
    artifact: Checked<Artifact>,
    listed: Checked<Listed>,
    web_file: Option<WebFile>,
    based: String,
    well_known: WellKnown,
    known_files: Checked<BTreeMap<String, KnownFile>>,
    trust: Checked<Trust>,
    manages: Known,
    operators_are: AllOperators,
    change_operators: Checked<Changed>,
    may_not_manage: Option<String>,
    may_not_publish: Option<String>,
    not_theirs: Option<String>,
    beyond: Option<String>,
    not_their_claim: Option<String>,
    share: Share,
    counted: String,
    keypair: Keypair,
    sign: String,
    secrets: Vec<String>,
    fill: Json,
    renewed: BTreeMap<String, u64>,
    given: Json,
    tools_access: Admitted,
    tools_message: tools::McpStep,
    tools_result: Answer,
    tools_ways: tools::Led,
    tools_use: tools::Use,
    tools_told: Option<tools::ToolCall>,
    tools_sign: Option<String>,
    tools_client_url: Option<String>,
    tools_client: ClientChecked,
    tools_authorize: Authorizing,
    tools_resource_metadata: Json,
    tools_server_metadata: Json,
    tools_consent: Answer,
    tools_refusal_page: Answer,
    tools_redirect: String,
    tools_waiting: Option<String>,
    tools_waited: Option<Waiting>,
    tools_query: BTreeMap<String, String>,
    assistant_stays: StaysSaid,
    assistants_place: Option<String>,
    assistant_pass: Option<String>,
    assistant_passed: Option<Pass>,
    assistant_let_in: LetIn,
    assistant_came: Came,
    assistant_stands: bool,
    assistant_goes: u64,
    assistants_shown: Vec<Assistant>,
}

/// How long an assistant stays, or what is wrong with how it was said.
#[derive(Debug, Default, Serialize, TS)]
pub struct StaysSaid {
    pub stays: Option<Stays>,
    pub error: Option<String>,
}

/// A client's document, read: the client, or what is wrong with it.
#[derive(Serialize, TS)]
pub struct ClientChecked {
    pub client: Option<Client>,
    pub error: Option<String>,
}

/// A replay that may be run, or the answer that says why it may not.
#[derive(Serialize, TS)]
pub struct Opening {
    pub opened: Option<Opened>,
    pub refused: Option<Answer>,
}

/// The scopes a node may hold (none: every scope, a device), or the answer that refuses it.
#[derive(Serialize, TS)]
pub struct Placing {
    pub scopes: Option<Vec<String>>,
    /// The systems outside that it was enrolled to ask by itself.
    pub asks: Vec<String>,
    pub refused: Option<Answer>,
}

#[derive(Serialize, TS)]
pub struct Wanted {
    pub generation: u64,
    pub digests: Vec<String>,
    /// The nodes this one deals with directly.
    pub peers: Vec<Enrolled>,
    /// A short name for all it is told beside the generation: see [`nodes::listed`].
    pub listed: String,
}

/// What somebody's own node showed, checked: what it says, or why it is not believed.
#[derive(Serialize, TS)]
pub struct Showing {
    pub shown: Option<Shown>,
    /// What the component that serves the request is told of it.
    pub presenter: Option<Presenter>,
    pub refused: Option<String>,
}

/// One key of an entity's stored state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Stored {
    pub key: String,
    pub value: Json,
}

/// Two copies of a record, together: the record, the state it now reads as, and whether
/// that is anything other than what mine read as.
#[derive(Serialize, TS)]
pub struct Joined {
    pub doc: Doc,
    pub state: Vec<Stored>,
    pub changed: bool,
}

fn stored(doc: &Doc) -> Vec<Stored> {
    merge::view(doc).into_iter().map(|(key, value)| Stored { key, value }).collect()
}

/// Something that was checked: it is fine, or this is what is wrong with it.
#[derive(Serialize, TS)]
pub struct Checked<T> {
    pub ok: Option<T>,
    pub error: Option<Problem>,
}

impl<T> From<Result<T, Problem>> for Checked<T> {
    fn from(result: Result<T, Problem>) -> Self {
        match result {
            Ok(value) => Checked { ok: Some(value), error: None },
            Err(problem) => Checked { ok: None, error: Some(problem) },
        }
    }
}

#[derive(Serialize, TS)]
pub struct Keypair {
    pub key: String,
    pub secret: String,
}

#[derive(Debug, Serialize)]
pub struct CoreError {
    pub code: String,
    pub message: String,
}

fn fail<T>(code: &str, message: impl Into<String>) -> Result<T, CoreError> {
    Err(CoreError { code: code.into(), message: message.into() })
}

/// The result of one operation. Naming the operation's row of `Results` makes the compiler
/// check that the value has the type the host is told to expect.
fn answer<T: Serialize>(_row: fn(&Results) -> &T, value: T) -> Json {
    json!(value)
}

/// How many applications' compositions are kept.
const KEPT: usize = 48;

thread_local! {
    /// app -> its published composition, most recently used last.
    static LOADED: RefCell<Vec<(String, Published)>> = const { RefCell::new(Vec::new()) };
}

fn publish(app: String, published: Published) {
    LOADED.with(|loaded| {
        let mut loaded = loaded.borrow_mut();
        loaded.retain(|(name, _)| *name != app);
        if loaded.len() >= KEPT {
            loaded.remove(0);
        }
        loaded.push((app, published));
    });
}

fn with<T>(app: &str, f: impl FnOnce(&Published) -> T) -> Result<T, CoreError> {
    LOADED.with(|loaded| {
        let mut loaded = loaded.borrow_mut();
        let Some(at) = loaded.iter().position(|(name, _)| name == app) else {
            return fail("UNLOADED", format!("the composition of \"{app}\" has not been shown to the core"));
        };
        let entry = loaded.remove(at);
        loaded.push(entry);
        Ok(f(&loaded[loaded.len() - 1].1))
    })
}

/// What was published before is shown (`Publish`) under a name of its own, which no application has.
fn at(app: &str, within: Option<u64>) -> String {
    within.map_or_else(|| app.to_string(), |generation| format!("{app}@{generation}"))
}

pub fn run(request: Request) -> Result<Json, CoreError> {
    Ok(match request {
        Request::Publish { app, published } => answer(|r| &r.publish, publish(app, published)),
        Request::Still { old, now } => answer(|r| &r.still, data::still(&old, &now)),
        Request::Carries { path } => answer(|r| &r.carries, carries::carries(&path)),
        Request::Means { method } => answer(|r| &r.means, method::means(&method)),
        Request::Together { body } => answer(|r| &r.together, together::read(&body)),
        Request::TogetherCame { status, headers, answer: said, took } => answer(|r| &r.together_came, together::came(status, &headers, &said, took)),
        Request::Told { app, body } => answer(|r| &r.told, told::read(&app, &body)),
        Request::ToldCame { status, is, headers, answer: said } => answer(|r| &r.told_came, told::came(status, is, &headers, said)),

        Request::IsHost { said } => answer(|r| &r.is_host, data::is_host(&said)),
        Request::Browsers => answer(|r| &r.browsers, browsers::SHOWN.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect()),
        Request::Token { authorization } => answer(|r| &r.token, data::token_of(authorization.as_deref())),
        Request::Identity { app, scope, now } => answer(|r| &r.identity, with(&app, |p| data::identity(p, &scope, now))?),
        Request::Asking { said } => answer(|r| &r.asking, data::asking_of(&said)),
        Request::AskingFailed { error } => answer(|r| &r.asking_failed, data::asking_failed(&error)),
        Request::AskAgain => answer(|r| &r.ask_again, data::ask_again()),
        Request::Stated { subject } => answer(|r| &r.stated, data::stated(subject.as_deref())),
        Request::Assigned { app, who } => answer(|r| &r.assigned, with(&app, |p| data::assigned(p, who.as_ref()))?),
        Request::Follower { app, subject, from } => answer(|r| &r.follower, with(&app, |p| follows::follower(p.snapshot.follows, subject.as_deref(), "", &from))?),
        Request::OneMore { room, mine, all } => answer(|r| &r.one_more, follows::one_more(room, mine, all)),
        Request::Asks { app, scope, node, answered, now, within } => {
            let more = if within.is_some() { with(&at(&app, within), |p| conditions::of_requests(p, &scope, now))? } else { BTreeSet::new() };
            answer(|r| &r.asks, with(&app, |p| conditions::next_with(p, &scope, node, more, &answered, now))?)
        }
        Request::Due { published } => answer(|r| &r.due, data::due(&published)),
        Request::Turns { app, due, now } => answer(|r| &r.turns, due.iter().map(|due| data::turn(&app, due, now)).collect()),
        Request::Conditional { app, now } => answer(|r| &r.conditional, with(&app, |p| conditions::scopes(p, now))?),

        Request::Route { app, asked, asking, from, now, within } => answer(|r| &r.route, with(&at(&app, within), |p| data::route(p, &app, &asked, &asking, from, now))?),
        Request::Answer { out, served, changes } => answer(|r| &r.answer, data::answer(&out, &served, changes, "")),
        Request::Refusal { message, served } => answer(|r| &r.refusal, data::refusal(&message, &served)),
        Request::Context { app, episode, request, who, now, within } => match with(&at(&app, within), |p| context::step(p, &app, &episode, who.as_ref(), &request, now))? {
            Ok(step) => answer(|r| &r.context, step),
            Err(message) => return fail("REFUSED", message),
        },
        Request::Own { owner, by } => match entity::own(owner.as_ref(), &by) {
            Ok(owned) => answer(|r| &r.own, owned),
            Err(message) => return fail("REFUSED", message),
        },

        Request::Crossing { me, seen } => answer(|r| &r.crossing, circles::crossing(&me, &seen)),
        Request::Changed { owed, begun, run, followed, record, now } => answer(|r| &r.changed, after::changed(owed.as_ref(), begun, run.as_deref(), &followed, &record, now)),
        Request::Brings { owed, by, begun, now } => answer(|r| &r.brings, after::brings(owed.as_ref(), &by, begun, now)),
        Request::After { app, scope, kind, id, n } => answer(|r| &r.after, with(&app, |p| after::run(p, &scope, &kind, &id, n))?),
        Request::Ran { owed, how, followed, now } => answer(|r| &r.ran, after::ran(&owed, how, followed, now)),
        Request::CanRead { schema, reads, form } => answer(|r| &r.can_read, entity::can_read(schema, &reads, form)),
        Request::Fate { app, scope, kind, found, now } => answer(|r| &r.fate, with(&app, |p| entity::fate(p, &scope, &kind, &found, now))?),

        Request::ReplayOpen { replay, app, scope, origin, enrolled } => answer(|r| &r.replay_open, match replay::open(&replay, &app, &scope, &origin, enrolled.as_ref()) {
            Ok(opened) => Opening { opened: Some(opened), refused: None },
            Err(refused) => Opening { opened: None, refused: Some(refused) },
        }),
        Request::ReplayHeld { opened, asking } => answer(|r| &r.replay_held, replay::held(&opened, &asking)),
        Request::AskedBy { asked, replay } => answer(|r| &r.asked_by, replay::asked_by(&asked, &replay)),
        Request::Once { scope, token, key, method, path, body } => answer(|r| &r.once, once::once(&scope, &token, &key, &method, &path, &body)),
        Request::OnceMore { before } => answer(|r| &r.once_more, replay::once_more(before)),
        Request::OncePrint { id, method, path, body } => answer(|r| &r.once_print, once::print(&id, &method, &path, &body)),
        Request::OnceStanding { known, print, now } => answer(|r| &r.once_standing, once::standing(known.as_ref(), &print, now)),
        Request::OnceShort { id } => answer(|r| &r.once_short, once::short(&id)),
        Request::OncePast { aged } => answer(|r| &r.once_past, aged.iter().map(once::past).collect()),
        Request::OnceRecalled { past, print } => answer(|r| &r.once_recalled, once::recalled(&past, print.as_deref())),
        Request::PromisedHere { promise, node, scope, key, signature, enrolled, now } => answer(|r| &r.promised_here, once::promised(&promise, &node, &scope, &key, &signature, enrolled.as_deref(), now)),
        Request::UndoneAs { run, promises } => answer(|r| &r.undone_as, outside::undone_as(&run, &promises)),
        Request::OutsideQuestion { run, by, n, way, system, to, path, body } => answer(|r| &r.outside_question, outside::question(run.as_deref(), &by, n, way, &system, &to, &path, &body).map_err(|message| CoreError { code: "REFUSED".into(), message })?),
        Request::OutsidePrint { system, way, path, body } => answer(|r| &r.outside_print, outside::print(&system, way, &path, &body)),
        Request::OutsideBefore { all, used, by, system, print, way, idempotent } => answer(|r| &r.outside_before, outside::before(&all, &used, &by, &system, &print, !way.looks(), idempotent)),
        Request::OutsideUnknown { system } => answer(|r| &r.outside_unknown, outside::unknown(&system)),
        Request::OutsidePassed { run, by, n, scope, way, system, to, path, body, else_as } => answer(|r| &r.outside_passed, outside::passed(run.as_deref(), &by, n, &scope, way, &system, &to, &path, &body, &else_as)),
        Request::OutsideLeft { all, used } => answer(|r| &r.outside_left, outside::left_over(&all, &used)),
        Request::OutsideWhom { nodes: all, scope, system, through, had, idempotent } => answer(|r| &r.outside_whom, outside::whom(&all, &scope, &system, through.as_deref(), had.as_deref(), idempotent)),
        Request::OutsideOwn { file } => answer(|r| &r.outside_own, outside::own(&file).map(|all| all.into_keys().collect()).map_err(|message| CoreError { code: "BAD_OUTSIDE".into(), message })?),
        Request::OutsideNext { system, to, now, before, untaken } => answer(|r| &r.outside_next, outside::next(&system, &to, &now, &before, &untaken)),
        Request::OutsideHeard { way, status, body } => answer(|r| &r.outside_heard, outside::heard(way, status, body.as_deref())),
        Request::OutsideLine { system, to, at } => answer(|r| &r.outside_line, outside::line(&system, &to, &at).map_err(|message| CoreError { code: "REFUSED".into(), message })?),
        Request::AuthorityAdded { had, name, text, known } => answer(|r| &r.authority_added, authorities::added(had, &name, &text, known).map_err(|no| CoreError { code: no.code, message: no.message })?),
        Request::AuthorityRemoved { had, name } => answer(|r| &r.authority_removed, authorities::removed(had, &name).map_err(|no| CoreError { code: no.code, message: no.message })?),
        Request::PasswordProof { system, to, by, nonce, said } => answer(|r| &r.password_proof, passwords::scram(&system, &to, &by, &nonce, &said).map_err(|message| CoreError { code: "REFUSED".into(), message })?),
        Request::PasswordPlain { system, to, encrypted, nth } => answer(|r| &r.password_plain, passwords::plain(&system, &to, encrypted, nth).map_err(|message| CoreError { code: "REFUSED".into(), message })?),
        Request::Miswritten { config, manifest, embed } => answer(|r| &r.miswritten, outside::miswritten(&config, &manifest, &embed)),
        Request::QuestionMessage { asked } => answer(|r| &r.question_message, asked.message()),
        Request::Steerer { said } => answer(|r| &r.steerer, steer::steerer(&said).map_err(|message| CoreError { code: "BAD_STEERER".into(), message })?),
        Request::Steering { steerers, asked, entries, now } => answer(|r| &r.steering, steer::steering(&steerers, &asked, entries, now)),
        Request::Steer { body } => answer(|r| &r.steer, steer::steer(&body).map_err(|message| CoreError { code: "BAD_STEER".into(), message })?),
        Request::NodesSeen { may, enrolled, contacts, generation } => answer(|r| &r.nodes_seen, steer::nodes_seen(&may, enrolled, &contacts, generation)),
        Request::SteerShown { look, counts } => answer(|r| &r.steer_shown, steer::shown(&look, counts)),
        Request::TimesGathered { rows, measured } => answer(|r| &r.times_gathered, times::gathered(&rows, &measured)),
        Request::TimesSpread { rows, now } => answer(|r| &r.times_spread, times::spread(&rows, now)),
        Request::TimesCover { from, until, most, within, now } => {
            times::limit(within).map_err(|message| CoreError { code: "NOT_A_STEP".into(), message })?;
            answer(|r| &r.times_cover, times::cover(from, until, most, now))
        }
        Request::TimesSummed { rows, step, look } => answer(|r| &r.times_summed, times::summed(&rows, step, look.as_deref())),
        Request::TimesShown { rows, steps, within } => answer(|r| &r.times_shown, times::shown(&rows, steps.as_deref(), within)),
        Request::TimesHanded { said, node, scopes, now } => answer(|r| &r.times_handed, times::handed(&said, &node, &scopes, now)),
        Request::PromisedId { seed, at, by, n } => answer(|r| &r.promised_id, once::promised_id(&seed, at, &by, n)),
        Request::ReplayClose { status, answer: said, by, failed } => answer(|r| &r.replay_close, replay::close(status, &said, by.as_deref(), failed)),
        Request::ReplaySecret { app, scope, method, path, now } => answer(|r| &r.replay_secret, with(&app, |p| replay::secret(p, &scope, &method, &path, now))?),
        Request::ReplayAs { opened, told } => answer(|r| &r.replay_as, replay::again_as(&opened, told.as_deref())),
        Request::Serving { app, asked, now } => answer(|r| &r.serving, with(&app, |p| asked.iter().map(|one| data::serving(p, one, now)).collect())?),

        Request::NodeSigned { asked, now } => answer(|r| &r.node_signed, nodes::signed(&asked, now)),
        Request::EnrolledAfter { had, node, now, life_ms } => answer(|r| &r.enrolled_after, node.after(had.as_ref(), now, life_ms)),
        Request::WorkedIn { node, at } => answer(|r| &r.worked_in, node.worked_in(at)),
        Request::Enrolling { name, said } => answer(|r| &r.enrolling, nodes::enrolling(&name, &said).map_err(|message| CoreError { code: "BAD_NODE".into(), message })?),
        Request::Place { expects, enrolled } => answer(|r| &r.place, match nodes::place(expects, enrolled.as_ref()) {
            Ok(holder) => Placing { scopes: holder.scopes, asks: holder.asks, refused: None },
            Err(refused) => Placing { scopes: None, asks: Vec::new(), refused: Some(refused) },
        }),
        Request::Wanted { app, holder, key, nodes: all, pages } => answer(|r| &r.wanted, with(&app, |p| {
            let peers = nodes::peers(holder.scopes.as_deref(), &key, &all);
            Wanted { generation: p.generation, digests: nodes::wanted(p, &holder, pages), listed: nodes::listed(p, &holder, &peers), peers }
        })?),
        Request::Gone { app, node, now } => answer(|r| &r.gone, nodes::gone(&app, &node, now)),
        Request::Holding { app, holder } => answer(|r| &r.holding, with(&app, |p| nodes::holding(p, &holder))?),
        Request::Bundle { app, holder, trust, artifacts, nodes: peers, seal } => answer(|r| &r.bundle, with(&app, |p| nodes::bundle(p, &app, &holder, &trust, &artifacts, &peers, &seal))?),
        Request::Sequences { app, holder } => answer(|r| &r.sequences, with(&app, |p| sequence::sequences(p, &holder))?),
        Request::Lease { app, node, blocks } => answer(|r| &r.lease, sequence::lease(&app, &node, &blocks)),

        Request::Absorb { doc, policies, state, me, now } => answer(|r| &r.absorb, merge::absorb(&doc, &policies, &state.into_iter().map(|s| (s.key, s.value)).collect(), &me, now)),
        Request::Wrote { before, after, me } => answer(|r| &r.wrote, merge::wrote(&before, &after, &me)),
        Request::TakeBack { doc, wrote, me } => {
            let back = merge::take_back(&doc, &wrote, &me);
            answer(|r| &r.take_back, Joined { changed: back != doc, state: stored(&back), doc: back })
        }
        Request::Join { mine, theirs, me } => {
            let mine = mine.unwrap_or_default();
            let doc = match theirs {
                Some(theirs) => merge::join_from(&mine, &theirs, &me),
                None => mine.clone(),
            };
            answer(|r| &r.join, Joined { changed: merge::view(&doc) != merge::view(&mine), state: stored(&doc), doc })
        }

        Request::SealKey { secret } => match sign::Key::from_secret(&secret) {
            Some(key) => answer(|r| &r.seal_key, seal::public(&key)),
            None => return fail("BAD_KEY", "this host's key is unreadable"),
        },
        Request::SealAnswer { under, id, text, salt } => answer(|r| &r.seal_answer, sign::unb64(&salt).and_then(|s| <[u8; 32]>::try_from(s.as_slice()).ok()).and_then(|s| seal::answer(&under, &id, text.as_bytes(), s))),
        Request::Unseal { secret, sealed } => match sign::Key::from_secret(&secret) {
            Some(key) => answer(|r| &r.unseal, seal::unseal(&key, &sealed).and_then(|bytes| String::from_utf8(bytes).ok())),
            None => return fail("BAD_KEY", "this host's key is unreadable"),
        },
        Request::Outcome { id, status, state, answer: said, counted } => {
            let payload = json!({ "id": id, "status": status, "state": state, "answer": said, "counted": counted }).to_string();
            answer(|r| &r.outcome, ToSign { message: sign::outcome_message(&payload), payload })
        }
        Request::Grant { app, scope, asking, node, now, life_ms, token } => answer(|r| &r.grant, nodes::grant(&app, &scope, &asking, &node, now, life_ms, &token)),
        Request::Copies { app, holder, subjects, names } => answer(|r| &r.copies, with(&app, |p| nodes::copies(p, &app, &holder, &subjects, &names))?),
        Request::Carrying { app, scopes, names } => answer(|r| &r.carrying, with(&app, |p| nodes::carrying(p, &app, &scopes, &names))?),

        Request::Pass { app, scope, subject, node, now, life_ms } => answer(|r| &r.pass, present::pass(&app, &scope, &subject, &node, now, life_ms)),
        Request::Record { app, name, schema, state, node, subject, now } => answer(|r| &r.record, present::record(&app, &name, schema, &state, &node, &subject, now)),
        Request::Enrolment { app, node, now, life_ms } => answer(|r| &r.enrolment, present::enrolment(&app, &node, now, life_ms)),
        Request::Withdrawn { app, node, withdrawn, now } => answer(|r| &r.withdrawn, present::withdrawn(&app, &node, &withdrawn, now)),
        Request::OwnerOf { state, path } => answer(|r| &r.owner_of, present::owner_of(&state, &path)),
        Request::Presented { app, origin, presentation, at } => answer(|r| &r.presented, match present::read::<Presentation>(&presentation).ok_or_else(|| "what was shown is unreadable".to_string()).and_then(|p| present::check(&p, &app, &origin, at)) {
            Ok(shown) => Showing { presenter: Some(shown.presenter()), shown: Some(shown), refused: None },
            Err(refused) => Showing { shown: None, presenter: None, refused: Some(refused) },
        }),
        Request::Standing { shown, revoked, used_by, request } => answer(|r| &r.standing, present::standing(&shown, revoked, used_by.as_deref(), &request)),

        Request::Artifact { name, version, body } => answer(|r| &r.artifact, registry::artifact(&name, &version, &body).into()),
        Request::Listed { artifact, existing, development } => answer(|r| &r.listed, registry::listed(&artifact, existing.as_ref(), development).into()),
        Request::WebFile { manifest, name, page } => answer(|r| &r.web_file, registry::web_file(&manifest, &name, page)),
        Request::Based { page, base, head, at } => answer(|r| &r.based, registry::based(&page, &base, &registry::head(&head, &at))),
        Request::WellKnown { path } => answer(|r| &r.well_known, wellknown::asked(&path)),
        Request::KnownFiles { files } => answer(|r| &r.known_files, wellknown::files(&files).into()),
        Request::Trust { app, envelope, origin, had } => answer(|r| &r.trust, registry::trust(&app, &envelope, &origin, had.as_ref()).into()),
        Request::Manages { asked, operators, changed, teams, now } => answer(|r| &r.manages, manage::known(&asked, &operators, &changed.unwrap_or_default(), teams.as_deref(), now)),
        Request::OperatorsAre { operators, changed } => answer(|r| &r.operators_are, manage::operators_are(&operators, &changed.unwrap_or_default())),
        Request::ChangeOperators { operators, changed, by, change, now } => answer(|r| &r.change_operators, manage::change(&operators, &changed.unwrap_or_default(), &by, &change, now).into()),
        Request::MayNotManage { manager, method, parts, query } => answer(|r| &r.may_not_manage, manage::may_not(&manager, &method, &parts, &query)),
        Request::MayNotPublish { key, name, signer, known, latest } => answer(|r| &r.may_not_publish, manage::may_not_publish(&key, &name, signer.as_deref(), known.then_some(latest.as_deref()))),
        Request::NotTheirs { key, was, will, signers } => answer(|r| &r.not_theirs, manage::not_theirs(&key, was.as_ref(), will.as_ref(), &signers)),
        Request::Beyond { own, given } => answer(|r| &r.beyond, manage::beyond(&own, &given)),
        Request::NotTheirClaim { key, state, signer } => answer(|r| &r.not_their_claim, manage::not_their_claim(&key, &state, signer.as_deref())),
        Request::Share {} => answer(|r| &r.share, Share::default()),
        Request::Counted { may } => answer(|r| &r.counted, crate::limits::kind(may)),
        Request::Keypair { seed } => match sign::Key::from_secret(&seed) {
            Some(key) => answer(|r| &r.keypair, Keypair { key: key.public(), secret: key.secret() }),
            None => return fail("BAD_KEY", "a key is made from 32 random bytes, in base64"),
        },
        Request::Sign { secret, message } => match sign::Key::from_secret(&secret) {
            Some(key) => answer(|r| &r.sign, key.sign(&message)),
            None => return fail("BAD_KEY", "this host's key is unreadable"),
        },
        Request::Secrets { config } => {
            let mut names = Vec::new();
            registry::secrets(&config, &mut names);
            answer(|r| &r.secrets, names)
        }
        Request::Given { config } => answer(|r| &r.given, outside::given(&config)),
        Request::Renewed { configs, turns } => answer(|r| &r.renewed, registry::renewed(&configs, &turns)),
        Request::Fill { config, values } => answer(|r| &r.fill, registry::fill(&config, &values)),

        Request::ToolsAccess { authorization, key, issuer, resource, metadata, now } => answer(|r| &r.tools_access, tools::access(authorization.as_deref(), &key, &issuer, &resource, &metadata, now)),
        Request::ToolsMessage { text, version, tools: all, scopes, challenge } => answer(|r| &r.tools_message, tools::message(&text, version.as_deref(), all.as_deref(), &scopes, &challenge)),
        Request::ToolsResult { id, status, body } => answer(|r| &r.tools_result, tools::result(&id, status, &body)),
        Request::ToolsWays { tools: all, scopes, method, path } => answer(|r| &r.tools_ways, tools::ways(&all, &scopes, &method, &path)),
        Request::ToolsUse { tools: all, name, input } => answer(|r| &r.tools_use, tools::use_tool(&all, &name, &input)),
        Request::ToolsTold { tell, tool, input, status, answer: said } => answer(|r| &r.tools_told, tools::told(&tell, &tool, &input, status, &said)),
        Request::ToolsSign { key, issuer, grant, jti, seconds, now } => answer(|r| &r.tools_sign, tools::sign_token(&key, &issuer, &grant, &jti, seconds, now)),
        Request::ToolsClientUrl { id, dev } => answer(|r| &r.tools_client_url, tools::client_url(&id, dev).err()),
        Request::ToolsClient { id, document } => answer(|r| &r.tools_client, match tools::client_of(&id, &document) {
            Ok(client) => ClientChecked { client: Some(client), error: None },
            Err(error) => ClientChecked { client: None, error: Some(error) },
        }),
        Request::ToolsAuthorize { query, client, issuer, resources } => answer(|r| &r.tools_authorize, tools::authorize(&tools::query_of(&query), &client, &issuer, &resources)),
        Request::ToolsWaiting { key, waiting } => answer(|r| &r.tools_waiting, tools::waiting(&key, &waiting)),
        Request::ToolsWaited { key, app, token, now } => answer(|r| &r.tools_waited, tools::waited(&key, &app, &token, now)),
        Request::ToolsResourceMetadata { resource, issuer, name } => answer(|r| &r.tools_resource_metadata, tools::resource_metadata(&resource, &issuer, &name)),
        Request::ToolsServerMetadata { issuer } => answer(|r| &r.tools_server_metadata, tools::server_metadata(&issuer)),
        Request::ToolsConsent { pending, stays, request, brand, app, scope, acting } => answer(|r| &r.tools_consent, tools::consent_page(&pending, stays, &request, &brand, &app, &scope, &acting)),
        Request::ToolsRefusalPage { why } => answer(|r| &r.tools_refusal_page, tools::refusal_page(&why)),
        Request::ToolsRedirect { redirect, params } => answer(|r| &r.tools_redirect, tools::redirect_with(&redirect, &params.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>())),
        Request::ToolsQuery { query } => answer(|r| &r.tools_query, tools::query_of(&query)),
        Request::AssistantStays { said } => answer(|r| &r.assistant_stays, match assistants::stays(&said) {
            Ok(stays) => StaysSaid { stays: Some(stays), error: None },
            Err(error) => StaysSaid { stays: None, error: Some(error) },
        }),
        Request::AssistantsPlace { key, app, scope, subject } => answer(|r| &r.assistants_place, assistants::place(&key, &app, &scope, &subject)),
        Request::AssistantPass { key, app, pass } => answer(|r| &r.assistant_pass, assistants::pass(&key, &app, &pass)),
        Request::AssistantPassed { key, app, text } => answer(|r| &r.assistant_passed, assistants::passed(&key, &app, &text)),
        Request::AssistantLetIn { asked, subject, now } => answer(|r| &r.assistant_let_in, assistants::let_in(&asked, &subject, now)),
        Request::AssistantCame { kept, number, form, now } => answer(|r| &r.assistant_came, assistants::came(kept.as_ref(), number, &tools::query_of(&form), now)),
        Request::AssistantStands { kept, now } => answer(|r| &r.assistant_stands, kept.stands(now)),
        Request::AssistantGoes { kept } => answer(|r| &r.assistant_goes, kept.goes()),
        Request::AssistantsShown { kept, now } => answer(|r| &r.assistants_shown, kept.iter().filter_map(|it| it.shown(now)).collect()),
    })
}

/// One call, as bytes: what the WebAssembly interface hands over and takes back.
pub fn dispatch_bytes(request: &[u8]) -> Vec<u8> {
    let out = match serde_json::from_slice::<Request>(request) {
        Ok(request) => match run(request) {
            Ok(result) => json!({ "ok": result }),
            Err(error) => json!({ "error": error }),
        },
        Err(e) => json!({ "error": { "code": "BAD_REQUEST", "message": format!("the core does not understand this request: {e}") } }),
    };
    out.to_string().into_bytes()
}
