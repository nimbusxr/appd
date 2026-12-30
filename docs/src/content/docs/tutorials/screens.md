---
title: Your first screens
description: Components draw the library's screens out of small building blocks. A browser and a phone show them, and no app is built again for a new one.
video:
  name: every-screen
  title: One part, on every screen
  shows: The same page of the library in a browser and on an iPhone. The cover on it is drawn by one component. A new version of that component is released, and both show the new cover a moment later. The page is not loaded again, and the app is the one that was installed before.
---

In [the first tutorial](/tutorials/first-app/) we talked to the library with `curl`. Now it gets screens: a list of its books, and one for each book with a form to lend it. We look at them in a browser, and on a phone if you like. At the end the list gets another look, and only the component that draws it is built again.

We go on where the first tutorial ends. `appd dev` runs in one terminal, and a second one is open in the same folder, `library`.

## Who draws a screen

- **Components** decide which screens there are, what is on each, and how it looks. They say so in *building blocks*: rows and columns, text, pictures, shapes, fields.
- **An app** draws these blocks with what its device has: a web page with elements, an iPhone app with SwiftUI, an Android app with Compose, an app in Flutter with widgets, one in React Native with the views of either phone. Nothing in it knows that this is a library, so it stays as it is when a component brings a new screen.

Between the two is **the shell**. It is a component as well, and comes with appd. The others put their screens on it, and the app asks it for the one somebody opens.

## The web app

It consists of three small files, in a folder of its own:

```sh
mkdir web
```

```html title="library/web/index.html"
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Library</title>
<link rel="stylesheet" href="app.css">
<script type="module" src="app.js"></script>
</html>
```

```ts title="library/web/app.ts"
import { start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

start();
```

`@nimbusxr/appd-react` comes with appd. It draws the blocks, and around them what every screen has: the name at the top, and a line that says what became of a button.

```json title="library/web/web.json"
{
  "name": "library-web",
  "version": "1.0.0",
  "build": "esbuild app.ts index.html --bundle --minify --loader:.html=copy --outdir=dist --log-level=warning"
}
```

`build` is the command that makes the files for the browser. Any command will do that leaves them in `dist`. This one needs nothing installed: esbuild comes with appd too.

Now add the shell to the composition, and say which web app belongs to it:

```yaml title="library/library.yaml" {3-7}
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config: { brand: Library, home: books }
    embed: false
  loans: 1.0.0
```

We call it `desk`, and that is where it is found: at `/library/main/desk`. `brand` is the name at the top of each screen, and `home` the screen it begins with. `embed: false` keeps the shell on this machine. It could also go to devices that work without a connection, which is for [another day](/guides/offline/).

```console stays
[appd] library is as library.yaml says now (… s)
  main/desk    shell@1.0.0   active
  main/loans   loans@1.0.0   active
```

Open `http://127.0.0.1:8787/library/main/desk` in your browser. It says "Nothing is here", which is right: the web app is there, and no component has a screen yet. Leave the page open.

## A list of books

A new component, `books`, knows which books there are:

```sh rust
mkdir -p books/src
```

```toml title="library/books/Cargo.toml"
[package]
name = "books"
version = "0.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
appd = { git = "https://github.com/nimbusxr/appd" }
```

```sh go
mkdir books
cd books
go mod init books
go get github.com/nimbusxr/appd/sdk/go
cd ..
```

```sh kotlin
mkdir -p books/src/wasmWasiMain/kotlin
```

```kotlin title="library/books/build.gradle.kts"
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

This is its code:

```rust title="library/books/src/lib.rs"
//! Which books there are, and a screen for each.
use appd::{blocks::{text, *}, screens::*, *};

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Catalog" };

const BOOKS: [(&str, &str, &str, &str); 4] = [
    ("emma", "Emma", "Jane Austen", "#8a3b2f"),
    ("middlemarch", "Middlemarch", "George Eliot", "#3f5b45"),
    ("persuasion", "Persuasion", "Jane Austen", "#2f4c6b"),
    ("villette", "Villette", "Charlotte Brontë", "#5b4478"),
];

fn handle(r: &Request) -> Result {
    match r.target() {
        // When this component starts: two screens, each with a panel.
        ("activate", _) => {
            DESK.screen("books", "Books")?;
            let list = Panel::new("list").screen("books");
            DESK.panel(list.entrypoint("List"))?;
            DESK.screen("book/:id", "Book")?;
            let about = Panel::new("about").screen("book");
            DESK.panel(about.entrypoint("About"))?;
            Ok(Value::Null)
        }
        // The panel "list": every book, each a way to its own screen.
        ("List", _) => {
            let all = BOOKS.map(|(id, title, author, color)| {
                let way = to("book", &[("id", id)]);
                entry(title, author, color).press(way)
            });
            show(column(all))
        }
        // The panel "about": the book whose screen this is.
        ("About", _) => {
            let id = Asked::of(r.arg(0)).id;
            match BOOKS.iter().find(|book| book.0 == id) {
                Some((_, title, author, _)) => show_titled(*title, [
                    text(*title)
                        .role(Role::Heading)
                        .style(style! { text_style: LargeTitle }),
                    text(*author),
                ]),
                None => show([text("We have no such book")]),
            }
        }
        _ => unknown(r),
    }
}

