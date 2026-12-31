// The application host. Deployed once; it knows nothing about any business domain.
//
//   /_admin/...            nothing here: the management API has a door of its own (manage.ts)
//   /{app}/{scope}/...     business requests, routed by the published composition to whichever
//                          component currently claims the route
//
//   /{app}/{scope}/_watch  a WebSocket that says when what a client read has changed
//   /{app}/_edge/...       what a node (an enrolled node, somebody's own node) asks: see edge.ts
//   /{app}/{scope}/_mcp/{shell}, /{app}/_oauth/..., /.well-known/...
//                          tools for assistants, and the assistants let in: see tools.ts
//
// This file hears a request and sends its answer. What happens in between is decided by the
// core (framework/core/, Rust, the one WebAssembly module this host loads): which route serves it, who
// may use it, which side of a split component they get, what the answer looks like, whether a
// request made at a node may be applied. Who a request is from is decided where it enters: a
// scope with an identity component believes only that component; a scope without one believes
// the `x-subject` header, which is for applications without a login and for tests.
import { WorkerEntrypoint } from "cloudflare:workers";
import { always, ask, episodeOf, means } from "./core.ts";
import type { Answer, AskedOutside, Asking, Closed, Opened, Presenter, Ran, SteerAsked } from "./core.gen.ts";
import { away, nap, why } from "./again.ts";
import type { Why } from "./again.ts";
import { says } from "./logs.ts";
import { allChanges, ALONG, cameBy, changesOf, COLLECTING, gathers, goesBy, ledgerOf, looks, moved, newFollow, newWatch, note, originKey, published, reading, ready, registry, remembered, running, stopped, supervisor, unb64, watchOf, within } from "./runtime.ts";
import type { Env, Handing } from "./runtime.ts";
import { answer, became, json, misdirected, moving, notAStep, pack, packing, parted, sentBefore, shown, unfinished, UNTOLD, written } from "./answers.ts";
import { beginsAfter, piece, shared } from "./builds.ts";
import { DEVICE, deviceIn, deviceOf, fleetOf, holdsOf, onDevice } from "./conditions.ts";
import { COPIES, edge, forNode, goesAlong, VOUCH } from "./edge.ts";
import type { Along } from "./edge.ts";
import { added, halfKnown, stays, TIMED, TRIED_MS, UNNAMED } from "./changes.ts";
import type { Brought, Replayed, Said, Sent, Tally } from "./changes.ts";
import type { Contacts } from "./ledger.ts";
import type { Node } from "./registry.ts";
import { doneBesides, leftOver, owed, undo } from "./outside.ts";
import type { Undo } from "./outside.ts";
import { begins, ends } from "./ahead.ts";
import { FOLLOWS, goesOn } from "./follows.ts";
import { together } from "./together.ts";
import { inTurn } from "./turns.ts";
import { FOLLOWER, NEW_WATCH } from "./watch.ts";
import { arrived, measured, timesFrom, wholeOf } from "./times.ts";
import type { Served } from "./times.ts";
import { carrying } from "./taken.ts";
import { assistantAsking, heldTo, isAssistantToken, mcp, oauth, useTool, wellKnown } from "./tools.ts";

export { Management } from "./manage.ts";
export { Supervisor } from "./supervisor.ts";
export { Registry } from "./registry.ts";
export { Assistants } from "./assistants.ts";
export { EntityHost, Remains } from "./entity.ts";
import { call, called } from "./context.ts";
import type { Says } from "./remembered.ts";
export { ComponentContext } from "./context.ts";
export { Watch } from "./watch.ts";
export { Changes } from "./changes.ts";
export { Ledger } from "./ledger.ts";
export { Clock } from "./clock.ts";
export { Times } from "./times.ts";
export { Questions } from "./questions.ts";

/** An answer the core made, sent. */
const send = (a: Answer, more: Record<string, string> = {}) => written(a.body, a.type, a.status, { ...a.headers, ...more });

/** A request as whoever is outside asked it. What has the certificate stands before this host and says in `X-Forwarded-Proto` that it was
 *  asked over HTTPS; where two hand on to each other, each may have added its word ("https, http"), and the first is the outer one's.
 *  Null: that is neither. */
const outside = (request: Request): Request | null => {
  const how = request.headers.get("x-forwarded-proto")?.split(",")[0].trim().toLowerCase();
  if (!how || request.url.startsWith(`${how}://`)) return request;
  return how === "https" || how === "http" ? new Request(request.url.replace(/^https?/i, how), request) : null;
};

const BROWSERS = ask({ op: "browsers" });
export default {
  async fetch(request: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
    const answer = await answered(request, env, ctx), word = request.headers.has("x-appd-replay") && became(answer);
    return shown(answer, word ? [...BROWSERS, ["x-appd-replay", word]] : BROWSERS, request.headers);
  },
};
async function answered(sent: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
  const not = misdirected(sent, (said) => ask({ op: "isHost", said }));
  if (not) return not;
  let request = outside(sent);
  if (!request) return json({ error: { code: "BAD_REQUEST", message: "X-Forwarded-Proto says neither http nor https" } }, 400);
  const from = Date.now(), url = new URL(request.url);
  // What this host notes on a request is not for whoever sends it to say.
  if (request.headers.has(DEVICE)) request = new Request(request, { headers: onDevice(request.headers, null) });
  // Whoever sent it may be tracing too. workerd begins a trace of its own for what arrives:
  // the sender's is written down in it.
  note({ place: env.PLACE, trace: request.headers.get("traceparent")?.split("-")[1], key: request.headers.get("idempotency-key") ?? request.headers.get("x-appd-replay") });
  try {
    if (request.body) {
      const may = ask({ op: "carries", path: url.pathname }), came = await carrying(request, may);
      if (!came) return send(may.refusal);
      request = came;
    }
    const parts = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);
    if (parts[0] === "_health") return json({ ok: true });
    // An application's own: the load balancer sends it where the application lives, so that a
    // building's machine knows when that is there again, and not just anything.
    if (parts.length === 2 && !parts[0].startsWith("_") && parts[1] === "_health") return json({ ok: true });
    // Ready once whoever started this host has published the artifacts it starts with, and this thread has loaded what runs here.
    if (parts[0] === "_ready") { const is = await ready(env); return json({ ready: is }, is ? 200 : 503); }
    if (parts[0] === "_admin") return json({ error: { code: "NOT_FOUND", message: "the management API is not here: it has a port of its own" } }, 404);
    if (parts[0] === ".well-known" || (parts[1] === ".well-known" && !parts[0].startsWith("_"))) return await wellKnown(env, url);
    if (parts.length === 3 && !parts[0].startsWith("_") && parts[1] === "_oauth") return await oauth(request, env, ctx, url, parts[0], parts[2], front);
    if (parts.length >= 2 && !parts[0].startsWith("_") && parts[1] === "_steer") return await steering(request, env, url, parts[0], parts.slice(2));
    if (parts.length >= 2 && !parts[0].startsWith("_") && parts[1] === "_edge") {
      return await edge(request, env, ctx, url, parts[0], parts.slice(2), { serve, business, subjectOf, signedIn, tokenOf, send, failed, takesBack });
    }
    // Several changes at once (together.ts), each as if it had come to its own address.
    if (parts.length === 2 && !parts[0].startsWith("_") && parts[1] === TOGETHER && request.method === "POST") {
      const made = await madeOn(request, env, parts[0], url);
      if (made instanceof Response) return made;
      const along = goesAlong(made, from);
      return await together(made, url, parts[0], {
        send, does: (one, at, scope) => business(one, env, ctx, at, parts[0], scope, within(at), undefined, along).catch(failed),
        whole: (answer, scope) => forNode(answer, along, made, env, ctx, parts[0], scope, url, { signedIn, subjectOf, tokenOf, send }),
      });
    }
    if (parts.length >= 2 && !parts[0].startsWith("_")) {
      // On which device it was made, if one signed it: a node passes on what people ask through it.
      const made = await madeOn(request, env, parts[0], url);
      if (made instanceof Response) return made;
      const along = goesAlong(made, from), answer = await business(made, env, ctx, url, parts[0], parts[1], within(url), from, along);
      return await forNode(answer, along, made, env, ctx, parts[0], parts[1], url, { signedIn, subjectOf, tokenOf, send });
    }
    return json({ error: { code: "NOT_FOUND", message: "use /{app}/{scope}/..." } }, 404);
  } catch (e) { return failed(e); }
}
/** What whoever asked is told where it did not come to an answer. */
function failed(e: unknown): Response {
  if (e instanceof URIError) return json({ error: { code: "BAD_REQUEST", message: "this address cannot be read" } }, 400);
  if (e instanceof Untold) return send(ask({ op: "askAgain" }));
  return away(e) ? moving(why(e)) : json({ error: { code: "INTERNAL", message: (e as Error).message ?? String(e) } }, 500);
}
/** Where several changes come in one request: outside every scope, for a component may serve any address within one (framework/core/src/together.rs). */
const TOGETHER = "_together";

