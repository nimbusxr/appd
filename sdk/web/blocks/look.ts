// How a block looks: its `style`, which has a part of CSS's words with the meaning they have there, as the text a browser takes.
//
// Every value is looked at first. One that is no colour, number or word is left out, so nothing in a style can say more than
// its own word does: a component's answer never becomes a rule of the page.

/** What a component says of how something looks. A length is a number, in CSS pixels; a width can be a share as well, "80%". */
export type Style = Record<string, any>;

/** The words of an application's theme, where neither it nor its page says what they are. */
export const THEME: Record<string, string> = { ink: "#111111,#f4f3f0", soft: "#6a6a6a,#a3a09a", paper: "#ffffff,#141412", line: "#e8e6e3,#34322d", accent: "#1d4ed8,#7ea2ff", danger: "#c6362c,#ff8a80" };
/** Its letters, where it says nothing of them. */
const LETTERS: Record<string, Style> = {
  largeTitle: { fontSize: 34, fontWeight: 700, lineHeight: 1.15, letterSpacing: -0.6 }, title: { fontSize: 24, fontWeight: 700, lineHeight: 1.2, letterSpacing: -0.3 },
  headline: { fontSize: 17, fontWeight: 600, lineHeight: 1.3 }, body: { fontSize: 16, fontWeight: 400, lineHeight: 1.45 }, caption: { fontSize: 13, fontWeight: 400, lineHeight: 1.35 },
};
/** An application's theme, as its shell is configured: a colour for each word, and a style for each `textStyle`. */
export type Theme = Record<string, any>;
const worn = new WeakMap<HTMLElement, Iterable<string>>();
/** Its colours, as an element and all in it have them: a panel, or the whole page. What the theme before said and this one does not is gone. */
export function dress(at: HTMLElement, theme?: Theme | null): void {
  const now = new Map(Object.entries(theme ?? {}).filter(([word, said]) => PLAIN.test(word) && colour(said)).map(([word, said]) => [`--${word}`, colour(said)]));
  for (const word of worn.get(at) ?? []) if (!now.has(word)) at.style.removeProperty(word);
  for (const [word, value] of now) if (at.style.getPropertyValue(word) !== value) at.style.setProperty(word, value);
  worn.set(at, [...now.keys()]);
}
export const PLAIN = /^[a-z][a-z-]*$/i, HEX = /^#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i, PAIR = /^light-dark\(([^(),]+),([^(),]+)\)$/;
const number = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const px = (v: unknown): string => (number(v) ? `${v}px` : "");
/** A width: so many pixels, or a share of what it stands in. */
export const wide = (v: unknown): string => (typeof v === "string" && /^([1-9]\d?|100)%$/.test(v) ? v : px(v));
/** Letters grow with what the person has set for theirs. */
const rem = (v: unknown): string => (number(v) ? `${v / 16}rem` : "");
const word = (v: unknown): string => (typeof v === "string" && PLAIN.test(v) ? v : "");
const plain = (v: unknown): string => (number(v) ? `${v}` : "");

/** Letters on the accent, where nobody says what they are: white or black, whichever is read better on it (WCAG has both alike at this luminance). */
const ON_ACCENT = `color(from var(--accent,light-dark(${THEME.accent})) xyz-d65 ${[0.9505, 1, 1.089].map((most) => `clamp(0,(0.179 - y)*infinity,${most})`).join(" ")})`;
/** A colour: "#rrggbb", "#rrggbbaa", a word of the application's theme, or `light-dark(…, …)` of two of these. */
export function colour(v: unknown): string {
  if (typeof v !== "string") return "";
  const pair = PAIR.exec(v), one = v.trim();
  if (pair) { const light = colour(pair[1]), dark = colour(pair[2]); return light && dark && `light-dark(${light},${dark})`; }
  return HEX.test(one) || one === "transparent" ? one : PLAIN.test(one) ? `var(--${one}${one === "onAccent" ? `,${ON_ACCENT}` : Object.hasOwn(THEME, one) ? `,light-dark(${THEME[one]})` : ""})` : "";
}
function gradient(v: any): string {
  const all: string[] = Array.isArray(v?.colors) ? v.colors.map(colour).filter(Boolean) : [];
  return all.length ? `linear-gradient(${number(v.angle) ? v.angle : 180}deg,${all.join()}${all.length > 1 ? "" : `,${all[0]}`})` : "";
}
const shadow = (v: any): string => (v && colour(v.color) ? `${px(v.x) || 0} ${px(v.y) || 0} ${px(v.blur) || 0} ${colour(v.color)}` : "");

