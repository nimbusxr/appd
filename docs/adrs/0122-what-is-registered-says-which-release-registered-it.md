# ADR 122: What is registered says which release registered it

Status: accepted

**In the context of** screens, boards and lists that are made of what several components register, each of which may run in two releases at once, one of them for some people only,
**facing** that whoever lists such entries is told which component each is from and not which release of it, so that nobody can say which one made what somebody has in front of them,
**we decided for** a `release`, a name and a version, with every entry a component is told of, taken from what registered it; for a shell that hands it on with the screen, its panels and
the ways in where its configuration says `"releases": true`; and for a version of a panel that is of all that is said of it,
**and neglected** to let each component say its own release, to look it up through the management API, to say it always, and to have the clients compare the release for themselves,
**to achieve** that a screen can say of each of its parts which release that is, to each person of the one they are given, on a device as well as at the origin,
**accepting** that it is said to everybody who uses such a shell or to nobody, and that a panel is sent whole once more after a release though it says the same,
**because** appd knows it of every entry already, and a component that said it of itself could be wrong.

## Detail

### What is told

`"entries"` in `framework/core/src/context.rs`: `"release": { "name": "placard", "version": "1.1.0" }`, from the artifact of the version that registered the entry when it started. `name` is what it is published under. What it is
installed as stays in `owner`, where a variant is written after a `~`. A component that another one installed has a release of its own, and it is that one. In the SDKs for Rust, Go and Kotlin it is `release` of an `Entry`, and
`sdk/conformance` compares it.

### Who is told which

There was nothing to decide. Which entries there are is chosen for the person a request is for: by who is in the audience of a variant, and by the conditions that hold. Whoever is given 1.1.0 early gets the
entries that 1.1.0 registered, and with them its number. Everybody else gets those of 1.0.0.

### Only where a shell is told to

Whoever only uses an application has nothing to do with its releases, so a shell says nothing unless its configuration tells it to. It is no secret: the header `x-served-by` has always said which release answered
a request. A shell that says it says it to everybody who uses it, since a component that others plug into cannot run in two variants, one that says it and one that does not. To tell only some of them would be another decision.

### A new release that says the same

A client says of each panel which version it has, and the shell then only answers that it is the same. The client keeps what it has, the whole of it. That version was a fingerprint of the panel's blocks alone. So a release that says
the same words would not have been told, and a new title, another slot or another team were not told either, until somebody loaded the page again. Now it is a fingerprint of all that the shell says of the panel. The clients
needed no change for that. Where no releases are said, a new release that says the same is still not sent again.

What the shell says of the application itself (its name, its picture, its colours) has a version too, made in the same way. An app says which one it has beside those of the panels, and is then told that it is the same. So an app
has to be given it once, and again when anything in it is another. An app that has none, because it was opened just now or shows another application, names none and gets the whole of it.

### Only those that say a certain thing

Whoever asks may name one property of what was said with an entry, and what it has to be: `"where": "screen", "is": "book"` (`entries_where` in Rust, `EntriesWhere` in Go, `entriesWhere` in Kotlin). That is all there is: the property
is at the top, it is equal or it is not, and there are no patterns and no "or". The core leaves the others out after everything above was decided, so a device without a connection answers alike. It is an addition. Whoever
asks for all of them gets all of them.

Two things made it worth having. The shell of an application with fifty panels was sent all fifty for each screen, and read them, to show a handful. And what a component says is said again only where all that it asked is answered as
before (ADR 106): with this question, a panel that is added to another screen leaves the answer for this one as it is.

### With no connection

A device answers by the same rule (`framework/core`), from the composition it holds. It says the release that runs there, which can be an older one than the origin's. When the connection is back, the screen is
read again, and what the origin says of a panel is another version of it if it is from another release. So it is sent.

### What it costs

What a component said is said again as long as all it asked is answered the same (ADR 106). The entries are answered differently after a release now, so whoever lists them runs once more then, also where their shell says
nothing of it. The panels of the new release have to be made anew at that moment anyway.
