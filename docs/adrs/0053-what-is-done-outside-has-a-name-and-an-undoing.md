# ADR 53: What is done outside is asked under a name that follows from the request, and each component says how to undo what it did

Status: accepted

**In the context of** components that make something happen in a system this framework does not
run (a card charged, a parcel booked, a message sent), where no copy of ours can take it back,
**facing** that whatever asks may die before it hears the answer, and that a request may come to
nothing after one of its steps is done,
**we decided for** two things a component can say. `outside(system, path, body)`: the host asks,
under a name (`Idempotency-Key`) made of the request, who asks, and how many times it has; no
answer is not a refusal, the run stops and another asks again under the same name. And
`undo(entrypoint, method, args)`: should the request end in an error, whichever component it was
in, the host calls this, last promised first, until it is done. A change without a key is given
one by the host, so that it is finished too,
**and neglected** saving each question before it is asked, network access for components, a
coordinator with a list of steps, and clean-up code in whoever called,
**to achieve** that money moves once or comes back, that a team writes neither retries nor
clean-up for another team's work, and that nothing is saved for it that was not saved already,
**accepting** that the system outside must honour an idempotency key, that an undoing is a new
act others may see (a refund beside its charge), and that what cannot be undone for a day
becomes a claim for a person,
**because** the request is written down before any of it runs (ADR 41) and runs the same way each
time (ADR 46): the question can be worked out again, so it need not be kept.

## Detail

Rules: `framework/core/src/outside.rs`. The asking and undoing: `framework/host/src/outside.ts`, `framework/host/src/ledger.ts`.
Scenarios: `acceptance/features/appd/recovery/outside.feature`.

- *The component is told neither where a system is nor its key.* The composition says both
  (`outside: { provider: { url, key: { $secret } } }`); the component sees the name `provider`.
  A key goes over plain HTTP to this machine and `*.internal` only.
- *The origin asks.* At a store's machine or on a device it is "offline", as any call to
  what is not there, but for what that one may ask by itself (ADR 157).
- *An undoing belongs to the request it undoes.* What it stores is filed under that request: where a
  store has the change already, and the origin begins it, fails and undoes it, the store's copy
  stands and is not undone a second time.
- *The first run to end decides.* A slow answer from outside can let a second run begin. If one
  came to nothing and was undone, the other cannot say that it succeeded, and what it did is undone too (ADR 134). If both came to the same, each
  answers whoever asked it: somebody may still be waiting for the first when the second has ended.
- The way out is workerd's `outside` service (`framework/host/workerd.capnp`). It may reach this machine and
  its network, because what stands in for such systems here is local: in production, `public` only.
- *What to think of.* Say `undo` as soon as there is something to undo. An `undo` must hold up when
  there is nothing (any more) to take back. Name what is undone as the other side named it, and not by
  a record of one's own: another attempt has the same ids (ADR 134).
