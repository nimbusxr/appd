---
title: Working without a connection
description: Let a component run on a device, cut the device off, and see what becomes of what was done there.
video:
  name: without-a-connection
  title: Without a connection
  shows: Ada has the page of a borrowed book open on her phone, and the same page is on a screen at the library. Her phone loses its connection. She keeps the book a week longer, and her phone does that by itself. When it is connected again, the library's screen has the new date too.
---

A van full of books drives from village to village. In some of them there is no reception, and people borrow books there like everywhere else. In this guide we let `loans` work in the van, take its connection away, and look at what happens to the loans that were made meanwhile.

We begin with the library as the [tutorial](/tutorials/first-app/) leaves it, with `appd dev` running in the first terminal. Two words come up all the time: the **origin** is where the application runs and where its records are; a **device** is any machine away from it, here the one in the van.

## Allow it

The code of `loans` can stay as it is. What is missing is permission: a component runs only at the origin until its manifest says otherwise, and its records stay there too.

```diff lang="json" title="library/loans/component.json"
   "name": "loans",
   "version": "1.0.0",
+  "embed": true,
   "provides": {
 …
   "entities": {
-    "loan": { "schema": 1 }
+    "loan": { "schema": 1, "copy": true, "begin": true }
   }
```

```console stays
[appd] library has the new loans (… s)
```

- `embed`: the component may be copied to a device, and run there while the origin is out of reach.
- `copy`: so may its loans. A device is given those it has asked for, and no others.
- `begin`: a loan may begin on a device. We'll come back to [what this costs](#what-the-van-cannot-know).

## Start a device

For trying it out, a second program on your own machine is the device. It is not among what you installed: it is started from appd's repository, with tools that [mise](https://mise.jdx.dev) fetches. In the second terminal, clone it beside the library, if it is not there already:

```sh
git clone https://github.com/nimbusxr/appd ../appd
(cd ../appd && mise install node rust zig && npm install)
```

Then open a third terminal, in the same folder as the others:

```sh stays
cd ../appd
mise exec node rust zig -- node framework/cli/edge.mjs serve --port 8790 --origin http://127.0.0.1:8787 --app library
```

```console
[appd-edge] listening on http://127.0.0.1:8790
```

The first time it has to be built, which takes a minute or two. In an app for a phone, the SDK starts the same inside the app; in a browser, a page brings it along.

This one belongs to the library, and not to somebody who walked in with a phone. Say so, in the second terminal. Only then is it given copies of the library's records:

```sh
appd enrol library default --node http://127.0.0.1:8790 --scopes main
```

A device answers at the same addresses, at its own port. While it has a connection it passes every request on to the origin, and remembers which records it went to:

```sh
curl http://127.0.0.1:8790/library/main/loans/middlemarch
```

```console
{
  "book": "middlemarch",
  "to": "Ada"
}
```

It fetches a copy of them a moment later, in the background. We are about to pull the plug, so have it done now:

```sh
curl -X POST http://127.0.0.1:8790/_edge/nodes/default/sync
```

```console
…
  "entities": [
    "library/main/loan/middlemarch"
  ],
…
```

Whatever somebody changes at the device is there sooner: the origin sends copies of the records that a change wrote along with its answer, and of those on the screen that comes with it. So if the connection goes right after somebody lent a book, the device they lent it at knows of the loan.

## Take the connection away

```sh
curl -X POST http://127.0.0.1:8790/_edge/nodes/default/link -d '{"up": false}'
```

Now the van answers by itself. Lend a book there:

```sh
curl -X POST http://127.0.0.1:8790/library/main/loans -d '{"book": "ivanhoe", "to": "Grace"}'
```

```console
{
  "book": "ivanhoe",
  "to": "Grace"
}
```

It is the same code, so the same rules hold. The van has a copy of the loan of *Middlemarch*, and knows that Ada has it:

```sh
curl -X POST http://127.0.0.1:8790/library/main/loans -d '{"book": "middlemarch", "to": "Grace"}'
```

```console
{
  "error": {
    "code": "REFUSED",
    "message": "Ada has it"
  }
}
```

