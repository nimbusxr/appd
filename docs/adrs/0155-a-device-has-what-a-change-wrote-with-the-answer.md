# ADR 155: A device has what a change wrote with the answer

Status: accepted, adds to ADRs 25 and 141

**In the context of** a device (or a building's server) that passes on what people do while the origin can be reached,
**facing** that it fetched copies of what they had changed only afterwards, in the background, so that whoever lost their connection right after a change looked at a screen on which it had never happened,
**we decided for** copies that come along: the node says with the change that it wants them, and behind the answer, in the same body, are the records that the change wrote and those that the screen behind it read,
**and neglected** a node that does the change itself as well (what a component asks outside, and a number that is given once, are the origin's), holding back the answer until the node has caught up (a round trip more for every press), and sending the copies after the answer (nobody who has the answer would know whether they are there),
**to achieve** that what somebody was told they did is on the device in their hand,
**accepting** that where a node asks for them the answer to a change is larger, and about a millisecond later,
**because** the origin has just had these records in its hands, and nobody else knows as exactly which ones they are.

## Detail

### On the wire

The node sends `x-appd-copies: own`, or `enrolled` where the operator enrolled it, with a change that it signs, or with a list of them (`_together`). The answer says `x-appd-copies: <n>`: the first `n` bytes of the body are the answer, and the rest is `{ "generation", "entities", "refused" }`, which says of these records what `_edge/replica` says of all. The node cuts it off. An app
never sees any of it, and cannot ask for it.

Servers and devices get a new appd at different times (ADR 147). An origin that does not know the header answers as before, and a node that does not send it is answered as before.

### Which records

- **Of a change, those it wrote**, wherever in it that happened, and not what it only looked at. One that it wrote what was there already comes too: the node may have an older copy, which says something else. **Of the screen behind it, those it read.** Of a list, those of all its changes.
- **The same rule as ever says which of them this node may have**, and as whom: it is the same code that answers `_edge/replica` (`copiesFor` in `framework/host/src/edge.ts`; `copies` in the core). A person's own are signed for their device. To whoever did not sign as a node nothing goes along.
- **Nobody waits long for them.** Over 64 records or 32 KB the ones of the screen stay behind, and if there are still too many, all of them. And so do all of them if they are not there a second after the request came (an answer that took longer than that itself waits 50 ms
  for them, and no more). They take one or two thousandths of a second on a server with little to do, and up to 260 where 12 scenarios at once kept one busy: with a limit of about 50 ms, 17 of 210 changes there went without, and a server that has much to do is where a device loses its way to it most easily. A change that was refused brings none, nor does one
  that was sent again, of what its first time wrote.
- To find out which they are costs no further question. Whoever carries out the request notes them, and a record that is asked in another process says with its answer what it asked in turn.

### What the node does with them

- **It takes them before it hands on the answer**, by the code that takes what it catches up with (`takes` in `framework/edge/src/node.rs`), and under the same guards. It still catches up afterwards, and nothing rests on their having come.
- **They are only some.** No other record is touched, and one that something was done to here that still waits stays as it is.
- **Two copies may cross**: these, and those the node was just fetching. Each says how often its record had been written by then, and the older one never takes the place of the newer (`newer` in `framework/core/src/nodes.rs`). Where that cannot be told, the node keeps what came last and asks again.
- **What the origin may have done is done here only on a copy without it.** The origin is asked for a change, does it, and its answer does not come: then the node does it too, and the two are found to be one as soon as the origin says what became of it. Until then a copy from the origin may have it in it, and with the node's own on top
  it would be there twice, on every screen in the building, for as long as the way out is gone. So a node that catches up takes its copies once every change it is asking the origin for at that moment is answered or done here, which is never longer than it waits for an answer (`passes`). And of the records that such a change wrote it takes none until the origin has said what became
  of the change (`unsure`). It does not do so with copies that come along with somebody else's answer: where one answer is lost and the next one, about the same record, is not, a change is there twice until the node has asked again, about a second later.
  Such a copy may come by way of another node as well, which had it from the origin and knows nothing of that change. Of a record settled by merge a node therefore takes from others only what they counted themselves, and not what the origin did, while it is in doubt. It is also in doubt about all that waits when it starts, for it keeps
  no list of these on its disk. And with its own copies it says of which records that is so (`unsure`): whoever is handed one goes by what it says is the origin's, and not by what it had from the origin itself.
- **What the origin refuses** it says of whoever made the change. The node lets go of it only where nobody else is signed in.
- If another version of the application runs at the origin by now, it takes none, and catches up.

### Through a building

A handheld asks the building's server, which passes the change on as the handheld signed it. The copies go the same way back, to the handheld. The server takes those that it may have as well: if the way out goes next, it is the one that is asked. Where the server decides by itself nothing had to change: the
handheld keeps what it asked and does it on its own copies before anything runs there (ADR 79).

### What does not come along

- Who somebody is, right after they signed in (ADR 153): their device asks once more, and until then it has no word on them. So the screen that comes with that answer brings no copies.
- What was only looked at, with no change: as before, a moment later.

### How much later the answer is

| Until the answer was there, the middle of 300 (and of the slowest 5 in 100, the quickest) | before | with copies |
|---|---|---|
| a change, whoever asks for no copies | 1.8 ms (2.6) | 1.8 ms (2.5) |
| the same with a screen behind it | 5.3 ms (7.4) | 5.2 ms (7.6) |
| a change that a node passes on, at the origin | 2.0 ms (2.8) | 2.6 ms (3.7) |
| the same with a screen behind it | 5.5 ms (7.2) | 6.0 ms (8.3) |
| a change, for the app on the device | 3.0 ms (3.9) | 3.9 ms (5.0) |
| the same with a screen behind it | 6.8 ms (9.7) | 7.6 ms (10.8) |
| 10 changes in one request, with the 10 records they wrote | 9.3 ms (12.7) | 10.4 ms (13.4) |
| 32 changes in one request, with 32 records | 29.7 ms (37.6) | 31.7 ms (40.9) |

On one machine, with `appd serve` and `appd-edge`, both versions side by side and asked in turns. In the first six rows about 570 bytes came along (a person's own bag, signed), in the last two about 110 for each record. The device asked the origin for its copies as often as before. In the cloud, and over a slow line, it was not measured: 32 KB
take a quarter of a second at 1 Mbit/s, which is why it is not more.

**How we know.** `features/appd/offline/right-after.feature`, on an origin that is too busy whenever a node wants to catch up: the way out goes right after a change, after one with a screen behind it, after a list, for a building, and for somebody who walks out of the building's reach. Without the copies all five fail. `framework/host/copies.test.mjs` runs the host in processes that end at any moment and checks
that no copy is older than the answer it came with. `first.feature` has an origin that is still at a change when the machine in a building takes its copy. What a node does with copies that cross, that come late or that are for somebody else is tested in `framework/edge/src/node.rs` and `store.rs`.
