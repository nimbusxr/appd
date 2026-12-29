// How a block is read, whatever draws it: a page (index.ts) or the views of a phone (sdk/react-native). Nothing here is a browser's.
/** An object with one key that says what it is, `{ "row": { "children": [] } }`, and beside that how it looks and what it does. */
export type Block = Record<string, any>;

export const INPUTS = new Set(["input", "switch", "slider", "choice"]);
/** What a block can be. */
const KINDS = new Set(["row", "column", "layers", "over", "grid", "scroll", "table", "text", "image", "path", "piece", ...INPUTS]);
export const list = (v: any): any[] => (Array.isArray(v) ? v : []);
export const number = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
export const named = (v: any): string | undefined => (typeof v?.$value === "string" ? v.$value : undefined);
export { about } from "../src/signed.ts";
/** The id in `{ "$agreed": id }`, a sentence that somebody said yes to on their own device; and in `{ "$slip": id }`, this device's word on what it did for them. */
export const agrees = (v: any): string | undefined => (typeof v?.$agreed === "string" ? v.$agreed : undefined);
export const slips = (v: any): string | undefined => (typeof v?.$slip === "string" ? v.$slip : undefined);
/** What a piece is told: what its component says, and directly in it the value of a name for `{ "$value": name }`, and a slip. The same object, where there is nothing of the kind. */
export function tells(says: any, given: (name: string) => unknown, slip: (id: string) => unknown): any {
  if (!says || typeof says !== "object" || Array.isArray(says)) return says;
  const filled = Object.entries(says).flatMap(([key, one]) => { const name = named(one), id = slips(one); return name !== undefined ? [[key, given(name)]] : id !== undefined ? [[key, slip(id)]] : []; });
  return filled.length ? { ...says, ...Object.fromEntries(filled) } : says;
}
export const whys = (v: any): string | undefined => (typeof v?.$refusal === "string" ? v.$refusal : undefined);
/** What an input has once this stands in it (the cases: sdk/schemas/typed.json). A number is one as soon as it can be read as one, "3." too, and a comma is a point; but "1,000" is
 *  a thousand to one person and one to another. That, a word and nothing at all stay as they were typed: whoever is asked says what is wrong with it. */
export const read = (words: string, kind?: string): string | number => (kind === "number" && NUMBER.test(words.trim()) ? Number(words.replace(",", ".")) : words);
const NUMBER = /^(?![-+]?[1-9][0-9]{0,2},[0-9]{3}$)[-+]?([0-9]+([.,][0-9]*)?|[.,][0-9]+)$/;
/** Is a value what a condition says it has to be? All that it is compared with counts, and where it is compared with nothing it is not so (the cases: sdk/schemas/conditions.json). */
export function meets({ equals, atLeast, below }: Block, value: unknown): boolean {
  const same = equals !== undefined && equals !== null, more = number(atLeast), less = number(below);
  if (same && value !== equals) return false;
  if (more || less) return number(value) && value >= (more ? atLeast : -Infinity) && value < (less ? below : Infinity);
  return same;
}
/** What a press does. It does nothing where the shell has no such screen, or where nothing here knows what it says: then it is no button. */
export const doing = (press: any): Block | undefined => (press && (typeof press.to === "string" || (press.put && typeof press.put === "object") || typeof press.press === "function") ? press : undefined);
export const kindOf = (block: Block): string | undefined => { for (const name in block) if (KINDS.has(name) && block[name] && typeof block[name] === "object") return name; return; };
/** How a block looks while something is so. What is pressed looks pressed at once, also where its component says nothing of that: it is fainter until there is an answer. (Not where each
 *  press counts: nobody waits for the last one there.) */
export const states = ({ states, press, style }: Block): Block[] => {
  const all = list(states), sends = typeof press?.path === "string" && !press.each && !all.some((one) => one?.state === "sending") && !number(style?.opacity);
  return sends ? [SENT, ...all] : all;
};
const SENT: Block = { state: "sending", style: { opacity: 0.6 } };
/** What is in a block. */
export const within = (block: Block): Block[] => { const body = block[kindOf(block) ?? ""]; return list(body?.children ?? body?.rows); };
/** A day, with its year. `day` says that only where it is not this year, which is the year where the reader is (the cases: sdk/schemas/days.json). */
const dated = (at: number, year: number, format: string, timeZone?: string): string => new Intl.DateTimeFormat(undefined, format !== "day" ? { dateStyle: "medium", timeZone }
  : { month: "short", day: "numeric", ...(year === new Date().getFullYear() ? {} : { year: "numeric" }), timeZone }).format(at);
