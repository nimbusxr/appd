# ADR 26: Who someone is offline is believed for now and decided again by the origin; what it refuses is kept as a claim

Status: accepted

**In the context of** people who sign in and act while a node cannot reach the origin,
**facing** the choice between refusing them (the store stops trading) and believing the node (a
stolen device speaks for anyone),
**we decided for** letting a node identify people for now, by the origin's signed grant for a
session it has seen or by the scope's identity component where that is placed on the node, and
having the origin decide again when each request is sent: applied as that person if they are
signed in then, held if not,
**and neglected** no offline identity at all, and accepting the node's word at the origin,
**to achieve** a store that goes on working, and an origin where nothing done offline persists
unless the person could really have done it,
**accepting** that something may already have happened in the world on the strength of a request
the origin later refuses,
**because** that is the position the project's owner set out: offline sign-in is fine if
everything is re-evaluated on return, and if the person cannot sign in none of it persists.

## Detail

A grant is the origin's signed statement that a session is a subject, for one node, for twelve
hours. It comes with the answer to the first thing somebody asks through the node: they wait for
no other question, and are known there from then on. Offline, a node uses a grant it holds, else
the identity component if the composition places it on the node (a store's staff accounts), else
the person is nobody.

At the origin, a request sent later is run only as whoever its session identifies there and
then. Where that is not who the node says made it, the request is held. A request a component
refuses is refused. One that the component breaks down over, eight times, has failed (ADR 118). All
are claims: kept in the application's ledger with who, what, when and
why, listed at `/_admin/apps/{app}/claims`, never dropped, and settled by a person. A held claim
is tried again each time the node returns, until it applies or is settled. Whoever looks after the application
can have any of them carried out again (ADR 127).

What is said to a scope's identity component (a badge and a PIN) is not kept in the ledger or
shown in a node's outbox, nor is the session it answered with.

Several people may use one device, so an app is told only what the person did who is signed in to it, in that scope:
`GET /{app}/{scope}/_changes`, with their session, as for anything else. It says of each change the key it was sent with, its
address, what became of it, and the origin's answer once there is one. What was sent is left out: whoever sent it knows. Whose a change is goes by the
rule above, so what was done with nobody signed in is for whoever is not signed in either. The whole outbox, at
`/_edge/nodes/{node}/outbox`, is for whoever looks after the device, with a program there. No page and no app is given it. How many
changes wait is in the node's status, for all: that says nothing of anybody.