/// One book in the list.
fn entry(title: &str, author: &str, color: &str) -> Block {
    row([
        column([]).style(style! {
            width: 8, border_radius: 4, background: color,
        }),
        column([
            text(title).style(style! { text_style: Headline }),
            text(author).style(style! { color: "soft" }),
        ]),
    ])
    .style(style! { gap: 14, padding_y: 10 })
}
```

```go title="library/books/main.go"
// Which books there are, and a screen for each.
package main

import (
	"errors"

	appd "github.com/nimbusxr/appd/sdk/go"
	"github.com/nimbusxr/appd/sdk/go/blocks"
	. "github.com/nimbusxr/appd/sdk/go/screens"
)

func init() { appd.Handle(handle) }
func main() {}

var desk = Face{Shell: "desk.ui", Team: "Catalog"}

type book struct{ ID, Title, Author, Color string }

var books = []book{
	{"emma", "Emma", "Jane Austen", "#8a3b2f"},
	{"middlemarch", "Middlemarch", "George Eliot", "#3f5b45"},
	{"persuasion", "Persuasion", "Jane Austen", "#2f4c6b"},
	{"villette", "Villette", "Charlotte Brontë", "#5b4478"},
}

func handle(r *appd.Request) (any, error) {
	switch r.Target() {
	// When this component starts: two screens, each with a panel.
	case "activate":
		return nil, errors.Join(
			desk.Screen("books", "Books"),
			desk.Panel("list", Panel{Screen: "books", Entrypoint: "List"}),
			desk.Screen("book/:id", "Book"),
			desk.Panel("about", Panel{Screen: "book", Entrypoint: "About"}),
		)
	// The panel "list": every book, each a way to its own screen.
	case "List":
		var all []Block
		for _, b := range books {
			way := To("book", map[string]string{"id": b.ID})
			all = append(all, entry(b).Press(way))
		}
		return Show(Column(all...))
	// The panel "about": the book whose screen this is.
	case "About":
		id := AskedOf(r).ID
		for _, b := range books {
			if b.ID == id {
				large := blocks.Style{TextStyle: new(blocks.LargeTitle)}
				return ShowTitled(b.Title,
					Text(b.Title).Role(blocks.Heading).Style(large),
					Text(b.Author),
				)
			}
		}
		return Show(Text("We have no such book"))
	}
	return appd.Unknown(r)
}

// One book in the list.
func entry(b book) Block {
	return Row(
		Column().Style(blocks.Style{
			Width: Points(8), BorderRadius: new(4.0), Background: &b.Color,
		}),
		Column(
			Text(b.Title).Style(blocks.Style{
				TextStyle: new(blocks.Headline),
			}),
			Text(b.Author).Style(blocks.Style{Color: new("soft")}),
		),
	).Style(blocks.Style{Gap: new(14.0), PaddingY: new(10.0)})
}
```

```kotlin title="library/books/src/wasmWasiMain/kotlin/Books.kt"
// Which books there are, and a screen for each.
@file:OptIn(ExperimentalWasmInterop::class)

import appd.*
import appd.blocks.*
import appd.screens.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

val desk = Face("desk.ui", "Catalog")

class Book(
    val id: String, val title: String,
    val author: String, val color: String,
)

val books = listOf(
    Book("emma", "Emma", "Jane Austen", "#8a3b2f"),
    Book("middlemarch", "Middlemarch", "George Eliot", "#3f5b45"),
    Book("persuasion", "Persuasion", "Jane Austen", "#2f4c6b"),
    Book("villette", "Villette", "Charlotte Brontë", "#5b4478"),
)

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        // When this component starts: two screens, each with a panel.
        "activate" -> {
            desk.screen("books", "Books")
            desk.panel("list", screen = "books", entrypoint = "List")
            desk.screen("book/:id", "Book")
            desk.panel("about", screen = "book", entrypoint = "About")
        }
        // The panel "list": every book, each a way to its own screen.
        "List" -> {
            val all = books.map {
                entry(it).press(to("book", "id" to it.id))
            }
            show(column(all))
        }
        // The panel "about": the book whose screen this is.
        "About" -> {
            val book = books.find { it.id == r.asked.id }
            if (book == null) show(text("We have no such book"))
            else show(
                text(book.title).role(Role.Heading)
                    .style(Style(textStyle = TextStyle.LargeTitle)),
                text(book.author),
                title = book.title,
            )
        }
        else -> unknown(r)
    }
}

/** One book in the list. */
fun entry(book: Book) = row(
    column().style(Style(
        width = points(8), borderRadius = 4.0,
        background = book.color,
    )),
    column(
        text(book.title).style(Style(textStyle = TextStyle.Headline)),
        text(book.author).style(Style(color = "soft")),
    ),
).style(Style(gap = 14.0, paddingY = 10.0))

