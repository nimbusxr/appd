// How values are written: numbers, sizes and times, for whoever looks.
import type { As, Cell, Plain } from "./said.ts";

const whole = new Intl.NumberFormat("en-US"), one = new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 });
const SECOND = 1000, MINUTE = 60 * SECOND, HOUR = 60 * MINUTE, DAY = 24 * HOUR;

export const many = (n: number): string => (n >= 1e9 ? `${one.format(n / 1e9)} bn` : n >= 1e6 ? `${one.format(n / 1e6)} M` : whole.format(Math.round(n)));
const rate = (n: number): string => (n === 0 ? "0" : n < 10 ? one.format(Math.max(0.1, n)) : whole.format(Math.round(n)));
function size(n: number): string {
  let i = 0;
  while (n >= 1000 && i < 5) { n /= 1000; i++; }
  return `${n >= 100 || i === 0 ? Math.round(n) : one.format(n)} ${["B", "KB", "MB", "GB", "TB", "PB"][i]}`;
}
function span(ms: number): string {
  const m = Math.round(ms / MINUTE);
  if (ms < 90 * SECOND) return `${Math.round(ms / SECOND)} s`;
  if (m < 60) return `${m} min`;
  if (m < 1440) return `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`;
  return m < 2880 ? "1 day" : `${one.format(Math.floor(m / 144) / 10)} days`;
}
// (Making one of these takes a while, and a table asks for thousands.)
const exact = new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit", second: "2-digit", fractionalSecondDigits: 3 }), clock = new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit" });
const day = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short" }), year = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric" });
const midnight = (t: number): number => new Date(t).setHours(0, 0, 0, 0);
const date = (t: number): string => { const today = midnight(Date.now()), of = midnight(t); return of === today ? "" : of === midnight(today - HOUR) ? "yesterday " : `${(today - of > 300 * DAY ? year : day).format(t)} `; };
const moment = (t: number): string => date(t) + exact.format(t);
export const when = (t: number): string => date(t) + clock.format(t);

const ways: Record<As, (v: any) => string> = { past: () => "", text: String, name: String, code: String, id: String, data: String, number: (n) => whole.format(n), many, rate, size, span, moment, when };
/** A value as it is written. */
export const written = (v: Plain | undefined, as: As): string => (v === null || v === undefined ? "" : typeof v === "string" ? v : ways[as](v));
/** Numbers stand under each other at the right, words at the left. */
export const isNumber = (as: As): boolean => !["text", "name", "code", "data", "moment", "past"].includes(as);
/** What there is in a cell, without what is said about it. */
export const plain = (cell: Cell | undefined): Plain | undefined => (cell && typeof cell === "object" ? cell.is : cell);
/** What is to be read in a cell. */
export const read = (cell: Cell | undefined, as: As): string => written(plain(cell), as) || (cell && typeof cell === "object" && cell.none) || "";
