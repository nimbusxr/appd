/** limits.js, for TypeScript. */
export function held(instance: WebAssembly.Instance): {
  begin(steps: number): void;
  taken(): number;
  copied(bytes: number): void;
  told(bytes: number): void;
  asked(bytes: number): void;
  why(e: unknown): unknown;
};
