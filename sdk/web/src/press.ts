// What somebody presses: a component's button as something an app can press, and hear from what came of it.
//
//   const { what, fields } = await lend.press({ book, reader });
//
// A button in a piece is what the component said ({ label, method, path, body, … }), and has this besides. The app says
// nothing of requests, keys or the connection; and what comes of a press is one of four things, whichever way it went.
import type { Answered, App, Place, Sends } from "./index.ts";
import { looks } from "./looks.ts";
import type { Panel, Screen } from "./screen.ts";
import { handed as passed, type Sign } from "./signed.ts";
import { asksFirst, broughtBack, leads, type Came, type Visit } from "./visit.ts";

/** What came of a press. `said` is in the application's own words, where it has some. */
export type Outcome = { said?: string } & (
  /** It is done. `go`: where it leads. `change`: this device did it by itself, and the origin has yet to agree. */
  | { what: "done"; answer: any; go?: Place; change?: Change; why?: undefined; fields?: undefined; status?: undefined }
  /** It is not done. `why`: the reason as a word, if the component gave one. `fields`: a reason in words for each input it is
   *  about, by the input's name. */
  | { what: "refused"; status: number; why?: string; fields: Record<string, string | undefined>; answer?: undefined; go?: undefined; change?: undefined }
  /** This device has it, and sends it when there is a connection. What becomes of it `change` says. */
  | { what: "kept"; change: Change; answer?: undefined; why?: undefined; fields?: undefined; go?: undefined; status?: undefined }
  /** Nobody answered, and nobody knows whether it is done; or appd says so itself, in `said`, where whatever did it died over it and a person has to
   *  look. Pressed again, it is still that one change. (What only looks is this too
   *  when the person has left the screen: nobody waits for it any more.) */
  | { what: "unreachable"; answer?: undefined; why?: undefined; fields?: undefined; go?: undefined; change?: undefined; status?: undefined });

/** Something this device has, and the origin has yet to decide on. */
export interface Change {
  readonly id: string;
  /** Done or refused, once the origin has decided: in a moment, or after days. (Unreachable, if this device does not know it any more.) */
  readonly settled: Promise<Outcome>;
}

/** A button of a component's. A value: another one each time something in it changes, and the same one otherwise. Whoever has a
 *  type for what it takes can say so, and is told of what does not fit: `Action<{ days: number }>`.
 *  One that only looks (`"method": "GET"`: more rows of a long list, or what fits a word) has its answer in the outcome. It
 *  waits for no other, and nothing on the screens is asked for again after it. With "QUERY" it is the same, and what it asks is in
 *  no address: for what is long, or is not to be written down on its way. */
export interface Action<Values = Record<string, unknown>> {
  readonly label: string;
  readonly name?: string;
  readonly style?: string;
  /** Each press counts, also one more while the last is still being sent, as with a key of a calculator. */
  readonly each?: boolean;
  /** It takes long, and what is pressed after it does not wait for it. */
  readonly aside?: boolean;
  /** It only looks. What was typed for it is not used up by it: whoever empties inputs once something is done leaves them. */
  readonly looks: boolean;
  /** It was pressed, and nothing has come of it yet. */
  readonly sending: boolean;
  /** From the press until the screen has caught up with it: what is being removed is hidden while this is true. */
  readonly underway: boolean;
  /** What came of the last press, until it is pressed again or the person leaves the screen. */
  readonly outcome?: Outcome;
  /** What it asks for, by name: which inputs are this button's, for whoever draws any form there is. */
  readonly asks: string[];
  /** Press it. What is handed over goes into the request, where the component asks for it by that name. It is the same function for as
   *  long as a press does the same, whatever comes of one: what is run when something changes goes by this, and not by the button. */
  press(values?: Values | FormData): Promise<Outcome>;
}

/** What a component says of a button. */
export interface Said { method: string; path: string; body?: unknown; done?: string; go?: string; session?: string; each?: boolean; aside?: boolean; owner?: string; sign?: Sign; visit?: Visit }
/** How it is with a button. Another object each time something of it changes. */
type State = Pick<Action, "sending" | "underway" | "outcome">;
const STILL: State = { sending: false, underway: false };

