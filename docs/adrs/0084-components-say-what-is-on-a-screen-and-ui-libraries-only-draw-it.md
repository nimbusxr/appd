# ADR 84: Components say what is on a screen, and UI libraries only draw it

Status: accepted, changes ADRs 17 and 72; what people type is a view's, and no longer an SDK's, since ADR 117

**In the context of** screens that many teams build together, drawn in a browser, on iOS and on Android,
**facing** that the web page's script and styles were packed inside a component, and that the SDK a
component is written with had a fixed list of what can be on a screen, prices and store maps among it,
**we decided for** three separate things: appd components, which control the addresses, the screens and
what a button does, and send JSON; UI libraries (React, SwiftUI, Jetpack Compose), which draw and
nothing else; and an SDK for each platform that connects the two and draws nothing
**and neglected** screens or routes in front-end code (two places would say what an application is),
generated or copied starter code, a list of UI pieces in appd, and UI packed in appd components,
**to achieve** that an application can look the way its builders want, on every platform, while a
component released at run time still puts its screens everywhere,
**accepting** that a piece nobody draws is left out, so an application has to agree with itself on
which pieces there are,
**because** which screens exist changes with every release of a component, and how a table looks does not.

## Detail

- **What an SDK for screens knows** (`sdk/web`, `sdk/swift`, `sdk/android`): what is at an address, an action
  (sent as the person, once), a way to somewhere, a value they typed, what is kept until there is a
  connection, what is asked while something is shown. It has no words: a UI library says "Could not
  connect", the SDK says `unreachable`.
- **What a component's SDK knows** (`appd::screens` in Rust, `sdk/go/screens` in Go, `appd.screens` in
  Kotlin): declaring a screen, a panel, a way in and a tool, and what a person can do. A piece is
  an object with one key that says what it is. Which there are is in no SDK.
- **The pieces these examples use** are a library of their own (`starters/pieces`), and Hartwell adds a price
  and a floor plan to them (`examples/omnichannel/pieces`). All three UI libraries draw them; an app
  gives its own drawing for a piece, new or not, by its name.
- **The shell** (`framework/defaults/shell`) keeps the routing and answers JSON only. A panel whose component
  failed says `failed`, and an address where nothing is says so with a 404: the words are the
  library's. It says which screens are its `home` and the one for what a device was shown
  (`shown`), so that no front end has a screen's name in it.
- **The web app is files**, released next to the components. They are an artifact like any other, with a
  version and a digest, signed when components have to be. A composition names it beside the component whose
  addresses it is for: `web: hartwell-web@1.0.0`. It is the same for every address, and has no
  screens and no routes in it.
- **appd hands the files out**: the page to a browser that asks for one of those addresses, the
  others at `/{app}/{scope}/_web/{digest}/{name}`, which never change and are kept for a year.
  A node that holds the component, and that browsers come to, holds its web files too, and hands them out
  with no connection. (A phone's app and a browser are not sent any: ADR 83.)
  One may have another host do it, and leave `web` out.
- **What this lets in.** A page's script runs at the application's own address, as whoever is at the page.
  No component can put one there: web files are named in the composition only, and with trusted keys
  only a signer who is trusted for that name is taken. Whoever writes the composition decides
  whose script it is.
- **Not split by share of people** (ADR 16): one version of the web files is out at a time.
