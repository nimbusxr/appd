# ADR 151: A node tells the origin many changes in one request, and an origin that is slow is told as well

Status: accepted, changes ADRs 50 and 51

**In the context of** a node that decided by itself while the origin was out of reach, and has that to tell it afterwards,
**facing** that it told its changes one by one, eight at most at the same time and those of one record one after another, so that 200 of them took as many times the way there and back; and that an origin which took more than two seconds for every answer was out of reach for good, and was never told anything,
**we decided for** a request that carries what waits, up to 200 changes or 2 MB, the next one when the answer is in; and for two answers to two questions: whether somebody here waits for the origin (two seconds, as before), and whether the node itself can tell it (as long as it takes, up to a limit that grows from four seconds to four minutes),
**and neglected** `_together` (ADR 141), which is one person's, of one scope and one after another; a longer wait for everybody; and lists between the nodes of one building,
**to achieve** that everything decided at a node arrives, however slow the line or the origin is, and that a day's work takes a few requests,
**accepting** one more address that both sides have to know, and that an answer which is lost leaves the node not knowing about a whole list,
**because** every change has a key of its own under which the origin keeps what became of it: whatever is told twice is done once.

## Detail

### The request

`POST /{app}/_edge/told`, signed by the node as everything it asks is, with `{ "within": 5000, "told": [{ "method", "path", "headers", "body", "after": [0, 3] }] }`. `after` names those in the same list that have to be over before this one is begun. The answer is
`{ "became": [{ "status", "is", "answer", … }, null, …] }`, one for each, and `null` for what was not begun.

- **What a list may be** is in `framework/core/src/told.rs`, and so is what a node puts into the next one (`lot`). Whatever is no such list is refused whole (`400`, `BAD_LIST`), and an address that is no component's cannot be in one.
- **Each is judged as when it comes alone**: its session, its signature, its size. It goes the same way through the origin as at its own address. A node that was removed hands in what it has, as before, and is told so once for the list.
- **The order is ADR 51's.** Changes that touched the same records go one after another, and up to eight of the others are done at the same time. A refusal is an outcome like any other: what comes after it is done. One that came to nothing (nobody could do it just now) keeps back only what comes after it.
- **After five seconds no other is begun.** The rest goes with the next list. One is always done, or a slow origin would be asked for ever.
- **One that is larger than what a list may be** goes by itself, at its own address.

### How long is waited

| Who waits | For what | How long |
|---|---|---|
| Whoever asked something here | whether the origin is there | 2 s |
| Whoever asked something here | its answer | 4 s at an enrolled node, 10 s on somebody's own device |
| The node, while people are answered here | whether it is there | 4 s, and twice as long each time nobody answered, up to 4 minutes |
| The node | what it asks and tells | as before, or four times what the origin took to say that it is there, or twice what it took last |

The second pair is asked beside the first (`tells` in `framework/edge/src/told.rs`, next to `tick`), so nobody waits behind it. While the origin is that slow the node's `link` stays `down`: everything is decided here, and is told a little later. Between two times it leaves the origin alone for as
long as the last one took, up to a minute.

### What can go wrong

| | |
|---|---|
| The answer is lost, or did not come in time | The same changes are told again, in a list a quarter as long. What was done is answered from what was kept, what is under way is waited for |
| Another server of the building has the node now | It tells what it has not heard of. The origin knows those by their keys |
| The origin is older | It says that it knows no such address (`404` with `x-appd`), and is told one by one for as long as the connection is there. The next time it is tried again |
| Something on the way lets no list through | The same: anything that is no word of the origin's is no outcome |
| The node asks others first (a handheld in a building) | It hands them its changes one by one: they are near, and have their own to tell before these |

### What it brings

200 changes that a node decided alone. How long after the line was back the origin had all of them, on a machine of GitHub's with four processors that runs both; the middle of three, and one each where an answer takes 3 s:

| The origin's answers come | The changes | A device, before | now | An edge server, before | now | Requests, before | now |
|---|---|---|---|---|---|---|---|
| 100 ms later | all of one record | 27.6 s | 2.9 s | 22.5 s | 2.4 s | 203 | 5 |
| 100 ms later | each of another record | 3.5 s | 3.4 s | 3.9 s | 2.7 s | 203 | 5 |
| 3 s later | all of one record | none after 150 s | 11.1 s | none after 150 s | 11.0 s | | 9 |
| 3 s later | each of another record | none after 150 s | 11.7 s | none after 150 s | 11.4 s | | 9 |

Changes that have nothing to do with each other went eight at a time before as well: what is left there is the origin's own work, about 12 ms for each. Buildings of one and of three servers that were broken in all the ways of `acceptance/cloud/edge-servers.mjs`, with an origin
3 s away once the line was back, had told everything after 12 to 42 s. Before, one of them was given up on after a minute in which nothing was told.

What a server does beside its round costs it little: with nothing to do it takes 550 ms of a processor in a minute, and took 480 before.

**How we know.** `framework/host/told.test.mjs` runs random histories: lists that are cut anywhere, answers that are lost while the list is still being done, processes that die, a second server that tells the same again, and an origin that is replaced by a newer one in the middle. Each change
is done once, in its order, and has the answer it would have had. The node's side has its tests in `framework/edge/src/told.rs`, and `features/appd/offline/late.feature` tells an origin that takes three seconds for every answer, from a device and from a building's server.
