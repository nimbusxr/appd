#!/usr/bin/env node
// Where a cloud still has a word written, in whatever file: in which region's bucket, with which follower, on which
// process's disk. It is about the cloud of its own that an application has (own.mjs).
//
//   node acceptance/cloud/holds.mjs <app> <word>... [--until everywhere|nowhere]
//
// It prints the places of each word. With --until it looks again and again, for two minutes at most: until each word was
// found in every kind of place, and says where all it was; or until none of them is anywhere.
import { parseArgs } from "node:util";
import { constants, inflateRawSync } from "node:zlib";
import { cloudOf, compose, nap } from "./meanwhile.mjs";

const { values: flags, positionals: [app, ...words] } = parseArgs({ allowPositionals: true, options: { until: { type: "string" } } });
const REGIONS = { east: 11, west: 21 }, DISKS = ["appd-east-a", "appd-east-b", "follower-east", "follower-west", "follower-hub"];

/** The words that are somewhere in these bytes: as they are, or zipped, as a bucket's files are, and in a follower's log each
 *  part that it was given. */
function written(bytes) {
  const left = new Set(words), look = (all) => { for (const word of left) if (all.includes(word)) left.delete(word); };
  look(bytes);
  // Each from after its head to its own end. (Unzipped as a whole file it would fail over what comes after it.)
  for (let at = -1; left.size && (at = bytes.indexOf("1f8b0800", at + 1, "hex")) !== -1; ) {
    try { look(inflateRawSync(bytes.subarray(at + 10), { finishFlush: constants.Z_SYNC_FLUSH })); } catch { /* four bytes like any others */ }
  }
  return words.filter((word) => !left.has(word));
}
/** All the files of a region's bucket, one after the other. They are asked for sixteen at a time: there are hundreds, and
 *  what listens there turns away who comes when too many come at once. */
async function bucket(region) {
  const at = `http://127.0.0.1:${process.env.CLOUD}${REGIONS[region]}/appd-${region}`, files = [], all = [];
  // (One that was deleted since it was listed is not there.)
  const read = async (url) => { const r = await fetch(url); if (!r.ok && r.status !== 404) throw new Error(`${url}: HTTP ${r.status}`); return Buffer.from(r.ok ? await r.arrayBuffer() : ""); };
  for (let next = ""; next !== null; ) {
    const page = String(await read(`${at}?list-type=2${next && `&continuation-token=${encodeURIComponent(next)}`}`));
    files.push(...[...page.matchAll(/<Key>([^<]+)</g)].map((m) => m[1]));
    next = /<NextContinuationToken>([^<]+)</.exec(page)?.[1] ?? null;
  }
  await Promise.all(Array.from({ length: 16 }, async () => { while (files.length) all.push(await read(`${at}/${files.pop()}`)); }));
  return Buffer.concat(all);
}
// (What is there changes while it is read, and tar says so.)
const disk = async (service) => Buffer.from(await compose("exec", "-T", service, "sh", "-c", "tar -cf - -C /state . 2>/dev/null | base64 -w 0"), "base64");

await cloudOf(app);
const been = Object.fromEntries(words.map((word) => [word, new Set()])), end = Date.now() + 120_000;
for (;; await nap(500)) {
  const now = Object.fromEntries(words.map((word) => [word, []]));
  await Promise.all([...Object.keys(REGIONS).map(async (region) => [`bucket ${region}`, await bucket(region)]), ...DISKS.map(async (service) => [`disk ${service}`, await disk(service)])]
    .map(async (one) => { const [place, bytes] = await one; for (const word of written(bytes)) { now[word].push(place); been[word].add(place); } }));
  const everywhere = Object.values(been).every((places) => [...Object.keys(REGIONS).map((r) => `bucket ${r}`), "disk appd", "disk follower"].every((kind) => [...places].some((place) => place.startsWith(kind))));
  const done = { everywhere, nowhere: Object.values(now).every((places) => !places.length) }[flags.until] ?? true;
  if (done || Date.now() > end) { console.log(JSON.stringify(Object.fromEntries(words.map((word) => [word, (flags.until === "everywhere" ? [...been[word]] : now[word]).sort()])), null, 2)); break; }
}
