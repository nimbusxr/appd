// What a node, a device or another application says to a host, said by a scenario with a key of its own: for
// trying what the other side makes of it, and what it makes of it when it is wrong. The real ones are
// framework/core/src/{sign,present}.rs; this says the same a second time, so that a change to either shows.
import { createCipheriv, createHash, createPublicKey, diffieHellman, encapsulate, generateKeyPairSync, hkdfSync } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, globSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, deflateRawSync, deflateSync, inflateRawSync } from "node:zlib";
import { sha256hex, signature } from "./host.mjs";

/** The headers of a request as a node sends it after being cut off: its id, when it was made,
 *  and the node's signature over all of it, with what somebody's own node showed for it. */
export function replayHeaders(key, id, method, path, body, more = {}, inputs = "", presented = "") {
  const madeAt = Date.now();
  const headers = { "content-type": "application/json", "x-appd-replay": id, "x-appd-made-at": String(madeAt), "x-appd-node": key.key,
    "x-appd-signature": signature(key, `appd-replay\n${id}\n${madeAt}\n${method}\n${path}\n${sha256hex(body)}\n${sha256hex(inputs)}${presented ? `\n${sha256hex(presented)}` : ""}`) };
  // What the request was given where it ran (see framework/core/src/replay.rs): the origin uses it
  // only when the node is one its operator enrolled.
  if (inputs) headers["x-appd-inputs"] = Buffer.from(inputs).toString("base64");
  if (presented) headers["x-appd-presented"] = presented;
  for (const [name, value] of Object.entries(more)) if (value) headers[name] = value;
  return headers;
}

/** The headers of what a node asks the origin as itself (`node_message` in framework/core/src/sign.rs). */
export function nodeHeaders(key, method, path, body) {
  const time = Date.now();
  return { "content-type": "application/json", "x-appd-node": key.key, "x-appd-time": String(time), "x-appd-signature": signature(key, `appd-node\n${time}\n${method}\n${path}\n${sha256hex(body)}`) };
}

/** The headers of a question that is asked of another application's releases, signed as the host
 *  signs it for a component there (`question_message` in framework/core/src/sign.rs): for a program that
 *  steers with a key of its own. */
export function questionHeaders(key, { name, component, person = "", url, body }) {
  const { host, pathname, search } = new URL(url), time = Date.now(), who = encodeURIComponent(person);
  return { "content-type": "application/json", "idempotency-key": name, "x-appd-key": key.key, "x-appd-time": String(time), "x-appd-component": component, "x-appd-person": who,
    "x-appd-signature": signature(key, `appd-question\n${JSON.stringify([time, name, component, who, host, pathname + search, sha256hex(body)])}`) };
}

/** What one node says to another: a payload, the key of the node that says it, and that
 *  node's signature. */
export function meshSaid(key, said) {
  const payload = JSON.stringify({ time: Date.now(), ...said });
  return { key: key.key, payload, signature: signature(key, `appd-mesh\n${sha256hex(payload)}`) };
}

/** Sealed for whoever has the other half of a key, as framework/core/src/seal.rs does: X-Wing, which is ML-KEM-768 and
 *  X25519 together, and ChaCha20-Poly1305. */
export function sealed(key, text) {
  const to = Buffer.from(key, "base64"), [kem, curve] = [to.subarray(1, 1185), to.subarray(1185)], raw = (key) => key.export({ type: "spki", format: "der" }).subarray(-32);
  const of = (before, key) => createPublicKey({ key: Buffer.concat([Buffer.from(before, "hex"), key]), format: "der", type: "spki" });
  const one = encapsulate(of("308204b2300b0609608648016503040402038204a100", kem)), mine = generateKeyPairSync("x25519"), sent = raw(mine.publicKey);
  const other = diffieHellman({ privateKey: mine.privateKey, publicKey: of("302a300506032b656e032100", curve) });
  const shared = createHash("sha3-256").update(one.sharedKey).update(other).update(sent).update(curve).update("\\.//^\\").digest();
  const cipher = createCipheriv("chacha20-poly1305", Buffer.from(hkdfSync("sha256", shared, "", "appd-seal", 32)), Buffer.alloc(12), { authTagLength: 16 });
  return Buffer.concat([to.subarray(0, 1), one.ciphertext, sent, cipher.update(text), cipher.final(), cipher.getAuthTag()]).toString("base64");
}

