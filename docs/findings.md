# Research findings

## 1. How the paper maps onto what was built

| Paper | Here |
|---|---|
| Component (d, p, e): requirements, provisions, effect function | A manifest (`requires`, `provides`, `routes`, `entities`) and a WebAssembly module whose `activate` performs the effects |
| Fiber: one instantiation, with lifecycle Inactive / Reloading / Active / Unloading | `Fiber` in `framework/engine/src/types.rs`, same four states |
| Committed view ω and target view | `fiber.view` and `calculus::target()` |
| Orchestration rules O-Insert, O-Retire, O-Remove | `calculus::insert / retire / remove` |
| Lifecycle rules L-Begin, L-Iter, L-Finish, L-Divert, L-Leave, L-Unload | `begin`, `register` + `instantiate`, `finish`, `divert`, `leave`, `unload` (same module) |
| Witnessed effect with an inverse | A row in `state.effects` owned by (fiber, episode); the inverse is deleting the row |
| Commutative keys (each registration takes an entry of its own) | The only kind of dynamic effect supported |
| Provision keys, disjoint across fibers | Capabilities, routes and entity kinds: exclusive, realm-qualified keys, checked at insert |
| Realms (isolation) | Scopes; a required capability resolves in its own scope unless the scope imports it |
| Revision = retire + remove + reinsert | A changed signature (artifact digest, config, realm table, provision keys) replaces the fiber |
| Failure outcome, no retry against an unchanged environment | `fiber.failure`, bound to the view it failed against |
| Instantiation (a fiber inserting children) | `calculus::instantiate`; children are retired when the parent unloads |
| Declarative entries (§5.2.1) | `framework/engine/src/desired.rs`: a desired composition and level-triggered reconciliation |
| System boundary: acquisition, emission, compensation (§6.1) | Activation is structural only; business side effects happen in requests and are compensated in component code (see checkout) |

Deliberate departures:

- **Effects are data, not closures.** Reversal never needs the component's code to still be
  loaded or willing, and a crash loses nothing that has to be re-derived.
- **Provisions are declared, not performed.** A component is total on its provision by
  construction, which is the precondition of the confluence theorem.
- **Drain policy.** A leaving fiber can be pinned in Unloading by business obligations. The
  paper has no counterpart; see [ADR 9](adrs/0009-drain-driven-by-business-obligations.md).

## 2. Phase 1: what workerd can and cannot do

Found with twenty small programs run against workerd 1.20261217.1 with `--experimental`. They are not kept: what appd rests
on today is held by its own tests.

| Question | Result |
|---|---|
| Can the host run code it has never seen? | Yes. `env.LOADER.get(id, callback)` |
| Can a dynamic worker's entrypoint be handed to another worker (in `env` or returned over RPC)? | **No.** workerd refuses: "have the parent Worker expose an entrypoint which constructs the dynamic worker and forwards to it" |
| Can the host forward instead? | Yes, 0.046 ms per forwarded call (generic `invoke` and a `Proxy` both work) |
| Are a loopback binding's props hidden from the dynamic worker holding it? | Yes: the worker sees `{}` |
| Can the host hand a dynamic worker an object to call back during a call? | Yes (`RpcTarget`) |
| Same loader id, new code? | The old code keeps running. New code needs a new id |
| Loading broken code? | Throws at first call, with the syntax error |
| Facet storage across a change of the facet's class? | Survives: counter went 2 → 3 across v1 → v2, same id |
| Aborting a facet? | In-flight and stale-stub calls are rejected; a fresh stub works |
| Is a facet's storage separate from its parent's? | Yes |
| Durable Object state across `ctx.abort()` and across `kill -9` of workerd? | Survives both; an armed alarm fires after restart |
| WebAssembly in a dynamic worker? | Yes |
| Can a wasm guest make a call that looks synchronous and is answered asynchronously by the host? | Yes, with JS Promise Integration (`WebAssembly.Suspending` / `promising`) |
| A real Rust program as a component, with no author JavaScript? | Yes: 62 KB, imports exactly `appd.{call, result_read, input_len, input_read, output}`, exports `memory` and `appd_handle` |

Consequences for the design:

1. **Every cross-component call goes through the host.** workerd forces it, and it is what the
   paradigm wants anyway: the forwarding point is where capability names are resolved, where a
   departed episode is refused (revocation), and where a provider can be swapped without its
   consumers holding anything stale.
