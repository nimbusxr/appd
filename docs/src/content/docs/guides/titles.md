---
title: Titles, previews and links
description: Say what a screen is about to those who run no script, and have links to it open your app.
---

The web app draws a screen in the browser. A search engine often does not wait for that, and a messenger that shows what is behind a link never does. They read the page as it is sent, and so appd writes into it what the screen is about.

This guide goes on with the library from [Your first screens](/tutorials/screens/). First a book says what a link to it should show, and then such a link opens an app on a phone. `appd dev` runs in one terminal, and a second one is open in the folder `library`.

## Say what a screen is about

Every page has a title already: that of its screen, and the name of the application. The component whose screen it is can say more. In `books`, :rust[we go from `show_titled` to `show_headed`]:go[we go from `ShowTitled` to `ShowHeaded`]:kotlin[we give `show` a `head`]:

```diff lang="rust" title="library/books/src/lib.rs"
-                Some((_, title, author, _)) => show_titled(*title, [
+                Some((_, title, author, _)) => show_headed(*title,
+                    about(title, author), [
```

```diff lang="rust" title="library/books/src/lib.rs"
+/// What a link to a book shows.
+fn about(title: &str, author: &str) -> Head {
+    Head::new()
+        .title(format!("{title}, by {author}"))
+        .description(format!("Borrow {title} from our library."))
+        .property("og:type", "book")
+}
+
 fn handle(r: &Request) -> Result {
```

```diff lang="go" title="library/books/main.go"
+// What a link to a book shows.
+func about(b book) Head {
+	return Head{
+		Title:       b.Title + ", by " + b.Author,
+		Description: "Borrow " + b.Title + " from our library.",
+		Meta:        []Meta{{Property: "og:type", Content: "book"}},
+	}
+}
+
 func handle(r *appd.Request) (any, error) {
 …
-				return ShowTitled(b.Title,
+				return ShowHeaded(b.Title, about(b),
```

```diff lang="kotlin" title="library/books/src/wasmWasiMain/kotlin/Books.kt"
+/** What a link to a book shows. */
+fun about(book: Book) = head(
+    title = "${book.title}, by ${book.author}",
+    description = "Borrow ${book.title} from our library.",
+    properties = mapOf("og:type" to "book"),
+)
+
 @WasmExport("appd_handle")
 …
                 title = book.title,
+                head = about(book),
```

```console stays
[appd] library has the new books (… s)
```

This is what somebody has who asks for the page and runs nothing of it:

```sh
curl -s -H "accept: text/html" http://127.0.0.1:8787/library/main/desk/book/emma | grep -Eo "<title>.*</title>|<meta[^>]*>"
```

```console
<title>Emma, by Jane Austen</title>
<meta name="description" content="Borrow Emma from our library.">
<meta property="og:title" content="Emma, by Jane Austen">
<meta property="og:description" content="Borrow Emma from our library.">
<meta property="og:type" content="book">
…
```

- **A picture** is :rust[`.image(…)`]:go[`Image`]:kotlin[`image`]: a whole address, or one within the scope that begins with "/". Whoever shows a preview asks for it from elsewhere, so appd makes a whole address of it.
- **Anything else** goes in with :rust[`.name(…)` and `.property(…)`]:go[`Meta`, by its `Name` or its `Property`]:kotlin[`names` and `properties`]. appd does not know what it means and hands it on. Two things it leaves out: `http-equiv` and `referrer`, which tell a browser what to do.
- **What you say is text.** A title with `<script>` in it is a title with strange letters, and not a script.

What a messenger makes of all that is up to the messenger, and you only see it in the messenger itself.

## What a page does not say

A page is the same for everybody. So appd asks what it is about for nobody in particular, also when somebody is signed in. A screen that only shows itself to people who signed in has the title of the screen to sign in on, and nothing of its own.

Nobody waits long for it either. A browser waits 50 milliseconds, as it draws the screen and its title anyway. A messenger or a search engine only reads the page, so appd gives your component a second there. If it hasn't answered by then, or breaks down, the page goes out without. The same goes for a page that a device or a server in a building hands out while it has no connection: it is as you built it.

## Have links open your app

