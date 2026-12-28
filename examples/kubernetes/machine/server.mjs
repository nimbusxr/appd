// The cluster's API, as a machine uses it: what it follows there, and what it has to say. Where the API cannot be reached,
// what is to be said is kept, with the time it happened, and sent in order when it can be again.
import { randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const sleep = (ms) => new Promise((on) => setTimeout(on, ms));
/** A time as Kubernetes writes it. */
export const time = (ms = Date.now()) => new Date(ms).toISOString().replace(/\.\d+Z$/, "Z");
/** Several machines may write into one terminal: each line says whose it is (`log.machine`). */
export const log = (text) => console.log(`${new Date().toTimeString().slice(0, 8)}  ${log.machine}  ${text}`);

/** What is to be there still after this program, or this machine, was started again. */
export class Kept {
  constructor(folder) { this.folder = folder; mkdirSync(folder, { recursive: true }); this.soon = new Map(); }
  read(name, none) { try { return JSON.parse(readFileSync(join(this.folder, `${name}.json`), "utf8")); } catch { return none; } }
  /** Written in a moment, as `what` says it is then. */
  write(name, what) { if (!this.soon.has(name)) this.soon.set(name, { what, timer: setTimeout(() => this.now(name), 50) }); }
  now(name) {
    const { what, timer } = this.soon.get(name), file = join(this.folder, `${name}.json`);
    clearTimeout(timer);
    this.soon.delete(name);
    writeFileSync(`${file}.new`, JSON.stringify(what()));
    renameSync(`${file}.new`, file);
  }
  all() { for (const name of [...this.soon.keys()]) this.now(name); }
}

/** The API was there, and this is its answer: no. */
export class Refused extends Error { constructor(status, message) { super(message); this.status = status; } }
/** It was there, and broke down over this. */
class Broke extends Error {}

export class Server {
  /** @param {string} url  @param {Kept} kept */
  constructor(url, kept) {
    this.url = url;
    this.kept = kept;
    /** What was not answered yet, the oldest first. */
    this.waiting = kept.read("to-say", []);
    this.lanes = new Set();
    /** Since when the API cannot be reached. Null: it can. */
    this.away = null;
    /** The line there. Once it is cut, whatever uses it fails at once. */
    this.line = new AbortController();
    for (const { lane } of this.waiting) void this.send(lane);
  }

  /** Takes the line away by hand, for whoever wants to see what a machine does then; and gives it back. */
  cut() { const why = new Error("the line is cut"); this.line.abort(why); this.is(false, why.message); }
  join() { if (this.line.signal.aborted) this.line = new AbortController(); }

  /** `signal`: the answer goes on, until that ends it. */
  async ask(method, path, body, { type = "application/json", key, signal } = {}) {
    for (let tries = 0; ; tries++) {
      let answer, text;
      try {
        answer = await fetch(this.url + path, { method, body: body && JSON.stringify(body), signal: AbortSignal.any([this.line.signal, signal ?? AbortSignal.timeout(10_000)]), headers: { accept: "application/json", ...(body && { "content-type": type }), ...(key && { "idempotency-key": key }) } });
        if (!(answer.ok && signal)) text = await answer.text();
      } catch (e) { this.is(false, e.cause?.code ?? e.message); throw e; }
      if (answer.ok) { this.is(true); return signal ? answer : text && JSON.parse(text); }
      const said = /^\s*\{/.test(text) ? JSON.parse(text) : null, why = said?.message ?? said?.error?.message ?? text.slice(0, 200);
      if (said?.kind === "Status" && answer.status < 500 && answer.status !== 429) { this.is(true); throw new Refused(answer.status, why); }
      if (answer.status === 500 || answer.status === 502) { this.is(true); throw new Broke(why); }
      // It is there, and asks for a moment.
      if (answer.headers.has("retry-after") && tries < 5) { await sleep(1000); continue; }
      // Somebody on the way has no answer from it, or it is not there yet.
      this.is(false, `${answer.status} ${why}`);
      throw new Error(why);
    }
  }
  is(there, why) {
    if (there === (this.away === null)) return;
    if (there) log(`the API is there again, after ${Math.round((Date.now() - this.away) / 1000)} s; to be said: ${this.waiting.length}`);
    else log(`the API cannot be reached (${why}): what runs here goes on`);
    this.away = there ? null : Date.now();
    if (!there) return;
    for (const lane of new Set(this.waiting.map((one) => one.lane))) void this.send(lane);
    this.returned?.();
  }
  /** Waits so long, or until the API is there again. */
  wait(ms) { return Promise.race([sleep(ms), new Promise((on) => { this.returned = on; })]); }

  /** Something the cluster is to know. It is sent until it is answered, after what was said before in the same `lane`. What was
   *  to be said under the name `instead` and was not sent yet is not said any more. */
  say(lane, method, path, body, { type, instead } = {}) {
    if (instead) this.waiting = this.waiting.filter((one) => one.lane !== lane || one.instead !== instead || one.sending);
    this.waiting.push({ lane, method, path, body, type, instead, key: randomUUID() });
    this.keep();
    void this.send(lane);
  }
  /** Whether something is still to be said under that name. */
  waits(lane, instead) { return this.waiting.some((one) => one.lane === lane && one.instead === instead); }
  keep() { this.kept.write("to-say", () => this.waiting.map(({ sending, ...one }) => one)); }
  async send(lane) {
    if (this.lanes.has(lane)) return;
    this.lanes.add(lane);
    try {
      for (let one, broke = 0; (one = this.waiting.find((is) => is.lane === lane)); broke = 0) {
        for (;;) {
          one.sending = true;
          try { await this.ask(one.method, one.path, one.body, one); break; } catch (e) {
            // (Of a pod that is gone by now there is nothing to say.)
            if (e instanceof Refused) { if (e.status !== 404 && e.status !== 409) log(`${one.method} ${one.path}: ${e.status} ${e.message}`); break; }
            if (e instanceof Broke && ++broke === 10) { log(`${one.method} ${one.path} is given up: ${e.message}`); break; }
            one.sending = false;
            if (this.away !== null) return; // (`is` goes on with it)
            await sleep(500 * (broke || 1));
            if (!this.waiting.includes(one)) break; // (something else is said instead)
          }
        }
        this.waiting = this.waiting.filter((is) => is !== one);
        this.keep();
      }
    } finally { this.lanes.delete(lane); }
  }

  /** What there is of something, and what becomes of it, for as long as this program runs: `all` hears the whole of it, whenever
   *  that has to be read anew, and `one` each change after that. */
  async follow(path, { fields, all, one }) {
    const under = `${path}?${fields ? `fieldSelector=${encodeURIComponent(fields)}&` : ""}`;
    for (let seen = null; ; ) {
      const ends = new AbortController();
      let quiet;
      const heard = () => { clearTimeout(quiet); quiet = setTimeout(() => ends.abort(), 45_000); };
      try {
        if (seen === null) {
          const said = await this.ask("GET", under);
          await all(said.items ?? []);
          seen = said.metadata.resourceVersion;
        }
        const answer = await this.ask("GET", `${under}watch=1&allowWatchBookmarks=true&resourceVersion=${seen}`, null, { signal: ends.signal });
        heard();
        let left = "";
        for await (const some of answer.body.pipeThrough(new TextDecoderStream())) {
          heard();
          const lines = (left + some).split("\n");
          left = lines.pop();
          for (const line of lines) if (line.trim()) {
            const { type, object } = JSON.parse(line);
            if (type === "ERROR") throw new Refused(object.code, object.message);
            if (type !== "BOOKMARK") await one(type, object);
            seen = object.metadata.resourceVersion;
          }
        }
        await sleep(200);
      } catch (e) {
        // What happened since is too long ago to be told one by one: the whole of it again.
        if (e instanceof Refused) seen = null;
        await sleep(1000);
      } finally { clearTimeout(quiet); }
    }
  }
}
