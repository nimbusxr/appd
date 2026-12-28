# ADR 126: A component says how a system outside is asked, and hears whatever it answers

Status: accepted

**In the context of** systems that speak of things by their address, as most do: GET asks for one, PUT and DELETE change it, and the status says what came of it,
**facing** that a component could only POST to a system outside, only for a change, and of a refusal was told a sentence, so that nobody could show what such a system has, or tell "there is none" from "that is taken",
**we decided for** one more call, `outside_http(method, system, path, body)`: GET for whoever only looks as well, POST, PUT and DELETE for a change; the component is given the status and the body of whatever the system said,
**and neglected** to change what `outside` does with a refusal under those who use it, a call of its own for each method, and to hand a component the network,
**to achieve** that a component can work with such a system as its documentation describes it, and that a change is still done once and finished by somebody,
**accepting** that there are four calls to choose from,
**because** a method and a status are what these systems say things with: to leave them out is to leave out half of what is said.

## Detail

### Which of them

- `outside`: something is to happen once, and a refusal is an error for whoever asked. A card is charged.
- `outside_look`: a POST that only asks, by whoever has something to go on with if nobody answers.
- `outside_http`: everything that speaks of things by their address.
- `outside_http_look`: the same, where the system wants a POST or a PUT for a question that changes nothing: does this fit, is this complete.

```rust
let said = outside_http("GET", "registry", "/subjects/orders/versions/latest", Value::Null)?;
if said["status"] == 404 { return ok(Value::Null); }
let said = outside_http("PUT", "registry", "/config/orders", json!({ "compatibility": "FULL" }))?;
```

`OutsideHTTP` and `OutsideHTTPLook` in Go, `outsideHttp` and `outsideHttpLook` in Kotlin.

### What holds, as it did (ADR 53)

- The composition says which systems there are, where they are and with which key they are asked. The component is told the names.
- A path stays beneath the system's address, and no redirect is followed.
- What is answered is taken in as far as anything else is (4 MB, ADR 92).
- What changes something there (POST, PUT and DELETE) is for a change only, and have a name that follows from the request. If a run did not hear back, another asks the same under the same name.
- A record asks nothing of the outside. Neither does a device or a server in a building that is cut off: there it is said to be out of reach.

### What is new

- **GET** has no name and no body, and may be asked by a request that only looks. If nobody answers, within three seconds and at the second try, the component is told so (504).
- **A POST or a PUT that only asks** is as a GET with a body: whoever only looks may use it, so that a form can check something while somebody types (ADR 130). The component says so with each such question, and is believed: only it knows
  the system. If something does change there after all, it changes at each of the two tries, and again whenever somebody looks. A DELETE is never believed.
- **What is an answer.** All that the system said, with its status, 404 and 409 too. Only 408, 425, 429 and 5xx say that it has not answered a change yet: it is asked again. To what only asks they are given like everything else, since nobody asks that again.
- **What is encoded in a path** (`/books/War%20and%20Peace`) is let through, also for the two other calls. A name with a `/` in it is written with `%2F`, and read as a `/` when it is looked at whether the path stays where the system is. A dot is never encoded, nor is a `%`: some systems decode twice. After a `?` anything may be.
- **What is no JSON** is given as text.

### Two things to know

- A `DELETE` that is run again may hear a 404, because the first one worked. The component cannot tell the two apart, and should take both for "it is gone". If it refuses the change instead, and a run of it had died before, a person has to look
  ([ADR 134](0134-a-change-is-tried-anew-only-once-its-last-try-is-undone.md)): it may be gone, and nobody promised to put it back.
- What a component made of a GET is not said again to the next person without asking (ADR 106): the system is asked each time somebody looks. Only if it says the same as before, the component is not run for it again. appd cannot know when another system changes.

The rules are `Way`, `question` and `heard` in `framework/core/src/outside.rs`; `framework/host/src/outside.ts` asks. `acceptance/features/appd/connections/asking.feature` holds it.
