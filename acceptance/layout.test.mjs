// What appd is and what people build with (framework/, sdk/, starters/) knows neither what was built with it nor how it
// is tested (docs/adrs/0096). No file there names one in examples/ or acceptance/, and none speaks of what the
// examples are about: whoever builds something else with it reads these folders too. What is written for people to
// read may name an example, and a test may be about anything.
//
// And in acceptance/ is no script that nothing runs any more: what is replaced goes with what replaces it. Nor is there a
// file of tests anywhere that no task runs: one that falls out of a list is missed by nobody.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import test from "node:test";

const ROOT = join(import.meta.dirname, ".."), ELSEWHERE = /(?<![\w-]\/|[\w-])(examples|acceptance)\//;
/** Words of a shop and of a distribution center. A sample in these folders is about a library: a book, a loan. */
const TRADE = /\b(shops?|shoppers?|carts?|bags?|tills?|receipts?|sales?|sku|staff|warehouses?|trucks?|hartwell|ecommerce|store-0\d+)\b/i, TERMINAL = /\bPOS\b/;
/** What only runs when it is tested: a file of tests, and what a Rust file ends with. */
const TESTS = /(^|\/)(tests|conformance)\/|[._]test\./, TESTS_BELOW = /#\[cfg\((all\()?test[^\n]*\n(#\[[^\n]*\n)*mod \w+ \{[^]*$/;

const kept = (...where) => execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", ...where], { cwd: ROOT, encoding: "utf8" }).trim().split("\n").filter((file) => existsSync(join(ROOT, file)));
// (What a link leads to is read where it is.)
const files = kept("framework", "sdk", "starters").filter((file) => !file.endsWith(".md") && !lstatSync(join(ROOT, file)).isSymbolicLink());
const read = (file) => readFileSync(join(ROOT, file), "latin1");
/** Every line of a text that says it, and where it is. */
const lines = (file, text, says) => text.split("\n").flatMap((line, i) => (says(line) ? [`${file}:${i + 1}: ${line.trim().slice(0, 120)}`] : []));

test("nothing that ships names an example or a test", () => {
  assert.ok(files.length > 100, "these folders are where this looks for them");
  assert.deepEqual(files.flatMap((file) => lines(file, read(file), (line) => ELSEWHERE.test(line))), []);
});

test("nothing that ships speaks of what the examples are about", () => {
  // Pictures and fonts are no text, whatever they spell.
  const texts = files.filter((file) => !TESTS.test(file) && !read(file).includes("\0"));
  assert.ok(texts.length > 80, "these folders are where this looks for them");
  assert.deepEqual(texts.flatMap((file) => lines(file, read(file).replace(TESTS_BELOW, ""), (line) => TRADE.test(line) || TERMINAL.test(line))), []);
});

/** A script that is there for the tests, and what runs one: a task, a service, a scenario, a container, or another script that something runs. */
const SCRIPT = /\.(m?js|ts|py|sh)$/, RUNS = /(\.feature|\.ya?ml|\/Dockerfile)$/, OTHERS = /^acceptance\/(test-components|test-web|demos)\//;
/** Those of `scripts` that nothing runs. What a remark says of one does not count, nor does a text for people. */
function idle(scripts, by) {
  const said = (file) => read(file).replace(/^\s*(#|\/\/).*$|\s(#|\/\/)\s.*$/gm, ""), left = new Set(scripts), next = by.map(said);
  for (let text; (text = next.pop()) !== undefined;) for (const file of left) {
    if (!new RegExp(`(?<![\\w.-])${basename(file).replaceAll(".", "\\.")}(?![\\w-])`).test(text)) continue;
    left.delete(file);
    next.push(said(file));
  }
  return [...left];
}

test("something runs every script that is there for the tests", () => {
  const all = kept("acceptance"), scripts = all.filter((file) => SCRIPT.test(file) && !OTHERS.test(file)), by = ["mise.toml", ...all.filter((file) => RUNS.test(file) && !file.includes("/test-"))];
  assert.ok(scripts.length > 10, "this folder is where this looks for them");
  assert.deepEqual(idle(scripts, by), []);
  // And it would say so: this very file is run by a task, and by nothing else.
  assert.deepEqual(idle(scripts, by.slice(1)), ["acceptance/layout.test.mjs"]);
});

test("every file of tests is run by something", () => {
  const tasks = read("mise.toml") + read("docs/package.json");
  /** Or by the package it lies in, whose tests a workflow runs. */
  const alone = (file) => existsSync(join(ROOT, dirname(file), "package.json")) && JSON.parse(read(join(dirname(file), "package.json"))).scripts?.test?.includes(basename(file)) && read(".github/workflows/release.yml").includes(dirname(file));
  assert.deepEqual(kept("*.test.mjs").filter((file) => !tasks.includes(file) && !(file.startsWith("docs/") && tasks.includes(file.slice(5))) && !alone(file)), []);
});
