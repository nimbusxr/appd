#!/usr/bin/env node
// Who the scenarios ask the origin through: an operator. What they ask of its management API
// (`/_admin/...`) is signed here with this machine's key, as the `appd` command signs what it asks,
// and goes to the API's own port. Everything else goes on to where the applications are, as it is.
//
//   node operator.mjs [--port 8785] [--to http://127.0.0.1:8787] [--host 127.0.0.1] [--through <host>]
//
// `--through`: where that origin is found from here, which in a container (compose.yaml) is not where it says it is.
//
// It lets whoever reaches it manage that origin, so it is for this machine and these scenarios. What
// happens to those who are nobody is shown without it (features/appd/management).
import { request, createServer } from "node:http";
import { parseArgs } from "node:util";
import { managementHeaders, managementOf, myKey } from "./host.mjs";

const { values: flags } = parseArgs({ options: { port: { type: "string", default: "8785" }, to: { type: "string", default: "http://127.0.0.1:8787" }, host: { type: "string", default: "127.0.0.1" }, through: { type: "string" } } });
const manages = managementOf(flags.to);

/** Passes a request on, and its answer back, as they come. `body`: what was read of it already. */
function pass(req, res, to, headers, body) {
  const { hostname, port } = new URL(to);
  const on = request({ hostname: flags.through ?? hostname, port, method: req.method, path: req.url, headers }, (said) => { res.writeHead(said.statusCode, said.rawHeaders); said.pipe(res); said.on("error", () => res.destroy()); });
  // Where nobody answers, nobody answers here. (Unless whoever asked had gone first, the log says why.)
  on.on("error", (error) => { if (!res.destroyed) console.error(`[operator] ${new Date().toISOString()} ${req.method} ${req.url}: ${error.message}${on.reusedSocket ? ", on a connection that was there" : ""}`); res.destroy(); });
  res.on("close", () => on.destroy());
  if (body === undefined) req.pipe(on); else on.end(body);
}

// (A connection nobody uses stays longer than axx keeps one, which is 90 seconds. Closed by this side first, it could be in the moment
// in which axx asks for the next thing on it, and that would be lost.)
createServer({ keepAliveTimeout: 120_000 }, async (req, res) => {
  // Whether this is there, whatever the origin is and whether it is there yet.
  if (req.url === "/_operator") return res.end("ok");
  // appd says where it is by the address it was asked at: that is the applications' own.
  if (!/^\/_admin(\/|\?|$)/.test(req.url)) return pass(req, res, flags.to, { ...req.headers, host: new URL(flags.to).host });
  const parts = [];
  for await (const part of req) parts.push(part);
  const body = parts.length ? Buffer.concat(parts) : undefined, { host, "transfer-encoding": _, ...headers } = req.headers;
  pass(req, res, manages, { ...headers, ...(body ? { "content-length": body.length } : {}), ...managementHeaders(myKey(), req.method, manages + req.url, body), host: new URL(manages).host }, body);
}).listen(Number(flags.port), flags.host, () => console.error(`[operator] ${flags.to} on http://127.0.0.1:${flags.port}`));