/** Another application's component looks at the releases of this one, or steers them, as far as
 *  this one's operator let it (framework/core/src/steer.rs). Its host signed what it asks.
 *
 *    POST /{app}/_steer/look                              { minutes?, step?, within? }
 *    POST /{app}/_steer/{scope}/{component}/{variant}     { do: "share" | "pull" | "promote", ... } */
async function steering(request: Request, env: Env, url: URL, app: string, p: string[]): Promise<Response> {
  const said = (name: string) => request.headers.get(name) ?? "", body = await request.text();
  const asked: SteerAsked = { key: said("x-appd-key"), time: Math.floor(Number(said("x-appd-time"))) || 0, name: said("idempotency-key"), component: said("x-appd-component"), person: said("x-appd-person"), host: url.host, path: url.pathname + url.search, body, signature: said("x-appd-signature") };
  if (request.method !== "POST" || !(p.length === 3 || (p.length === 1 && p[0] === "look"))) return json({ error: { code: "NOT_FOUND", message: `nothing here is steered with ${request.method} ${url.pathname}` } }, 404);
  if (p.length === 3) {
    const did = await supervisor(env, app).steer(app, asked, p[0], p[1], p[2]), said = answer(did);
    // (Whoever asks takes a 409 to say that this same question is being answered right now, and asks again: `heard` in framework/core/src/outside.rs.)
    return said.status === 409 ? json(did, 422) : said;
  }
  const { known, look, nodes: may, releases } = await supervisor(env, app).look(app, asked);
  if (!known) return json({ error: { code: "FORBIDDEN", message: `"${app}" lets in no such component` } }, 403);
  let wants: any = {};
  try { wants = JSON.parse(body) ?? {}; } catch { /* nothing in particular */ }
  const minutes = Number(wants.minutes) || 60, step = Number(wants.step) || 0, at = Date.now(), from = at - minutes * 60_000;
  const says: Record<string, Record<string, string>> = {}, snap = await published(env, app);
  // The enrolled nodes, for one that may see them. Null: it may not, which is not that there are none.
  const seen = may.length ? Promise.all([fleetOf(env, app), ledgerOf(env, app).contacts(at)]).then(([{ nodes }, contacts]) => ask({ op: "nodesSeen", may, enrolled: [...nodes.values()], contacts: (contacts as Contacts).enrolled, generation: snap.generation })) : null;
  for (const ep of Object.values(snap.episodes)) if (ep.counts && look.includes(ep.family)) Object.assign(says[ep.family] ??= {}, ep.counts);
  const [counts, times, nodes] = await Promise.all([Promise.all(allChanges(env, app).map((part) => part.counts(from, at, step > 0 ? Math.floor(step) : null))).then(added), timesFrom(env, app, { from, until: at, within: wholeOf(wants.within), step: wholeOf(wants.step), look }), seen]).catch(notAStep);
  if (counts instanceof Response) return counts;
  return json({ app, at, releases, says, counts: ask({ op: "steerShown", look, counts: counts as any }), times, nodes });
}

/** Who a scope's requests are from. Where the scope has an identity component, the request's
 *  session (a bearer token) is what that component says it is, and nothing else is believed.
 *  Asked once, then remembered for a few seconds: a signed-out session stops being believed
 *  within that time. A request with no session is asked about too: the answer says whether the
 *  scope lets in people it does not know. */
const sessions = new Map<string, Asking & { at: number }>();
const SESSION_LEASE_MS = 3000;
async function signedIn(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string): Promise<Asking> {
  // (Of a change, too: what it then does asks again, and does not go on alone.)
  await published(env, app, true);
  // An assistant the person let in: on the routes of the tools they let it use (tools.ts).
  const token = tokenOf(request);
  if (isAssistantToken(token)) return assistantAsking(request, env, ctx, app, scope, token, front);
  const identity = always({ op: "identity", app, scope, now: Date.now() });
  if (!identity) return ask({ op: "stated", subject: request.headers.get("x-subject") });
  const key = `${app}|${identity.episode}|${token}`;
  const hit = sessions.get(key);
  if (hit && Date.now() - hit.at < SESSION_LEASE_MS) return hit;
  let asking: Asking;
  try {
    const nobody = ask({ op: "assigned", app, who: null });
    asking = ask({ op: "asking", said: await call(env, ctx, app, episodeOf(app, identity.episode), identity.entrypoint, "resolve", [token], nobody) });
  } catch (e) {
    if (away(e)) throw e;
    asking = ask({ op: "askingFailed", error: (e as Error).message ?? String(e) });
    // Not remembered either: the next time it is asked, it may be able to say.
    if (asking.untold) throw new Untold(asking);
  }
  if (sessions.size > 5000) sessions.clear();
  sessions.set(key, { ...asking, at: Date.now() });
  return asking;
}
/** Who is asking cannot be told right now, which is not that it is nobody. Whatever goes by who it is
 *  comes to a stop here, but where the core has a rule for it: `untold` hands it that. */
class Untold extends Error {
  constructor(readonly asking: Asking) { super("who is asking cannot be told right now"); }
}
const untold = (e: unknown): Asking => { if (e instanceof Untold) return e.asking; throw e; };
/** The same, and which of the application's conditions hold for them, on the device they ask from
 *  (conditions.ts). An assistant asks as the person who let it in, and is not handed their session. `within`: as in `holdsOf`. */
async function subjectOf(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string, as?: As, within?: number): Promise<Asking> {
  const signed = await signedIn(request, env, ctx, app, scope), who = as ? { ...signed, subject: as.subject } : signed;
  if (who.refused) return who;
  const token = tokenOf(request);
  const holds = await holdsOf(env, ctx, app, scope, { session: token && !isAssistantToken(token) ? token : null, subject: who.subject, device: deviceIn(request) }, false, within);
  return holds.length ? { ...who, holds } : who;
}
/** Whoever made a claim, where that is carried out again (`Finisher.again`): the request comes with no session, and is theirs. */
interface As { subject: string | null }
/** The session a request carries. */
const tokenOf = (request: Request): string => ask({ op: "token", authorization: request.headers.get("authorization") });

/** A business request. A request that changes something may name, in `x-then`, a path of the
 *  same scope to read afterwards: both are answered at once, as { status, answer, then }, so a
 *  client that acts and then draws again makes one round trip, not two.
 *
 *  Where the answer says who somebody is from now on, the screen is to be that person's: `x-then-as: token desk/loans` names the
 *  property of the answer that has their session, and the path. It has a name of its own because whoever does not know it, an older host
 *  or a node that answers by itself, would make the screen of whoever asked: from them the answer comes alone, and the client asks for the screen.
 *
 *  How long whoever asks waits for it is measured (times.ts), of what a component answered:
 *  since `from`, when this host had the request. `along`: which records it touched is noted there, for the node that asked. */
