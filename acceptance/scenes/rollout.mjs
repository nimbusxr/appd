#!/usr/bin/env node
// A new version of one component, `weather`, that only some are given yet, in an application that has `board` and `steps`
// beside it; `steps` counts what is done with it, and never changes.
//
//   node acceptance/scenes/rollout.mjs watched <app> [--look main/steps,main/weather] [--steer main/weather] [--nodes main] [--template] [--machines] [--ahead]
//
// Two applications. In {app} the new version, "next", is offered to 10% of people and to robin. {app}-mission is another one, and
// knows nothing of the first but its address: its `panel` asks what it is told to ask.
// `--template`: {app} has two scopes, `main` and `other`, and both have all of this from `every`.
// `--machines` (with `--template`): the operator of {app} enrolled two: {app}-both for both scopes, which
// asked for what it should hold, and {app}-other for `other` alone, which never did.
// `--ahead`: the new version needs a board that is not there yet, and waits for it.
// `--look`, `--steer`, `--nodes`: what the operator of {app} lets the panel do. Neither: it is not let in.
//
//   node acceptance/scenes/rollout.mjs press <app> share|pull|promote [--percent 50]
//     [--meanwhile share|pull]   what the operator of {app} does between the look and the press
//     [--here]                   steers it in the scope it was seen in, also if that has it from a template
//     [--died]                   whatever runs the panel dies when the press was heard and the answer was not
//     [--again]                  the same is asked twice under one name, and the operator pulls the
//                                version in between; asked by a program with a key of its own
//
// Robin looks at that panel, decides on what it shows of {app}, and presses. It says what became of it, whom the new
// version is offered to now, and what {app} wrote down about who steered it.
//
//   node acceptance/scenes/rollout.mjs pulled <app>
//
// The new version is pulled while a device that was given it cannot be reached. Only robin is given it. Robin and jules
// each take steps on a tablet the operator registered, which has no connection. Then the new version is taken away
// everywhere, and only after that is the tablet back, and sends what was done.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { DEFAULT_URL, ROOT, api, newKey } from "../host.mjs";
import { questionHeaders } from "../as-a-node.mjs";

const { values: flags, positionals: [what, app, press] } = parseArgs({ allowPositionals: true, options: {
  look: { type: "string" }, steer: { type: "string" }, nodes: { type: "string" }, machines: { type: "boolean" }, template: { type: "boolean" },
  percent: { type: "string", default: "50" }, meanwhile: { type: "string" }, died: { type: "boolean" }, again: { type: "boolean" }, here: { type: "boolean" }, ahead: { type: "boolean" },
} });
const EDGE = "http://127.0.0.1:8790";
/** What is steered. */
const OF = "main/weather";
const send = async (method, path, body, headers = {}, url = DEFAULT_URL) => {
  const r = await api(method, path, body, url, headers);
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};
await { watched, press: pressed, pulled }[what]();

async function watched() {
  const components = {
    board: { artifact: "noticeboard@1.0.0" },
    weather: { artifact: "pinner@1.0.0", config: { pin: [] }, variants: { next: { artifact: `pinner@${flags.ahead ? 2 : 1}.0.0`, config: { pin: [], next: true }, audience: { percent: 10, subjects: ["robin"] } } } },
    steps: { artifact: "two-steps@1.0.0" },
  };
  await Promise.all([
    send("PUT", `/_admin/apps/${app}/composition`, { scopes: flags.template ? { every: { abstract: true, components }, main: { extends: "every", components: {} }, other: { extends: "every", components: {} } } : { main: { components } } }),
    send("PUT", `/_admin/apps/${app}-mission/composition`, { scopes: { main: { components: {
      panel: { artifact: "lookout@1.0.0", config: { outside: { watched: { url: `http://appd.localhost:${new URL(DEFAULT_URL).port}/${app}/_steer`, auth: "signed" } } } },
    } } } }),
  ]);
  await send("POST", `/${app}/main/steps`, { ms: 0 }, { "x-subject": "robin" });
  if (flags.machines) {
    const asked = (method, path, body) => send(method, path, body, {}, EDGE);
    for (const [name, scopes] of [[`${app}-both`, ["main", "other"]], [`${app}-other`, ["other"]]]) {
      // The second is known to the operator by its key alone: no device runs under it.
      const key = name.endsWith("-both") ? (await asked("PUT", `/_edge/nodes/${name}`, { origin: DEFAULT_URL, app, scopes })).key : "A".repeat(43);
      await send("PUT", `/_admin/apps/${app}/nodes/${name}`, { key, scopes });
    }
    // Asked once it is given what it should hold; that it has it, it says when it asks again.
    for (const _ of ["given", "has it"]) await asked("POST", `/_edge/nodes/${app}-both/sync`, {});
  }
  if (flags.look || flags.steer || flags.nodes) {
    execFileSync("framework/cli/appd", ["let-in", app, "panel", "--component", `${app}-mission/main/panel`, ...(flags.look ? ["--look", flags.look] : []), ...(flags.steer ? ["--steer", flags.steer] : []), ...(flags.nodes ? ["--nodes", flags.nodes] : [])], { cwd: ROOT, stdio: ["ignore", "ignore", "inherit"] });
  }
}