/** The application's wording, with what an answer said in it: "{book} is lent". */
export const told = (words: string, answer: any, as = (said: string) => said): string => words.replace(/\{([\w.]+)\}/g, (_, path: string) => as(String(path.split(".").reduce((at, key) => at?.[key], answer) ?? "")));

/** What was handed over with a press. (What a UI library tells of a click or a touch is not: `onClick={lend.press}` hands over nothing.) */
function handed(given: any): Record<string, unknown> {
  if (!given || given.nativeEvent || typeof given.preventDefault === "function") return {};
  if (!(given instanceof FormData)) return given;
  return Object.fromEntries([...new Set(given.keys())].map((name) => {
    const all = given.getAll(name);
    if (all.some((one) => typeof one !== "string")) throw new TypeError(`"${name}" is a file, and an action sends text`);
    return [name, all.length > 1 ? all : all[0]];
  }));
}
/** Everything a body asks for. */
const asks = (body: any): string[] => (!body || typeof body !== "object" ? [] : typeof body.$value === "string" ? [body.$value] : Object.values(body).flatMap(asks));
/** The body of a request: each place in it (`{ "$value": "book" }`) filled with what was handed over by that name, or else with
 *  what was put on the screen; and what was handed over besides, under its own name. What the component said stays. */
export function filled(body: any, given: Record<string, unknown>, put: (name: string) => unknown): any {
  const asked = asks(body), fill = (part: any): any => {
    if (!part || typeof part !== "object") return part;
    if (typeof part.$value === "string") return (Object.hasOwn(given, part.$value) ? given[part.$value] : put(part.$value)) ?? null;
    return Array.isArray(part) ? part.map(fill) : Object.fromEntries(Object.entries(part).map(([name, inside]) => [name, fill(inside)]));
  };
  const all = fill(body), more = Object.entries(given).filter(([name]) => !asked.includes(name));
  return more.length ? { ...Object.fromEntries(more), ...all } : all;
}
/** A body with what somebody came back with in its place, or beside what is there. What else was left open stays so. */
const brought = (body: any, { came }: Visit, value: Came): any => filled(body, { [came]: value }, (name) => ({ $value: name }));
/** A GET has no body: what was handed over goes into its address, text as it is and anything else as JSON. (So does what
 *  a tool is given: framework/core/src/tools.rs.) */
function asking(path: string, values: any): string {
  const all = Object.entries(values ?? {}).filter(([, value]) => value !== null && value !== undefined).map(([name, value]) => [name, typeof value === "string" ? value : JSON.stringify(value)]);
  return all.length ? `${path}${path.includes("?") ? "&" : "?"}${new URLSearchParams(all)}` : path;
}
/** A refusal names a part of the request, "reader.email". The input is the one that filled it. */
function input(part: string, body: any): string {
  const names = part.split(".");
  for (let i = 0, at = body; at && typeof at === "object"; at = at[names[i++]!]) if (typeof at.$value === "string") return [at.$value, ...names.slice(i)].join(".");
  return part;
}

/** Why something was refused, for each input that is wrong. */
export const inputs = (answer: any, body: unknown): Record<string, string> => Object.fromEntries(Object.entries<string>(answer?.error?.fields ?? {}).map(([part, reason]) => [input(part, body), reason]));

/** One press. `who` pressed it. `slow`: says that it takes a moment longer. `sent`: its body, as it is sent. `gives`: how it is given up, where it only looks. `goes`: the request that
 *  it is in, and `send` what it is there; `alone`: it goes in one of its own. */
interface One { of: Known; who: number; slow?: ReturnType<typeof setTimeout>; panel: Pick<Panel, "id">; action: Said; body: any; sent: string; outcome: Promise<Outcome>; gives?: AbortController; goes?: Goes; send?: Sends; alone?: boolean; visit?: Visiting }
/** `open`: the body, in which the place for what they come back with is left open. `went`: they were there. `back`: they are back on a page that was opened for that.
 *  `late`: it was kept, and is answered when nobody waits for it any more. */
