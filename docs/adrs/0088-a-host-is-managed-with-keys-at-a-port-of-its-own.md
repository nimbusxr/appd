# ADR 88: A host is managed with keys, at a port of its own

Status: accepted; an operator's key is added and taken away while the host runs: [ADR 160](0160-who-manages-what-a-component-is-given-and-what-a-server-holds-change-while-it-runs.md)

**In the context of** the management API, which releases components, gives them secrets, enrols devices
and lets one application steer another,
**facing** that nothing guarded it: it was on the port where people use the applications, and the token
meant for it was never set,
**we decided for** a port of its own, where every request is signed (RFC 9421, Ed25519) with a key the
host was told of: an operator's, which the host is started with, may do anything; a team's, which an
application trusts (ADR 28), releases that team's own components and reaches no further,
**and neglected** a password or a token that stays the same (whoever reads it once has it for good),
sign-in with accounts and roles (appd would know people, ADR 75: whoever wants that puts it in front,
and signs), certificates for each client (they end where the load balancer ends TLS, so the host would
have to believe a header), and leaving it to the network (one hole in it and everything is open),
**to achieve** that nobody manages a host who was not given that, that teams release without asking
anybody and cannot break each other's work, and that it is known afterwards who asked for what,
**accepting** that whoever manages a host needs a tool that signs, that a stolen key is good until it is
taken off the list, and that a signature is not bound to one host by name,
**because** the keys were there already: a team signs what it builds, and an operator signs whom an
application trusts.

## Detail

- **Two doors.** Port 8787 is where the applications are, and answers 404 at `/_admin`. The management API
  is on 8786 (`Management` in `framework/host/src/manage.ts`), for the operator's own network: a load balancer that
  is open to the world has no way to it. An edge server has none at all.
- **No key, no management.** A host started without `APPD_OPERATORS` (`<name>=<public key>`, with commas
  between them) refuses everything. `appd serve` makes a key for this machine the first time,
  `.appd/operator.json` where it was started (ADR 113), readable by its owner alone.
- **What a signature covers:** the method, the address with its query, and the digest of the body. It is
  good for a minute, and whatever is not only a look has a nonce, which is taken in the same write that
  notes the request: a request somebody overheard and sends again was asked already.
- **What cannot sign** carries a token that a key made: a JWT signed with it, good for an hour at most, and
  if so said only for looking, or only for one application (`appd token --minutes 10 --look-only`).
- **What a team may do** (`may_not`, `may_not_publish` and `not_theirs` in `framework/core/src/manage.rs`):
  publish what it signed, under a name that is new or its own; install, replace, offer, promote and remove
  components that it signed; and look at the applications that trust it. A change is judged by what became
  of the component, in one step with the change, and is taken back if it was not the team's. It says
  nothing of what must hold for a component, where it is embedded, what it may take of the machine
  (ADR 89), or which secrets and systems outside it is given: those stay as the operator said, and so a
  component of which an operator said such a thing is not the team's to remove either. Nor does a team
  remove one by force: that abandons what the component still owes, and is for an operator to say.
  Of the claims it sees those that its own component refused or broke down over, without who asked for
  what, and has them carried out again (ADR 127, `not_their_claim`). Settling one is an operator's.
- **Nor does a component give what nobody gave it.** One that installs others hands each a configuration while it starts. Since 28 December 2026 that is held
  to what its own says at that time, by the same comparison as a team's change (`beyond` in `manage.rs`): it may name the secrets that this one names, and the
  systems outside exactly as they are said there. With anything more the component does not start. What one of these needs besides, an operator installs in the composition.
  Which one it installs is up to it: any that was published and that the application trusts, also another team's, for a bundle of several teams' components is something people make on purpose, and it reaches nothing by that.
- **What a team may do that is worth knowing:** its component may answer a condition nobody answered yet.
  Where somebody does, a second answer is refused, whoever asks.
- **What was asked is on record** (`framework/host/src/asked.ts`, `appd asked`): when, whose key, what, and what came
  of it, refusals too; written before it is done. Never a configuration or a secret. The latest ten
  thousand for each application, and none younger than an hour is dropped. Requests by nobody are only on
  the process's output, or anybody could fill the record.
- **A key for each deployment.** A signature names the address that was asked, but a host does not know
  under which names it is reached. Two hosts that were told of the same key would each take a request
  meant for the other.
- **Taking a key away.** An operator's: `appd operator remove` (ADR 160). A team's: a new trust document.
