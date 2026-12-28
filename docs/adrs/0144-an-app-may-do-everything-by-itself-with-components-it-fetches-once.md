# ADR 144: An app may do everything by itself, with components that it fetches once and renews while it is used

Status: a trial

**In the context of** an app whose work is all done on the device, such as a calculator,
**facing** that an ordinary node (ADR 55) asks its origin for every answer while it has a connection, which is slower and tells the origin what somebody typed, and that such an app is
still to have what appd is for: its team changes it whenever they like,
**we decided for** a node that is `alone`: it answers everything by itself, with a connection and without, and asks its origin for one thing, the bundle of the application. It does so when it is
started for the first time, when it is started again, and about once a minute while the app is open. An app may bring a first bundle along (`carried`), so that it also works before it ever had a connection,
**and neglected** bringing the components along as the only way, with which a new version of a component would need a new version of the app; passing requests on while there is a
connection, as other nodes do; and a way of its own to hand out updates, beside the one that devices use already,
**to achieve** that an app which was opened once with a connection works without one from then on, that nothing of what somebody does in it is sent anywhere, and that a release reaches it with no new app,
**accepting** that whoever opens it for the first time with no connection waits for one, that somebody hears of a release up to a minute and a half late, and that two devices of one person know nothing of each other,
**because** where something is computed and where its code comes from are two questions, and only the second needs an origin.

## Detail

- **Fetched is the way, and brought along is the option.** Fetched, there is one way for code to come to a device, the first time and every other time, and the app is built once. An app brings a bundle along where its first start must not wait
  for a connection: `appd carry` writes the file, and the app says where it is. Then the origin may be left out as well, and newer versions come with the app.
- **What the origin is asked** is what every node asks (`POST /{app}/_edge/bundle`), signed with a key that the node made for itself: which generation it has, the digests of the code it keeps, and what the app calls itself. No session goes
  along and no request. With nothing newer the answer is one word, `current`. As for every node, the origin notes when it was last heard: one small write for each question.
- **Whose word counts.** As for every device of somebody's own, the address is https with a certificate that the device believes, and the key that signed the first bundle is the one it goes by from then on, so that only
  whoever holds a certificate for that address could put themselves in between, and only at the first start. An older generation is refused.
  A file that comes with a new version of the app counts where it is newer than what runs, or where another key signed it: whoever could change the app could change anything in it.
- **Until it has something to run** every request is answered as one that needs a connection (`503`, `OFFLINE`), and nothing is kept for later. The app shows what it likes meanwhile, and its screen is read again once there is something. A bundle
  counts as a whole or not at all: where the line breaks off in the middle, all of it is asked for again.
- **How often.** With nothing to run, every few seconds, since somebody waits. Later 30 to 90 seconds apart, by lot, so that many phones do not come at once. (An ordinary node asks every five seconds, since it brings records along too.) An
  origin that does not answer is asked again after five seconds, then less and less often, up to that same minute. So a phone that gets its connection back hears of a release with its next question, not at once: nobody tells the node that there
  is a connection again. Nothing is asked while the app is not running.
- **What is new has to run before the old one goes.** An update is compiled and tried first. If a component of it cannot run, all of it is refused, the old version goes on, and the node's status says why. It is fetched again a minute later, until there is a better one.
- **What was remembered stays**, since it belongs to the application and not to a version. A kind of record keeps the form it was stored in (ADR 120).
- **Measured** on a Mac, with the app's own library and the calculator's component: a newer version runs 0.1 s after a start, and 56, 70 and 76 s after a release in an app that stayed open.
- **What the app stores say** of code that an app downloads holds here as for every embedded component.

**How we know.** The tests in `framework/edge/src/node.rs` have an origin that writes down whatever it is asked. One begins with nothing: no connection, a line that breaks off, somebody else's key, a start without a connection later. One begins with
a file: a newer version, one signed with another key, an older one, one that cannot run, and a new file against an update.
