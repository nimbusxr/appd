// Mission Control in a browser: the same page at every address. What is on it, and where, its appd
// components say; here is what their own pieces look like (../pieces), which @nimbusxr/appd-react knows
// nothing of.
import { Button, components, Go, start, type Draws } from "@nimbusxr/appd-react";
import { useId, useLayoutEffect, useRef, useState, type PointerEvent, type ReactNode } from "react";
import "@nimbusxr/appd-react/style.css";
import "./style.css";

interface Course { points: number[]; aim?: number | null; every: string; after?: string; low?: number; high?: number; alert?: boolean; sample?: boolean }
interface Mark { text: string; tone?: string }

const whole = (n: number) => (Math.abs(n) < 20 && n % 1 ? n.toFixed(1) : n.toFixed(0));
const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;

/** How wide something is on this screen, and again when that changes. */
function useWidth() {
  const box = useRef<HTMLDivElement>(null), [w, is] = useState(0);
  useLayoutEffect(() => {
    const look = () => is(box.current?.clientWidth ?? 0), watch = new ResizeObserver(look);
    look(); watch.observe(box.current!);
    return () => watch.disconnect();
  }, []);
  return [box, w] as const;
}

/** The course of a number, and its aim. Whoever points at it reads any of its points. */
function Plot({ course: { points, aim, every, after = "", low, high, alert, sample }, slipping }: { course: Course; slipping?: boolean }) {
  const [box, w] = useWidth(), id = useId(), [at, point] = useState<number | null>(null);
  const n = points.length - 1, h = 150, p = w < 460 ? 18 : 32, has = aim !== undefined && aim !== null, hot = alert || slipping;
  if (n < 1) return null;
  const all = has ? [...points, aim!] : points, a = low ?? Math.min(...all), z = high ?? Math.max(...all), pad = low === undefined ? (z - a) * .3 || 1 : 0;
  const x = (i: number) => p + (i * (w - 2 * p)) / n, y = (v: number) => h - 28 - ((v - (a - pad)) / (z - (a - pad))) * (h - 52);
  const line = points.map((v, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(""), i = at ?? n, say = (v: number) => whole(v) + after;
  const move = (e: PointerEvent) => point(Math.max(0, Math.min(n, Math.round(((e.clientX - box.current!.getBoundingClientRect().left - p) / (w - 2 * p)) * n))));
  return <div className="plot" ref={box} onPointerMove={move} onPointerDown={move} onPointerLeave={() => point(null)}>
    {w > 0 && <svg role="img" aria-label={`From ${say(points[0])} to ${say(points[n])} in ${plural(n + 1, every)}.${has ? ` The aim is ${whole(aim!)}.` : ""}`}>
      <defs><linearGradient id={id} x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="var(--side)" stopOpacity=".32" /><stop offset="1" stopColor="var(--side)" stopOpacity="0" /></linearGradient></defs>
      <path className="fade" d={`${line}L${x(n)} ${h - 20}L${x(0)} ${h - 20}Z`} fill={`url(#${id})`} />
      {has && <><line x1={x(0)} x2={x(n)} y1={y(aim!)} y2={y(aim!)} stroke="var(--on)" strokeOpacity=".55" strokeDasharray="2 5" /><text x={x(0)} y={y(aim!) - 7}>Aim {whole(aim!)}</text></>}
      <path className="draw" pathLength={1} d={line} fill="none" stroke="var(--side)" strokeWidth="3.5" strokeLinejoin="round" strokeLinecap="round" />
      <circle className="fade" cx={x(i)} cy={y(points[i])} r={hot ? 8 : 6.5} fill={hot ? "var(--alert)" : "var(--side)"} stroke="var(--dot)" strokeWidth="2.5" />
      <text x={x(0)} y={h - 2}>{plural(n + 1, every)} ago{sample ? ", sample data" : ""}</text><text x={x(n)} y={h - 2} textAnchor="end">{i === n ? "Now" : `${plural(n - i, every)} ago: ${say(points[i])}`}</text>
    </svg>}
  </div>;
}

/** The same, small enough for a line of a table. */
function Spark({ course: { points, aim }, slipping }: { course: Course; slipping?: boolean }) {
  if (points.length < 2) return <svg viewBox="0 0 72 26" aria-hidden="true" />;
  const a = Math.min(...points, aim ?? Infinity), z = Math.max(...points, aim ?? -Infinity), y = (v: number) => 23 - ((v - a) / (z - a || 1)) * 20;
  const dots = points.map((v, i) => [2 + (i * 68) / (points.length - 1), y(v)]), [ex, ey] = dots.at(-1)!;
  return <svg viewBox="0 0 72 26" aria-hidden="true"><polyline points={dots.map((q) => q.map((n) => n.toFixed(1)).join()).join(" ")} fill="none" stroke="var(--side)" strokeWidth="2" strokeLinejoin="round" strokeLinecap="round" /><circle cx={ex} cy={ey} r={slipping ? 4 : 3} fill={slipping ? "var(--alert)" : "var(--side)"} /></svg>;
}

const MarkOf = ({ text, tone }: Mark) => <span className={tone ? `state ${tone}` : "plainly"}>{tone === "down" && <i aria-hidden="true">▼</i>}{text}</span>;
const Marks = ({ all, or }: { all?: Mark[]; or?: ReactNode }) => (all?.length ? <span className="marks">{all.map((m) => <MarkOf key={m.text} {...m} />)}</span> : <>{or}</>);
const Perhaps = ({ to, className, children }: { to?: string; className: string; children: ReactNode }) => (to ? <Go to={to} className={className}>{children}</Go> : <div className={className}>{children}</div>);

/** Outcomes side by side: customers' on black, team members' on blue. */
const Outcomes: Draws = ({ it }) => <div className={`outcomes${it[0]?.wide ? " wide" : ""}`}>{it.map((o: any) => {
  const inside = <><p className="big">{o.value}</p><p className="line">{o.line}</p>{o.course?.points && <Plot course={o.course} slipping={o.slipping} />}</>;
  if (!o.rows) return <Perhaps key={o.title} to={o.to} className={`outcome ${o.whose || "neither"}`}><h2>{o.title}</h2>{inside}</Perhaps>;
  return <section key={o.title} className={`outcome ${o.whose || "neither"}`}>
    <h2><Go to={o.to}>{o.title}</Go></h2>{inside}
    <ul>{o.rows.map((r: any) => <li key={r.title}><Go to={r.to} className="line-of"><span className="name">{r.title}</span><Spark course={r.course} slipping={r.slipping} /><span className="value">{r.slipping && <i title="Slipping">▼ </i>}<b className={r.slipping ? "slipping" : ""}>{r.value}</b> <small>{r.unit}</small></span></Go></li>)}</ul>
  </section>;
})}</div>;

const Head: Draws = ({ it }) => <div className="head">{it.over && <p className="over"><MarkOf {...it.over} /></p>}<h1>{it.title}</h1>{it.text && <p>{it.text}</p>}</div>;

const Trials: Draws = ({ it }) => <div className="trials" data-n={it.length % 4 === 0 ? 4 : it.length % 3 === 0 ? 3 : it.length}>{it.map((t: any) =>
  <Perhaps key={t.title} to={t.to} className="trial">{t.mark && <MarkOf {...t.mark} />}<strong>{t.title}</strong><span>{t.text}</span></Perhaps>)}</div>;

/** Many in rows. Whoever looks may narrow it to some. `narrow`: the columns a phone goes without. */
const Ledger: Draws = ({ it }) => {
  const [kind, only] = useState(""), rows = it.rows.filter((r: any) => !kind || r.kind === kind), hides = (i: number) => (it.narrow.includes(i) ? "roomy" : "");
  return <>
    {it.kinds?.length > 2 && <div className="kinds" role="group" aria-label="Show">{it.kinds.map(([k, words]: string[]) => <button key={k} type="button" aria-pressed={k === kind} onClick={() => only(k)}>{words}</button>)}</div>}
    <div className="box"><table className="ledger"><thead><tr><th>{it.columns[0]}</th><th aria-label="State" />{it.columns.slice(1).map((c: string, i: number) => <th key={c} className={hides(i)}>{c}</th>)}</tr></thead>
      <tbody>{rows.map((r: any) => <tr key={r.title} className={r.whose ?? ""}><td><Go to={r.to}>{r.title}</Go><small>{r.team}</small></td><td><Marks all={r.marks} /></td>{r.cells.map((c: any, i: number) => <td key={i} className={hides(i)}>{c?.course ? <Spark {...c} /> : c}</td>)}</tr>)}</tbody></table></div>
  </>;
};

/** What one outcome is for, and what it rests on. */
const Thread: Draws = ({ it }) => <nav className="thread" aria-label="How it hangs together">{it.map((c: any) => {
  const inside = <><b>{c.layer}</b><span>{c.text}</span>{c.more && <small>{c.more}</small>}</>;
  return c.here ? <div key={c.layer} className="here" aria-current="true">{inside}</div> : <Perhaps key={c.layer} to={c.to} className="">{inside}</Perhaps>;
})}</nav>;

const Presses: Draws = ({ it }) => <div className="presses">{it.buttons.length > 0 && <div>{it.buttons.map((b: any) => <Button key={b.label} action={b} />)}</div>}{it.notes.map((n: string) => <p key={n}>{n}</p>)}</div>;

const Boxes: Draws = ({ it, panel }) => <div className={it.length > 1 ? "boxes" : "boxes one"}>{it.map((b: any, i: number) => <div key={i} className="box">
  {b.title && <h2>{b.title}</h2>}{b.text && <p>{b.text}</p>}{!b.rows?.length && b.none && <p className="none">{b.none}</p>}
  {b.rows?.length > 0 && <ul>{b.rows.map((r: any, n: number) => <li key={n}><Perhaps to={r.to} className="row"><span>{r.title}{r.note && <small>{r.note}</small>}</span><span className="end"><Marks all={r.marks} or={r.value} /></span></Perhaps></li>)}</ul>}
  {b.presses && <Presses it={b.presses} panel={panel} piece={b} />}
</div>)}</div>;

const Sides: Draws = ({ it }) => <div className="sides">{it.map((s: any) => <div key={s.title} className={s.whose ?? ""}><h2>{s.title}</h2><p>{s.text}</p></div>)}</div>;

const Needs: Draws = ({ it }) => <div className="box needs">{it.map((n: any, i: number) => <Go key={i} to={n.to}><span>{n.layer}</span><span><strong>{n.title}</strong><small>{n.text}</small></span><MarkOf {...n.mark} /></Go>)}</div>;

/** How many are left at each step of the way, and what the chosen step is like for both sides. */
const Stream: Draws = ({ it }) => {
  const [chosen, choose] = useState<number | null>(null), [box, w] = useWidth(), id = useId(), h = 236, steps = it.steps as any[], n = steps.length, at = chosen ?? it.at;
  const x = (i: number) => ((i + .5) * w) / n, y = (v: number) => h - 50 - (v / 100) * (h - 104);
  const line = steps.reduce((d, s, i) => { if (!i) return `M0 ${y(s.left)}L${x(0)} ${y(s.left)}`; const m = (x(i - 1) + x(i)) / 2; return `${d}C${m} ${y(steps[i - 1].left)} ${m} ${y(s.left)} ${x(i)} ${y(s.left)}`; }, "") + `L${w} ${y(steps[n - 1].left)}`;
  return <div className="stream">
    <div className="way-of" ref={box}>
      {w > 0 && <svg aria-hidden="true"><defs><linearGradient id={id} x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#111" stopOpacity=".16" /><stop offset="1" stopColor="#111" stopOpacity="0" /></linearGradient></defs>
        <path d={`${line}L${w} ${h - 40}L0 ${h - 40}Z`} fill={`url(#${id})`} /><path d={line} fill="none" stroke="#111" strokeWidth="3" />
        {steps.map((s, i) => <g key={s.name} className={i === at ? "" : "off"}><circle cx={x(i)} cy={y(s.left)} r={i === at ? 8 : 5} fill={i === at ? "#111" : "var(--wash)"} stroke="#111" strokeWidth="2.5" /><text x={x(i)} y={y(s.left) - 18}>{s.left}</text></g>)}</svg>}
      <div className="stops" role="group" aria-label="Steps" style={{ gridTemplateColumns: `repeat(${n},minmax(0,1fr))` }}>{steps.map((s, i) => <button key={s.name} type="button" aria-pressed={i === at} aria-label={`${s.name}: ${s.left} of 100`} onClick={() => choose(i)}>{s.name}</button>)}</div>
    </div>
    <div className="both" aria-live="polite"><div><h3>For customers</h3><p>{steps[at].customers}</p></div><div className="team"><h3>For team members</h3><p>{steps[at].team}</p></div></div>
  </div>;
};

start({ components: { ...components, outcomes: Outcomes, head: Head, trials: Trials, ledger: Ledger, thread: Thread, presses: Presses, boxes: Boxes, sides: Sides, needs: Needs, stream: Stream } });
