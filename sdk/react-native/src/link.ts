// What a link says that the app was opened with: `appd-screen://open?at=https://library.example/library/main/desk/book/42`, or that address itself,
// where a domain says that its pages are this app's. It may come from anybody, in a message, on a page or from another app. So it leads to a screen of
// what the app shows already and nowhere else, and whatever else it says does not count: not which server is asked, nor as whom.

/** Where a link leads: which application is shown, as `AppdScreens` is told it, and which of its places. */
export interface Led { at: string; place: string }

/** An address taken apart: up to the shell, and what is below it. None is one that is no shell's, nor one that leads up again ("desk/../../other"). */
function cut(address: string): { host: string; shell: string[]; place: string[] } | undefined {
  const [, host, path = ""] = /^(https?:\/\/[^/?#\s\\]+)([^?#]*)/i.exec(address) ?? [], parts: string[] = [];
  for (const part of path.split("/")) if (part) try { parts.push(decodeURIComponent(part)); } catch { return; }
  const shell = parts.splice(0, parts[0]?.startsWith("@") ? 4 : 3);
  if (!host || shell.length < (shell[0]?.startsWith("@") ? 4 : 3) || [...shell, ...parts].some((part) => part === "." || part === "..")) return;
  return { host: host.toLowerCase(), shell, place: parts };
}
const written = (parts: string[]): string => parts.map(encodeURIComponent).join("/");

/** `at`: what the app shows. `development`: in an app that is still worked on (in a simulator, or built to be debugged) a link opens any shell, which is
 *  how a script starts from where it needs to, unless it says `&as=released`: then it is taken as anywhere else. */
export function led(link: string, at: string, development = false): Led | undefined {
  const web = /^https?:/i.test(link), said: Record<string, string> = {};
  if (!web) for (const one of (/\?([^#]*)/.exec(link)?.[1] ?? "").split("&")) { const [, name = "", value = ""] = /^([^=]*)=?(.*)$/s.exec(one)!; try { said[name] ??= decodeURIComponent(value); } catch { /* says nothing */ } }
  const to = cut(web ? link : said.at ?? ""), mine = cut(at);
  if (!to) return;
  const place = written(to.place);
  if (mine && to.host === mine.host && String(to.shell) === String(mine.shell)) return { at, place };
  if (!web && development && said.as !== "released") return { at: `${to.host}/${to.shell[0]!.startsWith("@") ? `${to.shell.shift()}/` : ""}${written(to.shell)}`, place };
}
