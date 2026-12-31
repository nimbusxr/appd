// The connections a component opened to systems that do not speak HTTP (ADR 115), for the one call it opened them in.
//
// Where one may go is the core's to say (framework/core/src/outside.rs, `line`). What is said on it is between the component and that
// system: here it is bytes. So nothing about it is known to be done once, and nothing it said is said again to somebody else
// (remembered.ts). When the call is over, its connections are closed.
//
// Where the system asks who is there, the component leads that conversation too, and the one step which takes the password is done here
// (framework/core/src/passwords.rs, ADR 121): it is told a proof, or nothing. A system that wants the password itself has heard nothing of
// the component by then: what it said before could be the beginning of something that is kept, with the password in the middle of it. What
// it hears in its place the composition says, one message after another (ADR 152).
import { ask } from "./core.ts";
import type { Step } from "./core.gen.ts";
import { note, unb64, withSecrets } from "./runtime.ts";
import type { Env } from "./runtime.ts";
import type { Told } from "./remembered.ts";
import { ended, Nobody, opens, Refused } from "./tls.ts";
import { tells } from "./authorities.ts";
import type { Open } from "./tls.ts";
import type { Tls } from "./core.gen.ts";

/** How long a system has to take a connection, to take what it is sent, and to go on saying what is waited for: from when it was last sent something, or last said something. So several that were
 *  asked one after the other are waited for together. (What came in meanwhile is there at once, or nearly.) */
const WAIT_MS = 8_000, AT_ONCE_MS = 250;
/** Who said nothing at all for so long is not waited for again right away: a component that has several questions would wait with each of them, and so would everybody else who asks. By address.
 *  (One that did say something is there, and only slow.) */
const AWAY_MS = 5_000;
const away = new Map<string, number>();

/** `since`: when it was last sent something, or said something. `heard`: it did say something. `told`: how many of the messages with which it is told the password it was sent so far;
 *  null as soon as the component says something there, which it may before the first of them, or after the last. */
interface Line extends Omit<Open, "id"> { system: string; address: string; tls: boolean; nonce: string; since: number; heard: boolean; told: number | null; over: Error | null;
  /** Why the other side ended it, if it said so. */
  why: (() => Promise<string | null>) | null }

export class Lines {
  private all: Line[] = [];
  /** The systems it is connected to, as they are configured, with their secrets: asked for once. */
  private systems = new Map<string, any>();
  /** `may`: what a change asks before it says anything on one, and throws where it is to do nothing more. */
  constructor(private may: (() => Promise<void>) | null = null) {}

  /** Opens one. What it is called from then on, its number; where it goes to, and whom the component is to sign in as there. */
  async open(env: Env, step: Extract<Step, { do: "connect" }>): Promise<{ line: number; at: string; user: string | null; mechanism: string | null }> {
    if (!this.systems.has(step.system)) this.systems.set(step.system, await withSecrets(env, step.to));
    const { addresses, tls, through, user, mechanism } = ask({ op: "outsideLine", system: step.system, to: this.systems.get(step.system), at: step.at });
    let why: unknown;
    for (const address of addresses) {
      if ((away.get(address) ?? 0) > Date.now()) { why ??= new Error(`[504] "${step.system}" does not answer at ${address}: nothing came for ${WAIT_MS / 1000} seconds, a moment ago`); continue; }
      away.delete(address);
      note({ outside: step.system, name: address });
      try {
        const { id, ...open }: Omit<Open, "id"> & { id?: string } = through ? await led(env, step.system, address, through, !this.may) : await reached(env.OUTSIDE, step.system, address, tls);
        this.all.push({ ...open, system: step.system, address, tls, nonce: crypto.randomUUID(), since: Date.now(), heard: false, told: 0, over: null, why: id ? () => ended(env, id) : null });
        return { line: this.all.length - 1, at: address, user, mechanism };
      } catch (e) { why = e; }
    }
    throw why;
  }

  /** What a component asks of a connection it has: to send bytes, or to read so many; how it proves that it knows the password, or that
   *  the system is told it. Null: it asks for something else. */
  hears(text: string): Promise<Told | Uint8Array> | null {
    if (!this.all.length) return null;
    const { op, line, bytes, many, by, said } = JSON.parse(text);
    if (!["send", "read", "proof", "password"].includes(op)) return null;
    const on = this.all[line];
    if (!on) throw new Error(`there is no connection ${line}`);
    const { system, tls: encrypted, nonce } = on, to = this.systems.get(system);
    switch (op) {
      case "read": return this.read(on, Number(many));
      case "proof": this.speaks(on); return Promise.resolve(JSON.stringify({ ok: ask({ op: "passwordProof", system, to, by, nonce, said }) }));
      case "send": return this.send(on, () => { this.speaks(on); return unb64(bytes); });
      default: return this.send(on, () => {
        if (on.told === null) throw new Error(`"${system}" is told the password before anything else is said on a connection, and once: this component said something there already, or it was told`);
        const { say, last } = ask({ op: "passwordPlain", system, to, encrypted, nth: on.told });
        on.told = last ? null : on.told + 1;
        return unb64(say);
      });
    }
  }
  /** The component says something itself on this connection. */
  private speaks(line: Line): void {
    if (line.told) throw new Error(`"${line.system}" is being told the password on this connection: until that is done, this component only reads there`);
    line.told = null;
  }
  /** `says`: what is sent, asked for right before it is, so that nothing comes in between. */
  private async send(line: Line, says: () => Uint8Array): Promise<Told> {
    await this.may?.();
    const bytes = says();
    line.since = Date.now();
    await this.waits(line, line.to.write(bytes));
    return `{"ok":null}`;
  }

