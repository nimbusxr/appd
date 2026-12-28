# ADR 9: Lifecycle policy is "drain", driven by business obligations

Status: accepted

**In the context of** removing a component while work it took on is unfinished, such as a paid
pickup order,
**facing** a removal that would strand that work,
**we decided for** a drain driven by obligations the component declares: it calls `hold(id)` and
`release(id)` around such work, and if removed while any is held it stops offering at once,
keeps serving, keeps its providers, and leaves when the last is released
**and neglected** removing it at once whatever is unfinished, and draining on a replacement as
well,
**to achieve** paid work that is finished while nothing new is taken on,
**accepting** that a component whose obligation is never released stays until it is forced out,
which abandons the obligations and reports them,
**because** only the component knows what it still owes, and an obligation belongs to the entry,
so it carries over to a replacement.

## Detail

A component declares `drain: true` and calls `hold(id)` / `release(id)` around work that must be
allowed to finish (a paid pickup order). If it is removed, or loses a requirement, while
obligations are held, it stops offering at once and keeps serving; the providers it depends on
are kept installed for it. It leaves when the last obligation is released. `?force=true`
abandons the obligations and reports them. Only terminal departures drain: a replacement does
not, because obligations belong to the entry and carry over.
