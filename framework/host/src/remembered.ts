// What components said, and all they were told before they said it.
//
// A component knows what it is asked, and what it is told when it asks something itself. There is nothing else it could
// go by: told the same again, it says the same again, and need not run for that. So for somebody who only looks,
// what it asked the last time is asked once more, for whoever looks now and in the same order. Where every answer
// is as it was, so is what it says. With the first that is not, it runs, and is handed the answers there are (ADR 106).
//
// Nothing here is believed to be still so. Which version runs, who is asking and what a record holds are looked up each
// time, and only the work in between is spared. A component that lets something else decide as well, a variable it
// keeps from one request to the next, is found out: every so often one runs that need not, and what it says is compared.
//
// How something is asked, and how a component is run, is for whoever calls this to say (context.ts). The test plays both,
// with thousands of applications that are made up (framework/host/remembered.test.mjs).

/** What a component is told, as its guest reads it: `{"ok":…}`, or `{"error":…}`. */
export type Told = string;

/** Something a component asked, as it put it. It is kept with the answers there were to it, and with it whatever
 *  whoever answers worked out about it (`known`): they are asked with this very object the next time. */
export class Question {
  text: string;
  /** It is answered where the component runs, by the request itself: whom it is for, which minute it is. */
  here: boolean;
  known: any = null;
  constructor(text: string, here = false) { this.text = text; this.here = here; }
}
type Step = [question: Question, told: Told];

/** How a component was run, and what of that is to be known of it. */
export interface Ran {
  told: Told;
  /** How many of the answers it was handed it came to ask for. All of them, if it takes the course it took before. */
  used: number;
  /** What was answered where it ran, each after so many of the answers from here. */
  here: [after: number, text: string, told: Told][];
  logs: string[];
  /** It asked for something that is another each time: what. */
  never: string | null;
  /** It has dice of its own: the libraries of its language took randomness once, and go on from that by themselves. */
  dice: boolean;
}
/** Something a component is asked, by somebody who only looks. */
interface Call {
  /** Which component, in which application and with which configuration (an episode), and which build of its code. */
  episode: string;
  build: string;
  /** What of it: the entrypoint and method. `request`: all that it is asked, as it reads it. */
  what: string;
  request: string;
  answers(question: Question): Promise<Told>;
  /** `why`: it runs because it was never asked this, or is told something new, or has yet to say the same twice, or to
   *  see whether it does the same as before. */
  runs(handed: [text: string, told: Told][], answers: (text: string) => Promise<Told>, why: Why): Promise<Ran>;
  logs(line: string): void;
  /** It was asked the same and told the same, and did not do the same. */
  differs(how: How): void;
}
type How = "said something else" | "asked for something else";
type Why = "it was not asked this before" | "it is told something else" | "it has dice of its own" | "to compare" | "it is never remembered";

/** Where a component asks something, after the answers that lead here. */
class Asks {
  up: Asks | Asked;
  by: Told;
  bytes: number;
  question: Question;
  next = new Map<Told, Asks | Says>();
  constructor(up: Asks | Asked, by: Told, question: Question) { this.up = up; this.by = by; this.question = question; this.bytes = EACH + 2 * (by.length + 2 * question.text.length); }
}
/** Where it ends, and what it says there. */
export class Says {
  up: Asks | Asked | null = null;
  by: Told = "";
  bytes = 0;
  told: Told;
  logs: string[];
  /** It may be said again. One with dice of its own has to have said it twice. */
  sure: boolean;
  used = 0;
  /** What whoever calls this worked out about it, and how many bytes of that count (`beside`). */
  known: any = null;
  beside = 0;
  constructor(told: Told, logs: string[] = [], sure = true) { this.told = told; this.logs = logs; this.sure = sure; }
}
/** One request to a component: all the courses it took. */
class Asked {
  book: Book;
  request: string;
  bytes: number;
  first: Asks | Says | undefined = undefined;
  constructor(book: Book, request: string) { this.book = book; this.request = request; this.bytes = EACH + 2 * request.length; }
}
/** All that is kept of one episode. */
interface Book { episode: string; build: string; asked: Map<string, Asked>; again: Map<string, number>; gone: boolean }

/** How long something stays that nobody uses. */
export const KEPT_MS = 5 * 60_000;
/** When it was used last is noted this often. */
const NOTED_MS = 1_000;
/** What is around each piece of text: an estimate, in bytes. */
const EACH = 300;
/** One run may take this part of all there is room for. */
const PART = 16;
/** One in so many runs although it need not, once there were more of them. */
const COMPARED = 512, METHODS = 1_000;

export class Remembered {
  private books = new Map<string, Book>();
  /** Every end there is, the one used longest ago first. */
  private ends = new Set<Says>();
  /** The builds that did not do the same when they were told the same. */
  private unlike = new Set<string>();
  bytes = 0;
  readonly most: number;
  /** `most`: how many bytes there is room for. None: nothing is remembered. */
  constructor(most: number) { this.most = most; }

  /** What a component says to somebody who only looks. */
  async call(c: Call): Promise<Says> {
    if (this.most <= 0 || this.unlike.has(c.build)) return new Says((await c.runs([], (text) => c.answers(new Question(text)), "it is never remembered")).told);
    const book = this.bookOf(c), handed: Step[] = [], asked: Step[] = [];
    let at = book.asked.get(c.request)?.first, why: Why = at ? "it is told something else" : "it was not asked this before";
    while (at instanceof Asks) {
      const told = await c.answers(at.question);
      if (!at.question.here) handed.push([at.question, told]);
      at = at.next.get(told);
    }
    if (at) {
      this.uses(at);
      const compares = this.compares(book, c.what);
      if (at.sure && !compares) { for (const line of at.logs) c.logs(line); return at; }
      why = at.sure ? "to compare" : "it has dice of its own";
    }
    const ran = await c.runs(handed.map(([question, told]) => [question.text, told]), async (text) => {
      const question = new Question(text), told = await c.answers(question);
      asked.push([question, told]);
      return told;
    }, why);
    return this.keeps(c, book, ran, [...handed.slice(0, ran.used), ...asked]);
  }