Say you have an iPhone app and an Android app for the library. A link to a book should open the app where it is installed, and the page everywhere else. Both phones ask the domain first whether it agrees: each looks for a file under `/.well-known/`.

You write these files, as Apple and Google want them. The first says which pages are the app's, and the second which app may have them:

```json title="library/links/apple.json"
{
  "applinks": {
    "details": [
      {
        "appIDs": ["ABCDE12345.org.example.library"],
        "components": [{ "/": "/library/main/desk*" }]
      }
    ]
  }
}
```

```json title="library/links/android.json"
[
  {
    "relation": ["delegate_permission/common.handle_all_urls"],
    "target": {
      "namespace": "android_app",
      "package_name": "org.example.library",
      "sha256_cert_fingerprints": [
        "14:6D:E9:83:C5:73:06:50:D8:EE:B9:95:2F:34:FC:64:16:A0:83:42:E6:1D:BE:A8:8A:04:96:B2:3F:CF:44:E5"
      ]
    }
  }
]
```

The composition names them, with the names they are asked for by:

```diff lang="yaml" title="library/library.yaml"
 application: library
+wellKnown:
+  apple-app-site-association: links/apple.json
+  assetlinks.json: links/android.json
 components:
```

```console stays
[appd] library is as library.yaml says now (… s)
```

```sh
curl -s http://127.0.0.1:8787/.well-known/apple-app-site-association
```

```console
{
  "applinks": {
    "details": [
…
```

appd hands them out as they are. A name ends with `.json`, `.txt` or nothing, and a file has at most 256 kB. A file whose name has no ending goes out as JSON if it is JSON, and as plain text if not, which is what some services look for to see that a domain is yours. If it begins with `{` or `[` and is not JSON, there is a mistake in it: `appd apply` refuses it and says where.

A name is one part of the address. What a certificate authority looks for under `/.well-known/acme-challenge/` is two, and is for whoever gets your certificate to answer: the balancer.

The files say nothing without the apps, which have to name the domain too. For iOS that is `applinks:library.example` among the app's associated domains. For Android it is an intent filter for `https://library.example` with `android:autoVerify="true"`. Then a link comes into the app like any other. The starter packages for SwiftUI, Compose, Flutter and React Native pass it on by themselves. (With React Native, the iPhone app itself hands links to it, in two lines: `appd/examples/library/react-native/ios/Library/App.swift` has them.) If you draw the screens yourself, give it to `app.open(link:)` in Swift, `app.open(link)` in Kotlin, `app.follow(FromLink(link, development: false))` in Dart, or `led(link, at)` in React Native, where `at` is the address that your app shows: you get the place it leads to. It has to be one of the application that is open, and nothing else in the link counts, since anybody can send one.

### Several applications at one address

All applications that one appd runs share the root of its address, so each name there belongs to one of them. If a second one names the same file, `appd apply` refuses that and says whose it is. The name is free again once the first no longer says it.

If both applications are at the same domain, they need only one file: both formats list as many apps as you like, each with its own pages. Pick the application that names the file, and write both apps into it.

If each has a domain of its own, as we recommend for [servers](/guides/servers/#on-a-real-server), each has a file of its own. An application's files are always at its own address too, here at `/library/.well-known/assetlinks.json`. The balancer hands on to there what the application's domain is asked for under `/.well-known/`. With `root: false` an application keeps out of the shared root:

```yaml
wellKnown:
  assetlinks.json: { file: links/android.json, root: false }
```

Only whoever operates appd can say this. A team that releases its own components cannot, because the file speaks for the whole domain.

### Try it on your domain

Phones check the real domain, over HTTPS and without redirects, so try this where your application is, and not on your own machine.

An iPhone does not ask your domain itself. It asks a server of Apple's, which fetches your file within 24 hours, and it looks for a newer one about once a week. So have the file in place before the app is out. While you develop, `applinks:library.example?mode=developer` has the phone ask your domain directly. That only works for an app signed for development, on a phone whose owner has allowed it.

This is what [Apple](https://developer.apple.com/documentation/xcode/supporting-associated-domains) said on 26 December 2026, [also about that mode](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.associated-domains). What Google wants is in [its documentation](https://developer.android.com/training/app-links/configure-assetlinks). Look at both before you release, as either may change it.
