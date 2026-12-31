// For tests: a durable object of this host as it is, run by node, with a clock of its own. What workerd is to it is
// played here: its database is node's SQLite, its alarm waits for the clock, and nothing else runs.
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { pathToFileURL } from "node:url";
import esbuild from "esbuild";
import * as builds from "../cli/build.mjs";

/** Each is built once for a file of tests, with the first thing that it loads. That belongs at its top and not into a test: behind somebody else's build in this
 *  folder it can take a minute, and the whole process waits for it. */
const once = (build) => { let made; return () => (made ??= build()); }, core = once(builds.core);
export const nodeInside = once(builds.nodeInside);

/** What a file of the host exports, or several together, with the core in it. `as`: what the test makes of its text first. */
export async function load(file, as) {
  const at = mkdtempSync(join(tmpdir(), "appd-host-")), files = [file].flat().map((one) => join(import.meta.dirname, "src", one));
  let [entry] = files;
  try {
    writeFileSync(join(at, "core.wasm"), await core());
    if (files.some((one) => one.endsWith("server.ts"))) writeFileSync(join(at, "node.wasm"), await nodeInside());
    if (files.length > 1) writeFileSync(entry = join(at, "all.ts"), files.map((one) => `export * from ${JSON.stringify(one)};\n`).join(""));
    if (as) { const text = as(readFileSync(entry, "utf8")); writeFileSync(entry = join(at, entry.endsWith(".ts") ? "text.ts" : "text.mjs"), text); }
    const played = { name: "played", setup(build) {
      build.onResolve({ filter: /^cloudflare:workers$|\.wasm$|^\.\/limits\.js$/ }, ({ path }) => ({ path, namespace: "played" }));
      build.onLoad({ filter: /./, namespace: "played" }, ({ path }) => ({ contents: path === "./limits.js" ? "export const held = null;" : path.endsWith("component.wasm") ? "export default null;" : path.endsWith(".wasm")
        ? `import { readFileSync } from "node:fs"; export default new WebAssembly.Module(readFileSync(${JSON.stringify(join(at, path.endsWith("node.wasm") ? "node.wasm" : "core.wasm"))}));`
        : "export class DurableObject { constructor(ctx, env) { this.ctx = ctx; this.env = env; } }\nexport class WorkerEntrypoint extends DurableObject {}\nexport class RpcTarget {}\nexport const tracing = { getActiveSpan: () => null }, abortIsolate = null, waitUntil = (work) => { work.catch(() => {}); };" }));
    } };
    await esbuild.build({ entryPoints: [entry], bundle: true, format: "esm", platform: "node", target: "es2022", loader: { ".txt": "text" }, outfile: join(at, "it.mjs"), logLevel: "warning", plugins: [played] });
    return await import(pathToFileURL(join(at, "it.mjs")).href);
  } finally { rmSync(at, { recursive: true, force: true }); }
}

/** The side of a component that this host supplies (src/shim.js.txt), with `guest` in the place of the class that runs its code. */
export function side(guest) {
  globalThis.appdTestGuest = guest;
  return load("shim.js.txt", (text) => {
    const runs = /^class Guest \{\n[\s\S]*?\n\}\n/m;
    if (!runs.test(text)) throw new Error("there is no class Guest in src/shim.js.txt any more");
    // (workerd takes a function that a module exports for something that serves requests: only a test asks for these.)
    return text.replace(runs, "const Guest = globalThis.appdTestGuest;\n") + "\nexport { answered, refused, told };\n";
  });
}

