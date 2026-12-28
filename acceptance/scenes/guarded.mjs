#!/usr/bin/env node
// The scene features/appd/embeds/devices.feature starts from, for an application of its own. It has
// a noticeboard, which may be on any device, and `steps`, which may be only on one the operator
// registered ("house-device") and is used only where "may-count" holds. Each of the two is
// answered by a component: here "may-count" holds for robin and for nobody else. There are two
// devices, {app}-tablet, which the operator registered, and {app}-phone, somebody's own. Both
// were in reach of the origin a moment ago, and now neither is.
//
//   node acceptance/scenes/guarded.mjs <app> [--answers doorkeeper] [--seen robin] [--alone 8000]
//
// `--answers distant-doorkeeper` has "may-count" answered by a component that is on no device.
// `--seen` is who used the tablet while it could reach the origin. `--alone` is for how many
// milliseconds the tablet may go on without it.
import assert from "node:assert/strict";
import { parseArgs } from "node:util";
import { DEFAULT_URL, api } from "../host.mjs";

const { values: flags, positionals: [app] } = parseArgs({ allowPositionals: true, options: { answers: { type: "string", default: "doorkeeper" }, seen: { type: "string" }, alone: { type: "string" } } });
const EDGE = "http://127.0.0.1:8790";
const send = async (method, path, body, url = DEFAULT_URL, headers = {}) => {
  const r = await api(method, path, body, url, headers);
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};

await send("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: {
  board: { artifact: "roaming-board@1.0.0" },
  "house-device": { artifact: "registered-device@1.0.0" },
  "may-count": { artifact: `${flags.answers}@1.0.0`, config: { allow: ["robin"] } },
  steps: { artifact: "guarded-steps@1.0.0" },
} } } });
const tablet = `${app}-tablet`, phone = `${app}-phone`;
const { key } = await send("PUT", `/_edge/nodes/${tablet}`, { origin: DEFAULT_URL, app, scopes: ["main"] }, EDGE);
await send("PUT", `/_admin/apps/${app}/nodes/${tablet}`, { key, scopes: ["main"], ...(flags.alone ? { alone: Number(flags.alone) } : {}) });
await send("PUT", `/_edge/nodes/${phone}`, { origin: DEFAULT_URL, app }, EDGE);
for (const node of [tablet, phone]) await send("POST", `/_edge/nodes/${node}/sync`, {}, EDGE);
if (flags.seen) await send("GET", `/@${tablet}/${app}/main/steps`, undefined, EDGE, { "x-subject": flags.seen });
for (const node of [tablet, phone]) await send("POST", `/_edge/nodes/${node}/link`, { up: false }, EDGE);
console.log(JSON.stringify({ tablet: key }));
