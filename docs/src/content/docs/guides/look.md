---
title: A look of your own
description: Give an application its own colors, letters and buttons, with building blocks alone, with a design team's package, or with a component that draws for all the others.
video:
  name: a-look-of-its-own
  title: A look of its own
  shows: The library in a browser and on a phone. One file is given other colors and other letters, and both screens have them a moment later. No component was built again. Then the design team releases another version of the component that draws the covers, and the covers are new on both.
---

An app gives nothing a look. How a screen looks is said by the components that draw it, in building blocks. So a look of your own needs no new app, and nobody's permission: you say it, in one of four places.

1. **For everything at once**: the colors and letters of the application, in its composition.
2. **Block by block**, in the component whose screen it is.
3. **From a package**: functions that a design team wrote, and that you call.
4. **From a component** that draws for the others.

None of them is the proper one. They all end in the same [blocks](/references/blocks/), no app can tell them apart, and one screen can have something of each. This guide does all four, with the library from [Your first screens](/tutorials/screens/). `appd dev` runs in one terminal, and a second one is open in the folder `library`. Keep the list of books open, in a browser, on a phone or on both.

## Colors and letters, for everything at once

```yaml title="library/library.yaml" {6-14}
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config:
      brand: Library
      home: books
      accent: "#7a2e1d"
      theme:
        soft: "#8a6d5c"
        textStyle:
          largeTitle: { fontFamily: serif }
          headline: { fontFamily: serif }
    embed: false
  books: 1.0.0
  loans: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
  main/books   books@1.0.0   active
  main/desk    shell@1.0.0   active
  main/loans   loans@1.0.0   active
```

Open a book: its title has serifs now, and "Lend it" is dark red. No component was changed: none of them names the color of a button. They say `accent` for its color, and `LargeTitle` for the letters of a title.

- **The colors** are `ink` for letters, `soft` for those that matter less, `paper` for what they stand on, `line`, `accent`, `onAccent` for letters on the accent, and `danger`. A value can be two colors, `"light-dark(#111111, #f4f3f0)"`: the second is for a phone that is set to dark, and for a web app whose CSS says `color-scheme: light dark`. `accent` stands beside the theme and is always one color, written as `"#7a2e1d"`: anything else, a name like `green` for one, counts as not said.
- **The letters** are `largeTitle`, `title`, `headline`, `body` and `caption`. Each can have any of the words for text, such as `fontSize`, `fontWeight` or `letterSpacing`.

What you leave out stays as it is.

## A button from blocks alone

A button is words that can be pressed. All the rest is style, and that is yours. We draw one in `loans`, and no longer take the one from the package:

```diff lang="rust" title="library/loans/src/lib.rs"
-use appd::{blocks::post, screens::*, *};
-use pieces::blocks::{button, field};
+use appd::{blocks::*, screens::*, text, *};
+use pieces::blocks::field;
```

```diff lang="rust" title="library/loans/src/lib.rs"
+/// How a button of ours looks.
+fn button(label: &str, press: Press) -> Block {
+    blocks::text(label)
+        .press(press)
+        .role(Role::Button)
+        .style(style! {
+            text_style: Headline, color: "accent", align_self: Start,
+            padding_x: 22, padding_y: 12,
+            border_width: 2, border_color: "accent",
+            border_radius: 24,
+        })
+        .when(Pressed, style! {
+            background: "accent", color: "onAccent",
+        })
+        .when(Sending, style! { opacity: 0.5 })
+        .transition(120)
+}
+
 fn handle(r: &Request) -> Result {
```

