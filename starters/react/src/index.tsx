/** @jsxRuntime automatic */
// (Said here because this file is built where no tsconfig.json counts: in node_modules.)
// UI components in React for the face of an appd application.
//
// They say what things look like and nothing else. Which screens there are, where they are and
// what is on them is the application's appd components' to say: the SDK (@nimbusxr/appd-web) hears it from
// them and hands it over as pieces, `{ "table": … }`, and each piece is drawn by the UI component of
// its name. An application adds UI components of its own, or puts its own in the place of these:
//
//   import { components, start } from "@nimbusxr/appd-react";
//   start({ components: { ...components, chart: Chart } });
import { App, type Action, type Panel, type Piece, type Place, type Screen } from "@nimbusxr/appd-web";
import { Component, createContext, memo, useCallback, useContext, useEffect, useId, useLayoutEffect, useMemo, useReducer, useRef, useState, useSyncExternalStore, type ComponentType, type MouseEvent, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { dress, type PieceView } from "@nimbusxr/appd-web/blocks";
import { Blocks } from "./blocks.tsx";
import { Stays } from "./stays.ts";
import { agree } from "@nimbusxr/appd-pieces/agree";
import { code } from "@nimbusxr/appd-pieces/code";
import { qr } from "@nimbusxr/appd-pieces/qr";

export { Blocks };
export type { Action, Panel, Piece, Place } from "@nimbusxr/appd-web";
/** What draws a piece: what the piece says, the panel it is in, and the piece as it came. */
export type Draws = ComponentType<{ it: any; panel: Panel; piece: Piece }>;

/** What is said to a person where the application says nothing of its own. */
export const words = {
  refused: "That could not be done", denied: "Only the owner of this device can do that", unasked: "This page has no way to ask for that, so nothing was done", kept: "Kept on this device. It is sent as soon as there is a connection.", waiting: "One moment…",
  unreachable: "Could not connect. Try again.", done: "", read: "Read", unread: "That code could not be read",
  offline: "Offline. This device goes on working.", offlineWaiting: (n: number) => `Offline. ${n} ${n === 1 ? "change" : "changes"} will be sent when you are back.`,
  ready: "Works without a connection.",
  unapplied: (n: number) => `${n} ${n === 1 ? "change" : "changes"} made offline could not be applied.`,
  nothing: "Nothing is installed on this screen yet", missing: "Nothing is here", missingMore: "No screen is at this address.", away: "This needs a connection. It will be here when you are back.", failed: "This part of the screen is not available right now", showsElsewhere: "In the app, your phone can show this for you.",
  shows: (caption: string, minutes: number) => `${caption} It says who you are and that you agree to this, once, for ${minutes} minutes.`,
  signedBy: (who: string) => `Signed by ${who}.`, answerBack: "Read their answer", yourCode: "Your code", slip: "Code",
  agrees: "I agree", notNow: "Not now",
};
export interface Look { components: Record<string, Draws>; pieces: Record<string, PieceView>; icons: Record<string, string>; words: typeof words }

/** `place`: where the page is, and `go` leads elsewhere. `typed` and `chosen`: what people typed and chose on this page, by the panel it
 *  is in: they find it again when they come back to a screen. `hushed`: what is not said at the bottom of the page, since a panel's fields say it. */
interface Around { app: App; look: Look; place: Place; go: (to: Place) => void; scan: (scan: any) => void; show: (offer: any) => void; typed: Map<string, Record<string, string>>; chosen: Map<string, string>; hushed: WeakSet<object> }
const Here = createContext<Around | null>(null);
/** The application this is drawn in, how, and where the page is. Drawn again when anything in it changes. */
export function useApp() {
  const here = useContext(Here)!;
  useSyncExternalStore(here.app.subscribe, () => here.app.view);
  return here;
}

// ---- small things the pieces are made of ----------------------------------------------------------

/** Lines on a 24 by 24 square. An application adds its own by name. */
export const icons: Record<string, string> = {
  home: "M4 11l8-7 8 7M6 10v9h12v-9", grid: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  user: "M12 12a4 4 0 100-8 4 4 0 000 8zM4 20c1.5-4 4.5-5 8-5s6.500 1 8 5", box: "M3 8l9-4 9 4v9l-9 4-9-4zM3 8l9 4 9-4M12 12v9",
  scan: "M4 8V5a1 1 0 011-1h3M16 4h3a1 1 0 011 1v3M20 16v3a1 1 0 01-1 1h-3M8 20H5a1 1 0 01-1-1v-3M4 12h16", check: "M5 12l5 5 9-10",
  cloud: "M7 18a4 4 0 01-.5-7.970A5.500 5.500 0 0117 8.500a4.500 4.500 0 01.5 9H15M4 4l16 16",
  map: "M9 4L3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14", pin: "M12 21s7-6.200 7-11a7 7 0 10-14 0c0 4.800 7 11 7 11zM12 12.500a2.500 2.500 0 100-5 2.500 2.500 0 000 5z",
};
export function Icon({ name }: { name?: string }) {
  const { look } = useContext(Here)!;
  return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={look.icons[name ?? ""] ?? look.icons.grid} /></svg>;
}

/** A picture: its tint at once, the picture over it when it has arrived, in the size its place needs. */
export function Shot({ picture, className = "", sizes = "(max-width: 900px) 50vw, 320px" }: { picture?: any; className?: string; sizes?: string }) {
  const { app } = useApp(), [there, arrived] = useState(""), media = app.view.shell.media, key = picture?.key;
  const at = (w: number) => `${media}/${key}-${w}.webp`, style = picture?.tint ? { "--tint": picture.tint } as any : undefined;
  if (!key || !media) return <span className={`shot ${className}`} style={style} {...(picture?.alt ? { role: "img", "aria-label": picture.alt } : {})} />;
  return <span className={`shot ${className}`} style={style}>
    <img key={key} className={there === key ? "in" : ""} alt={picture.alt ?? ""} decoding="async" loading={className ? "eager" : "lazy"} sizes={sizes} srcSet={[320, 640, 1280].map((w) => `${at(w)} ${w}w`).join(", ")} src={at(640)}
      ref={(img) => { if (img?.complete && img.naturalWidth && there !== key) arrived(key); }} onLoad={() => arrived(key)} />
  </span>;
}

/** Somewhere to go: a link like any other, followed without the page being fetched again. */
export function Go({ to, children, ...more }: { to: string; children?: ReactNode; className?: string; [more: string]: any }) {
  const { app, go } = useApp();
  const follow = (e: MouseEvent) => { if (e.metaKey || e.ctrlKey || e.shiftKey) return; e.preventDefault(); window.scrollTo({ top: 0 }); go(to as Place); };
  return <a href={app.href(to)} onClick={follow} {...more}>{children}</a>;
}

/** What is typed in a panel, and what was wrong with it the last time something was pressed there. */
interface Typing { typed: Record<string, string>; type: (name: string, text: string) => void; why: Partial<Record<string, string>>; press: (action: Action, more?: Record<string, unknown>) => Promise<void> }
const Typed = createContext<Typing | null>(null);
/** A panel's own: what is typed in it goes with what is pressed in it, where the button asks for it. */
function useTyping(panel: Panel): Typing {
  const { app, typed: all, hushed } = useContext(Here)!, who = useSyncExternalStore(app.subscribe, () => app.view.who), at = `${who} ${panel.key}`;
  const [, again] = useReducer((n: number) => n + 1, 0), [why, say] = useState<Typing["why"]>({}), mine = () => all.get(at) ?? {}, keep = (now: Record<string, string>) => { all.set(at, now); again(); };
  return {
    typed: mine(), why, type: (name, text) => keep({ ...mine(), [name]: text }),
    async press(action, more) {
      const asked = Object.entries(mine()).filter(([name]) => action.asks.includes(name));
      say({});
      const { what, said, fields } = await action.press({ ...Object.fromEntries(asked), ...more });
      // What was typed for something that is done now, or on its way, is empty again. (What only looked used nothing up.)
      if ((what === "done" || what === "kept") && !action.looks) keep(Object.fromEntries(Object.entries(mine()).filter(([name]) => !action.asks.includes(name))));
      if (!fields) return;
      say(fields);
      // Where each of them is a field of this panel, and the refusal says no more than they do, that is enough. (Of a part that is
      // missing, a component's SDK says `"name" is missing` to whoever asked, and "This is missing" at the field.)
      const here = panel.pieces.map((piece) => piece.field?.name), { notice } = app.view, all = Object.entries(fields);
      if (notice && all.every(([name]) => here.includes(name)) && (!said || all.some(([name, reason]) => said === reason || said === reason?.replace(/^This/, `"${name}"`)))) hushed.add(notice);
    },
  };
}
/** What does something when it is pressed. What it does the action says, and the SDK does it. While it is being done, another press
 *  would be the same one, so there is none: unless each counts. */
export function Press({ action, className, children, label }: { action: Action; className?: string; children?: ReactNode; label?: string }) {
  const typing = useContext(Typed);
  return <button type="button" className={className} aria-label={action.name ?? label} aria-busy={(action.sending && !action.each) || undefined} onClick={() => (typing ? typing.press(action) : void action.press())}>{children ?? action.label}</button>;
}
export const Button = ({ action, style = "plain" }: { action: Action; style?: string }) => <Press action={action} className={`button ${action.style ?? style}`} />;

/** The squares of a code, as a picture. */
export function Squares({ rows, name }: { rows: string[]; name: string }) {
  const n = rows.length, d = rows.flatMap((row, y) => [...row].map((on, x) => (on === "1" ? `M${x} ${y}h1v1h-1z` : ""))).join("");
  return <svg viewBox={`-2 -2 ${n + 4} ${n + 4}`} role="img" aria-label={name} shapeRendering="crispEdges"><path d={d} fill="#111" /></svg>;
}
const numeric = (v: unknown) => /^-?\$?[\d.,]+$/.test(String(v ?? ""));

// ---- the pieces -------------------------------------------------------------------------------------

const Text: Draws = ({ it, piece }) => <p className={piece.tone ?? ""}>{it}</p>;
const Notice: Draws = ({ it }) => <div className={`notice ${it.tone ?? "info"}`}>{it.text}</div>;
const Bullets: Draws = ({ it }) => <ul className="bullets">{it.map((fact: string, i: number) => <li key={i}>{fact}</li>)}</ul>;
const Tag: Draws = ({ it }) => <span className={`tag ${it.tone ?? ""}`}>{it.text}</span>;
const Link: Draws = ({ it }) => <Go to={it.to} className={it.style === "button" ? "button primary wide" : "go"}>{it.label}</Go>;
const Links: Draws = ({ it }) => { const { app, place } = useApp(); return <nav className="links">{it.map((l: any) => <Go key={l.to} to={l.to} aria-current={app.place(app.href(l.to)) === place ? "page" : undefined}>{l.label}</Go>)}</nav>; };
const Act: Draws = ({ it, panel }) => <Button action={it} style={panel.slot === "side" ? "primary wide" : "primary"} />;

const Banner: Draws = ({ it: { eyebrow, title, text, tone, picture, to, cta, slim } }) => {
  const className = `banner tone-${tone ?? "brand"}${slim ? " slim" : ""}`;
  const inside = <>{picture && <Shot picture={picture} className="wall" sizes="100vw" />}<div className="words">{eyebrow && <p className="eyebrow">{eyebrow}</p>}<h3>{title}</h3>{text && <p className="say">{text}</p>}{cta && <span className="cta">{cta}</span>}</div></>;
  return to ? <Go to={to} className={className}>{inside}</Go> : <div className={className}>{inside}</div>;
};

/** Things to choose from. `beside` is what an application says next to a card's button: how many there are, say. */
export function Cards({ it, beside }: { it: any; beside?: (card: any) => ReactNode }) {
  return <div className={`cards ${it.layout ?? "grid"}`}>{it.items.map((c: any, i: number) => {
    const face = <Shot picture={c.picture} sizes={it.layout === "tiles" ? "(max-width: 900px) 100vw, 420px" : undefined} />, more = beside?.(c);
    // The picture goes where the title does; to someone listening that is one link, not two.
    return <article className="card" key={i}>
      {c.to ? <Go to={c.to} aria-hidden="true" tabIndex={-1}>{face}</Go> : <div>{face}</div>}
      {c.tag && <span className={`flag ${c.tagTone ?? ""}`}>{c.tag}</span>}
      <div className="meta"><h3>{c.to ? <Go to={c.to}>{c.title}</Go> : c.title}</h3>{c.note && <p className="note">{c.note}</p>}{(more || c.action) && <div className="row">{more}{c.action && <Button action={c.action} style="small primary" />}</div>}</div>
    </article>;
  })}</div>;
}

const Gallery: Draws = ({ it }) => {
  const [at, show] = useState(0), pictures = it.pictures ?? [];
  return <div className="gallery"><div><Shot picture={pictures[at] ?? pictures[0]} className="big" sizes="(max-width: 900px) 100vw, 640px" /></div>
    {pictures.length > 1 && <div className="thumbs">{pictures.map((p: any, i: number) => <button key={i} type="button" aria-label={`Picture ${i + 1}`} aria-pressed={i === at} onClick={() => show(i)}><Shot picture={p} sizes="80px" /></button>)}</div>}</div>;
};

const Items: Draws = ({ it }) => <ul className="items">{it.map((i: any, n: number) => {
  const face = i.picture && <Shot picture={i.picture} sizes="96px" />;
  return <li key={n} className={`${i.state ?? ""}${i.picture ? "" : " bare"}`}>
    {face && (i.to ? <Go to={i.to} aria-hidden="true" tabIndex={-1}>{face}</Go> : face)}
    <div><h3>{i.to ? <Go to={i.to}>{i.title}</Go> : i.title}</h3>{i.note && <p className="note">{i.note}</p>}
      {i.count && <div className="count"><Press action={i.count.fewer} label={`One fewer ${i.title}`}>−</Press><span>{i.count.value}</span><Press action={i.count.more} label={`One more ${i.title}`}>+</Press></div>}</div>
    <div className="end">{i.value && <span className="value">{i.value}</span>}{i.tag && <span className={`tag ${i.tagTone ?? ""}`}>{i.tag}</span>}{i.action && <Button action={i.action} style="small plain" />}{i.remove && <Press action={i.remove} className="remove">{i.remove.label ?? "Remove"}</Press>}</div>
  </li>;
})}</ul>;

const Lines: Draws = ({ it }) => <dl className="lines">{it.map((l: any, i: number) => <div key={i} className={`${l.strong ? "sum" : ""}${String(l.value).startsWith("-") ? " less" : ""}`}><dt>{l.label}{l.note && <small>{l.note}</small>}<By it={l.by} /></dt><dd>{l.value}</dd></div>)}</dl>;

/** The component that something on a panel is from, while somebody asks what the screen is made of. */
const By = ({ it }: { it?: string }) => it && <small className="by">from {it}</small>;

const Choice: Draws = ({ it, panel }) => {
  const { chosen } = useContext(Here)!, at = `${panel.id}/${it.name}`, [value, is] = useState(chosen.get(at)), now = it.options.some((o: any) => o.value === value) ? value : it.options[0]?.value;
  // A button in another panel may ask for it.
  useLayoutEffect(() => { if (now !== undefined) { chosen.set(at, now); panel.put(it.name, now); } }, [now, panel]);
  // Its name is what it is; what it costs or when it expires is said after it.
  return <fieldset className="choice"><legend>{it.label}</legend>{it.options.map((o: any) => <label key={o.value}><input type="radio" name={at} value={o.value} checked={o.value === now} aria-label={o.label} onChange={() => is(o.value)} /><span>{o.label}</span><span className="hint">{o.hint ?? ""}</span></label>)}</fieldset>;
};

const Field: Draws = ({ it }) => {
  const { typed, type, why } = useContext(Typed)!, id = useId(), kind = it.kind ?? "text", wrong = why[it.name];
  // Its label is its name. What is wrong is said of it, and aloud when it comes: the whole screen is one that is listened to.
  return <label className="field"><span id={id}>{it.label}</span><input aria-labelledby={id} aria-describedby={wrong ? `${id}-wrong` : undefined} type={kind === "code" || kind === "number" ? "text" : kind === "pin" ? "password" : kind} inputMode={kind === "number" || kind === "pin" ? "numeric" : undefined} autoComplete={kind === "password" ? "current-password" : kind === "pin" ? "one-time-code" : kind === "email" ? "username" : "off"} autoCapitalize="off" spellCheck={false} aria-invalid={!!wrong || undefined}
    value={typed[it.name] ?? ""} onChange={(e) => type(it.name, e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") e.currentTarget.closest(".panel")?.querySelector<HTMLElement>(".button.primary")?.click(); }} />{wrong && <small id={`${id}-wrong`} className="wrong">{wrong}</small>}</label>;
};

const Table: Draws = ({ it }) => {
  const right = (i: number) => it.rows.some((r: any[]) => numeric(r[i]));
  return <table><thead><tr>{it.columns.map((c: string, i: number) => <th key={i} className={right(i) ? "n" : ""}>{c}</th>)}</tr></thead>
    <tbody>{it.rows.map((r: any[], n: number) => <tr key={n}>{r.map((v, i) => <td key={i} className={v?.action || numeric(v) ? "n" : ""}>{v?.action ? <Button action={v.action} style="small plain" /> : v?.tag ? <span className={`tag ${v.tag.tone ?? ""}`}>{v.tag.text}</span> : v ?? ""}</td>)}</tr>)}</tbody></table>;
};

const Steps: Draws = ({ it }) => <ol className="steps">{it.map((s: any, i: number) => <li key={i} className={s.state ?? ""}><strong>{s.label}</strong>{s.note && <small>{s.note}</small>}</li>)}</ol>;
const Code: Draws = ({ it }) => <div className="code"><Squares rows={useMemo(() => qr(it.value), [it.value])} name={`Code ${it.value}`} /><strong>{it.value}</strong>{it.caption && <p>{it.caption}</p>}</div>;
const Scan: Draws = ({ it }) => {
  // What is read goes with what was typed beside it.
  const { scan } = useApp(), { press } = useContext(Typed)!, asked = it.press ? { ...it, press: (read: { code: string }) => press(it, read) } : it;
  return <button type="button" className={`button ${it.style ?? "primary"} wide`} onClick={() => scan(asked)}><Icon name="scan" />{it.label}</button>;
};
const Empty: Draws = ({ it }) => <div className="empty"><Icon name={it.icon ?? "box"} /><h3>{it.title}</h3>{it.text && <p>{it.text}</p>}</div>;
const Follow: Draws = ({ it }) => <p className="following"><Icon name="pin" /><span>{it.says ?? ""}</span></p>;

/** A person shows who they are, and that they agree to one thing, to somebody else's device. */
const Present: Draws = ({ it }) => {
  const { app, look, show } = useApp(), [last, came] = useState<{ says: string; by: string } | null>(null), read = app.view.notice?.what === "read" ? app.view.notice.at : 0;
  useEffect(() => { let on = true; void app.presented(it).then((slip) => { if (on) came(slip); }); return () => { on = false; }; }, [JSON.stringify(it.for), read]);
  if (!app.shows) return <div className="present"><p className="quiet">{look.words.showsElsewhere}</p></div>;
  return <div className="present">{last && <><div className="notice good">{last.says}</div><p className="quiet">{look.words.signedBy(last.by)}</p></>}<button type="button" className="button primary wide" onClick={() => show(it)}>{it.label}</button></div>;
};
/** What this device gives back for that: a code for the person's own device to read. */
const Slip: Draws = ({ it }) => {
  const { app, look } = useApp(), [text, came] = useState<string | null>(null);
  useEffect(() => { let on = true; void app.slip(it.id).then((r) => { if (on) came(r); }); return () => { on = false; }; }, [it.id]);
  return text && <div className="code dense"><Squares rows={qr(text, true)} name={look.words.slip} /><p>{it.caption ?? ""}</p></div>;
};

/** Every piece this library draws, by the name appd components call it. */
export const components: Record<string, Draws> = {
  text: Text, notice: Notice, bullets: Bullets, tag: Tag, link: Link, action: Act, links: Links, banner: Banner, cards: Cards, gallery: Gallery, items: Items, lines: Lines, by: By,
  choice: Choice, field: Field, table: Table, steps: Steps, code: Code, scan: Scan, present: Present, slip: Slip, empty: Empty, follow: Follow, renew: () => null,
};

/** Whatever cannot draw its piece is left out, and nothing else with it: the piece may be from a component that is newer than this page.
 *  (React says in the console what went wrong.) It is tried again when the piece is another one. */
class Alone extends Component<{ piece: Piece; children: ReactNode }, { fails: boolean }> {
  state = { fails: false };
  static getDerivedStateFromError() { return { fails: true }; }
  componentDidUpdate(was: { piece: Piece }) { if (this.state.fails && was.piece !== this.props.piece) this.setState({ fails: false }); }
  render() { return this.state.fails ? null : this.props.children; }
}
/** A piece, drawn by whatever draws its kind. One that nothing draws is left out. One that has not changed is not drawn again. */
export const PieceOf = memo(function PieceOf({ piece, panel }: { piece: Piece; panel: Panel }) {
  const { look } = useContext(Here)!, kind = Object.keys(look.components).find((k) => k in piece), Draw = kind && look.components[kind];
  if (Array.isArray(piece.blocks)) return <Alone piece={piece}><Blocks blocks={piece.blocks} panel={panel} /></Alone>;
  return Draw ? <Alone piece={piece}><Draw it={piece[kind]} panel={panel} piece={piece} /></Alone> : null;
}, (was, now) => was.piece === now.piece && was.panel.key === now.panel.key);

// ---- the page they are on ---------------------------------------------------------------------------

function PanelOf({ panel }: { panel: Panel }) {
  const { look } = useContext(Here)!, typing = useTyping(panel);
  return <Typed.Provider value={typing}><section className="panel" data-panel={panel.id} data-key={panel.key}>
  <span className="made">{panel.team ? `${panel.team} team · ` : ""}{panel.from}</span>
  {panel.title && !["announce", "strip", "hero"].includes(panel.slot) && <h2>{panel.title}</h2>}
    {panel.failed ? <p className="quiet">{look.words.failed}</p> : panel.pieces.map((piece, i) => <PieceOf key={`${i} ${Object.keys(piece)[0]}`} piece={piece} panel={panel} />)}
  </section></Typed.Provider>;
}

function Toast() {
  const { app, look, hushed } = useContext(Here)!, notice = useSyncExternalStore(app.subscribe, () => app.view.notice), [{ said, bad, on }, say] = useState({ said: "", bad: false, on: false });
  useEffect(() => {
    // It fades, and then it is gone from the page as well: whoever has it read aloud does not find it there. (Where somebody else signs in
    // it does not fade: there is another one of these for them.)
    let timer: ReturnType<typeof setTimeout>;
    const quiet = () => { say((was) => ({ ...was, on: false })); timer = setTimeout(() => say((was) => ({ ...was, said: "" })), 250); };
    if (!notice) { quiet(); return () => clearTimeout(timer); }
    // In a moment: by then whoever pressed knows whether the fields say it.
    timer = setTimeout(() => {
      const said = hushed.has(notice) ? "" : notice.said || (look.words as any)[notice.what] || "", bad = ["refused", "unreachable", "unread", "denied", "unasked"].includes(notice.what);
      if (!said) return quiet();
      say({ said, bad, on: true });
      // (That it takes a moment longer is so until it is answered.)
      if (notice.what !== "waiting") timer = setTimeout(quiet, bad ? 6000 : 4000);
    });
    return () => clearTimeout(timer);
  }, [notice]);
  return <div id="toast" role="status" aria-live="polite" className={`${on ? "on" : ""}${bad ? " bad" : ""}`}>{said}</div>;
}

/** The dialog that reads a code with the camera, or lets it be typed. */
function Scanner({ asked, done }: { asked: any; done: () => void }) {
  const { app } = useApp(), box = useRef<HTMLDialogElement>(null), video = useRef<HTMLVideoElement>(null), [code, type] = useState(""), [sees, camera] = useState(false);
  const use = (said: string) => {
    done();
    // A code of another device's may end in a space: it is one of the characters it is made of.
    const typed = said.trimStart(), read = typed.startsWith("APPD1:") ? typed : typed.trim();
    if (read) void app.read(read, asked);
  };
  useEffect(() => {
    box.current!.showModal();
    let stream: MediaStream | null = null, on = true;
    void (async () => {
      const Detector = (window as any).BarcodeDetector;
      if (!Detector || !navigator.mediaDevices?.getUserMedia) return;
      try {
        stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment", width: { ideal: 1920 }, height: { ideal: 1080 } } });
        if (!on) return stream.getTracks().forEach((t) => t.stop());
        camera(true); video.current!.srcObject = stream; await video.current!.play();
        const detector = new Detector(), look = async () => {
          if (!on) return;
          const found = await detector.detect(video.current).catch(() => []);
          if (found[0]?.rawValue) use(found[0].rawValue); else requestAnimationFrame(look);
        };
        void look();
      } catch { /* no camera: the code is typed */ }
    })();
    return () => { on = false; stream?.getTracks().forEach((t) => t.stop()); };
  }, []);
  return <dialog id="scanner" ref={box} onCancel={done}><form className="scanbox" onSubmit={(e) => { e.preventDefault(); use(code); }}>
    <h2>{asked.label}</h2><video ref={video} playsInline muted hidden={!sees} /><p className="quiet">Point the camera at the code, or type it.</p>
    <label className="field"><span>Code</span><input id="scancode" type="text" autoFocus autoComplete="off" autoCapitalize="off" spellCheck={false} value={code} onChange={(e) => type(e.target.value)} /></label>
    <div className="scanrow"><button type="button" className="button plain" onClick={done}>Cancel</button><button type="submit" className="button primary">Use code</button></div></form></dialog>;
}
function Showing({ offer, done, answer }: { offer: any; done: () => void; answer: () => void }) {
  const { app, look } = useApp(), box = useRef<HTMLDialogElement>(null), [made, came] = useState<{ code: string; minutes: number } | null>(null);
  useEffect(() => { let on = true; void app.present(offer).then((r) => { if (!on) return; if (r) came(r); else done(); }); return () => { on = false; }; }, []);
  useEffect(() => { if (made) box.current?.showModal(); }, [made]);
  return made && <dialog id="present" ref={box} onCancel={done}><div className="scanbox"><h2>{offer.label}</h2><div className="code dense"><div><Squares rows={qr(made.code, true)} name={look.words.yourCode} /></div><p>{look.words.shows(offer.caption ?? "", made.minutes)}</p></div>
    <div className="scanrow"><button type="button" className="button plain" onClick={done}>Close</button><button type="button" className="button primary" onClick={answer}>{look.words.answerBack}</button></div></div></dialog>;
}

const letter = (brand: string) => (brand[0] ?? "").toUpperCase();
/** The browser's tab, and the application's colour and layout, as it says. */
function useDress(app: App, title: string) {
  const { shell, ready } = app.view, { brand = "", accent, theme, mark, layout = "", kind = "" } = shell;
  useEffect(() => { if (ready) document.title = [title, brand].filter(Boolean).join(" · "); }, [ready, title, brand]);
  useEffect(() => {
    const html = document.documentElement; html.dataset.kind = kind; html.dataset.layout = layout;
    dress(html, { accent, ...theme });
    if (accent || theme?.accent) html.style.setProperty("--wash", "color-mix(in srgb,var(--accent) 6%,var(--paper))");
    if (!ready) return;
    const inside = mark ? `<image href="${mark}" width="32" height="32"/>` : `<text x="16" y="23" text-anchor="middle" font-family="sans-serif" font-weight="700" font-size="19" fill="#fff">${letter(brand).replace(/[<&>"]/g, "")}</text>`;
    const icon = document.querySelector<HTMLLinkElement>("link[rel=icon]") ?? document.head.appendChild(Object.assign(document.createElement("link"), { rel: "icon" }));
    const drawn = (round: number) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="512" height="512"><rect width="32" height="32" rx="${round}" fill="${accent ?? "#111111"}"/>${inside}</svg>`)}`;
    icon.href = drawn(8);
    // What it is called, and looks like, on a home screen. (The system rounds the corners there.)
    const start = new URL(app.href(""), location.origin).href, link = (rel: string) => document.querySelector<HTMLLinkElement>(`link[rel=${rel}]`) ?? document.head.appendChild(Object.assign(document.createElement("link"), { rel }));
    link("manifest").href = `data:application/manifest+json,${encodeURIComponent(JSON.stringify({ name: brand, short_name: brand, id: start, start_url: start, scope: start, display: "standalone", background_color: "#ffffff", theme_color: "#ffffff", icons: [{ src: drawn(0), sizes: "any", type: "image/svg+xml", purpose: "any" }] }))}`;
    const picture = new Image(); picture.onload = () => {
      const canvas = Object.assign(document.createElement("canvas"), { width: 180, height: 180 }); canvas.getContext("2d")!.drawImage(picture, 0, 0, 180, 180);
      try { link("apple-touch-icon").href = canvas.toDataURL("image/png"); } catch { /* a mark from elsewhere that may not be read */ }
    }; picture.src = drawn(0);
  }, [ready, brand, accent, theme, mark, layout, kind]);
}

/** The screen the page is at. While it opens, the one before it stays. */
function useScreen(): Screen {
  const { app, place } = useContext(Here)!, next = app.screen(place), [screen, show] = useState(next), { state } = useSyncExternalStore(next.subscribe, () => next.view);
  if (next !== screen && state !== "opening") show(next);
  return screen;
}
/** The page: the ways in at the top, each panel in the part of it that it asks for, and the bottom. */
export function Page() {
  const { app, look, place } = useApp(), screen = useScreen(), { state, title, panels, gap } = screen.view, { shell, ways, link } = app.view, { words } = look, away = state === "away";
  const [xray, see] = useState(() => { try { return !!sessionStorage.getItem("appd:xray"); } catch { return false; } });
  useDress(app, title);
  useEffect(() => { document.body.classList.toggle("xray", xray); try { sessionStorage.setItem("appd:xray", xray ? "1" : ""); } catch { /* not kept */ } }, [xray]);
  const slot = (name: string) => panels.filter((p) => p.slot === name).map((p) => <PanelOf key={p.key} panel={p} />), main = slot("main"), side = slot("side"), mode = ways.find((w) => w.mode)?.mode;
  const bare = !panels.some((p) => !["announce", "strip", "foot"].includes(p.slot));
  const connection = away && !panels.length ? "" : link.down ? (link.waiting ? words.offlineWaiting(link.waiting) : words.offline) : link.unapplied ? words.unapplied(link.unapplied) : "";
  return <>
    <div id="announce" className="slot">{slot("announce")}</div>
    <header className="top">
      <div className="bar">
        <Go to={shell.home ?? ""} className="brand"><span className="mark" aria-hidden="true">{shell.mark ? <img src={shell.mark} alt="" /> : letter(shell.brand ?? "")}</span><span id="brand">{shell.brand}</span></Go>
        {mode && <span id="mode" className="mode">{mode}</span>}
        <nav id="nav" aria-label="Main">{ways.map((w) => <Go key={`${w.from}#${w.id}`} to={w.to} className="way" aria-label={w.badge ? `${w.label} (${w.badge})` : w.label} aria-current={w.holds(place) ? "page" : undefined}>{w.icon && <Icon name={w.icon} />}<span className="label">{w.label}</span>{w.badge && <span className="badge">{w.badge}</span>}<span className="made">{w.team ?? w.from}</span></Go>)}</nav>
      </div>
      <div id="strip" className="slot">{slot("strip")}</div>
    </header>
    <main id="screen" aria-live="polite">
      <div id="hero" className="slot">{slot("hero")}</div>
      <div className={`columns${main.length && side.length ? " beside" : ""}`}><div id="main" className="slot">{main}</div><aside id="side" className={gap === undefined ? "slot" : "slot plain"} style={{ gap }}>{side}</aside></div>
      <div id="wide" className="slot">{slot("wide")}</div>
      {state === "missing" && <div className="panel"><div className="empty"><Icon name="map" /><h3>{words.missing}</h3><p>{words.missingMore}</p></div></div>}
      {away && bare && <div className="panel"><div className="empty"><Icon name="cloud" /><h3>{words.away}</h3></div></div>}
      {state === "here" && bare && <p id="nothing" className="nothing">{words.nothing}</p>}
    </main>
    <footer className="bottom"><div id="foot" className="slot">{slot("foot")}</div>
      <div className="small"><p><strong>{shell.brand}</strong> <span id="tagline">{shell.tagline}</span>{link.ready && !link.down && <span id="ready"> {words.ready}</span>}</p><p className="madeof"><button id="xray" type="button" className="textbutton" onClick={() => see(!xray)}>{xray ? "Hide what this is made of" : "Show what this is made of"}</button></p></div></footer>
    {/* At the foot of the page, and nothing moves for it: what somebody is about to press stays where it is, and is still pressed where this has just come over it (`just-came`). */}
    {connection && <p id="link" className={`link${link.down ? "" : " bad"}`} role="status">{connection}</p>}
    <Toast key={app.view.who} />
    <Stays screen={screen} panels={panels} />
  </>;
}

function All({ app, look }: { app: App; look: Look }) {
  const [scanning, scan] = useState<any>(null), [showing, show] = useState<any>(null), [place, is] = useState(() => app.place()), [typed] = useState(() => new Map()), [chosen] = useState(() => new Map()), [hushed] = useState(() => new WeakSet());
  // Where the page is, its address says, and the browser's history where it was.
  const go = useCallback((to: Place) => {
    const path = app.href(to);
    if (app.place(path) === app.place()) return void app.screen(to).load();
    history.pushState(null, "", path); is(app.place());
  }, [app]);
  useEffect(() => {
    const moved = () => is(app.place());
    app.onGo = go; addEventListener("popstate", moved);
    return () => removeEventListener("popstate", moved);
  }, [app, go]);
  const who = useSyncExternalStore(app.subscribe, () => app.view.who);
  // Somebody else is here: what was typed and chosen before was not theirs, nor is a code that is shown.
  useEffect(() => { typed.clear(); chosen.clear(); scan(null); show(null); }, [who]);
  return <Here.Provider value={useMemo(() => ({ app, look, place, go, scan, show, typed, chosen, hushed }), [app, look, place])}>
    <Page />
    {scanning && <Scanner asked={scanning} done={() => scan(null)} />}
    {showing && <Showing offer={showing} done={() => show(null)} answer={() => { show(null); scan({ label: look.words.answerBack }); }} />}
  </Here.Provider>;
}

/** What an app hands to `start`: `start({ pieces: { scanner }, owner: passkey })`. All of it may be left out. */
export interface StartOptions {
  /** What draws a `piece` among the blocks, by the name that components call it: a camera, a map. */
  pieces?: Record<string, PieceView>;
  /** How this device is asked for its owner: `passkey` of `@nimbusxr/appd-web/passkey`, or a way of the app's own. Without one, a button that needs the owner does nothing, and the page says so. */
  owner?: (app: App) => App["owner"];
  /** How a person is asked whether they agree to a sentence, before their device signs something for them. Left out, it is a dialog over the page, with the two answers that are in `words`. */
  agree?: App["agree"];
  /** UI components of React in the place of the ones that are here, or beside them. The ones that are here are `components`. */
  components?: Record<string, Draws>;
  /** Pictures for the links at the top, by name: the `d` of an SVG path that is drawn 24 by 24. */
  icons?: Record<string, string>;
  /** What the page says where the application says nothing: other words, or another language. */
  words?: Partial<typeof words>;
}

/** Draw the application this page was opened at. */
export function start(more: StartOptions = {}): void {
  const look: Look = { components: more.components ?? components, pieces: { code, ...more.pieces }, icons: { ...icons, ...more.icons }, words: { ...words, ...more.words } };
  const app = new App();
  app.owner = more.owner?.(app);
  app.agree = more.agree ?? agree({ yes: look.words.agrees, no: look.words.notNow });
  createRoot(document.body.appendChild(document.createElement("div"))).render(<All app={app} look={look} />);
}
