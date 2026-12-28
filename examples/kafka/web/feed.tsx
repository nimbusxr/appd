// A table that goes on as far as one scrolls, that new rows come into, and that looks for what one asks for.
import type { Place } from "@nimbusxr/appd-web";
import { useEffect, useId, useRef, useState, useSyncExternalStore, type FormEvent } from "react";
import { useHere, useKept } from "./around.tsx";
import { many, written } from "./look.ts";
import { NoteOf } from "./note.tsx";
import { Ribbon } from "./ribbon.tsx";
import { Growing } from "./rows.ts";
import type { Feed, Filled, Input, Row } from "./said.ts";
import { Icon, Nothing } from "./small.tsx";
import { FactOf, Find, Grid } from "./table.tsx";

/** What is filled in, as a part of an address. */
const asked = (filled: Filled): string => encodeURIComponent(Object.entries(filled).flatMap(([name, is]) => [is].flat().map((one) => `${name}=${one.replace(/[%&/]/g, encodeURIComponent)}`)).join("&")).replace(/%(3D|26|3A|2C)/g, decodeURIComponent);

export function FeedOf({ it }: { it: Feed }) {
  const all = useKept(`feed ${it.label}`, () => new Growing(it)), { spot, shows } = useHere(), still = !!spot.beside, { says, self } = it;
  useSyncExternalStore(all.subscribe, () => all.turn);
  all.heeds(it);
  const { columns } = all;
  useEffect(() => all.comes(), [all, it.columns.map((c) => c.name).join("\n")]);
  // While one looks at it, what comes new is asked for. Whoever reads one of them, or is further down, is told how many there are, and nothing moves.
  const quiet = useRef(still); quiet.current = still;
  useEffect(() => { const timer = it.every ? setInterval(() => { if (!document.hidden) void all.hear(!quiet.current); }, it.every * 1000) : 0; return () => clearInterval(timer); }, [all, it.every]);
  const fill = (name: string, value: string | string[], follows = false) => {
    const { [name]: _, ...rest } = all.filled, filled = value.length ? { ...rest, [name]: value } : rest, said = asked(filled);
    void all.fill(filled, follows);
    if (self) shows((said ? self.to.replace("{asked}", said) : self.to.replace("/{asked}", "")) as Place);
  };
  const top = useRef<(row: Row | undefined) => void>(() => {}), { over } = it;
  const busy = all.asks === "first" || (all.looks && all.asks === "more");
  return <>
    {it.inputs && <div className="bar wrap">{it.inputs.map((i) => (i.options ? <Options key={i.name} it={i} filled={all.filled} live={says.live} follows={all.follows} says={(is, follows) => fill(i.name, is, follows)} /> : <Words key={i.name} it={i} filled={all.filled} says={(is) => fill(i.name, is)} />))}</div>}
    <Chips inputs={it.inputs ?? []} filled={all.filled} says={fill} />
    {over && <Ribbon it={over} all={all} at={columns.findIndex((c) => c.as === "moment")} top={top} goes={(time) => fill(over.fills, over.is + time)} />}
    {all.notes.map((note) => <NoteOf key={note.title} it={note} />)}
    <Grid label={it.label} columns={columns} rows={all.rows} to={it.to} top={top} turn={all.turn} left={all.left} tall={30} beside={it.beside} goesOn={all.goesOn && !all.stopped} upTo={(last) => all.wants(last)} none={all.asks ? null : <Nothing it={all.failed ? { title: all.failed } : all.looks ? it.missed : it.none} />} />
    <p className="end" aria-live="off">
      {all.looks && <b>{many(all.rows.length)} {says.found}</b>}{all.facts.map((f) => <FactOf key={f.label} it={f} />)}
      {busy ? <button type="button" className="b" onClick={() => all.stop()}>{says.stop}</button> : all.goesOn && all.stopped && <button type="button" className="b" onClick={() => all.on()}>{says.on}</button>}
      {all.failed && all.rows.length > 0 && <span className="bad">{all.failed}</span>}
      {all.newer.length > 0 && <><span className="wait">{many(all.newer.length)} {says.newer}</span><button type="button" className="b" onClick={() => all.shows()}>{says.show}</button></>}
    </p>
  </>;
}

/** One of several. */
function Options({ it, filled, live, follows, says }: { it: Input; filled: Filled; live: string; follows: boolean; says: (is: string, follows?: boolean) => void }) {
  // (The first of them is so anyway.)
  const at = String(filled[it.name] ?? it.options![0]!.is), id = useId(), chooses = (is: string) => (is === it.options![0]!.is ? "" : is);
  return <div className="seg" role="group" aria-label={it.label}>{it.options!.flatMap((o) => {
    if (!o.asks) return [<button key={o.is} type="button" aria-pressed={at === o.is && !follows} onClick={() => says(chooses(o.is))}>{o.label}</button>, o.live && <button key="live" type="button" aria-pressed={at === o.is && follows} onClick={() => says(chooses(o.is), true)}>{live}</button>];
    const give = (e: FormEvent<HTMLFormElement>) => { e.preventDefault(); const said = String(new FormData(e.currentTarget).get("is") ?? ""); if (said) says(o.is + (o.asks!.as === "moment" ? +new Date(said) : said.replace(/\D/g, ""))); e.currentTarget.closest<HTMLElement>("[popover]")!.hidePopover(); };
    const here = new Date(Date.now() - new Date().getTimezoneOffset() * 60_000).toISOString().slice(0, 19), chosen = at.startsWith(o.is) ? at.slice(o.is.length) : "";
    return [<button key={o.is} type="button" aria-pressed={!!chosen} popoverTarget={id + o.is} style={{ anchorName: `--${o.is.replace(/\W/g, "")}` } as any}>{o.label}{chosen ? ` ${written(Number(chosen), o.asks.as === "moment" ? "when" : o.asks.as)}` : "…"}</button>,
      <div key={`${o.is}?`} id={id + o.is} popover="auto" className="asks" style={{ positionAnchor: `--${o.is.replace(/\W/g, "")}` } as any}><form onSubmit={give}><label>{o.asks.label}<input className="field" name="is" autoFocus {...(o.asks.as === "moment" ? { type: "datetime-local", step: 1, defaultValue: here } : { inputMode: "numeric" as const })} /></label><button className="b main">{o.asks.label}</button></form></div>];
  })}</div>;
}
/** What is typed in: one after the other, or one that takes the place of the last. */
function Words({ it, filled, says }: { it: Input; filled: Filled; says: (is: string | string[]) => void }) {
  const [text, is] = useState(it.many ? "" : String(filled[it.name] ?? ""));
  return <Find label={it.label} is={text} says={is} done={() => { if (!it.many) return says(text.trim()); if (!text.trim()) return; is(""); says([...new Set([...[filled[it.name] ?? []].flat(), text.trim()])]); }} />;
}
const Chips = ({ inputs, filled, says }: { inputs: Input[]; filled: Filled; says: (name: string, is: string[]) => void }) => {
  const all = inputs.filter((i) => i.many).flatMap((i) => [filled[i.name] ?? []].flat().map((is) => ({ i, is })));
  return all.length ? <div className="bar chips">{all.map(({ i, is }) => <span key={i.name + is} className="chip"><span className="cut">{is}</span><button type="button" aria-label={`${is}: ×`} onClick={() => says(i.name, [filled[i.name] ?? []].flat().filter((one) => one !== is))}><Icon path="M4.500 4.500l7 7M11.500 4.500l-7 7" /></button></span>)}</div> : null;
};
