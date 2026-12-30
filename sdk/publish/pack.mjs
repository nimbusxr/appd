#!/usr/bin/env node
// Lays out what is published of `sdk/` and `starters/`, as it will be: a folder that needs nothing of this checkout.
//
//   node sdk/publish/pack.mjs <folder> --sdk 0.1.2026122801 --starters 0.1.2026122801 --react-native <node_modules> [only what is named: npm pub maven swift]
//
// `--react-native` is a node_modules with React Native in it, whose types these packages are checked against. The edge host has to be built before:
// `sh framework/edge/phone/build.sh xcframework <folder>/edge` and `… android <folder>/edge`. In the folder there is afterwards, for `sdk` and for
// `starters`, whose versions differ:
//
//   <which>/npm/*.tgz       JavaScript with its types
//   <which>/pub/<name>/     packages for pub.dev
//   <which>/maven/          a Maven repository, which nobody signed yet
//   swift/                  what goes into the repository nimbusxr/appd-swift: Swift Package Manager wants one with a Package.swift at its root, whose tags are versions
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";

const ROOT = resolve(import.meta.dirname, "../.."), SITE = "https://appd.nimbusxr.us", REPOSITORY = "https://github.com/nimbusxr/appd";
const { values, positionals: [folder, ...named] } = parseArgs({ allowPositionals: true, options: { sdk: { type: "string" }, starters: { type: "string" }, "react-native": { type: "string" } } });
const versions = { sdk: values.sdk, starters: values.starters }, whole = /^\d+\.\d+\.\d+$/;
if (!folder || !whole.test(versions.sdk ?? "") || !whole.test(versions.starters ?? "")) { console.error("usage: node sdk/publish/pack.mjs <folder> --sdk 0.1.2026122801 --starters 0.1.2026122801 --react-native <node_modules> [npm] [pub] [maven] [swift]"); process.exit(2); }
const out = resolve(folder), edge = join(out, "edge"), wanted = (what) => !named.length || named.includes(what);
const run = (command, args, more = {}) => execFileSync(command, args, { stdio: "inherit", ...more });
const read = (file) => readFileSync(file, "utf8"), json = (file) => JSON.parse(read(file)), which = (dir) => dir.split("/")[0];
const fresh = (dir) => { rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true }); return dir; };
/** With what a link in it leads to, and without what only we need. */
const copy = (from, to, not = /(?!)/) => cpSync(from, to, { recursive: true, dereference: true, filter: (path) => !not.test(path.slice(from.length)) });
const needs = (path, how) => { if (!existsSync(path)) { console.error(`pack: ${path} is not there: ${how}`); process.exit(1); } return path; };
const host = (what) => {
  const at = needs(join(edge, { ios: "AppdEdge.xcframework", android: "arm64-v8a" }[what]), `sh framework/edge/phone/build.sh ${what === "ios" ? "xcframework" : what} ${edge}`);
  if (what === "android" && readFileSync(join(at, "libappd_edge.so")).readUInt16LE(18) !== 183) { console.error(`pack: ${at} is for another processor than 64-bit ARM`); process.exit(1); }
  return at;
};

/** In the order in which they need each other. */
const NPM = ["sdk/web", "starters/web", "starters/react", "sdk/react-native", "sdk/react-native/node", "sdk/react-native/camera", "sdk/react-native/map", "sdk/react-native/scene", "starters/react-native"];
const OURS = "@nimbusxr/";

