// What a number was over time, the newest last: a line of its own height, or, to compare many, a strip that is the stronger the more there was.
// Where nobody looked, nothing is drawn but where it would be.
import { memo, type PointerEvent } from "react";
import { many, when } from "./look.ts";

type Past = (number | null)[];
interface Drawn { past: Past; step: number }

/** What is under the pointer, in words. There is one of it, and it moves without anything being drawn again. */
let tip: HTMLElement | null = null;
export const tips = {
  at(x: number, top: number, text: string): void {
    tip ??= document.body.appendChild(Object.assign(document.createElement("div"), { className: "reads" }));
    tip.textContent = text; tip.hidden = false;
    Object.assign(tip.style, { left: `${Math.min(innerWidth - 70, Math.max(70, x))}px`, top: `${top - 32}px` });
  },
  away(): void { if (tip) tip.hidden = true; },
};
const reads = ({ past, step }: Drawn) => ({
  onPointerMove(e: PointerEvent<SVGSVGElement>) {
    const box = e.currentTarget.getBoundingClientRect(), i = Math.min(past.length - 1, Math.max(0, Math.floor(((e.clientX - box.left) / box.width) * past.length))), n = past[i];
    tips.at(e.clientX, box.top, `${when(Date.now() - (past.length - 1 - i) * step)}   ${n === null || n === undefined ? "–" : many(n)}`);
  },
  onPointerLeave: () => tips.away(),
});

/** Pieces of it that are drawn alike, one after the other. */
function runs<T>(past: Past, like: (n: number | null) => T): { from: number; to: number; is: T }[] {
  const all: { from: number; to: number; is: T }[] = [];
  past.forEach((n, i) => { const is = like(n), last = all.at(-1); if (last?.is === is) last.to = i + 1; else all.push({ from: i, to: i + 1, is }); });
  return all;
}

const STRONG = [0.42, 0.18, 0.36, 0.56, 0.78, 1];
/** `most`: what the strongest stands for. */
export const Strip = memo(function Strip({ past, step, most }: Drawn & { most: number }) {
  const level = (n: number | null) => (n === null ? null : most > 0 ? Math.min(5, Math.ceil(Math.sqrt(n / most) * 5 - 0.35)) : 0);
  return <svg className="strip" viewBox={`0 0 ${past.length} 18`} preserveAspectRatio="none" aria-hidden="true" {...reads({ past, step })}>
    <rect className="reach" width={past.length} height="18" />
    {runs(past, level).map(({ from, to, is }) => (is === null ? <rect key={from} className="none" x={from} width={to - from} y="8.500" height="1" /> : <rect key={from} className={is ? "some" : "zero"} x={from} width={to - from + 0.02} height="18" fillOpacity={STRONG[is]} />))}
  </svg>;
});

export const Line = memo(function Line({ past, step }: Drawn) {
  const most = Math.max(1, ...past.map((n) => n ?? 0)), x = (i: number) => +((i / (past.length - 1)) * 100).toFixed(2), y = (n: number) => +(20.5 - (n / most) * 18).toFixed(1);
  return <svg className="spark" viewBox="0 0 100 22" preserveAspectRatio="none" aria-hidden="true" {...reads({ past, step })}>
    <rect className="reach" width="100" height="22" />
    {runs(past, (n) => n === null).map(({ from, to, is }) => {
      if (is) return <path key={from} className="none" d={`M${x(from)} 20.500H${x(to - 1)}`} />;
      // (One look alone is a point: it gets the width of a step before it.)
      const begins = to - from > 1 ? x(from) : +Math.max(0, x(from) - 100 / past.length).toFixed(2), line = `M${begins} ${y(past[from]!)}` + past.slice(from, to).map((n, i) => `L${x(from + i)} ${y(n!)}`).join("");
      return <g key={from}><path className="area" d={`${line}L${x(to - 1)} 22L${begins} 22Z`} /><path className="line" d={line} /></g>;
    })}
  </svg>;
});
