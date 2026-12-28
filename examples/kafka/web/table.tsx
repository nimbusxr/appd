// A table that may have any number of rows, and draws those in sight. `TableOf` has all its rows, sorts them and finds in them; `FeedOf` (feed.tsx) asks for more.
import { memo, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState, type CSSProperties, type MutableRefObject, type ReactNode } from "react";
import type { Place } from "@nimbusxr/appd-web";
import { Go, useHere, useKept } from "./around.tsx";
import { hears, ofList } from "./keys.ts";
import { isNumber, many, plain, read, when } from "./look.ts";
import { Line as LineOf, Strip } from "./past.tsx";
import { Nothing, Signed } from "./small.tsx";
import type { As, Cell, Column, Fact, Row, Table } from "./said.ts";
import { Added, Mark, useWhose } from "./teams.tsx";

const HEAD = 34, SPARE = 12, STEP = 6;
/** One more line in a row. */
const LINE = 20;

/** How somebody left it: how far down, where each row was so `tall`, and at which row. */
export interface Left { y: number; at: string | null; tall?: number }
interface Sorted { by: string; down: boolean }
/** `order`: where each row is, for as long as nobody sorts them another way. `open`: the rows whose own rows are there. */
interface TableLeft extends Left { sorted: Sorted | null; find: string; kind: string; open: Set<string>; order?: { by: string; at: Map<string, number> } }

export function TableOf({ it }: { it: Table }) {
  const left = useKept<TableLeft>(`table ${it.label}`, () => ({ y: 0, at: null, sorted: it.sorted ?? null, find: "", kind: it.kinds?.[0]?.is ?? "", open: new Set(it.rows.filter((r) => r.open).map((r) => r.id)) })), [turns, again] = useReducer((n: number) => n + 1, 0);
  const change = (more: Partial<TableLeft>) => { Object.assign(left, more); again(); };
  const { sorted, find, kind } = left;
  const all = useMemo(() => inOrder(it.rows, it.columns, left), [it.rows, it.columns, sorted]);
  const chosen = useMemo(() => (kind ? all.filter((r) => r.kinds?.includes(kind)) : all), [all, kind]);
  const holds = useMemo(() => new Set(it.rows.flatMap((r) => r.in ?? [])), [it.rows]), fold = (id: string, open = !left.open.has(id)) => { if (open) left.open.add(id); else left.open.delete(id); again(); };
  const rows = useMemo(() => below(found(chosen, it.columns, find), find ? holds : left.open), [chosen, it.columns, find, holds, turns]);
  return <>
    {(it.find || it.kinds) && <div className="bar wrap">
      {it.find && <Find label={it.find} is={find} says={(find) => change({ find, y: 0 })} />}
      {it.kinds && <div className="seg" role="group" aria-label={it.label}>{it.kinds.map((k) => <button key={k.is} type="button" aria-pressed={k.is === kind} onClick={() => change({ kind: k.is, y: 0 })}>{k.label} <span className="soft">{many(it.rows.reduce((n, r) => n + (r.kinds?.includes(k.is) ? 1 : 0), 0))}</span></button>)}</div>}
    </div>}
    <Grid label={it.label} columns={it.columns} rows={rows} left={left} beside={it.beside} folds={holds.size ? { holds, open: find ? holds : left.open, fold } : undefined} sorted={sorted} order={(by) => change({ sorted: { by, down: sorted?.by === by ? !sorted.down : isNumber(it.columns.find((c) => c.name === by)!.as) } })}
      none={it.none && <Nothing it={it.none} />} />
    {it.foot && <p className="end"><span>{many(rows.length)}{rows.length === chosen.length ? "" : ` / ${many(chosen.length)}`} {rows.length === 1 && it.one ? it.one : it.label.toLowerCase()}</span>{it.foot.map((f) => <FactOf key={f.label} it={f} />)}</p>}
  </>;
}
export const FactOf = ({ it }: { it: Fact }) => <span className="roomy">{it.before ? `${it.label} ${read(it.is, it.as)}` : `${read(it.is, it.as)} ${it.label}`}</span>;

