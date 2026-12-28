# ADR 44: The machine with the stores may not lead, and what only it has left is had from it

Status: superseded by ADR 56

**In the context of** a journal one of whose five machines stands where a store's staff can reach it,
**facing** that a region and that machine can be the three that wrote something down, so that when
the region is lost the machine alone has it; that those that are left may not lead without it; and
that a machine anybody can open must not be the one that decides,
**we decided for** never letting it lead, and having the others ask it for what they lack: the
leader marks every entry with its place in the log under a key only the regions have, and an
entry with its mark is taken as what it is, the old leader's message arriving late,
**and neglected** letting it lead for as long as that takes, giving it the key, and a third region,
**to achieve** that a cell goes on by itself with everything that was confirmed, whichever three
machines confirmed it,
**accepting** that such a machine can withhold: if it says it has nothing at the very moment a
region is lost, what only it and that region had is gone, and
that a machine which takes entries this way after an election nobody won starts again once,
**because** whoever holds it can then keep something back and can make nothing up, leave nothing
out in between and change no order.

## Detail

Found by a trial: a region was cut off for 35 seconds and nobody was answered for 46, because the
last confirmed write was on its two machines and the store's, and nobody who had it could lead.
`missing` in `journal/src/wire.rs`; the tests `what_only_the_store_has_left_is_had_from_it` and
`nor_does_an_election_that_nobody_won_keep_it_from_them` hang without it.
