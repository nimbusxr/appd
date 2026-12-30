---
title: Choosing your records
description: What belongs in one record, what in several, and when a record goes.
---

Everything a component keeps, it keeps in records. How you divide things among them decides what you can promise people, and how long they wait. This guide goes through the questions in the order you'll meet them. The example is the library as the [tutorial](/tutorials/first-app/) leaves it, with `appd dev` running in the first terminal.

## What a record is

A record is a small object with a name and a storage of its own. There is one of it, and it does one thing at a time. That is what it is for: when two people want the same book in the same moment, both requests reach the same record, one after the other, and the second is told no.

It is also the limit. Whoever wants something of a record waits for those who came before.

Nobody creates one. Whoever asks the `loan` called `emma` for something reaches the record of that name, whether anything was ever stored in it or not, and one that was only looked at leaves nothing behind.

## One record for each thing that is decided about

Ask what must not happen twice, or at the same time. That is the record. A library must not lend a book twice, so the loan of each book is one:

| | |
|---|---|
| **One for each book** | Two people who want *Emma* are answered one after the other. Somebody who wants *Walden* waits for neither. |
| **One for all loans** | Too much in one. It is right as well, and everybody who borrows anything waits for everybody else. |
| **One for who has the book, one for until when** | Too little in one. Nobody can say anything about the loan without asking both, and one may change while the other answers. |

## A second decision, a second record

The library has a new rule: nobody has more than three books at a time. Which record decides that?

No loan can, because each knows about one book. If the component counted all the loans first, somebody who borrows at two desks in the same moment would be counted twice before either book was theirs. What is decided about here is the reader. So each reader becomes a record too, and a loan asks it.

Name the new kind in the manifest, with an address to look at one. While we are there, books should come back as well:

```diff lang="json" title="library/loans/component.json"
   "routes": [
     { "method": "POST", "path": "/loans", "entrypoint": "Lend" },
-    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" }
+    { "method": "GET", "path": "/loans/:book", "entrypoint": "Look" },
+    { "method": "DELETE", "path": "/loans/:book", "entrypoint": "Return" },
+    { "method": "GET", "path": "/readers/:name", "entrypoint": "Reader" }
   ],
   "entities": {
-    "loan": { "schema": 1 }
+    "loan": { "schema": 1 },
+    "reader": { "schema": 1 }
   }
```

In the code, the loan asks the reader before it writes anything down:

```diff lang="rust" title="library/loans/src/lib.rs"
             if let Some(who) = state::get("to") {
                 return refuse(409, format!("{} has it", text(&who)));
             }
+            entity("reader", &text(r.arg(0)), "take", json!([r.id]))?;
             state::put("to", r.arg(0));
             Ok(json!({ "book": r.id, "to": r.arg(0) }))
         }
+        ("entity:loan", "end") => {
+            let Some(who) = state::get("to") else {
+                return refuse(404, "nobody has it");
+            };
+            entity("reader", &text(&who), "bring", json!([r.id]))?;
+            state::delete("to");
+            Ok(json!({ "book": r.id, "to": null }))
+        }
```

```diff lang="go" title="library/loans/main.go"
 			to := appd.Arg[string](r, 0)
+			_, err := appd.Entity[any]("reader", to, "take", r.ID)
+			if err != nil {
+				return nil, err
+			}
 			appd.Put("to", to)
 			return map[string]any{"book": r.ID, "to": to}, nil
+		case "end":
+			who := appd.Get[string]("to")
+			if who == "" {
+				return nil, appd.Refuse(404, "nobody has it")
+			}
+			_, err := appd.Entity[any]("reader", who, "bring", r.ID)
+			if err != nil {
+				return nil, err
+			}
+			appd.Delete("to")
+			return map[string]any{"book": r.ID, "to": nil}, nil
 		case "look":
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
                 val who = state["to"]
                 if (!who.none) refuse(409, "${who.text} has it")
+                entity("reader", r.arg(0).text, "take", r.id)
                 state["to"] = r.arg(0)
                 obj("book" to r.id, "to" to r.arg(0))
             }
+            "end" -> {
+                val who = state["to"]
+                if (who.none) refuse(404, "nobody has it")
+                entity("reader", who.text, "bring", r.id)
+                state.delete("to")
+                obj("book" to r.id, "to" to null)
+            }
```

