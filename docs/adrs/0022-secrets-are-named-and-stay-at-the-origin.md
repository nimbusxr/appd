# ADR 22: A secret is named in configuration and resolved only at the origin

Status: accepted; a server with a key of its own is given a component that asks a system outside with one: ADR 157; one that is changed counts from the next request on: [ADR 160](0160-who-manages-what-a-component-is-given-and-what-a-server-holds-change-while-it-runs.md)

**In the context of** configuration that is now sent to machines the operator does not control,
**facing** the question of whether a secret on a device can be protected, to which the honest
answer is no,
**we decided for** naming a secret in configuration (`{ "$secret": "payments/provider-key" }`),
keeping its value at the origin, giving it to a component only when the origin starts that
component's isolate, and refusing to place such a component anywhere else,
**and neglected** encrypting secrets to a device, hardware-backed storage on the device as the
answer, and trusting teams not to put a secret in a component they mark as placeable,
**to achieve** that a secret cannot reach a device by any composition someone might write,
**accepting** that anything needing a secret needs the origin, so it queues or is unavailable
offline,
**because** what must not leak from a device is best never sent to it.

## Detail

The value is set with `PUT /_admin/secrets/{name}` (`appd secret`) and cannot be read back. The
composition, as stored and as shown, holds only the name. A node is sent a component's
configuration only for components placed on it, and the engine has already refused to place one
whose configuration names a secret.

The example's payments component names the payment provider's key this way. The component sees only
that a key is configured, under its name: the host puts the value on the request when the component
asks the provider for something (ADR 53), and the provider's own books show it arrived.

A component that runs has a changed secret from its next request on (ADR 160).
