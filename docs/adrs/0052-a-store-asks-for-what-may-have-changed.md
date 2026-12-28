# ADR 52: A store's machine asks for copies of what may have changed, not of all it holds

Status: accepted, changes ADR 25

**In the context of** a store's machine that holds a copy of every order and receipt it ever made,
so that it can look them up when it is alone,
**facing** that it asked the origin for all of them again every five seconds, one after another at
the other end: 449 records took 30 seconds, and a dozen such stores kept their cell so busy that
copies no longer arrived, and a new store could not open its POS terminals,
**we decided for** asking for what was written at the machine since the origin last gave it, what its
reads touch, what is settled by merge, and twenty of the others, those it asked for longest ago;
the origin reads sixteen records at a time, each in one call; and a machine whose catching up
failed leaves the origin alone for as long as that took, up to fifteen seconds,
**and neglected** a list at the origin of what changed for whom, which every write of every component
would have to wait for, and letting go of old records, which a customer may come back with,
**to achieve** that what a store costs its cell does not grow with what it ever sold,
**accepting** that a record nobody at the store looked at may be old when the store is cut off: with
ten thousand of them each is asked for again within three quarters of an hour,
**because** what a store decides alone is decided again at the origin when it is sent (ADR 24), so an
old copy can make a claim and not a wrong book.

## Detail

`kept` in `framework/edge/src/store.rs` says what is asked for, `pull` in `framework/edge/src/node.rs` asks, two hundred
records in a request. What was written here is noted with the write (`guessed`), and only that is
put back when the origin's copy comes, in one transaction.

Whether a store may hold a kind of record at all is its team's to say, and can change with a
composition. The first time after that the machine names everything it holds, and is told what to let
go of; no record is read for that. A person's device still asks for everything it holds: that is
one person's, and who uses the device can change.

A record the origin could not read at that moment, because the process that had it was lost, is
not one the node may no longer hold: the node asks again, and keeps what it has (ADR 49).
