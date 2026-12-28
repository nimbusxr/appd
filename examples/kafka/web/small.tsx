// Small things the pieces are made of.
import { useState } from "react";
import type { Nothing as None, Sign } from "./said.ts";

const signs: Record<Sign, string> = {
  broken: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12ZM6 6l4 4M10 6l-4 4", warn: "M8 2.500 14 13.500H2ZM8 6.500v3.500M8 12h.01", ok: "M3 8.500 6.500 12 13 4.500", moving: "M13.500 8a5.500 5.500 0 1 1-1.700-4M12 1.500V4.500H9", empty: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12Z",
};
const icons: Record<string, string> = {
  topics: "M2.500 4.500h11M2.500 8h11M2.500 11.500h7", groups: "M5.500 7.500a2.300 2.300 0 1 0 0-4.600 2.300 2.300 0 0 0 0 4.600ZM1.700 13c.2-2.200 1.800-3.500 3.800-3.500S9.100 10.800 9.300 13M10.300 7.400a2.100 2.100 0 1 0 0-4.200M11.300 9.600c1.700.3 2.800 1.500 3 3.400",
  changes: "M2.500 5.500h10M9.500 2.500l3 3-3 3M13.500 10.500h-10M6.500 7.500l-3 3 3 3", person: "M8 8.200a2.700 2.700 0 1 0 0-5.400 2.700 2.700 0 0 0 0 5.400ZM3 13.500c.3-2.600 2.300-3.900 5-3.900s4.700 1.300 5 3.900",
  attention: "M8 2.500c2.500 0 4 1.800 4 4.300 0 3.200 1.500 4.200 1.500 4.200h-11S4 10 4 6.800c0-2.500 1.500-4.300 4-4.300ZM6.700 13.500h2.600", acls: "M4 7.500h8v6H4ZM5.500 7.500V5a2.500 2.500 0 0 1 5 0v2.500",
  find: "M7 11.500a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9ZM10.300 10.300 13.500 13.500", order: "M3 5.500h10v7.500H3ZM5.500 5.500V4a2.500 2.500 0 0 1 5 0v1.500",
  failed: "M8 2.500 14 13.500H2ZM8 6.500v3.500M8 12h.01",
  schemas: "M6 2.500c-1.500 0-1.700 1-1.700 2.500S4 8 2.500 8c1.500 0 1.800 1.500 1.800 3s.2 2.500 1.700 2.500M10 2.500c1.500 0 1.700 1 1.700 2.500S12 8 13.500 8c-1.500 0-1.800 1.500-1.800 3s-.2 2.500-1.700 2.500", connectors: "M6 2.500v3M10 2.500v3M4 5.500h8V8a4 4 0 0 1-8 0ZM8 12v2", more: "M3.500 8h.01M8 8h.01M12.500 8h.01",
  brokers: "M2.500 3h11v4h-11zM2.500 9h11v4h-11zM5 5h.01M5 11h.01",
};
export const Icon = ({ path, className = "" }: { path?: string; className?: string }) => <svg className={`i ${className}`} viewBox="0 0 16 16" aria-hidden="true"><path d={path} /></svg>;
/** A picture by its name; one nobody drew is left out. */
export const Named = ({ name = "" }: { name?: string }) => <Icon path={icons[name]} />;
export const Signed = ({ sign, says }: { sign: Sign; says?: string }) => <span className={`sign ${sign}`} title={says}><Icon path={signs[sign]} />{says && <span className="sr">{says}</span>}</span>;
export const Nothing = ({ it }: { it: None }) => <div className="state"><h2>{it.title}</h2>{it.text && <p>{it.text}</p>}</div>;
/** All of a text, for somewhere else. */
export function Copy({ text }: { text: string }) {
  const [done, is] = useState(false);
  return <button type="button" className="t" aria-label="Copy" title="Copy" onClick={() => { void navigator.clipboard?.writeText(text).then(() => { is(true); setTimeout(() => is(false), 1500); }); }}><Icon path={done ? signs.ok : "M5.500 5.500h8v8h-8zM10.500 5.500v-3h-8v8h3"} /></button>;
}
