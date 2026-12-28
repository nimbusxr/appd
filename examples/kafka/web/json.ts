// JSON in lines, letter by letter as it was: a number keeps its digits, a name that is there twice is there twice, and what is cut off in the middle is shown as far as it goes.
export interface Part { is: "name" | "text" | "value" | "mark"; text: string }
export interface Line { deep: number; parts: Part[] }

export function inLines(json: string): Line[] {
  const lines: Line[] = [{ deep: 0, parts: [] }], words = /\s+|"(?:[^"\\]|\\.)*"?|[{}[\],:]|[^\s"{}[\],:]+/g;
  let deep = 0, line = lines[0]!, before = "";
  const next = () => { line = { deep, parts: [] }; lines.push(line); };
  for (const [word] of json.matchAll(words)) {
    if (/^\s/.test(word)) continue;
    const last = line.parts.at(-1);
    if (word === "}" || word === "]") { deep = Math.max(0, deep - 1); if (before === "{" || before === "[") last!.text += word; else { next(); line.parts.push({ is: "mark", text: word }); } }
    else {
      if (before === "{" || before === "[") next();
      if (word === "{" || word === "[") { line.parts.push({ is: "mark", text: word }); deep++; }
      else if (word === ",") { line.parts.push({ is: "mark", text: "," }); next(); }
      else if (word === ":") { if (last?.is === "text") last.is = "name"; line.parts.push({ is: "mark", text: ": " }); }
      else line.parts.push({ is: word.startsWith('"') ? "text" : "value", text: word });
    }
    before = word;
  }
  return lines;
}
