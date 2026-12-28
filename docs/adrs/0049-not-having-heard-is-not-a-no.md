# ADR 49: Not having heard is not a no

Status: accepted

**In the context of** a store's machine, or somebody's phone, that passes a change on to the origin
and loses the connection before it is answered,
**facing** that it then makes the change itself if it can, and that where it could not it said so,
while the origin had made it or was about to: the POS was told no, rang the sale up again, and
the customer paid twice,
**we decided for** answering 503 with `Retry-After` whenever a change was sent, was not answered,
and cannot be made here, so that whoever asked goes on asking under the same key until the
origin can say; a plain no is for what never left this machine,
**and neglected** telling the person that it is uncertain, and withdrawing the change afterwards,
**to achieve** that a no is as good as a yes: neither is said of something that is not so,
**accepting** that such a change waits for the connection, however long that takes, where a wrong
answer would have come at once,
**because** what a person does about a no is to do it again.

## Detail

`was_passed` in `framework/edge/src/store.rs`, `Lost` in `framework/edge/src/node.rs`. Found by the trials of ADR 48: the
books had four to seven sales more than the POS terminals had been told of.

It happened because the machine had run out of order numbers: it was given 40 at a time. A
component's team says how many (`sequences` in its manifest); the retail store's orders are now
given 4,000 at a time, and more when under half are left, which is days of selling alone. A block
is a range of the place it was given to, and what is not used of it is a gap.

Nor is "kept" a yes. Where a node can only keep a change until the origin is back (a checkout on a
phone), it answers 202 with `pending` and an id that is the waiting request's, not an order's. The
shop's page and the app took that for an order and opened a page that did not exist; filming a
region's loss showed it. They now say that it is kept, stay where they are and ask again under the
same key, and the node answers with what the origin made of it once that is known (`became` in
`framework/edge/src/store.rs`).

Nor, at the origin, is "could not be reached" a word about a component. Killing every process of a
cell again and again, with two stores trading, left one store in four rounds unable to sell:

- A component's code is asked for when a process first needs it: of the registry then, of the build's own
  object since ADR 109. If that failed (it was being taken over too), or whoever asked first had left, workerd kept the failure
  under the component's name for as long as the process lived. It is now loaded again, under
  another name (`loads` in `framework/host/src/runtime.ts`).
- An activation that could not reach what it needs was recorded as failed. It is abandoned, as in a
  crash, and begun again, for 20 s (`framework/host/src/supervisor.ts`).
- A page was shown without the part whose component could not be reached, and stayed so. A request
  that only looks is now answered 503 with `Retry-After`, as one that changes something was already,
  unless it has been so for 45 s: then that part is broken, and the page is shown without it
  (`looks` in `framework/host/src/runtime.ts`).
- A change without a key was answered 202 at once, and done 15 s later. It is gone on with for 8 s
  first; only then is it left to be finished (`once` in `framework/host/src/index.ts`).
- An object taken over while its cell moves to the other region cannot reach two followers, and must
  not go on. workerd told whoever asked "internal error"; it is now a connection that was lost, and
  they ask again. What is damaged is still an error (`framework/relay/workerd/followers.patch`).
