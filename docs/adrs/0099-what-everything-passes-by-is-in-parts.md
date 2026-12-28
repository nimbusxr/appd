# ADR 99: What every change or every screen passes by is in parts

Status: accepted, supersedes in ADR 41 that an application has one ledger, and in ADR 17 that it has one object for who is
watching what

**In the context of** a durable object, which does one thing at a time, whatever it runs on,
**facing** that every change of an application went through its one ledger twice, and every read of every screen, and every
write, through its one list of who is watching what, so that these were what ended an application's growth as soon as
the supervisor no longer was,
**we decided for** parts of each: sixteen for the changes, eight for the watching. Which part has something follows from
its name (a change's id, a watch's id), on every machine and for good. What there is one of in an application, the
numbers that are given out in order and the passes that were withdrawn, stays in one object, which few requests need,
**and neglected** a part for each scope (a store's website is one scope, and most of the traffic), a part for each account
(a sale at a POS has none, and nobody else could look for it), as many parts as there are machines (then a name's part
changes when one is added, and what is there has to be moved while people use it), and a queue in front of the one object
(it is no faster at the other end),
**to achieve** that no object of appd's own is in the way of an application before its machines are full,
**accepting** that what is asked of all changes together (what was counted, which claims are open) is asked of sixteen
and put together, that the number of parts is fixed once an application has data, and that a small application has more
objects than it needs,
**because** adding machines only helps with work that can be done side by side.

## Detail

- **Changes** (`framework/host/src/changes.ts`). All that is known of one change is in one part and written in one step:
  what it was given, what became of it, what is still to be undone, whether it is a claim, what it counted. In a trial, six
  instances and 384 people saved 989 things a second with one ledger and 1,780 with sixteen parts. No other number was tried:
  sixteen is as many as most machines have cores, and few enough to ask all of them.
- **The ledger** (`ledger.ts`) keeps what there must be one of: numbers in order, and which node was given which block
  of them; withdrawn passes and used consents; the nodes that asked. A change that uses a number writes it there, as before.
- **Live updates** (`watch.ts`). A connection is at the part its id names, which sleeps while nothing happens (ADR 123). What a read touched is noted when it is over, in
  one message (it was one for each thing it touched), and writes are told together, twenty times a second. Because
  either may come first, an entity counts its writes, and a read says how many it had seen: whoever has seen them
  is not told. So a page that changes something and then reads it does not read it a second time.
- **What it does to a save**: nothing. It waits for the same confirmations as before.
- **A new application's first changes** each open a part, which costs a write to the bucket. That is some
  milliseconds, sixteen times in an application's life.
- Nothing reads what an earlier version kept in the one ledger: nobody runs appd outside this project.
