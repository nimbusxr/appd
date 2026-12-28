# appd in React

What draws the screens of an [appd](https://appd.nimbusxr.us) application on the web: tables, cards, forms, buttons, the way back, and what became of a
press. The components of the application say what is on a screen; no screen and no address is in here.

```ts
import { start } from "@nimbusxr/appd-react";
import "@nimbusxr/appd-react/style.css";

start();
```

That is a whole web app. `start({ components, pieces, icons, words })` puts your own in the place of ours, by name. An app with a design of its own
uses [`@nimbusxr/appd-web`](../../sdk/web/README.md) alone, with any library.
