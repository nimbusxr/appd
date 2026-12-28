# ADR 75: A component names a condition, and another component answers it

Status: accepted. Supersedes ADR 74.

**In the context of** components that also run on devices, so that they go on working with no
connection, and of some that must not be on every device or not be used by everybody,
**facing** that a team said who may have a copy of its component with `enrolled` or `any`
(ADR 74), which are two conditions squeezed into words nobody could guess the meaning of; that
nothing checked who was using a component, so each had to do that itself, and one that forgot
was open; and that whatever appd offers for it has to hold with no connection, has to suit
every application, and must not build one idea of identity into the framework,
**we decided for** conditions. A component names what must hold, and **another component of the
application answers it, yes or no**:

```json
{ "name": "chat",     "embed": true }
{ "name": "admin",    "when": ["is-admin"], "embed": { "when": ["company-device"] } }
{ "name": "payments" }
{ "name": "accounts", "provides": { "is-admin": { "version": "1.0.0", "entrypoint": "IsAdmin" } } }
```

- `embed`: may it be copied to a device? `true`: any. With `when`: only where that holds. Left
  out: it runs at the origin only.
- `when`: what must hold each time it is used, wherever it runs. Left out: nothing.
- The names are the application's. A component answers one by providing it, as components
  provide anything else. It is handed the session, the subject and the device that ask, and
  may ask other components. appd asks before the guarded component runs; that one does no
  checking. Nobody answers, or the answer fails, or it says anything but yes: a no.
- An application may turn embedding off (`embed: false`) or add a condition. It cannot take
  away one the component's team set.
- The origin asks. A device with no connection asks the same way, of the component that answers
  if that is on it, and otherwise goes by the origin's last signed yes, for twelve hours. When
  it is back, the origin asks again before anything done there counts.

**and neglected** a word for people beside the one for devices (`people: staff`), which is a
kind of identity in the framework; a role or a permission list in the manifest, the same; a
check each component makes for itself, which is the one that gets forgotten; a key shipped in
an app that opens its components, which whoever has the app has; and a composition that says
who may use what, which leaves a component open wherever nobody thought to,
**to achieve** a component that cannot be installed unguarded by mistake, one place where each
question is answered, the same rule online and off, and a framework that knows nothing of what
is asked: whether it is about people, devices or the tide is the application's to know,
**accepting** that a guarded component waits until something answers its condition; that an
answer is kept for three seconds; that with no connection an old yes counts for a while; and
that every manifest written with `enrolled` or `any` had to be rewritten,
**because** who may use a thing is the application's decision, and that it is always asked is
the framework's.

## Detail

The rule is written once and run by both hosts: `framework/engine/src/desired.rs` (`not_circular`,
`warnings`), `framework/core/src/conditions.rs`, `framework/core/src/nodes.rs` (`embedded`, `copied`, `holding`).
The origin asks in `framework/host/src/conditions.ts`, a device in `framework/edge/src/node.rs` (`asking`).

| | What happens |
|---|---|
| Somebody's own phone | Is sent what may be on any device. Of the rest it is not even told that it exists |
| A device the operator registered, nobody signed in | Has what is for registered devices, ready |
| No connection, someone the condition holds for | The component that answers is on the device, says yes, and it opens |
| No connection, someone else | It says no, and the device refuses |
| No connection, and what answers is not on the device | The origin's last signed yes counts, for twelve hours |
| The condition stops holding while the device is away | Nothing done there since goes through by itself. All of it is kept, for a person to look at |
| A device is lost | `appd unenrol`. When it connects it is told, signed, that it was removed: it answers nothing more and deletes what it had. What was waiting to be sent is handed in first, and kept as claims |
| A registered device never connects again | It locks after seven days (`appd enrol --offline-for`), and opens when it has been in touch |
| A component may be on a device and something it needs may not | appd says so when the composition is applied (`warnings`) |
| A condition that needs its own answer | Refused (`CONDITION_CYCLE`) |

- *Records* take the same form: `copy` is `true`, `{ "when": [...] }`, `"subject"` or `"owner"`,
  and `begin` is `true` or `{ "when": [...] }`. What is copied because it is a person's own
  stays as it was.
- *What appd knows of who is asking* is an opaque id, given by the scope's identity component,
  so that one person's records do not end up on another's phone. It does not know what the id
  means. The device it knows by the key that signed the request.
- *A device proves itself for each thing it asks.* Every route a device uses is a signed request,
  except the ones that hand it the origin's own key and pass on what other devices sealed. The
  signature covers the method, the path, the body and the time.
- *`registered-device`* (`framework/defaults/`) answers the commonest condition, whether the operator
  registered the device, under whatever name an application installs it. Hartwell calls it
  `company-device`. An application replaces it with a component that asks for more.
- *A refusal names nothing*: neither the condition nor the component. Whoever should know why
  asks `appd embeds` and `appd wiring`.
- *Security*: the device's connection, its key, and what is claimed of all this and what is not,
  are in `docs/src/content/docs/explanations/security.md`.

Scenarios: `acceptance/features/appd/embeds/` (`conditions`, `devices`, `embeds`), on components that
know nothing of a shop.
