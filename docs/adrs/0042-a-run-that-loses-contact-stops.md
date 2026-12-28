# ADR 42: A run that cannot reach something stops, and undoes nothing

Status: accepted

**In the context of** components that compensate (a checkout gives back what it reserved when the
payment fails),
**facing** that a record whose process has just gone looks to a component like a failure, and that
its undoing would meet the next run of the same request, which counts on what was done,
**we decided for** ending such a run at once: nothing it asks for from then on is done, the sender
is told 503 with `Retry-After`, and the next run goes on from there,
**and neglected** retrying inside the host until the record answers, and telling the component,
**to achieve** that a component sees only failures that are about its business,
**accepting** that a component cannot react to an outage, and that the host tells its own errors
from a component's by how they are marked,
**because** only one of "undo it" and "go on with it" may happen, and the host knows which: it is
the one that will run it again.

## Detail

`away()` and `stopped` in `framework/host/src/runtime.ts`, applied where components ask for things
(`framework/host/src/context.ts`). A refusal, a conflict or an error of a component's own still ends a
request as it did, and is its answer.