async function business(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, from = Date.now(), along: Along | null = null): Promise<Response> {
  // Hear when what was read has changed: see watch.ts.
  if (path === "/_watch") {
    const watch = newWatch(), headers = new Headers(request.headers);
    headers.set(NEW_WATCH, watch);
    // (Whoever has a screen open keeps no answer open, whatever they say.)
    headers.delete(FOLLOWER);
    return watchOf(env, app, watch).fetch(new Request(request, { headers }));
  }
  // An assistant, speaking MCP to one shell's tools.
  const [, door, shell, tool, ...more] = path.split("/").map(decodeURIComponent);
  if (door === "_mcp" && shell && tool === undefined) return mcp(request, env, ctx, url, app, scope, shell, front);
  // The person, using a tool through their own page or app.
  if (door === "_tools" && shell && tool && !more.length) return useTool(request, env, ctx, url, app, scope, shell, tool, front);
  // A request made at a node while it could not reach this host, sent now.
  const replay = request.headers.get("x-appd-replay");
  // Showing who someone is, and being shown, is between two devices: each does it with a key
  // of its own, which this host has no part in (framework/core/src/present.rs).
  if (/^\/_(present|read|shown)(\/|$)/.test(path)) return json({ error: { code: "NO_NODE", message: "only a device that carries the application can do this: open it in the app" } }, 404);
  const nobodys = () => json({ error: { code: "NO_ROUTE", message: `nothing in scope "${scope}" of "${app}" serves ${request.method} ${path}` } }, 404);
  if (replay && !means(request).looks) return replayed(request, env, ctx, url, app, scope, path, replay);
  // What a component has run every so often is the clock's to ask for, and what is run after a record was changed that record's.
  if (path.startsWith(EVERY) || path.startsWith(AFTER)) return nobodys();
  const first = means(request).looks ? await look(request, env, ctx, url, app, scope, path, from) : await once(request, env, ctx, url, app, scope, path, request.headers.get("idempotency-key"), from, along);
  // (To a node goes what there is, and where that leaves off: it asks for the rest itself.)
  if (request.method === "GET" && first.headers.has(FOLLOWS) && !request.headers.has("x-appd-node")) return onward(request, first, env, ctx, url, app, scope, path);
  if (means(request).looks) return first;
  const headers = new Headers(request.headers), theirs = await sessionIn(first, request);
  const then = theirs ? theirs.then : request.headers.get("x-then");
  if (!then) return first;
  const next = new URL(`/${encodeURIComponent(app)}/${encodeURIComponent(scope)}/${then.replace(/^\/+/, "")}`, url);
  for (const name of ["x-then", "x-then-as", "content-length"]) headers.delete(name);
  // (Nor does a node's word on who asked go along with it, or its wish to hear who that is.)
  if (theirs) { headers.set("authorization", `Bearer ${theirs.token}`); for (const name of ["x-appd-grant", VOUCH]) headers.delete(name); }
  // (Of what whoever just signed in sees, their device takes no copies yet: it has no word on who they are.)
  const second = await look(new Request(next, { method: "GET", headers }), env, ctx, next, app, scope, within(next), Date.now(), theirs ? null : along);
  const kept: Record<string, string> = {};
  for (const name of ["x-served-by", "x-generation", "x-variant", "idempotency-replayed", "retry-after", "x-appd-took"]) if (first.headers.get(name)) kept[name] = first.headers.get(name)!;
  return json({ status: first.status, answer: await first.json().catch(() => null), then: second.ok ? await second.json().catch(() => null) : null }, first.status, kept);
}

/** The session that an answer gives whoever asked, and the screen they want to see with it (`x-then-as`). Only what this answer itself gave them counts, and
 *  nothing where it was asked on the strength of what somebody else showed. */
async function sessionIn(answer: Response, request: Request): Promise<{ token: string; then: string } | null> {
  const [, name, then] = /^(\S+) (\S+)$/.exec(request.headers.get("x-then-as") ?? "") ?? [];
  if (!name || !answer.ok || request.headers.has("x-appd-presented")) return null;
  const said = await answer.clone().json().catch(() => null) as Record<string, unknown> | null, token = said && Object.hasOwn(said, name) ? said[name] : null;
  return typeof token === "string" && /^[\x21-\x7e]+$/.test(token) ? { token, then: then! } : null;
}

/** A request that only looks, made by somebody who waits for the answer. */
async function look(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, from: number, along: Along | null = null): Promise<Response> {
  const served: Served = {}, response = await serve(request, env, ctx, url, app, scope, path, null, served, along?.read);
  // (Of an answer that goes on, how long the beginning took: nobody waits for the rest.)
  if (!request.headers.has(FOLLOWS)) measured(env, ctx, app, served, response.status, from);
  return response;
}
/** An answer that goes on (follows.ts), with what was said `first`. It is asked again as whoever asked, when they would be told that
 *  what they see on a screen has changed. */
async function onward(request: Request, first: Response, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string): Promise<Response> {
  const who = () => signedIn(request, env, ctx, app, scope), began = await who();
  // How many of them somebody has open is counted where each hears of what changes (watch.ts). One too many is no answer that goes on.
  const follower = ask({ op: "follower", app, subject: began.subject, from: request.headers.get("x-forwarded-for") ?? "" }), watch = newFollow(follower.whose);
  const there = await watchOf(env, app, watch).fetch("http://appd/_watch", { headers: { upgrade: "websocket", [NEW_WATCH]: watch, [FOLLOWER]: JSON.stringify(follower) } }), socket = there.webSocket;
  if (!socket) return there;
  return goesOn(ctx, request, first, {
    hears(tell, over) {
      socket.addEventListener("message", ({ data }: MessageEvent) => tell(data as string));
      for (const it of ["close", "error"] as const) socket.addEventListener(it, over);
      socket.accept();
      return () => socket.close();
    },
    // (Whoever carries no session cannot sign out. And who cannot be told right now has not gone.)
    still: async () => !tokenOf(request) || who().then(({ refused, subject }) => !refused && subject === began.subject, () => true),
    rest: (again) => serve(again, env, ctx, url, app, scope, path).catch((e) => { if (away(e)) return moving(why(e)); throw e; }),
  });
}

/** A request with the device it was made on noted on it, as far as that can be proved: its node
 *  signed it (`x-appd-asks`), all but the session. A device the operator removed is refused,
 *  whoever is signed in on it. */
async function madeOn(request: Request, env: Env, app: string, url: URL): Promise<Request | Response> {
  const signature = request.headers.get("x-appd-asks"), key = request.headers.get("x-appd-node") ?? "";
  if (!signature) return request;
  const { looks, carries } = means(request), { nodes, gone } = await fleetOf(env, app, looks);
  if (gone.has(key)) return json({ error: { code: "REMOVED", message: "this device was removed from the application by its operator" } }, 403);
  await published(env, app, looks);
  const body = carries ? await request.text() : "";
  // It matters which device it is where something depends on a condition, and where the device wants
  // this host's word on who asks, or copies.
  const matters = request.headers.has(VOUCH) || request.headers.has(COPIES) || always({ op: "conditional", app, now: Date.now() }).length > 0;
  const signed = matters && ask({ op: "nodeSigned", asked: { key, time: Number(request.headers.get("x-appd-time") ?? 0), method: request.method, path: url.pathname + url.search, body, signature }, now: Date.now() });
  return new Request(request.url, { method: request.method, headers: onDevice(request.headers, signed ? deviceOf(key, nodes.get(key) ?? null) : null), body: body || undefined });
}