/** Each word, its name in CSS, and what it may say. The narrower one comes later, and so counts. */
const WORDS: [string, string, (v: any) => string][] = [
  ["width", "width", wide], ["height", "height", px], ["minWidth", "min-width", px], ["maxWidth", "max-width", px], ["minHeight", "min-height", px], ["maxHeight", "max-height", px],
  ["left", "left", px], ["top", "top", px], ["right", "right", px], ["bottom", "bottom", px], ["flex", "flex", plain], ["aspectRatio", "aspect-ratio", plain], ["gap", "gap", px],
  ...["padding", "margin"].flatMap((of): [string, string, (v: any) => string][] => [[of, of, px], [`${of}X`, `${of}-inline`, px], [`${of}Y`, `${of}-block`, px], ...["Top", "Right", "Bottom", "Left"].map((side): [string, string, (v: any) => string] => [of + side, `${of}-${side.toLowerCase()}`, px])]),
  ["alignItems", "align-items", word], ["justifyContent", "justify-content", word], ["alignSelf", "align-self", word], ["justifySelf", "justify-self", word], ["flexWrap", "flex-wrap", word], ["overflow", "overflow", word], ["zIndex", "z-index", plain],
  ["background", "background-color", colour], ["gradient", "background-image", gradient], ["borderColor", "border-color", colour], ["borderWidth", "border-width", px], ["borderRadius", "border-radius", px], ["boxShadow", "box-shadow", shadow], ["opacity", "opacity", plain],
  ["fill", "fill", colour], ["stroke", "stroke", colour], ["strokeWidth", "stroke-width", plain], ["strokeLinecap", "stroke-linecap", word],
  ["color", "color", colour], ["fontFamily", "font-family", (v) => (typeof v === "string" && /^[\w ,-]+$/.test(v) ? v : "")], ["fontSize", "font-size", rem], ["fontWeight", "font-weight", plain], ["fontStyle", "font-style", word], ["fontVariantNumeric", "font-variant-numeric", word],
  ["lineHeight", "line-height", plain], ["letterSpacing", "letter-spacing", rem], ["textAlign", "text-align", word], ["textDecoration", "text-decoration", word], ["rotate", "rotate", (v) => (number(v) ? `${v}deg` : "")], ["scale", "scale", plain],
];

/** A style as a browser reads it. */
export function css(said: Style, letters?: Record<string, Style>): string {
  const { textStyle } = said, style = typeof textStyle === "string" ? { ...(Object.hasOwn(LETTERS, textStyle) ? LETTERS[textStyle] : {}), ...letters?.[textStyle], ...said } : said;
  let all = "";
  for (const [name, known, says] of WORDS) {
    const v = style[name];
    if (v === undefined || v === null) continue;
    const value = says(v);
    if (value) all += `${known}:${value};`;
  }
  const { left, top, right, bottom, width, height, flex, translateX, translateY } = style;
  if (number(translateX) || number(translateY)) all += `translate:${px(translateX) || 0} ${px(translateY) || 0};`;
  // A width that is a number is that wide, also where what is beside it would like more room.
  if (number(width) && !number(flex)) all += "flex-shrink:0;";
  // What is placed by an edge takes no room from the others, and by two that face each other is as large as what is between them. (A browser does the last for a box, and not for a button or a picture.) The edges are those of the box, not of the padding in it: `grid-area` says so in layers.
  if ([left, top, right, bottom].some(number)) all += `position:absolute;grid-area:auto;${number(left) && number(right) && !wide(width) ? `width:calc(100% - ${left + right}px);` : ""}${number(top) && number(bottom) && !number(height) ? `height:calc(100% - ${top + bottom}px);` : ""}`;
  return all;
}

