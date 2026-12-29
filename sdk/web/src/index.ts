// The appd SDK for the web: what a page needs to be the face of an application. It draws nothing
// and says nothing in words.
//
//   const app = new App(), screen = app.screen(app.place());
//   screen.subscribe(() => draw(screen.view));
//   app.onGo = (place) => open(app.href(place));
//
// The application's components say which screens there are and what is on them. Where somebody is, and how they came
// there, is the page's: its router's, or its history's. A place is what the application calls an address of its own; it can be
// opened, compared and kept, and says nothing else. A screen comes as panels, and a panel as pieces: an object with one
// key that says what it is (`{ "table": … }`). Which pieces there are is between the application's components and whatever
// draws them. What is understood in them is what a person can do:
//
//   an action   { method, path, body?, … }   can be pressed, and says what came of it (press.ts)
//   a place     a string, "book/42"          `screen` opens it, `href` is its address, `to` fills in what it leaves open
//   a value     { "$value": name }           in an action's body: what is handed over with the press by that name, or was `put`
//   follow      { path }                     while shown, where the device is goes to that address
//   renew       { path, every }              while shown, that address is asked every so many seconds
//
// Use it from anything that draws: `subscribe` and `view`, of the application and of a screen, are what React's
// useSyncExternalStore takes, and no more than a function to call and an object to read for anything else.
import { browser } from "./browser.ts";
import type { Device } from "./device.ts";
import { looks } from "./looks.ts";
import { filled, inputs, Presses, told, unknown, type Change, type Outcome, type Said } from "./press.ts";
import { kept, Screen, type Release } from "./screen.ts";
import { Hands, handed, type Sign } from "./signed.ts";
import type { Visits } from "./visit.ts";

export type { Carrier, Device } from "./device.ts";
export type { Action, Change, Outcome } from "./press.ts";
export type { Panel, Piece, Release, Screen, ScreenView } from "./screen.ts";
export type { Handed, Sign } from "./signed.ts";
export type { Came, Visit, Visits } from "./visit.ts";
/** Where something is in the application, as its components say it. */
export type Place = string & { readonly __place: true };
/** A way in, for a menu or a row of tabs. */
export interface Way {
  id: string; from: string; team?: string; label: string; icon?: string; to: Place; badge?: string; mode?: string; release?: Release;
  /** Is this place that way in, or one below it? To mark the one somebody is on. */
  holds(place: Place): boolean;
}
/** What came of asking a device for its owner. `none`: it has no way to ask, or not here. */
export type Owned = "yes" | "no" | "none";
/** The last thing to tell the person, for a page that has one place for that. `said` is the application's own wording,
 *  when it gave one. `waiting`: something was pressed three seconds ago, and has no answer yet. It goes with the answer: show it until
 *  then, however long that is. */
export interface Notice { what: "done" | "refused" | "kept" | "waiting" | "unreachable" | "read" | "unread" | "asks" | "denied" | "unasked"; said?: string; at: number }
/** The connection. `down`: this device answers by itself, because the origin cannot be reached or has yet
 *  to hear what was done here without it. `ready`: it could, as things are now.
 *  `waiting`: changes made here that are still to be sent. `unapplied`: changes made here that could
 *  not be applied in the end. */
export interface Link { down: boolean; ready: boolean; waiting: number; unapplied: number }
/** The application, whichever of its screens is shown. */
export interface View {
  /** False until the first answer. */
  ready: boolean;
  /** What the application says of itself: `kind`, `brand`, `accent`, `media`, … */
  shell: Record<string, any>;
  ways: Way[];
  link: Link;
  notice: Notice | null;
  /** Another number each time somebody signs in or out: what was typed before was somebody else's. */
  who: number;
}
/** An answer to a request. `then`: the screen that was asked for with it. `away`: nobody there can say, now. `pending`: this
 *  device did it by itself, and the origin has yet to agree; its name among those. `alone`: a device said it that could not reach the origin. `session`: who asked. `key`: which change it is. */
export interface Answered { ok: boolean; status: number; body: any; answer: any; then: any; away: boolean; alone: boolean; pending: string | null; session: string; key: string }
/** `on`: the screen it is asked from. `lasts`: sent again after its answer was lost, it is the same change, and not one more. `key`: it
 *  is this change, which was sent before. */
interface Asks { on?: Screen; then?: boolean; as?: string; reads?: boolean; lasts?: boolean; quiet?: boolean; over?: AbortSignal; key?: string }
/** A change that is about to be sent. `said`: its body as it is sent. `key`: its own, from the first time that it is sent. @internal */
export interface Sends { method: string; path: string; said?: string; lasts?: boolean; key?: string }
/** One of those that have no answer. */
interface Unanswered { what: string; key: string; at: number }

