// Where a link leads, and where none does. `node --test sdk/react-native/test/link.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { led } from "../src/link.ts";

const DESK = "https://library.example/library/main/desk", link = (at, more = "") => `appd-library://open?at=${at}${more}`;

test("a link leads to a screen of what the app shows", () => {
  for (const said of [link(`${DESK}/book/42`), link(encodeURIComponent(`${DESK}/book/42`)), `${DESK}/book/42`, `${DESK}/book/42?from=mail#top`, "HTTPS://Library.example/library/main/desk/book/42"]) assert.deepEqual(led(said, DESK), { at: DESK, place: "book/42" }, said);
  assert.deepEqual(led(link(DESK), DESK), { at: DESK, place: "" });
  assert.deepEqual(led(`${DESK}/book/50%25%20%2F%20half`, DESK), { at: DESK, place: "book/50%25%20%2F%20half" });
});
test("and nowhere else", () => {
  for (const at of ["https://elsewhere.example/library/main/desk/book/42", "https://library.example@elsewhere.example/library/main/desk", "https://library.example\\@elsewhere.example/library/main/desk", "http://library.example/library/main/desk",
    "https://library.example/other/main/desk", `${DESK}/../../../other`, `${DESK}/%2e%2e/%2E%2E/loans`, "https://library.example/library/main", "book/42", "file:///library/main/desk", "", "%"]) {
    assert.equal(led(link(at), DESK), undefined, at);
    if (/^http/.test(at)) assert.equal(led(at, DESK, true), undefined, at);
  }
  for (const said of ["appd-library://open", "appd-library:", ""]) assert.equal(led(said, DESK, true), undefined, said);
});
test("in an app that is still worked on it opens any shell, unless it asks to be taken as anywhere else", () => {
  const other = "http://localhost:8784/trial/main/desk";
  assert.deepEqual(led(link(`${other}/question`), DESK, true), { at: other, place: "question" });
  assert.deepEqual(led(link("http://localhost:8784/@desk-1/trial/main/desk/question"), DESK, true), { at: "http://localhost:8784/@desk-1/trial/main/desk", place: "question" });
  assert.equal(led(link(`${other}/question`, "&as=released"), DESK, true), undefined);
  assert.equal(led(link(`${other}/question`), DESK), undefined);
  assert.deepEqual(led(link(`${DESK}/book/42`, "&as=released"), DESK, true), { at: DESK, place: "book/42" });
  assert.equal(led(link("nowhere"), DESK, true), undefined);
});
