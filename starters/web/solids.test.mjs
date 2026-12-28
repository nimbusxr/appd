// The solids of a `scene`: is an outline cut into triangles right, is a thing where it was said to be, and is what is pressed what one sees?
import test from "node:test";
import assert from "node:assert/strict";
import { cut, made, meets, mesh, sides } from "./src/solids.ts";

const area = (points) => Math.abs(points.reduce((sum, [x, y], i) => { const [u, v] = points[(i + 1) % points.length]; return sum + x * v - u * y; }, 0) / 2);
const covered = (cuts) => { let sum = 0; for (let i = 0; i < cuts.length; i += 3) sum += area(cuts.slice(i, i + 3)); return sum; };
const near = (a, b) => b.forEach((v, i) => assert.ok(Math.abs(v - a[i]) < 1e-6, `${a} is not ${b}`));
const INK = [0, 0, 0, 1], CORNER = [[-6, -4], [6, -4], [6, 4], [0, 4], [0, 1], [-6, 1]];

test("an outline is covered once, whichever way round it is said and however it is bent", () => {
  assert.equal(covered(cut(CORNER)), area(CORNER));
  assert.equal(covered(cut([...CORNER].reverse())), area(CORNER));
  let seed = 7; const some = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let n = 0; n < 500; n++) {
    const corners = 3 + Math.floor(some() * 30), star = Array.from({ length: corners }, (_, i) => { const far = 0.2 + some(), at = (i / corners) * 2 * Math.PI; return [Math.cos(at) * far, Math.sin(at) * far]; });
    assert.ok(Math.abs(covered(cut(star)) - area(star)) < 1e-9);
  }
});
test("an outline that crosses itself ends, whatever is drawn of it", () => { cut([[0, 0], [1, 1], [1, 0], [0, 1]]); cut([[0, 0], [0, 0], [0, 0]]); });

test("a number turns around the upright axis, against the clock as seen from above", () => {
  const [wide] = sides(made({ box: { size: [2, 1, 1] }, rotate: 90 }, INK)[0].is);
  near(wide, [0, 0, -2]);
});
test("three numbers turn around z first, then x, and the upright axis last", () => {
  // It lies along x, and is turned like everything else after that.
  const [, high] = sides(made({ cylinder: { radius: 1, height: 3 }, rotate: [0, 90, 90] }, INK)[0].is);
  near(high, [0, 0, 3]);
});
test("a line goes from point to point, and in dashes no further than its end", () => {
  const way = { points: [[0, 0, 0], [3, 0, 0], [3, 4, 0]], width: 0.1 }, whole = made({ line: way }, INK), dashes = made({ line: { ...way, dash: 1 } }, INK);
  near(sides(whole[0].is)[1], [3, 0, 0]); near(whole[2].is, [3, 2, 0]);
  assert.equal(dashes.length, 5); near(dashes[1].is, [2, 0, 0]);
  for (const { is } of dashes) { const [, long] = sides(is); assert.ok(is[0] + Math.abs(long[0]) / 2 <= 3 + 1e-6 && is[1] + Math.abs(long[1]) / 2 <= 4 + 1e-6); }
});
test("what is pressed is the outline itself, and not what is beside it", () => {
  const [floor] = made({ shape: { points: CORNER, height: 0.2 }, at: [10, 0, 0] }, INK), down = (x, z) => meets(floor, mesh(floor.mesh), [x, 5, z], [0, -1, 0]);
  assert.ok(Math.abs(down(13, 3) - 4.9) < 1e-6); assert.equal(down(7, 3), Infinity); assert.equal(down(17, 0), Infinity);
});
test("a kind that nobody knows is nothing, and what lacks its numbers does no harm", () => {
  assert.equal(made({ model: { source: "chair.glb" } }, INK), null);
  assert.deepEqual(made({ shape: {} }, INK), []); assert.deepEqual(made({ line: {} }, INK), []);
  for (const { is } of made({ box: {}, at: ["here"], rotate: null }, INK)) assert.ok(is.every(Number.isFinite));
});
