// Generated from the engine's Rust types (framework/engine/src/bindings.rs). Do not edit:
// change the Rust type and run `mise run bindings`.

export type Activation = { episode: EpisodeView, 
/**
 * The entrypoint to activate.
 */
entrypoint: string, entry: string, };

/**
 * A step that was taken.
 */
export type Advanced = { event: Event, 
/**
 * Present when the step began an activation: what the host must now run.
 */
activation: Activation | null, };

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

export type ArtifactRef = { name: string, version: string, digest: string, };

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

export type Beside = { artifact: string, percent: number, 
/**
 * How many are listed by name besides.
 */
named: number, 
/**
 * Stands for what it is, version and configuration, and not for whom it is offered to.
 */
seen: string, };

export type CapabilityView = { version: string, provider: string, 
/**
 * See [`Provided::implements`].
 */
implements: { [key in string]: JsonValue }, };

/**
 * An entry with one owner: who holds it.
 */
export type ClaimView = { provider: string, };

export type Comparison = { 
/**
 * "section: key" for everything that differs. Empty means observationally equivalent.
 */
differences: Array<string>, };

export type ComponentView = { artifact: string, digest: string, config: JsonValue, 
/**
 * Who it is offered to, when that is not everyone.
 */
audience?: Audience, 
/**
 * The files a browser is given at its addresses, "name@1.0.0".
 */
web?: string, status: string, dependsOn: { [key in string]: string }, waitingFor: Array<string>, };

export type Composed = { composition: JsonValue, 
/**
 * The same as canonical JSON, for fingerprinting.
 */
canonical: string, };

/**
 * Who may hold a copy of a record away from the origin: see [`EntityDecl::copy`].
 */
export type Copying = Own | Allow;

export type Desired = { scopes: { [key in string]: ScopeSpec }, 
/**
 * How many answers that go on may be open, where that is more or less than usual. Changing it
 * restarts nothing.
 */
follows?: Follows, };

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

export type EntityView = { provider: string, };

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
 * What happened, for the journal.
 */
export type Event = { type: string, fiber: string, episode?: number | null, };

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
 * An entry a component registered with a capability.
 */
export type Extends = { capability: string, 
/**
 * The component that provides it.
 */
of?: string, operation: string, id: string, data: JsonValue, waitingFor: Array<Reference>, };

export type Failed = { 
/**
 * How many effects of the failed activation were withdrawn.
 */
reverted: number, };

/**
 * How many answers that go on may be open at once (framework/core/src/follows.rs), where a composition says
 * something else than a host does by itself. Whoever asks for one more is refused, and nothing that is open ends for it.
 */