Meanwhile the library goes on as well. Maya asks there for *Moby-Dick*, which is on a shelf in the van. The library lends it to Maya, for the day the van is back:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "moby-dick", "to": "Maya"}'
```

In the van, Grace takes the same book off the shelf. The van cannot know better, and says yes:

```sh
curl -X POST http://127.0.0.1:8790/library/main/loans -d '{"book": "moby-dick", "to": "Grace"}'
```

```console
{
  "book": "moby-dick",
  "to": "Grace"
}
```

What was done without a connection waits on the device, in order:

```sh
curl http://127.0.0.1:8790/_edge/nodes/default/outbox
```

```console
…
      "body": {
        "book": "ivanhoe",
        "to": "Grace"
      },
…
      "state": "pending",
…
      "body": {
        "book": "moby-dick",
        "to": "Grace"
      },
…
      "state": "pending",
…
```

## Give it back

```sh
curl -X POST http://127.0.0.1:8790/_edge/nodes/default/link -d '{"up": true}'
sleep 1
curl http://127.0.0.1:8790/_edge/nodes/default/outbox
```

```console
…
      "body": {
        "book": "ivanhoe",
        "to": "Grace"
      },
…
      "state": "applied",
      "status": 201,
…
      "body": {
        "book": "moby-dick",
        "to": "Grace"
      },
…
      "reason": "Maya has it",
…
      "state": "refused",
      "status": 409,
