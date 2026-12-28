# ADR 113: An application is written in a folder of its own, and has versions once it is released

Status: accepted

**In the context of** somebody who begins an application with appd, or works on one,
**facing** that the command found its paths from appd's own folder only, that every edit needed a new version typed into two files, because a
published one never changes, and that the default shell waited for a component that says who people are, which appd has none of,
**we decided for** one command, `appd dev`, that runs the application in the folder where it is started and brings it up to date whenever a file is
saved; for a host that was started so, on which a version that is published again is its newest build; for a folder `.appd` beside the application with
what appd keeps for its developer; and for a manifest that may say what its component can do without (`optional`),
**and neglected** version numbers that the command makes up, versions that change on every host, a component of appd's that says "nobody" to whoever
asks who somebody is, and a second kind of shell for applications without people,
**to achieve** that a first answer takes three files and one command, that a first screen takes nothing which has to do with people, and that a change is seen less than half a
second after it is saved,
**accepting** that a development host keeps every build it was given until it begins anew (`--fresh`), and that one more field has to be understood by whoever
reads a manifest,
**because** a version is a promise to those who use something, and nobody does while it is being written.

## Detail

### `.appd`

What a host has, the key it is managed with and what was built are in `.appd`, in the folder where `appd dev` or `appd serve` was started. The other commands go by the nearest one, from where
they are run upwards. Paths are taken from where somebody stands. The folder has a `.gitignore` of its own, since there is a key in it.

### `appd dev`

`framework/cli/src/dev.rs`; `framework/cli/tests/serve.rs` runs it. What it builds is built by `framework/cli/src/make.rs`, as for every other command (`make_tests.rs` beside it).

- **It builds every component and web app below the folder**, not only what the composition names: a component may install others by their names, and no manifest says which.
- **A file counts as saved where its contents are others.** Folders called `target`, `build`, `dist` and `node_modules`, and hidden ones, are what tools leave, and are not looked at. A file that is in no component's folder may be
  part of any (a crate that two of them share): then all are built, which the compilers finish at once where nothing is new.
- **What cannot be built or applied is said, and what ran before goes on.** Each component stands for itself, so one that is half written keeps no other waiting. `spin watch` does the same. There, each component lists the files to watch. `wrangler dev` and `vite` watch the folder, as we do.
- **Why is said in a line**, with the compiler's first error, the file and the place in it, below what the compiler says itself. A fault in something that several components use is said once, of all of them.
- **What could not be built is tried again whenever anything is saved**, because what is wrong with it may be in another folder. Where the composition cannot be applied, what was built is seen in the application as it was.
- **What is being built is said at once**, and how many are left.
- **Crates that ask for the same are built in one call of cargo**, which builds what they share once and the rest side by side. Which ones do is what their `Cargo.toml` says, apart from `[package]`. In one call, what several crates use is built with the features
  that any of them asks for. So one that asks for something else is in another call, and each component comes out byte for byte as it does on its own. What is not built by cargo (Go, Kotlin, web apps) is built beside them, one after the other.
  For the largest example that is 13 calls instead of 46, and in the two largest 17 and 14 components are built side by side. With nothing new to compile, all 102 folders of this repository took 2 seconds instead of 8, while other work ran on the same machine.
- **The command that builds a web app finds what appd is built with**: its programs on the `PATH`, as esbuild, and its packages through `NODE_PATH`, as `@nimbusxr/appd-web` and `@nimbusxr/appd-react`, where the folder has none of its own. So the smallest web app is three files,
  without a `package.json` or an `npm install`. esbuild goes by `NODE_PATH`; vite and tsc do not.
- **What is saved together is applied together.** The composition is read when a round begins, before anything is built: saved while one is running, it would else run with the components beside it as they were built before.
- **A crate that is not whole holds up the others of its workspace.** Cargo reads every member before it builds one, and has no option to leave one out. It stops at a `Cargo.toml` without its `src/lib.rs`. This is said once, with the file, and what waited is built when the file is there.
- **It ends as `appd serve` does**: the host is killed and its port is free, whoever is still connected.
- **Measured** on one laptop, with everything downloaded before: 33 seconds from `git clone` to the first answer, of which the first `appd dev` took 31, since it builds appd; later it starts in half a second. From saving a file until
  the application answers with it 0.4 seconds, of which building took 0.3. No request failed meanwhile. (A release waits until nobody goes by the version before,
  up to a second: ADR 98. On this host that is a twentieth of a second.)
- *Not there yet:* a page that is open is not loaded again when its own files change.

### One version, several builds

What runs is told apart by the fingerprint of a build, never by its version (ADR 109). So a development host (`APPD_DEV_BUILDS=1`) has one rule more (`listed` in `framework/core/src/registry.rs`): a version that is published with other
contents is the new build from then on. The one before may still run, and stays on the list as `1.0.0-<fingerprint>`, which nobody can publish or name in a composition. Every other host refuses the second one, as before: so
the number is raised when something is released, and by whoever releases it.

Version numbers that the command makes up (`1.0.0-dev.3f2a91c7`) would have done it too. But the command would have had to put them into the composition, and a component that installs another by its version would not have found it.

### `optional`

`"optional": { "identity": "^1.0.0" }` is written as `requires` is.

- **Where a component is installed that offers it**, there is no difference to `requires`. It is waited for, and has to have the version.
- **Where none is**, the component runs all the same. What it calls there is answered with a 404, what others added there is an empty list, and what it wants to add there itself is left out. It is started again when somebody
  offers it, as with any other that it is connected to, and then adds it.
- **One that is installed and does not run is waited for.** That identity is broken is not to be taken for there being nobody (ADR 18).
- It is decided once, in the engine, and is part of what is published (`without` of an episode). So a device or a browser that goes on with no connection knows it as the origin does.
- `appd wiring` says "goes without". In the random histories of `framework/engine/tests/properties.rs` a third of all needs are optional.

The default shell says it of `identity`. Without one, everybody who looks is nobody in particular, and is given no session.