/** A change its sender gave a key, so that it can be sent again by whoever did not hear what
 *  became of it. It happens once: the second time, the answer is the first one's. Where the
 *  first had none, because what ran it died, it is run again as that one ran, and what had
 *  been done by then is not done twice (changes.ts, entity.ts).
 *
 *  One without a key is kept and finished just the same: nothing is begun that nobody would
 *  finish. Only, its sender cannot ask what became of it. */
async function once(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, key: string | null, from: number, along: Along | null): Promise<Response> {
  const body = await request.text();
  const named = key === null ? { id: UNNAMED + crypto.randomUUID(), print: "" } : ask({ op: "once", scope, token: tokenOf(request), key, method: request.method, path: path + url.search, body });
  if (!named) return json({ error: { code: "BAD_KEY", message: "an idempotency key has 1 to 200 characters" } }, 400);
  // It is kept until it is answered, to be finished if its sender does not come back. Not what
  // is said to the scope's identity component: nobody is to find a PIN here.
  const { generation } = await published(env, app), secret = ask({ op: "replaySecret", app, scope, method: request.method, path, now: Date.now() });
  const sent: Sent | null = secret ? null : { app, method: request.method, url: request.url, scope, path, headers: [...request.headers].filter(([name]) => ["authorization", "content-type", "accept"].includes(name) || (name.startsWith("x-") && !["x-then", "x-then-as", "x-watch"].includes(name))), body, generation };
  // An enrolled node says beforehand what the change is given, and gives it the same if it has
  // to carry it out itself.
  const promise = request.headers.get("x-appd-promise"), node = request.headers.get("x-appd-node");
  const promised = promise && node && key !== null ? ask({ op: "promisedHere", promise, node, scope, key, signature: request.headers.get("x-appd-signature") ?? "", enrolled: workedIn((await fleetOf(env, app)).nodes.get(node), Date.now()), now: Date.now() }) : null;
  const came = Date.now(), changes = changesOf(env, app, named.id), begin = () => changes.begin(named.id, named.print, sent, null, promised && { ...promised, app });
  let [known] = await Promise.all([begin(), promised && Object.keys(promised.numbers).length && ledgerOf(env, app).expects(named.id, { promised: { node: node!, numbers: promised.numbers } })]);
  // Another run of it may still be going on: most are over in a moment. And where what ran it died, this one may begin in as long.
  for (const asked = Date.now(); known.state === "running" && Date.now() - asked < HELD_MS; known = await begin()) await nap(150);
  if (known.state === "done") return new Response(known.answer, { status: known.status, headers: { ...known.headers, "idempotency-replayed": "true" } });
  if (known.state !== "run") return notRun(known.state as keyof typeof NOT_RUN);
  const began = Date.now();
  let response: Response | null = null, run = "", touched = false;
  for (let wait = 200; ; wait *= 2) {
    if (known?.state === "run") response = await runOnce(new Request(request.url, { method: request.method, headers: request.headers, body: body || undefined }), env, ctx, url, app, scope, path, named.id, known, began, !!promised, Math.min(from, known.first ?? from), null, sent !== null, along?.wrote)
      // (It has begun: to say "ask again" to who gave no key would have it done twice.)
      .catch((e: unknown) => { if (key === null && sent && away(e)) return moving(why(e)); throw e; });
    if (known?.state === "done") return new Response(known.answer, { status: known.status, headers: known.headers });
    // Something could not be reached. Whoever gave it a key asks again; who did not cannot, so
    // it is gone on with here. Where that does not help soon either, it will be finished.
    if (key !== null || !sent || !unfinished(response!)) return response!;
    if (known?.state === "run") { run = known.run; touched ||= !response!.headers.has(UNTOLD); }
    const left = TRIED_MS - (Date.now() - came);
    if (left <= 0 || Number(response!.headers.get("retry-after")) > 1) {
      // If in all that time it could not be told whose it is, nothing of it was done. It is not kept, to be done hours
      // later when nobody waits for it any more: whoever sent it can send it again.
      const dropped = !touched && (await changes.over(run).catch((e: unknown) => { if (away(e)) return null; throw e; })) === "this";
      return dropped ? response! : json({ taken: true, message: "this was taken on and is being finished: do not send it again. With an Idempotency-Key it can be asked for again" }, 202);
    }
    // (Later than that nobody may try, or it is taken to be left, and finished by somebody who has no way to give this sender the answer.)
    await nap(wait, left);
    known = await published(env, app).then(({ generation }) => changes.begin(named.id, named.print, null, { generation })).catch((e: unknown) => { if (away(e)) return null; throw e; });
  }
}
/** How long whoever asks for a change again is kept, before they are told to come back: a little longer than an earlier run of it
 *  is left alone (framework/core/src/once.rs). */
const HELD_MS = 1_500;
/** Where the clock asks (framework/core/src/data.rs, `EVERY`), and a record that was changed (framework/core/src/after.rs). */
const EVERY = "/_every/", AFTER = "/_after/";
/** One run of such a request. `at`: when it was made. `promised`: an enrolled node waits to hear
 *  which of the numbers it promised were used. `since`: when somebody began to wait for it, which
 *  is before this run where another died; none: nobody waits. `kept`: should nobody ask again, it is finished from here. `wrote`: as `along` in `serve`. */
async function runOnce(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, id: string, { run, first, ...handing }: { run: string; first: number | null } & Handing, at: number, promised: boolean, since: number | null, made: Opened | null = null, kept = true, wrote?: Set<string>): Promise<Response> {
  const changes = changesOf(env, app, id), from = Date.now();
  running.set(run, { handing, heard: from, counts: new Map(), arms: made?.arms });
  note({ run, place: env.PLACE });
  let closed = false;
  try {
    const presented = await presentedOf(request, env, app, at, id);
    if (presented.refused) { closed = true; await changes.over(run); return new Response(notPresented(presented.refused), { status: 403, headers: { "content-type": "application/json" } }); }
    const response = await serve(request, env, ctx, url, app, scope, path, { replay: run, within: handing.within, carried: handing.carried ?? [], followed: made?.followed, presented: presented.presenter, away: !!made }, {}, wrote);
    if (unfinished(response)) return response;
    const answer = await response.text(), headers = Object.fromEntries(response.headers), again = running.get(run)?.again;
    if (again !== undefined) headers[AGAIN] = String(again);
    if (response.ok) ends(run);
    const promises = owed(app, run), back = response.status >= 400 ? promises : [];
    closed = true;
    // Whoever has to sign in first has not been answered yet.
    if (response.status === 401) { if (!(await changes.over(run, back))) return overtaken(); }
    else {
      // Everything it did is kept by now, where it was done. That it ended is kept too, so that
      // the answer need not be worked out again; but should that be lost it would be, from what
      // it did, and be the same. So nobody waits for it: unless there is something to undo, or
      // it took so long that another run may have ended first, or one before it never ended. Then what that one said stands, or
      // nothing yet. (Or something happened that others are to hear of, and nobody would finish this: what is said to a scope's
      // identity component is not kept.)
      const alone = !back.length && first === null && Date.now() - from < ALONE_MS && (kept || !running.get(run)?.events);
      const left = leftOver(run, response.status < 400), besides = left !== null && claimOf(id, handing.from, { scope, method: request.method, path, body: "", madeAt: at, subject: null, status: response.status, answer }, left);
      const told = changes.ended(run, { status: response.status, answer, headers }, alone ? [] : promises, { ...tallyOf(app, run, at), ...(besides && { left: besides }) });
      if (!promised && alone) ctx.waitUntil(Promise.resolve(told).catch(() => {}));
      else {
        const { stands, took } = await told;
        if (!stands) return overtaken();
        // It broke down, and another run goes on with it.
        if (stands === "next") return moving();
        if (stands !== "this") return new Response(stands.answer, { status: stands.status, headers: stands.headers });
        if (took) headers["x-appd-took"] = took;
      }
    }
    await undoAll(env, ctx, back);
    // The one run whose answer stands says how long that was, whoever hears it.
    if (since !== null) measured(env, ctx, app, servedBy(run), response.status, since);
    return new Response(answer, { status: response.status, headers });
  } finally {
    const promises = closed ? [] : owed(app, run), tally = tallyOf(app, run, at);
    stopped.delete(run);
    running.delete(run);
    if (!closed) await changes.ended(run, null, promises, tally);
  }
}
/** What is counted of a run, and what happened in it, to be kept with the news that it is over. */
const tallyOf = (app: string, run: string, at: number): Tally => { const mine = running.get(run); return { at, within: mine?.varies ? undefined : mine?.within, moved: mine?.moved, line: mine?.line, served: mine?.served, said: mine?.said, events: mine?.events && { app, all: mine.events } }; };
/** What was done outside where a change ran first, and for nothing that is known here, as a claim of its own beside whatever becomes of the change. Nobody can have it carried
 *  out again. (Its name leads to where the change is kept: `changesOf`.) `from`: the machine that did it. */
