// The console for Kafka in a browser: one frame, the same at every address. What is in it, and where that is, its components say.
import { App, type Place, type ScreenView } from "@nimbusxr/appd-web";
import { useEffect, useReducer, useRef, useSyncExternalStore, type CSSProperties } from "react";
import { createRoot } from "react-dom/client";
import { Everywhere, Go, Of, useHeld, useHere, type Visit } from "./around.tsx";
import { keys, moves, ofList } from "./keys.ts";
import { PanelOf } from "./pieces.tsx";
import type { Beside as Joins, Head, Teams, Which } from "./said.ts";
import { Icon, Named, Nothing } from "./small.tsx";
import { Added, Bar, Marked } from "./teams.tsx";
import "./style.css";

const app = new App();
const slot = (view: ScreenView, name: string) => view.panels.filter((p) => p.slot === name).map((p) => <PanelOf key={p.key} panel={p} />);
/** What a screen says of itself to the page around it. */
const says = <T,>(view: ScreenView, name: string): T | undefined => view.panels.flatMap((p) => p.pieces).find((p) => p[name])?.[name];

function Page() {
  const { spot, shut, joins } = useHere(), { shell, ways } = useSyncExternalStore(app.subscribe, () => app.view), { visit, view, waits } = useHeld(spot.main);
  const head = says<Head>(view, "head"), wrong = view.panels.some((p) => p.slot === "hero" && p.pieces.some((it) => it.trouble)), to = spot.beside ? undefined : says<Joins>(view, "beside")?.to;
  const which = says<Which>(view, "which");
  useEffect(() => { if (view.state !== "opening") document.title = [view.title, which?.is, shell.brand].filter(Boolean).join(" · "); }, [view.title, view.state, which?.is, shell.brand]);
  const teams = says<Teams>(view, "teams"), [on, turn] = useReducer((was: boolean) => { localStorage.setItem("teams", was ? "" : "on"); return !was; }, null, () => localStorage.getItem("teams") === "on"), marks = on && !!teams;
  // Where they are in a row at the bottom, five fit. Of more, the first four stay.
  const first = ways.length > 5 ? 4 : ways.length, here = (w: typeof ways[number]) => w.holds(spot.main.place) || !!head?.trail?.some((t) => t.to === w.to);
  const more = useRef<Record<string, () => void>>({}); more.current = teams ? { [teams.key]: turn } : {};
  useEffect(() => keys(shut, () => more.current), [shut]);
  // Opened by its address, what belongs beside something is shown beside it.
  useEffect(() => { if (to) joins(to); }, [to, joins]);
  return <Marked it={teams} on={marks}><div id="app" data-marks={marks || undefined}>
    <nav id="side" aria-label="Main">
      <Go to={app.home} className="brand"><Logo /><span>{shell.brand}</span></Go>
      {slot(view, "strip")}
      <div className="nav">{ways.map((w, i) => <Go key={`${w.from}#${w.id}`} to={w.to} title={w.label} data-rest={i >= first || undefined} aria-current={here(w) ? "page" : undefined}><Named name={w.icon} /><span>{w.label}</span>{w.badge && <em>{w.badge}</em>}{marks && w.team && w.team !== teams.own && <small>{w.team}{w.release && <i> {w.release.version}</i>}</small>}</Go>)}
        {first < ways.length && <Rest ways={ways.slice(first)} here={ways.slice(first).some(here)} />}</div>
    </nav>
    <header id="top">{which && <WhichOf it={which} />}<nav className="crumbs" aria-label="Where this is">{head?.trail?.map((t) => <Go key={t.to} to={t.to}>{t.label}</Go>)}<span>{view.title}</span></nav>
      {teams && <button type="button" className="t words" aria-pressed={marks} title={`${teams.title} (${teams.key.toUpperCase()})`} onClick={turn}><Added /><span>{teams.label}</span></button>}</header>
    <main id="main" className={spot.beside ? "two" : ""}>
      {marks && <Bar it={teams} done={turn} />}
      <div className="one" key={visit.n} aria-busy={waits}><Of visit={visit}>{view.state === "missing" ? <Nothing it={{ title: "There is no such page", text: "The address may be mistyped, or what was here is gone." }} /> : view.state === "away" && !view.panels.length ? <Nothing it={{ title: "No connection", text: "This page asks again by itself." }} />
        : to || visit.n === spot.beside?.n ? null : <>{slot(view, "hero")}{!wrong && slot(view, "main")}</>}</Of></div>
      {spot.beside && <Beside visit={spot.beside} />}
    </main>
  </div></Marked>;
}
/** Of which of several this screen is: before anything else, for what one does here is done there. */
function WhichOf({ it }: { it: Which }) {
  const is = <><b>{it.is}</b>{it.tag && <small>{it.tag}</small>}</>;
  if (it.of.length < 2) return <p className="which" data-loud={it.loud || undefined}>{is}</p>;
  return <><button type="button" className="which" data-loud={it.loud || undefined} popoverTarget="which" aria-label={`${it.label}: ${it.is}`} style={{ anchorName: "--which" } as CSSProperties}>{is}<Icon path="M4.500 6.500 8 10l3.500-3.500" /></button>
    <div id="which" popover="auto" className="asks menu" style={{ positionAnchor: "--which" } as CSSProperties} onClick={(e) => e.currentTarget.hidePopover()}>{it.of.map((one) => <Go key={one.to} to={one.to} aria-current={one.here ? "true" : undefined}>{one.label}{one.tag && <small>{one.tag}</small>}</Go>)}</div></>;
}
/** The ways in that a narrow row has no room for. What waits behind one of them is said here as well. */
function Rest({ ways, here }: { ways: readonly { label: string; to: Place; badge?: string }[]; here: boolean }) {
  const waits = ways.reduce((sum, w) => sum + (Number(w.badge) || 0), 0);
  return <><button type="button" className="rest" popoverTarget="rest" aria-current={here ? "page" : undefined}><Named name="more" /><span>More</span>{waits > 0 && <em>{waits}</em>}</button>
    <div id="rest" popover="auto" className="asks menu" onClick={(e) => e.currentTarget.hidePopover()}>{ways.map((w) => <Go key={w.label} to={w.to}>{w.label}{w.badge && <em>{w.badge}</em>}</Go>)}</div></>;
}
/** A screen beside another. */
function Beside(at: { visit: Visit }) {
  const { shut } = useHere(), { visit, view, waits } = useHeld(at.visit), one = useSyncExternalStore(ofList.subscribe, ofList.now);
  return <aside className="beside" aria-label={view.title} aria-busy={waits}><header><b className="cut">{view.title}</b>{one && <><button type="button" className="t" aria-label="The one before" title="The one before (K)" onClick={() => moves(-1)}><Icon path="M4 10l4-4 4 4" /></button><button type="button" className="t" aria-label="The next one" title="The next one (J)" onClick={() => moves(1)}><Icon path="M4 6l4 4 4-4" /></button></>}<button type="button" className="t" aria-label="Close" title="Close (Esc)" onClick={shut}><Icon path="M4.500 4.500l7 7M11.500 4.500l-7 7" /></button></header>
    <div className="in"><Of visit={visit}>{slot(view, "hero")}{slot(view, "main")}{slot(view, "side")}</Of></div></aside>;
}
const Logo = () => <svg viewBox="0 0 22 22" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth="1.7"><rect x="1.500" y="5.500" width="19" height="11" rx="5.500" /><path d="M7 5.500v11M15 5.500v11" /><circle cx="11" cy="11" r="2.300" fill="var(--wait)" stroke="none" /></svg>;

createRoot(document.getElementById("root")!).render(<Everywhere app={app}><Page /></Everywhere>);
