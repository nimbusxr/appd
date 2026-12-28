// What a component may say of how something looks, and nothing besides: node sdk/web/test/look.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { colour, css, dress } from "../blocks/look.ts";

test("a length is a number, and the narrower word counts, whichever comes first", () => {
  assert.equal(css({ paddingLeft: 4, padding: 16, paddingX: 8 }), "padding:16px;padding-inline:8px;padding-left:4px;");
  assert.equal(css({ height: "100%", padding: null, gap: "2px", opacity: NaN }), "");
});
test("a width can be a share of what it stands in, and gives way where there is no room", () => {
  assert.equal(css({ width: "80%" }), "width:80%;");
  assert.equal(css({ width: 80 }), "width:80px;flex-shrink:0;");
  assert.equal(css({ width: "50%", left: 0, right: 0 }), "width:50%;left:0px;right:0px;position:absolute;grid-area:auto;");
  assert.equal(["0%", "101%", "33.3%", "-5%", "080%", "80", "80 %", "80vw", "calc(100% - 8px)", "100%;color:red"].map((width) => css({ width })).join(""), "");
  assert.equal(css({ height: "50%", minWidth: "50%", maxWidth: "50%", gap: "5%", padding: "5%" }), "");
});
test("letters grow with what the person has set", () => assert.equal(css({ fontSize: 24 }), "font-size:1.5rem;"));
test("a style of letters says what nothing beside it says", () => {
  assert.match(css({ textStyle: "headline", fontWeight: 800 }), /font-size:1.0625rem;font-weight:800;/);
  assert.match(css({ textStyle: "headline" }, { headline: { fontSize: 32 } }), /font-size:2rem;font-weight:600;/);
  assert.equal(css({ textStyle: "constructor" }), "");
});
test("a colour is a number, a word of the theme, or a pair of these", () => {
  assert.equal(colour("#1b3a4b"), "#1b3a4b");
  assert.equal(colour("brand"), "var(--brand)");
  assert.equal(colour("light-dark(#ffffff, brand)"), "light-dark(#ffffff,var(--brand))");
  assert.match(colour("ink"), /^var\(--ink,light-dark\(/);
});
test("a page wears the theme's colours, and takes off what the next theme does not say", () => {
  const says = new Map(), sets = [], style = { getPropertyValue: (word) => says.get(word) ?? "", setProperty: (word, value) => { sets.push(word); says.set(word, value); }, removeProperty: (word) => says.delete(word) };
  const page = { style }, worn = () => Object.fromEntries(says);
  style.setProperty("--mine", "1");
  dress(page, { accent: undefined, paper: "#fbf3e4", ink: "light-dark(#222222, #eeeeee)", soft: "red;position:fixed", textStyle: { title: { fontSize: 30 } } });
  assert.deepEqual(worn(), { "--mine": "1", "--paper": "#fbf3e4", "--ink": "light-dark(#222222,#eeeeee)" });
  sets.length = 0;
  dress(page, { accent: "#7a2e1d", paper: "#fbf3e4" });
  assert.deepEqual([worn(), sets], [{ "--mine": "1", "--paper": "#fbf3e4", "--accent": "#7a2e1d" }, ["--accent"]], "what is as it was is not said again");
  dress(page, undefined);
  assert.deepEqual(worn(), { "--mine": "1" });
  // (A component that says no look may say so with null: what it draws is drawn all the same.)
  dress(page, { accent: "#7a2e1d" }); dress(page, null);
  assert.deepEqual(worn(), { "--mine": "1" });
});
test("what is no colour, number or word is left out, and says nothing else either", () => {
  const evil = "red;position:fixed;inset:0";
  for (const one of [evil, "url(//elsewhere)", "#12345", "var(--x)", "light-dark(red;x, #fff)", "expression(1)", {}, [], 7]) assert.equal(colour(one), "");
  assert.equal(css({ background: evil, alignItems: evil, fontFamily: evil, width: evil, gradient: { colors: [evil] }, boxShadow: { color: evil }, constructor: "x", display: "none", position: evil }), "");
});
test("what is placed by two edges is as large as what is between them", () => {
  assert.equal(css({ left: 10, right: 6 }), "left:10px;right:6px;position:absolute;grid-area:auto;width:calc(100% - 16px);");
  assert.equal(css({ left: 10, right: 6, width: 40 }), "width:40px;left:10px;right:6px;flex-shrink:0;position:absolute;grid-area:auto;");
});
