// An answer that goes on. A component that is asked for what happens, and not only for what is, says where it left off
// (`follows`). Then the connection stays, and the same is asked again, from there, whenever something has changed that the
// last answer was made of, or another version of the component runs. What it says then is sent on.
//
// While nothing happens nothing runs, and nothing is kept but the connection: where somebody is, is in the question
// (framework/core/src/follows.rs). That something changed is known already, for the screens (watch.ts).
//
// It goes this way at the origin (index.ts) and at an edge server (server.ts), and on a device
// framework/edge/src/follows.rs does the same.
import { nap } from "./again.ts";
import { inTurn } from "./turns.ts";

/** Up to where somebody was told: in the answer, and in the question for the rest. */
export const FOLLOWS = "x-appd-follows";
/** For how long what a component needs may be out of reach before the answer ends. Whoever wants the rest asks again. */
const AWAY_MS = 30_000;
/** Whether somebody is still there shows only when something is sent to them. So an empty line is sent when nothing else was
 *  for so long, which means nothing to whoever reads lines of JSON, or events. Plain text is read as it is. */
const ALIVE_MS = 15_000, NOTHING = new TextEncoder().encode("\n"), PLAIN = /^text\/plain\b/;
/** The longest that one answer goes on. Whoever wants more asks again, from where they are. */
const LONGEST_MS = 1_800_000;

export interface Going {
  /** What somebody is told who has a screen open, line by line: first under which id what they read is noted, and then that
   *  it has changed. `over`: they are told nothing any more. What this returns ends it. */
  hears(tell: (line: string) => void, over: () => void): (() => void) | Promise<() => void>;
  /** Asks for the rest. */
  rest(again: Request): Promise<Response>;
  /** Whether whoever listens is still who they were when they asked. Where that is not known, they are asked for again now
   *  and then, though nothing was heard. */
  still?(): Promise<boolean>;
}

/** `first`: what was said to this request, which goes on. */
export function goesOn(ctx: Pick<ExecutionContext, "waitUntil">, request: Request, first: Response, { hears, rest, still }: Going): Response {
  const headers = new Headers(first.headers), { status } = first, plain = PLAIN.test(headers.get("content-type") ?? "");
  headers.delete(FOLLOWS);
  // It is not packed (answers.ts): workerd keeps what it packs until there is more of it, and nobody would hear what happens as it does.
  headers.delete("content-encoding");
  // A thousand people may follow the same thing, and one change is told to them all: its component is asked in turn.
  const line = `follows ${new URL(request.url).pathname.split("/")[1]} ${headers.get("x-served-by")?.split("@")[0]}`;
  const { readable, writable } = new TransformStream<Uint8Array, Uint8Array>(), out = writable.getWriter();
  const says = (status: number, from?: string) => new Response(null, { status, ...(from && { headers: { [FOLLOWS]: from } }) });
  let changed = false, over = false, wake = () => {}, ends = () => {};
  const end = () => { over = true; wake(); };
  out.closed.catch(end);
  const goes = async (): Promise<void> => {
    let from = first.headers.get(FOLLOWS), watch = "", n = 0, away = 0;
    const began = Date.now();
    // (First of all: it is counted as open until this has ended it. The first answer was made with nobody listening for
    // changes, and it is asked again as soon as somebody does.)
    ends = await hears((line) => { watch = JSON.parse(line).watch ?? watch; changed = true; wake(); }, end);
    await out.write(new Uint8Array(await first.arrayBuffer()));
    let told = began;
    while (from !== null && Date.now() - began < LONGEST_MS) {
      if (!changed && !over) await new Promise<void>((on) => { const later = setTimeout(on, told + ALIVE_MS - Date.now()); wake = () => { clearTimeout(later); on(); }; });
      if (over) return;
      const quiet = Date.now() - told >= ALIVE_MS;
      const more = await inTurn(ctx, line, async () => {
        // (They may have gone while they waited for their turn.)
        if (over || (still && !await still())) return says(401);
        if (!changed && still) return says(204, from!);
        changed = false;
        const asks = new Headers(request.headers);
        asks.set("x-watch", `${watch}/on;n=${++n}`);
        asks.set(FOLLOWS, from!);
        return rest(new Request(request.url, { headers: asks }));
      });
      if (more.status === 503 && Date.now() - (away ||= Date.now()) < AWAY_MS) { changed = true; await nap(500); continue; }
      if (!more.ok) return;
      away = 0;
      const said = new Uint8Array(await more.arrayBuffer());
      from = more.headers.get(FOLLOWS);
      if (said.length) await out.write(said); else if (quiet && !plain) await out.write(NOTHING);
      if (said.length || quiet) told = Date.now();
    }
  };
  ctx.waitUntil(goes().catch(() => { /* whoever asked has gone */ }).finally(() => { ends(); return out.close().catch(() => {}); }));
  return new Response(readable, { status, headers });
}
