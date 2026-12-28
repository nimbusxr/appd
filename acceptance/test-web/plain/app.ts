// A page with a place for what components draw in building blocks, and a line for what became of a press. It has pieces of its own: `scene`, `code`,
// and `lamp`, which says beside the place, for as long as it is at work, that it burns. It asks whether somebody agrees to what their device is to
// sign, also as `bare-web` (`web.bare.json`), which carries nothing that could.
// The place is called what the application is called, and has its colour.
import { App, type Place } from "@nimbusxr/appd-web";
import { draw, end, type PieceView } from "@nimbusxr/appd-web/blocks";
import { agree } from "@nimbusxr/appd-pieces/agree";
import { code } from "@nimbusxr/appd-pieces/code";
import { scene } from "@nimbusxr/appd-pieces/scene";

const app = new App(), main = document.querySelector("main")!, line = document.querySelector("p")!, places = new Map<string, HTMLElement>();
const go = (place: Place): void => { history.pushState(null, "", app.href(place)); open(app.place()); };
let leave = (): void => {};
const lamp: PieceView = () => {
  const light = main.appendChild(document.createElement("p"));
  light.textContent = "The lamp burns";
  return () => light.remove();
};

function open(place: Place): void {
  const screen = app.screen(place);
  const shows = (): void => {
    const { panels, title } = screen.view;
    document.title = title ?? "";
    for (const [key, at] of places) if (!panels.some((panel) => panel.key === key)) { end(at); at.remove(); places.delete(key); }
    for (const panel of panels) {
      const at = places.get(panel.key) ?? main.appendChild(document.createElement("section"));
      places.set(panel.key, at);
      draw(at, panel.pieces.flatMap((piece) => piece.blocks ?? []), panel, { pieces: { code, scene, lamp }, go, href: (to) => app.href(to), tell: (why) => app.tell("refused", why) });
    }
  };
  leave(); leave = screen.subscribe(shows); shows();
}
app.subscribe(() => {
  const { shell, notice } = app.view;
  line.textContent = notice?.said ?? "";
  main.title = shell.brand ?? ""; main.style.setProperty("--accent", shell.accent ?? "");
});
app.agree = agree({ yes: "I agree", no: "Not now" });
app.onGo = go; addEventListener("popstate", () => open(app.place()));
open(app.place());