async function pressed() {
  const helper = (...args) => JSON.parse(execFileSync("node", ["acceptance/helper.mjs", ...args], { cwd: ROOT, stdio: ["ignore", "pipe", "inherit"] }));
  const next = `/_admin/apps/${app}/scopes/main/components/weather/variants/next`, panel = `/${app}-mission/main/ask`;
  const operator = { share: () => api("PUT", next, { artifact: "pinner@1.0.0", config: { pin: [], next: true }, audience: { percent: 25, subjects: ["robin"] } }), pull: () => api("DELETE", next) };
  const ask = (path, body, more = {}) => api("POST", panel, { system: "watched", path, body, ...more }, DEFAULT_URL, { "x-subject": "robin" });
  const deciding = (releases) => {
    // One that may not be looked at is pressed all the same, with nothing to go by.
    const seen = releases?.[OF];
    return { do: press, ...(press === "share" ? { percent: Number(flags.percent) } : {}), seen: (press === "pull" ? seen?.variants.next?.seen : seen?.seen) ?? "unseen" };
  };

  // What a scope has from a template is steered there. With --here it is tried where it was seen.
  const there = (releases) => { const from = releases?.[OF]?.from; return `/${from && !flags.here ? `${from}/${OF.split("/")[1]}` : OF}/next`; };
  let said;
  if (flags.again) {
    const key = newKey(), component = "elsewhere/main/program", at = `http://appd.localhost:${new URL(DEFAULT_URL).port}/${app}/_steer`;
    await api("PUT", `/_admin/apps/${app}/steerers/program`, { key: key.key, component, steer: [OF] });
    const send = async (path, name, body) => { const text = JSON.stringify(body), r = await fetch(at + path, { method: "POST", headers: questionHeaders(key, { name, component, person: "robin", url: at + path, body: text }), body: text }); return { status: r.status, body: await r.json() }; };
    const { releases } = (await send("/look", "look", {})).body, decided = deciding(releases), path = there(releases);
    const first = await send(path, "press-1", decided);
    await operator.pull();
    said = { first: first.status, ...(await send(path, "press-1", decided)), other: (await send(path, "press-1", { ...decided, percent: 75 })).status };
  } else {
    const releases = (await ask("/look", {})).body?.releases, decided = deciding(releases), path = there(releases);
    if (flags.meanwhile) await operator[flags.meanwhile]();
    if (flags.died) {
      const file = join(mkdtempSync(join(tmpdir(), "press-")), "press.json");
      writeFileSync(file, JSON.stringify({ method: "POST", path: panel, headers: { "idempotency-key": `${app}-press`, "x-subject": "robin" }, body: { system: "watched", path, body: decided, ms: 4000 } }));
      // It was heard once the version is gone; and the panel waits before it says so.
      assert.equal(helper("interrupt", file, "--once", `/_admin/apps/${app}/structure:structure.components.${OF}~next=undefined`).restarted, true);
      said = helper("send", file);
    } else said = await ask(path, decided);
  }
  const { body: now } = await api("GET", `/_admin/apps/${app}`);
  const { body: arms } = await api("GET", `/_admin/apps/${app}/structure`);
  const steered = now.journal.filter((e) => e.type === "steer");
  console.log(JSON.stringify({ said: { status: said.status, first: said.first, other: said.other, changed: said.body?.changed, error: said.body?.error?.message },
    offered: arms.structure.components["main/weather~next"]?.audience?.percent ?? "nobody", elsewhere: arms.structure.components["other/weather~next"]?.audience?.percent ?? "nobody", components: Object.keys(arms.structure.components).length,
    steered: steered.length, by: steered.at(-1)?.detail.by, for: steered.at(-1)?.detail.for }, null, 2));
}

async function pulled() {
  const tablet = `${app}-tablet`;
  const pin = (id) => ({ pin: [{ operation: "note", id, data: { page: null } }] });

  await send("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: {
    board: { artifact: "roaming-board@1.0.0" },
    weather: { artifact: "roaming-pinner@1.0.0", config: pin("sunny") },
    "house-device": { artifact: "registered-device@1.0.0" },
    "may-count": { artifact: "doorkeeper@1.0.0", config: { allow: ["robin", "jules"] } },
    steps: { artifact: "guarded-steps@1.0.0" },
  } } } });
  const next = `/_admin/apps/${app}/scopes/main/components/weather/variants/next`;
  await send("PUT", next, { artifact: "roaming-pinner@1.0.0", config: pin("stormy"), audience: { subjects: ["robin"] } });

  const { key } = await send("PUT", `/_edge/nodes/${tablet}`, { origin: DEFAULT_URL, app, scopes: ["main"] }, {}, EDGE);
  await send("PUT", `/_admin/apps/${app}/nodes/${tablet}`, { key, scopes: ["main"] });
  await send("POST", `/_edge/nodes/${tablet}/sync`, {}, {}, EDGE);
  for (const who of ["robin", "jules"]) await send("GET", `/@${tablet}/${app}/main/steps`, undefined, { "x-subject": who }, EDGE);
  await send("POST", `/_edge/nodes/${tablet}/link`, { up: false }, {}, EDGE);
  for (const who of ["robin", "robin", "jules"]) await send("POST", `/@${tablet}/${app}/main/steps`, { ms: 0 }, { "x-subject": who }, EDGE);

  await send("DELETE", next);
  await send("POST", `/_edge/nodes/${tablet}/link`, { up: true }, {}, EDGE);
  await send("POST", `/_edge/nodes/${tablet}/sync`, {}, {}, EDGE);
  console.log(JSON.stringify({ tablet: key }));
}
