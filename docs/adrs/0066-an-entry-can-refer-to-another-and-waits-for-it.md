# ADR 66: An entry can refer to another entry, and waits while that one is not there

Status: accepted

**In the context of** entries that only mean something beside another entry: a note on a page,
a part of a screen, a link to either,
**facing** that components arrive in any order and leave at any time, that a registration
which named something absent was either refused (so order mattered) or silently made the
thing up (so a mistyped name made a new page), and that nobody could see which,
**we decided for** an operation that says which fields of its entries name an entry of
another operation of the same capability (`refers`). Such an entry is always recorded. While
what it names is not there it *waits*: it is not listed to the provider, and the wiring says
what it waits for. When what it names arrives it is there, and when that leaves it waits again
**and neglected** refusing the registration, holding the whole component back until
everything it names exists, and leaving it to each provider to check,
**to achieve** teams that add parts freely with nobody approving, in any order, and a mistake
that shows up as a line saying what is missing,
**accepting** that waiting is silent to the person at the screen, and that a provider cannot
ask for the entries that wait,
**because** waiting is a fact about what is installed now, worked out from the entries
themselves, so it needs no steps, no state and no order.

## Detail

Types: `Operation::refers`, `TableEntry::refers`, `RegistrationView::waiting_for`. Rules:
`references` and `unanswered` (`framework/engine/src/views.rs`), `there` (`framework/core/src/context.rs`).
Tests: `framework/engine/tests/wiring.rs`, `framework/core/src/context.rs`. Scenarios:
`acceptance/features/appd/wiring/`.

- *What refers.* A field that holds text names the entry of that id. A field that holds
  anything else (nothing, a number, a list) refers to nothing: a provider that wants "on
  every page" stores something other than text there.
- *Waiting carries.* An entry that refers to a waiting entry waits too, and entries that
  only refer to each other all wait.
- *It is decided for the person asking.* What a provider is given is what reaches whoever the
  request is for (ADR 16), less what waits among that. A note on a page that is offered to
  some people is there for them and waits for everyone else.
- *The component runs.* Waiting is the entry's. A component whose entries all wait is active,
  serves its routes and is not restarted when what it waits for arrives.
- *One capability.* An entry refers to entries of the same table. Nothing refers across
  capabilities.
