// What this host does for nodes: a node the operator enrolled, somebody's own node.
//
// A node runs some of an application's components itself, so that it can go on answering when
// it cannot reach this host. Which components is each component's team's to say (`embed`), and
// the composition's to hold back; and where they name a condition, whether it holds is said by
// whichever component of the application answers it (conditions.ts). This file is the origin's
// side of that:
//
//   POST /{app}/_edge/bundle           the published composition, as whoever uses the node may know it,
//                                      and the artifacts embedded there, signed
//   POST /{app}/_edge/grant/{scope}    who a session is and which conditions hold for it, signed, for a
//                                      node that will not be able to ask; and a pass: who they are, for
//                                      whoever that node's person shows it to. The first time somebody
//                                      asks for anything there, it comes with their answer (`vouches`)
//   POST /{app}/_edge/replica          the stored state some reads touch, where its kind may be copied;
//                                      what is a person's own is signed for their device;
//                                      an enrolled node is told which passes were withdrawn
//   POST /{app}/_edge/enrolment        this host's word that a node is one the operator enrolled
//   POST /{app}/_edge/lease            numbers for an enrolled node to hand out while it is cut off
//   POST /{app}/_edge/times            how long the answers took an enrolled node gave by itself
//   POST /{app}/_edge/told             what was decided at a node without this host, several changes in one list (told.ts)
//   POST /{app}/_edge/asked            what a machine that was enrolled to ask systems outside is to ask for this host, which has no address for them:
//                                      { wait } is for how many milliseconds it waits for something, and { questions } is the answer, as
//                                      soon as there is one (questions.ts)
//   POST /{app}/_edge/takes            it has one of these, which changes something, and asks it now: { name }. 404: nobody waits for that any more,
//                                      and it does not
//   POST /{app}/_edge/answered         what it heard there: { name, heard }
//   POST /{app}/_edge/relay            requests another node made, carried here sealed by whoever could reach this host
//
// All but the last are answered to a node that signed what it asks, and to no one
// else; and one the operator removed is given this host's word that it was, and nothing more. (What was
// done there it may still hand in: it is kept for a person to look at, as it is where it comes by itself.)
//
// A node never activates anything. Activation is structural only, so what it produced is data:
// the published snapshot already holds every registration, route and view. A node takes that,
// and needs code only for the components embedded on it.
//
// What a node sends back is not state. It is the requests people made while it was cut off,
// each through the same route, as the same person, checked exactly as if it had been made here
// (index.ts, `replayed`). A node is in someone else's hands; nothing it computed is believed.
//
// With one exception, which a team opts into for a kind of record: one that is settled by
// merge (framework/core/src/merge.rs). An enrolled node, which the operator enrolled, sends its copy of
// such a record with the replica request, and it is merged into this host's.
//
// Which node may be given what is the core's to say (framework/core/src/nodes.rs). This gathers what
// the core names, has the registry sign it, and sends it.
import { always, ask, episodeOf, means } from "./core.ts";
import type { Answer, Asking, Copy, Heard as HeardOutside, Holder, Passed } from "./core.gen.ts";
import type { Theirs } from "./entity.ts";
import { atMost, away, unknown } from "./again.ts";
import { became, json, moving, written } from "./answers.ts";
import { released } from "./builds.ts";
import { b64, changesOf, COLLECTING, ledgerOf, newWatch, published, questionsOf, registry, timesOf, watchOf, within } from "./runtime.ts";
import type { Env } from "./runtime.ts";
import { ENROLMENT_MS } from "./registry.ts";
import type { Node, Registry } from "./registry.ts";
import { several } from "./several.ts";
import type { Contacts } from "./ledger.ts";
import { deviceIn, deviceOf, fleetOf, holdsOf, onDevice } from "./conditions.ts";
import { isAssistantToken } from "./tools.ts";
import { told } from "./told.ts";
import type { Device } from "./conditions.ts";

/** How long a person may go on working at a node that cannot reach this host, once it has
 *  said who they are: the life of an offline grant. */
const GRANT_MS = 12 * 3_600_000;
/** For how long a machine is kept that asks what there is to ask outside, at most. */
const WAITS_MS = 10_000;
const isHeard = (it: unknown): it is HeardOutside => { const { is, message } = (it ?? {}) as { is?: unknown; message?: unknown }; return (is === "answer" && "value" in (it as object)) || is === "nothing" || (is === "refusal" && typeof message === "string"); };

interface Deps {
  serve(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string): Promise<Response>;
  business(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string): Promise<Response>;
  subjectOf(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string): Promise<Asking>;
  /** Who that is, and nothing of what holds for them. */
  signedIn(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string): Promise<Asking>;
  tokenOf(request: Request): string;
  send(answer: Answer): Response;
  /** What whoever asked is told where it did not come to an answer. */
  failed(e: unknown): Response;
  /** What a change counted here in these records is taken back: a node counted it as well. */
  takesBack(env: Env, app: string, id: string, scopes: string[], names: string[]): Promise<void>;
}


