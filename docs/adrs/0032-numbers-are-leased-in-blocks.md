# ADR 32: A sequence is the host's, and a store's node is leased blocks of it

Status: accepted

**In the context of** numbers handed out in order (an order's number), needed by a register
that cannot reach the counter,
**facing** one counter at the origin, a store that must go on selling, and a customer who is
handed a receipt with a number on it that must be the order's number afterwards,
**we decided for** making a sequence something a component declares (`sequences` in its
manifest) and asks its host for (`sequence(name)`), with the one counter kept by the origin,
blocks of numbers leased ahead of time to each enrolled store node whose components declare a
lease, and the number a request was given kept with the request, so the origin gives the same
number when it runs the request again, if that node was leased it,
**and neglected** a counting entity in the component (what was there: it cannot be asked
offline, and cannot be merged without handing out a number twice), numbers with a node's prefix,
and random ids (not something to read out at a desk),
**to achieve** a sale at a cut-off register that is the same order, under the same number, at
the origin afterwards,
**accepting** that numbers from two places do not say which came first, that a block a node
never uses is a gap, and that a node which runs out while cut off can number nothing more,
**because** no number handed out twice is the property that matters, and a lease keeps it
without a conversation.

## Detail

`"sequences": { "orders": { "lease": 40 } }`. A scope's numbers of one name are one component's
to hand out: the engine treats a sequence as an exclusive claim, like a route or an entity kind,
and variants of the component share the counter.

The origin's ledger keeps the counter and every lease (sequence, node, from, to). A node asks
for more when it has under half a block left, signing the request as itself; the origin signs
what it gives. A device is given none: anyone may have one.

A number arriving with a replayed request is taken only from the node it was leased to. Any
other is refused, and the request with it, as a claim (ADR 26).

In the reference application the register's cash sale needed one more thing: the payment
ledger is at the origin, with the key to the payment provider (ADR 22). The cash tender takes
the cash when the ledger is out of reach, under a payment id that follows from the order's
number, and the ledger gets its entry when the sale is run again at the origin. A card cannot
be taken while cut off, and is not.
