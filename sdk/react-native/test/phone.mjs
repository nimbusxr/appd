// A phone that is made up, for tests of the real drawing: it shows nothing, and lays nothing out unless a test says how. What is on its screen is what was drawn there last.
import { transformSync } from "esbuild";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { createElement, useCallback, useEffect, useImperativeHandle, useLayoutEffect, useRef } from "react";

/** The field that is on the screen, and all that it was told since something was typed. */
export const typing = { field: undefined, told: [], urgent: (does) => does() };
/** All texts on the screen, how large a view is that is asked for its size and how far down it is, what wants to hear when it is laid out anew, and which view that is; where the page was scrolled to by the app; and what can be pressed, as it was drawn last. */
export const screen = { texts: new Set(), size: () => [390, 50], down: () => 0, laid: new Map(), scrolled: [], button: undefined };
/** What each view of the phone's own was told last, by its name. */
export const natives = {};
const draws = ({ children }) => (typeof children === "string" ? null : children ?? null);
const flat = (style) => (Array.isArray(style) ? Object.assign({}, ...style.map(flat)) : style || {});
/** What a view knows of itself and of those in it, as React Native has it from the browsers. */
const there = (it) => !it.up || (it.up.children.includes(it) && there(it.up)), all = new WeakMap(), view = (it) => all.get(it) ?? all.set(it, {
  get children() { return it.children.map(view); }, get isConnected() { return there(it); },
  getBoundingClientRect() { const top = (screen.seen ?? screen.down)(it); return { top, bottom: top + screen.size(it)[1] }; },
}).get(it);
const View = ({ ref, style, onLayout, children }) => {
  const its = useRef(null);
  useImperativeHandle(ref, () => Object.assign(view(its.current), { measureLayout: (_in, heard) => heard(0, screen.down(its.current), ...screen.size(its.current)), scrollTo: ({ y }) => screen.scrolled.push(y) }));
  useLayoutEffect(() => { if (!onLayout) return; screen.laid.set(onLayout, its.current); return () => void screen.laid.delete(onLayout); }, [onLayout]);
  return createElement("div", { ref: its, "data-lays": JSON.stringify(flat(style)) }, draws({ children }));
};
const Pressable = (told) => { useLayoutEffect(() => { screen.button = told; }); return createElement(View, told); };
/** Two views, as React Native has them: what is in sight, and in it all that there is. */
const ScrollView = ({ innerViewRef, horizontal, style, contentContainerStyle, onContentSizeChange, children, ...rest }) => {
  const way = { flexDirection: horizontal ? "row" : "column" }, long = useCallback(({ nativeEvent: { layout } }) => onContentSizeChange?.(layout.width, layout.height), [onContentSizeChange]);
  return createElement(View, { ...rest, style: [{ flexGrow: 1, flexShrink: 1, overflow: "scroll", ...way }, style] }, createElement(View, { ref: innerViewRef, style: [way, contentContainerStyle], onLayout: onContentSizeChange && long }, children));
};
const words = (it) => (Array.isArray(it) ? it.map(words).join("") : typeof it === "string" ? it : "");
const Text = ({ children }) => { const said = words(children); useEffect(() => { screen.texts.add(said); return () => void screen.texts.delete(said); }, [said]); return null; };
const TextInput = ({ value, onChangeText }) => { useLayoutEffect(() => { typing.told.push(value); }); typing.field = { value, types: (text) => { typing.told = []; typing.urgent(() => onChangeText(text)); } }; return null; };
export class Value {
  heard = new Set();
  setValue(value) { for (const one of [...this.heard]) one({ value }); }
  addListener(one) { this.heard.add(one); return one; }
  removeListener(one) { this.heard.delete(one); }
  interpolate() { return this; }
}
globalThis.phone = {
  TextInput, View, Text, Pressable, ScrollView, Modal: draws, GestureHandlerRootView: draws, Image: draws, Switch: draws,
  Animated: { Value, View, ScrollView, createAnimatedComponent: () => View, event: () => () => {} }, Easing: {}, Platform: { OS: "ios" }, PixelRatio: { get: () => 3 },
  StyleSheet: { create: (all) => all, absoluteFill: { position: "absolute", left: 0, top: 0, right: 0, bottom: 0 } }, codegenNativeComponent: (name) => (told) => { natives[name] = told; return createElement(View, told); }, codegenNativeCommands: () => ({}), processColor: (color) => color, useColorScheme: () => "light", useWindowDimensions: () => ({ width: 390, height: 844 }),
};
const LIBRARIES = /^(react-native$|react-native-|@react-native-)/, NOTHING = ["default", "Svg", "Path", "MenuView", "DateTimePickerAndroid", "Gesture", "GestureDetector", "usePanGesture"];
registerHooks({
  resolve: (name, context, next) => (LIBRARIES.test(name) ? { url: `data:text/javascript,const nothing = () => null; export const { ${Object.keys(phone)} } = globalThis.phone; export { ${NOTHING.map((one) => `nothing as ${one}`)} };`, shortCircuit: true } : next(name, context)),
  load: (url, context, next) => (/\.tsx?$/.test(url) ? { format: "module", shortCircuit: true, source: transformSync(readFileSync(new URL(url), "utf8"), { loader: url.endsWith("x") ? "tsx" : "ts", jsx: "automatic", format: "esm" }).code } : next(url, context)),
});
// (React draws into a page, or asks for one: of that there is what is in what, and what each was told of its place.)
const element = () => {
  const children = [], out = (one) => { const at = children.indexOf(one); if (at >= 0) children.splice(at, 1); }, into = (one, before) => { out(one); one.up = its; children.splice(before ? children.indexOf(before) : children.length, 0, one); };
  const its = { nodeType: 1, nodeName: "DIV", tagName: "DIV", style: {}, namespaceURI: "http://www.w3.org/1999/xhtml", children, says: {}, addEventListener() {}, removeEventListener() {}, setAttribute(name, value) { this.says[name] = value; }, appendChild: into, insertBefore: into, removeChild: out, ownerDocument: globalThis.document };
  return its;
};
globalThis.window = globalThis; globalThis.requestAnimationFrame = (does) => setTimeout(does, 1); globalThis.HTMLIFrameElement = class {}; globalThis.document = { nodeType: 9, addEventListener() {}, createElement: element, createTextNode: element, activeElement: null };
const { createRoot } = await import("react-dom/client"), { Blocks } = await import("../src/blocks.tsx");
export const { flushSync } = await import("react-dom"), { Scrolled } = await import("../src/scrolled.tsx");

