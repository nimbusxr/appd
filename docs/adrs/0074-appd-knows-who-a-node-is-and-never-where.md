# ADR 74: appd knows who a node is, and never where it is

Status: superseded by ADR 75. Superseded ADR 21.

**In the context of** drawing the line between what appd owns and what an application owns,
and of components that run on nodes besides the origin so that they go on working offline,
**facing** that appd had two words for where an application runs, `store` and `device`, fixed
in the engine and the core and written by every application: in a manifest (`runs`, and who
may hold a `copy` of a record or `begin` one), in a composition (`at:` on nearly every
component), at enrolment, and by each node when it asked. `store` was the example's word: a
clinic's exam-room tablet or a truck's gateway had to call itself a store. `device` did not
mean a device: a store's handheld was a `store`. The two words stood for one fact appd does
need, whether a node is the operator's or somebody's own, dressed up as a place, which appd
does not need at all. And the same thing was said twice: of Hartwell's 35 `at:` lines, 25
repeated what the component's team had already said,
**we decided for** no word for a place anywhere in appd, and three statements, each made once
by whoever knows it:

1. **A team says whether its component may be embedded, and how far.** In its manifest:
   `"embed": "enrolled"` (on nodes the operator enrolled) or `"embed": "any"` (on those, and
   on anybody's own). Left out, the component runs at the origin only. The same two words
   say who may hold a copy of a kind of record (`copy`: `enrolled`, `subject`, `owner`, `any`)
   and where one may begin (`begin`).
2. **A composition says nothing to have that, and a word to hold a component back**:
   `embed: false` (or `none`), or `embed: enrolled`. It cannot embed a component further than
   its team says (`UNEMBEDDABLE`); a word appd does not know is refused (`BAD_EMBED`). A
   component whose configuration names a secret is embedded on no node, and the view says
   that is why; asked for outright, it is refused (`SECRET_OFF_ORIGIN`, ADR 22).
3. **A node says what it is called, and appd works out who it is.** When it asks for what it
   should hold, a node says what it calls itself ("Hartwell for iOS 2.3", `says`) and, if it
   believes so, that the operator enrolled it. appd decides by proof alone: the operator
   enrolled the key that signed the request, for these scopes, or nobody did. An enrolled
   node holds its scopes' embedded components and everyone's records in them. A node nobody
   enrolled holds what is embedded on any node, and its person's own records. One that says
   it was enrolled and was not is refused (`NOT_ENROLLED`) and does not quietly run as
   somebody's own.

What a node is called and where it is are the application's: the name the operator enrols a
node under, the scopes it names, and what a node says of itself. "Store" is now a word in
Hartwell's files and nowhere in `framework/engine/`, `framework/core/`, `framework/host/` or `framework/edge/`.

**and neglected** a list of places an application declares (`embeds: { kiosk: … }`) with
components pointing at them, which keeps the place and moves it; neutral names for the same
two places, which keeps the question "where" that appd cannot answer and does not need to;
a switch in the composition to turn embedding on for each component, which is the 25 lines
again; and targeting one enrolled node apart from another by anything but its scopes,
**to achieve** an appd that an application which is not a shop can be written on without
borrowing a shop's words, one place for each statement, and a native app or a machine that
becomes a node by connecting and proving who it is, with no file knowing of it in advance,
**accepting** that a composition can no longer say "on people's own nodes and not on enrolled
ones" (an enrolled node is trusted with everything a person's own is, so nothing is lost but
the saving of a little code on a machine that has room), that what is embedded is now on
unless held back, so a team's `embed` reaches every application that installs its component,
and that every manifest and composition written with the old words has to be rewritten,
**because** the only thing appd ever did with `store` and `device` was decide what may be
copied to whom, and that is a question about who a node is.

## Detail

The rule: `framework/engine/src/desired.rs` (`HOLDERS`, `embedded`) and `framework/core/src/nodes.rs` (`place`,
`embedded`, `copied`). A node's side: `framework/edge/src/node.rs` (`Config::scopes`, `Config::says`).
Scenarios: `acceptance/features/appd/offline/embedding.feature`, `acceptance/features/appd/embeds/`.

- *Hartwell*: 35 `at:` lines became 5 `embed:` lines. Two components are held at the origin
  (shoppers' accounts, the assistance desk) and three to enrolled nodes (the staff shells and
  the POS's bag).
- *What changed for an enrolled node*: it now also holds what any node may. A machine
  enrolled for the shop's scope runs the shop's screens as well as its records.
- *The node still says its scopes when it starts* (`--scopes`), as the operator does when
  enrolling it. That is said twice, and is the next thing to take out: the origin's answer
  already carries the scopes it enrolled the node for.
- *The words left in the code that are an example's*: scope names in the core's unit tests,
  and two block tones and an icon in the iOS client. They decide nothing.
