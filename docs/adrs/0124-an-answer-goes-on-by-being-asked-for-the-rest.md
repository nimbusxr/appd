# ADR 124: An answer goes on by being asked for the rest

Status: accepted

**In the context of** people and programs that want to hear what happens, and not only how things are,
**facing** that a component is asked one thing and answers once (ADR 3), so that whoever wanted to hear more had to ask again and again; and that an answer which is open for hours outlives the version of the
component that began it,
**we decided for** an answer that says up to where it has told. The host then keeps the connection, and asks the same again, with that, whenever something has changed that the last answer was made of, or another version of
the component runs. What it is told then it sends on,
**and neglected** an object that holds the connections, a component that goes on sending while it runs, and a form of events that is ours,
**to achieve** that nothing of a component runs between two of its answers, so that it can be released, taken back or die there, and nobody is told anything twice or misses something,
**accepting** that the component is asked once for each change and each who listens, that somebody who has left is noticed only when the next thing is sent to them, and that the answer ends when somebody else has to give it, as when a
device loses its connection,
**because** up to where somebody was told belongs in the question: then nobody has to keep it for them.

## Detail

### How it goes

A component answers with `going_on("text/event-stream", text, "41")`, in Go `GoingOn` and in Kotlin `goingOn`. Asked for the rest, it finds the "41" in the request (`follows`), which is empty the first time. What it writes there is its own
affair: the number of the last thing it told, or how something was then.

- **What changed is known already.** The host notes what each screen was made of and says when that has changed (`framework/host/src/watch.ts`, ADR 99). An answer that goes on is watched the same way:
  `framework/host/src/follows.ts` is all that was added. While nothing happens, nothing is run.
- **An answer may be empty**, where what changed is no news for whoever listens. One that does not say up to where is the last.
- **It is asked as whoever listens, each time.** Once their session is over, or they may no longer, that is the answer's end. They hear of nothing that happened later, but for the three seconds that the host remembers who somebody is.
  Where nothing happens, it looks every 15 seconds whether they are still signed in.
- **What cannot be reached is waited for**, half a minute at most: a record that moves to another machine, say.
- **An empty line**, when nothing else was sent for 15 seconds, shows whether somebody is still there. It means nothing in lines of JSON or in events. In plain text it would be a line of the text, so there it is not sent.
- **Many who listen are asked for in turn**, eight at once for each component on a thread (`framework/host/src/turns.ts`). A thousand at once ended the component: it had not enough memory for all of them.
- **It ends after half an hour**, whatever happens. Whoever wants more asks again, and says up to where they were told: with something in the address that the component reads.

### At a device, and in a building

There an answer goes on as well, with a connection and without. A node does what it does for a screen that is open at it: it hears what the origin says has changed, and what changed there, and asks the same again. The origin answers
while that can be reached (or the machine in the building that is asked first), and otherwise the component that is embedded there. The device's program and an edge server send it in two ways
(`framework/edge/src/follows.rs`, `framework/host/src/follows.ts`), and go by one rule.

**Up to where somebody was told counts only where it was said** (`framework/core/src/follows.rs`). A node that is cut off numbers by itself what happens there, and the origin numbers it anew when it hears of it. Whoever went on at the
origin from the node's 41 could miss something. So the host adds who said it, and nobody else goes on from there: they answer 410. The answer ends, and whoever asked asks again. That is so when the line goes and when it is back.

- **What the component reads out of the address** (`?after=41`) is its own affair. A number that a node gave by itself may be another thing's later. An answer that a device gave so says `x-appd-offline`, and one that a machine
  in the building gave does not say it (ADR 79).
  The small Kubernetes in `examples/kubernetes` had only counted, and a machine in a building never heard of a pod that was given to it at the origin meanwhile. Its versions now end with digits that come of all changes before, so a
  number of another history is found out, and answered with 410.
- **In a browser whose web app goes on offline**, a worker stands between the page and the origin, and the browser ends it when it likes. So the answer goes past it, from the origin. Cut off, it ends with what there is. `EventSource` asks
  again by itself after some seconds.
- **For somebody who is cut off to be told something**, a device now copies what events and lines of text are made of as well, and not only what an answer in JSON is.