export type Follows = { 
/**
 * For each who asks: 100 where nothing is said. Somebody who is signed in counts as who they are, and
 * somebody who is not by the address they ask from, if what stands before appd says it
 * (`X-Forwarded-For`). Whoever nothing is known of counts only among all.
 */
each?: number, 
/**
 * For all of them together: 4,000 where nothing is said. The server of a building and a device count
 * their own.
 */
all?: number, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

/**
 * A component whose configuration names keys, and only for systems outside. A machine that the operator enrolled to ask all of these
 * has keys of its own for them, so it may run it. (An appd that does not know this leaves the component at the origin.)
 */
export type Keyed = { 
/**
 * What must hold for that machine besides.
 */
embed: Allow, systems: Array<string>, };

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
 * One operation of a provided capability: what its entries are, and how many it holds.
 */
export type Offered = { exclusive: boolean, refers: { [key in string]: string }, 
/**
 * Entries registered with it now, and how many of them wait.
 */
entries: number, waiting: number, 
/**
 * How many components those are from.
 */
from: number, };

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

export type Outcome = { settled: boolean, quiet: boolean, 
/**
 * entry -> status.
 */
components: { [key in string]: string }, 
/**
 * What will not work the way the composition reads, though nothing of it is refused: a
 * component that may go to a device where something it needs may not, or a version that cannot
 * read all that may be stored and was released by force.
 */
warnings: Array<string>, };

/**
 * Whose own a record is, for a copy that is given to the person it belongs to.
 */
export type Own = "subject" | "owner";

/**
 * An entry that is this component's alone.
 */
export type Owns = { capability: string, operation: string, id: string, 
/**
 * Whether it has registered the entry it claims.
 */
registered: boolean, };

export type Phase = "offer" | "service";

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
 * A capability a component provides.
 */
export type Providing = { capability: string, version: string, implements: { [key in string]: JsonValue }, operations: { [key in string]: Offered }, };

/**
 * One entry naming another of the same table: see [`Operation::refers`].
 */
export type Reference = { 
/**
 * The field of the entry's data that names it.
 */
field: string, op: string, id: string, };

/**
 * One entry a component asks to add to a capability's table while it activates.
 */
export type Registration = { capability: string, op: string, id: string, data: JsonValue, handler: string | null, };

export type RegistrationView = { owner: string, op: string, id: string, data: JsonValue, handler: string | null, phase: Phase, 
/**
 * The entries this one refers to that are not there: it waits for them, and until they
 * come it is not listed to the provider. See [`Operation::refers`].
 */
waitingFor: Array<Reference>, };

/**
 * A component's releases, for whoever steers them: what runs, what runs beside it and whom
 * each is offered to. Not how any of it is configured, nor who the people are.
 */
export type Releases = { artifact: string, variants: { [key in string]: Beside }, 
/**
 * Stands for all of this, and the configuration: what somebody decides on seeing one state
 * is not done to another.
 */
seen: string, 
/**
 * The template the scope has it from, if it does not say it itself: its releases are changed
 * there, for every scope that has it from there.
 */
from?: string, };

export type Removed = { 
/**
 * Obligations given up by a forced removal: entry -> obligation ids.
 */
abandoned: { [key in string]: Array<string> }, };

export type Report = { settled: boolean, quiet: boolean, summary: Summary, structure: Structure, 
/**
 * The structure as canonical JSON, for fingerprinting.
 */
canonical: string, };

/**
 * Everything a host can ask of the engine.
 */
export type Request = { "op": "setDesired", desired: Desired, force: boolean, stop: Array<string>, } | { "op": "defineScope", scope: string, def: ScopeDef, force: boolean, stop: Array<string>, } | { "op": "install", scope: string, name: string, spec: EntrySpec, force: boolean, stop: Array<string>, } | { "op": "replace", scope: string, name: string, spec: EntrySpec, given: Array<string> | null, force: boolean, stop: Array<string>, } | { "op": "remove", scope: string, name: string, force: boolean, } | { "op": "setVariant", scope: string, name: string, variant: string, spec: VariantSpec, force: boolean, stop: Array<string>, } | { "op": "removeVariant", scope: string, name: string, variant: string, } | { "op": "promote", scope: string, name: string, variant: string, stop: Array<string>, } | { "op": "offerVariant", scope: string, name: string, variant: string, percent: number, seen: string, } | { "op": "pullVariant", scope: string, name: string, variant: string, seen: string, } | { "op": "promoteSeen", scope: string, name: string, variant: string, seen: string, } | { "op": "retry", entry: string, } | { "op": "hold", entry: string, id: string, } | { "op": "release", entry: string, id: string, } | { "op": "next" } | { "op": "advance" } | { "op": "recover" } | { "op": "abandon", fiber: string, episode: number, } | { "op": "resolve", fiber: string, episode: number, capability: string, operation: string, } | { "op": "register", fiber: string, episode: number, registration: Registration, } | { "op": "instantiate", fiber: string, episode: number, name: string, spec: EntrySpec, } | { "op": "finish", fiber: string, episode: number, } | { "op": "fail", fiber: string, episode: number, message: string, } | { "op": "snapshot" } | { "op": "status" } | { "op": "component", entry: string, } | { "op": "said", scope: string, name: string, } | { "op": "releases" } | { "op": "outcome" } | { "op": "structure" } | { "op": "composition", of: Desired | null, } | { "op": "wiring" } | { "op": "compare", other: JsonValue, };

/**
 * Where a registration goes: the episode providing the capability, and whether that provider
 * wants to validate the registration first.
 */
export type Resolution = { provider: EpisodeView, entrypoint: string, hook: boolean, };

/**
 * What each operation answers with, by operation name. It is never built: it is the table
 * that ties an operation to the type of its result, here (see `answer`) and in the host.
 */
export type Results = { setDesired: null, defineScope: null, install: null, replace: null, remove: Removed, setVariant: null, removeVariant: null, promote: null, offerVariant: null, pullVariant: boolean, promoteSeen: null, retry: null, hold: null, release: null, next: Step | null, advance: Array<Advanced>, recover: Array<Event>, abandon: Event | null, resolve: Resolution, register: null, 
/**
 * The new child fiber's id.
 */
instantiate: string, finish: null, fail: Failed, snapshot: Snapshot, status: JsonValue, component: JsonValue | null, said: EntrySpec | null, releases: { [key in string]: Releases }, outcome: Outcome, structure: Report, composition: Composed, wiring: Wiring, compare: Comparison, };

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

export type RouteView = { provider: string, entrypoint: string, };

/**
 * A change to a scope's own settings; what is left out stays as it is.
 */
export type ScopeDef = { extends?: string | null, abstract?: boolean | null, imports?: { [key in string]: Array<string> } | null, };

/**
 * A composition scope (the paper's realm).
 */
export type ScopeSpec = { 
/**
 * The scope whose components and imports this one has too. What it says itself goes first.
 */
extends?: string | null, 
/**
 * `true`: it is only there for others to extend, and nothing of it runs.
 */
abstract?: boolean, 
/**
 * What it uses of other scopes: the scope's name -> the capabilities that are looked for
 * there and not here.
 */
imports?: { [key in string]: Array<string> }, 
/**
 * Its components: the name each has here -> which it is. `loans: loans@1.0.0` is short for
 * `loans: { artifact: loans@1.0.0 }`, and `loans: 1.0.0` too, where the two names are the same.
 */
components: { [key in string]: EntrySpec }, };

export type Sequence = { 
/**
 * How many numbers an enrolled node is given at a time, to hand out while it cannot reach
 * the origin. Left out or 0: none, and the component cannot number anything there. Two
 * places then hand out numbers at once, so numbers no longer say which came first, and a
 * node that never uses its block leaves a gap.
 */
lease: number, };

export type Serves = { method: string, path: string, entrypoint: string, open: boolean, };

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

export type Snapshot = { episodes: { [key in string]: EpisodeView }, 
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

export type Step = { "type": "insert", entry: string, } | { "type": "retire", fiber: string, } | { "type": "remove", fiber: string, } | { "type": "begin", fiber: string, } | { "type": "leave", fiber: string, } | { "type": "divert", fiber: string, } | { "type": "unload", fiber: string, };

/**
 * The observable structure of a composition. Contains no fiber ids, episodes or sequence
 * numbers, so it compares equal across different histories that reach the same composition.
 */
export type Structure = { components: { [key in string]: ComponentView }, capabilities: { [key in string]: CapabilityView }, routes: { [key in string]: RouteView }, entities: { [key in string]: EntityView }, registrations: { [key in string]: Array<RegistrationView> }, 
/**
 * The entries that have one owner, by key, and who holds each.
 */
claims: { [key in string]: ClaimView }, };

/**
 * How much there is of each thing.
 */
export type Summary = { components: number, active: number, capabilities: number, routes: number, entities: number, registrations: number, 
/**
 * Registrations that wait for an entry that is not there.
 */
waiting: number, };

export type TableEntry = { owner: string, op: string, id: string, data: JsonValue, handler: string | null, episode: string, phase: Phase, 
/**
 * The entries this one refers to. It waits while any of them is not there for whoever asks.
 */
refers?: Array<Reference>, };

export type Target = { episode: string, entrypoint: string, };

/**
 * A capability a component requires, and who it has it from.
 */
export type Uses = { capability: string, range: string, 
/**
 * The component it is committed to, or none while it has none.
 */
from?: string, 
/**
 * Why it has none: nothing provides it, or what does is another version.
 */
waits?: string, };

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
 * Something that is not there yet, and what it is waiting for.
 */
export type Waits = { scope: string, component: string, 
/**
 * What waits: the component itself, or one of its entries.
 */
what: string, why: string, };

/**
 * The same, read.
 */
export type Wake = { seconds: number, offline?: string, };

/**
 * How one component is connected to the others.
 */
export type Wired = { entry: string, artifact: string, status: string, uses: Array<Uses>, provides: Array<Providing>, extends: Array<Extends>, owns: Array<Owns>, serves: Array<Serves>, };

/**
 * Every connection between the components of an application: who uses whom, who put what in
 * whose table, who owns which entry and which address, and everything that waits, with the
 * reason. Like the structure it holds nothing of how the application came to be as it is.
 */
export type Wiring = { 
/**
 * scope -> component -> how it is wired.
 */
scopes: { [key in string]: { [key in string]: Wired } }, waiting: Array<Waits>, };
