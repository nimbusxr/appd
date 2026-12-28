# ADR 24: What a node sends back is the requests people made, not state and not capability calls

Status: accepted; the order they are sent in is changed by ADR 51

**In the context of** work done at a node while the origin could not be reached,
**facing** three things that could be sent back: the state the node ended with, the capability
calls its components made, or the requests that entered it,
**we decided for** the requests: each kept with an id, sent in order when the origin is back,
and run there by the origin's own components as the person who made it,
**and neglected** merging state (the node's word on what is true), and replaying capability
calls (a new surface nobody outside the origin has today),
**to achieve** that a node gains no power a browser does not have: everything it can cause, a
person could have requested,
**accepting** that what a node showed while cut off was a guess, which the origin's answer
replaces,
**because** a device is not trusted, and the routes are already the application's own statement
of what an outsider may ask.

## Detail

While the origin can be reached a node passes every request through and remembers what it read.
While it cannot, a route of a component placed on the node runs there, against the node's copy.
If it wrote anything the request is kept in an outbox; a route marked `offline: queue` (placing
an order) is kept without being run, and the person is told it is waiting, not that it happened.

On return the node sends the outbox, each request after those it has to do with (ADR 51). Each request carries `x-appd-replay` (its id), when
it was made, and the node's signature over all of it. The origin applies an id once however
often it arrives, and does not run one that is being run. Then the node takes the origin's copy
again, drops its guesses, and runs again whatever is still waiting on top of the fresh copy.

A request the origin refuses is not dropped. It is a claim (ADR 26).
