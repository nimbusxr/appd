# ADR 111: One server in a building has a store too

Status: accepted, supersedes what ADRs 81 and 87 say of a single server with its own disk

**In the context of** buildings with one edge server, beside those with three (ADR 87),
**facing** that a single one was something else: a configuration of its own, workerd without a cluster, what it confirmed in files
on its own disk, and a branch for it in the program that starts it. No test covered that, and since ADR 90 it did not work,
**we decided for** one way for every edge server that is installed: appd, and an S3-compatible store on the same machine. A single one is
one of three with a count of one: the same image, the same configuration, the same settings,
**and neglected** repairing the old way (one line, but still two ways to start, to break and to explain, and the small places would have
the one that is tested less), and a bucket in the cloud for a single server (the way out is what may be gone),
**to achieve** that what holds for three, and is tested with three, holds for one,
**accepting** a second program on the machine (some 100 MB), and a save that takes 5 ms instead of 3,
**because** workerd is made to keep its objects in a bucket wherever they matter, and we go another way only where it has none.

## Detail

- **What a building is started from.** `framework/server/edge/compose.yaml` is one server: `appd-1`, `store-1`, and `bucket`, which
  gives the new store a bucket and ends. `compose.three.yaml` adds two more and has the three stores form one.
- **What workerd is told** is the same file everywhere, `framework/host/server.capnp`, and it has no `cluster` in it. `keeper.sh` says
  `--cluster-addr`, which [workerd takes for the same thing](https://github.com/cloudflare/workerd/blob/main/site/docs-site/content/docs/cluster.md).
  Without that it keeps what it has in a folder: `framework/cli/edge.mjs`, for whoever develops, as `appd serve` does.
- **A single server is still one machine.** Its store is on the same one. If its disk breaks, what the cloud has not heard of is gone, but
  for what the handhelds keep themselves. While it is away nobody goes on for it, and each handheld decides alone.
- **What was wrong with the old way.** For a change that touches much, SQLite wants a file for a moment. Without a cluster workerd
  lets it look for a place, which is `/tmp`; with one, workerd makes it in the object's own folder. The confinement of ADR 90 lets
  workerd write to its own folder only. So every save on a single installed server was answered 503. With `/tmp` allowed, and nothing else
  changed, every one was confirmed.
- **What could not be kept is not gone on with.** That showed something else, which one server and three have in common: the node
  took what it had handed out for kept, also where writing it had failed. Its database could then be in part an old one, and after the next crash it
  could not be opened. Now the object starts again from what was kept (`#keep` in `framework/host/src/server.ts`).

What it takes, on an Apple M4 Max: three rounds of each in turns, 180 saves a round, asked at the server itself with the way out gone, the
old way with `/tmp` allowed. (Up to 16 of each 180 were refused, on both sides: a node that is cut off runs out of the numbers it was lent.)

| | Its own disk | A store |
|---|---|---|
| Half of the saves within | 2.6 to 3.4 ms | 4.8 to 5.3 ms |
| 95 of 100 within | 3.6 to 4.5 ms | 6.4 to 6.8 ms |
| The slowest | 5 to 6 ms | 35 to 47 ms |
| Times a disk is told to write through, for each save | 2 | 5 |
| After the program is killed, until it answers | 1.1 s | 1.1 s |
| A planned restart | 0.2 s | 0.5 to 0.7 s (9.3 s at first) |
| Memory of the store | | 93 MB, and 16 for its files |

- **The disk here is quick.** Where writing through takes 10 ms, a save may take some 30 ms longer than before: the disk is asked for it
  five times and not twice. That is reckoned, not measured.
- **A planned restart** took 9.3 seconds at first, nearly all of it for others who were not there. workerd hands the node over and signs out in 0.1
  to 0.5 seconds: the node sees to its own work every 0.4 seconds, and the round under way ends first. Then workerd takes requests until five seconds
  are over, for load balancers that are slow to notice, and `keeper.sh` kept the address for four more, so that the other servers hear that nobody is
  there. Now the keeper asks the bucket who else is signed in (`appd-relay last`, `framework/relay/src/gone.rs`). Where nobody is, it ends workerd as
  soon as that has signed out, which it does once all it had is in the bucket, and goes at once. In six restarts nobody was answered for 0.46 to 0.73
  seconds, and of 59 saves made meanwhile none was missing.
- **With three servers** nothing changed by that: the keeper finds the others signed in, and stays for them. Nobody was answered for 0.1 to 0.5 seconds
  when one of them left, before and after alike (eight restarts each).
- **A round of the node's own ends when its server is told to stop.** Once the way out is back, the server that has the node tells the cloud all that was
  decided meanwhile, one change after another. workerd lets what is under way in an object go on for up to four seconds before it hands the object
  over, and nobody is answered then. On a busy machine a new image therefore took 4.7 seconds for somebody, and once 5.9. Now the round ends
  with the request that is under way, and the next server begins with the first change the cloud has not heard of (`Node::stops` in `framework/edge/src/node.rs`).
  Four times, old and new side by side, 60 programs busy beside them, each server told to stop just as it began: the handover took 2.3 to 3.7 seconds with the old
  and 0.2 to 1.2 with the new, after 75 to 96 more requests to the cloud and after 0 to 3. Every one of 725 turns that were told was in the cloud once.
- **Where the store is told to stop at the same moment,** as when a machine is shut down, the bucket cannot say, and there is nowhere to hand over to:
  appd ends after fifteen seconds. What was confirmed was there afterwards.
- **One that is made anew without its `/state`** waits until the lease of the one before is over, up to 20 seconds: in there it says who
  ran before (ADR 103).
- **From one to three, or back,** does not come for free: the store would have to go from one disk to three, which was not tried. `docs/deploying.md`
  has the way that needs nothing of the kind.
