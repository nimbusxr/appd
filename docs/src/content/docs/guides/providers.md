---
title: Call an API with a key
description: Have a component use a service that somebody else runs, or a printer in your building, without the component or a phone ever having a key.
video:
  name: nothing-restarts
  title: Nothing has to restart
  shows: A library lends a book every second. For each loan it asks the city's register, which wants a key, and a printer. appd prints the file that says what the library is made of, and in it the key has only a name. Then the library is given a new key, with a typing mistake in it. The register refuses it on every loan, appd asks again with the old one, and no loan fails. The right key is set, and the next loan has it. Last, the printer breaks, and its address is changed to another one with appd edit. Nothing was started again.
---

Sooner or later an application needs something that another company does: charge a card, send a text message, look up an address. Such a service has an API, and gives you a key for it.

In appd a component never has that key. It says which system it wants to ask, and what. appd knows the address and the key, and does the asking. In this guide the library sends its readers a text message when they borrow a book.

We begin with the library as the [tutorial](/tutorials/first-app/) leaves it, with `appd dev` running in the first terminal.

## Keep the key

```sh
appd secret texts/key key-1843
```

`texts/key` is a name you choose. The key itself is now kept by appd at the origin, which is where your application runs. Nobody can read it back, you included.

That is all the command does: it keeps a key under a name. What the key is for, appd does not know yet. That is said in the composition, by the same name.

:::tip
A key that you type is in your terminal's history. With `appd secret --from keys.json` it comes from a file: `{ "texts/key": "…" }`.
:::

## Say where the service is

That goes into the composition, the file that says what your application is made of. There the service gets a name, here `texts`, with its address and the name of its key:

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

`{ $secret: texts/key }` means: what is kept under the name `texts/key`. appd looks it up each time it asks the service. So the key is in no file, and you can send `library.yaml` to anybody.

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

## When the key changes

Keys expire, and one day you are sent a new one. Keep it under the same name:

```sh
appd secret texts/key kye-2071
```

There is nothing else to do. `library.yaml` stays as it is, because only the name is in it. Nothing is started again, and the next text message goes out with the new key.

But look at that key: there is a typing mistake in it. So the service refuses it, with the status 401, and nobody's text message should be lost for that. appd still has the key from before, and asks again with that one, at once. You can watch it do so. This time our service says no to the first request, and yes to the second:

```sh
for says in '401 Unauthorized' '200 OK'; do (sleep 1; printf "HTTP/1.1 $says\r\nConnection: close\r\nContent-Length: 2\r\n\r\n{}") | nc -l 9000; done > asked.txt &
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "cranford", "to": "Ada"}'
grep Authorization asked.txt
```

```console
…
Authorization: Bearer kye-2071
Authorization: Bearer key-1843
```

Ada has her book and her message. In the first terminal appd says that something is wrong, with the name of the key and never the key:

```console stays
{…,"level":"warn","app":"library",…,"message":"\"texts\" does not take the key it is asked with, \"texts/key\": it is asked again with what \"texts/key\" was before it was changed"}
```

To put it right, run the same command with the right key:

```sh
appd secret texts/key key-2071
```

:::caution
Has somebody seen your key who should not have it? Then cancel it at the company that gave it to you. Setting a new one here does not do that, and for as long as that company takes the old one, appd may ask with it.
:::

### More than one key

Some companies give you two keys, so that one always works. Keep each under a name of its own, and name both in the composition, the one you prefer first:

```yaml
outside:
  texts:
    url: https://api.texts.example/v1
    key:
      - { $secret: texts/key }
      - { $secret: texts/other-key }
```

appd goes through them in this order, and stops at the first that the service takes:

1. `texts/key`
2. what `texts/key` was before you changed it last
3. `texts/other-key`
4. what `texts/other-key` was before you changed it last

- **Each request begins at the top again.** So once the first key is right, it is the one that is used.
- **There can be up to four names.** With one name you need no list.
- **Only a 401 means that the key was wrong.** After any other answer, or none, appd does not go on to the next key: the service may have refused for another reason, or have done it already.
- **If no key is taken**, your component hears the 401, like any other refusal.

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

