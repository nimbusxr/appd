// What came to nothing is undone, and nothing else is: SEEDS=4000 FROM=1 node --test framework/host/undo.test.mjs
//
// Random histories of one change (docs/adrs/0134). Somebody borrows books and pays a deposit for them. The change is sent again and again,
// its runs break down, are stopped, die, or are heard of late, the system that takes the deposit does not answer, what is to be undone
// cannot be for a while, and the object that has the change is another in between. The list of changes and the names of what is undone are
// the host's own (src/changes.ts, src/outside.ts), and so is the clock that goes round the lists (src/clock.ts), which in half of them cannot be
// reached; its shelf, its deposits and the time are played here.
import assert from "node:assert/strict";
import { test } from "node:test";
import { clock, dice, load, stored, unlessCancelled } from "./test-object.mjs";

const { Changes, Clock, changesOf, FINISHING_MS, owed, running, SILENT_MS, halfKnown, stays } = await load(["changes.ts", "clock.ts", "outside.ts", "runtime.ts"]);
const SEEDS = Number(process.env.SEEDS ?? 600), FROM = Number(process.env.FROM ?? 1);
const SECOND = 1000, MINUTE = 60 * SECOND, HOUR = 60 * MINUTE;
/** Nobody hands over what an overtaken run did. */
class Unsaid extends Changes { unsettled() { return false; } gone() {} }
/** It is handed over and undone, and nobody waits for that before the change is begun anew. */
class Unwaited extends Changes { unsettled() { return false; } }
/** A run that breaks down ends the attempt, whether an earlier one was heard of or not. */
class Ends extends Changes { goesOn() { return false; } unknown() {} }

/** Each run goes by what is published when it begins, not by what its attempt began in. */
class Anew extends Changes { static keeps = false; }
/** What is refused is undone at once, whichever composition refuses it. */
class Undoes extends Changes { static tells = false; }

