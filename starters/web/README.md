# Pieces for the web

What the building blocks of an [appd](https://appd.nimbusxr.us) application cannot say, each a file of its own that an app imports if it wants it. They need no
library.

```ts
import { draw } from "@nimbusxr/appd-web/blocks";
import { scanner } from "@nimbusxr/appd-pieces/scanner";

draw(element, blocks, panel, { pieces: { scanner }, href, go });
```

| | |
|---|---|
| `scanner` | The camera, and a reader for codes |
| `code` | Holds a text up as a QR code, whose squares `qr` works out |
| `scene` | Things in three dimensions that one turns and presses |
| `agree` | The question before a device signs something for somebody |

[Pieces](../../sdk/pieces.md) says what each is given, and how to write your own.
