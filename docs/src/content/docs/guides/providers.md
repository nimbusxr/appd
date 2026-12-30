---
title: Call an API with a key
description: Have a component use a service that somebody else runs, without the component, a file or a device ever having the key.
---

Sooner or later an application needs something that another company does: charge a card, send a text message, look up an address. Such a service has an API, and gives you a key for it.

In appd a component never has that key. It says which system it wants to ask, and what. appd knows the address and the key, and does the asking. In this guide the library sends its readers a text message when they borrow a book.

We begin with the library as the [tutorial](/tutorials/first-app/) leaves it, with `appd dev` running in the first terminal.

## Keep the key

```sh
appd secret texts/key key-1843
```

`texts/key` is a name you choose. The key itself is now kept by appd at the origin, which is where your application runs. Nobody can read it back, you included.

:::tip
A key that you type is in your terminal's history. With `appd secret --from keys.json` it comes from a file: `{ "texts/key": "…" }`.
:::

## Say where the service is

That goes into the composition, under a name for the service, here `texts`:

```yaml title="library/library.yaml"
application: library
components:
  loans:
    artifact: loans@1.0.0
    config:
      outside:
        texts:
          url: http://127.0.0.1:9000/v1
          key: { $secret: texts/key }
```

```console stays
[appd] library is as library.yaml says now (… s)
```

A real service has an address with `https`. Ours is on this machine, so that you can see what arrives there.

## Ask it

:rust[`outside`]:go[`Outside`]:kotlin[`outside`] takes the name of the service, a path, and what to send. In `loans`, we do that once the book is lent:

```diff lang="rust" title="library/loans/src/lib.rs"
-            created(entity("loan", &book, "lend", json!([to]))?)
+            let loan = entity("loan", &book, "lend", json!([to]))?;
+            undo("Undo", "lend", json!([book]))?;
+            let said = format!("Enjoy {book}!");
+            let message = json!({ "to": to, "text": said });
+            outside("texts", "/messages", message)?;
+            created(loan)
         }
 …
+        // The lending came to nothing after all.
+        ("Undo", "lend") => {
+            entity("loan", &text(r.arg(0)), "back", json!([]))
+        }
+
         // What one loan does. `r.id` is the book it is about.
 …
+        ("entity:loan", "back") => {
+            state::delete("to");
+            Ok(Value::Null)
+        }
         ("entity:loan", "look") => {
```

```diff lang="go" title="library/loans/main.go"
+		if err := appd.Undo("Undo", "lend", book); err != nil {
+			return nil, err
+		}
+		said := "Enjoy " + book + "!"
+		message := map[string]any{"to": to, "text": said}
+		_, err = appd.Outside("texts", "/messages", message)
+		if err != nil {
+			return nil, err
+		}
 		return appd.Created(loan)
 …
+	// The lending came to nothing after all.
+	case "Undo":
+		book := appd.Arg[string](r, 0)
+		return appd.Entity[any]("loan", book, "back")
+
 	// What one loan does. `r.ID` is the book it is about.
 …
+		case "back":
+			appd.Delete("to")
+			return nil, nil
 		case "look":
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
-            created(entity("loan", book, "lend", to))
+            val loan = entity("loan", book, "lend", to)
+            undo("Undo", "lend", book)
+            val message = obj("text" to "Enjoy $book!", "to" to to)
+            outside("texts", "/messages", message)
+            created(loan)
         }
 …
+        // The lending came to nothing after all.
+        "Undo" -> entity("loan", r.arg(0).text, "back")
+
         // What one loan does. `r.id` is the book it is about.
 …
+            "back" -> state.delete("to")
             "look" -> obj("book" to r.id, "to" to state["to"])
```

```console stays
[appd] library has the new loans (… s)
```

We come to :rust[`undo`]:go[`Undo`]:kotlin[`undo`] in a moment. First let us see what the service is asked. `nc`, which your machine most likely has, can play its part: it takes one request and answers it, a second after it was started. Here it keeps what it was sent in a file.

