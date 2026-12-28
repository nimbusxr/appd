# Calculator

An iPhone app that is opened once with a connection, and works without one from then on. What a key does, what comes of it and what is
remembered is a component in Rust. The app fetches it when it is opened for the first time, and runs it on the phone: with a connection
or without, no press goes to a server, and what it counted is sent nowhere. Its team releases a newer version whenever they
like, and the calculator that is open has it, with no new app. How all of it looks, sounds and feels is SwiftUI.

It is here to find out what such an application needs of appd, and how appd's Swift SDK works for somebody who draws everything
themselves: it uses none of `starters/swiftui`.

```sh
mise run serve         # a host
mise run calculator    # in another terminal: puts the application together there, and builds ios/build/Calculator.app
                       # for the simulator (needs Xcode)
```

Start the app in the simulator. Then stop the host, or go on with it and release version 1.1.0, which has a row of keys more
(`component.above.json`):

```sh
appd replace calculator phone keys 1.1.0
```

A calculator that is open has the row within a minute and a half. One that had no connection has it as long after it has one again, and
one that is started has it at once. Its history is what it was.

| | |
|---|---|
| `components/calculator/` | The keys and the one screen. `exact.rs`: numbers are fractions of whole numbers of any length, so 0.1 + 0.2 is 0.3 and 1 ÷ 3 × 3 is 1. `typed.rs`: what each key does to what is typed, and what comes of it. Which keys lie in which row, for a phone held upright and for one that is turned, is in `lib.rs` |
| `components/holder/` | The shell asks who somebody is. Here it is whoever holds the phone |
| `compositions/calculator.yaml` | The two of them and a shell |
| `ios/` | The app. It draws as many rows as it is told. The component sends signs and plain numbers (`÷`, `1234.5`); how a number is written and every word people read or hear is in `Sources/Words.swift`, but for the screen there is until the keys are here (`FirstView`) |

What it keeps (what is typed, and the last hundred results) is in a database in the app, and is there after a restart and with
another version of the component.

**Opened for the first time with no connection** it has no keys yet. It says so, and goes on by itself once there is a connection.

**What the host hears**: that somebody asks for the application, which version of it they have, and what the app is called. Nothing of what
is pressed or counted. `ios/build.sh` writes into the app which host that is (`APPD_URL`).

It rests on a trial: a node that is alone (`alone` in `framework/edge/src/node.rs`, `AppdApp(alone:node:)` in `sdk/swift`, ADR 144).
Whether and how that becomes a part of appd is not decided.
