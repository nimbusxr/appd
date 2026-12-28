# ADR 98: What everybody goes by is promised to stay so for a moment, and nobody asks each time

Status: accepted, supersedes the check on every request in ADR 11; ADR 103 has somebody else decide sooner

**In the context of** an application whose published composition every step of every request goes by, and one
durable object, its supervisor, that decides what that is,
**facing** that each page asked that object 28 to 51 times whether it was still the same one, so that an application
got no more done on six processes than on one, and that nobody was given a page for as long as that object was away,
**we decided for** an answer that is a promise: this is the composition, and it stays so for so long; whoever has
the answer goes by it for every request until then, and a new composition is published once the last promise has run
out, for everybody at the same moment; and for going on without an answer, for 20 seconds at most, with what was last
heard, for requests that only look,
**and neglected** a copy that is taken to be good for a while (somebody is shown the old version after somebody else was
shown the new one, and a checkout finds the one here and the other there), telling every process of a change (one that
does not hear either holds it up or misses it), and several objects that agree among themselves (ADR 56: nothing of our
own that votes),
**to achieve** that an application gets more done with every core and machine it is given, and that its pages go on while
its supervisor's machine is replaced,
**accepting** that a release is there up to a second later, that a request that changes something waits while the
supervisor is away, as it always did, and that somebody may be shown the version before the last for up to 20 seconds: at a
machine that is cut off from the others, or where the supervisor died right after a release,
**because** what is always read and seldom changed should cost whoever changes it, and not everybody who reads it.

## Detail

`framework/host/src/promised.ts` is both sides of it, and knows nothing of compositions: `Promises` for the object that
decides something, `Answers` for the threads that go by it. Two things use it: which composition is published
(`supervisor.ts`), and which nodes the operator enrolled or removed (`registry.ts`), which was asked for with every
request a registered device made. When `appd unenrol` answers, it holds everywhere.

- **How long a promise is.** 50 ms where a request comes now and then, so that a release waits for nothing anybody
  notices. Twice as long each time where one request follows the other, up to a second. From half of it on, one request asks
  for the next while the others go on: a busy thread asks two or three times a second, and waits for nothing.
- **Whose clock.** Whoever asked counts from before they asked, whoever answered from when they did and a tenth longer.
  The two clocks need not agree on what time it is, only roughly on how fast it goes by. One that is set back is
  noticed, and what was promised for later is forgotten.
- **While a change waits**, promises get shorter, so that all of them end by then; whoever would be left with next to
  nothing waits those few milliseconds for the new one.
- **An object that begins anew** may have promised something in its earlier life. In the same thread it still knows
  until when. Anywhere else its first change waits until two seconds after it began.
- **Nobody answers.** After a second a request that only looks goes on with what was last heard. One of them asks again
  each second; the rest do not wait. That ends 20 seconds after it was last confirmed, which is how long workerd keeps
  what a dead process had for that process, so that until then nobody else can have published anything. (Where the process
  was signed out, ADR 103, another is there a second later. Each thread hears that when it asks again, and
  nothing new is published before.) What changes something always waits for an answer.
- **The old after the new.** Within that time a thread cannot know whether something was published between the last
  answer it had and the supervisor's death. For a busy one that is a fifth of a second, for one that nobody asked anything
  up to 20. We chose a page over none. What a page shows says which composition it was made with, and whoever has it open
  is told to read it again as soon as that is not the last (`watch.ts`).

**How we know.** `framework/host/promised.test.mjs` runs the threads of several machines with a clock of its own: questions
and answers take from nothing to 700 ms, what is decided changes at any moment, and the object that decides it dies every few
seconds and is somewhere else 14 to 20 seconds later, or 0.3 to 3. It found three mistakes before anything of it ran in workerd.