```diff lang="go" title="library/loans/main.go"
 	appd "github.com/nimbusxr/appd/sdk/go"
+	"github.com/nimbusxr/appd/sdk/go/blocks"
 	. "github.com/nimbusxr/appd/sdk/go/screens"
 …
+// How a button of ours looks.
+func button(label string, press Press) Block {
+	return Text(label).
+		Press(press).
+		Role(blocks.Button).
+		Style(blocks.Style{
+			TextStyle: new(blocks.Headline), Color: new("accent"),
+			AlignSelf: new(blocks.Start),
+			PaddingX:  new(22.0), PaddingY: new(12.0),
+			BorderWidth: new(2.0), BorderColor: new("accent"),
+			BorderRadius: new(24.0),
+		}).
+		When(Is(blocks.Pressed), blocks.Style{
+			Background: new("accent"), Color: new("onAccent"),
+		}).
+		When(Is(blocks.Sending), blocks.Style{Opacity: new(0.5)}).
+		Transition(120)
+}
+
 func handle(r *appd.Request) (any, error) {
 …
-			pieces.Button("Lend it", lend.Done("Lent to {to}")),
+			button("Lend it", lend.Done("Lent to {to}")),
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
-import pieces.blocks.button
 import pieces.blocks.field
 …
+/** How a button of ours looks. */
+fun button(label: String, press: Press) = text(label)
+    .press(press)
+    .role(Role.Button)
+    .style(Style(
+        textStyle = TextStyle.Headline, color = "accent",
+        alignSelf = Align.Start, paddingX = 22.0, paddingY = 12.0,
+        borderWidth = 2.0, borderColor = "accent",
+        borderRadius = 24.0,
+    ))
+    .on(StateName.Pressed, Style(
+        background = "accent", color = "onAccent",
+    ))
+    .on(StateName.Sending, Style(opacity = 0.5))
+    .transition(120.0)
+
 @WasmExport("appd_handle")
```

```console stays
[appd] library has the new loans (… s)
```

Open a book that nobody has. The button is an outline now, and fills while you press it.

- **:rust[`when`]:go[`When`]:kotlin[`on`]** says how something looks while something is so. `Pressed` and `Sending` are two of these states. The others are `Hover`, `Focused`, `Disabled`, `Refused`, and `Away` for no connection.
- **:rust[`transition`]:go[`Transition`]:kotlin[`transition`]** is how many milliseconds it takes from one look to the other.
- **:rust[`role`]:go[`Role`]:kotlin[`role`]** is for people who hear the screen: they are told that this is a button. Where one of several is to be chosen, each has :rust[`Role::Radio`]:go[`blocks.Radio`]:kotlin[`Role.Radio`], and the column around them a :rust[`label`]:go[`Label`]:kotlin[`label`] that says what is chosen: people hear which one it is, and the arrow keys go from one to the next.

[The reference](/references/blocks/) has all the words. The :rust[`button`]:go[`Button`]:kotlin[`button`] we had until now is the same kind of function, with another style.

## From a design team's package

Some things are more work. A sheet that comes up from the lower edge, follows the finger and closes when it is pulled down is about ten blocks that have to fit together. You can write that yourself as well. But if several teams need it, one of them writes it, and the others call a function.

`pieces`, which :rust[`field`]:go[`Field`]:kotlin[`field`] is from, is such a package. It also has a :rust[`sheet`]:go[`Sheet`]:kotlin[`sheet`]. Let's put the form into it:

```diff lang="rust" title="library/loans/src/lib.rs"
-use pieces::blocks::field;
+use pieces::blocks::{field, sheet};
```

```diff lang="rust" title="library/loans/src/lib.rs"
             show([
-                field("to", "Who takes it?"),
-                button("Lend it", lend.done("Lent to {to}")),
+                button("Lend it", put("lend", 0)),
+                sheet("lend", "Lend this book", [
+                    field("to", "Who takes it?"),
+                    button("Lend it", lend.done("Lent to {to}")),
+                ]),
             ])
```

