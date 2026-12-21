// Shared test-API type surface for turbo-test.
//
// turbo-test executes suites with its own native runtime — it never loads the real `vitest` or
// `@jest/globals` package. These declarations let a consumer's `tsc --noEmit` type-check the
// `describe`/`it`/`expect`/`vi`/`jest` surface WITHOUT keeping `vitest` (or `@types/jest`) in
// devDependencies just for types.
//
// Scope: a pragmatic, vitest/jest-compatible SUBSET. Matchers and mock signatures are typed
// permissively (arguments widen to `any`) so real consumer code type-checks and no FALSE errors
// are introduced — at the cost of some of the precise matcher-argument inference the upstream
// `vitest` types give you. If you need the full precise types, keep `vitest` as a types-only
// devDependency instead (see README → "TypeScript types").
//
// Consumed two ways:
//   - `types/vitest.d.ts`    → `declare module 'vitest'` / `'@jest/globals'` (for `import` sites)
//   - `types/globals.d.ts`   → ambient globals (replaces `types: ["vitest/globals"]`)

// The context object vitest passes as the first arg to every test body and hook (`it('x', ({
// expect, task }) => …)`, `beforeEach((ctx) => …)`). Kept permissive (index signature) so any
// destructure type-checks; the common members are typed for editor help.
export interface TestContext {
  readonly task: any;
  readonly signal: AbortSignal;
  readonly expect: ExpectStatic;
  readonly bench: BenchmarkFactory;
  readonly skip: (note?: string) => void;
  readonly annotate: (...args: any[]) => any;
  readonly onTestFailed: (fn: (ctx: TestContext) => any, timeout?: number) => void;
  readonly onTestFinished: (fn: (ctx: TestContext) => any, timeout?: number) => void;
  [key: string]: any;
}

// vitest's `TestFunction` receives the test context (`(context) => Awaitable<any> | void`); a
// no-arg `() => …` body is still assignable (fewer params).
export type TestFunction = (context: TestContext) => any;

export interface TestOptions {
  timeout?: number;
  retry?: number;
  repeats?: number;
  concurrent?: boolean;
  /** Tags of the test (or of every test in the describe), filtered by `--tagsFilter`. */
  tags?: string | string[];
}

// `it.each` typing — lifted verbatim from vitest (`@vitest/runner`'s `ExtractEachCallbackArgs` /
// `EachFunctionReturn` / `TestEachFunction`) so behavior matches the real runner exactly: tuple
// rows (const or not, up to 10 cols) map to precise positional args; everything else (ragged /
// heterogeneous / >10 cols) lands on the permissive `fallback`/`T[]` overload with array args.
export type ExtractEachCallbackArgs<T extends ReadonlyArray<any>> = {
  1: [T[0]];
  2: [T[0], T[1]];
  3: [T[0], T[1], T[2]];
  4: [T[0], T[1], T[2], T[3]];
  5: [T[0], T[1], T[2], T[3], T[4]];
  6: [T[0], T[1], T[2], T[3], T[4], T[5]];
  7: [T[0], T[1], T[2], T[3], T[4], T[5], T[6]];
  8: [T[0], T[1], T[2], T[3], T[4], T[5], T[6], T[7]];
  9: [T[0], T[1], T[2], T[3], T[4], T[5], T[6], T[7], T[8]];
  10: [T[0], T[1], T[2], T[3], T[4], T[5], T[6], T[7], T[8], T[9]];
  fallback: Array<T extends ReadonlyArray<infer U> ? U : any>;
}[T extends Readonly<[any]> ? 1
  : T extends Readonly<[any, any]> ? 2
  : T extends Readonly<[any, any, any]> ? 3
  : T extends Readonly<[any, any, any, any]> ? 4
  : T extends Readonly<[any, any, any, any, any]> ? 5
  : T extends Readonly<[any, any, any, any, any, any]> ? 6
  : T extends Readonly<[any, any, any, any, any, any, any]> ? 7
  : T extends Readonly<[any, any, any, any, any, any, any, any]> ? 8
  : T extends Readonly<[any, any, any, any, any, any, any, any, any]> ? 9
  : T extends Readonly<[any, any, any, any, any, any, any, any, any, any]> ? 10
  : 'fallback'];

export interface EachFunctionReturn<T extends any[]> {
  (name: string | Function, fn: (...args: T) => any, options?: number): void;
  (name: string | Function, options: TestOptions, fn: (...args: T) => any): void;
}