interface Visiting { open: unknown; went?: boolean; back?: boolean; late?: boolean }
/** What is written down while they are away. `whose`: the end of what they are known by here, which tells two apart and opens nothing. */
interface Note { place: string; panel: string; key: string; action: Said; open: unknown; whose: string; at: number }
/** So long somebody may be away. After that, what they had pressed is over. */
const AWAY_MS = 3600e3;
/** It was begun, and nobody knows how far it got: that is no refusal, and a second change beside it may do all of it twice. @internal */
export const unknown = (answer: any): boolean => answer?.error?.code === "HALF_DONE";
/** A request with what was pressed, one or several. `by`: when it was sent. `answers`: one for each, null where nobody answered; what has none
 *  was not begun. */
interface Goes { all: One[]; by: number; answers: Promise<(Answered | null)[]> }
/** What is known of one button. `last`: its last press. `kept`: how many of its presses this device has, and the origin has not
 *  decided on. `stays`: whoever pressed it is back, and has yet to see its screen. `owed`: when something of it was done that the screen does not show yet. */
interface Known { key: string; on: Screen; state: State; stays?: boolean; last?: One; kept: number; owed: number[]; outcome?: Outcome }

/** `last`: when what was pressed last is over. `waits`: what is not over yet, in the order it was pressed. */
interface Line { last: Promise<unknown>; waits: One[] }
/** So much goes in one request: this many presses, and this much text (four times that is what appd takes in, and text may grow on its way). */
const MOST = 32, MUCH = 1_000_000;
/** After so many milliseconds without an answer, whoever pressed is told that it takes a moment longer. */
const SLOW = 3000;

const keys = new WeakMap<object, string>(), states = new WeakMap<object, State>();

/** Everything that is pressed in this application. One after the other: what was pressed second happens second. What is pressed while
 *  something is on its way waits for that, and then goes out in one request, all of it: appd does it in this order, and says of each what
 *  came of it (ADR 141). What a component says is done `aside` waits for its turn too, and nobody waits for it. */
export class Presses {
  private known = new Map<string, Known>();
  /** What was pressed and has no outcome yet, in the order it was pressed. */
  private going: One[] = [];
  /** What waits for its turn: another line for everybody who signs in or out. */
  private line: Line = { last: Promise.resolve(), waits: [] };
  /** Something was answered since the screens were asked for, and the screen that came with the last of the answers. */
  private late = false;
  private fresh: Screen | null = null;
  /** What waits behind something that nobody answered is not sent any more, nor what waits when somebody signs in or out. */
  private era = 0;
  private readonly app: App;
  constructor(app: App) { this.app = app; }

  /** A button as it is now: what was `said`, and what is known of it. Where nothing changed, it is the same as it `was`. */
  alive(on: Screen, panel: Panel, said: Said, was?: any): any {
    const key = this.key(on, panel, said), known = this.known.get(key), state = known?.state ?? STILL, { who } = this.app.view;
    if (said.sign) on.mayCome(key, panel, said);
    // (Whoever left a screen and came back finds what they pressed there.)
    if (known) known.on = on;
    if (said === was && states.get(was) === state) return was;
    const same = was && keys.get(was) === key && (["done", "go", "session", "each", "aside", "owner", "sign", "visit"] as const).every((name) => was[name] === said[name]);
    const more = { ...state, outcome: state.outcome, looks: looks(said.method), asks: asks(said.body), press: same ? was.press : (given?: unknown) => this.press(on, panel, said, given, who) };
    // Not listed among its properties: as JSON it is what the component said.
    const it = Object.defineProperties({ ...said }, Object.fromEntries(Object.entries(more).map(([name, value]) => [name, { value, enumerable: false }])));
    keys.set(it, key); states.set(it, state);
    return it;
  }
  private key(on: Screen, panel: Panel, said: Said): string {
    const key = keys.get(said) ?? `${on.place} ${panel.key} ${said.method} ${said.path} ${JSON.stringify(said.body)}`;
    keys.set(said, key);
    return key;
  }

