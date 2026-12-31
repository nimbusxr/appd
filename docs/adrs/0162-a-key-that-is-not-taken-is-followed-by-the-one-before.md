# ADR 162: A key that a system does not take is followed by the one before, and by the next that the composition names

Status: accepted, adds to ADRs [157](0157-whoever-has-the-address-and-the-key-asks.md), [158](0158-a-setting-lives-with-whom-it-belongs-to-and-changes-while-appd-runs.md) and [161](0161-a-helper-makes-the-connections-that-take-a-certificate.md)

**In the context of** a key or a certificate of a system outside that is changed while people use what goes by it,
**facing** that a new one can be mistyped, or not be valid yet, that until now everybody was refused then until an operator noticed it and typed `--back`, and that some providers give out two keys so that one always works,
**we decided for** asking again at once with the next one where a system says that it does not take the one it was asked with: first a secret as it is now, then as it was before it was changed, then the next secret of a list, if the composition has one
**and neglected** a second name for the key from before that every operator would have to keep in step, trying a new key when it is set, remembering which key was taken last, and going on after any refusal,
**to achieve** that a wrong key stops nobody, with nothing to set up for it, and that whoever wants several keys can say so and in which order,
**accepting** that a wrong key costs each request a second question until somebody corrects it, and that only the log says that one was wrong,
**because** the key from before was kept for `--back` already, and a system that answers 401 has done nothing.

## Detail

```yaml
outside:
  texts:
    url: https://api.texts.example/v1
    key: [{ $secret: texts/key }, { $secret: texts/other-key }]
```

- **The order** is `texts/key` now, `texts/key` before, `texts/other-key` now, `texts/other-key` before. Every question begins at the top, and nothing is remembered between two of them: so nothing can be out of date, and a key that is
  put right counts at once. A list has up to four names. A single name is written as ever.
- **Only a 401 counts**, for that is the status that is about who asks. A 403, a 5xx and no answer say other things, and after the last two the system may have done what it was asked. A system that says 403 to a key it does not know is told
  no second one. We would rather have an operator look there than ask again where something may have been done.
- **A certificate** is not taken where the other side ends the handshake with an alert about it. The helper of ADR 161 says so apart from every other reason (`ours`). Nothing was asked by then. A system that ends the handshake
  well and then answers 400, as nginx does, or closes the connection without a word, as Node.js does, is shown no second one: neither says that it was the certificate.
- **Values are compared, and not places in the list.** If somebody changes a secret between the two questions, the second is asked with what is there then, and never twice with the same.
- **In a building** a server's file has the keys themselves, so the list stands there: `"key": ["the new one", "the one before"]`. There is no key from before but what the list says.
- **Not for** a system that does not speak HTTP, which has no status that says it, nor for a secret in `headers`, nor for a password (ADR 152).
- **The log** says once a minute which key was not taken and what was asked with in its place. It names secrets and never says one.
- **A key that somebody saw** is still good until the provider cancels it, and appd may ask with it as the one from before. Setting the new one twice, or `--back`, does not change that. The guide says so.

### What we left out

- **Trying a key when it is set.** appd would have to know a question that changes nothing there, and for most systems nobody has told it one.
- **Remembering the key that was taken.** It saves the second question, and brings back what the question was for: some server would go on with an old key after the new one had become valid.

The rules are `next` in `framework/core/src/outside.rs`, the host's side is `framework/host/src/outside.ts`, an edge server's `framework/edge/src/outside.rs`. `features/appd/connections/several-keys.feature` and `certificates.feature` hold it.
