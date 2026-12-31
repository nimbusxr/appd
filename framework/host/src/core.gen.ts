// Generated from the core's Rust types (framework/core/src/bindings.rs). Do not edit:
// change the Rust type and run `mise run bindings`.

export type Added = { key: string, at: number, 
/**
 * Which operator did it: what they are called, and with which key.
 */
by: string, by_key: string, };

/**
 * What was asked, where nothing but which component serves it is to be known.
 */
export type Addressed = { subject: string | null, scope: string, method: string, 
/**
 * Within its scope, with its query.
 */
path: string, };

/**
 * What a node does with the application's addresses while it cannot reach the origin.
 */
export type Addresses = { 
/**
 * Answered by the node itself: a route of a component that runs on it.
 */
alone: number, 
/**
 * Kept without being run, and sent when the origin is back (`offline: queue`).
 */
kept: number, 
/**
 * Refused: its component does not run on the node, or never answers without the origin.
 */
refused: number, };

/**
 * Who a token is from and what it may do, or why it is not believed.
 */
export type Admitted = { grant: Grant | null, 
/**
 * 401, with the challenge that says where to be let in.
 */
refused: Answer | null, };

/**
 * What is run after a record was changed, as a manifest writes it: "Advance", or with what a node does.
 */
export type After = string | { run: string, 
/**
 * What an enrolled node the component is embedded on does while it cannot reach the origin. Left
 * out: it runs it too, there. "never": it does not.
 */
offline?: string, };

/**
 * The same, read.
 */
export type Afterwards = { run: string, offline?: string, };

/**
 * A change whose day is over, as a host has it written down.
 */
export type Aged = { id: string, print: string, end: End, };

/**
 * Who the operators are, who is none any more, and which change can be taken back.
 */
export type AllOperators = { operators: Array<Operator>, removed: Array<Gone>, last: string | null, };

/**
 * Whether something may be: `true`, or `{ "when": [...] }`, and then only while every
 * condition named there holds.
 *
 * A condition is a name an application made up ("is-admin", "company-device", "daylight").
 * Whether it holds is answered by a component of the application, which provides a capability
 * of that name: the host asks it, and it says yes or no. The engine gives a condition no
 * meaning. Nobody answers, or the answer fails: it does not hold.
 *
 * Once a composition is resolved, what stands here are the conditions' capability keys
 * ("main/cap:is-admin") in place of their names.
 */
export type Allow = boolean | { when: Array<string>, };

/**
 * An answer, ready to send.
 */
export type Answer = { status: number, type: string, body: string, headers: { [key in string]: string }, };

/**
 * One running variant of a split component, as the data path sees it.
 */
export type Arm = { 
/**
 * The variant's entry, e.g. "main/notes~next"; the component's own for its base.
 */
entry: string, 
/**
 * Who it is offered to; everyone when absent.
 */
audience: Audience | null, 
/**
 * On its way out: offered to nobody, still finishing what it started.
 */
leaving: boolean, };

/**
 * An artifact that is in order: what is said of it on the list, and what its code is kept under.
 */
export type Artifact = { name: string, version: string, 
/**
 * The fingerprint of its manifest, a line's end, and its binary (sign.rs, `digest`).
 */
digest: string, 
/**
 * Its manifest as that text.
 */
manifest: string, 
/**
 * How many bytes its binary is.
 */
bytes: number, 
/**
 * The team's public key, where they signed it.
 */
signer: string | null, signature: string | null, };

export type ArtifactRef = { name: string, version: string, digest: string, };

/**
 * One condition to ask, and whom.
 */
export type Ask = { key: string, 
/**
 * The condition as whoever named it wrote it.
 */
name: string, episode: string, entrypoint: string, };

/**
 * A request as a host heard it.
 */
export type Asked = { method: string, scope: string, 
/**
 * The path within the scope, without its query.
 */
path: string, 
/**
 * The query as it was written, without "?".
 */
query: string, 
/**
 * The body as text; it is JSON where it parses.
 */
body: string, 
/**
 * The forms of answer the asker takes, as its `accept` header said. One address can then
 * answer a browser with a page and a program with what the page is made of.
 */
accept?: string, 
/**
 * What the body is, as its `content-type` header said: two that read the same may mean something else, as the
 * kinds of patch do.
 */
contentType?: string, 
/**
 * Whoever asks is still there, for an answer that goes on: up to where they were told, and by whom (follows.rs).
 */
follows?: string, };

/**
 * Whether what a component asks now was asked already, where its request ran before, and what it is told then. `at`: the how manyeth
 * of all that was asked there, which is not told a second time.
 */
export type AskedBefore = { "is": "answer", at: number, value: JsonValue, } | { "is": "refusal", at: number, message: string, } | { "is": "again", at: number, name: string, } | { "is": "otherwise", message: string, } | { "is": "no" };

/**
 * What a component asked at a node, and what was answered: it goes to the origin with the request, whose run there is told the same.
 */
export type AskedOutside = { 
/**
 * The component that asked.
 */
by: string, system: string, 
/**
 * See [`print`].
 */
print: string, 
/**
 * It may have changed something there.
 */
changes: boolean, 
/**
 * Under which name it was asked. Empty: under none.
 */
name: string, 
/**
 * `Nothing`: it was asked, and nobody knows what became of it.
 */
heard: Heard, };

/**
 * Who a request is from, and whether its scope is closed to people it does not know.
 */
export type Asking = { subject: string | null, closed: boolean, 
/**
 * Why this request is believed of nobody, and answered so whatever route it is for: an
 * assistant's token used where it is no good (ADR 61).
 */
refused?: string, 
/**
 * The component that says who people are failed when it was asked, so that it cannot be told right now. That is
 * not nobody: they may well be signed in, and are neither told to sign in nor given what somebody new is.
 */
untold?: boolean, 
/**
 * They carry a session at a node that is cut off, and nobody there can say whose it is, or sign them in: only the origin
 * could. In a scope that is closed it cannot be told who they are then (`untold`). In one that is open to anybody they
 * look around as nobody, but where a component wants somebody they are not told to sign in ([`unplaced`]).
 */
alone?: boolean, 
/**
 * Set where it is an assistant that asks for them, or a tool of theirs that is used: the addresses
 * of the tools it can be for. It is served what they lead to, and nothing else.
 */
tools?: Array<string>, 
/**
 * See [`Who::holds`].
 */
holds?: Array<string>, };

/**
 * What one request gets of one split component.
 */
export type Assigned = { 
/**
 * The arm that serves this request.
 */
arm: string, 
/**
 * Whether the request is in that arm's audience. Outside it, the request is offered
 * nothing new, and still reaches whatever the arm keeps for work already started.
 */
offered: boolean, };

/**
 * An assistant, as a component is told of it that shows somebody whom they let in.
 */
export type Assistant = { id: string, 
/**
 * What it calls itself. Anybody can call themselves so: who it is, is its address.
 */
name: string, address: string, 
/**
 * The shell whose tools it uses.
 */
shell: string, 
/**
 * It may change something with them, and not only look.
 */
acts: boolean, since: number, used: number, 
/**
 * When it has to ask again, however much it is used.
 */
ends: number, };

/**
 * Who a component, or one variant of it, is offered to. A request carries a subject (an
 * account, a session); a subject is in the audience when it is listed, or when a stable hash
 * of it falls inside the share. A request with no subject is in no audience.
 */
export type Audience = { 
/**
 * Share of all subjects, 0 to 100. Raising it keeps everyone who was already inside.
 */
percent: number, 
/**
 * Subjects that are always inside.
 */
subjects: Array<string>, };

/**
 * One that was added, under the name that it was given: one certificate, or several from one file.
 */
export type Authority = { name: string, 
/**
 * The certificates (PEM), and nothing else that stood in that file.
 */
text: string, certificates: Array<Certificate>, };

/**
 * What an authorization request comes to: one to show the person, or an error. Where the
 * redirect is known to be the client's, the error goes back there; otherwise it is shown.
 */
export type Authorizing = { pending: Pending | null, 
/**
 * Where to send the browser with the error.
 */
back: string | null, 
/**
 * The error, shown here.
 */
shown: string | null, };

/**
 * What became of one that was begun.
 */
export type Became = { status: number, answer: string, 
/**
 * The origin's word on it, as it says it to one that comes by itself (`x-appd-replay`). None: nothing yet.
 */
is: string | null, 
/**
 * Whose count of it stands (`x-appd-counted`).
 */
counted: string | null, 
/**
 * It is known in a moment, or something could not be reached: that it came to nothing says nothing of the change.
 */
again: boolean, };

export type Before = { added: { [key in string]: Added }, removed: { [key in string]: Removed }, 
/**
 * The change since, in words: "add robin".
 */
did: string, };

/**
 * What the ledger has written down about a request.
 */
export type Begun = { print: string, 
/**
 * When it was first begun, and when its newest run was (0: that run is known to be over).
 */
first: number, began: number, 
/**
 * When that run last asked a system outside (0: it did not, as far as is known).
 */
asked: number, ended: boolean, };

/**
 * Some numbers of one sequence, given to one node: `from` up to but not including `to`.
 */
export type Block = { 
/**
 * The sequence: "{scope}/sequence:{name}".
 */
key: string, from: number, to: number, };

export type BodyDigest = { 
/**
 * As WebCrypto calls it: "SHA-256" or "SHA-512".
 */
algorithm: string, 
/**
 * In base64.
 */
value: string, };

/**
 * Whether a run that a node brings is made.
 */
export type Brings = { "is": "run", owed: Owed, } | { "is": "later" } | { "is": "no" };

/**
 * What became of a run that a node made already.
 */
export type Brought = "waits" | { "goes": string };

/**
 * What comes of a pass.
 */
export type Came = { 
/**
 * What is to be kept from now on, where that is something else than before.
 */
kept: LetIn | null, 
/**
 * What it gets a token for, and for how many seconds. The next pass goes with it.
 */
grant: Grant | null, seconds: number, error: JsonValue | null, };

/**
 * What a host goes by while it reads a request.
 */
export type Carries = { most: number, passes: number, refusal: Answer, };

/**
 * What is kept for one key of a record's state.
 */
export type Cell = { "as": "counter", up: { [key in string]: number }, down: { [key in string]: number }, } | { "as": "fields", fields: { [key in string]: Written }, } | { "as": "last", last: Written, } | { "as": "least", value: number, } | { "as": "most", value: number, } | { "as": "union", items: { [key in string]: JsonValue }, };

/**
 * What may be told of a certificate.
 */
export type Certificate = { 
/**
 * Whose it is, as it says itself.
 */
name: string, until: string, 
/**
 * As `openssl x509 -fingerprint -sha256` says it.
 */
fingerprint: string, };

/**
 * What an operator asks to have changed about it.
 */
export type Change = { "do": "add", name: string, key: string, } | { "do": "remove", name: string, } | { "do": "back" };

/**
 * What came of it.
 */
export type Changed = { 
/**
 * This is to be kept. None: it was so already.
 */
keep: Operators | null, 
/**
 * What was done, in words.
 */
did: string, 
/**
 * Who is an operator now because whoever was removed had added them. If the key was in somebody else's hands, one of these may be theirs.
 */
theirs: Array<string>, };

