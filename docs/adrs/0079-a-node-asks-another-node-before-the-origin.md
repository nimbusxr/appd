# ADR 79: The operator says which node another asks before the origin, and that one decides while the origin is out of reach

Status: accepted

**In the context of** people who work in one building with a device each, and lose the way out of the
building now and then,
**facing** that every device then decided for itself although they could still reach each other, so
that two people were given the same job, and that the machine in the building was only a peer that
counts could be exchanged with,
**we decided for** an ordered list the operator gives a node, of the nodes it asks first:

```sh
curl -X PUT :8790/_edge/nodes/handheld-7 -d '{"origin":"https://…","app":"…","scopes":["reno"],"first":["http://10.0.4.2:8791/_mesh/reno-box"]}'
```

It asks the first of them that answers, then the origin, and decides by itself only where nobody
answers. The one that is asked passes everything on while it reaches the origin, and answers by
itself, for all of them, while it does not,
**and neglected** letting devices find each other and vote (devices come and go, and most of them
leaving would stop the rest), and an address in the building that looks like the origin (it would
need the origin's certificate and key, and to be trusted with what only the origin may say),
**to achieve** one place that decides for whoever can reach it,
**accepting** that the list is the operator's to get right, that the machine is one holder of what it
decided until the origin or whoever asked has it too, and that two machines that cannot see each other
both decide,
**because** a device already knows how to be decided for (it passes on and keeps a copy) and how to
decide (it runs what is embedded): the only new thing is whom it asks.

## Detail

- `first` is a word about order, not about a place. appd does not know what a building is.
- **Who is believed.** Both have to be enrolled by the operator for a scope they share, by the list the
  origin signed. So a node has to have reached the origin once before it asks another.
- **What goes between them** is signed by whoever asks and sealed for the one it is for, and the answer
  is sealed for whoever asked, with what already seals requests for the origin (`framework/core/src/seal.rs`).
  Each message is answered once, and one that was refused stays refused: what is said is said for one
  start of the node and one list of the nodes it knows. No certificate has to be put into a building.
- **Who asks stays who asks.** The request carries the handheld's own signature all the way to the
  origin, conditions are answered for the handheld, and so are the numbers and ids it was promised:
  the machine, the handheld and the origin come to the same ones.
- **Two holders.** What a machine decided by itself is kept by it and by whoever asked. If it breaks
  for good, they give it to the next machine or to the origin; its id makes it one change.
- **Both did it.** The machine does what it is asked and its answer is lost, or takes longer than
  whoever asked waits (eight seconds). A handheld cannot tell that from a machine that never heard
  it, and does it as well. A record with one authority comes to the same, because the request has one
  id. A counter that is settled by merge would not: each node adds to its own part of it, and the two
  parts are summed. So a request carries whose count of it stands (`counted`, signed with what it was
  given), and keeps how much this node had added. Whoever is handed a request it did itself says that
  its own stands, and sends what it wrote; the origin says so of the first it heard. The other takes
  its own back. Where the machine and the origin say different things, the origin's word is the last,
  and what was taken back stands again. Until two that did the same have reached each other, or the
  origin, each counts it: the number is one too many for that long.
- **A copy says which changes are in it** that the origin has yet to hear of: their names, and which node
  carried each out (`unsent`, beside the record). A second machine has copies of what the first one
  decided, and goes on from there when that one breaks. Then the same changes come to it once more, from
  the handhelds that asked for them, or from the first machine when that was only silent. Done again on
  copies that have them, three turns would be six. So a change that is in a copy is kept for the origin
  and writes nothing in that record, whichever of the two came first, and by whichever way; a record that
  lacks it gets it. That is one rule, for a machine, a third one that copies from the second, and a
  handheld (`has` in `framework/edge/src/runtime.rs`). Whoever asks for such a change hears that it was
  done, and what came of it once the origin has said so (202): what the machine that has it only from a
  copy would answer is what is there now, and not what they were given. The names go with the copy: the
  origin's has none. In a record settled by merge, which is never replaced, they go when the origin was
  told, or after thirty days. A node of an earlier version neither says them nor asks for them, and with
  one of those it is as it was.
- **The machine that did it may be gone for good.** Then nobody tells the origin that it did what the origin was
  asked for once more, and a counter would stay one too high. So whoever has such a change from a copy says its name
  when it hands its records in (`unsent`). Where the origin did it itself, the count of the building stands, and the origin takes its
  own back (`askedHere` in `framework/host/src/changes.ts`). One that nobody has asked for at the origin yet is said again the
  next time. Two counts stay where a handheld reached nobody and did the change by itself, and the machine that did it as well is gone
  for good and had given a copy to a third.
- **What somebody was told stays on their screen.** A machine answers a handheld, and is out of its reach
  before the handheld has another copy. It goes by the same names: what it was told of, and what no copy
  here has, it does on top of its copy before it runs anything by itself (`one` in
  `framework/edge/src/node.rs`), with the numbers and ids the machine gave it. What others did since its
  last copy it cannot know, so a place in a queue may be another than the one it was told until it
  reaches somebody again.
- **Whoever asks says how long the answer may take.** What a node says to another carries it, sealed with
  the rest: `"within": [60000, 15000]`, in milliseconds, for the whole answer and for how long the origin
  may say nothing of it. Whoever asked waits four seconds longer than the first of the two. The node that
  passes the question on goes by that and by nothing else, whatever the question is, so it has given up,
  and can say so or answer by itself, while whoever asked still listens. Otherwise a machine that waits for
  a silent origin is taken for one that is gone, and whoever asked decides beside it. A node of an
  earlier version says nothing of this: it is waited for as before, 60 seconds. One that is told and
  does not know it passes over it. Nobody is waited for longer than those 60 seconds, whatever they say.
  A machine that asks a third one first, and the origin after it, has the same time for both together: it
  goes by what is left, and tells the third one four seconds less than that. That is so for what nodes ask
  by themselves. What a person asks has four seconds at every machine, which cannot be shared out like
  that: through two machines in a row, the second of them silent, it takes up to twelve seconds, and the
  handheld waits eight. Nothing that is set up here has two in a row. The figures are in
  `framework/edge/src/waits.rs`.
- **For whoever uses a handheld nothing is different while such a machine answers.** Its app is told that it is offline (`link` in the
  node's status, `x-appd-offline` with an answer) only where the handheld decides by itself, and then how much the handheld did by
  itself: what the machine took, the machine sends. A screen that an edge server serves is not offline either. That an edge server
  does not reach the origin stands in its status, as `problem`, for whoever looks after it.
- **What was done where nothing answered** is handed to the machine when it is in reach again, done
  there too, and kept as it came for the origin to decide. That happens before the next change on that handheld, and by itself:
  as long as a handheld has something that nobody else knows of, it decides what comes after it too, beside a machine that answers
  everybody else. So it does not wait for its next turn to catch up, which is put off after it failed. (It was: a handheld that got no
  answer once went on alone for fifteen seconds and more, and gave turns that others had. A test on a slow machine found it.)
- **A question without an answer** says that a machine is gone only if it answered nothing since that was asked. The same goes for the
  origin: one record there may be busy while it answers everybody else.
- An edge server listens for other nodes at a port of its own, and answers nothing else there (ADR 87).
- **One node may have several machines** that confirm nothing before a second one has it (ADR 87). Each
  has an address of its own in the list. While another machine takes the node over they say that it
  changes hands, and a change waits for that.
- A single machine has no second holder: what is asked on a screen it serves itself is only there until
  the origin has it.
- `acceptance/features/appd/offline/first.feature` holds this.
