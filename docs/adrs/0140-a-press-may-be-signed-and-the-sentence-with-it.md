# ADR 140: A press may be signed instead of sent, once somebody said yes to a sentence, and the sentence is signed with it

Status: accepted, adds to ADR 35

**In the context of** screens that components draw out of building blocks (ADR 125), where a person's own device can sign one
exact request for another device to do in their name (ADR 35),
**facing** that this had two pieces of its own, with words, a look and a QR code in every SDK, and that nobody but the
component said what the person agreed to: on neither device could one see it,
**we decided for** a property of a press, `sign`, with the sentence that the device asks the person first, and signs together
with the request; what was signed is a text under a name on the screen, and a piece of the app's own gets it to the other
device, whichever way that piece knows; the device that reads it draws the sentence itself, where the component says
`{ "$agreed": id }`,
**and neglected** a block of its own for it (a press has all that is needed already: a path, a body and what stands under
names), a way of getting it across in the format (a QR code today, something else tomorrow, and neither is appd's business), and
handing the component the sentence to draw (it could draw another),
**to achieve** that both people read the same words, that nothing is signed without a yes, and that an app needs no release for
a new thing to sign,
**accepting** that appd cannot know whether a sentence describes its request, and that an app which has not said how it asks
signs nothing at all,
**because** what a person says yes to is what they read, so that is what has to be signed.

## Detail

*What a component says.*

```json
{ "method": "POST", "path": "/returns", "body": { "loan": "l-7" },
  "sign": { "agrees": "Hand back Emma at the main library", "holds": "10m", "records": ["main/card/r-1"], "into": "code", "came": "slip" } }
```

The body is filled in as with every press. `agrees` can be read as it stands: 300 letters at most, and none that hide others or
turn them around; a device refuses to sign one that is not so. `holds` is ten minutes where nothing is said, an hour at most. What
was signed stands under `into` until that time is over, and is gone then. `came` is where the other device's answer stands,
once this one has read its slip. Both are names on the screen, and a name with a panel's in front of it is that panel's
(`loan/back`), in all five SDKs and wherever a name can be said: so what one component's button brought about can be shown by another in the
place of what is not so any more. The cases are in `sdk/schemas/conditions.json`, under `across`.

*Who asks.* The app, not the component: `App.agree` in each SDK, which the starters set (`agree` in `starters/web`, and beside it for
SwiftUI, Compose, Flutter and React Native). An app without one signs nothing and says so. Whatever a component draws, a sheet
that opens meanwhile too, stays under the question or waits until it is answered. Neither answer counts in the first half
second: whoever tapped twice was still at the button below. A no, the Escape key and the way back sign nothing. Where the press asks for the
device's owner too, that comes after the yes.

*What stands on the screen.* What was signed and what the other device said are put there by the device. A component can place them
in a piece, or draw them, and no request takes them along: neither under their names, nor with a form's fields. So the component that
offers the button never has what was signed.

*The way across* is a piece: `{ "piece": { "name": "code", "says": { "text": { "$value": "code" } } } }`. A name may stand in what a
piece is told since then, for every piece. The starters have a `code` that draws a QR code, and it alone knows how much goes into
one. A piece that sends the text by radio could stand under the same name, or beside it. What another device handed over is
recognized by the SDK in whatever a piece hands back, and read by the device; the component is not told that there was
something.

*On the device that reads it*, everything of ADR 35 is checked as before. The application's screen for it opens; its component is
told who, which request and which records, and not the sentence. Only the request that was agreed to runs in that person's name, once.
The slip that goes back stands in a piece as `{ "$slip": id }`.

*A page that carries nothing of the application* has no key to sign with. The press is refused after the question, and the reason
stands where the component put `refusal("code")`.

*Older devices.* A device of the version before reads what a newer one signed and does it, without showing the sentence, which it
does not know. An app of the version before sends no sentence: its codes are read as before, and `$agreed` draws nothing.

*What is still there:* the pieces `present` and `slip` of `starters/pieces`, and what draws them, until the last screen that uses them
has moved.