/** Do something for each of many, some at a time, and give what came of it in their order. */
async function sideBySide<T, R>(all: T[], some: number, each: (one: T, i: number) => Promise<R>): Promise<R[]> {
  const out: R[] = new Array(all.length);
  let next = 0;
  await Promise.all(Array.from({ length: Math.min(some, all.length) }, async () => {
    for (let i = next++; i < all.length; i = next++) out[i] = await each(all[i], i);
  }));
  return out;
}

const scopeOf = (at: URL): string => decodeURIComponent(at.pathname.split("/").filter(Boolean)[1]);

/** What a node asked: which node it is, what the operator enrolled it as, if they did (somebody's
 *  own is not enrolled), and what it sent. */
interface Heard { key: string; enrolled: Node | null; device: Device; body: any }

/** Read what a node asks. One that did not sign it is told nothing; one the operator removed is
 *  told that, by this host's own word: a node lets go of what it holds for no other reason. */
async function heard(request: Request, env: Env, app: string, url: URL): Promise<Heard | Response> {
  const from = await signedBy(request, env, app, url);
  if (from instanceof Response) return from;
  const { key, enrolled, gone, text } = from;
  if (gone) return json({ error: { code: "REMOVED", message: "this node was removed from the application by its operator" }, gone }, 403);
  let said: any = {};
  try { said = JSON.parse(text || "{}") ?? {}; } catch { /* it sent nothing this reads */ }
  return { key, enrolled, device: deviceOf(key, enrolled), body: said };
}
/** Which node signed this, and what it sent. `gone`: this host's word that the operator removed it. */
async function signedBy(request: Request, env: Env, app: string, url: URL) {
  const key = request.headers.get("x-appd-node") ?? "", body = await request.text();
  const asked = { key, time: Number(request.headers.get("x-appd-time") ?? 0), method: request.method, path: url.pathname + url.search, body, signature: request.headers.get("x-appd-signature") ?? "" };
  if (!ask({ op: "nodeSigned", asked, now: Date.now() })) return json({ error: { code: "UNSIGNED", message: "a node signs what it asks: this is not signed by the key it names, or was a while ago" } }, 401);
  const { nodes, gone } = await fleetOf(env, app), word = gone.has(key) ? ask({ op: "gone", app, node: key, now: Date.now() }) : null;
  return { key, enrolled: nodes.get(key) ?? null, text: body, gone: word && { payload: word.payload, ...(await registry(env).signed(word.message)) } };
}

/** Who a session is, for a node that will have to know without asking: this host's signed word,
 *  for that node and no other, until it expires. What the person then does at the node is sent
 *  here later and checked again against whoever they are by then. */
async function wordOn(headers: Headers, node: string, env: Env, ctx: ExecutionContext, app: string, scope: string, url: URL, deps: Pick<Deps, "subjectOf" | "tokenOf">) {
  const asker = new Request(url, { headers }), token = deps.tokenOf(asker);
  // An assistant asks for the person who let it in, and is not them: with its token, nobody is there. The
  // node goes by this word for hours, whatever is asked of it, and not for what tools are for alone.
  if (isAssistantToken(token)) asker.headers.delete("authorization");
  const asking = await deps.subjectOf(asker, env, ctx, app, scope);
  const grant = ask({ op: "grant", app, scope, asking, node, now: Date.now(), lifeMs: GRANT_MS, token });
  // A pass: this host's word that the account is signed in on that device, for whoever the
  // device shows it to when neither can ask here (framework/core/src/present.rs). It names no
  // session. Given only where a component says who people are (elsewhere a subject is what
  // the request claims, and this host vouches for nobody's claim), and not to a device whose
  // passes were withdrawn.
  let pass = null;
  if (asking.subject && identified(app, scope) && !(await ledgerOf(env, app).withdrawn("node", node))) {
    const said = ask({ op: "pass", app, scope, subject: asking.subject, node, now: Date.now(), lifeMs: GRANT_MS });
    pass = { payload: said.payload, signature: (await registry(env).signed(said.message)).signature };
  }
  return { payload: grant.payload, ...(await registry(env).signed(grant.message)), pass };
}

/** A node asks for that word with what somebody asks through it, and has it with their answer:
 *  they do not wait for a question of its own. It is given once what they asked is done, which may
 *  have ended their session. Without it they have their answer all the same, and the node asks again. */
export const VOUCH = "x-appd-vouch";
async function vouches(made: Request, device: Device, env: Env, ctx: ExecutionContext, app: string, scope: string, url: URL, deps: Pick<Deps, "subjectOf" | "tokenOf">): Promise<string | null> {
  try { return b64(new TextEncoder().encode(JSON.stringify(await wordOn(made.headers, device.key, env, ctx, app, scope, url, deps)))); } catch { return null; /* it cannot be said right now */ }
}

