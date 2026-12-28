# ADR 143: appd is one program, and everything of it is installed from GitHub

Status: accepted

**In the context of** a command that ran in Node, out of a clone of this repository, with the tools of every language it knows,
**facing** people who want to write a component and nothing else, and companies whose networks let GitHub through and an address
they never heard of not,
**we decided for** one program in Rust that carries what it runs and has workerd and esbuild beside it, given out as a download
for each system, a formula in our Homebrew tap, a script and a container image, all of them at GitHub,
**and neglected** an npm package (it needs Node, and asks another host), a program that fetches workerd when it is first
started, a cask, packages for each Linux, and downloads at our own address,
**to achieve** that somebody has appd in one command, without Node, and that whoever may reach GitHub may install it,
**accepting** a download of 50 MB, most of it workerd, and that Windows and a Linux without glibc have nothing yet,
**because** what one needs before one can begin is what most people never get past.

## Detail

- **What is in it.** `framework/cli/build.mjs` lays it out: the program, with the host and what an application starts with inside it; beside it in `lib/`
  workerd, esbuild, and the web packages that a web app is built with. 51 MB to fetch and 174 MB on the disk, of which workerd is 144.
- **In a checkout** `framework/cli/appd` is the same program, built from what lies there whenever that is newer. So nothing is different
  between who works on appd and who works with it, but where the files are.
- **Two libraries read what others write**: `serde-saphyr` a composition, `notify` what the system says about saved files. A composition that would grow
  to more than a million parts, or nests deeper than 64, is refused.
- **No address of ours is asked**, by the program, by the script or by the formula. `framework/cli/install.test.mjs` holds that. A mirror
  is one variable, `APPD_RELEASES`, and has the files at the places they have at GitHub.
- **What is given out says where it is from**: checksums, an attestation by GitHub of the workflow and the commit, and a list of what is in it for each download.
  On a Mac workerd needs one permission to run signed, to make code while it runs (`framework/cli/workerd.entitlements`).
- **A formula and not a cask**: Homebrew marks what a cask brings as downloaded from the internet, and macOS then asks Apple about it. What a
  formula brings it does not, so it works before we have a signature of Apple's.
- **It is a release only when it was tried.** `release.yml` installs each download on a machine that has built nothing, with only what the system
  came with on its `PATH`, and runs an application there (`framework/cli/tried.sh`). The image is started on each kind of processor, with a store and a
  bucket as the website's guide on servers says, and has to run the same application. All of that is before anybody can see anything of it. Then come the tag and a
  pre-release, the image and the formula, and once it was installed from GitHub as anybody does it, it is the latest.
- **A release may be started by hand**, on `main` and with the version that comes next (`.github/release-please/by-hand.mjs` refuses any other, and one that is out). That is how the
  first is released: release-please goes by the commits since the last release, and would find all of appd new.
- **Nobody is asked a second time.** Merging the release PR, or starting a run with a version, is the yes. We had GitHub ask once more before anything was public, and took it out: it was
  the same person each time, about what they had just said. That is whoever may write to this repository. Only an administrator and the release app can make a release's tag, and the job that has the app's key runs in the environment `release`, which takes no branch but `main`.
- **Our workerd for servers is built apart**, by `workerd.yml`, under a name for what it is made of: it takes an hour and a half, and changes seldom. By itself that workflow
  only tries whether it can be built. It keeps one for releases where it is told to, and builds none again that a run on main has built: it takes that
  from the run itself. Nothing that is published comes out of the repository's cache, which any run on main can write to.
- **One file says whether there is a release**, release-please's own `.release-please-manifest.json`. While it is empty, the pages that
  install something say how to build it instead (`docs/src/lib/release.mjs`).
