# ADR 89: A component's own code counts what it takes, and it is ended where that is too much

Status: accepted; that everybody waits for a component that was given more is superseded by ADR 148

**In the context of** many teams' components running side by side in one process, on one thread,
**facing** that one which never stops computing kept everybody else waiting until the process was ended
for it, and one that asked for ever more memory took the process with it,
**we decided for** having a component's code count: when it is loaded, what it is about to do is taken off
what the request has left wherever a function or a turn of a loop begins, and below zero it ends, that
request with it and nothing else,
**and neglected** the time limit of the runtime (workerd takes one and does not apply it, and V8 can be
stopped from outside only by a second thread, which would be our own change to workerd's C++), a
process for each component (memory and time for each of a hundred, ADR 60), and trusting teams to test,
**to achieve** the same limit for the same request, whichever machine it is on and however busy that is,
in the cloud, on an edge server and in a browser,
**accepting** that a component's code runs slower for it, by a tenth in Rust and Go and a third in Kotlin, and
that what is counted is not exactly the time others wait,
**because** WebAssembly is code that can be read and written again exactly, and all of a component is that.

## Detail

- **How much.** 2,000 million steps for one request, about a tenth of a second on the machine this was
  measured on, and 64 MB of memory. Of what the examples do, half takes less than one million and hardly
  anything fifty. More than that take what Mission Control reads of two applications every minute, 260
  million once there are twelve weeks of them, and passwords: checking a staff PIN takes 1,200 million, and
  a customer's password, as slowly as OWASP asks for, 12,100. So Hartwell's composition gives its customers'
  accounts more, `"limits": { "steps": 15000 }` (millions; `memory` in megabytes), up to 100,000 and 512.
  It is the operator's to say: a team's key cannot (ADR 88). (Since ADR 154 the shop has no customer's
  password, and needs no more than anybody.)
- **Why not more for everybody.** Whoever is served by the same process waits while a component computes. With
  twenty thousand million as the default, a handful of runaway requests at once held all the others up for
  seven seconds.
- **What a step is.** One instruction, roughly, and 24 for beginning a function or a turn of a loop, which
  take that much longer. So it says about how long something takes: the same request of 100 KB takes 80
  million in Rust, 200 in Kotlin and 350 in Go, and two to three milliseconds in each. What leaves the
  component's code for the engine's own is counted for more: 1,000 for an exception, 500 for a change to a
  table, four for each local variable past a hundred. Counted as one, exceptions thrown without end would
  have held everybody up for two minutes, and calls of a function with 49,000 variables for thirteen.
- **What the host does for it** is counted too, being on the same thread: 200,000 for asking it something, 50
  for each byte of question and answer, 10,000 for any other call and one for four bytes of memory copied.
  Waiting is nothing: a component that waits for a payment provider uses nothing up.
- **What a language like Kotlin makes** is not in the component's memory but on a heap the engine keeps for
  it, and no engine says how much of that is in use. So a byte put there takes eight steps, more than its
  time: one request puts 250 MB there at most, with what it throws away. An instance that has taken 512
  million steps in all is not used again, so what it keeps of every request does not add up either.
- **Who counts what.** What a function takes to begin is counted by whoever calls it, with their own. A function
  that is called by reference counts for itself, where nobody knows which it is, and so does one of every
  circle of functions that call each other: nothing goes on for ever without being counted. With each of
  them counting for itself Kotlin, which makes very many small ones, took more than twice as long.
- **It is not exact.** Of the short arms of a `match`, a part is counted where the function or the turn
  begins, one step in eight, rather than each where it is taken: counting each took more than twice as
  long. So code made on purpose of short arms, all of them taken, gets up to eight times as much done
  before it ends. That it ends does not depend on it.
- **The slowest we could write** holds the others up for two seconds before it ends, where most takes a tenth
  of one. Except for one kind: code that fetches from memory it has not used lately waits for each, and
  nothing in it tells such a fetch from another. A loop of that, through all of its 64 MB, takes five
  seconds, and code written for nothing else 48. That is not what a mistake looks like. Keeping out
  whoever does it on purpose would take a process for each component whose authors nobody trusts, and
  appd has none.
- **Out of reach.** The counter is a global of the component's module that its code has no name for: one
  that names a global it did not declare is not loaded. Neither is one that cannot be read, or that brings
  a second memory or more than four tables, and that is said when it is published (`framework/core/src/limits.rs`).
- **Where.** The code is rewritten by whoever loads it, from what the team signed, so signatures and
  digests are of what the team built. In a browser and in workerd `framework/edge/src/inside/limits.js` takes off
  what the host does for a component. On a device `appd-edge` runs components with Wasmtime, which stops
  one after 30 seconds by a clock (ADR 55), and holds the memory to as much as here, the engine's heap
  too. A device does one thing at a time, so whoever holds it waits for as long; nobody else does.
- **Who is told what.** The one who asked gets what they get when a component breaks, with the reason:
  `it took more than the 2000 million steps it has for one request`. What the request had done before is
  undone, as with any other that fails.
- **All of them together.** The isolate that has a build of a component is ended by workerd past 1 GB
  (`memoryMb` on the loader): that is for many requests at once, and what V8 keeps for them. All that was
  going on in it fails and says why, and the next request has a new one. (workerd says of such a request
  that it may be asked again. It was, and took 3 GB each time, until the host knew better.)
- **What it costs.** Reading and writing JSON is 10 to 15% slower in Rust, 10% in Go and 32% in Kotlin;
  sorting 4%, and a tight loop nothing we could measure. Loading a build takes 6 ms more, and 110 for the
  largest, once in a process. It is 9% larger.
- **What grows without end** gets to the limit one day: a list nothing is ever taken off, read as a whole.
  It would have become slow before; now it is also ended. Mission Control's pages would have been, after
  eleven weeks, because each outcome was handed all that was heard for every other one. Nobody is told
  as a component comes near its limit: the first sign is a request that fails.
- **Not done.** Nothing holds back a component that is ended again and again: each request gets its
  share, a tenth of a second of everybody's. Nor is there a limit on how many requests a component is given
  at once. It shows in `appd times`, as answers that failed.
