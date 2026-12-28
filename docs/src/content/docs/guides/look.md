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
+            border_width: 2, border_color: "accent", border_radius: 24,
+        })
+        .when(Pressed, style! { background: "accent", color: "onAccent" })
+        .when(Sending, style! { opacity: 0.5 })
+        .transition(120)
+}
+
 fn handle(r: &Request) -> Result {
```

```console stays
[appd] library has the new loans (… s)
```

Open a book that nobody has. The button is an outline now, and fills while you press it.

- **`when`** says how something looks while something is so. `Pressed` and `Sending` are two of these states. The others are `Hover`, `Focused`, `Disabled`, `Refused`, and `Away` for no connection.
- **`transition`** is how many milliseconds it takes from one look to the other.
- **`role`** is for people who hear the screen: they are told that this is a button. Where one of several is to be chosen, each has `Role::Radio`, and the column around them a `label` that says what is chosen: people hear which one it is, and the arrow keys go from one to the next.

[The reference](/references/blocks/) has all the words. The `button` we had until now is the same kind of function, with another style.

## From a design team's package

Some things are more work. A sheet that comes up from the lower edge, follows the finger and closes when it is pulled down is about ten blocks that have to fit together. You can write that yourself as well. But if several teams need it, one of them writes it, and the others call a function.

`pieces`, which `field` is from, is such a package. It also has a `sheet`. Let's put the form into it:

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

```console stays
[appd] library has the new loans (… s)
```

![The screen of a book on a phone, with a sheet over its lower half: a field "Who takes it?" and an outlined button "Lend it".](../../../assets/screens/sheet.png)

The first button only puts a value: `lend` is 0 now, and the sheet is there while it is below 1. Pulling the sheet down brings it back to 1. All this happens in the app, and no component is asked.

The sheet and the field are the package's, the button in it is ours. Neither knows of the other.

There is nothing special about `pieces`: it is an ordinary Rust package, and its functions give back a `Block`. Your design team can publish one under its own name, begin with a copy of this one (it is in [`starters/pieces`](https://github.com/nimbusxr/appd/tree/main/starters/pieces)), or do without. Whoever calls a function can still change what comes back: `field(…).style(style! { max_width: 320 })` adds to what the package said.

## From a component that draws for the others

A function goes into each component when it is built. So when the package changes, each team takes the new one when it likes. Sometimes you want the opposite: covers that look the same everywhere, and that one team changes for all.

Then drawing them is the work of a component. It offers `cover.ui`, and draws a cover for whatever book it is told of:

```sh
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

```rust title="library/covers/src/lib.rs"
//! How a book looks, wherever one is shown.
use appd::{blocks::{text, *}, text as words, *};

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // One for each of these: { "title", "author", "color" }
        ("Draw", "covers") => draw_each(r.arg(0), |book| Ok(cover(book))),
        _ => unknown(r),
    }
}

fn cover(book: &Value) -> Block {
    column([
        text(words(&book["title"])).style(style! { text_style: Headline, font_size: 20 }),
        text(words(&book["author"])).style(style! { opacity: 0.8 }),
    ])
    .style(style! {
        height: 210, padding: 18, gap: 4, justify_content: SpaceBetween,
        border_radius: 6, background: words(&book["color"]), color: "#ffffff",
    })
    .when(Pressed, style! { scale: 0.96 })
    .transition(120)
}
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
-        ("List", _) => show(grid_of(150, BOOKS.map(|(id, title, author, color)| {
-            entry(title, author, color).press(to("book", &[("id", id)]))
-        })).style(style! { gap: 14 })),
+        ("List", _) => {
+            let books = BOOKS.map(|(_, title, author, color)| {
+                json!({ "title": title, "author": author, "color": color })
+            });
+            let covers = drawn_by("cover.ui", "covers", &books, |book| {
+                text(words(&book["title"]))
+            });
+            let ways = covers.into_iter().zip(BOOKS).map(|(cover, book)| {
+                cover.press(to("book", &[("id", book.0)]))
+            });
+            show(grid_of(150, ways.collect::<Vec<_>>()).style(style! { gap: 14 }))
+        }
 …
-
-/// One book in the list.
-fn entry(title: &str, author: &str, color: &str) -> Block {
-    column([
-        text(title).style(style! { text_style: Headline, font_size: 20 }),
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
-        border_radius: 6, background: words(&book["color"]), color: "#ffffff",
+        border_radius: 6, background: words(&book["color"]), color: "#f3dfc1",
```

```console stays
[appd] library has the new covers (… s)
```

![The list of books in a browser and on a phone: covers in four colors, with titles in serifs at the top and authors at the bottom.](../../../assets/screens/own-look.png)

Only `covers` was built. The books changed wherever one is shown, in every component that asks for `cover.ui`, and in the browser and on the phone alike.

The last thing that `books` gives to `drawn_by` is what stands there if `covers` breaks down: the title alone. So nobody's screen is empty because of the looks. `covers` is asked once for the whole list, and not once for each book.

## Another look for some people first

You would like to know whether people prefer white letters before everybody gets them. A new look can be [tried on some of them](/guides/rollout/), but not in `covers`: the others call it, so there is one of it for everybody.

So split the work. `covers` only decides who draws, and hands on what it was asked:

```rust title="library/covers/src/lib.rs"
//! How a book looks, wherever one is shown: whoever has added a drawing draws it.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Draw", "covers") => match entries("cover.ui", "drawing")?.first() {
            Some(drawing) => hand_on(r, "cover.ui", drawing, "covers"),
            None => refuse(404, "nobody draws covers"),
        },
        _ => unknown(r),
    }
}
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

```sh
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

```rust title="library/paper/src/lib.rs"
//! Covers like those of a paperback.
use appd::{blocks::{text, *}, text as words, *};

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("cover.ui", "drawing", "covers", json!({}), Some("Draw"))?;
            Ok(Value::Null)
        }
        // One for each of these: { "title", "author", "color" }
        ("Draw", "covers") => draw_each(r.arg(0), |book| Ok(cover(book))),
        _ => unknown(r),
    }
}

fn cover(book: &Value) -> Block {
    column([
        text(words(&book["title"])).style(style! { text_style: Headline, font_size: 20 }),
        text(words(&book["author"])).style(style! { opacity: 0.8 }),
    ])
    .style(style! {
        height: 210, padding: 18, gap: 4, justify_content: SpaceBetween,
        border_radius: 6, background: words(&book["color"]), color: words(&config()["letters"]),
    })
    .when(Pressed, style! { scale: 0.96 })
    .transition(120)
}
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