/** With a change it passes on a node asks for its copies of what the change wrote, and of what the screen that comes with the answer
 *  read: if its connection is gone right after, whoever made the change sees it there all the same. They come behind the
 *  answer, in the same body, and this says how many bytes of it are the answer. What a node says here is what it takes itself for: `enrolled`,
 *  or its person's `own`. They are what it would have been given had it asked for them (`replica`), and it goes on to do that:
 *  nothing depends on their having come. Where they are many the answer goes without, for whoever is on a slow line. And so it does once a second has passed
 *  since the press: they are there after one or two thousandths of one, but not on a server that has much to do, and an answer that took long itself waits for nothing more. */
export const COPIES = "x-appd-copies";
const ALONG_MOST = 64, ALONG_BYTES = 32 * 1024, ALONG_MS = 1_000, ALONG_AFTER = 50;
/** Which records these are. */
export interface Along { wrote: Set<string>; read: Set<string>; since: number }
/** `since`: when the request came. */
export const goesAlong = (made: Request, since: number): Along | null => (made.headers.has(COPIES) && deviceIn(made) && !means(made).looks ? { wrote: new Set(), read: new Set(), since } : null);

async function copiesAlong({ wrote, read }: Along, made: Request, device: Device, env: Env, ctx: ExecutionContext, app: string, scope: string, url: URL, deps: Pick<Deps, "signedIn" | "tokenOf" | "send">): Promise<string | null> {
  const all = new Set([...wrote, ...read]), names = all.size > ALONG_MOST ? wrote : all;
  if (!names.size || names.size > ALONG_MOST) return null;
  const sessions: Sessions = { [scope]: Object.fromEntries(made.headers) };
  const node: Heard = { key: device.key, enrolled: (await fleetOf(env, app)).nodes.get(device.key) ?? null, device, body: null };
  const [holder, people] = await Promise.all([holderOf(node, made.headers.get(COPIES) === "enrolled", sessions, env, ctx, app, url, deps), usedBy(sessions, device, env, ctx, app, url, deps)]);
  if (holder instanceof Response) return null;
  const { entities, refused } = await copiesFor([...names], node.key, holder, people, env, app), { generation } = await published(env, app);
  const said = JSON.stringify({ generation, entities, refused });
  if (said.length <= ALONG_BYTES) return said;
  const less = JSON.stringify({ generation, entities: entities.filter(({ name }) => wrote.has(name)), refused });
  return less.length <= ALONG_BYTES ? less : null;
}

/** An answer with what the node that asked for it wants besides: this host's word on who asked, and copies. */
export async function forNode(answer: Response, along: Along | null, made: Request, env: Env, ctx: ExecutionContext, app: string, scope: string, url: URL, deps: Pick<Deps, "signedIn" | "subjectOf" | "tokenOf" | "send">): Promise<Response> {
  const device = made.headers.has(VOUCH) || along ? deviceIn(made) : null;
  if (!device || answer.webSocket) return answer;
  const [word, copies] = await Promise.all([
    made.headers.has(VOUCH) ? vouches(made, device, env, ctx, app, scope, url, deps) : null,
    along && answer.ok ? atMost(Math.max(ALONG_AFTER, along.since + ALONG_MS - Date.now()), copiesAlong(along, made, device, env, ctx, app, scope, url, deps).catch(() => null)) : null,
  ]);
  if (word) answer.headers.set("x-appd-vouched", word);
  if (!copies) return answer;
  const said = await answer.text(), type = answer.headers.get("content-type") ?? "application/json";
  return written(said + copies, type, answer.status, { ...Object.fromEntries(answer.headers), [COPIES]: String(new TextEncoder().encode(said).byteLength) });
}

type Sessions = Record<string, Record<string, string>>;
/** A session a node sent, as the headers whoever has it would send, on that device. */
const as = (sessions: Sessions, scope: string, device: Device): Headers =>
  onDevice(new Headers(Object.entries(sessions[scope] ?? {}).filter(([name, value]) => ["authorization", "x-subject"].includes(name.toLowerCase()) && typeof value === "string")), device);

/** What holds for a node, in every scope where anything depends on a condition, with the
 *  sessions it has. */
async function heldFor(env: Env, ctx: ExecutionContext, url: URL, app: string, device: Device, sessions: Sessions, deps: Pick<Deps, "signedIn" | "tokenOf"> | null): Promise<Record<string, string[]>> {
  await published(env, app);
  const held: Record<string, string[]> = {};
  await sideBySide(ask({ op: "conditional", app, now: Date.now() }), 8, async (scope) => {
    let session: string | null = null, subject: string | null = null;
    if (deps && sessions[scope]) {
      const request = new Request(url, { headers: as(sessions, scope, device) });
      const token = deps.tokenOf(request);
      session = token && !isAssistantToken(token) ? token : null;
      ({ subject } = await deps.signedIn(request, env, ctx, app, scope));
    }
    const holds = await holdsOf(env, ctx, app, scope, { session, subject, device }, true);
    if (holds.length) held[scope] = holds;
  });
  return held;
}

