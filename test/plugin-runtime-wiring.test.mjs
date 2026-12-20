import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
const filename = fileURLToPath(new URL('../src/runtime.js', import.meta.url));
const source = readFileSync(filename, 'utf8');
function execute(code, context) {
  const instrument = globalThis.__turboInstrumentFragment;
  new vm.Script(instrument ? instrument(code, filename) : code, { filename }).runInContext(context);
}
function extract(start, end) {
  const offset = source.indexOf(start);
  assert.ok(offset >= 0, 'Runtime source marker must exist: ' + start);
  const finish = source.indexOf(end, offset);
  assert.ok(finish >= offset, 'Runtime source terminator must exist');
  return { code: source.slice(offset, finish + end.length), line: source.slice(0, offset).split('\n').length };
}
function runtime(options = {}) {
  const calls = [];
  const state = {
    root: { tasks: options.empty ? [] : [{}] },
    __loop: { waited: 10 },
    __TT_PASS_WITH_NO_TESTS: options.allowEmpty,
    __TT_FORBID_ONLY: true,
    __ttJestProject: options.jest,
    __ttFile: 'fixture.test.js',
    __ttFileLogs: [['log', 'owner', 'unused', 'text']],
    __ttSnapshotCompatTask: () => options.task,
    __ttInstallJsdomComputedStyle: () => calls.push('style'),
    __interpretOnly: (...args) => calls.push(['only', ...args]),
    __snapFinish: names => ({ names }),
    __jestFileMessage: summary => calls.push(['jest', summary.passed]),
    runSuite: async (_, ancestors, summary) => {
      calls.push('suite');
      assert.deepEqual(Array.from(ancestors), []);
      summary.passed = 1;
      summary.tests = [{ seq: 2 }, { seq: 1 }];
      summary.skippedNames = ['skipped'];
      state.__loop.waited += 5;
      state.__tt.concurrent = options.concurrent;
    },
  };
  const context = vm.createContext(state);
  const style = extract('function __ttInstallComputedStyle() {', '\n}\n');
  execute('\n'.repeat(style.line - 1) + style.code, context);
  const run = extract('  async run() {', '\n  },\n};');
  execute('\n'.repeat(run.line - 2) + 'globalThis.__tt = {\n' + run.code, context);
  state.__tt.hasOnly = options.only;
  return { state, calls };
}
test('default startup runs synchronously up to its existing suite await without process', async () => {
  const { state, calls } = runtime({ only: true });
  state.process = undefined;
  const pending = state.__tt.run();
  assert.equal(calls[0], 'style');
  assert.equal(calls.at(-1), 'suite');
  const summary = await pending;
  assert.equal(summary.passed, 1);
  assert.equal(summary.waited_ms, 5);
  assert.deepEqual(Array.from(summary.logs[0]), ['log', 'text', 'owner']);
  assert.equal(calls[1][0], 'only');
  assert.equal(calls[1][3], true);
});
test('opt-in startup waits for its real task before style setup and collection', async () => {
  let release;
  const task = new Promise(resolve => { release = resolve; });
  const { state, calls } = runtime({ task, concurrent: true, jest: true });
  delete state.__ttInstallJsdomComputedStyle;
  const pending = state.__tt.run();
  assert.deepEqual(calls, []);
  release();
  const summary = await pending;
  assert.deepEqual(Array.from(summary.tests, item => item.seq), [1, 2]);
  assert.deepEqual(calls, ['suite', ['jest', 1]]);
});
test('empty suite behavior stays unchanged with and without passWithNoTests', async () => {
  const rejected = runtime({ empty: true });
  const summary = await rejected.state.__tt.run();
  assert.equal(summary.failures.length, 1);
  assert.match(summary.failures[0], /No test suite found/);
  assert.deepEqual(rejected.calls, ['style']);
  const allowed = runtime({ empty: true, allowEmpty: true });
  assert.equal((await allowed.state.__tt.run()).passed, 1);
});
test('Response status wiring selects strict host mode and preserves disabled coercion', () => {
  const helper = fileURLToPath(new URL('../src/plugin_mocks_runtime.js', import.meta.url));
  const state = { __TT_FETCH_MOCK: false };
  const context = vm.createContext(state);
  new vm.Script(readFileSync(helper, 'utf8'), { filename: helper }).runInContext(context);
  const status = extract('  const __responseStatus = ', '\n');
  execute('\n'.repeat(status.line - 1) + status.code + '\nglobalThis.status = __responseStatus;', context);
  assert.equal(state.status({ status: 999 }), 999);
  assert.equal(state.status({ status: 0 }), 200);
  assert.equal(state.status(undefined), 200);
  state.__TT_FETCH_MOCK = true;
  assert.equal(state.status({ status: 201 }), 201);
  assert.throws(() => state.status({ status: 999 }), /200 to 599/);
});

function errorSnapshotMatchers(actual, promise, jest, writes) {
  const context = vm.createContext({
    actual, promise, __ttJestProject: jest, localExpect: undefined, owner: undefined,
    makeExpect(value) {
      return {
        toMatchSnapshot: hint => writes.push(['file', value, hint]),
        toMatchInlineSnapshot: (expected, _props, _hint, name) => writes.push([name, value, expected]),
      };
    },
  });
  const helper = extract('function __throwSnapshotValue(', '\n}\n');
  execute('\n'.repeat(helper.line - 1) + helper.code, context);
  const methods = extract('    toThrowErrorMatchingSnapshot(hint) {', '\n    },\n    toHaveLength');
  const body = methods.code.slice(0, -'    toHaveLength'.length);
  execute('\n'.repeat(methods.line - 2) + 'globalThis.matchers = {\n' + body + '};', context);
  return context.matchers;
}

test('error snapshots never record non-throwing callbacks or bare values', () => {
  const writes = [];
  let calls = 0;
  const regular = errorSnapshotMatchers(() => { calls++; return 42; }, '', false, writes);
  assert.throws(() => regular.toThrowErrorMatchingSnapshot(), /snapshot function didn't throw/);
  assert.throws(() => regular.toThrowErrorMatchingInlineSnapshot('undefined'), /snapshot function didn't throw/);
  assert.equal(calls, 2);
  const invalid = errorSnapshotMatchers(42, '', false, writes);
  assert.throws(() => invalid.toThrowErrorMatchingInlineSnapshot('42'), /expected must be a function, received number/);
  const jest = errorSnapshotMatchers(() => { throw undefined; }, '', true, writes);
  assert.throws(() => jest.toThrowErrorMatchingSnapshot(), /Received function did not throw/);
  assert.deepEqual(writes, []);
});

test('error snapshots preserve thrown values and promise rejection reasons', () => {
  const writes = [];
  const error = new Error('boom');
  errorSnapshotMatchers(() => { throw error; }, '', true, writes).toThrowErrorMatchingSnapshot('hint');
  errorSnapshotMatchers(() => { throw undefined; }, '', false, writes).toThrowErrorMatchingInlineSnapshot('undefined');
  errorSnapshotMatchers(error, 'rejects', false, writes).toThrowErrorMatchingInlineSnapshot('[Error: boom]');
  assert.deepEqual(writes, [
    ['file', error, 'hint'],
    ['toThrowErrorMatchingInlineSnapshot', undefined, 'undefined'],
    ['toThrowErrorMatchingInlineSnapshot', error, '[Error: boom]'],
  ]);
});
