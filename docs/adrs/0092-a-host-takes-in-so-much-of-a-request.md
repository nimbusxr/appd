# ADR 92: A host takes in so much of a request, and no more

Status: accepted

**In the context of** hosts that have in memory what they read, and that anybody who reaches them can send
something,
**facing** that nothing said how much: one request without an end filled a process with as many gigabytes as
were sent, one small request had the origin read an assistant's page that had none (11 GB, until we stopped it),
and one of 80 bytes that claimed to carry ten million GB ended the program on a device, which on a phone is the app,
**we decided for** one rule in the core, for every host: 4 MB for what people send, for what a system outside
answers and for what a component answers to a change, 32 MB for what nodes tell and what a manager puts there;
what is more is refused while it is still being sent, and nothing is set aside because of what a request says of
itself,
**and neglected** a limit at the load balancer (a device and an edge server have none, and it does not see what
the origin itself asks others), leaving it to each component (by the time one is asked, the host has read it),
and one that an operator sets (what a change may be is limited by the store behind it anyway),
**to achieve** that no single request takes a host from everybody else, and that the origin takes in afterwards
whatever a device took in with no connection,
**accepting** that a file of more than 4 MB does not go through a component (photos are in a store beside it), and
that how many requests come at once is not limited,
**because** a limit that each host has for itself is a different one on each.

## Detail

`framework/core/src/carries.rs` has the numbers and what is said to whoever sends more (413, `TOO_LARGE`).
`framework/host/src/taken.ts` reads by it in the cloud and on an edge server, `framework/edge/src/listen.rs` on a device.

- **Why 4 and 32.** A change is kept as one value until it is done with, and workerd's store takes 8 MB of one; a
  quote is kept as two characters. workerd hands no more than 32 MB from one of its parts to another. What is
  no JSON and takes even more to keep is refused too, before anything of it is done.
- **Whoever is refused hears why.** Up to 32 MB more is let go by, and not kept. Beyond that the connection is
  closed, and somebody who goes on sending may see only that.
- **What a component answers to a change** is kept for whoever sends it again. One of 9 MB could not be: the
  change was run again every twenty seconds, for a day, and counted each time. It has failed now, once, and what
  it did is undone, like any that fails. What only looks may be answered with more.
- **What the origin asks others.** They decide how much they answer, not how much of it is read: 4 MB of a system
  outside, 16 KB of the page an assistant has about itself.
- **A device has a listener of its own.** The library it used set aside what a request claimed to carry, and took
  header lines of any length and any number of connections. This one takes 64 KB of a request's head and 512
  connections, waits 30 seconds for whoever has said nothing yet or stopped half way, and does not read what two
  programs may read in two ways (two lengths, say).
- **Nodes** hand each other what they carry in parts of 2 MB, each once (ADR 33): all that a node may carry, said
  at once, would be more than anybody takes in.
- **Measured**, for 3 GB sent as one request: a device's program had 3,082 MB in memory, and has 45 now; the
  origin 3,368, and 300 now, which is what it has anyway. `acceptance/scenes/limits.mjs` sends such requests.
