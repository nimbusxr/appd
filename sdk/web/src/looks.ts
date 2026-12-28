/** What only looks: nothing changes by it, so it waits for nothing and has no key. For every host the core says so
 *  (framework/core/src/method.rs, ADR 130); a page has no core to ask. */
export const looks = (method: string): boolean => method === "GET" || method === "HEAD" || method === "QUERY";
