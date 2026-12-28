#!/usr/bin/env node
// A cloud of its own (compose.yaml) for whoever would disturb the others in the one they share: they kill what runs there,
// or want all of it.
//
//   node acceptance/cloud/own.mjs <application>... [--with <name>]  for these applications, for as long as anybody asks them
//                                                                   something. They are asked where all the others are
//                                                                   (entry.cfg). All who say the same name are in one.
//   node acceptance/cloud/own.mjs -- <command>...                   for as long as this command runs. It finds its cloud at
//                                                                   APPD_URL, and `docker compose` is about that one.
//   node acceptance/cloud/own.mjs <application> --process <path>    one process (`appd serve <path>`) and no cloud: enough for whoever
//                                                                   only has it die, and wants to see that it goes on
//
// To start one keeps this machine busy for half a minute, so each is lent to one after the other. Afterwards everything that was done
// to it is undone (`mended`), and whoever comes next finds it as a new one is. What was stored there stays, so nobody is lent one that
// has had their application before. One that is not well again soon is removed, and so is one that nobody wanted for four minutes (by
// then it has cost as much as to start another), and all of them once the one that everybody shares is gone.
//
// This machine holds a few at a time: whoever comes then waits until one of them is not needed any more.
import { fork, spawn } from "node:child_process";
import { once } from "node:events";
import { rmSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { docker } from "../../framework/cli/docker.mjs";
import { ROOT, api, kept, patiently, place, placeAmong } from "../host.mjs";
import { compose, nap } from "./meanwhile.mjs";

const AT_ONCE = 5, WANTED = 240_000, SOON = 60_000, SHARED = "cloud";
// (`--stays` is whoever looks after a cloud, in a process of its own: see below.)
const said = process.argv.slice(2), stays = said[0] === "--stays" && !!said.shift(), command = said[0] === "--" ? said.slice(1) : null;
const { values: flags, positionals: apps } = parseArgs({ args: command ? [] : said, allowPositionals: true, options: { with: { type: "string" }, process: { type: "string" } } });
if (!(command ?? apps).length) { console.error("usage: node acceptance/cloud/own.mjs (<application>... [--with <name>] | <application> --process <path> | -- <command>...)"); process.exit(2); }

/** Say something to the entry of the cloud that everybody shares, or ask it. */
const entry = (what) => compose("-p", SHARED, "exec", "-T", "entry", "sh", "-c", 'echo "$1" | nc 127.0.0.1 9999', "entry", what);
// Who is led to which of these clouds it knows, and what each is called: [name, port].
const led = async () => [...(await entry("show map virt@own")).matchAll(/^\S+ (\S+) (\d+)$/gm)].map(([, name, port]) => [name, port]);
const lead = async (port, names) => {
  await Promise.all(names.map((name) => entry(`add map virt@own ${name} ${port}`)));
  // Asked for something at once, it is not taken for one that nobody needs any more.
  await fetch(`http://127.0.0.1:8787/${names[0]}/_health`);
};
/** Whether anybody has asked the cloud of this number for anything lately (entry.cfg), as far as is known. Null: it is not there. */
const asked = (cloud) => fetch(`http://127.0.0.1:${cloud}87/_lb/asked`).then(async (r) => r.ok ? await r.text() === "1" : null, (e) => e.cause?.code === "ECONNREFUSED" ? null : true);
const name = flags.with ?? apps[0], shared = async () => await asked(87) !== null;
// Of those who say the same name, one at a time comes in, or says that nobody needs theirs any more.
const door = async () => { for (;; await nap(200)) { const it = place("clouds-doors", name); if (it) return it; } };

// ------------------------------------------------------------------ whoever wants one

if (!stays) {
  // Somebody has to stay who looks after it, and that is not this one: it is waited for.
  const lent = async () => {
    const it = fork(import.meta.filename, ["--stays", ...said], { detached: true, stdio: ["ignore", "ignore", "ignore", "ipc"] }), gone = once(it, "exit");
    const [{ wrong, env }] = await Promise.race([once(it, "message"), gone.then(() => [{ wrong: "nobody is there who looks after it" }])]);
    return { wrong, env, over: async () => { if (it.connected) it.disconnect(); await gone; } };
  };
  const tell = (wrong) => { if (wrong) console.error(`own: ${wrong}`); return wrong ? 1 : 0; };
  if (command) {
    const { wrong, env, over } = await lent(); if (wrong) process.exit(tell(wrong));
    const { APPD_ADMIN_URL: _, ...here } = process.env, child = spawn(command[0], command.slice(1), { stdio: "inherit", env: { ...here, ...env } });
    for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => child.kill(signal));
    const code = await new Promise((on) => child.on("error", () => on(127)).on("close", (ended) => on(ended ?? 1)));
    // Where it cannot be lent to anybody else, it is gone when this is over.
    if (!await shared()) await over();
    process.exit(code);
  }
  if (!await shared()) { console.error("own: one process is all there is here"); process.exit(0); }
  const { free } = await door(), port = new Map(await led()).get(`${SHARED}-${name}`), code = port ? await lead(port, apps) ?? 0 : tell((await lent()).wrong);
  free(); process.exit(code);
}

