---
title: Your first app
description: Build a small lending library out of two components, change one while it runs, and take the other away again.
video:
  name: first-app
  title: Two components, and one of them changes
  shows: The code of a component that knows who has which book. Ada borrows Middlemarch. The component is changed to ask others before it lends a book, and while it runs the new version takes over. Ada still has her book. A second component is added, which keeps a book for somebody. Emma is kept for Maya, and when Ada asks for it, the first component refuses.
needs: [command]
---

In this tutorial we'll build the beginning of a library's application: it knows who has which book. We'll write it as two components, and see what makes appd different along the way:

- one component is changed while the application runs, and what it stored stays;
- a second one changes what the first one does, without a line of the first being touched for it;
- when the second is removed, nothing of it is left behind.

There are no screens in it yet. We'll talk to the library with `curl`, and [the next tutorial](/tutorials/screens/) adds them.

You'll need a Mac, a Linux machine, or [Windows with WSL](/guides/install/#on-windows). You can write the components in Rust, Go or Kotlin: pick one at the top of the page, or in the menu on a phone, and every page shows that one. You can follow along without knowing it.

## Get appd

Install appd with its script, or [in another way](/guides/install/):

```sh
curl -fsSL https://github.com/nimbusxr/appd/releases/latest/download/install.sh | sh
```

If it says at the end that this terminal does not look there yet, type the command it gives you.

