# ADR 59: A host unloads the components it has not used for longest

Status: accepted

**In the context of** a host that runs each component's episode in an isolate of its own, loaded
by workerd's worker loader under a name,
**facing** that workerd keeps a worker loaded under a name until the worker aborts its own isolate,
so that a process kept every isolate it ever started (one or two megabytes each, some 65 MB for a
retail store) and died, out of memory, at about 115 stores,
**we decided for** the host keeping count of the isolates it has loaded and when each was last used,
and, past 200, asking those used longest ago to end themselves (the shim's `unload`, which calls
workerd's `abortIsolate`), never one that a call or an entity's operation is using,
**and neglected** loading components without a name, and holding their stubs in the host,
**to achieve** that a process holds about as many isolates as it is using, however many
compositions it has,
**accepting** that the next call to a component that was unloaded waits for it to be loaded again,
and that an entity whose component was unloaded starts its facet again,
**because** a stub that workerd hands out belongs to the request that asked for it: one loaded
without a name is gone when that request ends, so each request would load its components again,
and one kept to be used by the next request cannot be.

## Detail

`framework/host/src/runtime.ts`. Each load has a name of its own; an unloaded component is loaded again
under another, so a name workerd still has, whatever came of it, is never asked for again. A call
through `componentOf`, and an entity's operation (`framework/host/src/entity.ts`), holds the isolate until it
is done (`using`). An entity remembers the name its facet's component was loaded under, and when
that is no longer the name, it ends the facet before asking for it again: its storage stays.

Composing the retail store as 150 new apps on one process, one after another (a second each):

| | before | now |
|---|---|---|
| 40 apps | 2.7 GB | 1.45 GB |
| 115 apps | about 7 GB, and the process died | 1.90 GB |
| 150 apps | | 1.86 GB, 1.34 GB after 30 s idle |

The unloading happens when something is loaded, not on a timer: a host that is not asked for
anything keeps what it has.
