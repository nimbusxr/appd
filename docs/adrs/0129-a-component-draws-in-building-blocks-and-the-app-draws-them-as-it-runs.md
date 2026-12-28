# ADR 129: A component draws in building blocks, and the app draws them as it runs

Status: proposed, a trial on a branch, adds to 84

**In the context of** screens that components decide and that a web app, an iPhone app and an Android app show,
**facing** that a UI library can only draw what was in it when the app was released, so that a look nobody had thought of waits for whoever builds the apps, and on phones for a store,
**we decided for** a small set of building blocks that a component answers with, in JSON: rows, columns, layers, lists, letters, pictures, lines, what is typed in, how all of it looks in the words of CSS, and what follows a finger; the SDK of each platform draws them with the device's own means, and a larger part is a function over them or a component of its own,
**and neglected** a UI library as the only way (it stays, for one panel or for all), web pages inside the phone apps, code that a component sends to the app, and larger parts, a sheet or a carousel, as words of the format,
**to achieve** that a screen that looks like no other is a release of one component, seen on all three platforms at once, and with no connection as well,
**accepting** that the browser needs about a third more time for a first drawing than with React, and a little more for one changed text,
**because** an app then has to be released for what a device must allow, and not for how something looks.

## Detail

ADR 125 says how the blocks are written down and who sees their types.

### Where blocks end

What needs code on the device is a **piece**: a camera, a map, a view in three dimensions. The app has it under a name, a component places it and hears from it (`sdk/pieces.md`), and an app without it draws the `fallback`. A new app is needed for a new
piece, and for whatever the device has to allow. What moves with a finger is said beforehand, since asking takes longer than a frame.

- **What is typed, chosen or dragged belongs to the screen** and not to the whole application, or one book's stars would be lit on the next book's page.
- **A block that would lead to a screen which is not there** is left out by the shell, or its `fallback` is drawn, if it is a button. Any other block stays, without its press.
- **Whatever can be dragged can be pressed instead** (WCAG 2.5.7). Each place it can rest at that has a label is a button for the keys and an action for whoever hears the screen. For a mouse, the component shows a button of its own; if that has the same label, the web makes none beside it.
- **A condition on a value says what the value has to be**: this, at least so much, or less than so much. A name by itself once held for every value on the phones, and in a browser not for `false`, 0 or an empty text. And `equals` with `null`,
  which reads like "nothing is chosen", was taken for a name by itself, so it held as soon as something was chosen. No app takes either for true now, and a component that writes one is stopped. Every SDK that draws goes through the same cases (`sdk/schemas/conditions.json`).
- **A field that nobody touched has nothing (`null`), one that somebody emptied has `""`**, as in a page made with React or by hand; a browser's own form sends `""` for both. A number that cannot be read is sent as it was typed: a component that
  hears "three" can say what is wrong with it, one that hears nothing cannot. Swift, Compose and Flutter once gave nothing for all three. "1,000" is a thousand to one person and one to another, and stays as it was typed too
  (`sdk/schemas/typed.json`).
- A date is written with its year, and by the format `day` only where that is not this year where the reader is
  (`sdk/schemas/days.json`). Which of the two it is only the component knows: a receipt wants the year, a list seldom does.

### Tried, and left

- **A word `swipe`** beside `drag`. It did less, and had no button for anybody without a finger. Taken out.
- **A state for a press that waits for a connection.** The answer to the press does not say it, and a page that is opened anew has forgotten it. The node would have to tell people which changes of theirs are still to be sent.
- **Saying each look once** and not in every row. A list of 200 rows would be 98 kB and not 163. On the way it is 3.4 kB either way (ADR 133), and the format would be harder to read and to write.
- **Rows in sight that stand for themselves**, like those far down a list. A changed text was no faster, and the first drawing slower.
- **Leaving far rows to the browser in Safari** (`content-visibility`), as is done in Chrome. In Safari 27.2 what is in sight moves by up to 60 points on the way up from the end of a list whose rows differ in height, and by 0
  with all rows laid out. So there all rows are laid out.

### How fast it is in a browser

Measured in Chrome on 26 December 2026, with 70 to 73 of 100 parts of the processors idle: the middle of 16, in milliseconds. First all work until a page of 200 rows is at rest, then one text that changes in it, in the answer to a press as a host sends it.

| | Normal speed | Processor slowed four times |
|---|---|---|
| Blocks, as first built | 25.9 / 4.5 | 56.1 / 11.4 |
| Blocks, each answer read as a whole | 13.1 / 3.1 | 29.2 / 6.9 |
| **Blocks** | 14.7 / 2.3 | 29.2 / 4.7 |
| React | 11.9 / 1.9 | 22.1 / 4.2 |
| Written by hand | 10.3 / 1.7 | 20.9 / 3.9 |
| React, far rows left to the browser | 7.1 / 0.9 | 15.6 / 1.3 |

Go by the slowed column. At normal speed the first drawing varied by a third from one run to the next, with the same code: the second and the third row draw alike.

**A changed text** cost mostly the answer: it is a drawing, 163 kB, where the data alone would be 12, and all of it was parsed and compared with the last one. Now an answer is read against the last one of its screen (`sdk/web/src/read.ts`). What each panel
shows is cut out as text and laid beside what it showed; only the smallest object or list with all of the difference in it is parsed, and the rest are the objects that were there. Comparing whole answers was tried first, and was slower than reading all of it:
a panel's version changes with whatever is in it, and stands at its end. The last answer is kept for the screen somebody looks at, and goes when they leave it or somebody else signs in.

**What is left** is the first drawing, 7 ms more than React's in the slowed column. Parsing the larger answer is a quarter of that; where the rest goes was not measured one by one.

Not tried: Firefox, VoiceOver, TalkBack, and phones other than simulators.

**How we know.** `features/appd/screens/drawing.feature`, `following.feature` and `pieces.feature`; `sdk/web/test/look.test.mjs` and `follow.test.mjs`.
