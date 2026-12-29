// What goes by where somebody is in something that scrolls: what of many is drawn, and what stays at the edge. The device scrolls without asking
// anybody; what is said here goes along with that, or is there before somebody comes to it.
import { memo, useCallback, useContext, useLayoutEffect, useMemo, useReducer, useRef, useState, type ComponentRef, type ReactNode, type RefObject } from "react";
import { Animated, useWindowDimensions, View, type ViewStyle } from "react-native";
import { Here } from "./blocks.tsx";
import { Rows } from "./rows.ts";
import { useSize } from "./size.ts";

type Views = ComponentRef<typeof View>;
/** Something that scrolls: all that is in it, how much of it is in sight at once, and how far somebody is, in points. */
export class Scrolled {
  room = 0;
  /** How far, as the app knows it: a moment later than the device. */
  far = 0;
  readonly content: RefObject<Views | null> = { current: null };
  /** Goes on or back by so much, unseen: what is before it is longer now, or shorter. `at`: where the list begins that found that out. */
  by?: (more: number, at?: number) => void;
  /** What of it stays at the edge. */
  readonly sticks = new WeakSet<object>();
  private moved = new Set<() => void>();
  private grown = new Set<() => void>();
  constructor(readonly raw: Animated.Value, readonly across: boolean) {}
  /** It is on the screen, until what this returns is called. */
  begins(): () => void { const on = this.raw.addListener(({ value }) => { this.far = value; for (const one of this.moved) one(); }); return () => this.raw.removeListener(on); }
  /** Something in it has another size. */
  grows(): void { for (const one of this.grown) one(); }
  hears(what: "moved" | "grown", tell: () => void): () => void { const all = this[what]; all.add(tell); return () => void all.delete(tell); }
}
/** What scrolls the way somebody reads: the nearest around it, or the screen itself. */
export function useScrolled(across = false): Scrolled | undefined { const { scroll, page } = useContext(Here); return scroll?.across === across ? scroll : across ? undefined : page; }

/** More than these are many. */
export const FEW = 40;

