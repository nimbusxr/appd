---
title: Releasing to some people first
description: Run a new version beside the old one for a few people, watch it, and give it to everybody or take it back.
video:
  name: some-people-first
  title: Some people first
  shows: Two readers look at the same book, Maya in a browser and Ada on her phone. The lending team releases a new version to one reader in five. Ada is among them, and her phone has the new button at once, while Maya keeps the old one. Then the team gives it to everybody, and Maya's page has it too, without being loaded again.
---

While you write, `appd dev` runs whatever you saved last, and nobody minds. The people who use an application would. What they have stays as it is until you decide otherwise, and a new version need not go to all of them at once.

In this guide we release the library of the [tutorial](/tutorials/first-app/). Then a new version of `holds` runs beside the old one, first for one person and then for a fifth of all. We watch both, and decide.

## Release it

What people use is run by `appd serve`: on a server somewhere, or for this guide on your own machine. Stop `appd dev` in the first terminal with Ctrl+C, and start this in its place:

```sh stays instead
appd serve
```

```console
[appd] host ready at http://127.0.0.1:8787, …
```

The library is as you left it. But here, a version that was published never changes any more.

What people get is said in a composition of its own, because it is a decision: which version runs, and for whom. It goes into a folder of its own, so that `appd dev` finds only the one you write with:

```yaml title="library/live/library.yaml"
application: library
components:
  loans: 1.0.0
  holds: 1.0.0
```

Publish both components, and apply it:

```sh
appd publish loans holds
appd apply live/library.yaml
```

```console
…
library is at http://127.0.0.1:8787/library
  main/holds   holds@1.0.0   active
  main/loans   loans@1.0.0   active
```

For a [server somewhere else](/guides/servers/) the commands are the same. `APPD_URL` tells them where it is, and `APPD_KEY` which key it is managed with.

## The new version

`holds` has a weakness: whoever comes last gets the book. If *Utopia* is kept for Maya, and somebody then keeps it for Emil, Maya loses it without a word. In the new version, the first one keeps it:

```diff lang="rust" title="library/holds/src/lib.rs"
         ("entity:hold", "keep") => {
+            let had = text(&state::get("for").unwrap_or_default());
+            if !had.is_empty() && had != text(r.arg(0)) {
+                return refuse(409, format!("already kept for {had}"));
+            }
             state::put("for", r.arg(0));
```

```diff lang="go" title="library/holds/main.go"
 			who := appd.Arg[string](r, 0)
+			if had := appd.Get[string]("for"); had != "" && had != who {
+				return nil, appd.Refuse(409, "already kept for %s", had)
+			}
 			appd.Put("for", who)
```

```diff lang="kotlin" title="library/holds/src/wasmWasiMain/kotlin/Holds.kt"
             "keep" -> {
+                val had = state["for"]
+                if (!had.none && had != r.arg(0)) {
+                    refuse(409, "already kept for ${had.text}")
+                }
                 state["for"] = r.arg(0)
```

We also want to know whether people still get what they came for. A component can count that. It does so where it happens, and says in its manifest what it counts:

```diff lang="rust" title="library/holds/src/lib.rs"
-            created(entity("hold", &book, "keep", json!([who]))?)
+            let kept = entity("hold", &book, "keep", json!([who]))?;
+            count("kept", 1)?;
+            created(kept)
```

```diff lang="go" title="library/holds/main.go"
 		hold, err := appd.Entity[any]("hold", book, "keep", who)
 		if err != nil {
 			return nil, err
 		}
+		if err := appd.Count("kept", 1); err != nil {
+			return nil, err
+		}
 		return appd.Created(hold)
```

```diff lang="kotlin" title="library/holds/src/wasmWasiMain/kotlin/Holds.kt"
-            created(entity("hold", book, "keep", who))
+            val kept = entity("hold", book, "keep", who)
+            count("kept")
+            created(kept)
```

```diff lang="json" title="library/holds/component.json"
   "name": "holds",
   "version": "1.0.0",
+  "counts": { "kept": "A book was kept for somebody" },
```

Try to publish it like that:

```sh fails
appd publish holds
```

```console
appd: publishing holds@1.0.0 failed: holds@1.0.0 is already published with different contents; publish a new version
```

People are using 1.0.0. This is where versions begin: the new one gets a number of its own.

```diff lang="json" title="library/holds/component.json"
   "name": "holds",
-  "version": "1.0.0",
+  "version": "1.1.0",
```

```sh
appd publish holds
```

It is there now, and nobody gets it yet. Publishing a version and putting it in front of people are two steps.

## For one person

In the composition, the new version becomes a variant of the old one, with an audience:

```yaml title="library/live/library.yaml" {5-9}
application: library
components:
  loans: 1.0.0
  holds:
    artifact: holds@1.0.0
    variants:
      first-come:
        artifact: holds@1.1.0
        audience: { subjects: [ada] }
```

