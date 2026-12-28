// The solids of a `scene`, as triangles, and where they stand: numbers only, nothing of a page. Metres, y is up, and what is turned turns right-handed.

export type At = [number, number, number];
/** Its corners, three for each triangle, inside a cube that is one metre wide: for each where it is, and which way the surface looks there. */
export type Mesh = Float32Array;
/** A solid: which mesh, and `is`: where its middle is, how large it is, how it is turned (degrees), and its colour, 13 numbers. */
export interface Solid { mesh: string; is: number[]; key?: string }

type Flat = readonly [number, number];
const across = (a: Flat, b: Flat, c: Flat): number => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const area = (points: readonly Flat[]): number => points.reduce((sum, [x, y], i) => { const [u, v] = points[(i + 1) % points.length]!; return sum + x * v - u * y; }, 0) / 2;

/** An outline without holes, cut into triangles, an ear at a time. */
export function cut(outline: readonly Flat[]): Flat[] {
  const left = area(outline) < 0 ? [...outline].reverse() : [...outline], all: Flat[] = [];
  for (let i = 0, tried = 0; left.length > 2 && tried <= left.length;) {
    const n = left.length, at = i % n, a = left[(at + n - 1) % n]!, b = left[at]!, c = left[(at + 1) % n]!, turns = across(a, b, c);
    if (turns < 0 || (turns > 0 && left.some((p) => p !== a && p !== b && p !== c && across(a, b, p) > 0 && across(b, c, p) > 0 && across(c, a, p) > 0))) { i++; tried++; continue; }
    if (turns) all.push(a, b, c);
    left.splice(at, 1); i = at; tried = 0;
  }
  return all;
}
/** An outline pulled up, one metre high. `round`: its side is one surface, without edges. */
function pulled(outline: readonly Flat[], round = false): Mesh {
  const all: number[] = [], points = area(outline) < 0 ? [...outline].reverse() : outline;
  points.forEach((a, i) => {
    const b = points[(i + 1) % points.length]!, long = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, side: Flat = [(b[1] - a[1]) / long, (a[0] - b[0]) / long], [from, to] = round ? [a, b] : [side, side];
    for (const [p, y, n] of [[a, -0.5, from], [b, -0.5, to], [b, 0.5, to], [a, -0.5, from], [b, 0.5, to], [a, 0.5, from]] as const) all.push(p[0], y, p[1], n[0], 0, n[1]);
  });
  for (const up of [1, -1]) for (const [x, z] of cut(points)) all.push(x, up / 2, z, 0, up, 0);
  return new Float32Array(all);
}
function ball(): Mesh {
  const all: number[] = [], point = (i: number, j: number): At => { const a = (i * Math.PI) / 12, b = (j * Math.PI) / 12; return [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)]; };
  for (let i = 0; i < 12; i++) for (let j = 0; j < 24; j++) for (const [u, v] of [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]] as const) { const p = point(i + u, j + v); all.push(...p.map((v) => v / 2), ...p); }
  return new Float32Array(all);
}
const known: Record<string, () => Mesh> = {
  box: () => pulled([[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]),
  cylinder: () => pulled(Array.from({ length: 32 }, (_, i): Flat => [Math.cos((i * Math.PI) / 16) / 2, Math.sin((i * Math.PI) / 16) / 2]), true),
  sphere: ball,
};
/** The mesh of that name: one of the three above, or the outline itself as text. */
export const mesh = (name: string): Mesh => (Object.hasOwn(known, name) ? known[name]!() : pulled(JSON.parse(name)));

const DEGREE = Math.PI / 180;
/** Its three sides, as long as it is wide, high and deep: turned around z first, then x, and the upright axis last. */
export function sides(is: readonly number[]): [At, At, At] {
  const [, , , w, h, d, ...turn] = is as [number, number, number, number, number, number, number, number, number], [x, y, z] = [turn[0]! * DEGREE, turn[1]! * DEGREE, turn[2]! * DEGREE];
  const [sx, cx, sy, cy, sz, cz] = [Math.sin(x), Math.cos(x), Math.sin(y), Math.cos(y), Math.sin(z), Math.cos(z)];
  return [[(cy * cz + sy * sx * sz) * w, cx * sz * w, (cy * sx * sz - sy * cz) * w], [(sy * sx * cz - cy * sz) * h, cx * cz * h, (sy * sz + cy * sx * cz) * h], [sy * cx * d, -sx * d, cy * cx * d]];
}
const num = (v: unknown, or = 0): number => (typeof v === "number" && Number.isFinite(v) ? v : or);
const at = (v: any): At => [num(v?.[0]), num(v?.[1]), num(v?.[2])];

/** What a thing is made of, or nothing where nobody here knows its kind. */
export function made(thing: any, rgba: readonly number[]): Solid[] | null {
  const [x, y, z] = at(thing.at), turn = Array.isArray(thing.rotate) ? at(thing.rotate) : [0, num(thing.rotate), 0], { box, sphere, cylinder, shape, line } = thing;
  // (What has no height at all has no side to look at either.)
  const one = (mesh: string, size: number[], middle: At = [x, y, z], turned = turn): Solid => ({ mesh, is: [...middle, ...size.map((v) => Math.max(Math.abs(v), 1e-3)), ...turned, ...rgba], key: thing.key });
  if (box) return [one("box", at(box.size))];
  if (sphere) { const wide = 2 * num(sphere.radius); return [one("sphere", [wide, wide, wide])]; }
  if (cylinder) { const wide = 2 * num(cylinder.radius); return [one("cylinder", [wide, num(cylinder.height), wide])]; }
  if (shape) {
    const points: Flat[] = (Array.isArray(shape.points) ? shape.points : []).map((p: any) => [num(p?.[0]), num(p?.[1])]);
    if (points.length < 3) return [];
    const [xs, zs] = [points.map(([v]) => v), points.map(([, v]) => v)], [left, back] = [Math.min(...xs), Math.min(...zs)], [w, d] = [Math.max(...xs) - left || 1, Math.max(...zs) - back || 1];
    const here = one(JSON.stringify(points.map(([u, v]) => [+((u - left) / w - 0.5).toFixed(5), +((v - back) / d - 0.5).toFixed(5)])), [w, num(shape.height), d]), [a, , c] = sides([0, 0, 0, 1, 1, 1, ...turn]), [u, v] = [left + w / 2, back + d / 2];
    here.is.splice(0, 3, x + a[0] * u + c[0] * v, y + a[1] * u + c[1] * v, z + a[2] * u + c[2] * v);
    return [here];
  }
  if (line) {
    const points: At[] = (Array.isArray(line.points) ? line.points : []).map(at), wide = num(line.width, 0.05), dash = num(line.dash), all: Solid[] = [];
    points.forEach((from, i) => {
      if (!dash && i && i < points.length - 1) all.push(one("sphere", [wide, wide, wide], [x + from[0], y + from[1], z + from[2]], [0, 0, 0]));
      const to = points[i + 1]; if (!to) return;
      const way = to.map((v, n) => v - from[n]!) as At, long = Math.hypot(...way), step = dash > 0 ? Math.max(dash * 1.5, long / 1000) : long;
      for (let begun = 0; begun < long; begun += step) {
        const part = Math.min(dash || long, long - begun), [u, v, w] = way.map((v, n) => from[n]! + (v / long) * (begun + part / 2)) as At;
        all.push(one("cylinder", [wide, part, wide], [x + u, y + v, z + w], [Math.acos(way[1] / long) / DEGREE, Math.atan2(way[0], way[2]) / DEGREE, 0]));
      }
    });
    return all;
  }
  return null;
}
/** How far along the way from `eye` it meets the solid first, or never. */
export function meets({ is }: Solid, mesh: Mesh, eye: At, way: At): number {
  const of = sides(is), into = (v: readonly number[]): At => of.map((side) => (side[0] * v[0]! + side[1] * v[1]! + side[2] * v[2]!) / (side[0] ** 2 + side[1] ** 2 + side[2] ** 2)) as At;
  const o = into(eye.map((v, i) => v - is[i]!)), d = into(way), dot = (a: At, b: At): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], times = (a: At, b: At): At => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  let first = Infinity;
  for (let i = 0; i < mesh.length; i += 18) {
    const [a, b, c] = [0, 6, 12].map((n) => [mesh[i + n], mesh[i + n + 1], mesh[i + n + 2]] as At) as [At, At, At], ab = b.map((v, n) => v - a[n]!) as At, ac = c.map((v, n) => v - a[n]!) as At, ao = o.map((v, n) => v - a[n]!) as At;
    const p = times(d, ac), all = dot(ab, p); if (Math.abs(all) < 1e-12) continue;
    const q = times(ao, ab), u = dot(ao, p) / all, v = dot(d, q) / all, t = dot(ac, q) / all;
    if (u >= 0 && v >= 0 && u + v <= 1 && t > 0 && t < first) first = t;
  }
  return first;
}
