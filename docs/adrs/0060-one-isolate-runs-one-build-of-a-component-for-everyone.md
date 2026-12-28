# ADR 60: One isolate runs one build of a component, for every application that uses it

Status: accepted; how a component reaches the host is superseded by ADR 102

**In the context of** a host that ran each component of each application's composition in an
isolate of its own (a store's composition is some 40 components),
**facing** that an isolate costs one or two megabytes whatever it runs, so that a process held
about a hundred stores before it ran out of memory, and that unloading the ones not used
(ADR 59) only slows that down: the stores that are open all day are all being used,
**we decided for** one isolate for each build of a component (its artifact's digest), shared by
every application and episode that runs it: what is an episode's own (who it is, its config
with its secrets, and its way back to the host) comes with each call as workerd's props, and
each episode is given wasm instances of its own,
**and neglected** making one isolate smaller (the 1 MB stack Rust gives a module is never touched,
and the rest is V8's and workerd's), and sharing an isolate only within one application,
**to achieve** that a process holds as many isolates as there are builds of components, some 50,
however many stores run them,
**accepting** that the components of different applications run in one V8 isolate, kept apart by
their wasm instances and by our shim, no longer by V8's isolate boundary,
**because** a wasm instance cannot reach outside its own memory, an instance is only ever given to
the episode it was made for, so nothing one leaves in its memory is seen by another, and the shim,
the one piece of JavaScript in the isolate, is ours. All isolates of a process share it already.

An appd deployment runs one organization's applications: whoever runs it builds them all, and the
applications that share an isolate are its own. Were one deployment ever to run applications for
several organizations, an isolate would be one organization's: its name would carry the
organization as well as the digest.

## Detail

`framework/host/src/runtime.ts` (`workerFor`, `propsOf`, `componentOf`) and `framework/host/src/shim.js.txt`. The
isolate is loaded with no bindings. A call's props are `META` (what `info` answers, as text), `STEPS` (how
many million it may take) and `episode`, which names the instances it may be given; its way back to the host is
a function that comes with the call (ADR 102). An entity's facet gets the props when it starts, as its class's, and
with them `CTX`, its own way back (`ctx.exports.ComponentContext` for this application and episode). It is ended when
another episode takes the entity over (ADR 12) or its isolate is unloaded.

An episode's config, with its secrets, is worked out once and kept, for the last 1,000 episodes
used: as before, a secret that changes reaches a running episode only when the process starts
again. Instances not in use are kept for the episodes used last, 64 in an isolate.

Composing the retail store as new applications on one process, one after another:

| | each application unloaded (ADR 59) | shared |
|---|---|---|
| 5 apps | 460 MB | 239 MB |
| 50 apps | 1.67 GB | 446 MB |
| 150 apps | 1.86 GB | 545 MB |

Before ADR 59 the process died at about 115 (7 GB). An application that is added now costs what its
own durable objects and instances hold, under a megabyte where nothing else is running.
