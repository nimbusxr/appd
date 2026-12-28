# ADR 91: Your own device is back when the origin knows what you did on it

Status: accepted

**In the context of** a person's own device, an app or a browser, that did something by itself while it
could not reach the origin, and can again,
**facing** that it asked the origin for everything again the moment there was a connection, and sent what had
been done meanwhile a little later: what somebody had just done was gone from their screen for as long as
that took, and what they did next arrived before it,
**we decided for** the origin hearing of what waits first: sent at once, before the device asks for anything else;
whoever asks for something meanwhile waits for it, four seconds at most, and is answered by the device after
that until it is done; and the device saying "offline" for that long,
**and neglected** asking the origin and adding to its answer what waits (appd does not know what an answer
means), waiting for all of it however long it takes (a day's work on a slow line), and what a store's machine
does, which decides everything itself meanwhile and sends beside that (ADR 50: it holds the store's records
and its numbers, a person's device holds neither),
**to achieve** that nobody sees what they did disappear, and that things happen in the order they were done in,
**accepting** that the first answer after coming back takes as long as sending does, and that what a device
cannot do by itself has to wait where there is more to send than goes in four seconds,
**because** a connection is not what people wait for: that what they did has arrived is.

## Detail

`tell_first`, `answer`, `link` and `pull` in `framework/edge/src/node.rs`, the same for an app and a browser.

- What the device cannot do itself, or refuses, it does not pass on either while something still waits: that
  may depend on it. The answer is a 503 with the code `NOT_TOLD` and `retry-after`, and the SDKs ask again,
  as the same change. What is only read, and is not on the device, is asked of the origin all the same.
- What the origin fails at (a 5xx) is not in the way of the rest: it is tried again, and once that is put off
  by longer than somebody waits here, what cannot be done on the device goes to the origin without it (ADR 118).
- A copy that the origin made before it was told of something is not taken: it is asked for again.
- Found by a scenario that failed once in many runs, on Android: two mugs in a bag, one of them put there
  offline, were one for 0.7 seconds. With answers 0.3 seconds late it happened every time
  (`node acceptance/scenes/line.mjs back <app> --late 300`).
- Tried by coming back 96 times at random moments, with three people looking and copies being taken: of
  7,591 looks none was without what had been done. Before, 32 times were enough for 35. In Chrome, with twelve
  changes to send and answers 0.7 seconds late, nobody waited longer than four seconds.
