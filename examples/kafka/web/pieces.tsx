// The pieces, each as it is drawn. What is in them is written down in said.ts.
import type { Panel, Piece } from "@nimbusxr/appd-web";
import { Component, memo, useEffect, useId, useMemo, useReducer, useRef, type ComponentType, type CSSProperties, type ReactNode } from "react";
import { Go, useHere, useKept } from "./around.tsx";
import { differ, type Told } from "./differ.ts";
import { FeedOf } from "./feed.tsx";
import { FormOf } from "./form.tsx";
import { NoteOf, Ways } from "./note.tsx";
import { inLines, type Line } from "./json.ts";
import { many } from "./look.ts";
import type { Code, Fact, Head, Later, Note, Pairs, Pieces, Tab, Trouble, Turns } from "./said.ts";
import { Copy, Icon, Signed } from "./small.tsx";
import { Said, TableOf } from "./table.tsx";
import { Theirs, useTheirs } from "./teams.tsx";

const HeadOf = ({ it }: { it: Head }) => <div className="head"><div>
  <h1 className={it.mono ? "mono" : ""}>{it.title}</h1>
  {it.state && <p className={it.state.tone ?? ""}>{it.state.sign && <Signed sign={it.state.sign} />}{it.state.text}</p>}
  {it.text && <p className="soft">{it.text}</p>}
  {it.facts && <dl className="facts">{it.facts.map((f) => <div key={f.label}><dd><Said cell={f.is} as={f.as} /></dd><dt>{f.label}</dt></div>)}</dl>}
</div>{it.more && <More it={it.more} />}</div>;
/** What can be done with something, behind one button: what loses something for good stands apart. */
function More({ it }: { it: NonNullable<Head["more"]> }) {
  const id = useId(), anchor = `--${id.replace(/\W/g, "")}`, ways = it.ways.filter((w) => w.to);
  if (ways.length < 2) return ways.map((w) => <Go key={w.label} to={w.to} beside={w.beside} className="b">{w.label}</Go>);
  return <><button type="button" className="b" popoverTarget={id} style={{ anchorName: anchor } as CSSProperties}>{it.label}<Icon path="M4.500 6.500 8 10l3.500-3.500" /></button>
    <div id={id} popover="auto" className="asks menu" style={{ positionAnchor: anchor } as CSSProperties} onClick={(e) => e.currentTarget.hidePopover()}>{ways.map((w, i) => <Go key={w.label} to={w.to} beside={w.beside} className={w.loses ? (ways[i - 1]?.loses ? "bad" : "bad apart") : ""}>{w.label}</Go>)}</div></>;
}
const FiguresOf = ({ it }: { it: Fact[] }) => <dl className="figures">{it.map((f) => <div key={f.label}><dd><Said cell={f.is} as={f.as} /></dd><dt>{f.label}</dt></div>)}</dl>;
const TurnsOf = ({ it }: { it: Turns }) => <table className="turns"><thead><tr><th>{it.label}</th><th>{it.was}</th><th>{it.is}</th></tr></thead><tbody>{it.of.map((t) => <tr key={t.label}><td>{t.label}</td><td className="soft"><Said cell={t.was} as={t.as} /></td><td><b><Said cell={t.is} as={t.as} /></b></td></tr>)}</tbody></table>;
const TabsOf = ({ it }: { it: Tab[] }) => <nav className="tabs">{it.filter((t) => t.to).map((t) => <Go key={t.label} to={t.to} aria-current={t.here ? "page" : undefined}>{t.label}{t.count != null && <span className="soft"> {many(t.count)}</span>}</Go>)}</nav>;
const TroubleOf = ({ it }: { it: Trouble }) => <div className="state" role="alert">{it.sign && <Signed sign={it.sign} />}<h2>{it.title}</h2>{it.text && <p>{it.text}</p>}<Ways all={it.ways} /></div>;
/** Whoever only passes by has nothing looked up: that is, after so many milliseconds. */
const STAYS = 120;
function LaterOf({ it }: { it: Later }) {
  const { app } = useHere(), found = useKept<{ it?: Note }>(`later ${it.until.title} ${it.until.text}`, () => ({})), [, again] = useReducer((n: number) => n + 1, 0);
  // (An action is another object once it was pressed: to go by that would be to ask for ever.)
  const now = useRef(it); now.current = it;
  useEffect(() => {
    if (found.it) return;
    let here = true;
    const timer = setTimeout(async () => {
      const { ask, until, to } = now.current, r = await ask.press();
      if (!here || (r.what !== "done" && r.what !== "refused")) return;
      const note: Note = r.answer ?? { title: until.title, text: r.said };
      found.it = { ...note, ways: note.ways?.map((w) => (w.to || !to ? w : { ...w, to: app.to(to, r.answer) })) }; again();
    }, STAYS);
    return () => { here = false; clearTimeout(timer); };
  }, [found, app]);
  return <div aria-busy={!found.it} aria-live="polite"><NoteOf it={found.it ?? it.until} /></div>;
}