/** What an object keeps, whichever process has it: its database, its keys and when it is to be woken. */
export function stored() {
  const db = new DatabaseSync(":memory:"), keys = new Map(), it = { db, keys, alarm: null };
  const taken = (v) => (v instanceof ArrayBuffer ? new Uint8Array(v) : v), given = (v) => (v instanceof Uint8Array ? v.slice().buffer : v), made = new Map();
  it.storage = {
    sql: {
      exec(sql, ...with_) {
        const one = made.get(sql) ?? db.prepare(sql);
        if (!/^\s*(CREATE|DROP|ALTER)/i.test(sql)) made.set(sql, one);
        const rows = /^\s*(SELECT|WITH|PRAGMA)|\bRETURNING\b/i.test(sql) ? one.all(...with_.map(taken)).map((row) => Object.fromEntries(Object.entries(row).map(([k, v]) => [k, given(v)]))) : (one.run(...with_.map(taken)), []);
        return { toArray: () => rows, one: () => rows[0], [Symbol.iterator]: () => rows[Symbol.iterator]() };
      },
    },
    kv: { get: (k) => structuredClone(keys.get(k)), put: (k, v) => { keys.set(k, structuredClone(v)); }, delete: (k) => keys.delete(k), list: ({ prefix = "" } = {}) => [...keys].filter(([k]) => k.startsWith(prefix)).sort(([a], [b]) => (a < b ? -1 : 1)) },
    setAlarm: async (at) => { it.alarm = at; },
    getAlarm: async () => it.alarm,
    deleteAlarm: async () => { it.alarm = null; },
    deleteAll: async () => { keys.clear(); made.clear(); for (const { name } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all()) db.exec(`DROP TABLE "${name}"`); },
  };
  return it;
}

/** workerd's file interface, as far as the host uses it (src/builds.ts). `files`: what is in the bucket. */
export function bucket() {
  const files = new Map(), said = (key, { bytes, print, at }) => ({ key, size: bytes.length, uploaded: new Date(at), checksums: { sha256: Uint8Array.fromHex(print).buffer } });
  return {
    files,
    head: async (key) => (files.has(key) ? said(key, files.get(key)) : null),
    get: async (key, { range: { offset = 0, length = Infinity } = {} } = {}) => {
      const file = files.get(key), bytes = file?.bytes.slice(offset, offset + length);
      return file ? { ...said(key, file), body: new Blob([bytes]).stream(), bytes: async () => bytes } : null;
    },
    put: async (key, bytes, { sha256: print, onlyIf }) => {
      if (createHash("sha256").update(bytes).digest("hex") !== print) throw new Error("the SHA-256 is another");
      if (onlyIf?.etagDoesNotMatch === "*" && files.has(key)) return null;
      files.set(key, { bytes: bytes.slice(), print, at: Date.now() });
      return said(key, files.get(key));
    },
    list: async ({ prefix }) => ({ objects: [...files].filter(([key]) => key.startsWith(prefix)).map(([key, file]) => said(key, file)), truncated: false }),
    delete: async (keys) => { for (const key of [keys].flat()) files.delete(key); },
  };
}

/** A clock that goes only when it is told to: `Date.now` is what it says. Once it is stopped no time goes by on it any more: there
 *  a test ends that was cancelled (`--test-timeout`), and would go on for good otherwise. */
export function clock(from = Date.UTC(2027, 0, 5, 9)) {
  const real = Date.now;
  let now = from, stopped = false;
  const it = {
    get now() { return now; },
    set now(to) { if (stopped) throw new Error("the clock was stopped: the test is over"); now = to; },
    stop: () => { stopped = true; Date.now = real; },
  };
  Date.now = () => it.now;
  /** Lets time go by, and wakes an object whenever its alarm says. `kept`: what keeps it, `who`: who it is by then. */
  it.passes = (ms, kept, who) => it.passesFor(ms, new Map(kept ? [["", { kept, who }]] : []));
  /** The same for several objects, by their names. */
  it.passesFor = async (ms, objects) => {
    for (const until = it.now + ms, due = ({ kept }) => kept.alarm ?? Infinity; ; ) {
      const next = [...objects.values()].reduce((a, b) => (a && due(a) <= due(b) ? a : b), null);
      if (!next || due(next) > until) { it.now = until; return; }
      it.now = Math.max(it.now, due(next));
      next.kept.alarm = null;
      await (await next.who()).alarm();
    }
  };
  return it;
}
/** Before each of many histories: ends a test that was cancelled. (Where a history waits for nothing but itself, nobody else gets a
 *  turn, and so nobody cancels it either.) */
export const unlessCancelled = async ({ signal }) => { await new Promise((on) => setImmediate(on)); signal.throwIfAborted(); };
/** The same numbers each time, for a seed. */
export const dice = (seed) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };

const turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };
const empty = () => ({ db: new DatabaseSync(":memory:"), keys: new Map(), alarm: null });
const DOES = {
  put: (it, key, value) => it.keys.set(key, value),
  delete: (it, key) => it.keys.delete(key),
  sql: (it, sql, with_) => it.db.prepare(sql).run(...with_),
  alarm: (it, at) => { it.alarm = at; },
  all: (it) => { it.db.close(); Object.assign(it, empty()); },
};

