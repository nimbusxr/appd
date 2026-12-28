# ADR 29: Tree and mesh are both allowed, chosen for each kind of record

Status: accepted

**In the context of** stores and devices that may be cut off from the origin and still within
reach of each other,
**facing** two ways for writes made apart to come together: one authority that runs them again
(a tree), or a merge that gives the same answer in any order (a mesh),
**we decided for** allowing both and choosing per kind of stored record: authority by default,
merge where a team declares it (ADR 31); never both for one kind; and, apart from records,
letting any node carry another's waiting requests to the origin (ADR 33),
**and neglected** a mesh for everything (most business rules are not merges), and a tree for
everything (a counter does not need an authority),
**to achieve** edge systems that keep operating together when the origin is gone, where the data
allows it,
**accepting** two models of consistency in one application, which every team that declares a
merge has to understand,
**because** the project's owner asked for both, and for a mix where it matters.

## Detail

A node is always under the origin (the tree). A node that is told of `peers` is also part of a
mesh. Nothing else distinguishes them: one application can have store machines that reach each
other, phones that reach a store machine, and nodes that reach nobody but the origin.

What the mesh carries is two things, decided separately:

- Records settled by merge, between nodes the operator enrolled for the same scope (ADR 31).
- Requests waiting to be sent, sealed for the origin, by any node for any other (ADR 33).

Everything else stays as it was: a request made at a node is a request, run again at the
origin, which is the authority for every kind that does not declare a merge (ADR 24).

In the reference application the store's stock count is settled by merge and nothing else is.
Two machines of one store, both cut off, sell and receive against the same shelf and agree as
soon as they meet; the origin agrees when either reaches it. An order's number is the
counter-example ADR 27 named, and is solved another way: by leasing (ADR 32).

What this record first proposed and was not built as proposed: a merge function supplied by the
component and checked at publish time. The merge is the host's (ADR 31).