:::rust
The components need [Rust](https://rustup.rs), and what lets it build for WebAssembly:

```sh
rustup target add wasm32-unknown-unknown
```
:::

:::go
The components need [Go](https://go.dev/dl/), 1.26 or newer. This says which one you have:

```sh
go version
```
:::

:::kotlin
The components need [Gradle](https://gradle.org/install/), 9 or newer, and a JDK, 17 or newer. Kotlin itself is fetched by Gradle. This says which ones you have:

```sh
gradle --version
```
:::

## Write a component

A component is a folder with a manifest and some code. Ours keeps the loans. We make a folder for the application, and one for the component in it:

```sh rust
mkdir -p library/loans/src
cd library
```

```sh go
mkdir -p library/loans
cd library
```

```sh kotlin
mkdir -p library/loans/src/wasmWasiMain/kotlin
cd library
```

The manifest says what the component is, before any of it runs. Create `component.json` in `loans`:

```json title="library/loans/component.json"
{
  "name": "loans",
  "version": "1.0.0",
  "routes": [
    { "method": "POST", "path": "/loans", "entrypoint": "Lend" },
    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" }
  ],
  "entities": {
    "loan": { "schema": 1 }
  }
}
```

It answers two addresses, and it keeps one kind of record: a `loan`. Each loan will be a small object of its own, with its own storage, and it does one thing at a time. When two people want the same book in the same moment, one of them is first.

:::rust
A Rust project needs a `Cargo.toml`:

```toml title="library/loans/Cargo.toml"
[package]
name = "loans"
version = "0.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
appd = { git = "https://github.com/nimbusxr/appd" }
```
:::

:::go
A Go project needs a `go.mod`. Go writes it, and fetches the SDK:

```sh
cd loans
go mod init loans
go get github.com/nimbusxr/appd/sdk/go
cd ..
```
:::

:::kotlin
A Kotlin project needs a `build.gradle.kts`:

```kotlin title="library/loans/build.gradle.kts"
plugins { kotlin("multiplatform") version "2.5.0" }

repositories { mavenCentral() }

kotlin {
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)
    wasmWasi { binaries.executable() }
    sourceSets.commonMain.dependencies {
        implementation("us.nimbusxr.appd:component:0.1.+")
    }
}
```
:::

And this is the code:

```rust title="library/loans/src/lib.rs"
//! Who has which book.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // POST /loans
        ("Lend", _) => {
            let sent = r.http();
            let (book, to) = (sent.text("book")?, sent.text("to")?);
            created(entity("loan", &book, "lend", json!([to]))?)
        }
        // GET /loans/:book
        ("Look", _) => {
            let book = r.http().param("book");
            ok(entity("loan", &book, "look", json!([]))?)
        }

        // What one loan does. `r.id` is the book it is about.
        ("entity:loan", "lend") => {
            if let Some(who) = state::get("to") {
                return refuse(409, format!("{} has it", text(&who)));
            }
            state::put("to", r.arg(0));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "look") => {
            Ok(json!({ "book": r.id, "to": state::get("to") }))
        }
        _ => unknown(r),
    }
}
```

```go title="library/loans/main.go"
// Who has which book.
package main

import appd "github.com/nimbusxr/appd/sdk/go"

func init() { appd.Handle(handle) }
func main() {}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// POST /loans
	case "Lend":
		book, err := r.HTTP().Text("book")
		if err != nil {
			return nil, err
		}
		to, err := r.HTTP().Text("to")
		if err != nil {
			return nil, err
		}
		loan, err := appd.Entity[any]("loan", book, "lend", to)
		if err != nil {
			return nil, err
		}
		return appd.Created(loan)
	// GET /loans/:book
	case "Look":
		book := r.HTTP().Param("book")
		loan, err := appd.Entity[any]("loan", book, "look")
		if err != nil {
			return nil, err
		}
		return appd.OK(loan)

	// What one loan does. `r.ID` is the book it is about.
	case "entity:loan":
		switch r.Method {
		case "lend":
			if who := appd.Get[string]("to"); who != "" {
				return nil, appd.Refuse(409, "%s has it", who)
			}
			to := appd.Arg[string](r, 0)
			appd.Put("to", to)
			return map[string]any{"book": r.ID, "to": to}, nil
		case "look":
			to := appd.Get[any]("to")
			return map[string]any{"book": r.ID, "to": to}, nil
		}
	}
	return appd.Unknown(r)
}
```

```kotlin title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
// Who has which book.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // POST /loans
        "Lend" -> {
            val book = r.http.text("book")
            val to = r.http.text("to")
            created(entity("loan", book, "lend", to))
        }
        // GET /loans/:book
        "Look" -> ok(entity("loan", r.http.param("book"), "look"))

        // What one loan does. `r.id` is the book it is about.
        "entity:loan" -> when (r.method) {
            "lend" -> {
                val who = state["to"]
                if (!who.none) refuse(409, "${who.text} has it")
                state["to"] = r.arg(0)
                obj("book" to r.id, "to" to r.arg(0))
            }
            "look" -> obj("book" to r.id, "to" to state["to"])
            else -> unknown(r)
        }
        else -> unknown(r)
    }
}

fun main() {}
```

There is one function, and everything the component is asked arrives in it. A request for `POST /loans` comes as `Lend`, because the manifest says so. `Lend` takes a book and a name from what was sent, which is refused where one of them is missing. Then it asks the loan of that book to `lend` itself. That comes to the same function as `entity:loan`. Only there can anything be kept, with :rust[`state`]:go[`Put` and `Get`]:kotlin[`state`]: it is what this one loan remembers.

## Make it an application

What an application is made of is said in a file of its own, the composition:

```yaml title="library/library.yaml"
application: library
components:
  loans: 1.0.0
```

Start it, in the folder this file is in:

```sh stays
appd dev
```

The first time takes longer, because what the component is built with is fetched and built too. Then it runs, and appd says so:

```console
Listening on http://127.0.0.1:8787
Listening on http://127.0.0.1:8786
[appd] library is at http://127.0.0.1:8787/library (… s)
  main/loans   loans@1.0.0   active
```

Applications answer at the first address. The second is for managing them. What the library keeps is in a folder `.appd` beside our files.

Leave it running, and open a second terminal in the same folder.

The library's addresses begin with its name and `main`, the part of it our component is in. Lend a book to Ada:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "middlemarch", "to": "Ada"}'
```

```console
{
  "book": "middlemarch",
  "to": "Ada"
}
```

appd answers in one line. These pages break it up, so that it is easier to read. If you have `jq`, put `| jq` behind the command and you see the same.

Maya wants it too:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "middlemarch", "to": "Maya"}'
```

```console
{
  "error": {
    "code": "REFUSED",
    "message": "Ada has it"
  }
}
```

## Let others have a say

Some books are kept for somebody, and may not go to anyone else. We could teach `loans` about that. But it may be another team that looks after it, or another library that does not want it at all. So `loans` only learns that there may be rules, and asks each of them before it lends a book.

Say in the manifest what `loans` offers:

```json title="library/loans/component.json" {4-10}
{
  "name": "loans",
  "version": "1.0.0",
  "provides": {
    "loans": {
      "version": "1.0.0",
      "entrypoint": "Loans",
      "operations": { "rule": {} }
    }
  },
  "routes": [
    { "method": "POST", "path": "/loans", "entrypoint": "Lend" },
    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" }
  ],
  "entities": {
    "loan": { "schema": 1 }
  }
}
```

And in the code, ask them:

```rust title="library/loans/src/lib.rs" {12-14}
//! Who has which book.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // POST /loans
        ("Lend", _) => {
            let sent = r.http();
            let (book, to) = (sent.text("book")?, sent.text("to")?);
            for rule in entries("loans", "rule")? {
                invoke_entry("loans", &rule, "may", json!([book, to]))?;
            }
            created(entity("loan", &book, "lend", json!([to]))?)
        }
        // GET /loans/:book
        ("Look", _) => {
            let book = r.http().param("book");
            ok(entity("loan", &book, "look", json!([]))?)
        }

        // What one loan does. `r.id` is the book it is about.
        ("entity:loan", "lend") => {
            if let Some(who) = state::get("to") {
                return refuse(409, format!("{} has it", text(&who)));
            }
            state::put("to", r.arg(0));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "look") => {
            Ok(json!({ "book": r.id, "to": state::get("to") }))
        }
        _ => unknown(r),
    }
}
```

```go title="library/loans/main.go" {21-30}
// Who has which book.
package main

import appd "github.com/nimbusxr/appd/sdk/go"

func init() { appd.Handle(handle) }
func main() {}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// POST /loans
	case "Lend":
		book, err := r.HTTP().Text("book")
		if err != nil {
			return nil, err
		}
		to, err := r.HTTP().Text("to")
		if err != nil {
			return nil, err
		}
		rules, err := appd.Entries("loans", "rule")
		if err != nil {
			return nil, err
		}
		for _, rule := range rules {
			_, err := appd.Invoke[any]("loans", rule, "may", book, to)
			if err != nil {
				return nil, err
			}
		}
		loan, err := appd.Entity[any]("loan", book, "lend", to)
		if err != nil {
			return nil, err
		}
		return appd.Created(loan)
	// GET /loans/:book
	case "Look":
		book := r.HTTP().Param("book")
		loan, err := appd.Entity[any]("loan", book, "look")
		if err != nil {
			return nil, err
		}
		return appd.OK(loan)

	// What one loan does. `r.ID` is the book it is about.
	case "entity:loan":
		switch r.Method {
		case "lend":
			if who := appd.Get[string]("to"); who != "" {
				return nil, appd.Refuse(409, "%s has it", who)
			}
			to := appd.Arg[string](r, 0)
			appd.Put("to", to)
			return map[string]any{"book": r.ID, "to": to}, nil
		case "look":
			to := appd.Get[any]("to")
			return map[string]any{"book": r.ID, "to": to}, nil
		}
	}
	return appd.Unknown(r)
}
```

```kotlin title="library/loans/src/wasmWasiMain/kotlin/Loans.kt" {15-17}
// Who has which book.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // POST /loans
        "Lend" -> {
            val book = r.http.text("book")
            val to = r.http.text("to")
            for (rule in entries("loans", "rule")) {
                invoke("loans", rule, "may", book, to)
            }
            created(entity("loan", book, "lend", to))
        }
        // GET /loans/:book
        "Look" -> ok(entity("loan", r.http.param("book"), "look"))

        // What one loan does. `r.id` is the book it is about.
        "entity:loan" -> when (r.method) {
            "lend" -> {
                val who = state["to"]
                if (!who.none) refuse(409, "${who.text} has it")
                state["to"] = r.arg(0)
                obj("book" to r.id, "to" to r.arg(0))
            }
            "look" -> obj("book" to r.id, "to" to state["to"])
            else -> unknown(r)
        }
        else -> unknown(r)
    }
}

fun main() {}
```

Save both files. `appd dev` builds the component again, which takes :rust[about a second]:go[less than a second]:kotlin[about ten seconds], puts it in the place of the one that ran, and says so in the first terminal:

```console stays
[appd] library has the new loans (… s)
```

The library was open all the time, and Ada still has the book:

```sh
curl http://127.0.0.1:8787/library/main/loans/middlemarch
```

```console
{
  "book": "middlemarch",
  "to": "Ada"
}
```

## Add a second component

`holds` keeps a book for somebody. It gets a folder too:

```sh rust
mkdir -p holds/src
```

```toml title="library/holds/Cargo.toml"
[package]
name = "holds"
version = "0.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
appd = { git = "https://github.com/nimbusxr/appd" }
```

```sh go
mkdir holds
cd holds
go mod init holds
go get github.com/nimbusxr/appd/sdk/go
cd ..
```

```sh kotlin
mkdir -p holds/src/wasmWasiMain/kotlin
```

```kotlin title="library/holds/build.gradle.kts"
plugins { kotlin("multiplatform") version "2.5.0" }

repositories { mavenCentral() }

kotlin {
    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)
    wasmWasi { binaries.executable() }
    sourceSets.commonMain.dependencies {
        implementation("us.nimbusxr.appd:component:0.1.+")
    }
}
```

```rust title="library/holds/src/lib.rs"
//! Keeps a book for somebody.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // When this component starts: "ask me before you lend a book".
        ("activate", _) => {
            register("loans", "rule", "held", json!({}), Some("Rule"))?;
            Ok(Value::Null)
        }
        // `loans` asks: may this book go to this person?
        ("Rule", "may") => {
            let (book, to) = (text(r.arg(0)), r.arg(1));
            let held = entity("hold", &book, "look", json!([]))?;
            if !held.is_null() && held != *to {
                return refuse(409, format!("kept for {}", text(&held)));
            }
            Ok(Value::Null)
        }
        // POST /holds
        ("Hold", _) => {
            let sent = r.http();
            let (book, who) = (sent.text("book")?, sent.text("for")?);
            created(entity("hold", &book, "keep", json!([who]))?)
        }

        // What one hold does.
        ("entity:hold", "keep") => {
            state::put("for", r.arg(0));
            Ok(json!({ "book": r.id, "for": r.arg(0) }))
        }
        ("entity:hold", "look") => {
            Ok(state::get("for").unwrap_or(Value::Null))
        }
        _ => unknown(r),
    }
}
```

```go title="library/holds/main.go"
// Keeps a book for somebody.
package main

import appd "github.com/nimbusxr/appd/sdk/go"

func init() { appd.Handle(handle) }
func main() {}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// When this component starts: "ask me before you lend a book".
	case "activate":
		says := map[string]any{}
		return nil, appd.Register("loans", "rule", "held", says, "Rule")
	// `loans` asks: may this book go to this person?
	case "Rule":
		book, to := appd.Arg[string](r, 0), appd.Arg[string](r, 1)
		held, err := appd.Entity[string]("hold", book, "look")
		if err != nil {
			return nil, err
		}
		if held != "" && held != to {
			return nil, appd.Refuse(409, "kept for %s", held)
		}
		return nil, nil
	// POST /holds
	case "Hold":
		book, err := r.HTTP().Text("book")
		if err != nil {
			return nil, err
		}
		who, err := r.HTTP().Text("for")
		if err != nil {
			return nil, err
		}
		hold, err := appd.Entity[any]("hold", book, "keep", who)
		if err != nil {
			return nil, err
		}
		return appd.Created(hold)

	// What one hold does.
	case "entity:hold":
		switch r.Method {
		case "keep":
			who := appd.Arg[string](r, 0)
			appd.Put("for", who)
			return map[string]any{"book": r.ID, "for": who}, nil
		case "look":
			return appd.Get[string]("for"), nil
		}
	}
	return appd.Unknown(r)
}
```

```kotlin title="library/holds/src/wasmWasiMain/kotlin/Holds.kt"
// Keeps a book for somebody.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // When this component starts: "ask me before you lend a book".
        "activate" -> register("loans", "rule", "held", obj(), "Rule")
        // `loans` asks: may this book go to this person?
        "Rule" -> {
            val held = entity("hold", r.arg(0).text, "look")
            if (!held.none && held != r.arg(1)) {
                refuse(409, "kept for ${held.text}")
            }
        }
        // POST /holds
        "Hold" -> {
            val book = r.http.text("book")
            val who = r.http.text("for")
            created(entity("hold", book, "keep", who))
        }

        // What one hold does.
        "entity:hold" -> when (r.method) {
            "keep" -> {
                state["for"] = r.arg(0)
                obj("book" to r.id, "for" to r.arg(0))
            }
            "look" -> state["for"]
            else -> unknown(r)
        }
        else -> unknown(r)
    }
}

fun main() {}
```

:rust[`register`]:go[`Register`]:kotlin[`register`] is how one component adds to another. Here it adds a rule to `loans`, and says that `Rule` answers for it.

:::tip[When there are many]
The empty :rust[`json!({})`]:go[`says`]:kotlin[`obj()`] has room for what `holds` wants to say about its rule. If hundreds of rules are registered and you need three, `loans` can ask with :rust[`entries_where`]:go[`EntriesWhere`]:kotlin[`entriesWhere`] for those that say a certain thing there, such as `"shelf": "novels"`. The others are not even sent.
:::

The manifest comes last this time: `appd dev` takes a folder for a component once it has one. `holds` needs `loans`, and has something to do when it starts:

```json title="library/holds/component.json"
{
  "name": "holds",
  "version": "1.0.0",
  "requires": { "loans": "^1.0.0" },
  "activate": "Join",
  "routes": [
    { "method": "POST", "path": "/holds", "entrypoint": "Hold" }
  ],
  "entities": {
    "hold": { "schema": 1 }
  }
}
```

The first terminal says:

```console stays
[appd] library.yaml does not name holds yet (… s)
```

It is built, and nothing uses it. Name it in the composition:

```yaml title="library/library.yaml" {4}
application: library
components:
  loans: 1.0.0
  holds: 1.0.0
```

Now it runs:

```console stays
[appd] library is as library.yaml says now (… s)
  main/holds   holds@1.0.0   active
  main/loans   loans@1.0.0   active
```

Keep *Emma* for Maya:

```sh
curl -X POST http://127.0.0.1:8787/library/main/holds -d '{"book": "emma", "for": "Maya"}'
```

Now Ada cannot have it:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "emma", "to": "Ada"}'
```

```console
{
  "error": {
    "code": "REFUSED",
    "message": "kept for Maya"
  }
}
```

The answer came from `loans`, which knows nothing about holds. appd can show us how the two hang together:

```sh
appd wiring library
```

```console
main
  holds   holds@1.0.0   active
    uses      loans             from main/loans
    extends   loans rule held
    serves    POST /holds
  loans   loans@1.0.0   active
    provides   loans 1.0.0
                 rule             1 from 1 component
    serves     GET /loans/:book
               POST /loans
```

## Take it away again

Take the line out of the composition again:

```yaml title="library/library.yaml"
application: library
components:
  loans: 1.0.0
```

And it is gone:

```console stays
[appd] library is as library.yaml says now (… s)
  main/loans   loans@1.0.0   active
```

We never wrote anything that takes the rule out of `loans`. appd knew that it came from `holds`, and took it away with it, and the address `/holds` too. Ada gets the book:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "emma", "to": "Ada"}'
```

```console
{
  "book": "emma",
  "to": "Ada"
}
```

What `holds` had stored is still there. Put the line back, and *Emma* is kept for Maya as before.

## When something goes wrong

The first terminal says what it is, and what ran before goes on until you have put it right.

- **`loans was not built`**: the compiler says why, right above.
- **A component `waits for …`**: something it needs is not there, or is there in another version.

To begin from nothing again, stop appd with Ctrl+C and start it with `appd dev --fresh`.

## Versions

We left every version at 1.0.0, however often we changed something. That is what `appd dev` is for, and it is so nowhere else: on a host that people use, a version that was published never changes. When something is good enough for them, you raise the version in `component.json`, publish it with `appd publish`, name it in the composition, and run `appd apply`. [Releasing to some people first](/guides/rollout/) begins with that.

## What you've done

You built an application out of two components. You changed one while it was in use, let the other change what the first one does, and removed it without a trace.

- [Your first screens](/tutorials/screens/) goes on from here: the library gets a list of its books and a form to lend one, in a browser and on a phone.
- [How appd works](/explanations/how-it-works/) says what happened behind this.
- The guides go on with this library: [choosing your records](/guides/records/), [having something happen after a change](/guides/after/), [telling people as it happens](/guides/live/), [working without a connection](/guides/offline/) and [releasing to some people first](/guides/rollout/).
- [The component manifest](/references/manifest/) and [the composition](/references/composition/) say what else can be in the two files.
- [Limits](/explanations/limits/) has the numbers, for when you build something bigger.
