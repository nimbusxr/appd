/** Each thing itself, or what is said to be there where nobody knows its kind, or nothing. (`starters/pieces/scene.schema.json`) */
export function known(things: unknown): (Record<string, any> | undefined)[] {
  return (Array.isArray(things) ? things : []).map((said) => {
    for (let one = said, n = 0; one && typeof one === "object" && n < 9; one = one.fallback, n++) if (KINDS.some((kind) => one[kind])) return one;
    return undefined;
  });
}
const KINDS = ["box", "sphere", "cylinder", "shape", "line", "block"];
/** Whoever goes by ear is told of it. */
export const heard = (one: Record<string, any>): boolean => !one.block && one.key !== undefined && one.key !== null && typeof one.label === "string" && one.label !== "";
