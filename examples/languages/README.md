# A component in your own language

The same small component in each language: it counts, in an entity; it looks at the clock, rolls
a die, and writes a line to its log. A component is one WebAssembly module with one function of
its own, `appd_handle`, and five of the host's: what it is asked and what it answers are JSON.

| Language | Module | Uses |
|---|---|---|
| [C](c/tally.c) | 29 KB | its standard library: `printf`, `clock_gettime` |
| [C++](cpp/tally.cpp) | 204 KB | streams, containers, `chrono`, `random` |
| [Zig](zig/tally.zig) | 67 KB | no system at all; `std.json` |
| [Go](go/main.go) | 4.5 MB | the SDK (`sdk/go`); standard Go: `encoding/json`, `time`, `math/rand` |
| [Kotlin](kotlin/src/wasmWasiMain/kotlin/Tally.kt) | 339 KB | the SDK (`sdk/kotlin`); Kotlin Multiplatform (`wasmWasi`), `kotlinx.serialization` |
| [AssemblyScript](assemblyscript/tally.ts) | 17 KB | |
| [Rust](rust/src/lib.rs) | 135 KB | the SDK (`sdk/rust`); nearly every component of the other examples is written in it |

```
framework/cli/appd build examples/languages          # what it needs comes from mise and npx
framework/cli/appd publish examples/languages/kotlin
```

A component in Rust, Go or Kotlin is built as what is in its folder says (`Cargo.toml`, `go.mod`,
`build.gradle.kts`). For any other language `build.command` in its manifest says how it is made: it
runs in the component's folder and leaves a module at `$OUT`.

Languages whose libraries expect a system find one that gives them what a component may have and
nothing else (`sdk/wasi/`), joined to the module when it is built. The time and the randomness are the
request's: if it is run again, after a crash say, it is given the same. What is written to
standard output is logged. There are no files, no variables, no arguments and no network.

Two things to know. The clock stands still while a component computes (it moves on a microsecond
each time it is looked at), so it cannot time itself. And a component should not let the order of
a hash map decide what it does: Go, for one, changes that order from one instance to the next,
and a request that is run again has to take the same course.
