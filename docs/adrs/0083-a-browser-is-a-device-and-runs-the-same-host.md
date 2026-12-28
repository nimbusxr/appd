# ADR 83: A browser is a device, and runs the same device host

Status: accepted

**In the context of** `"embed": true`, which says that a part may be on any device, and of web apps,
which people expect to go on working with no connection as native ones do,
**facing** that a browser holds nothing today and always asks a host somewhere else, so that the same
shop goes on working in the iOS app and stops in a tab,
**we decided for** building the device host we have (`framework/edge/`, Rust) for the browser too, and running it
in the page's service worker: the same components, the same rules (`framework/core/`), the same SQLite,
the same signed list of what was done while cut off,
**and neglected** a second device host written in JavaScript (every rule about being offline would be
written twice), keeping answers and sending failed requests again, as most progressive web apps
do (it shows what was seen before, but no component runs, so nothing new can be worked out), and
a worker that belongs to a page (each tab would have one, and none is there before the page),
**to achieve** that a team says `embed` once and it holds in a tab, in an app and on a machine,
**accepting** that a browser may throw away what it keeps, that older browsers go on as today (online
only), two megabytes fetched once, after the page is shown, and that a browser gives us no way to
limit how long a component runs or how much memory it takes,
**because** a component is WebAssembly with five imports and the core is WebAssembly with none: a
browser is the one place that was made to run them.

## How it does (2026-12-23)

The retail example's own shop, unchanged, on this machine. The server was turned off, or its
connections were cut.

| | Chrome 159 | Safari 27.2 (iPhone simulator) | Firefox 161 |
|---|---|---|---|
| A page opens with no server | yes | yes | yes |
| Something put in the bag then is there when the page is opened anew | yes, also after the browser was closed | yes | yes |
| It is at the origin once that is back, once | yes | yes | yes |
| A screen, answered by the browser (median of 100) | 1 ms | 14 ms | 4 ms |

Also, in Chrome:

- Thirty changes were made while the browser was made to end the worker, six times. Each change that
  was answered was there afterwards, once.
- With a server that takes connections and answers nothing, the first page opened after 14 seconds
  (4 for the page, 10 for the request, as on a phone).
- A first visit fetches 2.0 MB for this, after the page is shown: 0.9 MB for the device host and 1.0 MB
  for fifteen components. A second visit fetches none of it. Whoever asked their browser to save data
  is not sent it.

Not tried: a real phone, a full disk.

## Detail

- **Who answers.** As everywhere (ADR 80): the highest one that can be reached. With a connection the
  worker passes everything on and decides nothing. Without one it answers what it holds, and says
  `OFFLINE` for the rest. A screen some of whose parts are not in the browser names them
  (`screen.away`): what was on the page already stays on it, and where nothing is left it says that
  this needs a connection.
- **What it holds.** What a person's own device holds: parts with `"embed": true`, parts whose
  conditions hold, and the records that are that person's. It is not enrolled: `company-device`
  is a no in a browser, for now.
- **What a team does.** Nothing for a component. A web app says `"offline": true` in its `web.json`, and
  `appd build` puts the worker and the device host among its files (`goes_on` in `framework/cli/src/make.rs`). The web SDK
  registers the worker. So a new release of a web app brings the device host it was built with.
- **One for each scope.** The worker looks after `/{app}/{scope}/`, though its file lies in
  `_web/{digest}/`: appd allows that for the scripts of a web app (`service-worker-allowed`). A lock
  the browser keeps sees to it that only one worker has the database.
- **Installing it.** The UI library gives the page a web app manifest and an icon from what the shell is
  configured with (`brand`, `mark`, `accent`), so it can be put on a home screen.
- **What was done with no connection** is signed, sent and run again in the cloud exactly as a
  phone's is (ADRs 24, 75). It is sent when the connection is back while a page is open, or when one is
  opened next. Chrome can also send it with none open, which is not used; elsewhere nothing can.
- **A browser forgets.** Safari deletes everything a site keeps after seven days without a visit, unless
  the site is on the home screen. So the page shows how many changes wait to be sent, and the first time
  one does, the browser is asked to keep what is there.
- **Signing out** deletes what the browser was given for that person, since it may be shared. If something
  they did still waits to be sent, that is sent first, and the rest deleted then. The same holds for the
  app on somebody's own phone, and not for a device the operator enrolled, which is for whoever comes to
  it next.
- **The key** a browser signs with is made by the browser and cannot be taken out of it, not even by the
  page (Ed25519: Chrome 137, Firefox 129, Safari 17).
- **The network** is asked without blocking. Rust waits for it through the browser's own way of pausing
  WebAssembly (JSPI: Chrome 137, Firefox 153, Safari 27). An older browser is as it is today.
  While one request waits another may come in, on a stack of its own. Whatever holds the database
  does not wait for the network: that is checked each time.
- **Every change is on disk before it is answered**, since a browser ends a worker whenever it likes.
  SQLite is held in memory, and the pieces of it that changed (16 KB each) are written in one
  transaction. What only a look left behind is written after it was answered.
- **Components** get the five functions they get everywhere, and no way to the page or the network. What
  is embedded was signed, and is checked before it runs. One that a browser cannot run is left out, as if
  it were not embedded, and the rest goes on.
- **Building it** needs an archive tool that knows WebAssembly (macOS's does not): `zig ar`, declared in
  `mise.toml`.
- **How it is shown to hold:** `acceptance/features/appd/offline/browser.feature`, in a real browser with its
  connection cut.