If yours does not know it, find out first whether it was done, with a question of its own. What a server in your building asks is [asked once](#when-nobody-knows).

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

## Who does the asking

Your component says `texts` and what to send. Who asks is not its business: it is whoever has what it takes, and the origin wherever that is one of them.

| | Asks | With |
|---|---|---|
| The origin | everything that has an address in the composition | the key you gave to `appd secret` |
| A server in your building | what only it can reach, and what you let it ask while the origin is out of reach | an address and a key from a file on that server |
| A phone, a tablet or a browser | what needs no secret key, while it has no connection | the address from the composition |

**A key stays where you put it.** The origin sends it to nobody, a server has only the keys you gave to that server, and a phone has none.

## A printer in your building

Say that the library prints a slip with each loan. The printer is at the desk, and only the server in that building reaches it. So the composition names it, and gives no address:

```yaml
outside:
  printer: {}
```

The address is in a file on that server, and you say once that this server may ask it. [A server in a building](/guides/servers/#a-server-in-a-building) shows both. The component asks as it asks any other service:

```rust
let slip = json!({ "text": format!("{book}, for {to}") });
outside("printer", "/slips", slip)?;
```

```go
slip := map[string]any{"text": book + ", for " + to}
_, err := appd.Outside("printer", "/slips", slip)
```

```kotlin
val slip = obj("text" to "$book, for $to")
outside("printer", "/slips", slip)
```

**With a connection** the origin decides about the loan, and has that server print. The server has opened the connection itself, so you let nothing into the building. A loan that somebody makes at home comes out of the printer at the desk as well.

**Without one** the server decides and prints by itself. When the connection is back, the origin does the loan again and goes by what the printer had answered, so nothing is printed twice. Should the origin come to something else, because somebody else has the book by then, you find the loan among the [claims](/guides/offline/#give-it-back), with the printer's answer.

## When nobody knows

A printer may stop in the middle of an answer. Did it print? A server or a device does not ask again then, since a second slip could come out, or a second payment go through. Your component is told, and it can tell this from a printer that was never asked:

| | What happened | What to do |
|---|---|---|
| :rust[`error.offline()`]:go[`appd.Offline(err)`]:kotlin[`error.offline`] | It was not asked. | Go on without it, or refuse. |
| :rust[`error.unknown()`]:go[`appd.MaybeDone(err)`]:kotlin[`error.unknown`] | It was asked, and may have done it. | Tell the person, who can look. Do not ask again by yourself. |

If a server loses its connection while its printer has the origin's question, the origin waits until that server is back and can say what the printer did. A server that never comes back you remove, and the waiting is over: your component hears that nobody knows.

```sh unrun
appd unenrol library desk
```

Many payment providers do a thing once, however often they are asked with the same `idempotency-key`. If a service does, say so. Then it is asked again, and your component hears the answer:

```yaml
outside:
  payments:
    url: https://api.payments.example/v1
    key: { $secret: payments/key }
    idempotent: true
```

Say it also where your server is to ask such a service in the origin's place. The origin may have asked already when the connection broke, so without `idempotent` the server changes nothing there.

## On a device

A service that wants no key, or one that anybody may see, can be asked by a phone or a browser itself while it has no connection to the origin. `embed` gives devices its address, as it gives them [a component](/guides/offline/#allow-it):

```yaml
outside:
  catalog:
    url: https://catalog.example/v1
    publicKey: catalog-1843     # sent as a key is, and no secret
    embed: true
  labels:
    embed:
      url: http://printer.local   # where devices find it
      when: [house-device]        # only those this holds for
```

- **They look something up**, with a `GET` or with :rust[`outside_look`]:go[`OutsideLook`]:kotlin[`outsideLook`]. The origin asks again before anything is stored, since whoever has a phone can make it say what they like.
- **To change something there**, as the printer of labels does, a device has to be yours: [enroll it](/references/cli/#appd-enrol) with `--asks labels`.
- **In a browser the service has a say.** It has to allow calls from your pages (CORS), and as a rule a page that was opened over `https` cannot call an `http` address.
- **An iPhone asks its person**, once, before an app may reach other devices on the Wi-Fi.

`embed` beside a key is refused. A component that names a key is copied to a server that you let ask the same services, and to nothing else. If a phone is to go on [without a connection](/guides/offline/) all the same, give the service to a component of its own:

- `messages` has the `outside` in its configuration, and [provides](/tutorials/first-app/#let-others-have-a-say) something that sends a message. It stays at the origin.
- `loans` asks `messages`, and may be copied to devices.

On a phone that is cut off, `loans` then hears that `messages` cannot be reached (:rust[`error.offline()`]:go[`appd.Offline(err)`]:kotlin[`error.offline`]), and can lend the book all the same. When the phone is connected again the origin does the loan once more, and this time the message goes out.

## What your app calls itself

Not every call needs a component. The code of your web app or phone app can call other services directly: a map, a payment provider's card form, analytics. appd doesn't stand in between.

Many of these come with a key that is meant to be seen, often called a public or publishable key. That one may be in your app. If a component hands it to the app, put it into the component's settings under a name that says so, such as `publicKey`:

```yaml
config:
  maps:
    publicKey: maps-1843
```

A key that must stay secret belongs in `appd secret`, and the call into a component.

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

## If it wants to see a certificate

Banks and public authorities often let in whoever shows a certificate, with a key or without one. You have it in a file, as text (PEM), with its private key. Keep that file as you keep a key:

```sh unrun
appd secret bank/certificate --file bank.pem
```

```yaml
outside:
  bank:
    url: https://api.bank.example/v1
    certificate: { $secret: bank/certificate }
```

`appd` answers whose certificate it is and until when it is good. One that has run out, or whose private key belongs to another one, it refuses.

**When a new one is due**, run the same command with the new file. The next question goes out with it, and what is under way goes on. If the bank does not know the new one yet and says so while the connection is made, appd shows it the one from before, as it does [with a key](#when-the-key-changes). Not every server says so: some only close the connection. Then `appd secret bank/certificate --back` puts the old one back. There can be a list of certificates too.

**A server in your building** shows one of its own. Its text stands in [the file on that server](/guides/servers/#a-server-in-a-building), with its line ends as JSON writes them. `jq` prints what the file has to say then:

```sh unrun
jq --rawfile pem desk.pem '.bank = { url: "https://api.bank.example/v1", certificate: $pem }' outside.json
```

## If its own certificate is from your company

A system inside a company often has a certificate from an authority that only the company knows. Say so in the composition, and tell `appd` whom to believe:

```yaml
outside:
  billing:
    url: https://billing.library.internal
    tls: own
```

```sh unrun
appd authority add company.pem --name company
```

`company.pem` is the certificate of the authority, without its private key. From then on a system with `tls: own` is believed if its certificate is from an authority that you added, and no other is. `appd authorities` lists them, and `appd authority remove company` takes one away.

**When the authority changes**, add the new one beside the old one first. Take the old one away once your systems show certificates from the new one.

## If it does not speak HTTP

For a system that does not speak HTTP, such as a database or a mail server, see [Sign in to another system](/guides/passwords/). Only the origin connects to one: whoever is cut off hears that it is offline.

## What you can rely on

- **A key that is written out is refused.** Put one into a composition by mistake, and `appd dev` and `appd apply` say `TYPED_KEY` and what to write in its place.
- **So is anything that looks like a key** in the settings of a component that devices are given, and a `publicKey` that begins as a secret one does.
- **A device is told the address of what it may ask itself**, and of everything else the name. It is never told a key.
- **Only a machine that you enrolled for it is believed** when it says what a printer or a provider answered.
- **The key goes over HTTPS only**, except to your own machine and to names that end in `.internal`.
- **A new key or certificate needs no restart.** Run `appd secret` again with the same name. The origin's next request uses it.
- **A wrong one stops nobody.** The one from before is used for as long as the service takes it, and the log says so. `appd secret texts/key --back` puts it back in the first place.

appd reads the composition, and not your code. A secret key in the source of a component, or in the files of a web app, goes wherever these go: keep it with `appd secret` instead.
