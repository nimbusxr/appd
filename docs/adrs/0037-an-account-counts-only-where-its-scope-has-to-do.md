# ADR 37: An account counts only for components that have to do with its scope

Status: accepted

**In the context of** applications where any team may add a scope, with accounts of its own,
**facing** that an account id means something only beside the identity component that gave it
(another scope can hold the same id for someone else, or for anyone who asks),
**we decided for** the host telling a component who showed themselves only if their account is
of the component's own scope, or of a scope it is given a capability from,
**and neglected** leaving each component to compare scopes, and a list of trusted scopes in the
composition,
**to achieve** that a component which compares only ids is still right,
**accepting** that a store's own accounts count in that store too, so whoever configures those
is trusted not to give staff a customer's id,
**because** the composition already says who deals with whom, and a check every team has to
remember is one that some team forgets.

## Detail

`knows` in `framework/core/src/data.rs`. The router refuses a request made for someone it fails for, a
store's machine refuses their code as soon as it is read, and a component that asks
(`presented()`) is told that nobody is there. Two scopes have the same people when the same
identity component answers for both, so a scope that imports its login counts as the one it
imports it from.

Found by reading the returns component again before writing ADR 35: it compared the account's id
with the order's and nothing looked at where the account was from. An unrelated scope's login
could have vouched for a customer. Nothing in the example could have done it (ids there are
random or the operator's), and any team could have added something that did.