  /** `who`: whom it was drawn for. Somebody else who is here by now has pressed nothing: a finger was on it still, or a page had not taken it away. */
  private async press(on: Screen, panel: Panel, action: Said, given: unknown, who: number): Promise<Outcome> {
    if (who !== this.app.view.who) return { what: "unreachable" };
    const visit = action.sign || looks(action.method) ? undefined : action.visit, key = this.key(on, panel, action), typed = { ...handed(given) };
    // (What somebody came back with only the device says.)
    if (visit) delete typed[visit.came];
    const said = (name: string) => (Object.hasOwn(typed, name) ? typed[name] : on.gives(panel, name));
    // What another device handed over is for this one to read, and not for a component.
    const text = [...asks(action.body), ...Object.keys(typed)].map(said).find(passed);
    if (text) { await this.app.read(text); return { what: "done", answer: undefined }; }
    const open = filled(action.body, typed, (name) => (name === visit?.came ? { $value: name } : on.gives(panel, name))), body = visit ? brought(open, visit, { at: this.app.back }) : open, sent = JSON.stringify(body) ?? "";
    // (Nor is anything sent for what cannot be done here to its end.)
    if (visit && !this.app.visits) { this.app.tell("unasked"); return { what: "refused", status: 0, why: "visit", fields: {} }; }
    // (Whoever says no has pressed nothing: the button is as it was.)
    if (action.sign && !(await this.app.agrees(action.sign.agrees))) return { what: "refused", status: 0, why: "agrees", fields: {} };
    if (action.owner && !(await this.app.owns(action.owner))) return { what: "refused", status: 0, why: "owner", fields: {} };
    const known = this.known.get(key) ?? { key, on, state: STILL, kept: 0, owed: [] }, before = this.going.findLast((one) => one.action.path === action.path);
    this.known.set(key, known);
    // Pressed again before anything came of it, it is the same change: unless each press counts, or something else was pressed
    // there since. (Small, large, and small again: that ends with small.)
    // (And what they came back with makes no other of it.)
    if (!action.each && before?.of === known && (visit ? JSON.stringify(before.visit?.open) === JSON.stringify(open) : before.sent === sent)) return before.outcome;
    const one = { of: known, who, panel: panel as One["panel"], action, body, sent } as One;
    if (visit) one.visit = { open };
    this.slows(one);
    this.going.push(one); known.last = one; known.outcome = undefined;
    one.outcome = looks(action.method) ? this.looks(one) : visit && !asksFirst(visit.to) ? this.leaves(one) : this.waits(one);
    this.shows(known);
    return one.outcome;
  }
  /** Whoever waits for it is told after a while: from when they pressed it, or are back from outside. (Nobody waits for what is done aside.) */
  private slows(one: One): void { const since = Date.now(); if (!one.action.aside) one.slow = setTimeout(() => this.app.slows(one, since, one.who), SLOW); }
  /** Nobody waits for it now. */
  private rests(one: One): void { clearTimeout(one.slow); this.app.over(one); }
  /** Whoever pressed it goes to an address outside first. It is sent when they are back. */
  private async leaves(one: One): Promise<Outcome> {
    const said = await this.visits(one, leads(one.action.visit!.to, this.app.back)!);
    return "what" in said ? (this.over(one), this.hears(one, said)) : (this.brings(one, said), this.waits(one));
  }
  /** Out there and back: what they came back with, or why they did not go or did nothing there. */
  private async visits(one: One, to: string): Promise<Came | Outcome> {
    const { app } = this, { action, of: { on, key }, panel, visit } = one, no: Outcome = { what: "refused", status: 0, why: "visit", fields: {} };
    this.rests(one);
    if (to === "no") { app.tell("refused"); return no; }
    // (From where there is no connection nobody is sent into nothing, away from what they have here.)
    if (app.view.link.down || !app.device.online()) { app.tell("unreachable"); return { what: "unreachable" }; }
    const note: Note = { place: on.place, panel: panel.id, key, action, open: visit!.open, whose: app.session.slice(-8), at: Date.now() };
    const at = await app.visits!.open(to, JSON.stringify(note), app.back).catch(() => null);
    if (one.who !== app.view.who) return { what: "unreachable" };
    return (at && broughtBack(at, app.back)) || no;
  }
  private brings(one: One, came: Came): void {
    one.visit!.went = true; one.goes = one.send = undefined;
    one.body = brought(one.visit!.open, one.action.visit!, came); one.sent = JSON.stringify(one.body);
    this.slows(one);
  }
  /** Somebody is back whose page was gone meanwhile: what they had pressed is sent now, before anything is asked for. The page is at the place where they had
   *  pressed it. (Nothing comes of it for somebody else, nor for an address that nobody was led to from here.) @internal */
  returns(note: string, address: string): void {
    const { app } = this, came = broughtBack(address, app.back), it: Note = JSON.parse(note);
    if (!came || it.whose !== app.session.slice(-8) || Date.now() - it.at > AWAY_MS) return;
    let over = (): void => {};
    const on = app.screenAfter(it.place, new Promise<void>((is) => { over = is; })), of: Known = { key: it.key, on, state: STILL, stays: true, kept: 0, owed: [] };
    const one = { of, who: app.view.who, panel: { id: it.panel }, action: it.action, visit: { open: it.open, back: true } } as One;
    this.brings(one, came);
    this.known.set(it.key, of); this.going.push(one); of.last = one;
    one.outcome = this.waits(one);
    // (Where it leads somewhere else, nobody is at this screen any more by then.)
    void one.outcome.then(({ go }) => setTimeout(over, go === undefined ? 0 : 200));
    this.look(of);
  }
  /** It changes nothing, so it waits for nobody, nobody waits for it, and no screen is another for it. */
  private async looks(one: One): Promise<Outcome> {
    one.gives = new AbortController();
    const { action: { method, path }, body } = one, by = this.app.stamp();
    const r = await (method === "GET" ? this.app.ask(method, asking(path, body), undefined, { on: one.of.on, quiet: true, over: one.gives.signal }) : this.app.ask(method, path, body ?? {}, { on: one.of.on, quiet: true, over: one.gives.signal })).catch(() => null);
    this.over(one);
    return this.came(one, r, by);
  }
  /** It waits for its turn. */
  private waits(one: One): Promise<Outcome> {
    const { line, era } = this, turn = line.last.then(() => ({ ends: this.turn(one, line, era) })), outcome = turn.then(({ ends }) => ends);
    line.last = (one.action.aside ? turn : outcome).catch(() => {});
    line.waits.push(one);
    return outcome;
  }
  /** Its turn has come. */
  private async turn(one: One, line: Line, era: number): Promise<Outcome> {
    const { aside } = one.action, leaves = () => { line.waits.splice(line.waits.indexOf(one), 1); };
    let r: Answered | null | undefined, by = 0, at: number | undefined;
    if (aside) { if (era === this.era) one.goes = this.goes([one]); leaves(); this.settles(); }
    // (It may have gone out with what was pressed before it, and have its answer.)
    while (r === undefined && era === this.era) {
      const { all, answers, by: sent } = (one.goes ??= this.goes(this.joined(one, line))), had = await answers;
      r = had[all.indexOf(one)]; by = sent;
      // The screen that came with the last of them shows this one too.
      if (had.at(-1)?.then) at = sent;
    }
    this.over(one);
    // (What was only signed is on no screen another way.)
    if (!one.action.sign) { this.late = true; this.fresh = null; }
    const outcome = r === undefined ? this.hears(one, { what: "unreachable" }) : r?.status === 202 && r.answer?.pending ? this.keeps(one, r, by) : await this.came(one, r, by, at);
    if (!aside) leaves();
    this.settles(outcome.what === "unreachable");
    return outcome;
  }
  /** This one, whose turn it is, and what goes with it of what was pressed after it: up to something that goes by itself, or was pressed on another screen. */
  private joined(one: One, { waits }: Line): One[] {
    const may = ({ action, alone, of }: One) => !alone && !action.aside && !action.sign && !action.visit && action.session === undefined && of.on === one.of.on;
    if (!this.app.joins || !may(one)) return [one];
    let much = 0;
    const last = waits.findIndex((it, n) => n >= MOST || !may(it) || ((much += it.sent.length + it.action.path.length) > MUCH && n > 0));
    return waits.slice(0, last < 0 ? waits.length : last);
  }
  /** Send these. */
  private goes(all: One[]): Goes {
    const [one] = all as [One], { action, of: { on } } = all.at(-1)!, by = this.app.stamp();
    const sends = all.map((it) => (it.send ??= { method: it.action.method, path: it.action.path, said: it.sent || undefined, lasts: !it.action.each }));
    // (The screen comes with the last there is, and where that leads somewhere else, nobody looks at it.)
    const asked: Promise<(Answered | null)[]> = all.length > 1 ? this.app.together(sends, { on, then: !action.go && this.line.waits.length <= all.length }).catch(() => [null]) : this.send(one, one.send!.key).then((r) => [r]);
    const goes: Goes = { all, by, answers: asked.then((had) => {
      for (const it of all.slice(had.length)) { it.goes = undefined; it.alone = !had.length; }
      return had;
    }) };
    for (const it of all) it.goes = goes;
    return goes;
  }
  private over(one: One): void { this.rests(one); this.going.splice(this.going.indexOf(one), 1); }
  /** What was done may show on every screen there is. While more is to come, they are not asked for. */
  private settles(quiet = false): void {
    if (this.line.waits.length || !this.late) return;
    const { fresh } = this, all = fresh && ![...this.known.values()].some(({ on, owed }) => on === fresh && owed.length);
    this.late = false; this.app.stale(all ? fresh : null, quiet);
  }
  /** Send it, and ask for the screen as it is afterwards in the same answer: not while others wait, the last of them does; nor for
   *  what is done aside, whose screen may be older than one that others brought; and not where it leads somewhere else. Where the answer
   *  says who somebody is from now on, the screen is theirs. */
  private send({ of, action, body, visit }: One, key?: string): Promise<Answered | null> {
    if (action.sign) return this.app.signs(action, action.sign, body, of.on).catch(() => null);
    const { session } = action, secret = session !== undefined, then = !action.go && !action.aside && (!visit || visit.went) && this.line.waits.length <= 1;
    return this.app.ask(action.method, action.path, secret ? { ...body, session: this.app.session } : body, {
      on: of.on, then: then && !secret, as: then ? session : undefined, lasts: !secret && !action.each, quiet: true, key,
    }).catch(() => null);
  }

