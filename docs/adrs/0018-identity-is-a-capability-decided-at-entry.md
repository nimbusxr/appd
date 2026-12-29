# ADR 18: Who is asking is a capability too, and it is decided where the request enters

Status: accepted

**In the context of** knowing who is asking,
**facing** components from many teams, none of which should be trusted to say who the caller is,
**we decided for** a scope's `identity` provider that turns a token into a subject, believed by
the host where the request enters and nowhere else, with a subject that is an opaque id
**and neglected** believing a header once a scope has an identity provider, letting each
component check sessions itself, and names or emails as ids,
**to achieve** sessions and passwords in one team's component, every other component told only
an id, and durable objects kept under ids that survive a change of email,
**accepting** that the host keeps an answer for 3 s, that a standing key is a credential in a
configuration file, and that a scope with no identity provider still takes the subject from the
`x-subject` header,
**because** a request enters once, and that is the one place where every component's answer can
be made the same.

## Detail

A scope's `identity` provider turns a token into a subject, and the host believes nothing else:
not a header, not the component the request reaches. In the example the provider is the login
team's `accounts`, so sessions and passwords are in one component, and every other component
that needs to know who is asking is told an id.

- *A subject is an opaque id.* `acct_7f3a9c2e41b8d605`, never a name or an email. It is what
  durable objects are kept under (`cart/acct_...`), what an audience lists, and what an order
  says its customer is. A person can change their email without their bag moving.
- *A visitor is someone.* The shell asks for a session before anyone signs in, so a visitor has
  a subject, and a bag. Signing in tells whoever registered for it (`identity`'s `on-sign-in`):
  the cart team's component moves the visitor's bag to the account. The login team knows nothing
  of bags.
- *A scope can be closed.* The identity provider says so, and the host then refuses every
  request without a session before any component sees it, except a route marked `"open": true`.
  A store's scope is closed; the shop's is not.
- *One that breaks down has not said that it is nobody.* Whoever asks may well be signed in. To say
  "sign in first" would lose them what they were doing, and a shell that took them for somebody
  new gave them a session of its own in place of theirs. So nothing is done for them, on an open
  route either; the answer is 503, ask again (`ASK_AGAIN`), and nothing of it is remembered. A
  change is not kept, to be made hours later when nobody waits for it any more: whoever sent it
  sends it again, and with its key it is made once. (One without a key is first tried again here
  for some seconds, as where something cannot be reached.) One made with no connection is kept
  until it can be told whose it is. The page and the files of a web app come all the same: they
  are nobody's in particular. It is the same on a device. Nor has an origin that is there and says
  nothing in time: a node that was not told whose session it is says ask again too. Once it knows
  that it is cut off, it says that this takes a connection (`OFFLINE`), on an open route as well, or
  a shell for people who have signed in would show them the form: where the component that says who
  people are does not run, nobody can sign in. Where it runs on the node, that helps, and they are
  told so. In a scope open to anybody they look around as nobody until the connection is back, and
  are then who they were: an app that has a session takes no other from a device that is cut off. A component there that
  refuses them with 401, since it was handed nobody, does not send them to sign in either: `OFFLINE` goes out in its place, and
  what it did for nobody before that is taken back (`unplaced`). A node does not take the origin for gone
  because of it, or one session its component stumbles over would cut a whole building off. (The
  rule is `untold` in `framework/core/src/data.rs`. Until it was there such a person was taken for
  nobody: with more asked at once than one process can take, people who were signed in were told
  to sign in.)
- *The same component, twice.* The store's staff sign in to another instance of `accounts`,
  configured for badges and PINs. A shopper's session is nothing in the store's scope, and a
  staff session nothing in the shop's.
- *A standing key for programs.* A configured person may have a `key`: a token that is always
  theirs. It is how the acceptance tests and the demo act as someone without signing in first.
  It is a credential in a configuration file ([limitations](../limitations.md)).