function npm() {
  const modules = needs(resolve(values["react-native"] ?? "node_modules/react-native-is-missing"), "--react-native <a node_modules with React Native in it>");
  // Each is compiled against those before it as they are published. (In this checkout, so that what they need of others is found from there.)
  const work = fresh(join(ROOT, ".data/publish")), there = join(work, "node_modules"), by = new Map(NPM.map((dir) => [json(join(ROOT, dir, "package.json")).name, dir]));
  for (const name of readdirSync(modules).filter((it) => !it.startsWith("."))) for (const one of name.startsWith("@") && name !== "@nimbusxr" ? readdirSync(join(modules, name)).map((it) => join(name, it)) : name === "@nimbusxr" ? [] : [name]) {
    mkdirSync(dirname(join(there, one)), { recursive: true }); symlinkSync(join(modules, one), join(there, one));
  }
  for (const group of ["sdk", "starters"]) fresh(join(out, group, "npm"));
  for (const dir of NPM) {
    const { private: _, version: __, exports, types, dependencies, devDependencies: ___, peerDependencies, ...said } = json(join(ROOT, dir, "package.json")), to = join(there, said.name), from = join(work, "src", said.name), native = dir.includes("react-native");
    copy(join(ROOT, dir), from, native && dir === "sdk/react-native" ? /^\/(node_modules|test|node|camera|map|scene)(\/|$)/ : /\/(node_modules|test|worker|native|build)(\/|$)|\.test\.mjs$/);
    const entries = Object.values(exports).filter((it) => /\.tsx?$/.test(it)), config = join(from, "tsconfig.publish.json");
    writeFileSync(config, JSON.stringify({
      ...(native && { extends: "@react-native/typescript-config" }),
      compilerOptions: { target: "es2022", module: "esnext", moduleResolution: "bundler", jsx: "react-jsx", lib: ["es2023", "dom", "dom.iterable"], strict: true, skipLibCheck: true, types: [], allowJs: false, noEmit: false, declaration: true, noEmitOnError: true, rewriteRelativeImportExtensions: true, rootDir: ".", outDir: join(to, "lib") },
      files: [...entries, ...["src/css.d.ts"].filter((it) => existsSync(join(from, it)))], include: [],
    }));
    run(process.execPath, [join(ROOT, "node_modules/typescript/bin/tsc"), "-p", config]);
    // (tsc writes the ending that a file has here into the types as well, where whoever uses them has another.)
    for (const file of readdirSync(join(to, "lib"), { recursive: true }).filter((it) => it.endsWith(".d.ts"))) { const at = join(to, "lib", file); writeFileSync(at, read(at).replace(/((?:from|import\()\s*["']\.{1,2}\/[^"']*)\.tsx?(?=["'])/g, "$1.js")); }
    const made = (file) => `./lib/${file.replace(/^\.\//, "").replace(/\.tsx?$/, "")}`;
    const exported = Object.fromEntries(Object.entries(exports).map(([name, at]) => [name, /\.tsx?$/.test(at) ? { types: `${made(at)}.d.ts`, default: `${made(at)}.js` } : at === "./package.json" ? at : `./lib/${at.slice(2)}`]));
    for (const at of Object.values(exports).filter((it) => it.endsWith(".css"))) copy(join(ROOT, dir, at), join(to, "lib", at));
    if (native && dir.startsWith("sdk/")) {
      // What is built in the app: Swift, Objective-C and Kotlin.
      for (const part of ["ios", "android"].filter((it) => existsSync(join(ROOT, dir, it)))) copy(join(ROOT, dir, part), join(to, part), /^\/(native|build)(\/|$)|\/build\.sh$/);
      for (const file of readdirSync(join(ROOT, dir)).filter((it) => /\.podspec$|^Package\.swift$/.test(it))) copy(join(ROOT, dir, file), join(to, file));
      if (dir.endsWith("/node")) { copy(host("ios"), join(to, "ios/native/AppdEdge.xcframework")); copy(host("android"), join(to, "android/native/arm64-v8a")); }
      // React Native makes code out of what these files say, and reads types for it: of a view it reads them once more while the app is bundled, so that file stays as it was written.
      for (const file of readdirSync(join(ROOT, dir, "src")).filter((it) => /^Native.*\.ts$|NativeComponent\.ts$/.test(it))) {
        copy(join(ROOT, dir, "src", file), join(to, "src", file));
        if (/NativeComponent\.ts$/.test(file)) writeFileSync(join(to, "lib/src", file.replace(/\.ts$/, ".js")), `export { default } from "../../src/${file}";\nexport * from "../../src/${file}";\n`);
      }
    }
    // Ours are as new as this, and the application's own things stay what it has.
    const lean = (all) => all && Object.fromEntries(Object.entries(all).map(([name, range]) => [name, name.startsWith(OURS) ? `^${versions[which(by.get(name))]}` : range]));
    writeFileSync(join(to, "README.md"), read(needs(join(ROOT, dir, "README.md"), "every package says what it is")));
    copy(join(ROOT, "LICENSE"), join(to, "LICENSE")); copy(join(ROOT, "NOTICE"), join(to, "NOTICE"));
    writeFileSync(join(to, "package.json"), `${JSON.stringify({
      ...said, version: versions[which(dir)], license: "Apache-2.0", homepage: SITE, repository: { type: "git", url: `git+${REPOSITORY}.git`, directory: dir }, bugs: `${REPOSITORY}/issues`,
      exports: exported, ...(exported["."] && { main: exported["."].default, types: exported["."].types }), sideEffects: Object.values(exported).filter((it) => /\.css$/.test(it)), files: readdirSync(to).filter((it) => it !== "package.json").sort(),
      ...(dependencies && { dependencies: lean(dependencies) }), ...(peerDependencies && { peerDependencies: lean(peerDependencies) }), publishConfig: { access: "public" },
    }, null, 2)}\n`);
    run("npm", ["pack", "--silent", "--ignore-scripts", "--pack-destination", join(out, which(dir), "npm")], { cwd: to });
  }
  rmSync(work, { recursive: true });
}

const PUB = ["sdk/dart", "sdk/dart/blocks", "sdk/dart/phone", "sdk/dart/node", "sdk/dart/camera", "sdk/dart/map", "sdk/dart/scene", "starters/flutter"];

function pub() {
  for (const group of ["sdk", "starters"]) fresh(join(out, group, "pub"));
  for (const dir of PUB) {
    const spec = read(join(ROOT, dir, "pubspec.yaml")), name = /^name: (\w+)$/m.exec(spec)[1], version = versions[which(dir)], to = join(out, which(dir), "pub", name);
    mkdirSync(to, { recursive: true });
    for (const part of ["lib", "ios", "android", "README.md"]) if (existsSync(join(ROOT, dir, part))) copy(join(ROOT, dir, part), join(to, part), /^\/(native|build|\.gradle)(\/|$)|\/build\.sh$/);
    needs(join(to, "README.md"), "every package says what it is");
    if (name === "appd_node") { copy(host("ios"), join(to, "ios/native/AppdEdge.xcframework")); copy(host("android"), join(to, "android/native/arm64-v8a")); }
    copy(join(ROOT, "LICENSE"), join(to, "LICENSE"));
    writeFileSync(join(to, "CHANGELOG.md"), `## ${version}\n\n[What changed](${REPOSITORY}/releases/tag/${which(dir)}-v${version})\n`);
    // What is beside it here is at pub.dev there, and as new as this.
    writeFileSync(join(to, "pubspec.yaml"), spec.replace(/^publish_to: none\n/m, "").replace(/^version: .*$/m, `version: ${version}\nhomepage: ${SITE}\nrepository: ${REPOSITORY}/tree/main/${dir}\nissue_tracker: ${REPOSITORY}/issues`)
      .replace(/^( {2}appd\w*): \{ path: \S+ \}$/gm, (_, one) => `${one}: ^${versions.sdk}`).replace(/^dev_dependencies:\n(?: .*\n)*/m, ""));
  }
}

function maven() {
  copy(host("android"), join(fresh(join(ROOT, "sdk/android/node/native")), "arm64-v8a"));
  for (const group of ["sdk", "starters"]) fresh(join(out, group, "maven"));
  const gradle = (at) => run("gradle", ["--console=plain", "--quiet", "--init-script", join(import.meta.dirname, "maven.init.gradle"), `-Pappd.into=${out}`, `-Pappd.sdk=${versions.sdk}`, `-Pappd.starters=${versions.starters}`, ...(process.env.GRADLE_OFFLINE ? ["--offline"] : []), "publish"], { cwd: join(ROOT, at) });
  for (const at of ["sdk/kotlin", "starters/pieces/kotlin", "sdk/publish/android"]) gradle(at);
  // Maven Central takes none of them where one names something without a version, and does not say so before a release.
  const lacking = ["sdk", "starters"].flatMap((group) => readdirSync(join(out, group, "maven"), { recursive: true }).filter((file) => file.endsWith(".pom")).flatMap((file) => {
    const pom = read(join(out, group, "maven", file)), managed = pom.match(/<dependencyManagement>[^]*<\/dependencyManagement>/)?.[0] ?? "";
    return managed ? [] : [...pom.matchAll(/<dependency>[^]*?<\/dependency>/g)].filter(([one]) => !one.includes("<version>")).map(([one]) => `${basename(file)} names ${one.match(/<artifactId>(.*)<\/artifactId>/)[1]} without a version`);
  }));
  if (lacking.length) throw new Error(lacking.join("\n"));
}

function swift() {
  const to = fresh(join(out, "swift")), zip = join(out, "AppdEdge.xcframework.zip");
  host("ios"); rmSync(zip, { force: true });
  run("zip", ["-qryX", zip, "AppdEdge.xcframework"], { cwd: edge });
  for (const from of ["sdk/swift/Sources", "starters/swiftui/Sources"]) copy(join(ROOT, from), join(to, "Sources"));
  copy(join(ROOT, "LICENSE"), join(to, "LICENSE")); copy(join(import.meta.dirname, "swift/README.md"), join(to, "README.md"));
  // The edge host is a file of the SDK's release. Its checksum stands in the package, so that nobody gets another.
  writeFileSync(join(to, "Package.swift"), read(join(import.meta.dirname, "swift/Package.swift")).replace("URL", `${REPOSITORY}/releases/download/sdk-v${versions.sdk}/${basename(zip)}`).replace("CHECKSUM", createHash("sha256").update(readFileSync(zip)).digest("hex")));
}

/** An app carries what its packages have for each kind of processor, and phones have 64-bit ARM: what the edge host is built for besides, for an emulator (ANDROID_ABI), is in none. */
function oneProcessor() {
  const list = (command, args) => execFileSync(command, args, { encoding: "utf8", maxBuffer: 2 ** 28 }).split("\n");
  const all = ["sdk", "starters"].filter((it) => existsSync(join(out, it))).flatMap((group) => readdirSync(join(out, group), { recursive: true }).flatMap((it) => {
    const file = join(out, group, it);
    return (it.endsWith(".tgz") ? list("tar", ["-tzf", file]) : it.endsWith(".aar") ? list("unzip", ["-Z1", file]) : [it]).filter((name) => name.endsWith(".so")).map((name) => [it, name]);
  }));
  const others = all.filter(([, name]) => !name.includes("arm64-v8a/"));
  if (others.length) { console.error(`pack: for another processor than 64-bit ARM: ${others.map((it) => it.join(": ")).join(", ")}`); process.exit(1); }
}

mkdirSync(out, { recursive: true });
for (const [what, does] of Object.entries({ npm, pub, maven, swift })) if (wanted(what)) { does(); console.log(`${what}: ${out}`); }
oneProcessor();
