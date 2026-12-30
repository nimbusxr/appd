---
title: What needs the device
description: Put a camera on a screen, ask for the owner of a phone before something happens, have a phone sign what somebody agreed to, take somebody to a page elsewhere and back, and say what is there instead where an app cannot do it.
video:
  name: a-phone-signs
  title: What the phone can do
  shows: Ada hands a book back at the desk, and neither her phone nor the device at the desk has a connection. Her phone asks whether she agrees, and signs it. What it signed is on its screen as a code, for the desk. Then her phone reads the receipt of the desk with its camera, and says that the book is back. Last comes the line of the component that asks for the signature. The library is told of all that once there is a connection.
---

Blocks are rows, text, pictures, shapes and fields. A camera is none of these, nor is a map or a room to look around in. An app brings such a thing itself, under a name, and we call it a *piece*.

A piece is in the app when you release it. From then on, any component can use it. The component decides on which screen it is, how large, what it is told and what happens then, and it can change all that without a new app. It also says what is drawn where an app has no such piece.

This guide goes on with the library from [Your first screens](/tutorials/screens/). It finds a book by the number on its back, and asks for the owner of the device before a book is lent. `appd dev` runs in one terminal, and a second one is open in the folder `library`.

## A camera, or a field

`books` gets a third screen, with the camera on it. What the camera reads, it looks up with a request of its own:

```diff lang="toml" title="library/books/Cargo.toml"
 [dependencies]
 appd = { git = "https://github.com/nimbusxr/appd" }
+pieces = { git = "https://github.com/nimbusxr/appd", package = "appd-pieces" }
```

```sh go
cd books
go get github.com/nimbusxr/appd/starters/pieces/go
cd ..
```

```diff lang="kotlin" title="library/books/build.gradle.kts"
         implementation("us.nimbusxr.appd:component:0.1.+")
+        implementation("us.nimbusxr.appd:pieces:0.1.+")
```

The code for it:

```diff lang="rust" title="library/books/src/lib.rs"
 use appd::{blocks::{text, *}, screens::*, *};
+use pieces::blocks::{button, field};
 …
     ("villette", "Villette", "Charlotte Brontë", "#5b4478"),
 ];
 
+/// What stands below the lines on the back of each.
+const NUMBERS: [(&str, &str); 4] = [
+    ("9780141439587", "emma"),
+    ("9780141439549", "middlemarch"),
+    ("9780141439686", "persuasion"),
+    ("9780140434798", "villette"),
+];
+
 fn handle(r: &Request) -> Result {
 …
+            DESK.screen("scan", "Find a book")?;
+            let scan = Panel::new("scan").screen("scan");
+            DESK.panel(scan.entrypoint("Scan"))?;
             Ok(Value::Null)
         }
+        // The panel "scan": the camera, or a field if there is none.
+        ("Scan", _) => {
+            let find = || {
+                let number = json!({ "number": chosen("number") });
+                send("GET", "/books", number).go("book/{id}")
+            };
+            let typed = column([
+                field("number", "Number on the back")
+                    .kind(InputKind::Digits),
+                button("Find it", find()),
+            ]);
+            let says = json!({
+                "name": "number", "formats": ["ean_13"],
+            });
+            let camera = piece("scanner", says)
+                .on("found", find())
+                .style(style! { height: 320, border_radius: 16 })
+                .fallback(typed.style(style! { gap: 12 }));
+            show([camera])
+        }
+        // GET /books?number=9780141439587
+        ("Find", _) => {
+            let number = r.http().query["number"].clone();
+            match NUMBERS.iter().find(|(one, _)| number == *one) {
+                Some((_, id)) => ok(json!({ "id": id })),
+                None => refuse(404, "Not found")
+                    .at("number", "We have no book with this number"),
+            }
+        }
 …
-            show(grid_of(150, all).style(style! { gap: 14 }))
+            show([
+                button("Find by number", to("scan", &[])),
+                grid_of(150, all).style(style! { gap: 14 }),
+            ])
```

