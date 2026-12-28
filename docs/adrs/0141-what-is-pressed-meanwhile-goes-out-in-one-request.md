# ADR 141: What is pressed before an answer is there goes out in one request

Status: accepted, changes ADR 117

**In the context of** people who tap faster than answers come: ten letters, ten scans, over a slow line,
**facing** that one press after another keeps them in order (ADR 117), and that each then waits for one way there and back,
**we decided for** a request that carries several changes. The first press goes out at once, as before. What is pressed before its answer goes out together in the next request, a list in the order of the presses, each with a key of its own. appd does one after the other,
each as if it had come by itself, and sends back an answer for each and the screen once. There is never more than one such request on its way,
**and neglected** to send every press at once and to put them in order where they arrive (ten requests, and an instance that waits for a press which may never come), a list that is done whole or not at all (a refusal of one press is no reason to undo another), and a list that a component is given (every component would have to know of it),
**to achieve** that nobody waits for much more than two answers, however many they pressed,
**accepting** a kind of request that every host, every node and every SDK has to know, that a press waits for those that were pressed before it as it did, and that a building's server is still handed one at a time,
**because** each change has a key already, and what became of it is kept under that key: a list is only several of them on one way.

## Detail

### The request

`POST /{app}/_together`, with `{ "scope": "main", "asks": [{ "key", "method", "path", "body" }] }`. `body` is the text that the change would have had by itself, letter for letter, because a change that is sent again is known by it. Who asks, `x-then`, `x-watch` and
`x-appd-presented` are said once, for all of them. The answer is `{ "answers": [{ "status", "headers", "answer" }], "then" }`.

- **What may be in one, and when to stop**, is in `framework/core/src/together.rs`: 32 changes at most, and 4 MB as in any request (ADR 92). Whatever is no such list is refused whole (`400`, `BAD_LIST`), and nothing of it is done.
- **It ends early** after the change at which half a second is over, after one that nobody could do (503), and where nobody is signed in any more (401). Then there are fewer answers than changes: what has none was not begun, and whoever asked sends it again.
- **A component sees nothing of it.** It is given one request after another. A load balancer sees one POST.
- **It is of one scope.** What is done `aside`, what starts or ends a session, and what is signed goes by itself, and so does what was pressed on another screen, since the screen and what was shown to it are said once.

### What can go wrong

| | |
|---|---|
| One of them is refused | It has its refusal, and those after it are done |
| Nobody answers, or the instance dies in the middle | The same list is sent again. What was done is answered from what was kept, what was begun is finished, and the rest begins |
| Two instances work on the same list, because it was sent twice | Both ask the same place first for each change (ADR 50). Neither begins one before the one before it has its answer, so the order holds |
| The app is closed | What was not begun is lost, as it was before |
| There is no connection | The device does each by itself and keeps it under its key. It sends them side by side once there is one (ADR 51) |

**An appd that is older** takes `_together` for the name of a scope, has nothing there (names begin with a letter or a digit), and answers 404, having done none of it. The app then sends the same changes one by one under the same keys, and makes no list again until it is opened anew.
At `/{app}/{scope}/_together` a component could have taken the list for a request of its own.

**The keys that wait for an answer** are written down for each path, and since a list may hold several for one path, there may be several. What is pressed again is the latest that said the same and is not in the same list. One case is left: small and then large go out together, both are done, and the answer is lost.
Whoever then presses small again asks for the first of the two, which is done, so it stays large. The screen that comes with the answer shows it.

### On a node

It hands the list on whole, or an app that carries a node would gain nothing. An enrolled node says for each change what it would be given here, signed one by one. It takes the list apart where it cannot ask the origin, where it does everything by itself (ADR 144), where it has yet to tell it of something that was done before, and where it asks a building's server first.

### What it brings

Ten presses of a button that adds a letter. How long after the last one all ten letters were on the screen, in the middle of 15 rounds, with what went before and what is described here taking turns on the same host:

| Presses | The way there and back | In a browser, before | now | Requests, before | now | The SDK for iOS, before | now |
|---|---|---|---|---|---|---|---|
| 30 ms apart | 60 ms | 400 ms | 87 ms | 10 | 5 | 437 ms | 103 ms |
| 30 ms apart | 150 ms | 1,315 ms | 224 ms | 10 | 3 | 1,343 ms | 226 ms |
| 100 ms apart | 150 ms | 684 ms | 233 ms | 10 | 7 | 699 ms | 258 ms |
| 30 ms apart, a simulated cloud | 150 ms | 2,089 ms | 793 ms | 10 | 3 | 2,112 ms | 831 ms |

One press by itself takes what it took: 162 and 165 ms in the browser at 150 ms, 240 and 242 ms on the cloud. All letters were there in their order each time. The iOS numbers are from a simulator, by a program that presses with the SDK and draws nothing,
and each is the mean of two such middles. Android, Flutter and React Native were not measured. On the cloud one press takes 80 ms more than on one process, since what it changed is with a follower before anybody is told (ADR 56), and ten that are done one after the other take part of that ten times.

**How we know.** `framework/host/together.test.mjs` runs random histories of lists with a clock and processes of their own, which die, are slow, and are asked twice: each change happens once and in its order. Each SDK has a test for each case in the table. `features/appd/together` shows them on a running host, on a device
with no connection, and with a host that is killed in the middle.
