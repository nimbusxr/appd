---
title: What happens after a change
description: How a component runs without being asked, after a record was changed or when its time has come, and again until it succeeds.
video:
  name: not-forgotten
  title: It is not forgotten
  shows: 'A line in a manifest says what is to be done after a loan was changed: the reader is reminded. Maya borrows a book, and a loan lasts five seconds here. When they are over, nothing in the library can write a letter yet, so it fails, and appd tries again after two, four and eight seconds. A component that writes letters is added, the next try succeeds, and Maya has her letter.'
---

A component runs when somebody asks it something. But some things have to happen when nobody does. A book that is not brought back is one: the reader has forgotten it, and that is the point. In this guide the library reminds them. We go on where the [tutorial](/tutorials/first-app/) ends, with `appd dev` running in the first terminal.

## Say what follows a change

A manifest can say of a kind of record what is to be run after one of them was changed:

```diff lang="json" title="library/loans/component.json"
   "entities": {
-    "loan": { "schema": 1 }
+    "loan": { "schema": 1, "after": "Remind" }
   }
```

From now on appd runs `Remind` after every change of a loan. Nobody waits for it, and nobody hears what it answers.

Three weeks are long for a guide, so here a loan lasts ten seconds. The loan notes until when, and says so when it is looked at:

```diff lang="rust" title="library/loans/src/lib.rs"
             state::put("to", r.arg(0));
+            state::put("until", &json!(now() + 10_000));
             Ok(json!({ "book": r.id, "to": r.arg(0) }))
         }
         ("entity:loan", "look") => {
-            Ok(json!({ "book": r.id, "to": state::get("to") }))
+            let reminded = state::get("reminded").is_some();
+            let to = state::get("to");
+            Ok(json!({ "book": r.id, "to": to, "reminded": reminded }))
         }
```

```diff lang="go" title="library/loans/main.go"
 			appd.Put("to", to)
+			appd.Put("until", appd.Now()+10_000)
 			return map[string]any{"book": r.ID, "to": to}, nil
 		case "look":
 			to := appd.Get[any]("to")
-			return map[string]any{"book": r.ID, "to": to}, nil
+			return map[string]any{
+				"book":     r.ID,
+				"to":       to,
+				"reminded": appd.Has("reminded"),
+			}, nil
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
                 state["to"] = r.arg(0)
+                state["until"] = now() + 10_000
                 obj("book" to r.id, "to" to r.arg(0))
             }
-            "look" -> obj("book" to r.id, "to" to state["to"])
+            "look" -> obj(
+                "book" to r.id,
+                "reminded" to state.has("reminded"),
+                "to" to state["to"],
+            )
```

And this is what runs:

```diff lang="rust" title="library/loans/src/lib.rs"
+        // After a loan was changed.
+        ("Remind", _) => {
+            let book = text(&r.arg(0)["id"]);
+            match entity("loan", &book, "left", json!([]))?.as_i64() {
+                None => {} // nobody has it, or they know already
+                Some(seconds) if seconds > 0 => again(seconds as u32)?,
+                Some(_) => {
+                    // Here a letter would be sent, with `outside`.
+                    entity("loan", &book, "reminded", json!([]))?;
+                }
+            }
+            ok(Value::Null)
+        }
+        // How many seconds are left. Null: nobody is to be reminded.
+        ("entity:loan", "left") => {
+            let until = int(&state::get("until").unwrap_or_default());
+            if until == 0 || state::get("reminded").is_some() {
+                return Ok(Value::Null);
+            }
+            Ok(json!((until - now() as i64 + 999) / 1000))
+        }
+        ("entity:loan", "reminded") => {
+            state::put("reminded", &json!(true));
+            Ok(Value::Null)
+        }
         _ => unknown(r),
```

```diff lang="go" title="library/loans/main.go"
+	// After a loan was changed.
+	case "Remind":
+		book := appd.Arg[map[string]string](r, 0)["id"]
+		left, err := appd.Entity[*int64]("loan", book, "left")
+		if err != nil {
+			return nil, err
+		}
+		switch {
+		case left == nil: // nobody has it, or they know already
+		case *left > 0:
+			err = appd.Again(uint32(*left))
+		default:
+			// Here a letter would be sent, with `Outside`.
+			_, err = appd.Entity[any]("loan", book, "reminded")
+		}
+		if err != nil {
+			return nil, err
+		}
+		return appd.OK(nil)
+
 	// What one loan does. `r.ID` is the book it is about.
 …
+		// How many seconds are left. Nil: nobody is to be reminded.
+		case "left":
+			until := appd.Get[int64]("until")
+			if until == 0 || appd.Has("reminded") {
+				return nil, nil
+			}
+			return (until - appd.Now() + 999) / 1000, nil
+		case "reminded":
+			appd.Put("reminded", true)
+			return nil, nil
 		}
 	}
 	return appd.Unknown(r)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
+        // After a loan was changed.
+        "Remind" -> {
+            val book = r.arg(0)["id"].text
+            val left = entity("loan", book, "left")
+            when {
+                left.none -> {} // nobody has it, or they know already
+                left.int > 0 -> again(left.int.toInt())
+                // Here a letter would be sent, with `outside`.
+                else -> entity("loan", book, "reminded")
+            }
+            ok(null)
+        }
+
         // What one loan does. `r.id` is the book it is about.
 …
+            // How many seconds are left, or null: remind nobody.
+            "left" -> {
+                val until = state["until"]
+                if (until.none || state.has("reminded")) null
+                else (until.int - now() + 999) / 1000
+            }
+            "reminded" -> {
+                state["reminded"] = true
+            }
             else -> unknown(r)
         }
```

