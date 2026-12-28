# ADR 119: A request that comes back to a record it is in is refused, and of two that cross one gives way

Status: accepted

**In the context of** records that do one thing after another, and nothing else while they ask another record, so that a component may look first and store afterwards,
**facing** that a request which came back to a record it was still in was never answered at the origin, nor was anybody else who wanted that record, nor after a restart, since a change that was left is
taken up again; and that two requests which each had the record that the other one needed did the same,
**we decided for** a request that carries the records it is in, which the core refuses before anybody waits, with the way it went round; and for whoever has waited two seconds from within
another record to look whether somebody waits for them in turn, in which case one of them gives way and is told to ask again,
**and neglected** a record that lets others in while it asks, one that lets the same request in again, a time limit for everything that waits, and one object that knows who waits for whom,
**to achieve** that a component with such a mistake shows it the first time somebody comes upon it, wherever it runs, and that nobody waits for good because of others,
**accepting** that two requests which cross wait for two seconds before one of them gives way, and that a device refuses from now on what it let through until now,
**because** who waits for whom is hardly ever worth knowing, and where it is, those who wait can find it out themselves.

## Detail

### A request that comes back

`loan/emma asks reader/ada, which asks loan/emma`: this is said with `508`, `CIRCLE`. It is decided by `round` in `framework/core/src/circles.rs`, so it is the same at the origin, on a device and in a browser.

- **It is a mistake in a component**, and the same each time. So a change that was refused for it is not taken up again, and is told the same if it is sent again with its key.
- **It ends every component on the way**, whatever they would make of it, as what cannot be stored does (ADR 97). Otherwise one in the middle could say that all is well. None of the records that the request is in stores anything.
- **What was done before stays done**, at the origin: another record that the same request had asked, and that had answered, keeps what it stored, unless its component said how to undo that (ADR 53). So it is with every request that fails. A device keeps
  nothing of it.
- On a device one request runs after the other. There a request that came back to a record was let in, and found it half changed. Now it is refused there too.

### Two requests that cross

One has `desk/anna` and waits for `desk/ben`, the other one has `desk/ben` and waits for `desk/anna`. Neither made a mistake, and none of the two records can see it by itself.

- **Nobody is asked beforehand.** A request carries which records it is in, and a record notes who waits for it: that is all that is added to the way of each request, and no trip.
- **Whoever has waited for two seconds, and is in other records meanwhile, looks.** They ask those records who waits there, then the records that those are in, and so on (`crossing` in the core, `crossed` in
  `framework/host/src/entity.ts`). They look again every two seconds for as long as they wait.
- **What is found is so**, although each record is asked at another moment: whoever looks waits all that time, so everybody who waits for them waits too. Somebody who only takes long is never refused.
- **All in a ring find the same one, and choose the same one to give way**: first who only looks, since they have nothing to do again, then by a name that each run is given by chance. That one is called off, unless it
  has begun meanwhile, and answered `503`, `CROSSED`, with `retry-after: 1`. A change without a key of its own is gone on with by appd itself, as after everything that could not be reached (ADR 104).
- The log says each time who waited for whom. Often, that is a reason to have the records asked in one order.

### What was neglected

- **A record that lets others in while it asks.** So do [Cloudflare's objects](https://developers.cloudflare.com/durable-objects/best-practices/rules-of-durable-objects/), and nothing in workerd looks for a ring. Its advice is to look again
  after each question whether what was read is still so. A component would have to know that, and one that does not gives the last copy of a book to two people. With `blockConcurrencyWhile` an object keeps the others out as well, and
  [is reset after 30 seconds](https://developers.cloudflare.com/durable-objects/api/state/#blockconcurrencywhile), "to help mitigate deadlocks".
- **A record that lets the same request in again.** [Orleans](https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling) and [Dapr](https://docs.dapr.io/developing-applications/building-blocks/actors/actor-reentrancy/) can be told to. The record then finds
  itself half changed. It can be added for a kind of record that asks for it, should somebody need it.
- **A time limit.** It ends requests that only take long, and says nothing about why.
- **One object that knows who waits for whom.** Every question to a record would have to pass by it (ADR 98).
- [Restate](https://docs.restate.dev/develop/ts/service-communication) names both cases, and leaves it to a person to cancel one. [Postgres](https://www.postgresql.org/docs/current/runtime-config-locks.html) does what we do: whoever has waited
  for a second looks whether there is a ring, since looking each time would be dear, and one in it is ended.

### How we know

- `framework/host/crossing.test.mjs` runs heaps of requests over a few records in several processes, with questions and answers that take a moment or longer. All of them are done in the end, each once, and nobody gives way without need.
  `SEEDS=5000` runs more of them. It was seen to fail with each of five parts of this taken out.
- `framework/core/src/circles.rs` compares the search with a plain one, over 20,000 heaps.
- `acceptance/features/appd/durable-state/circles.feature`, with the test component `chain-letter`.
- A host with this was started on the data of one without it, in which changes had been waiting for each other: ten seconds later all of them were done or refused, and every record answered.

Three mistakes came to light with it, and are repaired:

- That a record had too much to do was kept as the answer to the change that had asked it, for good. Now that change is asked to come again, as it says.
- A run that could not reach something was believed, where a component on the way had made do without it and the request had come in at another process. Now the record that asked stops there.
- A device stored what a component wrote for somebody who only looked, also where that request broke off halfway. Now nothing of a request that breaks off is stored there, whether it changes something or not.
