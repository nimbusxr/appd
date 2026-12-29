# Contributing to appd

Thanks for having a look. appd is in beta and changes quickly, so please talk to us before you put days into something.

## Setup

Install [mise](https://mise.jdx.dev), then from the repository root:

```sh
mise install          # Node, Rust, Go, Java, Gradle and Zig, at the versions the repository pins
npm install
lefthook install      # looks for secrets before each commit
mise run test         # everything that needs no server; what is for Flutter and React Native only where they are there
```

On Linux you need Clang as well, which compiles SQLite to WebAssembly.

What each folder is, and how to run it, is in [docs/inside.md](docs/inside.md). The scenarios need
[axx](https://axx.nimbusxr.us), and a cloud on your machine needs Docker: [acceptance/README.md](acceptance/README.md).

## Making a change

1. **Open an issue first** for anything bigger than a bug fix, so we can agree on the approach. A change to what others
   build on (a manifest, a composition, the building blocks' schema, an SDK, the `appd` command, what is stored) needs a
   decision record in [`docs/adrs/`](docs/adrs/README.md).
2. **appd knows no domain.** Nothing in `framework/`, `sdk/` or `starters/` has a word for a customer, a role, a kind of
   device or a place, nor names a file of `examples/` or `acceptance/`. `mise run test` fails where something does.
3. **It has to hold with no connection too.** Whatever you add, say what becomes of it on a device that is cut off.
4. **A promise is a scenario.** What appd promises is shown in `acceptance/features/`, black-box, with components that know
   no example. `docs/` claims nothing that no scenario shows.
5. **Generated files are committed and checked.** `mise run bindings` after a change to a Rust type the host sees,
   `mise run types` after one to the building blocks' schema.
6. **Conventional commits.** Pull requests are squash-merged and the title becomes the commit message, e.g.
   `feat(sdk-go): …` or `fix(edge): …`. Allowed types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`,
   `chore`, `revert`; add `!` for breaking changes.
7. **GitHub runs the checks.** For each pull request it runs what the change can have to do with: most parts of `mise run test`,
   and every scenario that needs no iPhone; what nodes and devices do runs against an edge server as well. The scenarios on iPhones run on a Mac of our own (by themselves, and
   never for a fork). `mise run dart:test`, `mise run react-native:test` and the tests in Kotlin of the Android SDK run nowhere but with you: say in the pull request if you could not run them.

[AGENTS.md](AGENTS.md) has the rest of the rules, by what you touch, with the test to run after each.

## Coding style

| Language | Style | What checks it |
| --- | --- | --- |
| Rust | As the code around it, and no warnings of the compiler | You: `mise run test` shows warnings, and does not fail because of them |
| TypeScript | Strict, with no `any` that is not needed | `mise run check`, and `mise run test` |
| Go | gofmt | Your editor |
| Feature files | The one layout `axx fmt` writes | `axx fmt`, before `axx run` |
| Every other file | [`.editorconfig`](.editorconfig) | Your editor |

## Developer Certificate of Origin

Every commit must be signed off (`git commit -s`), certifying the
[Developer Certificate of Origin](https://developercertificate.org/). This applies equally to changes written with AI
assistance: a human contributor reviews the change and signs off, and the PR template asks you to tick "AI-assisted" when
it applies.

## Releases

Releases are automated with release-please: merged conventional commits accumulate in a release PR, and merging that PR is what
releases them: it tags the version, and the rest goes by itself. While appd is `0.x`, breaking changes bump the minor version.

**appd leads.** Its versions count: `0.1.0`, `0.1.1`, `0.2.0`. An SDK or a starter takes appd's major and minor, and then the
day and which release of that day it is: `0.1.2026122701`. So a version says which appd it is for, and its third number is
none to match. When appd moves to another minor, the same release PR releases all of them for it. A `feat` or `fix` releases
the parts whose files it changes, and the SDKs too where it changes the edge host or what that is built from (`built-from` in
`release-please-config.json`), as apps on phones carry it. `.github/release-please` holds the plugin that gives release-please these
versions, with its tests.

**A release of appd** is built, tried and published by `release.yml`: a download for each system, `install.sh`, checksums and an
attestation on the release, a formula in `nimbusxr/homebrew-tap`, and `ghcr.io/nimbusxr/appd`. Every release begins as a
pre-release. appd's own stops being one when it was installed from GitHub as anybody does it; those of the SDKs and the starters
stay one.

**A release of the SDKs or the starters** is published by `publish.yml`, which the tag starts (`sdk-v…`, `starters-v…`): to npm, Maven Central,
pub.dev and `nimbusxr/appd-swift` (which only a release writes to), and for Go with a tag of its own. It tries all of it before, as a stranger would, and
the starters wait for the SDKs they lean on. Each change to them is packed and tried in the same way and not published.
[What is published](sdk/publish/README.md) has the names. The environment `release` holds what Maven Central asks for, as it knows no pass from
GitHub: `MAVEN_CENTRAL_TOKEN` (`name:password` of a token of central.sonatype.com), `MAVEN_SIGNING_KEY` and `MAVEN_SIGNING_KEY_PASSWORD`. npm
and pub.dev trust `publish.yml` in this repository, with that environment, and no token of theirs is anywhere.
A package that is new at pub.dev is published there by hand once, and then its page Admin says who may publish it: GitHub Actions, `nimbusxr/appd`, with
the tag `sdk-v{{version}}` (`starters-v{{version}}` for one of the starters) and the environment `release`. Until it does, a release stops there.

**By hand**, which is how `0.1.0` was released, and how a pre-release is: Actions, `release`, "Run workflow" on `main` with the version that
comes next, such as `0.1.1`, or a pre-release of it, `0.1.1-rc.1`. It builds everything, installs each download on a machine that built
nothing, and runs an application there and on the image. Only after that is anything public, and nobody is asked once more.
Leave `main` as it is until then: the tag goes to the commit the run began with. Afterwards write the version
into `.release-please-manifest.json`, or the next one is refused.

`node framework/cli/release.mjs archive out --version 0.0.1` makes the download for your machine, and with `rest` in the place of
`archive` what goes beside it. Then `sh framework/cli/tried.sh out` tries it, and `sh framework/cli/tried.sh out <image>`
tries it with a server that runs this image.

With `APPD_SIGNS` set to `true`, and Apple's five secrets in an environment `apple`, the downloads for a Mac are signed and shown to
Apple. Without them the run says so, and Homebrew and the script install them all the same. The image has our workerd in it, which
`workerd.yml` builds, in an hour and a half, or takes from an earlier run of it that built the same. A push to main that changes our change to workerd, or its version, publishes it before the release.
Before that such a change is tried on a branch: `gh workflow run workerd.yml --ref <branch>` builds it there, and `ci.yml` takes that one for as long as none is
published. What was built on a branch is never published.

release-please is on where the `APPD_PUBLISH` repository variable is `true`. Every run of `release.yml` that is neither its nor one with a
version is a dry run, which builds and tries all of it. So is each push to main, where something was changed
that is in a download or in the image (`.github/ci/needed.sh`).
