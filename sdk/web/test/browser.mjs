// A browser made of a few lines, for the tests of the web SDK: what is asked lies in `asked` until a test answers it.
import assert from "node:assert/strict";

const give = (name, value) => Object.defineProperty(globalThis, name, { value, configurable: true, writable: true });
export const at = {
  pathname: "/app/main/desk", search: "", get href() { return `http://here${this.pathname}${this.search}`; },
  /** The page is at another address. */
  goes(to) { ({ pathname: this.pathname, search: this.search } = new URL(to)); },
  assign(to) { left.push(to); },
}, kept = new Map();
/** The addresses outside that a page went to. And what one tab keeps for itself. */
export const left = [], tab = new Map();
give("sessionStorage", { getItem: (k) => tab.get(k) ?? null, setItem: (k, v) => tab.set(k, v), removeItem: (k) => tab.delete(k) });
give("history", { replaceState: (_, __, to) => at.goes(to) }); give("removeEventListener", (name, does) => { listens[name] = (listens[name] ?? []).filter((one) => one !== does); });
give("location", at); give("window", globalThis); give("document", { hidden: false, baseURI: "http://here/" }); give("navigator", { onLine: true });
/** What the page listens for, by name: in another tab somebody signs in, say. */
export const listens = {}; give("addEventListener", (name, does) => { (listens[name] ??= []).push(does); }); export const intervals = []; give("setInterval", (run, ms) => { intervals.push({ run, ms }); return intervals.length; });
give("localStorage", { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v), removeItem: (k) => kept.delete(k) });
let socket;
give("WebSocket", class { constructor() { socket = this; } });
export const asked = [];
give("fetch", (url, { method = "GET", headers = {}, body, signal } = {}) => new Promise((on, off) => {
  const it = {
    url: url.replace("http://here", ""), path: url.replace("http://here", "").split("?")[0], method, body: body && JSON.parse(body), key: headers["idempotency-key"], then: headers["x-then"], theirs: headers["x-then-as"], watch: headers["x-watch"], by: headers.authorization, given: false,
    /** Answers it. */
    says: (body, status = 200, more = {}) => { on(new Response(JSON.stringify(body), { status, headers: { "x-appd": "1", ...more } })); return soon(); },
    /** Something else answers in appd's place. */
    instead: (text, status = 200) => { on(new Response(text, { status })); return soon(); },
    /** The same for a press that asked for the screen too. */
    with: (answer, then, status = 200, more = {}) => it.says({ status, answer, then }, status, more),
    /** Several presses in one request: what each of them was, and an answer for each, or for the first of them: `[answer, status, headers]`. */
    asks: body?.includes('"asks"') ? JSON.parse(body).asks.map((one) => ({ ...one, body: one.body && JSON.parse(one.body) })) : undefined,
    each: (answers, then = null, more = {}) => it.says({ answers: answers.map(([answer, status = 200, headers = {}]) => ({ status, headers, answer })), then }, 200, more),
    /** The connection breaks: while an answer comes, and before one does. */
    halfway: () => { on(new Response(new ReadableStream({ start(body) { body.enqueue(new TextEncoder().encode('{"status":')); body.error(new TypeError("terminated")); } }), { headers: { "x-appd": "1" } })); return soon(); },
    breaks: () => { off(new TypeError("fetch failed")); return soon(); },
  };
  signal?.addEventListener("abort", () => { it.given = true; off(signal.reason); });
  asked.push(it);
}));
export const { App } = await import("../src/index.ts");

const real = globalThis.setTimeout;
// (No test waits for what a page does after ten seconds.)
give("setTimeout", (run, ms) => { const timer = real(run, ms); if (ms >= 5000) timer.unref(); return timer; });
const usual = globalThis.setTimeout;
export const soon = () => new Promise((on) => real(on, 60));
/** Every wait is over at once while this runs. What was waited for is what it returns. */
export async function hurried(run) {
  const waits = [];
  give("setTimeout", (over, ms = 0) => { waits.push(ms); return real(over, 0); });
  try { await run(); } finally { give("setTimeout", usual); }
  return waits;
}

/** A screen as a host says it: panels, each `{ id, blocks }`. */
export const screen = (name, ...panels) => ({ shell: { home: "home" }, screen: { name, title: name }, nav: [], panels: panels.map((p) => ({ from: "main/one", slot: "main", version: JSON.stringify(p.blocks), ...p })) });
export const says = (name, text = name) => screen(name, { id: "said", blocks: [{ text }] });
export const drawn = (it) => it.view.panels.map((p) => p.pieces[0].text).join();
export const said = (body) => socket.onmessage({ data: JSON.stringify(body) });

/** A page at the application's first screen, which it has, with a watch. */
export async function opened(first = says("home")) {
  asked.length = 0; kept.clear(); tab.clear(); at.goes("http://here/app/main/desk"); for (const name in listens) delete listens[name];
  const app = new App(), home = app.screen(app.place());
  home.updates = 0; home.leave_ = home.subscribe(() => { home.updates++; });
  said({ watch: "w1" });
  await asked[0].says(first); await asked[1].says(first);
  assert.equal(home.view.state, "here");
  asked.length = 0; home.updates = 0;
  return { app, home };
}
/** Show a screen, in the place of another. */
export function goes(app, from, to) { const it = app.screen(to); it.leave_ = it.subscribe(() => {}); from.leave_(); return it; }
/** A clock that stands still between two of its steps. */
export const clock = (t) => { t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: Date.now() }); return async (ms) => { t.mock.timers.tick(ms); await soon(); }; };
export const waits = (app) => app.view.notice?.what === "waiting";
