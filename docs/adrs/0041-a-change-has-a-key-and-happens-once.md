# ADR 41: A change has a key, happens once, and is finished if it was begun

Status: accepted; that an application has one ledger for all of it is superseded by ADR 99, and that an answer is kept for
thirty days by ADR 104

**In the context of** processes, zones and regions that go away while they are answering,
**facing** that whoever hears no answer cannot know whether the change was made, and that asking
again may make it twice, and not asking may leave it half made,
**we decided for** a key on each change (`Idempotency-Key`): under it the application's ledger keeps
what the runs of the request were given (the time, ids, numbers) and what came of it, and each
record keeps, in one transaction with its state, what it answered to that request; a run that
died is followed by another that goes the same way and passes over what is done; a request
nobody asks for again is finished by the ledger,
**and neglected** a workflow language for components, a transaction over records, and leaving it to
each team,
**to achieve** that a team writes a checkout as plain steps and a customer is charged once, gets one
order, and never half of one,
**accepting** that every keyed change passes the one ledger of its application twice, that answers
are kept for thirty days, and that what could not be finished for a day becomes a claim for a
person,
**because** a retry that is safe is what makes every other failure in the system somebody's pause
and not somebody's loss.

## Detail

The rules are in `framework/core/src/once.rs`, what became of each change in `framework/host/src/changes.ts` (the ledger, in sixteen parts since ADR 99), what a record keeps in
`framework/host/src/shim.js.txt`. The shop's page and the app send keys and ask again by themselves; a
store's node gives a key to whatever it passes on, and sends it again under the same one if it
then had to run it itself.

Under one key with another body: 422. While a run is under way: 503 with `Retry-After`. What is
said to a scope's identity component is never kept (it holds PINs), and so is not finished either.

Every process of a cell killed eight times under 32 clients: 14,563 items confirmed, 14,563 in
the bag.