We thought of handing on what the origin sends, piece by piece. The node would have to tell an answer that is over from one that broke off, and would need the way above as well, for when it is cut off. As it is, there is one way. It costs a
round trip more for each piece.

### What it costs

- **One question to the component for each change and each who listens**, but what is said again need not be worked out again (ADR 106). Sixty people followed the same thing, each signed in as themselves. When it changed the
  component ran nine times: for the eight who were asked for at the same time, and once to compare.
- **75 to 175 KB for each open answer**: 1,000 took one thread from 135 MB to 310, and 2,000 another from 305 to 453. One change reached 1,000 who listened within 0.7 to 3.2 seconds, on one thread of a busy Mac.
- **So there is room for 100 of each who asks and for 4,000 in an application**, or for what its composition says (`follows: { each: 20, all: 500 }`): one more is told 429 with `retry-after`, and nothing that is open ends for it.
  They are counted where each hears of what changes, one of the eight parts of `watch.ts`, always the same one for a person; that part asks the other seven only once it has an eighth of all. A building's server and a device count their own.
- **At a node that has a connection**, a question to the origin at least every five seconds for each: a node says so often that something may be different, to its screens too.
- In plain text, somebody who has left is noticed with the next thing there is to say, or after half an hour.

### Connections that sleep

An answer that is open is a request that the front holds, and not an object. What tells it that something has changed is a connection to the object that tells the screens, so where that may sleep (ADR 123), it does so behind an open answer
too: after 75 quiet seconds it had slept, and the next change was told at once.

It does not where whoever listens is signed in. Every 15 seconds somebody looks whether they still are. For that the application's supervisor wakes up, tells those objects which composition it has, and each stays awake for 40 seconds. They
would only have to remember that they have heard it before. Tried with that, they slept. At a node with a connection they do not sleep: it asks too often.

### What was neglected

- **An object that holds the connections**, and sends to all of them when it changes. That is [Cloudflare's way](https://developers.cloudflare.com/durable-objects/best-practices/websockets/). The object, which is the component's, then has to know who listens, what each may see and what they were told
  last. "A forced code update disconnects WebSockets", and here a release counts at once: each would send all listeners away. And a device has nothing to hold the connections with.
- **A component that goes on sending while it runs.** It would be in memory for hours for each who listens, a release would have to wait for it or cut it off, and what it may take is counted for each request (ADR 89).
- **Events in a form of our own.** The programs there are read what they always did: `kubectl` lines of JSON, a browser events, somebody at a terminal the lines of a log. So the component says what its text is, as in every other answer.
- **A WebSocket for each who listens**, as our screens have. It says that something is different, and the screen asks again: right for a screen, which shows how things are now. A program that must not miss anything would have to do the
  counting itself.

### A component is told what it was sent

This came with it: `content_type`, in Go `ContentType` and in Kotlin `contentType`, is what whoever sends something says it is. (Without an SDK it is `type`, as in an answer. Rust keeps that word for itself.) `kubectl` sends three kinds of patches to one address, and only that tells them apart. A device keeps it with a request it could not
send yet, so that the origin reads the same as the device did. What is not JSON reaches a component as text, so what is no text at all (a picture, say) does not get through whole.

### How we know

- `framework/host/follows.test.mjs` and `turns.test.mjs`: what changes while it is asked is not missed; what is out of reach is waited for; it ends when nobody is there; and everybody has their turn, also after somebody who left in the
  middle of theirs. The tests in `framework/core/src/follows.rs` and `framework/edge/src/follows.rs` hold the rule and the device's side.
- `acceptance/features/appd/follows`: a row of dominoes that somebody watches while another version takes over, while they sign out, while they have as many answers open as they may, and at a device that is cut off and has its connection back; with `--profile server` that is an edge server.
  `acceptance/features/appd/bodies`: a form, sent to the origin and to a device that is cut off.
- By hand, with no scenario: a browser with its worker; a device that asks an edge server first; a thousand who listen.
- `kubectl`, as it is: `get --watch`, `logs --follow`, `rollout status` and `wait` on the small Kubernetes in `examples/kubernetes`. A thousand changes arrived there each once and in order.
- `node sdk/conformance/check.mjs`: Go and Kotlin say what Rust says.
