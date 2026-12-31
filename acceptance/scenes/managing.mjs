#!/usr/bin/env node
// What features/appd/management starts from, for an application of its own: two teams, "notes" and
// "doors", which its operator trusts, each with a component they released and signed: the notes
// team's `notes`, which may be embedded, and the doors team's `door`. Two more are
// published and not installed: `gate`, the doors team's, and `copy`, the notes team's, which does
// what `door` does.
//
//   node acceptance/scenes/managing.mjs open <app>
//
// and then who asks what of the management API, as somebody with a key of their own would. It
// prints what they were told: { status, code, message }, and the application's answer.
//
//   node acceptance/scenes/managing.mjs release <app> <who> <component> <version>
//   node acceptance/scenes/managing.mjs change <app> <who> <component> <json>
//   node acceptance/scenes/managing.mjs add <app> <who> <component> <artifact>
//   node acceptance/scenes/managing.mjs remove <app> <who> <component>
//   node acceptance/scenes/managing.mjs offer <app> <who> <component> <artifact>
//   node acceptance/scenes/managing.mjs compose <app> <who>
//   node acceptance/scenes/managing.mjs again <app> <who> <claim id>    has a claim carried out again
//   node acceptance/scenes/managing.mjs secret <app> <who> <value>
//   node acceptance/scenes/managing.mjs operator <app> <who> <name>  asks that whoever has the stranger's key be an operator, under this name
//   node acceptance/scenes/managing.mjs look <app> <who>
//   node acceptance/scenes/managing.mjs written <app> <who> <text>   the latest the host wrote down about
//                                                       the secret above, and whether <text> is anywhere in it
//
// <who>: operator, notes, doors, or stranger (a key nobody was told of).
// How they ask: `--late <seconds>` signed that long ago; `--altered` the body is changed on the way;
// `--again` what they asked is sent a second time by somebody who overheard it, and that is what is
// printed; `--token look|all|<app>` with a token in place of a signature, `--minutes <n>` good for
// so long, `--ago <minutes>` made so long ago.
//
//   node acceptance/scenes/managing.mjs keyless
//
// starts a host that was told of no operator, asks it for something with a key, and stops it.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { workerd } from "../../framework/cli/build.mjs";
import { ROOT, api, built, managementHeaders, managementOf, managementToken, myKey, newKey, publish, signArtifact, trustDocument } from "../host.mjs";

const { values: flags, positionals: [what, app, who, component, said] } = parseArgs({ allowPositionals: true, options: { late: { type: "string" }, altered: { type: "boolean" }, again: { type: "boolean" }, token: { type: "string" }, minutes: { type: "string", default: "15" }, ago: { type: "string", default: "0" } } });
const tell = (value) => console.log(JSON.stringify(value));
const KEYS = join(ROOT, ".data", "managing"), file = join(KEYS, `${app}.json`);
const MADE_OF = { notes: "turns", door: "two-steps", gate: "lookout", copy: "two-steps" };
/** A component of this application's own, under a name of its own: a test component's code. */
const crafted = (name, version = "1.0.0") => {
  const { manifest, bytes } = built(MADE_OF[name], "1.0.0");
  return { manifest: { ...manifest, name: `${app}-${name}`, version }, bytes };
};
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };

