---
title: Telling people as it happens
description: Somebody asks once and hears of every change after that, also while you release a new version.
video:
  name: as-it-happens
  title: As it happens
  shows: Maya waits for Middlemarch, which Ada has, and her page stays open. Ada brings the book back, and the page says so at once. Then the component that answers Maya gets a new version, which also says for how many weeks a book is lent. Grace borrows the book. Maya's page was open all along, and it says that Grace has it for three weeks.
---

A request gets one answer, and then it is over. Somebody who waits for a book would have to ask again and again whether it is back. A component can also give an answer that goes on: the connection stays open, and what is new is sent on it as soon as it happens.

Screens that your components describe need none of this, because they follow every change already. It is for programs, and for pages you draw yourself.

In this guide Maya waits for *Middlemarch*, which Ada has. It begins with the library as the [tutorial](/tutorials/first-app/) leaves it, with `appd dev` running in the first terminal.

## Say where you left off

The address comes first:

```diff lang="json" title="library/loans/component.json"
     { "method": "POST", "path": "/loans", "entrypoint": "Lend" },
-    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" }
+    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" },
+    { "method": "GET", "path": "/loans/:book/live", "entrypoint": "Follow" }
   ],
```

`Follow` looks at the loan as `Look` does, and answers with :rust[`going_on`]:go[`GoingOn`]:kotlin[`goingOn`]:

```diff lang="rust" title="library/loans/src/lib.rs"
             ok(entity("loan", &book, "look", json!([]))?)
         }
+        // GET /loans/:book/live
+        ("Follow", _) => {
+            let asked = r.http();
+            let book = asked.param("book");
+            let loan = entity("loan", &book, "look", json!([]))?;
+            let now = loan.to_string();
+            let news = if now == asked.follows {
+                String::new()
+            } else {
+                format!("data: {now}\n\n")
+            };
+            going_on("text/event-stream", news, now)
+        }
```

```diff lang="go" title="library/loans/main.go"
-import appd "github.com/nimbusxr/appd/sdk/go"
+import (
+	"encoding/json"
+
+	appd "github.com/nimbusxr/appd/sdk/go"
+)
 …
 		return appd.OK(loan)
+	// GET /loans/:book/live
+	case "Follow":
+		book := r.HTTP().Param("book")
+		loan, err := appd.Entity[json.RawMessage]("loan", book, "look")
+		if err != nil {
+			return nil, err
+		}
+		now, news := string(loan), ""
+		if now != r.HTTP().Follows {
+			news = "data: " + now + "\n\n"
+		}
+		return appd.GoingOn("text/event-stream", news, now)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
         "Look" -> ok(entity("loan", r.http.param("book"), "look"))
+        // GET /loans/:book/live
+        "Follow" -> {
+            val book = r.http.param("book")
+            val now = entity("loan", book, "look").toString()
+            val told = now == r.http.follows
+            val news = if (told) "" else "data: $now\n\n"
+            goingOn("text/event-stream", news, now)
+        }
```

:rust[`going_on`]:go[`GoingOn`]:kotlin[`goingOn`] takes the kind of text it is, what there is to tell, and a note of where you left off. appd sends the text and keeps the connection open. As soon as the loan changes, it asks `Follow` again and gives it the note back, as :rust[`follows`]:go[`Follows`]:kotlin[`follows`]. The first time that is empty.

Here the note is the loan as Maya was last told of it. If it is still the same, there is no news, and an empty text sends nothing. A note has room for 4 KB.

`text/event-stream` is the form that browsers can read: `data:` and one line, then an empty line. Lines of JSON or plain text work just as well.

## Listen

Save both files, and wait until the first terminal says:

```console stays
[appd] library has the new loans (… s)
```

Then listen for Maya, in one more terminal:

```sh stays
curl -N http://127.0.0.1:8787/library/main/loans/middlemarch/live
```

```console
data: {"book":"middlemarch","to":"Ada"}
```

`curl` does not come back, because the answer is not over. An empty line every 15 seconds only shows that the connection is still there.

