# ADR 150: A press may take somebody to an address outside, and is sent with what they come back with

Status: accepted, adds to ADR 117

**In the context of** what a person can only do on somebody else's page: pay, put their name under a paper, let something else of theirs be used, say who they are,
**facing** that no component could send anybody there or hear what came of it: a place is one of the application's own, an SDK passes over whatever stands behind a `?`, and a browser runs nothing that a component answers (ADR 94),
**we decided for** a property of a press, `visit`, with the address and the name under which the request has what they came back with; where only the answer knows the address, the same press is sent first to hear it, and once more when they are back,
**and neglected** a piece of each app's own (on the web it is gone with its page, so what they came back with would wait for a screen first; and every app would write the part where a mistake lets somebody in), an address of the origin's that takes them
back in (a component answers nothing that a browser runs, and nobody could tell it whose session that is), a second window (phones and browsers keep it from opening, and it cannot always speak to the first), and a list in the composition of where a component may lead,
**to achieve** that one press does it all, that nobody waits for an answer of ours before they leave where the address is known, and that a component decides by itself whose page it sends people to,
**accepting** that a component can lead people to any encrypted address, as it can write any sentence on the screen, and that nothing of it works without a connection,
**because** whoever comes back brings nothing but an address, and only the device knows whether it had sent them.

## Detail

### What a component says

```json
{ "method": "POST", "path": "/fees", "body": { "loan": "l-7", "came": { "$value": "came" } },
  "visit": { "to": "{address}", "came": "came" } }
```

`post("/fees", json!({ "loan": "l-7", "came": chosen("came") })).visiting("{address}", "came")` in Rust; `Visiting` in Go and `visiting` in Kotlin.

- **`to`** is filled in like `go`: `{address}` is that property of the answer. `{back}` is where they come back to. What is filled in is encoded, unless it is all there is. Everywhere else in a block a `to` is a screen, whose address the shell puts there; in a `visit` it leaves it as it is.
- **Only the answer has it.** The press is sent, with `came` as `{ "at": "https://…" }`: whoever takes the money wants to be told where to send people back to. The component answers with the address, they go there, and when they are back the same press is sent once more, with
  `came` as `{ "at": …, "said": { "paid": "yes" } }`: what stood behind the `?`, by its names. The component tells the two apart by `said`. An answer that has no such address is the end of it: it was paid already, or costs nothing.
- **The address is known** (`"https://sign.example/start?paper=7&return={back}"`). They leave at once, and the press is sent when they are back.
- `done`, `go` and `session` go by the last answer. It is for what changes something, and does not go with `sign`.

Each request is a change with a key of its own. A component that is asked twice for an address may make two, and it is for it to see that only one is paid.

### What came of it

As with every press (ADR 117). Whoever closes it or goes back has pressed nothing: `refused`, with `why` `"visit"`, and nothing is said about it. What they came back with that says no (`paid=no`, `error=…`) is the component's to read, and to say in its own words. Where the
device has no connection, nobody is led away from what they have: `unreachable`.

### What a device opens, and what it believes

- **Encrypted addresses only**, and this machine's own while one builds something. No other scheme, no name before the host (`https://bank.example@other.example`). Where in the world a component leads is its own to say: the composition's word `outside` is about what the *origin* asks with the operator's key, which
  a page has nothing of. The person sees where they are, in the browser's own line or the window's.
- **Only who was sent there comes back.** What was pressed is written down on the device, in a page for that tab alone, and for the person who is signed in. It counts once, and for an hour. An address with something behind its `?` that somebody was sent does nothing.
- **It stands nowhere.** On the web the address is put back to where they had pressed, before anything else: what they came back with stays neither in the address nor in the browser's history, and is on no screen.
- **It proves nothing.** Whoever comes back may have changed what stands behind the `?`. A component asks whoever it had sent them to, or checks a signature.

### The way there and back

They come back to one address for the whole application, since those who send people back want to know it beforehand, letter for letter: in a page the one where the application begins, in an app one of its own. How an app opens the address is a function that it hands over, as it does to ask for the device's owner; the
starters bring one, in the system's own window, where people are signed in already and the app sees nothing of what they type.

| Requests to the origin | Before they leave | When they are back, until the last screen |
|---|---|---|
| In a page, the address is known | none | 3: the page, the press, the screen that it leads to |
| In a page, the answer has it | 1 | 2: the page, and the press, which brings the screen |
| In an app, the address is known | none | 2, or 1 where it leads nowhere else |
| In an app, the answer has it | 1 | the same |

The press goes out before any screen is asked for, and the screen that they had left is not asked for where it leads somewhere else. Where it signs them in, the screen that comes with it is theirs (ADR 153). Nothing is loaded for any of this before somebody presses.

Android takes an app its connection a few seconds after another one went in front of it, a browser's tab too, and gives it back together with the app. The node in the app found the origin out of reach meanwhile, and for up to a second it still thought so when they were back: it refused the press that they came back
for. So before a node says that something cannot be done here, it asks once more whether the origin is there. That holds for whatever somebody presses in such a moment, on a phone that comes out of a tunnel as well.

**How we know.** `sdk/schemas/visits.json` has the cases of what is opened and what is believed, for all SDKs. Each SDK has a test for each way that it can end (`sdk/web/test/visit.test.mjs`). `features/appd/visits` shows it on a running host, with an office outside where a toll is paid: in a browser, and in the apps for an iPhone, for Android, in Flutter and in React Native.