```diff lang="go" title="library/loans/main.go"
 		return Show(
-			pieces.Field("to", "Who takes it?"),
-			button("Lend it", lend.Done("Lent to {to}")),
+			button("Lend it", Put("lend", 0)),
+			pieces.Sheet("lend", "Lend this book",
+				pieces.Field("to", "Who takes it?"),
+				button("Lend it", lend.Done("Lent to {to}")),
+			),
 		)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
 import pieces.blocks.field
+import pieces.blocks.sheet
 …
             else show(
-                field("to", "Who takes it?"),
-                button("Lend it", lend.done("Lent to {to}")),
+                button("Lend it", put("lend", 0)),
+                sheet(
+                    "lend", "Lend this book",
+                    field("to", "Who takes it?"),
+                    button("Lend it", lend.done("Lent to {to}")),
+                ),
             )
```

```console stays
[appd] library has the new loans (… s)
```

![The screen of a book on a phone, with a sheet over its lower half: a field "Who takes it?" and an outlined button "Lend it".](../../../assets/screens/sheet.png)

The first button only puts a value: `lend` is 0 now, and the sheet is there while it is below 1. Pulling the sheet down brings it back to 1. All this happens in the app, and no component is asked.

The sheet and the field are the package's, the button in it is ours. Neither knows of the other.

There is nothing special about `pieces`: it is an ordinary :rust[Rust]:go[Go]:kotlin[Kotlin] package, and its functions give back a `Block`. Your design team can publish one under its own name, begin with a copy of this one (it is in [`starters/pieces`](https://github.com/nimbusxr/appd/tree/main/starters/pieces)), or do without. Whoever calls a function can still change what comes back: :rust[`field(…).style(style! { max_width: 320 })`]:go[`Field(…).Style(blocks.Style{MaxWidth: new(320.0)})`]:kotlin[`field(…).style(Style(maxWidth = 320.0))`] adds to what the package said.

## From a component that draws for the others

A function goes into each component when it is built. So when the package changes, each team takes the new one when it likes. Sometimes you want the opposite: covers that look the same everywhere, and that one team changes for all.

Then drawing them is the work of a component. It offers `cover.ui`, and draws a cover for whatever book it is told of:

```sh rust
mkdir -p covers/src
```

```toml title="library/covers/Cargo.toml"
[package]
name = "covers"
version = "0.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
appd = { git = "https://github.com/nimbusxr/appd" }
```

```sh go
mkdir covers
cd covers
go mod init covers
go get github.com/nimbusxr/appd/sdk/go
cd ..
```

```sh kotlin
mkdir -p covers/src/wasmWasiMain/kotlin
```

```kotlin title="library/covers/build.gradle.kts"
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

Its code has one function that says how a cover looks:

```rust title="library/covers/src/lib.rs"
//! How a book looks, wherever one is shown.
use appd::{blocks::{text, *}, text as words, *};

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // One for each of these: { "title", "author", "color" }
        ("Draw", "covers") => {
            draw_each(r.arg(0), |book| Ok(cover(book)))
        }
        _ => unknown(r),
    }
}

fn cover(book: &Value) -> Block {
    column([
        text(words(&book["title"]))
            .style(style! { text_style: Headline, font_size: 20 }),
        text(words(&book["author"])).style(style! { opacity: 0.8 }),
    ])
    .style(style! {
        height: 210, padding: 18, gap: 4,
        justify_content: SpaceBetween, border_radius: 6,
        background: words(&book["color"]),
        color: "#ffffff",
    })
    .when(Pressed, style! { scale: 0.96 })
    .transition(120)
}
```

```go title="library/covers/main.go"
// How a book looks, wherever one is shown.
package main

import (
	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
	. "github.com/nimbusxr/appd/sdk/go/screens"
)

func init() { appd.Handle(handle) }
func main() {}

type book struct {
	Title  string `json:"title"`
	Author string `json:"author"`
	Color  string `json:"color"`
}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// One for each of these: { "title", "author", "color" }
	case "Draw":
		return DrawEach(r, 0, func(b book) (Block, error) {
			return cover(b), nil
		})
	}
	return appd.Unknown(r)
}

