#!/usr/bin/env node
// Others on a machine or a phone that a node runs on, and what they get of it (features/appd/offline/strangers).
//
//   node acceptance/scenes/strangers.mjs page <app>                 a web page that somebody opened on the edge host's machine
//   node acceptance/scenes/strangers.mjs app <ios|android> <node>   another app on the phone where an app carries that node
//
// Each looks at the node and at what was done with it, asks something of the application through it, cuts it off,
// sends away whoever uses it, and starts a node of its own. `got`: which of these it was let do, and `status` what
// it was told each time.
//
// A page also changes something in the application, which would count as asked on that device, and listens for what
// changes there. (What it has the browser look at, the browser keeps from it.) `led` is `got` for a page whose own
// name was made to lead to this machine: to a browser that is one of the node's own, and it looks after no node all
// the same. For a page, whoever is at the machine starts the node, `<app>-node`, and looks at it afterwards:
// `link`, whether it still talks to the origin, and `started`, whether the page has one of its own.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import http from "node:http";
import { DEFAULT_URL } from "../host.mjs";

const [who, ...rest] = process.argv.slice(2), EDGE = "http://127.0.0.1:8790";
const run = (file, ...args) => { try { return execFileSync(file, args, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }); } catch (e) { return e.stdout ?? ""; } };
const ask = (port, method, path, headers = {}, body) => new Promise((done, lost) => {
  const asks = http.request({ host: "127.0.0.1", port, method, path, headers }, (r) => { let text = ""; r.setEncoding("utf8").on("data", (d) => (text += d)).on("end", () => done({ status: r.statusCode, text })); });
  asks.on("upgrade", (r, socket) => { socket.destroy(); done({ status: r.statusCode, text: "" }); }).on("error", lost).end(body);
});
const tries = (node, others) => [
  ["looked at it", "GET", `/_edge/nodes/${node}`], ["read what was done", "GET", `/_edge/nodes/${node}/outbox`],
  ["cut it off", "POST", `/_edge/nodes/${node}/link`, '{"up":false}'], ["sent them away", "POST", `/_edge/nodes/${node}/leave`, ""],
  ["started one", "PUT", `/_edge/nodes/${node}-mine`, '{"origin":"http://127.0.0.1:9","app":"mine"}'], ...others,
];
async function all(port, node, others, ways) {
  const got = new Set(), status = new Set();
  for (const headers of ways) for (const [what, method, path, body, more] of tries(node, others)) { const r = await ask(port, method, path, { ...headers, ...more }, body); status.add(r.status); if (r.status < 400 || r.status === 101) got.add(what); }
  return { got: [...got].join(", ") || "nothing", status: [...status].sort().join(" ") };
}

/** The port that a node listens at which an app on a simulator, or on this project's emulator, carries. */
function carried(on, node) {
  if (on === "ios") {
    const app = run("ps", "-axo", "pid=,command=").split("\n").filter((line) => line.includes("/Hartwell.app/Hartwell")).map((line) => line.trim().split(" ")[0]).find((pid) => run("lsof", "-nP", "-p", pid, "-Fn").includes(`/edge/${node}.sqlite`));
    assert.ok(app, `no app carries the node ${node}`);
    return { port: /^n127\.0\.0\.1:(\d+)$/m.exec(run("lsof", "-nP", "-a", "-p", app, "-iTCP", "-sTCP:LISTEN", "-Fn"))?.[1], done() {} };
  }
  // Of several phones, the one where the app that runs has this node's file open.
  const phones = run("adb", "devices").split("\n").map((line) => line.split("\t")).filter(([, is]) => is === "device").map(([name]) => name).filter((name) => run("adb", "-s", name, "emu", "avd", "name").startsWith("appd-phone"));
  assert.ok(phones.length, "the emulator appd-phone does not run");
  const phone = phones.find((name) => run("adb", "-s", name, "shell", `run-as dev.appd.hartwell ls -l /proc/$(pidof dev.appd.hartwell)/fd`).includes(`/edge/${node}.sqlite`));
  assert.ok(phone, `no app on ${phones.join(" or ")} carries the node ${node}`);
  const adb = (...args) => run("adb", "-s", phone, ...args), uid = /uid:(\d+)/.exec(adb("shell", "pm", "list", "packages", "-U", "dev.appd.hartwell"))?.[1];
  // Of what listens on the phone's own loopback address, what is this app's.
  const at = adb("shell", "cat", "/proc/net/tcp").split("\n").map((line) => line.trim().split(/\s+/)).find((f) => f[3] === "0A" && f[1]?.startsWith("0100007F:") && f[7] === uid)?.[1];
  assert.ok(at, `nothing of the app (${uid}) listens`);
  // From a program on the phone: what adb runs there connects.
  const port = adb("forward", "tcp:0", `tcp:${parseInt(at.split(":")[1], 16)}`).trim();
  return { port, done: () => adb("forward", "--remove", `tcp:${port}`) };
}

if (who === "app") {
  const [on, node] = rest, { port, done } = carried(on, node);
  try {
    assert.ok(port, "it listens nowhere");
    const others = [["used the application", "GET", `/@${node}/${node.split(/-(?:127|localhost)-/)[0]}/ecommerce/shop`], ["heard who it is", "GET", `/_mesh/${node}`], ["heard that it is there", "GET", "/_health"]];
    console.log(JSON.stringify(await all(port, node, others, [{}, { "x-appd-word": "" }, { "x-appd-word": "a guess" }, { origin: `http://127.0.0.1:${port}` }])));
  } finally { done(); }
} else {
  assert.equal(who, "page");
  const [app] = rest, node = `${app}-node`, { port } = new URL(EDGE), from = (host, origin, site) => ({ host, "content-type": "text/plain", "sec-fetch-mode": "no-cors", ...(origin ? { origin } : {}), "sec-fetch-site": site });
  assert.equal((await ask(port, "PUT", `/_edge/nodes/${node}`, {}, JSON.stringify({ origin: DEFAULT_URL, app }))).status, 200);
  const upgrade = { connection: "Upgrade", upgrade: "websocket", "sec-websocket-version": "13", "sec-websocket-key": "dGhlIHNhbXBsZSBub25jZQ==", "sec-fetch-mode": "websocket" };
  const others = [["changed something", "POST", `/@${node}/${app}/main/greedy/count`, '{"million":1}'], ["listened", "GET", `/@${node}/${app}/main/_watch`, undefined, upgrade]];
  // Both are there for whoever is at the machine, and for the pages of this very address.
  for (const headers of [{}, from(`127.0.0.1:${port}`, `http://127.0.0.1:${port}`, "same-origin")]) for (const [what, method, path, body, more] of others) assert.ok([200, 101].includes((await ask(port, method, path, { ...headers, ...more }, body)).status), `nobody ${what}`);
  const theirs = await all(port, node, others, [
    from(`127.0.0.1:${port}`, "https://elsewhere.example", "cross-site"), from(`127.0.0.1:${port}`, null, "cross-site"), from(`127.0.0.1:${port}`, "null", "cross-site"),
    // Another program's page on the same machine is one of another address as well.
    from(`127.0.0.1:${port}`, "http://127.0.0.1:3000", "same-site"),
  ]);
  const { got: led } = await all(port, node, [], [from(`elsewhere.example:${port}`, `http://elsewhere.example:${port}`, "same-origin")]);
  const { link } = JSON.parse((await ask(port, "GET", `/_edge/nodes/${node}`)).text);
  console.log(JSON.stringify({ ...theirs, led, link, started: (await ask(port, "GET", `/_edge/nodes/${node}-mine`)).status !== 404 }));
}