And this is the reader, with the two new addresses:

```diff lang="rust" title="library/loans/src/lib.rs"
+        // DELETE /loans/:book
+        ("Return", _) => {
+            let book = r.http().param("book");
+            ok(entity("loan", &book, "end", json!([]))?)
+        }
+        // GET /readers/:name
+        ("Reader", _) => {
+            let name = r.http().param("name");
+            ok(entity("reader", &name, "look", json!([]))?)
+        }
+
+        // What one reader does. `r.id` is who it is about.
+        ("entity:reader", "take") => {
+            if state::list("book:").len() >= 3 {
+                let who = &r.id;
+                return refuse(409, format!("{who} has three books"));
+            }
+            let row = format!("book:{}", text(r.arg(0)));
+            state::put(&row, &json!(now()));
+            Ok(Value::Null)
+        }
+        ("entity:reader", "bring") => {
+            state::delete(&format!("book:{}", text(r.arg(0))));
+            Ok(Value::Null)
+        }
+        ("entity:reader", "look") => {
+            let books: Vec<String> = state::list("book:")
+                .into_iter()
+                .map(|(key, _)| key.replacen("book:", "", 1))
+                .collect();
+            Ok(json!({ "reader": r.id, "books": books }))
+        }
         _ => unknown(r),
```

```diff lang="go" title="library/loans/main.go"
-import appd "github.com/nimbusxr/appd/sdk/go"
+import (
+	"strings"
+
+	appd "github.com/nimbusxr/appd/sdk/go"
+)
 …
+	// DELETE /loans/:book
+	case "Return":
+		book := r.HTTP().Param("book")
+		loan, err := appd.Entity[any]("loan", book, "end")
+		if err != nil {
+			return nil, err
+		}
+		return appd.OK(loan)
+	// GET /readers/:name
+	case "Reader":
+		name := r.HTTP().Param("name")
+		reader, err := appd.Entity[any]("reader", name, "look")
+		if err != nil {
+			return nil, err
+		}
+		return appd.OK(reader)
+
+	// What one reader does. `r.ID` is who it is about.
+	case "entity:reader":
+		switch r.Method {
+		case "take":
+			if len(appd.List("book:")) >= 3 {
+				return nil, appd.Refuse(409, "%s has three books", r.ID)
+			}
+			appd.Put("book:"+appd.Arg[string](r, 0), appd.Now())
+			return nil, nil
+		case "bring":
+			appd.Delete("book:" + appd.Arg[string](r, 0))
+			return nil, nil
+		case "look":
+			books := []string{}
+			for _, row := range appd.List("book:") {
+				books = append(books, strings.TrimPrefix(row.Key, "book:"))
+			}
+			return map[string]any{"reader": r.ID, "books": books}, nil
+		}
 	}
 	return appd.Unknown(r)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
+        // DELETE /loans/:book
+        "Return" -> ok(entity("loan", r.http.param("book"), "end"))
+        // GET /readers/:name
+        "Reader" -> ok(entity("reader", r.http.param("name"), "look"))
+
+        // What one reader does. `r.id` is who it is about.
+        "entity:reader" -> when (r.method) {
+            "take" -> {
+                val books = state.list("book:")
+                if (books.size >= 3) {
+                    refuse(409, "${r.id} has three books")
+                }
+                state["book:${r.arg(0).text}"] = now()
+            }
+            "bring" -> state.delete("book:${r.arg(0).text}")
+            "look" -> {
+                val books = state.list("book:").map { (key) ->
+                    key.removePrefix("book:")
+                }
+                obj("books" to books, "reader" to r.id)
+            }
+            else -> unknown(r)
+        }
         else -> unknown(r)
     }
 }
```

The order in `lend` matters: first the loan looks whether it is free, then it asks the reader, and only then it stores something. If the reader says no, nothing has changed anywhere.

