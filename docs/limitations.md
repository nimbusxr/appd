# Limitations, property status, recommendations

## Which properties are implemented, demonstrated, or only theoretical

"Model" means the engine alone, run natively under property-based tests (`framework/engine/tests/properties.rs`).
"End to end" means the acceptance suite against workerd.

| Property | Model | End to end |
|---|---|---|
| Temporal composability: removal reverses exactly the leaver's effects | Property-tested | Demonstrated (two scenarios) |
| Progress: every history settles | Property-tested | Not separately; every scenario relies on it |
| Confluence / history independence: same composition, same structure, whatever the history and schedule | Property-tested against "load from scratch" | Demonstrated for three histories |
| Ordering: a provider is not withdrawn while a consumer is committed to it | Invariant checked after every micro-step | Indirectly (drain scenario) |
| Failure atomicity: a failed activation leaves nothing | Rule test | Demonstrated |
| Recovery: a crash at any point changes nothing about where the system settles | Property-tested | Demonstrated for an injected supervisor crash and for `kill -9` of the host |
| Scope isolation and explicit sharing | Rule test | Demonstrated |
| Durable state independent of code | n/a | Demonstrated (replace, remove and reinstall) |
| Variants: each request reaches one side of a split component, the same side throughout | Rule tests; assignment is a pure function with unit tests; the four properties above run with variants generated | Demonstrated (twelve scenarios) |

What this does **not** establish:

- The paper's theorems are proved for its calculus. The engine is an implementation of that
  calculus checked by tests, not a mechanised proof, and it adds things the calculus does not
  have (drain pinning, scopes with inheritance, hooks).
- The theorems are about *structural* state inside one supervisor. What holds for business
  state, for requests in flight and for several processes and regions is the runtime's doing
  (ADRs 38, 41 and 42), shown by trading through failures and comparing the books, not proved.

## Implemented but not exercised by any test

- The activation timeout (10 s).
- For variants, end to end: more than one variant of a component at once, a variant in a
  scope that inherits its component from a template, a variant draining, and a request that
  is in flight while its variant is removed. The first three are covered in the engine's
  rule tests; the last by a unit test of the assignment only.

## Limitations

The numbers and what is not there yet are on the website, on the page [Limits](src/content/docs/explanations/limits.md), and what
matters while one does something is in the guide about it. This is what else we know: the details behind it, what
was measured, and what concerns only those who work on appd.

**Substrate**
- V8 is the only thing between components in one process, and between a component and the process. Around
  the process are a list of files and system calls and, where the operator switches it on, gVisor (ADR 90). One
  who gets out of V8 can still reach what the process can: every team's components there, and the store.
- A component's steps are counted roughly, not to the instruction, and counting makes it slower where it does
  nothing but compute: by a tenth in Rust and Go, by a third in Kotlin (ADR 89). What it waits for memory is
  not counted: code written for nothing else held the others up for 48 seconds. How many requests it is given at
  once is not limited, and nothing holds back one that is ended again and again. Nobody is told that one comes
  near its limit, as one does that reads a list nothing is ever taken off: the first sign is a request that fails.
- What everybody changes at the same moment is one object, in one thread, however many machines there are: about 600
  changes a second of one article's stock in one place in the simulated cloud, 1,200 to 1,600 on one machine. A copy of an object that others could read from does not exist
  either.
- A component that goes by something it keeps to itself is noticed when it is compared: the first, third, seventh and fifteenth time that what it said could be
  said again, and so on, and then every 512th (ADR 106). If it says something else only now and then, somebody may until then be told what was so a while ago.
  What a component said and was told stays in memory for five minutes after it was used last, and so may the words of a record that was deleted meanwhile.
- Every thread loads every component it runs for itself: about 500 MB with a large application's. V8 shares nothing of
  that between threads (ADR 100). An instance that starts has each of its threads load them before anybody asks. What is released
  later is loaded by each thread once somebody asks it: the first page on a thread that has nothing of an application yet takes 120 to 185 ms
  in the simulated cloud, where the others take 40.
- One isolate runs one build of a component for every application that uses it (ADR 60), and a
  process unloads the ones it has used least once it holds more than 200 (ADR 59). Composing the
  retail store 150 times on one process takes 545 MB.
  The applications' components are kept apart by their wasm instances and the shim, not by V8's
  isolate boundary. The limit is a count, not memory: an isolate that holds a lot counts as one.

