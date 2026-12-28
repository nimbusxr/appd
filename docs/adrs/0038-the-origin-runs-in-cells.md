# ADR 38: The origin runs in cells, each a workerd cluster at home in one region

Status: accepted; what a cell writes to, and how it outlives its region, is ADR 56's, how much of a machine a process uses ADR 100's, and how one leaves ADR 107's

**In the context of** an origin that has to hold hundreds of stores, outlive a process, a zone
and a region, and grow,
**facing** that a workerd process holds about a hundred stores and never gives memory back, and
that a workerd cluster is made for one region (every object has one leader, which writes to one
bucket),
**we decided for** cells: one workerd cluster with its bucket and its load balancers, at home in
one region, with processes in two zones; an application lives in one cell; more load in a cell
takes more processes, more than a cell should hold takes another cell,
**and neglected** one cluster over two regions, a cell that is active in both, and one process
for each application,
**to achieve** that losing a process or a zone loses nothing, that a fault is kept to one cell,
and that a cell has a size that can be tried out whole,
**accepting** that an application cannot move between cells, that a cell answers from one region
at a time, and that the shoppers of the far region are a continent away from it,
**because** one leader for each object, close to its storage, is what makes a store's books right,
and everything that would spread it costs a round trip between regions for each write.

## Detail

`acceptance/cloud/compose.yaml` runs one on one machine in containers: two regions of two zones each, a
bucket for each region, HAProxy for each zone, workerd processes with a keeper each
(`framework/server/keeper.sh`), and the distances between places (`acceptance/cloud/lines.sh`). What is simulated
is the distances, the cloud's bucket, and its DNS: whoever asks is led to the region whose health checks
say that it is at home. `mise run accept` runs every scenario against such a cell.

A balancer gives up a request that is on its way when the machine that has it no longer
acknowledges anything, which takes three seconds. A process that answers slowly, or has said that
it is leaving, only gets no new ones: it used to lose those it had too, so that a disk that stood
still for a second, or an orderly restart, cost everybody's open requests.

A process is replaced when it holds more than 5 GB: it stops taking requests, its objects go to
its peers, and an empty one takes its place.
