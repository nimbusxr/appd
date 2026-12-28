# ADR 19: Place is part of what a request is, not of what is installed

Status: accepted

**In the context of** a shopper's phone inside a store,
**facing** a paper that composes over space by scope, and a phone that is in no scope,
**we decided for** place as part of a request: a client may say where it is, the shell passes
that to each panel's rendering, and a component decides whether it has anything to say there
**and neglected** installing something for each device, moving a device into the store's scope,
and teaching the engine about places,
**to achieve** an application whose structure is the same wherever the shopper stands, so
history independence and equivalence are untouched,
**accepting** that the place is the client's own claim,
**because** it is the smallest thing that could work.

## Detail

The paper composes over space by scope: a component is installed where it applies. A shopper's
phone is in no scope. So the smallest thing that could work was chosen: a client may say where
it is (`lat`, `lng` on the request for a screen), the shell passes that to each panel's
rendering, and a component decides whether it has anything to say there. The store experience
team's `store-guide` knows its store's place on the earth and its floor, and answers inside it.
Nothing in the engine knows about places, and the structure of the application is the same
wherever the shopper stands, so history independence and equivalence are untouched. What this
costs is in the [limitations](../limitations.md): the place is the client's own claim.
