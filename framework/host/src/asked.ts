// What was asked of the management API, by whom, and what came of it (ADR 88). What is asked of an
// application is kept with that application, and the rest with the registry.
//
// It is written down before it is done, and in the same write its nonce is taken: a request that
// somebody overheard and sends again finds that it was asked already. What a line says of a body is
// the artifact it names, if it names one, or the public key of an operator who is added: never a configuration, nor a secret.
export interface Asking {
  /** Of this arrival: a line whose answer was lost on the way here is the same line. */
  id: string;
  at: number;
  who: string;
  /** Whose key it is: an operator's, or the name of a team. */
  team: boolean;
  key: string;
  /** None: it was not signed, and carried a token made with that key. */
  nonce: string | null;
  method: string;
  path: string;
  what: string | null;
}
export interface Asked extends Omit<Asking, "id" | "nonce"> { n: number; signed: boolean; status: number | null; code: string | null }

/** How many lines are kept. None goes while its nonce could still be used. */
const KEPT = 10_000, FRESH_MS = 3_600_000;

export class Book {
  constructor(private sql: SqlStorage) {
    sql.exec("CREATE TABLE IF NOT EXISTS asked (n INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT, at INTEGER, who TEXT, team INTEGER, key TEXT, nonce TEXT, method TEXT, path TEXT, what TEXT, status INTEGER, code TEXT, UNIQUE (key, nonce))");
  }
  /** Its line, or null: this very request was asked before. */
  begin(a: Asking): number | null {
    const had = a.nonce === null ? undefined : this.sql.exec("SELECT n, id FROM asked WHERE key = ? AND nonce = ?", a.key, a.nonce).toArray()[0];
    if (had) return had.id === a.id ? (had.n as number) : null;
    const n = this.sql.exec("INSERT INTO asked (id, at, who, team, key, nonce, method, path, what) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING n", a.id, a.at, a.who, a.team ? 1 : 0, a.key, a.nonce, a.method, a.path, a.what).one().n as number;
    this.sql.exec("DELETE FROM asked WHERE n <= ? AND at < ?", n - KEPT, a.at - FRESH_MS);
    return n;
  }
  end(n: number, status: number, code: string | null): void { this.sql.exec("UPDATE asked SET status = ?, code = ? WHERE n = ?", status, code, n); }
  /** The latest, the newest last. No status: it began, and what became of it was not written down. */
  lines(limit = 200): Asked[] {
    return this.sql.exec("SELECT * FROM asked ORDER BY n DESC LIMIT ?", limit).toArray().reverse()
      .map((r) => ({ n: r.n as number, at: r.at as number, who: r.who as string, team: r.team === 1, key: r.key as string, signed: r.nonce !== null, method: r.method as string, path: r.path as string, what: r.what as string | null, status: r.status as number | null, code: r.code as string | null }));
  }
}
