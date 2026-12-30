# A whole app, in Flutter

`AppdScreens(at: 'https://…')` is a whole app for one application, and the only line such an app needs: the application's name at the top,
the way back, the ways along the bottom, a line for what became of a press, and the screens, drawn by `appd_blocks` of
[`sdk/dart`](../../sdk/dart/README.md). Experimental, as its interface may still change. It draws building blocks, and none of the larger pieces that the libraries beside it know.

- `pieces:` what the app draws itself, by name: a map, a camera. `code`, which holds a text up as a QR code for another device, is there already.
- `words:` what it says by itself, for an app in another language.
- `node:` for an app that goes on with no connection: `linked`, of [`appd_node`](../../sdk/dart/README.md). A line under the application's name says when
  that is so, and how much is still to be sent.
- `owner:` how the device asks for its owner, if not as `appd_phone` does.
- `visits:` how somebody gets to an address outside and back, where a button leads to one: to pay, to sign a paper. Left out, in the system's own window over the app.
- `agree:` how somebody is asked whether they agree to a sentence, before their device signs something for them. Left out, it is a question over the
  whole app, in the application's color.

**A link** opens the screen it names, in an app that is closed and in one that is open: `library://open?at=https://…/library/main/desk/book/42`, with a scheme
that the app claims in `Info.plist` and in `AndroidManifest.xml`, or a page of the web where its domain says that it is this app's. The way back leads to where
somebody was; to one of the ways along the bottom there is none, as those start over. On an iPhone a finger from the side of the screen goes back too. It goes to a screen of the application that the app shows, and of
no other: somebody who opens another address is told so. Only in a simulator, or in an app that was built to be debugged, may one say more (`FromLink` in
[`sdk/dart`](../../sdk/dart/lib/src/link.dart)).

Android ends an app that is out of sight when it needs the room. Whoever comes back is where they were, and the link that the app was opened with that time
is not opened once more.
