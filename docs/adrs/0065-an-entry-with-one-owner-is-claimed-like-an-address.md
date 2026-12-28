# ADR 65: An entry that has one owner is claimed in the manifest, and a second claimant is refused as a second claimant of an address is

Status: accepted

**In the context of** components that put entries in another component's table (ADR 5), where
some entries are a name others build on: a page of a board, a screen of a shell, a queue of a
dispatcher,
**facing** that every entry was its registrant's own, so two components could both register
"product" and neither was its owner; and that an owner decided while components activate would
be whoever came first, which the engine promises never matters (two histories that reach the same composition are the same application),
**we decided for** an operation that its provider marks `exclusive`: an entry of it has one
owner for each id, and the owner says so in its manifest (`claims`: capability, operation,
ids). The claim is a key the component holds, like a route. A composition in which two
components claim the same one is refused whole, before anything runs, with both named.
Registering such an entry without the claim fails the activation and says what to write
**and neglected** first come first served, a winner picked by name, and counting a contested
entry as absent for both,
**to achieve** names with an owner that can be read without running any code, and the same
answer whatever order components arrive in,
**accepting** that the id is written twice, once in the manifest and once where it is
registered, and that an id cannot be worked out at run time,
**because** an exclusive name is the same thing as an exclusive address, and the rule for
those already exists and is already proven (ADR 7).

## Detail

Types: `Operation::exclusive`, `Manifest::claims`, `Kind::Claim` (`framework/engine/src/types.rs`).
Rules: `describe` and `register` (`framework/engine/src/calculus.rs`), `validate`
(`framework/engine/src/desired.rs`). Tests: `framework/engine/tests/wiring.rs`, and the property tests, whose
random compositions now hold claims. Scenarios: `acceptance/features/appd/wiring/`.

- *The key.* `{realm}/cap:{capability}#{operation}:{id}`, in the realm the capability is
  resolved in: a scope that imports a shell claims entries of that shell, and conflicts with a
  claimant in the shell's own scope.
- *Variants share it.* The variants of one component hold the same claim, as they share a
  route, and each registers the entry for its own audience.
- *Confinement holds.* A component claims entries only of a capability it requires or
  provides; anything else is a bad manifest.
- *A claim is not a registration.* A component that claims an id and never registers it owns
  a name with nothing behind it. The wiring says so (`registered: false`).
- *The provider's hook still decides.* A claimed entry is checked by the provider like any
  other, and a refusal fails the activation.
