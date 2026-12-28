# ADR 43: A cell's write is done when three of five machines, in more than one region, have it

Status: superseded by ADR 56; superseded ADR 39 and ADR 40

**In the context of** stores that go on selling while a region is lost, and customers who were told
their order was placed,
**facing** that a copy made afterwards is always a little behind, that whoever was told of what it
lacks was told something untrue, and that only a person could say a region was gone,
**we decided for** a replicated journal of our own beneath workerd (`journal/`), in place of the
cluster's bucket: five machines for each cell, two in each region and one out with the stores,
which agree by Raft; a write is answered when three of them have it on disk; a cell is one
workerd cluster over both regions, and its name leads to its home region's load balancers while
they answer and to the other's when they do not,
**and neglected** going on 1,000 numbers further after a loss, stopping the checkout until a person
has looked, writing to two buckets, a database service with regions of its own, and a chain,
**to achieve** that whatever somebody was told is done is still there when any two of the five
machines are gone, a region being two; that a region which is cut off cannot confirm anything;
and that nobody has to decide that a region is lost,
**accepting** that every save waits for a machine outside the region (here 24 ms there and back, 29
with the disk), and that a sale makes about a dozen of them one after another; that nobody is
answered for some twenty seconds when a region goes; and that a third machine lost at the same
time stops the cell, without losing anything, until one is back,
**because** a confirmation is a promise to a person, and the only thing that can keep a promise
after a place is gone is another place that had it before the promise was made.

## Detail

What is replaced: the copier, a bucket for each region, the home's epoch and its lease in the
directory, the commands `failover` and `hold`, and the 1,000 numbers that were skipped.

The journal speaks as much of S3 as workerd uses, so workerd is unchanged. Each process uses the
follower in its own zone. workerd's own leases (about 20 seconds) say which process has an object;
since those are written to the journal too, a region that is cut off can neither keep them nor
write, and its processes end by themselves.

The machine with the stores keeps contents sealed (XChaCha20-Poly1305, with the object's name bound
in) and cannot read them. Two machines' messages are signed with a key of their own. What workerd
asks is signed the way S3 wants it; that covers the method, the object and the time and not the
contents, so between a process and its follower there has to be a private network.

The rules, the disk, the wire and S3 are apart (`bucket.rs`, `store.rs`, `wire.rs`, `s3.rs`). Raft is
the openraft crate, whose own storage tests run against `store.rs`.

The log and the objects are two database files. The log is flushed with every write, the objects
every ten seconds and before the log is shortened; what a crash takes of them is made again from
the log. In one file each flush of a few kilobytes took some fifty pages of objects along, and
five machines doing that on one disk stopped it: a flush of 4 KB took up to ten seconds, every
process of the cell lost its lease, and with them the cell was away for half a minute, several
times in ten minutes. Since then the longest flush was under half a second in the same trade, and
half of the answers came within 0.62 seconds instead of 0.83 to 0.94.

Measured on one machine with the distances added (six POS terminals and two shoppers who never stop, a new
store each time; each twice): a region cut off, a region killed, a zone killed, every process
killed at once, processes added and taken away, a move there and back. Of 2,001 sales and 622
orders that were confirmed none was missing, none was there twice, and the books agreed. The
longest time without an answer was 24 seconds.
