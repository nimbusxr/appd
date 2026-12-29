// What makes a web app go on with no connection (ADR 83): the application's own components, run in
// the browser by the same device host a phone runs, and the page and its files, kept beside them.
//
// It belongs to one release of a web app, whose files it lies among, and looks after one scope,
// /{app}/{scope}/. The browser starts it when a page asks something and ends it when it likes: all
// it knows is on disk before anybody hears of it.
import { looks } from "../src/looks.ts";
import { startNode, type Node } from "./node.ts";

declare const self: ServiceWorkerGlobalScope;
/** The files of the web app it came with (`appd build` puts them here). */
declare const FILES: string[];

const NODE = "browser", KEPT_MS = 4000;
/** That an answer goes on, and from where (framework/core/src/follows.rs). */
const FOLLOWS = "x-appd-follows";
const files = new URL("./", self.location.href), scope = new URL(self.registration.scope), app = scope.pathname.split("/")[1]!;
const shelf = `appd ${scope.pathname}`, mine = `${shelf} ${files.pathname}`;
/** appd answered this, and not a page that stands where it should be (framework/core/src/browsers.rs). */
const its = (r: Response): boolean => r.headers.has("x-appd");

self.addEventListener("install", (e) => e.waitUntil((async () => {
  const kept = await caches.open(mine);
  // All of them, or it is tried another time: what is kept is not asked for again.
  await Promise.all(FILES.map(async (name) => {
    const at = new Request(new URL(name, files), { cache: "force-cache" }), file = await fetch(at);
    if (!file.ok || !its(file)) throw new Error(`${name} did not come: HTTP ${file.status}`);
    await kept.put(at, file);
  }));
  await self.skipWaiting();
})()));
self.addEventListener("activate", (e) => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (name.startsWith(`${shelf} `) && name !== mine) await caches.delete(name);
  await self.clients.claim();
})()));

// ---- the node: one for this scope, whichever worker has it -------------------------------------------
let running: Promise<Node> | null = null;
function node(): Promise<Node> {
  return (running ??= (async () => {
    // Two workers with one database would each undo what the other wrote. Whoever has this lock is the
    // only one; it goes with the worker.
    await new Promise<void>((on) => void navigator.locks.request(shelf, () => { on(); return new Promise(() => {}); }));
    return open();
  })().catch((e) => { running = null; throw e; }));
}
async function open(): Promise<Node> {
  const wasm = await kept("node.wasm");
  const started: Node = await startNode(shelf, wasm, { origin: self.location.origin, app: decodeURIComponent(app), says: navigator.userAgent }, (why) => {
    // What it had in memory is no use. What it had written down is, and the next one starts from that.
    console.error("[appd] starts again from what was kept:", why);
    running = open(); running.catch(() => { running = null; });
  });
  return started;
}
async function kept(name: string): Promise<Response> { const at = new URL(name, files); return (await caches.match(at, { cacheName: mine })) ?? fetch(at); }

/** Nobody answered when the origin was last asked, nor anything in its place. */
let away = false;
/** Word for whoever has a page open: what it shows may be stale, and how it is with the connection. */
async function tell(from: Node): Promise<any> {
  const { status, said } = from.status(); away = status?.link === "down" && status.instead === null;
  if (said.length) for (const page of await self.clients.matchAll()) page.postMessage({ appd: "said" });
  return status;
}

/** Catch up, one at a time. Asked for while it does, it looks again when it is done: there may be more. */
let ticking: Promise<void> | null = null, again = false;
function tick(): Promise<void> {
  if (ticking) { again = true; return ticking; }
  return (ticking = (async () => {
    do { again = false; const it = await node(); await it.tick(); await it.keep(); await tell(it); } while (again);
  })().catch((e) => console.warn("[appd]", e)).finally(() => { ticking = null; }));
}
/** What goes on beside that: an origin that is slow to answer is waited for in here. */
let telling: Promise<void> | null = null;
const tells = (): Promise<void> => (telling ??= (async () => { const it = await node(); await it.tells(); await it.keep(); await tell(it); })().catch((e) => console.warn("[appd]", e)).finally(() => { telling = null; }));
self.addEventListener("message", (e) => {
  if (e.data?.appd === "tick") e.waitUntil(Promise.all([tick(), tells()]));
  // A page of this scope that has no worker yet.
  else if (e.data?.appd === "here") e.waitUntil(self.clients.claim());
});

