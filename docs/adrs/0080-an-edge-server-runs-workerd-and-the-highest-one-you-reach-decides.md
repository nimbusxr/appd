# ADR 80: An edge server runs workerd, a device runs our Rust host, and the highest one you can reach decides

Status: accepted. How it is done is ADR 87

**In the context of** an application that runs in the cloud, on servers near the people who use it, and
on what they carry,
**facing** that one program (`appd-edge`) stood in for the last two, so that a server a whole building
depends on kept its promises no better than a handheld does,
**we decided for** telling them apart by who depends on the machine. Where others do, it is an edge
server and runs workerd, as the cloud does. Where only its holder does, it is a device and runs our
Rust host. Each asks upward, and the highest one that answers decides,
**and neglected** giving `appd-edge` copies and a vote (new code of the kind that loses people's work
when it is wrong, beside workerd, which has it and tests it), and workerd everywhere (it does not run
in a phone's app),
**to achieve** that an edge server is a small piece of the cloud, with the same engine, sandbox and way
of being looked after,
**accepting** that both hosts need the rules for being cut off, which therefore have to be written once,
and that several edge servers need a bucket of their own that outlives any one of them,
**because** what makes the cloud lose nothing is workerd with a bucket that keeps its word, and both can
be had in a building.

## Detail

- **What may leave the cloud** is the team's to say (`embed`), and means the same for both.
  **Where servers are, and how many,** is the operator's: appd has no word for a building.
  **Which host runs it** follows from the machine.
- What is decided below the cloud is provisional until the cloud has run it again and agrees.
- **What each can promise.** Three edge servers: any one of them may be lost, also with the way out
  gone. The place they are all in may not. One edge server: a restart, but not its disk. A device: the
  same, for its holder's work only.
- **No followers at the edge.** They are there because the cloud's bucket is slow and in one region
  (ADR 56). A store on the edge servers' own network is neither, so workerd can wait for it, as it
  comes, without our change to it. Measured: ADR 87.
- The rules for being cut off were to go into `framework/core/`. They stayed in `framework/edge/`, and workerd runs that
  (ADR 87): it was a smaller step, and nothing had to be written twice.
