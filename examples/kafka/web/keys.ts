// The keyboard, wherever the focus is: J and K move through the list, Enter opens, Escape shuts, / looks for something;
// where rows belong to others, the arrows to the right and left open and shut those.
export interface Moves { move(by: number): void; fold(open: boolean): void; enter(): void; focus(): void }
/** The lists there are. The keys go to the one that came last. */
const lists: Moves[] = [];
export const hears = (one: Moves): (() => void) => { lists.push(one); return () => void lists.splice(lists.indexOf(one), 1); };

/** To the next in the list, or to the one before, for whoever has no keys. */
export const moves = (by: number): void => lists.at(-1)?.move(by);
/** Whether what is beside the list is one of it: from there one can go to the next. */
export const ofList = {
  is: false, listeners: new Set<() => void>(), now: (): boolean => ofList.is,
  tell(is: boolean): void { if (is === ofList.is) return; ofList.is = is; for (const changed of ofList.listeners) changed(); },
  subscribe(changed: () => void): () => void { ofList.listeners.add(changed); return () => void ofList.listeners.delete(changed); },
};

const ways: Record<string, number> = { j: 1, ArrowDown: 1, k: -1, ArrowUp: -1 };
/** `more`: what other keys do, by their name. */
export function keys(shut: () => void, more: () => Record<string, () => void>): () => void {
  const pressed = (e: KeyboardEvent): void => {
    const on = e.target as HTMLElement, typing = on.matches("input, textarea, select"), list = lists.at(-1);
    if (e.metaKey || e.ctrlKey || e.altKey || e.defaultPrevented) return;
    if (typing) {
      if (e.key === "Escape") on.blur(); else if (e.key === "ArrowDown" && on.matches("[data-find]")) { e.preventDefault(); list?.focus(); list?.move(1); }
    } else if (e.key === "Escape") shut();
    else if (ways[e.key]) { e.preventDefault(); list?.move(ways[e.key]!); }
    else if (e.key === "ArrowRight" || e.key === "ArrowLeft") list?.fold(e.key === "ArrowRight");
    else if (e.key === "Enter" && !on.matches("a, button, summary")) list?.enter();
    else if (more()[e.key.toLowerCase()]) more()[e.key.toLowerCase()]!();
    else if (e.key === "/") { const find = document.querySelector<HTMLInputElement>("[data-find]"); if (find) { e.preventDefault(); find.focus(); find.select(); } }
  };
  document.addEventListener("keydown", pressed);
  return () => document.removeEventListener("keydown", pressed);
}
