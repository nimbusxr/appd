# What is published

What is out, and since when, is in [the releases](https://github.com/nimbusxr/appd/releases): `sdk-v…` for what is in `sdk/`, `starters-v…` for the starters.

What somebody writes a component or an app with comes from where their tools look for such things, and nobody needs this repository for it:

| For | From | Named |
|---|---|---|
| A component in Rust | this repository, by a tag | `appd = { git = "https://github.com/nimbusxr/appd", tag = "sdk-v…" }`, and `appd-pieces` with a tag `starters-v…` |
| A component in Go | this repository, by a tag `sdk/go/v…`, and `starters/pieces/go/v…` for the pieces | `github.com/nimbusxr/appd/sdk/go`, and `github.com/nimbusxr/appd/starters/pieces/go` |
| A component in Kotlin | Maven Central | `us.nimbusxr.appd:component`, and `us.nimbusxr.appd:pieces` |
| The web | npm | `@nimbusxr/appd-web`, `@nimbusxr/appd-react`, `@nimbusxr/appd-pieces` |
| React Native | npm | `@nimbusxr/appd-react-native`, with `-node`, `-camera`, `-map` and `-scene`, and `-ui` for a whole app |
| Android | Maven Central | `us.nimbusxr.appd:android`, with `android-blocks`, `-node`, `-camera` and `-scene`, and `compose` for a whole app |
| iPhone and iPad | `github.com/nimbusxr/appd-swift`, which only a release writes to | `Appd`, `AppdNode`, `AppdBlocks`, `AppdCamera`, `AppdMap` and `AppdScene`, and `AppdUI` for a whole app |
| Flutter | pub.dev | `appd`, `appd_blocks`, `appd_phone`, `appd_node`, `appd_camera`, `appd_map` and `appd_scene`, and `appd_ui` for a whole app |

`appd build` needs none of it for a web app: it brings `@nimbusxr/appd-web`, `-react` and `-pieces` along.

A version is appd's major and minor, and then the day: `0.1.2026122801`. What is in `sdk/` has one, what is in `starters/` another, and a starter
says from which SDK on it works. (Of the pieces in Go that is a line in `starters/pieces/go/go.mod`, which each release of the SDKs brings up to
date: `extra-files` in `release-please-config.json`.)

| Here | |
|---|---|
| `pack.mjs` | Lays all of it out in a folder, as it will be: JavaScript with its types, a Maven repository, packages for pub.dev, the Swift package |
| `tried.mjs` | Takes what is in that folder as a stranger would: in empty projects outside this repository, with nothing of it |
| `maven.init.gradle`, `android/`, `swift/` | What `pack.mjs` hands to Gradle, and the one Package.swift of the published package |

`.github/workflows/publish.yml` does both for each change, and publishes when release-please made a tag `sdk-v…` or `starters-v…`.
By hand, without publishing:

```sh
sh framework/edge/phone/build.sh xcframework out/edge   # the edge host for an iPhone and its simulator, on a Mac
sh framework/edge/phone/build.sh android out/edge
node sdk/publish/pack.mjs out --sdk 0.1.2026122801 --starters 0.1.2026122801 --react-native <a node_modules with React Native in it>
node sdk/publish/tried.mjs out
```

**Why Swift has a repository of its own.** Swift Package Manager wants a `Package.swift` at the root of a repository and takes every tag there that
is a number for a version of it. Here `v0.1.0` is appd's own, so an app would get appd's version for the SDK's, and all of this repository with it. And the
package names the edge host by its checksum, which is known only after it was built. So each release writes both into a repository that has nothing else.