  /** What was published says that this build does not always do the same: some other thread found out. */
  never(build: string): void {
    if (this.unlike.has(build)) return;
    this.unlike.add(build);
    for (const book of [...this.books.values()]) if (book.build === build) this.forget(book);
  }
  /** Lets go of the episodes of an application that are no part of it any more. */
  only(app: string, there: (episode: string) => boolean): void {
    for (const book of [...this.books.values()]) if (book.episode.startsWith(`${app}|`) && !there(book.episode.slice(app.length + 1))) this.forget(book);
  }
  /** Lets go of all that is kept of an episode. */
  forgets(episode: string): void {
    const book = this.books.get(episode);
    if (book) this.forget(book);
  }
  /** So many bytes are kept with this one (`known`): they count as what is remembered does. */
  beside(end: Says, bytes: number): void {
    if (!this.ends.has(end)) return;
    const more = bytes - end.beside;
    end.beside = bytes; end.bytes += more; this.bytes += more;
    this.fits();
  }
  /** Lets go of what nobody used for a while. Whether anything is left. */
  sweep(): boolean {
    const before = Date.now() - KEPT_MS;
    for (const end of this.ends) { if (end.used > before) break; this.drop(end); }
    return this.ends.size > 0;
  }

  private bookOf({ episode, build }: Call): Book {
    let book = this.books.get(episode);
    if (!book) this.books.set(episode, book = { episode, build, asked: new Map(), again: new Map(), gone: false });
    return book;
  }
  /** Whether this one runs although it need not: the first, and then ever fewer. */
  private compares(book: Book, what: string): boolean {
    if (book.again.size > METHODS) book.again.clear();
    const n = (book.again.get(what) ?? 0) + 1;
    book.again.set(what, n);
    return (n & (n + 1)) === 0 || n % COMPARED === 0;
  }
  private uses(end: Says): void {
    const now = Date.now();
    if (Math.abs(now - end.used) < NOTED_MS || !this.ends.delete(end)) return;
    end.used = now;
    this.ends.add(end);
  }

  /** It has run, and was told all this. Where it took this course before, it has to have ended as it did now. */
  private keeps(c: Call, book: Book, ran: Ran, steps: Step[]): Says {
    const end = new Says(ran.told, ran.logs, !ran.dice);
    if (ran.never || book.gone) return end;
    // As it was asked, whoever answered.
    const all: Step[] = [];
    let n = 0;
    for (const [after, text, told] of ran.here) {
      while (n < after) all.push(steps[n++]);
      all.push([new Question(text, true), told]);
    }
    while (n < steps.length) all.push(steps[n++]);
    if (2 * all.reduce((sum, [question, told]) => sum + question.text.length + told.length, c.request.length + ran.told.length) > this.most / PART) return end;

    let one = book.asked.get(c.request);
    if (!one) { book.asked.set(c.request, one = new Asked(book, c.request)); this.bytes += one.bytes; }
    let up: Asks | Asked = one, by = "", at = one.first;
    for (const [question, told] of all) {
      if (!at) at = this.puts(up, by, new Asks(up, by, question));
      else if (!(at instanceof Asks) || at.question.text !== question.text) return this.differs(c, "asked for something else", end);
      up = at; by = told; at = at.next.get(told);
    }
    if (at instanceof Asks) return this.differs(c, "asked for something else", end);
    if (at) {
      if (at.told !== end.told) return this.differs(c, "said something else", end);
      at.sure = true;
      return at;
    }
    Object.assign(end, { up, by, used: Date.now(), bytes: EACH + 2 * (by.length + end.told.length + end.logs.reduce((sum, line) => sum + line.length, 0)) });
    this.puts(up, by, end);
    this.ends.add(end);
    this.fits();
    return end;
  }
  private fits(): void {
    for (const oldest of this.ends) { if (this.bytes <= this.most) break; this.drop(oldest); }
  }
  private puts<T extends Asks | Says>(up: Asks | Asked, by: Told, what: T): T {
    if (up instanceof Asks) up.next.set(by, what); else up.first = what;
    this.bytes += what.bytes;
    return what;
  }
  private differs(c: Call, how: How, end: Says): Says {
    this.never(c.build);
    c.differs(how);
    return end;
  }

  /** Takes away one end, and what led to nothing else. */
  private drop(end: Says): void {
    this.ends.delete(end);
    this.bytes -= end.bytes;
    let { by } = end, up = end.up!;
    while (up instanceof Asks) {
      up.next.delete(by);
      if (up.next.size) return;
      this.bytes -= up.bytes;
      ({ by, up } = up);
    }
    up.book.asked.delete(up.request);
    this.bytes -= up.bytes;
  }
  private forget(book: Book): void {
    this.books.delete(book.episode);
    book.gone = true;
    const all: (Asked | Asks | Says)[] = [...book.asked.values()];
    for (const one of all) {
      this.bytes -= one.bytes;
      if (one instanceof Says) this.ends.delete(one);
      else if (one instanceof Asks) for (const next of one.next.values()) all.push(next);
      else if (one.first) all.push(one.first);
    }
  }
}
