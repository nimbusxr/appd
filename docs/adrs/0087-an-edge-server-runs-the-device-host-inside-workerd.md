# ADR 87: An edge server runs the device's own host inside workerd, and three of them are one node

Status: accepted; a single server with its own disk is superseded by 111

**In the context of** servers that a whole building depends on, which are to run workerd (ADR 80),
**facing** that everything about being cut off (who may do what, what is kept, what is sent later and
under which name) is written for devices, in Rust (`framework/edge/`), and that the cloud's host knows none of it,
**we decided for** running that same host inside workerd: compiled to WebAssembly, as in a browser
(ADR 83), in one durable object that has the node's key and its database. Three servers form one
workerd cluster over a store of their own in the building, so the object lives on one of them at a time
and another goes on for one that dies,
**and neglected** writing the rules for being cut off a second time in the cloud's host (two sets of
rules that have to agree on everything a person was told), giving the Rust host copies and a vote of its
own (ADR 80), and spreading a building's components over the three (one place that decides is the point),
**to achieve** that whoever can reach any of the three asks one node, with one memory, that outlives any
one of them also while the way out is gone,
**accepting** that all of a building's requests go through one object, that a server that dies without a
word holds changes up for the twenty seconds of workerd's lease, and that JavaScript has to stand
between the two (`framework/edge/src/inside/module.ts`, `framework/host/src/server.ts`), which the rules do not depend on,
**because** a durable object already is what a node needs to be: one at a time, with a disk that others
can take over, and no answer that leaves before what it says is written.

## Detail

- **Where things are.** `framework/edge/src/inside/` is the Rust host as a module inside a JavaScript program,
  the same for a browser and for workerd; `framework/edge/src/inside/module.ts` what both programs share;
  `framework/host/src/server.ts` the durable object; `framework/host/server.capnp` what workerd is told, for one server and for
  several (ADR 111). `framework/edge/src/front.rs` is what a node is asked about
  itself, once for all.
- **Isolation is workerd's.** Each component has an isolate of its own, with no network, as in the
  cloud. In a browser and in `appd-edge` they are kept apart by other means.
- **What is confirmed is kept.** The database is an SQLite image. Whichever of its 16 KB pieces changed
  are written to the object's storage. workerd holds an answer back until that is in the store, and
  the store until it is on two of three disks.
- **Two addresses.** The building may ask `/_mesh/default`, which is sealed and signed (ADR 79), and
  `/_health`. Everything that looks after the node answers inside the container only.
- **"This node changes hands."** For as long as nobody has the object, the other two answer 503 with the
  code `MOVING`. That is not a node that is gone. A handheld that then decided by itself could give
  somebody what another person has. So a change waits, up to 40 seconds; what people look at does not
  wait, and is answered from the handheld's own copy. If the origin can be asked it is asked instead,
  but not before the servers have told it what they decided alone: it would know less than they do. Each
  question goes by what it was answered itself. (A flag for all of them said "it is there again" to one
  that had just been told otherwise by the last server it asked, and two people were given one turn.)
  Whether the servers have told the origin everything is what any of them last said, as they are one
  node: the server that says "changes hands" cannot know, and may never have answered this handheld.
- **Nor is it gone when none of them says anything, for as long.** If they had yet to tell the origin something, a change
  waits for them until 40 seconds after their last answer, and what handhelds keep of what the servers decided is told to the
  origin by nobody else before that. (Tried with all three servers of a building stopped for 25 seconds, just after the way
  out was back. After ten, handhelds turned to the origin, and some 150 people got another turn than they were told, in each
  of six buildings. With this nobody did, in four.) A building that owes nothing is not waited for, nor is one while the
  origin is out of reach: there the handheld decides.
- **Nobody is there only once each was asked.** A handheld asks the first server that is there, and does
  not look after the other two meanwhile. One that was away when it last asked may be back for weeks. So
  when the last one that answered goes, those are asked again before the handheld decides by itself or
  asks the origin. (It went by what it remembered: with three servers in the building, two of them well,
  it took the building for empty and gave out a turn that somebody else had.)
- **How a dead server is noticed.** workerd takes ten seconds to say so, and a handheld gives up after
  eight. So whoever passes a request on asks the object, while there is no answer, whether it is there,
  which it can say whatever it is doing; twice, as a busy server is late for everything. A node that
  is only just starting says `MOVING` too.
- **A question's time counts from when it can leave.** workerd lets no question out before what changed
  is kept, and while a machine of the store comes back that took up to 4.6 seconds. The four seconds
  the cloud has for an answer were over by then, and the building decided what it could have asked.
  So the question is handed to workerd in the same breath as we ask it when all that was written before is
  kept (`sync`): both wait at the one gate that the object has, and the four seconds begin when `sync` ends.
  (To wait for `sync` first and to ask then left a moment in between: what was written in it held the
  question, and its time ran out before it had left. In a trial somebody was told another turn than the cloud had.)
- **Leaving is not dying.** On SIGTERM a server hands the object over once nothing is under way in it. It
  waits up to four seconds for that, and nobody is answered meanwhile. Two things always were under way: the
  loop that keeps the node up to date, and time limits of requests that had long been answered. And a cloud
  that is late has questions of somebody's or of the node's own under way for as long as it is: just after the
  way out is back that is the likely moment, as the node tells of what it decided alone. So a node looks every
  100 ms whether its server is leaving, and then lets go of all of that. Who waited for the cloud is told
  `MOVING` and asks whichever server has the node next, under the same name. A handheld does so after 100 ms,
  and each time after twice as long, up to 700. From the signal until the object was handed over it took 100 to
  1,800 ms in 13 handovers before, with a cloud that answers at once, after 1.5 and after 3 seconds, and 60 to
  180 ms in 14 of 15 since. (In the other one it took 1.5 seconds: the object was let go of after 0.1, and the rest was the
  store's, a machine of which was just back.)
- **Nobody rehearses.** The next server compiles the node's code and starts it when it is given the object, which is most of
  the 0.4 seconds that somebody waits when a server is replaced. A second node on each server, which runs from a copy so that
  its code is warm, would save 0.2 of them, and be a database more to copy and to keep on every server for that.
- **The store is not in the way.** Half of the changes took 14 to 27 ms from the handheld and back, with
  three buildings at work on one machine. No followers were needed (ADR 80).
- **Whose certificate is believed.** Each server believes the public authorities, or the one
  it was started with (`framework/cli/edge.mjs --authority`). workerd says that of a whole server, and
  `appd-edge` of each node: here a node cannot ask for another.
- **What `acceptance/` holds of it:** `features/appd/buildings` (three servers, broken), and with
  `axx run --profile server` the scenarios of `features/appd/offline`, `features/appd/embeds` and
  `features/examples/omnichannel/offline` with this host in the place of `appd-edge`.