function found(rows: Row[], columns: Column[], find: string): Row[] {
  const words = find.toLowerCase().split(/\s+/).filter(Boolean), within = columns.flatMap((c, i) => (isNumber(c.as) ? [] : [i]));
  if (!words.length) return rows;
  const fits = new Set(rows.filter((r) => { const said = [r.find ?? "", ...within.map((i) => plain(r.cells[i]) ?? "")].join(" ").toLowerCase(); return words.every((w) => said.includes(w)); }).map((r) => r.id));
  // (With one that fits come those that belong to it, and the one it belongs to.)
  const above = new Set(rows.flatMap((r) => (r.in !== undefined && fits.has(r.id) ? r.in : [])));
  return rows.filter((r) => fits.has(r.id) || above.has(r.id) || (r.in !== undefined && fits.has(r.in)));
}
/** As they are sorted; what is not known comes last, whichever way it goes. When they are asked for again with other numbers, each stays where it is until
 *  somebody sorts them: nothing moves away from under a hand. */
function inOrder(rows: Row[], columns: Column[], left: TableLeft): Row[] {
  const { sorted, order } = left, i = columns.findIndex((c) => c.name === sorted?.by), way = sorted?.down ? -1 : 1, by = `${sorted?.by} ${way}`;
  if (i < 0) return rows;
  const was = (r: Row) => order!.at.get(r.id) ?? Number.MAX_SAFE_INTEGER;
  const all = [...rows].sort(order?.by === by ? (a, b) => was(a) - was(b) : (a, b) => { const x = plain(a.cells[i]) ?? null, y = plain(b.cells[i]) ?? null; return x === y ? 0 : x === null ? 1 : y === null ? -1 : (x < y ? -1 : 1) * way; });
  left.order = { by, at: new Map(all.map((r, n) => [r.id, n])) };
  return all;
}
/** What belongs to a row comes below it, while that one is open. */
function below(rows: Row[], open: Set<string>): Row[] {
  const of = new Map<string, Row[]>();
  for (const r of rows) if (r.in !== undefined) { const those = of.get(r.in); if (those) those.push(r); else of.set(r.in, [r]); }
  return of.size ? rows.flatMap((r) => (r.in !== undefined ? [] : [r, ...((open.has(r.id) && of.get(r.id)) || [])])) : rows;
}

const Look = () => <svg className="i" viewBox="0 0 16 16" aria-hidden="true"><path d="M7 11.500a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9ZM10.300 10.300 13.500 13.500" /></svg>;
export function Find({ label, is, says, done }: { label: string; is: string; says: (text: string) => void; done?: () => void }) {
  return <div className="look"><Look />
    <input className="field" type="search" data-find value={is} placeholder={label} aria-label={label} spellCheck={false} autoComplete="off" onChange={(e) => says(e.target.value)} onKeyDown={(e) => { if (e.key === "Escape" && is) { e.preventDefault(); says(""); } if (e.key === "Enter") done?.(); }} /><kbd>/</kbd></div>;
}

