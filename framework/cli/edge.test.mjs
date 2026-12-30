// The file with the systems outside that an edge server asks by itself, as whoever develops hands it over: node --test framework/cli/edge.test.mjs
//
// It is looked at before anything starts. What may be in it the core says, and has its own tests for (framework/core/src/outside.rs).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const at = mkdtempSync(join(tmpdir(), "appd-edge-test-")), own = ["--origin", "http://127.0.0.1:9", "--app", "library"];
after(() => rmSync(at, { recursive: true, force: true }));
/** What it says, and nothing runs. */
function refused(args) {
  const { status, stderr, stdout } = spawnSync(process.execPath, [join(import.meta.dirname, "edge.mjs"), "serve", ...args], { encoding: "utf8", timeout: 600_000 });
  assert.equal(status, 2, stdout + stderr);
  assert.ok(!(stdout + stderr).includes("made-up"), "a key was said");
  return stderr;
}
function file(name, text, mode = 0o600) { const it = join(at, name); writeFileSync(it, text, { mode }); return it; }
const fine = JSON.stringify({ printer: { url: "http://10.0.0.7:9100" }, payments: { url: "https://api.payments.example", key: "made-up-1" } });

test("a file that others on this machine may read is not taken", { skip: process.platform === "win32" }, () => {
  for (const mode of [0o644, 0o640]) assert.match(refused([...own, "--outside", file(`open-${mode}.json`, fine, mode)]), /others on this machine may read .*chmod 600/);
});

test("what is wrong with the file is said, and no key that is in it", () => {
  assert.match(refused([...own, "--outside", file("broken.json", '{ "payments": { "key": made-up-1 } }')]), /broken\.json is no JSON/);
  assert.match(refused([...own, "--outside", file("clear.json", '{ "payments": { "url": "http://10.0.0.8", "key": "made-up-1" } }')]), /clear\.json: "payments" is asked with a key, and its address is not https/);
  assert.match(refused([...own, "--outside", file("other.json", '{ "payments": { "url": "https://api.payments.example", "keys": "made-up-1" } }')]), /other\.json: .*keys/);
  assert.match(refused([...own, "--outside", join(at, "none.json")]), /none\.json cannot be read: ENOENT/);
});

test("it is for the node that the server starts by itself", () => {
  assert.match(refused(["--outside", file("fine.json", fine)]), /--origin and --app/);
  assert.match(refused([...own, "--outside"]), /something is missing behind --outside/);
});
