# The SDK for the web

For a page that shows the screens which components make, with any UI library. The SDK asks for the screens and sends what is
pressed. It draws nothing: what is on the page, the texts in the fields and the way back are the app's. This is a whole app, in React:

```tsx
import { App, type Action, type Screen } from "@nimbusxr/appd-web";
import { useEffect, useState, useSyncExternalStore, type FormEvent } from "react";
import { createRoot } from "react-dom/client";

const app = new App();

// The browser's history is the way back.
function Page() {
  const [place, go] = useState(() => app.place());
  useEffect(() => {
    const moved = () => go(app.place());
    // A component may lead somewhere, after something was done.
    app.onGo = (to) => { history.pushState(null, "", app.href(to)); moved(); };
    addEventListener("popstate", moved);
    return () => removeEventListener("popstate", moved);
  }, []);
  return <ScreenOf screen={app.screen(place)} />;
}

function ScreenOf({ screen }: { screen: Screen }) {
  const { title, panels } = useSyncExternalStore(screen.subscribe, () => screen.view);
  return <main>
    <h1>{title}</h1>
    {panels.map((panel) => panel.pieces.map((piece, i) => {
      const key = `${panel.key} ${i}`;
      // Two pieces that components send. What this app does not know it leaves out.
      if (piece.text) return <p key={key}>{piece.text}</p>;
      if (piece.lend) return <LendForm key={key} book={piece.lend.title} lend={piece.lend.action} />;
      return null;
    }))}
  </main>;
}

function LendForm({ book, lend }: { book: string; lend: Action }) {
  const [reader, type] = useState("");
  async function send(e: FormEvent) {
    e.preventDefault();
    const { what } = await lend.press({ reader });
    if (what === "done") type("");
  }
  return <form onSubmit={send}>
    <h2>{book}</h2>
    <input aria-label="Who takes it?" value={reader} onChange={(e) => type(e.target.value)} />
    {lend.outcome?.fields?.reader && <p role="alert">{lend.outcome.fields.reader}</p>}
    <button disabled={lend.sending}>{lend.label}</button>
  </form>;
}

createRoot(document.getElementById("app")!).render(<Page />);
```

**A button knows how it is doing.** `sending` is true from the press until there is an outcome. `press` ends with it, and it stays at the button as
`outcome` until the next press: `done`, `refused` (with the component's words, and which field is wrong), `kept` (no connection: it is sent later, and
`await change.settled` says what came of it) or `unreachable` (nobody knows; pressed again it is still that one change). What was
pressed is done in the order it was pressed in, for the whole page. Pressed twice in a row it is done once; small, large and small again ends with small.
The first press goes out at once. What is pressed before its answer is there goes out together, in the next request.

**A list that goes on** is a button that only looks. The component says `"method": "GET"`; what is handed over goes into the address (with `"QUERY"` into the body, where it is long or private), and the answer is in the outcome. Its `looks` is true: leave what was typed for it where it is. It
waits for no other press, and nothing on the page is asked for again after it. `to` says once where the rows lead, and each fills in what it leaves open:

```tsx
// { "books": { "first": […], "more": { "label": "More", "method": "GET", "path": "/books", "body": { "after": { "$value": "after" } } }, "to": "book/{id}" } }
const { what, answer } = await books.more.press({ after: last.id });
<a href={app.href(app.to(books.to, book))}>{book.title}</a>
```

To ask by itself, whenever another button is there, an effect goes by `press`, which stays the same function while a press does the same. The button itself is another object each
time something comes of it, and an effect that goes by that asks for ever:

```tsx
const { press } = books.more;
useEffect(() => { void press(); }, [press]);
```

Where one answer leads to different kinds of places, the panel says a way for each (`"ways": { "book": { "to": "book/{id}" }, "reader": { "to": "reader/{id}" } }`), and each row which of them it is.

