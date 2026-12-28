// Two texts, line by line: what is in both, what is new in the second, and what is gone from the first.
export interface Told<T> { line: T; how?: "new" | "gone" }

/** Longer than this apart from each other, they are shown as they are: all of one gone, all of the other new. */
const MOST = 2000;
export function differ<T>(was: T[], is: T[], as: (line: T) => string): Told<T>[] {
  const a = was.map(as), b = is.map(as);
  let from = 0, end = 0;
  while (from < a.length && from < b.length && a[from] === b[from]) from++;
  while (end < a.length - from && end < b.length - from && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  const n = a.length - from - end, m = b.length - from - end, said: Told<T>[] = is.slice(0, from).map((line) => ({ line }));
  if (n > MOST || m > MOST) said.push(...was.slice(from, from + n).map((line) => ({ line, how: "gone" as const })), ...is.slice(from, from + m).map((line) => ({ line, how: "new" as const })));
  else {
    // How many lines are the same from here on, at most.
    const same = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
    for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) same[i]![j] = a[from + i] === b[from + j] ? same[i + 1]![j + 1]! + 1 : Math.max(same[i + 1]![j]!, same[i]![j + 1]!);
    for (let i = 0, j = 0; i < n || j < m;) {
      if (i < n && j < m && a[from + i] === b[from + j]) { said.push({ line: is[from + j]! }); i++; j++; }
      else if (i < n && (j === m || same[i + 1]![j]! >= same[i]![j + 1]!)) said.push({ line: was[from + i++]!, how: "gone" });
      else said.push({ line: is[from + j++]!, how: "new" });
    }
  }
  return [...said, ...is.slice(is.length - end).map((line) => ({ line }))];
}
