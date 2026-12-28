# ADR 28: What runs is signed by its team, and which teams are trusted is the operator's signed word

Status: accepted

**In the context of** code that is delivered to devices without an app store,
**facing** an origin that could be compromised or impersonated, and a registry anyone with
access could publish to,
**we decided for** Ed25519 signatures at three levels: a team signs each artifact, the operator
signs one trust document per application (the teams' keys and the origin's key), and the origin
signs each bundle and grant; a node given the operator's key checks all three itself,
**and neglected** trusting the transport, a single origin key for everything, and a certificate
hierarchy,
**to achieve** that a node runs only what a team the operator trusts built, even if the origin
is not who it says,
**accepting** keys to keep, and that a node without the operator's key only pins the first
origin it meets,
**because** delivering code without a store means doing the store's one useful job ourselves.

## Detail

An artifact's signature covers its name and version, its manifest in canonical form and its
binary. The trust document names its application, a version that only rises, the origin's key
and the teams. Once an application has one, the origin installs nothing unsigned and nothing
signed by anyone else (`UNTRUSTED`), and only the same operator can replace the document.

A node with an operator's key (strict) requires the trust document, checks the operator's
signature on it, checks it names the origin that signed the bundle, checks every artifact's
digest and its team's signature, and refuses anything older than it has. A node without one
(development) checks the origin's signature and remembers that origin.

A store's node has a key of its own, which the operator enrols for named scopes (`appd enrol`).
It signs what it asks for and what it sends. A device's node has a key too, used to sign its
requests; a device is not enrolled.

The CLI makes keys (`appd keygen`), signs on publish (`appd publish --key`) and writes trust
documents (`appd trust`).
