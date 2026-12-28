// A code to be read with a camera: the squares of a QR code of some text (ISO/IEC 18004), as rows
// of "1" and "0". The text goes in as bytes, or closer together where it has only the letters for that, with the medium of the
// four levels of correction: up to 15 in 100 of it may be dirty or covered. With the lowest it is 7 in 100 and fewer squares,
// for a long text on a screen. The structure follows Project Nayuki's QR Code
// generator (MIT), whose tables these are; qr.test.mjs compares the two.
const MEDIUM = { level: 0, perBlock: [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28], blocks: [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49] };
const LOW = { level: 1, perBlock: [7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30], blocks: [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25] };
/** The letters of which two go into eleven bits. */
const CLOSE = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
const MASKS: ((x: number, y: number) => boolean)[] = [
  (x, y) => (x + y) % 2 === 0, (_, y) => y % 2 === 0, (x) => x % 3 === 0, (x, y) => (x + y) % 3 === 0,
  (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2 === 0, (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0, (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0, (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0,
];

const times = (x: number, y: number) => { let z = 0; for (let i = 7; i >= 0; i--) { z = (z << 1) ^ ((z >>> 7) * 0x11d); z ^= ((y >>> i) & 1) * x; } return z; };
function correction(data: number[], degree: number): number[] {
  const divisor = Array(degree).fill(0); divisor[degree - 1] = 1;
  for (let i = 0, root = 1; i < degree; i++, root = times(root, 2)) for (let j = 0; j < degree; j++) divisor[j] = times(divisor[j], root) ^ (j + 1 < degree ? divisor[j + 1] : 0);
  const rest = Array(degree).fill(0);
  for (const b of data) { const factor = b ^ rest.shift(); rest.push(0); divisor.forEach((d, i) => { rest[i] ^= times(d, factor); }); }
  return rest;
}
/** How many modules carry data, in one of this version's size. */
function room(version: number): number {
  let all = (16 * version + 128) * version + 64;
  if (version >= 2) { const n = Math.floor(version / 7) + 2; all -= (25 * n - 10) * n - 55; if (version >= 7) all -= 36; }
  return all;
}

/** The rows of a QR code of `text`; none, if it is more than one can hold. `low`: with the least correction, for a long text on a screen. */
export function qr(text: string, low = false): string[] {
  const { level, perBlock, blocks: many } = low ? LOW : MEDIUM, close = !!text && [...text].every((letter) => CLOSE.includes(letter));
  const said = close ? [...text].map((letter) => CLOSE.indexOf(letter)) : [...new TextEncoder().encode(text)], long = close ? Math.floor(said.length / 2) * 11 + (said.length % 2) * 6 : said.length * 8;
  const holds = (version: number) => Math.floor(room(version) / 8) - perBlock[version - 1] * many[version - 1];
  let version = 1;
  const counts = () => (close ? (version < 10 ? 9 : version < 27 ? 11 : 13) : version < 10 ? 8 : 16);
  while (version <= 40 && 4 + counts() + long > holds(version) * 8) version++;
  if (version > 40) return [];

  // The text as bits, filled up; in blocks, each with its correction, one after the other.
  const bits: number[] = [], add = (value: number, n: number) => { for (let i = n - 1; i >= 0; i--) bits.push((value >>> i) & 1); }, capacity = holds(version) * 8;
  add(close ? 2 : 4, 4); add(said.length, counts());
  if (close) for (let i = 0; i < said.length; i += 2) { if (i + 1 < said.length) add(said[i] * 45 + said[i + 1], 11); else add(said[i], 6); } else for (const b of said) add(b, 8);
  add(0, Math.min(4, capacity - bits.length)); add(0, (8 - (bits.length % 8)) % 8);
  for (let pad = 0xec; bits.length < capacity; pad ^= 0xec ^ 0x11) add(pad, 8);
  const bytes = Array.from({ length: bits.length / 8 }, (_, i) => bits.slice(i * 8, i * 8 + 8).reduce((v, b) => (v << 1) | b, 0));
  const count = many[version - 1], degree = perBlock[version - 1], whole = Math.floor(room(version) / 8), short = count - (whole % count), size = Math.floor(whole / count) - degree;
  const blocks: { data: number[]; more: number[] }[] = [];
  for (let i = 0, at = 0; i < count; i++) { const n = size + (i < short ? 0 : 1), data = bytes.slice(at, at + n); at += n; blocks.push({ data, more: correction(data, degree) }); }
  const all: number[] = [];
  for (let i = 0; i <= size; i++) for (const b of blocks) if (i < b.data.length) all.push(b.data[i]);
  for (let i = 0; i < degree; i++) for (const b of blocks) all.push(b.more[i]);

  // What is the same in every code of this size: how a camera finds it, and which way up it is.
  const n = version * 4 + 17, dark = Array.from({ length: n }, () => Array<boolean>(n).fill(false)), fixed = dark.map((row) => row.map(() => false));
  const set = (x: number, y: number, on: boolean) => { dark[y][x] = on; fixed[y][x] = true; };
  for (let i = 0; i < n; i++) { set(6, i, i % 2 === 0); set(i, 6, i % 2 === 0); }
  for (const [cx, cy] of [[3, 3], [n - 4, 3], [3, n - 4]]) for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) {
    const x = cx + dx, y = cy + dy, far = Math.max(Math.abs(dx), Math.abs(dy));
    if (x >= 0 && x < n && y >= 0 && y < n) set(x, y, far !== 2 && far !== 4);
  }
  if (version > 1) {
    const lined = Math.floor(version / 7) + 2, step = Math.floor((version * 8 + lined * 3 + 5) / (lined * 4 - 4)) * 2, at = [6];
    for (let i = lined - 2; i >= 0; i--) at.push(n - 7 - i * step);
    at.forEach((x, i) => at.forEach((y, j) => {
      if ((i === 0 && j === 0) || (i === 0 && j === lined - 1) || (i === lined - 1 && j === 0)) return;
      for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) set(x + dx, y + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
    }));
  }
  if (version >= 7) {
    let rest = version; for (let i = 0; i < 12; i++) rest = (rest << 1) ^ ((rest >>> 11) * 0x1f25);
    const said = (version << 12) | rest;
    for (let i = 0; i < 18; i++) { const on = ((said >>> i) & 1) === 1, a = n - 11 + (i % 3), b = Math.floor(i / 3); set(a, b, on); set(b, a, on); }
  }
  // Which mask it is, twice, with the level of correction in the two bits before it.
  const format = (which: number) => {
    const mask = (level << 3) | which; let rest = mask; for (let i = 0; i < 10; i++) rest = (rest << 1) ^ ((rest >>> 9) * 0x537);
    const said = ((mask << 10) | rest) ^ 0x5412, bit = (i: number) => ((said >>> i) & 1) === 1;
    for (let i = 0; i <= 5; i++) set(8, i, bit(i));
    set(8, 7, bit(6)); set(8, 8, bit(7)); set(7, 8, bit(8));
    for (let i = 9; i < 15; i++) set(14 - i, 8, bit(i));
    for (let i = 0; i < 8; i++) set(n - 1 - i, 8, bit(i));
    for (let i = 8; i < 15; i++) set(8, n - 15 + i, bit(i));
    set(8, n - 8, true);
  };
  format(0);

  // The bits, up and down two columns at a time from the right.
  let i = 0;
  for (let right = n - 1; right >= 1; right -= 2) {
    if (right === 6) right = 5;
    for (let v = 0; v < n; v++) for (let j = 0; j < 2; j++) {
      const x = right - j, y = ((right + 1) & 2) === 0 ? n - 1 - v : v;
      if (!fixed[y][x] && i < all.length * 8) { dark[y][x] = ((all[i >>> 3] >>> (7 - (i & 7))) & 1) === 1; i++; }
    }
  }
  const flip = (mask: number) => { for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (!fixed[y][x] && MASKS[mask](x, y)) dark[y][x] = !dark[y][x]; };
  let best = 0, least = Infinity;
  for (let mask = 0; mask < 8; mask++) { format(mask); flip(mask); const bad = penalty(dark); if (bad < least) { best = mask; least = bad; } flip(mask); }
  format(best); flip(best);
  return dark.map((row) => row.map((on) => (on ? "1" : "0")).join(""));
}

/** How hard it would be to read: runs of one colour, blocks of it, and what looks like a corner. */
function penalty(dark: boolean[][]): number {
  const n = dark.length; let sum = 0;
  for (const turned of [false, true]) for (let a = 0; a < n; a++) {
    const at = (b: number) => (turned ? dark[b][a] : dark[a][b]);
    let colour = false, run = 0; const runs = [0, 0, 0, 0, 0, 0, 0];
    const push = (length: number) => { if (runs[0] === 0) length += n; runs.pop(); runs.unshift(length); };
    const corners = () => { const m = runs[1], core = m > 0 && runs[2] === m && runs[3] === m * 3 && runs[4] === m && runs[5] === m; return (core && runs[0] >= m * 4 && runs[6] >= m ? 1 : 0) + (core && runs[6] >= m * 4 && runs[0] >= m ? 1 : 0); };
    for (let b = 0; b < n; b++) {
      if (at(b) === colour) { run++; if (run === 5) sum += 3; else if (run > 5) sum++; }
      else { push(run); if (!colour) sum += corners() * 40; colour = at(b); run = 1; }
    }
    if (colour) { push(run); run = 0; }
    push(run + n); sum += corners() * 40;
  }
  for (let y = 0; y < n - 1; y++) for (let x = 0; x < n - 1; x++) if (dark[y][x] === dark[y][x + 1] && dark[y][x] === dark[y + 1][x] && dark[y][x] === dark[y + 1][x + 1]) sum += 3;
  const on = dark.flat().filter(Boolean).length;
  return sum + (Math.ceil(Math.abs(on * 20 - n * n * 10) / (n * n)) - 1) * 10;
}
