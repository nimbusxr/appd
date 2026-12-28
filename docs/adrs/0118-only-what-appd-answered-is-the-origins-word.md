# ADR 118: Only what appd answered is the origin's word

Status: accepted

**In the context of** a device that has kept what somebody did with no connection, and sends it once the origin answers again,
**facing** that much else on the way answers too: a page to sign in to a network, a proxy, a firewall, a balancer with nobody behind it, a page that says when everything is back. A node went by the status. Any below 400 meant that
the origin had done it, any other below 500 that it had refused, and in both cases the node let go of what somebody had done. A 403 from a firewall took an enrolled machine's enrolment away as well,
**we decided for** a header that every host of appd puts on each of its answers, `x-appd: 1`. An answer without it is nobody's: it means that the origin was not reached. What became of a request that was sent later, only the word that comes with it says,
**and neglected** signing each answer, as what a node must be able to rely on for longer is signed (who it is enrolled as, who a session is, the code it runs): nobody on the way lies on purpose here, and what does has the certificate; asking the origin
for a second answer that confirms the first; and guessing by the kind of content or by the length,
**to achieve** that nothing somebody did is lost, however long something else stands there,
**accepting** that whatever stands before the origin has to hand on headers that begin with `x-appd`, and that an origin gets a new version before its nodes do: a node with this rule takes an older origin for something else, and goes on alone,
**because** a status is what everybody on the way has as well, and only appd knows what became of a request.

## Detail

`OURS` in `framework/core/src/browsers.rs`, `close` in `framework/core/src/replay.rs`, `its`, `settled` and `send_waiting` in `framework/edge/src/node.rs`, `became` in `framework/host/src/answers.ts`, `replayed` in `framework/host/src/index.ts`,
`its` in `sdk/web/worker/worker.ts`, `persist` in `sdk/web/src/index.ts`.

- **What it goes for**: what people ask through a node, copies of records, which components it has, what it hands in of how long answers took, whether the origin is there. What is signed was safe before: grants, enrolment, numbers handed out, that a node
  was removed, what nodes carry for each other. A node that is asked first in a building seals what it says, and what it passes on it judges by the same rule.
- **In a browser** the worker beside a web app does not show such a page in the place of the application, and does not keep it as one of its files. A redirect is followed: it may lead to where somebody signs in.
- **In an app** the SDKs go by the same rule. Such an answer is as if nobody had answered: it is asked again for up to a minute. Then a button says `unreachable`, and pressed again it is still that one change (ADR 117). What a screen showed stays.
- **What the origin says of a request that was sent later** (`x-appd-replay`): `applied`, `refused`, `held`, `settled` and `failed` end it. Without a word nothing is decided, and the node has it still.
- **`failed`** is a claim, like what was refused (ADR 26): the component that does it at the origin broke down over it eight times. The origin counts, and keeps the claim, with the component and how it broke, before it says the word. So the request is
  always with one of the two. If the claim cannot be kept, the node hears no word, and sends it again. It used to be over in three seconds, and only the device knew of it.
- **When it is sent again**: after one second, then two, up to a minute. Eight times are two minutes. What is new is sent at once, and so is everything when the origin is back.
- **What came after it goes on meanwhile.** What has nothing to do with it goes at once. What has to do with the same record keeps its place, and so does what was only kept for the origin, of which nobody knows what it will touch: the return of a book does not
  overtake its loan because a component had to be asked twice. They wait until the request has become something, or was sent eight times without that: one that a firewall never lets through is still sent then, and keeps nothing back.
- **Whoever stands at their own device** waits for it no longer than for anything else (ADR 91): what cannot be done there goes to the origin after three seconds, without it.
- **The status of a node** says it: `instead` is the HTTP status that something else gave.

**How we know.** The tests in `framework/edge/src/node.rs` that have something answer in the origin's place, `framework/host/answers.test.mjs`, `features/appd/offline/in-its-place.feature`, and in
`features/appd/offline/replay.feature` the component that breaks down over one change each time.
