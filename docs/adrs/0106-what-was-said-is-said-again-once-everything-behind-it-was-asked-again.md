# ADR 106: What was said is said again once everything behind it was asked again

Status: accepted, takes up what ADR 102 left out, and adds to ADR 54 what a language's libraries used. In an app on a phone too since ADR 138

**In the context of** people who only look, which nine of ten requests do: a page is some 30 runs of components, by many teams,
**facing** that for somebody who comes back to a page all but one of these runs say exactly what they said before, that they are most of
what a page costs, and that an answer kept for a while and handed out again is somebody else's or no longer true sooner or later,
**we decided for** writing down what a component asked on the way to its answer, and what it was told. Asked the same another time, by somebody who only looks,
appd asks all of that again, in the same order, for whoever looks now. If every answer is what it was, what the component said is said again; with the first
that is not, the component runs, and is handed what was asked already,
**and neglected** keeping answers for a fixed time, having records say what is to be forgotten when they change, asking teams which of
their answers may be kept, one isolate for all components of an application (calls would cost next to nothing, but the walls between teams are worth more), and doing it on a
device or on a building's servers, which answer from their own copy and take about a millisecond for a page already,
**to achieve** pages for a fifth of the work with nothing in any component changed, and nobody able to notice anything but that,
**accepting** a limited amount of memory for each thread, that what somebody looks at for the first time gains little, that a component
that asks for the exact time always runs, that what was said stays in memory for some minutes, and that one that goes by something it keeps
to itself is noticed only when it is compared,
**because** a component has no clock, no dice, no files and no network: it can go by nothing but what it is asked and told (ADRs 1 and 54).

## Detail

- **Nothing is believed to be still so.** Which version runs is known as before (ADR 98), a new one has nothing remembered, and neither has another configuration.
  Who somebody is, which side of a split component they have, what a record holds and what others registered are looked up each time. Only
  the work in between is spared: `framework/host/src/remembered.ts` keeps, for each thing a component is asked, a tree of what it asked
  and was told; `called` in `framework/host/src/context.ts` goes through it. It is the same for a component that another component asks, so of a page's
  thirty runs only those that would have been told something new are left.
- **What is never remembered:** a change, and whatever is run again for one; who somebody is and whether a condition holds, which have rules of their own (ADRs 18 and 75);
  a run that asked for the exact time, an id, a number of a sequence or a pause, or that held something back; one that broke; one that is larger
  than a sixteenth of all the room there is.
- **The minute.** `minute()` in all three SDKs is the time at the start of its minute. Whoever says "3 minutes ago" or shows today's list needs no
  more, and is then told the same for a minute. A host that does not know of it gives the exact time, and the SDK makes a minute of that.
- **Other languages.** What a language's libraries want of a system is fetched when a request begins, used or not (ADR 54), so every component in Go or Kotlin seemed to ask for the time
  or an id. The module now says whether it used them (`appd_used`). One whose libraries ever took randomness may go on from it by themselves: Go has the
  order of its maps from that. What such a one says is said again only once it has said the same twice.
- **One that goes by something else is found out.** A variable that is kept from one request to the next, or the order a `HashMap` happens to have: such a component says something else
  though it was told the same. So the first, the third, the seventh and the fifteenth time that something could be said again, and so on, and then every 512th,
  the component runs all the same, and what it asks and says is compared. If anything is different, nothing of that build is said again in that application, by any
  instance. `appd status <app>` says which component it is and why (`alwaysRuns`), the journal and the host's log say when. It goes on as it always did.
  A component that changes its mind only now and then is found later, and until then what it said before may be said once more.
- **What it did besides.** What a component logged is logged again. An answer that is said again is counted among the component's times, as it was given. A trace says of each call whether it ran, and why.
  A component should change nothing when somebody only looks, but nothing keeps it from that: what it asked is really asked each time, so what
  that does is done as often as before.
- **Room and time.** 32 MB for each thread, or as many as `APPD_REMEMBER_MB` says (0: nothing is remembered). It is counted generously: what counts as 32 MB takes 6 to 20.
  What was used longest ago goes first, and what nobody used for five minutes goes in any case. More room gained nothing: with 512 MB people who wander met as much that was new to them as with 32.
- **Nothing of it is ever on a disk.** It is let go of, and not overwritten. How long an answer takes can tell somebody that another looked at the same thing in the last minutes (`docs/src/content/docs/explanations/security.md`).
- **Weighed, and left out:** asking a record's own object whether it was written to, instead of having its component read it. That would spare a little more, and records are to be really read.

Two others do the same. The Rust compiler [goes through what a result was made from](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html),
in the same order, before it uses it again. Convex [remembers the results of queries](https://docs.convex.dev/functions/query-functions), which it can because
it has them written so that the same input gives the same output.

On an Apple M4 Max, one instance and 96 people who ask again at once, requests a second, with what was there before and with this in turns:

| | one thread, before | now | eight threads, before | now |
|---|---|---|---|---|
| the same product's page | 305 | 1,883 | 1,179 | 5,300 |
| nine such pages, and something put into a bag | 307 | 1,187 | 1,204 | 4,571 |
| wandering through the shop, one in ten puts something into the bag | 299 | 582 | 1,333 | 3,101 |
| something put into the bag | 1,011 to 1,059 | 897 to 1,056 | 2,910 to 3,728 | 3,072 to 3,140 |

A page that somebody saw before takes 0.6 ms of a processor instead of 4. Somebody who wanders meets a page they have not seen, and what is on it because of them is worked out for them.

**How we know.** `framework/host/remembered.test.mjs` makes up applications: components that do what a lot decides, records, people, releases, connections that fail, several things
at once. The real host code answers for them, and for every answer the same component is run once more on what was looked up for it just then: 2.4 million
answers, none of them different. Components that cheat in every way we could think of are found. Each of the 37 safeguards was taken out once, and each time the test noticed.
`acceptance/features/appd/remembered/` shows it from outside. And every other scenario runs with it.