export interface TestEachFunction {
  <T extends any[] | [any]>(cases: ReadonlyArray<T>): EachFunctionReturn<T>;
  <T extends ReadonlyArray<any>>(cases: ReadonlyArray<T>): EachFunctionReturn<ExtractEachCallbackArgs<T>>;
  <T>(cases: ReadonlyArray<T>): EachFunctionReturn<T[]>;
  (...args: [TemplateStringsArray, ...any]): EachFunctionReturn<any[]>;
}

// `test.for` / `describe.for`: the row is ONE argument (not spread); a test also gets its context.
export interface TestForFunctionReturn<Arg> {
  (name: string | Function, fn: (arg: Arg, context: TestContext) => any): void;
  (name: string | Function, options: TestOptions, fn: (arg: Arg, context: TestContext) => any): void;
}

export interface TestForFunction {
  <T>(cases: ReadonlyArray<T>): TestForFunctionReturn<T>;
  (strings: TemplateStringsArray, ...values: any[]): TestForFunctionReturn<any>;
}

export interface SuiteForFunction {
  <T>(cases: ReadonlyArray<T>): (name: string | Function, fn: (arg: T) => any) => void;
  (strings: TemplateStringsArray, ...values: any[]): (name: string | Function, fn: (arg: any) => any) => void;
}

// Jest's `test.failing` / `test.only.failing` / `test.skip.failing` (turbo-test#402): the test
// passes iff its body throws; `.each` registers one such test per row.
export interface FailingAPI {
  (name: string, fn?: TestFunction, timeout?: number | TestOptions): void;
  each: TestEachFunction;
}

export interface TestAPI {
  (name: string, fn?: TestFunction, timeout?: number | TestOptions): void;
  (name: string, options: TestOptions, fn: TestFunction): void;
  extend<T extends object>(fixtures: FixtureDefinitions<T>): ExtendedTestAPI<T>;
  scoped(fixtures: Record<string,unknown>): void;
  override(fixtures: Record<string,unknown>): void;
  only: TestAPI;
  skip: TestAPI;
  todo: (name: string, fn?: TestFunction) => void;
  concurrent: TestAPI;
  fails: TestAPI;
  failing: FailingAPI;
  each: TestEachFunction;
  for: TestForFunction;
  // Conditional variants (vitest 4.1.12): `test.runIf(cond)(name, fn)` runs when `cond` is
  // truthy else skips; `test.skipIf(cond)(name, fn)` is its inverse. The runtime implements
  // both (src/runtime.js `it.skipIf` / `it.runIf`).
  runIf(condition: unknown): TestAPI;
  skipIf(condition: unknown): TestAPI;
}

export interface SuiteAPI {
  (name: string, fn: () => any): void;
  (name: string, options: TestOptions, fn: () => any): void;
  only: SuiteAPI;
  skip: SuiteAPI;
  todo: (name: string) => void;
  concurrent: SuiteAPI;
  each: TestEachFunction;
  for: SuiteForFunction;
  // Conditional variants (vitest 4.1.12): `describe.runIf(cond)(name, fn)` runs the describe
  // when `cond` is truthy else skips it; `describe.skipIf(cond)` is its inverse. The runtime
  // implements both (src/runtime.js `describe.skipIf` / `describe.runIf`).
  runIf(condition: unknown): SuiteAPI;
  skipIf(condition: unknown): SuiteAPI;
}

// vitest's hooks pass a context (`beforeEach((ctx, suite) => …)`) and accept any return — a
// teardown fn, a chainable like `vi.useFakeTimers()` (returns ViAPI), or a Promise. The callback
// args are optional, so `beforeEach(() => vi.useFakeTimers())` and `afterEach(async () => …)`
// both type-check.
export type HookFunction = (
  fn: (context: TestContext, ...rest: any[]) => any,
  timeout?: number,
) => void;

// ---- mocks / spies ----------------------------------------------------------------------------

export interface MockContext<TArgs extends any[] = any[], TReturn = any> {
  calls: TArgs[];
  results: Array<{ type: 'return' | 'throw' | 'incomplete'; value: any }>;
  settledResults: Array<{ type: 'fulfilled' | 'rejected' | 'incomplete'; value: any }>;
  instances: any[];
  contexts: any[];
  invocationCallOrder: number[];
  readonly lastCall: TArgs | undefined;
}

export type JestMockContext<TArgs extends any[] = any[], TReturn = any> =
  Omit<MockContext<TArgs, TReturn>, 'settledResults' | 'lastCall'> & { lastCall?: TArgs };