/** All that was to be drawn is drawn. (One wait after the other: on a busy machine a single one is over before React had its turn.) */
export async function over() { for (let n = 0; n < 4; n++) await new Promise((then) => setTimeout(then, 5)); }

/** A panel with these blocks, on the screen, until the test is over. `on`: what is on that screen, for several panels on one. */
export async function shows(t, blocks, around = {}, { id = "loans", on = { has: new Map(), heeds: new Set() }, ...more } = {}) {
  const { has, heeds } = on, full = (name) => (name.includes("/") ? name : `${id}/${name}`);
  const panel = { id, given: (name) => has.get(full(name)), put: (name, value) => { if (has.get(full(name)) === value) return; has.set(full(name), value); for (const tell of heeds) tell(full(name)); }, heeds: (tell) => { heeds.add(tell); return () => heeds.delete(tell); }, asked: () => false, handed: () => ({}), takes: () => false, tells: (name) => { for (const tell of heeds) tell(name); }, ...more };
  const page = element(), root = createRoot(page, { onUncaughtError: (why) => { throw why; } }); t.after(() => root.unmount());
  const draw = async (now) => { root.render(createElement(Blocks, { blocks: now, panel, around })); await over(); };
  await draw(blocks);
  return Object.assign(panel, { draw, page });
}