…
```

The device sent its requests, not its records. The origin ran each of them again, in the order they were made, with the same code and as the person who made it. What it says is what counts: *Ivanhoe* is Grace's. *Moby-Dick* was lent to Maya by then, and stays so. The van dropped its own copies for those of the origin. That is also why a number that somebody is told is asked for with `sequence()` and never counted: counted anew, it can be another one. A device that is to hand out numbers while it is cut off needs a `lease` of them [in the manifest](/references/manifest/#sequences): then it has some of its own, which nobody else is given. Who came first is no such promise: what a device or a building decides without the origin is its own order, and it can change once the origin has heard from everybody.

A person's own phone sends what is waiting before it asks for anything else, so nothing they did is gone from their screen in between.

Not everything that answers is the origin. It may be the page where you sign in to a hotel's network, a proxy, or a page that says when everything is back, and such a page often says that all is well. A device goes only by what appd itself answers. What was done waits on it for as long as something else stands there, and the device goes on by itself meanwhile. Its status (`/_edge/nodes/default`) says so: `instead` is the HTTP status that came from something else.

An origin that is there but slow gets everything too. Nobody at the device waits longer than a few seconds for it: they are answered there, and `link` stays `down`. Meanwhile the device hands in what was done, however long each answer takes.

That list holds what everybody did on the device, and is for you, at a terminal. An app is told only of the changes of whoever is signed in to it (`/library/main/_changes`), and the SDKs ask for that by themselves.

A request that is refused afterwards is not thrown away, because something has happened out there: Grace has gone home with the book, and it was promised to Maya. appd keeps it as a claim, until a person has dealt with it:

```sh
appd claims library
```

```console
{
  "claims": [
    {
      "id": "…",
      "state": "refused",
…
      "body": "{\"book\": \"moby-dick\", \"to\": \"Grace\"}",
…
      "reason": "Maya has it",
…
```

`appd settle library <id>` says that somebody has. What was done by somebody who is no longer signed in when it arrives is kept there too, until they sign in again. An application with screens would show its claims to whoever is on duty.

A claim may also say that an earlier run did not get to its end, because a server died while you were releasing something. Then nobody knows how much of it was done, and appd undoes nothing before you have looked. Such a claim lists under `undoes` what would be undone. When you settle it, say which it is to be: `--stands` where all of it was done, and it stays as it is, or `--undo`, and appd undoes what the components had said how to undo.

The same goes for a request that a component breaks down over. The device sends it again, eight times in two minutes, and what has nothing to do with it goes on meanwhile. If that does not help, the origin keeps it as a claim whose `state` is `failed`, and whose `reason` names the component and says how it broke. Only then does the device let go of it.

Nobody has to do their work twice for that. Release a version of the component without the fault, and have everything that the broken one could not do carried out after all, in the order it was done:

```sh
appd claims library --again --component loans
```

Each of these changes is made once, however often you say so, and as the person who made it, if they still may. Then it is no longer a claim. What does not succeed stays one, with the new reason. `--again <id>` does the same with a single claim, also with one that was refused: when Maya has brought *Moby-Dick* back, Grace's loan can go through.

## What the van cannot know

Ask the van about a book it never saw, while it is cut off, and it says that nobody has it. It cannot tell a loan that was never made from one it was not given, and with `begin` we said to take it for the first.

For lending that is right nearly always: whoever borrows a book in the van is holding it in their hands, so it is hardly at somebody else's home. For a page where people look up what is free it would be wrong. Without `begin`, the van refuses instead, with status 503 and the code `OFFLINE`: `loan/moby-dick is not held on this node`.

So use `begin` for what comes into being where the person is: a session, a draft, a loan over the counter. For the rest, have the device read ahead what it will need, with [`warm`](/references/manifest/#warm).

## When another component has a say

Put `holds` back in, as it is in the tutorial:

```diff lang="yaml" title="library/library.yaml"
 components:
   loans: 1.0.0
+  holds: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
…
warning: main/loans may be on a device, and while that is offline it cannot ask main/holds (rule): let that go there as well ("embed": true), or keep main/loans at the origin (embed: false)
```

The last line is the important one. `loans` asks every rule before it lends a book, and this rule cannot be asked in the van. appd does not leave it out: while it is cut off, the van would now lend nothing at all. Either `holds` is allowed there as well, or the library decides that it does not want holds in the van.

A warning is about any device. What the one in the van will be able to do, you can ask before it drives off:

```sh
appd embeds library default
```

```console
…
    holds   holds@1.0.0   not here    its team does not say it may be embedded
    loans   loans@1.0.0   runs here

  while it cannot reach the origin
    it answers 2 of 3 addresses by itself, keeps 0 to send later, and refuses 1
    what does not run here cannot answer for
      main/holds   on "loans": rule "held"   its team does not say it may be embedded
```

## Not everything has to run there

A route that a device cannot decide about need not run on it. In the manifest, each may say what happens while the origin is out of reach:

| `offline` | |
|---|---|
| left out | It runs on the device if the component is there, and is refused if not. |
| `"queue"` | It is not run. The device writes the request down, says so, and sends it later. |
| `"never"` | It is refused, although the component is there. |

Whatever you choose, tell people what they are looking at. An answer that a device gave by itself carries the header `x-appd-offline: true`, and the SDKs for the web, iOS, Android, Flutter and React Native hand that on. Where a server in the building answers the device, an app is not told that it is offline, whether that server reaches the origin or not.

## In an app

Here a program of its own was the device. (`appd/…` below is the repository you cloned.) An app that people open can carry the same inside it, and nothing about your components or their screens is different then. None of your components is in the app when you build it: it fetches them the first time it has a connection, and what you release later as well.

- **A web app** says `"offline": true` in its `web.json`. The browser gets what it needs with the page.
- **An app for iPhone** names the product `AppdNode` of the SDK, and hands over `node: .linked`: `AppdScreens(at: "…", node: .linked)`. It is linked with `libappd_edge.a`, which is built from `appd/framework/edge` for the iPhone's processor. The app in `appd/examples/calculator/ios` is linked that way, and its `build.sh` has the commands.
- **An app for Android** names the module `:appd-node` beside the others, `implementation(project(":appd-node"))`. What it carries is built before the app: in the folder `library`, `sh ../appd/framework/edge/phone/build.sh android ../appd/sdk/android/node/native`, which needs Android's NDK. The SDK finds it there, so nothing is said in the code.
- **An app in Flutter** names the package `appd_node`, in `appd/sdk/dart/node`, and hands over `linked` from it: `AppdScreens(at: '…', node: linked)`. What it carries is built before the app: in the folder `library`, `sh ../appd/sdk/dart/node/build.sh ios` or `android`, which needs Android's NDK. So far that is for the iPhone in the Simulator, and for Android on 64-bit ARM.
- **An app in React Native** names the package `@nimbusxr/appd-react-native-node`, in `appd/sdk/react-native/node`, and hands over `linked` from it: `<AppdScreens at="…" node={linked} />`. What it carries is built before the app as well, in the same folder, with `sh ../appd/sdk/react-native/node/build.sh ios` or `android`, and is for the same two.

An app that carries nothing asks your instance of appd each time.

So that it opens quickly, an app on a phone keeps what it compiled from your components until they are replaced or the phone clears its caches, and in memory, 8 MB at most, what they last answered whoever is signed in. That goes when they sign out, when somebody else uses the phone and when the phone needs the memory, and before any of it is shown again, the app checks that everything it was made of is still the same.

## When the device is gone

A device that was lost, or sold, is removed from the application:

```sh
appd unenrol library default
```

It is given nothing any more. When it next connects, it hands in what was still waiting, for a person to look at, and deletes everything it had. [Security](/explanations/security/#when-a-device-is-lost) says what to do besides.
