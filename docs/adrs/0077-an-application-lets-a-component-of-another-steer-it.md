# ADR 77: An application lets a component of another look at its releases and steer them, and nobody is handed a key

Status: accepted

**In the context of** people who answer for several applications, and want one place to see how
each is doing and to pull back what does harm, while each team keeps control of its own,
**facing** that one token opened all of the management API, so that such a place would have held
the key to everything; that it runs somewhere else than what it watches, perhaps in another
region; and that a press may be heard and its answer lost, asked again much later, or made on a
screen that shows how things were,
**we decided for** that place being an application like any other, whose components ask through the
way out they have already (ADR 53). Its host signs each question and says which component asks
(`"auth": "signed"`). The operator of the application that is asked says which component of which
application may look at what, and steer what:

```sh
appd let-in store cart-team --component mission/main/cart-panel --look main/orders --steer main/cart
appd shut-out store cart-team
```

**and neglected** a token for each team (it is copied, and lasts until somebody remembers it), a
management application built into appd (what leaders look at is not ours to say), and components
that call across applications as they do within one (each would stop with the other),
**to achieve** that what is let in is one component of one application at one host, that it is of
no use anywhere else, and that it ends the moment the operator says so,
**accepting** that the application that is asked trusts the other to know who is pressing,
**because** a host knows which component it is running, and nobody has to be believed for that.

## Detail

- **What can be steered** is a version that runs already: offer it to another share of people, take
  it away, make it everybody's. New code never comes in this way.
- **What is shown** is which version of a component runs, whom it is offered to (how many are named,
  not who), and what was counted (ADR 76). Not its configuration. Of a component one may not look
  at nothing is said, also not that a number is split by it. Whether its machines are heard from is
  said to whoever was told so by scope ([ADR 86](0086-an-application-may-let-another-see-whether-its-machines-are-heard.md)).
- **From a template.** A scope shows what it has from a template, and which one. Its releases are
  steered there, by whoever was let in there (`--look west/cart --steer store/cart`), for every scope
  that has them from there: steered in one scope it would change the others without a word, or cut
  that scope off from what the template says next.
- **Once.** The application that is steered writes down what it did under the name it was asked
  under, in the same write as doing it. Asked again, it says what it did. So "offer it to half",
  arriving again after somebody pulled that version, does not bring it back.
- **On what was seen.** A share and a promotion are for the component as it was seen, and refused if
  anything of it changed since. Pulling asks only that it is still the same version with the same
  configuration: that somebody has just widened it is no reason to keep it.
- **For whom** the component asked is sent and written into the journal, and decides nothing.
- **A signature** is for one question: its name, body, path, the host it goes to, and a minute.
- **Just looking.** A question that must be done is asked until it is (ADR 53). One that changes
  nothing there is asked twice, three seconds each (`outside_look`): whoever asked is told that
  nobody answers and goes on with what it last heard, and nobody asks again later. An application
  that is down gathers no questions this way.
- **While somebody looks.** Nothing tells a screen that something changed in another application, so
  a panel says what is to be asked for, and how often, while it is on somebody's screen
  (`ui::renew`). With nobody looking nothing is asked, and no number is fetched.
- **With no connection** nothing is steered. Only the origin asks anything outside, and a press is
  not kept for later: what was right to do then may be wrong by the time it arrives.
- A program can steer as well: any key an operator names will do (`api` in
  `framework/cli/src/ask.rs`).
- Rules: `framework/core/src/steer.rs`, `framework/engine/src/desired.rs`. Scenarios: `acceptance/features/appd/steering`.
