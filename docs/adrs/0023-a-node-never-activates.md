# ADR 23: A node never activates anything: it is sent the published composition and runs it

Status: accepted

**In the context of** a node that must agree with the origin about what the application is,
**facing** an engine whose reconciliation is the one place that decides structure,
**we decided for** sending a node the origin's published snapshot (episodes, routes, tables,
splits) with the code of the components placed on it, and having it run requests against that,
**and neglected** running the engine on the node, and letting a node reconcile a composition of
its own,
**to achieve** one authority on structure, and a node that cannot be talked into a composition
the origin never published,
**accepting** that a node's structure only changes when it next reaches the origin,
**because** activation is structural only (ADR 6): everything activation produces is data, and
data can be shipped.

## Detail

A bundle is the snapshot, the artifacts for components placed on the asking node (only those it
does not already have), and, where the application has one, the operator's trust document. The
origin signs it. Episodes of components not placed on the node are in the snapshot with their
configuration removed: the node knows their routes exist and that they are elsewhere.

A node refuses a bundle older than the one it runs. Old versions may be the ones with known
holes.
