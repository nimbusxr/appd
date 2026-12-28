// Two texts line by line: what is said to be new, gone or the same gives both of them back.
import { deepStrictEqual, strictEqual } from "node:assert";
import { test } from "node:test";
import { differ } from "./differ.ts";

const marks = { new: "+", gone: "-" };
const said = (was, is) => differ([...was], [...is], (line) => line).map((t) => `${marks[t.how] ?? ""}${t.line}`).join(" ");

test("only what is another way is marked", () => {
  strictEqual(said("abc", "abc"), "a b c");
  strictEqual(said("abc", "abxc"), "a b +x c");
  strictEqual(said("abc", "ac"), "a -b c");
  strictEqual(said("abc", "axc"), "a -b +x c");
  strictEqual(said("", "ab"), "+a +b");
  strictEqual(said("ab", ""), "-a -b");
});

test("without what is new it is the first text, and without what is gone the second", () => {
  // (Few letters, so that many lines are alike; the same numbers each time.)
  let n = 7;
  const any = (most) => (n = (n * 48271) % 2147483647) % most, text = () => Array.from({ length: any(30) }, () => "abcd"[any(4)]);
  for (let i = 0; i < 2000; i++) {
    const was = text(), is = text(), told = differ(was, is, (line) => line);
    deepStrictEqual(told.filter((t) => t.how !== "new").map((t) => t.line), was);
    deepStrictEqual(told.filter((t) => t.how !== "gone").map((t) => t.line), is);
  }
});

test("texts that have thousands of lines and nothing in common are told all the same", () => {
  const was = Array.from({ length: 3000 }, (_, i) => `was ${i}`), is = Array.from({ length: 3000 }, (_, i) => `is ${i}`), told = differ(was, is, (line) => line);
  strictEqual(told.length, 6000);
  strictEqual(told.filter((t) => t.how === "gone").length, 3000);
});
