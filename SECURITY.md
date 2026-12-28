# Security Policy

appd is in beta and experimental. Do not trust it with anything you cannot afford to lose or to have read.

## Supported versions

During the `0.x` beta, only the latest release receives security fixes.

## Reporting a vulnerability

Please **do not** open a public issue. Report privately through GitHub:
**Security → Report a vulnerability** on <https://github.com/nimbusxr/appd/security>.

We aim to acknowledge reports within 3 business days and to publish a fix and advisory
within 90 days, crediting the reporter unless they prefer otherwise.

A fault in workerd itself belongs to [workerd's own policy](https://github.com/cloudflare/workerd/security/policy).
If you cannot tell which of the two it is, report it here and we find out.

## What counts

What appd promises, and what it leaves to you, is on the website's page
[Security](https://appd.nimbusxr.us/explanations/security/), with the scenarios that show each promise. We want
to hear of any way around one of them. For example:

- a component that reads or changes what belongs to another component, or reaches an address outside that its composition did not give it;
- a request, a device or an application that gets an answer its conditions do not allow, or acts as somebody else;
- a team's key that changes a component of another team;
- a device that was offline and has something accepted that the origin would have refused.

These are known, and are no vulnerabilities by themselves:

- All components in a process are kept apart by V8 and WebAssembly only. For components you do not trust, run the image in gVisor.
- Whoever holds the operator's key may do everything.
- The examples are samples. Their sign-in, payment provider and keys are made up, and the private keys in `acceptance/keys/` and
  `examples/kafka/keys/` are for tests: never use them anywhere.