func cover(b book) Block {
	return Column(
		Text(b.Title).Style(blocks.Style{
			TextStyle: new(blocks.Headline), FontSize: new(20.0),
		}),
		Text(b.Author).Style(blocks.Style{Opacity: new(0.8)}),
	).
		Style(blocks.Style{
			Height: new(210.0), Padding: new(18.0), Gap: new(4.0),
			JustifyContent: new(blocks.SpaceBetween),
			BorderRadius:   new(6.0),
			Background:     &b.Color,
			Color:          new("#ffffff"),
		}).
		When(Is(blocks.Pressed), blocks.Style{Scale: new(0.96)}).
		Transition(120)
}
```

```kotlin title="library/covers/src/wasmWasiMain/kotlin/Covers.kt"
// How a book looks, wherever one is shown.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import appd.blocks.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport
import kotlinx.serialization.json.JsonElement

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // One for each of these: { "title", "author", "color" }
        "Draw" -> drawEach(r.arg(0)) { cover(it) }
        else -> unknown(r)
    }
}

fun cover(book: JsonElement) = column(
    text(book["title"].text).style(Style(
        textStyle = TextStyle.Headline, fontSize = 20.0,
    )),
    text(book["author"].text).style(Style(opacity = 0.8)),
)
    .style(Style(
        height = 210.0, padding = 18.0, gap = 4.0,
        justifyContent = Align.SpaceBetween, borderRadius = 6.0,
        background = book["color"].text,
        color = "#ffffff",
    ))
    .on(StateName.Pressed, Style(scale = 0.96))
    .transition(120.0)

fun main() {}
```

```json title="library/covers/component.json"
{
  "name": "covers",
  "version": "1.0.0",
  "provides": {
    "cover.ui": { "version": "1.0.0", "entrypoint": "Draw" }
  }
}
```

`books` no longer draws covers. It asks for one for each book, and makes each of them the way to its screen:

```diff lang="rust" title="library/books/src/lib.rs"
-use appd::{blocks::{text, *}, screens::*, *};
+use appd::{blocks::{text, *}, screens::*, text as words, *};
 …
-            let all = BOOKS.map(|(id, title, author, color)| {
-                let way = to("book", &[("id", id)]);
-                entry(title, author, color).press(way)
-            });
+            let books = BOOKS.map(|(_, title, author, color)| json!({
+                "title": title, "author": author, "color": color,
+            }));
+            let covers = drawn_by("cover.ui", "covers", &books, |it| {
+                text(words(&it["title"]))
+            });
+            let all: Vec<_> = covers.into_iter().zip(BOOKS)
+                .map(|(it, book)| {
+                    it.press(to("book", &[("id", book.0)]))
+                })
+                .collect();
 …
-
-/// One book in the list.
-fn entry(title: &str, author: &str, color: &str) -> Block {
-    column([
-        text(title)
-            .style(style! { text_style: Headline, font_size: 20 }),
-        text(author).style(style! { opacity: 0.8 }),
-    ])
-    .style(style! {
-        height: 190, padding: 18, gap: 4, justify_content: End,
-        border_radius: 18, background: color, color: "#ffffff",
-    })
-    .when(Pressed, style! { scale: 0.96 })
-    .transition(120)
-}
```

```diff lang="go" title="library/books/main.go"
-type book struct{ ID, Title, Author, Color string }
+type book struct {
+	ID     string `json:"id"`
+	Title  string `json:"title"`
+	Author string `json:"author"`
+	Color  string `json:"color"`
+}
 …