// vitest-4 generic form: the type parameter is the mocked function's *signature*, not an args
// tuple. `vi.fn<(a: string) => number>()` and `Mock<(a: string) => number>` both work; the no-arg
// default keeps a bare `Mock` usable.
export type Procedure = ((...args: any[]) => any) | (new (...args: any[]) => any);
export type MockArgs<T extends Procedure> = T extends new (...args: infer A) => any ? A : T extends (...args: infer A) => any ? A : never;
export type MockReturn<T extends Procedure> = T extends new (...args: any[]) => infer R ? R : T extends (...args: any[]) => infer R ? R : never;
export type Mock<T extends Procedure = (...args: any[]) => any, TMode extends 'vitest' | 'jest' = 'vitest'> = MockInstance<T,TMode> &
  (T extends new (...args: any[]) => any ? {new (...args: MockArgs<T>): MockReturn<T>} : {(...args: MockArgs<T>): MockReturn<T>});
export interface MockInstance<T extends Procedure = (...args: any[]) => any, TMode extends 'vitest' | 'jest' = 'vitest'> {
  mock: TMode extends 'jest' ? JestMockContext<MockArgs<T>, MockReturn<T>> : MockContext<MockArgs<T>, MockReturn<T>>;
  getMockName(): string;
  mockName(name: string): this;
  mockClear(): this;
  mockReset(): this;
  mockRestore(): void;
  mockImplementation(fn: T): this;
  mockImplementationOnce(fn: T): this;
  mockReturnThis(): this;
  mockReturnValue(value: MockReturn<T>): this;
  mockReturnValueOnce(value: MockReturn<T>): this;
  mockResolvedValue(value: Awaited<MockReturn<T>>): this;
  mockResolvedValueOnce(value: Awaited<MockReturn<T>>): this;
  mockRejectedValue(value: any): this;
  mockRejectedValueOnce(value: any): this;
  mockThrow(value: any): this;
  mockThrowOnce(value: any): this;
  getMockImplementation(): T | undefined;
  // `fn` is the implementation while `callback` runs (until its promise settles)
  withImplementation<TResult>(fn: T, callback: () => TResult): TResult extends Promise<unknown>
    ? Promise<TMode extends 'jest' ? void : this>
    : TMode extends 'jest' ? void : this;
}

export interface JestMock<T extends (...args: any[]) => any = (...args: any[]) => any> extends MockInstance<T, 'jest'> {
  (...args: Parameters<T>): ReturnType<T>;
  whenCalledWith(...matchers: MockArgs<T>): JestMock<T>;
}
export type JestMockedFunction<T extends (...args: any[]) => any> = JestMock<T> & T;
export type JestMockedObject<T> = {
  [K in keyof T]: T[K] extends (...args: any[]) => any ? JestMockedFunction<T[K]> : T[K];
} & T;
export type JestMocked<T> = T extends (...args: any[]) => any ? JestMockedFunction<T> : JestMockedObject<T>;

// A mocked function keeps its original call signature AND gains the mock methods.
export type MockedFunction<T extends (...args: any[]) => any> = Mock<T> & T;
// A mocked object: every method becomes a MockedFunction, other props pass through.
export type MockedObject<T> = {
  [K in keyof T]: T[K] extends (...args: any[]) => any ? MockedFunction<T[K]> : T[K];
} & T;
export type Mocked<T> = T extends (...args: any[]) => any ? MockedFunction<T> : MockedObject<T>;

// The `importOriginal` callback handed to a `vi.mock` async factory — returns the real module,
// typed via the explicit type arg: `await importOriginal<typeof Mod>()`.
export type ImportOriginal = <T extends Record<string, any> = Record<string, any>>() => Promise<T>;

// ---- expect -----------------------------------------------------------------------------------

export interface Assertion {
  // matchers accept `any` so consumer code type-checks without precise upstream inference
  [matcher: string]: any;
  not: Assertion;
  resolves: Assertion;
  rejects: Assertion;
}

// a pretty-format plugin (expect.addSnapshotSerializer): `serialize`, or the older `print`
export type SnapshotSerializer =
  | {
      test(val: any): boolean;
      serialize(val: any, config: any, indentation: string, depth: number, refs: any[], printer: (val: any, config: any, indentation: string, depth: number, refs: any[]) => string): string;
    }
  | {
      test(val: any): boolean;
      print(val: any, serialize: (val: any) => string, indent: (str: string) => string, options: { edgeSpacing: string; min: boolean; spacing: string }, colors: any): string;
    };

