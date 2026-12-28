# ADR 7: Conflicts are rejected

Status: accepted

**In the context of** two components claiming the same capability, route or entity kind in one
scope,
**facing** an edit that would give it a second owner,
**we decided for** refusing the whole edit, with both claimants named and nothing changed
**and neglected** priorities and last-writer-wins,
**to achieve** one owner for everything in a scope, known at the moment of the edit,
**accepting** that an operator has to settle the conflict before the edit is accepted; the one
exception is variants of one component ([ADR 16](0016-variant-is-a-sibling-fiber.md)),
**because** a rule that quietly picks a winner hides a mistake two teams have made between them.

## Detail

A capability, route or entity kind has one owner per scope. An edit that would give it a second
is refused whole, with both claimants named, and changes nothing. No priorities, no
last-writer-wins. The one exception is [ADR 16](0016-variant-is-a-sibling-fiber.md): variants of
one component hold its routes and entity kinds together.
