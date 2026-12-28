# ADR 133: An answer is one line, and a long one is packed for the way

Status: accepted

**In the context of** answers in JSON that go to phones, browsers and the servers of a building, over whatever connection there is,
**facing** that all of them went out indented and unpacked: a screen with a long list was 806 kB, of which 643 kB were spaces and line ends, and the first screen of a small library was 44 kB,
**we decided for** writing every answer in one line, and having workerd pack it with gzip where it is 4 kB or longer and whoever asks says that they can unpack it,
**and neglected** leaving it to the load balancer (one server alone and a building have none), brotli (saves a little more, and nodes do not read it), and packing between an app and the node inside it (nothing goes over a line there),
**to achieve** that the same two screens take 3.4 and 1.3 kB on the way,
**accepting** that an answer is hard to read for somebody who looks at it with `curl`, and a little work for the processor each time,
**because** the spaces were there from the first prototype on, for our own eyes, and nobody ever decided that they should be.

## Detail

`line` in `framework/core/src/data.rs` is how JSON is written, for all hosts. `written`, `packing` and `shown` in `framework/host/src/answers.ts` are what is packed: whoever makes a long answer says so (`content-encoding`), and at the one
door out that word is taken off again for whoever cannot unpack it. workerd packs by that word; only what is said again is packed by our own code (below). Inside the host an answer is read as it was written.

- **From 4 kB on.** What is shorter is three packets at most, which go out at once: packed it would save nobody a round trip. This number is reasoned and not measured: only two kinds of use were measured (below), and not answers of each length. An answer of up to some 14 kB goes out at once as well. But a slow line takes its time for each packet: a screen of
  6.5 kB is 2.8 kB packed, and at one megabit a second that is 30 ms less.
- **`vary` says `accept-encoding`** wherever an answer is long enough to be packed, also where it was not: whatever keeps answers in between must not hand a packed one to somebody who cannot read it.
- **Who gets what.** From the cloud: people and apps, whoever manages it, and nodes, for all that they ask (what they run and copies of records were packed before, the rest was not). From a building's server to handhelds: all that they ask of it, copies too. From the node inside
  an app or a device's program: nothing, as it stays on that device. What nodes and apps send to the cloud is not packed: workerd does not unpack a request, and most of them are short.
- **An answer that goes on is not packed** ([ADR 124](0124-an-answer-goes-on-by-being-asked-for-the-rest.md)). workerd keeps what it packs until there is more of it: four changes, one a second, all came after the fourth.
- **What is taken in is counted unpacked** (ADR 92). A node reads 256 MB of an answer at most, and both kinds count what comes out: `ureq` behind its unpacking, workerd's `fetch` before `taken` sees any of it. A small packed answer that would become a huge one stops there. The SDKs have no limit for what their
  own origin answers, before this or now.

**What packing could give away.** Encrypted, an answer still shows how long it is. If somebody can have a signed-in browser ask for something, with words of their own in the address that come back in the answer, then the packed answer is a little shorter whenever those words are the same as something secret in it, and
so the secret can be guessed letter by letter by whoever sees the line (this is called BREACH). It takes a browser that says who somebody is by itself. Ours never does: a session is a bearer token which only the application's own page adds, and no host reads a cookie (ADR 94). So a page of another address gets what a
stranger gets, and can ask for that without anybody's browser. There is one exception. What a browser asks of the node on its device goes on to the origin as from that device, whichever page had it ask, and an application may let a device see what others may not (ADR 75). So what a browser says it asks for a page of
another address (`sec-fetch-site`) is never packed; the node hands that word on.

**An answer that is said again** (ADR 106) is packed once. From the second time on that the whole answer is the one from before, its packed bytes are kept beside it in what is remembered (`sentBefore`), count there with their length, go when it goes, and are sent as they are (`encodeBody: "manual"`). Packing takes the host longer than
finding out that nothing has changed: four screens of the shop took 0.02 to 0.13 ms less of 0.53 to 0.83 (27 December 2026, middle of 150 each, on a Mac that had other work). The first time it is workerd that packs, as before, so that what is asked for once costs no memory.

**What it costs a processor.** Measured on 26 December 2026 in ten rounds of two seconds for each way, in turning order, with 32 people and one thread, on a Mac that had other work: the middle of the rounds, and between which two values half of them were. Packed was from 1 kB on then.

| | Indented, as before | One line | One line and packed | Packed against one line, round by round |
|---|---|---|---|---|
| People who wander about, and save something one time in ten | 2.13 ms (2.01 to 2.25), 6.9 kB | 2.07 ms (2.01 to 2.19), 4.4 kB | 2.23 ms (2.05 to 2.30), 2.1 kB | +4 % (-3 to +12) |
| One page again and again, mostly said again from memory | 0.35 ms (0.31 to 0.37), 12.1 kB | 0.36 ms (0.30 to 0.38), 6.5 kB | 0.39 ms (0.34 to 0.45), 2.8 kB | +16 % (+11 to +19) |

One line instead of an indented answer makes no difference that can be seen in time. Packing takes 0.03 to 0.05 ms each time: little where a screen is worked out, and a good part where it is only said again. That is why the limit is 4 kB and no longer 1 kB. How many answers an instance gives in a second was measured too, and says nothing: two rounds of the same version
were further apart than the versions.

**How we know.** `framework/host/answers.test.mjs`, `features/appd/answers/answers.feature`; `node acceptance/cloud/crowd.mjs` asks as a browser does now, and says how long the answers were (`bytes`).