`Remind` is told which record was changed, `{ "kind": "loan", "id": "emma" }`, and nothing about what was done to it. It looks at the loan and decides from that. There is still time: :rust[`again`]:go[`Again`]:kotlin[`again`] asks appd to run it once more after so many seconds. The time is over: it reminds the reader, and notes that it did.

Save both files:

```console stays
[appd] library has the new loans (… s)
```

Lend a book, and look at it at once:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "walden", "to": "Maya"}'
curl http://127.0.0.1:8787/library/main/loans/walden
```

```console
…
{
  "book": "walden",
  "reminded": false,
  "to": "Maya"
}
```

Then do nothing for a while, and look again:

```sh
sleep 12
curl http://127.0.0.1:8787/library/main/loans/walden
```

```console
{
  "book": "walden",
  "reminded": true,
  "to": "Maya"
}
```

Now try to make it forget. Lend another book, end `appd dev` with Ctrl-C right after, and start it again when the ten seconds are long over. The reader is reminded as soon as appd is back: that something was still to be done is stored with the loan itself.

## What you can rely on

- **No change is missed.** After every change of the record a run begins that sees it, also when a machine dies between the two.
- **One at a time for each record.** If a loan is changed while `Remind` runs for it, that is followed by another run.
- **Several changes may share one run**, if they come before it begins. So go by how the record is, and not by how often you are called. If you need to know what happened, write that down in the record.
- **It is run again until it succeeds.** If it refuses, or breaks off, it is run again after 2, 4, 8 seconds, and in the end every 17 minutes. When the record is changed meanwhile, at once. Each failure is a line in what appd writes.
- **What it stores in its own record calls no other run.** Our `reminded` would go round in a circle otherwise. Only :rust[`again`]:go[`Again`]:kotlin[`again`] does.
- **It runs as nobody.** There is no reader who asks. A component whose `when` asks for somebody is not there for it.

:::caution[What another system does may be done twice]
If a machine dies in the middle, appd goes on with the same run, and :rust[`outside`]:go[`Outside`]:kotlin[`outside`] asks under the same name as before (in the header `Idempotency-Key`), so a system that goes by such names does it once. But a run that fails is followed by a new one, and that asks under a new name. So do first what may be refused, then ask the other system, and note it right after, as `Remind` does.
:::

## Long work

Work that takes minutes is done in the same way, in short parts. A record says what is left to do. Each run does the next part, notes how far it got, and says :rust[`again(1)`]:go[`Again(1)`]:kotlin[`again(1)`] while there is more. In between, a machine may be replaced, and a new version of the component does the next part. To pause it, write into the record that it is paused: the next run sees that, and does not ask for another.

A run may compute for as long as any request. [What a component may take](/references/composition/#limits) says how long that is.

## Which one to take

| | |
|---|---|
| It has to happen before anybody gets an answer | Do it in the request, as `Lend` asks its rules |
| It has to follow a change, or has its own time for each record | `after`, and :rust[`again`]:go[`Again`]:kotlin[`again`] in it |
| It has to be looked for, and no record says so | [`every`](/references/manifest/#every): once an hour, whatever happens |

## With no connection

A device that your operator enrolled, or the server of a building, goes on by itself while it is cut off. It runs what follows a change there, with everything said above. When the line is back it sends the change and the run, and the origin makes both once more, with the times and ids they had. So a reader is reminded once, not twice.

Two things follow from that:

- **Both have to come to the same.** While the line is cut, the origin and the device each run what they know of. That works if a run goes by how the record is.
- **What only another system can do waits.** A question with :rust[`outside`]:go[`Outside`]:kotlin[`outside`] is refused on a device that is cut off. The run fails, is tried again, and succeeds at the origin.

If something must not happen on a device at all, say so:

```json
"loan": { "schema": 1, "after": { "run": "Remind", "offline": "never" } }
```

On somebody's own phone or in a browser nothing is run after a change. What they changed is followed when it has reached the origin.