// a custom matcher's `this.utils` (vitest's getMatcherUtils + diff / stringify / equalities)
export interface MatcherUtils {
  EXPECTED_COLOR(s: string): string;
  RECEIVED_COLOR(s: string): string;
  INVERTED_COLOR(s: string): string;
  BOLD_WEIGHT(s: string): string;
  DIM_COLOR(s: string): string;
  diff(a: any, b: any, options?: { omitAnnotationLines?: boolean; aAnnotation?: string; bAnnotation?: string }): string | undefined;
  matcherHint(
    matcherName: string,
    received?: string,
    expected?: string,
    options?: {
      comment?: string;
      isDirectExpectCall?: boolean;
      isNot?: boolean;
      promise?: string;
      secondArgument?: string;
      expectedColor?: (s: string) => string;
      receivedColor?: (s: string) => string;
      secondArgumentColor?: (s: string) => string;
    },
  ): string;
  printReceived(object: any): string;
  printExpected(value: any): string;
  printDiffOrStringify(received: any, expected: any): string;
  printWithType(name: string, value: any, print: (value: any) => string): string;
  stringify(object: any, maxDepth?: number, options?: { maxLength?: number; [option: string]: any }): string;
  iterableEquality(a: any, b: any, customTesters?: any[]): boolean | undefined;
  subsetEquality(object: any, subset: any, customTesters?: any[]): boolean | undefined;
}

// `this` inside an expect.extend matcher
export interface MatcherState {
  [key: string]: any;
  isNot: boolean | undefined;
  promise: string;
  equals(a: any, b: any, customTesters?: any[], strictCheck?: boolean): boolean;
  utils: MatcherUtils;
}

export interface ExpectStatic {
  (actual: any, message?: string): Assertion;
  // forward-compat: vitest exposes more statics (assert, and an expect.extend matcher's
  // asymmetric form). Permit any `expect.X` rather than error.
  [key: string]: any;
  extend(matchers: Record<string, (this: MatcherState, ...args: any[]) => any>): void;
  assertions(count: number): void;
  hasAssertions(): void;
  fail(message?: string): never;
  soft(actual: any, message?: string): Assertion;
  any(constructor: any): any;
  anything(): any;
  objectContaining(expected: any): any;
  arrayContaining(expected: any[]): any;
  stringContaining(expected: string): any;
  stringMatching(expected: string | RegExp): any;
  closeTo(expected: number, precision?: number): any;
  schemaMatching(schema: any): any;
  toBeOneOf(expected: any[] | Set<any>): any;
  toBeFasterThan(expected: BenchmarkBaseline, options?: {delta?: number}): any;
  toBeSlowerThan(expected: BenchmarkBaseline, options?: {delta?: number}): any;
  toSatisfy(predicate: (value: any) => boolean, message?: string): any;
  addEqualityTesters(testers: Array<(this: { equals: (...args: any[]) => boolean }, a: any, b: any, customTesters: any[]) => boolean | undefined>): void;
  unreachable(message?: string): never;
  // each matcher re-runs `fn` until it passes or `timeout` (1000 ms) runs out, every `interval`
  // (50 ms); the matchers return promises that must be awaited
  poll(fn: (context: {signal: AbortSignal}) => any, options?: { interval?: number; timeout?: number; message?: string }): Assertion;
  addSnapshotSerializer(plugin: SnapshotSerializer): void;
  getState(): Record<string, any>;
  setState(state: Record<string, any>): void;
  not: {
    [key: string]: any;
    objectContaining(expected: any): any;
    arrayContaining(expected: any[]): any;
    stringContaining(expected: string): any;
    stringMatching(expected: string | RegExp): any;
    closeTo(expected: number, precision?: number): any;
    schemaMatching(schema: any): any;
    toBeOneOf(expected: any[] | Set<any>): any;
    toBeFasterThan(expected: BenchmarkBaseline, options?: {delta?: number}): any;
  toBeSlowerThan(expected: BenchmarkBaseline, options?: {delta?: number}): any;
  toSatisfy(predicate: (value: any) => boolean, message?: string): any;
  };
}

// ---- expectTypeOf / assertType ----------------------------------------------------------------
//
// Type-level assertions. They are erased at compile time and have NO runtime behavior (turbo-test
// backs `expectTypeOf` with a chainable no-op, same observable result as vitest) — all the checking
// happens here, in the types. A failed assertion surfaces as an arity error on the call
// ("Expected 1 arguments, but got 0") because the mismatch branch demands an extra argument that
// cannot be produced.

