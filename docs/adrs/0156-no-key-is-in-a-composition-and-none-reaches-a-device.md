# ADR 156: No key is in a composition, and none reaches a device

Status: accepted, adds to ADRs 22 and 53, changes a sentence of [ADR 121](0121-a-component-signs-in-without-being-told-the-password.md); what a node is told besides the names: [ADR 157](0157-whoever-has-the-address-and-the-key-asks.md)

**In the context of** components that ask systems outside with a key, and of devices that are given components with their configuration,
**facing** that a key could also be written out in a composition, and that a device is somebody's to open,
**we decided for** three things that hold whatever anybody writes: a key or a password of a system outside is named and never written out, a node is told the names of these systems and nothing else about them, and a component that devices are given may have nothing in its configuration that looks like a key,
**and neglected** a warning (whoever is in a hurry does not read it), a way to mark what is a key (whoever forgets the mark is the one it is for), and encrypting what a device is sent (it needs the key to that as well),
**to achieve** that no mistake in a composition puts a key on a phone, in a browser or on a building's server,
**accepting** that a setting which only looks like a key has to be called something else, or that its component stays at the origin,
**because** a key that was once on a device cannot be taken back: it can only be changed, everywhere it is used.

## Detail

### What is refused, with `TYPED_KEY`

- **`key` and `password` of a system in `outside`** that are text, and a header there whose name says that it is a key (`x-api-key`). The answer says what to do: `appd secret <name> <value>`, and `{ $secret: <name> }` in its place. It does not repeat the key. This is so for
  every component, wherever it runs: whoever has the file reads what is in it.
- **What looks like a key in the rest of the configuration of a component that devices are given.** That is one by its name (`apiKey`, `access_token`, `client-secret`), if what stands there can be one, or by what it begins with (`sk_live_`, `ghp_`, a private key in PEM). What says in its name that it is public (`publicKey`,
  `publishable_key`) is let through. `embed: false` in the composition is the other way out. A component that names a secret anywhere is not asked: no device is given it, whatever it says (ADR 22).

The rule is `miswritten` in `framework/core/src/outside.rs`, with `typed_key` in `framework/engine/src/desired.rs`. It is asked for each component and each variant of one, and also where a component installs another.

### What a node is told

Of `outside`, the names, and never a key or what one is called. Since [ADR 157](0157-whoever-has-the-address-and-the-key-asks.md) a node is also told where a system is that it may ask by itself (`told`). Of every other it has the name with nothing in it, and a component that asks one there hears that only the origin asks.

A composition that was applied before is not looked at again, so two things hold without that: `embedding` in the engine keeps a component whose configuration looks as if it had a key in it at the origin (`appd embeds` says why), and a node that was told more asks anew, because what
it is told is part of what says whether it is up to date (`listed`).

### What this does not see

A key that is called something harmless and looks like nothing in particular, or one in the code of a component or in the files of a web app. The guide says to use `appd secret` for each.
