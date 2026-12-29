# ADR 51: What waited at a node is sent side by side, each after what it has to do with

Status: accepted, changes ADR 24; several in one request since ADR 151

**In the context of** a store that sold alone for hours and whose machine then has thousands of
requests for the origin,
**facing** that one after another they take as long as that many sales take (one and a half a
second), and that order matters: a POS's sales come after it was opened,
**we decided for** noting which stored records each request touched when it ran at the node, and
whether it wrote them; a request is sent when those before it that wrote what it touched, or
looked at what it wrote, are over; up to eight are on their way at once,
**and neglected** sending them in one parcel, which is as slow at the other end, and an order by POS,
which the framework knows nothing of,
**to achieve** that catching up takes as long as the busiest POS's own sales and not all of them
together, with nothing for a component's team to declare,
**accepting** that a request which touches something else at the origin than it did here finds it as
anybody's request would: in no particular order with the others,
**because** only what one request could have seen of another can make a difference to it.

## Detail

`behind` in `framework/core/src/replay.rs` is the rule, `drain` in `framework/edge/src/node.rs` the sending. Records that are
settled by merge do not count: they come out the same in any order. A request that was kept
without being run touched nobody knows what, and keeps its place among all the others. Databases
that copy themselves do the same with what a transaction wrote (MySQL's write sets).
