# ADR 146: What people build with is named after nimbusxr, and comes from where its tools look

Status: accepted

**In the context of** SDKs and starters in six languages that somebody had to have this whole repository for,
**facing** that `@appd` on npm and the domain appd.dev belong to others, so that `@appd/web` and a Maven group `dev.appd` could never be ours, and that each language's tools look in one place of their own,
**we decided for** names below nimbusxr, which is ours (`@nimbusxr/appd-web`, `us.nimbusxr.appd:android`, `github.com/nimbusxr/appd/sdk/go`), and for publishing each where its tools look: npm, Maven Central, pub.dev, a tag here for Go and for Rust,
and a repository of its own for Swift. One program lays all of it out (`sdk/publish/pack.mjs`), another takes it in empty projects as a stranger would (`tried.mjs`), and a tag of release-please publishes it once somebody approved (`publish.yml`),
**and neglected** to keep the short names and own none of them; a second name on npm that points to the first; TypeScript as it is written here, which an app would have to compile with our settings; a `Package.swift` at the root of this repository; and to publish by hand,
**to achieve** that an app or a component is begun with the one line that its language has for that, in an empty folder,
**accepting** longer names; a repository, `nimbusxr/appd-swift`, that only releases write; a first version on npm and pub.dev that a person has to make, as both trust a workflow only for a package that is there; and two secrets for Maven Central, which knows no pass from GitHub,
**because** a name cannot be changed any more once somebody depends on it, and nobody does yet.

## Detail

- **What is named how** is in [`sdk/publish/README.md`](../../sdk/publish/README.md). What a component in Go or Kotlin writes in its code stays as it was: the package is `appd`. On pub.dev `appd` and what begins with it was free.
- **What keeps its name**: the ids of the example apps, which some have on their phones, and what a phone calls an entry in its Keychain. Another name there would be another app, or somebody signed out.
- **Swift.** Swift Package Manager takes every tag of a repository that is a number for a version of the package, and here `v0.1.0` is appd's. It clones the whole repository for it. And the package has to name the edge host, a file of the release, by its checksum, which is known
  only after the commit that the release is made of. So each release writes the sources and that line into a repository that has nothing else.
- **The edge host**, which an app needs to go on with no connection, is in packages of its own: `AppdNode`, `us.nimbusxr.appd:android-node`, `appd_node`, `@nimbusxr/appd-react-native-node`. On Android it was a part of the SDK until then; an app without one has nothing of it now, and does not say either that it
  may talk to itself without HTTPS. It is built for iPhones, for simulators on a Mac with Apple's processor, and for 64-bit ARM on Android.
- **Android checks a certificate** with a class of the authors of rustls, which is not on Maven Central. It is in `android-node`, so that whoever takes that needs no repository besides Google's and Maven Central.
- **A version** says which appd it is for (`0.1.2026122801`). A starter names the SDK that was there when it was released, and takes every later one of the same minor.
- **Nothing keeps a token** of npm or pub.dev: both know `publish.yml` in this repository, with the environment `release`.
