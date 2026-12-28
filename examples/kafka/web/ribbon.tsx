// How many there were when, above a list of them: one sees where in time the list is and where what was found is, and goes somewhere else by pressing.
import { memo, useEffect, useMemo, useReducer, useRef, type MutableRefObject, type PointerEvent } from "react";
import { useKept } from "./around.tsx";
import { many, plain, when } from "./look.ts";
import { tips } from "./past.tsx";
import type { Growing } from "./rows.ts";
import type { Counted, Over, Row } from "./said.ts";

const HIGH = 40;
/** `at`: which cell of a row has its time. `top`: is told which row is the first in sight. `goes`: to a time. */
export function Ribbon({ it, all, at, top, goes }: { it: Over; all: Growing; at: number; top: MutableRefObject<(row: Row | undefined) => void>; goes: (time: number) => void }) {
  const kept = useKept<{ it: Counted | null; span: number }>("counted", () => ({ it: null, span: it.span })), [, again] = useReducer((n: number) => n + 1, 0), pin = useRef<SVGRectElement>(null), { it: counted, span } = kept, ask = useRef(it.ask); ask.current = it.ask;
  useEffect(() => {
    let here = true;
    const asks = async () => { const r = await ask.current.press({ span }); if (here && r.what === "done") { kept.it = r.answer; again(); } };
    void asks();
    const timer = setInterval(() => { if (!document.hidden) void asks(); }, 60_000);
    return () => { here = false; clearInterval(timer); };
  }, [kept, span]);
  const many_ = counted?.counts.length ?? 144, slice = (time: number) => (counted ? (time - counted.from) / counted.step : -1);
  const time = (row: Row | undefined) => { const is = plain(row?.cells[at]); return typeof is === "number" ? is : null; };
  top.current = (row) => { const is = time(row), x = is === null ? -1 : slice(is); pin.current?.setAttribute("x", String(x < 0 ? -9 : Math.min(many_ - 0.34, x))); };
  // Where what was found is.
  const found = useMemo(() => {
    if (!all.looks || !counted) return null;
    const there: number[] = [];
    for (const row of all.rows) { const is = time(row), i = is === null ? -1 : Math.floor(slice(is)); if (i >= 0 && i < many_) there[i] = (there[i] ?? 0) + 1; }
    return there;
  }, [all.turn, counted]);
  const under = (e: PointerEvent<SVGSVGElement> | React.MouseEvent<SVGSVGElement>) => { const box = e.currentTarget.getBoundingClientRect(); return Math.min(many_ - 1, Math.max(0, Math.floor(((e.clientX - box.left) / box.width) * many_))); };
  return <div className="ribbon">
    <svg viewBox={`0 0 ${many_} ${HIGH}`} preserveAspectRatio="none" role="img" aria-label={it.label} onPointerMove={(e) => { if (counted) { const i = under(e); tips.at(e.clientX, e.currentTarget.getBoundingClientRect().top, `${when(counted.from + i * counted.step)}   ${many(counted.counts[i]!)}`); } }} onPointerLeave={() => tips.away()} onClick={(e) => { if (counted) { tips.away(); goes(Math.round(counted.from + under(e) * counted.step)); } }}>
      <rect className="reach" width={many_} height={HIGH} />
      {counted && <Bars of={counted.counts} className={found ? "zero soft" : "zero"} />}
      {found && <Bars of={found} className="found" />}
      <rect ref={pin} className="pin" x="-9" width=".34" height={HIGH} />
    </svg>
    <p><span>{counted ? when(counted.from) : ""}</span><span role="group" aria-label={it.label}>{it.spans.map((s) => <button key={s.is} type="button" aria-pressed={s.is === span} onClick={() => { kept.span = s.is; again(); }}>{s.label}</button>)}</span><span>{counted ? when(counted.from + counted.counts.length * counted.step) : ""}</span></p>
  </div>;
}
/** A line for each, and one that can be seen wherever there is anything at all. */
const Bars = memo(function Bars({ of, className }: { of: number[]; className: string }) {
  const most = Math.max(1, ...of.filter(Boolean));
  return <path className={className} d={Array.from(of, (n, i) => (n ? `M${i + 0.12} ${HIGH}V${(HIGH - Math.max(2, (n / most) * (HIGH - 3))).toFixed(1)}h.76V${HIGH}Z` : "")).join("")} />;
});