**In production** (`acceptance/cloud/`, ADRs 38, 41, 42, 46 to 52 and 56)
- A cash sale takes 0.4 seconds with a bucket that takes 100 ms over a request (ADRs 56 and 58). Every save
  waits for a place outside the region. A new object waits for the bucket as well: beside the rest of
  the request where its name was known in time, which the first request of a kind in each process has
  to teach it.
- A cell needs two of its three places (its two regions and a third). With one left it waits, rather
  than confirm what a lost region would take with it. Stores' machines and devices go on.
- A lost region is a pause of about 25 seconds for everything in its cells, and going home after it, or
  being moved on purpose, one of 10 to 20. A process that dies is one of a second or two, and up to four where the bucket takes 45 ms for each answer, since whoever keeps
  one running there says so (ADR 103). A machine or a zone that is gone, or cut off, is one of some twenty for what it led: its lease has to end first.
  Pages wait with it, where a record they show was there: with one of four gone, 17 to 189 of 200 people, for up to 27 seconds,
  few where it had only some people's own records, nearly all where it had the stock of the article they all looked at.
  No confirmed change was lost.
  A process that is taken away, or makes way for a new version, is a pause like one that dies (ADR 107): with 800 people and some 930
  objects in it, nobody waited longer than 2.7 seconds. Clients that send a key and ask again see a pause.
- A change waits at least twice, one after the other, until two followers have something: that it began, and what it changed. So it takes at least twice as long as the way to the second nearest follower and back: 48 of the
  80 ms in the simulated cloud, where that is 20 and people are 24 away from the region (ADR 114). One that changes several records waits for each.
- A durable object stays where it is when processes are added: new objects go to them, old ones
  do not move.
- Nobody is shown an old version after somebody was shown the new one, but for two cases, for up to 20 seconds and only
  where nothing is changed: at a machine that is cut off from the others, and where the machine with the
  application's supervisor is lost right after a release (ADR 98; a second or two where only the process dies).
- What became of each change is kept for thirty days, in sixteen parts: 1.1 KB each for the first 28 hours and 30 bytes after that, which
  is 2.3 GB for twelve changes a second (ADR 104). How many parts there are is fixed: another number would mean moving what is there (ADR 99).
- A record that was emptied is gone a day later, not at once: until then the change that emptied it can still be sent again. What a component
  deletes in a record that stays is out of everybody's reach, but its bytes stay in storage until the record has been written to for some time.
  A bucket that keeps old versions of its files keeps them. Records that are settled by merge have no end, and stay when they are emptied (ADR 105).
- Of every record that anybody ever asked for, 246 bytes stay in the bucket, though nothing was ever stored in it: workerd says there who has an object
  before it opens it. Of one that was deleted, 412 bytes stay in both regions together.
- What a building's servers had of a deleted record is gone from what they work with, but its bytes can stay in the building's own store for a while: the servers keep all
  they hold in one durable object, and workerd replaces what is stored of one only when as much again has been written. In a building where nothing happens, that is never.
- It is one machine: the distances between places are added by the network, and a
  machine under load looks to the cluster like a bucket that does not answer.

**Model**
- To let a component that provides a capability be split or limited to an audience, a consumer's
  provider would have to differ per request, which the calculus has no notion of.

**Runtime**
- What the engine keeps of an application is written whole each time, 39 KB for the reference
  application: up to twenty times a second while a change is under way, and on the control path only.
  A composition a hundred times larger would want only the changes written.
- One supervisor per application serialises all structural change. Setting up the reference
  application (44 components) takes 0.6 seconds in a cell (ADR 95). Every setup also asks the one
  registry of its cell: where that was in a zone just lost, it waits for the lease to end as well
  (11 to 12 seconds, measured). A release under load takes about a second: it waits until what was promised to
  every thread has run out (ADR 98).
- What is counted knows the version of a component and not its configuration. Two configurations of
  one version, one after the other under the same variant name, are counted together: give the
  second another name.
- An application that was let in at another (`appd let-in`) is known by its host's key. Moved to
  another cell it has another, and has to be let in again.
- An application that was let see another's machines (ADR 86) knows when each was last heard, up to a
  minute late. A machine that is cut off and one that is switched off look the same to it, and what
  waits on either to be sent is not known until it is back.
