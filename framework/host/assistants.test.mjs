// What is kept of an assistant that somebody let in is there until its time is over, and no more of it than there has to be:
// node --test framework/host/assistants.test.mjs
//
// This is one person's place as the host has it (src/assistants.ts), with a clock that goes as fast as it is told to.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { clock, load, stored } from "./test-object.mjs";

const { Assistants } = await load("assistants.ts"), { ask } = await load("core.ts");
const MINUTE = 60_000, HOUR = 60 * MINUTE, DAY = 24 * HOUR;
const CLIENT = "https://assistant.example/client.json", BACK = "https://assistant.example/back", WORD = "w".repeat(43);
let time, kept, it;
beforeEach(() => { time = clock(); kept = stored(); it = new Assistants({ storage: kept.storage }, {}); });
afterEach(() => time.stop());

const challenge = Buffer.from(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(WORD))).toString("base64url");
const asked = (id) => ({
  id, app: "library", scope: "main", stays: ask({ op: "assistantStays", said: null }).stays, until: time.now + 10 * MINUTE,
  pending: { client: { id: CLIENT, name: "Assistant", redirects: [BACK] }, redirect: BACK, state: null, challenge, scopes: ["read"], resource: "https://appd.example/library/main/_mcp/desk" },
});
const code = (id, word = WORD) => it.came(id, 1, `grant_type=authorization_code&client_id=${encodeURIComponent(CLIENT)}&redirect_uri=${encodeURIComponent(BACK)}&code_verifier=${word}`);
const next = (id, number) => it.came(id, number, `grant_type=refresh_token&client_id=${encodeURIComponent(CLIENT)}`);
const rows = () => [...kept.storage.kv.list({ prefix: "" })].length;
/** So much time goes by, and it wakes up whenever it wanted to. */
const passes = (ms) => time.passes(ms, kept, () => it);

test("somebody lets an assistant in once with one question, and it comes with its code once", async () => {
  assert.equal(await it.letIn(asked("q1"), "ada"), true);
  assert.equal(await it.letIn(asked("q1"), "ada"), false);
  assert.deepEqual(it.there(), [], "it did not come yet");
  assert.equal((await code("q1")).grant.subject, "ada");
  assert.deepEqual(it.there().map(({ name, address, acts, since }) => ({ name, address, acts, since })), [{ name: "Assistant", address: CLIENT, acts: false, since: time.now }]);
  assert.equal((await code("q1")).grant, null);
  assert.equal(it.stands("q1"), false, "a code that comes twice was copied");
  assert.equal(await it.letIn(asked("q1"), "ada"), false, "nor does the same answer let it in again");
});

test("nobody comes with the code: nothing of it is left", async () => {
  await it.letIn(asked("q1"), "ada");
  await passes(MINUTE);
  assert.equal((await code("q1")).grant, null);
  assert.equal(it.stands("q1"), false);
  await passes(2 * HOUR);
  assert.deepEqual([rows(), kept.alarm], [0, null]);
});

test("one that is used for a year is one row all the time, and then it has to ask again", async () => {
  await it.letIn(asked("q1"), "ada");
  await code("q1");
  let number = 2;
  for (let hours = 6; hours < 365 * 24; hours += 6) {
    await passes(6 * HOUR);
    assert.ok((await next("q1", number++)).grant, `after ${hours} hours`);
    assert.equal(rows(), 1);
  }
  await passes(6 * HOUR);
  assert.equal(it.stands("q1"), false);
  assert.equal((await next("q1", number)).grant, null);
  await passes(DAY);
  assert.deepEqual([rows(), kept.alarm], [0, null], "and nothing wakes up any more");
});

test("one that does not come for 30 days is over", async () => {
  await it.letIn(asked("q1"), "ada");
  await code("q1");
  await passes(30 * DAY - MINUTE);
  assert.equal(it.stands("q1"), true);
  await passes(MINUTE);
  assert.equal(it.stands("q1"), false);
  assert.equal((await next("q1", 2)).grant, null);
});

test("a person cuts one off, and the others stay", async () => {
  for (const id of ["q1", "q2"]) { await it.letIn(asked(id), "ada"); await code(id); }
  assert.equal(await it.cutOff("q1"), true);
  assert.equal(await it.cutOff("q1"), false, "it is not let in any more");
  assert.deepEqual([it.stands("q1"), it.stands("q2")], [false, true]);
  assert.equal((await next("q1", 2)).error.error_description, "this assistant was cut off");
  assert.deepEqual(it.there().map(({ id }) => id), ["q2"]);
  await passes(DAY);
  assert.equal(rows(), 1);
  assert.ok((await next("q2", 2)).grant);
});

test("nothing is stored where somebody only looks, or comes with what is not here", async () => {
  assert.deepEqual(it.there(), []);
  assert.equal(it.stands("q1"), false);
  assert.equal(await it.cutOff("q1"), false);
  assert.equal((await next("q1", 2)).grant, null);
  assert.deepEqual([rows(), kept.alarm], [0, null]);
});