/** Has the scope a component that says who people are? Where it has none, a request is from
 *  whoever it says it is from. */
const identified = (app: string, scope: string): boolean => !!always({ op: "identity", app, scope, now: Date.now() });

/** Who is asking, by what it can prove: the scopes the operator enrolled its key for, or null
 *  (every scope, and nothing private) for a node nobody enrolled, and what holds for it.
 *  `expects`: it says it was enrolled, and is refused if it was not. */
async function holderOf(node: Heard, expects: boolean, sessions: Sessions, env: Env, ctx: ExecutionContext, app: string, url: URL, deps: Pick<Deps, "signedIn" | "tokenOf" | "send">): Promise<Holder | Response> {
  const placing = ask({ op: "place", expects, enrolled: node.enrolled });
  return placing.refused ? deps.send(placing.refused) : { scopes: placing.scopes, asks: placing.asks, held: await heldFor(env, ctx, url, app, node.device, sessions, deps) };
}

/** The scopes that this node was enrolled for once and is not any more. What it did there before it heard of that is still taken. */
const leftBy = (node: Node | null): string[] => Object.keys(node?.left ?? {});
/** What a node wrote in a scope before that was taken from it: its copies of the records settled by merge there are merged into this host's,
 *  for nobody else has what it counted, and it is given nothing for them. `into`: the records that have it now. `not`: those that could not
 *  take it, which the node is not to let go of. */
async function handedIn(docs: Map<string, Theirs>, holder: Holder, left: string[], env: Env, app: string): Promise<{ into: string[]; not: Set<string> }> {
  const names = left.length ? [...docs.keys()].filter((name) => left.includes(name.split("/")[1] ?? "")) : [], not = new Set<string>();
  if (!names.length) return { into: [], not };
  const { allowed } = ask({ op: "copies", app, holder: { ...holder, scopes: left }, subjects: [], names }), into = allowed.filter((copy) => copy.merge).map((copy) => ({ copy, brought: docs.get(copy.name)! }));
  await sideBySide(into, 16, async ({ copy, brought }) => {
    try { await env.ENTITY.get(env.ENTITY.idFromName(copy.name)).copy({ app, episode: episodeOf(app, copy.episode), kind: copy.kind, live: true, merge: copy.merge }, copy.id, brought); } catch (e) {
      if (away(e)) throw e;
      not.add(copy.name);
    }
  });
  return { into: into.map(({ copy }) => copy.name).filter((name) => !not.has(name)), not };
}

/** Who is using a node, with these sessions. Someone a scope only takes at their word (it has no identity
 *  component) is nobody to a scope that has one: what is kept there is given to the
 *  people that component knows (`known`). */
interface People { subjects: Set<string>; known: Set<string> }
async function usedBy(sessions: Sessions, device: Device, env: Env, ctx: ExecutionContext, app: string, url: URL, deps: Pick<Deps, "signedIn">): Promise<People> {
  const subjects = new Set<string>(), known = new Set<string>();
  for (const scope of Object.keys(sessions)) {
    const who = await deps.signedIn(new Request(url, { headers: as(sessions, scope, device) }), env, ctx, app, scope);
    if (!who.subject) continue;
    subjects.add(who.subject);
    if (identified(app, scope)) known.add(who.subject);
  }
  return { subjects, known };
}

/** This host's copies of these records for a node: of the ones whose kind the core says may be copied to it. `refused`: the others, and
 *  what is not there any more. `brought`: the node's own copies of those that are settled by merge. */
