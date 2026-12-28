// Asking Docker for something. It lets only so many wait at its door, and turns others away before they have
// asked anything. So each program here asks a few things at a time, and one that was turned away asks again.
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile), AT_ONCE = 4, waiting = [];
const turnedAway = /Cannot connect to the Docker daemon/;
let asking = 0;
export async function again(ask) {
  for (let tries = 0; ; tries++) {
    try { return await ask(); } catch (e) { if (tries === 20 || !turnedAway.test(e.stderr ?? e.message)) throw e; }
    await new Promise((on) => setTimeout(on, 200 + Math.random() * 300));
  }
}
export async function dockerWith(options, ...a) {
  if (asking >= AT_ONCE) await new Promise((on) => waiting.push(on)); else asking++;
  try { return (await again(() => run("docker", a, { maxBuffer: 1 << 28, ...options }))).stdout.trim(); } finally { const next = waiting.shift(); if (next) next(); else asking--; }
}
export const docker = (...a) => dockerWith({}, ...a);