// ---- what a page asks ----------------------------------------------------------------------------------
self.addEventListener("fetch", (e) => {
  const { request } = e, url = new URL(request.url);
  if (url.origin !== scope.origin) return;
  if (url.pathname === `/_edge/nodes/${NODE}` || url.pathname.startsWith(`/_edge/nodes/${NODE}/`)) e.respondWith(control(request, url.pathname.split("/")[4]));
  else if (url.pathname.startsWith(files.pathname)) e.respondWith(caches.match(request, { cacheName: mine }).then((had) => had ?? fetch(request)));
  else if (!url.pathname.startsWith(`/${app}/`) || url.pathname.includes("/_web/")) return;
  else e.respondWith(request.mode === "navigate" ? page(request) : answer(request, url, e));
});

/** The page is the same at every address, and is the one this worker came with when nobody can be asked for a newer one. */
async function page(request: Request): Promise<Response> {
  if (!away) try {
    const r = await fetch(request, { signal: AbortSignal.timeout(KEPT_MS) });
    // (Where a redirect leads no script is told. On the way to the origin there may be somewhere to sign in.)
    if ((its(r) && !r.headers.has("x-appd-away")) || r.type === "opaqueredirect") return r;
  } catch { /* nobody there, or not soon enough */ }
  // (What says that the page has a worker stands before all else that names a file: framework/cli/src/make.rs.)
  // What a browser may do with it was said with it, and goes for this one as well (framework/core/src/browsers.rs).
  const had = await kept("index.html"), text = await had.text(), headers = new Headers();
  for (const name of ["content-type", "content-security-policy", "referrer-policy", "x-content-type-options"]) if (had.headers.has(name)) headers.set(name, had.headers.get(name)!);
  return new Response(text.replace('<link rel="appd-worker"', (first) => `<base href="${files.pathname}">${first}`), { headers });
}

async function answer(request: Request, url: URL, e: ExtendableEvent): Promise<Response> {
  // (A body is read once, and whoever only looks may have to be passed on after all.)
  const only = looks(request.method), sent = only ? request.clone() : request;
  try {
    const it = await node(), body = it.means(request.method).carries ? new Uint8Array(await request.arrayBuffer()) : new Uint8Array(0);
    const said = await it.handle({ method: request.method, path: url.pathname, query: url.search.slice(1), headers: [...request.headers] }, body);
    // A change is on disk before anybody is told of it. What a look leaves behind can wait.
    const keeping = it.keep().then(() => tell(it)).then(() => {});
    if (only) e.waitUntil(keeping.catch(() => {})); else await keeping;
    // And then what follows from it: a copy of what somebody who signed in may see, say.
    e.waitUntil(tick());
    const headers = new Headers(said.headers);
    if (headers.has(FOLLOWS)) {
      // The browser ends this worker when it likes, so an answer goes on past it, from the origin, which is asked for all of it: up to
      // nothing. Cut off, it ends with what there is.
      if (!headers.has("x-appd-offline")) { const all = new Headers(request.headers); all.set(FOLLOWS, ":"); return fetch(new Request(request, { headers: all })); }
      headers.delete(FOLLOWS);
    }
    return new Response([204, 304].includes(said.status) || request.method === "HEAD" ? null : said.body as BodyInit, { status: said.status, headers });
  } catch (why) {
    // This browser cannot do it: as if there were no worker, if this can still be said.
    if (only) return fetch(sent);
    return Response.json({ error: { code: "NOT_KEPT", message: `this browser could not keep it: ${(why as Error).message}` } }, { status: 503 });
  }
}

/** What a page asks of the node itself: how it is, and that whoever used it has left. */
async function control(request: Request, what?: string): Promise<Response> {
  const it = await node();
  if (what === "leave" && request.method === "POST") { await it.control("POST", "leave", new Uint8Array(0)); await it.keep(); void tick(); }
  else if (what || request.method !== "GET") return Response.json({ error: { code: "NOT_FOUND", message: "no such node operation" } }, { status: 404 });
  return Response.json(await tell(it));
}