-		var all []Block
-		for _, b := range books {
+		all := DrawnBy("cover.ui", "covers", books, func(b book) Block {
+			return Text(b.Title)
+		})
+		for i, b := range books {
 			way := To("book", map[string]string{"id": b.ID})
-			all = append(all, entry(b).Press(way))
+			all[i] = all[i].Press(way)
 		}
 …
-
-// One book in the list.
-func entry(b book) Block {
-	return Column(
-		Text(b.Title).Style(blocks.Style{
-			TextStyle: new(blocks.Headline), FontSize: new(20.0),
-		}),
-		Text(b.Author).Style(blocks.Style{Opacity: new(0.8)}),
-	).
-		Style(blocks.Style{
-			Height: new(190.0), Padding: new(18.0), Gap: new(4.0),
-			JustifyContent: new(blocks.End), BorderRadius: new(18.0),
-			Background: &b.Color, Color: new("#ffffff"),
-		}).
-		When(Is(blocks.Pressed), blocks.Style{Scale: new(0.96)}).
-		Transition(120)
-}
```

```diff lang="kotlin" title="library/books/src/wasmWasiMain/kotlin/Books.kt"
-            val all = books.map {
-                entry(it).press(to("book", "id" to it.id))
-            }
+            val said = books.map { obj(
+                "title" to it.title, "author" to it.author,
+                "color" to it.color,
+            ) }
+            val drawn = drawnBy("cover.ui", "covers", said) {
+                text(it["title"].text)
+            }
+            val all = drawn.zip(books) { cover, book ->
+                cover.press(to("book", "id" to book.id))
+            }
 …
-/** One book in the list. */
-fun entry(book: Book) = column(
-    text(book.title).style(Style(
-        textStyle = TextStyle.Headline, fontSize = 20.0,
-    )),
-    text(book.author).style(Style(opacity = 0.8)),
-)
-    .style(Style(
-        height = 190.0, padding = 18.0, gap = 4.0,
-        justifyContent = Align.End, borderRadius = 18.0,
-        background = book.color, color = "#ffffff",
-    ))
-    .on(StateName.Pressed, Style(scale = 0.96))
-    .transition(120.0)
-
 fun main() {}
```

```diff lang="json" title="library/books/component.json"
-  "requires": { "desk.ui": "^1.0.0" },
+  "requires": { "desk.ui": "^1.0.0", "cover.ui": "^1.0.0" },
```

```yaml title="library/library.yaml" {16}
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config:
      brand: Library
      home: books
      accent: "#7a2e1d"
      theme:
        soft: "#8a6d5c"
        textStyle:
          largeTitle: { fontFamily: serif }
          headline: { fontFamily: serif }
    embed: false
  covers: 1.0.0
  books: 1.0.0
  loans: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
…
```

The covers are those of `covers` now. Change one thing about them, such as the color of the letters:

```diff lang="rust" title="library/covers/src/lib.rs"
-        color: "#ffffff",
+        color: "#f3dfc1",
```

```diff lang="go" title="library/covers/main.go"
-			Color:          new("#ffffff"),
+			Color:          new("#f3dfc1"),
```

```diff lang="kotlin" title="library/covers/src/wasmWasiMain/kotlin/Covers.kt"
-        color = "#ffffff",
+        color = "#f3dfc1",
```

```console stays
[appd] library has the new covers (… s)
```

![The list of books in a browser and on a phone: covers in four colors, with titles in serifs at the top and authors at the bottom.](../../../assets/screens/own-look.png)

Only `covers` was built. The books changed wherever one is shown, in every component that asks for `cover.ui`, and in the browser and on the phone alike.

The last thing that `books` gives to :rust[`drawn_by`]:go[`DrawnBy`]:kotlin[`drawnBy`] is what stands there if `covers` breaks down: the title alone. So nobody's screen is empty because of the looks. `covers` is asked once for the whole list, and not once for each book.

## Another look for some people first

You would like to know whether people prefer white letters before everybody gets them. A new look can be [tried on some of them](/guides/rollout/), but not in `covers`: the others call it, so there is one of it for everybody.

So split the work. `covers` only decides who draws, and hands on what it was asked:

```rust title="library/covers/src/lib.rs"
//! How a book looks, wherever one is shown.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // Whoever has added a drawing draws it.
        ("Draw", "covers") => {
            let drawings = entries("cover.ui", "drawing")?;
            match drawings.first() {
                Some(it) => hand_on(r, "cover.ui", it, "covers"),
                None => refuse(404, "nobody draws covers"),
            }
        }
        _ => unknown(r),
    }
}
```

```go title="library/covers/main.go"
// How a book looks, wherever one is shown.
package main

