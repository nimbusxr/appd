# ADR 39: Where a cell is at home is written in DNS, agreed by two of three places, and held on a lease

Status: superseded by ADR 43

**In the context of** a cell that goes on in another region when its own is lost,
**facing** that a region that is cut off is still running, and that two regions selling from one
store's shelf is worse than neither,
**we decided for** one record for each cell, `home.<cell>` = region and epoch, in the zone's name
servers in three places; a process runs only while two of the three say its cell is at home
where it is, with the epoch it started with, and is killed after ten seconds without that word;
whoever moves a cell waits out those ten seconds before the other region begins,
**and neglected** a health check that moves a cell by itself, a consensus service of our own, and
trusting that a lost region is really gone,
**to achieve** that the same name leads to the cell wherever it is, for shoppers, stores and
operators alike, and that it is never in two places at once,
**accepting** that a person (or whatever they put in charge) says that a region is lost, that a
region failover takes some twenty seconds, fourteen of them waiting, and that a cell stops when
two of three places of the directory cannot be heard,
**because** DNS is what every client already asks, and a lease is the only promise that holds for
somebody who cannot be told anything.

## Detail

The cell's address (`<cell>.cells`) is answered by the name servers themselves: they ask its load
balancers every second and name only those that have a process to send to. An application's name
is an alias of its cell's.

The epoch also names the bucket (`appd-<cell>-<epoch>`), so a home that is over has nowhere to write
even if it still ran: the next one has a bucket of its own.
