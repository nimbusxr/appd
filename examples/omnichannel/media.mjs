#!/usr/bin/env node
// The shop's pictures. Components never hold a picture, only its key: pictures are served by
// an S3 bucket, here on this machine (compose.yaml). `mise run media` does both of these.
//
//   node examples/omnichannel/media.mjs make    make each picture in three widths, in dist/media: those that are not there
//                                yet (it needs ffmpeg and cwebp)
//   node examples/omnichannel/media.mjs push    upload them into the bucket, as soon as that answers
//
// A picture examples/omnichannel/media/originals/tee.jpg is the key products/tee, served as
// <bucket>/products/tee-320.webp, -640.webp and -1280.webp; hero-home.jpg is hero/home.
// credits.json, beside the originals, says where each came from and under which licence.
// The main colour of each picture is written to media/tints.json: a shell draws that colour
// until the picture has arrived.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ENDPOINT = process.env.MEDIA_URL ?? "http://127.0.0.1:4566";
const BUCKET = "hartwell-media";
const WIDTHS = [320, 640, 1280];
const media = join(import.meta.dirname, "media"), built = join(import.meta.dirname, "../../dist/media");
const run = (cmd, args) => execFileSync(cmd, args, { stdio: ["ignore", "pipe", "pipe"] });
const keyOf = (file) => { const name = file.replace(/\.\w+$/, ""); return name.startsWith("hero-") ? `hero/${name.slice(5)}` : `products/${name}`; };
/** Every picture: where it is from, its key, and the file for each width. */
const pictures = readdirSync(join(media, "originals")).filter((f) => /\.(jpe?g|png)$/i.test(f)).sort()
  .map((file) => ({ from: join(media, "originals", file), key: keyOf(file), sizes: WIDTHS.map((width) => ({ width, out: join(built, `${keyOf(file).replace("/", "-")}-${width}.webp`) })) }));

function make() {
  mkdirSync(built, { recursive: true });
  const said = join(media, "tints.json"), had = existsSync(said) ? readFileSync(said, "utf8") : "{}", known = JSON.parse(had), tints = {};
  for (const { from, key, sizes } of pictures) {
    const missing = sizes.filter(({ out }) => !existsSync(out) || statSync(out).mtimeMs < statSync(from).mtimeMs);
    tints[key] = missing.length ? undefined : known[key];
    if (!tints[key]) {
      // The picture's main colour: all of it, as one pixel.
      const [r, g, b] = run("ffmpeg", ["-v", "error", "-i", from, "-vf", "scale=1:1", "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]);
      tints[key] = "#" + [r, g, b].map((c) => c.toString(16).padStart(2, "0")).join("");
    }
    for (const { width, out } of missing) {
      const png = `${out}.png`;
      // Never wider than the original: a small picture is not blown up.
      run("ffmpeg", ["-v", "error", "-y", "-i", from, "-vf", `scale='min(${width},iw)':-2`, "-frames:v", "1", png]);
      run("cwebp", ["-quiet", "-q", "80", png, "-o", out]);
      run("rm", [png]);
    }
  }
  const now = JSON.stringify(tints, null, 1) + "\n";
  if (now !== had) writeFileSync(said, now);
}

async function push() {
  const lacks = pictures.flatMap(({ sizes }) => sizes).find(({ out }) => !existsSync(out));
  if (lacks) throw new Error(`${lacks.out} is not there: node examples/omnichannel/media.mjs make`);
  const reachable = () => fetch(ENDPOINT).then((r) => r.status < 500, () => false);
  for (let i = 0; !(await reachable()); i++) {
    if (i === 300) throw new Error(`the bucket's store does not answer at ${ENDPOINT}`);
    await new Promise((r) => setTimeout(r, 100));
  }
  const bucket = await fetch(`${ENDPOINT}/${BUCKET}`, { method: "PUT" });
  if (bucket.status >= 300 && bucket.status !== 409) throw new Error(`could not make the bucket: HTTP ${bucket.status}`);
  let sent = 0, bytes = 0;
  for (const { key, sizes } of pictures) for (const { width, out } of sizes) {
    const body = readFileSync(out);
    const put = await fetch(`${ENDPOINT}/${BUCKET}/${key}-${width}.webp`, { method: "PUT", body, headers: { "content-type": "image/webp", "cache-control": "public, max-age=31536000, immutable" } });
    if (put.status >= 300) throw new Error(`could not upload ${key}-${width}.webp: HTTP ${put.status}`);
    sent++; bytes += body.length;
  }
  console.log(`${sent} pictures (${(bytes / 1e6).toFixed(1)} MB) are in the bucket ${BUCKET}`);
}

await ({ make, push }[process.argv[2]] ?? (() => { console.error("usage: node examples/omnichannel/media.mjs make | push"); process.exit(2); }))();
