import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const runtimePath = fileURLToPath(new URL('../src/runtime.js', import.meta.url));
const helperPath = fileURLToPath(new URL('../src/plugin_matcher_expect.js', import.meta.url));
const runtimeSource = readFileSync(runtimePath, 'utf8');
const helperSource = readFileSync(helperPath, 'utf8');

function contextFor(privateExpect) {
  const testers = [];
  const utils = { marker: 'matcher utilities' };
  const equals = () => true;
  const context = vm.createContext({
    __TT_MATCHER_PLUGIN_CAPTURES: true,
    __ttPluginExpect: privateExpect,
    __customTesters: testers,
    __matcherUtilsFull: () => utils,
    __equals: equals,
  });
  new vm.Script(helperSource, { filename: helperPath }).runInContext(context);
  const start = runtimeSource.indexOf('function __matcherState(');
  assert.notEqual(start, -1);
  const finish = runtimeSource.indexOf('\n}\n', start);
  assert.ok(finish > start);
  const line = runtimeSource.slice(0, start).split('\n').length;
  const code = '\n'.repeat(line - 1) + runtimeSource.slice(start, finish + 3);
  const instrument = globalThis.__turboInstrumentFragment;
  new vm.Script(instrument ? instrument(code, runtimePath) : code, { filename: runtimePath }).runInContext(context);
  return { context, testers, utils, equals };
}

test('matcher state uses a local expect without reading the hidden global fallback', () => {
  const state = contextFor(undefined);
  Object.defineProperty(state.context, '__ttPluginExpect', { get() { throw new Error('must not read global fallback'); } });
  let calls = 0;
  const local = { getState() {
    calls++;
    assert.equal(this, local);
    return { marker: 'local state', assertionCalls: 7, promise: 'old', isNot: 'old' };
  } };
  const result = state.context.__matcherState(true, 'resolves', local);
  assert.equal(calls, 1);
  assert.equal(result.marker, 'local state');
  assert.equal(result.assertionCalls, 7);
  assert.equal(result.isNot, true);
  assert.equal(result.promise, 'resolves');
  assert.equal(result.customTesters, state.testers);
  assert.equal(result.utils, state.utils);
  assert.equal(result.equals, state.equals);
  assert.equal(result.soft, undefined);
  assert.equal(result.poll, undefined);
});

test('matcher state falls back to the captured framework and keeps suppression lists isolated', () => {
  let calls = 0;
  const framework = { getState() {
    calls++;
    assert.equal(this, framework);
    return { marker: 'captured framework', assertionCalls: 3 };
  } };
  const { context } = contextFor(framework);
  assert.equal(context.expect, undefined);
  assert.equal(context.process, undefined);
  const first = context.__matcherState(undefined, '', undefined);
  const second = context.__matcherState(false, 'rejects', undefined);
  assert.equal(calls, 2);
  assert.equal(first.marker, 'captured framework');
  assert.equal(first.assertionCalls, 3);
  assert.equal(first.isNot, undefined);
  assert.equal(first.promise, '');
  assert.equal(second.isNot, false);
  assert.equal(second.promise, 'rejects');
  first.suppressedErrors.push(new Error('one assertion'));
  assert.equal(second.suppressedErrors.length, 0);
  assert.notEqual(first.suppressedErrors, second.suppressedErrors);
});