interface Grids {
  label: string; columns: Column[]; rows: Row[]; left: Left; tall?: number;
  /** Where a row leads that does not say so. */
  to?: Place;
  /** Another number each time there are other rows in `rows`, where that stays the same list. */
  turn?: number;
  beside?: boolean; sorted?: Sorted | null; order?: (by: string) => void; none?: ReactNode;
  /** Some rows belong to others: to which, which of those are open, and how one opens and shuts one. */
  folds?: { holds: Set<string>; open: Set<string>; fold: (id: string, open?: boolean) => void };
  /** There are more after the last. */
  goesOn?: boolean;
  /** Rows are in sight as far as this one; and from which one on. */
  upTo?: (last: number) => void; top?: MutableRefObject<(row: Row | undefined) => void>;
}
/** Narrower than this, a row has two lines. */
const NARROW = 560;
export function Grid({ label, columns, rows, left, to: way, tall: usual = 36, turn = 0, beside, folds, sorted, order, none, goesOn, upTo, top: first }: Grids) {
  const { app, go, spot } = useHere(), box = useRef<HTMLDivElement>(null), [{ from, to }, sees] = useState({ from: 0, to: 40 }), [{ width, high, pad }, wide] = useState({ width: 0, high: 0, pad: 0 }), whose = useWhose(), [, again] = useReducer((n: number) => n + 1, 0);
  const narrow = width > 0 && width < NARROW, head = narrow ? 0 : HEAD, shown = useColumns(columns, rows, (width || 1200) - 2 * pad, narrow, !!folds, whose);
  const under = shown.filter((c) => c.under).length, more = LINE * (under + shown.filter((c) => c.long).length), tall = narrow ? (under > 0 && shown.length - under === 1 ? 58 - LINE : 58) + more : usual + more, length = rows.length + (goesOn ? 12 : 0);
  // Which one it was left at. (Among a quarter of a million it is looked for only where it is not where it was.)
  const hint = useRef(-1), at = left.at === null ? -1 : rows[hint.current]?.id === left.at ? hint.current : rows.findIndex((r) => r.id === left.at);
  hint.current = at;
  const look = () => {
    const el = box.current; if (!el) return;
    const top = Math.max(0, Math.floor(el.scrollTop / tall) - SPARE), from = top - top % STEP, to = Math.ceil((el.scrollTop + el.clientHeight) / tall / STEP) * STEP + SPARE;
    left.y = el.scrollTop; left.tall = tall;
    sees((was) => (was.from === from && was.to === to ? was : { from, to }));
    upTo?.(to);
    first?.current(rows[Math.min(rows.length - 1, Math.floor(el.scrollTop / tall))]);
  };
  // It is where it was left, before anybody sees it.
  const looks = useRef(look); looks.current = look;
  useLayoutEffect(() => {
    const el = box.current!, measure = () => wide((was) => { const width = el.clientWidth, high = el.clientHeight, pad = parseFloat(getComputedStyle(el).getPropertyValue("--pad")); return was.width === width && was.high === high && was.pad === pad ? was : { width, high, pad }; }), size = new ResizeObserver(() => { measure(); looks.current(); });
    measure(); size.observe(el);
    return () => size.disconnect();
  }, []);
  useLayoutEffect(() => {
    const el = box.current!, was = left.tall ?? tall;
    // Where rows have become taller, the one somebody is at stays where it is, in sight; or else the first in sight.
    if (was !== tall) { const n = at >= 0 && at * was > left.y - was && at * was < left.y + el.clientHeight ? at : Math.floor(left.y / was); left.y = Math.max(0, n * tall - Math.min(n * was - left.y, el.clientHeight - head - tall)); }
    if (Math.abs(el.scrollTop - left.y) > 1) el.scrollTop = left.y;
    look();
  }, [rows, turn, tall]);

  const leads = (row: Row) => row.to ?? (way && app.to(way, row));
  const open = (row: Row) => { left.at = row.id; const to = leads(row); if (folds?.holds.has(row.id)) folds.fold(row.id); else if (to) go(to, { beside }); again(); };
  // What is beside may be something else than one of these, a form that somebody fills in: that stays.
  const place = beside ? spot.beside?.place : undefined, its = !!place && ((at >= 0 && leads(rows[at]!) === place) || rows.slice(from, to).some((row) => leads(row) === place));
  useEffect(() => { ofList.tell(its); return () => ofList.tell(false); }, [its]);
  const moves = {
    move(by: number) {
      if (!rows.length) return;
      const el = box.current!, i = at < 0 ? Math.floor(el.scrollTop / tall) : Math.min(rows.length - 1, Math.max(0, at + by)), y = i * tall, row = rows[i]!, to = leads(row);
      if (y < el.scrollTop) el.scrollTop = y; else if (y + tall + head > el.scrollTop + el.clientHeight) el.scrollTop = y + tall + head - el.clientHeight;
      left.at = row.id; again();
      if (!its || !to || folds?.holds.has(row.id)) return;
      go(to, { beside });
      // Whoever goes from one to the next goes on: that one is asked for before.
      const next = rows[i + by], then = next && leads(next); if (then) app.screen(then);
    },
    fold(open: boolean) {
      const row = rows[at]; if (!folds || !row) return;
      if (folds.holds.has(row.id)) { if (folds.open.has(row.id) !== open) folds.fold(row.id, open); } else if (!open && row.in !== undefined) { left.at = row.in; again(); }
    },
    enter() { if (at >= 0) open(rows[at]!); },
    focus() { box.current?.focus(); },
  };
  const now = useRef(moves); now.current = moves;
  useEffect(() => hears({ move: (by) => now.current.move(by), fold: (open) => now.current.fold(open), enter: () => now.current.enter(), focus: () => now.current.focus() }), []);
  const does = useRef({ open, leads, folds }); does.current = { open, leads, folds };
  const line = useRef((row: Row) => does.current.open(row)).current, ahead = useRef((row: Row) => { const { leads, folds } = does.current, to = leads(row); if (to && !folds?.holds.has(row.id)) app.screen(to); }).current;

  return <div className={`table ${narrow ? "narrow" : ""}`} ref={box} tabIndex={0} role={folds ? "treegrid" : "grid"} aria-label={label} aria-rowcount={goesOn ? -1 : rows.length} onScroll={look} style={{ "--cols": shown.filter((c) => !c.under).map((c) => c.width).join(" "), "--tall": `${tall}px` } as CSSProperties}>
    {!narrow && shown.some((c) => c.lit && !c.under) && <div className="lanes" aria-hidden="true">{shown.map((c, n) => c.lit && !c.under && <i key={c.column.name} style={{ gridColumn: n + 1, height: Math.min(high, HEAD + length * tall) }} />)}</div>}
    <div className={narrow ? "sr" : "th"} role="row">{shown.map(({ column: c, i, lit, under }) => <span key={c.name} role="columnheader" className={under ? "sr" : `${isNumber(c.as) ? "num" : ""} ${lit ? "lit" : ""}`} aria-sort={c.sorts && order ? (sorted?.by === c.name ? (sorted.down ? "descending" : "ascending") : "none") : undefined}>{c.sorts && order ? <button type="button" onClick={() => order(c.name)}>{c.label}{sorted?.by === c.name && <Arrow down={sorted.down} />}</button> : c.as === "past" ? <Reach column={c} rows={rows} i={i} /> : c.label}{c.by && <Mark by={c.by} quiet={narrow || !!under} />}</span>)}</div>
    {length ? <div className="room" style={{ height: length * tall }}><div className="rows" style={{ transform: `translateY(${from * tall}px)` }}>
      {rows.slice(from, to).map((row, n) => <Line key={row.id} row={row} n={from + n} shown={shown} at={row.id === left.at} beside={beside} fold={folds?.holds.has(row.id) ? folds.open.has(row.id) : undefined} open={line} ahead={ahead} />)}
      {to > rows.length && Array.from({ length: Math.min(to, length) - Math.max(from, rows.length) }, (_, i) => <div key={i} className="tr waits" aria-hidden="true">{shown.filter((c) => !c.under).map((c) => <span key={c.column.name}><i /></span>)}</div>)}
    </div></div> : none}
  </div>;
}
const Arrow = ({ down }: { down: boolean }) => <svg className="i" viewBox="0 0 16 16" aria-hidden="true"><path d={down ? "M8 3v10M4.500 9.500 8 13l3.500-3.500" : "M8 13V3M4.500 6.500 8 3l3.500 3.500"} /></svg>;