/** How a device writes a number and a time, in the person's language and time zone. */
export const written = ({ number: n, currency, time, date, format }: Block): string => {
  if (number(n)) return new Intl.NumberFormat(undefined, { ...(typeof currency === "string" ? { style: "currency", currency } : {}), ...(format === "compact" ? { notation: "compact" } : {}) }).format(n);
  // (A day is the same day everywhere: no time zone has a part in it.)
  if (date) return /^\d{4}-\d\d-\d\d$/.test(date) ? dated(Date.parse(date), Number(date.slice(0, 4)), format, "UTC") : "";
  if (format === "date" || format === "day") return dated(time, new Date(time).getFullYear(), format);
  if (format === "relative") {
    const s = (time - Date.now()) / 1000, [unit, long] = ([["year", 31557600], ["month", 2629800], ["day", 86400], ["hour", 3600], ["minute", 60]] as const).find(([, long]) => Math.abs(s) >= long) ?? ["second", 60];
    return new Intl.RelativeTimeFormat(undefined, { numeric: "auto", style: "short" }).format(Math.trunc(s / long), unit);
  }
  return new Intl.DateTimeFormat(undefined, { timeStyle: "short", ...(format === "time" ? {} : { dateStyle: "medium" }) }).format(time);
};
export const called = (block: Block): string => { const kind = kindOf(block) ?? ""; return block.key !== undefined && block.key !== null ? `#${block.key}` : `${kind} ${INPUTS.has(kind) ? block[kind].name : ""}`; };
/** Which one each of these is among them: by its `key`, an input by its name, and else the first, the second… of its kind. */
export const which = (blocks: readonly Block[]): string[] => {
  const n = new Map<string, number>();
  return blocks.map((block) => {
    const id = called(block), i = n.get(id) ?? 0;
    n.set(id, i + 1);
    return `${i} ${id}`;
  });
};
/** Is there something in it that can be pressed by itself, or typed into? */
export const acts = (block: Block): boolean => within(block).some((kid) => kid && (doing(kid.press) || kid.piece || INPUTS.has(kindOf(kid) ?? "") || acts(kid) || (kid.fallback && acts({ row: { children: [kid.fallback] } }))));

// ---- what goes along with a finger, or with how far somebody scrolled ----
export type Word = "translateX" | "translateY" | "scale" | "rotate" | "opacity";
export const WORDS: Record<Word, string> = { translateX: "translate", translateY: "translate", scale: "scale", rotate: "rotate", opacity: "opacity" };
/** A word of a block that goes by a number. `share`: of the block's own size, and not in points. */
export interface Line { word: Word; name: string; from?: number[]; to?: number[]; share: boolean }
/** How far the screen itself was scrolled, in points. */
export const SCREEN = "screen/top";
/** How much of the block is in sight of the scroll that it is in: 0 while all of it is, 1 before it comes in from the right or from below, -1 once it is gone at the left or above. */
export const SIGHT = "block/sight";
/** The points it can rest at, in their order. */
export const stops = (says: Block): Block[] => list(says.stops).filter((one) => number(one?.at)).sort((a, b) => a.at - b.at);
/** How far it goes: as said, or from the first stop to the last. */
export const ends = (says: Block): [number, number] => { const all = stops(says); return [number(says.min) ? says.min : all[0]?.at ?? -Infinity, number(says.max) ? says.max : all.at(-1)?.at ?? Infinity]; };
export const nearest = (all: Block[], at: number): Block | undefined => all.reduce<Block | undefined>((best, one) => (!best || Math.abs(one.at - at) < Math.abs(best.at - at) ? one : best), undefined);
/** Has it an action for whoever does not drag? */
export const offers = (block: Block): boolean => ["x", "y"].some((axis) => stops(block.drag?.[axis] ?? {}).some((one) => one.label));

/** What a word is where the number is `at`: straight from one point to the next, and as at the first or the last one beyond them. */
export function along({ from, to }: Pick<Line, "from" | "to">, at: number): number {
  if (!from || !to) return at;
  if (at < from[0]!) return to[0]!;
  let i = 1;
  while (i < from.length && at >= from[i]!) i++;
  return i === from.length ? to[i - 1]! : to[i - 1]! + ((to[i]! - to[i - 1]!) * (at - from[i - 1]!)) / (from[i]! - from[i - 1]!);
}
/** What goes by how much of a block is in sight, as what goes by how far its scroll was scrolled: the block begins there, is so long, and so much is in sight at once. */
export function seen(line: Pick<Line, "from" | "to">, begin: number, long: number, room: number): { from: number[]; to: number[] } {
  // (All that can be in sight of one that is larger than its place is that much of it.)
  const part = Math.min(long, room), all: [number, number][] = [[begin - room, along(line, 1)]], held = along(line, 0), { from = [-1, 1], to = [-1, 1] } = line;
  const scrolled = (at: number): number => (at > 0 ? begin - room + (1 - at) * part : begin + long - (1 + at) * part);
  const says = (which: (at: number) => boolean): void => { for (let i = from.length - 1; i >= 0; i--) if (which(from[i]!)) all.push([scrolled(from[i]!), to[i]!]); };
  says((at) => at > 0 && at <= 1);
  all.push([begin - room + part, held], [begin + long - part, held]);
  says((at) => at <= 0 && at >= -1);
  all.push([begin + long, along(line, -1)]);
  return { from: all.map(([at]) => at), to: all.map(([, value]) => value) };
}
/** What a block says of this, and nothing that cannot be done: as many points as numbers, and the points in their order. */
export function lines(says: any, named: (name: string) => string): Line[] {
  return (Object.keys(WORDS) as Word[]).flatMap((word) => {
    const one = says?.[word], { $value, from, to, ofSize } = one ?? {};
    if (typeof $value !== "string") return [];
    const line = { word, name: named($value), share: !!ofSize && word.startsWith("translate") };
    if (from === undefined && to === undefined) return [line];
    return Array.isArray(from) && Array.isArray(to) && from.length > 1 && from.length === to.length && [...from, ...to].every(number) && from.every((v, i) => !i || v >= from[i - 1]) ? [{ ...line, from, to }] : [];
  });
}
