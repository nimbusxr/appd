# ADR 85: Components are written in Rust, Go or Kotlin, with an SDK that says the same in each

Status: accepted, adds to ADR 54

**In the context of** teams that do not all write Rust,
**facing** that a component in another language (ADR 54) had to write the five functions of appd by hand,
**we decided for** an SDK in Rust, Go and Kotlin, each written the way its language is, and one test
that has the same component in all three say the same words to its host
**and neglected** one SDK generated for all (it reads like none of them), and SDKs for the other
languages that can be compiled to WebAssembly, which go on working with the five functions,
**to achieve** that a team picks a language and nothing else about its component changes,
**accepting** three SDKs to keep the same,
**because** what crosses the boundary is JSON through five functions, so the same words are the same
component.

## Detail

- `sdk/conformance` has the component in each language and a host made up for the test. It writes down
  every word said and compares them with Rust's. It runs with `mise run test`.
- Go is built with the standard compiler, Kotlin with its own. Hartwell's returns are in Go and its
  deals in Kotlin; both run at the origin and on devices, and their scenarios are the ones they had
  in Rust, unchanged.
- A small component is about 0.1 MB in Rust, 0.3 MB in Kotlin and 4.5 MB in Go, which carries its whole
  runtime. A device fetches that once for each version.
- A component is Go when its directory has a `go.mod`, Kotlin when it has a `build.gradle.kts`.