:::caution[One way only]
While the loan waits for the reader, it does nothing else. That is what makes this safe. So the reader cannot ask that loan in turn. The whole request would be refused with `508`, and say which way it went: `loan/persuasion asks reader/Grace, which asks loan/persuasion`.

Decide who asks whom, and keep to it for all requests. If one asks a loan first and then the reader, and another one the reader first and then the loan, the two can wait for each other. appd notices that after two seconds, and one of them has to begin again.
:::

Save both files. The first terminal says when the new `loans` is there:

```console stays
[appd] library has the new loans (… s)
```

Three books go to Grace, and the fourth does not:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "persuasion", "to": "Grace"}'
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "villette", "to": "Grace"}'
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "cranford", "to": "Grace"}'
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "walden", "to": "Grace"}'
```

```console
…
{
  "error": {
    "code": "REFUSED",
    "message": "Grace has three books"
  }
}
```

## What is looked at together is kept together

What does Grace have at home? With loans alone, you would have to ask about every book in the library. Grace's own record has the answer already, and that is one question:

```sh
curl http://127.0.0.1:8787/library/main/readers/Grace
```

```console
{
  "books": [
    "cranford",
    "persuasion",
    "villette"
  ],
  "reader": "Grace"
}
```

Grace is new here. Ada has had two books since the tutorial, and Ada's record knows of neither: a new kind of record begins empty. appd cannot fill it either, because nobody has a list of all loans. So think early about the lists you will want.

A list for a screen is made in the same way: each record tells one that has the list whenever something happens to it, and the screen reads that one. Let the record itself do it, from within, as the loan does here. If the component does it afterwards, two changes in the same moment may arrive the other way round.

## When a record goes

What is stored stays until you say otherwise. There are two ways to say it.

**When nothing is left in it.** `end` deletes the only thing a loan had stored. A record in which nothing is stored goes, and so does Grace's, once the last book is back. There is nothing else to do for it:

```sh
curl -X DELETE http://127.0.0.1:8787/library/main/loans/villette
```

```console
{
  "book": "villette",
  "to": null
}
```

**When its time is over.** A book that is kept for somebody who never comes should not be kept for good. How long a record stays after its last change is said in the manifest. For `holds`, from the tutorial, that is one word more:

```diff lang="json" title="library/holds/component.json"
   "entities": {
-    "hold": { "schema": 1 }
+    "hold": { "schema": 1, "keep": "14d" }
   }
```

Name `holds` in the composition again, and it counts:

```diff lang="yaml" title="library/library.yaml"
 components:
   loans: 1.0.0
+  holds: 1.0.0
```

```console stays
[appd] library is as library.yaml says now (… s)
  main/holds   holds@1.0.0   active
  main/loans   loans@1.0.0   active
