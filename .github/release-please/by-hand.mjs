// SPDX-License-Identifier: Apache-2.0
// Whether this version of appd may be released by hand, which is what release.yml does when somebody runs it with one:
//
//   REF=refs/heads/main node by-hand.mjs 0.1.0   # ends with 0, or says why it may not
//
// It has to come next after the last release, which .release-please-manifest.json says, or be a pre-release of that one
// (0.1.0-rc.1). So nobody skips one by a slip of the finger, and none is released twice.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** What may come next: after 0.1.0 that is 0.1.1, or 0.2.0 where something breaks. (1.0.0 is a decision, which the config has to say.) */
export function next(released, first) {
  if (!released) return [first];
  const [major, minor, patch] = released.split(".").map(Number);
  return [`${major}.${minor}.${patch + 1}`, `${major}.${minor + 1}.0`, ...(major ? [`${major + 1}.0.0`] : [])];
}

/** Why not, in a sentence, or null. `released`: what the manifest says, `first`: what the config says the first one is, `tags`: those there are. */
export function refusal(version, { ref, released, first, tags }) {
  if (ref !== "refs/heads/main") return `A release is made from main, and this run is on ${ref}.`;
  const [, whole] = /^((?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*))(?:-(?:alpha|beta|rc)\.[1-9]\d*)?$/.exec(version) ?? [];
  if (!whole) return `"${version}" is no version that can be released: write one like 0.1.0, or 0.1.0-rc.1 for a pre-release of it.`;
  const may = next(released, first), out = may.find((it) => tags.includes(`v${it}`));
  if (out) return `v${out} is released already, and .release-please-manifest.json on main does not say so: it needs { ".": "${out}" } before the next one.`;
  if (!may.includes(whole)) return `${version} does not come next: ${released ? `the last release is ${released}` : "there is no release yet"}, so it has to be ${may.join(" or ")}, or a pre-release of ${may.length > 1 ? "one of them" : "it"}.`;
  if (tags.includes(`v${version}`)) return `v${version} is there already. A version is released once: take the next pre-release.`;
  return null;
}

if (process.argv[1] === import.meta.filename) {
  const root = join(import.meta.dirname, "../.."), json = (file) => JSON.parse(readFileSync(join(root, file), "utf8"));
  const tags = execFileSync("git", ["ls-remote", "--tags", "--refs", "origin"], { cwd: root, encoding: "utf8" }).split("\n").filter(Boolean).map((line) => line.split("refs/tags/")[1]);
  const why = refusal(process.argv[2] ?? "", { ref: process.env.REF ?? "", released: json(".release-please-manifest.json")["."], first: json("release-please-config.json").packages["."]["initial-version"], tags });
  if (why) { console.log(`::error::${why}`); process.exit(1); }
  console.log(`${process.argv[2]} may be released.`);
}
