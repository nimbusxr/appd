// What somebody slides or chooses, as what it is sent as. (What they type: `read` in sdk/web/blocks/says.ts.)

export interface Way { least: number; most: number; step: number }
const number = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
/** From where to where, and by how much at once: a hundredth of that where nothing is said. */
export function way({ min, max, step }: Record<string, unknown>): Way { const least = number(min) ? min : 0, most = Math.max(number(max) ? max : 100, least); return { least, most, step: number(step) && step > 0 ? step : (most - least) / 100 }; }
/** The nearest there is to that, from the least in whole steps. (Of three tenths there is no 0.30000000000000004.) */
export function stepped(now: unknown, { least, most, step }: Way): number {
  const at = Math.min(most, Math.max(least, number(now) ? now : least)), most_ = step ? least + Math.floor((most - least) / step + 1e-9) * step : most;
  return Number(Math.min(most_, step ? least + Math.round((at - least) / step) * step : at).toFixed(10));
}

/** A day, as "2027-01-17", and as the device's own clock has it at noon: no change of the hour makes another day of that. */
export function day(words: unknown): Date | undefined {
  const [, y, m, d] = /^(\d{4})-(\d\d)-(\d\d)$/.exec(String(words)) ?? [], at = new Date(Number(y), Number(m) - 1, Number(d), 12);
  return y && at.getMonth() === Number(m) - 1 ? at : undefined;
}
export const written = (at: Date): string => [String(at.getFullYear()).padStart(4, "0"), String(at.getMonth() + 1).padStart(2, "0"), String(at.getDate()).padStart(2, "0")].join("-");
