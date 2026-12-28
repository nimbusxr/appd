# ADR 128: A refusal says all it said through every component on its way

Status: accepted, changes ADR 117

**In the context of** a form of one team that asks a component of another team, whose rule it is what may be in it,
**facing** that a refusal could say which part of a request was wrong, and why (ADR 117), but only to whoever asked that component's own route: from one component to another its words and its status went over, and nothing else, so the form could not show
anything at the field,
**we decided for** a refusal that keeps `fields` and `why` until somebody is told, however many components hand it on, and for one call that says of a part how the request in between names it,
**and neglected** that each component puts the rest on again by hand, a refusal as an ordinary answer that whoever asked has to look into, and error objects that keep their properties from one of workerd's parts to the next,
**to achieve** that a rule and what it says of a mistake are written down once, by the team whose rule it is,
**accepting** that a name in a refusal is the one that whoever refused has for it, and is wrong for the person if the component in between has another one and does not say so,
**because** the component in between has nothing to add: whoever refused knows the rule, and the app knows its fields.

## Detail

```rust
let loan = call("lending", "extend", json!([id, until]))?;                          // hands on all that it was refused with
let loan = call("lending", "extend", json!([id, until])).rename("due", "until")?;   // this request calls it "until"
```

In Go it is `appd.Rename(err, "due", "until")`, in Kotlin `rename("due" to "until") { call(...) }`. What is inside a part goes along: with "reader" as "borrower", "reader.email" is "borrower.email".

- **What a component is told** is `{ "error": { "message": "[422] Not for so long", "fields": { "days": "Thirty at most" }, "why": "too-long" } }`. The message is what it always was. The two others are there if the refusal has them.
- **A component that was built before** reads the message only. It hears the words and the status, exactly as until now, and that is what it hands on. So where one stands between two others, `fields` and `why` end there, until its team builds it with a newer
  SDK. What it says itself of a mistake arrives as before.
- **An instance or a device from before this**, with a component that was built after it, tells the words and the status only, also where a person asked that component's own route: the SDK leaves the answer to the host now. So hosts, and apps with a node in
  them, get this first.
- **On its way** a refusal is one text, `[422] Not for so long`, as it was: through processes, records, what is kept of a change for whoever sends it again, and what is remembered for those who only look (ADR 106). What more it says is in that text too, behind
  a character that is taken out of everybody's words. So what is remembered is another as soon as one of the reasons is. It is taken apart where somebody is told, and logs and all the host's rules go by the words alone.
- **No more goes over than a person is told anyway.** Only a refusal has these two (400 to 499): what broke, or cannot be reached, says its words. Reasons are texts, and anything else is left out. It is the same from one scope to another.
  What a system outside the application answers is still its words and its status, even if that is an application of appd's.
- **A refusal is at most 64 KB**, with its words. One that is more is a fault of its component (`502`, "it refused with more than 64 KB"): it would be kept in a record, and with the change.

`framework/core/src/refusals.rs` for a node and for whoever asked a route, `refused` and `told` in `framework/host/src/shim.js.txt` for a component in workerd.

### What was neglected

- **By hand.** `call(...).at("days", "Thirty at most")` puts the other team's rule into this component, and nobody notices when the rule is another.
- **Errors that keep their properties.** An error has to get through more than workerd: a device's program, the store of a record, the list of kept changes. A text gets through all of them already.
- **To hand on only what somebody asked for.** Then every component on the way would have to do something for a person to see what is wrong, and the one that forgot is found by whoever fills in the form.

**How we know.** `framework/host/refusals.test.mjs` has one side of it read what the other wrote. `framework/host/remembered.test.mjs` draws refusals by lot, and compares what is said again with what would be said now. `sdk/conformance` compares Rust, Go and Kotlin.
`acceptance/features/appd/refusals`, with the test component `lender`, shows it at the origin and on a device that is cut off. A desk that was built with the SDK from before was put in between by hand, on both: the words and the status arrived, and nothing else.
