# ADR 96: Three folders ship, and know nothing of the others

Status: accepted

**In the context of** a project that holds a framework, the SDKs and UI libraries for it, three applications made with
it, and all that these are tested with,
**facing** that fifteen folders lay side by side at the top, that nobody could tell from them what is appd and what
exists only for a test, and that the two had grown into each other: the `appd` command listed the example applications
in its own code and had nine commands that only scenarios used, and the image every server runs had tools in it to
pretend distances with,
**we decided for** six folders: `framework/` (what appd is), `sdk/` (what people build with) and `starters/` (what draws an
app's screens), which ship; `examples/` (what was made with them), `acceptance/` (what is only there for testing) and
`docs/`; and for one rule: nothing in the first three names a file of `examples/` or `acceptance/`, which `mise run test`
holds,
**and neglected** a repository for each (a change to appd and to what shows that it works would be two changes that
have to be matched, for one team), a list in the README that says what is what (there was one: it stopped nothing), and
scenarios for appd that use no example's components at all (a promise is better shown with a store than with a toy;
they are sorted by whose promise it is),
**to achieve** that where a file lies says what it is, and that whoever installs appd gets appd,
**accepting** that every path changed at once,
**because** a rule that a test holds stays true, and one that is written down does not.

## Detail

- **What went where.** `engine`, `core`, `host`, `edge`, `relay` and `defaults` are in `framework/` as they were. `tools`
  and `fleet` held both kinds, and were taken apart: the command, the image and what starts in it are
  `framework/cli/` and `framework/server/`; the simulated cloud and what breaks it are `acceptance/cloud/`. The SDK for
  Rust is `sdk/rust/`, beside Go and Kotlin (the crate is still called `appd`).
- **`starters/` was called `ui/`** until 2026-12-27. The name did not say that these are libraries which an app may begin with and need not have, and
  people asked. The packages in it have the names they had.
- **Tests are sorted by whose promise they hold.** `acceptance/features/appd/` is what appd promises, whichever application
  uses it, and `acceptance/features/examples/` what one of the three does. More than half of all scenarios use a component
  of an example, in both.
- **What had to change for the rule.** `appd serve` publishes what appd comes with and what it is told to
  (`appd serve <path>...`). What only scenarios did with it is a program of theirs (`acceptance/helper.mjs`), and what they
  say in a node's place is written there a second time (`acceptance/as-a-node.mjs`). The image has no tool to change a
  network with: one container of the simulated cloud does that to the others from outside. The examples' web apps are
  type-checked by the examples, not by the library they use.
- **The words as well.** What ships was read a second time for what the examples are about (a shop, a bag, a
  sale), in names and in comments, and speaks of none of it any more; samples in the SDKs are about a library, with
  books and loans. The same test looks for the words.
- **What the rule does not see.** A framework that is bent to fit a shop without saying so is found by reading (`AGENTS.md`: the words appd has none of), and by there being two more applications that are no shops.
- **What is only there for a test says so in its name**: `acceptance/test-components/` and `acceptance/test-web/`, which
  were called `components` and `web` like those of the examples, and were taken for the same.
- **Documents may name anything**: what is written for people to read points at examples, and should.
