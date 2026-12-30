// What holds of how appd comes to somebody: from its releases on GitHub and from nowhere else, whole or not at all. The releases here
// are folders, and what they have in them is as small as can be; framework/cli/tried.sh takes a real one.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, readlinkSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { packages } from "./build.mjs";

const HERE = import.meta.dirname, SCRIPT = join(HERE, "install.sh"), all = mkdtempSync(join(tmpdir(), "appd-install-"));
after(() => rmSync(all, { recursive: true, force: true }));
const os = process.platform, arch = process.arch === "arm64" ? "arm64" : "amd64";
const written = (file, text, mode = 0o644) => { mkdirSync(join(file, ".."), { recursive: true }); writeFileSync(file, text); chmodSync(file, mode); };

/** Releases in a folder, laid out as GitHub's are: these versions, of which the last one is the latest. `spoil`: what becomes of a download after its checksum was taken. */
function releases(name, versions, spoil = () => {}) {
  const at = join(all, name);
  for (const version of versions) {
    const from = join(all, `${name}-${version}`), to = join(at, "download", `v${version}`), file = `appd_${version}_${os}_${arch}.tar.gz`;
    written(join(from, "appd"), `#!/bin/sh\necho "appd ${version}"\n`, 0o755); written(join(from, "lib", version), "");
    mkdirSync(to, { recursive: true });
    execFileSync("tar", ["-czf", join(to, file), "-C", from, "appd", "lib"]);
    writeFileSync(join(to, "checksums.txt"), `${"0".repeat(64)}  appd_${version}_plan9_mips.tar.gz\n${createHash("sha256").update(readFileSync(join(to, file))).digest("hex")}  ${file}\n`);
    spoil(join(to, file));
  }
  mkdirSync(join(at, "latest"), { recursive: true });
  execFileSync("cp", ["-R", join(at, "download", `v${versions.at(-1)}`), join(at, "latest", "download")]);
  return `file://${at}`;
}
let homes = 0;
const home = () => { const at = join(all, `home-${homes++}`); mkdirSync(at); return at; };
const install = (at, env, ...first) => { const it = spawnSync("sh", [SCRIPT], { encoding: "utf8", env: { HOME: at, PATH: [...first, "/usr/bin", "/bin", "/usr/sbin"].join(":"), APPD_PREFIX: at, ...env } }); return { ok: it.status === 0, said: it.stdout + it.stderr }; };
const runs = (at) => execFileSync(join(at, "bin/appd"), ["--version"], { encoding: "utf8" }).trim();
/** A program that a system has, which does this in its place. */
const instead = (name, text) => { const at = join(all, `instead-${homes++}`); written(join(at, name), `#!/bin/sh\n${text}\n`, 0o755); return at; };