/**
 * Something that was checked: it is fine, or this is what is wrong with it.
 */
export type Checked<T> = { ok: T | null, error: Problem | null, };

/**
 * The episode that wants to operate on an entity.
 */
export type Claimant = { episode: string, entry: string, seq: number, 
/**
 * "name@version".
 */
artifact: string, 
/**
 * The schema this episode stores the kind at, and the older ones it can read.
 */
schema: number, reads: Array<number>, 
/**
 * How long the kind stays, by this episode: see `EntityDecl::keep`. In seconds.
 */
keep?: number, 
/**
 * Still part of the composition, or only finishing work.
 */
live: boolean, 
/**
 * "kind/id", for messages.
 */
entity: string, };

/**
 * What a client says it is, in its Client ID Metadata Document.
 */
export type Client = { id: string, name: string, redirects: Array<string>, };

/**
 * A client's document, read: the client, or what is wrong with it.
 */
export type ClientChecked = { client: Client | null, error: string | null, };

/**
 * What became of a request that was run.
 */
export type Closed = { 
/**
 * "applied"; one of the three that make a claim of it, "refused", "held" and "failed"; or "again": what serves
 * it broke down, which is no answer. The node is not told that anything became of it, and sends it again.
 */
state: string, 
/**
 * Why it is a claim, for whoever settles it.
 */
reason: string | null, 
/**
 * What whoever made it is told, where that is not what the component said.
 */
answer: string | null, };

/**
 * When a node last asked the origin for what it should hold, and which composition it said it had.
 */
export type Contact = { has: number | null, asked: number, };

export type Copies = { allowed: Array<Copy>, refused: Array<string>, };

/**
 * One stored thing a node may hold a copy of.
 */
export type Copy = { name: string, scope: string, kind: string, id: string, 
/**
 * The episode whose component implements its kind.
 */
episode: string, 
/**
 * The kind is settled by merge, and the node is one that takes part: how each key merges.
 */
merge?: { [key in string]: string }, 
/**
 * For somebody's own node: the copy is its person's own, and that person is this one. The
 * origin signs such a copy, so the node can show it to someone who cannot ask the origin.
 */
of?: string, 
/**
 * For somebody's own node: the copy may be held only if the entity's own state says, here,
 * that it belongs to one of the people using the node (`present::owner_of`). Whoever
 * holds the state checks that.
 */
owner?: string, };

/**
 * Who may hold a copy of a record away from the origin: see [`EntityDecl::copy`].
 */
export type Copying = Own | Allow;

/**
 * Who served a request, or counted something in it.
 */
export type Counted = { by: string, version: string, arms: { [key in string]: string }, };

/**
 * What whoever looks for a ring does next.
 */
export type Crossing = { "is": "unseen", records: Array<string>, } | { "is": "ring", gives: boolean, way: string, } | { "is": "none" };

/**
 * Everything the host keeps about a record settled by merge.
 */
export type Doc = { keys: { [key in string]: Cell }, };

/**
 * What is to be run in every scope with nobody asking: where, and how often. A component that
 * is split is run once, as itself: nobody asks, so there is nobody to be on either side.
 */
export type Due = { scope: string, path: string, seconds: number, offline?: string, };

/**
 * How a change ended, to be remembered after its day.
 */
export type End = { "answered": number } | { "nothing": number } | "halfDone" | "settled";

/**
 * A node the operator enrolled: the name they gave it, its key, and the scopes whose
 * components and data it may hold. Somebody's own node is not enrolled: anyone may have one.
 */
export type Enrolled = { name: string, key: string, scopes: Array<string>, 
/**
 * How long it goes on by itself after it last reached the origin, in milliseconds. Then it
 * answers nothing until it has reached it again. Left out: as long as the origin says for
 * every node.
 */
alone?: number, 
/**
 * The systems outside that it asks by itself, by the names compositions have for them: a printer beside it, a provider for
 * which it was given a key of its own. What it says that one of these answered is believed, and of no other.
 */
asks?: Array<string>, 
/**
 * The scopes it was enrolled for before and no longer is, and until when it may have worked in each, not having heard of that: the
 * origin's last word that named the scope was good for as long. It is given nothing of them any more. What it did there until then
 * counts as what it does in its own (`worked_in`).
 */
left?: { [key in string]: number }, };

/**
 * How a request entered, beside who made it.
 */
export type Entered = { 
/**
 * See [`Who::watch`].
 */
watch: string | null, 
/**
 * See [`Who::replay`].
 */
replay: string | null, 
/**
 * See [`Who::look`].
 */
look?: string, 
/**
 * See [`Who::carried`].
 */
carried: Array<string>, 
/**
 * See [`Who::followed`].
 */
followed: Array<string>, 
/**
 * See [`Who::presented`].
 */
presented?: Presenter, 
/**
 * The request is run, or was first run, at a node that could not reach the origin.
 */
away: boolean, };

export type EntityDecl = { 
/**
 * The number of the form its state is in. Raise it when a new version of the component writes
 * something that an older one could not read.
 */
schema: number, 
/**
 * Older numbers this version can still read.
 */
reads: Array<number>, 
/**
 * Which device may hold a copy of an entity of this kind. Left out: none. `true`: any
 * whose own requests reach the entity. With `when`: only one those conditions hold for.
 * Or, for a record that is a person's own: "subject", a node the operator enrolled and one
 * of the person whose id the entity's id is; "owner", the first and one of the person the
 * entity's own state names (see `owner`). A copy that is a person's own is signed by the
 * origin for their node, so it can show it to someone who cannot ask the origin.
 */
copy?: Copying, 
/**
 * For `copy: "owner"`: where the entity's state names the person it belongs to, as a
 * state key and a path into its value: "note.author.id".
 */
owner?: string, 
/**
 * Where an entity of this kind may begin while the origin cannot be reached. Left out:
 * only at the origin, and a node that holds no copy of one says it is not there. `true`:
 * at any node. With `when`: at one those conditions hold for. A node cannot tell an entity
 * that was never made from one it was not given, so this is for kinds whose ids are made
 * where the entity begins (a session, a draft), not ones people look up.
 */
begin?: Allow, 
/**
 * Left out: an entity of this kind has one authority, the origin, and what a node writes
 * to its copy is a guess until the origin has run the same request. Given: the kind is
 * settled by merge instead. Every node the operator enrolled writes its own copy, copies
 * are exchanged in any order between any of them, and all arrive at the same record. It
 * says, for each key of the entity's state, how two copies of it come together: counter,
 * fields, last, most, least or union; "*" is every key not named (left out: last). A
 * merge cannot refuse, so two nodes that cannot reach each other can both lend the last
 * copy of a book: this is for records where being briefly wrong is better than waiting.
 */
merge?: { [key in string]: string }, 
/**
 * How long an entity of this kind stays after its last change: "10m", "6h", "30d". Then all of
 * it is deleted, and its copies when the nodes that hold one next ask. Looking at one does not
 * count. Left out: it stays until the component deletes everything in it. Where versions of the
 * component that run beside each other do not say the same, the longest holds. Not for a kind
 * that is settled by merge: a node that is cut off may still be writing to its copy.
 */
keep?: string, 
/**
 * What is run after an entity of this kind was changed: an entrypoint of this component, asked by nobody, with
 * `{ "kind", "id" }`. It is run at least once after every change, whatever breaks down meanwhile, one at a time for each
 * entity, and again until it succeeds. Changes that come before it begins share one, and what it changes in
 * the entity itself is followed by none. An enrolled node that is cut off runs it for what was changed there, unless
 * it is `{ "run": …, "offline": "never" }`; what was changed on somebody's own device is followed by it at the origin, once that
 * has arrived. Not for a kind that is settled by merge.
 */
after?: After, };

export type EntityKind = { schema: number, reads: Array<number>, 
/**
 * See [`EntityDecl::copy`].
 */
copy?: Copying, 
/**
 * See [`EntityDecl::owner`].
 */
owner?: string, 
/**
 * See [`EntityDecl::begin`].
 */
begin?: Allow, 
/**
 * See [`EntityDecl::merge`].
 */
merge?: { [key in string]: string }, 
/**
 * See [`EntityDecl::keep`]. In seconds.
 */
keep?: number, 
/**
 * See [`EntityDecl::after`].
 */
after?: Afterwards, };

/**
 * One entry of a declarative composition: "this scope runs this artifact".
 */
export type EntrySpec = { 
/**
 * Which component, and which version of it.
 */
artifact: ArtifactRef, manifest: Manifest, 
/**
 * The settings its code is given. A system that it asks is under `outside`, by the name its code has for it: the address (`url`), and
 * the name of the key it is asked with (`"key": { "$secret": "texts/key" }`), or a list of up to four, which are tried in this order
 * where the system does not take one. The code is told neither. A system without an address, `"printer": {}`, is asked by a server that
 * was enrolled to ask it, and has the address in a file of its own.
 *
 * Three more things can be said of such a system. `publicKey`, in place of `key`, is a key that anybody may see, written out.
 * `embed` has devices ask it by themselves while they have no connection: `true`, `{ "when": ["<condition>", ...] }` for those a
 * condition holds for, or `{ "url": "http://printer.local", "when": [...] }` where they find it at another address. One with a `key` is
 * asked by no device. `"idempotent": true` says that it does a thing once, however often it is asked with the same
 * `Idempotency-Key`: so it is asked again where nobody knows whether it was done.
 */
config: JsonValue, 
/**
 * Offered to these subjects only; to everyone when left out. Changing it restarts nothing.
 */
audience?: Audience, 
/**
 * Variants by name. A request gets the first variant, in name order, whose audience it is
 * in; otherwise the component itself.
 */
variants?: { [key in string]: VariantSpec }, 
/**
 * What must hold besides, in this application, each time this component is used: added to
 * what its team says (`when` in its manifest), never in place of it.
 */
when?: Array<string>, 
/**
 * Holds this component back from where its team says it may be embedded
 * (`embed` in its manifest): `false`, and it runs at the origin only; `{ "when": [...] }`, and
 * those conditions must hold too. Left out: it is embedded wherever its team says. Changing
 * it restarts nothing at the origin.
 */
embed?: Allow, 
/**
 * How much of the machine it may take for one request, where that is more or less than
 * usual. Changing it restarts nothing.
 */
limits?: Limits, 
/**
 * The web app a browser is given at this component's addresses: an artifact of its own, made
 * of files. The component answers what their page then asks for. Changing it restarts nothing.
 */
web?: ArtifactRef, };

/**
 * One installed fiber's current episode, as the data path sees it.
 */
