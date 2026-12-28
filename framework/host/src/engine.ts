// The composition engine, as this host uses it.
//
// The engine is Rust, inside the one WebAssembly module this host loads (core.ts). It holds the
// state of an application while somebody works on it, and writes it down when it is asked to: that
// is what the host persists, and what an engine is opened with again. What can be asked, and what
// comes back, is described by types generated from the Rust source (engine.gen.ts), so a request
// the engine would not understand does not type-check.
import { Held } from "./core.ts";
import type { Request, Results } from "./engine.gen.ts";

export type * from "./engine.gen.ts";

/** A refusal: the operation changed nothing, and `code` says why. Raised by the engine, and by
 *  the host for what it checks before the engine is asked (an artifact that does not exist). */
export class Refusal extends Error {
  code: string;
  detail: unknown;
  constructor(code: string, message: string, detail: unknown = null) {
    super(message);
    this.name = "Refusal";
    this.code = code;
    this.detail = detail;
  }
}

/** The engine at work on one application. */
export class Engine {
  #held: Held;
  /** With a state as `written` had it; without one, of an application with nothing in it. */
  constructor(written: Uint8Array = new Uint8Array()) { this.#held = new Held(written); }

  ask<R extends Request>(request: R): Results[R["op"]] {
    const answer = this.#held.ask(request);
    if (answer.error) throw new Refusal(answer.error.code, answer.error.message, answer.error.detail);
    return answer.ok.result;
  }

  /** The state as it is now, to be persisted. */
  get written(): Uint8Array { return this.#held.written; }
}
