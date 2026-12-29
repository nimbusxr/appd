# ADR 55: The edge host runs components on wasmtime, compiled where it may, interpreted where it must

Status: accepted, supersedes the interpreter chosen in ADR 20

**In the context of** a store's machine that should answer in no time, a phone whose system lets no
app make machine code, and components in languages with a garbage collector (ADR 54),
**facing** an interpreter (wasmi) that is 3 to 20 times slower than it has to be at a store, and has
neither garbage collection nor exceptions, so runs no Kotlin,
**we decided for** one engine, wasmtime: it compiles a component to machine code on a store's
machine, and for its own interpreter (Pulley) on a phone,
**and neglected** keeping wasmi on phones beside it, JavaScriptCore on the phone, and shipping
machine code from the origin,
**to achieve** one behaviour in every place that is not the origin, and whatever the origin runs,
**accepting** a program of 7.0 MB instead of 3.9, and that a component is compiled when it is first
asked for (5 to 30 ms for a small one, 100 to 300 ms for one that brings a runtime),
**because** the same compiler serves both, and what it makes for a phone is as fast as what we had.

## Detail

One request (two instances, a new one for each call), in milliseconds, Apple M-series:

| | wasmi | wasmtime, compiled | wasmtime, interpreted |
|---|---|---|---|
| C | 0.34 | 0.12 | 0.36 |
| Zig | 0.32 | 0.07 | 0.35 |
| TinyGo | 4.4 | 0.21 | 4.9 |
| Go | 11.2 | 0.96 | 9.8 |
| Kotlin | cannot | 0.62 | 4.6 |

`framework/edge/src/machine.rs`. A compiled component is kept for the whole process, by its digest. What a new release
brings is compiled before it takes over. What nobody asked for yet is compiled beside everything else (`go_on` in
`framework/edge/src/runtime.rs`):

- **The origin just sent it**: at once. Until all of it is ready the origin answers whoever asks, as it does as long as it can be
  reached, so nobody waits for this. It used to begin five seconds later, as it waited for a first page that the origin had long
  given, and a device that was cut off meanwhile had nothing ready.
- **The node starts with what it has, or nobody else answers there**: once somebody has their first page, or after five seconds.

What has the most code comes first. Of an application's 33 components two take more than half of the time: on one of GitHub's
machines one in Go (4.5 MB) took 4.8 seconds with one processor and 1.8 with four, one in Kotlin 4.5 and 1.9, any other 0.07 to 0.6. Whoever has to be answered by
the node itself comes before all that nobody asked for: they wait for what answers them, and if the device is cut off in the
first seconds, that is what they still wait for.

wasmtime compiles with one thread for each processor, which take one piece after the other in the order in which they came. Several
nodes may be in one program, and somebody's page stood behind all that another one got ready. So what nobody asked for has threads
of its own, one component at a time in the whole program, and the system is told that these come last (`Thread` in
`framework/edge/src/os.rs`): a phone keeps its fast processors for what somebody sees. Whoever needs just what is being compiled there
waits for the rest of it, and it does not come last any more meanwhile. (Linux allows that only where the program may
be made less nice again.)

In a browser and on an edge server the same code has one thread, and what is to be done there for each component is little: 37 took
a quarter of a second on a Mac. But it was done in one go, and nobody was answered meanwhile. Now it is done at the end of a round, and
whoever asked something goes on between one component and the next.

An app is started many times a day, so its node also keeps what it compiled for the next start
(`framework/edge/src/kept.rs`): in the app's folder for caches, which is in no backup and which the system may
empty. Each component is kept as soon as it is compiled, and first those that a page has needed already: whoever closes the app
before all of it is ready finds that much of it the next time. What is kept is run as it is, so it carries a MAC over the component's digest, wasmtime's version and
settings, and the code. Its key is derived from the node's own, which the phone keeps for the app. What is not
there, not whole or made by another version is compiled again, and nobody is told. A node whose key is a file
beside its data (`appd-edge`) keeps nothing: whoever may write there could read the key, and what they put there
would run outside the sandbox. A node that keeps something says so in its status (`"code"`: how many components are ready
to run, how many of them an earlier start had kept, how many the next one will find). `acceptance/features/appd/offline/kept.feature` changes the
files of an iPhone app, and replaces a component.

The first page of an application of 17 components, 3.9 MB, from the start of the app, in milliseconds. The
simulator and the emulator are on a Mac, with no connection:

| | iPhone | Android |
|---|---|---|
| everything compiled before the first page | 1,275 | 2,398 |
| only what the page asks for | 1,186 | 1,253 |
| kept, 16 MB | 523 | 218 |

A call is stopped after 30 seconds, whatever it waits for, and an instance has at most 64 MB. The nodes that
stand in for phones in the scenarios interpret, as a phone does.
