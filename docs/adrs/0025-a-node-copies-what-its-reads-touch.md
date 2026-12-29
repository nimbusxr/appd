# ADR 25: A node holds a copy of what its own reads touch, where the data's team allows

Status: accepted; what is asked for each time is changed by ADR 52, `copy` takes conditions since ADR 75, and what a change wrote comes with its answer since ADR 155

**In the context of** a node that must answer reads by itself,
**facing** stored state that belongs to components, most of which a given device has no business
holding,
**we decided for** replica by observation: the node tells the origin which reads it wants to
answer alone and as whom, the origin performs them and hands over the entities they touched, for
kinds whose manifest allows a copy (`copy: store | subject | device`),
**and neglected** copying whole kinds, a query language for what to copy, and letting a
component decide at run time,
**to achieve** that a node holds what its own use needs and no more, with access decided by the
same component code that decides it online,
**accepting** that what nobody read or declared to read ahead is not there when the link drops,
**because** the reads a device makes are the most exact statement of what it needs.

## Detail

`copy: store` lets a store's enrolled node hold the entity. `subject` also lets a device hold it
when the entity's id is the id of the person using the device (a bag). `device` lets any device
hold it whose own reads reach it (a shelf count). No policy, no copy.

A manifest's `warm` lists reads the node makes ahead of need, with `:subject` for whoever is
using it: the cart's `/carts/:subject`, the store guide's `/stock`, the pickup component's
`/pickup/waiting`. That is how a phone holds its bag and a store its waiting orders before
anyone looks.

An entity the node does not hold is not an empty one. A read or write of it fails with
`OFFLINE`, and the caller decides what that means. The exception is a kind that may begin at a
node (ADR 27).
