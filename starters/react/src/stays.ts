// What somebody looks at stays where it is on the glass when a panel comes late, or goes: the page is scrolled by as much, by the rule
// that every starter has (`@nimbusxr/appd-web/stays`). Said here is what only a page in a window has: two columns that stand beside each other or under each other,
// things that stick to its edge, and a browser that goes back by itself where a page gets shorter.
import type { Panel, Screen } from "@nimbusxr/appd-web";
import { stays, type Stands } from "@nimbusxr/appd-web/stays";
import { Component } from "react";

/** Where the panels stand, in pixels from the beginning of the page: over its columns, in the main one, in the side one, and under both. `beside`: the columns stand
 *  beside each other. `tall`: how tall the main one is, and `both` how tall the two of them are. */
export interface Places { over: Stands; main: Stands; side: Stands; under: Stands; beside: boolean; tall: number; both: number }

/** By how much the page is to be scrolled, where so much of it is in view (`room`) from `top` on. */
export function goes(was: Places, now: Places, top: number, room: number): number {
  const all = (...of: Stands[]): Stands => new Map(of.flatMap((one) => [...one])), sees = (of: Stands) => [...of.values()].some(([from, to]) => to > top && from < top + room);
  // (The window is wider now, or the second column has just come: all that is still where it was is what is over the columns, and in the main one.)
  if (was.beside !== now.beside) return stays(all(was.over, was.main), all(now.over, now.main), top, room);
  if (!now.beside) return stays(all(was.over, was.main, was.side, was.under), all(now.over, now.main, now.side, now.under), top, room);
  // Beside each other, somebody reads the main one if it is in view. What comes in the side one scrolls nothing then, nor by what it pushes down under both.
  // (The side one is all that is in view only where it is the longer one, and that one does not stick to the edge of the window.)
  if (!sees(was.main) && !sees(was.over) && !sees(was.under)) return stays(was.side, now.side, top, room);
  const own = sees(was.main) && was.tall === now.tall ? now.both - was.both : 0;
  return stays(all(was.over, was.main, was.under), all(now.over, now.main, new Map([...now.under].map(([name, [from, to]]) => [name, [from - own, to - own]]))), top, room);
}

const drawn = (slot: string): HTMLElement[] => [...document.querySelectorAll<HTMLElement>(`#${slot} > .panel`)];
/** Where they stand now. Asked for only when a panel came or went. */
function places(): Places {
  const [main, side] = ["main", "side"].map((id) => document.getElementById(id)!) as [HTMLElement, HTMLElement], both = main.parentElement!;
  const beside = main.offsetWidth > 0 && side.offsetWidth > 0 && (side.offsetLeft >= main.offsetLeft + main.offsetWidth || main.offsetLeft >= side.offsetLeft + side.offsetWidth);
  // (As it is laid out, and not as it is drawn: a panel that has just come still moves.)
  const down = (it: Element | null): number => (it instanceof HTMLElement ? it.offsetTop + down(it.offsetParent) : 0);
  const of = (...slots: string[]): Stands => new Map(slots.flatMap((id) => drawn(id).map((it) => { const from = down(it); return [it.dataset.key!, [from, from + it.offsetHeight]] as const; })));
  return { over: of("announce", "hero"), main: of("main"), side: of("side"), under: of("wide", "foot"), beside, tall: main.offsetHeight, both: both.offsetHeight };
}

/** What somebody reads in something that begins above what is in view: the first in it that begins further down than that, or goes on in view. What sticks to
 *  the edge, or lies over the page, is not it: that stays where it is on the glass, wherever the page goes. (A browser passes those over too.) */
function read(of: Element, edge: number): Element | undefined {
  for (const it of of.children) {
    const { top, bottom } = it.getBoundingClientRect();
    if (bottom > edge && bottom > top && !/^(sticky|fixed)$/.test(getComputedStyle(it).position)) return top >= edge ? it : read(it, edge) ?? it;
  }
  return undefined;
}
/** How far down it is in its panel. */
const within = (it: Element): number => it.getBoundingClientRect().top - it.closest(".panel")!.getBoundingClientRect().top;

/** What there was before the page changed. `edge`: so much of the window its head covers. `reads`: what somebody reads in the panel that lies under that, and how far down in it. */
interface Before { was: Places; top: number; edge: number; reads?: { it: Element; at: number } }
const names = (panels: readonly Panel[]): string => JSON.stringify(panels.map((it) => it.key));
/** Whether it is left to us to keep in place what somebody looks at. */
const leaves = (us: boolean): void => { document.documentElement.style.overflowAnchor = us ? "none" : ""; };
/** Where panels come or go, the page is scrolled by the rule above. Whatever grows by itself, a row at the top of a list or a picture that is there at last, a browser makes up
 *  for: it is told to keep out of the one layout that is ours, or both would do it. (So a row that comes together with a panel is ours too.) It draws nothing, and stands after all that the page has. */
export class Stays extends Component<{ screen: Screen; panels: readonly Panel[] }, object, Before | null> {
  getSnapshotBeforeUpdate({ screen, panels }: this["props"]): Before | null {
    // (Another screen begins where the browser says.)
    if (panels === this.props.panels || screen !== this.props.screen || names(panels) === names(this.props.panels)) return null;
    const edge = Math.max(0, document.querySelector(".top")?.getBoundingClientRect().bottom ?? 0), was = places();
    // (Where the columns stand beside each other somebody reads the main one, if it is in view.)
    const under = ["announce", "hero", "main", "wide", "foot", "side"].flatMap(drawn).find((it) => { const { top, bottom } = it.getBoundingClientRect(); return top < edge && bottom > edge; }), it = under && read(under, edge);
    leaves(true);
    return { was, top: scrollY, edge, reads: it && { it, at: within(it) } };
  }
  componentDidUpdate(_: this["props"], __: object, before: Before | null): void {
    if (!before) return;
    // (By now the browser has gone back where the page is shorter: so it is scrolled from where somebody was.)
    const { was, top, edge, reads } = before, by = top > 0 ? goes(was, places(), top + edge, innerHeight - edge) + (reads?.it.isConnected ? within(reads.it) - reads.at : 0) : 0;
    if (Math.abs(by) >= 1) scrollTo({ top: top + by, behavior: "instant" });
    // (The page is laid out, for it was asked where everything is. What grows from here on is the browser's again.)
    leaves(false);
  }
  render() { return null; }
}