/** Strict type equality — distinguishes `any`/`unknown`/`never` and optional-vs-undefined. */
export type TypeEqual<X, Y> = (<T>() => T extends X ? 1 : 2) extends <T>() => T extends Y ? 1 : 2
  ? true
  : false;
export type TypeExtends<A, B> = [A] extends [B] ? true : false;
export type IsAny<T> = 0 extends 1 & T ? true : false;
export type IsNullable<T> = null extends T ? true : undefined extends T ? true : false;
type Negate<B extends boolean> = B extends true ? false : true;
/** The failure payload: an argument the caller has no way to construct. */
type TypeMismatch = { readonly __turboTestTypeAssertionFailed: unique symbol };
/** `[]` when the check holds (call takes no extra arg), `[TypeMismatch]` when it doesn't. */
type TypeArgs<Got extends boolean, Want extends boolean> = Got extends Want ? [] : [TypeMismatch];

export interface ExpectTypeOf<Actual, Positive extends boolean> {
  /** Inverts every assertion below it: `expectTypeOf<A>().not.toEqualTypeOf<B>()`. */
  not: ExpectTypeOf<Actual, Negate<Positive>>;

  toEqualTypeOf<Expected>(
    expected: Expected,
    ...args: TypeArgs<TypeEqual<Actual, Expected>, Positive>
  ): void;
  toEqualTypeOf<Expected>(...args: TypeArgs<TypeEqual<Actual, Expected>, Positive>): void;

  toMatchTypeOf<Expected>(
    expected: Expected,
    ...args: TypeArgs<TypeExtends<Actual, Expected>, Positive>
  ): void;
  toMatchTypeOf<Expected>(...args: TypeArgs<TypeExtends<Actual, Expected>, Positive>): void;

  /** vitest 3+ spelling of `toMatchTypeOf`. */
  toExtend<Expected>(expected: Expected, ...args: TypeArgs<TypeExtends<Actual, Expected>, Positive>): void;
  toExtend<Expected>(...args: TypeArgs<TypeExtends<Actual, Expected>, Positive>): void;
  toMatchObjectType<Expected>(...args: TypeArgs<TypeExtends<Actual, Expected>, Positive>): void;

  /** Asserts the key exists, and narrows the chain to that property's type. */
  toHaveProperty<K extends PropertyKey>(
    key: K,
    ...args: TypeArgs<K extends keyof Actual ? true : false, Positive>
  ): ExpectTypeOf<K extends keyof Actual ? Actual[K] : never, true>;

  toBeString(...args: TypeArgs<TypeExtends<Actual, string>, Positive>): void;
  toBeNumber(...args: TypeArgs<TypeExtends<Actual, number>, Positive>): void;
  toBeBoolean(...args: TypeArgs<TypeExtends<Actual, boolean>, Positive>): void;
  toBeBigInt(...args: TypeArgs<TypeExtends<Actual, bigint>, Positive>): void;
  toBeSymbol(...args: TypeArgs<TypeExtends<Actual, symbol>, Positive>): void;
  toBeVoid(...args: TypeArgs<TypeExtends<Actual, void>, Positive>): void;
  toBeNull(...args: TypeArgs<TypeEqual<Actual, null>, Positive>): void;
  toBeUndefined(...args: TypeArgs<TypeEqual<Actual, undefined>, Positive>): void;
  toBeNullable(...args: TypeArgs<IsNullable<Actual>, Positive>): void;
  toBeAny(...args: TypeArgs<IsAny<Actual>, Positive>): void;
  toBeUnknown(...args: TypeArgs<TypeEqual<Actual, unknown>, Positive>): void;
  toBeNever(...args: TypeArgs<TypeEqual<Actual, never>, Positive>): void;
  toBeObject(...args: TypeArgs<TypeExtends<Actual, object>, Positive>): void;
  toBeArray(...args: TypeArgs<TypeExtends<Actual, readonly any[]>, Positive>): void;
  toBeFunction(...args: TypeArgs<TypeExtends<Actual, (...a: any[]) => any>, Positive>): void;

  /** Callable/constructible with exactly these arguments (arity + types checked by tsc). */
  toBeCallableWith: Actual extends (...a: infer P) => any ? (...args: P) => void : never;
  toBeConstructibleWith: Actual extends new (...a: infer P) => any ? (...args: P) => void : never;