const claimOf = (id: string, from: string | null | undefined, of: Pick<Replayed, "scope" | "method" | "path" | "body" | "madeAt" | "subject" | "status" | "answer">, reason: string): Replayed => ({ ...of, id: `${id}~0~${unb64(from ?? "").toHex()}`, state: "refused", node: from ?? null, receivedAt: Date.now(), reason, counted: null });
const servedBy = (run: string): Served => { const mine = running.get(run); return { counted: mine?.served, address: mine?.address }; };
/** For less than this after it began, a run is the only one there is (framework/core/src/once.rs leaves
 *  it alone for longer). */
const ALONE_MS = 700;
/** Another run of the same request came to nothing first, and all of it was undone. */
const overtaken = () => json({ error: { code: "OVERTAKEN", message: "this came to nothing and was undone: ask again" } }, 503, { "retry-after": "1" });
/** A request came to nothing: what its components promised to undo is undone before its sender
 *  hears so. What cannot be right now is tried again where the change is kept. */
async function undoAll(env: Env, ctx: ExecutionContext, back: Undo[]): Promise<void> {
  for (const u of back) await undo(env, ctx, u).catch(() => {});
}
/** For where changes are kept (changes.ts): finishes a request that was begun, and left, or undoes what one had done. */
export class Finisher extends WorkerEntrypoint<Env> {
  async finish(id: string, run: { run: string; first: number | null } & Handing, sent: Sent, at: number): Promise<void> {
    await runOnce(new Request(sent.url, { method: sent.method, headers: sent.headers, body: sent.body || undefined }), this.env, this.ctx, new URL(sent.url), sent.app, sent.scope, sent.path, id, run, at, false, at);
  }
  async undo(u: Undo): Promise<void> { await undo(this.env, this.ctx, u); }
  /** For whoever looks after the application (manage.ts): carries out a claim again, as if the node sent it now, and whoever
   *  made it were signed in there. */
  async again(app: string, { id, scope, method, body }: Replayed, brought: Brought): Promise<Response> {
    const url = new URL(brought.url);
    return replayed(new Request(url, { method, headers: brought.headers, body: body || undefined }), this.env, this.ctx, url, app, scope, within(url), id, brought);
  }
  /** For the clock: what a component asked to have run every so often, this time. Nobody asks
   *  for it, so nobody hears the answer; it is a change like any other in every other way. */
  async wake(app: string, scope: string, path: string, slot: number): Promise<void> {
    const { env, ctx } = this, name = `${TIMED}${scope}${path}:`, id = name + slot, changes = changesOf(env, app, id);
    const url = new URL(`http://appd/${encodeURIComponent(app)}/${encodeURIComponent(scope)}${path}`), headers: [string, string][] = [["content-type", "application/json"]];
    const { generation } = await published(env, app), known = await changes.begin(id, "", { app, method: "POST", url: url.href, scope, path, headers, body: "", generation });
    if (known.state !== "run") return;
    const said = await runOnce(new Request(url, { method: "POST", headers }), env, ctx, url, app, scope, path, id, known, Date.now(), false, null);
    // One it is not there for (it asks for somebody, and there is nobody) is no news each time.
    if (said.status >= 500) says("error", (await said.text()).slice(0, 300), { app, scope, every: path, status: said.status });
    await changes.slept(name, id);
  }
  /** For a record that was changed (entity.ts): the run it owes after that, or, if that has ended already, how. */
  async after(app: string, scope: string, kind: string, id: string, n: number): Promise<Ran> { return after(this.env, this.ctx, app, scope, kind, id, n); }
}
/** Nobody waits for what such a run says, and it is a change like any other in every other way. `made`: a node made it before. */
async function after(env: Env, ctx: ExecutionContext, app: string, scope: string, kind: string, id: string, n: number, made: Made | null = null): Promise<Ran> {
  const { generation } = await published(env, app), run = ask({ op: "after", app, scope, kind, id, n });
  if (run.is !== "run") return run;
  return inTurn(ctx, "after", async () => {
    const { name, path } = run, changes = changesOf(env, app, name), url = new URL(`http://appd/${encodeURIComponent(app)}/${encodeURIComponent(scope)}${path}`);
    const headers: [string, string][] = [["content-type", "application/json"]], opened = made?.opened ?? null;
    const sent: Sent = { app, method: "POST", url: url.href, scope, path, headers, body: "", generation }, there = made && await givenThere(env, app, name, made);
    const known = await (there?.outside ? changes.beginTold(name, "", sent, there) : changes.begin(name, "", sent, there));
    let said = { status: 500, answer: "it was begun a day ago, and how far it got is not known", headers: {} as Record<string, string> };
    if (known.state === "running") return { is: "unknown" };
    if (opened) await countedThere(env, app, name, opened);
    if (known.state === "done") said = known;
    else if (known.state === "run") {
      const response = await runOnce(new Request(url, { method: "POST", headers: made?.headers ?? headers }), env, ctx, url, app, scope, path, name, known, made?.at ?? Date.now(), false, null, opened);
      if (unfinished(response)) return { is: "unknown" };
      said = { status: response.status, answer: await response.text(), headers: Object.fromEntries(response.headers) };
    }
    ctx.waitUntil(changes.slept(name.slice(0, name.lastIndexOf(":") + 1), name).catch(() => { /* the next one does */ }));
    if (said.status < 400) return { is: "done", again: Number(said.headers[AGAIN]) || null };
    says("error", said.answer.slice(0, 300), { app, scope, after: `${kind}/${id}`, status: said.status });
    return { is: "failed" };
  });
}
/** What a node was given for a request, and is given here again. `at`: when that was. `by`: whose numbers it used. */
interface Made { node: string; by: string; at: number; opened: Opened; headers: Headers }
async function givenThere(env: Env, app: string, id: string, { node, by, opened }: Made) {
  const { sequence = {}, ...inputs } = (opened.inputs ?? {}) as any;
  if (Object.keys(sequence).length) await ledgerOf(env, app).expects(id, { ran: { node, by, numbers: sequence } });
  return { ...inputs, from: node, carried: opened.carried, generation: (await published(env, app)).generation };
}
/** What of a node's answers of systems outside is believed (framework/core/src/replay.rs). */
const outsideThere = (opened: Opened): AskedOutside[] => (opened.inputs as { outside?: AskedOutside[] } | null)?.outside ?? [];
/** In how many seconds a run is to be followed by another, with what is kept of it. */
const AGAIN = "x-appd-again";
/** Why a request that was to happen once is not run. */
const NOT_RUN = {
  large: { status: 413, code: "TOO_LARGE", message: "this change is too large to be kept until it is done" },
  other: { status: 422, code: "KEY_USED", message: "this key was used for another request: each change has a key of its own" },
  running: { status: 503, code: "RUNNING", message: "this request is being carried out right now: ask again in a moment" },
  lost: { status: 409, code: "HALF_DONE", message: "this was begun over a day ago and never finished, and how far it got is no longer known: a person has to look" },
};
function notRun(state: keyof typeof NOT_RUN): Response {
  const { status, ...error } = NOT_RUN[state];
  return json({ error }, status, state === "running" ? { "retry-after": "1" } : {});
}

