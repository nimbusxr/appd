# ADR 102: A call between components costs little, because nothing is made or decided twice

Status: accepted, changes in ADR 60 how a component reaches the host

**In the context of** a screen that is put together by many teams' components: one page of a shop is some 30 runs of components,
which ask the host about 90 things on the way,
**facing** that these 90 steps took almost half of the page's time, 11 to 28 µs each: every call made a new way back to the host, said again
who it is for, took a component's configuration apart and put it together again, and had the core decide what it had decided for the call before,
**we decided for** four things that change nothing of what is promised. Whoever calls a component hands it a function made for that one call,
which knows who asks and for whom; what is asked and answered stays text from one component's memory to the next; what the
core says of a composition is remembered for as long as that composition stays; and a component asks once who it is and how it is configured,
**and neglected** a way back that is kept for a whole page (3%, and somebody has to end it), an allocator of our own in the Rust SDK (2%, and
unsafe code beneath every component), components compiled for speed instead of size (1 to 2%), other settings of V8's
garbage collector (nothing), and remembering what a component answered (that changes what is promised: a decision of its own),
**to achieve** that teams make a component as small as they like, and nobody joins two to save a call,
**accepting** that which answers of the core may be remembered is known in two places, the core and the host, and that an entity, which stays
whoever calls it, has a way back of its own and is a little dearer to ask,
**because** the calls are what an application made of components has more of than any other.

## Detail

- **The function** (`called` in `framework/host/src/context.ts`). A component's isolate still holds no binding, and its code gets nothing it can
  keep: our shim has the function while the call lasts. Who a request is for no longer goes into the isolate at all, but for the subject,
  which a component may ask for.
- **Text.** Between two isolates text is one copy. The shim writes every answer and every error, and the host reads what is asked of it: what a
  component says is never put into the core's or the host's JSON as it is, or it could add to it.
- **What is remembered** (`stepOf` there, `always` in `framework/host/src/core.ts`). Whom a component reaches when it uses a capability or
  calls back what was registered, what is registered, who identifies a scope's people, and which conditions to ask. It goes by the composition, the component that asks,
  which side of the split components and which conditions somebody has; never by who they are. It is gone with the composition, and is not kept
  where something that has left may still finish its work, since that ends at a time.
- **A record** (`mine` in `framework/host/src/entity.ts`) remembers whose it is and where its component runs, until another
  version of the component comes or something goes wrong there.
- **`info`** (in all three SDKs) is asked once by each instance of a component: an instance is only ever given to one version of one component in one
  application (ADR 60).
- **A trace** (`acceptance/cloud/README.md` says how to see one) shows each thing that is asked as a step of its own, with how long it took.

On an Apple M4 Max, requests a second, before and after:

| | one thread, 24 people | | twelve threads, 96 people | |
|---|---|---|---|---|
| the same product's page | 210 | 342 | 800 to 1,170 | 1,770 to 1,820 |
| wandering through the shop, one in ten puts something into the bag | 194 | 310 | 1,100 to 1,180 | 1,720 to 1,750 |
| something put into the bag | 775 | 1,060 | 3,100 to 3,230 | 2,810 to 4,440 |

A page takes 3.3 ms of a processor instead of 5.4. (With all threads at work each takes nearly twice that on this machine, whatever appd does:
separate instances do no better.)

**How we know.** `framework/core/src/context.rs`: what is remembered is the same for two people who differ in everything else, field by field, and at any
time. `framework/core/src/conditions.rs`: the same for the others, once nothing is left to finish. `framework/engine/tests/common/mod.rs`: after every step of
thousands of random histories, whoever is in a composition is connected only to those who are in it too. `sdk/conformance/check.mjs`: the three
SDKs still ask the same. `acceptance/cloud/crowd.mjs` measures it, and finds nothing missing and nothing twice.