## Change it while Maya listens

So far no book can be brought back. We'll add that now, and leave Maya's terminal as it is:

```diff lang="json" title="library/loans/component.json"
     { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" },
+    { "method": "DELETE", "path": "/loans/:book", "entrypoint": "Return" },
```

```diff lang="rust" title="library/loans/src/lib.rs"
+        // DELETE /loans/:book
+        ("Return", _) => {
+            let book = r.http().param("book");
+            ok(entity("loan", &book, "end", json!([]))?)
+        }
         // GET /loans/:book/live
 …
+        ("entity:loan", "end") => {
+            state::delete("to");
+            Ok(json!({ "book": r.id, "to": null }))
+        }
         ("entity:loan", "look") => {
```

```diff lang="go" title="library/loans/main.go"
+	// DELETE /loans/:book
+	case "Return":
+		book := r.HTTP().Param("book")
+		loan, err := appd.Entity[any]("loan", book, "end")
+		if err != nil {
+			return nil, err
+		}
+		return appd.OK(loan)
 	// GET /loans/:book/live
 …
+		case "end":
+			appd.Delete("to")
+			return map[string]any{"book": r.ID, "to": nil}, nil
 		case "look":
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
+        // DELETE /loans/:book
+        "Return" -> ok(entity("loan", r.http.param("book"), "end"))
         // GET /loans/:book/live
 …
+            "end" -> {
+                state.delete("to")
+                obj("book" to r.id, "to" to null)
+            }
             "look" -> obj("book" to r.id, "to" to state["to"])
```

```console stays
[appd] library has the new loans (… s)
```

Ada brings the book back:

```sh
curl -X DELETE http://127.0.0.1:8787/library/main/loans/middlemarch
```

```console
{
  "book": "middlemarch",
  "to": null
}
```

And Maya's terminal says so:

```console stays last
data: {"book":"middlemarch","to":null}
```

The `loans` that began this answer is gone. The one that took its place went on where it had left off, and Maya noticed nothing.

## What happens in between

Nothing. While Maya waits, no code of `loans` runs, and `loans` keeps no list of who is listening. appd knows which records the last answer was made of. When one of them changes, or a new version of `loans` runs, it asks again. So you can release at any time, and each listener costs `loans` one question for each change.

## When nothing may be missed

Maya hears how things are. If the book comes back and goes to somebody else in the same moment, Maya may be told only of the second. For somebody who waits for a book that is enough. For what readers write to each other about it, or for bookings that another program copies, it is not.

There, give each thing a number when you store it, and make the note the number of the last one you told. Asked again, read what came after that. Then nobody hears anything twice or misses anything.

## When it ends

- **After half an hour.** Whoever wants more asks again. Where nothing may be missed, let the address say where they are, as in `/live?after=41`, and begin there when :rust[`follows`]:go[`Follows`]:kotlin[`follows`] is empty.
- **When somebody may not hear it any more.** appd asks as the person who listens, each time. Once they have signed out, the answer ends instead of telling them the next change. Where nothing changes, it ends within 20 seconds.
- **Never because others began.** One person can have 100 of these open at once, and an application 4,000, unless its [composition](/references/composition/#answers-that-go-on) says otherwise. Whoever asks for one more is told `429`, with `retry-after`, and those that are open go on.
- **When a device loses its connection, and when it is back.** Whoever asks a [device](/guides/offline/) hears what happens at the origin, and once the device is cut off, what happens there. In between the answer ends, because somebody else gives it from then on. Whoever wants more asks again.

A device that is cut off numbers things by itself, and at the origin the same thing may get another number later. What a device answered by itself has the header `x-appd-offline`. After such an answer, begin from the start where nothing may be missed. The server of a building numbers things by itself as well while it is cut off, and its answers do not have the header: whoever reaches it is not offline.

In a browser, `EventSource` reads such an answer, and asks again by itself when it has ended. It cannot say who is signed in, though. Where that matters, read the answer with `fetch`, which can. In a web app that works offline, an answer without a connection ends with what there is.