type Copied = { name: string; schema: number | null; state: unknown[]; vouched?: { payload: string; signature: string } };
async function copiesFor(names: string[], node: string, holder: Holder, { subjects, known }: People, env: Env, app: string, brought: Map<string, Theirs> = new Map()): Promise<{ entities: Copied[]; refused: string[] }> {
  const refused: string[] = [], allowed: Copy[] = [];
  for (const scoped of [true, false]) {
    const some = names.filter((name) => identified(app, name.split("/")[1] ?? "") === scoped);
    const copies = ask({ op: "copies", app, holder, subjects: [...(scoped ? known : subjects)], names: some });
    allowed.push(...copies.allowed); refused.push(...copies.refused);
  }
  const copied = await sideBySide(allowed, 16, async (copy) => {
    try {
      // Settled by merge, and this is an enrolled node: its copy is merged into this host's,
      // and it is given the record, not only what the record reads as.
      const stub = env.ENTITY.get(env.ENTITY.idFromName(copy.name));
      const it = await stub.copy({ app, episode: episodeOf(app, copy.episode), kind: copy.kind, live: true, merge: copy.merge }, copy.id, copy.merge ? brought.get(copy.name) ?? null : null);
      // Never touched here: it exists as an empty thing, and the node may be the first to
      // write it. Unless whose it is has to be read from it: then there is nothing to give.
      if (!it) return copy.owner ? null : { name: copy.name, schema: null, state: [] };
      // (What follows a change is run by an enrolled node, while it is cut off.)
      const { owed, ...rest } = it, had = holder.scopes === null ? rest : { ...rest, owed: owed ?? undefined };
      // A device is given a record that belongs to someone only if its own state names
      // one of the people signed in on that device.
      let of = copy.of ?? null;
      if (copy.owner) {
        of = ask({ op: "ownerOf", state: had.state, path: copy.owner });
        if (!of || !(identified(app, copy.scope) ? known : subjects).has(of)) return null;
      }
      // What is a person's own is signed for their device: this copy, for that device and
      // that person. The device can then show it to someone who cannot ask here.
      if (!of) return { name: copy.name, ...had };
      const { payload, message } = ask({ op: "record", app, name: copy.name, schema: had.schema, state: had.state, node, subject: of, now: Date.now() });
      return { name: copy.name, ...had, vouched: { payload, message } };
    } catch (e) {
      // Not being able to read it now is not a no: the node would let go of what it holds. (A version that cannot read what
      // is stored here, or what the node brought, was released by force: nothing is said of the record.)
      if (away(e)) throw e;
      return undefined;
    }
  });
  const own = copied.filter((one) => one && "vouched" in one) as { vouched: { payload: string; message: string } }[];
  const signed = await several<Registry>()(registry(env), own.map(({ vouched }) => ["signed", vouched.message] as const));
  own.forEach((one, i) => { (one as any).vouched = { payload: one.vouched.payload, signature: signed[i]!.signature }; });
  refused.push(...allowed.filter((_, i) => copied[i] === null).map((copy) => copy.name));
  return { entities: copied.filter((one) => one != null) as Copied[], refused };
}

/** What a node calls itself, as it says when it asks: anybody may say anything, so it is
 *  kept short and plain. */
const saysOf = (said: unknown, most = 80): string | null => (typeof said === "string" ? said : "").replace(/[^\x20-\x7e]/g, "").trim().slice(0, most) || null;

/** What of an application is embedded where: the nodes the operator enrolled and the ones
 *  that asked and are somebody's own, what a node of each holds, and what it cannot do while
 *  it is cut off. What a node holds is the core's to say (framework/core/src/nodes.rs, `holding`), by
 *  what holds for it with nobody signed in: for a node nobody enrolled, and for each of the
 *  enrolled ones, those that hold the same together. Where no node is enrolled, it is said for
 *  one that would hold every scope. */
export async function embedsOf(env: Env, ctx: ExecutionContext, app: string) {
  const snap = await published(env, app), here = new URL("http://origin/");
  const enrolled = [...(await fleetOf(env, app)).nodes.values()];
  const asked = (await ledgerOf(env, app).contacts(Date.now())) as Contacts;
  const own = ask({ op: "holding", app, holder: { scopes: null, held: await heldFor(env, ctx, here, app, { key: "", name: null, registered: false }, {}, null) } });
  const sets = new Map<string, { holder: Holder; nodes: string[] }>();
  const sorted = [...enrolled].sort((a, b) => a.name.localeCompare(b.name));
  const held = await sideBySide(sorted, 8, (node) => heldFor(env, ctx, here, app, deviceOf(node.key, node), {}, null));
  sorted.forEach((node, i) => {
    const scopes = [...new Set(node.scopes)].sort(), asks = [...new Set(node.asks)].sort(), key = JSON.stringify([scopes, asks, Object.entries(held[i]).sort()]);
    const set = sets.get(key) ?? { holder: { scopes, asks, held: held[i] }, nodes: [] as string[] };
    set.nodes.push(node.name);
    sets.set(key, set);
  });
  if (!sets.size) sets.set("", { holder: { scopes: Object.keys(own.parts), held: await heldFor(env, ctx, here, app, { key: "", name: null, registered: true }, {}, null) }, nodes: [] });
  return {
    app, generation: snap.generation,
    enrolled: {
      nodes: enrolled.map((node) => ({ name: node.name, key: node.key, scopes: node.scopes, ...(node.asks?.length ? { asks: node.asks } : {}), ...(node.alone ? { alone: node.alone } : {}), ...(asked.enrolled[node.key] ?? { says: null, has: null, first: null, asked: null }) })).sort((a, b) => a.name.localeCompare(b.name)),
      holds: [...sets.values()].map(({ holder, nodes }) => ({ ...ask({ op: "holding", app, holder }), scopes: holder.scopes, nodes })),
    },
    own: { nodes: asked.own, holds: own },
  };
}