/** One durable object with its facets, in a process that may end at any moment. What is written in any of them gets to the disk
 *  after a while, all in one order; when the process ends, what had got there is left, and maybe some of what came next. An
 *  answer leaves the object, or a facet, when what that had written is on the disk, but for what it said nobody waits
 *  for. An alarm that is to ring earlier than the last is first told to whoever rings it, and what is written with
 *  it goes to the disk only then. (All this is workerd's: io/actor-sqlite.c++, and framework/relay/workerd for the one order.)
 *  `make`: the object, given its `ctx`. */
export function machine(make, roll) {
  let written = [], safe = 0, life;
  /** What there is of the object ("") or a facet of it, when all that was written of it has been done. */
  const read = (name) => { const it = empty(); for (const { of, does } of written) if (of === name) for (const [what, ...with_] of does) DOES[what](it, ...with_); return it; };
  const reaches = async (mine) => {
    if (mine.reaching) return;
    for (mine.reaching = true; safe < written.length; ) {
      await turns(Math.floor(roll() * 4));
      if (mine.over) return;
      written[safe++].there();
    }
    mine.reaching = false;
  };
  /** What an object or a facet has to store things in. `mine`: who has it, until that is over; `process`: in which. */
  function storage(name, process, mine = process) {
    const it = read(name), all = [], confirmed = [];
    let open = null, within = null, queue = Promise.resolve(), queued = 0, ringing = false;
    const alive = () => { if (process.over || mine.over) throw mine.over ?? process.over; };
    const append = (entry) => { written.push(entry); void reaches(process); };
    const commit = (does, wait) => {
      const entry = { of: name, does }, early = does.some(([what, at]) => what === "alarm" && at !== null);
      const there = new Promise((on) => { entry.there = on; });
      all.push(there);
      if (wait) confirmed.push(there);
      if (!early && !queued) return append(entry);
      queued++;
      queue = queue.then(async () => { if (early) await turns(1 + Math.floor(roll() * 6)); queued--; if (!process.over && !mine.over) append(entry); });
    };
    const close = () => { if (open) { const { does, wait } = open; open = null; if (!process.over && !mine.over) commit(does, wait); } };
    const write = (what, wait = true) => {
      alive();
      DOES[what[0]](it, ...what.slice(1));
      if (within) return within.push(what);
      if (!open) { open = { does: [], wait: false }; setImmediate(close); }
      open.does.push(what);
      open.wait ||= wait;
    };
    const kv = {
      get: (key) => { alive(); return structuredClone(it.keys.get(key)); },
      put: (key, value, wait) => write(["put", key, structuredClone(value)], wait),
      delete: (key) => { const had = it.keys.has(key); if (had) write(["delete", key]); return had; },
      list: ({ prefix = "", limit = Infinity } = {}) => { alive(); return structuredClone([...it.keys].filter(([key]) => key.startsWith(prefix)).sort(([a], [b]) => (a < b ? -1 : 1)).slice(0, limit)); },
    };
    return {
      it, ringing: (is) => { ringing = is; },
      gate: async () => { close(); await Promise.all(confirmed); },
      storage: {
        kv,
        sql: { exec(sql, ...with_) {
          alive();
          const rows = /^\s*SELECT/i.test(sql) ? it.db.prepare(sql).all(...with_).map((row) => ({ ...row })) : (write(["sql", sql, with_]), []);
          return { toArray: () => rows, one: () => rows[0], [Symbol.iterator]: () => rows[Symbol.iterator]() };
        } },
        transactionSync(does) {
          alive();
          close();
          const before = new Map(it.keys);
          it.db.exec("BEGIN");
          within = [];
          try {
            const answer = does();
            it.db.exec("COMMIT");
            if (within.length) commit(within, true);
            return answer;
          } catch (e) { it.db.exec("ROLLBACK"); it.keys = before; throw e; } finally { within = null; }
        },
        put: async (key, value, { allowUnconfirmed = false } = {}) => kv.put(key, value, !allowUnconfirmed),
        setAlarm: async (at, { allowUnconfirmed = false } = {}) => { write(["alarm", at], !allowUnconfirmed); ringing = false; },
        getAlarm: async () => { alive(); return ringing ? null : it.alarm; },
        deleteAlarm: async ({ allowUnconfirmed = false } = {}) => { write(["alarm", null], !allowUnconfirmed); ringing = false; },
        deleteAll: async () => { alive(); if (open) open.does = []; write(["all"]); ringing = false; },
        sync: async () => { close(); await Promise.all(all); },
      },
    };
  }

  const here = {
    /** `sleeps`: nobody asked it anything for a while, so workerd let go of the object, and what it knew. Its facets go on, and
     *  the next one finds them as they are.
     *  `ends`: the process ends, now, and there is another. */
    ends() {
      if (life) {
        life.over = new Error("this process has ended");
        written = written.slice(0, safe + Math.floor(roll() * (written.length - safe + 1)));
        safe = written.length;
      }
      const mine = life = { over: null }, facets = new Map(), root = storage("", mine);
      /** What this process does ends with it: nothing comes back, and nobody goes on. */
      const living = async (work) => { const said = await work; return mine.over ? new Promise(() => {}) : said; };
      const facet = (name, start) => async (method, ...args) => {
        await living(root.gate());
        let one = facets.get(name);
        if (!one) {
          facets.set(name, one = { over: null });
          one.broken = new Promise((_, no) => { one.break = no; });
          one.broken.catch(() => {});
          one.it = (async () => { const { class: { of, props } } = await living(start()); one.has = storage(name, mine, one); return new of({ props, storage: one.has.storage }, {}); })();
        }
        // An answer that has something to call in it: whoever has the answer may, for as long as the facet is there.
        const told = async (work) => {
          const said = await living(Promise.race([(async () => { const said = await work(await one.it); await one.has.gate(); return said; })(), one.broken]));
          if (!said || typeof said !== "object" || Array.isArray(said)) return structuredClone(said);
          return Object.fromEntries(Object.entries(said).map(([key, is]) => [key, typeof is === "function" ? async () => { await living(root.gate()); return told(() => is()); } : structuredClone(is)]));
        };
        return told((it) => it[method](...structuredClone(args)));
      };
      const abort = (name, why) => { const one = facets.get(name); facets.delete(name); if (one) { one.over = why; one.break(why); } };
      const ctx = {
        storage: root.storage, id: "it", waitUntil: (work) => { work.catch(() => {}); }, blockConcurrencyWhile: (does) => (here.ready = does()),
        facets: {
          get: (name, start) => new Proxy({}, { get: (_, method) => (method === "then" ? undefined : (...args) => facet(name, start)(method, ...args)) }), abort,
          delete(name) { abort(name, new Error("deleted")); written.push({ of: name, does: [["all"]], there: () => {} }); void reaches(mine); },
        },
      };
      here.root = root;
      (here.sleeps = () => { here.ready = null; here.it = make(ctx); })();
    },
    /** An answer of the object to `ask`. None: the process ended first, which it does after so many `turns` if any are given. */
    async answers(ask, after = null) {
      const { it, root, ready } = here, asked = (ready ? ready.then(() => ask(it)) : ask(it)).then((value) => ({ value }), (error) => ({ error })).then(async (said) => { await root.gate(); return said; });
      if (after === null) return asked;
      const said = await Promise.race([asked, turns(after)]);
      // (Where something it waited for ended that process already, there is another by now, which goes on.)
      if (!said && here.root === root) here.ends();
      return said ?? null;
    },
    /** When it is to be woken, and that it is. */
    get alarm() { return here.root.it.alarm; },
    async rings(after = null) {
      const { root } = here;
      root.ringing(true);
      return here.answers(async (it) => {
        await it.alarm();
        if (await root.storage.getAlarm() === null) await root.storage.setAlarm(null);
        await root.storage.sync();
      }, after);
    },
    /** What is on the disk, or will be. */
    left: () => Object.fromEntries([...new Set(written.map(({ of }) => of))].map((name) => {
      const { db, keys, alarm } = read(name);
      return [name, { keys: Object.fromEntries(keys), tables: db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all().map((row) => row.name), alarm }];
    }).filter(([, { keys, tables, alarm }]) => Object.keys(keys).length || tables.length || alarm !== null)),
  };
  here.ends();
  return here;
}