interface Told {
  /** Which each is. */
  names: readonly string[];
  gap: number; across?: boolean; align?: ViewStyle["alignItems"];
  /** Those that are there however far somebody is from them, in their order. */
  stays?: readonly number[];
  /** Which are in sight now, and whether somebody sees the end soon. */
  sees?: (from: number, to: number, end: boolean) => void;
  draw: (at: number) => ReactNode;
}
/** Many, one after the other, of which only those are drawn that somebody sees, or is about to. The room of the others is kept. */
export function Many({ names, gap, across = false, align, stays = [], sees, draw }: Told): ReactNode {
  const by = useScrolled(across), { width, height } = useWindowDimensions(), [rows] = useState(() => new Rows()), begins = useRef<Views>(null), start = useRef(0), [, again] = useReducer((n: number) => n + 1, 0);
  const some = useRef<readonly [number, number]>([0, Math.ceil((across ? width : height) / 48)]), drawing = useRef(true), kept = useRef<number[]>([]);
  // (Whoever is further down has the same ones drawn, wherever in the list these are now.)
  useMemo(() => { const down = by ? by.far - start.current : 0, later = rows.has(names, gap, Math.max(0, rows.at(down))); if (down > 0 && later) some.current = [Math.max(0, some.current[0] + later), Math.max(0, some.current[1] + later)]; }, [rows, names, gap]);

  const looks = (): void => {
    if (!by) return;
    const top = by.far - start.current, end = top + (by.room || (across ? width : height)), now = rows.drawn(top, end, some.current);
    sees?.(rows.at(top), rows.at(end) + 1, rows.begin(rows.count) - end < end - top);
    if (now[0] !== some.current[0] || now[1] !== some.current[1]) { some.current = now; again(); }
  };
  /** Is the room of those that are not drawn as large as it was drawn? */
  const checks = (): void => { if (spaces.some(([from, to], i) => rows.room(from, to) !== kept.current[i])) again(); };
  const places = (): void => { if (by?.content.current) begins.current?.measureLayout(by.content.current, (x, y) => { start.current = across ? x : y; looks(); }); };
  const is = (name: string, long: number): void => {
    const first = rows.at(by ? by.far - start.current : 0), was = rows.begin(first);
    rows.is(name, long);
    if (drawing.current) return;
    const more = rows.begin(first) - was; if (more && by && by.far > start.current) by.by?.(more, start.current);
    checks();
  };

  const latest = useRef({ looks, places, is }), heard = useCallback((name: string, long: number) => latest.current.is(name, long), []);
  const from = Math.min(some.current[0], Math.max(0, names.length - 1)), to = Math.min(some.current[1], names.length), there = [...stays.filter((at) => at < from), ...Array.from({ length: Math.max(0, to - from) }, (_, i) => from + i), ...stays.filter((at) => at >= to)];
  const spaces: [number, number][] = [], all: ReactNode[] = []; let next = 0;
  // (All of it begins with the first there is, a row or the room of some. That room is called by what it comes after, so that it stays the same.)
  const room = (at: number): void => { if (at > next) { all.push(<View key={`after ${next === to && to > from ? "those" : next ? names[next - 1] : ""}`} ref={next ? undefined : begins} style={{ [across ? "width" : "height"]: rows.room(next, at) }} />); spaces.push([next, at]); } };
  for (const at of there) { room(at); next = at + 1; all.push(<Row key={names[at]} its={at ? undefined : begins} across={across} align={align} above={stays.includes(at)} name={names[at]!} is={heard} at={at} draw={draw} />); }
  room(names.length);
  kept.current = spaces.map(([from, to]) => rows.room(from, to)); drawing.current = true;
  useLayoutEffect(() => { drawing.current = false; checks(); places(); });
  latest.current = { looks, places, is };
  useLayoutEffect(() => by?.hears("moved", () => latest.current.looks()), [by]);
  useLayoutEffect(() => by?.hears("grown", () => latest.current.places()), [by]);
  const around = useContext(Here), here = useMemo<Here>(() => ({ ...around, rowed: true }), [around]);
  return <Here.Provider value={here}>{all}</Here.Provider>;
}
/** One of them. (It is looked at again when something about it is another, and not when one more is drawn beside it.) */
const Row = memo(function Row({ its, across, align, above, name, is, at, draw }: { its?: RefObject<Views | null>; across: boolean; align?: ViewStyle["alignItems"]; above: boolean; name: string; is: (name: string, long: number) => void; at: number; draw: Told["draw"] }): ReactNode {
  const own = useRef<Views>(null), ref = its ?? own, laid = useSize(ref, (width, height) => is(name, across ? width : height));
  return <View ref={ref} onLayout={laid} pointerEvents="box-none" style={{ flexDirection: across ? "row" : "column", alignSelf: "stretch", alignItems: align, zIndex: above ? 1 : undefined }}>{draw(at)}</View>;
});

/** It is scrolled with the others until it is at the upper edge, or `top` away from it, and stays there while what it is in is in sight. `deep`: so many
 *  views stand between that and this one. */
export function Sticky({ top, deep, children }: { top: number; deep: number; children: ReactNode }): ReactNode {
  const by = useScrolled(), ref = useRef<Views>(null), [at, setAt] = useState<{ y: number; room: number }>();
  const places = (): void => {
    const content = by?.content.current; let up = ref.current as (Views & { parentNode?: unknown }) | null; if (!content || !up) return;
    for (let n = 0; n <= deep && up; n++) up = up.parentNode as typeof up;
    ref.current!.measureLayout(content, (_x, y, _w, height) => up?.measureLayout(content, (_X, Y, _W, all) => { const room = Math.max(0, Y + all - y - height); setAt((was) => (was?.y === y && was.room === room ? was : { y, room })); }));
  };
  useLayoutEffect(places);
  useLayoutEffect(() => { by?.sticks.add(ref.current!); }, [by]);
  useLayoutEffect(() => by?.hears("grown", places), [by, deep]);
  const goes = by && at?.room ? by.raw.interpolate({ inputRange: [at.y - top, at.y - top + at.room], outputRange: [0, at.room], extrapolate: "clamp" }) : 0;
  return <Animated.View ref={ref} pointerEvents="box-none" style={{ zIndex: 1, transform: [{ translateY: goes }] }}>{children}</Animated.View>;
}
