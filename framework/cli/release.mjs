#!/usr/bin/env node
// Makes the files that a release of appd consists of. release.yml does it with this, and so does whoever wants to try one.
//
//   node framework/cli/release.mjs archive <folder> --version 0.1.0   the download for this machine, and the list of what is in it
//   node framework/cli/release.mjs rest <folder> --version 0.1.0      what goes beside the downloads that are in a folder: the formula for
//                                                                     Homebrew, install.sh, and the checksums of everything
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { ROOT, buildCarried, buildProgram, lay } from "./build.mjs";

const RELEASES = "https://github.com/nimbusxr/appd/releases";
const { values: { version }, positionals: [what, folder] } = parseArgs({ allowPositionals: true, options: { version: { type: "string" } } });
if (!["archive", "rest"].includes(what) || !folder || !/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(version ?? "")) { console.error("usage: node framework/cli/release.mjs archive|rest <folder> --version 0.1.0"); process.exit(2); }
const out = resolve(folder), json = (file) => JSON.parse(readFileSync(file, "utf8"));
mkdirSync(out, { recursive: true });

/** The crates that these are made of, with what they are made of themselves. (Not what only builds or tests them.) */
function crates(names, ...how) {
  const { packages, resolve: { nodes } } = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", ...how], { cwd: ROOT, stdio: ["ignore", "pipe", "inherit"], maxBuffer: 1 << 28 }));
  const by = new Map(packages.map((it) => [it.id, it])), needs = new Map(nodes.map((it) => [it.id, it.deps.filter((d) => d.dep_kinds.some((of) => of.kind === null)).map((d) => d.pkg)])), all = new Set();
  const take = (id) => { if (all.has(id) || by.get(id).targets.some((it) => it.kind.includes("proc-macro"))) return; all.add(id); needs.get(id).forEach(take); };
  packages.filter((it) => !it.source && names(it)).forEach((it) => take(it.id));
  return [...all].map((id) => by.get(id)).filter((it) => it.source).map((it) => ({ name: it.name, version: it.version, license: it.license?.replaceAll("/", " OR "), from: it.repository, purl: `pkg:cargo/${it.name}@${it.version}`, dir: dirname(it.manifest_path) }));
}
/** All that others made and the download has in it. */
function theirs() {
  const host = /^host: (.+)$/m.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }))[1], carried = ["appd-core", "appd-edge", "appd-wasi-adapter"], defaults = join(ROOT, "framework/defaults");
  const packages = ["workerd", "esbuild", "react", "react-dom", "scheduler"].map((name) => { const dir = join(ROOT, "node_modules", name), it = json(join(dir, "package.json")); return { name, version: it.version, license: it.license, from: `https://www.npmjs.com/package/${name}`, purl: `pkg:npm/${name}@${it.version}`, dir }; });
  const all = [...packages, ...crates((it) => it.name === "appd-cli", "--filter-platform", host), ...crates((it) => carried.includes(it.name) || it.manifest_path.startsWith(defaults), "--no-default-features", "--filter-platform", "wasm32-unknown-unknown")];
  return [...new Map(all.map((it) => [it.purl, it])).values()].sort((a, b) => (a.name < b.name ? -1 : 1));
}
/** Their licenses, as they ask for: each text once, below the names of those it is of. */
function licenses(all) {
  const texts = new Map();
  for (const it of all) for (const file of readdirSync(it.dir).filter((name) => /^(licen[sc]e|copying|copyright|notice|unlicense)/i.test(name)).sort()) {
    const text = readFileSync(join(it.dir, file), "utf8").replaceAll("\r\n", "\n").trim();
    texts.set(text, [...(texts.get(text) ?? []), `${it.name} ${it.version}`]);
  }
  return [`What others made and this download has in it, each under its own license. appd itself is under the Apache License, Version 2.0 (LICENSE).`,
    all.map((it) => `${it.name} ${it.version}: ${it.license}, ${it.from}`).join("\n"), "workerd is made of the works of others itself, V8 among them: https://github.com/cloudflare/workerd says which.",
    ...[...texts].map(([text, of]) => `${"-".repeat(80)}\n${of.join(", ")}\n\n${text}`)].join("\n\n") + "\n";
}
/** The same as a list for programs (SPDX). */
const listed = (all, file, at) => ({
  spdxVersion: "SPDX-2.3", dataLicense: "CC0-1.0", SPDXID: "SPDXRef-DOCUMENT", name: file, documentNamespace: `${RELEASES}/download/v${version}/${file}`, creationInfo: { created: at.toISOString().replace(/\.\d+/, ""), creators: ["Organization: NimbusXR", "Tool: appd-release"] },
  packages: [{ name: "appd", version, license: "Apache-2.0", purl: `pkg:github/nimbusxr/appd@v${version}` }, ...all].map((it, i) => ({ SPDXID: `SPDXRef-${i}`, name: it.name, versionInfo: it.version, downloadLocation: "NOASSERTION", filesAnalyzed: false, licenseConcluded: "NOASSERTION", licenseDeclared: it.license ?? "NOASSERTION", copyrightText: "NOASSERTION", externalRefs: [{ referenceCategory: "PACKAGE-MANAGER", referenceType: "purl", referenceLocator: it.purl }] })),
  relationships: [{ spdxElementId: "SPDXRef-DOCUMENT", relationshipType: "DESCRIBES", relatedSpdxElement: "SPDXRef-0" }, ...all.map((_, i) => ({ spdxElementId: "SPDXRef-0", relationshipType: "CONTAINS", relatedSpdxElement: `SPDXRef-${i + 1}` }))],
});

