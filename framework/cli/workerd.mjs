#!/usr/bin/env node
// workerd with followers (ADR 56), for the image's Linux containers: the version this project uses,
// from its source, with our change to it (framework/relay/workerd/). It is built in a container, where Bazel
// brings what it needs; source and results stay in a volume, so only what changed is built again.
// The first time takes about twenty minutes, most of it V8.
//
//   node framework/cli/workerd.mjs build            .data/workerd/workerd
//   node framework/cli/workerd.mjs test [seeds]     workerd's own tests of its cluster, and ours: every call to
//                                           the bucket and the followers fails now and then, nodes
//                                           crash and are signed out, a follower loses its disk, a node has
//                                           two threads
//                                           (more seeds: longer; a thousand take about half a minute)
//   node framework/cli/workerd.mjs named            what a build is called by what it is made of: 1.20261223.1-0123456789ab
//   node framework/cli/workerd.mjs take <image>     .data/workerd/workerd, out of an image that has one of that name: what
//                                           workerd.yml built is not built again for a release
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { availableParallelism } from "node:os";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dirname, "../..");
const OURS = join(ROOT, "framework/relay/workerd"), OUT = join(ROOT, ".data", "workerd"), VOLUME = "appd-workerd-build", IMAGE = "appd-workerd-builder";
const CLUSTER = "src/workerd/server/cluster", CONFIG = "--config=release_linux-without-pgo";
/** (Each takes about two gigabytes at its worst.) */
const JOBS = Math.min(12, availableParallelism());
const version = () => JSON.parse(readFileSync(join(ROOT, "node_modules/workerd/package.json"), "utf8")).version;
const files = { "followers.patch": join(OURS, "followers.patch"), "followers.rs": join(OURS, "followers.rs"), "follower-rules.rs": join(ROOT, "framework/relay/src/rules.rs"), "follower-copy.rs": join(ROOT, "framework/relay/src/copy.rs"), "follower-gone.rs": join(ROOT, "framework/relay/src/gone.rs") };
/** What a build is made of: the same stamp, the same program. */
const stamp = () => createHash("sha256").update([version(), ...Object.values(files).map((f) => readFileSync(f, "utf8"))].join("\0")).digest("hex");

const docker = (...args) => { const { status } = spawnSync("docker", args, { stdio: ["ignore", "inherit", "inherit"] }); if (status) throw new Error(`docker ${args[0]} failed (${status})`); };
const inBuilder = (script) => docker("run", "--rm", "-v", `${VOLUME}:/w`, "-v", `${OURS}:/ours:ro`, "-v", `${join(ROOT, "framework/relay/src")}:/relay:ro`, IMAGE, "sh", "-ec", script);

function prepare() {
  execFileSync("docker", ["build", "-q", "-t", IMAGE, OURS]);
  docker("run", "--rm", "-u", "root", "-v", `${VOLUME}:/w`, IMAGE, "chown", "node", "/w");
  // Only files that differ are touched: Bazel builds what has changed.
  inBuilder(`
    cd /w
    [ -d workerd/.git ] || git clone -q --depth 1 --branch v${version()} https://github.com/cloudflare/workerd workerd
    cd workerd
    git rev-parse -q --verify v${version()} >/dev/null || git fetch -q --depth 1 origin tag v${version()}
    rm -rf /w/next && git worktree prune && git worktree add -q --detach /w/next v${version()}
    cd /w/next && git apply /ours/followers.patch
    cp /ours/followers.rs ${CLUSTER}/followers.rs && for f in rules copy gone; do cp /relay/$f.rs ${CLUSTER}/follower-$f.rs; done
    cd /w/workerd && git diff --quiet HEAD v${version()} || git checkout -qf v${version()}
    for f in $(cd /w/next && git ls-files -mo --exclude-standard) $(git ls-files -mo --exclude-standard); do
      if [ -f /w/next/$f ]; then cmp -s /w/next/$f $f || cp /w/next/$f $f; else rm -f $f; fi
    done
    git worktree remove --force /w/next`);
}

/** The program, out of a container that nobody starts. Docker writes it as whoever asks: on Linux, who is in a container may not write into a folder of theirs. */
function out(path, ...holding) {
  const holder = execFileSync("docker", ["create", ...holding, "none"], { encoding: "utf8" }).trim();
  mkdirSync(OUT, { recursive: true });
  try { docker("cp", `${holder}:${path}`, join(OUT, "workerd")); } finally { docker("rm", holder); }
  writeFileSync(join(OUT, "stamp"), stamp());
}

/** The program, built if what it is made of has changed. */
export function workerd() {
  const built = join(OUT, "workerd"), was = join(OUT, "stamp");
  if (existsSync(built) && existsSync(was) && readFileSync(was, "utf8") === stamp()) return built;
  console.error(`[workerd] building ${version()} with followers (the first time takes about twenty minutes)`);
  prepare();
  inBuilder(`bazelisk --output_user_root=/w/bazel build ${CONFIG} --jobs=${JOBS} --color=no --curses=no --show_progress_rate_limit=60 --noshow_progress //src/workerd/server:workerd
    cp -fL bazel-bin/src/workerd/server/workerd /w/workerd.new && chmod 755 /w/workerd.new && mv /w/workerd.new /w/built`);
  out("/w/built", "-v", `${VOLUME}:/w`, IMAGE);
  return built;
}

/** Another machine built it, from the same. */
function take(from) {
  const name = `${version()}-${stamp().slice(0, 12)}`;
  if (!from.endsWith(`:${name}`)) throw new Error(`${from} is another than ${name}, which this checkout is made with`);
  out("/workerd", from);
}

const [command, seeds = "200"] = process.argv[1] === import.meta.filename ? process.argv.slice(2) : [];
if (command === "build") console.log(workerd());
else if (command === "named") console.log(`${version()}-${stamp().slice(0, 12)}`);
else if (command === "take") take(seeds);
else if (command === "test") {
  prepare();
  // Every test there is, once, with the first seeds. The others in parts that run beside each other: a seed knows of no other.
  const all = Number(seeds), first = Math.min(all, 50), parts = Math.min(5, all - first), from = (part) => first + Math.floor(((all - first) * part) / parts);
  inBuilder(`bazelisk --output_user_root=/w/bazel test ${CONFIG} --jobs=${JOBS} --color=no --curses=no --noshow_progress --test_env=DST_SEEDS=${first} --test_timeout=3000 --test_output=errors //${CLUSTER}:cluster_test`);
  if (parts) inBuilder(`cd /w/workerd; mkdir -p ${Array.from({ length: parts }, (_, i) => `/tmp/${i}`).join(" ")}
${Array.from({ length: parts }, (_, i) => `(TEST_TMPDIR=/tmp/${i} DST_SEED=${from(i)} DST_SEEDS=${from(i + 1) - from(i)} bazel-bin/${CLUSTER}/cluster_test leader::sim:: > /tmp/${i}/said 2>&1 || touch /tmp/failed) &`).join("\n")}
wait
if [ -e /tmp/failed ]; then cat /tmp/*/said; exit 1; fi
grep -h "^test result" /tmp/*/said`);
} else if (process.argv[1] === import.meta.filename) { console.error("usage: node framework/cli/workerd.mjs build | test [seeds]"); process.exit(2); }
