# ADR 104: After a day a few bytes are left of a change: which it was, what it asked for, and how it ended

Status: accepted, changes in ADR 41 for how long an answer is kept

**In the context of** a change that is made once however often it is sent, for which something has to be remembered of every one,
**facing** that all there was to know of each was kept for thirty days, its answer too: 1.1 KB, which is 34 GB for twelve changes a second,
although whoever asks again does so within seconds, or after hours without a connection,
**we decided for** keeping all of it for 28 hours, and after that some thirty bytes for the rest of the thirty days,
**and neglected** forgetting it after a day (a phone that comes back after two would have its change made again), keeping the answers in a
place that costs less (still one thing more for each change, for nobody to read), and a filter that knows which changes there probably were (now and
then it would take a new change for one that was made, and nobody would find out),
**to achieve** that the list of changes does not outgrow what the changes are about,
**accepting** that whoever asks again after more than a day hears that it was done, or that it was refused, and not what the answer was,
**because** what keeps somebody from being charged twice is that we know there was a charge, not what we said about it.

## Detail

- **28 hours** is longer than a change is gone on with (24 hours) and longer than a record remembers what its operations said (26): by then
  nothing of it can still be under way.
- **What is left** (`Past` in `framework/core/src/once.rs`): twelve bytes of its name's SHA-256, four of what it asked for, how it ended and on which day.
  Under the same name with another body it is still 422. Which part of the list has it (ADR 99) follows from the name, as before.
- **What whoever asks again hears**: the status it had, and `{ "done": true }` in the place of the answer. A screen that comes back so late reads its records
  anew anyway. If it was refused: the status, and `REFUSED`. If it had been left half done: `HALF_DONE`, as before.
- **One that came to nothing** may be tried again, and keeps the number of its attempts. A record remembers what an attempt did under the
  attempt's name, so none may ever have the name of an earlier one.
- **What a device did with no connection** is known for good, in the same few bytes: nobody can say how long a device stays away. What waits for a person
  stays whole until they have dealt with it, and a month longer.
- **Nobody waits for the tidying.** Each sixteenth change that begins puts away up to 32 that are over. Where nobody comes any more, it is done once an hour until nothing
  is left to do, and then nothing wakes up again. There is no index on the day: it would take as much as the row. The list is gone
  through once a day instead, in 65,536 small steps, by the time of day.
- **A device's own list** of what was done there while it was cut off (`outbox` in `framework/edge/src/store.rs`) never got shorter, and was read whole
  whenever something was asked of it. Now it remembers for thirty days what became of each, and is asked by name.

| | before | now |
|---|---|---|
| One change, in its first day | 1.1 KB | the same |
| One change, after it | 1.1 KB | 30 bytes, the table's own room included |
| Twelve changes a second, thirty days | 34 GB | 2.3 GB |
| Of that in each of the sixteen parts | 2.1 GB | 145 MB |

**How we know.** `framework/host/changes.test.mjs` runs the list as the host has it, with a clock of its own: the same change sent again after a
minute, a day and a month is made once; and 40 busy days with one in eight sent again at any time, while the process that has the list is
replaced now and then. `framework/core/src/once.rs`: what is said of each way a change can have ended.
`acceptance/features/appd/recovery` and `acceptance/features/appd/offline`: nothing else about a change is different.
