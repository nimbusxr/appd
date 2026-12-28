// How long a line is that SVG writes. (A browser takes a line for as long as one says, `pathLength`. react-native-svg does not, and a part of
// a line is so much of its length.)

const COUNTS: Record<string, number> = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 }, STEPS = 64;
const known = new Map<string, number>();

export function long(d: string): number {
  let all = known.get(d);
  if (all === undefined) { if (known.size > 200) known.clear(); known.set(d, all = measured(d)); }
  return all;
}
function measured(d: string): number {
  let x = 0, y = 0, x0 = 0, y0 = 0, sum = 0, px = 0, py = 0, was = "";
  /** To there, by way of all that lies between: as many short lines. */
  const by = (at: (t: number) => [number, number], steps = STEPS): void => { let a = x, b = y; for (let i = 1; i <= steps; i++) { const [c, e] = at(i / steps); sum += Math.hypot(c - a, e - b); a = c; b = e; } x = a; y = b; };
  for (const [, letter = "", rest = ""] of d.matchAll(/([a-z])([^a-df-z]*)/gi)) {
    const word = letter.toUpperCase(), own = letter !== word, count = COUNTS[word];
    if (count === undefined) break;
    // (The two that say which arc of an ellipse it is may stand without anything between them.)
    const numbers = word === "A" ? [...rest.matchAll(/([-+.\de]+)[\s,]+([-+.\de]+)[\s,]+([-+.\de]+)[\s,]+([01])[\s,]*([01])[\s,]*([-+]?[.\d]+(?:e[-+]?\d+)?)[\s,]*([-+]?[.\d]+(?:e[-+]?\d+)?)/gi)].flatMap((one) => one.slice(1).map(Number)) : (rest.match(/[-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?/gi) ?? []).map(Number);
    if (!count) { by(() => [x0, y0], 1); was = word; continue; }
    for (let i = 0; i + count <= numbers.length; i += count) {
      const n = numbers.slice(i, i + count) as number[], bx = own ? x : 0, dy = own ? y : 0, to = (at: number): [number, number] => [bx + n[at]!, dy + n[at + 1]!], fx = x, fy = y;
      if (word === "M" && !i) { [x, y] = to(0); [x0, y0] = [x, y]; }
      else if (word === "M" || word === "L") by(() => to(0), 1);
      else if (word === "H") by(() => [bx + n[0]!, fy], 1);
      else if (word === "V") by(() => [fx, dy + n[0]!], 1);
      else if (word === "C" || word === "S") {
        const [ax, ay] = word === "C" ? to(0) : "CS".includes(was) ? [2 * fx - px, 2 * fy - py] : [fx, fy], [cx, cy] = to(count - 4), [ex, ey] = to(count - 2);
        by((t) => { const u = 1 - t, [a, b, c, e] = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t]; return [a * fx + b * ax! + c * cx + e * ex, a * fy + b * ay! + c * cy + e * ey]; }); [px, py] = [cx, cy];
      } else if (word === "Q" || word === "T") {
        const [ax, ay] = word === "Q" ? to(0) : "QT".includes(was) ? [2 * fx - px, 2 * fy - py] : [fx, fy], [ex, ey] = to(count - 2);
        by((t) => { const u = 1 - t; return [u * u * fx + 2 * u * t * ax! + t * t * ex, u * u * fy + 2 * u * t * ay! + t * t * ey]; }); [px, py] = [ax!, ay!];
      } else by(arc(fx, fy, n, ...to(5)));
      was = word;
    }
  }
  return sum;
}
/** As SVG 2 works out the middle of an arc (its appendix B.2.4). */
function arc(x: number, y: number, [r1, r2, turn, large, sweep]: number[], ex: number, ey: number): (t: number) => [number, number] {
  let rx = Math.abs(r1!), ry = Math.abs(r2!);
  if (!rx || !ry || (x === ex && y === ey)) return (t) => [x + (ex - x) * t, y + (ey - y) * t];
  const phi = (turn! * Math.PI) / 180, cos = Math.cos(phi), sin = Math.sin(phi), a = (cos * (x - ex) + sin * (y - ey)) / 2, b = (-sin * (x - ex) + cos * (y - ey)) / 2, over = (a * a) / (rx * rx) + (b * b) / (ry * ry);
  if (over > 1) { rx *= Math.sqrt(over); ry *= Math.sqrt(over); }
  const [p, q, r, s] = [rx * rx, ry * ry, a * a, b * b], k = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, (p * q - p * s - q * r) / (p * s + q * r))), c = (k * rx * b) / ry, d = (-k * ry * a) / rx;
  const mx = cos * c - sin * d + (x + ex) / 2, my = sin * c + cos * d + (y + ey) / 2, begins = Math.atan2((b - d) / ry, (a - c) / rx);
  let goes = Math.atan2((-b - d) / ry, (-a - c) / rx) - begins;
  if (sweep && goes < 0) goes += 2 * Math.PI; else if (!sweep && goes > 0) goes -= 2 * Math.PI;
  return (t) => { const at = begins + goes * t, u = rx * Math.cos(at), v = ry * Math.sin(at); return [mx + cos * u - sin * v, my + sin * u + cos * v]; };
}