  // navigation — each narrows the chain to a sub-type of `Actual`
  items: ExpectTypeOf<Actual extends readonly (infer E)[] ? E : never, Positive>;
  returns: ExpectTypeOf<Actual extends (...a: any[]) => infer R ? R : never, Positive>;
  parameters: ExpectTypeOf<Actual extends (...a: infer P) => any ? P : never, Positive>;
  resolves: ExpectTypeOf<Actual extends PromiseLike<infer R> ? R : never, Positive>;
  instance: ExpectTypeOf<Actual extends new (...a: any[]) => infer I ? I : never, Positive>;
  constructorParameters: ExpectTypeOf<Actual extends new (...a: infer P) => any ? P : never, Positive>;
  thisParameter: ExpectTypeOf<Actual extends (this: infer T, ...a: any[]) => any ? T : never, Positive>;
  guards: ExpectTypeOf<Actual extends (v: any, ...a: any[]) => v is infer G ? G : never, Positive>;
  asserts: ExpectTypeOf<Actual, Positive>;
  branded: ExpectTypeOf<Actual, Positive>;
}

export interface ExpectTypeOfStatic {
  /** Value form: `expectTypeOf(user).toEqualTypeOf<User>()`. */
  <Actual>(actual: Actual): ExpectTypeOf<Actual, true>;
  /** Type-arg form: `expectTypeOf<User>().toHaveProperty('id')`. */
  <Actual>(): ExpectTypeOf<Actual, true>;
}

/** Asserts `value` is assignable to `T`; a compile-time no-op otherwise. */
export type AssertType = <T>(value: T) => void;

// ---- vi / jest controller --------------------------------------------------------------------

export interface ViAPI {
  isWhenChain(value: object): value is WhenChain<unknown>;
  when<T extends Procedure>(mock: Mock<T>, options?: {onUnmatched?: 'throw' | 'passthrough' | ((...args: MockArgs<T>) => unknown)}): WhenChain<MockReturn<T>>;
  fn(): Mock;
  fn<T extends Procedure>(impl?: T): Mock<T>;
  spyOn<T, K extends keyof T>(obj: T, method: K): T[K] extends Procedure ? Mock<T[K]> : Mock;
  spyOn(obj: any, method: any, accessType?: 'get' | 'set'): Mock;
  // async factory: `importOriginal<T>()` returns the real module typed as T
  // (`vi.mock('x', async (importOriginal) => ({ ...await importOriginal<typeof X>() }))`).
  mock(path: string, factory: (importOriginal: ImportOriginal) => any): void;
  mock(path: string, factory?: (...args: any[]) => any): void;
  unmock(path: string): void;
  doMock(path: string, factory: (importOriginal: ImportOriginal) => any): object;
  doMock(path: string, factory?: (...args: any[]) => any): object;
  doUnmock(path: string): void;
  // vi.hoisted: run a factory above the module's imports; returns its value (used for shared mock refs).
  hoisted<T>(factory: () => T): T;
  // function → MockedFunction (exposes mockReturnValue/.mock/…); anything else → MockedObject.
  mocked<T extends (...args: any[]) => any>(item: T, deep?: boolean): MockedFunction<T>;
  mocked<T>(item: T, deep?: boolean): MockedObject<T>;
  // the automocker on a value: a mocked deep copy, or (`spy: true`) the value with spies in place
  mockObject<T>(value: T, options?: { spy?: boolean }): MockedObject<T>;
  // a helper whose frames are left out of an error's location
  defineHelper<F extends (...args: any[]) => any>(fn: F): F;
  // vitest's runtime config (e.g. `{ fakeTimers }`); resetConfig puts the first setConfig's copy back
  setConfig(config: Record<string, any>): void;
  resetConfig(): void;
  importActual<T = any>(path: string): Promise<T>;
  importMock<T = any>(path: string): Promise<T>;
  clearAllMocks(): ViAPI;
  resetAllMocks(): ViAPI;
  restoreAllMocks(): ViAPI;
  isMockFunction(fn: any): boolean;
  resetModules(): ViAPI;
  // timers
  useFakeTimers(config?: any): ViAPI;
  useRealTimers(): ViAPI;
  isFakeTimers(): boolean;
  setSystemTime(time: number | Date): ViAPI;
  getMockedSystemTime(): Date | null;
  getRealSystemTime(): number;
  advanceTimersByTime(ms: number): ViAPI;
  advanceTimersByTimeAsync(ms: number): Promise<ViAPI>;
  advanceTimersToNextTimer(): ViAPI;
  advanceTimersToNextTimerAsync(): Promise<ViAPI>;
  advanceTimersToNextFrame(): ViAPI;
  runAllTicks(): ViAPI;
  runAllTimers(): ViAPI;
  runAllTimersAsync(): Promise<ViAPI>;
  runOnlyPendingTimers(): ViAPI;
  runOnlyPendingTimersAsync(): Promise<ViAPI>;
  clearAllTimers(): ViAPI;
  getTimerCount(): number;
  setTimerTickMode(mode: 'manual' | 'nextTimerAsync'): ViAPI;
  setTimerTickMode(mode: 'interval', interval?: number): ViAPI;
  // env / globals
  stubEnv(name: string, value: string | boolean | undefined): ViAPI;
  unstubAllEnvs(): ViAPI;
  stubGlobal(name: string, value: any): ViAPI;
  unstubAllGlobals(): ViAPI;
  waitFor<T>(callback: () => T | Promise<T>, options?: any): Promise<T>;
  waitUntil<T>(callback: () => T | Promise<T>, options?: any): Promise<T>;
  /** Wait for every pending dynamic `import()` (vitest's `waitForImportsToResolve`). */
  dynamicImportSettled(): Promise<void>;
}

