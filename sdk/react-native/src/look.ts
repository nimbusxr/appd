// The part of CSS that a component may use, as React Native has it.
import { PLAIN, THEME, type Style, type Theme } from "@nimbusxr/appd-web/blocks/look";
import { number } from "@nimbusxr/appd-web/blocks/says";
import { Platform, type TextStyle, type ViewStyle } from "react-native";

const IOS = Platform.OS === "ios";
/** The device's own letters, where the application says nothing of them. */
const LETTERS: Record<string, Style> = {
  largeTitle: { fontSize: IOS ? 34 : 32, fontWeight: 700 }, title: { fontSize: IOS ? 28 : 24, fontWeight: 700 },
  headline: { fontSize: IOS ? 17 : 16, fontWeight: 600 }, body: { fontSize: IOS ? 17 : 16, fontWeight: 400 }, caption: { fontSize: 12, fontWeight: 400 },
};
const HEX = /^#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i, PAIR = /^light-dark\(([^(),]+),([^(),]+)\)$/;

/** Black or white, whichever is read better on it: WCAG has both alike at this luminance. */
function readable(hex: string): string {
  const long = hex.length < 6 ? [...hex.slice(1)].map((one) => one + one).join("") : hex.slice(1);
  const [r, g, b] = [0, 2, 4].map((at) => { const v = parseInt(long.slice(at, at + 2), 16) / 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.179 ? "#000000" : "#ffffff";
}
/** An application's words for colours and letters, on a device that is set to light or to dark. */
export class Palette {
  readonly dark: boolean;
  private readonly said: Theme;
  constructor(said: Theme, dark: boolean) { this.said = said; this.dark = dark; }
  /** Nothing where nobody knows the word. */
  color(v: unknown): string | undefined {
    if (typeof v !== "string") return;
    const one = v.trim(), pair = PAIR.exec(one);
    if (pair) return this.color(pair[this.dark ? 2 : 1]);
    if (HEX.test(one) || one === "transparent") return one;
    if (!PLAIN.test(one)) return;
    // (A theme's words do not go by other words.)
    const own = this.said[one], says = typeof own === "string" ? new Palette({}, this.dark).plain(own) : undefined;
    return says ?? (one === "onAccent" ? readable(this.color("accent")!) : this.plain(one));
  }
  private plain(one: string): string | undefined {
    if (Object.hasOwn(THEME, one)) return THEME[one]!.split(",")[this.dark ? 1 : 0];
    return HEX.test(one) || PAIR.test(one) ? this.color(one) : undefined;
  }
  letters(word: unknown): Style | undefined { return typeof word === "string" ? { ...(Object.hasOwn(LETTERS, word) ? LETTERS[word] : undefined), ...this.said.textStyle?.[word] } : undefined; }
}

const sides = { start: "flex-start", end: "flex-end" } as Record<string, any>;
const way = (v: unknown): any => (typeof v === "string" ? sides[v] ?? v : undefined);
const size = (v: unknown): any => (number(v) || (typeof v === "string" && /^([1-9]\d?|100)%$/.test(v)) ? v : undefined);
const BOX = ["height", "minWidth", "maxWidth", "minHeight", "maxHeight", "left", "top", "right", "bottom", "aspectRatio", "borderWidth", "borderRadius", "opacity", "zIndex", "gap"] as const;
/** What a block draws besides the letters in it. */
export const paints = (style: Style): boolean => !!(style.background || style.gradient || style.boxShadow || style.borderWidth);

/** Its box. `up`: what it stands in. */
export function box(style: Style, up: string, palette: Palette): ViewStyle {
  const all: Record<string, any> = {}, put = (name: string, v: unknown): void => { if (v !== undefined && v !== null) all[name] = v; };
  put("width", size(style.width));
  for (const name of BOX) if (number(style[name])) all[name] = style[name];
  for (const of of ["padding", "margin"]) for (const [side, axis] of [["Top", "Y"], ["Right", "X"], ["Bottom", "Y"], ["Left", "X"]]) { const v = [of + side, of + axis, of].map((name) => style[name]).find(number); if (v !== undefined) all[of + side] = v; }
  put("alignItems", way(style.alignItems)); put("justifyContent", way(style.justifyContent)); put("alignSelf", way(style.alignSelf));
  if (style.flexWrap === "wrap") all.flexWrap = "wrap";
  if (style.overflow === "hidden") all.overflow = "hidden";
  put("backgroundColor", palette.color(style.background)); put("borderColor", number(style.borderWidth) ? palette.color(style.borderColor) ?? palette.color("ink") : undefined);
  if (style.gradient) { const colors = (Array.isArray(style.gradient.colors) ? style.gradient.colors : []).map((one: unknown) => palette.color(one)).filter(Boolean); if (colors.length) all.backgroundImage = [{ type: "linear-gradient", direction: `${number(style.gradient.angle) ? style.gradient.angle : 180}deg`, colorStops: (colors.length > 1 ? colors : [colors[0], colors[0]]).map((color: string) => ({ color })) }]; }
  if (style.boxShadow) { const { x, y, blur, color } = style.boxShadow, says = palette.color(color); if (says) all.boxShadow = [{ offsetX: number(x) ? x : 0, offsetY: number(y) ? y : 0, blurRadius: number(blur) ? blur : 0, color: says }]; }
  // What is placed by an edge takes no room from the others.
  const placed = ["left", "top", "right", "bottom"].some((edge) => number(style[edge]));
  if (placed) all.position = "absolute";
  // As in CSS, what stands in a row gives way; and a width that is a number is that wide, also where what is beside it would like more room.
  else if (up === "row" && !number(style.width)) all.flexShrink = 1;
  // (Yoga has a `flex` in a column that nobody gave a height begin at nothing, and CSS at what is in it.)
  if (number(style.flex)) { all.flexGrow = style.flex; all.flexShrink = 1; all.flexBasis = up === "row" ? 0 : "auto"; }
  return all as ViewStyle;
}

/** How letters look. React Native hands them on from a text to one in it only, so whoever draws hands them on from box to box. */
export type Letters = Readonly<Style>;
export const FIRST: Letters = { fontSize: 16, fontWeight: 400, color: "ink" };
const OF = ["color", "fontFamily", "fontSize", "fontWeight", "fontStyle", "fontVariantNumeric", "lineHeight", "letterSpacing", "textAlign", "textDecoration"];
/** With what a block says of them; the same object where it says nothing. */
export function lettered(was: Letters, style: Style, palette: Palette): Letters {
  const said = palette.letters(style.textStyle);
  if (!said && !OF.some((name) => style[name] !== undefined && style[name] !== null)) return was;
  const now: Style = { ...was };
  for (const from of [said, style]) if (from) for (const name of OF) if (from[name] !== undefined && from[name] !== null) now[name] = from[name];
  return now;
}
const FAMILY: Record<string, string> = IOS ? { serif: "ui-serif", mono: "ui-monospace", monospace: "ui-monospace", rounded: "ui-rounded" } : { serif: "serif", mono: "monospace", monospace: "monospace" };
export function text(of: Letters, palette: Palette): TextStyle {
  const all: { -readonly [word in keyof TextStyle]: TextStyle[word] } = { color: palette.color(of.color) ?? palette.color("ink"), fontSize: of.fontSize, fontWeight: String(of.fontWeight) as TextStyle["fontWeight"] };
  if (typeof of.fontFamily === "string" && !["system", "sans-serif"].includes(of.fontFamily)) all.fontFamily = FAMILY[of.fontFamily] ?? of.fontFamily;
  if (of.fontStyle === "italic") all.fontStyle = "italic";
  if (of.fontVariantNumeric === "tabular-nums") all.fontVariant = ["tabular-nums"];
  if (number(of.lineHeight)) all.lineHeight = Math.round(of.lineHeight * of.fontSize);
  if (number(of.letterSpacing)) all.letterSpacing = of.letterSpacing;
  if (of.textAlign === "center") all.textAlign = "center"; else if (of.textAlign === "end") all.textAlign = "right";
  if (typeof of.textDecoration === "string" && of.textDecoration !== "none") all.textDecorationLine = of.textDecoration as TextStyle["textDecorationLine"];
  return all;
}
