# ADR 154: Hartwell's customers sign in at a provider outside, and the shop has no password of theirs

Status: accepted, replaces what ADR 89 says of the shop's accounts

**In the context of** the reference application, whose login team kept a password for each customer,
**facing** that everything about such a password is work and a danger with nothing in return: checking one as slowly as it should be took six times as long as any request may take, an instance of appd was busy with it while others waited, whoever got the records could begin to guess, and nobody limited how often one might try,
**we decided for** signing customers in at a provider outside, over OpenID Connect (the code flow with PKCE), which `accounts` leads by itself with what a component has: a press that takes somebody outside (ADR 150), a secret that stays at the origin (ADR 22) and a question to a system outside (ADR 53),
**and neglected** going on with passwords, a sign-in inside appd (it would be a word for a person, ADR 75), and one provider's own library in each of the apps (each would have to be released for a change, and hold a client's name),
**to achieve** a shop in which no customer's password is typed, sent or stored, and a sample that shows how it is done,
**accepting** that signing in takes a connection and a system that somebody runs: Dex, in a container, on a developer's machine,
**because** whoever wants to keep passwords can, in a component of their own, and nobody has to.

## Detail

- **The button has the address already.** So a press leaves at once, and we are asked nothing first. The `state`, the `nonce` and the PKCE verifier in or behind it are made of a secret, the time, some chance and whoever is at the screen: whoever only looks has nothing stored for them. A try counts for an hour, for whoever began it, and once.
- **What the provider says is checked, though it comes straight from it:** the signature (RS256, with a key of 2,048 bits or more, and never another way that the token itself names), who issued it, whom it is for, when, the `nonce`, and that it says somebody. The provider's keys are kept for a day, and asked for again when it signs with a new one.
- **An account belongs to the provider's name for somebody** (`iss` and `sub`), never to their mail address: that may be somebody else's one day. Whoever comes for the first time has an account from then on.
- **The shop's key to the provider is not told to the component.** The composition names it, and the host adds it to the question.
- **Staff keep a badge and a PIN.** They sign in while their store is cut off, where no provider can be asked. What that is worth is in `docs/limitations.md`.
- **With no connection** whoever is signed in stays so, and a visitor keeps their bag.
- **One crate came with it,** `rsa` 0.10.0, for `accounts` only, with `crypto-bigint`, `crypto-primes`, `cpubits`, `base16ct` and `serdect`. Versions before 0.10 have an open advisory (RUSTSEC-2023-0071), which is about private keys; we have none, and check with public ones.

**How we know.** `features/examples/omnichannel/shop/` signs customers in at Dex in a browser, in the iOS app and in the Android app, with the bag they had as visitors; `offline/visitor.feature` shows both without a connection. What is not believed of a token has tests in `examples/omnichannel/components/accounts/src/provider.rs`.
