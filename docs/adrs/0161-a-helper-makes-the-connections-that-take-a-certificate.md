# ADR 161: A helper beside workerd makes the connections that take a certificate, and is told with each what to connect with

Status: accepted, adds to ADRs [121](0121-a-component-signs-in-without-being-told-the-password.md), [156](0156-no-key-is-in-a-composition-and-none-reaches-a-device.md) and [157](0157-whoever-has-the-address-and-the-key-asks.md)

**In the context of** systems outside that let in whoever shows a certificate, and of others whose own certificate is from an authority of the operator's,
**facing** that workerd is told of certificates and authorities when it starts and never again, so that a new one meant starting every server again, and that certificates run out several times a year,
**we decided for** a small program beside workerd that makes these connections, and only these: with each question it is told where to, with which certificate and whom to believe,
**and neglected** our own change to workerd, starting workerd again behind an open port, and a proxy that keeps certificates of its own in files,
**to achieve** that a certificate and an authority are changed by one command, count from the next question on, and break nothing that is under way,
**accepting** one more program on a server, a tenth of a millisecond more for each such question, and that rustls takes fewer old ways to encrypt than workerd does,
**because** what is told with each question cannot be out of date, and whoever keeps nothing has nothing to be brought up to date.

## Detail

```yaml
outside:
  bank: { url: https://api.bank.example/v1, certificate: { $secret: bank/certificate } }
  billing: { url: https://billing.library.internal, tls: own }
```

`appd secret bank/certificate --file bank.pem` keeps a certificate with its key. `appd authority add company.pem --name company` adds an authority, `appd authority remove company` takes it away, and `appd authorities` lists them. `--back` brings back what was there before the last change of either, once.

### What goes through the helper

A system with a `certificate`, or with `tls: own`, over HTTP or not. Everything else goes out of workerd itself, as ever, and nothing is added to the way of a request.

- **The way there** is a Unix socket in a folder that only appd's own user can open. workerd reaches it as a service of its own (`TLS`), so no address and no word has to be kept secret, and nobody on the network or in another container finds it.
- **What it is told** is in one header (`x-appd-tls`), or in the first line of a connection that is no HTTP. No composition can set that header, and the helper takes it off before it passes anything on.
- **What it keeps**: open connections for a minute, and what it made of a certificate for five, or for an hour while it is in use, so that an authority that runs out is not believed much longer. Both are under the fingerprint of all that it was told. Another certificate is another fingerprint, so a connection that was made with the old one is not used for the new one.
- **What it says**: that the two did not come to trust each other, and why, in words for whoever has to do something about it; that nobody is there; or that the connection was lost. The first is a refusal, for certainly nothing was done, and is not asked again. The other two are as when workerd asks by itself.

### Where a certificate and an authority are

- **At the origin** a certificate is a secret. It is looked at before it is kept, and refused where its key belongs to another one, where it has run out, and where something is missing. The answer says whose it is and until when, with its fingerprint, and never what its key is.
- **On a server in a building** it stands as text in that server's own file (`outside.json`), under `certificate`. The cloud sends none there, and a device has none and shows none.
- **Authorities** that were added by a command are kept by the registry, which promises them as it does the enrolled nodes ([ADR 98](0098-what-everybody-goes-by-is-promised-to-stay-so.md)): once one was taken away nobody believes it any more. They are asked for only where a composition says `tls: own`.
- **Those in files** (`/authorities`, `appd serve --authority`) go on counting, and are read again within a few seconds when one of them changed. (On a server the helper reads a copy in memory that the keeper makes: Landlock lets nobody read a folder of a Mac that Docker Desktop hands to a container.) A file that is not in order leaves what was there before in use, and both the log and `appd authorities` say what is wrong. They need not be the same on every server at the same moment: nothing is decided by them but whom that server believes.

### What was left out, and why

- **Our own change to workerd.** It could be made there, and would then have to be brought onto each new workerd. What we change there is only what cannot be done beside it.
- **Starting workerd again** without closing the port. That is for what belongs to the process itself. For a certificate it would load every component anew.
- **A proxy that others wrote** (Envoy, HAProxy). It knows certificates by name, in files or from a service that hands them out: a second place where they are kept, on each server, with a moment in which it has the old one.

### What it costs

A question to a system on the same machine, over a connection that is open, answered with ten bytes: 0.15 ms by workerd itself, 0.22 ms through the helper, and 0.24 ms with a certificate. With 100 KB sent it is 0.48, 0.64 and 0.69 ms. 32 at once came to about 30,000 a second either way.

### What holds

- **A change breaks nothing under way.** 16 who asked all the time while the certificate was changed 62 times in 15 seconds had 31,086 answers and no failure.
- **The helper may end at any time.** Another starts, and until then a question is asked again as when a system does not answer.
- **It is as confined as workerd** ([ADR 90](0090-a-servers-process-has-only-what-it-needs.md)): it reads what a name lookup and TLS need, and the authorities, and writes to the folder of its socket.
- **What comes in is no larger than** 512 KB of certificates and authorities.

The helper is `framework/tls`. In the image `framework/server/keeper.sh` runs it, `appd serve` and `appd dev` have it as a thread, and `framework/cli/edge.mjs` starts it for a file with systems outside. The host's side is `framework/host/src/tls.ts` and `authorities.ts`, the rules are `framework/core/src/authorities.rs` and `outside.rs`.