  /** So many bytes, no fewer and no more. Before them stands a 0, with which no text begins: a guest is told all else in JSON. */
  private async read(line: Line, many: number): Promise<Uint8Array> {
    const { most } = ask({ op: "carries", path: "/" });
    if (!(many >= 0 && many <= most)) throw new Error(`[502] ${many} bytes of "${line.system}" are more than are read at once (${most})`);
    const all = new Uint8Array(many + 1);
    for (let size = 1; size <= many;) {
      if (!line.left.length) {
        const { done, value } = await this.waits(line, line.from.read());
        if (done) throw line.over ??= new Error(await said(line) ?? `[502] "${line.system}" ended the connection at ${line.address}`);
        [line.left, line.since, line.heard] = [value, Date.now(), true];
      }
      const part = line.left.subarray(0, many + 1 - size);
      all.set(part, size);
      size += part.length;
      line.left = line.left.subarray(part.length);
    }
    return all;
  }

  /** What is waited for on a connection, if it comes in time. Otherwise the connection is of no more use. */
  private async waits<T>(line: Line, for_: Promise<T>): Promise<T> {
    if (line.over) throw line.over;
    try { return await inTime(line.socket, for_, Math.max(AT_ONCE_MS, line.since + WAIT_MS - Date.now())); } catch (e) {
      if (e instanceof Late && !line.heard) away.set(line.address, Date.now() + AWAY_MS);
      // (What a socket says of what went wrong stays here: some of what was sent on it may be no business of the component's.)
      throw line.over = new Error((e instanceof Late ? null : await said(line)) ?? `[504] "${line.system}" does not answer at ${line.address}: ${e instanceof Late ? e.message : "the connection was lost"}`);
    }
  }

  /** The call is over. */
  close(): void {
    for (const line of this.all) line.socket.close().catch(() => { /* it is closed */ });
  }
}

class Late extends Error { constructor() { super(`nothing came for ${WAIT_MS / 1000} seconds`); } }
/** What is waited for, if it comes in time. If not, the connection is closed. */
async function inTime<T>(socket: Socket, for_: Promise<T>, ms = WAIT_MS): Promise<T> {
  let clock: ReturnType<typeof setTimeout>;
  try {
    return await Promise.race([for_, new Promise<never>((_, late) => { clock = setTimeout(() => late(new Late()), ms); })]);
  } catch (e) {
    socket.close().catch(() => { /* it is closed */ });
    throw e;
  } finally { clearTimeout(clock!); }
}

/** What the other side said when it ended this line, as whoever asked is told it. */
async function said(line: Line): Promise<string | null> {
  const why = await line.why?.();
  return why ? refusal(line.system, line.address, why) : null;
}
const refusal = (system: string, address: string, why: string): string => `[502] no encrypted connection to "${system}" comes about at ${address}: ${why}`;
const silence = (system: string, address: string): Error => new Error(`[504] "${system}" does not answer at ${address}`);

/** A connection that the helper makes (tls.ts), since it takes a certificate, or an authority of the operator's own. `alone`: for whoever only looks. */
async function led(env: Env, system: string, address: string, through: Tls, alone: boolean): Promise<Open> {
  const how = await tells(env, through, alone);
  try { return await opens(env, address, how, inTime); } catch (e) {
    if (e instanceof Refused) throw new Error(refusal(system, address, e.message));
    if (e instanceof Late) away.set(address, Date.now() + AWAY_MS);
    throw e instanceof Late || e instanceof Nobody ? silence(system, address) : e;
  }
}

/** A connection to this address. It is encrypted only once it is there. workerd says neither time why it did not come about (its log does), but so it is known which of the two did not. */
async function reached(network: any, system: string, address: string, tls: boolean): Promise<Omit<Open, "id">> {
  const open = (socket: Socket) => ({ socket, from: socket.readable.getReader() as Open["from"], to: socket.writable.getWriter() as Open["to"], left: new Uint8Array(0) });
  const socket: Socket = network.connect(address, { secureTransport: tls ? "starttls" : "off", allowHalfOpen: false });
  await inTime(socket, socket.opened).catch((e) => {
    if (e instanceof Late) away.set(address, Date.now() + AWAY_MS);
    throw silence(system, address);
  });
  if (!tls) return open(socket);
  const encrypted = socket.startTls();
  await inTime(encrypted, encrypted.opened).catch(() => {
    throw new Error(`[502] ${address} is there, but an encrypted connection to it does not come about: it does not encrypt at this port, or its certificate is for another name, or of no authority that browsers trust (if it is of one of your own: "tls": "own"). The host's log says which`);
  });
  return open(encrypted);
}