/** What somebody's own node showed whoever made this request, if the request carries it
 *  (`x-appd-presented`): checked against this host's key as of `at`, and against what only
 *  this host knows, whether the pass was withdrawn since and whether the consent was used
 *  for another request. Both rules are the core's (framework/core/src/present.rs). Looking at what was
 *  agreed to does not use it up. */
async function presentedOf(request: Request, env: Env, app: string, at: number, id: string): Promise<{ presenter: Presenter | null; refused: string | null }> {
  const text = request.headers.get("x-appd-presented");
  if (!text) return { presenter: null, refused: null };
  const showing = ask({ op: "presented", app, origin: await originKey(env), presentation: text, at });
  if (!showing.shown) return { presenter: null, refused: showing.refused ?? "what was shown is not believed" };
  const shown = showing.shown, doing = !means(request).looks;
  const known = await ledgerOf(env, app).shown(shown.node, shown.subject, shown.id, id, doing);
  const problem = ask({ op: "standing", shown, revoked: known.revoked, usedBy: doing ? known.usedBy : null, request: id });
  return problem ? { presenter: null, refused: problem } : { presenter: showing.presenter, refused: null };
}
const notPresented = (reason: string) => JSON.stringify({ error: { code: "NOT_PRESENTED", message: reason } }) + "\n";

/** The scopes that a node was enrolled for when it did something, as far as it can have heard. Null: nobody enrolled it. */
const workedIn = (node: Node | null | undefined, at: number): string[] | null => (node ? (node.left ? ask({ op: "workedIn", node, at }) : node.scopes) : null);

/** A request someone made at a node while it was cut off. Its id makes it happen once however
 *  often it is sent: it is remembered what became of it (changes.ts). Whether it may be applied, and as
 *  whom, is the core's to say (framework/core/src/replay.rs). `again`: it is a claim, which somebody has carried out again. */
