# ADR 132: A page says what it is about before any script runs, and a domain says which app opens its links

Status: accepted

**In the context of** screens that a web app draws in the browser from what components answer (ADR 84), and links to them that people send each other,
**facing** that whoever reads a page without running it, as search engines and messengers do, saw the same empty page with the same title at every address, and that no link to a screen could open an app, as Apple and Google each ask for a file at the root of a domain where appd let nobody put one,
**we decided for** a word `head` in what a screen's address answers (a title, a description, a picture, and any `meta` that appd passes on without understanding it), which the host asks for as nobody and writes into the page it hands out, and for files under `/.well-known/` that a composition names and that are
handed out as they are,
**and neglected** drawing whole screens on the server (each UI library does that in its own way, and it would tie web apps to one), a service that draws pages for search engines, words of our own for each kind of preview, and writing Apple's and Google's files from settings of ours,
**to achieve** that a link shows what is behind it and opens the app that has the screen, with nothing in appd that knows a search engine, a messenger or a phone,
**accepting** that each page asks its shell once more (1 to 2 ms), that a page shows nothing of a screen that is closed to strangers, and that the first page after a release may go out to a browser without,
**because** a component already knows what its screen is about, and the rest is text that others define and change as they like.

## Detail

**What a page says.** `head` in `framework/core/src/registry.rs` decides what is let through, how it is escaped and what it becomes; `based` puts it behind `<base>`, before anything the page says itself, since of two titles the first counts. `headOf` in `framework/host/src/index.ts` asks for it.

- **As nobody.** The page is the same for all, whoever looks, so that whatever keeps pages in between keeps nothing of anybody. A screen for people who signed in has the title of the screen to sign in on, as that is what its address answers to a stranger.
- **50 ms at most in a browser, a second for whoever only reads it.** A browser draws the screen and its title anyway, and says how it asks (`Sec-Fetch-Mode`, which nobody else sends). A messenger asks once, often for an address that nobody has asked for since the release, and keeps what it was told. Slow, refused or broken: the page goes out as it was built. What came too late is worked out all the same, so that some of it is remembered (ADR 106) for whoever looks next.
- **Text only.** Each value is escaped, and what a component says cannot end a tag or begin one. `http-equiv` is left out, as is `referrer`: they tell a browser what to do, and that is the host's to say (ADR 94). Scripts and links are no part of it.
- **A picture's address becomes a whole one**, because whoever shows a preview asks for it from elsewhere.
- **The shell** says the title of the screen and what the application is called, unless the component says otherwise. Only the component whose screen it is can: a guest's panel does not rename a page. In the SDKs the word is `show_headed` (Rust), `ShowHeaded` (Go) and `show(…, head = …)` (Kotlin).
- **A node that answers by itself leaves it out**, and so does the worker in a browser: no search engine asks there. While it has a connection a node hands on the origin's page, with what is in it.

**What is under `/.well-known/`.** `framework/core/src/wellknown.rs` has the names and what may be in a file, the registry has the files (`files`) and whose each name is at the root (`root`).

- **At the root a name is one application's.** All applications of a host share it. The second that names a file is refused, before anything of it is changed, and told whose it is and what else it can do. Once the first no longer names it, it is free. appd does not put two files together, as it would have to know what is in them. It need not: both formats list several
  apps in one file.
- **At its own address each has all it names**: `/<app>/.well-known/<name>`. Where applications have a domain each, as we recommend, the balancer hands on to there what a domain is asked for. With `"root": false` for a file it is only there, and no other application is in its way. What appd says itself for assistants is there as well, of that application only, so that one
  rule in the balancer does for everything.
- **What appd says itself is nobody's to take**, at neither place: a file of that name at an application's own address would be what its domain answers to an assistant. It is one list in the core. An answer that is not on the list is not given, so the list cannot lack one.
- **A name is one plain part of an address**, of letters, digits, `-`, `_` and `.`. Its ending says what the file is sent as: `.json` or `.txt`. Without one it is JSON if it can be read as that, and plain text if not: Apple's links are the one, and a token by which
  a service sees whose a domain is the other. What is called `.json` and cannot be read is refused when it is applied, and so is what has no ending and begins with `{` or `[`:
  a mistake in Apple's file is seen then, and not on a phone. At most 256 kB (`carries.rs`).
- **Two parts of an address are not possible**, as in a certificate authority's `/.well-known/acme-challenge/<token>`: that is for whoever gets the certificate to answer, which is the balancer.
- **Only an operator can say it**, as with the whole composition (ADR 88): the file speaks for the domain.
- **A node leaves it out.** A building's server has no such address either.

**A link in an app.** `open(link:)` in Swift and `open(link)` in Kotlin take a link of the web as the address of a screen, with the rule they had for their own kind of link: it leads to a place of what is open, and says neither which server is asked nor as whom. That holds in an app that is being developed too.

**What we do not know.** Which titles and pictures a messenger really shows can only be seen in the messenger. No real domain, certificate and phone were tried together: a phone asks the domain, and Apple's phones through Apple's own servers, before it opens an app. What Google and Apple want was read in their documentation on 26 December 2026.
Apple's names no content type and no limit for the size of its file, and nothing about simulators.

**How we know.** `features/appd/web/titles.feature`, `features/appd/web/root.feature`; the tests in `registry.rs` and `wellknown.rs`; `node sdk/conformance/check.mjs`; `ScreenTests.swift` and `ScreenTest.kt` for links.
