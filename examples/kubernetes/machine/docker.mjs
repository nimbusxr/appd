// Docker, over the socket of its Engine API (https://docs.docker.com/reference/api/engine/): what a machine asks it.
import { existsSync } from "node:fs";
import { request } from "node:http";
import { homedir } from "node:os";
import { join } from "node:path";

const VERSION = "/v1.44";
const socketPath = process.env.DOCKER_HOST?.replace(/^unix:\/\//, "") ?? ["/var/run/docker.sock", join(homedir(), ".docker/run/docker.sock")].find(existsSync);

const call = (method, path, body) => new Promise((on, no) => {
  const asked = request({ socketPath, method, path: VERSION + path, headers: body ? { "content-type": "application/json" } : {} }, on);
  asked.on("error", no);
  asked.end(body && JSON.stringify(body));
});
const textOf = async (answer) => { let text = ""; for await (const some of answer.setEncoding("utf8")) text += some; return text; };
async function answered(method, path, body) {
  const answer = await call(method, path, body);
  if (answer.statusCode < 400) return answer;
  const text = await textOf(answer);
  throw Object.assign(new Error((/^\{/.test(text) && JSON.parse(text).message) || text || `Docker says ${answer.statusCode}`), { status: answer.statusCode });
}
/** What Docker says to it, read. A refusal is an error with Docker's words and its `status`. */
export async function docker(method, path, body) {
  const text = await textOf(await answered(method, path, body));
  return /^\s*[[{]/.test(text) ? JSON.parse(text) : text;
}
/** The same, where it is all right that there is none (any more). */
export const maybe = (...asked) => docker(...asked).catch((e) => { if (e.status === 404 || e.status === 409 || e.status === 304) return null; throw e; });
const query = (all) => new URLSearchParams(Object.entries(all).map(([name, is]) => [name, typeof is === "object" ? JSON.stringify(is) : String(is)]));
const having = (labels) => Object.entries(labels).map((one) => one.join("="));

/** The containers with these labels, running or not. */
export const containers = (labels) => docker("GET", `/containers/json?${query({ all: 1, filters: { label: having(labels) } })}`);

/** What happens to them from now on, one after the other: `{ Action: "die", Actor: { ID, Attributes } }`. */
export async function* happens(labels) {
  let left = "";
  for await (const some of (await answered("GET", `/events?${query({ filters: { type: ["container"], label: having(labels) } })}`)).setEncoding("utf8")) {
    const lines = (left + some).split("\n");
    left = lines.pop();
    for (const line of lines) if (line.trim()) yield JSON.parse(line);
  }
}

/** What a container writes comes in pieces: a byte for which of its two outputs, three of nothing, four for the length, the text. */
async function* pieces(answer) {
  let left = Buffer.alloc(0);
  for await (const some of answer) {
    left = Buffer.concat([left, some]);
    for (let end; left.length >= 8 && left.length >= (end = 8 + left.readUInt32BE(4)); left = left.subarray(end)) yield left.toString("utf8", 8, end);
  }
}

/** The lines a container writes, from `since` on (which was the time of one of them), and those to come: `[at, text]`. */
export async function* lines(id, since, most) {
  const from = since ? { tail: "all", since: Math.floor(Date.parse(since) / 1000) } : { tail: most };
  for await (const piece of pieces(await answered("GET", `/containers/${id}/logs?${query({ follow: 1, stdout: 1, stderr: 1, timestamps: 1, ...from })}`))) {
    const space = piece.indexOf(" "), at = piece.slice(0, space);
    if (!since || at > since) yield [at, piece.slice(space + 1).replace(/\r?\n$/, "")];
  }
}

/** Runs something in a container: how it ended, and what it wrote. */
export async function run(id, command) {
  const { Id } = await docker("POST", `/containers/${id}/exec`, { Cmd: command, AttachStdout: true, AttachStderr: true });
  let wrote = "";
  for await (const piece of pieces(await answered("POST", `/exec/${Id}/start`, { Detach: false, Tty: false }))) wrote += piece;
  return { exit: (await docker("GET", `/exec/${Id}/json`)).ExitCode, wrote: wrote.trim() };
}

/** The network that all of the machines on this Docker share: a pod reaches any other at its address, whichever machine it is on.
 *  (Whoever is the last to leave takes it away: it is seen to before each container.) */
export const NETWORK = "appd-kubernetes";
export async function network() {
  if (await maybe("GET", `/networks/${NETWORK}`)) return;
  await docker("POST", "/networks/create", { Name: NETWORK, CheckDuplicate: true, Labels: { "appd.example": "kubernetes" }, IPAM: { Config: [{ Subnet: "10.217.0.0/16" }] } }).catch((e) => { if (e.status !== 409) throw e; });
}
