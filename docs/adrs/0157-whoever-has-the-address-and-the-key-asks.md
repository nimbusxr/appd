# ADR 157: A server in a building asks with a key of its own, a device asks what needs none, and the origin's keys stay there

Status: accepted, adds to ADRs 22 and 53, changes [ADR 156](0156-no-key-is-in-a-composition-and-none-reaches-a-device.md)

**In the context of** components that ask systems outside, and run in the cloud, on a server in a building and on devices,
**facing** that only the origin asked anything: it cannot reach the printer that stands beside such a server, and while it is out of reach itself nobody could be asked at all,
**we decided for** one rule: whoever is highest that can be reached, and has what it takes, asks. The origin has the addresses in the composition and its own keys. A server has what was put into a file on it, for the systems that it was enrolled to ask (`--asks`). A device has the address of what the composition gives it with `embed`, and no key,
**and neglected** a list in the composition of who may ask (`by: [cloud, edge-server]`), sending the origin's keys to servers, and asking again where nobody knows whether something was done,
**to achieve** that a building prints while it is cut off, and pays as long as it reaches the provider, that the cloud can print in a building, and that a component is written once for all of that,
**accepting** that somebody puts a key on each server, that a question to a printer takes one more trip while the line is there, and that a person has to look where nobody knows,
**because** who has the address and the key is known already, and a key that is never sent cannot be sent to the wrong machine.

## Detail

### What is said where

```yaml
outside:
  payments: { url: https://api.payments.example, key: { $secret: payments/key }, idempotent: true }
  printer: {}                                   # no address: a server has it
  catalog: { url: https://catalog.example, publicKey: pk_1, embed: true }
```

`embed` is written as that of a component is, with conditions (`when`), and may have an address of its own (`url`). On a server a file says the rest: `{ "printer": { "url": "http://10.0.0.7:9100" } }`, with a `key` where one is needed.

### What was left out, and why

- **A list of who may ask.** Kinds of machines do not belong in a composition (ADR 75). It would also say a second time what the address, the key and the enrolment say, and the two could differ.
- **Sending the origin's keys.** Others do that, and it is less work with many buildings. One wrong name in a list then sends a key to the wrong machine, and it cannot be taken back. There is no message here that has a place for a key.
- **Asking again.** At the origin a question is asked again under the same name until it is answered (ADR 53), and stays so. For what a machine asks, that is done only where the composition says that the system knows the name (`idempotent`): a printer does not.

### What holds

- **A question is written down before it is asked**, and its answer afterwards. If nobody knows whether something was done, the component is told `[504] unknown: …`. If it was certainly not asked, `[503] offline: …`. The SDKs tell the two apart.
- **The answer goes to the origin with the request**, whose run there is told the same. If that run comes to something else, or the machine was not enrolled to ask that system, the request is kept for a person, with what had been answered. What a device only looked up is asked again at the origin.
- **For a system without an address the origin passes the question on** to a machine that was enrolled for it. The machine has asked for such questions itself (`_edge/asked`), so nothing has to be let into a building. Which one it was given is kept with the change first: the same question goes to the same machine, unless the system is `idempotent`. Nobody at the origin can tell whether a line still is there: one that was cut says nothing. So the machine says first that it has the question (`_edge/takes`), and asks it only if somebody still waits. What it did not say that of within two seconds was certainly not asked, and whoever waits is told that no machine is connected. After it has said so the change waits until the machine says what it heard, and once it is removed (`appd unenrol`) nobody knows, and a person has to look.
- **Something that the origin may have asked already** is asked by a machine only where the system is `idempotent`: the line may have broken before the origin's answer came.
- **`embed` beside a key is refused**, as is a `publicKey` that begins as a secret one does.
- **A component that names keys** for systems outside is copied to a machine that was enrolled to ask each of them, and to no other. That machine is told neither the origin's key nor its name.
- **The file on a server** reaches its own node and nothing else: no request sets it, and nobody is shown it. Servers of one building are one node and need the same file, so its fingerprint is compared as that of their key is ([ADR 131](0131-one-with-another-key-does-not-start-beside-the-others.md)).
- **What does not speak HTTP** (`tcp`, ADR 115) is connected to by the origin only.

What a machine asks is in `framework/edge/src/outside.rs`, what the origin has it ask in `framework/host/src/outside.ts` (`passedOn`, and `toldThere` for what a component is told again) and `framework/host/src/questions.ts`. The rules are in `framework/core/src/outside.rs` (`told`, `asked_here`, `before`, `left_over`, `unsettled`, `whom`), in `framework/core/src/replay.rs` (`open`) and in `framework/engine/src/desired.rs` (`off_origin`).
