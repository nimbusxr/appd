# ADR 114: One alarm does for all the changes of an application, and workerd is left as it is

Status: accepted, supersedes ADR 110

**In the context of** the sixteen lists in which an application writes down what is being changed ([ADR 99](0099-what-everything-passes-by-is-in-parts.md)). What somebody left half done, because the instance of appd they were at died, is finished from there,
**facing** that each list had an alarm for that, which was brought nearer whenever something began. workerd writes such an alarm into the bucket before the change begins, and the person waits. So that they did not, we had changed workerd ([ADR 110](0110-an-object-that-wakes-does-not-wait-for-the-bucket.md)),
**we decided for** one alarm: while people change something, the application's clock object goes round all sixteen lists every 15 seconds. A list that knows of the round needs no alarm for this. It takes the place of ADR 110, and both changes made there leave our workerd,
**and neglected** alarms that stay near in every list (nobody waits, but an application in use writes to the buckets 241 times a minute instead of 3), an alarm only for what was left (nobody would set it: whoever left it is dead), and keeping the changes to workerd,
**to achieve** that a save after a short pause is as fast as with ADR 110, with a workerd that has 68 lines less of our own,
**accepting** that the first save after a longer pause waits for the bucket once more than with ADR 110 (206 ms instead of 155 after three minutes), that an application in use writes to the buckets 15 times a minute more, and that what was left, and nobody asks for again, is finished after 15 to 30 seconds instead of 16,
**because** where workerd can do something, appd does not change workerd for it.

## What it costs, compared with ADR 110

Putting something into a bag, in the simulated cloud: a bucket that takes 45 ms for each answer, followers of which the second nearest is 20 ms away, six shops. "Sixteen near alarms" is what we neglected.

| | ADR 110 | sixteen near alarms | one round |
|---|---|---|---|
| After 16 quiet seconds | half within 81 ms, 77 to 158 | 81 ms, 70 to 113 | 81 ms, 76 to 132 |
| Right after it | 79 ms, 73 to 154 | 81 ms, 74 to 130 | 79 ms, 74 to 149 |
| After three quiet minutes | 155 ms, 107 to 212 | 204 ms, 196 to 253 | 206 ms, 200 to 281 |
| Right after it | 100 ms, 73 to 131 | 82 ms, 75 to 123 | 78 ms, 74 to 127 |

What an object looks up as it wakes is the reason for the 50 ms after three minutes: workerd forgets whose the object is 70 to 140 seconds after somebody last asked it something, and reads that in the bucket. With ADR 110 it did not.

Writes to the buckets of both regions, for each application and minute:

| | ADR 110 | sixteen near alarms | one round |
|---|---|---|---|
| Nobody does anything | 3 | 241 | 18 |
| Somebody saves every 20 seconds | 29 | 265 | 39 |

A round is four writes: the alarm and what the clock writes down, in both regions. At $0.005 for a thousand writes, which S3 takes, that is about $3.30 a month for an application that is in use day and night. Every 30 seconds instead of
every 15 would be half of it, and what somebody left would wait for up to 45 seconds. We chose the shorter wait.

### What people wait for when an instance dies

In the simulated cloud, with two instances of appd in a region. Eight people, each in an application of their own, make a change that takes two seconds, and one of the instances is killed meanwhile. Then the home of all of them moves to the other
region. In seconds, taken once each:

| | ADR 110 | one round |
|---|---|---|
| Whoever sends it again with the same key: until it is done | 3.4 to 3.8 | 3.0 to 3.3 |
| Whoever does not: until it is done | 17.7 to 18.5 | 20.3 to 21.8; up to 32 where it dies just after a round |
| Whoever only looks: the longest wait of all | 1.8 | 1.8 |
| The first save after the home has moved | half within 1.2, all within 2.0 | 1.1, 1.2 |
| Whoever saves while it moves: the longest wait of each | 3.4 to 5.2 | 4.8 to 5.0 |

Where one host is all there is, nobody takes over sooner than it starts again: killed in the middle of a change that nobody sent again, it had finished that after 24 seconds the first time, and 28 the second.

## Detail

- **Where**: `goesRound` and `looks` in `framework/host/src/clock.ts`; `leaves`, `look` and `wake` in `framework/host/src/changes.ts`.
- **The round.** The clock asks each list whether something was changed there within half an hour, or is left, and tells it until when it goes on: an hour ahead, and once half of that is over it says so again. The list writes that down, and
  nothing else, so a round costs what one alarm costs. Where a list has something that was left, it finishes it at once.
  What came without a key is tried for eight seconds while something cannot be reached, and it is not left before fifteen are over: otherwise the round would finish it
  between two tries, and its sender would hear that it is done, and not what the component answered.
- **Who relies on it.** A change begins at once if its list knows that the clock will still come by. If not, the list sets an alarm of its own, as before, and asks for a round. The clock goes at once, so all sixteen know a moment later.
- **Whoever asks again** with the same key does not wait for the round: their asking goes on with it, a second after the last sign of the one that died (`framework/core/src/once.rs`). That is as it was.
- **It ends** 60 to 90 minutes after the last change. Then the clock sleeps, but for what a component wants done every so often ([ADR 78](0078-a-component-says-what-of-it-is-run-every-so-often.md)). That is no reason for a round: nobody waits for it, and
  its list sets an alarm.
- **The clock's instance dies**: its alarm is in the bucket, so whoever takes the object over goes on with the round. If a list cannot reach the clock, it has its own alarm.
- **Two regions**: there is one clock object, in the region where the application is at home, and what it wrote down goes to the other region with everything else. After the home has moved, it goes round there.
- **With no connection** nothing is different. A node keeps its changes in its own database, and finishes them by itself.

**How we know.** In workerd itself, with the times of a round shortened to a few minutes, the clock's alarm ended after the last change and was back with the next. `framework/host/clock.test.mjs` has a clock and its sixteen lists with a time of their own: nobody waits after the first, what is left is finished within 31 seconds, the clock sleeps where nothing happens, and a list that does not answer keeps it from none
of the others. In 600 random histories in which any of them dies at any time, everything that was left was finished, once. Of twelve mistakes made on purpose the tests notice eleven; the twelfth does no harm (a list that cannot be asked counts as one with nothing to
do). `features/appd/recovery/once.feature` does it with a host that is killed. workerd's own simulation of failures passes with what is left of our change, with 1,000 seeds.