```diff lang="go" title="library/books/main.go"
 	. "github.com/nimbusxr/appd/sdk/go/screens"
+	pieces "github.com/nimbusxr/appd/starters/pieces/go"
 )
 …
 	{"villette", "Villette", "Charlotte Brontë", "#5b4478"},
 }
 
+// What stands below the lines on the back of each.
+var numbers = map[string]string{
+	"9780141439587": "emma",
+	"9780141439549": "middlemarch",
+	"9780141439686": "persuasion",
+	"9780140434798": "villette",
+}
+
 func handle(r *appd.Request) (any, error) {
 …
 			desk.Panel("about", Panel{Screen: "book", Entrypoint: "About"}),
+			desk.Screen("scan", "Find a book"),
+			desk.Panel("scan", Panel{Screen: "scan", Entrypoint: "Scan"}),
 		)
+	// The panel "scan": the camera, or a field if there is none.
+	case "Scan":
+		number := Object{"number": Chosen("number")}
+		find := Send("GET", "/books", number).Go("book/{id}")
+		digits := blocks.Input{Name: "number", Kind: new(blocks.Digits)}
+		typed := Column(
+			pieces.Field(digits, "Number on the back"),
+			pieces.Button("Find it", find),
+		).Style(blocks.Style{Gap: new(12.0)})
+		says := Object{"name": "number", "formats": []string{"ean_13"}}
+		return Show(Piece("scanner", says).
+			On("found", find).
+			Style(blocks.Style{
+				Height: new(320.0), BorderRadius: new(16.0),
+			}).
+			Fallback(typed))
+	// GET /books?number=9780141439587
+	case "Find":
+		number, _ := r.HTTP().Query["number"].(string)
+		id, known := numbers[number]
+		if !known {
+			return nil, appd.Refuse(404, "Not found").
+				At("number", "We have no book with this number")
+		}
+		return appd.OK(Object{"id": id})
 …
-		return Show(GridOf(150, all...).Style(gap))
+		return Show(
+			pieces.Button("Find by number", To("scan", nil)),
+			GridOf(150, all...).Style(gap),
+		)
```

```diff lang="kotlin" title="library/books/src/wasmWasiMain/kotlin/Books.kt"
 import kotlin.wasm.WasmExport
+import pieces.blocks.button
+import pieces.blocks.field
 …
     Book("villette", "Villette", "Charlotte Brontë", "#5b4478"),
 )
 
+// What stands below the lines on the back of each.
+val numbers = mapOf(
+    "9780141439587" to "emma",
+    "9780141439549" to "middlemarch",
+    "9780141439686" to "persuasion",
+    "9780140434798" to "villette",
+)
+
 @WasmExport("appd_handle")
 …
             desk.panel("about", screen = "book", entrypoint = "About")
+            desk.screen("scan", "Find a book")
+            desk.panel("scan", screen = "scan", entrypoint = "Scan")
         }
+        // The panel "scan": the camera, or a field if there is none.
+        "Scan" -> {
+            val number = obj("number" to chosen("number"))
+            val find = send("GET", "/books", number).go("book/{id}")
+            val digits = InputKind.Digits
+            val typed = column(
+                field("number", "Number on the back", digits),
+                button("Find it", find),
+            ).style(Style(gap = 12.0))
+            val says = obj(
+                "name" to "number", "formats" to arr("ean_13"),
+            )
+            show(piece("scanner", says)
+                .on("found", find)
+                .style(Style(height = 320.0, borderRadius = 16.0))
+                .fallback(typed))
+        }
+        // GET /books?number=9780141439587
+        "Find" -> {
+            val id = numbers[r.http.query["number"].text] ?: refuse(
+                404, "Not found",
+                "number" to "We have no book with this number",
+            )
+            ok(obj("id" to id))
+        }
 …
-            show(covers.style(Style(gap = 14.0)))
+            show(
+                button("Find by number", to("scan")),
+                covers.style(Style(gap = 14.0)),
+            )
```

