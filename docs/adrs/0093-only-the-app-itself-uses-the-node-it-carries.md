# ADR 93: Only the app itself uses the node it carries

Status: accepted

**In the context of** an app that carries a node of the application, and talks to it at an address of the phone it
is on,
**facing** that every other app on the phone reaches that address too, as every page does that somebody opens on a
machine where a node runs as a program: each could read what had been done with no connection, cut the node off
and start one of its own; and that a link, which anybody can send, could say which server the app asks and as whom,
**we decided for** a node that answers the app it is in and nobody else, by a word that the app makes at random each
time it starts and says with each request; for no page of another address looking after a node or changing
anything through one; and for a link that takes an app people have to a screen of what it shows already, and
nowhere else,
**and neglected** having no address at all, with the app calling the node inside its own process (requests, a socket
and what a UI library fetches by itself would each need a second way, in Swift and in Kotlin), encryption on the
phone (the other apps would still be answered), and asking the person whether a link may do what it says (they
cannot know what that means),
**to achieve** that what a device keeps of somebody is used by the application it belongs to,
**accepting** that where a node is a program every program on that machine is answered, and that a device of the
operator's is set up by its app's own code and not by a link,
**because** an address on a phone is as public there as a link is.

## Detail

- **The word** is 32 random bytes, kept nowhere, in the header `x-appd-word` (`framework/edge/src/http.rs`). It is taken off
  before the request goes on: neither a component nor the origin sees it. An app that starts a node without
  one (`framework/edge/src/ffi.rs`) gets none, unless it says that anyone is to be answered, for development.
- **Pages.** A browser sends what a page tells it to, to the machine it runs on as well. So what is asked of a node
  itself (`/_edge/…`) has to be asked by this machine's own name and by no page of another address, which the
  browser says (`Origin`, `Sec-Fetch-Site`). A page whose own name was made to lead to this machine is refused
  by that name. The rule is `stranger` in `framework/edge/src/front.rs`; an edge server asks it before it starts anything.
- **Nor is such a page the device.** What is asked at a node counts as asked on that device, and a component may be
  for the store's own devices only. So a page of another address changes nothing in the application through a
  node, and is not told when something changes there. What it has the browser look at, the browser does not
  let it read. A page whose own name was made to lead to this machine passes for one of the node's own here:
  as nobody who is signed in, but on that device. A host does not know its own names.
- **Links.** `appd-screen://open?at=<address>` goes to a screen of what is open: the same server, application,
  scope and shell. Whatever else it says is not heard. What an app opens first it says itself, with
  `open(address:)`, which takes all that a link could: a person's app its own address, an operator's device what
  the operator's device management gave it.
- **While an app is developed** a link may say everything, a session and the node's port too, and with a port the
  node answers whoever asks. That is how the scenarios start an app where they need it, and cut its node off. It
  is so in a simulator, and in an Android app built to be debugged: neither can be given to people by mistake.
  With `&as=released` a link is taken there as anywhere else, which is how it is shown.
- **Tried** by `acceptance/scenes/strangers.mjs`. Before, a page read what had been done, cut the node off, sent
  away whoever used it, started a node of its own, and changed things as that device. Now it is let do none of
  it, nor is another app.
