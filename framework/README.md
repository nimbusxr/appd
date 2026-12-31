# What appd is

What runs on a server, on a device and in a browser, and the command people use with it. None of it knows an
application, nor what a shop is.

| | What it does | |
|---|---|---|
| `engine/` | Works out which components of an application can run, and in which order, from what each one needs and offers | Rust |
| `core/` | The rules: who may do what, what a device may hold, how much a component may compute, what a signature covers. Written once, and used by the cloud and by every device | Rust, with the engine in it |
| `host/` | The cloud program. It runs components, connects them, stores their data and answers requests, inside [workerd](https://github.com/cloudflare/workerd), an open-source server that Cloudflare publishes | TypeScript, which is what workerd is programmed in |
| `edge/` | The device program: what goes on working with no connection. One for all of them: a device the operator registered, an app on somebody's phone (`edge/phone/` builds it as a library for one, and holds the Java class that every Android app starts it with), a browser, and the servers of a building | Rust |
| `relay/` | The followers: small helpers in three places that hold each save until the slow storage (S3) has it, so that nobody waits for that and a lost region loses nothing. They need our change to workerd (`relay/workerd/`). Without them everything runs too, in one region | Rust |
| `tls/` | The helper that makes the encrypted connections to systems outside which take a certificate, or an authority of your own: it is told both with each question, so that either can change while everything runs | Rust |
| `server/` | What is installed on a server: the one container image, what starts in it, and the few files and system functions it may touch. [How to deploy it](../docs/deploying.md) | |
| `cli/` | The `appd` command: build components, run a host, release, look inside. One program, which people [install from GitHub](../docs/adrs/0143-appd-is-one-program-installed-from-github.md); in a checkout `cli/appd` builds it and runs it. Beside it, what makes a release (`release.mjs`), installs one (`install.sh`) and tries it (`tried.sh`), and what builds the server's image and our workerd | Rust, and JavaScript for what builds |
| `defaults/` | Two components an application may start with, and replace: `shell`, the frame that other components put their screens in, and one that says whether the operator registered a device | Rust |

`engine/` and `core/` only decide. They read no file, ask no network and look at no clock, which is why the same
code can run in a server, a phone and a browser, and why its tests take seconds.