async function history(seed, Is = Changes) {
  const { keeps = true, tells = true } = Is;
  const roll = dice(seed), one = (of) => of[Math.floor(roll() * of.length)], chance = (p) => roll() < p, some = (from, to) => from + Math.floor(roll() * (to - from));
  const time = clock(), kept = stored(), winds = stored(), started = time.now + HOUR, log = [], due = [];
  const at = () => `${((time.now - started) / 1000).toFixed(1)} s`, says = (...what) => log.push(`${at()} ${what.join(" ")}`);
  const later = (ms, does) => { due.push({ at: time.now + ms, does }); };

  // The world. Whatever is asked for under one name is done once.
  const shelf = { emma: 0, ulysses: 0 }, deposits = new Map(), notes = new Map(), loans = new Map(), names = new Set(), done = new Map(), told = new Map();
  const once = (name, does) => { if (!names.has(name)) { names.add(name); does(); } };
  /** Of an attempt: what was done in it, and what its runs that were heard of promised to undo. */
  const of = (map, attempt) => { if (!map.has(attempt)) map.set(attempt, new Set()); return map.get(attempt); };
  // While this lasts nothing can be undone.
  const away = chance(0.3) ? { from: started, until: started + some(5 * SECOND, chance(0.1) ? 2 * HOUR : 5 * MINUTE) } : { from: 0, until: 0 };
  const UNDOES = {
    back: (name, [book, n]) => once(name, () => { shelf[book] += n; }),
    repay: (name, [loan, deposit]) => { once(name, () => { deposits.get(deposit).back = true; }); once(`${name} note`, () => { if (notes.get(loan)?.deposit === deposit) notes.get(loan).back = true; }); },
    forget: (name, [loan]) => once(name, () => { if (loans.has(loan)) loans.set(loan, "forgotten"); }),
  };
  const undo = (u) => {
    if (time.now >= away.from && time.now < away.until) throw new Error("nobody there");
    UNDOES[u.method](u.id, u.args);
    undone.add(u.id.slice(0, u.id.lastIndexOf("~")).replace("~", "#"));
    says("undone", u.id.slice(-24), u.method, u.args.join(" "));
    if (chance(0.1)) throw new Error("done, and nobody heard so");
    it.undone(u.id);
  };

  let it, runs = 0;
  const id = "once:a", named = { idFromName: (name) => name, get: (name) => name }, list = changesOf({ CHANGES: named }, "library", id);
  const env = {
    // The other lists of the application have nothing.
    CHANGES: { ...named, get: (name) => ({ look: async (until) => name === list && it.look(until) }) },
    CLOCK: { ...named, get: () => ({ goesRound: async (app) => { if (seed % 2) throw new Error("nobody answers"); await winder.goesRound(app); } }) },
  };
  const winder = new Clock({ storage: winds.storage }, env), objects = new Map([["the list", { kept, who: () => it }], ["the clock", { kept: winds, who: () => winder }]]);
  const again = async () => {
    let ready;
    const next = new Is({ storage: kept.storage, waitUntil: () => {}, blockConcurrencyWhile: (does) => (ready = does()), exports: { Finisher: () => ({ undo: async (u) => undo(u), finish: async (id, known) => { void begins(known); } }) } }, env);
    await ready;
    it = next;
  };
  // It has been there for longer than the change.
  await again();
  time.now = started;

  const books = Array.from({ length: some(1, 4) }, () => one(["emma", "ulysses"])), sent = { app: "library", method: "POST", url: "http://here/library/main/loans", scope: "main", path: "/loans", headers: [], body: "{}" };
  const kind = { breaks: one([0, 0.05, 0.2]), stops: one([0, 0.05, 0.1]), dies: one([0, 0.03, 0.1]), late: one([0, 0.05, 0.2]), lost: one([0, 0.3, 0.8]), no: one([0, 0.3]), out: one([0, 0, 0.1]) };
  // Whatever a run is told is what the one before it was told, so in one composition it is refused where that one would have been. Not
  // where a system outside tells it how things are ("looks"), or what it says to whoever deletes something for the second time ("second").
  // On a line nothing is known to be done once ("line").
  let within = 1, deleted = false, repeated = false, own = 0;
  // Another composition is one with another configuration, or with another version of what serves this. By the one before it goes what had
  // begun, for a minute, but only in the first case (`goesBy` in src/runtime.ts). What a run creates is there already if one before it did
  // that by another composition: it asks for something else under the same name.
  const over = new Map(), undone = new Set(), open = new Set(), mixed = new Set(), still = (one) => keeps && over.has(one) && time.now - over.get(one) < FINISHING_MS;
  const releases = () => { over.set(within++, time.now); const replaced = chance(0.5); if (replaced) over.clear(); says(replaced ? "another version runs" : "another configuration runs"); return replaced; };
  const way = chance(0.25) ? one(["looks", "second", "line"]) : null, there = some(0, 4), looked = way === "looks", places = new Map(), refused = (within, place) => {
    if (looked) return chance(kind.no / 6);
    if (!places.has(within)) places.set(within, chance(kind.no) ? some(0, 6) : -1);
    return places.get(within) === place;
  };
  if (chance(0.4)) for (let n = some(1, 3); n--; ) later(some(0, chance(0.5) ? 5 * SECOND : MINUTE), releases);
  // It is sent by a node, or by a person's page: a node sends again what broke down. And some break down at the same place each time.
  const node = chance(0.5), broken = chance(0.1) ? some(0, 6) : -1;
  /** How long a step takes. */
  const takes = () => (chance(kind.late) ? some(SECOND, chance(0.15) ? MINUTE : 16 * SECOND) : some(1, 60));
  /** One run of it. What it does is the same each time; how far it gets is not. */
  async function begins({ run, first, failed = 0, within: from }) {
    const attempt = run.slice(0, run.lastIndexOf(".")), who = `run ${++runs} (${attempt.split("#")[1]})`;
    const waits = (ms) => new Promise((on) => later(ms, on)), did = (what) => of(done, attempt).add(what);
    running.set(run, { handing: { base: { at: started, seed: "s" }, given: {} }, counts: new Map(), undo: [] });
    const tally = { at: started, served: { by: "main/loans", version: "1.0.0", arms: {} }, ...(!looked && { within }) };
    let runsIn = within, moved = false;
    /** By which composition is it now? */
    const goes = () => { const was = still(from) ? from : within; if (tally.within) tally.within = was; if (was !== runsIn) says(who, "goes by composition", was); runsIn = was; if (from !== was) { moved = true; if (tells) tally.moved = true; } };
    goes();
    /** Was this made by another composition before? Then it is refused, for what the change itself did. */
    const exists = async (what) => {
      if (!moved || !by.has(what) || by.get(what) === runsIn) { by.set(what, runsIn); return false; }
      says(who, "is told that it is there already:", what);
      if (over.has(from) && time.now - over.get(from) < FINISHING_MS) own++;
      await answers(409);
      return true;
    };
    const promise = (method, ...args) => running.get(run).undo.push({ by: "main/loans", entrypoint: "Desk", method, args, who: null });
    let noted = false;
    const all = () => { const back = owed("library", run); if (noted) of(told, attempt).add("wrote loan-1 0"); for (const u of back) of(told, attempt).add(`${u.method} ${u.args.join(" ")} ${u.id.split(".").at(-1)}`); return back; };
    const undoes = async (back) => { for (const u of back) { await waits(some(1, 100)); try { undo(u); } catch { /* its time comes */ } } };
    let place = 0, heard = time.now;
    /** Does it still count? It asks that as the host does (`stillCounts` in src/outside.ts), before it does anything more. */
    const counts = async () => {
      if (time.now - heard <= SILENT_MS / 2) return true;
      if (it.stillCounts(run)) { heard = time.now; return true; }
      says(who, "does not count any more, and ends");
      await it.ended(run, null, all(), tally);
      return false;
    };
    /** Does it end here, and how? */
    const ends = async () => {
      await waits(takes());
      goes();
      if (chance(kind.dies)) { says(who, "dies"); open.add(attempt); return true; }
      if (chance(kind.stops)) { says(who, "is stopped"); open.add(attempt); await it.ended(run, null, all(), tally); return true; }
      const second = way === "second" && place === there && deleted;
      if (way && place === there) { delete tally.within; deleted = true; if (way === "line") tally.line = true; }
      if (second || refused(runsIn, place)) { await answers(409); return true; }
      if (place++ !== broken && !chance(kind.breaks)) return !(await counts());
      if (!node || failed + 1 >= 8) { says(who, "breaks down"); await answers(502); return true; }
      const back = all(), went = it.over(run, back, "again");
      says(who, "breaks down,", went === "this" ? "and with it the attempt" : went === "next" ? "and another is to go on" : "after the attempt was over");
      if (went === "this") await undoes(back);
      return true;
    };
    const answers = async (status) => {
      const back = all(), { stands, half } = await it.ended(run, { status, answer: "{}", headers: {} }, back, tally);
      if (status === 409 && moved && open.has(attempt) && (stands === "this" || half)) mixed.add(attempt);
      says(who, `answers ${status},`, half === "stays" ? "and it is said that nobody knows how far it got" : stands === "this" ? "which stands" : stands === "next" ? "and another is to go on" : stands ? `and ${stands.status} stood` : "and it no longer counts");
      repeated ||= stands === "next" && !!tally.line;
      if (stands === "this" && status < 400 && node) it.record({ ...claim(status, null), state: "applied" });
      if (half === "stays") { if (node) it.record(claim(409, stays("no"))); return; }
      if (stands !== "this" || status < 400) return;
      await undoes(back);
      // What a node sent is a claim (src/index.ts).
      if (node) it.record(claim(status, half ? halfKnown("no") : "no"));
    };
    says(who, "begins");
    // It cannot be told just now who asks: it is stopped before it does anything.
    if (chance(0.03)) { says(who, "is not served"); await it.ended(run, null, [], { at: started }); return; }
    // Or they are not let in any more. What a node sent waits then until they have signed in again.
    if (first !== null && chance(kind.out)) {
      const how = one([401, 403]);
      delete tally.within;
      if (how === 403) return answers(403);
      const went = it.over(run, [], node ? "held" : undefined);
      says(who, "is not let in,", went === "next" ? "and another is to go on" : went ? "and with it the attempt is over" : "after the attempt was over");
      if (node && went) { it.record({ ...claim(401, went === "next" ? halfKnown("sign in") : "sign in"), state: "held" }); hears(); }
      return;
    }
    const lines = {};
    for (const book of books) {
      if (await ends()) return;
      const n = lines[book] = (lines[book] ?? -1) + 1;
      once(`${attempt} ${book} ${n}`, () => { shelf[book]--; did(`back ${book} 1 ${n}`); });
      promise("back", book, 1);
    }
    if (await ends()) return;
    const deposit = `deposit of ${attempt}`;
    let answered = false;
    for (const nap of [200, 800, 0]) {
      it.asks(run);
      const answer = takes(), arrives = some(0, answer + 1);
      later(arrives, () => once(deposit, () => { deposits.set(deposit, { back: false }); did(`repay loan-1 ${deposit} 0`); says(who, "has a deposit taken"); }));
      await waits(Math.min(answer, 8 * SECOND));
      if (answer < 8 * SECOND && !chance(kind.lost)) { answered = true; break; }
      await waits(nap);
    }
    if (!answered) { says(who, "hears nothing of the deposit"); open.add(attempt); await it.ended(run, null, all(), tally); return; }
    promise("repay", "loan-1", deposit);
    if (await ends()) return;
    if (await exists(`${attempt} note`)) return;
    // (The loan has the same id in every attempt: it is given the same.)
    once(`${attempt} note`, () => { notes.set("loan-1", { deposit, back: false }); did("wrote loan-1 0"); });
    noted = true;
    if (await ends()) return;
    if (await exists(`${attempt} loan`)) return;
    once(`${attempt} loan`, () => { loans.set("loan-1", "out"); did("forget loan-1 0"); });
    promise("forget", "loan-1");
    if (await ends()) return;
    await answers(201);
  }

  const by = new Map();
  let known, heardOf = false, dealt = false;
  const claim = (status, reason) => ({ id, state: status < 500 ? "refused" : "failed", subject: null, counted: null, scope: "main", method: "POST", path: "/loans", body: "{}", madeAt: started, node: "n", receivedAt: time.now, status, answer: "", reason });
  const send = (again = false) => {
    const known = it.begin(id, "p", node ? null : { ...sent, generation: within }, node ? { generation: within } : null, null, again);
    if (known.state === "run") void begins(known);
    return known;
  };
  /** Does somebody hear that nobody knows how far a run of it got? Whoever has it carried out again has read that. */
  const hears = () => { heardOf ||= it.claims().some((c) => c.id === id && /did not get to its end|how far it got/.test(c.reason)); };
  /** Whoever wants it asks again, until it is known what became of it. Where it was refused, somebody may have it carried out after all. */
  const asks = () => {
    // Somebody may settle what waits for a signature: then nobody sends it any more.
    if (dealt) return;
    const waits = it.seen(id);
    if (waits?.state === "held" && chance(0.1)) { it.settle(id, "maya"); says("somebody settles it"); hears(); dealt = true; known = { state: "settled" }; return; }
    known = send();
    if (known.state === "done" && known.status >= 400 && chance(0.5)) {
      if (!it.claim(id)) it.record(claim(known.status, "no"));
      hears();
      mixed.clear();
      known = send(true);
    }
    if (["run", "running"].includes(known.state) || (known.state === "done" && time.now - started < MINUTE && chance(0.5))) later(chance(0.03) ? some(HOUR, 3 * HOUR) : chance(0.5) ? some(10, SECOND) : some(SECOND, time.now - started > 5 * MINUTE ? 2 * MINUTE : 20 * SECOND), asks);
  };
  // What a node was asked for with no connection it may send hours later: it begins here then, by what is published by then.
  if (node && chance(0.1)) { releases(); time.now += some(MINUTE, 5 * HOUR); }
  known = send();
  assert.ok(known.within === within, `seed ${seed}: it begins by ${known.within}, and ${within} is published`);
  later(some(10, 5 * SECOND), asks);
  if (chance(0.3)) for (let n = some(1, 4); n--; ) later(some(0, MINUTE), async () => { await again(); says("the object is another"); });

  const turns = async () => { for (let n = 0; n < 12; n++) await null; };
  for (let steps = 0; due.length; ) {
    if (++steps > 20_000) throw new Error(`seed ${seed}: there is no end to it\n${log.slice(-30).join("\n")}`);
    due.sort((a, b) => a.at - b.at);
    const [next] = due, alarm = Math.min(kept.alarm ?? Infinity, winds.alarm ?? Infinity), rings = alarm < next.at;
    await time.passesFor(Math.max(0, (rings ? alarm : next.at) - time.now), objects);
    if (!rings) { due.shift(); await next.does(); }
    await turns();
  }
  // Everybody is done: what is still to be undone is, in time.
  const all = async () => { for (let n = 0; n < 200 && kept.db.prepare("SELECT 1 FROM undos").all().length; n++) await time.passesFor(MINUTE, objects); };
  await all();
  hears();
  // What was refused by another composition than an earlier run of it went by waits for a person as it is. They look. Where all of it
  // is done, and once, they may say that it stands; and else it is undone.
  const was = kept.db.prepare("SELECT attempt, status FROM changes").get(), last = `${id}#${was.attempt}`, touched = was.status >= 400 && !dealt && mixed.has(last) && undone.has(last);
  const waited = it.claims().some((c) => c.id === id && c.undoes), paid = [...deposits].filter(([, d]) => !d.back).map(([name]) => name);
  const whole = loans.get("loan-1") === "out" && paid.length === 1 && notes.get("loan-1")?.deposit === paid[0] && ["emma", "ulysses"].every((book) => -shelf[book] === books.filter((b) => b === book).length);
  const stood = waited && whole && chance(0.7);
  if (waited) { it.settle(id, "maya", stood ? "stands" : "undo"); says(`it is settled, and ${stood ? "stands" : "undone"}`); await all(); }
  time.stop();

  // What is wrong now, by what would undo it.
  const is = kept.db.prepare("SELECT attempt, status FROM changes").get(), stands = stood || (is.status !== null && is.status < 400), wrong = [], note = notes.get("loan-1"), standing = `${id}#${is.attempt}`;
  const had = [...deposits].filter(([, d]) => !d.back).map(([name]) => `repay loan-1 ${name}`);
  if (!stands && loans.get("loan-1") === "out") wrong.push("forget loan-1");
  if (touched) wrong.push("it was refused by another composition than it began in, and some of it was undone before anybody had looked");
  if (own) wrong.push("it was refused for what it had done itself, though what it began in was still kept");
  if (repeated) wrong.push("a run that broke down is followed by another that says all of it once more on a line");
  for (const book of ["emma", "ulysses"]) {
    const missing = (stands ? -books.filter((b) => b === book).length : 0) - shelf[book];
    for (let n = 0; n < missing; n++) wrong.push(`back ${book} 1`);
    if (missing < 0) wrong.push(`${book} was put back that nobody took`);
  }
  /** Those that are not among these, each of which counts for one. */
  const less = (all, these) => { const rest = [...these]; return all.filter((one) => { const i = rest.indexOf(one); if (i >= 0) rest.splice(i, 1); return i < 0; }); };
  // Of these a person hears. And of these nobody knows: a run did it that died, or never heard that it was done, and no other of its
  // attempt got as far. That there may be some is to be said in the change's claim.
  const claimed = it.claims().filter((c) => c.method === "UNDO").map((c) => `${c.path.split(".")[1]} ${JSON.parse(c.body).join(" ")}`);
  const unknown = [...done].flatMap(([attempt, did]) => (stands && attempt === standing ? [] : [...did].filter((what) => !told.get(attempt)?.has(what)))).map((what) => what.replace(/ \d+$/, ""));
  if (stands) {
    if (loans.get("loan-1") !== "out") wrong.push("the loan stands, and was undone");
    // One deposit is right, and the note says which.
    const known = had.findLastIndex((what) => !claimed.includes(what) && !unknown.includes(what)), right = known < 0 ? had.length - 1 : known;
    if (!had.length) wrong.push("the loan stands, and there is no deposit for it");
    else if (had[right] !== `repay loan-1 ${note?.deposit}`) wrong.push("the loan stands, and another deposit is written down for it");
    had.splice(right, 1);
  }
  wrong.push(...had);
  return { wrong: less(less(wrong, claimed), heardOf ? unknown : []), claims: it.claims().filter((c) => c.method === "UNDO").map((c) => `${c.path} ${c.body}: ${c.reason}`), heardOf, unknown: less(wrong, claimed).length, attempts: done.size, waited, stood, known: known.state, stands, log };
}

