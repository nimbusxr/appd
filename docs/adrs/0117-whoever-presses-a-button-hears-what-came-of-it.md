# ADR 117: Whoever presses a button hears what came of it, and an SDK keeps nothing that a UI library keeps itself

Status: accepted, changes ADR 84; what waits goes out together since ADR 141

**In the context of** screens that appd components decide on, and that an app draws with any UI library it likes,
**facing** that three quick taps could arrive as 1, 3, 2, that a button never learned what had come of it (there was one message for the whole screen, and
none at the field that was wrong), and that the SDKs held what every UI library holds itself: the text people type, and the way back,
**we decided for** an action that can be pressed and that answers whoever pressed it: `done`, `refused`, `kept` or `unreachable`; for one press after another in the
whole app; for refusals that name the parts of a request that are wrong; and for an object for each screen, which an app shows where it likes
**and neglected** presses side by side that are put in order where they arrive, the state of a form in the SDK with a binding for each UI library, and types that
whatever is pressed has to be described with,
**to achieve** that an app is written the way its UI library is documented, and that what went wrong is said where it went wrong,
**accepting** that a press waits until the one before it has an answer, however long that takes, unless its component says that nobody has to (`aside`) (since ADR 141 all that waits goes out in one request, so that is two answers as a rule),
**because** only a component knows what a change means and what is wrong with it, only a UI library knows how people type and go back on its platform, and all that
is left between the two is to carry one to the other.

## Detail

```tsx
const { what, fields } = await lend.press({ book, reader });      // web; Swift and Kotlin have the same names
```

### What came of it

| | |
|---|---|
| `done` | with the answer, the component's words for it, where it leads, and the new screen in the same update |
| `refused` | with the reason in words, as one word (`why`) if the component gave one, and by input (`fields`) |
| `kept` | this device has it until there is a connection. `change.settled` says later what became of it |
| `unreachable` | nobody answered for a minute, so nobody knows whether it was done. Pressed again it is still that one change |

- **What was pressed is written down, with its key, before it is sent.** So it is one change also for somebody who closed the app in between and presses again. Any answer
  ends the key, one that says something broke too: the origin says the same again to the same key, and nobody could ever press that button with success. One is written down for each path: with something else asked
  for there since, it is another change.
- **It is for whoever pressed it, and nobody else.** Where somebody else has signed in before the answer comes, they are told nothing of it and led nowhere, and whoever waits for it hears `unreachable`.
  From the moment they are signed in, nothing of whoever was there before is on the page: screens, titles, what was said, typed and chosen, how many wait at a way in. The change itself still goes out, as whoever made it.
  A button that was drawn for them does nothing any more, also where a finger is on it still or a page has not taken it away.
- **A button is a value** of what the component said and of what is known of it (`sending`, `underway`, `outcome`): another one when something of it changes, and otherwise
  the same, so a UI library that compares draws only what is new.
- **Whoever waits is told so.** A button is fainter from the press until there is an answer, also where its component says nothing of `sending`. Three seconds after the press the app is told `waiting`, once,
  however many wait and however often it was tried in between, and shows its own words for that until there is an answer. A device that knows of no connection says that in its place, and nothing is said of what is done `aside`.

### One after another

`Presses` in `sdk/web/src/press.ts`. The next is sent when the one before has an answer (all that wait by then in one request: ADR 141). Only the last of those that wait asks for the new screen, in the same answer. Pressed twice in a row, it is one change. With something
else pressed at the same path in between it is not: small, large and small again has to end with small, with no connection too.

Measured in a browser, with a button that adds a letter and is pressed ten times, once every 100 ms:

| An answer takes | Before: in order | The last letter is there after | Now: in order | The last letter is there after |
|---|---|---|---|---|
| no time to speak of | 4 of 5 times | 41 ms | 5 of 5 times | 9 ms |
| 60 ms | 4 of 5 times | 66 ms | 5 of 5 times | 66 ms |
| 150 ms | 5 of 5 times | 157 ms | 5 of 5 times | 646 ms |

One tap takes as long as it did. So nobody waits longer as long as an answer is there before the next tap. Where it is not, each tap adds the difference.

**What was left out at first:** to send what waits together, in one request. It is in ADR 141, with what the last row takes since.

**What the screen costs.** After a press every panel of the screen is run again, whichever of them it was for. In the iPhone simulator, with the components on the device, a calculator of three panels takes 1.5 ms for the press and 8 to 10 ms for its screen. Of
sixteen presses at once only the last asks for the screen: all are done in 32 ms. That is less than one or two frames for each tap, so it stays as it is. (Two runs. A phone itself was not measured, and no screen with many panels.)

A button that takes ten seconds would hold up all that is pressed after it. Its component can say `"aside": true`: it waits for its turn, and nobody waits for it. What is pressed after it may then
happen before it, so it is for what nothing on the screens rests on, and it is the component's to say. Where the route can answer at once and go on working behind it, that is better.

What only looks (`"method": "GET"`: more rows of a long list, what fits a word) waits for nobody and nobody for it. No screen is asked for again after it, and it is given up when the person leaves.

### What is wrong, and where

`refuse(422, "That does not work").at("due", "Not before today").why("too-soon")`, in Rust, Go and Kotlin. The names are parts of the request, for a component knows of no inputs. The SDK knows which input
filled which part. It goes with every refusal (400 to 499), also through the components that hand it on (ADR 128).

### What an SDK no longer has

The text that people type, and choices: a view has them, and hands them over with the press. `go`, `back` and the path: that is the browser's history, a `NavigationStack`, a list. A place is a text that can be opened
and compared, and that nobody takes apart. The same place is the same object, and what it had is on it at once when somebody goes back: the last forty screens are kept, and none for whoever signs in or out.

### Plain types

What is pressed takes any object, and what is drawn is JSON. A type that somebody made from a schema fits as it is. An SDK asks nothing of it.

**How we know.** `sdk/web/test/` has a test for each case, with a browser that is made up and a clock of its own; `features/appd/screens/presses.feature` shows them in a real one. The shop, the warehouse and
Mission Control were drawn by the SDK as it was and as it is, page by page, and compared.