async function replayed(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, id: string, again: Brought | null = null): Promise<Response> {
  const out = (status: number, answer: string, how: string | null, counted: string | null = null) => new Response(answer, { status, headers: { "content-type": "application/json", ...(how && { "x-appd-replay": how }), ...(counted && { "x-appd-counted": counted }) } });
  const changes = changesOf(env, app, id), isSecret = () => ask({ op: "replaySecret", app, scope, method: request.method, path, now: Date.now() });
  const node = request.headers.get("x-appd-node"), madeAt = Number(request.headers.get("x-appd-made-at") ?? 0);
  const { nodes, gone } = await fleetOf(env, app), enrolled = node ? nodes.get(node) ?? null : null;
  const body = await request.text(), brings = [...request.headers].filter(([name]) => /^(x-appd-|content-type$)/.test(name));
  const made = {
    id, node, madeAt, method: request.method, path: url.pathname + url.search, body, signature: request.headers.get("x-appd-signature") ?? "",
    inputs: request.headers.get("x-appd-inputs") ?? "", presented: request.headers.get("x-appd-presented") ?? "", grant: request.headers.get("x-appd-grant") ?? "", claimed: request.headers.get("x-appd-as"), followed: request.headers.get("x-appd-followed") ?? "",
  };
  const opening = ask({ op: "replayOpen", app, scope, origin: await originKey(env), enrolled, replay: made });
  if (!opening.opened) return send(opening.refused!);
  const opened = opening.opened, there = outsideThere(opened);
  /** What it asked outside there, and is for nothing, is a claim beside whatever becomes of the change: once, however often this is sent. */
  const beside = async (status: number, answer: string, reason: string | null) => {
    if (reason === null) return;
    await published(env, app);
    const claim = claimOf(id, node, { scope, method: request.method, path: path + url.search, body: isSecret() ? "" : body, madeAt, subject: opened.madeAs, status, answer }, reason);
    if (!(await changes.claim(claim.id))) await changes.record(claim);
  };
  // Sent before: what became of it then is the answer, and it is not run again. One that was
  // held is tried again (the person may have signed in since), until someone settles it. Of one that is being carried out
  // again right now the node hears once it is known what that comes to.
  const before = await changes.seen(id);
  // Another node may have sent it: the count of the first of them stands, and this one takes its own back. (Or it is a claim of a run here, which knew of no node.)
  if (before?.running && !again) return notRun("running");
  if (before && (before.settledAt || (before.state !== "held" && !again))) {
    if (before.node !== node) await beside(before.status, before.answer, await doneBesides(env, app, id, node, there, before.status));
    return out(before.status, before.answer, before.state === "held" ? "settled" : before.state, workedIn(enrolled, madeAt)?.includes(scope) ? before.counted : null);
  }
  // The node signed it: on whatever condition it depends is asked of that device, as it is now.
  // Or of the one that had asked it, if that one signed what it asked, and is enrolled as well.
  const asked = request.headers.get("x-appd-asked"), by = asked && opened.inputs ? ask({ op: "askedBy", asked, replay: made }) : null;
  const asker = by ? nodes.get(by) ?? null : null, on = workedIn(asker, madeAt)?.includes(scope) ? { key: by!, node: asker } : { key: node!, node: enrolled };
  request = new Request(request.url, { method: request.method, headers: onDevice(request.headers, deviceOf(on.key, on.node)), body: body || undefined });
  const removed = gone.has(node!), thatWas: Made = { node: node ?? "", by: on.key, at: madeAt, opened, headers: request.headers };
  if (opened.after) {
    const [kind, one] = opened.after, name = `${app}/${scope}/${kind}/${one}`, record = env.ENTITY.get(env.ENTITY.idFromName(name)), n = removed || opened.strayed ? "no" : await record.brings(id);
    if (n === "later") return notRun("running");
    if (n !== "no") {
      const how = await after(env, ctx, app, scope, kind, one, n, thatWas);
      if (how.is === "unknown") return notRun("running");
      await record.ran(n, how, opened.followed.includes(name));
    }
    // Where this host made its own, that one counts. And if it failed here it is run again here: there is nothing to settle about it.
    const counted = n === "no" ? "origin" : opened.counted;
    // (Of the systems outside somebody has to look at what was done for that.)
    if (n === "no") await beside(200, "{}\n", opened.strayed ? ask({ op: "replayHeld", opened, asking: ask({ op: "stated", subject: null }) })!.reason : ask({ op: "outsideLeft", all: there, used: [] }));
    await changes.record({ id, state: "applied", subject: null, scope, method: request.method, path, body: "", madeAt, node, receivedAt: Date.now(), status: 200, answer: "{}\n", reason: null, counted });
    return out(200, "{}\n", "applied", counted);
  }
  const as = again ? { subject: ask({ op: "replayAs", opened, told: again.as }) } : undefined;
  const asking = await subjectOf(request, env, ctx, app, scope, as).catch(untold);
  // (It stays the claim it is.)
  if (again && asking.untold) return send(ask({ op: "askAgain" }));
  let status: number, answer: string, state: string, reason: string | null, served: Served | undefined;
  /** What of that is for nothing: all of it, until it is run here. */
  let left = there.length ? ask({ op: "outsideLeft", all: there, used: [] }) : null;
  const held = ask({ op: "replayHeld", opened, asking });
  // What was shown there, checked as of when the node says it was used.
  const presented = held ? { presenter: null, refused: null } : await presentedOf(request, env, app, madeAt, id);
  if (removed) {
    // The operator removed the device: lost, perhaps, and in anybody's hands. Nothing done on
    // it goes through by itself. It is kept, for a person to look at.
    reason = "made on a device the operator has removed since";
    status = 403; answer = JSON.stringify({ error: { code: "REMOVED", message: reason } }) + "\n"; state = "refused";
    if (opened.strayed && held) left = held.reason;
  } else if (held) {
    ({ state, status, answer, reason } = held);
  } else if (presented.refused) {
    // Not believed here: what was done on the strength of it is kept, for a person.
    status = 403; answer = notPresented(presented.refused); state = "refused"; reason = presented.refused;
  } else {
    // It is run as it ran there. Or it goes on: the node may have passed it on before it was
    // cut off, or sent it already, and what ran it here died. Or it was answered, and the node
    // did not hear it.
    const print = ask({ op: "oncePrint", id, method: request.method, path: path + url.search, body });
    const given = await givenThere(env, app, id, thatWas), known = await (there.length ? changes.beginTold(id, print, null, given, !!again) : changes.begin(id, print, null, given, null, !!again));
    // The node may have passed it on before it ran it, and then both have counted it.
    if (known.state === "done" || known.state === "run") await countedThere(env, app, id, opened);
    if (known.state === "running") return notRun("running");
    const closed = (said: Said, failed: number | null = null) => ask({ op: "replayClose", status: said.status, answer: said.answer, by: said.headers["x-served-by"] ?? null, failed });
    let said: Said, end: Closed;
    if (known.state === "done") { end = closed(said = known); left = await doneBesides(env, app, id, node, there, said.status); }
    else if (known.state !== "run") { const not = notRun(known.state as keyof typeof NOT_RUN); end = closed(said = { status: not.status, answer: await not.text(), headers: {} }); }
    else {
      const headers = new Headers(request.headers);
      headers.delete("x-then");
      let over = false;
      running.set(known.run, { handing: known, heard: Date.now(), counts: new Map(), arms: opened.arms ?? undefined });
      try {
        // (Of one that is carried out again nothing comes later: what the node ran after it was dropped when it was refused.)
        const response = await serve(new Request(request.url, { method: request.method, headers, body: body || undefined }), env, ctx, url, app, scope, path, { replay: known.run, within: known.within, carried: opened.carried, followed: again ? [] : opened.followed, presented: presented.presenter, away: true, as });
        if (unfinished(response)) return response;
        served = servedBy(known.run);
        said = { status: response.status, answer: await response.text(), headers: Object.fromEntries(response.headers) };
        // (Once is enough, where somebody has it carried out again: nobody sends it after that.)
        end = closed(said, again ? null : known.failed);
        const promises = owed(app, known.run), back = said.status >= 400 ? promises : [];
        left = leftOver(known.run, said.status < 400);
        const besides = left !== null && end.state === "applied" && claimOf(id, known.from, { scope, method: request.method, path: path + url.search, body: isSecret() ? "" : body, madeAt, subject: opened.madeAs, status: said.status, answer: said.answer }, left);
        over = true;
        // One that is held, or failed and is sent again, is run from the start the next time.
        const { stands, half, left: kept } = end.state === "held" || end.state === "again" ? { stands: await changes.over(known.run, back, end.state), half: false } : await changes.ended(known.run, said, promises, { ...tallyOf(app, known.run, madeAt), ...(besides ? { left: besides } : said.status >= 400 && { over: left }) });
        // (Whoever has to sign in first is told so, whether another run goes on with it then or it is from the start.)
        if (!stands || (stands === "next" && end.state !== "held")) return moving();
        if (stands === "this") await undoAll(env, ctx, back);
        else if (stands !== "next") { end = closed(said = stands); left = said.status >= 400 ? leftOver(known.run, false) : known.unheard ? left : null; }
        if (kept) left = null;
        if (half || stands === "next") end = { ...end, reason: half === "stays" ? stays(end.reason) : halfKnown(end.reason) };
      } finally {
        const promises = over ? [] : owed(app, known.run), tally = tallyOf(app, known.run, madeAt);
        stopped.delete(known.run);
        running.delete(known.run);
        if (!over) await changes.ended(known.run, null, promises, tally);
      }
    }
    ({ state, reason } = end); status = said.status; answer = end.answer ?? said.answer;
    // The node is told that it became something once that is kept here: until then it has it, and sends it again.
    if (state === "again") return out(status, answer, null);
    // Whoever did it had their answer there and then. What is kept here is how late it arrived.
    if (!again) arrived(env, ctx, app, served, status, (before?.receivedAt ?? Date.now()) - madeAt);
  }
  // What was said to the scope's identity component (a badge and a PIN) is not kept. Of anything else it is kept what the node
  // sent with it, and who was asking when it arrived: a claim can be carried out again with that.
  if (left !== null) { if (state === "applied") await beside(status, answer, left); else reason = `${reason ?? "it came to nothing"}: ${left}`; }
  const secret = isSecret(), brought = secret ? null : { url: url.href, headers: brings, as: again ? again.as : asking.subject };
  await changes.record({ id, state, subject: opened.madeAs ?? asking.subject, scope, method: request.method, path: path + url.search, body: secret ? "" : body, madeAt, node, receivedAt: again && before?.receivedAt || Date.now(), status, answer, reason, counted: opened.counted }, brought);
  return out(status, answer, state);
}

/** A request ran at an enrolled node, whose copies of the records that are settled by merge carry
 *  what it did. Where it had run here as well (the answer was lost on the way), what it counted
 *  here is taken back. */
async function countedThere(env: Env, app: string, id: string, opened: Opened): Promise<void> {
  await takesBack(env, app, id, opened.carried, [...new Set(Object.keys((opened.inputs as any)?.merged ?? {}).map((on) => on.slice(0, on.lastIndexOf("#"))))]);
}
async function takesBack(env: Env, app: string, id: string, scopes: string[], names: string[]): Promise<void> {
  if (!names.length) return;
  for (const copy of ask({ op: "carrying", app, scopes, names })) {
    await env.ENTITY.get(env.ENTITY.idFromName(copy.name)).invoke({ app, episode: episodeOf(app, copy.episode), kind: copy.kind, live: true, merge: copy.merge }, copy.id, "$takeBack", [id], null);
  }
}

/** Since when a page could not be put together whole, by its address. */
const incomplete = new Map<string, number>();
/** How long whoever looks is told to ask again. What cannot be reached for longer than it takes
 *  another process, or another region, to take it over is broken: it is gone without. */
const WHOLE_MS = 45_000;

/** One request through the composition: the core says what serves it, this runs that, and
 *  the core says what the answer looks like. `served`: is told which component served it. `along`: which records it touched, for
 *  a node that takes copies of them with the answer (runtime.ts, `gathers`). */