/** `says`: its heading goes with it, since none is above. `lit`: another team added it, and somebody wants to see that. `under`: on a
 *  line of its own, that many below the first, from that column on. */
interface Shown { column: Column; i: number; width: string; says?: boolean; lit?: boolean; /** What it is called has two lines. */ long?: boolean; under?: { line: number; from: number } }
/** `fold`: others belong to it, and whether they are there. */
interface Lines { row: Row; n: number; shown: Shown[]; at: boolean; beside?: boolean; fold?: boolean; open: (row: Row) => void; ahead: (row: Row) => void }
const Line = memo(function Line({ row, n, shown, at, beside, fold, open, ahead }: Lines) {
  const holds = fold !== undefined, key = shown.find((c) => c.column.as === "code"), known = key && read(row.cells[key.i], "code");
  return <div className={`tr ${holds ? "holds" : row.in !== undefined ? "held" : ""}`} role="row" aria-rowindex={n + 1} aria-selected={at} aria-expanded={fold} aria-level={holds ? 1 : row.in !== undefined ? 2 : undefined} onPointerDown={() => ahead(row)} onClick={() => open(row)}>{shown.map(({ column: c, i, says, lit, under, long: two }) =>
    <span key={c.name} role="gridcell" style={under && { gridRow: under.line + 1, gridColumn: `${under.from} / -1` }} className={`${isNumber(c.as) ? "num " : ""}${lit ? "lit " : ""}${under ? "under " : ""}${two ? "long " : ""}${c.as}`} title={long(row.cells[i], c.as)}>{holds && c.as === "name" && <svg className="i fold" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.500 10.500 8 6 12.500" /></svg>}{lit && under && <Added />}{says && read(row.cells[i], c.as) && <small>{c.label} </small>}{c.as === "past" ? <Was cell={row.cells[i]} column={c} /> : <Said cell={row.cells[i]} as={c.as} to={c.as === "name" ? row.to : undefined} beside={beside && !holds} known={known} />}</span>)}</div>;
});
function Was({ cell, column: { step = 0 } }: { cell: Cell | undefined; column: Column }) {
  const { past, most } = cell && typeof cell === "object" ? cell : {};
  return !past ? null : most === undefined ? <LineOf past={past} step={step} /> : <Strip past={past} step={step} most={most} />;
}
/** All of a text that may be cut, for whoever points at it. */
const long = (cell: Cell | undefined, as: As): string | undefined => { const text = as === "data" || isNumber(as) ? "" : read(cell, as); return text.length > 24 ? text : undefined; };
/** From when to when it goes. */
const Reach = ({ column: c, rows, i }: { column: Column; rows: Row[]; i: number }) => {
  const cell = rows[0]?.cells[i], many = (cell && typeof cell === "object" && cell.past?.length) || 0;
  return <span className="reach">{c.wide && <span>{when(Date.now() - many * (c.step ?? 0))}</span>}<span>{c.label}</span>{c.wide && <span>{when(Date.now())}</span>}</span>;
};

/** What is in a cell. */
export function Said({ cell, as, to, beside, known }: { cell: Cell | undefined; as: As; to?: Place; beside?: boolean; known?: string }) {
  const text = read(cell, as), about = cell && typeof cell === "object" ? cell : null, quiet = about && about.is === null ? "quiet" : "", leads = about?.to ?? to;
  const inside = about?.before ? <><s>{about.before}</s>{text}</> : as === "data" ? <Data text={text} known={known} /> : text, sign = about?.sign && <Signed sign={about.sign} says={about.says} />, before = as !== "name" && as !== "data";
  return <>{before && sign}{leads ? <Go to={leads} beside={beside} tabIndex={-1}>{inside}</Go> : about ? <span className={about.tone ?? quiet}>{inside}</span> : inside}{!before && sign}</>;
}

/** What a long name without a space in it, made up for nobody to read, is known by: how it begins and how it ends. (Where a text is cut nobody knows how it ends.) */
const knownBy = (said: string): string => { const cut = said.startsWith('"') && !/^".*"$/s.test(said), is = said.replace(/^"|"$/g, ""); return is.length < 21 || /\s/.test(is) ? is : `${is.slice(0, 9)}…${cut ? "" : is.slice(-4)}`; };
/** The first things in a piece of JSON, one after the other: its own fields, and then what is inside them, without the one that the row says already (`known`). Other text as it is. */
const Data = memo(function Data({ text, known }: { text: string; known?: string }) {
  if (!/^\s*[[{]/.test(text)) return <>{text}</>;
  const own: ReactNode[] = [], inside: ReactNode[] = [], parts = /"((?:[^"\\]|\\.)*)"\s*:\s*("(?:[^"\\]|\\.)*"?|[^,{}[\]"]+|[{[])|"(?:[^"\\]|\\.)*"?|[{}[\]]/g;
  for (let m, deep = 0; (m = parts.exec(text)); ) {
    const [all, name, is] = m, begins = is ?? all;
    if (begins === "{" || begins === "[") deep++;
    else if (all === "}" || all === "]") deep--;
    else if (is !== undefined && (!known || is !== `"${known}"`)) (deep === 1 ? own : inside).push(<s key={m.index}>{name}</s>, <u key={`v${m.index}`}>{knownBy(is)}</u>);
  }
  return <>{own.length + inside.length ? [...own, ...inside].slice(0, 28) : text}</>;
});

const pen = document.createElement("canvas").getContext("2d")!;
/** How wide a heading is once the table is sorted by it, with its arrow; and with the name of a team, where that is shown. */
function heading(c: Column, lit: boolean): number {
  pen.font = `600 12.5px ${getComputedStyle(document.body).fontFamily}`;
  return Math.ceil(pen.measureText(c.label).width) + (c.sorts ? 18 : 2) + (lit ? Math.ceil(pen.measureText(`${c.by!.team} ${c.by!.release?.version ?? ""}`).width) + 48 : 0);
}
/** How many letters wide a text is: capitals take more room than others. */
const letters = (text: string): number => text.length + 0.3 * (text.match(/[A-Z]/g)?.length ?? 0);
/** How wide a letter is: where all are equally wide, in a name, in other text, and in a number, which is never cut. (Measured: nineteen of twenty texts are not wider.) */
const letter = (as: As): number => (as === "code" || as === "id" || as === "moment" || as === "data" ? 7.5 : as === "name" ? 7.7 : as === "text" ? 7.6 : 8.3);
/** So many letters of a text are shown before it is cut; more of the one that matters most. */
const most = (c: Column): number => (c.rank === 1 ? 56 : 34);
/** Which columns there is room for, those that matter most first, and how wide each is: as wide as what is written in it, and what was over time, or is a text
 *  of any length, or a name, takes what is left. A long text may be cut, but never one with a sign: that says how something is. A column only becomes wider,
 *  whatever comes into it. What another team added has the room that nobody else needs, or else a line of its own. */
function useColumns(columns: Column[], rows: Row[], width: number, narrow: boolean, folds: boolean, whose: ReturnType<typeof useWhose>): Shown[] {
  const widest = useRef<{ of?: Column[]; rows?: Row[]; first?: Row; seen: number; chars: number[]; signs: boolean[] }>({ seen: 0, chars: [], signs: [] });
  if (widest.current.of !== columns) widest.current = { of: columns, seen: 0, chars: columns.map(() => 0), signs: [] };
  const now = widest.current;
  if (now.rows !== rows || rows.length < now.seen || now.first !== rows[0]) { now.seen = 0; now.rows = rows; now.first = rows[0]; }
  // (The first of them, and then one here and there, say enough of all.)
  for (let n = now.seen; n < rows.length; n += n < 200 ? 1 : 97) columns.forEach((c, i) => { const cell = rows[n]!.cells[i], sign = !!cell && typeof cell === "object" && !!cell.sign; now.chars[i] = Math.max(now.chars[i]!, letters(read(cell, c.as)) + (sign ? 3 : 0)); now.signs[i] ||= sign; });
  now.seen = rows.length;
  const key = now.chars.join();
  return useMemo(() => {
    const all = columns.map((column, i) => { const lit = whose(column.by).on, head = heading(column, lit); return { column, i, lit, head, wide: Math.max(head, Math.round(Math.min(now.chars[i]!, most(column)) * letter(column.as))) }; }), gap = 20;
    const own = all.filter((c) => !c.column.by && (!c.column.some || now.chars[c.i])), added = all.filter((c) => c.column.by), below = (c: (typeof all)[number], n: number, from: number): Shown => ({ ...c, width: "", under: { line: n + 1, from } });
    if (narrow) {
      // Two lines: what matters most, and beside it what comes next; below them the two after that. A text of any length, and what was over time, has the whole second line; or one of its own, where two others come before it. Where the first two are too long for one line, each has its own, and so has the third.
      const chars = (c: (typeof all)[number]): number => now.chars[c.i]! * letter(c.column.as);
      const [a, b, c, d] = own.filter((c) => c.column.as !== "past").sort((a, b) => a.column.rank - b.column.rank), past = own.find((c) => c.column.wide), third = !past && d?.column.as === "data", apart = !past && !!b && a!.column.as !== "data" && !isNumber(b.column.as) && chars(a!) + Math.min(chars(b), width * 0.55) + 14 > width, four = apart ? [a] : a?.column.as === "data" ? [c, b, a] : past ? [a, b, past] : third ? [a, b, c] : [a, b, c, d];
      return [...four.flatMap((one, n) => (one ? { ...one, width: "", says: n > 0 && isNumber(one.column.as), long: n === 0 && one.column.as === "name" && now.chars[one.i]! * letter(one.column.as) > width - 80 } : [])), ...(apart ? [b, c, ...added] : third ? [d, ...added] : added).flatMap((c, n) => (c ? { ...below(c, n + (apart ? 0 : 1), 1), says: isNumber(c.column.as) } : []))];
    }
    const least = ({ column: { as, rank, wide: takes }, wide, head, i }: (typeof all)[number]) => (as === "data" ? 240 : as === "past" ? (takes ? 260 : 150) : as === "name" ? Math.min(wide + (folds ? 20 : 0), 260) : rank === 1 ? Math.min(wide, 340) : (as === "text" || as === "code") && !now.signs[i] ? Math.min(wide, Math.max(head, 140)) : wide);
    let room = width + gap, full = false;
    const kept = new Set([...own].sort((a, b) => a.column.rank - b.column.rank).filter((c, n) => { full ||= n > 0 && room < least(c) + gap; if (!full) room -= least(c) + gap; return !full; }));
    // (Letters of a text are less wide on average than was reckoned with. The name of the team is reckoned with in any case, so that nothing moves when somebody wants to see it.)
    for (const c of added) { const needs = Math.max(heading(c.column, true), c.wide * 0.85) + gap; if (room >= needs) { room -= needs; kept.add(c); } }
    // What takes the room that is left: a text of any length or what was over time; or else a name; or else what is cut.
    const which = ([(c) => c.column.as === "data" || !!c.column.wide, (c) => c.column.as === "name", (c) => now.chars[c.i]! > most(c.column)] as ((c: (typeof all)[number]) => boolean)[]).find((is) => [...kept].some(is));
    const there = all.filter((c) => kept.has(c)), before = (c: (typeof all)[number]) => Math.max(1, there.filter((one) => one.i < c.i).length);
    return [...there.map((c) => ({ ...c, width: which?.(c) ? `minmax(${least(c)}px,1fr)` : c.column.as === "past" ? "150px" : `minmax(${least(c)}px,${c.wide + (c.column.as === "name" ? 26 : 0)}px)` })), ...added.filter((c) => !kept.has(c)).map((c, n) => below(c, n, before(c)))];
  }, [columns, key, now.signs.join(), width, narrow, folds, whose]);
}
