# Keys for the acceptance scenarios

Test-only Ed25519 key pairs, made with `appd keygen`, for `features/appd/offline/trust.feature` and
others, and a certificate for `features/appd/embeds/devices.feature`.
They sign nothing but test data on a host that axx starts and throws away. Never use them
anywhere else: their private halves are in this repository.

- `operator.json`: the operator of the scenarios' applications; signs their trust documents.
- `fashion.json`: a team those applications trust; signs `catalog`.
- `stranger.json`: a team nobody trusts; signs the test component `slow`, and what scenarios send as
  a node of their own.
- `secrets.json`: what the host is given of the operator's secrets before a run: the key the
  stand-in payment provider knows the scenarios' stores by, the one it knows the film's by,
  whose payments are counted, those of the stand-in carrier and language model, and the one that appd
  signs assistants' tokens with. Those under `made-up/` are what single scenarios ask a system outside with, each named after
  what it is: a composition names a key and never has one written out.
- `building.json`: what is set on the server of a building (`edge.mjs serve --outside`): where the systems are that it asks by itself, and with which key.
  The printer stands in `models/mappings/printer.json`. Of the two keys for `texts` (`models/mappings/texts.json`) the first is taken by nobody. The keys are not those of `secrets.json`, so the stand-in payment provider keeps books of
  their own for them, and its books say who asked. `building-moved.json` is what an operator puts in its place while the server runs: another printer,
  another key and one system more. `building-refused.json` is one that no server goes by: a key would go out in the clear.
- `authority.pem`: a certificate authority made for the tests and trusted by nothing else. Its
  private half was thrown away, so it signs nothing more.
- `origin.pem`, `origin.key.pem`: the certificate and key of the origin over HTTPS
  (`acceptance/https.cfg`), for `localhost` and `origin.localhost` only, signed by that authority.
- `certificates/`: what is shown to the two systems in `acceptance/https.cfg` that are about certificates. `library.pem`, `library-renewed.pem` and
  `library-run-out.pem` are certificates of one that asks, each with its key, and `let-in.pem` is the authority that they are from, which the system on 8446
  goes by. `renew.json` is the request that puts the second in the place of the first. `another.pem` is what the system on 8447 shows, from
  `another-authority.pem`. The private halves of both authorities were thrown away.
- `rival.json`: someone who is not the operator and tries to speak for an application.