export async function edge(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, p: string[], deps: Deps): Promise<Response> {
  const method = request.method;
  // Requests a node made while it could reach another node and not this host: see below. They
  // are carried by whoever could, and each is signed by the node that made it.
  if (p[0] === "relay" && method === "POST") return relay(request, env, ctx, url, app, deps);
  if (p[0] === "told" && p.length === 1 && method === "POST") {
    const from = await signedBy(request, env, app, url);
    if (from instanceof Response) return from;
    const outcomes = await told(from.text, url, app, { send: deps.send, does: (one, at) => deps.business(one, env, ctx, at, app, scopeOf(at), within(at)).catch(deps.failed) });
    return outcomes instanceof Response ? outcomes : json({ became: outcomes, ...(from.gone && { gone: from.gone }) });
  }

  if (method !== "POST" || !["bundle", "grant", "enrolment", "replica", "lease", "times", "asked", "takes", "answered"].includes(p[0])) return json({ error: { code: "NOT_FOUND", message: `no node operation ${method} ${url.pathname}` } }, 404);
  const node = await heard(request, env, app, url);
  if (node instanceof Response) return node;

  // What a node needs to run its part: the published structure as it may know it, the
  // configuration of the components it is given and of no other, and their artifacts. It says
  // what it has: `have`, a generation, and `listed`, what else it was told with that; the
  // digests it knows; what it calls itself; and the sessions of whoever is using it.
  if (p[0] === "bundle") {
    const said = node.body as { enrolled?: boolean; have?: number | null; listed?: string | null; scopes?: string[]; known?: string[]; says?: string | null; problem?: string | null; pages?: boolean; sessions?: Sessions };
    const holder = await holderOf(node, said.enrolled === true, said.sessions ?? {}, env, ctx, app, url, deps);
    if (holder instanceof Response) return holder;
    const wanted = ask({ op: "wanted", app, holder, key: node.key, nodes: [...(await fleetOf(env, app)).nodes.values()], pages: said.pages !== false });
    // Note that it asked, what it calls itself, which composition it says it has, and what is wrong there, of one that is enrolled: what
    // `appd embeds` shows. Not being able to note it is no reason to refuse a node what it runs.
    const has = Number.isInteger(said.have) ? said.have! : null;
    const noted = ledgerOf(env, app).contact(node.key, holder.scopes !== null, saysOf(said.says), has, Date.now(), holder.scopes === null ? null : saysOf(said.problem, 500)).catch(() => undefined);
    // (That it is enrolled for other scopes is news too where nothing runs there. An older appd does not say which it has.)
    const scoped = !Array.isArray(said.scopes) || JSON.stringify(said.scopes) === JSON.stringify(holder.scopes);
    if (has === wanted.generation && said.listed === wanted.listed && scoped) { await noted; return json({ current: true }); }
    const known = new Set(Array.isArray(said.known) ? said.known : []);
    const [shipped, trust, seal] = await several<Registry>()(registry(env), [["shipped", wanted.digests], ["trustOf", app], ["sealKey"]]);
    const artifacts = await sideBySide(shipped, 8, async (one) => ({ ...one, wasm: known.has(one.digest) ? null : b64((await released(env, one.digest)).bytes) }));
    const bundle = ask({ op: "bundle", app, holder, trust: trust as any, artifacts, nodes: wanted.peers, seal });
    const [signed] = await Promise.all([registry(env).signed(bundle.message), noted]);
    return json({ payload: bundle.payload, ...signed });
  }

  if (p[0] === "grant") {
    const scope = p[1];
    if (!scope) return json({ error: { code: "BAD_GRANT", message: "a grant is for one scope: /_edge/grant/{scope}" } }, 400);
    return json(await wordOn(onDevice(request.headers, node.device), node.key, env, ctx, app, scope, url, deps));
  }

  // This host's word that a node is one the operator enrolled, and for which scopes: what an
  // enrolled machine shows somebody's own node, so the device knows who it is showing itself to.
  // How long it is good for is also how long the node goes on without this host.
  if (p[0] === "enrolment") {
    if (!node.enrolled) return json({ error: { code: "NOT_ENROLLED", message: "a node is enrolled by the operator, and signs what it asks" } }, 403);
    const said = ask({ op: "enrolment", app, node: node.enrolled, now: Date.now(), lifeMs: node.enrolled.alone ?? ENROLMENT_MS });
    return json({ payload: said.payload, ...(await registry(env).signed(said.message)) });
  }

  // What it measured while it answered by itself (framework/core/src/times.rs), numbered, so that it is
  // added once. Only a machine the operator enrolled is asked: anybody else's could claim any
  // number of answers. The core says what of it is believed.
  if (p[0] === "times") {
    if (!node.enrolled) return json({ error: { code: "NOT_ENROLLED", message: "only what a node measured is taken that the operator enrolled" } }, 403);
    const handed = ask({ op: "timesHanded", said: node.body, node: node.key, scopes: [...node.enrolled.scopes, ...leftBy(node.enrolled)], now: Date.now() });
    if (!handed) return json({ error: { code: "BAD_TIMES", message: "what a node measured is { as, n, rows }" } }, 400);
    await timesOf(env, app).take(handed.who, handed.n, handed.rows);
    return json({});
  }

  // What this host has it ask outside. It is believed about what it heard, and only of what it was given to ask.
  if (p[0] === "asked" || p[0] === "takes" || p[0] === "answered") {
    if (!node.enrolled?.asks?.length) return json({ error: { code: "NOT_ENROLLED", message: "only a machine that the operator enrolled to ask a system outside is given something to ask" } }, 403);
    const questions = questionsOf(env, app, node.key), { wait, name, heard } = node.body as { wait?: number; name?: string; heard?: HeardOutside };
    // (An older appd, while servers are given a new one, has no such object.)
    const cannot = () => moving(), was = (waited: boolean) => (waited ? json({}) : json({ error: { code: "NOT_ASKED", message: "nobody waits for this here: it is asked again, if it still matters" } }, 404));
    if (p[0] === "takes") return typeof name === "string" ? questions.takes(name).then(was, cannot) : json({ error: { code: "BAD_ANSWER", message: "what a machine takes is { name }" } }, 400);
    if (p[0] === "answered") {
      if (typeof name !== "string" || !isHeard(heard)) return json({ error: { code: "BAD_ANSWER", message: "what a machine heard is { name, heard }" } }, 400);
      return questions.answered(name, heard).then(was, cannot);
    }
    return questions.asked(Math.min(Math.max(Number(wait) || 0, 0), WAITS_MS)).then((some: Passed[]) => json({ questions: some }), cannot);
  }

  // A copy of stored state. The node says which reads it wants to be able to answer by itself,
  // and as whom; this host makes those reads, notes every entity they touch, and hands over
  // the ones whose kind the core says may be copied to that node. `entities`: what else it
  // wants a copy of. `holds`: what an enrolled node holds and wants no copy of, only to be told
  // which of it it may no longer hold.
  if (p[0] === "replica") {
    const body = node.body as { enrolled?: boolean; sessions?: Sessions; reads?: { scope: string; path: string }[]; entities?: string[]; holds?: string[]; docs?: ({ name: string } & Theirs)[]; unsent?: Record<string, string[]> };
    const sessions = body.sessions ?? {};
    const holder = await holderOf(node, body.enrolled === true, sessions, env, ctx, app, url, deps);
    if (holder instanceof Response) return holder;
    await published(env, app);
    const people = await usedBy(sessions, node.device, env, ctx, app, url, deps);
    const collector = newWatch(COLLECTING + crypto.randomUUID());
    await watchOf(env, app, collector).collect(collector);
    await sideBySide((body.reads ?? []).slice(0, 200), 8, async (read, n) => {
      const headers = as(sessions, read.scope, node.device);
      headers.set("x-watch", `${collector}/${n}`);
      const target = new URL(`/${encodeURIComponent(app)}/${encodeURIComponent(read.scope)}${read.path.startsWith("/") ? "" : "/"}${read.path}`, url);
      await deps.serve(new Request(target, { headers }), env, ctx, target, app, read.scope, within(target)).catch(() => null);
    });
    const names = [...new Set<string>([...(await watchOf(env, app, collector).collected(collector)), ...(body.entities ?? []).slice(0, 2000)])];
    const docs = new Map((body.docs ?? []).map((one) => [one.name, one])), left = holder.scopes === null ? [] : leftBy(node.enrolled);
    const { into, not: keeps } = await handedIn(docs, holder, left, env, app);
    const { entities, refused } = await copiesFor(names, node.key, holder, people, env, app, docs);
    if (holder.scopes !== null && body.holds?.length) refused.push(...ask({ op: "copies", app, holder, subjects: [], names: body.holds }).refused);
    // What it brought has changes in it that another node did, and it does not know whether that one ever said so here: it may have broken
    // for good. Where somebody asked here for the same one meanwhile, the count of the node that did it stands, and this host's
    // own goes. Of one that nobody has asked for here yet the node says so again the next time.
    const unheard: string[] = [];
    if (holder.scopes !== null && body.unsent) {
      const scopes = [...holder.scopes, ...left], came = new Set([...into, ...entities.filter((one) => "doc" in one).map(({ name }) => name)]), said = new Map(Object.entries(body.unsent).slice(0, 2000));
      await sideBySide([...Map.groupBy(said.keys(), (id) => `${changesOf(env, app, id).id}`).values()], 8, async (ids: string[]) => {
        // (An older appd, while servers are given a new one, does not know the question: the node says it again.)
        const { here, not } = (await changesOf(env, app, ids[0]).askedHere(ids).catch((e: unknown) => { if (unknown(e)) return { here: [], not: ids }; throw e; })) as { here: string[]; not: string[] };
        unheard.push(...not);
        await sideBySide(here, 8, async (id) => {
          const names = said.get(id)!;
          if (names.every((name) => came.has(name))) await deps.takesBack(env, app, id, scopes, names); else unheard.push(id);
        });
      });
    }
    // An enrolled node is told, each time, which passes were withdrawn lately: if it is cut off
    // after this, it refuses those by itself. Older ones have run out since.
    let withdrawn = null;
    if (holder.scopes !== null) {
      const since = Date.now() - GRANT_MS - 2 * 3_600_000;
      const said = ask({ op: "withdrawn", app, node: node.key, withdrawn: await ledgerOf(env, app).lately(since), now: Date.now() });
      withdrawn = { payload: said.payload, signature: (await registry(env).signed(said.message)).signature };
    }
    // The composition as it is now, not as it was when the node asked: a version that came meanwhile may have stored something of
    // this in its own form, and the node gets that version before it takes the copies.
    return json({ generation: (await published(env, app)).generation, entities, refused: refused.filter((name) => !keeps.has(name)), withdrawn, ...(unheard.length && { unheard }) });
  }

  // Numbers for an enrolled node to hand out while it cannot ask for the next one: blocks of
  // the sequences of the components embedded on it, written down as that node's.
  const body = node.body as { keys?: string[]; sessions?: Sessions };
  const holder = await holderOf(node, true, body.sessions ?? {}, env, ctx, app, url, deps);
  if (holder instanceof Response) return holder;
  const sequences = ask({ op: "sequences", app, holder });
  const blocks = [];
  for (const key of [...new Set(body.keys ?? [])].slice(0, 50)) {
    if (sequences[key]) blocks.push(await ledgerOf(env, app).lease(key, node.key, sequences[key]));
  }
  const lease = ask({ op: "lease", app, node: node.key, blocks });
  return json({ payload: lease.payload, ...(await registry(env).signed(lease.message)) });
}

