// What other teams put on a screen looks like the rest of it. Whoever wants to know sees which it is, and whose.
import { createContext, useCallback, useContext, useEffect, useId, useMemo, useState, useSyncExternalStore, type ReactNode } from "react";
import type { By, Teams } from "./said.ts";
import { Icon } from "./small.tsx";

/** What is on the page of other teams', one of each component. */
class There {
  now: By[] = [];
  private all: By[] = [];
  private listeners = new Set<() => void>();
  subscribe = (changed: () => void): (() => void) => { this.listeners.add(changed); return () => this.listeners.delete(changed); };
  private is(all: By[]): void { this.all = all; this.now = [...new Map(all.map((by) => [by.from, by])).values()]; for (const changed of this.listeners) changed(); }
  add(by: By): () => void { this.is([...this.all, by]); return () => this.is(this.all.filter((one) => one !== by)); }
}
interface Marks { it?: Teams; on: boolean; there: There }
const Here = createContext<Marks>({ on: false, there: new There() });
export function Marked({ it, on, children }: { it?: Teams; on: boolean; children: ReactNode }) {
  const [there] = useState(() => new There());
  return <Here.Provider value={useMemo(() => ({ it, on: on && !!it, there }), [it, on, there])}>{children}</Here.Provider>;
}
/** Whether something was made by another team than the one whose application this is; and whether it says so now. */
export function useTheirs(by: Partial<By>): { theirs: boolean; on: boolean } { return useWhose()(by); }
export function useWhose(): (by?: Partial<By>) => { theirs: boolean; on: boolean } {
  const { it, on } = useContext(Here);
  return useCallback((by) => { const theirs = !!it && !!by?.team && by.team !== it.own; return { theirs, on: theirs && on }; }, [it, on]);
}

const ADDED = "M6.500 2.500h3v2.200c.5-.4 1-.6 1.600-.6 1.100 0 1.900.900 1.900 2s-.8 2-1.900 2c-.6 0-1.100-.200-1.600-.6v2.200M9.500 9.700v3.800h-7v-7h2.200c-.4-.5-.6-1-.6-1.600 0-1.100.9-1.900 2-1.900";
export const Added = () => <Icon path={ADDED} />;

/** Something of another team's. */
export function Theirs({ by, children }: { by: By; children: ReactNode }) {
  const { on } = useTheirs(by), { there } = useContext(Here);
  useEffect(() => there.add(by), [there, by.from, by.team]);
  return <section className="theirs" data-marked={on || undefined}>{on && <Tag by={by} />}{children}</section>;
}
/** The same of what is a part of something else, a column of a table: its name is in its heading. `quiet`: there is no heading to put it into. */
export function Mark({ by, quiet }: { by: By; quiet?: boolean }) {
  const { theirs, on } = useTheirs(by), { there } = useContext(Here);
  useEffect(() => (theirs ? there.add(by) : undefined), [there, theirs, by.from, by.team]);
  return on && !quiet ? <Tag by={by} brief /> : null;
}
/** Whose it is; pressed, what there is to know about it. */
function Tag({ by, brief }: { by: By; brief?: boolean }) {
  const { it } = useContext(Here), id = useId(), name = by.title || by.from.split("/").at(-1);
  if (!it) return null;
  const { says } = it, about = [[says.team, by.team], [says.component, by.from], [says.release, by.release && `${by.release.name} ${by.release.version}`], [says.ask, it.ask?.[by.team!]]].filter(([, is]) => is);
  return <><button type="button" className="by" popoverTarget={id} style={{ anchorName: `--${id.replace(/\W/g, "")}` } as any}><Added /><span>{by.team}<i>{!brief && ` ${name}`}{by.release && ` ${by.release.version}`}</i></span></button>
    <div id={id} popover="auto" className="asks wide" style={{ positionAnchor: `--${id.replace(/\W/g, "")}` } as any}><h2>{name}</h2><dl className="pairs">{about.map(([label, is]) => <div key={label}><dt>{label}</dt><dd>{is}</dd></div>)}</dl></div></>;
}
/** What of all that is shown is whose, in one line. */
export function Bar({ it, done }: { it: Teams; done: () => void }) {
  const { there } = useContext(Here), theirs = useSyncExternalStore(there.subscribe, () => there.now);
  return <div className="bybar" role="status"><b>{theirs.length ? it.says.some : it.says.none}</b>{theirs.map((by) => <Tag key={by.from} by={by} />)}<span className="grow" /><button type="button" className="b" onClick={done}>{it.says.done}</button></div>;
}