fun main() {}
```

A screen consists of panels, and a panel is some component's part of it. It has a name, the screen it is on, and an *entrypoint*: what of the component answers for it. The rest can be left out: the panel is then in the part of the screen called `main`, and has no title. :rust[`order`]:go[`Order`]:kotlin[`order`] says how far up it is. The lowest comes first, and left out it is 10.

Each time somebody looks at a screen, the shell asks for what is in its panels, and here `List` and `About` answer, in blocks. A block says three things, and each has its place:

- **What it is** is inside: :rust[`row(…)`]:go[`Row(…)`]:kotlin[`row(…)`] holds other blocks, one beside the other, and :rust[`text(…)`]:go[`Text(…)`]:kotlin[`text(…)`] holds words.
- **How it looks** is its :rust[`style`]:go[`Style`]:kotlin[`style`], in the words of CSS. :rust[`border_radius`]:go[`BorderRadius`]:kotlin[`borderRadius`] is `border-radius`. A length is a number, and `soft` is one of the few colors that an application has a name for.
- **What it does** stands beside that. :rust[`press`]:go[`Press`]:kotlin[`press`] makes anything a button, and :rust[`to`]:go[`To`]:kotlin[`to`] says to which screen it leads.

:::rust
Everything in a `style!` can be left out. A number goes in as it is, `gap: 14`. A width can also be a share of the room there is, `"80%"`.
:::

:::go
Everything in a `Style` can be left out, so what you do say stands in `new(…)`: `Gap: new(14.0)`. A width is `Points(8)`, or a share of the room there is, `Percent(80)`.
:::

:::kotlin
Everything in a `Style` can be left out. A number has its decimal point, `gap = 14.0`. A width is `points(8)`, or a share of the room there is, `percent(80)`.
:::

[The reference](/references/blocks/) has every block there is, and what can be said of each.

The manifest says that this component needs `desk.ui`, which is what the shell called `desk` offers, and that the two screens are its own. A screen has one owner. A second component that claims it is refused before anything of it runs:

```json title="library/books/component.json"
{
  "name": "books",
  "version": "1.0.0",
  "requires": { "desk.ui": "^1.0.0" },
  "activate": "Join",
  "claims": { "desk.ui": { "screen": ["books", "book"] } }
}
```

```yaml title="library/library.yaml" {8}
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config: { brand: Library, home: books }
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

Look at the page you left open: the books are there. Click one, and you are on its own screen, with an address of its own.

![The library in a browser: a list of four books, each with its author.](../../../assets/screens/books.png)

This is what the component said of its list, and all that an app is told:

```sh
curl "http://127.0.0.1:8787/library/main/desk/books?panel=list&part=blocks"
```

```console rust
[
  {
    "blocks": [
      {
        "column": {
          "children": [
            {
              "press": {
                "to": "book/emma"
              },
              "row": {
…
                        {
                          "style": {
                            "textStyle": "headline"
                          },
                          "text": {
                            "value": "Emma"
                          }
                        },
…
```

```console go
[
  {
    "blocks": [
      {
        "column": {
          "children": [
            {
              "press": {
                "to": "book/emma"
              },
              "row": {
…
                        {
                          "style": {
                            "textStyle": "headline"
                          },
                          "text": {
                            "value": "Emma"
                          }
                        },
…
```

```console kotlin
[
  {
    "blocks": [
      {
        "column": {
          "children": [
            {
              "row": {
…
                        {
                          "text": {
                            "value": "Emma"
                          },
                          "style": {
                            "textStyle": "headline"
                          }
                        },
…
              "press": {
                "to": "book/emma"
              }
            },
…
```

## A form, and what is wrong in it

`loans` knows who has a book. So the form to lend one is its part of a book's screen, and we write it there. The screen belongs to `books`, but any component may put a panel on it.

```diff lang="toml" title="library/loans/Cargo.toml"
 [dependencies]
 appd = { git = "https://github.com/nimbusxr/appd" }
+pieces = { git = "https://github.com/nimbusxr/appd", package = "appd-pieces" }
```

```sh go
cd loans
go get github.com/nimbusxr/appd/starters/pieces/go
cd ..
```

```diff lang="kotlin" title="library/loans/build.gradle.kts"
         implementation("us.nimbusxr.appd:component:0.1.+")
+        implementation("us.nimbusxr.appd:pieces:0.1.+")
```

The form itself:

```diff lang="rust" title="library/loans/src/lib.rs"
-use appd::*;
+use appd::{blocks::post, screens::*, *};
+use pieces::blocks::{button, field};
 
 component!(handle);
 
+const DESK: Face = Face { shell: "desk.ui", team: "Loans" };
+const READERS: [&str; 4] = ["Ada", "Emil", "Grace", "Maya"];
+
 fn handle(r: &Request) -> Result {
     match r.target() {
+        ("activate", _) => {
+            let lend = Panel::new("lend").screen("book").order(20);
+            DESK.panel(lend.entrypoint("Lending"))?;
+            Ok(Value::Null)
+        }
+        // On a book's screen: who has it, or a form to lend it.
+        ("Lending", _) => {
+            let book = Asked::of(r.arg(0)).id;
+            let loan = entity("loan", &book, "look", json!([]))?;
+            if let Some(who) = loan["to"].as_str() {
+                return show([blocks::text(format!("{who} has it"))]);
+            }
+            let sent = json!({ "book": book, "to": chosen("to") });
+            let lend = post("/loans", sent);
+            show([
+                field("to", "Who takes it?"),
+                button("Lend it", lend.done("Lent to {to}")),
+            ])
+        }
         // POST /loans
         ("Lend", _) => {
             let sent = r.http();
             let (book, to) = (sent.text("book")?, sent.text("to")?);
+            if !READERS.contains(&to.as_str()) {
+                return refuse(422, "Not lent")
+                    .at("to", "Nobody is called that");
+            }
             for rule in entries("loans", "rule")? {
```

