// All there is of this app in a browser. What is on a screen its components say, in blocks. This page has a place for them, the
// application's name at the top, and a line for what became of a press. It names no screen, and is the same whatever they draw next.
import { App, type Place, type Screen } from "@nimbusxr/appd-web";
import { draw, dress, end, room } from "@nimbusxr/appd-web/blocks";
import { passkey } from "@nimbusxr/appd-web/passkey";
import { agree } from "@nimbusxr/appd-pieces/agree";
import { code } from "@nimbusxr/appd-pieces/code";
import { scanner } from "@nimbusxr/appd-pieces/scanner";
import { scene } from "@nimbusxr/appd-pieces/scene";

const app = new App(), [brand, main, line, how] = ["brand", "screen", "says", "link"].map((id) => document.getElementById(id)!) as [HTMLAnchorElement, HTMLElement, HTMLElement, HTMLElement];
const WORDS: Record<string, string> = { refused: "That could not be done", kept: "Kept on this device until there is a connection", waiting: "One moment…", unreachable: "Could not connect. Try again.", missing: "Nothing is here", read: "Read", unread: "That could not be read", away: "This needs a connection", denied: "Only the owner of this device can do that", unasked: "This page has no way to ask for that here, so nothing was done" };

app.owner = passkey(app);
app.agree = agree({ yes: "I agree", no: "Not now" });

const places = new Map<string, HTMLElement>();
let shown: Screen | undefined, leave = (): void => {}, hides = 0;

/** What is on the screen, each panel in a place of its own. */
function shows({ view }: Screen): void {
  const { panels, state, title } = view;
  document.title = [title, app.view.shell.brand].filter(Boolean).join(" · ");
  for (const [key, at] of places) if (!panels.some((panel) => panel.key === key)) { end(at); at.remove(); places.delete(key); }
  panels.forEach((panel, i) => {
    const at = places.get(panel.key) ?? document.createElement("section"), { media, accent, theme } = app.view.shell;
    places.set(panel.key, at);
    if (main.children[i] !== at) main.insertBefore(at, main.children[i] ?? null);
    draw(at, panel.pieces.flatMap((piece) => piece.blocks ?? []), panel, { pieces: { code, scanner, scene }, media, theme: { accent, ...theme }, go, href: (to) => app.href(to), tell: (why) => app.tell("refused", why) });
  });
  room(main, view);
  if (!panels.length && WORDS[state]) says(WORDS[state]);
}
/** The screen at a place. The one before stays until there is something to see. (Is it this one that opens again, somebody else is here now, and nothing stays.) */
function open(place: Place): void {
  const next = app.screen(place);
  if (next === shown) return void next.load();
  let before = leave;
  const left = (): void => { before(); before = () => {}; };
  const change = (): void => { if (next.view.state === "opening" && shown !== next) return; if (shown !== next) { left(); shown = next; scrollTo(0, 0); } shows(next); };
  const off = next.subscribe(change);
  leave = () => { off(); left(); };
  change();
}
function go(place: Place): void { const to = app.href(place); if (to !== location.pathname) history.pushState(null, "", to); open(app.place()); }
function says(words: string): void { line.textContent = words; line.hidden = false; clearTimeout(hides); hides = window.setTimeout(() => { line.hidden = true; }, 4000); }

let heard = app.view.notice;
app.subscribe(() => {
  const { notice, shell, link } = app.view;
  how.textContent = link.down ? `No connection${link.waiting ? `. Kept here to be sent: ${link.waiting}` : ""}` : link.unapplied ? `Could not be done after all: ${link.unapplied}` : "";
  dress(document.documentElement, { accent: shell.accent, ...shell.theme });
  brand.textContent = shell.brand ?? ""; brand.href = app.href("");
  if (notice !== heard) { heard = notice; const words = notice && (notice.said || WORDS[notice.what]); if (words) says(words); else line.hidden = true; }
});
brand.addEventListener("click", (e) => { e.preventDefault(); go("" as Place); });
app.onGo = go; addEventListener("popstate", () => open(app.place()));
open(app.place());