export type EpisodeView = { key: string, entry: string, scope: string, name: string, 
/**
 * The component this fiber is, is a variant of, or was installed under: "scope/name".
 */
family: string, 
/**
 * Which variant of that component: the entry of the fiber itself, or of its outermost parent.
 */
arm: string, 
/**
 * Episode sequence number; a fencing token for the entity kinds this episode owns.
 */
seq: number, 
/**
 * Active, or unloading: on its way out but still serving.
 */
state: Lifecycle, artifact: ArtifactRef, config: JsonValue, 
/**
 * capability name -> the episode providing it to this one, and the entrypoint to call.
 */
view: { [key in string]: Target }, 
/**
 * What it could use and goes without, since nobody offers it: see [`crate::Manifest::optional`].
 */
without?: Array<string>, provides: { [key in string]: Provides }, entities: { [key in string]: EntityKind }, 
/**
 * The keys of the conditions that must hold each time it is used: see [`Manifest::when`].
 */
when?: Array<string>, 
/**
 * Whether it is embedded: `true`, on any device; with conditions (by key), on one they
 * hold for. Left out: on none. See [`crate::desired::Embedding`].
 */
embed?: Allow, 
/**
 * What it may take of the machine for one request.
 */
limits: Share, 
/**
 * What its team says of that: see [`Manifest::embed`].
 */
may?: Allow, 
/**
 * Why it is embedded on less than its team says: "composition" (the composition holds it
 * back), "secret" (its configuration names one, and a secret never leaves the origin), or "key" (something in it looks like one, written out).
 */
held?: string, 
/**
 * Where it is embedded all the same, if it is held back for a secret.
 */
keyed?: Keyed, 
/**
 * The systems outside that devices may ask by themselves: name -> on which ([`crate::off_origin`]).
 */
outside?: { [key in string]: Allow }, 
/**
 * The files a browser is given at its addresses: see [`crate::EntrySpec::web`].
 */
web?: ArtifactRef, 
/**
 * The numbers this component hands out in order: name -> how many an enrolled node is
 * given at a time. See [`Manifest::sequences`].
 */
sequences?: { [key in string]: number }, 
/**
 * What it counts: name -> what that is. See [`Manifest::counts`].
 */
counts?: { [key in string]: string }, 
/**
 * What is run of it with nobody asking. See [`Manifest::every`].
 */
every?: { [key in string]: Wake }, 
/**
 * A secret that its own configuration names was changed since it was installed: the number of that change. Whoever keeps the
 * configuration with its secrets in makes it anew when this is higher. The host puts it here, the engine knows of none (ADR 160).
 */
renewed?: number, };

/**
 * What a component says happened, as others are told: `by` whom, by the name another application knows it by,
 * whichever variant of it this is; `kind`, what it was (`loan.returned`); `key`, what it was about, the same for all
 * that happens to one thing; and what there is to say of it, as JSON.
 */
export type Event = { by: string, kind: string, key: string, data: string, };

/**
 * How often, as a manifest writes it: "1m", or with what a node does.
 */
export type Every = string | { each: string, 
/**
 * What an enrolled node the component is embedded on does while it cannot reach the
 * origin. Left out: it runs it too, there. "never": it does not.
 */
offline?: string, };

/**
 * What is already published under a name and version.
 */
export type Existing = { digest: string, signer: string | null, };

/**
 * What is to become of it.
 */
export type Fate = { "is": "stays" } | { "is": "until", at: number, } | { "is": "ends", at: number, } | { "is": "goes" };

/**
 * How many fell into each step, for one address: of those that were answered, refused and
 * failed, and of those that arrived late ([`LATE`]). The steps at the end with none are left out.
 */
export type Fell = { answered: Array<number>, refused: Array<number>, failed: Array<number>, late: Array<number>, };

/**
 * Who wants an answer that goes on, and for how many there is room.
 */
export type Follower = { 
/**
 * The same for all that count as one, and it says nothing of who that is. None: nothing tells them from
 * others, and they count among all.
 */
whose: string | null, room: Room, };

/**
 * What is there of an entity.
 */
export type Found = { 
/**
 * Whether its component has anything stored in it.
 */
any: boolean, 
/**
 * Whether there is a record of who wrote what (merge.rs), which says what was deleted as well.
 */
record: boolean, 
/**
 * Until when it may have changed, as far as that was noted.
 */
changed: number | null, 
/**
 * When an operation last said something that was kept.
 */
said: number | null, };

export type Gone = { name: string, key: string, at: number, by: string, };

export type Graced = { expiresAt: number, 
/**
 * What it had registered with others, by the table it was in. Nobody finds it there any more;
 * a request that had, before it left, can still call it.
 */
registered?: { [key in string]: Array<TableEntry> }, key: string, entry: string, scope: string, name: string, 
/**
 * The component this fiber is, is a variant of, or was installed under: "scope/name".
 */
family: string, 
/**
 * Which variant of that component: the entry of the fiber itself, or of its outermost parent.
 */
arm: string, 
/**
 * Episode sequence number; a fencing token for the entity kinds this episode owns.
 */
seq: number, 
/**
 * Active, or unloading: on its way out but still serving.
 */
state: Lifecycle, artifact: ArtifactRef, config: JsonValue, 
/**
 * capability name -> the episode providing it to this one, and the entrypoint to call.
 */
view: { [key in string]: Target }, 
/**
 * What it could use and goes without, since nobody offers it: see [`crate::Manifest::optional`].
 */
without?: Array<string>, provides: { [key in string]: Provides }, entities: { [key in string]: EntityKind }, 
/**
 * The keys of the conditions that must hold each time it is used: see [`Manifest::when`].
 */
when?: Array<string>, 
/**
 * Whether it is embedded: `true`, on any device; with conditions (by key), on one they
 * hold for. Left out: on none. See [`crate::desired::Embedding`].
 */
embed?: Allow, 
/**
 * What it may take of the machine for one request.
 */
limits: Share, 
/**
 * What its team says of that: see [`Manifest::embed`].
 */
may?: Allow, 
/**
 * Why it is embedded on less than its team says: "composition" (the composition holds it
 * back), "secret" (its configuration names one, and a secret never leaves the origin), or "key" (something in it looks like one, written out).
 */
held?: string, 
/**
 * Where it is embedded all the same, if it is held back for a secret.
 */
keyed?: Keyed, 
/**
 * The systems outside that devices may ask by themselves: name -> on which ([`crate::off_origin`]).
 */
outside?: { [key in string]: Allow }, 
/**
 * The files a browser is given at its addresses: see [`crate::EntrySpec::web`].
 */
web?: ArtifactRef, 
/**
 * The numbers this component hands out in order: name -> how many an enrolled node is
 * given at a time. See [`Manifest::sequences`].
 */
sequences?: { [key in string]: number }, 
/**
 * What it counts: name -> what that is. See [`Manifest::counts`].
 */
counts?: { [key in string]: string }, 
/**
 * What is run of it with nobody asking. See [`Manifest::every`].
 */
every?: { [key in string]: Wake }, 
/**
 * A secret that its own configuration names was changed since it was installed: the number of that change. Whoever keeps the
 * configuration with its secrets in makes it anew when this is higher. The host puts it here, the engine knows of none (ADR 160).
 */
renewed?: number, };

/**
 * What a token is given for.
 */
export type Grant = { 
/**
 * The grant's id: what the person cuts off, and what every token of it names.
 */
grant: string, subject: string, client: string, scopes: Array<string>, 
/**
 * The MCP address it is for.
 */
resource: string, };

/**
 * What an enrolled node measured while it answered by itself, as it hands it over.
 */
export type Handed = { 
/**
 * Whoever numbers them: the node, and the storage it numbers them in.
 */
who: string, n: number, rows: Array<Row>, };

/**
 * What a component was told by a system outside.
 */
export type Heard = { "is": "answer", value: JsonValue, } | { "is": "refusal", message: string, } | { "is": "nothing" };

/**
 * A request that is not run, and kept as a claim. "held": whoever made it is not who is asking now; it is looked at again
 * when it is sent again. "refused": nobody will be.
 */
export type Held = { state: string, status: number, answer: string, reason: string, };

/**
 * Whose a bundle is, and what holds for them.
 */
export type Holder = { scopes: Array<string> | null, held: { [key in string]: Array<string> }, 
/**
 * See [`Enrolled::asks`]. Somebody's own node has none.
 */
asks?: Array<string>, };

/**
 * What a node holds of an application, and what it cannot do while it cannot reach the
 * origin. Said from the published composition, by the rules a node is served by.
 */
export type Holding = { 
/**
 * The scopes the node was enrolled for. `None`: nobody enrolled it, and it is somebody's own.
 */
scopes: Array<string> | null, 
/**
 * The systems outside that it was enrolled to ask by itself.
 */
asks?: Array<string>, 
/**
 * The names of the conditions that decide what a node holds, and hold for this one.
 */
holds: Array<string>, 
/**
 * scope -> component -> how it stands here.
 */
parts: { [key in string]: { [key in string]: Part } }, addresses: Addresses, 
/**
 * What a component that runs here goes without: a call to it, or a read of it, is refused
 * as offline, and what asked decides what that means.
 */
without: Array<Lack>, 
/**
 * What a component that does not run here put on one that does, and has to answer for
 * itself (a panel it draws, a tool it runs): the one that asks it is told it is offline,
 * and leaves it out. What it put there that is only said (a screen's address, a way in)
 * is in the composition every node has, and stays.
 */
leftOut: Array<Lack>, };

/**
 * The component a scope's requests are identified by: the one that provides `identity` there,
 * or the one its components were given when they asked for it (an import).
 */
export type Identity = { episode: string, entrypoint: string, };

/**
 * An operation on a record that was asked for from within others, and has not begun.
 */
export type InLine = { 
/**
 * It is part of a change. Whoever only looks has done nothing yet that would have to be done again.
 */
changes: boolean, 
/**
 * Another one for each run of a request, by chance: so that it is not the same request that gives way each time.
 */
name: string, 
/**
 * The records that its request is in, the outermost first, and last the one it waits for.
 */
records: Array<string>, };

/**
 * Two copies of a record, together: the record, the state it now reads as, and whether
 * that is anything other than what mine read as.
 */