```diff lang="json" title="library/books/component.json"
   "activate": "Join",
-  "claims": { "desk.ui": { "screen": ["books", "book"] } }
+  "claims": { "desk.ui": { "screen": ["books", "book", "scan"] } },
+  "routes": [
+    { "method": "GET", "path": "/books", "entrypoint": "Find" }
+  ]
```

```console stays
[appd] library has the new books (… s)
```

Open `http://127.0.0.1:8787/library/main/desk` and press "Find by number", which is above the books now. There is no camera, but a field:

![A field "Number on the back", and below it a button "Find it".](../../../assets/screens/no-camera.png)

Our web app has no piece called `scanner`, so it draws the :rust[`fallback`]:go[`Fallback`]:kotlin[`fallback`]. That can be any blocks, and here it does the same work: type `9780141439587`, press "Find it", and you are at *Emma*.

This is what a component says to a piece:

- **:rust[`piece("scanner", …)`]:go[`Piece("scanner", …)`]:kotlin[`piece("scanner", …)`]** is its name, and what it is told. This one wants to know under which name it puts what it reads, and which kinds of codes to look for.
- **:rust[`on("found", …)`]:go[`On("found", …)`]:kotlin[`on("found", …)`]** is what is done when the piece says that something happened. Here it is the same request that the button sends, with the number in it. :rust[`go`]:go[`Go`]:kotlin[`go`] leads to the book from the answer.
- **:rust[`style`]:go[`Style`]:kotlin[`style`]** is how large it is, as for any block.

## Give the web app the camera

appd comes with a scanner for the browser. The web app says that it has one:

```ts title="library/web/app.ts"
import { scanner } from "@nimbusxr/appd-pieces/scanner";
import { start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

start({ pieces: { scanner } });
```

```console stays
[appd] library has the new library-web (… s)
```

Load the page again. In Chrome, the browser asks whether the page may use the camera, and then you see its picture. Hold the back of a book in front of it. Safari and Firefox cannot read codes, so there the field stays, as it does if you say no, or if a computer has no camera.

The name `scanner` is ours: the component and the app both use it, and appd does not know it. Whatever else reads codes can take its place under the same name.

## Give the phones the camera

