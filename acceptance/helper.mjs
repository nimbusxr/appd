#!/usr/bin/env node
// What scenarios do to a host, and nobody else does: send what a node or a device would, hold one screen up to
// another's camera, ask at the wrong moment, and kill the host in the middle of something. What people do is the
// command `appd` (framework/cli), and none of this is in it.
import http from "node:http";
import { execFile, execFileSync, spawn } from "node:child_process";
import { createHash, createHmac, randomBytes, randomUUID } from "node:crypto";
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { DEFAULT_URL, api, kept, newKey, readKey } from "./host.mjs";
import { forge, heldUp, meshSaid, nodeHeaders, picture, replayHeaders, sealed, simctl, simulators } from "./as-a-node.mjs";
import { qr } from "../starters/web/src/qr.ts";
import { cloudOf, meanwhile } from "./cloud/meanwhile.mjs";

const USAGE = `usage: node acceptance/helper.mjs <command>        (files are named from where it is run)

  replay <app> <scope> <method> <path> --key <node key file> --id <id> [--body <json|@file>] [--token <session>] [--as <subject>] [--inputs <json|@file>] [--presented <text>]
                                                  send a request the way a node sends one made while it was cut off
  say <node's mesh url> <app> --key <node key file> --docs @<file>
                                                  say something to a node the way another node does: signed with a node's key
  show <from> <to> --as <session> --to <session> --for <scope>/<path> --body <json|@file|a=b,c=d> [--agrees <sentence>] [--holds <10m>] [--records <a,b>] [--id <id>]
                                                  hold one device's screen up to another's camera: the first shows who its person is,
                                                  for that one request, and the second reads it. Each is a node's address for a
                                                  scope (http://host:port/@node/app/scope) and the session at it
                                                  [--change <a=b>] changes what was agreed to on the way, [--reworded <sentence>]
                                                  the sentence, and [--sign-with <key file>] agrees in their place with another key:
                                                  none of these should be believed. [--later <s>] waits so long before it is read
                                                  [--picture <file.png>] keeps what the first shows as a picture, for a real
                                                  camera to look at; without <to>, that is all it does
  slip <from> <to> --id <id> --as <session> --to <session> [--picture <file.png>]
                                                  the other way round: a person's device reads the slip they are given for it
  serve <to> --to <session> [--picture <file.png>]
                                                  what a device of the operator's and whoever holds it do for a person with a phone: it
                                                  reads the code that is on the screen of a phone that runs on this machine (a
                                                  simulator or an emulator; read as macOS reads a picture), does what they agreed to, and
                                                  its slip is kept as a picture, for the phone's camera
  send <file>                                     send the request a file holds, again while the answer is to ask again, and print the
                                                  answer; or several, each under a name, in their order. What one keeps of its
                                                  answer ("keep": { "code": "code=([^&]+)" }) those after it can say ("{code}").
                                                  "until": 401 sends one that only looks, or has a key, again until that is its status,
                                                  "until": "a.b=value" until its answer says so
  let-in <app>/<scope>/<shell> --as <session> --grant <id>
                                                  somebody lets the scenarios' assistant in, and it comes with its code. The id is
                                                  what a token of its own has to name ("claim.grant")
  until <path> <a.b=value>... [--within <s>] [--steady <s>] [--each <path>]
                                                  ask for something until its answer says so (a.b>3: more than that; headers.<name>:
                                                  a header of it); --steady: until it says so for so many seconds on end; --each:
                                                  something posts there each time before (a node's sync, say)
  grows <path> <a.b>... [--for <s>] [--each <s>]  how much these numbers in its answer grow in so many seconds (5), from just after
                                                  the first of them did, or five seconds later if it does not. --each: whether
                                                  that was once in every so many seconds of the time that really went by
  follow <path> <a.b>...                          what these names were in an answer that goes on, a line of JSON for each change:
                                                  one value after the other, until nothing more has come for a second
  during <path> [<a.b>...] --do "<command>; <command>" [--body <json|@file>] [--as <operator's key file>] [--people <8>]
                                                  so many people go on asking for something, or with --body for a change each time, while an
                                                  operator does this: "appd ..." is what people type, anything else is a command of these.
                                                  How many were "answered" and which were "not"; and what the status and these (each by its
                                                  last name) were in the answers "before" that began, and "after" it was done (to whoever
                                                  asked only then).
                                                  --as: what they ask of the management API is signed with this key
  tell <path> --key <node key file> --body <json|@file>
                                                  tell the origin something as a node does, signed with its key
  carry <app> <requests.json>                     hand the origin requests as a device does that carries them for others: each
                                                  signed by a device of its own, and sealed for the origin alone. What a request
                                                  says beside "id", "method", "path" and "body" is said in the envelope as it is
  overlap <first.json> <second.json> [--to <url>] send the second request while the first is in flight (both to a node at that
                                                  address, or to another host), and say in which order they were "answered". What
                                                  was answered in events, one after the other, is printed as the list of them, and as
                                                  far as the first has come, --once can go by it:
                                                  --once first:0.name=value is once its first event says so
  interrupt <request.json> [--to <url>]           send a request (to a node at that address) and kill the host while it is being handled
                                                  both: once something can be seen of the first, --once <address>:<name>=<value>
                                                  (as in "until"), or --after <ms>. For what goes on after a request was
                                                  answered, --then in the place of --once. What dies is every process that this
                                                  application runs in, or --instead "<what happens>"
  happens <app> "<what happens>"                  do something to the cloud of its own that an application has, in the words of
                                                  cloud/meanwhile.mjs
  ends <package>                                  have Android end an app that is out of sight, as it does by itself when it needs the
                                                  room, on whichever of the scenarios' phones that is
  signal <bundle id> on|off                       what the status bar says of the scenarios' iPhone this app runs on: that it has a connection,
                                                  or none. A simulator has this Mac's and says so, whatever an app is cut off from
  backup <app> <word>...                          in which files of an app, of those that go into a phone's backup, each of these words is,
                                                  on the scenarios' iPhones and Android phones together, and what of the app stays out.
                                                  Once the last of them is there: an app's settings are on the disk a moment later
  again <bundle id> <app>                         delete an app from the scenarios' iPhone and install it again, as somebody does who had got
                                                  rid of it: from the one on which its node was last asked about this application
  changes <bundle id> <folder>                    change a bit in each file that an app has in this folder of its own, on whichever of
                                                  the scenarios' iPhones that is

The host is at ${DEFAULT_URL} (set APPD_URL to change it).`;

