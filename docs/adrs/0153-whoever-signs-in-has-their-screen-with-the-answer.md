# ADR 153: Whoever signs in has their screen with the answer that lets them in

Status: accepted, adds to ADR 117

**In the context of** somebody who signs in and then wants to see what is there for them,
**facing** that every other press brings the screen as it is afterwards with its answer (`x-then`), while this one did not, because the screen would have been that of whoever asked: so whoever signed in waited for two round trips, and for the second one saw nothing,
**we decided for** a header of its own, `x-then-as: token desk/loans`, which names the property of the answer that has their session, and the screen; the origin makes that screen for this session,
**and neglected** the same header with another meaning (an older origin, or a node that answers by itself, would send the screen of the person before), and a screen that is made for whoever a session belongs to without asking the application (its component says who that is, each time, ADR 18),
**to achieve** one round trip in place of two in every application in which somebody signs in, in all five SDKs, and with nothing for a team to write,
**accepting** that a node which carries the application is asked once more afterwards, quietly, so that it knows who is there,
**because** the wait is longest just where somebody has seen nothing of the application yet.

## Detail

- **Whoever does not know the header leaves it out.** From an older origin, and from a node that decides by itself, the answer comes alone, and the device asks for the screen as before. An older app never sends it.
- **Only what this answer gave counts.** The answer has to be a success with a text under that name. A refusal comes alone. What is asked on the strength of what somebody else's device showed brings no screen this way.
- **The session is asked about like any other.** One that the application does not accept has the screen of nobody, which is what it would have had in a request of its own. What came with the first request and was about whoever sent it does not go along.
- **Nothing is said to be here already** but the shell. What the device has of the panels is somebody else's.
- It is sent where a press has a `session` and nothing that leads somewhere else, and nothing else waits. Signing out is as it was: its answer has no session.

| Until their screen was there, the middle of 60 | in two round trips | in one |
|---|---|---|
| on this machine | 23 ms | 19 ms |
| 40 ms away | 105 ms | 62 ms |
| 120 ms away | 268 ms | 142 ms |

**How we know.** `features/appd/identity/their-screen.feature` shows it on a running host, and through a node. Each SDK has a test for a host that answers with the screen, for one that does not, and for a refusal. The times are those of a program that signs in at a host on the same machine, over a line with that delay.