import appd "github.com/nimbusxr/appd/sdk/go"

func init() { appd.Handle(handle) }
func main() {}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// Whoever has added a drawing draws it.
	case "Draw":
		drawings, err := appd.Entries("cover.ui", "drawing")
		if err != nil {
			return nil, err
		}
		if len(drawings) == 0 {
			return nil, appd.Refuse(404, "nobody draws covers")
		}
		return appd.HandOn(r, "cover.ui", drawings[0], "covers")
	}
	return appd.Unknown(r)
}
```

```kotlin title="library/covers/src/wasmWasiMain/kotlin/Covers.kt"
// How a book looks, wherever one is shown.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // Whoever has added a drawing draws it.
        "Draw" -> {
            val drawing = entries("cover.ui", "drawing").firstOrNull()
                ?: refuse(404, "nobody draws covers")
            handOn(r, "cover.ui", drawing, "covers")
        }
        else -> unknown(r)
    }
}

fun main() {}
```

```diff lang="json" title="library/covers/component.json"
   "provides": {
-    "cover.ui": { "version": "1.0.0", "entrypoint": "Draw" }
+    "cover.ui": { "version": "1.0.0", "entrypoint": "Draw", "operations": { "drawing": {} } }
   }
```

```console stays
[appd] library has the new covers (… s)
```

At this moment nobody draws covers, and the list shows the titles alone. What draws them now is a component of its own. It has the function `cover` as it was, takes the color of the letters from its settings, and adds itself to `covers`:

```sh rust
mkdir -p paper/src
```

```toml title="library/paper/Cargo.toml"
[package]
name = "paper"
version = "0.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
appd = { git = "https://github.com/nimbusxr/appd" }
```

```sh go
mkdir paper
cd paper
go mod init paper
go get github.com/nimbusxr/appd/sdk/go
cd ..
```

```sh kotlin
mkdir -p paper/src/wasmWasiMain/kotlin
```

```kotlin title="library/paper/build.gradle.kts"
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

Its code:

```rust title="library/paper/src/lib.rs"
//! Covers like those of a paperback.
use appd::{blocks::{text, *}, text as words, *};

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register(
                "cover.ui", "drawing", "covers",
                json!({}), Some("Draw"),
            )?;
            Ok(Value::Null)
        }
        // One for each of these: { "title", "author", "color" }
        ("Draw", "covers") => {
            draw_each(r.arg(0), |book| Ok(cover(book)))
        }
        _ => unknown(r),
    }
}

fn cover(book: &Value) -> Block {
    column([
        text(words(&book["title"]))
            .style(style! { text_style: Headline, font_size: 20 }),
        text(words(&book["author"])).style(style! { opacity: 0.8 }),
    ])
    .style(style! {
        height: 210, padding: 18, gap: 4,
        justify_content: SpaceBetween, border_radius: 6,
        background: words(&book["color"]),
        color: words(&config()["letters"]),
    })
    .when(Pressed, style! { scale: 0.96 })
    .transition(120)
}
```