if (what === "open") {
  mkdirSync(KEYS, { recursive: true });
  const keys = { notes: newKey(), doors: newKey(), stranger: newKey() };
  writeFileSync(file, JSON.stringify(keys), { mode: 0o600 });
  for (const name of ["notes", "copy"]) await publish(crafted(name), keys.notes);
  for (const name of ["door", "gate"]) await publish(crafted(name), keys.doors);
  const { key: origin } = await well(api("GET", "/_admin/key"));
  await well(api("PUT", `/_admin/apps/${app}/trust`, trustDocument(myKey(), app, 1, origin, { notes: keys.notes.key, doors: keys.doors.key })));
  await well(api("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: { notes: { artifact: `${app}-notes@1.0.0` }, door: { artifact: `${app}-door@1.0.0` } } } } }));
  for (let tries = 0; ; tries++) {
    if ((await Promise.all(["notes", "door"].map((name) => well(api("GET", `/_admin/apps/${app}/scopes/main/components/${name}`))))).every((c) => c.status === "active")) break;
    assert.ok(tries < 100, "its components did not start");
    await new Promise((on) => setTimeout(on, 100));
  }
  tell({ open: app });
} else if (what === "keyless") {
  // Two ports that nothing has, the management API's one below the other, and its own empty folder.
  const free = (port) => new Promise((on) => { const s = createServer().once("error", () => on(0)).listen(port, "127.0.0.1", () => { const { port } = s.address(); s.close(() => on(port)); }); });
  let port = 0; while (!port || !(await free(port - 1))) port = await free(0);
  const state = mkdtempSync(join(tmpdir(), "appd-keyless-")), { APPD_OPERATORS: _, ...env } = process.env;
  const host = spawn(workerd(), ["serve", "--experimental", "-I", join(ROOT, "framework/host/own"), join(ROOT, "framework/host/workerd.capnp"), "-d", `state=${state}`, `--socket-addr=http=127.0.0.1:${port}`, `--socket-addr=management=127.0.0.1:${port - 1}`], { env, stdio: "ignore" });
  try {
    for (let tries = 0; !(await fetch(`http://127.0.0.1:${port}/_health`).catch(() => null))?.ok; tries++) { assert.ok(tries < 100, "the host did not start"); await new Promise((on) => setTimeout(on, 100)); }
    const { status, body } = await api("GET", "/_admin/artifacts", undefined, `http://127.0.0.1:${port}`);
    tell({ status, code: body.error?.code ?? null, message: body.error?.message ?? null });
  } finally { host.kill("SIGKILL"); rmSync(state, { recursive: true, force: true }); }
} else {
  assert.ok(existsSync(file), `node acceptance/scenes/managing.mjs open ${app}`);
  const key = who === "operator" ? myKey() : JSON.parse(readFileSync(file, "utf8"))[who];
  const at = managementOf(), mine = `/_admin/apps/${app}/scopes/main/components`;

  /** Asks it as they do, and gives what they were told. */
  async function ask(method, path, value) {
    const url = at + path, body = value === undefined ? undefined : JSON.stringify(value), now = Date.now;
    if (flags.late) Date.now = () => now() - Number(flags.late) * 1000;
    if (Number(flags.ago)) Date.now = () => now() - Number(flags.ago) * 60_000;
    const headers = { "content-type": "application/json", ...(flags.token ? { authorization: `Bearer ${managementToken(key, { minutes: Number(flags.minutes), look: flags.token === "look", app: ["look", "all"].includes(flags.token) ? undefined : flags.token })}` } : managementHeaders(key, method, url, body)) };
    Date.now = now;
    const send = async () => { const r = await fetch(url, { method, headers, body: flags.altered ? JSON.stringify({ ...value, altered: true }) : body }); return { status: r.status, body: await r.json() }; };
    let r = await send();
    if (flags.again) { assert.ok(r.status < 300, `the first time: ${JSON.stringify(r.body)}`); r = await send(); }
    return { status: r.status, code: r.body.error?.code ?? null, message: r.body.error?.message ?? null, body: r.body.error ? undefined : r.body };
  }
  const published = ({ manifest, bytes }) => ask("PUT", `/_admin/artifacts/${manifest.name}/${manifest.version}`, { manifest, wasm: bytes.toString("base64"), ...signArtifact(key, manifest, bytes) });
  if (what === "written") {
    const { body: { asked } } = await ask("GET", "/_admin/asked"), { path, who, status } = asked.findLast((line) => line.path === `/_admin/secrets/${app}/one`);
    tell({ path, who, status, mentioned: JSON.stringify(asked).includes(component) });
    process.exit(0);
  }
  const told = await {
    // A release is two things: the version is published, and the application is told to run it.
    release: async () => { const r = await published(crafted(component, said)); return r.status < 300 ? ask("PATCH", `${mine}/${component}`, { artifact: `${app}-${component}@${said}` }) : r; },
    change: () => ask("PATCH", `${mine}/${component}`, JSON.parse(said)),
    add: () => ask("POST", mine, { name: component, artifact: said }),
    remove: () => ask("DELETE", `${mine}/${component}`),
    offer: () => ask("PUT", `${mine}/${component}/variants/next`, { artifact: said, audience: { percent: 10 } }),
    compose: () => ask("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: {} } } }),
    again: () => ask("POST", `/_admin/apps/${app}/claims/${component}/again`, {}),
    secret: () => ask("PUT", `/_admin/secrets/${app}/one`, { value: component }),
    operator: () => ask("PUT", `/_admin/operators/${component}`, { key: JSON.parse(readFileSync(file, "utf8")).stranger.key }),
    look: () => ask("GET", `/_admin/apps/${app}`),
  }[what]();
  tell({ ...told, body: what === "look" ? undefined : told.body });
}
