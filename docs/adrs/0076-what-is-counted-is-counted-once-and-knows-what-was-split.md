# ADR 76: What is counted is counted once, and knows which version of everything the person had

Status: accepted

**In the context of** releases that go to some people first, and of applications whose owners
want to see what a release does before everybody has it,
**facing** that a worse version often fails at nothing: fewer orders are finished, in a
component whose team changed nothing; that a request may be sent twice, be run again after its
host died, or arrive from a device hours later, when the version it ran with is gone; and that a
number nobody can rely on is worse than none,
**we decided for** counts that the ledger keeps in the same step in which it writes down that a
request is over. A component's manifest names what it counts, and the component says when it
happens:

```json
{ "name": "orders", "counts": { "finished": "Orders finished" } }
```

```rust
count("finished", 1)?;
```

Each count goes with **the version of every split component this request was given**, which each
request carries anyway (ADR 16),
**and neglected** counting in each process and adding it up elsewhere (fast, and wrong each time
a request is retried or a process dies), sending events to a metrics system and working out
there who had what (it does not know), and counting for a component only by its own version,
**to achieve** that two versions can be compared by what came of them, anywhere in the
application, without the teams knowing of each other,
**accepting** a few more rows written with each change, and that requests that only look are not
counted,
**because** the ledger already decides which one run of a request stands, and that is the only
place where "once" is true.

## Detail

- A request that comes to nothing counts nothing its components said, whatever they said on the
  way. The host counts by itself how each change ended: `$answered`, `$refused`, `$failed`, for
  the component that served it. No component can use such a name.
- **With no connection**, a device writes down which versions it ran a request with, and signs
  that with the request. The origin runs the request again, perhaps after that version was pulled,
  and counts it for the version the person had. It is counted at the time the device says it was
  made, not later than now and not more than thirty days ago. This is believed of any device, also
  a person's own: all it can get wrong is where its own requests are counted. It knows only of
  split components that are embedded on it; for the others, the origin's word stands.
- Counts are kept by the minute for two days and by the hour for 400 days.
- `GET /_admin/apps/{app}/counts?from=&until=&step=`, or `appd counts <app>`.
- An entity's operation counts nothing (it may run in another process than its request): the
  component does, before or after. The same holds for what is done outside (ADR 53).
- appd has no word for what is counted, and no idea whether more of it is good.