```sh
appd apply live/library.yaml
```

```console
library is at http://127.0.0.1:8787/library
  main/holds              holds@1.0.0   active
  main/holds~first-come   holds@1.1.0   active
  main/loans              loans@1.0.0   active
```

Both run now. For appd to give somebody the same one every time, it has to know who is asking. In a real application a component answers that, when people sign in. Our library has none, and then appd believes the header `x-subject`. That is good for trying things out, and for nothing else.

Maya gets the old version, and Ada the new one:

```sh
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: maya' -d '{"book": "utopia", "for": "Maya"}'
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: ada' -d '{"book": "utopia", "for": "Ada"}'
```

```console
{
  "book": "utopia",
  "for": "Maya"
}
{
  "error": {
    "code": "REFUSED",
    "message": "already kept for Maya"
  }
}
```

Both versions work on the same records: the new one found the hold that the old one had stored. If they stored them in different forms, the manifest would have to say so with [`schema` and `reads`](/references/manifest/#schema), and appd starts no version that cannot read what the other one writes. [Storing it in another form](/guides/records/#storing-it-in-another-form) says how.

## For a fifth of everybody

Give the audience a share. Ada stays in it, being named:

```diff lang="yaml" title="library/live/library.yaml"
-        audience: { subjects: [ada] }
+        audience: { percent: 20, subjects: [ada] }
```

```sh
appd apply live/library.yaml
appd assignment library --subject grace
```

```console
{
  "app": "library",
  "generation": …,
  "subject": "grace",
  "components": {
    "main/holds": {
      "arm": "main/holds~first-come",
      "offered": true
    }
  }
}
```

Grace is one of them. Who is in the share follows from their id and nothing else, so Grace gets the same version on every device and every day. If you raise the share, whoever was inside stays inside. Changing an audience restarts nothing.

A person keeps their side through the whole request, whatever components it passes. Whoever is not known, because no one says who they are, always gets the old version.

## Watch both

```sh
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: grace' -d '{"book": "evelina", "for": "Grace"}'
appd counts library --minutes 10
```

```console
…
    "main/holds~first-come": {
      "$answered": {
        "total": 1,
…
      "$refused": {
        "total": 1,
…
      "kept": {
        "total": 1,
…
```

appd counts by itself what a component answered, what it refused, and what failed. `kept` is ours. Each number is there for each version, so the two can be compared.

How long people waited is measured as well, without anybody writing anything for it. This says how many answers there were, and how many of them within 100 milliseconds:

```sh
appd times library --within 100
```

Look at both for as long as it takes to be sure. appd widens nothing by itself, and takes nothing back.

## Give it to everybody

When you are convinced, the variant becomes the component. In the file that is one line again:

```yaml title="library/live/library.yaml"
application: library
components:
  loans: 1.0.0
  holds: 1.1.0
```

```sh
appd apply live/library.yaml
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: emil' -d '{"book": "utopia", "for": "Emil"}'
```

```console
…
{
  "error": {
    "code": "REFUSED",
    "message": "already kept for Maya"
  }
}
```

## Or take it back

If it was a bad idea, write the old version there instead, and apply the file. Every version you published is still there. If the new one stores its records in another form, [release it in two steps](/guides/records/#so-that-you-can-go-back), and this works as well. Whoever had the new one gets the old one with their next request, and what the variant had added to others goes with it. What it stored stays:

```yaml title="library/live/library.yaml"
application: library
components:
  loans: 1.0.0
  holds: 1.0.0
```

```sh
appd apply live/library.yaml
```

## See and change what runs

A file like `live/library.yaml` is what you want the application to be, and `appd apply` makes it so. Later you may not have the file at hand, or somebody has changed the application since with a command. So ask appd what it is made of now:

```sh
appd get library
```

```console
application: library
components:
  holds: 1.0.0
  loans: 1.0.0
```

What it prints is again a file for `appd apply`. Put it into one, change that, and apply it:

```sh
appd get library > live/library.yaml
appd apply live/library.yaml
```

Or have it all in one step:

```sh unrun
appd edit library
```

That opens the same text in your editor. Change something, save it and close the editor, and it is applied.

- **Close it without a change**, and nothing happens.
- **If there is a mistake in it**, the editor opens again and says at the top what is wrong.
- **If somebody else changed the application while you were writing**, nothing is applied. appd says so, and in which file it has kept what you wrote.
- **Which editor it is** you say with `EDITOR`: `export EDITOR=nano`, or `export EDITOR="code --wait"` for VS Code.
- **A key is not in it**, only [its name](/guides/providers/#say-where-the-service-is). Comments are not in it either, and the components are in alphabetical order.

If your file is in Git, go on changing it there, so that everybody can see what was changed and why. `appd edit` changes what runs, and no file of yours.

## Something new, for some people only

There need not be an old version. A component can have an audience itself, and then it is offered to those people and to nobody else. For that, say in the manifest what the offer is:

```diff lang="json" title="library/holds/component.json"
   "name": "holds",
-  "version": "1.1.0",
+  "version": "1.2.0",
 …
   "routes": [
-    { "method": "POST", "path": "/holds", "entrypoint": "Hold" }
+    { "method": "POST", "path": "/holds", "entrypoint": "Hold", "phase": "offer" }
   ],
```

```yaml title="library/live/library.yaml" {5-6}
application: library
components:
  loans: 1.0.0
  holds:
    artifact: holds@1.2.0
    audience: { subjects: [maya] }
```

```sh
appd publish holds
appd apply live/library.yaml
```

Maya can have a book kept. For Emil there is no such address:

```sh
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: maya' -d '{"book": "rebecca", "for": "Maya"}'
curl -X POST http://127.0.0.1:8787/library/main/holds -H 'x-subject: emil' -d '{"book": "rebecca", "for": "Emil"}'
```

```console
{
  "book": "rebecca",
  "for": "Maya"
}
{
  "error": {
    "code": "NO_ROUTE",
    "message": "nothing in scope \"main\" of \"library\" serves POST /holds"
  }
}
```

The rule that `holds` adds to `loans` is not marked as an offer, so it is there for everybody. A book that is kept for Maya does not go to Emil:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -H 'x-subject: emil' -d '{"book": "rebecca", "to": "Emil"}'
```

```console
{
  "error": {
    "code": "REFUSED",
    "message": "kept for Maya"
  }
}
```

So mark what begins something, and leave unmarked what others rely on once it has begun. If nothing is marked, an audience hides nothing.

## What cannot be tried on some people

A component that others call or add to runs in one version, for everybody. `loans` is one: `holds` relies on it. If you give it a variant, appd refuses the file, and what is running goes on:

```yaml title="library/live/library.yaml" {3-8}
application: library
components:
  loans:
    artifact: loans@1.0.0
    variants:
      trial:
        artifact: loans@1.0.0
        audience: { percent: 20 }
  holds: 1.2.0
```

```sh fails
appd apply live/library.yaml
```

```console
appd: loans@1.0.0 provides capability "loans", which other components plug into; a component that provides a capability cannot be offered to an audience or have variants
```

So put what you want to try into a component of its own, one that adds to the others, as `holds` does. That goes for looks too, and [A look of your own](/guides/look/#another-look-for-some-people-first) shows how. With [`config`](/references/composition/#config) the two sides can also be the same version with different settings.

There are commands for each of these steps too, `appd variant`, `promote` and `unvariant`. They change the running application and not your file, so the next `appd apply` undoes them. Unless you get [the file as it is now](#see-and-change-what-runs) first.

## What a release may not stop

A manifest says what a component requires, and in which versions. `holds` requires `loans`. If a release would leave a component that runs now without something it requires, appd refuses that release before anything changes. Take `loans` out of the file:

```yaml title="library/live/library.yaml"
application: library
components:
  holds: 1.2.0
```

```sh fails
appd apply live/library.yaml
```

```console
appd: holds in scope "main" would stop: holds@1.2.0 requires "loans" ^1.0.0, and nobody would provide it. Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop holds
```

The same happens with a version of `loans` that offers 2.0.0 only, because `holds` asks for `^1.0.0`. It makes no difference whether you go forward or back. There are three ways on:

- **Release both together.** If the new `loans` and a `holds` that can use it are in the same file, nothing stops, and nothing is refused.
- **Go on offering 1.x** in the new `loans`, for as long as somebody requires it. `appd wiring library` says who does.
- **Say that it may stop**, with the words that the answer ends with. `holds` then waits, and starts by itself when there is a `loans` it can use. Each component has to be named, so you never stop one you did not know of.

If you take a component out with `appd remove`, you have said it already, and nobody asks.

appd goes by the manifests. It cannot know beforehand that a version will fail when it starts. That is what the few people are for who get it first.

## Go on writing

`appd dev` goes by the `library.yaml` in its own folder, not by the one in `live`. Name the version there that the manifest of `holds` has now. With an older number the older version goes on running, whatever you save:

```yaml title="library/library.yaml"
application: library
components:
  loans: 1.0.0
  holds: 1.2.0
```

Stop `appd serve` in the first terminal with Ctrl+C, and start `appd dev` in its place:

```sh stays instead
appd dev
```

```console
[appd] library is at http://127.0.0.1:8787/library (… s)
  main/holds   holds@1.2.0   active
  main/loans   loans@1.0.0   active
```

What you change from now on gets the next number when you release it.
