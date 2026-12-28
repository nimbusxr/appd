# ADR 70: A manifest names what it provides after the name its component is installed under

Status: accepted

**In the context of** a component an application installs more than once, each time as
something of its own: a shell for the shop, another for the POS, another for a kiosk,
**facing** that a manifest named its capability and its routes outright, so the same code
was built and published three times under three names (`storefront`, `handheld`,
`register`), and a fourth shell meant a fourth build by whoever owns the shell,
**we decided for** `$name` in a manifest: it stands for the name the component is installed
under. In the names of what it provides, in its routes' paths, in what it says of a contract,
in the capabilities it claims entries of, in the entries it claims, in the kinds of
records and the sequences it owns, and in what it asks a device to read ahead (these since ADR 77: a team's component installed for two outcomes
has a screen and a memory for each). The engine fills it in when it reads the
composition, before it checks anything
**and neglected** names taken from configuration, and one build for each name,
**to achieve** one artifact that is as many components as a composition names, each with a
capability and addresses of its own, and nobody but the composition's author involved,
**accepting** that what such a component provides can no longer be read from its manifest
alone: it is read from the wiring,
**because** the name is the one thing the composition already says about each entry, it is
unique in its scope, and two entries of one artifact then cannot claim the same thing.

## Detail

Rule: `named`, `describe` (`framework/engine/src/calculus.rs`). A component asks what it was installed
as with `appd::installed_as()`. Scenarios: `acceptance/features/appd/screens/` ("One shell installed
under two names is two shells").

- *A variant is installed under its component's name*: both are "shop", and they share what
  that name provides, as before.
- *What a component requires is not renamed.* A component that puts panels on `shop.ui`
  means that shell and no other.
