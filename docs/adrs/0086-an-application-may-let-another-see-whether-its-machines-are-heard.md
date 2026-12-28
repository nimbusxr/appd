# ADR 86: An application may let another see whether its machines are heard, scope by scope

Status: accepted

**In the context of** people who answer for several applications, and want to know that one of its
buildings has lost its line, when what is let in by ADR 77 heard of versions, counts and times only,
**facing** that the origin knows it (every enrolled node asks for what it should hold, every few
seconds), that a list of an operator's machines is nobody else's by default, and that a person's own
device is nobody's to list at all,
**we decided for** the operator naming the scopes whose enrolled nodes a component of another
application may see. Of each it hears the name the operator gave it, when it last asked, and whether
it had what is published now:

```sh
appd let-in distribution mission-control --component mission/main/distribution --look 'reno/*' --nodes reno,columbus
```

**and neglected** saying it to whoever may look at a scope's components (a look at numbers is not a
look at machines), appd saying which nodes are "offline" (how long is too long is different for a
machine that never sleeps and a handheld in a drawer), and a node telling the other application by
itself (cut off, it cannot),
**to achieve** that one place can say "Columbus is offline, last heard 4 minutes ago" of an
application it holds no key to,
**accepting** that from outside a machine that is cut off looks like one that is switched off, and
that how much waits on it is not known until it is back,
**because** what is known without asking the machine is exactly when it was last heard.

## Detail

- **What is answered** (`/_steer/look`): `nodes: [{ name, scopes, asked, current }]`. `null` is that
  this may not be seen, which is not the same as there being none. Not its key, not what it calls
  itself, not what it holds, and of its scopes only those that may be seen.
- **`asked` may be a minute behind.** A node that has nothing new to say is written down once a
  minute, so that a large fleet of them does not become a write every few seconds each. Whoever says
  "offline" waits longer than that: mission control, three minutes.
- **`at`** is when it was answered, by the same clock as `asked`. Two applications' clocks need not
  agree: the time between the two is what counts.
- **When the application does not answer**, nothing is known of its machines, and mission control says
  that and not that they are offline.
- Rule: `nodes_seen` in `framework/core/src/steer.rs`. Scenarios: `acceptance/features/appd/steering`,
  `acceptance/features/examples/mission`.
