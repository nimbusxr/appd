<p align="center">
  <a href="https://appd.nimbusxr.us">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/appd-dark.svg">
      <img src=".github/appd-light.svg" width="380" alt="appd, in beta">
    </picture>
  </a>
</p>

<h3 align="center">Change anything. Stop nothing.</h3>

**appd** is a framework for apps made of parts that come, change and go while people use them. Each team ships its own
part, from the data to the screen, to everybody or to a few people first. The app runs in the cloud, in browsers, on
phones and in a building, and keeps going when the line is cut.

<p align="center">
  <a href="https://appd.nimbusxr.us/#film"><img src=".github/film.jpg" width="720" alt="Watch the film: What would you change?"></a>
</p>

It is an implementation of *spatiotemporal composability* ([arXiv:2608.25512](https://arxiv.org/abs/2608.25512)) on top of
[workerd](https://github.com/cloudflare/workerd).

**Using appd?** Everything is at **[appd.nimbusxr.us](https://appd.nimbusxr.us)**: a tutorial, the guides, and how it works.
[Installing it](https://appd.nimbusxr.us/guides/install/) is one command, with Homebrew or a script, and on a server a container image.

> [!WARNING]
> **appd is an experiment, in beta.** Nobody runs it in production. Manifests, SDKs, commands and what is stored may change
> from one release to the next, without a way back. Try it, break it, tell us, and keep nothing in it that you cannot lose.
> [What it does not do yet](https://appd.nimbusxr.us/explanations/limits/).

## What it rests on

appd runs on workerd, the open-source runtime that Cloudflare publishes, on your own machines and with your own
S3-compatible bucket. It uses none of Cloudflare's services, and is not made or endorsed by Cloudflare.

That ground is still moving. Running workerd as a cluster of your own is new and marked experimental there, and we carry a
patch for what it cannot do yet: a save that machines nearby confirm before the bucket has it, and a second region that
takes over. As workerd gets such a thing, ours goes.
[What appd does itself, and what it leaves to workerd](docs/on-workerd.md) lists every place.

## Work on appd

You need [mise](https://mise.jdx.dev), and Docker for a cloud on your machine.

```sh
git clone https://github.com/nimbusxr/appd && cd appd
mise install        # the tools, for every language and device appd knows: a few gigabytes
npm install
mise run test       # what needs no server
mise run serve      # appd on http://127.0.0.1:8787, with the examples published
```

| | |
|---|---|
| [`framework/`](framework/README.md) | What appd is: what runs on a server, on a device and in a browser, and the `appd` command |
| [`sdk/`](sdk/README.md) | What people build with: components in Rust, Go or Kotlin, and apps for the web, iOS and Android, also with Flutter or React Native |
| [`starters/`](starters/README.md) | UI libraries for apps that want them: React, SwiftUI, Jetpack Compose, Flutter, React Native |
| [`examples/`](examples/README.md) | What was made with it, from a calculator to a small Kubernetes |
| [`acceptance/`](acceptance/README.md) | What it promises, as scenarios for [axx](https://github.com/nimbusxr/axx), and a cloud to break |
| [`docs/`](docs/README.md) | The website, our decisions, and [appd from the inside](docs/inside.md) |

- [CONTRIBUTING.md](CONTRIBUTING.md): sign off each commit (`git commit -s`), and title pull requests as conventional commits.
- [AGENTS.md](AGENTS.md): where things are, and the rules every change follows.
- Security issues: [SECURITY.md](SECURITY.md).

Apache-2.0, © NimbusXR.
