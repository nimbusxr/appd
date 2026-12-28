// A text as a code that a camera reads (a QR code). An app that wants one says so where it draws: `pieces: { code }`. A component says:
//
//   { "piece": { "name": "code", "says": { "text": { "$value": "code" }, "below": <block> } }, "label": "For the other device to read" }
//
// It is as wide as the block's `style` says, or as its place, and as high as it is wide; `below` stands under it. While there is no text nothing is drawn, neither the one nor the other. A text that is more
// than such a code can hold (4,296 letters of the kind that go close together, or 2,953 bytes) cannot be drawn: then it is the `fallback`.
//
// How something gets from one device to the other is no more than this to the application: another piece under the same name may send it in its own way.
import type { PieceView } from "@nimbusxr/appd-web/blocks";
import { qr } from "./qr.ts";

/** The white around it that a camera needs, in squares. */
const EDGE = 4;

export const code: PieceView = (at, piece) => {
  const text = String(piece.says?.text ?? ""), { below } = piece.says ?? {}, rows = text ? qr(text, true) : [], under = at.lastElementChild as HTMLElement | null;
  const gone = (): void => { if (at.childElementCount) piece.draw(at.lastElementChild as HTMLElement, []); at.replaceChildren(); };
  if (!rows.length) { gone(); if (text) piece.cannot(); return gone; }
  const n = rows.length + 2 * EDGE, svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"), path = document.createElementNS(svg.namespaceURI, "path");
  // Dark on white, whatever the colours around it are: half of the readers know no other.
  svg.setAttribute("viewBox", `0 0 ${n} ${n}`); svg.setAttribute("aria-hidden", "true"); svg.setAttribute("shape-rendering", "crispEdges");
  svg.style.cssText = "display:block;width:100%;aspect-ratio:1;background:#fff;border-radius:12px";
  // What is dark side by side is one piece of the drawing.
  path.setAttribute("d", rows.map((row, y) => [...row.matchAll(/1+/g)].map((run) => `M${run.index + EDGE} ${y + EDGE}h${run[0].length}v1h-${run[0].length}z`).join("")).join("")); path.setAttribute("fill", "#000");
  svg.append(path);
  if (under) at.firstElementChild!.replaceWith(svg); else at.append(svg, document.createElement("div"));
  (at.lastElementChild as HTMLElement).style.marginTop = below ? "10px" : "";
  piece.draw(at.lastElementChild as HTMLElement, below ? [below] : []);
  return gone;
};