**A screen is asked for, and hears of changes, while somebody has subscribed to it.** `app.screen(place)` is the same object for the same place. Whoever goes back finds what it had, at
once: the last forty are kept, and none for somebody who signs in or out. Nothing in `view` changes in place: what is another object has changed, and what is the same has not.
When `app.view.who` is another number, somebody else is here: the screens are empty until their own come, and what the page keeps by itself of whoever was there is the page's to drop.
Whoever signs in or out in one tab does so in all that show the same shell.
What changes outside of appd nobody tells: `screen.load(true)` asks once more, and says nothing if it cannot.

**A place** is a part of the page's address. What somebody looks for is best a part of it too, as a parameter of the screen that its component lets them leave out: then the link shows
the same to somebody else. A query (`?…`) is the page's own, and `app.place()` passes over it.

**Types.** A piece is JSON, and `press` takes any object, or a `FormData`. A type that is made from a schema, or written by hand, fits as it is.
`Action<{ reader: string }>` lets the compiler look at what is handed over.

**No connection.** With `"offline": true` in the app's `web.json` the browser runs the application's components itself (`worker/`, ADR 83). Nothing in the code above is
different then.

**Blocks** (a trial). A component may draw a screen itself, out of rows, texts, pictures and shapes ([what there is](../schemas/blocks.schema.json)): its panel has one
piece `{ "blocks": [ … ] }`. `blocks/` makes the page's own elements of them, without any library, and brings them up to date in place: a field that somebody types into stays that field.

```ts
import { draw, end } from "@nimbusxr/appd-web/blocks";
// Again each time the panel is another. `pieces` draws the pieces of the app's own that stand among the blocks.
draw(element, piece.blocks, panel, { href: (to) => app.href(to), go, pieces: { scanner } });
```

**A piece of the app's own** is a function `(at, piece)` that draws into an element: what blocks cannot say, a camera or a map. `piece.says` is what the component tells it, and it is called again when that is something else, or when something else stands under the name in `says.name`.
`piece.happened("found", { code })` puts these values on the screen and does what the component said for that (`"on": { "found": … }`); `piece.draw(at, blocks)` draws blocks inside it; `piece.value` and `piece.put` are the
values on the screen; after `piece.cannot()` the block's `fallback` is there instead, until the screen is opened again. What it returns is called when it is gone. The app says at its start which pieces it has, and an app without one draws the `fallback`.

A list in it may go on (`scroll.more`): `draw` asks for the next part as somebody comes near its end, and again for the parts that are in sight when something changed. Whoever draws such a list themselves says so with
`panel.more()` and `panel.sees(keys)`.

Whose a screen is says how much room there is around its panels (`view.gap`, `view.padding`), and a panel whether it goes to the edge all the same (`panel.edge`). `room(main, view)` does both, where `main` has an element for each panel.

A panel may come, or go, while somebody reads the screen. `stays(was, now, top, room)` (`@nimbusxr/appd-web/stays`) says by how much to scroll the page so that what is under it stays where it was, for somebody may be about to press a button there. It is told where each
panel stood and stands, and asks the page nothing. `starters/react` does all of that by itself.

What somebody chose or typed on a screen the panel knows, for whatever draws: `panel.put(name, value)`, `panel.given(name)`, and `panel.heeds(changed)` to hear of it.

**The device's owner.** A button may want them asked first (`"owner": "To lend this book"`). How that is done the app says: `app.owner = passkey(app)` (`@nimbusxr/appd-web/passkey`), or a function of its own that answers `"yes"`,
`"no"` or `"none"`. Until there is one, and without a yes, nothing is sent; a notice says which (`denied`, `unasked`). It protects whose device lies open, and proves nothing to the component.
`passkey` makes a key the first time, which stands among the person's passwords. Browsers do it for an address with a name only, `localhost` or one with HTTPS.