  /** This device keeps it until the origin can be reached. */
  private keeps(one: One, r: Answered, by: number): Outcome {
    const { line } = this, { of } = one, decided = async (): Promise<Outcome> => {
      for (let wait = 1000; ; wait = Math.min(wait * 1.2, 5000)) {
        await new Promise((over) => setTimeout(over, wait));
        if (line !== this.line) return { what: "unreachable" };
        // Asked for again under its key, it is still that change, and the answer is what has become of it.
        const by = this.app.stamp(), now = await this.send(one, r.key);
        if (!now || now.away || now.status === 202) continue;
        of.kept--; this.late = true; this.fresh = null;
        const outcome = await this.came(one, now, by);
        this.settles();
        return outcome;
      }
    };
    if (one.visit) one.visit.late = true;
    of.kept++;
    this.app.tell("kept");
    this.takes(of, r, by);
    return this.hears(one, { what: "kept", change: { id: r.answer.id, settled: decided() } });
  }

  /** An answer, as whoever pressed hears it; and with it the screen as it is now. `by`: when it was sent. `at`: what is asked for after that shows it. */
  private async came(one: One, r: Answered | null, by: number, at = this.app.stamp()): Promise<Outcome> {
    const { app } = this, { of, action } = one, only = looks(action.method);
    // Somebody else is here by now, and it is nothing of theirs.
    if (one.who !== app.view.who) return this.hears(one, { what: "unreachable" });
    if (action.sign && r) return this.hears(one, this.wasSigned(one, action.sign, r));
    if (!r || r.away) {
      const said: string | undefined = r?.answer?.error?.message;
      // (Nobody waited for what is done aside, or only looks.)
      if (!action.aside && !only) this.era++;
      if (!one.gives?.signal.aborted) app.tell("unreachable", said);
      return this.hears(one, { what: "unreachable", said });
    }
    const { answer, ok, status, pending } = r, to = ok && one.visit && !one.visit.went ? leads(action.visit!.to, app.back, answer) : null;
    if (to) return this.goesThere(one, to);
    const outcome: Outcome = ok
      ? { what: "done", said: action.done && told(action.done, answer), answer, go: action.go ? app.to(action.go, answer) : undefined, change: pending ? app.agreed(pending, action.body) : undefined }
      : unknown(answer) ? { what: "unreachable", said: answer.error.message }
      : { what: "refused", said: answer?.error?.message, why: answer?.error?.why, status, fields: inputs(answer, action.body) };
    // (Nothing is known of the buttons for whoever comes now, but of the one that let them in.)
    if (ok && action.session !== undefined) {
      const token = action.session ? answer?.[action.session] : "";
      await app.signed(token, r.then ? of.on : undefined); this.known.set(of.key, of);
      // (The screen that came along is that person's.)
      r = { ...r, session: token };
    }
    // What went well without a word of its own is no longer refused, or out of reach.
    if (!ok || outcome.said) app.tell(outcome.what, outcome.said); else if (!only) app.hush("refused", "unreachable");
    if (of.last === one) of.outcome = outcome;
    this.look(of);
    // (The screen that comes with it shows it, and whatever had been answered before it was sent.)
    if (!this.takes(of, r, by) && ok && !only) of.owed.push(at);
    if (outcome.go !== undefined && (of.on.shown || one.visit?.back)) of.on.whenShown(() => app.onGo(outcome.go!));
    return this.hears(one, outcome);
  }
  /** The answer said where to. When they are back it is sent once more, with what they came back with. */
  private async goesThere(one: One, to: string): Promise<Outcome> {
    // (Days later, or with no connection, nobody is sent anywhere. Pressed again it begins anew.)
    if (one.visit!.late) return this.hears(one, { what: "unreachable" });
    this.going.push(one); this.shows(one.of);
    const said = await this.visits(one, to);
    if ("what" in said) { this.over(one); return this.hears(one, said); }
    this.brings(one, said);
    const by = this.app.stamp(), r = await this.send(one);
    this.over(one);
    return r?.status === 202 && r.answer?.pending ? this.keeps(one, r, by) : this.came(one, r, by);
  }
  /** What the device said when it was to sign something: the text that it made stands on the screen, or why there is none is said for the field of that name. */
  private wasSigned({ of: { on }, panel, action }: One, sign: Sign, { ok, status, answer }: Answered): Outcome {
    const { app } = this;
    if (!ok) { app.tell("refused"); return { what: "refused", status, why: answer?.error?.why, fields: { [sign.into]: answer?.error?.message } }; }
    const { id, made, expires } = answer, said = action.done && told(action.done, answer), go = action.go ? app.to(action.go, answer) : undefined;
    on.signed(panel, sign, answer);
    if (said) app.tell("done", said); else app.hush("refused", "unreachable");
    if (go !== undefined && on.shown) queueMicrotask(() => app.onGo(go));
    return { what: "done", said, answer: { id, made, expires }, go };
  }
  private takes({ on }: Known, r: Answered, by: number): boolean { const took = !!r.then && on.take(r.then, r, by); if (took) this.fresh = on; return took; }

