declare module "bun:test" {
  type TestFunction = () => void | Promise<void>;

  export function describe(name: string, fn: TestFunction): void;
  export function test(name: string, fn: TestFunction): void;
  export function expect<T>(actual: T): {
    toEqual(expected: unknown): void;
    toBeGreaterThan(expected: number): void;
  };
  export const mock: {
    module(path: string, factory: () => Record<string, unknown>): void;
  };
}