// ------------------------------------------------------------------ whoever looks after it

// Each place has a number, and the addresses and ports of what is there follow from it. (There is one process at a time: which one is to
// die is written down in one place, `.appd/host.pid`.)
const { no, free } = await (flags.process ? placeAmong("clouds-processes", 1) : placeAmong("clouds", AT_ONCE));
const number = flags.process ? 96 : 90 + no, port = `${number}87`, called = `${SHARED}-${flags.process ? name : number}`, url = `http://127.0.0.1:${port}`;
// (Jaeger is beside the one that everybody shares, and nobody here reaches it.)
const env = { CLOUD: String(number), COMPOSE_PROJECT_NAME: called, COMPOSE_FILE: join(import.meta.dirname, "compose.yaml"), APPD_URL: url, TRACES: "" };
Object.assign(process.env, env);
const down = (which = called) => compose("-p", which, "--profile", "*", "down", "-v", "-t", "1");

/** One process, in place of a cloud. It answers what ends it. */
async function serves() {
  const data = kept(called), it = spawn(join(ROOT, "framework/cli/appd"), ["serve", flags.process, "--fresh", "--data", data], { cwd: ROOT, stdio: ["ignore", "ignore", "pipe"] }), over = once(it, "exit");
  await Promise.race([over.then(() => { throw new Error(`nothing serves ${flags.process}`); }), new Promise((on) => it.stderr.on("data", (said) => { if (`${said}`.includes("host ready")) on(); }))]);
  return async () => { it.kill(); await over; rmSync(data, { recursive: true, force: true }); };
}

/** A new one. (One that was never removed, since whoever looked after it was killed, is in the way.) */
async function begun() {
  const left = await docker("network", "ls", "--filter", `label=appd.cloud=${number}`, "--format", '{{.Label "com.docker.compose.project"}}');
  await Promise.all([...new Set([called, ...left.split("\n").filter(Boolean)])].map(down));
  await compose("up", "--wait");
}
/** Where it prefers to be at home, and whether all is well there: both processes are ready, and everybody who follows them knows that it is at
 *  home in the east, and waits for nothing. */
async function looked() {
  const [prefers, ...all] = (await compose("exec", "-T", "appd-east-a", "sh", "-c", `cat /cell/prefers; for zone in 11 12; do curl -fsS -m 2 -o /dev/null http://10.${number}.$zone.31:7000/ready || exit 0; done; for one in $(cat /cell/followers); do curl -fsS -m 2 "\${one#*@}/v1/status"; echo; done`)).split("\n");
  const followers = all.filter(Boolean).map((one) => JSON.parse(one));
  return { prefers, well: followers.length === 3 && followers.every(({ home, unsettled, behind }) => home === "east" && !unsettled && !Object.values(behind).some(Boolean)) && (await fetch(`${url}/_lb`)).ok };
}
const well = async () => { for (const end = Date.now() + SOON; !(await looked()).well; await nap(500)) if (Date.now() > end) throw new Error(`${called} is not well again`); };
/** Which of these are applications that have been here. (A command names its own among its words.) */
async function had(words) {
  const ask = (app) => patiently(() => api("GET", `/_admin/apps/${app}`, undefined, url, { prefer: "return=minimal" }));
  const all = await Promise.all(words.filter((word) => /^[a-z][a-z0-9-]*$/.test(word)).map(async (app) => ({ app, ...await ask(app) })));
  return all.filter(({ body }) => body.generation !== 0).map(({ app }) => app);
}
/** Whether what stands here is to them as a new one is: it began after the one that everybody shares, or something else might run in it, or be
 *  published; it is well; and none of their applications has been here. */