  /** This screen shows all that had been answered by then. */
  caughtUp(on: Screen, by: number): void {
    for (const known of this.known.values()) if (known.on === on && known.owed.length) { known.owed = known.owed.filter((at) => at > by); this.look(known); }
  }
  /** Nobody is at this screen any more. What came of what was pressed there was for whoever was. */
  left(on: Screen): void { this.giveUp((of) => of.on === on); for (const known of this.known.values()) if (known.on === on) { known.stays = false; this.drop(known); } }
  /** Somebody else is at the page now. What waits was pressed by whoever was there before, and is not sent in another's name. */
  forget(): void { this.era++; this.line = { last: Promise.resolve(), waits: [] }; this.giveUp(() => true); this.known.clear(); }
  /** Whoever only wanted to look does not any more. */
  private giveUp(which: (of: Known) => boolean): void { for (const { of, gives } of this.going) if (gives && which(of)) { of.last = undefined; gives.abort(); } }

  private busy(known: Known): boolean { return this.going.some(({ of }) => of === known); }
  private drop(known: Known): void { if (!this.busy(known) && !known.kept && !known.stays && this.known.get(known.key) === known) this.known.delete(known.key); }
  private look(known: Known): void {
    const { kept, owed, outcome, state } = known, sending = this.busy(known), underway = sending || kept > 0 || owed.length > 0;
    if (sending !== state.sending || underway !== state.underway || outcome !== state.outcome) known.state = { sending, underway, outcome };
  }
  private shows(known: Known): void { this.look(known); known.on.draw(); if (!known.on.shown) this.drop(known); }
  /** What came of a press, for whoever made it. The button shows it if it was the last: one made before that may be answered later. */
  private hears(one: One, outcome: Outcome): Outcome { if (one.of.last === one) one.of.outcome = outcome; this.shows(one.of); return outcome; }
}