const same = (a: unknown, b: unknown): boolean => JSON.stringify(sorted(a)) === JSON.stringify(sorted(b));
/** How long to wait before asking again: about this long, and never as long as everybody else who was refused in the
 *  same moment, or all of them would be back in the same moment too. `said`: for how many seconds whoever refused
 *  wants to be left alone, where that is more than a moment. Then it is no less. @internal */
export const again = (wait: number, said?: string | null): number => (Number(said) > 1 ? Number(said) * 1000 * (1 + Math.random()) : wait * (0.5 + Math.random()));
const sorted = (v: any): any => (v && typeof v === "object" && !Array.isArray(v) ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted(v[k])])) : v);
/** For how long a change whose answer was lost is still that change, when it is sent again. */
const LASTS_MS = 12 * 3600e3;
/** A name as one part of an address, whatever is in it: as the shell writes it too. */
const written = (name: string): string => encodeURIComponent(name).replace(/%(?:2[46BC]|3[ABD]|40)/g, decodeURIComponent);
/** The parts of an address behind its host, and behind the node it leads through, "@…". */
const parts = (address: string): string[] => { const all = address.replace(/^[a-z][a-z\d+.-]*:\/\/[^/?#]*/i, "").replace(/[?#].*/s, "").split("/").filter(Boolean); return all[0]?.startsWith("@") ? all.slice(1) : all; };
/** So many screens are kept, for whoever goes back to one. */
const KEPT = 40;

export class App {
  /** What there is to say of the application, now. A new object each time something in it changed. */
  view: View = { ready: false, shell: {}, ways: [], link: { down: false, ready: false, waiting: 0, unapplied: 0 }, notice: null, who: 0 };
  /** Something that was pressed leads there, and whoever pressed it is still on that screen. How to go is the page's to say. */
  onGo: (place: Place) => void = () => {};
  /** How the device is asked for its owner before a press that wants that (`"owner": "To lend this book"`): the app's to say, `passkey(app)`
   *  for one. While there is none, no such press happens. */
  owner?: (reason: string) => Promise<Owned>;
  /** How the person is asked whether they agree to a sentence, before this device signs something for them (`"sign"` of a button): the app's to say, over
   *  everything else there is on the page. While there is none, nothing is signed. */
  agree?: (sentence: string) => Promise<boolean>;

  /** @internal */
  readonly device: Device;
  // An address is /{app}/{scope}/{kind}/…, or the same behind /@{node} when the page was opened
  // through a machine that carries the application rather than at the origin.
  /** @internal */
  readonly base: string;
  /** @internal */
  readonly kind: string;
  /** The component that has the screens, as a node names it. */
  private readonly component: string;
  private readonly scope: string;
  private readonly from: string;
  /** What stands before the application's addresses. */
  private readonly host: string;
  private node: string;
  private readonly through: boolean;

  private listeners = new Set<() => void>();
  /** The last screens there were, by their places: the one that was asked for last is the last. */
  private screens = new Map<Place, Screen>();
  /** Those that somebody shows, or is about to: they are as they are now. */
  private awake = new Set<Screen>();
  /** @internal */
  readonly presses = new Presses(this);
  /** Whose page this is: a bearer token, or nobody's yet. */
  session: string;
  /** @internal */
  watch = "";
  /** Where the device is. @internal */
  at: { lat: number; lng: number } | null = null;

  /** The application at the address the page is at. Where this is no page, `device` says that, and all else that a browser is asked for. */
  constructor(device: Device = browser) {
    this.device = device;
    const address = device.address(), [app = "", scope = "", kind = ""] = parts(address);
    const [, host = "", node = ""] = /^([^/]*\/\/[^/?#]*)?(?:\/(@[^/?#]*))?/.exec(address)!;
    this.host = host;
    this.base = `${node ? `/${node}` : ""}/${app}/${scope}/`;
    this.kind = kind;
    this.scope = decodeURIComponent(scope);
    this.component = `${this.scope}/${decodeURIComponent(kind)}`;
    this.from = `appd:${app}/${scope}/${kind}:`;
    this.node = node.slice(1);
    this.through = !!node;
    this.session = this.recall("session");
    // Without a watch (it could not be opened, or it broke), what is shown is asked for now and then.
    setInterval(() => { if (!this.watch && device.seen()) this.load(true); }, 3000);
    device.others?.(() => void this.becomes(this.recall("session"), true));
    const came = device.visits?.came?.();
    if (came) this.presses.returns(came.note, came.at);
    this.listen(); void this.check(); void this.offerTools(); void this.goOn();
  }

  /** Hear of whatever changes in `view`, until what this returns is called. */
  subscribe = (changed: () => void): (() => void) => { this.listeners.add(changed); return () => this.listeners.delete(changed); };
  private say(more: Partial<View>): void { this.view = { ...this.view, ...more }; for (const changed of this.listeners) changed(); }
  /** `who` it is for, where that was asked for before: whoever is here instead of them by now is told nothing. @internal */
  tell(what: Notice["what"], said?: string, who = this.view.who): void { if (who === this.view.who) this.say({ notice: { what, said, at: Date.now() } }); }
  private asking = false;
  /** Somebody is being asked something. @internal */
  get asked(): boolean { return this.asking; }
  /** One question at a time. What is pressed meanwhile does not count, nor an answer for somebody who is not here any more: then it is `none` of these. */
  private async asks<T>(question: () => Promise<T | undefined>): Promise<T | undefined> {
    if (this.asking) return;
    this.asking = true;
    const { who } = this.view;
    let says: T | undefined;
    try { says = await question(); } catch { /* no way to ask, then */ }
    this.asking = false;
    for (const it of this.awake) it.heard("$asked");
    return who === this.view.who ? says : undefined;
  }
  /** Asks whether the person agrees to a sentence. Only a yes is one. @internal */
  async agrees(sentence: string): Promise<boolean> {
    if (!this.agree) { this.tell("unasked"); return false; }
    return (await this.asks(() => this.agree!(sentence))) === true;
  }
  /** Asks for the device's owner. What is pressed while somebody is asked already does not count, nor a yes for somebody who is not here any more. @internal */
  async owns(reason: string): Promise<boolean> {
    const { who } = this.view;
    if (this.asking) return false;
    const says = (await this.asks<Owned>(async () => this.owner?.(reason))) ?? "none";
    if (who !== this.view.who) return false;
    if (says === "yes") this.hush("asks"); else this.tell(says === "no" ? "denied" : "unasked");
    return says === "yes";
  }
  /** How somebody gets to an address outside and back, if this device has a way. @internal */
  get visits(): Visits | undefined { return this.device.visits; }
  /** Where they come back to. @internal */
  get back(): string { return this.visits?.back ?? this.host + this.href(this.home); }
  /** What somebody waits for and was told of, and when this device last had no connection. */
  private slow = new Set<object>();
  private cut = 0;
  /** Somebody waits for `it`, `since` then, and nobody answers yet: they are told so, once. A device that knows of no connection said that, which is
   *  more, and this is not said after it. @internal */
  slows(it: object, since: number, who: number): void {
    if (who !== this.view.who || this.view.link.down || since <= this.cut || this.slow.has(it)) return;
    this.slow.add(it); this.tell("waiting");
  }
  /** Nobody waits for that any more. @internal */
  over(it: object): void { if (this.slow.delete(it) && !this.slow.size) this.hush("waiting"); }
  /** It is not so any more, if that was the last there was to say. @internal */
  hush(...whats: Notice["what"][]): void { if (this.view.notice && whats.includes(this.view.notice.what)) this.say({ notice: null }); }

  // ---- places and screens -------------------------------------------------------------------
  /** Where the application begins. */
  readonly home = "" as Place;
  /** The place at an address: at the one the page is at, if none is given. One place has one text, however somebody wrote its address. */
  place(address: string = this.device.address()): Place {
    const read = (part: string) => { try { return written(decodeURIComponent(part)); } catch { return part; } };
    const at = parts(address).slice(3).map(read).join("/");
    return (at === this.view.shell.home ? "" : at) as Place;
  }
  /** The place that something leads to which leaves parts of it open, "book/{id}": each is that property of what is given. So a list says
   *  once where its rows lead, also those that come later in an answer. */
  to(way: Place | string, values: unknown): Place { return told(way, values, written) as Place; }
  /** The address of a place, for a link. */
  href(place: Place | string): string { return !place || place === this.view.shell.home ? this.base + this.kind : `${this.base}${this.kind}/${place}`; }
  /** The screen at a place, the same object for everybody who asks for that place. It is asked for at once, and is as it is now while
   *  somebody shows it (`subscribe`). Whoever goes back to one finds what it had, at once: the last ones are kept, and none for
   *  whoever signs in or out. */
  screen(place: Place | string): Screen {
    const at = this.place(this.href(place)), it = this.screens.get(at) ?? new Screen(this, at);
    this.screens.delete(at); this.screens.set(at, it);
    it.opens();
    return it;
  }
  /** The screen at a place where somebody is back who had left it from there: nobody asks for it before `it` is over. @internal */
  screenAfter(place: string, it: Promise<unknown>): Screen {
    const on = new Screen(this, this.place(this.href(place)));
    on.waitsFor(it); this.screens.set(on.place, on); on.opens();
    return on;
  }
  /** @internal */
  opens(it: Screen): void { this.awake.add(it); if (!this.screens.has(it.place)) this.screens.set(it.place, it); }
  /** @internal */
  left(it: Screen): void {
    this.awake.delete(it); this.presses.left(it);
    this.seen = this.seen.map((one) => (one?.on === it ? null : one));
    this.keeps(KEPT);
  }
  /** No more than so many screens, but those that are shown. */
  private keeps(most: number): void { for (const [at, it] of this.screens) if (this.screens.size > most && !this.awake.has(it)) this.screens.delete(at); }
  /** What is shown may be another now. `fresh`: not this one. @internal */
  stale(fresh: Screen | null, quiet = false): void { for (const it of this.awake) if (it !== fresh) it.soon(quiet); }
  private load(quiet = false): void { for (const it of this.awake) void it.load(quiet); }
  /** What a screen's answer says of the application. */
  private nav: any[] = [];
  /** @internal */
  heard(v: any): void {
    const shell = v.shell?.same ? this.view.shell : kept(v.shell ?? {}, this.view.shell), nav = kept(v.nav ?? [], this.nav);
    if (this.view.ready && shell === this.view.shell && nav === this.nav) return;
    // (Opened by its name before anybody said that it is where the application begins, that screen is the one there.)
    const begins = this.screens.get(shell.home);
    if (begins) { this.screens.delete(shell.home); this.screens.set(this.home, begins); }
    const at = (place: string) => this.place(this.href(place)), holds = (to: string) => (place: Place) => { const way = at(to), here = at(place); return here === way || (!!way && here.startsWith(`${way}/`)); };
    this.nav = nav; this.say({ ready: true, shell, ways: nav.map((way: any) => ({ ...way, holds: holds(way.to) })) });
  }
  private stamps = 0;
  /** Which came first: a number for each thing that happens, a later one's higher. @internal */
  stamp(): number { return ++this.stamps; }

  // ---- what is read, and what one device hands another ----------------------------------------
  /** @internal */
  readonly hands = new Hands(this);
  /** What was read, in whichever way: what one device hands another, or what a `scan` asked for. */
  async read(code: string, scan: { to?: string; press?: (read: { code: string }) => Promise<unknown> } | null = null): Promise<void> {
    if (handed(code)) {
      const { who } = this.view, r = await this.ask("POST", "_read", { code: code.trimStart() }).catch(() => null);
      if (!r?.ok) return this.tell("unread", r?.body?.error?.message, who);
      const { shown } = this.view.shell;
      if (r.body.shown) return shown ? this.onGo(`${shown}/${r.body.shown.id}` as Place) : this.tell("unread");
      // It answers something that was signed here: whoever holds this device sees that where they had pressed.
      const { consent, says } = r.body.slip, at = [...this.screens.values()].find((one) => one.answered(consent, says));
      this.tell("read");
      if (at && !at.shown) this.onGo(at.place);
      return;
    }
    if (scan?.to) return this.onGo(this.to(scan.to, { code }));
    if (scan?.press) return void (await scan.press({ code }));
    this.tell("unread");
  }
  /** Can this device show who the person is? Only one that carries the application has a key. */
  get shows(): boolean { return !!this.node; }
  /** Have this device sign what a button says, once the person said yes. (Where the page has no device of its own for that, the answer says so.) @internal */
  signs(said: Said, { agrees, holds, records }: Sign, body: unknown, on: Screen): Promise<Answered> {
    return this.ask("POST", "_present", { for: this.purpose(said, body), agrees, holds, records }, { on, quiet: true });
  }
  /** What the person agrees to: one request, in the scope that the page is of. */
  private purpose({ method, path }: Said, body: unknown): { scope: string; method: string; path: string; body: unknown } {
    return { scope: this.scope, method, path: `/${path.replace(/^\//, "")}`, body: body ?? null };
  }
  /** Is this what a button here asks for? @internal */
  isFor(purpose: unknown, said: Said, given: (name: string) => unknown): boolean { return same(purpose, this.purpose(said, filled(said.body, {}, given))); }
  /** What this device signed lately for whoever is here, the last first, and what came back for each. @internal */
  async shown(): Promise<{ id: string; for: unknown; slip?: { says: string; by: string } }[]> {
    const r = this.node ? await this.ask("GET", "_present", undefined, { quiet: true }).catch(() => null) : null;
    return r?.ok ? r.body.presentations : [];
  }
  /** Make what shows who the person is, and that they agree to one request (the older `present`, which asks nothing). */
  async present(offer: { for: unknown; records: unknown }): Promise<{ code: string; minutes: number } | null> {
    const { who } = this.view, r = await this.ask("POST", "_present", { for: offer.for, records: offer.records }).catch(() => null);
    if (!r?.ok) { this.tell("refused", r?.body?.error?.message, who); return null; }
    return { code: r.body.code, minutes: Math.round((r.body.expires - r.body.made) / 60000) };
  }
  /** What came back for that, if something did. */
  async presented(offer: { for: unknown }): Promise<{ says: string; by: string } | null> {
    return (await this.shown()).find((one) => same(one.for, offer.for) && one.slip)?.slip ?? null;
  }
  /** What this device gives back for what it was shown. */
  async slip(id: string): Promise<string | null> {
    const r = await this.ask("GET", `_shown/${encodeURIComponent(id)}`).catch(() => null);
    return (r?.ok && r.body.slip?.code) || null;
  }

  // ---- asking -------------------------------------------------------------------------------
  /** Send a request to an address of the application's host. */
  private send(path: string, request?: RequestInit): Promise<Response> { return (this.device.ask ?? fetch)(this.host + path, request); }
  private newKey(): string { return Array.from(this.device.random(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join(""); }
  private recall(k: string): string { try { return this.device.get(this.from + k); } catch { return ""; } }
  /** What this returns is over once it is kept; nothing: it is. */
  private keep(k: string, v: string): Promise<void> | undefined { try { return (this.device.set(this.from + k, v) as Promise<void> | undefined)?.catch(() => { /* not kept */ }); } catch { /* not kept */ } }
  /** Whose page this is from now on. Of whoever it was nothing is on it any more, at once, and what this device was given for them is
   *  deleted: then it is asked for what is there for whoever it is now. */
  signed(token = "", fresh?: Screen): Promise<void> { return this.becomes(token, false, fresh); }
  /** `elsewhere`: it was said to another page of the application, which sees to what is kept. `fresh`: whoever it is now has this screen already: it came
   *  with the answer that let them in. */
  private async becomes(token: string, elsewhere = false, fresh?: Screen): Promise<void> {
    const was = this.session; if (token === was) return;
    this.session = token; if (!elsewhere) this.keep("session", token);
    void this.offerTools();
    // (A key counts only for whoever sent it: asked again in another's name, a change would be done once more.)
    this.presses.forget(); this.hands.forget(); if (!elsewhere) this.keep("unanswered", "");
    if (was) {
      this.keeps(0); this.slow.clear(); for (const it of this.awake) it.forget();
      // (The ways in stay, or the page would jump: without what they say of somebody. Which there are the next answer says.)
      this.nav = []; this.say({ who: this.view.who + 1, notice: null, ways: this.view.ways.map(({ badge: _, mode: __, ...way }) => way) });
      if (this.node && !elsewhere) await this.send(`/_edge/nodes/${encodeURIComponent(this.node)}/leave`, { method: "POST" }).catch(() => {});
      for (const it of this.awake) if (it !== fresh) void it.load();
    }
    // (A node hears who is here by what they ask it. That is little, for all of it is there.)
    if (this.node) fresh?.soon(true);
  }
  /** The last change asked for at each path, while it has no answer: written down, with its key, before it is sent. Sent again, even
   *  after the page was closed, it is the same change, and not one more; unless something else was asked for there since. Several, where
   *  they went in one request: nobody knows of any of them whether it was done. */
  private unanswered(): Map<string, Unanswered[]> {
    try {
      const all = Object.entries<Unanswered | Unanswered[]>(JSON.parse(this.recall("unanswered") || "{}")).map(([path, had]) => [path, [had].flat().filter(({ at }) => Date.now() - at < LASTS_MS)] as const);
      return new Map(all.filter(([, had]) => had.length));
    } catch { return new Map(); }
  }
  private unanswer(all: Map<string, Unanswered[]>): Promise<void> | undefined { return this.keep("unanswered", all.size ? JSON.stringify(Object.fromEntries(all)) : ""); }
  /** Each of these gets the key it is sent with, and those that last are written down: what this returns is over once they are. */
  private keyed(sends: Sends[]): Promise<void> | undefined {
    const all = this.unanswered(), these = new Set<string>(), at = Date.now();
    let noted = false;
    for (const one of sends) {
      const had = all.get(one.path) ?? [], what = `${one.method} ${one.said ?? ""}`;
      const it = one.lasts ? had.findLast((it) => (one.key ? it.key === one.key : it.what === what && !these.has(it.key))) : undefined, anew = !one.key && !it;
      one.key ??= it?.key ?? this.newKey();
      these.add(one.key);
      if (it) it.at = at; else if (one.lasts && anew) all.set(one.path, [...had.filter(({ key }) => these.has(key)), { what, key: one.key, at }]);
      noted ||= !!it || !!(one.lasts && anew);
    }
    return noted ? this.unanswer(all) : undefined;
  }
  /** These have their answers. One that a device kept and has not done yet (202), or of which nobody knows how far it got, asked for again, is still that change; and what was asked
   *  for before one of them, at the same path, is over either way. */
  private told(sends: Sends[], answers: Answered[]): void {
    const all = this.unanswered();
    let less = false;
    answers.forEach(({ away, status, answer }, n) => {
      const { path, key, lasts } = sends[n]!, had = all.get(path) ?? [], i = lasts && !away ? had.findIndex((one) => one.key === key) : -1, left = had.slice(status === 202 || unknown(answer) ? i : i + 1);
      if (i < 0 || left.length === had.length) return;
      less = true; if (left.length) all.set(path, left); else all.delete(path);
    });
    if (less) this.unanswer(all);
  }
  /** Ask, and ask again while nobody is there to answer: what holds this application is being
   *  taken over by another process, or another region. That takes seconds, or half a minute. What else answers in appd's place (a page
   *  to sign in to a network, a firewall, a proxy that says when everything is back) is nobody: only appd knows what became of a request.
   *  And an answer that breaks off in the middle is none. */
  private async persist(who: number, send: () => Promise<Response>, quiet?: boolean, over?: AbortSignal): Promise<{ r: Response; text: string }> {
    const since = Date.now(), until = since + 60_000;
    try { for (let wait = 300; ; wait = Math.min(wait * 1.6, 2500)) {
      let r: Response | null = null, text = "", failure: unknown = null;
      try { const came = await send(); text = await came.text(); r = came; } catch (e) { failure = e; }
      if (over?.aborted) throw over.reason;
      if (r && !r.headers.has("x-appd")) { r = null; failure = new TypeError("this is no answer of appd's"); }
      if (r && !r.headers.get("retry-after")) return { r, text };
      if (Date.now() > until || (failure && !this.device.online())) { if (r) return { r, text }; throw failure; }
      if (wait > 700 && !quiet) this.slows(send, since, who);
      await new Promise((done) => setTimeout(done, again(wait, r?.headers.get("retry-after"))));
    } } finally { this.over(send); }
  }
  /** Ask a route of the application, as whoever is at the page. To press a button is the way to do what an
   *  action says; this is for what a page has to know that no panel told it. Where somebody else is at the page before it is
   *  answered, it fails, as it does where nobody answers: what comes is not for them. */
  async ask(method: string, path: string, body?: unknown, { on, then, as, reads, lasts, quiet, over, key }: Asks = {}): Promise<Answered> {
    // A change has a key of its own: sent again with it, it still happens once.
    // (What is said to sign in is not written down; signing in twice does no harm.)
    const { session } = this, { who } = this.view, one: Sends = { method, path, said: body === undefined ? undefined : JSON.stringify(body), lasts, key }, noted = looks(method) ? undefined : this.keyed([one]);
    if (noted) await noted;
    const { r, all } = await this.requests(who, session, this.base + path.replace(/^\//, ""), one, { ...on?.says({ then, as, reads }), ...(one.key && { "idempotency-key": one.key }) }, { on, quiet, over });
    const both = (then || as) && all && "answer" in all && "then" in all, answer = both ? all.answer : all, away = !!r.headers.get("retry-after") || answer?.error?.code === "OFFLINE";
    const answered = { ok: r.ok, status: r.status, body: all, answer, then: both ? all.then : null, away, alone: r.headers.has("x-appd-offline"), pending: r.headers.get("x-appd-pending"), session, key: one.key ?? "" };
    if (lasts) this.told([one], [answered]);
    if (who !== this.view.who) throw new Error("somebody else is here now");
    return answered;
  }
  /** Nobody there takes several changes in one request: they are sent one by one, until the page is opened again. */
  private apart = false;
  /** Several changes in one request, done in their order (framework/core/src/together.rs): an answer for each, as if it had been asked for by
   *  itself. Fewer: the rest was not begun. None: these are to be sent one by one, under the keys they have by now. @internal */
  async together(sends: Sends[], { on, then }: { on: Screen; then: boolean }): Promise<Answered[]> {
    const { session } = this, { who } = this.view, [, start, scope] = /^(.*\/)([^/]*)\/$/.exec(this.base)!, noted = this.keyed(sends);
    if (noted) await noted;
    const said = JSON.stringify({ scope, asks: sends.map(({ key, method, path, said }) => ({ key, method, path: `/${path.replace(/^\//, "")}`, body: said })) });
    const { r, all } = await this.requests(who, session, `${start}_together`, { method: "POST", said }, on.says({ then }), { on, quiet: true });
    if (who !== this.view.who) throw new Error("somebody else is here now");
    if (!Array.isArray(all?.answers)) {
      if (r.headers.has("retry-after")) throw new Error("nobody is there to answer");
      // (An appd that knows nothing of it takes it for an address where nothing is.)
      if (r.status === 404) this.apart = true;
      return [];
    }
    const answers = all.answers.map(({ status, headers, answer }: any, n: number): Answered => ({
      ok: status >= 200 && status < 300, status, body: answer, answer, then: n === all.answers.length - 1 ? all.then : null,
      away: answer?.error?.code === "OFFLINE", alone: r.headers.has("x-appd-offline"), pending: headers["x-appd-pending"] ?? null, session, key: sends[n]!.key!,
    }));
    this.told(sends, answers);
    return answers;
  }
  /** Whether several changes may go in one request. @internal */
  get joins(): boolean { return !this.apart; }
  /** One request, until somebody answers it, and what is in the answer. */
  private async requests(who: number, session: string, path: string, { method, said }: Pick<Sends, "method" | "said">, more: Record<string, string>, { on, quiet, over }: Asks): Promise<{ r: Response; all: any }> {
    const headers: Record<string, string> = { accept: "application/json", ...more };
    if (session) headers.authorization = `Bearer ${session}`;
    if (said !== undefined) headers["content-type"] = "application/json";
    const { r, text } = await this.persist(who, () => this.send(path, { method, headers, body: said, signal: over }), quiet, over);
    let all: any = null;
    // (For somebody else by now: nothing of it is remembered.)
    try { all = on && who === this.view.who ? on.reads(text) : JSON.parse(text); } catch { /* no JSON */ }
    // Answered by a device that could not reach the origin.
    if (r.headers.get("x-appd-offline")) { this.node ||= "default"; this.recheck(); } else if (this.view.link.down) this.recheck();
    return { r, all };
  }
  /** Something this device did by itself, and what the origin makes of it. Nobody is asked before somebody wants to know. `body`: as the
   *  button says it, for the names of its inputs. @internal */
  agreed(id: string, body?: unknown): Change {
    const settles = async (): Promise<Outcome> => {
      for (let wait = 1000; ; wait = Math.min(wait * 1.5, 10_000)) {
        // The device says what became of what whoever is signed in did, and of nobody else's: signed in again, it is still theirs.
        const { session } = this, said = await this.send(`${this.base}_changes`, { headers: session ? { authorization: `Bearer ${session}` } : {} }).catch(() => null);
        const it = said?.ok && (await said.json().catch(() => null))?.changes?.find((one: any) => one.id === id);
        if (session !== this.session) continue;
        if (said && !it && said.status < 500) return { what: "unreachable" };
        if (it?.state === "applied" || it?.state === "settled") return { what: "done", answer: it.answer };
        if (it?.state === "refused" && unknown(it.answer)) return { what: "unreachable", said: it.answer.error.message };
        if (it?.state === "refused") return { what: "refused", said: it.reason ?? undefined, why: it.answer?.error?.why, status: it.status, fields: inputs(it.answer, body) };
        await new Promise((over) => setTimeout(over, wait));
      }
    };
    let settled: Promise<Outcome> | undefined;
    return { id, get settled() { return (settled ??= settles()); } };
  }

  // ---- where the device is ----------------------------------------------------------------------
  private locating = false;
  /** @internal */
  locate(): void {
    if (this.locating) return;
    this.locating = true;
    this.device.locate?.((next) => {
      const was = this.at;
      if (was && Math.abs(next.lat - was.lat) <= 0.000015 && Math.abs(next.lng - was.lng) <= 0.000015) return;
      this.at = next; if (this.view.shell.place) this.stale(null);
      for (const it of this.awake) void it.tellPlace();
    });
  }

  // ---- hearing that something changed -----------------------------------------------------------
  /** The screens that are watched. Each has a name of its own among them, which the next one gets when nobody shows it any more,
   *  and a number: a read of the one that had the name before says nothing of this one. */
  private seen: ({ on: Screen; n: number } | null)[] = [];
  private reads = 0;
  /** @internal */
  noted(on: Screen): string {
    let i = this.seen.findIndex((one) => one?.on === on);
    if (i < 0) { i = this.seen.indexOf(null); if (i < 0) i = this.seen.length; this.seen[i] = { on, n: ++this.reads }; }
    return `screen${i || ""};n=${this.seen[i]!.n}`;
  }
  private backoff = 500;
  private listen(): void {
    const later = () => { setTimeout(() => this.listen(), again(this.backoff)); };
    const address = `${this.host.replace(/^http/, "ws")}${this.base}_watch`;
    let socket: Pick<WebSocket, "onmessage" | "onclose">;
    try { socket = this.device.hear?.(address) ?? new WebSocket(address); } catch { return later(); }
    socket.onmessage = (e) => {
      const said = JSON.parse(e.data);
      if (said.link) this.recheck();
      if (said.watch) { this.watch = said.watch; this.backoff = 500; this.load(); }
      else if (Array.isArray(said.changed)) said.changed.forEach((name: string) => this.seen[Number(name.slice(6))]?.on.soon());
      else this.stale(null);
    };
    socket.onclose = () => { this.watch = ""; this.backoff = Math.min(this.backoff * 2, 8000); later(); };
  }
  /** The device carries the application itself, as its node: that is what was asked, as whoever asked, from now on. This screen, to begin with. */
  private carried = false;
  private async goOn(): Promise<void> {
    if (this.through) return;
    await this.device.carrier?.begin(this.base, {
      taken: async (node) => { if (this.node !== node) { this.node = node; this.carried = true; this.load(); this.tick(); this.recheck(); } },
      said: () => { this.recheck(); this.stale(null); },
      woke: () => this.tick(),
    });
  }
  private ticking = 0;
  /** It has no time of its own: an app that is looked at tells it to catch up. */
  private tick(): void {
    clearTimeout(this.ticking);
    if (!this.device.seen()) return;
    this.device.carrier!.tick();
    // The device says it has no connection. Whether the origin can be asked all the same, asking tells.
    const { down, waiting } = this.view.link, online = this.device.online(); if (!online && !down) this.load();
    this.ticking = setTimeout(() => this.tick(), down || waiting || !online ? 1000 : 30_000);
  }
  private checking = 0;
  private recheck(): void { clearTimeout(this.checking); this.checking = setTimeout(() => void this.check(), 60); }
  /** A machine that carries the application goes on answering when it cannot reach the origin, and
   *  keeps what was done to send later: how that is. */
  private async check(): Promise<void> {
    if (!this.node) return;
    let said: any = null;
    try { const r = await this.send(`/_edge/nodes/${encodeURIComponent(this.node)}`); said = r.ok ? await r.json() : null; } catch { /* it is away itself */ }
    if (!said) return;
    const link: Link = { down: said.link === "down", ready: said.behind === false && said.components.some((c: string) => c.startsWith(`${this.component} `)), waiting: said.outbox?.pending ?? 0, unapplied: (said.outbox?.refused ?? 0) + (said.outbox?.held ?? 0) };
    if (link.waiting && !this.view.link.waiting && this.carried) this.device.carrier!.holds();
    const { down } = this.view.link;
    if (link.down) { this.cut = Date.now(); this.slow.clear(); this.hush("waiting"); }
    if (!same(link, this.view.link)) { this.say({ link }); if (this.carried) this.tick(); }
    // (What is only there with no connection.)
    if (link.down !== down) for (const it of this.awake) it.draw();
  }

  // ---- the device's own assistant (in a browser: WebMCP) --------------------------------------------
  // What the application offers assistants (ADR 61), handed to the device: an assistant in it can
  // use them as the person at this app. appd checks the input and asks the tool's own route; a
  // tool that changes something says so, and the device asks the person first.
  private offered: AbortController | null = null;
  private async offerTools(): Promise<void> {
    const context = this.device.assistant?.();
    if (!context || this.through) return;
    this.offered?.abort();
    const mine = (this.offered = new AbortController());
    const listed = await this.ask("GET", `tools/${this.kind}`).catch(() => null);
    if (mine.signal.aborted || !listed?.ok) return;
    await Promise.allSettled((listed.body?.tools ?? []).map((tool: any) => context.registerTool({
      name: tool.name, description: tool.description, inputSchema: tool.input, annotations: { readOnlyHint: !tool.acts, consequentialHint: !!tool.acts },
      execute: async (input: unknown) => {
        const r = await this.ask("POST", `_tools/${this.kind}/${tool.name}`, input ?? {});
        if (!r.ok) throw new Error(r.body?.error?.message ?? `refused (${r.status})`);
        this.load();
        return r.body;
      },
    }, { signal: mine.signal })));
  }
}