async function fits() {
  const [theirs, ours] = (await docker("inspect", "--format", "{{.State.StartedAt}}", `${SHARED}-publish-1`, `${called}-publish-1`)).split("\n");
  if (ours < theirs) return false;
  await well();
  return !(await had(command ?? apps)).length;
}
/** What was done to it is undone, and nothing of these applications runs in it any more. */
async function mended(words) {
  const services = (await compose("config", "--services")).split("\n");
  const all = (await docker("ps", "-a", "--filter", `label=com.docker.compose.project=${called}`, "--format", '{{.ID}} {{.State}} {{.Label "com.docker.compose.service"}} {{.Label "com.docker.compose.oneoff"}}')).split("\n").map((one) => one.split(" "));
  // Servers that were added go, and what a `run` left. The others go on, or begin again. (`setup` and `publish` were for a new one.)
  const added = all.filter(([, , service, run]) => run === "True" || !services.includes(service)), paused = all.filter((one) => one[1] === "paused" && !added.includes(one));
  if (added.length) await docker("rm", "-f", "-v", ...added.map(([id]) => id));
  const disks = [...new Set(added.map(([, , service]) => `${called}_${service}`))].filter((disk) => !services.includes(disk.slice(called.length + 1)));
  if (disks.length) await docker("volume", "rm", "-f", ...disks);
  if (paused.length) await docker("unpause", ...paused.map(([id]) => id));
  await compose("up", "-d", "--no-deps", "--no-recreate", ...services.filter((service) => !["setup", "publish"].includes(service)));
  await compose("exec", "-T", "lines", "sh", "-c", "[ ! -e /tmp/down ] || up");
  if ((await looked()).prefers !== "east") await compose("run", "--rm", "setup", "prefers", "east");
  await well();
  for (const app of await had(words)) await patiently(() => api("PUT", `/_admin/apps/${app}/composition?force=true`, { scopes: {} }, url));
  await well();
}

/** Whether nobody needs this any more: nobody asks it for anything, or the cloud that everybody shares is gone. */
const unneeded = async () => (flags.process ? await fetch(`http://127.0.0.1:8787/_lb/asked/${port}`).then((r) => r.text(), () => "0") !== "1" : await asked(number) === false) || !await shared();
let ends = down, last, whole = false, theirs = command ?? [];
try {
  if (flags.process) ends = await serves(); else if (!await fits().catch(() => false)) await begun();
  if (!command) await lead(port, [`${SHARED}-${name}`, ...apps]);
  // (Whoever asked for it may have been stopped meanwhile. Others of its name may still want it.)
  if (process.connected) process.send({ env }, () => {});
  if (command) { if (process.connected) await once(process, "disconnect"); }
  else {
    if (process.connected) process.disconnect();
    for (;; last.free()) {
      do await nap(1000); while (!await unneeded());
      last = await door();
      if (await unneeded()) break;
    }
  }
  whole = !flags.process;
} catch (e) { if (process.connected) process.send({ wrong: e.stderr?.trim() || e.message }, () => {}); }
// Nobody is led to where nobody expects them any more, however it ended.
if (!command) {
  theirs = (await led().catch(() => [])).filter(([, at]) => at === port).map(([one]) => one);
  await Promise.all(theirs.map((one) => entry(`del map virt@own ${one}`).catch(() => {})));
}
last?.free();
if (whole && await shared()) {
  whole = await mended(theirs).then(() => true, () => false);
  if (whole) {
    free();
    // Whoever is lent it next looks after it from then on.
    for (let since = Date.now(); ; await nap(1000)) {
      const over = !await shared() || Date.now() - since > WANTED;
      if (!over && !await asked(number)) continue;
      const mine = place("clouds", no); if (!mine) process.exit(0);
      if (over) { await down().catch(() => {}); process.exit(0); }
      mine.free(); since = Date.now();
    }
  }
}
await ends().catch(() => {}); free();
process.exit(0);
