// Something to know about what follows, and where one goes from there.
import { Go } from "./around.tsx";
import type { Note, Way } from "./said.ts";
import { Signed } from "./small.tsx";
import { FactOf } from "./table.tsx";
import { Theirs } from "./teams.tsx";

export const NoteOf = ({ it }: { it: Note }) => (it.by ? <Theirs by={it.by}><Noted it={it} /></Theirs> : <Noted it={it} />);
const Noted = ({ it }: { it: Note }) => <div className={`note ${it.tone ?? ""}`}>{it.sign && <Signed sign={it.sign} />}<div><b>{it.title}</b>{it.text && <p>{it.text}</p>}{it.facts && it.facts.length > 0 && <p className="soft">{it.facts.map((f) => <FactOf key={f.label} it={f} />)}</p>}</div>
  <Ways all={it.ways} /></div>;
export const Ways = ({ all }: { all?: Way[] }) => { const there = all?.filter((w) => w.to); return there?.length ? <div className="row">{there.map((w) => <Go key={w.label} to={w.to} beside={w.beside} className="b">{w.label}</Go>)}</div> : null; };
