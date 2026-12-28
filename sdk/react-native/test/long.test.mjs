// How long a line is, with lines whose length one can work out. `node --test sdk/react-native/test/`
import assert from "node:assert/strict";
import { test } from "node:test";
import { long } from "../src/long.ts";

const near = (d, is) => assert.ok(Math.abs(long(d) - is) < is * 0.001 + 1e-9, `${d}: ${long(d)}, and not ${is}`);

test("straight lines, there and back", () => { near("M0 0L3 4", 5); near("M0 0h10v10h-10z", 40); near("m1 1 3 4 3 4", 10); near("M10-5L10 5", 10); });
test("a circle, of two arcs, also with nothing between its flags", () => { near("M18 2a16 16 0 0 1 0 32a16 16 0 0 1 0-32", 32 * Math.PI); near("M0 0a5 5 0 1110 0", 5 * Math.PI); });
test("a quarter of a circle, turned, and one whose radius is too small", () => { near("M10 0A10 10 30 0 1 0 10", 5 * Math.PI); near("M0 0A1 1 0 0 1 10 0", 5 * Math.PI); });
test("curves", () => { near("M0 0C0 5.522847 4.477153 10 10 10", 5 * Math.PI); near("M0 0Q5 0 10 0T20 0", 20); near("M0 0C0 0 10 0 10 0S20 0 20 0", 20); });
test("a line that nobody can read has no length", () => { assert.equal(long(""), 0); assert.equal(long("X"), 0); });