/** What is so before a component says anything. (`appd-far` is not for Safari, which alone has a font of that name. In 27.2 what is in sight moves there when rows above it get the height they really have; and `--appd-far` does not always reach the rows.) */
export const BASE = `
.appd-block{box-sizing:border-box;position:relative;z-index:0;margin:0;padding:0;border:0 solid;font:inherit;letter-spacing:inherit;color:inherit;background:none;text-align:inherit;text-decoration:none;appearance:none;-webkit-tap-highlight-color:transparent}
.appd-first{font-size:1rem;font-weight:400;font-style:normal;line-height:normal;letter-spacing:normal;text-align:start;color:var(--ink,light-dark(${THEME.ink}))}
.appd-row,.appd-column,.appd-scroll,.appd-blocks{display:flex}.appd-column,.appd-scroll,.appd-blocks{flex-direction:column}
.appd-layers,.appd-over[open]{display:grid;grid-template:minmax(0,1fr)/minmax(0,1fr)}.appd-layers>*,.appd-over>*{grid-area:1/1}
.appd-grid,.appd-table{display:grid}
.appd-table>.appd-row{display:grid;grid-template-columns:subgrid;grid-column:1/-1;align-items:center}.appd-table>.appd-top{position:sticky;top:0;z-index:1;background:var(--paper,light-dark(${THEME.paper}))}
.appd-scroll{overflow:auto;overscroll-behavior:contain;scrollbar-width:none}.appd-scroll>*{flex-shrink:0}.appd-snap>*{scroll-snap-align:start}
@property --appd-far{syntax:"*";inherits:false}@supports not (font:-apple-system-body){.appd-far{--appd-far:inherit;content-visibility:auto;contain-intrinsic-size:var(--appd-far)}}
.appd-text{white-space:pre-wrap;overflow-wrap:break-word}.appd-lines{display:-webkit-box;-webkit-box-orient:vertical;overflow:hidden}
.appd-image,.appd-path{display:block}.appd-image>img,.appd-path>svg{display:block;width:100%;height:100%;object-fit:inherit;border-radius:inherit}
button.appd-block,a.appd-block{cursor:pointer;touch-action:manipulation;user-select:none;-webkit-user-select:none}
.appd-faced{cursor:pointer}.appd-cover{position:absolute;inset:0;border-radius:inherit}
.appd-faced .appd-block{pointer-events:none}.appd-faced :is(a,button,input,select,textarea,.appd-faced,.appd-scroll,.appd-piece){pointer-events:auto}
textarea.appd-block{resize:none;field-sizing:content;min-height:3lh}.appd-block::placeholder{color:inherit;opacity:.5}
.appd-slider{appearance:auto;accent-color:var(--accent,light-dark(${THEME.accent}))}.appd-choice{appearance:auto}
.appd-switch{width:51px;height:31px;flex-shrink:0;border-radius:99px;padding:2px;cursor:pointer;background:var(--line,light-dark(${THEME.line}));transition:background .2s}.appd-switch:checked{background:var(--accent,light-dark(${THEME.accent}))}
.appd-switch::before{content:"";display:block;width:27px;height:27px;border-radius:99px;background:#fff;box-shadow:0 1px 3px #0004;transition:translate .2s}.appd-switch:checked::before{translate:20px}
.appd-room{display:flex;flex-direction:column;gap:var(--appd-gap);padding:var(--appd-padding)}.appd-room>:empty{display:none}.appd-room>.appd-edge{margin-inline:calc(var(--appd-padding)*-1)}
.appd-room>.appd-edge:nth-child(1 of :not(:empty)){margin-top:calc(var(--appd-padding)*-1)}.appd-room>.appd-edge:nth-last-child(1 of :not(:empty)){margin-bottom:calc(var(--appd-padding)*-1)}
.appd-over{position:fixed;inset:0;width:100%;height:100%;max-width:none;max-height:none;overflow:clip}.appd-over::backdrop{display:none}.appd-over:focus{outline:none}html:has(.appd-over[open]){overflow:hidden}
@media (prefers-reduced-motion:reduce){.appd-block,.appd-switch::before{transition:none!important}}
`;