const [command, ...rest] = process.argv.slice(2), flags = {}, args = [];
/** The iPhones of the simulator that run for scenarios. */
const iphones = () => simulators().filter(({ name }) => /^axx[ -]/.test(name));
const adb = (...words) => { try { return execFileSync("adb", words, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); } catch { return ""; } };
/** The same for Android. */
const androids = () => adb("devices").split("\n").filter((line) => line.endsWith("\tdevice")).map((line) => line.split("\t")[0]).filter((name) => adb("-s", name, "emu", "avd", "name").startsWith("appd-phone"));
for (let i = 0; i < rest.length; i++) if (rest[i].startsWith("--")) flags[rest[i].slice(2)] = rest[++i]; else args.push(rest[i]);
const print = (value) => console.log(JSON.stringify(value, null, 2));
// A body as JSON, as a file of it, or as name=value,name=value, where a whole number is one.
const bodyOf = (given) => !given ? {} : given.startsWith("@") ? JSON.parse(readFileSync(resolve(given.slice(1)), "utf8")) : given.startsWith("{") ? JSON.parse(given)
  : Object.fromEntries(given.split(",").map((pair) => pair.split("=")).map(([name, value]) => [name, /^\d+$/.test(value) ? Number(value) : value]));
const PID_FILE = kept("host.pid");
/** The application that a request is about: its own address, a node's for it, or the management API's. */
const appOf = (path) => { const parts = path.split("?")[0].split("/").slice(1); return parts[0] === "_admin" ? parts[2] : parts[0].startsWith("@") ? parts[1] : parts[0]; };
/** What kills whatever runs an application, ready to, so that it dies when this is called and not seconds later, however
 *  busy this machine is. That is the one process on this machine, or the one that this application was lent (cloud/own.mjs
 *  --process); or, where a cloud is what runs, both of the one that this
 *  application has for itself (cloud/own.mjs): in each a shell waits for a word. With `instead` that is what happens to this
 *  cloud. It answers once what died is back, or somebody else in its place. */
