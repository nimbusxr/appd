# ADR 34: What a request was given where it ran is kept by who was given it

Status: accepted

**In the context of** a request that ran at a store's node and is run again at the origin with
the clock readings and ids it was given there (ADR 27),
**facing** runs that are not the same: the origin runs a component the node could not (the
payment ledger), which asks for the time too,
**we decided for** keeping what a request was given by who was given it: a component its clock
readings and ids, a sequence its numbers (ADR 32), an operation on a record settled by merge its
answers (ADR 31); each in its own order,
**and neglected** one list in the order things were asked for (what was there: the ledger took
the order's timestamp, and everything after it was one off),
**to achieve** that what a component made at the node it makes again at the origin, whatever
else runs there,
**accepting** a larger header on a replayed request, and that two runs of one component that
differ between node and origin still differ,
**because** a replay that is only right when both runs take the same path is right by accident.

## Detail

`x-appd-inputs` carries, in base64, `{ "now": { "<scope/component>": [...] }, "uuid": { ... },
"sequence": { "<scope>/sequence:<name>": [...] }, "merged": { "<entity>#<method>": [{ "ok": ... }
| { "error": "..." }] } }`. It is covered by the node's signature on the request, and used only
when the node is one the operator enrolled for the request's scope.

Found by the first register sale made while cut off: the order came back from the origin with
the right number and the wrong time.
