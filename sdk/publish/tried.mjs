#!/usr/bin/env node
// Whether what pack.mjs laid out is all that somebody needs: takes it as they do, in empty projects in a folder of their own, with nothing of this checkout.
//
//   node sdk/publish/tried.mjs <folder> [--react-native <node_modules>] [only what is named: web react-native kotlin go android swift flutter]
//
// Without names it does what this machine has the tools for, and says what it left out. In CI (`CI=true`) nothing is left out but Swift where there is no Mac.
// `--react-native` is a node_modules with React Native in it, as for pack.mjs: an app needs a whole one, and only ours are what is tried.
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";

const { values, positionals: [folder, ...named] } = parseArgs({ allowPositionals: true, options: { "react-native": { type: "string" } } });
if (!folder) { console.error("usage: node sdk/publish/tried.mjs <folder> [--react-native <node_modules>] [web] [react-native] [kotlin] [go] [android] [swift] [flutter]"); process.exit(2); }
const out = resolve(folder), ROOT = resolve(import.meta.dirname, "../.."), home = realpathSync(mkdtempSync(join(tmpdir(), "appd-tried-"))), offline = process.env.APPD_OFFLINE ? ["--offline"] : [];
// (To read a library's POM Gradle needs the files of those it names, and keeps none of them for long. What it wrote beside it says the same.)
const published = (it) => `maven("${join(out, it, "maven")}")` + (offline.length ? " { metadataSources { gradleMetadata() } }" : "");
const run = (command, args, cwd, env = {}) => execFileSync(command, args, { cwd, stdio: ["ignore", "inherit", "inherit"], env: { ...process.env, ...env } });
const text = (command, args, cwd) => execFileSync(command, args, { cwd, encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["ignore", "pipe", "ignore"] });
/** An empty project, and what somebody writes into it. */
const project = (name, files) => { const at = join(home, name); for (const [file, is] of Object.entries(files)) { mkdirSync(dirname(join(at, file)), { recursive: true }); writeFileSync(join(at, file), typeof is === "string" ? is : JSON.stringify(is, null, 2)); } return at; };
const tarballs = (group) => readdirSync(join(out, group, "npm")).map((it) => join(out, group, "npm", it));
/** The version that was given to a group, as its packages have it. */
const version = (group) => /-(\d+\.\d+\.\d+)\.tgz$/.exec(tarballs(group)[0])[1];
const AT = "https://library.example/library/main/desk";
const there = (what, ok) => { if (!ok) throw new Error(`${what} is not there`); };
/** Whether an app for Android has all that the node needs: itself, what it calls by its name (which nothing in the app's own code shows, and a release is shrunk), and that the app may talk to it without HTTPS. */
const nodeIn = (app, called) => {
  const code = text("unzip", ["-p", app, "*.dex"]), manifest = execFileSync("unzip", ["-p", app, "AndroidManifest.xml"]);
  there(`the node in ${called}`, text("unzip", ["-l", app]).includes("lib/arm64-v8a/libappd_edge.so"));
  for (const name of ["us/nimbusxr/appd/EdgeHost", "org/rustls/platformverifier/CertificateVerifier"]) there(`${name} in ${called}`, code.includes(`L${name};`));
  there(`what ${called} may talk to`, ["utf8", "utf16le"].some((it) => manifest.includes(Buffer.from("networkSecurityConfig", it))));
};
const has = (command) => { try { execFileSync("which", [command], { stdio: "ignore" }); return true; } catch { return false; } };

/** What an npm package may be: with a license and a word about itself, types for each thing it offers, and none of our sources but what React Native reads. */
function whole(at) {
  const said = JSON.parse(readFileSync(join(at, "package.json"), "utf8"));
  for (const file of ["README.md", "LICENSE", ...Object.values(said.exports).flatMap((it) => (typeof it === "string" ? [it] : Object.values(it)))]) there(`${said.name}: ${file}`, existsSync(join(at, file)));
  if (said.private || said.license !== "Apache-2.0") throw new Error(`${said.name} says it is private, or under no license`);
  return Object.entries(said.exports).filter(([, it]) => typeof it === "object").map(([name]) => said.name + name.slice(1));
}
const STRICT = { target: "es2022", module: "esnext", moduleResolution: "bundler", strict: true, noEmit: true, lib: ["es2023", "dom", "dom.iterable"], jsx: "react-jsx", types: [] };