```go title="library/paper/main.go"
// Covers like those of a paperback.
package main

import (
	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
	. "github.com/nimbusxr/appd/sdk/go/screens"
)

func init() { appd.Handle(handle) }
func main() {}

type book struct {
	Title  string `json:"title"`
	Author string `json:"author"`
	Color  string `json:"color"`
}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	case "activate":
		return nil, appd.Register(
			"cover.ui", "drawing", "covers", Object{}, "Draw",
		)
	// One for each of these: { "title", "author", "color" }
	case "Draw":
		return DrawEach(r, 0, func(b book) (Block, error) {
			return cover(b), nil
		})
	}
	return appd.Unknown(r)
}

func cover(b book) Block {
	config := appd.Config[struct{ Letters string }]()
	return Column(
		Text(b.Title).Style(blocks.Style{
			TextStyle: new(blocks.Headline), FontSize: new(20.0),
		}),
		Text(b.Author).Style(blocks.Style{Opacity: new(0.8)}),
	).
		Style(blocks.Style{
			Height: new(210.0), Padding: new(18.0), Gap: new(4.0),
			JustifyContent: new(blocks.SpaceBetween),
			BorderRadius:   new(6.0),
			Background:     &b.Color,
			Color:          &config.Letters,
		}).
		When(Is(blocks.Pressed), blocks.Style{Scale: new(0.96)}).
		Transition(120)
}
```

```kotlin title="library/paper/src/wasmWasiMain/kotlin/Paper.kt"
// Covers like those of a paperback.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import appd.blocks.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport
import kotlinx.serialization.json.JsonElement

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        "activate" ->
            register("cover.ui", "drawing", "covers", obj(), "Draw")
        // One for each of these: { "title", "author", "color" }
        "Draw" -> drawEach(r.arg(0)) { cover(it) }
        else -> unknown(r)
    }
}

fun cover(book: JsonElement) = column(
    text(book["title"].text).style(Style(
        textStyle = TextStyle.Headline, fontSize = 20.0,
    )),
    text(book["author"].text).style(Style(opacity = 0.8)),
)
    .style(Style(
        height = 210.0, padding = 18.0, gap = 4.0,
        justifyContent = Align.SpaceBetween, borderRadius = 6.0,
        background = book["color"].text,
        color = config()["letters"].text,
    ))
    .on(StateName.Pressed, Style(scale = 0.96))
    .transition(120.0)

fun main() {}
```

```json title="library/paper/component.json"
{
  "name": "paper",
  "version": "1.0.0",
  "requires": { "cover.ui": "^1.0.0" },
  "activate": "Join"
}
```

In the composition, `paper` has a second side with white letters. One reader in ten gets it, and Ada, who is named:

```diff lang="yaml" title="library/library.yaml"
   covers: 1.0.0
+  paper:
+    artifact: paper@1.0.0
+    config: { letters: "#f3dfc1" }
+    variants:
+      white:
+        artifact: paper@1.0.0
+        config: { letters: "#ffffff" }
+        audience: { percent: 10, subjects: [ada] }
   books: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
…
```

As in [the guide on releasing](/guides/rollout/#for-one-person), the header `x-subject` says who asks as long as the library has nobody who signs people in. Ada gets white letters, and whoever is not known the ones from before:

```sh
curl -s "http://127.0.0.1:8787/library/main/desk/books?panel=list&part=blocks" -H 'x-subject: ada' | grep -o '"color":"#f[^"]*"' | head -1
curl -s "http://127.0.0.1:8787/library/main/desk/books?panel=list&part=blocks" | grep -o '"color":"#f[^"]*"' | head -1
```

```console
"color":"#ffffff"
"color":"#f3dfc1"
```

Neither `books` nor `covers` notices any of this. When you have decided, the better side becomes the only one, and the lines under `variants` go. A new version of `paper` is tried in the same way: name it as the `artifact` of the second side.

## Which one to take

- **You are one team.** Say the colors in the composition, and draw the rest in your components. You need no package.
- **Several teams draw the same things.** Put them into a package. Each team takes a new version when it builds its component the next time.
- **One team answers for how something looks.** Make it a component. A change is there for everybody at once, and only that team releases something.

You can begin with the first and go to the others later, one thing at a time. The apps stay as they are.