- A wasm instance handles one call at a time; concurrent calls take more instances from an
  unbounded pool.
- Who a request is from is the scope's identity component's word. The example's (`accounts`)
  is a demonstration: a visitor's token is good for ever, and nothing limits how often a member of
  staff may try a PIN. PINs and standing keys are kept as hashes only, and the pages of the
  demonstration say what they are. Customers sign in at a provider outside, and the shop has no
  password of theirs (ADR 154). The host keeps an answer for three seconds, so a session that is signed
  out still works that long. In a scope with no identity component the subject is whatever
  the `x-subject` header says, and nothing authenticates it. A request without a subject is
  in no audience.
- Where a device is, is what it says. The shop's page and the iOS app send the position the
  device reports, and `store-guide` believes it: anyone can claim to be in the store. That
  shows them a map and a shelf count, and nothing else depends on it. The store's beacons are
  configured, answered at `/beacons` and drawn in the demo, but nothing listens for them:
  position comes from the device's location service, and there is no NFC. A real store would
  refine position from beacons on the device and would not take the result on trust for
  anything that matters.
- Screens. A button may name any route of the scope, and the client believes the
  description it is given, so a frontend component can make the person at the screen call
  anything they could call themselves. A screen asks every panel on it to render, one after
  another, on every request. A component that would say the same again need not run for that (ADR 106), but all it goes by is asked
  again, and a client that already has the panel is spared only the sending. What a client is told to ask for again is whole panels. A client meets a block it
  does not know by drawing its `fallback`, or by leaving it out where it has none: nothing yet says which blocks a version of a screen may
  use. The days that `starters/pieces` writes (`day`) are those of UTC, and not of the device. The photos are small (made from pictures
  on Wikimedia Commons and Openverse; `examples/omnichannel/media/credits.json`).
- Two iOS apps have run on a real iPhone, the shop's and the calculator; everything else on a simulator and an emulator only. They
  reach the host over plain HTTP there. Their scanners have read real codes through the simulated
  camera (the scenarios give it a picture to look at), not in a hand, at an angle. Nor has an app slept on a
  phone: iOS may take back the port its node listens at. The node asks for it again, but another app could
  have taken it meanwhile, and be asked in its place.
- The Android app does not offer the assistant's tools to the phone's own assistant, which the iOS
  app does through Siri. The assistant inside the application is a screen like any other, and is there.
- The Android app holds a node on 64-bit ARM only, and asks for Android 11 or later.
- To a browser, what a component answers with is text and pictures: no script in it runs (ADR 94). A web app is
  shown inside no page of another address, and cannot say yet that it may be. Its session is where its own
  scripts can read it, and cannot be kept in a cookie that they cannot.
- A link opens another application, or another session, only in an app that is being developed (ADR 93). In one
  that people have, a store's device has to be told what it is by the app's own code, from what the operator's
  device management gives it: the example does not do that yet.
- How long an answer took is known from when a host has the request until its answer is whole. The
  way to and from the person is not in it, and a request that reached no host is in no number. A
  process or a device that dies, or is stopped, takes up to ten seconds of what it measured with
  it: these are measurements, and the counts beside them are exact. Only the steps they are kept in can be asked
  for as a limit (10 ms to 30 s).

**Business logic in the example**
- A request that ends in a refusal, or is cut short, has what it did undone (`appd::undo`, ADR 53).
  Undoing is a component's own operation: one that does not name it keeps what it did. Where a run
  died and no later one is sure to have got as far, that is a claim, and a person looks (ADR 134).
- The login is a demonstration (see Runtime, above).
- Where customers sign in is a stand-in too: Dex, in a container on this machine, with two people whose
  passwords everybody knows (`sign-in.yaml`). Whoever signs out of the shop is not signed out there.
- The payment provider is a stand-in (`provider.mjs`) that runs on this machine: it knows a name it
  has been asked under before, declines one card, and loses the answer to another, as real ones do.
- An order's number comes from one counting durable object for the scope, so every order
  placed passes through it. That is right for a number people read out, and a bottleneck
  at scale.

**Offline and the edge** (ADRs 20 to 37)
- A node's key is a file only its owner can read; in the iOS app it is in the Keychain, in the
  Android app sealed with a key of the Android Keystore. The node's key itself is not made in the
  device's secure hardware: whoever can read it, there or in the app's memory, can be the node.
