# ADR 45: The work goes back to a cell's home by itself

Status: superseded by ADR 56

**In the context of** a region that is back after its stores went on in the other, or a cell that is
moved on purpose,
**facing** that a durable object stays in the process that was first asked for it, so that the
objects would stay a continent away from whoever asks for them, with every call going there,
**we decided for** each process watching where its cell's name leads: once it has led to its region
and no longer does, the process leaves as it would for a restart, one after another, and its
objects go to whoever is asked for them next; and the journal's lead moves to the machine most
writes come from,
**and neglected** moving objects one by one, leaving them where they are, and a controller that
knows where everything is,
**to achieve** that a region coming back and a planned move are the same thing, and need nobody,
**accepting** that what is being done in a process as it leaves is refused with `Retry-After` and
asked for again,
**because** the name is already what decides where requests go, and the work belongs where they do.

## Detail

`framework/server/keeper.sh` asks its region's name server every second, and waits five seconds and its turn.
`follow_the_work` in `journal/src/wire.rs` looks every five seconds, and moves the lead only to a
machine that has everything. A new cell's other region is started when its name leads home: until
then it could lead there for a moment, and the processes there took the work to have been theirs.
