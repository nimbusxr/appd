# ADR 21: Where a component runs besides the origin needs both its team and the operator to say so

Status: superseded by ADR 74

**In the context of** components that may now run on a store's machine or a person's device,
**facing** a team that knows whether its code is safe to hand out, and an operator who knows
where it is needed,
**we decided for** two statements that must agree: the manifest's `runs` (where the component
may run at all) and the composition entry's `at` (where it does), with the origin always
included,
**and neglected** placement decided by the operator alone, by the team alone, or inferred from
what a device asks for,
**to achieve** that nothing leaves the origin by accident, and that moving a component is a
change to the composition like any other,
**accepting** one more thing to keep in step between a manifest and a composition,
**because** handing code and data to a machine you do not control is the one decision here that
cannot be taken back.

## Detail

The engine refuses a placement the manifest does not allow (`UNPLACEABLE`), a place it does not
know (`BAD_PLACE`), and any placement of a component whose configuration names a secret
(`SECRET_OFF_ORIGIN`, ADR 22). A variant inherits its entry's placement, and every variant's
manifest must allow it.

Placement is not part of a component's signature in the engine: changing where a component runs
restarts nothing. It appears in the published composition (`at` on each episode), which is what
a node reads.

A component that a component installs itself (a nested child) runs at the origin only. Nothing
in the paper needs otherwise yet.

A manifest can also say what a node should read ahead (`warm`: paths of its own routes), which
stored kinds may be copied away from the origin and to whom (`copy`, ADR 25), which may begin
away from it (`begin`, ADR 27), and what a route does when the origin cannot be reached
(`offline: queue` or `never`).