```diff lang="go" title="library/loans/main.go"
-import appd "github.com/nimbusxr/appd/sdk/go"
+import (
+	"slices"
+
+	appd "github.com/nimbusxr/appd/sdk/go"
+	. "github.com/nimbusxr/appd/sdk/go/screens"
+	pieces "github.com/nimbusxr/appd/starters/pieces/go"
+)
 
 func init() { appd.Handle(handle) }
 func main() {}
 
+var desk = Face{Shell: "desk.ui", Team: "Loans"}
+var readers = []string{"Ada", "Emil", "Grace", "Maya"}
+
 func handle(r *appd.Request) (any, error) {
 	switch r.Target() {
+	case "activate":
+		lend := Panel{Screen: "book", Entrypoint: "Lending", Order: 20}
+		return nil, desk.Panel("lend", lend)
+	// On a book's screen: who has it, or a form to lend it.
+	case "Lending":
+		book := AskedOf(r).ID
+		who, err := appd.Entity[struct{ To string }]("loan", book, "look")
+		if err != nil {
+			return nil, err
+		}
+		if who.To != "" {
+			return Show(Text(who.To + " has it"))
+		}
+		lend := Post("/loans", Object{"book": book, "to": Chosen("to")})
+		return Show(
+			pieces.Field("to", "Who takes it?"),
+			pieces.Button("Lend it", lend.Done("Lent to {to}")),
+		)
 	// POST /loans
 	case "Lend":
 …
+		if !slices.Contains(readers, to) {
+			return nil, appd.Refuse(422, "Not lent").
+				At("to", "Nobody is called that")
+		}
 		rules, err := appd.Entries("loans", "rule")
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
 import appd.*
+import appd.blocks.*
+import appd.screens.*
 import kotlin.wasm.ExperimentalWasmInterop
 import kotlin.wasm.WasmExport
+import pieces.blocks.button
+import pieces.blocks.field
+
+val desk = Face("desk.ui", "Loans")
+val readers = listOf("Ada", "Emil", "Grace", "Maya")
 
 @WasmExport("appd_handle")
 fun run() = component { r ->
     when (r.target) {
+        "activate" -> desk.panel(
+            "lend", screen = "book", entrypoint = "Lending",
+            order = 20,
+        )
+        // On a book's screen: who has it, or a form to lend it.
+        "Lending" -> {
+            val book = r.asked.id
+            val who = entity("loan", book, "look")["to"]
+            val sent = obj("book" to book, "to" to chosen("to"))
+            val lend = post("/loans", sent)
+            if (!who.none) show(text("${who.text} has it"))
+            else show(
+                field("to", "Who takes it?"),
+                button("Lend it", lend.done("Lent to {to}")),
+            )
+        }
         // POST /loans
         "Lend" -> {
             val book = r.http.text("book")
             val to = r.http.text("to")
+            if (to !in readers) {
+                refuse(
+                    422, "Not lent", "to" to "Nobody is called that",
+                )
+            }
             for (rule in entries("loans", "rule")) {
```

```diff lang="json" title="library/loans/component.json"
   "name": "loans",
   "version": "1.0.0",
+  "requires": { "desk.ui": "^1.0.0" },
+  "activate": "Join",
```

:rust[`field`]:go[`Field`]:kotlin[`field`] and :rust[`button`]:go[`Button`]:kotlin[`button`] are from a small package that comes with appd, and there is nothing special about them. Each is a function that puts a few blocks together: a field is a text, an input, and below that a place for what is wrong in it. [You can write your own](/guides/look/).

The button sends what it always took to lend a book: `POST /loans`, with the book and a name. :rust[`chosen("to")`]:go[`Chosen("to")`]:kotlin[`chosen("to")`] stands for whatever is in the field `to` when it is pressed. "Lent to {to}" is what the page says when it worked, with the name from the answer.

```console stays
[appd] library has the new loans (… s)
```

Go to *Villette* and lend it to Zoe. Our library knows no Zoe:

![The screen of a book. Under the field with "Zoe" in it stands "Nobody is called that", and at the bottom "Not lent".](../../../assets/screens/refused.png)

The component found the mistake, and said which field it is in. So it stands there, and what you typed is still in the field. Whoever asks without a browser hears the same:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "villette", "to": "Zoe"}'
```

```console
{
  "error": {
    "code": "REFUSED",
    "fields": {
      "to": "Nobody is called that"
    },
    "message": "Not lent"
  }
}
```

Now lend it to Grace. The form is gone, and the screen says "Grace has it", also in every other window that has this book open.

## A second component on the same screen

`holds`, from the first tutorial, keeps a book for somebody. That belongs on the book's screen too. We write it into `holds`, and into nothing else:

```diff lang="toml" title="library/holds/Cargo.toml"
 [dependencies]
 appd = { git = "https://github.com/nimbusxr/appd" }
+pieces = { git = "https://github.com/nimbusxr/appd", package = "appd-pieces" }
```

```sh go
cd holds
go get github.com/nimbusxr/appd/starters/pieces/go
cd ..
```

```diff lang="kotlin" title="library/holds/build.gradle.kts"
         implementation("us.nimbusxr.appd:component:0.1.+")
+        implementation("us.nimbusxr.appd:pieces:0.1.+")
```

Then the code:

```diff lang="rust" title="library/holds/src/lib.rs"
-use appd::*;
+use appd::{blocks::post, screens::*, *};
+use pieces::blocks::{button, field};
 
 component!(handle);
 
