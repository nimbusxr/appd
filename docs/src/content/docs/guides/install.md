---
title: Installing appd
description: With Homebrew, with a script or as a container image. How to bring it up to date, take it away, check what you were given, and install it in a company that lets little through.
needs: [command, image]
---

appd is one command, `appd`, with all it needs beside it: the host that runs your components, workerd below it, and the shell for your screens. For servers, the same is a container image.

Everything here comes from appd's releases on GitHub.

| | |
|---|---|
| macOS 13.5 or newer | Apple silicon and Intel |
| Linux: Ubuntu 22.04, Debian 12, or another that is as new (glibc 2.35) | arm64 and x86_64 |
| Windows, [with WSL](#on-windows) | x86_64 |

It is a download of about 50 MB, and takes about 175 MB of your disk.

## On your machine

With [Homebrew](https://brew.sh):

```sh unrun
brew install nimbusxr/tap/appd
```

Or with the install script:

```sh
curl -fsSL https://github.com/nimbusxr/appd/releases/latest/download/install.sh | sh
```

The script fetches the download for your machine, compares it with the release's checksums, and installs nothing where they differ. It puts appd into `/usr/local` where you may write to it, and into `~/.local` otherwise, and says so when your terminal does not look there yet. These variables say otherwise:

| Variable | What it says |
|---|---|
| `APPD_VERSION` | Which version, such as `0.1.0`. Left out: the latest |
| `APPD_PREFIX` | Where to. The program goes into `lib/appd` there, and `bin/appd` leads to it |
| `APPD_RELEASES` | Where the releases are, if you have [a mirror](#a-mirror-of-your-own) |

They belong to the `sh` that runs it: `curl … | APPD_VERSION=0.1.0 sh`.

To see that it is there:

```sh
appd --version
```

To build a component you also need the tools of the language it is written in. If one is missing, appd tells you which.

| | |
|---|---|
| Rust | [Rust](https://rustup.rs) itself, and `rustup target add wasm32-unknown-unknown` |
| Go | [Go](https://go.dev/dl/) 1.26 or newer |
| Kotlin | [Gradle](https://gradle.org/install/) 9 or newer, and a JDK, 17 or newer |

[Your first app](/tutorials/first-app/) goes on from here.

### On Windows

appd runs in WSL, the Linux that comes with Windows. In PowerShell, install Ubuntu:

```powershell frame="none"
wsl --install -d Ubuntu-24.04
```

Open Ubuntu from the Start menu. From here on everything is as on Linux, the install script too. Rust also needs a linker there:

```sh unrun
sudo apt update && sudo apt install -y build-essential
```

Keep your project in the home folder of that Linux, and open the addresses in your browser on Windows as they are written: `http://127.0.0.1:8787` is the same there.

## On a server

A server runs the container image. It is there for arm64 and x86_64:

```sh unrun
docker pull ghcr.io/nimbusxr/appd:0.1.0
```

It has appd in it and none of your components. `0.1` is the newest `0.1.x`, and `latest` the newest of all. On a server, name one version, so that a new one comes when you say so. [On your own servers](/guides/servers/) shows the rest.

## A newer version

With Homebrew it is `brew upgrade appd`. With the script, run it again: the version you had stays until the new one is there and has started once. On servers, [one after another](/guides/servers/#a-new-version-of-appd) gets the new image.

appd never looks for a newer version by itself. While it is `0.x`, a new minor version may change commands, manifests and what is stored, so read [what changed](https://github.com/nimbusxr/appd/releases) first.

## Taking it away

With Homebrew it is `brew uninstall appd`. What the script installed is one folder and one link:

```sh unrun
rm -r ~/.local/lib/appd ~/.local/bin/appd
```

If it went to `/usr/local`, both are there. What your applications stored is in the folder `.appd` beside each of them, and stays.

## In a company

### What has to be reachable

Nothing is fetched from any address of ours. These are the hosts, found by installing with every other one blocked:

| For | Hosts |
|---|---|
| The install script and the download | `github.com`, `release-assets.githubusercontent.com` |
| The container image | `ghcr.io`, `pkg-containers.githubusercontent.com` |
| Homebrew | `github.com` for the formula, `release-assets.githubusercontent.com` for the download, and what Homebrew itself needs |
| Checking where a download was built | `api.github.com`, `tuf-repo.github.com`, `tuf-repo-cdn.sigstore.dev`, `tmaproduction.blob.core.windows.net` |

Once it is installed, appd asks nobody outside for anything by itself. Building a component does, for the SDK and for what else it is made with:

| For a component in | Hosts |
|---|---|
| Rust | `index.crates.io`, `static.crates.io`, and `github.com` for the SDK |
| Go | `proxy.golang.org`, `sum.golang.org`, and `storage.googleapis.com` where Go has to fetch a newer Go |
| Kotlin | `plugins.gradle.org`, `repo.maven.apache.org`, and `github.com` with `release-assets.githubusercontent.com` for Binaryen, which makes the module small |

### A mirror of your own

Put a release's files on a server of yours, at the same places as on GitHub:

```text
https://mirror.example/appd/latest/download/       install.sh, checksums.txt
https://mirror.example/appd/download/v0.1.0/       appd_0.1.0_linux_amd64.tar.gz, …
```

Then the script comes from there, and is told to look there:

```sh unrun
curl -fsSL https://mirror.example/appd/latest/download/install.sh | APPD_RELEASES=https://mirror.example/appd sh
```

With `APPD_VERSION`, it reads `checksums.txt` in that version's folder, so put one there too. The image needs nothing special: copy it into your registry and name it there.

### Checking a download

Each release has these beside its downloads:

- **`checksums.txt`**, with the SHA-256 of every file. The script goes by it. By hand it is `shasum -a 256 --ignore-missing -c checksums.txt`.
- **`appd_0.1.0.intoto.jsonl`**, an attestation signed on GitHub: it says that these files were built by the release workflow of `nimbusxr/appd`, and from which commit.
- **`….spdx.json`** for each download: the list of every package in it, with its license.

A checksum only says that a file arrived whole. The attestation says where it is from. With [GitHub's own command](https://cli.github.com):

```sh unrun
gh attestation verify appd_0.1.0_linux_amd64.tar.gz --repo nimbusxr/appd
gh attestation verify oci://ghcr.io/nimbusxr/appd:0.1.0 --repo nimbusxr/appd
```

If `gh` is there and signed in, the install script does the first of these as well, and tells you what came of it.
