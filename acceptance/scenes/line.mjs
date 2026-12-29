#!/usr/bin/env node
// Somebody's device, and a line to the origin that takes its time over every answer, is cut, and is there again.
//
//   node acceptance/scenes/line.mjs first <app>
//
// They use the device for the first time, and right after their first answer the line is cut. Whether they may use
// `steps` is answered by a component that is on no device, so the device has to have the origin's word on them by then.
// It says what they waited for: what the origin was asked for them and had answered by the time they had their
// answer. (A device that catches up meanwhile asks who they are as well; nobody waits for that.) And what
// they are told when they then change something with the line cut.
//
//   node acceptance/scenes/line.mjs back <app> [--late 300] [--changes 1]
//
// With no line they open a door (and shut and open it again, where they change things more than once). As
// soon as the line is back they look at it, again and again, until the origin answers them. Another time,
// the first thing they do is go through it, which only the origin can let them do.
// It says whether the door was open each time they looked, what the device said meanwhile of its connection,
// what they were told when they went through, and whether they ever waited until all they did was sent: for as long as
// the line alone takes for that.
import assert from "node:assert/strict";
import { connect, createServer } from "node:net";
import { parseArgs } from "node:util";
import { DEFAULT_URL, api } from "../host.mjs";

const { values: flags, positionals: [what, app] } = parseArgs({ allowPositionals: true, options: { late: { type: "string", default: "300" }, changes: { type: "string", default: "1" } } });
const EDGE = "http://127.0.0.1:8790", origin = new URL(DEFAULT_URL), node = `${app}-device`;
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };
const nap = (ms) => new Promise((on) => setTimeout(on, ms));

// The line: what comes back over it is late, it can be cut, and it says what came back for robin.
let late = 0, cut = false;
const answered = [], ends = new Set();
const line = createServer((near) => {
  if (cut) return near.destroy();
  const far = connect(Number(origin.port || 80), origin.hostname);
  for (const [one, other] of [[near, far], [far, near]]) { ends.add(one); one.on("error", () => other.destroy()); one.on("close", () => { ends.delete(one); setTimeout(() => other.end(), late); }); }
  let asked = null;
  near.on("data", (bytes) => {
    const head = bytes.toString("latin1").split("\r\n\r\n")[0];
    if (/^x-subject: robin$/im.test(head)) asked = head.split(" HTTP/")[0];
    far.write(bytes);
  });
  far.on("data", (bytes) => setTimeout(() => {
    if (asked) answered.push(asked);
    asked = null;
    if (near.writable) near.write(bytes);
  }, late));
});
await new Promise((on) => line.listen(0, "127.0.0.1", on));
const lose = () => { cut = true; for (const end of ends) end.destroy(); }, mend = () => { cut = false; };
/** The application, and the device at the end of that line. */
const starts = async (components, node_) => {
  await well(api("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components } } }));
  return well(api("PUT", `/_edge/nodes/${node}`, { origin: `http://127.0.0.1:${line.address().port}`, app, ...node_ }, EDGE));
};
// (An edge server in the device's place says to nobody that they are offline, but that the origin has yet to hear of what they did.)
const by = (r) => (["x-appd-offline", "x-appd-pending"].some((name) => r.headers.has(name)) ? "the device" : "the origin");

if (what === "first") {
  const { key } = await starts({
    "house-device": { artifact: "registered-device@1.0.0" },
    "may-count": { artifact: "distant-doorkeeper@1.0.0", config: { allow: ["robin"] } },
    steps: { artifact: "guarded-steps@1.0.0" },
  }, { scopes: ["main"] });
  await well(api("PUT", `/_admin/apps/${app}/nodes/${node}`, { key, scopes: ["main"] }));
  await well(api("POST", `/_edge/nodes/${node}/sync`, {}, EDGE));
  late = 700;
  const steps = (method) => fetch(`${EDGE}/@${node}/${app}/main/steps`, { method, headers: { "x-subject": "robin" } });
  const first = await steps("GET"), waited = answered.map((one) => one.replace(`/${app}/main`, ""));
  lose();
  const then = await steps("POST");
  console.log(JSON.stringify({ first: first.status, waited, then: { status: then.status, by: by(then) } }));
} else {
  assert.equal(what, "back");
  const changes = Number(flags.changes);
  assert.ok(changes % 2, "the last thing they do to the door is open it");
  late = Number(flags.late);
  let longest = 0;
  const ask = async (method, body) => {
    const from = Date.now(), r = await fetch(`${EDGE}/@${node}/${app}/main/door`, { method, headers: { "content-type": "application/json" }, body: body && JSON.stringify(body) }), said = await r.json();
    longest = Math.max(longest, Date.now() - from);
    return { status: r.status, by: by(r), body: said };
  };
  const turn = async (on, who) => { const said = await ask("PUT", { on }); assert.deepEqual([said.status, said.by, said.body.on], [200, who, on]); };
  // Shut, and the device knows of it. Then the line goes, they open it, and the line is back.
  const open = async () => {
    await turn(false, "the origin");
    await ask("GET");
    await well(api("POST", `/_edge/nodes/${node}/sync`, {}, EDGE));
    lose();
    for (let n = 1; n <= changes; n++) await turn(n % 2 === 1, "the device");
    mend();
  };
  const status = () => well(api("GET", `/_edge/nodes/${node}`, undefined, EDGE));
  const until = async (asked) => { for (const from = Date.now(); Date.now() - from < 30_000; await nap(20)) { const said = await asked(); if (said) return said; } assert.fail("not within 30 seconds"); };
  const add = (all, one) => { if (all.at(-1) !== one) all.push(one); };

  await starts({ door: { artifact: "doorkeeper@1.0.0" } });
  const looked = [], said = [];
  await open();
  await until(async () => {
    const [{ link, outbox }, seen] = await Promise.all([status(), ask("GET")]);
    add(said, `${link}, ${outbox.pending ? "something" : "nothing"} to send`);
    add(looked, seen.body.on);
    return seen.by === "the origin" && !outbox.pending;
  });

  await open();
  const through = await until(async () => { const went = await ask("POST", {}); return went.by === "the origin" && went; });
  console.log(JSON.stringify({ looked, said, through: { status: through.status, ...through.body }, waitedForAll: longest >= changes * late }));
}
process.exit(0);
