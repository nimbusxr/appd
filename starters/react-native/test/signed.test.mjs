// The question before the phone signs something for somebody, and the code that holds a text up. `node --test starters/react-native/test/signed.test.mjs`
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { test } from "node:test";
import { createElement } from "react";
import { over, shows } from "../../../sdk/react-native/test/phone.mjs";

const asked = [], drawn = [];
Object.assign(phone, { Alert: { alert: (title, words, answers, more) => asked.push({ words: `${title}${words}`, no: answers[0].onPress, yes: answers[1].onPress, back: more.onDismiss }) } });
globalThis.draws = (d) => drawn.push(d);
registerHooks({ resolve: (name, context, next) => (name === "@nimbusxr/appd-react-native" ? next(new URL("../../../sdk/react-native/src/index.ts", import.meta.url).href, context)
  : name === "react-native-svg" ? { url: "data:text/javascript,export default ({ children }) => children; export const Path = ({ d }) => { globalThis.draws(d); return null; };", shortCircuit: true } : next(name, context)) });
const { agree } = await import("../src/agree.ts"), { Code } = await import("../src/code.tsx"), asks = agree({ yes: "I agree", no: "Not now" });
const wait = (ms) => new Promise((then) => setTimeout(then, ms));

test("a yes is one, a no and the way back are not", async () => {
  for (const [answer, is] of [["yes", true], ["no", false], ["back", false]]) { const says = asks("Hand back Emma"), question = asked.pop(); assert.equal(question.words, "Hand back Emma"); await wait(550); question[answer](); assert.equal(await says, is, answer); }
});
test("what is tapped at once is no answer: it asks again", async () => {
  let said; void asks("Hand back Emma").then((is) => { said = is; }); for (const answer of ["yes", "no"]) { asked.pop()[answer](); await over(); assert.equal(said, undefined); assert.equal(asked.length, 1); }
  await wait(550); asked.pop().yes(); await over(); assert.equal(said, true);
});
test("a code is drawn for a text, and none where there is no text or too much of it", async (t) => {
  const panel = await shows(t, [{ piece: { name: "code", says: { text: { $value: "code" }, below: { text: { value: "Hold it up" } } } } }], { pieces: { code: (told) => createElement(Code, told) } });
  assert.deepEqual(drawn, []); panel.put("code", "APPD1:ABC"); await over(); assert.match(drawn.at(-1), /^M4 4h7v1h-7z/);
  drawn.length = 0; panel.put("code", "A".repeat(4400)); await over(); assert.deepEqual(drawn, []);
});
