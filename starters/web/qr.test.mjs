// Codes a camera has to read: the same squares as Project Nayuki's QR Code generator makes of the
// same texts (its Rust crate, qrcodegen 1.8), whose digests these are.
//
//   node starters/web/qr.test.mjs
import { deepStrictEqual, strictEqual } from "node:assert";
import { createHash } from "node:crypto";
import { qr } from "./src/qr.ts";

const wide = (n) => Array.from({ length: n }, (_, i) => String.fromCharCode(33 + ((i * 7919 + n) % 90))).join(""), close = (n) => Array.from({ length: n }, (_, i) => "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"[(i * 7919 + n) % 45]).join("");
const texts = ["HW-13490", "7e57", "é ü 漢字", "0b9c8f7e-1111-4222-8333-444455556666", ...[20, 60, 130, 300, 700, 1200, 1800, 2300].map(wide)];
// With the least correction: letters that go close together, up to as many as one can hold, and others.
const low = [...[15, 200, 901, 1800, 2700, 4296].map(close), ...[40, 2900].map(wide)];
const theirs = "eb35a11202f6aae6 25c8b518fa234e55 05f2379c70c41344 d9862200421565b2 85bcee7471846457 498debd402d49b68 eb5c2571c4722a21 2628f237ad1f2199 07afef6ae8713cca 6a1bfc269f03eeea 8e00df0a8b7682ca a3a593806723605c f12c498d98d7b17b dd9d0c2edfd231b5 f315e67080726d37 987765efd31e3b2c 89d378faaadeb339 e93b99c458ba0b47 ec66958996ce122b da9e952114400444".split(" ");
[...texts.map((text) => [text, false]), ...low.map((text) => [text, true])].forEach(([text, least], i) => strictEqual(createHash("sha256").update(qr(text, least).join(",")).digest("hex").slice(0, 16), theirs[i], `a text of ${text.length}`));
deepStrictEqual([qr(close(4297), true), qr(wide(2954), true)], [[], []], "more than one can hold");
console.log(`${theirs.length} codes, the same squares`);