If you have built [an app for a phone](/tutorials/screens/#on-a-phone), it gets the camera in the same way: under a name, from a library by itself.

For the iPhone that is the package `AppdCamera`, and a sentence that iOS shows when it asks for the camera:

```diff lang="swift" title="library/ios/Package.swift"
                 .product(name: "AppdUI", package: "appd-swift"),
+                .product(name: "AppdCamera", package: "appd-swift"),
```

```diff lang="xml" title="library/ios/Info.plist"
   <key>UILaunchScreen</key><dict/>
+  <key>NSCameraUsageDescription</key><string>To find a book by the number on its back</string>
```

```diff lang="swift" title="library/ios/Sources/Library.swift"
+import AppdCamera
 import AppdUI
 …
-            AppdScreens(at: "http://127.0.0.1:8787/library/main/desk")
+            AppdScreens(
+                at: "http://127.0.0.1:8787/library/main/desk",
+                pieces: ["scanner": CameraScanner.self]
+            )
```

```sh
(cd ios && xcodebuild -quiet -scheme Library -destination "generic/platform=iOS Simulator" -derivedDataPath build)
cp ios/build/Build/Products/Debug-iphonesimulator/Library ios/Info.plist ios/Library.app/
```

For Android it is the library `android-camera`, which brings the permission along:

```diff lang="kotlin" title="library/android/build.gradle.kts" app
     implementation("us.nimbusxr.appd:compose:0.1.+")
+    implementation("us.nimbusxr.appd:android-camera:0.1.+")
```

```diff lang="kotlin" title="library/android/src/main/kotlin/Library.kt" app
+import us.nimbusxr.appd.camera.CameraScanner
 import us.nimbusxr.appd.ui.AppdScreens
 …
-            AppdScreens(at = "http://127.0.0.1:8787/library/main/desk")
+            AppdScreens(
+                at = "http://127.0.0.1:8787/library/main/desk",
+                pieces = mapOf("scanner" to { CameraScanner(it) }),
+            )
```

```sh
export ANDROID_HOME="$HOME/Library/Android/sdk"
mise exec gradle@9.9 java@temurin-21 -- gradle -q -p android assembleDebug
```

For Flutter it is the package `appd_camera`, for both phones. It brings Android's permission along, and the iPhone needs its sentence here too:

```diff lang="yaml" title="library/flutter/pubspec.yaml" flutter
   appd_ui: ^0.1.0
+  appd_camera: ^0.1.0
```

```diff lang="dart" title="library/flutter/lib/main.dart" flutter
+import 'package:appd_camera/appd_camera.dart';
 import 'package:appd_ui/appd_ui.dart';
 …
-void main() => runApp(const AppdScreens(at: at));
+void main() => runApp(AppdScreens(
+  at: at,
+  pieces: {'scanner': (_, piece) => CameraScanner(piece)},
+));
```

```diff lang="xml" title="library/flutter/ios/Runner/Info.plist" flutter
 	<key>UIApplicationSupportsIndirectInputEvents</key>
 	<true/>
+	<key>NSCameraUsageDescription</key>
+	<string>To find a book by the number on its back</string>
```

```sh flutter
(cd flutter && flutter build ios --debug --simulator)
(cd flutter && flutter build apk --debug --target-platform android-arm64)
```

Put them on the phones as before. An iPhone in the Simulator has no camera, so you see the field there as well; on a real one it is the camera. An app on Android asks whether it may use the camera, and shows the field if it may not.

If no copy of *Emma* is at hand, hold the phone in front of this:

![The barcode of the number 9780141439587.](../../../assets/screens/emma.svg)

You get to the book's screen without pressing anything. The camera of an Android emulator looks into a room that is made up.

This time the apps had to be built again, because the camera is something new in them. The next screen with a camera on it, from whichever component, needs no new app.

In React Native it is the package `@nimbusxr/appd-react-native-camera`: `pieces={{ scanner: CameraScanner }}`. The app in appd's repository has it, with the sentence in `ios/Library/Info.plist`.

## Ask for the owner

Some things should not happen just because a phone lies on a table. A button can ask first whether whoever presses it is the owner of the device, and the device finds out with their face, their finger or their code. In `loans`, that is one word more:

```diff lang="rust" title="library/loans/src/lib.rs"
             show([
                 field("to", "Who takes it?"),
-                button("Lend it", lend.done("Lent to {to}")),
+                button("Lend it", lend.done("Lent to {to}")
+                    .owner("To lend this book")),
             ])
```

```diff lang="go" title="library/loans/main.go"
 		return Show(
 			pieces.Field("to", "Who takes it?"),
-			pieces.Button("Lend it", lend.Done("Lent to {to}")),
+			pieces.Button("Lend it", lend.Done("Lent to {to}").
+				Owner("To lend this book")),
 		)
```

```diff lang="kotlin" title="library/loans/src/wasmWasiMain/kotlin/Loans.kt"
             else show(
                 field("to", "Who takes it?"),
-                button("Lend it", lend.done("Lent to {to}")),
+                button("Lend it", lend.done("Lent to {to}")
+                    .owner("To lend this book")),
             )
```

```console stays
[appd] library has the new loans (… s)
```

How a device asks is again something that an app brings. Our web app does not yet, so there "Lend it" now says "This page has no way to ask for that, so nothing was done", and nothing is lent. In a browser, a passkey does it:

```ts title="library/web/app.ts"
import { scanner } from "@nimbusxr/appd-pieces/scanner";
import { start } from "@nimbusxr/appd-react";
import { passkey } from "@nimbusxr/appd-web/passkey";
import "@nimbusxr/appd-react/style.css";

start({ pieces: { scanner }, owner: passkey });
```

```console stays
[appd] library has the new library-web (… s)
```

Browsers only do this for an address with a name. So open `http://localhost:8787/library/main/desk`, choose a book, and lend it. The first time, the browser makes a passkey for the library, and from then on it asks for it. If somebody says no, the book is not lent.

On the phones, `AppdScreens` asks by itself. An iPhone app only has to say what for, in a sentence that iOS shows:

```diff lang="xml" title="library/ios/Info.plist"
   <key>UILaunchScreen</key><dict/>
+  <key>NSFaceIDUsageDescription</key><string>To make sure that it is you</string>
```

```sh
cp ios/Info.plist ios/Library.app/
```

Without the sentence it asks nobody and lends nothing, and tells you what is missing. An iPhone in the Simulator says yes by itself until you give it a face, with "Enrolled" in the menu under Features, Face ID. An app in Flutter says the sentence in `flutter/ios/Runner/Info.plist`, one in React Native in the `Info.plist` of its iPhone app, and either has to be built again.

The app for Android stays as it is, in Flutter and React Native too. It asks for a finger, a face, or how you unlock the phone. An emulator without a lock says yes by itself, as long as the app is a debug build like ours. To be asked there as well, set a PIN in its settings, under Security. A phone without a lock lends nothing, and says that one has to be set first.

Whoever is turned down reads that only the owner of the device can do that, and the book is not lent. These words are the app's: `AppdScreens` takes others as `words`.

This protects somebody whose device lies there unlocked, and it does nothing else. Your component hears nothing about it, and a request that comes from elsewhere is not asked. Who may do what, a component still has to [decide by itself](/explanations/security/).

## Let somebody agree on their own device

A reader stands at the desk and wants to hand a book back, and there is no connection: not on their phone, and not on the device at the desk. That device cannot ask anybody who they are. But their phone can say it, and sign it, together with the one thing that they want done.

A button does that when it has a :rust[`sign`]:go[`Sign`]:kotlin[`sign`]. This one is on the screen of a book that somebody has:

```rust
let back = post("/returns", json!({ "book": id })).sign(
    sign(format!("Hand back {title}"), "code")
        .record(format!("main/card/{reader}"))
        .came("answer"),
);
show([
    button("Hand it back at the desk", back),
    refusal("code"),
    piece("code", json!({ "text": chosen("code") })),
    text(Text { chosen: Some("answer".into()), ..Text::default() }),
])
```

```go
back := Post("/returns", Object{"book": id})
back.Sign = &blocks.Sign{
	Agrees:  "Hand back " + title,
	Into:    "code",
	Records: &[]string{"main/card/" + reader},
	Came:    new("answer"),
}
return Show(
	pieces.Button("Hand it back at the desk", back),
	Refusal("code"),
	Piece("code", Object{"text": Chosen("code")}),
	TextOf(blocks.Text{Chosen: new("answer")}),
)
```

```kotlin
val back = post("/returns", obj("book" to id)).sign(
    "Hand back $title", into = "code",
    records = listOf("main/card/$reader"),
    came = "answer",
)
show(
    button("Hand it back at the desk", back),
    refusal("code"),
    piece("code", obj("text" to chosen("code"))),
    text(chosen("answer")),
)
```

Nothing is sent when somebody presses it. The app asks them first whether they agree, with the sentence that you wrote, "Hand back Emma". Only when they say yes does their phone sign the request and the sentence, and what it signed stands on the screen under the name `code`. The piece of that name, which every app made with our starters has, holds it up as a QR code. It is good once, for ten minutes; :rust[`holds("30s")`]:go[`Holds: new("30s")`]:kotlin[`holds = "30s"`] says otherwise, for an hour at most.

The records it shows have to be the reader's own, with `"copy": "subject"` in the manifest. The phone needs a copy of them, so ask for them when you draw the screen.

The device at the desk is one that the operator [enrolled](/guides/offline/#start-a-device). Its scanner reads the code, and the app opens the screen that the shell has for this, `"shown": "handed"` in its configuration. There your component learns who it is and what they want, from :rust[`presented()`]:go[`WhoPresented()`]:kotlin[`presented()`]:

```rust
let Some(who) = presented() else { return hide() };
show([
    text(format!("{} wants to", who.subject)),
    agreed(&who.id),
    button("Take it back", post("/returns", who.body.clone())),
    piece("code", json!({ "text": slip(&who.id) })),
])
```

```go
who := appd.WhoPresented()
if who == nil {
	return Hide()
}
return Show(
	Text(who.Subject+" wants to"),
	TextOf(blocks.Text{Agreed: &who.ID}),
	pieces.Button("Take it back", Post("/returns", who.For.Body)),
	Piece("code", Object{"text": Object{"$slip": who.ID}}),
)
```

```kotlin
val who = presented() ?: return hide()
return show(
    text("${who.subject} wants to"),
    agreed(who.id),
    button("Take it back", post("/returns", who.body)),
    piece("code", obj("text" to slip(who.id))),
)
```

- **:rust[`agreed(…)`]:go[`Agreed`]:kotlin[`agreed(…)`]** is the sentence that the reader said yes to. The device draws it, and your component is not told it: so whoever stands at the desk reads the same words.
- **The request** is done in the reader's name if it is the one they agreed to, and refused if anything about it is different. In the manifest, its route says `"presented": "offline"`.
- **:rust[`slip(…)`]:go[`$slip`]:kotlin[`slip(…)`]** is what the device answers once it is done. The reader's phone reads it in the same way, and then what the desk said stands under `answer`.

The rest of the reader's page is still as old as their last connection, and may go on saying when the book is due. So let what is not true any more give way to the answer, with :rust[`.show(equals("answer", ""))`]:go[`.Show(Equals("answer", ""))`]:kotlin[`.show(equals("answer", ""))`] on it and :rust[`.value("answer", "")`]:go[`.Value("answer", "")`]:kotlin[`.value("answer", "")`] around it. If another panel shows it, the name begins with that panel's: :rust[`.came("loan/answer")`]:go[`Came: new("loan/answer")`]:kotlin[`came = "loan/answer"`] puts the answer under the name `answer` in the panel `loan`.

When the device at the desk has a connection again, it sends what it did, and the origin checks all of it once more.

A page in a browser can do this too, if the application [is on the device](/guides/offline/). One that is not says so where you put :rust[`refusal("code")`]:go[`Refusal("code")`]:kotlin[`refusal("code")`].

Two things are left to you. The sentence has to say what the request does, because appd cannot know that. And who may do something in somebody's name is a question for the component that does it.

## Take somebody to a page elsewhere, and back

A reader owes a fee, and somebody else takes the money: on a page of theirs, which your library never sees. A button can take the reader there. When they are back, what they pressed is sent, with what they came back with. That is one word more, :rust[`visiting`]:go[`Visiting`]:kotlin[`visiting`]:

```rust
let sent = json!({ "loan": id, "came": chosen("came") });
button("Pay the fee", post("/fees", sent)
    .done("Thank you")
    .visiting("{address}", "came"))
```

```go
sent := Object{"loan": id, "came": Chosen("came")}
pieces.Button("Pay the fee", Post("/fees", sent).
	Done("Thank you").
	Visiting("{address}", "came"))
```

```kotlin
val sent = obj("loan" to id, "came" to chosen("came"))
button("Pay the fee", post("/fees", sent)
    .done("Thank you")
    .visiting("{address}", "came"))
```

The page has an address of its own for each fee, so only the answer to the request can say it. That is what `{address}` stands for: that property of the answer. So your component is asked twice. The first time, it learns where the reader will come back to, asks whoever takes the money for a page, and answers with its address. The app takes the reader there. When they are back it asks again, and `said` has what stood behind the `?` of the address that they came back to:

```rust
let came = &r.http().body["came"];
if came["said"].is_null() {
    // They have not been there yet, and come back to `came["at"]`.
    let page = asks_for_a_page(&loan, &came["at"])?;
    return ok(json!({ "address": page["url"] }));
}
if !is_paid(&loan)? {
    return refuse(422, "The fee was not paid");
}
ok(json!({ "paid": true }))
```

```go
var sent struct {
	Loan string
	Came struct{ At, Said string }
}
if err := r.HTTP().Read(&sent); err != nil {
	return nil, err
}
if sent.Came.Said == "" {
	// They have not been there yet, and come back to `Came.At`.
	page, err := asksForAPage(sent.Loan, sent.Came.At)
	if err != nil {
		return nil, err
	}
	return appd.OK(Object{"address": page.URL})
}
paid, err := isPaid(sent.Loan)
if err != nil {
	return nil, err
}
if !paid {
	return nil, appd.Refuse(422, "The fee was not paid")
}
return appd.OK(Object{"paid": true})
```

```kotlin
val came = r.http.body["came"]
if (came["said"].none) {
    // They have not been there yet, and come back to `came["at"]`.
    val page = asksForAPage(loan, came["at"].text)
    return ok(obj("address" to page["url"]))
}
if (!isPaid(loan)) refuse(422, "The fee was not paid")
return ok(obj("paid" to true))
```

If your component knows the address, it writes it, and the reader leaves at once: :rust[`.visiting("https://sign.example/start?return={back}", "came")`]:go[`.Visiting("https://sign.example/start?return={back}", "came")`]:kotlin[`.visiting("https://sign.example/start?return={back}", "came")`]. `{back}` is where they come back to.

- **Do not believe what they came back with.** Anybody can write an address. Ask whoever takes the money whether it was paid, as above.
- **Somebody may never come back.** They pay and then close the page. So let whoever takes the money tell your component as well, if they can.
- **An answer without the address is the end of it.** Perhaps the fee was paid already. Nobody is taken anywhere then.
- **Whoever closes the page has pressed nothing**, and can press again. A device that has no connection takes nobody away: it says that it could not connect.
- **Only a page is opened**, over HTTPS. While you build something, one on your own machine may do without.

In a browser there is nothing to set up. People come back to the address of the shell, here `https://library.example/library/main/desk`. If whoever takes the money wants to know that address beforehand, tell them this one.

On the phones, `AppdScreens` opens the page over the app, in a window of the system's own, where people are signed in as in their browser. They come back to the app's id with `:/back` behind it, such as `example.library:/back`, and there is nothing to set up for that either. Some only send people back to a page. Then the app names one, `https://library.example/back`, in `visits` (in React Native, `back`), and [its domain says that the page is the app's](/guides/titles/).

## The pieces that come with appd

- **A scanner** reads barcodes and QR codes. It is told `name` and `formats`, and says `found`. With `over`, a block lies over the picture, such as a frame. On iPhone, on Android and in Chrome.
- **A code** holds up a text as a QR code: told `text`, and `below` for a block under it. On every platform, and `AppdScreens` has it already.
- **A scene** shows things in three dimensions that a component describes: boxes, lines, a room with shelves. It is told what is in it, and says `pressed`. On iPhone, on Android and in browsers.
- **A map** is told a `center`, a `zoom` and `markers`, and each marker has a block of its own. On iPhone only, so far.

An app in Flutter has the same three, from `appd_camera`, `appd_scene` and `appd_map`, and so has one in React Native, from `@nimbusxr/appd-react-native-camera`, `@nimbusxr/appd-react-native-scene` and `@nimbusxr/appd-react-native-map`: they show the iPhone's and Android's own.

You can write your own, for a chart from another library or a signature with a finger. In TypeScript a piece is a function that draws into an element; in Swift and Kotlin it is a view, in Dart a function that returns a widget, and in React Native a component of React. It hears what the component says to it, and it can answer two things: that something happened, or that it cannot be here, which brings the `fallback`. How to write one for a browser is in [the SDK for the web](/references/sdk-web/#drawing-blocks).

## With no connection

A piece works without one, as it is in the app. The scanner goes on reading. What happens then is a request like any other: `/books` cannot be asked, unless `books` is [on the device too](/guides/offline/).