/** Requests a node made while it could reach another node and not this host. Whoever
 *  carried them could not read them: each was sealed for this host's key. Each is the
 *  request its node would have sent itself, signed by that node, and goes the same way:
 *  through the same route, as the same person, once. What became of it goes back sealed
 *  for the node that made it. Anyone may carry: a carrier is trusted with nothing. */
async function relay(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, deps: Deps): Promise<Response> {
  const body = (await request.json().catch(() => ({}))) as { sealed?: string[] };
  const sealed = (Array.isArray(body.sealed) ? body.sealed : []).filter((one) => typeof one === "string").slice(0, 200);
  const opened = await registry(env).unsealed(sealed);
  const outcomes: (string | null)[] = [];
  // One that this host can make nothing of keeps none of the others back. Whoever made it has it still.
  for (const text of opened) {
    try { outcomes.push(text ? await carried(text) : null); }
    catch (e) { if (away(e)) throw e; outcomes.push(null); }
  }
  return json({ outcomes });

  async function carried(text: string): Promise<string | null> {
    const made = JSON.parse(text) as { id?: string; method?: string; path?: string; headers?: Record<string, string>; body?: string; under?: string } | null;
    const node = made?.headers?.["x-appd-node"];
    const target = made?.path ? new URL(made.path, url) : null;
    const parts = target ? target.pathname.split("/").filter(Boolean).map(decodeURIComponent) : [];
    // Not sealed for this host, or not a request of this application made at a node.
    if (!made || !target || !node || !made.id || !made.under || made.headers?.["x-appd-replay"] !== made.id || parts[0] !== app || parts.length < 2 || parts[1].startsWith("_") || !made.method || means({ method: made.method }).looks) return null;
    const response = await deps.business(new Request(target, { method: made.method, headers: onDevice(new Headers(made.headers), null), body: made.body || undefined }), env, ctx, target, app, parts[1], within(target));
    // Not known yet: whoever made it has it still.
    const state = became(response);
    if (!state) return null;
    // Signed, so the node knows it is this host's word; sealed under the key the node put in with
    // its request, so only that node reads it.
    const outcome = ask({ op: "outcome", id: made.id, status: response.status, state, answer: await response.text(), counted: response.headers.get("x-appd-counted") });
    const signed = JSON.stringify({ payload: outcome.payload, ...(await registry(env).signed(outcome.message)) });
    return ask({ op: "sealAnswer", under: made.under, id: made.id, text: signed, salt: b64(crypto.getRandomValues(new Uint8Array(32))) });
  }
}