+const DESK: Face = Face { shell: "desk.ui", team: "Holds" };
+
 fn handle(r: &Request) -> Result {
     match r.target() {
         // When this component starts: "ask me before you lend a book".
         ("activate", _) => {
             register("loans", "rule", "held", json!({}), Some("Rule"))?;
+            let hold = Panel::new("hold").screen("book").order(30);
+            DESK.panel(hold.entrypoint("Keeping"))?;
             Ok(Value::Null)
         }
+        // On a book's screen: who it is kept for, or a form for that.
+        ("Keeping", _) => {
+            let book = Asked::of(r.arg(0)).id;
+            let held = entity("hold", &book, "look", json!([]))?;
+            if let Some(who) = held.as_str() {
+                let kept = format!("Kept for {who}");
+                return show([blocks::text(kept)]);
+            }
+            let sent = json!({ "book": book, "for": chosen("for") });
+            let keep = post("/holds", sent);
+            show([
+                field("for", "Keep it for"),
+                button("Keep it", keep.done("Kept")),
+            ])
+        }
```

```diff lang="go" title="library/holds/main.go"
-import appd "github.com/nimbusxr/appd/sdk/go"
+import (
+	"errors"
+
+	appd "github.com/nimbusxr/appd/sdk/go"
+	. "github.com/nimbusxr/appd/sdk/go/screens"
+	pieces "github.com/nimbusxr/appd/starters/pieces/go"
+)
 
 func init() { appd.Handle(handle) }
 func main() {}
 
+var desk = Face{Shell: "desk.ui", Team: "Holds"}
+
 func handle(r *appd.Request) (any, error) {
 	switch r.Target() {
 	// When this component starts: "ask me before you lend a book".
 	case "activate":
 		says := map[string]any{}
-		return nil, appd.Register("loans", "rule", "held", says, "Rule")
+		hold := Panel{Screen: "book", Entrypoint: "Keeping", Order: 30}
+		return nil, errors.Join(
+			appd.Register("loans", "rule", "held", says, "Rule"),
+			desk.Panel("hold", hold),
+		)
+	// On a book's screen: who it is kept for, or a form for that.
+	case "Keeping":
+		book := AskedOf(r).ID
+		who, err := appd.Entity[string]("hold", book, "look")
+		if err != nil {
+			return nil, err
+		}
+		if who != "" {
+			return Show(Text("Kept for " + who))
+		}
+		keep := Post("/holds", Object{"book": book, "for": Chosen("for")})
+		return Show(
+			pieces.Field("for", "Keep it for"),
+			pieces.Button("Keep it", keep.Done("Kept")),
+		)
```

```diff lang="kotlin" title="library/holds/src/wasmWasiMain/kotlin/Holds.kt"
 import appd.*
+import appd.blocks.*
+import appd.screens.*
 import kotlin.wasm.ExperimentalWasmInterop
 import kotlin.wasm.WasmExport
+import pieces.blocks.button
+import pieces.blocks.field
+
+val desk = Face("desk.ui", "Holds")
 
 @WasmExport("appd_handle")
 fun run() = component { r ->
     when (r.target) {
         // When this component starts: "ask me before you lend a book".
-        "activate" -> register("loans", "rule", "held", obj(), "Rule")
+        "activate" -> {
+            register("loans", "rule", "held", obj(), "Rule")
+            desk.panel(
+                "hold", screen = "book", entrypoint = "Keeping",
+                order = 30,
+            )
+        }
+        // On a book's screen: who it is kept for, or a form for that.
+        "Keeping" -> {
+            val book = r.asked.id
+            val who = entity("hold", book, "look")
+            val sent = obj("book" to book, "for" to chosen("for"))
+            val keep = post("/holds", sent)
+            if (!who.none) show(text("Kept for ${who.text}"))
+            else show(
+                field("for", "Keep it for"),
+                button("Keep it", keep.done("Kept")),
+            )
+        }
```

```diff lang="json" title="library/holds/component.json"
-  "requires": { "loans": "^1.0.0" },
+  "requires": { "loans": "^1.0.0", "desk.ui": "^1.0.0" },
```

Before you put it into the composition, open *Persuasion* in the browser, and type a name into the form. Don't press the button yet. Then add the line:

```yaml title="library/library.yaml" {10}
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config: { brand: Library, home: books }
    embed: false
  books: 1.0.0
  loans: 1.0.0
  holds: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
  main/books   books@1.0.0   active
  main/desk    shell@1.0.0   active
  main/holds   holds@1.0.0   active
  main/loans   loans@1.0.0   active
```

A second form has appeared below the first, and what you typed is still there. At the bottom of the page, press "Show what this is made of":

![The screen of Persuasion in three frames, each with the name of the component it comes from: main/books, main/loans and main/holds.](../../../assets/screens/made-of.png)

One screen, drawn by three components. `books` does not know of the other two, `loans` does not know of `holds`, and the web app knows none of them.

Keep the book for Maya, and then try to lend it to Grace. "kept for Maya", says the page, though the button you pressed belongs to `loans`. Before `loans` lends a book, it asks every component that has a rule, and passes on what one of them has against it.

## Take it away again

Take the last line out of the composition:

```yaml title="library/library.yaml"
application: library
components:
  desk:
    artifact: shell@1.0.0
    web: library-web@1.0.0
    config: { brand: Library, home: books }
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

The part that `holds` made leaves the page you have open, and its rule goes with it. Press "Lend it" once more, and Grace gets the book.

## On a phone

A phone draws the same blocks, with its own text and its own fields. For an iPhone you need a Mac with Xcode 26.6 or newer, for Android a Mac or a Linux machine with Android Studio. There is also a way [with Flutter](#flutter) or [with React Native](#react-native), one app for both. Take one, several or none: nothing after this part rests on it, and you can go on with [Another look](#another-look).

The whole app is one view, `AppdScreens`. It has the same around the blocks as `@nimbusxr/appd-react`: the name at the top, the way back, and the line that says what became of a button. The only thing the app knows of our library is the address. An app gets `AppdScreens` from where its tools look for any library, under a version that begins as appd's does: `0.1` goes with appd `0.1`.

### iPhone

```sh
mkdir -p ios/Sources
```

```swift title="library/ios/Sources/Library.swift"
import AppdUI
import SwiftUI

@main struct Library: App {
    var body: some Scene {
        WindowGroup {
            AppdScreens(at: "http://127.0.0.1:8787/library/main/desk")
        }
    }
}
```

Two more files say what the app is built from, and that it may talk to this machine:

```swift title="library/ios/Package.swift"
// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Library",
    platforms: [.iOS(.v17)],
    dependencies: [
        .package(url: "https://github.com/nimbusxr/appd-swift", .upToNextMinor(from: "0.1.0")),
    ],
    targets: [
        .executableTarget(
            name: "Library",
            dependencies: [
                .product(name: "AppdUI", package: "appd-swift"),
            ],
            path: "Sources"
        ),
    ]
)
```

```xml title="library/ios/Info.plist"
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>Library</string>
  <key>CFBundleIdentifier</key><string>org.example.library</string>
  <key>CFBundleName</key><string>Library</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>MinimumOSVersion</key><string>17.0</string>
  <key>UILaunchScreen</key><dict/>
  <key>NSAppTransportSecurity</key>
  <dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict>
</plist>
```

In Xcode all this is a new project, with the package `https://github.com/nimbusxr/appd-swift` added to it. Here we build it with commands:

```sh
(cd ios && xcodebuild -quiet -scheme Library -destination "generic/platform=iOS Simulator" -derivedDataPath build)
mkdir -p ios/Library.app
cp ios/build/Build/Products/Debug-iphonesimulator/Library ios/Info.plist ios/Library.app/
```

Open the Simulator from Xcode's menu, under "Open Developer Tool", and put the app on it:

```sh simulator
xcrun simctl install booted ios/Library.app
xcrun simctl launch booted org.example.library
```

### Android

```sh
mkdir -p android/src/main/kotlin
```

```kotlin title="library/android/src/main/kotlin/Library.kt" app
package org.example.library

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import us.nimbusxr.appd.ui.AppdScreens

class Library : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            AppdScreens(at = "http://127.0.0.1:8787/library/main/desk")
        }
    }
}
```

```xml title="library/android/src/main/AndroidManifest.xml"
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application android:label="Library">
        <activity android:name=".Library" android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
```

The library on your machine answers without encryption, and Android lets no app talk to anybody like that unless it says so. This file says so for the app that you try out. What is in `debug` is no part of an app that you release, which talks to your library over HTTPS:

```xml title="library/android/src/debug/AndroidManifest.xml"
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application android:usesCleartextTraffic="true" />
</manifest>
```

Three files are for Gradle, which builds Android apps. The first says where libraries come from, and `dependencies` names the one that the app needs:

```kotlin title="library/android/settings.gradle.kts" app
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
```

```kotlin title="library/android/build.gradle.kts" app
plugins {
    id("com.android.application") version "9.5.3"
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"
}

android {
    namespace = "org.example.library"
    compileSdk = 37
    defaultConfig { minSdk = 30; targetSdk = 37 }
}

dependencies {
    implementation("us.nimbusxr.appd:compose:0.1.+")
}
```

```ini title="library/android/gradle.properties"
android.useAndroidX=true
org.gradle.jvmargs=-Xmx2g
```

We build this one with a command too. [mise](https://mise.jdx.dev) fetches Gradle and the Java that it runs on. `ANDROID_HOME` is where Android Studio keeps the Android SDK, on Linux `~/Android/Sdk`:

```sh
export ANDROID_HOME="$HOME/Library/Android/sdk"
mise exec gradle@9.9 java@temurin-21 -- gradle -q -p android assembleDebug
```

Start an emulator in Android Studio, from its Device Manager. In there, `127.0.0.1` is the emulator itself. The first line makes it this machine, for this one port:

```sh emulator
"$ANDROID_HOME/platform-tools/adb" reverse tcp:8787 tcp:8787
"$ANDROID_HOME/platform-tools/adb" install -r android/build/outputs/apk/debug/android-debug.apk
"$ANDROID_HOME/platform-tools/adb" shell am start -n org.example.library/.Library
```

### Flutter

This is one app for both phones, for whoever builds in Flutter already or doesn't want to write everything twice. You need Flutter, and besides it what a phone needs above. This was done with Flutter 3.50.

Flutter makes a project for each phone. `--empty` leaves out its sample, and `--no-pub` has it fetch nothing before we say what the app is built from:

```sh flutter
flutter create --empty --no-pub --platforms ios,android --org org.example --project-name library_app flutter
```

That is one package:

```diff lang="yaml" title="library/flutter/pubspec.yaml" flutter
 dependencies:
   flutter:
     sdk: flutter
+  appd_ui: ^0.1.0
```

And this is the app:

```dart title="library/flutter/lib/main.dart" flutter
import 'package:appd_ui/appd_ui.dart';
import 'package:flutter/widgets.dart';

const at = 'http://127.0.0.1:8787/library/main/desk';

void main() => runApp(const AppdScreens(at: at));
```

`AppdScreens` also takes what the app does its own way: `words` for what it says by itself, `pieces` for [what needs the device](/guides/device/), `node` for [going on without a connection](/guides/offline/#in-an-app).

**For Android**, appd wants Android 11 or newer, which is number 30:

```diff lang="kotlin" title="library/flutter/android/app/build.gradle.kts" app flutter
-        minSdk = flutter.minSdkVersion
+        minSdk = 30
```

Build it for the processor that phones have, and the emulator on a Mac with an M chip. On another computer the emulator wants `android-x64` instead.

```sh flutter
(cd flutter && flutter build apk --debug --target-platform android-arm64)
```

Put it on the emulator as before:

```sh flutter emulator
export ANDROID_HOME="$HOME/Library/Android/sdk"
"$ANDROID_HOME/platform-tools/adb" reverse tcp:8787 tcp:8787
"$ANDROID_HOME/platform-tools/adb" install -r flutter/build/app/outputs/flutter-apk/app-debug.apk
"$ANDROID_HOME/platform-tools/adb" shell am start -n org.example.library_app/.MainActivity
```

**For the iPhone** you also need CocoaPods, which adds appd's part to the app. This has Flutter write down what CocoaPods is to do, in `ios/Podfile`:

```sh flutter
(cd flutter && flutter pub get)
```

appd wants iOS 17, which is said twice, for the app and for what CocoaPods adds. The line with `x86_64` leaves out the processor of older Macs. This app could do without it, but not one that [goes on without a connection](/guides/offline/#in-an-app): what such an app carries is built for one processor only.

```diff lang="ini" title="library/flutter/ios/Flutter/Debug.xcconfig" flutter
 #include "Generated.xcconfig"
+IPHONEOS_DEPLOYMENT_TARGET = 17.0
+EXCLUDED_ARCHS[sdk=iphonesimulator*] = x86_64
```

```diff lang="ruby" title="library/flutter/ios/Podfile" flutter
-# platform :ios, '15.0'
+platform :ios, '17.0'
```

Flutter warns that `appd_phone` does not support Swift Package Manager. It builds the app all the same:

```sh flutter
(cd flutter && flutter build ios --debug --simulator)
```

```sh flutter simulator
xcrun simctl install booted flutter/build/ios/iphonesimulator/Runner.app
xcrun simctl launch booted org.example.libraryApp
```

### React Native

This, too, is one app for both phones. React Native needs a project for each of them, with some twenty files that are much the same in every app. One for our library is in appd's repository, so there is nothing to write. Clone it beside the library, if it is not there already:

```sh react-native
git clone https://github.com/nimbusxr/appd ../appd
```

The app is in `examples/library/react-native`, and this is what it does:

```js title="appd/examples/library/react-native/index.js" react-native
import { CameraScanner } from "@nimbusxr/appd-react-native-camera";
import { AppleMap } from "@nimbusxr/appd-react-native-map";
import { linked } from "@nimbusxr/appd-react-native-node";
import { SolidScene } from "@nimbusxr/appd-react-native-scene";
import { AppdScreens } from "@nimbusxr/appd-react-native-ui";
import { AppRegistry } from "react-native";

const pieces = { scanner: CameraScanner, scene: SolidScene, map: AppleMap };
AppRegistry.registerComponent("library", () => () => <AppdScreens at="http://127.0.0.1:8787/library/main/desk" node={linked} pieces={pieces} />);
```

The address is the one of the library that you have running. `node={linked}` is what lets it [go on without a connection](/guides/offline/#in-an-app). `pieces` is for [what needs the device](/guides/device/), here a camera that reads codes. `AppdScreens` also takes `words`, for what the app says by itself.

**For Android**, build it and put it on the emulator as before. The first time, it fetches React Native, which takes some minutes and about 2 GB of your disk:

```sh react-native
sh ../appd/examples/library/react-native/build.sh android
```

```sh react-native emulator
export ANDROID_HOME="$HOME/Library/Android/sdk"
"$ANDROID_HOME/platform-tools/adb" reverse tcp:8787 tcp:8787
"$ANDROID_HOME/platform-tools/adb" install -r ../appd/examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk
"$ANDROID_HOME/platform-tools/adb" shell am start -n dev.appd.library/.MainActivity
```

**For the iPhone** it is the same, with Xcode, and as much again:

```sh react-native
sh ../appd/examples/library/react-native/build.sh ios
```

```sh react-native simulator
xcrun simctl install booted ../appd/examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app
xcrun simctl launch booted dev.appd.library
```

**If you have an app in React Native already**, this adds what the view needs. All of it is named, because React Native builds in only what your own `package.json` names:

```sh unrun
npm install @nimbusxr/appd-react-native-ui @nimbusxr/appd-react-native react-native-svg react-native-gesture-handler \
  react-native-screens react-native-safe-area-context @react-native-menu/menu @react-native-community/datetimepicker
```

Then `AppdScreens` is one view among yours. For a camera, a map, a view in three dimensions or going on without a connection, add `@nimbusxr/appd-react-native-camera`, `-map`, `-scene` or `-node`. This was done with React Native 0.89.

### Lend a book there

The app shows the books. Tap one, and lend it to somebody. The page in the browser shows it as well.

That was the last time we built an app for a phone.

If you have an app already, it can take less: `BlockScreen`, from the SDK for each phone and from those for Flutter and React Native, draws the blocks of one screen inside a view of your own.

## Another look

Go back to the list of books in the browser, and leave the page open. A list is not what makes people want to read, so let's have covers. In `books`, `entry` draws a book. Write it anew, and put the books into a grid:

```diff lang="rust" title="library/books/src/lib.rs"
-            show(column(all))
+            show(grid_of(150, all).style(style! { gap: 14 }))
 …
 fn entry(title: &str, author: &str, color: &str) -> Block {
-    row([
-        column([]).style(style! {
-            width: 8, border_radius: 4, background: color,
-        }),
-        column([
-            text(title).style(style! { text_style: Headline }),
-            text(author).style(style! { color: "soft" }),
-        ]),
-    ])
-    .style(style! { gap: 14, padding_y: 10 })
+    column([
+        text(title)
+            .style(style! { text_style: Headline, font_size: 20 }),
+        text(author).style(style! { opacity: 0.8 }),
+    ])
+    .style(style! {
+        height: 190, padding: 18, gap: 4, justify_content: End,
+        border_radius: 18, background: color, color: "#ffffff",
+    })
+    .when(Pressed, style! { scale: 0.96 })
+    .transition(120)
 }
```

```diff lang="go" title="library/books/main.go"
-		return Show(Column(all...))
+		gap := blocks.Style{Gap: new(14.0)}
+		return Show(GridOf(150, all...).Style(gap))
 …
 func entry(b book) Block {
-	return Row(
-		Column().Style(blocks.Style{
-			Width: Points(8), BorderRadius: new(4.0), Background: &b.Color,
-		}),
-		Column(
-			Text(b.Title).Style(blocks.Style{
-				TextStyle: new(blocks.Headline),
-			}),
-			Text(b.Author).Style(blocks.Style{Color: new("soft")}),
-		),
-	).Style(blocks.Style{Gap: new(14.0), PaddingY: new(10.0)})
+	return Column(
+		Text(b.Title).Style(blocks.Style{
+			TextStyle: new(blocks.Headline), FontSize: new(20.0),
+		}),
+		Text(b.Author).Style(blocks.Style{Opacity: new(0.8)}),
+	).
+		Style(blocks.Style{
+			Height: new(190.0), Padding: new(18.0), Gap: new(4.0),
+			JustifyContent: new(blocks.End), BorderRadius: new(18.0),
+			Background: &b.Color, Color: new("#ffffff"),
+		}).
+		When(Is(blocks.Pressed), blocks.Style{Scale: new(0.96)}).
+		Transition(120)
 }
```

```diff lang="kotlin" title="library/books/src/wasmWasiMain/kotlin/Books.kt"
-            show(column(all))
+            val covers = grid(all, minColumn = 150.0)
+            show(covers.style(Style(gap = 14.0)))
 …
-fun entry(book: Book) = row(
-    column().style(Style(
-        width = points(8), borderRadius = 4.0,
-        background = book.color,
-    )),
-    column(
-        text(book.title).style(Style(textStyle = TextStyle.Headline)),
-        text(book.author).style(Style(color = "soft")),
-    ),
-).style(Style(gap = 14.0, paddingY = 10.0))
+fun entry(book: Book) = column(
+    text(book.title).style(Style(
+        textStyle = TextStyle.Headline, fontSize = 20.0,
+    )),
+    text(book.author).style(Style(opacity = 0.8)),
+)
+    .style(Style(
+        height = 190.0, padding = 18.0, gap = 4.0,
+        justifyContent = Align.End, borderRadius = 18.0,
+        background = book.color, color = "#ffffff",
+    ))
+    .on(StateName.Pressed, Style(scale = 0.96))
+    .transition(120.0)
```

```console stays
[appd] library has the new books (… s)
```

![The list as four colored covers: in a browser four in a row, and on a phone two.](../../../assets/screens/covers.png)

The open page has covers now. It was not loaded again, and `web` was not built again. If you have the app on a phone, it shows them too.

- **:rust[`grid_of(150, …)`]:go[`GridOf(150, …)`]:kotlin[`grid(…, minColumn = 150.0)`]** makes as many columns as fit, each at least 150 wide. Make the window narrower, and there are three, then two, as on a phone.
- **:rust[`when`]:go[`When`]:kotlin[`on`]** says how something looks while something is so: here a cover gives way a little while it is pressed. :rust[`transition`]:go[`Transition`]:kotlin[`transition`] is how many milliseconds that takes.

No app had to know what a cover is. A component has said it in blocks, and the next one can say something else.

## With no connection

Open a book that nobody has. Then stop appd with Ctrl+C, and go on using the page: every screen you opened before is still there. Type a name and press "Lend it". The button turns pale, after three seconds the page says "One moment…", and it keeps trying. Start `appd dev` again, and the book is lent, without another click.

After a minute it gives up and says "Could not connect. Try again.", and what you typed stays in the field. It says so at once where the browser itself has no network. Components can also go on by themselves then: that is what [Working without a connection](/guides/offline/) is about.

## What you've done

The library has two screens, drawn by three components. What shows them is as you first built it, and it shows whatever the next component brings as well: a screen of its own, or a part of another's.

- [A look of your own](/guides/look/) goes on from here: your colors and letters, your own buttons, and covers that belong to one team.
- [What needs the device](/guides/device/) puts a camera on a screen, and asks for the owner of a phone before a book is lent.
- [How appd works](/explanations/how-it-works/) says what happened behind this.
- [Building blocks](/references/blocks/) has every block, how it can look and what it can do.
