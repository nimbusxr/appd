#!/usr/bin/env node
// What works on in each building of the two applications when its line is cut: three edge servers in
// Reno and three in Columbus, as a distribution center would have them (containers here:
// framework/server/edge/, needs Docker), and one in the store on Mission Street (`mise run server`).
//
//   node examples/mission/machines.mjs                  they stand there, and mission control sees them
//   node examples/mission/machines.mjs columbus --off   the line of Columbus is cut. After three minutes
//                                                       mission control says that it is offline
//   node examples/mission/machines.mjs columbus --on    and is back
//   node examples/mission/machines.mjs columbus --lose  one of its servers loses its power: the
//                                                       building waits 20 seconds and goes on
//   node examples/mission/machines.mjs columbus --back  and has it again
//   node examples/mission/machines.mjs --gone           the servers of Reno and Columbus are removed
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import * as servers from "../../acceptance/cloud/edge-servers.mjs";
import { DEFAULT_URL, api, appd } from "../host.mjs";

const EDGE = "http://127.0.0.1:8790";
const well = async (method, path, body, at) => {
  const r = await api(method, path, body, at).catch((e) => { throw new Error(`${at} does not answer (mise run ${at === EDGE ? "server" : "serve"}): ${e.message}`); });
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};

/** A machine that holds what may be embedded of one scope, enrolled by the operator of the application. */
export async function stands(app, scope) {
  const node = `${app}-${scope}`, { key } = await well("PUT", `/_edge/nodes/${node}`, { origin: DEFAULT_URL, app, scopes: [scope] }, EDGE);
  appd(["enrol", app, node, "--key", key, "--scopes", scope]);
  await well("POST", `/_edge/nodes/${node}/sync`, {}, EDGE);
}

/** Its line is cut, or is back and it has caught up. */
export async function line(app, scope, up) {
  const node = `${app}-${scope}`;
  await well("POST", `/_edge/nodes/${node}/link`, { up }, EDGE);
  if (up) await well("POST", `/_edge/nodes/${node}/sync`, {}, EDGE);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { values: flags, positionals: [place] } = parseArgs({ allowPositionals: true, options: { off: { type: "boolean" }, on: { type: "boolean" }, lose: { type: "boolean" }, back: { type: "boolean" }, gone: { type: "boolean" } } });
  const places = { reno: ["distribution", "reno"], columbus: ["distribution", "columbus"], "mission-street": ["hartwell", "store-001"] };
  const three = place !== "mission-street";
  if (flags.gone) {
    for (const of of [places.reno, places.columbus]) await servers.down(...of);
    console.log("The servers of Reno and Columbus are gone.");
  } else if (!place) {
    await stands(...places["mission-street"]);
    // One after the other: each three have a store of their own to form.
    for (const of of [places.reno, places.columbus]) await servers.up(...of);
    console.log(`Three servers stand in Reno, three in Columbus and one on Mission Street: ${DEFAULT_URL}/mission/main/office/technical`);
  } else if (flags.lose || flags.back) {
    assert.ok(three && places[place], "which: reno or columbus, that have more than one");
    if (flags.back) { await servers.back(...places[place]); console.log(`${place} has all three again.`); }
    else console.log(`Server ${await servers.lose(...places[place])} of ${place}, the one in charge, has no power. Another is within 20 seconds.`);
  } else {
    assert.ok(places[place] && (flags.on || flags.off), `which: ${Object.keys(places).join(", ")}; and --off, --on, --lose or --back`);
    await (three ? servers.line : line)(...places[place], !!flags.on);
    console.log(flags.on ? `${place} is back.` : `The line of ${place} is cut. Mission control says so once it has not heard from it for three minutes.`);
  }
}