// Jest shares runtime primitives with vi; mock and timer return types retain Jest's contract.
// Its timer functions return undefined and useFakeTimers takes Jest's
// options (turbo-test#181).
type JestTimerKeys = 'useFakeTimers' | 'useRealTimers' | 'setSystemTime' | 'advanceTimersByTime' | 'advanceTimersByTimeAsync'
  | 'advanceTimersToNextTimer' | 'advanceTimersToNextTimerAsync' | 'advanceTimersToNextFrame' | 'runAllTicks' | 'runAllTimers'
  | 'runAllTimersAsync' | 'runOnlyPendingTimers' | 'runOnlyPendingTimersAsync' | 'clearAllTimers' | 'setTimerTickMode'
  | 'clearAllMocks' | 'resetAllMocks' | 'restoreAllMocks';
export interface JestFakeTimersConfig {
  now?: number | Date;
  doNotFake?: string[];
  timerLimit?: number;
  advanceTimers?: boolean | number;
  legacyFakeTimers?: boolean;
}
export interface JestAPI extends Omit<ViAPI, JestTimerKeys | 'fn' | 'spyOn' | 'mocked' | 'doMock'> {
  fn(): JestMock;
  fn<T extends (...args: any[]) => any>(impl?: T): JestMock<T>;
  spyOn(obj: any, method: any, accessType?: 'get' | 'set'): JestMock;
  mocked<T extends (...args: any[]) => any>(item: T, deep?: boolean): JestMockedFunction<T>;
  mocked<T>(item: T, deep?: boolean): JestMockedObject<T>;
  useFakeTimers(config?: JestFakeTimersConfig): JestAPI;
  useRealTimers(): JestAPI;
  setSystemTime(time?: number | Date): void;
  advanceTimersByTime(ms: number): void;
  advanceTimersByTimeAsync(ms: number): Promise<void>;
  advanceTimersToNextTimer(steps?: number): void;
  advanceTimersToNextTimerAsync(steps?: number): Promise<void>;
  advanceTimersToNextFrame(): void;
  runAllTicks(): void;
  runAllTimers(): void;
  runAllTimersAsync(): Promise<void>;
  runOnlyPendingTimers(): void;
  runOnlyPendingTimersAsync(): Promise<void>;
  runAllImmediates(): void;
  clearAllTimers(): void;
  setTimerTickMode(config: { mode: 'manual' | 'nextAsync' } | { mode: 'interval'; delta?: number }): JestAPI;
  clearAllMocks(): JestAPI;
  resetAllMocks(): JestAPI;
  restoreAllMocks(): JestAPI;
  requireActual<T = any>(path: string): T;
  requireMock<T = any>(path: string): T;
  createMockFromModule<T = any>(path: string): T;
  setMock(path: string, exports: any): JestAPI;
  deepUnmock(path: string): JestAPI;
  unstable_mockModule(path: string, factory: () => any): JestAPI;
  unstable_unmockModule(path: string): JestAPI;
  getSeed(): number;
  isEnvironmentTornDown(): boolean;
  // jest 30's runtime-mock + its alias for unmock. Runtime has both; this shim previously
  // inherited `mock`/`unmock` via `extends Omit<ViAPI, …>` but left the jest-only pair out.
  // The optional third `{ virtual: true }` registers the mock against the raw spec without
  // resolving it against the filesystem (turbo-test#308).
  mock(path: string, factory: (importOriginal: ImportOriginal) => any, options?: { virtual?: boolean }): void;
  mock(path: string, factory?: (...args: any[]) => any, options?: { virtual?: boolean }): void;
  doMock(path: string, factory: (importOriginal: ImportOriginal) => any, options?: { virtual?: boolean }): void;
  doMock(path: string, factory?: (...args: any[]) => any, options?: { virtual?: boolean }): void;
  dontMock(path: string): void;
  isolateModules(fn: () => void): void;
  isolateModulesAsync(fn: () => Promise<void>): Promise<void>;
  setTimeout(ms: number): JestAPI;
  retryTimes(n: number): JestAPI;
  replaceProperty(obj: any, key: string, value: any): { restore: () => void };
  now(): number;
  // jest automock (turbo-test#184): a local `require('./x')` whose spec is not explicitly
  // mocked / unmocked returns a generated mock. node_modules modules are not automocked.
  enableAutomock(): JestAPI;
  disableAutomock(): JestAPI;
  autoMockOn(): JestAPI;
  autoMockOff(): JestAPI;
  onGenerateMock(factory: (exports: any) => any): JestAPI;
}

