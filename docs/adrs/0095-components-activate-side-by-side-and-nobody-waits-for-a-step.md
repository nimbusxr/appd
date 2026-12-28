# ADR 95: The components of an application activate side by side, and nobody waits for a step

Status: accepted, supersedes the waiting in ADR 13 and the passing of the whole state in ADR 2

**In the context of** an application being opened or changed, which takes the engine some hundred steps,
**facing** that they were taken one after another, with the whole state passed as JSON at each and written before
the next: opening a shop of 44 components kept its host's one thread busy for 0.4 s, and in a cell, where every
write is confirmed by a second place, everybody who opened one at the same time waited 9 to 20 s,
**we decided for** taking every step there is at once, so that components that wait for nothing activate beside each
other; for an engine that keeps the state in its own memory between two questions; and for steps that are written
together, twenty times a second, with nobody waiting until they are confirmed, except before anybody is told of
the change,
**and neglected** confirming each step (nothing is gained by it, as below), writing nothing until all is done (a host
that dies late in a long change would begin again, and nothing would say how far it had come), and more than one
supervisor for an application (there is one order in which it changes, and one who keeps it),
**to achieve** an application that is open in half a second, whoever else opens one,
**accepting** that a host that dies takes the last twentieth of a second of steps with it, and does them again,
**because** activation is structural only (ADR 6): all that a component does while it activates is rows in this same
state, so a step that was not kept has not happened, for anybody.

## Detail

- **What was measured**, for the reference shop's 44 components, the host's thread, in turn: 433 ms as it was; 218
  with the state kept in the engine; 154 with the composition worked out once for all the steps there are; 70 with
  the steps written together; 48 with the composition remembered until somebody edits it. In a small cell, from
  asking until it is published: 2.3 s before, 0.6 after; eight at once took up to 7.7 s, and take 0.9.
- **Any order will do.** That the end is the same whichever of the possible steps is taken first is what the engine
  promises (its properties try orders at random: `framework/engine/tests/properties.rs`), so taking all of them needed no new
  rule. What leaves is taken first, and at most sixteen activate at once.
- **What waits, waits for confirmation**: publishing a composition, an answer to whoever asked for the change, the
  journal and the state when they are looked at, a hold a cart puts on a component. Writes are confirmed in the
  order they are made, so what is confirmed has all before it with it.
- **The engine is still a crate of pure functions**; what holds the state is `Held` in `framework/engine/src/api.rs`. An edit
  is refused as a whole: the state before it is kept until it is through. Every other operation looks whether it
  may before it touches anything. A supervisor has a WebAssembly instance of its own for it, and one whose engine
  stops in the middle of something is ended, and goes on from what is kept, as after a crash.
- **What counts as failed.** What a component computes while it activates is limited by its steps (ADR 89), and all it
  can wait for is the host. So one that is not done after ten seconds says nothing about the component: its machine is
  busy, or gone. It is begun again, for half a minute, as one is whose code cannot be reached; only then has it
  failed. (Until this was so, a component on a busy machine was called failed, and stayed so until somebody asked
  for it to be tried again.)
- **What shows it**: `acceptance/features/appd/recovery` kills a host between two steps, in the middle of an activation and
  as a change was published; nothing is registered twice, nothing half, and what was confirmed to somebody is there.