async function serve(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string, entered: { replay: string | null; within?: number | null; carried: string[]; followed?: string[]; presented: Presenter | null; away: boolean; as?: As } | null = null, served: Served = {}, along?: Set<string>): Promise<Response> {
  const now = await published(env, app, !entered?.replay), old = entered?.replay ? await goesBy(env, app, entered.within, now) : null, { generation } = old ?? now;
  // Made here, now, for someone whose device showed who they are: checked the same way.
  if (!entered) {
    const presented = await presentedOf(request, env, app, Date.now(), `direct:${crypto.randomUUID()}`);
    // Not believed: nothing is done on the strength of it. A request that only looks is
    // answered as if nothing had been shown.
    if (presented.refused && !means(request).looks) return new Response(notPresented(presented.refused), { status: 403, headers: { "content-type": "application/json" } });
    entered = { replay: null, carried: [], presented: presented.presenter, away: false };
  }
  const { replay, carried, followed = [] } = entered, look = replay ? null : crypto.randomUUID();
  // A read may be for a watch: then every entity it reads is noted, and the watcher hears
  // when one of them is written.
  const watch = look && request.method !== "HEAD" ? request.headers.get("x-watch") : null;
  const asking = heldTo(request, await subjectOf(request, env, ctx, app, scope, entered.as, old?.generation).catch(untold));
  const body = means(request).carries ? await request.text() : "";
  // (A slash at its end changes nothing but where a page finds its files.)
  const address = path !== "/" && url.pathname.endsWith("/") ? `${path}/` : path;
  const routed = ask({ op: "route", app, asked: { method: request.method, scope, path: address, query: url.search.slice(1), body, accept: request.headers.get("accept") ?? undefined, contentType: request.headers.get("content-type") ?? undefined, follows: request.headers.get(FOLLOWS) ?? undefined }, asking, from: { watch: watch ?? (along ? ALONG : null), replay, look: look ?? undefined, carried, followed, presented: entered.presented ?? undefined, away: entered.away }, now: Date.now(), within: old?.generation });
  if (routed.do === "respond") return send(routed.answer);
  if (routed.do === "page") {
    const head = request.method === "GET" ? headOf(env, ctx, request, url, app, scope, path) : Promise.resolve(null);
    return await fileOf(env, routed.web.digest, "index.html", { ...routed, head, at: `${url.origin}/${encodeURIComponent(app)}/${encodeURIComponent(scope)}` }) ?? moving();
  }
  // (An address says which: anybody can make one up, and nothing is opened for that.)
  if (routed.do === "file") return await fileOf(env, routed.digest, routed.name) ?? json({ error: { code: "NOT_FOUND", message: `no such file: ${routed.name}` } }, 404);
  Object.assign(served, { counted: routed.counted, address: routed.address });
  const mine = replay ? running.get(replay) : undefined, by = request.headers.get("x-appd-node");
  if (by && mine) mine.through = by; else if (by && look) cameBy.set(look, by);
  if (look) looks.set(look, null);
  if (watch) reading.set(look!, new Map());
  /** It could not reach something. Whatever it says, that is not finished, or not all. */
  const cut = (): Why | null => {
    if (replay) return stopped.get(replay) ?? null;
    const at = `${app}/${scope}${path}`, now = Date.now(), was = looks.get(look!) ?? null;
    if (!was) { incomplete.delete(at); return null; }
    if (incomplete.size > 5000) incomplete.clear();
    if (!incomplete.has(at)) incomplete.set(at, now);
    return now - incomplete.get(at)! < WHOLE_MS ? was : null;
  };
  if (mine) Object.assign(mine, { served: { ...routed.counted, arms: { ...routed.counted.arms, ...mine.arms } }, address: routed.address, within: generation });
  if (replay && entered.within != null && entered.within !== generation) moved(replay);
  if (replay) begins(env, (p) => ctx.waitUntil(p), replay, `${app}|${routed.episode}|${routed.entrypoint}`, routed.who);
  try {
    const does = () => called(env, ctx, app, episodeOf(app, routed.episode, old ?? undefined), routed.entrypoint, "fetch", routed.args, routed.who);
    const said = await (along ? gathers(replay ?? look!, along, does) : does());
    const was = cut();
    if (was) return moving(was);
    // (It is a claim, whatever its components made of what they were told: `toldThere` in outside.ts.)
    if (mine?.otherwise) throw new Error(mine.otherwise);
    return sends(env, said, routed.served, !!replay);
  } catch (e) {
    const was = away(e) ? why(e) : cut();
    if (was) return moving(was);
    return send(ask({ op: "refusal", message: mine?.otherwise ?? (e as Error).message ?? String(e), served: routed.served }));
  } finally {
    if (look) { looks.delete(look); cameBy.delete(look); }
    if (watch) {
      const told = watchOf(env, app, watch).noted(watch, [...reading.get(look!)!], generation).catch(() => { /* it has gone, and its connections with it */ });
      reading.delete(look!);
      if (watch.includes(`.${COLLECTING}`)) await told; else ctx.waitUntil(told);
    }
  }
}

/** Sends what a component said. For what it says again (remembered.ts) the answer is there already, and packed from the second time on. */
function sends(env: Env, said: Says, served: Record<string, string>, changes: boolean): Response {
  const by = JSON.stringify(served), known = said.known as { by: string; answer: Answer; packed?: Promise<ArrayBuffer> } | null;
  if (known?.by === by) {
    return sentBefore(send(known.answer), () => (known.packed ??= pack(known.answer.body).then((packed) => { remembered(env).beside(said, packed.byteLength); return packed; })));
  }
  const { ok, error } = JSON.parse(said.told), { out, ...as } = parted(ok, changes);
  const answer: Answer = error ? ask({ op: "refusal", message: error.message, served }) : { ...ask({ op: "answer", out, served, changes }), ...as };
  said.known = { by, answer };
  return send(answer);
}

/** For so long a page waits for what it says of itself: in a browser, which draws the screen and its title anyway, and for whoever
 *  only reads it (a messenger that shows a link asks once, often right after a release, and keeps what it was told). */
const HEAD_MS = 50, READ_MS = 1_000;
/** What a page says of itself to whoever runs no script (ADR 132): `head` in what its address answers as JSON. It is asked as
 *  nobody, whoever looks, as the page is the same for all. Refused, broken or slow: the page goes out without. */
async function headOf(env: Env, ctx: ExecutionContext, request: Request, url: URL, app: string, scope: string, path: string): Promise<unknown> {
  const said = serve(new Request(url, { headers: { accept: "application/json" } }), env, ctx, url, app, scope, path)
    .then(async (r) => (r.ok && r.headers.get("content-type")?.startsWith("application/json") ? ((await r.json()) as any)?.head ?? null : null)).catch(() => null);
  // (Late, it is worked out all the same: some of it is remembered then, and whoever looks next has it in time.)
  ctx.waitUntil(said);
  // (Every browser says how it asks: Fetch Metadata. Nobody else does.)
  return Promise.race([said, new Promise((on) => setTimeout(on, request.headers.has("sec-fetch-mode") ? HEAD_MS : READ_MS, null))]);
}

/** The web apps a browser was given lately (ADR 84), by digest: what each says of its files, and its page, which every
 *  visitor asks for each time. Neither ever changes. */
const webs = new Map<string, Promise<{ manifest: any; begins: number; page?: Promise<string> } | null>>();
async function fileOf(env: Env, digest: string, name: string, page?: { base: string; served: { [name: string]: string }; head: Promise<unknown>; at: string }): Promise<Response | null> {
  if (!webs.has(digest)) {
    if (webs.size >= 100) webs.delete(webs.keys().next().value!);
    const web = shared(registry(env).web(digest) as Promise<string | null>).then((said) => (said === null ? null : { manifest: JSON.parse(said), begins: beginsAfter(said) }));
    webs.set(digest, web);
    web.then((it) => it || webs.delete(digest), () => webs.delete(digest));
  }
  const web = await webs.get(digest)!, file = web && ask({ op: "webFile", manifest: web.manifest, name, page: !!page });
  if (!file) return null;
  const read = () => piece(env, digest, web.begins + file.from, web.begins + file.to);
  if (page && !web.page) { web.page = shared(read().then((it) => it.text())); web.page.catch(() => { delete web.page; }); }
  const { status, type, headers } = file.answer;
  const body = page ? ask({ op: "based", page: await web.page!, base: page.base, head: await page.head as any, at: page.at }) : (await read()).body;
  return new Response(body, { status, headers: { "content-type": type, ...headers, ...page?.served, ...packing(type, typeof body === "string" ? body.length : file.to - file.from) } });
}

/** What tools.ts needs of the front door. */
const front = { business, subjectOf, send };