test("the latest is installed, or the one that is asked for, and what was there before is gone", () => {
  const at = home(), from = releases("two", ["0.1.0", "0.2.0"]);
  assert.match(install(at, { APPD_RELEASES: from, APPD_VERSION: "0.1.0" }).said, /appd 0\.1\.0 is at .*bin\/appd/);
  assert.equal(runs(at), "appd 0.1.0");
  assert.ok(install(at, { APPD_RELEASES: `${from}/` }).ok);
  assert.equal(runs(at), "appd 0.2.0");
  assert.deepEqual(readdirSync(join(at, "lib")), ["appd"]);
  assert.deepEqual(readdirSync(join(at, "lib/appd/lib")), ["0.2.0"]);
  assert.equal(readlinkSync(join(at, "bin/appd")), "../lib/appd/appd");
});
test("a download that is not what its checksum says is not installed, and what was there stays", () => {
  const at = home();
  assert.ok(install(at, { APPD_RELEASES: releases("good", ["0.1.0"]) }).ok);
  const { ok, said } = install(at, { APPD_RELEASES: releases("spoiled", ["0.2.0"], (file) => writeFileSync(file, "something else")) });
  assert.ok(!ok); assert.match(said, /is not what checksums\.txt says it is: nothing was installed/);
  assert.equal(runs(at), "appd 0.1.0");
});
test("what somebody else put there is not touched", () => {
  const from = releases("one", ["0.1.0"]), at = home();
  written(join(at, "bin/appd"), "theirs");
  assert.match(install(at, { APPD_RELEASES: from }).said, /bin\/appd is there already/);
  assert.equal(readFileSync(join(at, "bin/appd"), "utf8"), "theirs");
  assert.ok(!existsSync(join(at, "lib/appd")));
});
test("where appd is not there for a system, it says so and fetches nothing", () => {
  const at = home(), none = { APPD_RELEASES: "file:///nowhere" };
  assert.match(install(at, none, instead("uname", "echo MINGW64_NT-10.0")).said, /on Windows, appd runs in WSL/);
  assert.match(install(at, none, instead("uname", 'if [ "$1" = -s ]; then echo Linux; else echo riscv64; fi')).said, /not there for riscv64/);
  assert.match(install(at, none, instead("uname", 'if [ "$1" = -s ]; then echo Linux; else echo x86_64; fi'), instead("getconf", "exit 1")).said, /needs a Linux with glibc/);
  assert.deepEqual(readdirSync(at), []);
});
test("everything is asked for at GitHub, and nowhere else", () => {
  const at = home(), log = join(all, "asked"), from = releases("github", ["0.1.0"]).slice("file://".length);
  // What stands in for curl gives what GitHub would, and writes down what it was asked for. (gh stands in for GitHub's own command, which says that it knows nothing.)
  const curl = instead("curl", `while [ $# -gt 1 ]; do [ "$1" = -o ] && out=$2; shift; done\necho "$1" >> ${log}\ncp "${from}/\${1#https://github.com/nimbusxr/appd/releases/}" "$out"`);
  assert.ok(install(at, {}, curl, instead("gh", "exit 1")).ok);
  assert.deepEqual(readFileSync(log, "utf8").trim().split("\n"), ["latest/download/checksums.txt", `download/v0.1.0/appd_0.1.0_${os}_${arch}.tar.gz`].map((it) => `https://github.com/nimbusxr/appd/releases/${it}`));
});
test("the formula says its version, and what each download has to be", () => {
  const out = join(all, "out"), files = ["darwin_arm64", "darwin_amd64", "linux_arm64", "linux_amd64"].map((on) => `appd_0.1.0_${on}.tar.gz`);
  for (const file of files) { written(join(out, file), file); written(join(out, file.replace(".tar.gz", ".spdx.json")), "{}"); }
  execFileSync(process.execPath, [join(HERE, "release.mjs"), "rest", out, "--version", "0.1.0"]);
  const formula = readFileSync(join(out, "appd.rb"), "utf8");
  assert.match(formula, /^  version "0\.1\.0"$/m);
  assert.deepEqual([...formula.matchAll(/url "(.+)"\n\s+sha256 "(.+)"/g)].map(([, url, sum]) => [url, sum]), files.map((file) => [`https://github.com/nimbusxr/appd/releases/download/v0.1.0/${file}`, createHash("sha256").update(file).digest("hex")]));
});
test("neither the script nor the program nor the formula names another place", () => {
  // (Nothing is fetched from these either but the first. The rest are read by a person: where a tool is to be had, or a license.)
  const known = [/^https:\/\/github\.com\/(nimbusxr\/appd|cloudflare\/workerd)\b/, /^https?:\/\/(127\.0\.0\.1|localhost)\b/, /^https?:\/\/[{$]/, /^https:\/\/(www\.npmjs\.com\/package\/|rustup\.rs$|go\.dev\/dl$|gradle\.org\/install$)/];
  const files = ["install.sh", "release.mjs", "build.rs", ...readdirSync(join(HERE, "src")).filter((file) => !/_tests\.rs$/.test(file)).map((file) => `src/${file}`)];
  const strange = files.flatMap((file) => readFileSync(join(HERE, file), "utf8").split("#[cfg(test)]\nmod tests")[0].split("\n").flatMap((line, i) => [...line.matchAll(/https?:\/\/[^\s"'`)<>]+|nimbusxr\.us/g)].map(([it]) => it).filter((it) => !known.some((one) => one.test(it))).map((it) => `${file}:${i + 1} ${it}`)));
  assert.deepEqual(strange, []);
});

test("what is published was made out of nothing that is in a cache: a run of other code on main could have put it there", () => {
  for (const name of ["release", "publish", "workerd"]) {
    const jobs = readFileSync(join(HERE, `../../.github/workflows/${name}.yml`), "utf8").split("\njobs:")[1];
    assert.doesNotMatch(jobs, /uses: actions\/cache|uses: \.\/\.github\/actions\/(built|browser)\b|^\s+cache: (?!false\b)/m, name);
    assert.equal(jobs.match(/uses: jdx\/mise-action/g)?.length, jobs.match(/^\s+cache: false\b/gm)?.length, name);
  }
});

test("what draws in React draws from where a release has it, and not in this checkout only", () => {
  const at = join(all, "drawn"), modules = join(at, "lib/node_modules"), web = join(at, "web"), root = join(HERE, "../..");
  mkdirSync(modules, { recursive: true });
  packages(modules);
  written(join(web, "app.ts"), `import { Squares, start } from "@nimbusxr/appd-react";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
console.log(renderToStaticMarkup(createElement(Squares, { rows: ["10", "01"], name: "A code" })), typeof start);
`);
  execFileSync(join(root, "node_modules/.bin/esbuild"), ["app.ts", "--bundle", "--platform=node", "--outfile=app.cjs", "--log-level=warning", "--banner:js=globalThis.matchMedia = () => ({ matches: false, addEventListener() {} });"], { cwd: web, env: { ...process.env, NODE_PATH: modules } });
  assert.match(execFileSync(process.execPath, ["app.cjs"], { cwd: web, encoding: "utf8" }), /^<svg .*A code.* function$/m);
  assert.doesNotMatch(readFileSync(join(web, "app.cjs"), "utf8"), /\bReact\.createElement\(/);
});
