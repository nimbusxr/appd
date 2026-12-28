// What the host's durable objects look for in their tables, they find by an index: node --test framework/host/tables.test.mjs
// One of them does one thing at a time. Where it reads through a table of all that people did, everybody waits, and
// a little longer each day: with a million changes in it, a ledger that looked for the unfinished ones that way
// stopped its application for a second, again and again.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

/** The files whose tables are in one database, and the tables that may be read whole, because they stay small. */
const DATABASES = [
  [["changes.ts"], { undos: "what is still to be undone" }],
  [["ledger.ts"], { asked: "the nodes that asked lately, a few thousand at most", withdrawn: "passes that somebody took back" }],
  [["registry.ts"], { released: "the list, for whoever manages this host", waiting: "what was released while a region was gone, of which only the first is read", runs: "the sixteen applications that changed last" }],
  [["supervisor.ts", "asked.ts"], { journal: "the last 200 lines", asked: "the last lines", steered: "what one application asked of another" }],
  [["times.ts"], { senders: "one for each process and node" }],
  [["shim.js.txt"], { sqlite_master: "names of tables", noted: "what one record has not read in yet", record: "one row", counted: "of one record", there: "of one record", changed: "one row" }],
  [["server.ts"], {}],
];
const STATEMENT = /\.exec\(\s*("(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`)/g;
/** A statement as it is asked: of two ways to ask it, the first; and something for each value that is put in. */
const asked = (said) => said.slice(1, -1).replace(/\$\{\w+ \? "([^"]*)" : "[^"]*"\}/g, "$1").replace(/\$\{[^}]*\}/g, "");

for (const [files, small] of DATABASES) test(`${files.join(" and ")}: nothing that grows is read whole`, () => {
  const all = files.flatMap((f) => [...readFileSync(join(import.meta.dirname, "src", f), "utf8").matchAll(STATEMENT)].map(([, said]) => asked(said)));
  const db = new DatabaseSync(":memory:"), made = all.filter((sql) => /^\s*CREATE/i.test(sql)), questions = all.filter((sql) => !/^\s*(CREATE|ALTER|PRAGMA)/i.test(sql));
  for (const sql of made) db.exec(sql);
  // A column that a table was given later: one that is made today may have it from the start.
  for (const sql of all.filter((sql) => /^\s*ALTER/i.test(sql))) try { db.exec(sql); } catch (e) { assert.match(e.message, /duplicate column/); }
  assert.ok(made.length && questions.length, "the statements are where this looks for them");
  const whole = questions.flatMap((sql) => db.prepare(`EXPLAIN QUERY PLAN ${sql}`).all()
    // Through an index that has only a part of the table, all of that part may be read.
    .map(({ detail }) => /^SCAN (\w+)(?: USING (?:COVERING )?INDEX (\w+))?/.exec(detail)).filter((scan) => scan && !(scan[1] in small) && !/^\d|^CONSTANT/.test(scan[1]))
    .filter(([, , index]) => !index || !made.some((sql) => sql.includes(` ${index} `) && /\bWHERE\b/i.test(sql)))
    .map(([, table]) => `${table}: ${sql.replace(/\s+/g, " ")}`));
  assert.deepEqual(whole, []);
  db.close();
});