/** How many of so many histories end how, and the first of those in which something is wrong and nobody says so. */
async function tried(t, Is, seeds) {
  const said = { histories: seeds, "made anew": 0, "stands": 0, "something to undo is a person's": 0, "it is said that nobody knows how far a run got": 0, "and that it had got further": 0, "nothing was undone before a person had looked": 0, "and they said that it stands": 0, "wrong": 0 };
  let first = null;
  for (let seed = FROM; seed < FROM + seeds; seed++) {
    await unlessCancelled(t);
    const h = await history(seed, Is);
    if (h.attempts > 1) said["made anew"]++;
    if (h.stands) said.stands++;
    if (h.claims.length) said["something to undo is a person's"]++;
    if (h.heardOf) said["it is said that nobody knows how far a run got"]++;
    if (h.waited) said["nothing was undone before a person had looked"]++;
    if (h.stood) said["and they said that it stands"]++;
    if (h.wrong.length) { said.wrong++; first ??= { seed, ...h }; } else if (h.unknown) said["and that it had got further"]++;
  }
  return { said, first };
}
const shows = ({ seed, wrong, log }) => `seed ${seed}: ${wrong.join("; ")}\n${log.join("\n")}`;

test("what came to nothing is undone, and what stands is not", async (t) => {
  const { said, first } = await tried(t, Changes, SEEDS);
  t.diagnostic(JSON.stringify(said));
  assert.ok(!first, first && shows(first));
});
// These show that the histories find what they are for.
for (const [Is, how] of [[Ends, "a run that breaks down ends the attempt whatever an earlier one did"], [Unsaid, "nobody says what an overtaken run did"], [Unwaited, "nobody waits until the last attempt is undone"], [Anew, "each run goes by what is published when it begins"], [Undoes, "what another composition refuses is undone at once"]])
  test(`where ${how}, they find it`, async (t) => {
    const { said, first } = await tried(t, Is, SEEDS);
    t.diagnostic(JSON.stringify(said));
    if (process.env.SHOW && first) t.diagnostic(shows(first));
    assert.ok(first);
  });
