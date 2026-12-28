# ADR 109: Every build has an object of its own, and so has each person with assistants

Status: accepted; that a build is an object is superseded by ADR 112. Replaces where ADR 62 keeps what an assistant has, and what ADR 107 did to keep the registry open

**In the context of** one durable object, the registry, that had whatever the applications of an installation have in common: every version of
every component with its code, and every assistant that anybody had let in,
**facing** that it grew with each release and with each day an assistant worked, and that whoever took it over after a crash had to fetch all of it before
anybody could open a page (27 MB for our three applications; with ten times as many versions people waited for 9 to 15 seconds instead of 5),
**we decided for** an object for each build, whose name is the fingerprint of what is in it, and an object for each person with the assistants they let in. The registry is a list:
names, versions, who signed them, and what runs where,
**and neglected** builds as plain files in the bucket (workerd has a way to keep files in our bucket, which we took it not to have: that was wrong, and is why there is an ADR 112. We would need a second way for both
regions to have something, beside the one there is and that is tested), a copy of them on each instance's disk (one more place that can be wrong), and one object for all the assistants of an
application (each request of each assistant asks there),
**to achieve** that it takes as long to come back after a crash whatever was ever released, that nothing which grows stands in anybody's way, and that people see what they allowed
and can end it,
**accepting** that a release takes about a quarter longer, and that every request of an assistant asks one object more,
**because** these are the smallest things about which something has to be decided. A build never changes, so whoever has its name can take it from anywhere and check it. Two uses of
the same pass have to meet somewhere, and nobody else's need to.

## A build

This is how it was. Since ADR 112 a build is a file in the bucket.

`framework/host/src/builds.ts`, `framework/core/src/registry.rs`.

- **Its name is the SHA-256 of its manifest and its code.** What is taken out of it is checked against that. It can never be something else under the same name.
- **First the code, then the list.** Whoever is asked for a release checks it, in the thread that was asked: reading a module is work, and no shared object does it. Then the list says whether that name and version may
  be given to it, the code is kept, and only then is the version in the list. So a version that is there can be fetched.
- **What runs is made once.** A component's code is rewritten so that it counts its steps (ADR 89): 6 ms for most, 110 for one written in Go, in which a thread does nothing else. Each thread of each instance did that for itself.
  Now the build's object does it when the component is released, once for each size of memory that a composition gives, and again when the way we count has changed. What was made has a fingerprint of its own, taken when it was
  made.
- **An instance has what it needs before anybody asks.** The registry knows what each application runs, and `keeper.sh` asks each thread of a new instance to load that, all side by side (`/_ready`). A thread that nobody asked begins with its first
  request, two at a time: all at once would hold up whoever is there (the slowest page of the first second and a half took 44 to 58 ms, and takes 22 to 35).
- **Nobody keeps anything open any more.** Until now the supervisor of each application asked the registry something every second while people were there, so that it was open somewhere when an instance went. That is gone.
- **Old versions stay.** Each is a thing of its own now, so they could be deleted one by one. Nothing does that yet.
- **Data of an earlier appd**: the list has another form. `appd serve` releases what is at its paths again; anything else has to be released once more.

What it does, in the simulated cloud with a bucket that takes 45 ms for each answer, two instances with four threads, Hartwell's 44 components:

| | Before | Now |
|---|---|---|
| Both instances killed, 129 builds: until a page is there | 4.6 to 5.7 s | 4.1 to 4.2 s (3.1 to 3.2 since the next process starts at once, ADR 103) |
| The same with some 1,200 builds | 9.2 to 14.9 s | 4.4 to 4.7 s (3.4 to 3.6 since) |
| The first page at a new instance, nobody there before | 1.9 to 2.6 s | 1.0 to 1.5 s |
| The same ten seconds after it started | 1.2 to 1.3 s | 0.5 s |
| Releasing 1,032 builds, six at a time | 42 to 44 s | 52 s |

With everything on the instance's own disk, a thread that has nothing loaded needs 106 ms for its first page, and the others 50; it was 177 and 106. Four threads with all of Hartwell loaded take 805 MB.

## A person with assistants

`framework/host/src/assistants.ts`, `framework/core/src/assistants.rs`. How an assistant asks, and that nothing is kept for one that nobody allowed, is as ADR 62 says.

- **Where.** The object's name is made from the application, the scope and the person with the host's key (HMAC), and is in each pass. So whoever has a pass gets to the right place, and learns nothing about whose it is.
- **One pass is good at a time.** The code is the first, and each is changed for the next. What is kept is only which number is good. Another number was good once, so somebody copied it: the assistant is cut off, and its token
  with it. So is one that comes with the right pass and the wrong word, address or name. Until now every pass that was ever used was kept for 30 days so that it could be told: 4,300 rows for an assistant that works all day.
- **A token counts as long as the assistant is there.** Each request asks the person's object. Before, a token was refused only if its grant was known to be cut off. The rules want no shared object in the way of each request, but
  say so of one that everybody shares; where something has to be over at once, they name asking a small one of its own.
- **It ends.** Unused after 30 days, and after a year in any case. A shell's configuration may say otherwise: `"assistants": { "keep": "30d", "ends": "365d" }`. The person is told before they allow it. An hour after an assistant is
  over, nothing is left of it, and with the last one the object goes.
- **Who may see them.** A component of the application, for the person who asks and for nobody else, and only if the composition hands it that (`"assistants": true`). `assistants()` and `cutOff(id)` are in all three SDKs. How it looks is the
  application's: in Hartwell it is part of the account. An assistant can neither see nor cut off others, unless the application makes a tool of it. A device with no connection says that it does not know.
- **What it costs.** With another `mcp/token-key` every assistant has to ask again. And where an instance dies after it has changed a pass and before it has said so, the assistant comes again with the old one and is cut off:
  nobody can tell that from a copy (ASVS 10.4.5).

**How we know.** `framework/host/builds.test.mjs` and `framework/host/assistants.test.mjs`; `features/appd/management` and `features/appd/independent-loading`; `features/appd/assistants/sign-in.feature` for what somebody sees, cuts off and has
to allow again; `features/examples/omnichannel/shop/identity.feature` for Hartwell's account.