```sh
(sleep 1; printf 'HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 2\r\n\r\n{}') | nc -l 9000 > asked.txt &
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "persuasion", "to": "Ada"}'
cat asked.txt
```

```console
…
POST /v1/messages HTTP/1.1
Content-Length: …
Host: 127.0.0.1:9000
Content-Type: application/json
Authorization: Bearer key-1843
idempotency-key: …

{"text":"Enjoy persuasion!","to":"Ada"}
```

The key is there, and `loans` never saw it.

## If it says no

A service may refuse. Let ours do that:

```sh
(sleep 1; printf 'HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 36\r\n\r\n{"message":"Grace has no telephone"}') | nc -l 9000 > asked.txt &
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "villette", "to": "Grace"}'
curl http://127.0.0.1:8787/library/main/loans/villette
```

```console
{
  "error": {
    "code": "REFUSED",
    "message": "Grace has no telephone"
  }
}
{
  "book": "villette",
  "to": null
}
```

The refusal went to whoever asked, and *Villette* is on its shelf again. That was :rust[`undo`]:go[`Undo`]:kotlin[`undo`]: it says what to do if the request comes to nothing after all, and appd does it. Say it right after what it takes back.

## If it does not answer

You need to write nothing for that. appd asks again, for as long as it takes, even if the machine it runs on dies in between. Each time it sends the same `idempotency-key`. Many services know this header, and then do a thing once, however often they are asked.

If yours does not know it, find out first whether it was done, with a question of its own.

| To | Use |
|---|---|
| have something done once, and hear a refusal as an error | :rust[`outside`]:go[`Outside`]:kotlin[`outside`] |
| ask for something with a `POST` that changes nothing | :rust[`outside_look`]:go[`OutsideLook`]:kotlin[`outsideLook`] |
| say the method yourself, and hear every answer with its status | :rust[`outside_http`]:go[`OutsideHTTP`]:kotlin[`outsideHttp`] |

If nobody answers a question that changes nothing, your component is told so after a few seconds, and can go on without.

:::rust
[The SDK's reference](/references/sdk-rust/#systems-outside) has each of them.
:::

:::go
[The SDK's reference](/references/sdk-go/#systems-outside) has each of them.
:::

:::kotlin
[The SDK's reference](/references/sdk-kotlin/#systems-outside) has each of them.
:::

## On a device

**A key never leaves the origin.** A component whose configuration names one is not copied to any device: not to a phone, not to a browser, and not to a server in a building. As long as they have a connection that makes no difference, because the origin does the work.

If the component is to go on [without a connection](/guides/offline/), give the service to a component of its own:

- `messages` has the `outside` in its configuration, and [provides](/tutorials/first-app/#let-others-have-a-say) something that sends a message. It stays at the origin.
- `loans` asks `messages`, and may be copied to devices.

On a device that is cut off, `loans` then hears that `messages` cannot be reached (:rust[`error.offline()`]:go[`appd.Offline(err)`]:kotlin[`error.offline`]), and can lend the book all the same. When the device is connected again the origin does the loan once more, and this time the message goes out.

## If the key goes somewhere else

By default it is sent as `Authorization: Bearer …`. Some services want it in another way:

```yaml
outside:
  texts:
    url: https://api.texts.example/v1
    key: { $secret: texts/key }
    auth: x-api-key             # the header it is sent in
    headers:                    # more that is sent each time
      accept-version: "2026-10-01"
    encoding: form              # a form in place of JSON
```

For a system that does not speak HTTP, such as a database or a mail server, see [Sign in to another system](/guides/passwords/).

## What you can rely on

- **A key that is written out is refused.** Put one into a composition by mistake, and `appd dev` and `appd apply` say `TYPED_KEY` and what to write in its place.
- **So is anything that looks like a key** in the settings of a component that devices are given.
- **Devices know the names of your services and nothing more**, neither an address nor a header.
- **The key goes over HTTPS only**, except to your own machine and to names that end in `.internal`.
- **A new key needs no restart.** Run `appd secret` again with the same name. The next request uses it.

appd reads the composition, and not your code. A key in the source of a component, or in the files of a web app, goes wherever these go: keep it with `appd secret` instead.
