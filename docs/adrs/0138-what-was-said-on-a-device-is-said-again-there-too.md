# ADR 138: What was said in an app on a phone is said again there too, to one person

Status: accepted, adds to ADR 106

**In the context of** an app that carries components (ADR 55) and works out its pages by itself while it has no connection,
**facing** that these pages are drawn by components now (ADR 129), which is more to work out, that a phone interprets them, and that a page somebody comes back to was therefore worked
out as a whole each time: 43 ms for a shop's first page, where it had been 25,
**we decided for** the origin's rule, in such an app too: what a component asked on the way to its answer is asked again, and if all of it is answered the same, so is what the component said.
It is kept in memory only, 8 MB at most, for one person. As soon as somebody else looks, or they sign out, or the system wants memory back, all of it goes,
**and neglected** keeping answers for a fixed time, keeping them on the device's disk for the next start, keeping those of several people side by side, and doing it wherever a node
runs: on a computer, in a page and on a building's server as well,
**to achieve** the same page in 13 ms, and lists and a bag in 5, with nothing in any component changed,
**accepting** 8 MB of a phone's memory (all 26 pages of the shop take 3.5), that whatever somebody opens for the first time after a start gains nothing, and a second piece of code for one rule,
**because** the reason why it holds is the same as at the origin: a component can go by nothing but what it is asked and told.

## Detail

- **The rule is ADR 106's**, with what it never remembers and how it finds out one that goes by something else. `framework/edge/src/remembered.rs` has it for a node, `framework/host/src/remembered.ts` for the origin. They are two because one is
  in Rust and waits, and the other is in JavaScript and does several things at once. Which questions make an answer one that is never said again is one list of cases, `framework/core/tests/looks.json`, and the tests of both go through it.
- **What is looked up each time**, as before: which version runs, who is asking, which conditions hold (ADR 75), and what a record holds. So a condition that does not hold any more is noticed with the next request, and so is a
  record that came from the origin or was let go of.
- **Whose it is.** A device is one person's as a rule, and one that the operator enrolled goes from hand to hand. A node has room for one of them: `whose` empties it for the next. What a page was still being worked out for when somebody signed out is given to whoever had asked, and not kept.
- **When memory is short** the library is told by the class or the lines that start it, in every kind of app: `appd_edge_forget` (`framework/edge/src/ffi.rs`). An iPhone asks with a memory warning. Android asks when the app is in the background and may be ended, and,
  in some versions, while it runs. That an app is merely out of sight is no reason: whoever comes back in a moment finds all of it as quick as it was.
- **Another release** of the application has nothing remembered: it is part of what runs, and goes with it.
- **Where it is not.** It is off unless whoever starts the library asks for it (`"remembers": true`), as the SDKs for phones do. `appd-edge`, the program on a computer, does not: several people use such a computer one after the other, and
  nobody has measured what it would save there. A building's server is asked by many people at once, and would do little else than forget. In a page nobody has measured it either.
- **What a node holds** is in its status, where it remembers: `"remembers": { "bytes": …, "answers": … }`.

One page, in milliseconds, with no connection, on a Mac that interprets as a phone does. "Before" is the shop as it was drawn before ADR 129:

| | before | drawn by components | and remembered |
|---|---|---|---|
| first page | 24.6 | 42.7 | 13.0 |
| list of everything | 19.4 | 36.7 | 5.1 |
| one department | 15.2 | 23.2 | 4.9 |
| bag | 24.7 | 32.2 | 5.0 |

**How we know.** The tests in `remembered.rs` make up applications whose components, records and people are drawn by lot, with a memory that is sometimes far too small, and compare each answer with what the same component says when nothing is remembered: 20,000 applications,
none different. Then the shop on a device whose connection came and went by lot, while people signed in and out, bags changed and memory was asked back: 1,510 pages were compared with what the same device says once it has forgotten everything, and none was different.
`acceptance/features/appd/remembered/device.feature` shows it from outside.