// ------------------------------------------------------------------ codes one device shows another
//
// "APPD1:" and then JSON, packed (deflate) and written in the characters a QR code holds best
// (Base45, RFC 9285): see framework/core/src/present.rs.
const BASE45 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
const CODE = "APPD1:";

function readCode(code) {
  const digits = [...code.slice(CODE.length)].map((c) => BASE45.indexOf(c)), bytes = [];
  for (let i = 0; i < digits.length; i += 3) {
    const [a, b, c] = digits.slice(i, i + 3);
    if (c === undefined) bytes.push(a + b * 45); else { const n = a + b * 45 + c * 2025; bytes.push(n >> 8, n & 255); }
  }
  return JSON.parse(inflateRawSync(Buffer.from(bytes)).toString());
}
function writeCode(value) {
  const bytes = deflateRawSync(Buffer.from(JSON.stringify(value)));
  let out = CODE;
  for (let i = 0; i < bytes.length; i += 2) {
    const pair = bytes.subarray(i, i + 2), n = pair.length === 2 ? pair[0] * 256 + pair[1] : pair[0];
    out += BASE45[n % 45] + BASE45[Math.floor(n / 45) % 45] + (pair.length === 2 ? BASE45[Math.floor(n / 2025)] : "");
  }
  return out;
}
/** The squares of a code as a PNG, as a phone's camera sees them on another device's screen
 *  held a little way off: upright, with room around the code. */
export function picture(rows, cell = 8) {
  const quiet = 4, across = Math.ceil(rows.length * 1.7), down = Math.ceil(across * 4 / 3), width = across * cell, height = down * cell, line = width + 1;
  const left = Math.floor((across - rows.length) / 2), top = Math.floor((down - rows.length) / 2), near = (at) => at >= -quiet && at < rows.length + quiet;
  const pixels = Buffer.alloc(line * height, 205);
  for (let y = 0; y < height; y++) {
    pixels[y * line] = 0;
    const r = Math.floor(y / cell) - top;
    for (let x = 0; x < width; x++) { const c = Math.floor(x / cell) - left; if (near(r) && near(c)) pixels[y * line + 1 + x] = rows[r]?.[c] === "1" ? 0 : 255; }
  }
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]), length = Buffer.alloc(4), sum = Buffer.alloc(4);
    length.writeUInt32BE(data.length); sum.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, sum]);
  };
  const head = Buffer.alloc(13); head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head[8] = 8;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(pixels)), chunk("IEND", Buffer.alloc(0))]);
}
/** What someone might try with a code that is not theirs: change what its owner agreed to, or the sentence they said yes to, or
 *  copy their pass and agree in their place, with a key of one's own. */
export function forge(code, { change = {}, agrees, key = null } = {}) {
  const shown = readCode(code), consent = JSON.parse(shown.consent.payload);
  Object.assign(consent.for.body, change);
  if (agrees) consent.agrees = agrees;
  shown.consent.payload = JSON.stringify(consent);
  if (key) shown.consent.signature = signature(key, `appd-consent\n${sha256hex(shown.consent.payload)}`);
  return writeCode(shown);
}