const does = {
  web() {
    const at = project("web", {
      "package.json": { private: true, type: "module" },
      "app.ts": `import { start } from "@nimbusxr/appd-react";\nimport "@nimbusxr/appd-react/style.css";\n\nstart();\n`,
      // One without our look, and with no library.
      "own.ts": `import { App, type Outcome } from "@nimbusxr/appd-web";\nimport { draw } from "@nimbusxr/appd-web/blocks";\nimport { code } from "@nimbusxr/appd-pieces/code";\n\nconst app = new App(), screen = app.screen(app.home);\nscreen.subscribe(() => { const [panel] = screen.view.panels; if (panel) draw(document.body, panel.pieces, panel, { pieces: { code }, href: (to) => app.href(to), go: (to) => app.onGo?.(to) }); });\nexport const said = (it: Outcome): string => it.what;\n`,
    });
    const ours = [...tarballs("sdk"), ...tarballs("starters")].filter((it) => !basename(it).includes("react-native"));
    const pinned = (name) => `${name}@${JSON.parse(readFileSync(join(ROOT, "node_modules", name, "package.json"), "utf8")).version}`;
    run("npm", ["install", "--no-audit", "--no-fund", "--loglevel=error", ...offline, ...ours, ...["react", "react-dom", "@types/react", "@types/react-dom", "typescript", "esbuild"].map(pinned)], at);
    const all = readdirSync(join(at, "node_modules/@nimbusxr")).flatMap((it) => whole(join(at, "node_modules/@nimbusxr", it)));
    writeFileSync(join(at, "all.ts"), all.map((name, i) => `import * as it${i} from "${name}";`).join("\n") + `\nconsole.log([${all.map((_, i) => `it${i}`)}].length);\n`);
    writeFileSync(join(at, "style.d.ts"), `declare module "*.css";\n`);
    // Their types are read too, and not only ours that use them.
    for (const how of [{}, { module: "nodenext", moduleResolution: "nodenext" }]) { writeFileSync(join(at, "tsconfig.json"), JSON.stringify({ compilerOptions: { ...STRICT, ...how }, include: ["*.ts"] })); run("npx", ["tsc"], at); }
    run("npx", ["esbuild", "app.ts", "own.ts", "all.ts", "--bundle", "--minify", "--outdir=dist", "--log-level=warning"], at);
    // What needs no page runs in Node as well.
    run(process.execPath, ["--input-type=module", "-e", `const { qr } = await import("@nimbusxr/appd-pieces/qr"); if (qr("appd").length < 21) process.exit(1); const { App } = await import("@nimbusxr/appd-web"); if (typeof App !== "function") process.exit(1);`], at);
  },
  "react-native"() {
    const modules = resolve(values["react-native"]), at = project("react-native", {
      "package.json": { private: true, name: "library", dependencies: { "react-native": "*", ...Object.fromEntries(["-node", "-camera", "-map", "-scene", "-ui"].map((it) => [`@nimbusxr/appd-react-native${it}`, "*"])) }, devDependencies: { "@react-native-community/cli": "*", "@react-native/community-cli-plugin": "*" } },
      "index.tsx": `import { AppRegistry } from "react-native";\nimport { linked } from "@nimbusxr/appd-react-native-node";\nimport { CameraScanner } from "@nimbusxr/appd-react-native-camera";\nimport { AppleMap } from "@nimbusxr/appd-react-native-map";\nimport { SolidScene } from "@nimbusxr/appd-react-native-scene";\nimport { AppdScreens } from "@nimbusxr/appd-react-native-ui";\n\nconst pieces = { scanner: CameraScanner, scene: SolidScene, map: AppleMap };\nAppRegistry.registerComponent("library", () => () => <AppdScreens at="${AT}" node={linked} pieces={pieces} />);\n`,
      "babel.config.js": `module.exports = { presets: ["module:@react-native/babel-preset"] };\n`,
      "metro.config.js": `const { getDefaultConfig, mergeConfig } = require("@react-native/metro-config");\nmodule.exports = mergeConfig(getDefaultConfig(__dirname), { watchFolders: [${JSON.stringify(realpathSync(modules))}] });\n`,
      "tsconfig.json": { extends: "@react-native/typescript-config", compilerOptions: { types: [], preserveSymlinks: true, skipLibCheck: true }, files: ["index.tsx"] },
    }), its = join(at, "node_modules");
    mkdirSync(join(its, "@nimbusxr"), { recursive: true });
    for (const name of readdirSync(modules).filter((it) => it !== "@nimbusxr" && it !== ".cache")) symlinkSync(join(modules, name), join(its, name));
    for (const file of [...tarballs("sdk"), ...tarballs("starters")]) {
      const to = join(its, "@nimbusxr", /^nimbusxr-(.+)-\d+\.\d+\.\d+\.tgz$/.exec(basename(file))[1]); mkdirSync(to);
      run("tar", ["-xzf", file, "--strip-components=1", "-C", to]); whole(to);
    }
    run(process.execPath, [join(ROOT, "node_modules/typescript/bin/tsc"), "--noEmit"], at);
    for (const platform of ["ios", "android"]) {
      run(process.execPath, [join(modules, "@react-native-community/cli/build/bin.js"), "bundle", "--platform", platform, "--dev", "false", "--entry-file", "index.tsx", "--bundle-output", `${platform}.js`], at);
      there(`the camera in the app for ${platform}`, readFileSync(join(at, `${platform}.js`), "utf8").includes("AppdCamera"));
    }
  },
  kotlin() {
    const at = project("kotlin", {
      "settings.gradle.kts": `pluginManagement { repositories { mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositories { ${["sdk", "starters"].map(published).join("; ")}; mavenCentral() } }\nrootProject.name = "loans"\n`,
      "build.gradle.kts": `plugins { kotlin("multiplatform") version "2.5.0" }\nkotlin {\n    @OptIn(org.jetbrains.kotlin.gradle.ExperimentalWasmDsl::class)\n    wasmWasi { nodejs(); binaries.executable() }\n    sourceSets.commonMain.dependencies { implementation("us.nimbusxr.appd:component:${version("sdk")}"); implementation("us.nimbusxr.appd:pieces:${version("starters")}") }\n}\n`,
      "src/wasmWasiMain/kotlin/Loans.kt": `@file:OptIn(kotlin.wasm.ExperimentalWasmInterop::class)\n\nimport appd.*\nimport appd.blocks.*\nimport kotlin.wasm.WasmExport\nimport pieces.blocks.button\n\n@WasmExport("appd_handle")\nfun run() = component { r ->\n    when (r.target) {\n        "Get" -> respond(200, obj("book" to r.http.param("id")))\n        "Desk" -> show(button("Borrow", post("/loans", obj("book" to "emma"))))\n        else -> unknown(r)\n    }\n}\n\nfun main() {}\n`,
    });
    run("gradle", ["--quiet", "--console=plain", ...offline, "compileProductionExecutableKotlinWasmWasi"], at);
    there("the component", readdirSync(join(at, "build"), { recursive: true }).some((it) => it.endsWith("loans.wasm")));
  },
  go() {
    // The repository as it will be: this commit, and the tags that Go looks for. (The pieces name the SDK they were released with, which may be an
    // older one than this.)
    const tag = `v${version("sdk")}`, pieces = `v${version("starters")}`, its = join(home, "appd.git");
    const named = readFileSync(join(ROOT, "starters/pieces/go/go.mod"), "utf8").match(/^require \S+\/sdk\/go (v\S+)/m)[1];
    run("git", ["clone", "--quiet", "--bare", "--no-local", "--depth", "1", `file://${ROOT}`, its]); for (const it of new Set([`sdk/go/${tag}`, `sdk/go/${named}`, `starters/pieces/go/${pieces}`])) run("git", ["update-ref", `refs/tags/${it}`, "HEAD"], its);
    const at = project("go", {
      "main.go": `package main\n\nimport (\n\tappd "github.com/nimbusxr/appd/sdk/go"\n\t"github.com/nimbusxr/appd/sdk/go/screens"\n\tpieces "github.com/nimbusxr/appd/starters/pieces/go"\n)\n\nfunc init() { appd.Handle(handle) }\nfunc main() {}\n\nfunc handle(r *appd.Request) (any, error) {\n\tswitch r.Target() {\n\tcase "Get":\n\t\treturn appd.Respond(200, map[string]any{"book": r.HTTP().Param("id")})\n\tcase "Desk":\n\t\treturn screens.Show(pieces.Button("Borrow", screens.Post("/loans", screens.Object{"book": "emma"})))\n\t}\n\treturn appd.Unknown(r)\n}\n`,
    }), env = { GOPROXY: "direct", GONOSUMDB: "*", GONOSUMCHECK: "1", GOMODCACHE: join(home, "go-modules"), GOFLAGS: "-modcacherw", GIT_CONFIG_COUNT: "1", GIT_CONFIG_KEY_0: `url.file://${its}.insteadOf`, GIT_CONFIG_VALUE_0: "https://github.com/nimbusxr/appd" };
    run("go", ["mod", "init", "library.example/loans"], at, env);
    run("go", ["get", `github.com/nimbusxr/appd/sdk/go@${tag}`, `github.com/nimbusxr/appd/starters/pieces/go@${pieces}`], at, env);
    run("go", ["build", "-buildmode=c-shared", "-o", "loans.wasm", "."], at, { ...env, GOOS: "wasip1", GOARCH: "wasm" });
    there("the component", existsSync(join(at, "loans.wasm")));
  },
  android() {
    const at = project("android", {
      "settings.gradle.kts": `pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }\ndependencyResolutionManagement { repositories { ${["sdk", "starters"].map(published).join("; ")}; google(); mavenCentral() } }\nrootProject.name = "library"\n`,
      "gradle.properties": "android.useAndroidX=true\norg.gradle.jvmargs=-Xmx3g\n",
      "build.gradle.kts": `plugins {\n    id("com.android.application") version "9.5.3"\n    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"\n}\nandroid {\n    namespace = "example.library"\n    compileSdk = 37\n    defaultConfig { minSdk = 30; targetSdk = 37 }\n    buildFeatures { compose = true }\n    buildTypes { release { isMinifyEnabled = true; proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt")) } }\n}\ndependencies {\n    implementation("us.nimbusxr.appd:compose:${version("starters")}")\n    // It goes on with no connection, scans, and shows things in three dimensions.\n${["node", "camera", "scene"].map((it) => `    implementation("us.nimbusxr.appd:android-${it}:${version("sdk")}")\n`).join("")}}\n${offline.length ? "composeCompiler { includeComposeMappingFile = false }\n" : ""}`,
      "src/main/AndroidManifest.xml": `<manifest xmlns:android="http://schemas.android.com/apk/res/android">\n    <application android:label="Library">\n        <activity android:name=".Main" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN" /><category android:name="android.intent.category.LAUNCHER" /></intent-filter></activity>\n    </application>\n</manifest>\n`,
      "src/main/kotlin/example/library/Main.kt": `package example.library\n\nimport android.os.Bundle\nimport androidx.activity.ComponentActivity\nimport androidx.activity.compose.setContent\nimport us.nimbusxr.appd.camera.CameraScanner\nimport us.nimbusxr.appd.scene.SolidScene\nimport us.nimbusxr.appd.ui.AppdScreens\n\nclass Main : ComponentActivity() {\n    override fun onCreate(state: Bundle?) {\n        super.onCreate(state)\n        setContent { AppdScreens(at = "${AT}", pieces = mapOf("scanner" to { CameraScanner(it) }, "scene" to { SolidScene(it) })) }\n    }\n}\n`,
    });
    run("gradle", ["--quiet", "--console=plain", ...offline, "assembleDebug", "assembleRelease"], at);
    for (const kind of ["debug/library-debug.apk", "release/library-release-unsigned.apk"]) {
      nodeIn(join(at, "build/outputs/apk", kind), kind);
    }
  },
  swift() {
    // (Swift Package Manager takes the edge host from an address with HTTPS only, and there it is once it is published: here it is the same file, from beside.)
    const its = join(home, "appd-swift"), said = join(its, "Package.swift"); cpSync(join(out, "swift"), its, { recursive: true });
    const checksum = text("swift", ["package", "compute-checksum", join(out, "AppdEdge.xcframework.zip")], its).trim(), whole = readFileSync(said, "utf8");
    there("the checksum of the edge host in Package.swift", whole.includes(checksum));
    run("unzip", ["-q", join(out, "AppdEdge.xcframework.zip"), "-d", its]);
    writeFileSync(said, whole.replace(/url: "[^"]+", checksum: "[^"]+"/, `path: "AppdEdge.xcframework"`));
    const at = project("swift", {
      "Package.swift": `// swift-tools-version: 5.9\nimport PackageDescription\n\nlet package = Package(name: "Library", platforms: [.iOS(.v17)], dependencies: [.package(path: "../appd-swift")], targets: [.executableTarget(name: "Library", dependencies: [${["AppdUI", "AppdNode", "AppdCamera", "AppdMap", "AppdScene"].map((it) => `.product(name: "${it}", package: "appd-swift")`).join(", ")}])])\n`,
      "Sources/Library/Library.swift": `import Appd\nimport AppdBlocks\nimport AppdCamera\nimport AppdMap\nimport AppdNode\nimport AppdScene\nimport AppdUI\nimport SwiftUI\n\n@main struct Library: App {\n    var body: some Scene {\n        WindowGroup { AppdScreens(at: "${AT}", pieces: ["scanner": CameraScanner.self, "map": AppleMap.self, "scene": SolidScene.self], node: .linked) }\n    }\n}\n`,
    });
    for (const [sdk, destination] of [["iphonesimulator", "generic/platform=iOS Simulator"], ["iphoneos", "generic/platform=iOS"]]) {
      run("xcodebuild", ["-quiet", "-scheme", "Library", "-destination", destination, "-derivedDataPath", join(home, `built-${sdk}`), "-configuration", "Release", "ARCHS=arm64", "CODE_SIGNING_ALLOWED=NO", "build"], at);
      there(`the app for ${sdk}`, existsSync(join(home, `built-${sdk}/Build/Products/Release-${sdk}/Library`)));
    }
  },
  flutter() {
    const packages = ["sdk", "starters"].flatMap((group) => readdirSync(join(out, group, "pub")).map((name) => [name, join(out, group, "pub", name)])), flutter = (args, cwd) => run("flutter", ["--no-version-check", "--suppress-analytics", ...args], cwd);
    // None of them is at pub.dev before the first is: until then each says where the others are, in a file that is not published.
    const beside = (not) => `dependency_overrides:\n${packages.filter(([name]) => name !== not).map(([name, path]) => `  ${name}: { path: ${path} }\n`).join("")}`;
    for (const [name, path] of packages) {
      const at = join(home, "pub", name); cpSync(path, at, { recursive: true }); writeFileSync(join(at, "pubspec_overrides.yaml"), beside(name));
      flutter(["pub", "get", ...offline], at);
      run("dart", ["--suppress-analytics", "pub", "publish", "--dry-run"], at);
    }
    flutter(["create", "--template=app", "--empty", "--platforms=android", "--org=example", "--project-name=books", ...(offline.length ? ["--offline"] : []), "books"], home);
    const at = join(home, "books"), spec = join(at, "pubspec.yaml"), changed = (file, by) => writeFileSync(join(at, file), by(readFileSync(join(at, file), "utf8")));
    writeFileSync(join(at, "lib/main.dart"), `import 'package:appd_camera/appd_camera.dart';\nimport 'package:appd_map/appd_map.dart';\nimport 'package:appd_node/appd_node.dart';\nimport 'package:appd_scene/appd_scene.dart';\nimport 'package:appd_ui/appd_ui.dart';\nimport 'package:flutter/widgets.dart';\n\nvoid main() => runApp(AppdScreens(at: '${AT}', node: linked, pieces: {'scanner': (_, piece) => CameraScanner(piece), 'map': (_, piece) => AppleMap(piece), 'scene': (_, piece) => SolidScene(piece)}));\n`);
    writeFileSync(spec, readFileSync(spec, "utf8").replace(/^dependencies:\n/m, `dependencies:\n${["appd_ui", "appd_node", "appd_camera", "appd_map", "appd_scene"].map((name) => `  ${name}: ^${version(name === "appd_ui" ? "starters" : "sdk")}\n`).join("")}`));
    writeFileSync(join(at, "pubspec_overrides.yaml"), beside());
    changed("android/app/build.gradle.kts", (it) => it.replace("flutter.minSdkVersion", "30"));
    flutter(["pub", "get", ...offline], at);
    run("dart", ["--suppress-analytics", "analyze"], at);
    flutter(["build", "apk", "--release", "--target-platform=android-arm64"], at);
    nodeIn(join(at, "build/app/outputs/flutter-apk/app-release.apk"), "app-release.apk");
  },
};

const tools = { web: "npm", "react-native": "node", kotlin: "gradle", go: "go", android: "gradle", swift: "xcodebuild", flutter: "flutter" }, CI = process.env.CI === "true";
let wrong = true;
try {
  for (const what of named.length ? named : Object.keys(does)) {
    if (!does[what]) throw new Error(`there is no ${what} here: ${Object.keys(does).join(", ")}`);
    if (!named.length && (!has(tools[what]) || (what === "react-native" && !values["react-native"]))) {
      if (CI && !(what === "swift" && process.platform !== "darwin")) throw new Error(`${what} needs ${what === "react-native" ? "--react-native" : tools[what]}`);
      console.log(`${what}: left out, there is no ${what === "react-native" ? "--react-native" : tools[what]}`); continue;
    }
    const began = Date.now(); does[what](); console.log(`${what}: works as it would be published (${Math.round((Date.now() - began) / 1000)} s)`);
  }
  wrong = false;
} finally { if (wrong || process.env.APPD_KEEP) console.log(`what was tried is in ${home}`); else rmSync(home, { recursive: true, force: true }); }