**What a device signs.** A button may have a `sign`: then the person's own device signs the request, for another one to do in their name, and nothing is sent. The person is asked first, in the sentence that the
component says, and how is the app's to say: `app.agree = agree({ yes: "I agree", no: "Not now" })` (`@nimbusxr/appd-pieces/agree`), or a function of its own that answers `true` or `false`. While it asks, nothing that a component draws
comes to lie over it (`panel.asked()`). What was signed stands on the screen under the name that the component gave it, until its time is over: `panel.given` has it, and no request takes it along. What another device handed over, in whatever
way it came, goes to `app.read(text)`. `sdk/pieces.md` has all of it. A page that carries nothing of the application cannot sign, and the refusal says so.

**Somebody goes to an address outside.** A button may have a `visit`: to pay, to sign a paper, to let something else of theirs be used. Where the component knows the address they leave at once; where only its answer has it, the press is
sent first, and then they leave. Either way it is sent when they are back, with what they came back with, before anything else is asked for. The page is gone meanwhile and is opened anew where they had pressed: `app.place()` says that place, and the button
there is `sending` until it is over. There is nothing for a page to do, but to make its `App` before it goes by its address. Where they went back instead the outcome is `refused`, with `why` `"visit"`. They come back to where the application begins (`app.href(app.home)`, with its host): that
is the address to register, where whoever sends them back wants to know it beforehand. What runs no page hands in a way of its own (`visits` of its `Device`).

**What a browser has of somebody**, and what takes it away. To leave is to sign out, or that somebody else signs in; to close the page is not.

| What | Where | Until when | Shown by |
|---|---|---|---|
| The screens, and what was pressed | The page | They leave | `test/who.test.mjs` |
| Who is signed in: the session as it is | Local storage, `appd:…:session` | They leave | `test/who.test.mjs` |
| What they sent and had no answer to, with all that was typed | Local storage, `appd:…:unanswered` | It is answered, or they leave. After 12 hours it is not used any more, and goes when the next is written | `test/who.test.mjs` |
| What they had pressed before they went to an address outside, with all that was typed | Session storage of that tab, `appd:left` | They are back, or the tab is closed. After an hour it is not used any more | `test/visit.test.mjs` |
| Copies of records, and what they may do. Only with `"offline": true` | IndexedDB, `appd /…/ pieces` | They leave. If something they did waits to be sent, once it is sent: until then all of it stays, and nobody is shown it | `device.feature` and `whose.feature` in `acceptance/features/appd/offline`, `store.rs` in `framework/edge/src` |
| Titles and addresses of the pages they were on | The browser's history | The browser's own: nothing here takes them away | Tried in Chromium |
| Answers to what the page asked, their screens among them | Nowhere: each says `no-store` | A component may say for how long one may be kept (`page`). That one the browser keeps | `pages.feature` in `acceptance/features/appd/web` |
| Earlier versions of all that was in IndexedDB | The files of the browser on the disk | The browser tidies up, in its own time | Tried in Chromium |

All of this is as safe as the browser's own files are: whether a computer's backup has them is for whoever set that up, and no page can say that it is not to.

What belongs to nobody stays: the web app's files, and the key by which appd knows this browser.
The number of a passkey stays too (`passkey`, above). It is for the device's owner, whoever is signed in, and says nobody's name.

**Where there is no browser.** All that the SDK asks of a browser is in `src/browser.ts`. Whatever else runs JavaScript hands in a device of its own (`src/device.ts`), and all of the above holds:

```ts
const app = new App({
  address: () => "https://library.example/library/main/desk",   // where the application is, and where somebody begins
  get: (name) => store.get(name), set: (name, value) => store.set(name, value),   // for the next time; who is signed in is among it
  seen: () => inView, online: () => connected, random: (bytes) => fillWithRandom(bytes),
});
```

It needs `fetch`, `WebSocket`, `AbortController` and `setTimeout` beside that. `app.place(address)` reads a link of the application, wherever it was opened.

**A starter** that draws tables, forms and the like, and does all of the above, is [`@nimbusxr/appd-react`](../../starters/README.md).

**Tests**: `node --test sdk/web/test/*.test.mjs` (in `mise run test`). `test/browser.mjs` stands in for the browser and for appd;
`test/elsewhere.test.mjs` has no browser at all, and fails where anything asks for one.
