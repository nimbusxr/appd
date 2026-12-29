# ADR 50: A store waits four seconds for the origin, and goes on deciding until the origin knows everything it did

Status: accepted; whether the origin can be told is another question since ADR 151

**In the context of** POS terminals that talk to their store's machine, and it to an origin that can go
silent in the middle of a sale,
**facing** that a dead line says nothing, so that the machine waited a minute for it; that a POS
which gives up sooner asks again, and the machine then made the same sale twice side by side;
that what a sale counted and the sale itself were stored one after the other; and that once the
origin was back, new changes overtook those that had not arrived there yet,
**we decided for** four seconds (ten for a device), after which the machine makes the change
itself; one at a time for each change, whoever asks again waiting for what becomes of the first;
one transaction for all that a change writes, what it counted and its place in the outbox, taken
back whole if it breaks off; and the machine making every change it can itself for as long as
there is one the origin has not been told of,
**and neglected** asking only the origin once it is back, and a switch from "offline" to "online"
at one moment,
**to achieve** that a POS is answered within seconds whatever the origin does, that a shirt leaves
the shelf once, and that a POS which is closed is closed after its last sale at the origin too,
**accepting** that a sale the origin was only slow with is made by both and taken back by the origin
(ADR 48), and that a store which is never caught up never goes back to asking first,
**because** the store is where the customer stands.

## Detail

`handle`, `here` and `alone` in `framework/edge/src/node.rs`; `whole` and `ahead` in `framework/edge/src/store.rs`. A run that ends
in a 5xx leaves nothing. What a component refused stays as the component left it, as it does at
the origin: a wrong PIN counts.

Found by trials. A region lost while six POS terminals sold through the store's machine: every confirmed
sale was in the books, and the shelf was five shirts short in both of the trials that were
looked at. The origin's count was right and the machine's five too high, one for each POS that
had asked twice.

This is how a store's machine goes about it. A person's own device sends first (ADR 91).

The four seconds are for all that the machine asks the origin while somebody waits, also for who
they are. When the origin answers that the change is being carried out right now, the POS hears
that, and that it is to ask again: without the second part it would read as a refusal.

What the POS still waits for is the machine's own disk. In two of some thirty trials the disk of
the computer they ran on answered no program for 8 and 13 seconds, and the POS terminals stood still as
long.