- The stored state a node is sent (its replica) is not signed, but for a person's own records, which are signed for the
  device they go to. The bundle and the grants are. A node in development mode (no operator's key) trusts the first origin it meets.
- A store's staff can sign in while it is cut off because the hashes of their PINs are on its
  devices. A 4-digit PIN can be found from its hash in minutes.
- A condition is asked with no connection of the component that answers it, if that is on the
  device, and otherwise goes by the origin's last signed yes, for twelve hours. Either way the
  device may let in somebody the origin no longer would. What they do there does not count at
  the origin; what they see, they have seen.
- An answer to a condition is kept for three seconds at the origin. A guarded component with
  many addresses is still asked about once for each session and device in that time.
- A node remembers one session for each scope, the last one used, and reads ahead as that
  person. A store's node with several people on shift copies what the last of them can read.
- What a change wrote is at the node with its answer (ADR 155), unless that is more than 64 records or 32 KB. What somebody
  only looked at, and who they are right after they signed in, it has a moment later: a connection that goes before that
  leaves the node without it.
- For a kind that may begin at a node (`begin`), the node cannot tell a record that was never
  made from one it was not given.
- A register that is cut off takes a card without knowing whether it will be declined: the payment
  provider's key stays at the origin, and the card is charged when the sale is run again there. It
  numbers sales from a block of 4,000 order numbers it was given ahead; when those run out it can sell
  nothing more until it reaches the origin. Order numbers from two places do not say which came first,
  and a block never used is a gap.
- What a request did to a merge-settled record at a store's machine stays done if the origin
  later refuses the request (the goods left the shelf; the refused sale is a claim).
- Where the machine in a building did what a handheld asked and its answer was lost, the handheld
  does it as well, and both count it until they reach each other or the origin (ADR 79): then one
  takes its own back. If the machine breaks for good after it told the origin of the request and
  before it sent its copy of the record (one after the other, within a second or so), its count is
  lost with it, and the handheld's was taken back: the record is one too few. The request is not lost.
- Only six shapes of merge exist (counter, fields, last, most, least, union), chosen per key
  of an entity's state. Copies are exchanged whole, not as differences, and removed fields
  are remembered for good. Whether a team chose the right shape for a key is the team's claim.
- An enrolled store's machine is trusted for the merge-settled records of its scopes: it can
  write any count, as itself. It cannot write as another machine in the eyes of that
  machine, but the origin takes one enrolled machine's copy of what another wrote.
- What a node asks another first is sealed; what peers exchange goes over plain HTTP, signed and
  readable.
- A node that others ask first (ADR 79) and that is one machine says "done" before a second one has it:
  what a handheld asked, the handheld keeps too, but what was done on a screen the machine serves
  itself is lost with it, if it breaks for good before the origin has it. A single edge server is one machine too:
  its store (ADR 111) is on the same one. If there are two such nodes, and
  some people reach only one and some only the other, both decide. Three edge servers that are one node
  (ADR 87) have neither problem.
- When such a machine breaks for good, the order of what it had decided can be another one afterwards:
  nobody is left who knows which of two people was first. The same is true when all of a building's edge servers
  are gone at once, for as long as they are: each handheld then decides for itself. A building with one is there each time
  that one starts again.
- **The last second before a line is cut.** What the origin decided reaches a building's node about a
  second later. When the way out goes abruptly the node does not know that second, and may give somebody
  what the origin just gave another. It is found when the line is back, and the origin's word stands
  (`node acceptance/cloud/edge-servers.mjs try steady --abrupt` counts how many are told another number then).
- **Three edge servers** (ADR 87): all of a building's requests go through one durable object on one of
  them, and how many that carries was not measured. A server that is gone or cut off holds changes up
  for about twenty seconds, until its lease is over (where only its program dies, for a moment, ADR 103), and so does one that is alone, if its
  container is made anew without its `/state`; while a machine of the building's
  store comes back, changes waited for up to five. In the container only public
  certificate authorities are believed; a company's own needs a configuration of its own
  (`framework/cli/edge.mjs --authority` writes one). A browser's connection to them is not encrypted yet.
- A node believes another only after it has reached the origin itself once: that is where the list of
  enrolled nodes comes from. Neither app can be told of a node to ask first yet.
- A node that carries requests for another can drop them or hold them back, and knows who it
  carried for and how much. Anyone can use up the 200 requests a carrier keeps for one sender.
  An app's node knows only the others that whoever opens the app names (`peers`). The scenarios show carrying
  between nodes of the edge host program.
- The origin still decides in two languages' worth of places: the core and the engine are
  Rust, but the supervisor that drives reconciliation, and the order in which the host stores
  and calls things, are TypeScript.
- A person's own device that comes back with much to send over a slow line goes on by itself until it has
  (ADR 91). What it cannot do itself, a payment say, has to wait that long: the apps ask again for a
  minute, and then say that it could not be done.
- Someone who shows who they are (ADR 35):
  - The code can be read by anyone who sees the screen. They can do nothing with it but what
    its owner asked for, and they can read the order in it: what was bought, the name, the
    amount. The code does not say which machine it is for.
  - A phone that was stolen unlocked and signed in can show codes as its owner until its
    passes are withdrawn, and a handheld that is cut off goes by what it was last told of
    withdrawals. What it takes back meanwhile is refused at the origin and kept as a claim;
    the refund would have gone to the owner's own card. The apps ask for the
    owner's face, finger or passcode before they show a code; that has never run on a phone (a
    simulator or an emulator without a screen lock skips it), and the web page does not ask.
  - A pass lasts 12 hours and signing out does not withdraw it: the operator's `appd withdraw`
    does. A phone that has not been in reach for 12 hours can show nothing.
  - The time a request was made is the enrolled machine's word, and clocks may differ by a
    minute. A machine whose clock is far out believes nobody.
  - What was shown stays on the handheld for a day, for the receipt. The order it held is let
    go as soon as it has asked the origin.
  - A code holds one order of ordinary size. An order too long for one code is refused as too
    large; how many lines that is has not been measured.
  - The same item can be taken back at two counters that are both cut off. It is refunded once;
    the second item is on a shelf, and a claim tells a person so.
