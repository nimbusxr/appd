# ADR 148: A component that was given more steps lets others go first while it computes

Status: accepted, supersedes a part of ADR 89

**In the context of** components that compute on the thread that serves everybody else, each with 2,000 million steps for a request, or more where its composition says so (ADR 89),
**facing** that one customer's password, checked as slowly as it should be, held a thread for 0.6 s, so that while twelve people at a time were signing in, 5 of 100 presses in quite another application took more than 3 s,
**we decided for** code that can be put aside, for those components only that were given more than each has: they get their steps in slices, and after each one whoever else waits for the thread goes first,
**and neglected** giving every component such code, which made those in Kotlin 8 to 11% slower with every request; a thread or a process of its own for whoever computes for long; and leaving it as it was,
**to achieve** that a press elsewhere is answered in well under a second meanwhile,
**accepting** that such a component takes a tenth longer, that presses elsewhere still wait for a slice here and there, and that it is not so in a browser,
**because** a component that has what each has is ended after a tenth of a second, and so can never hold up anybody for longer than that: only two components in all the examples were given more.

## Detail

- **What it does.** A component's code counts its steps down in `$appd_left`, and below zero it traps. For one that was given more than 2,000 million (`pauses` in `framework/core/src/limits.rs`), it calls a function there that the host brings,
  `$appd_turn`. The host puts only a slice into the counter, keeps the rest itself, and in that function waits for a timer before it fills in the next slice (`framework/edge/src/inside/limits.js`). With nothing left of the
  request's steps it traps as before. How many steps something takes, and what somebody is told who took too many, is the same in both.
- **All others keep the code they had**, byte for byte: that was compared for all 186 components of this repository, and for the small ones in Go, Kotlin, C, C++, Zig and AssemblyScript.
- **Why a timer.** What lets others go first was tried in workerd, with three that computed at once and somebody who asked for something small meanwhile. With a promise only, or a message to itself, everybody else waited until all of it was
  done. `setTimeout(0)` let all of them go: requests to the same isolate, to another one and to a durable object. It takes about 3 ms each time, also when nobody waits.
- **Several at once.** workerd gives a thread to one isolate at a time, and whatever else of that isolate is ready shares its turn (`src/workerd/io/async-lock-scheduler.h`: "Thread is already queued for this same resource, so share its
  turn"); everybody else waits until that turn is let go. So several of one isolate that computed handed the thread from one to the next, however often each was put aside. A trial in which each slice was written down, with who had it, showed it: of three passwords that were checked at once, two passed the
  thread to and fro for 25 slices before anybody else had it. Now they count the slices that were begun, one
  number for the isolate, and whoever wakes and sees that another one had a slice meanwhile waits for a timer once more. In the same trial others then came after every slice. It is no queue, and nobody waits for what another request does: one that ends in the middle holds up nobody.
- **How large a slice is.** 500 million steps, about 25 ms of checking a password. Measured on the cloud of `mise run cloud` (two threads for each process), with twelve wrong passwords at a time, again and again, and six people who open other
  applications and press something there:

  | A slice | One password, nobody else there | Twelve at once: half, longest | A press elsewhere: half | 95 of 100 | Longest |
  |---|---|---|---|---|---|
  | none, as it was | 594 ms | 2,545 to 2,875 ms, 4,788 ms | 134 to 164 ms | 3,164 to 4,068 ms | 4,703 ms |
  | 2,000 million | 592 ms | 1,277 ms, 2,744 ms | 450 ms | 1,734 ms | 1,777 ms |
  | 1,000 million | 620 ms | 1,162 ms, 2,605 ms | 403 ms | 870 ms | 1,249 ms |
  | 500 million | 655 ms | 1,214 ms, 2,256 ms | 284 ms | 586 ms | 652 ms |
  | 200 million | 745 ms | 1,326 ms, 2,524 ms | 211 ms | 360 ms | 385 ms |

  With one that asks for a single thing, 2,000 million would do: half waited 54 ms then, less than for three ordinary components at their limit. But a press is many steps one after the other, and may wait for a slice at each. In the traces of 39 with 500 million, half had 15 steps or more, 9 of them longer than 8 ms, and such a step typically took 32 ms;
  with nobody signing in it was 11 steps, 3 of them longer. So what is left of the wait is in how many steps a press has, and fewer of those would shorten it, for everybody.
  With 200 million a password takes a quarter longer, each pause being 2 to 3 ms. The first slice of a request is 100 million: nobody was let go before it, and with twelve that began at once with a first slice of 1,000 million somebody
  waited for 281 ms.
- **What it costs.** Besides the pauses, the code that can be put aside is slower where it runs in one go: a password by less than 1%, reading and writing JSON in Rust by 2 to 3%, in Kotlin by 8 to 11%, a loop that does nothing but count by a fifth; Go
  was no slower. It is 8 to 10% larger, but for Go 3%, and made in 7 ms for `accounts`, 152 ms for a component in Go.
- **Two kinds of code for one build.** Which one a component gets follows from its limit in the composition. The usual one is made when a build is released, the other when somebody first needs it, and both are kept beside the build
  (`framework/host/src/builds.ts`), under names of their own. So a limit that is raised, and put back, finds what it needs. What was kept by an appd before this one is not used, as with every change to these rules, and goes after a day.
  An isolate is for one build with one limit: with another one, it is another isolate. Whoever was in the middle of something in a record then asks again, and it is done once.
- **In a record** nobody else is let in while a component is put aside, as while it waits for an answer: one operation comes after the other, and what it writes is stored in one piece once it is over (`framework/host/src/shim.js.txt`).
- **Where it cannot be put aside.** While an instance is put together, and where it is asked what it used of a system (`appd_used`), nothing can wait: the first ends as before, the second has all that is left in one. What the host takes
  off for something it did may use up a slice as well; then it is put aside where its code counts next.
- **In a browser** a component runs at once, within the node's own module, and goes on with the next slice without waiting. That holds up one person's own device, not somebody else. On a device `appd-edge` goes by the clock, as before.
- **Why a second loop around each loop.** V8 does several turns of a small loop at a time only if nothing is called in it: with a call in the place of the trap, reading and writing JSON in Go took twice as long, and a tight loop two to three
  times. So the call is made in a loop around that one, and marked as a way that is seldom taken.
- **Out of reach.** A component that imports `$appd_turn`, or exports anything whose name begins with `$appd_`, is refused when it is published.
- **Not done.** Nobody is told that a component was put aside. And those that compute for long are together done no sooner than before: another thread would be needed for that.

**How we know.** `framework/core/src/limits.rs` and `framework/host/limits.test.mjs` have the rules, and the order in which people are answered. `features/appd/limits` shows it on a host with one thread: whoever asks for little is answered before
one that computes for long, which fails with an appd from before, and a change to a record still waits for the one before it.
