// What somebody can have done, with what is to be filled in for it. What it would come to is there before anybody does it, and is asked for anew when something that it rests on is filled in.
import type { Action, Outcome } from "@nimbusxr/appd-web";
import { useEffect, useId, useReducer, useRef, type FormEvent } from "react";
import { useKept } from "./around.tsx";
import { inLines } from "./json.ts";
import { PieceOf } from "./pieces.tsx";
import type { Field, Form, Would } from "./said.ts";
import { Signed } from "./small.tsx";

/** What is typed is asked about once it stays for so many milliseconds. */
const STAYS = 220;
type Filled = Record<string, string>;
const empty = (it: Form): Filled => Object.fromEntries(it.inputs.map((i) => [i.name, i.as === "data" ? laidOut(i.is ?? "") : i.is ?? ""]));
/** JSON in lines, and any other text as it is. */
const laidOut = (text: string): string => (/^\s*[[{]/.test(text) ? inLines(text).map((l) => "  ".repeat(l.deep) + l.parts.map((p) => p.text).join("")).join("\n") : text);
/** What a button takes of it. (A sentence that nobody wrote is none. What is no number is sent as it was typed: whoever made the button says what is wrong with it.) */
const of = (it: Form, action: Action, filled: Filled): Record<string, unknown> => Object.fromEntries(it.inputs.filter((i) => action.asks.includes(i.name)).map((i) => {
  const said = filled[i.name] ?? "", counts = i.as === "number" || i.as === "moment", typed = said.trim();
  return [i.name, i.long && i.as !== "data" && !typed ? null : !counts ? said : !typed ? null : Number.isFinite(Number(typed)) ? Number(typed) : typed];
}));

export function FormOf({ it }: { it: Form }) {
  // `told`: what was filled in when `would` was said.
  const mine = useKept<{ filled: Filled; told: Filled; would?: Would; came?: Outcome }>(`form ${it.name}`, () => { const filled = empty(it); return { filled, told: filled }; });
  const [, again] = useReducer((n: number) => n + 1, 0), asking = useRef({ n: 0, waits: false }).current, now = useRef(it); now.current = it;
  const would = mine.would ?? it.would, { filled, came } = mine, waits = asking.waits, sending = it.does.some((a) => a.sending), rests = (i: Field) => !!it.tries?.asks.includes(i.name);
  const asks = () => {
    const n = ++asking.n, late = () => n !== asking.n;
    asking.waits = true;
    setTimeout(async () => {
      const tries = now.current.tries, { filled } = mine; if (late() || !tries) return;
      const r = await tries.press(of(now.current, tries, filled)); if (late()) return;
      asking.waits = false; mine.told = filled;
      // (What is filled in wrong is said beside it, and the button waits.)
      if (r.what === "done") mine.would = r.answer; else { mine.came = r; mine.would = { ...it.would, pieces: [], idle: true }; }
      again();
    }, STAYS);
  };
  // Whoever left before it was said, and comes back, is told now. (What was asked for by somebody who left is not waited for.)
  useEffect(() => { if (mine.told !== mine.filled) { asks(); again(); } return () => { asking.n++; }; }, []);
  const fill = (i: Field, is: string) => {
    const stays = mine.told === mine.filled && !rests(i);
    mine.filled = { ...mine.filled, [i.name]: is }; mine.came = undefined;
    if (stays) mine.told = mine.filled; else if (rests(i)) asks();
    again();
  };
  const press = async (action: Action | undefined) => {
    if (!action || sending || waits) return;
    mine.came = await action.press(of(it, action, mine.filled));
    // (Done, it is not there for a second time when somebody comes back.)
    if (mine.came.what === "done") { mine.filled = mine.told = empty(it); mine.would = undefined; }
    again();
  };
  const inputs = it.inputs.filter((i) => !i.when || i.when.is.includes(filled[i.when.input] ?? "")), ready = inputs.every((i) => !i.match || filled[i.name]!.trim() === i.match) && !would.idle, [first, ...others] = it.does;
  const field = (i: Field) => <FieldOf key={i.name} it={i} is={filled[i.name] ?? ""} says={(is) => fill(i, is)} signs={inputs.some((one) => one.secret)} wrong={came?.fields?.[i.name]} />, named = Object.values(came?.fields ?? {}).some(Boolean) && Object.keys(came!.fields!).every((name) => inputs.some((i) => i.name === name));
  return <form className="form" onSubmit={(e: FormEvent) => { e.preventDefault(); if (ready && would.button) void press(first); }}>
    {inputs.filter(rests).map(field)}
    <div className="would" aria-busy={waits} aria-live="polite">{would.pieces.map((piece, i) => <PieceOf key={i} piece={piece} />)}</div>
    {inputs.filter((i) => !rests(i) && (would.button || others.length)).map(field)}
    {came && came.what !== "done" && !named && <p className="wrong" role="alert"><Signed sign="broken" />{came.said ?? "Nobody answered, so nobody knows whether it was done."}</p>}
    <div className="row">
      {would.button && first && <button className={would.quiet ? "b" : `b main ${would.lose ? "lose" : ""}`} disabled={!ready || waits} aria-busy={first.sending}>{would.button}</button>}
      {others.map((action) => <button key={action.label} type="button" className="b" aria-busy={action.sending} onClick={() => void press(action)}>{action.label}</button>)}
    </div>
  </form>;
}
/** Whether options fit beside each other on a phone: so many letters do, with the room around each. */
const fit = (options: { label: string }[]): boolean => options.reduce((n, o) => n + o.label.length + 4, 0) <= 44;
/** A time as the browser's own input takes it: as the clocks are here, without a zone. */
const local = (t: number): string => new Date(t - new Date(t).getTimezoneOffset() * 60_000).toISOString().slice(0, 19);
/** `signs`: somebody signs in with this, and what looks after their passwords may fill it in. */
function FieldOf({ it, is, says, signs, wrong }: { it: Field; is: string; says: (is: string) => void; signs: boolean; wrong?: string }) {
  const id = useId(), more = { id, name: it.name, value: is, spellCheck: false, autoComplete: it.secret ? "current-password" : signs ? "username" : "off", "aria-invalid": !!wrong || undefined, "aria-describedby": it.says || wrong ? `${id}?` : undefined };
  return <div className="asked"><label htmlFor={id}>{it.label}</label>
    {it.options && !fit(it.options) ? <select {...more} className="field" onChange={(e) => says(e.target.value)}>{it.options.map((o) => <option key={o.is} value={o.is}>{o.label}</option>)}</select>
      : it.options ? <div className="seg" role="group" aria-label={it.label}>{it.options.map((o) => <button key={o.is} type="button" aria-pressed={o.is === is} onClick={() => says(o.is)}>{o.label}</button>)}</div>
      : it.long ? <textarea {...more} className={it.as === "data" ? "field mono" : "field"} rows={it.as === "data" ? 14 : 2} onChange={(e) => says(e.target.value)} />
      : it.as === "moment" ? <input {...more} value={is && local(Number(is))} className="field" type="datetime-local" step={1} onChange={(e) => says(e.target.value ? String(+new Date(e.target.value)) : "")} />
      : <input {...more} className={`field ${it.as === "code" ? "mono" : ""}`} type={it.secret ? "password" : "text"} inputMode={it.as === "number" ? "numeric" : undefined} placeholder={it.match} onChange={(e) => says(e.target.value)} />}
    {(wrong || it.says) && <small id={`${id}?`} className={wrong ? "bad" : ""}>{wrong ?? it.says}</small>}
  </div>;
}