- An artifact has one signature. Publishing the same artifact again with another key
  replaces the signer, for every application.
- Requests on a node that run components are handled one at a time.
- Obligations (`hold`, `release`) are the origin's: on a node they do nothing, and take
  effect when the request is run at the origin.
- A store's machine that comes back after hours alone sends what waited eight at a time, but one
  POS's sales one after another (ADR 51), each taking one to two and a half seconds. It answers
  its POS terminals itself until all of it has arrived: a POS that rings up a sale every second or two
  never catches up while it sells. Six that did for 35 seconds took one to three minutes.
- A record a store's machine holds and nobody there looked at is asked for again in turn, twenty
  every five seconds: with ten thousand of them it can be three quarters of an hour old when the
  store is cut off (ADR 52).
- A sale is confirmed when the store's machine has it on its disk. While that disk answers
  nobody, the POS terminals wait, however long that is.
- The edge host's own tests are of what is its own: storage, the listener, keys, times, what it remembers, and what a node does
  where its origin is slow, silent, or something else answers in its place. The rules it runs are the
  core's, tested there, and its behavior is covered by the acceptance scenarios in
  `acceptance/features/appd/offline/`. Idempotent replay, settled and held claims, leased numbers,
  merging between machines and carrying are covered there; a tampered bundle or artifact
  reaching a node, a forged outcome handed back by a carrier, and a peer that answers with
  another key than it announced are checked by code and by no scenario.

## Recommendations

1. **Before a component runs that you do not trust:** run the image in gVisor (ADR 90) and require signed
   artifacts (`appd trust`). That still leaves it in one process with the others.
2. **Pin the Rust toolchain** in `mise.toml` (it says `stable`; installing it moved this
   machine's global stable to 1.100.1).
3. **Keep the engine and the core host-independent.** They are Rust crates with no dependency
   on workerd, and the edge host already runs both natively. If workerd's experimental APIs
   move, or a hardened runtime is wanted from the start, the alternative is a Wasmtime-based
   or native origin linking the same crates; only `framework/host/`, which is storage, isolation and
   the front, would be rewritten.
4. **Move the ABI to the WebAssembly component model** (typed interfaces instead of JSON) when
   the substrate allows.
5. **Model-check or mechanise the engine** if the guarantees are to be relied on, including
   the additions the paper does not cover.
6. **Decide whether ordered effects are needed.** If they are, they need an explicit ordering
   key; arrival order would break history independence.
