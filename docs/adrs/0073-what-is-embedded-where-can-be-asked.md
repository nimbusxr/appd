# ADR 73: What is embedded where can be asked

Status: accepted

**In the context of** an application that runs at the origin and, in part, on nodes: machines
the operator enrolled, and people's own devices with the application's app on them (ADRs 20
to 34, 74),
**facing** that where it runs was said in several places and shown in none. A team says
whether its component may be embedded and who may hold a copy of each kind of record, the
composition may hold a component back, the operator says which scopes an enrolled node holds,
and a node is whatever it can prove. Nothing put those together. No command listed the nodes
that were enrolled or the ones that had asked. That a component embedded on a node needed one
that was not there was found out by a 503 once the node was cut off: a machine enrolled for a
store's scope and not for the scope the store takes its prices from sells nothing alone, and
nothing said so,
**we decided for** one question an operator can ask, `GET /_admin/apps/{app}/embeds` and
`appd embeds <app> [components | enrolled | own | <node>]`, answered from what is already
decided:

1. **How far each component is embedded**: on any node, on enrolled nodes only, or on none,
   and why no further. Its team does not say it may be, or says enrolled nodes only; the
   composition holds it back; its configuration names a secret.
2. **The nodes that are known.** Every node the operator enrolled, with its scopes, what it
   calls itself, when it last asked for what it should hold, and which composition it said it
   had. For people's own nodes, which are nobody's to enrol or to list: how many asked in the
   last thirty days and in the last hour, when the last one did, and how many have the
   composition that is published, counted by what they call themselves ("Hartwell for iOS
   2.3").
3. **What a node holds.** For a node nobody enrolled, and for each set of scopes a node was
   enrolled for (for every scope, where none is enrolled): every component, whether it runs
   there, and if not why; the one reason more is that the node does not hold its scope.
4. **What such a node cannot do while it is cut off.** How many of the application's
   addresses it answers by itself, keeps to send later (`offline: queue`), and refuses. What
   a component that runs there goes without: a capability whose provider does not run
   there, a kind of record no copy of which is given to such a node. And what a component
   that does not run there put on one that does and has to answer for itself (a panel, a
   tool): it is left out. What it only said (a screen's address) is in the composition every
   node has, and stays.

The answer is the core's (`framework/core/src/nodes.rs`, `holding`), from the published composition,
by the same two rules a node is served by: `embedded` and `copied`. How far a component is
embedded, what its team said and why the two differ travel with it in the published
composition (`embed`, `may`, `held`).

A node is noted as having asked when it asks for its bundle and signed the request, which
every node does. One that says nothing new is written down at most once a minute. The ones
nobody enrolled are bounded: thirty days, and the latest five thousand.

**and neglected** checking at composition time and refusing an embedding that leaves a
component without something (what a component does when a call is refused as offline is its
own to decide: the shell leaves a panel out, the POS goes on with cash), listing people's own
nodes one by one, and keeping a list of nodes in the composition,
**to achieve** that "what can this application be embedded into, and what happens there when
the line is down" has an answer before the line is down, and that the answer cannot disagree
with what a node is given, because both are computed by the same code,
**accepting** one small write at the origin when a node asks (bounded as above), and that the
view says what cannot work and not what will be asked of a node, so it lists more than
anybody may meet,
**because** the user asked "what can Hartwell embed into, and how would I find that answer?"
and there was nowhere to look.

## Detail

Scenarios, against a noticeboard and a help desk and not a shop: `acceptance/features/appd/embeds/`.
The test components that may be embedded: `roaming-board`, `roaming-pinner` and `roaming-steps`.

- *What Hartwell's own answer showed*, the first time it was asked: a machine enrolled for
  `store-001` alone runs 21 of the store's 22 components and goes without 25 things, every
  price and every order among them; enrolled for `ecommerce` too it runs 33 of the
  application's 43 and goes without 6.
- *A node's own account of itself* (`GET /_edge/nodes/{node}` on the edge host) lists the
  components it runs. The two agree: the same rule decides both.
