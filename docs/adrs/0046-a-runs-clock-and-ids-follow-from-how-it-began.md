# ADR 46: A run's clock and ids follow from what was kept when it began

Status: accepted

**In the context of** a change that may be run again and has to take the same course (ADR 41),
**facing** that each reading of the clock and each new id was kept by the ledger before the
component was told, and that a save now waits for another region (ADR 43),
**we decided for** keeping a time and a seed with the beginning of every change, and working out
whatever a component asks for from those: its nth id is the same in every run,
**and neglected** keeping each of them, and leaving them to chance and comparing afterwards,
**to achieve** that the time and an id cost nothing, in a component and in as many as a request
passes,
**accepting** that time stands still within a change that has a key, and that an id asked for
inside an entity's operation is still counted by the ledger, because the entity may be in another
process than the run,
**because** what has to be the same need not be written down where it can be computed.

## Detail

A store's node has done this since it promises what a change will be given (`Promised` in
`framework/core/src/once.rs`); the origin now does the same for every keyed change. `nth` and `running` in
`framework/host/src/runtime.ts`. What a request was given where it ran before still goes first.