2. **An isolate's identity is the build it runs, by its fingerprint, and how much memory it may have.** Code can
   never change under a running episode. (At first each episode had one of its own: ADR 60.)
3. **State and code separate cleanly.** An entity is a host Durable Object; the component's
   code is a facet of it. Replacing the component replaces the facet's class and keeps its
   database.
4. **Components do not have to be JavaScript.** The only JavaScript in a component's isolate is
   a shim the host supplies.

## 3. What the tests found

Property-based testing of the engine (random histories of installs, replacements, removals,
scope changes and failures; random schedules; random crash points) found three real defects,
all of them history-dependence:

- **A scope's realm table is part of every fiber's identity.** A fiber that instantiates
  children kept running when the scope's imports changed, because none of *its own*
  requirement keys moved; its children were left resolved in the old realm. Fix: the whole
  realm table is in the signature, so a changed import is a revision (paper §4.4, Isolation).
- **A failure is an outcome in an environment, not a property of a fiber.** A fiber that
  failed and then lost a dependency stayed "failed", while the same composition built from
  scratch showed it "pending". Fix: the failure records the view it happened against, and only
  counts while the fiber's target view is still that one. A changed provider is therefore
  retried automatically, which is also the more useful behaviour. (Whom a component is offered to
  is such an environment too: what it installs may provide something only where it runs for
  everybody. One that failed for that stayed failed once it did; found by reading, on 26 December
  2026, and it is tried again now.)
- **What a fiber installs goes by the table the fiber was made under, not by the composition's.**
  A scope stopped importing something and imported it again while a fiber was starting, before the
  engine had acted on the first edit. The fiber was what it should be, and stayed; but a child it
  had installed between the two was resolved in its own scope, for good. Fix: a child is resolved
  by the table in its parent's signature. (Found on 26 December 2026, by a case that hundreds of
  runs before had not met.)

The first two are regression-checked the hard way: when the engine was ported from TypeScript to
Rust, each defect was reintroduced on purpose, and the ported confluence and recovery
properties failed for both. The third has its case in `framework/engine/tests/properties.regressions`,
which every run begins with, and is written out in `rules.rs`.

Building the host and the acceptance tests found three more:

- **Draining is structure.** A component that has been removed but is still serving its
  obligations must appear in the structural view, or the application's description disagrees
  with what it does.
- **Table order must not be arrival order.** Registrations with a capability were first read
  in the order they were made, which made checkout's list of fulfillment methods depend on
  history. They are now read by owner and id.
- **Crash injection has to flush first.** `ctx.abort()` after synchronous writes can lose
  them; the fault point calls `storage.sync()` before aborting so the test crashes *after* the
  step it names.

Trying nested components end to end for the first time found one more, in the engine:

- **An entry is an identity.** A parent that installed two children under one name got both:
  two live fibers answering to one entry, each with its own registration. The random
  histories had not seen it because generated parents had at most one child. O-Insert now
  refuses a second live fiber for an entry (the activation fails and is reversed), the
  well-formedness check asserts it after every step, and generated parents have up to two
  children whose names may collide. With the check but without the fix, all four properties
  fail.

Designing variants (a second version of a component for part of the traffic) found a problem
before any code ran, and the model already had the answer:

- **A flag keyed on who is asking strands work that passes between people.** With store
  pickup offered to one shopper, the staff member who marks her order ready is not in the
  audience, and would not reach the listener pickup registered. The provider-declared phases
  were already the right distinction: an *offer* is what an audience limits, *service* is
  what must reach whoever finishes the work. Pricing's `adjustment` had to be marked an offer
  for a promotion to be flaggable at all, which shows the cost: the default is service, and
  a provider that never thought about it makes its registrants unflaggable.

Building a real application on it, the retail store with its screens and its login, found
three things no scenario had been written to look for:

- **A read that stores what it read is a write.** Several entities put their state back
  after every call, changed or not. Nothing minded until screens were told about changes
  instead of asking: the read of a bag then counted as a write to the bag, which told the
  screen showing the bag to read it again, for ever. The fix is in the host, not in every
  component: storing the value already stored, or deleting what is not there, writes
  nothing. A write now means a change, which is also what a watcher wants to hear about.
- **A user name is not an id.** The first cut kept a shopper's bag under the name they
  signed in with. That ties stored state to something a person can change and someone else
  can later take. Subjects are now opaque ids given by the scope's identity component, and
  the host takes nobody else's word for them
  ([ADR 18](adrs/0018-identity-is-a-capability-decided-at-entry.md)). A visitor's bag following them
  through sign-in then needed one more thing the model already had: the login team's
  component offers an extension point, and the cart team's registers with it.
