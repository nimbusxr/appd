// Several questions to one object, in one message (ADR 147).
//
// Servers are given a new version of appd one after the other, and until the last has it a new one asks objects that run in an
// old one: for ten seconds, or for days where somebody stops halfway. What the old one was never asked it cannot answer. So what is
// asked together, because one after the other takes too long, is put together here out of questions that an object has always
// answered. One that does not know `several` either is asked them singly: that takes longer, and nobody notices more of it.
//
// What is new in a question and not only in how many there are no old one can answer, and it is asked again until the object is with a
// new one (`unknown` in again.ts). And the other way round: a question that was asked in a release stays, for the old ones ask it of a new one.
import { unknown } from "./again.ts";

type Question = (...given: any[]) => unknown;
/** What an object can be asked: the question's name, and what it is given. */
type Asks<Of> = { [Name in keyof Of]: Of[Name] extends (...given: infer Given) => unknown ? readonly [Name, ...Given] : never }[keyof Of];
type Answers<Of, All extends readonly Asks<Of>[]> = { -readonly [I in keyof All]: All[I] extends readonly [infer Name extends keyof Of, ...unknown[]] ? (Of[Name] extends (...given: any[]) => infer Answer ? Awaited<Answer> : never) : never };

/** Ask all of this: `several<Registry>()(registry(env), [["trusted", app], ["describe", "loans", "1.0.0"]])`. The answers come in the same order. */
export const several = <Of>() => async <const All extends readonly Asks<Of>[]>(object: unknown, all: All): Promise<Answers<Of, All>> => {
  const it = object as Record<string, Question>, asks = all as readonly (readonly [string, ...unknown[]])[];
  if (!asks.length) return [] as any;
  try { return await it.several!(asks) as any; } catch (e) { if (!unknown(e)) throw e; }
  return await Promise.all(asks.map(([name, ...given]) => it[name]!(...given))) as any;
};
/** How an object answers them. */
export const answers = (object: object, all: [string, ...unknown[]][]): Promise<unknown[]> => Promise.all(all.map(([name, ...given]) => (object as Record<string, Question>)[name]!(...given)));