async function killerOf(app, instead) {
  const cloud = await cloudOf(app);
  if (!cloud) {
    const pid = Number(readFileSync(PID_FILE, "utf8"));
    return async (over) => {
      process.kill(pid, "SIGKILL"); await over;
      await waitFor(`/${app}/_health`, () => Number(readFileSync(PID_FILE, "utf8")) !== pid);
      await waitFor(`/${app}/_health`, (r) => r.status === 200);
      return { killed: true, restarted: Number(readFileSync(PID_FILE, "utf8")) !== pid };
    };
  }
  if (cloud === "cloud") throw new Error(`${app} has no cloud of its own, and everybody else is in this one`);
  const shells = await Promise.all((instead ? [] : ["appd-east-a", "appd-east-b"]).map(async (service) => {
    const sh = spawn("docker", ["compose", "-f", join(import.meta.dirname, "cloud/compose.yaml"), "exec", "-T", service, "sh", "-c", "echo ready; read -r now; kill -KILL $(pidof workerd)"], { stdio: ["pipe", "pipe", "inherit"] });
    const over = new Promise((on) => sh.on("close", on)), ready = await Promise.race([new Promise((on) => sh.stdout.once("data", on)), over.then(() => null)]);
    if (!ready) throw new Error(`there is no ${service} in ${cloud}`);
    return () => { sh.stdin.end("now\n"); return over; };
  }));
  return async (over) => {
    const died = instead ? await meanwhile(instead).then(() => [0]) : await Promise.all(shells.map((now) => now())); await over;
    // The processes are back in a second, and what those that died had is with them once somebody signed them out.
    await waitFor(`/_admin/apps/${app}`, (r) => r.status === 200, 90);
    return { killed: true, restarted: died.every((code) => code === 0) };
  };
}

/** What was said, whole: of an answer made of events (`text/event-stream`) the list of what each said. */
const told = ({ headers, body }) => (headers["content-type"]?.startsWith("text/event-stream") ? [...body.matchAll(/^data: (.*)\n/gm)].map(([, event]) => JSON.parse(event)) : body);
/** What is at an address: a path here, or the whole address of something else. */
const look = (at, method = "GET") => (at.startsWith("/") ? api(method, at) : api(method, "", undefined, at)).catch((e) => ({ body: { failed: e.cause?.code ?? e.message } }));
/** What of an answer has this name: something in it (a.b), or a header (headers.x-served-by). */
const named = ({ body, headers }, name) => name.split(".").reduce((all, part) => all?.[part], { headers, ...body });
/** Whether an answer says so: "<name>=<value>" or "<name>><number>". */
const says = (answer, said) => {
  const [, name, more, value] = /^([^=>]+)([=>])(.*)$/.exec(said), it = named(answer, name);
  return more === ">" ? it > Number(value) : String(it) === value;
};
/** Until a request that was sent is being handled: once that can be seen (--once, or --then where it was answered before), or after so long.
 *  `first`: what it has answered by now, where that is read as it comes. */
async function underWay(pending, ms, first) {
  const sign = flags.once ?? flags.then;
  if (!sign) return new Promise((r) => setTimeout(r, Number(flags.after ?? ms)));
  const [, at, said] = /^(.*):([^:=>]+[=>].*)$/.exec(sign), end = Date.now() + 60_000;
  let over = false; pending.then(() => { over = true; }, () => { over = true; });
  while (!says(at === "first" ? { ...first, body: told(first) } : await look(at), said)) {
    if (over && !flags.then || Date.now() > end) throw new Error(`nothing was seen of the request ${over ? "before it was over" : "for a minute"}: ${sign}`);
    await new Promise((r) => setTimeout(r, 50));
  }
}