/** The simulators that are on, each with where it is: with Xcode's own, or in the folder where axx has those that it takes away again after the run. */
export const simulators = () => [[], ["--set", join(homedir(), "Library/Caches/axx/mobile/simulators")]].flatMap((set) => {
  if (set.length && !existsSync(set[1])) return [];
  return Object.values(JSON.parse(simctl({ set }, "list", "devices", "booted", "-j") || '{"devices":{}}').devices).flat().map(({ udid, name }) => ({ udid, name, set }));
});
/** Asks one of them for something (`xcrun simctl <what> <its number> …`). Nothing, where it cannot. */
export function simctl({ set, udid }, what, ...words) {
  try { return execFileSync("xcrun", ["simctl", ...set, what, ...(udid ? [udid] : []), ...words], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); } catch { return ""; }
}

/** What the phones that run on this machine have on their screens for a camera to read: the text of each code. An iPhone's is read with what macOS has
 *  for it, an Android phone's with the library that our apps there read codes with, which is here wherever one of them was built. */
export function heldUp() {
  const at = mkdtempSync(join(tmpdir(), "appd-held-up-")), run = (program, args, more = {}) => { try { return execFileSync(program, args, { stdio: ["pipe", "pipe", "ignore"], maxBuffer: 1 << 26, ...more }); } catch { return Buffer.from(""); } };
  const lines = (said) => String(said).split("\n").filter(Boolean);
  try {
    const adb = join(process.env.ANDROID_HOME ?? join(homedir(), "Library/Android/sdk"), "platform-tools/adb");
    const androids = [...String(run(adb, ["devices"])).matchAll(/^(emulator-\d+)\tdevice$/gm)].map(([, serial]) => serial);
    const [zxing] = globSync(join(process.env.GRADLE_USER_HOME ?? join(homedir(), ".gradle"), "caches/modules-2/files-2.1/com.google.zxing/core/*/*/core-*.jar"));
    if (androids.length && !zxing) throw new Error("what reads an Android phone's screen is not here: it comes with the first build of an app for Android");
    writeFileSync(join(at, "Reads.java"), ZXING);
    return [
      ...simulators().flatMap((phone) => { const file = join(at, `${phone.udid}.png`); simctl(phone, "io", "screenshot", file); return lines(run("osascript", ["-l", "JavaScript", "-e", READS, file])); }),
      ...androids.flatMap((serial) => lines(run("java", ["-cp", zxing, join(at, "Reads.java")], { input: run(adb, ["-s", serial, "exec-out", "screencap"]) }))),
    ];
  } finally { rmSync(at, { recursive: true }); }
}
// (`screencap` says how wide and how high the picture is, and what else it is, and then each point's red, green, blue and how clear it is.)
const ZXING = `import com.google.zxing.*; import com.google.zxing.common.*; import com.google.zxing.multi.qrcode.*;
class Reads {
  public static void main(String[] args) throws Exception {
    var in = java.nio.ByteBuffer.wrap(System.in.readAllBytes()).order(java.nio.ByteOrder.LITTLE_ENDIAN);
    int wide = in.getInt(), high = in.getInt();
    var points = new int[wide * high];
    in.position(in.limit() - points.length * 4);
    for (int i = 0; i < points.length; i++) { int all = in.getInt(); points[i] = (all & 255) << 16 | all & 0xff00 | all >> 16 & 255; }
    try {
      for (var one : new QRCodeMultiReader().decodeMultiple(new BinaryBitmap(new HybridBinarizer(new RGBLuminanceSource(wide, high, points))), java.util.Map.of(DecodeHintType.TRY_HARDER, true))) System.out.println(one.getText());
    } catch (NotFoundException nothing) {}
  }
}`;
const READS = `ObjC.import("AppKit"); ObjC.import("CoreImage");
function run([file]) {
  const image = $.CIImage.imageWithContentsOfURL($.NSURL.fileURLWithPath(file)); if (image.isNil()) return "";
  return $.CIDetector.detectorOfTypeContextOptions("CIDetectorTypeQRCode", $(), $({ CIDetectorAccuracy: "CIDetectorAccuracyHigh" })).featuresInImage(image).js.map((one) => ObjC.unwrap(one.messageString)).join("\\n");
}`;
