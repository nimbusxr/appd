# ADR 110: An object that wakes does not wait for the bucket

Status: superseded by ADR 114

**In the context of** durable objects that workerd puts to sleep once nobody has asked them anything for ten seconds, which is how most of them spend most of the time: somebody's bag, the stock of one product, the lists
in which an application writes down what is being changed,
**facing** that the first save after such a pause waited for the bucket twice: workerd read there whose the object is, each time one woke, and wrote there when it is to be woken again, each time an alarm came nearer,
**we decided for** two changes of ours to workerd. An object is woken where it went to sleep without a question, as long as the lease of the instance holds. And what the bucket says of an alarm is left as it is for half an hour while it only
says "too early",
**and neglected** keeping objects awake (each one that is awake takes memory), letting them sleep later (the same, for longer), and having the followers alone know about alarms (whoever takes
over would have to ask them all),
**to achieve** that a record which slept is changed as fast as one that did not,
**accepting** some thirty more lines of our own to carry from one version of workerd to the next, and that after a crash up to half an hour's worth of objects are woken once for nothing,
**because** in both cases the bucket had nothing new to say. Another instance takes an object over only once the lease of this one is over, and before that this one has ended itself; an object that never slept goes by the same lease. And an
alarm in the bucket is there for others to wake the object should this instance die: workerd's own rule is that it may be too early, and never too late.

**Corrected** the same day: workerd does not ask each time an object wakes. An object leaves memory after ten seconds, but workerd forgets whose it is only after 70 to 140. So the first change does nothing for a pause of 16
seconds, the one that was measured below. What was gained there must have come from the alarm, and is one answer of the bucket and not two (`docs/on-workerd.md` has what was counted, and what we recommend).

## Detail

- **Where**: `Cluster::acquire_or_route` and `Armed::stays`, in `framework/relay/workerd/followers.patch`.
- **Waking.** Without a question only if this instance put the object to sleep, the bucket has all of it, the lease holds, and the instance is not about to leave. In every other case it is as before.
- **An instance that was signed out though it still runs** (ADR 103 says why that should not happen) may wake what it had, just as it may go on with what is awake: what it shows can be old. Nothing it saves is confirmed, because the
  followers, or the bucket, know who has the object now.
- **Alarms.** appd sets one for each list of changes when a change begins, 16 seconds away, so that it is finished if whoever began it dies; and when nothing is left, the next is an hour away (ADR 41). So with a few changes a
  minute the alarm went back and forth, and each time it came nearer the change waited until that was in the bucket. An alarm that is new, or nearer than what the bucket says, is written there first, as before.

Putting something into a bag, in the simulated cloud: a bucket that takes 45 ms for each answer, and followers of which the second nearest is 20 ms away. Six shops, one save after 16 seconds in which nobody did anything, and one right
after it, which goes by another of the lists:

| | before | now |
|---|---|---|
| After 16 seconds | half within 144 ms, 126 to 205 | half within 83 ms, 78 to 139 |
| Right after it | half within 127 ms, 122 to 190 | half within 79 ms, 76 to 135 |

What is left is the way from the people to the region and back, 24 ms, and two things that are written down one after the other, each until two followers have it: that the change began, and what it changed. (How it ended is written
down too, but nobody waits for that.)

**How we know.** workerd's own simulation of failures lets a node wake what it had, one that was signed out though it runs as well: 4,000 random histories with followers, without, and with a second region, and what was confirmed was always
there. To be sure that they get that far, it was made to fail wherever a node wakes an object that another has taken over since; it did, in each of the three. The one for alarms has entries that stay for no, one, four and a
thousand rounds: in 10,000 histories none was ever too late, and every alarm rang.
`an_idle_object_wakes_without_the_bucket_while_the_lease_holds` counts what the bucket is asked, and `an_early_entry_is_left_to_an_object_that_sets_its_alarm_nearer_again` what it is told. The second of them is needed: of the mistakes
made on purpose in the rule for alarms, two were noticed by it alone, and not by the random histories.
