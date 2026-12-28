# ADR 31: A record settled by merge says how each key merges, and the host does the merging

Status: accepted

**In the context of** a kind of record that several nodes write while they cannot reach each
other or the origin (a stock count),
**facing** the question of who supplies the merge, and how anyone knows it gives the same answer
whatever order copies arrive in,
**we decided for** a declaration in the manifest, for each key of the entity's state, of one of
six ways two copies of it come together (`counter`, `fields`, `last`, `most`, `least`, `union`),
implemented once in the host's core. The component is unchanged: it reads and writes its state
as before, and after each operation the host reads what it left as that node's writes,
**and neglected** a merge function supplied by each component and checked when its artifact is
published (ADR 29 first proposed this), and operation-based merging that would have the
component describe each change,
**to achieve** merges that are commutative, associative and idempotent by construction, shown so
by property tests of one implementation, with nothing for a component's team to get wrong but
the choice of policy,
**accepting** that only records whose keys fit one of six shapes can be settled by merge, that a
merge cannot refuse (two nodes that cannot reach each other can both sell the last one), and
that what a request did to such a record at a node is not undone if the origin later refuses
the request,
**because** a merge that is wrong corrupts data silently and for good, and a team's own merge
checked against generated states is still only as good as the generator.

## Detail

`"merge": { "onHand": "counter", "reservations": "fields" }` on an entity kind. `"*"` is every
key not named; without it, `last`. The engine refuses a policy it does not know, a merge on a
kind nobody may hold a copy of, and variants of one component that disagree on whether a kind
they share is settled by merge: never both for one kind.

Beside the state the host keeps a record of who wrote what (`framework/core/src/merge.rs`, `Doc`): for a
counter, what each node added and took away; for fields and last-writer values, a clock reading
and the writer. `absorb` reads the difference between that record and the state a component
left as writes by this node. `join` brings two records together. `view` is the state a record
reads as. The property tests generate records as several nodes might hold them and check that
joining is commutative, associative and idempotent, and that a write is what is read back.

Who takes part: the origin, and nodes the operator enrolled for the entity's scope (a store's
machines). A device does not: it holds a plain copy, and what it writes is a request, as before.
A node takes another's copy only if the origin's signed bundle lists that node as enrolled for
the scope, and never takes anyone's word for what it wrote itself.

A request that writes such a record at a store's node is still sent to the origin later, for
everything else it did. There, what the record answered at the node is one of the request's
recorded inputs (ADR 34): the record is not written a second time, and the node's own copy
carries the write. Where the origin's run asks the record something the node's run did not
(putting stock back after a payment the origin refuses), that is done at the origin as the
origin's own write.

Exchange is whole records, not differences: a record is a few hundred bytes. A store with
hundreds of thousands of products would need differences, and tombstones of removed fields are
never collected.