const PairsOf = ({ it }: { it: Pairs }) => <section>{it.title && <h3>{it.title}</h3>}<dl className={`pairs ${it.code ? "code" : ""}`}>{it.pairs.map((p, i) => <div key={i}><dt>{p.label}</dt><dd className={p.as}><Said cell={p.is} as={p.as} /></dd></div>)}</dl></section>;
/** So many lines of a long text are drawn; all of it can be copied. */
const LINES = 3000;
const inside = (text: string, as?: string): Line[] => (as === "json" ? inLines(text) : text.split("\n").map((text) => ({ deep: 0, parts: [{ is: "text" as const, text }] })));
/** A line as it is compared: that another one follows it changes nothing about it. */
const bare = (line: Line) => `${line.deep} ${line.parts.map((p) => p.text).join("").replace(/,$/, "")}`;
const marks = { new: "+", gone: "\u2212" };
const CodeOf = ({ it }: { it: Code }) => {
  const lines = useMemo((): Told<Line>[] => { const { text, was, as } = it; return text === undefined ? [] : was == null ? inside(text, as).map((line) => ({ line })) : differ(inside(was, as), inside(text, as), bare); }, [it.text, it.was, it.as]);
  return <section><div className="sub"><h3>{it.title}</h3>{it.text !== undefined && <Copy text={it.text} />}</div>{it.note && <p className="soft">{it.note}</p>}
    {it.text === undefined ? <p className="soft">{it.none}</p> : <pre className={`lines ${it.was == null ? "" : "two"} ${it.as === "trace" ? "trace" : ""}`}>{lines.slice(0, LINES).map(({ line: l, how }, i) => <span key={i} className={how} data-mark={how && marks[how]} style={{ "--deep": l.deep } as CSSProperties}>{l.parts.map((p, n) => <span key={n} className={p.is}>{p.text}</span>)}{"\n"}</span>)}{lines.length > LINES && "…"}</pre>}</section>;
};

/** What draws each piece, by its name. (By what is `beside` something, is asked for `again`, or tells `teams` apart, the page itself goes.) */
const pieces: { [Name in keyof Pieces]?: ComponentType<{ it: Pieces[Name] }> } = { head: HeadOf, tabs: TabsOf, table: TableOf, feed: FeedOf, pairs: PairsOf, code: CodeOf, note: NoteOf, later: LaterOf, trouble: TroubleOf, form: FormOf, figures: FiguresOf, turns: TurnsOf };

/** A piece that cannot be drawn is left out, and the rest is there: it may be from a component that is newer than this page. */
class Alone extends Component<{ piece: Piece; children: ReactNode }, { fails: boolean }> {
  state = { fails: false };
  static getDerivedStateFromError() { return { fails: true }; }
  componentDidUpdate(was: { piece: Piece }) { if (this.state.fails && was.piece !== this.props.piece) this.setState({ fails: false }); }
  render() { return this.state.fails ? null : this.props.children; }
}
export const PieceOf = memo(function PieceOf({ piece }: { piece: Piece }) {
  const name = Object.keys(pieces).find((name) => name in piece) as keyof Pieces | undefined, Draws = name && (pieces[name] as ComponentType<{ it: any }>);
  return Draws ? <Alone piece={piece}><Draws it={piece[name]} /></Alone> : null;
});
export function PanelOf({ panel }: { panel: Panel }) {
  const { theirs } = useTheirs(panel), all = <PiecesOf panel={panel} />;
  return theirs && (panel.failed || panel.pieces.length) ? <Theirs by={panel}>{all}</Theirs> : all;
}
const PiecesOf = ({ panel }: { panel: Panel }) => <>{panel.failed ? <div className="state"><h2>This part is not there right now</h2></div> : panel.pieces.map((piece, i) => <PieceOf key={`${i} ${Object.keys(piece)[0]}`} piece={piece} />)}</>;