```

Looking at a hold does not make it stay longer. Say `keep` for whatever is worth less with time, a session or a draft; leave it out for what has to stay, such as a payment.

What must be gone for good some day, because somebody asks for it, gets a record of its own. When a whole record goes, nothing of it is left anywhere. What you delete in one that stays is out of everybody's reach at once, but its bytes stay in storage until their place is needed.

## Storing it in another form

A loan knows who has the book, but not since when. If we stored that beside `to`, under a key of its own, there would be nothing else to do: an older version passes over what it does not know. But say we want both in one place. What is `"Ada"` today becomes `{ "reader": "Ada", "since": … }`, and a version that expects a name can do nothing with it. That is another form, and forms have a number: `schema` in the manifest.

Nobody goes through all records and rewrites them. Each stays as it was stored until somebody changes it, and with a book that never comes back that takes years. So the new version has to read what the old one left. Forget that for a moment, and see what happens. Raise the number:

```diff lang="json" title="library/loans/component.json"
   "entities": {
-    "loan": { "schema": 1 },
+    "loan": { "schema": 2 },
     "reader": { "schema": 1 }
```

Then store it in the new form:

```diff lang="rust" title="library/loans/src/lib.rs"
-            state::put("to", r.arg(0));
+            let had = json!({ "reader": r.arg(0), "since": now() });
+            state::put("to", &had);
```

```diff lang="go" title="library/loans/main.go"
-			appd.Put("to", to)
+			had := map[string]any{"reader": to, "since": appd.Now()}
+			appd.Put("to", had)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
-                state["to"] = r.arg(0)
+                val had = obj("reader" to r.arg(0), "since" to now())
+                state["to"] = had
```

The first terminal says what is wrong with that:

```console stays
[appd] library has the new loans (… s)
  appd apply would refuse this, for what is stored here already (see the warning). To begin with nothing stored: appd dev --fresh
warning: loans@1.0.0 cannot read every "loan" there is in scope "main": some may still be at schema 1 (stored by an earlier build of it). Once its code can read these, say "reads": [1] of "loan" in its manifest. Until then such a record answers with an error, and all others work.
```

Ada has had *Emma* since the tutorial, so that loan is such a record:

```sh
curl http://127.0.0.1:8787/library/main/loans/emma
```

```console
{
  "error": {
    "code": "COMPONENT_ERROR",
    "message": "loan/emma is stored at schema 1, which loans@1.0.0 (schema 2) does not declare it can read"
  }
}
```

Here it runs all the same, because these records are only yours. Where people use the application, `appd apply` and `appd replace` refuse such a version with the same words, and nothing changes.

Now let the code read both. The old form is told from the new one in one place, and everything else asks there:

```diff lang="rust" title="library/loans/src/lib.rs"
 component!(handle);
 
+/// Who has the book, and since when. At schema 1 it was only a name.
+fn had() -> Option<Value> {
+    let to = state::get("to")?;
+    if to.is_string() {
+        return Some(json!({ "reader": to, "since": null }));
+    }
+    Some(to)
+}
+
 fn handle(r: &Request) -> Result {
 …
-            if let Some(who) = state::get("to") {
-                return refuse(409, format!("{} has it", text(&who)));
+            if let Some(had) = had() {
+                let who = text(&had["reader"]);
+                return refuse(409, format!("{who} has it"));
             }
 …
-            let Some(who) = state::get("to") else {
+            let Some(had) = had() else {
                 return refuse(404, "nobody has it");
             };
-            entity("reader", &text(&who), "bring", json!([r.id]))?;
+            let who = text(&had["reader"]);
+            entity("reader", &who, "bring", json!([r.id]))?;
 …
-            Ok(json!({ "book": r.id, "to": state::get("to") }))
+            let had = had().unwrap_or_default();
+            let (who, since) = (&had["reader"], &had["since"]);
+            Ok(json!({ "book": r.id, "to": who, "since": since }))
```

```diff lang="go" title="library/loans/main.go"
 func main() {}
 
+// Who has the book, and since when. At schema 1 it was only a name.
+func loaned() map[string]any {
+	switch to := appd.Get[any]("to").(type) {
+	case string:
+		return map[string]any{"reader": to, "since": nil}
+	case map[string]any:
+		return to
+	}
+	return nil
+}
+
 func handle(r *appd.Request) (any, error) {
 …
-			if who := appd.Get[string]("to"); who != "" {
+			if who := loaned()["reader"]; who != nil {
 				return nil, appd.Refuse(409, "%s has it", who)
 			}
 …
-			who := appd.Get[string]("to")
+			who, _ := loaned()["reader"].(string)
 			if who == "" {
 …
-			to := appd.Get[any]("to")
-			return map[string]any{"book": r.ID, "to": to}, nil
+			had := loaned()
+			return map[string]any{
+				"book":  r.ID,
+				"to":    had["reader"],
+				"since": had["since"],
+			}, nil
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
 import kotlin.wasm.WasmExport
 
+// Who has the book, and since when. At schema 1 it was only a name.
+fun loaned() = state["to"].let { had ->
+    if (had.none || !had["reader"].none) had
+    else obj("reader" to had, "since" to null)
+}
+
 @WasmExport("appd_handle")
 …
-                val who = state["to"]
+                val who = loaned()["reader"]
                 if (!who.none) refuse(409, "${who.text} has it")
 …
-                val who = state["to"]
+                val who = loaned()["reader"]
                 if (who.none) refuse(404, "nobody has it")
 …
-            "look" -> obj("book" to r.id, "to" to state["to"])
+            "look" -> {
+                val had = loaned()
+                val (who, since) = had["reader"] to had["since"]
+                obj("book" to r.id, "since" to since, "to" to who)
+            }
```

And say so:

```diff lang="json" title="library/loans/component.json"
-    "loan": { "schema": 2 },
+    "loan": { "schema": 2, "reads": [1] },
```

```console stays
[appd] library has the new loans (… s)
```

```sh
curl http://127.0.0.1:8787/library/main/loans/emma
```

```console
{
  "book": "emma",
  "since": null,
  "to": "Ada"
}
```

The number is one for the whole record, and says how it was stored last. So when a version changes a record in an old form, it stores all of it in the new one.

### So that you can go back

Suppose that a version turns out to be broken, and you want the one before back. That one cannot read what was stored since, so going back is refused as well. Release a new form in two steps, and this cannot happen:

| | The manifest says | The version |
|---|---|---|
| **First** | `"schema": 1, "reads": [2]` | reads both forms, and stores the old one |
| **Then** | `"schema": 2, "reads": [1]` | reads both forms, and stores the new one |

From the second you can go back to the first at any time, and both can [run beside each other](/guides/rollout/) while you try the second on some people.

If you did not do that and have to go back at once, add `--force` to `appd replace` or `appd apply`. What was stored since then answers with an error, everything else works, and nothing is lost: once a version runs that can read it, it is there again.

Leave a number in `reads` for as long as there may be such a record. appd keeps every form that a kind was ever stored in, not only the last one, and holds each version to all of them. A device with no connection goes on with the version it has, and takes nothing from other devices that this one cannot read. What it stored in the meantime stays on it for as long as the version that runs then cannot read it.

## While you write one

- **Store it before you answer.** A record's memory is gone when nobody has asked it for some seconds, or its machine is replaced. What matters goes through :rust[`state::put`]:go[`Put`]:kotlin[`state`], never into a variable.
- **Many small rows, not one that grows.** The reader has a row for each book, `book:emma`, and reads them with :rust[`state::list("book:")`]:go[`List("book:")`]:kotlin[`state.list("book:")`]. One list that everything is added to is read and written whole each time, and is slower every day.
- **Name it by something you can work out, and not by a person's name.** The loan of *Emma* is `loan/emma`, so nobody has to ask where it is. Our readers are called `Ada` and `Grace` because nobody signs in to this library yet. Where people have accounts, use the account's id: a name can change, and it says who it is about to everybody who sees the address.
- **Ask appd for the time, for ids and for numbers**: :rust[`now()`, `uuid()`, `sequence()`]:go[`Now()`, `UUID()`, `Sequence()`]:kotlin[`now()`, `uuid()`, `sequence()`]. A machine can fail between any two steps. appd then runs the change again and hands out the same ones, so nothing happens twice.
- **Never count to a number that somebody is told.** "Loan 17", worked out from how many loans a record holds, may be loan 18 once a device without a connection has sent in what it did meanwhile. A number from :rust[`sequence()`]:go[`Sequence()`]:kotlin[`sequence()`] stays with the change it was handed out for, wherever that is run again. For a device to have some to hand out while it is cut off, the manifest gives the [sequence](/references/manifest/#sequences) a `lease`. Such numbers have gaps. "Three people are before you" may be counted, as long as you show it as something that changes.
- **A record asks nobody outside the application.** While it waited for a payment provider, everybody who wants the record would wait too, so appd refuses it. The component does it, before or after, with :rust[`outside`]:go[`Outside`]:kotlin[`outside`].
- **What has to be done every so often** is said in the manifest with [`every`](/references/manifest/#every).

## How much one record can do

On one laptop, a single record took 1,200 to 1,600 changes a second and answered 6,900 questions. With every change in two regions before it is confirmed, it was about 600 changes. More machines make neither of these more, because it is one record.

You'll rarely come near it if each thing that is decided about has a record of its own. If everybody really wants the same thing at the same moment, give each place some of it: each branch of a library has its own copies of a book, and somebody who asks for all of them adds up.
