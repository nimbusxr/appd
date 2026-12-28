# ADR 69: How components are connected is something appd answers

Status: accepted

**In the context of** an application made of many teams' components, each hooked into others
in three ways: it uses a capability, it puts entries in a table, it serves addresses,
**facing** that the status said what a component waits for and how many entries it made, and
not what they are or with whom, so the composition file was the only picture and it shows
none of it,
**we decided for** a view of the running application, `wiring`: for each component what it
uses and from whom, what it provides and how many entries each operation holds, what it
registered and where, what it owns, what it serves; and one list of everything that waits,
each with the reason in words. `appd wiring <app> [scope] [component] [--waiting]` prints it
**and neglected** a diagram drawn from the composition file, and leaving it to each provider
to list its own entries,
**to achieve** an answer to "what is on this screen and whose is it" and "why is this not
there" without reading anyone's code,
**accepting** one more view to keep true as the engine grows,
**because** the engine already holds every one of these facts, and a framework whose
connections cannot be seen is not understood.

## Detail

`wiring_of` (`framework/engine/src/views.rs`), `GET /_admin/apps/{app}/wiring`, `appd wiring`. Like the
structure it holds nothing of how the application came to be as it is: two histories that
reach the same composition have the same wiring. Three things wait: a component whose
requirement nothing provides, a component whose activation failed, and an entry that refers
to one that is not there (ADR 66). A component the composition asks for that could not be
let in is listed with whose claim stands in its way.
