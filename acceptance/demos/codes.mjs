// What the film's cameras see: a product's barcode on its tag, the code on a shopper's phone,
// and the receipt on the POS.
//
//   node demos/codes.mjs                 the tags and Ada's pickup code, into demos/codes/
//   node demos/codes.mjs receipt <url>   the receipt of the last sale at a register, as the
//                                        register shows it (GET …/receipts/last/{register}),
//                                        into demos/codes/receipt.png
//
// A barcode is drawn from the product's number (EAN-13), a square code from its text, as the web
// page draws it (starters/web/src/qr.ts).
import { writeFileSync, mkdirSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";
import { picture } from "../as-a-node.mjs";
import { qr } from "../../starters/web/src/qr.ts";

const here = new URL("./codes/", import.meta.url);

/** A grey picture, as a PNG. `at(x, y)` is 0 for black and 255 for white. */
function png(width, height, at) {
  const line = width + 1, pixels = Buffer.alloc(line * height);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) pixels[y * line + 1 + x] = at(x, y);
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]), length = Buffer.alloc(4), sum = Buffer.alloc(4);
    length.writeUInt32BE(data.length); sum.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, sum]);
  };
  const head = Buffer.alloc(13); head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head[8] = 8;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(pixels)), chunk("IEND", Buffer.alloc(0))]);
}

/** The 95 modules of an EAN-13 barcode, as "1" for a bar. */
function ean13(digits) {
  const L = ["0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011"];
  const G = L.map((code) => [...code].map((b) => (b === "1" ? "0" : "1")).reverse().join(""));
  const R = L.map((code) => [...code].map((b) => (b === "1" ? "0" : "1")).join(""));
  const parity = ["LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL", "LGGLGL"][+digits[0]];
  let bars = "101";
  for (let i = 1; i <= 6; i++) bars += (parity[i - 1] === "L" ? L : G)[+digits[i]];
  bars += "01010";
  for (let i = 7; i <= 12; i++) bars += R[+digits[i]];
  return bars + "101";
}

/** A tag with a barcode on it, filling the camera's view as a phone held upright sees it. */
function tag(digits) {
  const bars = ean13(digits), module = 8, width = 1080, height = 1440, left = (width - bars.length * module) / 2, top = 520, tall = 400;
  return png(width, height, (x, y) => {
    const m = Math.floor((x - left) / module);
    return y >= top && y < top + tall && m >= 0 && m < bars.length && bars[m] === "1" ? 0 : 240;
  });
}

const PICKUP = qr("HW-13490");

mkdirSync(here, { recursive: true });
if (process.argv[2] === "receipt") {
  const asked = await fetch(process.argv[3], { headers: { authorization: "Bearer key-maya-70c3e9d2" } });
  const last = await asked.json();
  if (!asked.ok) throw new Error(`the register has no receipt to show: ${JSON.stringify(last)}`);
  writeFileSync(new URL("receipt.png", here), picture(qr(last.code.code.value), 24));
  console.log(`receipt of ${last.orderId}`);
} else {
  writeFileSync(new URL("backpack.png", here), tag("0490001000176"));
  writeFileSync(new URL("boots.png", here), tag("0490001000206"));
  writeFileSync(new URL("sunglasses.png", here), tag("0490001000053"));
  // For the scenarios, on a book of no application.
  writeFileSync(new URL("book.png", here), tag("9780141439587"));
  writeFileSync(new URL("hw-13490.png", here), picture(PICKUP, 24));
  console.log("wrote", here.pathname);
}
