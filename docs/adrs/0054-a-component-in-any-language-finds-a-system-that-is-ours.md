# ADR 54: A component may be written in any language: what its libraries expect of a system is joined to it

Status: accepted, extends ADR 3

**In the context of** teams that write in Go, Kotlin, C++ or C# and not in Rust,
**facing** standard libraries that expect a system (WASI: a clock, randomness, files) and a sandbox
that has none and refuses a module that asks,
**we decided for** one small module (`sdk/wasi/adapter`, 5 KB) that answers those requests with what a
component may have, joined to the component's when it is built (`sdk/wasi/join`), so that what is
published asks for the same five functions as ever,
**and neglected** offering WASI in each host, the component model (WASI preview 2), and telling
teams which languages to use,
**to achieve** that a language's own clock, dice, JSON and printing work; that hosts, sandbox and
the check of a component stay as they are; and that a request run again is given the same time and
the same dice,
**accepting** that the clock stands still while a component computes, that there are no files, and
that large runtimes make large modules (standard Go: 4.4 MB; Kotlin: 335 KB),
**because** the sandbox is the one thing that must not depend on which languages are popular.

## Detail

The same component in C, C++, Zig, Go, Kotlin and AssemblyScript: `examples/languages/`. Each runs
at the origin, on a store's machine and on a device
(`acceptance/features/appd/languages/languages.feature`).

- The adapter's randomness is ChaCha20 keyed by an id the host gives the request. It fetches the
  time and that id when a request begins, whether or not they are used, so that every run asks
  the host for the same things in the same order. It tells the host that it asks ahead, and the joined module says afterwards whether
  the component looked at a clock or took randomness (`appd_used`): what it says without either may be said again (ADR 106).
- Everything WASI has that the adapter does not answer is answered "not permitted". A module that
  asks for anything else is refused, with the name of what it asked for.
- There is one memory. What the adapter keeps is at the end of the component's, past what the component is
  told there is, and is moved when the component asks for more. (Until December 2026 it had a memory
  of its own. Safari runs no module that has two.)
- What can still go another way when a request is run again: code that lets the order of a hash map
  decide, in a language that shuffles it for each instance (Go). For a change nothing detects that. Where somebody only looks,
  such a component is noticed when what it says is compared (ADR 106).
- *When the component model comes back:* when both hosts run it without help. The adapter then
  becomes a thin layer over it.