async function waitFor(path, ok, seconds = 60) {
  for (let i = 0; i < seconds * 10; i++) {
    try { if (ok(await api("GET", path))) return; } catch { /* not up yet */ }
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error(`the host did not answer ${path} in ${seconds}s`);
}

async function main() {
  switch (command) {
    case "replay": {
      // Send a request as a node sends one that was made while it was cut off: with an id,
      // signed with the node's key. For trying the origin's side without a node.
      const [app, scope, method, path] = args;
      // The body as JSON, or as name=value,name=value.
      const body = !flags.body ? "" : flags.body.startsWith("@") ? JSON.stringify(JSON.parse(readFileSync(resolve(flags.body.slice(1)), "utf8"))) : flags.body.startsWith("{") ? flags.body : JSON.stringify(Object.fromEntries(flags.body.split(",").map((pair) => pair.split("="))));
      if (flags.inputs?.startsWith("@")) flags.inputs = JSON.stringify(JSON.parse(readFileSync(resolve(flags.inputs.slice(1)), "utf8")));
      const r = await fetch(`${DEFAULT_URL}/${app}/${scope}${path}`, { method, headers: replayHeaders(readKey(resolve(flags.key)), flags.id, method, `/${app}/${scope}${path}`, body, { authorization: flags.token ? `Bearer ${flags.token}` : undefined, "x-appd-as": flags.as }, flags.inputs ?? "", flags.presented ?? ""), body: body || undefined });
      return print({ status: r.status, replay: r.headers.get("x-appd-replay"), body: await r.json().catch(() => null) });
    }
    // Say something to a node as another node would: copies of records settled by merge. For trying a
    // node's side without a second node.
    case "say": {
      const said = meshSaid(readKey(resolve(flags.key)), { app: args[1], docs: bodyOf(flags.docs) });
      const r = await fetch(args[0], { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(said) });
      const answer = await r.json().catch(() => null);
      return print({ status: r.status, said: answer?.payload ? JSON.parse(answer.payload) : null, error: answer?.error ?? null });
    }
    // One device's screen held up to another's camera. Nothing passes between the two but the
    // code: what carries it here is this command.
    case "show": {
      const [scope, ...rest] = flags.for.split("/");
      const asked = { for: { scope, method: "POST", path: `/${rest.join("/")}`, body: bodyOf(flags.body) }, agrees: flags.agrees, holds: flags.holds, records: (flags.records ?? "").split(",").filter(Boolean), id: flags.id };
      const presented = await api("POST", "/_present", asked, args[0], { authorization: `Bearer ${flags.as}` });
      if (presented.status !== 201) return print({ presented: { status: presented.status, body: presented.body }, shown: null });
      const { code, ...told } = presented.body;
      if (flags.picture) writeFileSync(resolve(flags.picture), picture(qr(code, true)));
      if (!args[1]) return print({ presented: { status: presented.status, body: { ...told, characters: code.length } }, shown: null });
      const key = flags["sign-with"] ? readKey(resolve(flags["sign-with"])) : null;
      const held = flags.change || flags.reworded || key ? forge(code, { change: flags.change ? bodyOf(flags.change) : {}, agrees: flags.reworded, key }) : code;
      if (flags.later) await new Promise((r) => setTimeout(r, flags.later * 1000));
      const shown = await api("POST", "/_read", { code: held }, args[1], { authorization: `Bearer ${flags.to}` });
      return print({ presented: { status: presented.status, body: { ...told, characters: code.length } }, shown: { status: shown.status, body: shown.body } });
    }
    case "slip": {
      const shown = await api("GET", `/_shown/${flags.id}`, undefined, args[0], { authorization: `Bearer ${flags.as}` });
      if (!shown.body?.slip) return print({ shown: { status: shown.status, body: shown.body }, read: null });
      const { slip, ...told } = shown.body;
      if (flags.picture) writeFileSync(resolve(flags.picture), picture(qr(slip.code, true)));
      if (!args[1]) return print({ shown: { status: shown.status, body: { ...told, characters: slip.code.length } }, read: null });
      const read = await api("POST", "/_read", { code: slip.code }, args[1], { authorization: `Bearer ${flags.to}` });
      if (read.body?.slip) delete read.body.slip.code;
      return print({ shown: { status: shown.status, body: { ...told, characters: slip.code.length } }, read: { status: read.status, body: read.body } });
    }
    case "serve": {
      const who = { authorization: `Bearer ${flags.to}` }, held = heldUp();
      for (const code of held) {
        const read = await api("POST", "/_read", { code }, args[0], who);
        if (read.status !== 201) continue;
        const { id, for: asked, agrees } = read.body.shown;
        const done = await api(asked.method, asked.path, asked.body, args[0], { ...who, "x-appd-presented": id });
        const { slip } = (await api("GET", `/_shown/${id}`, undefined, args[0], who)).body;
        if (flags.picture && slip) writeFileSync(resolve(flags.picture), picture(qr(slip.code, true)));
        return print({ for: asked, agrees, done: { status: done.status, body: done.body }, slip: slip ? { characters: slip.code.length } : null });
      }
      throw new Error(`no phone here holds up something that is good for ${args[0]} (codes that were seen: ${held.length})`);
    }
    case "overlap": {
      // Start the first request, and while it is still in flight send the second.
      const [first, second] = args.map((f) => JSON.parse(readFileSync(f, "utf8"))), to = flags.to ?? DEFAULT_URL;
      const said = (out) => ({ status: out.status, servedBy: out.headers["x-served-by"] ?? null, body: told(out) });
      const send = async (r) => said(await api(r.method, r.path, r.body, to, r.headers));
      const heard = { status: 0, headers: {}, body: "" };
      const hears = async (r) => {
        const { status, headers, body } = await fetch(to + r.path, { method: r.method, headers: r.headers });
        Object.assign(heard, { status, headers: Object.fromEntries(headers) });
        for await (const piece of body.pipeThrough(new TextDecoderStream())) heard.body += piece;
        return said(heard);
      };
      const pending = flags.once?.startsWith("first:") ? hears(first) : send(first);
      await underWay(pending, 400, heard);
      const answered = [], noted = async (which, asked) => { const it = await asked; answered.push(which); return it; };
      const [firstResult, secondResult] = await Promise.all([noted("first", pending), noted("second", send(second))]);
      return print({ first: firstResult, second: secondResult, answered });
    }
    case "interrupt": {
      // Start a request and kill the host outright while it is being handled.
      const request = JSON.parse(readFileSync(args[0], "utf8")), kill = await killerOf(appOf(request.path), flags.instead);
      const pending = api(request.method, request.path, request.body, flags.to ?? DEFAULT_URL, request.headers).then((r) => ({ status: r.status, code: r.body?.error?.code, again: "retry-after" in r.headers }), (e) => ({ failed: e.cause?.code ?? e.message }));
      await underWay(pending, 700);
      const out = await kill(pending), interrupted = await pending;
      if (interrupted.status < 400 !== !!flags.then) throw new Error(`the request was ${flags.then ? "not " : ""}answered before the host died: ${JSON.stringify(interrupted)}`);
      return print({ interrupted, ...out });
    }
    // What happens to the cloud of its own that an application has.
    case "happens": {
      if (["cloud", ""].includes(await cloudOf(args[0]))) throw new Error(`${args[0]} has no cloud of its own`);
      return print(await meanwhile(args[1]));
    }
    case "ends": {
      const phones = androids(), on = (phone, ...words) => adb("-s", phone, "shell", ...words), [app] = args, end = Date.now() + 20_000;
      const soon = () => new Promise((next) => setTimeout(next, 200));
      const hidden = () => phones.find((phone) => on(phone, "pidof", app) && !on(phone, "dumpsys activity activities | grep -i resumedactivity").includes(`${app}/`));
      let phone;
      while (!(phone = hidden())) { if (Date.now() > end) throw new Error(`${app} is out of sight on none of ${phones.join(", ") || "no phones"}`); await soon(); }
      // (It leaves one alone that has only just gone out of sight.)
      while (on(phone, "am", "kill", app), on(phone, "pidof", app)) { if (Date.now() > end) throw new Error(`${phone} does not end ${app}`); await soon(); }
      return print({ ended: app, on: phone });
    }
    case "signal": {
      const [app, said] = args, off = said === "off";
      // (Once it is over the app may be gone. Whichever says that it has none was told so here.)
      const phones = iphones().filter((phone) => (off ? simctl(phone, "spawn", "launchctl", "list").includes(`UIKitApplication:${app}[`) : simctl(phone, "status_bar", "list").includes("DataNetworkType: 0")));
      if (off && !phones.length) throw new Error(`${app} runs on none of the scenarios' iPhones`);
      for (const phone of phones) simctl(phone, "status_bar", ...(off ? ["override", "--dataNetwork", "hide", "--cellularMode", "failed", "--cellularBars", "0"] : ["clear"]));
      return print({ signal: said, on: phones.map(({ name }) => name) });
    }
    case "backup": {
      const [app, ...words] = args, end = Date.now() + 20_000, out = new Set();
      // What an app said is to stay out of it has this mark, and all that is in it; and some folders never go along.
      const stays = (at) => execFileSync("xattr", [at], { encoding: "utf8" }).includes("com_apple_backup_excludeItem");
      const below = (root, at = "") => readdirSync(join(root, at), { withFileTypes: true }).flatMap((entry) => {
        const path = join(at, entry.name);
        if (["Library/Caches", "tmp"].includes(path) || stays(join(root, path))) { out.add(path); return []; }
        return entry.isDirectory() ? below(root, path) : entry.isFile() ? [path] : [];
      });
      // The same app is on several of them, each for another scenario, and where one installs it again just now its folder goes while
      // it is read here. That is not the phone that is asked about, whose app stays: nothing is said of it.
      const apple = () => iphones().map((phone) => simctl(phone, "get_app_container", app, "data")).filter(Boolean).flatMap((root) => {
        let files;
        try { files = below(root).map((path) => [path, readFileSync(join(root, path))]); } catch (e) { if (existsSync(root)) throw e; return words.map(() => []); }
        return words.map((word) => files.filter(([, all]) => all.includes(word)).map(([path]) => path));
      });
      const never = ["no_backup", "cache", "code_cache"];
      const android = () => androids().filter((phone) => adb("-s", phone, "shell", "run-as", app, "ls")).flatMap((phone) => {
        never.forEach((folder) => out.add(folder));
        return words.map((word) => adb("-s", phone, "shell", "run-as", app, "grep", "-rlF", `'${word}'`, ".").split("\n").filter(Boolean).map((path) => path.replace("./", "")).filter((path) => !never.includes(path.split("/")[0])));
      });
      for (;;) {
        const found = [...apple(), ...android()], all = words.map((word, n) => ({ word, in: [...new Set(found.filter((_, i) => i % words.length === n).flat())].sort() }));
        if (all.at(-1).in.length || Date.now() > end) return print({ words: all, out: [...out].sort() });
        await new Promise((next) => setTimeout(next, 500));
      }
    }
    case "again": {
      const [app, about] = args, copy = mkdtempSync(join(tmpdir(), "appd-again-"));
      // (The same app may be on another of them, for another scenario.)
      const asked = (phone) => { const at = join(simctl(phone, "get_app_container", app, "data"), "Library/Application Support/edge"); return Math.max(0, ...(existsSync(at) ? readdirSync(at) : []).filter((file) => file.startsWith(`${about}-`)).map((file) => statSync(join(at, file)).mtimeMs)); };
      const [on] = iphones().map((phone) => ({ ...phone, asked: asked(phone) })).filter((phone) => phone.asked).sort((a, b) => b.asked - a.asked);
      if (!on) throw new Error(`${app} was asked about ${about} on none of the scenarios' iPhones`);
      try {
        const its = join(copy, "It.app");
        cpSync(simctl(on, "get_app_container", app, "app"), its, { recursive: true, verbatimSymlinks: true });
        simctl(on, "uninstall", app);
        if (simctl(on, "get_app_container", app, "data")) throw new Error(`${on.name} still has ${app}`);
        simctl(on, "install", its);
        if (!simctl(on, "get_app_container", app, "data")) throw new Error(`${on.name} does not install ${app}`);
      } finally { rmSync(copy, { recursive: true, force: true }); }
      return print({ again: app, on: on.name });
    }
    case "changes": {
      // (What an iPhone of the simulator has on its disk is a folder on this Mac.)
      const [app, folder] = args, phones = iphones();
      const at = phones.map((phone) => join(simctl(phone, "get_app_container", app, "data"), folder)).find(existsSync);
      if (!at) throw new Error(`${app} has no ${folder} on any of ${phones.map(({ name }) => name).join(", ") || "no phones"}`);
      const files = readdirSync(at);
      for (const file of files) {
        const all = readFileSync(join(at, file));
        all[all.length >> 1] ^= 1;
        writeFileSync(join(at, file), all);
      }
      return print({ changed: files.length });
    }
    case "send": {
      // Send a request as a client does that wants an answer: again, with its key, while there
      // is nobody to answer or the answer is to ask again.
      const file = JSON.parse(readFileSync(args[0], "utf8")), base = flags.to ?? DEFAULT_URL, kept = {}, answers = {};
      const posted = async ({ path, form }) => { const r = await fetch(base + path, { method: "POST", body: new URLSearchParams(form) }); return { status: r.status, headers: Object.fromEntries(r.headers), body: await r.json() }; };
      // (`fetch` leaves out a Host that somebody gives it.)
      const named = ({ method, path, headers }) => new Promise((done, lost) => { http.request(base + path, { method, headers }, (r) => { let body = ""; r.setEncoding("utf8").on("data", (d) => (body += d)).on("end", () => done({ status: r.statusCode, headers: r.headers, body })); }).on("error", lost).end(); });
      const send = async (request) => {
        for (let tries = 1; ; tries++) {
          const said = await (request.form ? posted(request) : request.headers?.host ? named(request) : api(request.method, request.path, request.body, base, request.headers)).catch((e) => ({ status: 0, headers: { "retry-after": "1" }, body: e.cause?.code ?? e.message }));
          if (!said.headers["retry-after"] || tries > 120) return { status: said.status, replayed: said.headers["idempotency-replayed"] === "true", body: said.body };
          await new Promise((r) => setTimeout(r, 500));
        }
      };
      if (file.path) return print(await send(file));
      for (const [name, { keep = {}, until, ...request }] of Object.entries(file)) {
        const end = Date.now() + 60_000;
        const filled = JSON.parse(JSON.stringify(request).replace(/\{(\w+)\}/g, (as, word) => kept[word] ?? as));
        const enough = (said) => !until || (typeof until === "string" ? says(said, until) : said.status === until);
        do answers[name] = await send(filled); while (!enough(answers[name]) && Date.now() < end && await new Promise((r) => setTimeout(r, 200, true)));
        const { body } = answers[name];
        for (const [word, where] of Object.entries(keep)) kept[word] = new RegExp(where).exec(typeof body === "string" ? body : JSON.stringify(body))?.[1];
      }
      return print(answers);
    }
    case "let-in": {
      // The question is as the application's own page would bring it back, signed with its key: its id is then known here.
      const [app, scope, shell] = args[0].split("/"), key = JSON.parse(readFileSync(join(import.meta.dirname, "keys", "secrets.json"), "utf8"))["mcp/token-key"];
      const at = "http://assistant.localhost:8086/assistant", id = `${at}/client.json`, redirect = `${at}/back`, word = randomBytes(32).toString("base64url"), day = 86_400_000;
      const asked = Buffer.from(JSON.stringify({
        id: flags.grant, app, scope, stays: { keep: 30 * day, ends: 365 * day }, until: Date.now() + 600_000,
        pending: { client: { id, name: "Test Assistant", redirects: [redirect] }, redirect, state: null, challenge: createHash("sha256").update(word).digest("base64url"), scopes: ["read", "act"], resource: `${DEFAULT_URL}/${app}/${scope}/_mcp/${shell}` },
      })).toString("base64url");
      const request = `${asked}.${createHmac("sha256", key).update(`waiting.${asked}`).digest("base64url")}`;
      const allowed = await api("POST", `/${app}/_oauth/authorize`, { request, allow: true }, DEFAULT_URL, { origin: DEFAULT_URL, authorization: `Bearer ${flags.as}` });
      if (!allowed.body?.redirect) return print({ allowed });
      const form = new URLSearchParams({ grant_type: "authorization_code", code: new URL(allowed.body.redirect).searchParams.get("code"), client_id: id, redirect_uri: redirect, code_verifier: word });
      return print({ status: (await fetch(`${DEFAULT_URL}/${app}/_oauth/token`, { method: "POST", body: form })).status });
    }
    case "until": {
      // Ask until what is answered says so, or it has been long enough; then what it said last.
      const [at, ...want] = args, end = Date.now() + Number(flags.within ?? 60) * 1000, steady = Number(flags.steady ?? 0) * 1000;
      for (let since = null; ; await new Promise((r) => setTimeout(r, 200))) {
        if (flags.each) await look(flags.each, "POST");
        const said = await look(at);
        since = want.every((one) => says(said, one)) ? since ?? Date.now() : null;
        // (What was looked for among the headers is said with it.)
        const heads = want.filter((one) => one.startsWith("headers.")).map((one) => one.slice("headers.".length).split(/[=>]/)[0]);
        if ((since && Date.now() - since >= steady) || Date.now() > end) return print(heads.length ? { ...said.body, headers: Object.fromEntries(heads.map((name) => [name, said.headers?.[name]])) } : said.body);
      }
    }
    case "grows": {
      const [at, ...names] = args, each = Number(flags.each ?? 0) * 1000;
      // What was so is from some moment between asking and the answer. Where that is long, it says too little about when, and it is asked again.
      const now = async () => {
        for (let tries = 0; ; tries++) {
          const asked = Date.now(), said = await look(at), answered = Date.now();
          if (!each || answered - asked < each / 2 || tries === 20) return { asked, answered, are: names.map((name) => named(said, name) ?? 0) };
        }
      };
      let from = await now(); const first = from.are[0];
      for (const end = Date.now() + 5000; from.are[0] === first && Date.now() < end; from = await now()) await new Promise((r) => setTimeout(r, 50));
      await new Promise((r) => setTimeout(r, Number(flags.for ?? 5) * 1000));
      const to = await now(), least = to.asked - from.answered, most = to.answered - from.asked;
      // (One may have begun before the first look and be counted only after it, and one before the second and not be counted yet.)
      const once = (n) => n >= Math.floor(least / each) - 1 && n <= Math.floor(most / each) + 2;
      const grew = (n) => (!each ? n : once(n) ? "once each time" : `${n} times in ${(least / 1000).toFixed(1)} to ${(most / 1000).toFixed(1)} s`);
      return print(Object.fromEntries(names.map((name, i) => [name, grew(to.are[i] - from.are[i])])));
    }
    case "follow": {
      const [at, ...names] = args, stop = new AbortController(), was = names.map(() => []);
      let later, rest = "";
      const quiet = (ms) => { clearTimeout(later); later = setTimeout(() => stop.abort(), ms); };
      const { body } = await fetch(DEFAULT_URL + at, { signal: stop.signal });
      quiet(10_000);
      try {
        for await (const some of body.pipeThrough(new TextDecoderStream())) {
          const lines = (rest + some).split("\n");
          rest = lines.pop();
          for (const line of lines.filter(Boolean)) {
            quiet(1000);
            names.forEach((name, i) => { const is = named({ body: JSON.parse(line) }, name) ?? "-"; if (was[i].at(-1) !== is) was[i].push(is); });
          }
        }
      } catch (e) { if (e.name !== "AbortError") throw e; }
      return print(Object.fromEntries(names.map((name, i) => [name, was[i].join(", ")])));
    }
    case "during": {
      const [at, ...names] = args, all = ["status", ...names], body = flags.body && bodyOf(flags.body), env = { ...process.env };
      if (flags.as) process.env.APPD_KEY = resolve(flags.as);
      const asks = () => (body ? (at.startsWith("/") ? api("POST", at, body, DEFAULT_URL, { "idempotency-key": randomUUID() }) : api("POST", "", body, at, { "idempotency-key": randomUUID() })) : at.startsWith("/") ? api("GET", at) : api("GET", "", undefined, at)).catch((e) => ({ failed: e.cause?.code ?? e.message }));
      const said = { before: all.map(() => new Set()), after: all.map(() => new Set()) }, not = [], nap = (ms) => new Promise((on) => setTimeout(on, ms));
      let when = "before", answered = 0;
      const people = Array.from({ length: Number(flags.people ?? 8) }, async () => {
        while (when) {
          const asked = when, it = await asks();
          if (it.failed || it.status >= 500) not.push(it.failed ?? `${it.status} ${it.body?.error?.code ?? ""}`); else answered++;
          if (asked === when || asked === "after") said[asked]?.forEach((these, n) => these.add((n ? named(it, all[n]) : it.status) ?? null));
          await nap(25);
        }
      });
      try {
        await nap(1000);
        when = "meanwhile";
        for (const line of flags.do.split(";").map((one) => one.trim())) {
          const [first, ...words] = line.split(/\s+/), [program, given] = first === "appd" ? [join(import.meta.dirname, "../framework/cli/appd"), words] : [process.execPath, [import.meta.filename, first, ...words]];
          await new Promise((done, no) => execFile(program, given, { env }, (e, out, wrong) => (e ? no(new Error(`${line}: ${wrong || out}`)) : done())));
        }
        when = "after";
        await nap(2000);
      } finally { when = null; await Promise.all(people); }
      return print({ answered, not, ...Object.fromEntries(Object.entries(said).map(([when, these]) => [when, Object.fromEntries(all.map((name, n) => [name.split(".").at(-1), [...these[n]]]))])) });
    }
    case "tell": {
      const [path] = args, body = JSON.stringify(bodyOf(flags.body), (name, value) => (name === "minute" && value === "now" ? Math.floor(Date.now() / 60_000) : value));
      const r = await fetch(DEFAULT_URL + path, { method: "POST", headers: nodeHeaders(readKey(resolve(flags.key)), "POST", path, body), body });
      return print({ status: r.status, body: await r.json().catch(() => null) });
    }
    case "carry": {
      const [app, file] = args, phone = newKey(), bundle = `/${app}/_edge/bundle`, wants = JSON.stringify({ known: [] });
      // Which key to seal with is in what a device is given to run, which the origin signs.
      const { payload } = await (await fetch(DEFAULT_URL + bundle, { method: "POST", headers: nodeHeaders(phone, "POST", bundle, wants), body: wants })).json();
      const carried = JSON.parse(readFileSync(resolve(file), "utf8")).map(({ id, method, path, body, headers = {}, ...said }) => {
        const text = JSON.stringify(body), as = replayHeaders(phone, id, method, path, text, headers);
        return sealed(JSON.parse(payload).seal, JSON.stringify({ id, method, path, headers: as, body: text, under: randomBytes(32).toString("base64"), ...said }));
      });
      const r = await api("POST", `/${app}/_edge/relay`, { sealed: carried });
      return print({ status: r.status, body: r.body });
    }
    default:
      console.log(USAGE);
      process.exit(command ? 2 : 0);
  }
}

main().catch((e) => { console.error(`helper: ${e.message}`); if (e.detail) console.error(JSON.stringify(e.detail, null, 2)); process.exit(1); });