// Vitest 5 context fixtures and around hooks.
export type FixtureOptions = {scope?: 'test' | 'file' | 'worker'; auto?: boolean; injected?: boolean};
export type FixtureDefinitions<T extends object> = {[K in keyof T]: T[K] | ((context: TestContext & T, use: (value: T[K]) => Promise<void>) => unknown) | [T[K] | ((context: TestContext & T, use: (value: T[K]) => Promise<void>) => unknown), FixtureOptions]};
export interface ExtendedTestAPI<T extends object> extends TestAPI {
  (name: string, fn: (context: TestContext & T) => unknown, timeout?: number | TestOptions): void;
  (name: string, options: TestOptions, fn: (context: TestContext & T) => unknown): void;
  scoped(fixtures: Partial<FixtureDefinitions<T>>): void;
  override(fixtures: Partial<FixtureDefinitions<T>>): void;
}
export type AroundHook = (fn: (run: () => Promise<void>, context: TestContext) => unknown, timeout?: number) => void;
export interface WhenChain<T = unknown> {
  calledWith(...args: any[]): WhenActions<T>;
  [Symbol.dispose](): void;
}
export interface WhenActions<T> extends WhenChain<T> {
  thenReturn(value: T, options?: {times?: number}): this;
  thenReturnOnce(value: T): this;
  thenResolve(value: Awaited<T>, options?: {times?: number}): this;
  thenResolveOnce(value: Awaited<T>): this;
  thenReject(value: unknown, options?: {times?: number}): this;
  thenRejectOnce(value: unknown): this;
  thenThrow(value: unknown, options?: {times?: number}): this;
  thenThrowOnce(value: unknown): this;
}
export interface TestArtifact {type: string; location?: {file: string; line: number; column: number}; attachments?: Array<{body?: string | Uint8Array; path?: string; bodyEncoding?: string; contentType?: string}>; [key: string]: unknown}
export type BenchmarkResult = import('./tinybench').TaskResultCompleted & {name: string};
export type BenchmarkBaseline = Pick<BenchmarkResult, 'latency' | 'throughput' | 'period' | 'totalTime'>;
export interface BenchmarkRegistration<T extends BenchmarkBaseline = BenchmarkResult> {name: string; fn?: import('./tinybench').Fn; fnOpts?: import('./tinybench').FnOptions; run(options?: import('./tinybench').BenchOptions): Promise<T>}
export interface BenchmarkFactory {
  (name: string | Function, fn: import('./tinybench').Fn): BenchmarkRegistration;
  (name: string | Function, options: import('./tinybench').FnOptions & {writeResult?: string; perProject?: boolean}, fn: import('./tinybench').Fn): BenchmarkRegistration;
  from(name: string | Function, source: string | (() => BenchmarkBaseline | Promise<BenchmarkBaseline>)): BenchmarkRegistration<BenchmarkBaseline>;
  compare(...args: Array<BenchmarkRegistration<BenchmarkBaseline> | import('./tinybench').BenchOptions>): Promise<{get(name: string): BenchmarkResult | BenchmarkBaseline}>;
}