export type Joined = { doc: Doc, state: Array<Stored>, changed: boolean, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

/**
 * How long what is kept of an entity stays, in milliseconds.
 */
export type Keeps = { 
/**
 * What an operation said, for a change that may still be gone on with (once.rs).
 */
said: number, 
/**
 * Where its kind has an end: that the entity changed is noted this often at most, so that most changes
 * write nothing more for it. What is noted is until when it may have changed, then: so it never ends early.
 */
noted: number | null, 
/**
 * So long after a change that is noted it ends.
 */
ends: number | null, };

/**
 * A component whose configuration names keys, and only for systems outside. A machine that the operator enrolled to ask all of these
 * has keys of its own for them, so it may run it. (An appd that does not know this leaves the component at the origin.)
 */
export type Keyed = { 
/**
 * What must hold for that machine besides.
 */
embed: Allow, systems: Array<string>, };

export type Keypair = { key: string, secret: string, };

/**
 * What a request comes to.
 */
export type Known = { "is": "manager", manager: Manager, } | { "is": "stranger" } | { "is": "refused", code: string, message: string, };

/**
 * A file as it is kept and handed out.
 */
export type KnownFile = { type: string, text: string, 
/**
 * Is it to be at the root too, and not only at the application's own address?
 */
root: boolean, };

/**
 * Something a node goes without while it cannot reach the origin.
 */
export type Lack = { scope: string, component: string, what: string, why: string, };

/**
 * Where a request made with an assistant's token may lead, or why nowhere.
 */
export type Led = { 
/**
 * The addresses of the tools it can be for ("/notes/{id}"). See [`strays`].
 */
ways: Array<string>, refused: string | null, };

/**
 * What is kept of an assistant that somebody let in.
 */
export type LetIn = { 
/**
 * The one of the question the person answered, so that a question is answered once.
 */
id: string, subject: string, 
/**
 * The address that says who it is, and what it calls itself there.
 */
client: string, name: string, scopes: Array<string>, 
/**
 * The MCP address it was let in to.
 */
resource: string, 
/**
 * What whoever comes with the code has to know besides: where it was sent to, and what the challenge was made from.
 * Nothing, once it came.
 */
redirect: string, challenge: string, stays: Stays, made: number, 
/**
 * When it last changed its pass: every ten minutes, while it is used.
 */
used: number, 
/**
 * Which pass is good, and until when. The first is the code.
 */
pass: number, until: number, 
/**
 * Since when it is let in no more, though its time is not over.
 */
cut: number | null, };

export type Lifecycle = "inactive" | "reloading" | "active" | "unloading";

/**
 * How much of the machine a component may take for one request, where its composition says
 * something else than a host does by itself (framework/core/src/limits.rs). Left out: what the host does.
 */
export type Limits = { 
/**
 * How long it may compute, in millions of steps. A step is about one instruction of its compiled code, such as adding two
 * numbers: 2,000 million of them take about a tenth of a second. What it waits for is not counted.
 */
steps?: number, 
/**
 * How much memory an instance of it may have, in megabytes.
 */
memory?: number, };

/**
 * Where a component is connected to a system that does not speak HTTP.
 */
export type Line = { 
/**
 * One of these: the first that takes the connection.
 */
addresses: Array<string>, 
/**
 * What is said there is encrypted, and the other side shows whose it is.
 */
tls: boolean, 
/**
 * As it is where the certificate that is shown there, or the one it shows, is not like everybody's.
 */
through: Tls | null, 
/**
 * Whom the component signs in as, and in which way if the composition says so (passwords.rs). With what, it is not told.
 */
user: string | null, mechanism: string | null, };

/**
 * Whether an artifact is new on the list, and who signed it: now, or before.
 */
export type Listed = { created: boolean, signer: string | null, 
/**
 * The version that the build which had this one until now is listed under from now on.
 */
before: string | null, };

/**
 * Whoever manages this host, by the key they hold.
 */
export type Manager = { 
/**
 * What the operator that named the key calls it.
 */
who: string, key: string, 
/**
 * The applications that trust it, where it is a team's. None: it is an operator's.
 */
team: Array<string> | null, 
/**
 * It may only look, as its token says.
 */
look: boolean, 
/**
 * It is only for this application, as its token says.
 */
app: string | null, 
/**
 * What this request alone was signed with. None: it was not signed, but carried a token.
 */
nonce: string | null, 
/**
 * What the body has to come to, if it was signed.
 */
digest: BodyDigest | null, };

/**
 * A request of the management API, before anything of its body is read.
 */
export type Managing = { method: string, scheme: string, 
/**
 * The host it was sent to, with its port.
 */
authority: string, 
/**
 * The path and the query as they were sent, the query without its "?".
 */
path: string, query: string, 
/**
 * Its headers, by their names in small letters.
 */
headers: { [key in string]: string }, 
/**
 * It has a body.
 */
body: boolean, };

/**
 * What a component artifact declares about itself. Read without running its code.
 */
export type Manifest = { 
/**
 * Its name: lowercase letters, digits, dots and dashes.
 */
name: string, 
/**
 * Its version, as three numbers: "1.0.0". What was published under one never changes. Only a host
 * that `appd dev` started takes what was saved last under the same number.
 */
version: string, 
/**
 * What it needs of other components: the capability's name -> which versions of it will do
 * ("^1.0.0"). It waits until all of them are there, and stops when one goes.
 */
requires: { [key in string]: string }, 
/**
 * What it can do without, written as `requires` is. Where a component is installed that offers it, it waits for that one
 * as for anything it requires. Where none is, it runs all the same: a call is answered with a 404, a list of what was added
 * there is empty, and what it adds itself is added once somebody offers it.
 */
optional?: { [key in string]: string }, 
/**
 * What it offers other components: a capability's name -> its version, the entrypoint that
 * answers for it, and what others may add to it.
 */
provides: { [key in string]: Provided }, 
/**
 * The addresses it answers. A second component of the same scope that says the same address
 * is refused, before anything of it runs.
 */
routes: Array<Route>, 
/**
 * The kinds of record it keeps. Only this component reads and changes them; others ask it.
 */
entities: { [key in string]: EntityDecl }, 
/**
 * The entrypoint that is run once when the component starts, to add to what other components
 * offer. What it added is taken away again when the component goes.
 */
activate: string | null, 
/**
 * `true`: when it is removed it goes on answering until all is finished that it said it still
 * has to do.
 */
drain: boolean, 
/**
 * What must hold each time this component is used, wherever it runs: the conditions, by
 * name (see [`Allow`]). Left out: nothing. The component does no checking itself: the host
 * asks before it runs, and asks again at the origin for what was done at a node.
 */
when?: Array<string>, 
/**
 * Whether this component may be embedded: copied to a device, so that it goes on
 * answering when the origin cannot be reached. Its team says so. `true`: to any device.
 * With `when`: only to one those conditions hold for. Left out: it runs at the origin only.
 */
embed?: Allow, 
/**
 * What a node this component is embedded on reads ahead, so that it holds a copy of what
 * the component will need when the origin cannot be reached: paths of its own routes,
 * where ":subject" stands for whoever is using the node.
 */
warm?: Array<string>, 
/**
 * The numbers this component hands out in order (the next ticket's, say): name ->
 * how they are handed out. One counter for each, kept by the host, shared by every
 * variant of the component.
 */
sequences?: { [key in string]: Sequence }, 
/**
 * What this component counts: name -> what it is, for people to read ("Notes written").
 * The host keeps the numbers, by when, by the version that counted, and by which version
 * of every split component the person who made the request was given.
 */
counts?: { [key in string]: string }, 
/**
 * What is to be run of this component with nobody asking: entrypoint -> how often ("30s",
 * "1m", "6h", "1d"). It is for what nobody would come and ask about: that something did
 * not happen. The host runs it as nobody, once each time, for as long as the component is
 * installed; times that passed while nothing ran are not made up for. The first time comes within one
 * interval. When in the interval it is differs from application to application, and stays the same: "1m" does not
 * mean the full minute, nor "1d" midnight.
 */
every?: { [key in string]: Every }, 
/**
 * The entries this component owns among what others add to a capability, where the
 * operation allows one owner for each id (`exclusive`): capability ->
 * operation -> ids. A claim is held like a route: a second claimant is refused, whole,
 * before anything runs. Registering such an entry without claiming it is refused too.
 */
claims?: { [key in string]: { [key in string]: Array<string> } }, };

/**
 * What an MCP message comes to: an answer now, or a request to make first (`call`), whose
 * answer `result` turns into the reply.
 */
export type McpStep = { reply: Answer | null, call: ToolCall | null, };

export type Means = { 
/**
 * It only looks. Anything else is a change.
 */
looks: boolean, 
/**
 * It has a body that is read.
 */
carries: boolean, };

/**
 * One request that was answered.
 */
export type Measured = { 
/**
 * When.
 */
at: number, 
/**
 * The component that served it, and what the request was given of what is split.
 */
counted: Counted, 
/**
 * The address as its manifest writes it: "GET /notes/:id".
 */
address: string, 
/**
 * Where it was answered: a region of the origin, or [`NODES`].
 */
place: string, status: number, 
/**
 * How long that took whoever asked. For what was done with no connection (`late`), how long
 * it took to arrive.
 */
ms: number, late?: boolean, };

/**
 * Why a composition is refused for what it says of keys and passwords.
 */
export type Miswritten = { code: string, message: string, };

/**
 * The system as it is asked now, and a line for whoever runs this that says so. No key is in that, only what each is called.
 */
export type Next = { to: JsonValue, says: string, };

/**
 * A request as a node signed it.
 */
export type NodeAsked = { key: string, time: number, method: string, path: string, body: string, signature: string, };

/**
 * An enrolled node, as somebody sees it who may see the nodes of these scopes.
 */
export type NodeSeen = { name: string, 
/**
 * Of the scopes it was enrolled for, those one may see.
 */
scopes: Array<string>, 
/**
 * When it last asked. None: it never did. A node that asks all the time is written down once
 * a minute, so this may be a minute behind.
 */
asked: number | null, 
/**
 * It had, when it last asked, the composition that is published now.
 */
current: boolean, };

export type Once = { 
/**
 * The request, as the ledger knows it.
 */
id: string, 
/**
 * What it asks for: the same id with another of these is another request.
 */
print: string, };

/**
 * What was established before the request is run.
 */
export type Opened = { 
/**
 * The clock readings and ids to hand out again. Taken only from a node the operator
 * enrolled for this scope: then what was made there, a session or a record, is made at the
 * origin the same. A device's are ignored.
 */
inputs: JsonValue | null, 
/**
 * Someone is named as having made it, by a grant or by the node's word.
 */
vouched: boolean, 
/**
 * By a grant: the origin's own word.
 */
granted: boolean, madeAs: string | null, 
/**
 * The scopes the node that ran it was enrolled for: see [`crate::data::Who::carried`].
 */
carried: Array<string>, 
/**
 * Which versions it was given where it ran (framework/core/src/counts.rs).
 */
arms?: { [key in string]: string }, 
/**
 * The node whose copies of the records settled by merge carry what it did. Several may have done
 * it, none of them knowing of the others: the first that says so here is the one whose count
 * stands, and whoever sends it after that hears which one that is, and takes its own back.
 */
counted: string | null, 
/**
 * See [`crate::data::Who::followed`].
 */
followed: Array<string>, 
/**
 * It is what is run after a record was changed: its kind and its id (after.rs).
 */
after?: [string, string], 
/**
 * It says that somebody showed who they are to a node the operator did not enrol for this scope, or no longer does.
 */
disbelieved: boolean, 
/**
 * It asked a system outside to change something that the node was not enrolled to ask, or no longer is: which one.
 */
strayed?: string, 
/**
 * It came to nothing there, after it had asked a system outside to change something: why a person has to look (`outside::unsettled`).
 */
unsettled?: string, };

/**
 * A replay that may be run, or the answer that says why it may not.
 */
export type Opening = { opened: Opened | null, refused: Answer | null, };

/**
 * An operation a provider lets consumers perform on its capability while they activate.
 * Each performance adds one entry of its own to the capability's table; the inverse removes it.
 */
export type Operation = { 
/**
 * `offer` or `service`; see `phase` of a route.
 */
phase?: Phase | null, 
/**
 * Run the provider's method of the same name to validate and normalise each registration.
 */
hook: boolean, 
/**
 * One owner for each id. Left out: every component's entry is its own, and two may use
 * the same id. Given: an id is one component's, which claims it in its manifest
 * (`claims`); its variants share it.
 */
exclusive?: boolean, 
/**
 * Entries of this operation refer to entries of another operation of the same capability:
 * a field of the entry's data -> the operation whose entry of that id it names. Where the
 * field holds text, the entry waits while no such entry is there: it is kept, it is not
 * listed to the provider, and the wiring says what it waits for. Where the field holds
 * anything else, the entry refers to nothing.
 */
refers?: { [key in string]: string }, };

/**
 * An operator, as somebody who looks is told. `added`: when and by whom, if it was not started with them.
 */
export type Operator = { name: string, key: string, at?: number, by?: string, };

/**
 * What was changed about who the operators are since this host was first started, with signed commands. It is kept once for all of
 * its servers, and counts before what stands in the environment of any of them: whoever was removed stays removed though they are named there.
 * A key that is named there and was never removed counts, so somebody who was locked out gets in again with a new one.
 */
export type Operators = { 
/**
 * Who was added, by name.
 */
added: { [key in string]: Added }, 
/**
 * Who was removed, by key: a name can be given again.
 */
removed: { [key in string]: Removed }, 
/**
 * How this was before the last change, until the next one.
 */
before?: Before, };

/**
 * Those of this length that begin before this minute.
 */
export type Over = { span: number, before: number, };

/**
 * What is owed of runs after a record's changes, as its host keeps it.
 */
export type Owed = { 
/**
 * Which run it is: a number, of which no two runs after changes of the record have the same.
 */
n: number, 
/**
 * When that one is to begin, or to be asked for again. None: it is over, and none is owed.
 */
at: number | null, 
/**
 * The record was changed when that one may have begun: another follows it.
 */
more: boolean, 
/**
 * How many have failed since the last that did not.
 */
failed: number, 
/**
 * When the host is to look after the record in any case: its time may be over by then (entity.rs).
 */
over: number | null, 
/**
 * A node that was cut off has made that one already.
 */
brought?: Brought, 
/**
 * And the one that follows it (`more`).
 */
next?: boolean, };

/**
 * Whose own a record is, for a copy that is given to the person it belongs to.
 */
export type Own = "subject" | "owner";

export type Owned = { 
/**
 * The owner from now on. None: it is this episode's already, and nothing changes.
 */
owner: Owner | null, 
/**
 * Another episode held the entity until now: whatever it has running there is stopped.
 */
superseded: boolean, keeps: Keeps, };

/**
 * Who last took ownership of an entity.
 */
export type Owner = { seq: number, episode: string, artifact: string, schema: number, 
/**
 * entry -> the newest episode of it that has touched this entity.
 */
fences: { [key in string]: number }, };

/**
 * How one component of an application stands on a node.
 */
export type Part = { 
/**
 * "name@version".
 */
artifact: string, 
/**
 * What must hold each time it is used, by the names of the conditions.
 */
when?: Array<string>, 
/**
 * What its team says of embedding it: `true`, or the names of the conditions. Left out:
 * it may not be.
 */
may?: Allow, 
/**
 * The same as it is in this composition, which may hold it back or name more conditions.
 */
embed?: Allow, 
/**
 * It runs on this node.
 */
here: boolean, 
/**
 * Why it does not run here, where it does not.
 */
why?: string, };

/**
 * What an assistant holds.
 */
export type Pass = { place: string, id: string, number: number, };

/**
 * A question that the origin passes on to a machine enrolled to ask that system: the origin has no address for it.
 */
export type Passed = { 
/**
 * The same question has the same name, however often it comes. What only looks has another each time.
 */
name: string, scope: string, 
/**
 * The component that asks. (The machine need not have it.)
 */
by: string, system: string, way: Way, path: string, body: JsonValue, idempotent: boolean, };

/**
 * What is left of it, in as few bytes as will do: hosts keep one for each change of a month.
 */
export type Past = { 
/**
 * Which it was. Of a billion, no two are the same in twelve bytes but once in a hundred billion times.
 */
id: Array<number>, 
/**
 * What it asked for, in four.
 */
print: number, 
/**
 * How it ended, as one number. An answer is its status, counted from 200: the two that nearly all have come
 * to 0 and 1, which take no room where hosts keep them (SQLite's record format has a type for each).
 */
how: number, };

/**
 * An authorization request, checked, waiting for the person.
 */
export type Pending = { client: Client, redirect: string, state: string | null, challenge: string, scopes: Array<string>, resource: string, };

export type Phase = "offer" | "service";

/**
 * Rows of one length to read: from this minute up to, and without, that one.
 */
export type Piece = { span: number, from: number, until: number, };

/**
 * The scopes a node may hold (none: every scope, a device), or the answer that refuses it.
 */
export type Placing = { scopes: Array<string> | null, 
/**
 * The systems outside that it was enrolled to ask by itself.
 */
asks: Array<string>, refused: Answer | null, };

/**
 * What a component, and the route that serves a request, are told of a presentation: who
 * showed it, what for, and the names of the records they showed. Not the sentence the person said yes to: a component says on its
 * screen where that stands, and the device draws it.
 */
export type Presenter = { 
/**
 * The consent's id: what was agreed to, once.
 */
id: string, subject: string, 
/**
 * The scope whose identity component knows that account.
 */
scope: string, records: Array<string>, for: Purpose, };

/**
 * One of them. `body`: the text it would have come with, letter for letter: by that a change is known again (once.rs).
 */
export type Pressed = { key: string, method: string, 
/**
 * Within the scope, with its query: "/loans?desk=2".
 */
path: string, body?: string, 
/**
 * What a node says with one of them, and with no other (`SAID_WITH`).
 */
headers?: { [key in string]: string }, };

export type Problem = { code: string, message: string, };

/**
 * Something a run promised to undo: a method of a component, and with what it is called.
 */
export type Promise = { by: string, entrypoint: string, method: string, args: JsonValue, };

/**
 * What a change that an enrolled node passes on is to be given: the time, what its ids are made
 * of, and one number of each sequence the node has a block of.
 *
 * The origin may carry the change out and the answer be lost on the way. The node cannot tell
 * that from a change that never arrived, and somebody is waiting: it carries the change out
 * itself. The two must not be two changes. So what a run is given is settled before either begins,
 * and both make the same one: the number somebody was told is the number that is written down,
 * whichever of them they heard.
 */
export type Promised = { at: number, seed: string, numbers: { [key in string]: Array<number> }, };

/**
 * What a component hands to the other side, and what that answers if it knows the password too.
 */
export type Proof = { say: string, expects: string, };

export type Provided = { 
/**
 * The version of what is offered, which need not be the component's own.
 */
version: string, 
/**
 * What the component's code is asked under when another component calls it.
 */
entrypoint: string, 
/**
 * What other components may add to it: a name -> how that is held. Whoever lists what was
 * added is told of each which component added it, and which release of that component:
 * where two run side by side, the one that whoever asks is given.
 */
operations: { [key in string]: Operation }, 
/**
 * The contracts this capability implements: contract name -> what that contract asks a
 * provider to say about itself. A capability's name says which one it is; this says what
 * kind of thing it is, so that whoever looks for "something people can use" or "something
 * that offers tools" finds it without knowing its name.
 */
implements?: { [key in string]: JsonValue }, };

export type Provides = { entrypoint: string, };

/**
 * The composition as the data path sees it. Replaced whole, never edited: a request works
 * against one generation from start to finish.
 */
export type Published = { generation: number, 
/**
 * Episodes that have left the composition but may still finish work already under way.
 */
grace: { [key in string]: Graced }, episodes: { [key in string]: EpisodeView }, 
/**
 * scope -> routes, most specific first.
 */
routes: { [key in string]: Array<RouteEntry> }, 
/**
 * capability key -> entries registered with it.
 */
tables: { [key in string]: Array<TableEntry> }, 
/**
 * The components that do not run the same way for every request, and their arms. A
 * component that is not here is one fiber, reached by everyone.
 */
splits: { [key in string]: Array<Arm> }, 
/**
 * How many answers that go on may be open.
 */
follows: Room, };

/**
 * What a consent is for: one request. The person agrees to this and to nothing else.
 */
export type Purpose = { scope: string, method: string, 
/**
 * The path within the scope, without a query.
 */
path: string, body: JsonValue, };

/**
 * A question as it is sent.
 */
export type Question = { 
/**
 * What it is asked under, however often. Empty: it changes nothing, and may be asked as often as anybody likes.
 */
name: string, method: string, url: string, 
/**
 * What it is asked with besides its name, its body and what that is: the key, in the
 * header the system takes it in (`auth`: "bearer", the default, or a header's name), and
 * the headers it is always asked with (`headers`).
 */
headers: { [key in string]: string }, 
/**
 * The body as it is sent, and what it is.
 */
body: string | null, content_type: string | null, 
/**
 * The host signs it, and says which component asks and for whom: there is no key to keep.
 */
signed: boolean, 
/**
 * It changes nothing there (`Way::looks`).
 */
looks: boolean, 
/**
 * Another run that asks it is told the same (`Way::same`).
 */
same: boolean, 
/**
 * What it takes to be let in there, or to believe that it is who it says, beyond what everybody trusts. Whoever asks it goes through
 * the helper then (framework/tls).
 */
tls: Tls | null, 
/**
 * The key it is asked with, for whoever has to say that it was not taken ([`Untaken`]).
 */
key: string | null, 
/**
 * An answer with this status says that. None: it is asked with no key.
 */
untaken_at: number | null, };

/**
 * What came of asking for a run.
 */
export type Ran = { "is": "done", again: number | null, } | { "is": "failed" } | { "is": "unknown" } | { "is": "nobody" } | { "is": "dropped" };

/**
 * What a change is to whoever asks for it again, when only that is left of it.
 */
export type Recalled = { standing: Standing, 
/**
 * What they are told, if it is not to be run.
 */
said: Answer | null, 
/**
 * The same for a node that sends one it made: "applied", "refused" or "settled".
 */
state: string, 
/**
 * How often it was tried before, where it may be tried again.
 */
attempt: number, };

/**
 * One record a presentation showed: the origin's copy of something that is the person's own.
 */
export type Record = { name: string, schema: number | null, state: Array<Stored>, 
/**
 * When the origin made the copy.
 */
at: number, };

/**
 * One entry naming another of the same table: see [`Operation::refers`].
 */
export type Reference = { 
/**
 * The field of the entry's data that names it.
 */
field: string, op: string, id: string, };

export type Removed = { name: string, at: number, by: string, };

/**
 * What arrived, beside the request itself.
 */
export type Replayed = { id: string, 
/**
 * The node's public key.
 */
node: string | null, 
/**
 * When the node says the request was made.
 */
madeAt: number, method: string, 
/**
 * The path as it was signed: "/{app}/{scope}/..." with its query.
 */
path: string, body: string, signature: string, 
/**
 * The clock readings and ids the request was given where it first ran, in base64.
 */
inputs: string, 
/**
 * What somebody's own node showed for it, as the node sent it (framework/core/src/present.rs).
 */
presented: string, 
/**
 * The origin's own word on who made it, for that node: an envelope, in base64.
 */
grant: string, 
/**
 * Who the node says made it, where there is no grant.
 */
claimed: string | null, 
/**
 * The records after whose change the node that sends it has made a run already, as a list in base64. Nobody signed
 * that: it only says what comes next, and whoever sends it may be another than the one that made the request.
 */
followed: string, };

/**
 * Everything the origin's host can ask of the core.
 */
export type Request = { "op": "publish", app: string, published: Published, } | { "op": "still", old: Published, now: Published, } | { "op": "carries", path: string, } | { "op": "means", method: string, } | { "op": "browsers" } | { "op": "isHost", said: string, } | { "op": "together", body: string, } | { "op": "togetherCame", status: number, headers: { [key in string]: string }, answer: string, took: number, } | { "op": "told", app: string, body: string, } | { "op": "toldCame", status: number, is: string | null, headers: { [key in string]: string }, answer: string, } | { "op": "token", authorization: string | null, } | { "op": "identity", app: string, scope: string, now: number, } | { "op": "asking", said: JsonValue, } | { "op": "askingFailed", error: string, } | { "op": "askAgain" } | { "op": "stated", subject: string | null, } | { "op": "assigned", app: string, who: Who | null, } | { "op": "follower", app: string, subject: string | null, from: string, } | { "op": "oneMore", room: Room, mine: number, all: number, } | { "op": "asks", app: string, scope: string, node: boolean, answered: { [key in string]: boolean }, now: number, within?: number, } | { "op": "conditional", app: string, now: number, } | { "op": "due", published: Published, } | { "op": "turns", app: string, due: Array<Due>, now: number, } | { "op": "route", app: string, asked: Asked, asking: Asking, from: Entered, now: number, within?: number, } | { "op": "answer", out: JsonValue, served: { [key in string]: string }, changes: boolean, } | { "op": "refusal", message: string, served: { [key in string]: string }, } | { "op": "context", app: string, episode: string, request: JsonValue, who: Who | null, now: number, within?: number, } | { "op": "own", owner: Owner | null, by: Claimant, } | { "op": "crossing", me: InLine, seen: { [key in string]: Array<InLine> }, } | { "op": "changed", owed: Owed | null, begun: boolean, run: string | null, followed: Array<string>, record: string, now: number, } | { "op": "brings", owed: Owed | null, by: string, begun: boolean, now: number, } | { "op": "after", app: string, scope: string, kind: string, id: string, n: number, } | { "op": "ran", owed: Owed, how: Ran, followed: boolean, now: number, } | { "op": "canRead", schema: number, reads: Array<number>, form: number, } | { "op": "fate", app: string, scope: string, kind: string, found: Found, now: number, } | { "op": "replayOpen", replay: Replayed, app: string, scope: string, origin: string, enrolled: Enrolled | null, } | { "op": "replayHeld", opened: Opened, asking: Asking, } | { "op": "askedBy", asked: string, replay: Replayed, } | { "op": "once", scope: string, token: string, key: string, method: string, path: string, body: string, } | { "op": "oncePrint", id: string, method: string, path: string, body: string, } | { "op": "onceStanding", known: Begun | null, print: string, now: number, } | { "op": "onceMore", before: number, } | { "op": "onceShort", id: string, } | { "op": "oncePast", aged: Array<Aged>, } | { "op": "onceRecalled", past: Past, print: string | null, } | { "op": "promisedHere", promise: string, node: string, scope: string, key: string, signature: string, enrolled: Array<string> | null, now: number, } | { "op": "promisedId", seed: string, at: number, by: string, n: number, } | { "op": "outsideQuestion", run: string | null, by: string, n: number, way: Way, system: string, to: JsonValue, path: string, body: JsonValue, } | { "op": "outsideNext", system: string, to: JsonValue, now: { [key in string]: JsonValue }, before: { [key in string]: JsonValue }, untaken: Untaken, } | { "op": "undoneAs", run: string, promises: Array<Promise>, } | { "op": "outsidePrint", system: string, way: Way, path: string, body: JsonValue, } | { "op": "outsideBefore", all: Array<AskedOutside>, used: Array<number>, by: string, system: string, print: string, way: Way, idempotent: boolean, } | { "op": "outsideLeft", all: Array<AskedOutside>, used: Array<number>, } | { "op": "outsideUnknown", system: string, } | { "op": "outsidePassed", run: string | null, by: string, n: number, scope: string, way: Way, system: string, to: JsonValue, path: string, body: JsonValue, elseAs: string, } | { "op": "outsideWhom", nodes: Array<Enrolled>, scope: string, system: string, through: string | null, had: string | null, idempotent: boolean, } | { "op": "outsideOwn", file: JsonValue, } | { "op": "outsideHeard", way: Way, status: number, body: string | null, } | { "op": "outsideLine", system: string, to: JsonValue, at: string, } | { "op": "authorityAdded", had: Array<Authority>, name: string, text: string, known: Array<Certificate>, } | { "op": "authorityRemoved", had: Array<Authority>, name: string, } | { "op": "passwordProof", system: string, to: JsonValue, by: string, nonce: string, said: string, } | { "op": "passwordPlain", system: string, to: JsonValue, encrypted: boolean, nth: number, } | { "op": "miswritten", config: JsonValue, manifest: JsonValue, embed: JsonValue, } | { "op": "questionMessage", asked: SteerAsked, } | { "op": "steerer", said: JsonValue, } | { "op": "steering", steerers: Array<Steerer>, asked: SteerAsked, entries: Array<string>, now: number, } | { "op": "steer", body: string, } | { "op": "steerShown", look: Array<string>, counts: JsonValue, } | { "op": "nodesSeen", may: Array<string>, enrolled: Array<Enrolled>, contacts: { [key in string]: Contact }, generation: number, } | { "op": "timesGathered", rows: Array<Row>, measured: Array<Measured>, } | { "op": "timesSpread", rows: Array<Row>, now: number, } | { "op": "timesCover", from: number, until: number, most: number | null, within: number | null, now: number, } | { "op": "timesSummed", rows: Array<Row>, step: number | null, look: Array<string> | null, } | { "op": "timesShown", rows: Array<Row>, steps: Array<Row> | null, within: number | null, } | { "op": "timesHanded", said: JsonValue, node: string, scopes: Array<string>, now: number, } | { "op": "replayClose", status: number, answer: string, by: string | null, failed: number | null, } | { "op": "replaySecret", app: string, scope: string, method: string, path: string, now: number, } | { "op": "replayAs", opened: Opened, told: string | null, } | { "op": "serving", app: string, asked: Array<Addressed>, now: number, } | { "op": "nodeSigned", asked: NodeAsked, now: number, } | { "op": "enrolling", name: string, said: JsonValue, } | { "op": "enrolledAfter", had: Enrolled | null, node: Enrolled, now: number, lifeMs: number, } | { "op": "workedIn", node: Enrolled, at: number, } | { "op": "place", expects: boolean, enrolled: Enrolled | null, } | { "op": "wanted", app: string, holder: Holder, key: string, nodes: Array<Enrolled>, pages: boolean, } | { "op": "gone", app: string, node: string, now: number, } | { "op": "bundle", app: string, holder: Holder, trust: JsonValue, artifacts: Array<JsonValue>, nodes: Array<Enrolled>, seal: string, } | { "op": "holding", app: string, holder: Holder, } | { "op": "sequences", app: string, holder: Holder, } | { "op": "lease", app: string, node: string, blocks: Array<Block>, } | { "op": "grant", app: string, scope: string, asking: Asking, node: string, now: number, lifeMs: number, token: string, } | { "op": "copies", app: string, holder: Holder, subjects: Array<string>, names: Array<string>, } | { "op": "carrying", app: string, scopes: Array<string>, names: Array<string>, } | { "op": "pass", app: string, scope: string, subject: string, node: string, now: number, lifeMs: number, } | { "op": "record", app: string, name: string, schema: number | null, state: Array<Stored>, node: string, subject: string, now: number, } | { "op": "enrolment", app: string, node: Enrolled, now: number, lifeMs: number, } | { "op": "withdrawn", app: string, node: string, withdrawn: Withdrawn, now: number, } | { "op": "ownerOf", state: Array<Stored>, path: string, } | { "op": "presented", app: string, origin: string, presentation: string, at: number, } | { "op": "standing", shown: Shown, revoked: number | null, usedBy: string | null, request: string, } | { "op": "absorb", doc: Doc, policies: { [key in string]: string }, state: Array<Stored>, me: string, now: number, } | { "op": "join", mine: Doc | null, theirs: Doc | null, me: string, } | { "op": "wrote", before: Doc, after: Doc, me: string, } | { "op": "takeBack", doc: Doc, wrote: { [key in string]: number }, me: string, } | { "op": "sealKey", secret: string, } | { "op": "unseal", secret: string, sealed: string, } | { "op": "sealAnswer", under: string, id: string, text: string, salt: string, } | { "op": "outcome", id: string, status: number, state: string | null, answer: string, counted: string | null, } | { "op": "artifact", name: string, version: string, body: JsonValue, } | { "op": "listed", artifact: Artifact, existing: Existing | null, development: boolean, } | { "op": "webFile", manifest: JsonValue, name: string, page: boolean, } | { "op": "based", page: string, base: string, head: JsonValue, at: string, } | { "op": "wellKnown", path: string, } | { "op": "knownFiles", files: JsonValue, } | { "op": "trust", app: string, envelope: JsonValue, origin: string, had: Signed | null, } | { "op": "manages", asked: Managing, operators: string, changed: Operators | null, teams: Array<TeamKey> | null, now: number, } | { "op": "operatorsAre", operators: string, changed: Operators | null, } | { "op": "changeOperators", operators: string, changed: Operators | null, by: string, change: Change, now: number, } | { "op": "mayNotManage", manager: Manager, method: string, parts: Array<string>, query: string, } | { "op": "mayNotPublish", key: string, name: string, signer: string | null, known: boolean, latest: string | null, } | { "op": "notTheirs", key: string, was: EntrySpec | null, will: EntrySpec | null, signers: { [key in string]: string | null }, } | { "op": "beyond", own: JsonValue, given: JsonValue, } | { "op": "notTheirClaim", key: string, state: string, signer: string | null, } | { "op": "share", } | { "op": "counted", may: Share, } | { "op": "keypair", seed: string, } | { "op": "sign", secret: string, message: string, } | { "op": "secrets", config: JsonValue, } | { "op": "fill", config: JsonValue, values: { [key in string]: JsonValue }, } | { "op": "renewed", configs: { [key in string]: JsonValue }, turns: { [key in string]: number }, } | { "op": "given", config: JsonValue, } | { "op": "toolsAccess", authorization: string | null, key: string, issuer: string, resource: string, metadata: string, now: number, } | { "op": "toolsMessage", text: string, version: string | null, tools: Array<Tool> | null, scopes: Array<string>, challenge: string, } | { "op": "toolsResult", id: JsonValue, status: number, body: string, } | { "op": "toolsWays", tools: Array<Tool>, scopes: Array<string>, method: string, path: string, } | { "op": "toolsUse", tools: Array<Tool>, name: string, input: JsonValue, } | { "op": "toolsTold", tell: string, tool: string, input: JsonValue, status: number, answer: string, } | { "op": "toolsSign", key: string, issuer: string, grant: Grant, jti: string, seconds: number, now: number, } | { "op": "toolsClientUrl", id: string, dev: boolean, } | { "op": "toolsClient", id: string, document: JsonValue, } | { "op": "toolsAuthorize", query: string, client: Client, issuer: string, resources: Array<string>, } | { "op": "toolsWaiting", key: string, waiting: Waiting, } | { "op": "toolsWaited", key: string, app: string, token: string, now: number, } | { "op": "toolsResourceMetadata", resource: string, issuer: string, name: string, } | { "op": "toolsServerMetadata", issuer: string, } | { "op": "toolsConsent", pending: Pending, stays: Stays, request: string, brand: string, app: string, scope: string, acting: Array<string>, } | { "op": "toolsRefusalPage", why: string, } | { "op": "toolsRedirect", redirect: string, params: Array<[string, string]>, } | { "op": "toolsQuery", query: string, } | { "op": "assistantStays", said: JsonValue, } | { "op": "assistantsPlace", key: string, app: string, scope: string, subject: string, } | { "op": "assistantPass", key: string, app: string, pass: Pass, } | { "op": "assistantPassed", key: string, app: string, text: string, } | { "op": "assistantLetIn", asked: Waiting, subject: string, now: number, } | { "op": "assistantCame", kept: LetIn | null, number: number, form: string, now: number, } | { "op": "assistantStands", kept: LetIn, now: number, } | { "op": "assistantGoes", kept: LetIn, } | { "op": "assistantsShown", kept: Array<LetIn>, now: number, };

/**
 * What each operation answers with, by operation name. It is never built: it is the table
 * that ties an operation to the type of its result, here (see `answer`) and in the host.
 */
export type Results = { publish: null, still: Published | null, carries: Carries, means: Means, browsers: Array<[string, string]>, isHost: boolean, together: TogetherRead, togetherCame: TogetherCame, told: ToldRead, toldCame: Became, token: string, identity: Identity | null, asking: Asking, askingFailed: Asking, askAgain: Answer, stated: Asking, assigned: Who, follower: Follower, oneMore: Answer | null, asks: Array<Ask>, conditional: Array<string>, due: Array<Due>, turns: Array<Turn>, route: Routed, answer: Answer, refusal: Answer, context: Step, own: Owned, crossing: Crossing, changed: Owed | null, brings: Brings, after: Run, ran: Owed, canRead: boolean, fate: Fate, replayOpen: Opening, replayHeld: Held | null, askedBy: string | null, once: Once | null, oncePrint: string, onceStanding: Standing, onceMore: boolean, onceShort: Array<number>, oncePast: Array<Past>, onceRecalled: Recalled, promisedHere: Promised | null, promisedId: string, outsideQuestion: Question, outsideHeard: Heard, outsideNext: Next | null, outsidePrint: string, outsideBefore: AskedBefore, outsideLeft: string | null, outsideWhom: Array<string>, outsideUnknown: string, outsideOwn: Array<string>, outsidePassed: Passed, undoneAs: Array<string>, outsideLine: Line, authorityAdded: Array<Authority>, authorityRemoved: Array<Authority>, passwordProof: Proof, 
/**
 * In base64.
 */
passwordPlain: Telling, miswritten: Miswritten | null, questionMessage: string, steerer: Steerer, steering: Steering, steer: Steer, steerShown: JsonValue, nodesSeen: Array<NodeSeen>, timesGathered: Array<Row>, timesSpread: Spread, timesCover: Array<Piece>, timesSummed: Array<Row>, timesShown: { [key in string]: Times }, timesHanded: Handed | null, replayClose: Closed, replaySecret: boolean, replayAs: string | null, serving: Array<Serving | null>, nodeSigned: boolean, enrolling: Enrolled, enrolledAfter: Enrolled, workedIn: Array<string>, place: Placing, wanted: Wanted, gone: ToSign, holding: Holding, bundle: ToSign, sequences: { [key in string]: number }, lease: ToSign, absorb: Doc, join: Joined, wrote: { [key in string]: number }, takeBack: Joined, sealKey: string, unseal: string | null, sealAnswer: string | null, outcome: ToSign, grant: ToSign, copies: Copies, carrying: Array<Copy>, pass: ToSign, record: ToSign, enrolment: ToSign, withdrawn: ToSign, ownerOf: string | null, presented: Showing, standing: string | null, artifact: Checked<Artifact>, listed: Checked<Listed>, webFile: WebFile | null, based: string, wellKnown: WellKnown, knownFiles: Checked<{ [key in string]: KnownFile }>, trust: Checked<Trust>, manages: Known, operatorsAre: AllOperators, changeOperators: Checked<Changed>, mayNotManage: string | null, mayNotPublish: string | null, notTheirs: string | null, beyond: string | null, notTheirClaim: string | null, share: Share, counted: string, keypair: Keypair, sign: string, secrets: Array<string>, fill: JsonValue, renewed: { [key in string]: number }, given: JsonValue, toolsAccess: Admitted, toolsMessage: McpStep, toolsResult: Answer, toolsWays: Led, toolsUse: Use, toolsTold: ToolCall | null, toolsSign: string | null, toolsClientUrl: string | null, toolsClient: ClientChecked, toolsAuthorize: Authorizing, toolsResourceMetadata: JsonValue, toolsServerMetadata: JsonValue, toolsConsent: Answer, toolsRefusalPage: Answer, toolsRedirect: string, toolsWaiting: string | null, toolsWaited: Waiting | null, toolsQuery: { [key in string]: string }, assistantStays: StaysSaid, assistantsPlace: string | null, assistantPass: string | null, assistantPassed: Pass | null, assistantLetIn: LetIn, assistantCame: Came, assistantStands: boolean, assistantGoes: number, assistantsShown: Array<Assistant>, };

/**
 * How many answers that go on may be open: what the composition says, or else what a host does.
 */
export type Room = { each: number, all: number, };

export type Route = { 
/**
 * The HTTP method: `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, or `QUERY`: it only looks, as `GET` does, and has
 * a body, for what is too long for an address or is not to be in one.
 */
method: string, 
/**
 * The address under the scope's. A part that begins with a colon stands for anything, and
 * the code is told what it was: "/loans/:book". `*` at the end stands for all that follows.
 */
path: string, 
/**
 * What the component's code is asked under when a request comes for this address.
 */
entrypoint: string, 
/**
 * Service unless said otherwise: the route stays while the component drains, and is open
 * to everyone. An offer route goes when the component starts leaving, and is open only to
 * the audience the component is offered to.
 */
phase?: Phase, 
/**
 * Anyone may ask, signed in or not, even where the scope's identity component lets only
 * people it knows in: the way to sign in, and the page that asks for it.
 */
open?: boolean, 
/**
 * What a node that cannot reach the origin does with a request for this route. Left out:
 * it runs the route if the component is embedded on the node, and refuses otherwise. "queue":
 * it does not run it, and keeps the request to send when the origin is back. "never": it
 * refuses, even where the component is embedded.
 */
offline?: string, 
/**
 * "offline": where this route is run without the origin, it is run only for a person who
 * is there and agreed to it: their own device showed who they are (the origin's signed
 * word) and signed its consent to this route, and the request carries that. The origin
 * checks it again when the request reaches it. Left out: nothing of the kind is asked.
 */
presented?: string, };

export type RouteEntry = { method: string, path: string, episode: string, entrypoint: string, phase: Phase, 
/**
 * See [`Route::open`].
 */
open: boolean, 
/**
 * See [`Route::offline`].
 */
offline?: string, 
/**
 * See [`Route::presented`].
 */
presented?: string, };

/**
 * What to do with a request.
 */
export type Routed = { "do": "invoke", episode: string, entrypoint: string, args: Array<JsonValue>, who: Who, 
/**
 * Headers that say what served the request.
 */
served: { [key in string]: string }, 
/**
 * The component that serves it, and what this request was given of what is split.
 */
counted: Counted, 
/**
 * The address it is served at, as its manifest writes it ("GET /notes/:id"): what an
 * answer's time is kept by. None for what is run with nobody waiting.
 */
address?: string, 
/**
 * What the route's component said about answering without the origin.
 */
offline?: string, } | { "do": "respond", answer: Answer, } | { "do": "page", web: ArtifactRef, 
/**
 * Where its files are, from the address it was asked at.
 */
base: string, served: { [key in string]: string }, } | { "do": "file", digest: string, name: string, };

/**
 * What one component answered in one stretch of time at one place, by address. As with counts,
 * there is a row for all of it (`split` is empty) and one more for each side of what is split.
 */
export type Row = { 
/**
 * How long the stretch is, in minutes (1, 60 or 1440), and the minute it begins with.
 */
span: number, minute: number, by: string, version: string, split: string, arm: string, place: string, what: { [key in string]: Fell }, };

/**
 * What a record's host is to have run.
 */
export type Run = { "is": "run", name: string, path: string, } | { "is": "nobody" } | { "is": "dropped" };

export type Sequence = { 
/**
 * How many numbers an enrolled node is given at a time, to hand out while it cannot reach
 * the origin. Left out or 0: none, and the component cannot number anything there. Two
 * places then hand out numbers at once, so numbers no longer say which came first, and a
 * node that never uses its block leaves a gap.
 */
lease: number, };

/**
 * The component that serves something now.
 */
export type Serving = { 
/**
 * Its place in the composition: "<scope>/<name>".
 */
component: string, 
/**
 * Of what runs there for whoever asked.
 */
digest: string, };

/**
 * What a component may take for one request: what its composition says, or else what a host does.
 */
export type Share = { 
/**
 * In millions.
 */
steps: number, 
/**
 * In megabytes.
 */
memory: number, };

/**
 * What somebody's own node showed, checked: what it says, or why it is not believed.
 */
export type Showing = { shown: Shown | null, 
/**
 * What the component that serves the request is told of it.
 */
presenter: Presenter | null, refused: string | null, };

/**
 * A presentation that was checked, and what it says.
 */
export type Shown = { 
/**
 * The consent's id: it is good for one request.
 */
id: string, 
/**
 * The account.
 */
subject: string, 
/**
 * The key of the device that showed it.
 */
node: string, 
/**
 * The scope the account is known in.
 */
scope: string, for: Purpose, 
/**
 * The sentence the person said yes to. It is for whoever the device is held out to, to read, and no component is told it
 * ([`Presenter`]). None: an older app showed it, which asked nothing.
 */
agrees?: string, records: Array<Record>, made: number, expires: number, 
/**
 * When the origin gave the pass.
 */
issued: number, };

export type Signed = { payload: string, signer: string, signature: string, };

/**
 * Rows as they are kept, each by the minute, the hour and the day it belongs to, and which of
 * those kept already are over.
 */
export type Spread = { rows: Array<Row>, over: Array<Over>, };

/**
 * What to do about a request that has arrived.
 */
export type Standing = "new" | "again" | "done" | "running" | "other" | "lost";

/**
 * How long an assistant stays: for `keep` without coming, and for `ends` at most. In milliseconds.
 */
export type Stays = { keep: number, ends: number, };

/**
 * How long an assistant stays, or what is wrong with how it was said.
 */
export type StaysSaid = { stays: Stays | null, error: string | null, };

/**
 * What can be done to a release that runs already.
 */
export type Steer = { "do": "share", percent: number, seen: string, } | { "do": "pull", seen: string, } | { "do": "promote", seen: string, };

/**
 * A question another host signed, as it arrived.
 */
export type SteerAsked = { key: string, time: number, 
/**
 * What it is asked under, however often.
 */
name: string, component: string, 
/**
 * Whoever used that component, as its application knows them. Written down, not believed.
 */
person: string, host: string, path: string, body: string, signature: string, };

/**
 * One the operator lets in, under a name they give it.
 */
export type Steerer = { 
/**
 * The public key of the host it runs at (`GET /_admin/key` there).
 */
key: string, 
/**
 * The component that asks: "<application>/<scope>/<component>".
 */
component: string, 
/**
 * The components it may look at, and those it may steer (and look at): "<scope>/<name>",
 * "<scope>/*" or "*".
 */
look: Array<string>, steer: Array<string>, 
/**
 * The scopes whose enrolled nodes it may see: "<scope>" or "*". Left out: none.
 */
nodes: Array<string>, };

/**
 * What whoever asks may do here.
 */
export type Steering = { known: boolean, look: Array<string>, steer: Array<string>, 
/**
 * The scopes whose enrolled nodes it may see, as the operator named them.
 */
nodes: Array<string>, };

/**
 * What a host does for a component that asked for something.
 */
export type Step = { "do": "value", value: JsonValue, } | { "do": "invoke", episode: string, entrypoint: string, method: string, args: JsonValue, who: Who, } | { "do": "entity", name: string, episode: string, kind: string, id: string, live: boolean, method: string, args: JsonValue, who: Who, merge: { [key in string]: string } | null, carried: boolean, } | { "do": "hold", entry: string, id: string, } | { "do": "release", entry: string, id: string, } | { "do": "input", replay: string | null, kind: string, by: string, within: boolean, } | { "do": "sequence", key: string, replay: string | null, } | { "do": "outside", run: string | null, by: string, scope: string, at_origin: boolean, component: string, person: string | null, system: string, to: JsonValue, way: Way, looks: boolean, path: string, body: JsonValue, } | { "do": "connect", system: string, to: JsonValue, at: string, } | { "do": "count", run: string | null, name: string, amount: number, counted: Counted, } | { "do": "event", run: string | null, event: Event, } | { "do": "again", run: string, seconds: number, } | { "do": "assistants", scope: string, subject: string, cut: string | null, } | { "do": "undo", run: string | null, by: string, entrypoint: string, method: string, args: JsonValue, who: Who, };

/**
 * One key of an entity's stored state.
 */
export type Stored = { key: string, value: JsonValue, };

export type TableEntry = { owner: string, op: string, id: string, data: JsonValue, handler: string | null, episode: string, phase: Phase, 
/**
 * The entries this one refers to. It waits while any of them is not there for whoever asks.
 */
refers?: Array<Reference>, };

export type Target = { episode: string, entrypoint: string, };

/**
 * The key of a team an application trusts.
 */
export type TeamKey = { app: string, team: string, key: string, };

/**
 * One of the messages with which a system is told the password itself.
 */
export type Telling = { 
/**
 * In base64. It is for that system, and no component hears of it, nor how long it is.
 */
say: string, 
/**
 * None comes after it: the system was told the password.
 */
last: boolean, };

/**
 * All of them. `within`: for how many milliseconds another one is begun.
 */
export type Tells = { within: number, told: Array<Told>, };

/**
 * What one component answered: all of it, and by version, address, place and side. `when`: and
 * in each step of time that was asked for, by when it begins.
 */
export type Times = { versions: { [key in string]: Took }, addresses: { [key in string]: Took }, places: { [key in string]: Took }, arms: { [key in string]: { [key in string]: Took } }, when?: { [key in number]: Took }, answered?: Waited, refused?: Waited, failed?: Waited, 
/**
 * What was done with no connection, by how long it took to arrive.
 */
late?: Waited, };

/**
 * How an encrypted connection is made that is not like everybody's.
 */
export type Tls = { 
/**
 * The certificate that is shown there, and its key, in one text (PEM).
 */
certificate: string | null, 
/**
 * Whose it is, an authority of the operator's own says, and none of those that everybody trusts.
 */
own: boolean, };

/**
 * Something the origin is about to send a node, and what it signs to vouch for it. The
 * origin's key stays where it is kept: only the message goes there.
 */
export type ToSign = { payload: string, message: string, };

/**
 * All of them. `scope`: as it stands in an address.
 */
export type Together = { scope: string, asks: Array<Pressed>, };

/**
 * What comes of it. `told`: the answer, unless it is none and this is to be asked again. `goes_on`: the next one is begun.
 */
export type TogetherCame = { told: TogetherTold | null, goesOn: boolean, };

/**
 * A list as it was read, or why it is none.
 */
export type TogetherRead = { list: Together | null, refused: Answer | null, };

/**
 * One of them, answered.
 */
export type TogetherTold = { status: number, headers: { [key in string]: string }, answer: JsonValue, };

/**
 * One of them.
 */
export type Told = { method: string, 
/**
 * The whole address, as it was signed: "/library/main/loans?desk=2".
 */
path: string, headers: { [key in string]: string }, body: string, 
/**
 * Which of those before it in the list it comes after.
 */
after: Array<number>, };

/**
 * A list as it was read, or why it is none.
 */
export type ToldRead = { list: Tells | null, refused: Answer | null, };

/**
 * By how it ended. What there was none of is left out.
 */
export type Took = { answered?: Waited, refused?: Waited, failed?: Waited, 
/**
 * What was done with no connection, by how long it took to arrive.
 */
late?: Waited, };

/**
 * A tool, as its shell lists it.
 */
export type Tool = { name: string, description: string, method: string, path: string, input: JsonValue, acts: boolean, };

/**
 * What a call of a tool asks of its scope.
 */
export type ToolCall = { 
/**
 * The JSON-RPC id of the call.
 */
id: JsonValue, method: string, 
/**
 * The path, with its query.
 */
path: string, body: string | null, };

/**
 * Which teams an application trusts, and which origin, signed by its operator.
 */
export type Trust = { app: string, version: number, origin: string, teams: { [key in string]: string }, };

/**
 * Which time it is of something that is run every so often.
 */
export type Turn = { 
/**
 * Counted from 1970. It is part of the name that this time is run by.
 */
n: number, 
/**
 * When the next one begins, in milliseconds.
 */
next: number, };

/**
 * What a system did not take of its keys and certificates, of those that it was asked with for one question.
 */
export type Untaken = { keys: Array<string>, certificates: Array<string>, };

/**
 * A tool used by the person themselves, through their page or their app (WebMCP, Siri,
 * Gemini): the request it makes, or why it cannot. Their own session may do what they may.
 */
export type Use = { call: ToolCall | null, refused: Answer | null, };

/**
 * Another version or configuration of a component, running beside it for part of the traffic.
 */
export type VariantSpec = { 
/**
 * Which component, and which version of it.
 */
artifact: ArtifactRef, manifest: Manifest, 
/**
 * Its own settings, in place of the component's.
 */
config: JsonValue, 
/**
 * Who gets this variant.
 */
audience: Audience, };

/**
 * How many there were, and how many of them within each step (or within the one asked for), by
 * its milliseconds.
 */
export type Waited = { total: number, within: { [key in string]: number }, };

/**
 * What an assistant asked for, while the person decides.
 */
export type Waiting = { 
/**
 * Its own, from the host: with one of these somebody lets an assistant in once.
 */
id: string, app: string, scope: string, pending: Pending, 
/**
 * How long it stays, if they allow it: they are told, and it is what they are told.
 */
stays: Stays, 
/**
 * Until when the person may answer.
 */
until: number, };

/**
 * The same, read.
 */
export type Wake = { seconds: number, offline?: string, };

export type Wanted = { generation: number, digests: Array<string>, 
/**
 * The nodes this one deals with directly.
 */
peers: Array<Enrolled>, 
/**
 * A short name for all it is told beside the generation: see [`nodes::listed`].
 */
listed: string, };

/**
 * How a component wants a system asked.
 */
export type Way = "changes" | "looks" | "get" | "post" | "put" | "delete" | "postLooks" | "putLooks";

/**
 * A file of a web app, as a browser is given it: the answer without its body, and where in the
 * bytes of the artifact that is.
 */
export type WebFile = { answer: Answer, from: number, to: number, };

/**
 * What an address under `/.well-known/` asks for.
 */
export type WellKnown = { "do": "resource", app: string, scope: string, shell: string, } | { "do": "issuer", app: string, } | { "do": "file", app: string | null, name: string, } | { "do": "nothing" };

/**
 * Who a request is for, and which arm of every split component it has been given. It is made
 * where the request enters and handed on with every call the request causes, so each
 * component along the way sees the same side. Components never see or touch it.
 */
export type Who = { 
/**
 * The subject the request carries (an account, a session), or none.
 */
subject: string | null, 
/**
 * family -> the arm this request gets, for the generation below.
 */
chosen: { [key in string]: Assigned }, 
/**
 * The generation `chosen` was decided for; -1 for "not yet".
 */
generation: number, 
/**
 * The watch this request reads for, "<id>/<view>": every entity it reads is noted there.
 */
watch?: string, 
/**
 * The request is one an enrolled node ran while cut off, run again at the origin: the id
 * under which the origin holds what it was given there.
 */
replay?: string, 
/**
 * The request only looks: its name in the process that runs it, where it is written down
 * that something it asked for could not be reached.
 */
look?: string, 
/**
 * For a request an enrolled node ran (`replay`): the scopes that node was enrolled for.
 * What the request did there to records settled by merge in those scopes is carried by the
 * node's own copies of them, and is not done again here.
 */
carried?: Array<string>, 
/**
 * For such a request: the records after whose change that node has made the run already, and
 * brings it next (after.rs).
 */
followed?: Array<string>, 
/**
 * This undoes what that request did: it is part of it, and no change of its own. A record
 * settled by merge files it under that request; and where an enrolled node did the request,
 * so that its copy carries it, there is nothing to undo here.
 */
undoes?: string, 
/**
 * The request is made for someone who is there and showed who they are: who, what they
 * showed, and what for (framework/core/src/present.rs). Checked where the request entered.
 */
presented?: Presenter, 
/**
 * The entity whose operation this is asked within, if it is: an entity may be somewhere
 * else than whoever runs the request, and what is handed out within it is counted apart.
 */
within?: string, 
/**
 * The entities it is in besides: `within` was asked from within the last of these, that one from within
 * the one before. None of them can do anything else before this is answered (circles.rs).
 */
around?: Array<string>, 
/**
 * The conditions that hold for this request, by key: asked where it entered, of the
 * components that answer them (conditions.rs).
 */
holds?: Array<string>, };

/**
 * What has been withdrawn lately, for an enrolled node: the origin's word, so a node that is
 * cut off afterwards refuses what it was told of. Accounts and when; devices' keys and when.
 */
export type Withdrawn = { subjects: { [key in string]: number }, nodes: { [key in string]: number }, };

/**
 * One value and who wrote it last. No value: it was removed.
 */
export type Written = { value: JsonValue | null, 
/**
 * A clock reading that only grows within a record: a later write beats an earlier one.
 */
at: number, 
/**
 * The node that wrote it.
 */
by: string, };