async function archive() {
  const name = `appd_${version}_${process.platform}_${{ arm64: "arm64", x64: "amd64" }[process.arch]}`, laid = join(ROOT, ".data", "release", name), all = theirs();
  // (What it carries is the same for every machine, and may have been made on another.)
  if (!process.env.APPD_CARRIED) await buildCarried();
  process.env.APPD_VERSION = version;
  await buildProgram(); await lay(laid);
  writeFileSync(join(laid, "THIRD_PARTY_LICENSES.txt"), licenses(all));
  // Signed as Apple asks for it before it looks at anything: with the hardened runtime, under which workerd says that it writes code while it runs. (The keychain has the
  // identity; without one each stays as whoever built it left it.)
  if (process.platform === "darwin" && process.env.APPD_SIGN_IDENTITY) for (const [file, ...how] of [["appd"], ["lib/bin/esbuild"], ["lib/workerd", "--entitlements", join(import.meta.dirname, "workerd.entitlements")]]) execFileSync("codesign", ["--force", "--timestamp", "--options", "runtime", ...how, "--sign", process.env.APPD_SIGN_IDENTITY, join(laid, file)], { stdio: "inherit" });
  // Everything is nobody's, and as old as what it was made from: so that two downloads differ only where what is in them does.
  const at = new Date(Number(execFileSync("git", ["log", "-1", "--format=%ct"], { cwd: ROOT, encoding: "utf8" })) * 1000), files = readdirSync(laid, { recursive: true, withFileTypes: true }).filter((it) => it.isFile()).map((it) => join(it.parentPath, it.name).slice(laid.length + 1)).sort();
  for (const file of files) utimesSync(join(laid, file), at, at);
  const nobody = process.platform === "darwin" ? ["--uid", "0", "--gid", "0", "--uname", "root", "--gname", "root", "--no-xattrs", "--no-mac-metadata"] : ["--owner=root:0", "--group=root:0"];
  const tar = execFileSync("tar", ["-cf", "-", ...nobody, "-C", laid, "-T", "-"], { input: files.join("\n") + "\n", maxBuffer: 1 << 30, stdio: ["pipe", "pipe", "inherit"], env: { ...process.env, COPYFILE_DISABLE: "1" } });
  writeFileSync(join(out, `${name}.tar.gz`), execFileSync("gzip", ["-9", "-n"], { input: tar, maxBuffer: 1 << 30 }));
  writeFileSync(join(out, `${name}.spdx.json`), JSON.stringify(listed(all, `${name}.spdx.json`, at), null, 1) + "\n");
  rmSync(laid, { recursive: true });
  console.log(join(out, `${name}.tar.gz`));
}

const sum = (file) => createHash("sha256").update(readFileSync(join(out, file))).digest("hex");
/** How Homebrew installs it (nimbusxr/homebrew-tap). A formula, and no cask: what a cask brings a Mac runs only where Apple has seen it.
 *  It says its version: what Homebrew takes from the name of a download is its "64", wherever that is not at GitHub. */
function formula(downloads) {
  const [mac, linux] = [["darwin", "macos"], ["linux", "linux"]].map(([os, on]) => {
    const each = [["arm64", "arm"], ["amd64", "intel"]].map(([arch, called]) => [called, `appd_${version}_${os}_${arch}.tar.gz`]).filter(([, file]) => downloads.includes(file));
    return each.length ? `\n  on_${on} do\n${each.map(([called, file]) => `    on_${called} do\n      url "${RELEASES}/download/v${version}/${file}"\n      sha256 "${sum(file)}"\n    end\n`).join("")}  end\n` : "";
  });
  return `# Written by the release of appd ${version}: change framework/cli/release.mjs there.
class Appd < Formula
  desc "Framework for applications made of components, on workerd"
  homepage "https://github.com/nimbusxr/appd"
  version "${version}"
  license "Apache-2.0"
${mac}${linux}
  def install
    libexec.install Dir["*"]
    bin.install_symlink libexec/"appd"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/appd --version")
  end
end
`;
}
function rest() {
  const downloads = readdirSync(out).filter((file) => file.startsWith(`appd_${version}_`) && file.endsWith(".tar.gz")).sort();
  if (!downloads.length) throw new Error(`there is no download of ${version} in ${out}`);
  copyFileSync(join(import.meta.dirname, "install.sh"), join(out, "install.sh"));
  writeFileSync(join(out, "appd.rb"), formula(downloads));
  const all = [...downloads, ...downloads.map((file) => file.replace(".tar.gz", ".spdx.json")), "install.sh"];
  writeFileSync(join(out, "checksums.txt"), all.map((file) => `${sum(file)}  ${basename(file)}\n`).join(""));
}
await { archive, rest }[what]();