- **Ownership on a screen had to be said, to be seen.** Panels were always owned
  registrations, but nothing on a screen showed whose. Once a registration carries its
  team, every screen can label its own parts, and a change of composition is something a
  person can watch: a deal the deals team installs appears, with their name on it, on a
  page that is already open.

**Offline and the edge.** Building the edge host found these:

- The first node hung on its first sync: it held its database's lock while calling the
  origin, which called back. Nothing is held across a call to the origin now.
- A device with no connection had nothing to answer from, because a copy made only of what
  was read through the node is empty for whoever opens the app in a tunnel. A manifest's
  `warm` paths are read ahead on every sync.
- A request with no credentials overwrote the session a node remembered for a scope, so the
  store's node then read ahead as nobody and held nothing. Only a session the origin
  accepted is remembered.
- Under load the same queued request reached the origin twice at once and one copy was
  recorded as refused. A node now runs one sync at a time, and the origin answers a request
  it is already running with "try again".
- A session begun at a store's node was a different session at the origin (ids and times are
  made by the host), so everything after the sign-in arrived as a stranger. An enrolled
  store's node records the ids and times its host gave, signs them with the request, and
  the origin gives its own component the same ones: the same token, if its own check passes.
- A staff PIN was readable in the claims ledger and in a node's outbox after a held sign-in.
  A body sent to a scope's identity component is kept by neither.
- On the iOS simulator the app crashed the first time a component ran: the interpreter's
  default dispatch relies on tail calls the compiler did not make there, and nested until
  the thread's stack ran out. It is built with its portable dispatch, on threads with a
  large stack.
- The filmed tour's floor map refused to make any film whose scenario asked for no floor
  plan, including one that never shows the floor.

**One core for both hosts, the register, and the mesh.** Building these found:

- The two hosts had the same rules twice, in TypeScript and in Rust. They were moved into
  one crate that both run (`framework/core/`), and every scenario passed against it unchanged: the
  rules had not drifted, but nothing had been stopping them.
- A dependency of the sealing code asked for the operating system's randomness, which a
  WebAssembly module with no imports does not have. The core takes its random bytes from the
  host, and that dependency is built without its defaults.
- The first sale rung up at a cut-off register came back from the origin with the right
  order number and the wrong time. The origin runs the payment ledger, which the store
  cannot; the ledger asked for the time first and took the reading that was the order's.
  What a request was given is now kept by who was given it (ADR 34).
- The POS's fallback for "the orders component is too old to give numbers" swallowed every
  other reason for there being no number, so a sale with a forged number would have gone
  through under a random id. It falls back only for that one reason now.
- Stock counted by merge is counted twice if the request that changed it is also run again
  at the origin. What the record answered at the store's machine travels with the request,
  and the origin gives that answer without touching the record: the machine's copy carries
  the change.
- Two machines of one store raced for the first block of order numbers, so which of them
  sold "HW-21490" depended on timing. That is what leasing means; the scenario that assumed
  otherwise was wrong, not the machines.
- Anyone can seal a message for a public key, so "sealed for me" proves nothing about who
  wrote it. What became of a carried request is signed by the origin before it is sealed.

**A return in person with nothing to ask.** Building this found:

- The origin vouched for anyone. In a scope without an identity component a subject is what
  the request says it is, and the first version signed passes and records for that too: a
  signature on a claim. Nothing is vouched for there now.
- A component compared the account's id with the order's, and nothing looked at which scope's
  login the account was from. Any scope's login could have vouched for a customer. The host
  checks it now, for every component (ADR 37); with the rule taken out, its scenario fails.
- The handheld kept the customer's order after it was back in reach. What it was lent is
  kept apart from what it was given, and let go once the origin was asked.
- A code's id is made by a device nobody vouches for, and ends up in addresses and headers. It
  is letters, digits and dashes now, checked where the code is.
- Twenty more scenarios that each compose a store brought the host down: that is how the limit
  on one process was found (ADRs 59 and 60 took it away).
- A check that counted what one machine settled for another failed or passed by which of them
  asked first. It asks what became of the request now.
- The camera of the app could not read a code held so close that its corners were outside the
  picture. The scanner's window is square now, which a code fills better.
