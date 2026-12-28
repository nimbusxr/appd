# ADR 137: A component may ask itself

Status: accepted, adds to ADR 106

**In the context of** a component that puts together what many others answer, as the shell does with the panels of a screen,
**facing** that what it says is remembered as a whole (ADR 106). Where one panel of six had changed, the shell read all six once more, looked up every way in them and worked out a version for each,
**we decided for** a call with which a component asks another of its own entrypoints, `own("Panel", "finished", …)`: itself and nobody else, in the version that is asking. It is run and remembered as every other call is. The shell asks itself for each panel, and hands on unread what it wrote itself,
**and neglected** a capability that the component provides and uses itself: whoever may use the shell could then ask it for what other teams show to the person who is looking, which nobody can today. An entrypoint is reached by the component alone. We also neglected that the shell keeps finished panels in its memory (ADR 106 finds
out what goes by something it kept, and always runs it from then on), and that the host does this work for it (it would have to know what a screen is),
**to achieve** that after a change only what changed is put together again: a first page of five panels takes 1.7 ms in place of 1.9, a list of three 1.6 in place of 1.9, and a checkout, where nearly every panel is new, as long as before (medians of 120 requests, all versions in the same rounds, one thread on a Mac),
**accepting** that a component runs once more for each part that is new, that on a building's server and in a page, where nothing is remembered, it does so every time (as in an app on a phone until ADR 138: 2 to 5 ms of about 40 more for a page), and that a node with an older core does not know the call,
**because** a part that is asked for by itself is already remembered by itself. workerd has the same as `ctx.exports`: a Worker's own entrypoints, without anybody having bound them.

## Detail

- **Whom it reaches** is decided in the core (`own` in `framework/core/src/context.rs`): the very component that asks. Where it is split, whoever has one side stays on it, and a request that was begun in the other one stays there. One that was replaced finishes with itself what it began, for as long as it is given.
- **What it is asked for** is what any call is asked for: by the same person, with the same conditions, and within the same record. So a record that asks its own component, which asks the record, has come back to itself and is refused (ADR 119).
- **It names an entrypoint, and no capability**, since a capability is what others may ask for too.
- **What is handed on unread.** In Rust a field of the type `Unread` is not looked at, and `respond_with` writes it as it came; Go has `json.RawMessage` and Kotlin `unread` for it. A component may do that with what it wrote itself, and where whoever gets it looks at all of it. The shell is the last one before people: what another component answered it always reads
  first, since a link or a button that leads nowhere is taken out there, and nobody gets one past it. So it hands on unread only what it asked itself for.
- **When to use it.** For a component that puts much together of which little changes at a time. For a single answer it is one more run and saves nothing.
- **Where it is shown**: `acceptance/features/appd/remembered/itself.feature`, at the origin, on a device and on a building's server, both with no connection.
