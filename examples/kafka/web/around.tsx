// What everything here is drawn in: the application, where the page is in it, and what is kept of a screen that somebody comes back to.
import type { App, Place, ScreenView } from "@nimbusxr/appd-web";
import type { Again } from "./said.ts";
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, useSyncExternalStore, type MouseEvent, type ReactNode } from "react";

/** One time somebody was somewhere. Coming back to it by the browser's way back is the same one; going there anew is another. `shows`: its address by now, where
 *  what somebody did there is a part of it. */
export interface Visit { n: number; place: Place; shows?: Place }
/** Where the page is: a screen, and perhaps another one beside it. The address is the one beside. `opened`: the screen was there alone before, one step back. */
interface Spot { main: Visit; beside: Visit | null; opened?: boolean }

export interface Around {
  app: App;
  spot: Spot;
  /** Somewhere else. `beside`: next to what is there, in the place of what was next to it before. */
  go(to: Place, how?: { beside?: boolean }): void;
  /** What is beside goes. */
  shut(): void;
  /** What is shown belongs beside this place. */
  joins(to: Place): void;
  /** The address of what is there says more now: whoever gets it as a link sees the same. */
  shows(to: Place): void;
}
const Here = createContext<Around | null>(null);
export const useHere = (): Around => useContext(Here)!;

/** What somebody had done on the screens they were at lately. (What was on them, the SDK keeps.) */
const notes = new Map<number, Map<string, unknown>>(), KEPT = 40;
const Mine = createContext<number>(0);
/** Something that is still so when somebody comes back to this screen. */
export function useKept<T>(name: string, first: () => T): T {
  const n = useContext(Mine), mine = notes.get(n) ?? new Map<string, unknown>();
  notes.set(n, mine);
  if (!mine.has(name)) mine.set(name, first());
  return mine.get(name) as T;
}
export const Of = ({ visit, children }: { visit: Visit; children: ReactNode }) => <Mine.Provider value={visit.n}>{children}</Mine.Provider>;

/** The screen of a visit, as it is now. */
function useScreen(visit: Visit): ScreenView {
  const { app } = useHere(), screen = useMemo(() => app.screen(visit.place), [app, visit.place]);
  const view = useSyncExternalStore(screen.subscribe, () => screen.view), every = useMemo(() => Math.min(...view.panels.flatMap((p) => p.pieces.flatMap((it) => (it.again as Again)?.every ?? []))), [view]);
  useEffect(() => {
    if (!Number.isFinite(every)) return;
    const timer = setInterval(() => { if (!document.hidden) void screen.load(true); }, every * 1000);
    return () => clearInterval(timer);
  }, [screen, every]);
  return view;
}
/** The same, and as long as it is not there, the one before: nothing blinks on the way from one to the next. */
export function useHeld(visit: Visit): { visit: Visit; view: ScreenView; waits: boolean } {
  const view = useScreen(visit), waits = view.state === "opening", last = useRef({ visit, view });
  if (!waits || last.current.visit.n === visit.n) last.current = { visit, view };
  return { ...last.current, waits };
}

const next = (): number => { const n = Number(sessionStorage.getItem("visits") ?? 0) + 1; sessionStorage.setItem("visits", String(n)); for (const old of notes.keys()) if (old < n - KEPT) notes.delete(old); return n; };
/** Where the page is, its address says, and the browser's history where it was. */
export function Everywhere({ app, children }: { app: App; children: ReactNode }) {
  // (Of what somebody did before the page was loaded again, there is what the address says of it.)
  const was = ({ main, beside, ...more }: Spot): Spot => ({ ...more, beside, main: notes.has(main.n) ? main : { ...main, place: main.shows ?? main.place } }), here = (state: Spot | null): Spot => (state ? was(state) : { main: { n: next(), place: app.place() }, beside: null });
  const [spot, is] = useState<Spot>(() => here(history.state)), now = useRef(spot);
  const at = useCallback((to: Spot, way: "pushState" | "replaceState") => { const last = to.beside ?? to.main; now.current = to; history[way](to, "", app.href(last.shows ?? last.place)); is(to); }, [app]);
  useEffect(() => {
    if (!history.state) history.replaceState(now.current, "");
    const moved = (e: PopStateEvent) => { now.current = here(e.state); is(now.current); };
    addEventListener("popstate", moved);
    return () => removeEventListener("popstate", moved);
  }, [app]);
  const around = useMemo<Around>(() => ({
    app, spot,
    go(to, how) {
      const { main, beside, opened = true } = now.current, there = { n: next(), place: to };
      if (!how?.beside) return at({ main: there, beside: null }, "pushState");
      // (From one to the next beside is no step anybody wants to go back.)
      if (beside?.place !== to) at({ main, beside: there, opened: beside ? opened : true }, beside ? "replaceState" : "pushState");
    },
    shut() { const { main, beside, opened } = now.current; if (beside && opened) history.back(); else if (beside) at({ main, beside: null }, "replaceState"); },
    joins(to) { const { main, beside } = now.current; if (!beside) at({ main: { n: next(), place: to }, beside: main, opened: false }, "replaceState"); },
    shows(to) { const { main, ...more } = now.current; at({ ...more, main: { ...main, shows: to } }, "replaceState"); },
  }), [app, spot, at]);
  app.onGo = around.go;
  return <Here.Provider value={around}>{children}</Here.Provider>;
}

/** Somewhere to go: a link like any other, followed without the page being fetched again. */
export function Go({ to, beside, children, ...more }: { to: Place; beside?: boolean; children?: ReactNode; className?: string; [more: string]: any }) {
  const { app, go } = useHere();
  const follow = (e: MouseEvent) => { if (e.metaKey || e.ctrlKey || e.shiftKey || e.button) return; e.preventDefault(); e.stopPropagation(); go(to, { beside }); };
  return <a href={app.href(to)} onClick={follow} {...more}>{children}</a>;
}
