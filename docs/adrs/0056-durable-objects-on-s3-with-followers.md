# ADR 56: What an object writes goes to S3, and to followers first when S3 is too slow to wait for

Status: accepted, supersedes ADRs 43, 44 and 45; with threads since ADR 100

**In the context of** durable objects that have to run on machines of our own, wherever those are,
**facing** that SQLite already keeps a log of every change (the WAL) and workerd already sends it to
a bucket, but waits for the bucket on every save, and that a bucket takes long to answer,
**we decided for** stock foundations: workerd's own storage on any S3 that honours conditional
writes, with nothing between the two; and followers, as Cloudflare has them in its own network
and workerd has not: a small program that takes each change as workerd cuts it from the WAL,
says that it has it, and forgets it once S3 does,
**and neglected** our journal (ADR 43), which stood in for S3, voted on every save and kept
everything for good, and signed lists that merge, which would have replaced what workerd does,
**to achieve** that the same objects run on one machine with a bucket and in a cloud
that loses a region, and that what is in the bucket is workerd's and needs nothing of ours to be read,
**accepting** a change to workerd of our own until it has followers itself, that every save waits
for a place outside its region, and that a cell of which two places are gone waits for one of them,
**because** what was missing was only somebody nearby to say "got it" before S3 does.

## Detail

A cell has two regions, a bucket in each, and three followers (`framework/relay/`): one in each region and one
in a third place. It is at home in one region, and runs there.

A cash sale of one shirt at the POS, in the simulated cloud (`acceptance/cloud/`, 10 ms to the third
place), from asking to the answer, median of 12 to 20:

| how long S3 takes over a request | without followers | with, and a region can be lost |
|---|---|---|
| nothing (floci as it is) | 88 ms | 352 ms |
| 30 ms | 1,056 ms | 426 ms |
| 100 ms, the fast end of what AWS says of small objects | 3,031 ms | 670 ms |

The first is about what it costs to wait for a place outside the region: with all three followers in
one region it was 100 ms. Three quarters of the last was the payment, the order and the receipt. They are
new objects, and that a new object is this process's is still written down in the bucket first. Since
ADR 58 that happens beside the rest of the sale, which takes 278, 316 and 400 ms.

**Who says "got it".** A change goes to all three as it is cut from the WAL, and counts once two have
it on disk: so it is in two places, whichever is lost. The bucket of the home region gets what came in
the last ten seconds, or 16 MB, as one file. The follower in the other region puts the same into the
bucket there, seconds later. Each forgets a change once both buckets have it, and if nobody puts it
there, does that itself after 30 seconds.

**A new start goes beside the changes.** The bucket in the other region needs something whole to go on
from. So a follower is given all of an object when a leader begins, and again once 50 files have piled up
there since. Until December 25 all three were given it at once, and in front of the changes. In the simulated
cloud the registry, which had 55 MB of components in it then (ADR 109), stood still for 0.8 s every hundred seconds while anybody
wrote to it, and for up to nine where the line was slow; whoever asked it then waited, and a device took
itself for cut off. Now only the follower that keeps that bucket asks for a new start, the others only if it
did not. One is given it at a time, and beside the changes, which do not wait: the longest took 0.35 s. One
that does not arrive in time says nothing any more about whether its follower is there; before, every object
of that process took it for gone.

**Who takes over.** The object's `leader.json` names the followers its leader writes to. The next
leader first has two of the three stop listening to that leader, and gets what they hold; any
two include one of those that had a change that counted. Then it reads the bucket. Nobody votes, and an old leader
that still runs finds too few who listen.

**Where home is.** The followers remember it: a number, which only grows, and a region. Once two of
them have heard nothing from home for eight seconds, the other region asks for the next number, and
two have to give it. From then on they take nothing from the region that had the one before, so one
that is cut off and runs on can confirm nothing to anybody; its keepers also end it. The other region
begins once two followers say that its bucket has all they hold. When the region a cell prefers has
been back for 15 seconds and lacks nothing, the cell goes home in the same way.

**What was half done.** An object's alarm goes to the followers with its changes, so whatever was left
to finish is finished in the other region (ADRs 41 and 46). `acceptance/features/appd/cloud/checkout.feature` loses the region
before a card is charged, after it, and right after the shopper was told "done": one order and one
charge, each time.

**Every save waits for two.** The plan was that ordinary saves wait for the follower in their own
region only, and that two must have what comes before a charge and before "done". But a sale changes
several objects. Were the region lost in between, the other could have the order and not that the
shirt was taken; and whoever finishes the sale there may be told that the shirts are gone.

**A follower goes by its disk.** One that comes back without it is another, which cannot answer
for what the first had. Before one is given up for good, the other two have to put all they hold into the buckets.

**What it does not survive.** Two of the three places at once. If they are only away, the cell waits:
the bucket alone is in one region, and would not do. Stores go on selling on their own machine, and
devices by themselves (ADR 20). If the disks of two are lost for good, what only they had is gone, and
the objects concerned wait until an operator says so (`WORKERD_CLUSTER_FOLLOWERS_GONE`).

**How we know.** workerd tests its cluster by running it against a bucket that fails at random, at
every point, and checking that each leader starts from at least what the one before had confirmed.
Ours runs in that: followers that fail, lose their disks, upload when they like, nodes that crash
and hand over, and a region that is lost or cut off and comes back (`node framework/cli/workerd.mjs test 1500`).
Followers there ask for a new start whenever they like: until they did, it did not notice a start that was wrong.
It found four mistakes of ours. Of ten rules broken on purpose it noticed eight; of the other two
one costs only time, and one has a test of its own.

**Our change to workerd** (`framework/relay/workerd/`) is one new file and a patch on the version the project
uses. It does nothing unless `WORKERD_CLUSTER_FOLLOWERS` is set. What is in the bucket stays
workerd's own format. To take followers away again, leave that empty and keep their key until
every object has opened once more: those that had followers still ask them.

**An object's files on its process's own disk are a copy at hand, no more.** Since version 1.20261223.1 workerd does not wait
until that disk has them: what counts is with two followers or in the bucket, and whenever an object goes to another
leader it is read from there. The followers' own disks are waited for, as before. An object that breaks is thrown away
and read again. If it still had something to tell the bucket, or something deleted was still anywhere, that is seen to first.

Where the idea is from: Cloudflare's Storage Relay Service ([Zero-latency SQLite storage in every Durable Object](https://blog.cloudflare.com/sqlite-in-durable-objects/#under-the-hood-storage-relay-service)).
It is not open source, and appd does not use it. The format of what is sent is workerd's (`frames.capnp`), and the
rules for followers are those of celld v0.6.3 (Apache 2.0), which had them before workerd did.
