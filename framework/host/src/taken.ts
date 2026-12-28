// What comes in, taken in as far as it may be and no further (framework/core/src/carries.rs says how far). workerd has no
// limit of its own: `text()` and `arrayBuffer()` read for as long as somebody sends.

/** All of it, if that is no more than `most` bytes. What is beyond is let go by, and no more than `passes` of
 *  that: whoever sends it is to hear why it is refused, and not only that the connection broke. */
export async function taken(body: ReadableStream<Uint8Array> | null, most: number, passes = 0): Promise<Uint8Array | null> {
  if (!body) return new Uint8Array(0);
  const reader = body.getReader(), parts: Uint8Array[] = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.byteLength;
    if (size <= most) { parts.push(value); continue; }
    parts.length = 0;
    if (size > most + passes) { await reader.cancel().catch(() => { /* it has gone */ }); return null; }
  }
  if (size > most) return null;
  if (parts.length === 1) return parts[0]!;
  const all = new Uint8Array(size);
  parts.reduce((at, part) => { all.set(part, at); return at + part.byteLength; }, 0);
  return all;
}

interface May { most: number; passes: number }
const said = (request: Request): number | null => { const length = request.headers.get("content-length"); return length === null ? null : Number(length); };

/** All that a request carries, or null if that is more than it may. The connection holds one that says how much
 *  it is to that: so nobody waits for the rest of what is too much anyway, which may never come. */
export async function carried(request: Request, { most, passes }: May): Promise<Uint8Array | null> {
  const length = said(request) ?? 0;
  if (length > most + passes) return null;
  return length > most ? taken(request.body, 0, most + passes) : taken(request.body, most, passes);
}
/** The request as it came, if it carries no more than it may. One that does not say how much is read, to know. */
export async function carrying(request: Request, may: May): Promise<Request | null> {
  const length = said(request);
  if (!request.body || (length !== null && length <= may.most)) return request;
  const body = await carried(request, may);
  // (What a GET has with it nobody reads, and no Request is made of a GET with a body.)
  return body && (request.method === "GET" || request.method === "HEAD" ? new Request(request.url, { method: request.method, headers: request.headers }) : new Request(request, { body }));
}
