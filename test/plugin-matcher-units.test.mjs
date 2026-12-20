import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const EXPECT_PATH = path.join(ROOT, 'src/plugin_matcher_expect.js');
const SNAPSHOT_PATH = path.join(ROOT, 'src/plugin_emotion_snapshots.js');
const EXPECT_SOURCE = fs.readFileSync(EXPECT_PATH, 'utf8');
const SNAPSHOT_SOURCE = fs.readFileSync(SNAPSHOT_PATH, 'utf8');
function matcherContext(active = false) {
  const context = vm.createContext({ __TT_MATCHER_PLUGIN_CAPTURES: active, __ttPluginExpect: { marker: 'private' } });
  new vm.Script(EXPECT_SOURCE, { filename: EXPECT_PATH }).runInContext(context);
  return context;
}
function snapshotContext(overrides = {}) {
  const serializers = [];
  const descriptor = { name: 'real serializer factory result' };
  const context = vm.createContext({
    __ttPinnedMatcherInstalled: {},
    __ttPluginExpect: { addSnapshotSerializer(value) { serializers.push(value); } },
    __ttPinnedEmotionSerializer() { return descriptor; },
    ...overrides,
  });
  return { context, serializers, descriptor };
}
function runSnapshot(context) {
  new vm.Script(SNAPSHOT_SOURCE, { filename: SNAPSHOT_PATH }).runInContext(context);
}

test('visible framework expect avoids reading the capture flag', () => {
  const context = matcherContext();
  Object.defineProperty(context, '__TT_MATCHER_PLUGIN_CAPTURES', { get() { throw new Error('must not inspect capture flag'); } });
  context.expect = { marker: 'visible' };
  assert.equal(context.__ttMatcherExpect(), context.expect);
});

test('hidden framework remains unavailable when host capture is disabled', () => {
  const context = matcherContext(false);
  assert.equal(context.__ttMatcherExpect(), undefined);
  context.process = { env: { TURBO_JEST_DOM: '1' } };
  assert.equal(context.__ttMatcherExpect(), undefined);
});

test('enabled host capture survives a missing guest process or changed env', () => {
  const context = matcherContext(true);
  assert.equal(context.process, undefined);
  assert.equal(context.__ttMatcherExpect(), context.__ttPluginExpect);
  context.process = { env: { TURBO_JEST_DOM: '0' } };
  assert.equal(context.__ttMatcherExpect(), context.__ttPluginExpect);
  context.process = undefined;
  assert.equal(context.__ttMatcherExpect(), context.__ttPluginExpect);
  context.expect = { marker: 'visible' };
  assert.equal(context.__ttMatcherExpect(), context.expect);
});

test('framework captures keep expect, vi and jest hidden and stable', () => {
  const filename = path.join(ROOT, 'src/plugin_framework_capture.js');
  const values = { expect: { marker: 'expect' }, vi: { marker: 'vi' }, jest: { marker: 'jest' } };
  const context = vm.createContext({ ...values });
  new vm.Script(fs.readFileSync(filename, 'utf8'), { filename }).runInContext(context);
  context.expect = context.vi = context.jest = undefined;
  for (const [name, value] of Object.entries(values)) {
    const descriptor = Object.getOwnPropertyDescriptor(context, '__ttPlugin' + name[0].toUpperCase() + name.slice(1));
    assert.equal(descriptor.value, value);
    assert.equal(descriptor.enumerable, false);
    assert.equal(descriptor.writable, false);
  }
});

test('Emotion registers exactly one serializer with the private framework API', () => {
  const { context, serializers, descriptor } = snapshotContext();
  Object.defineProperty(context, 'expect', { get() { throw new Error('public expect must not be read'); } });
  runSnapshot(context);
  assert.deepEqual(serializers, [descriptor]);
  assert.equal(context.__ttPinnedMatcherInstalled.emotionSnapshots, true);
  context.__ttPinnedEmotionSerializer = () => { throw new Error('must not reinstall'); };
  runSnapshot(context);
  assert.deepEqual(serializers, [descriptor]);
});

test('Emotion can use an existing visible framework API', () => {
  const calls = [];
  const { context, descriptor } = snapshotContext({
    __ttPluginExpect: undefined,
    expect: { addSnapshotSerializer(value) { calls.push(value); } },
  });
  runSnapshot(context);
  assert.deepEqual(calls, [descriptor]);
});

test('already registered Emotion snapshots do not access the factory or API', () => {
  const { context } = snapshotContext({ __ttPinnedMatcherInstalled: { emotionSnapshots: true } });
  Object.defineProperty(context, '__ttPluginExpect', { get() { throw new Error('already installed'); } });
  Object.defineProperty(context, '__ttPinnedEmotionSerializer', { get() { throw new Error('already installed'); } });
  assert.doesNotThrow(() => runSnapshot(context));
});

test('missing prerequisites produce errors without recording a false installation', () => {
  const missingState = snapshotContext({ __ttPinnedMatcherInstalled: undefined });
  assert.throws(() => runSnapshot(missingState.context), /emotionSnapshots/);
  const missingApi = snapshotContext({ __ttPluginExpect: undefined });
  assert.throws(() => runSnapshot(missingApi.context), /addSnapshotSerializer/);
  assert.equal(missingApi.context.__ttPinnedMatcherInstalled.emotionSnapshots, undefined);
});

test('factory and registration failures stay visible and can be retried', () => {
  const sentinel = new Error('factory rejected');
  const { context, serializers, descriptor } = snapshotContext({
    __ttPinnedEmotionSerializer() { throw sentinel; },
  });
  assert.throws(() => runSnapshot(context), error => error === sentinel);
  assert.equal(context.__ttPinnedMatcherInstalled.emotionSnapshots, undefined);
  context.__ttPinnedEmotionSerializer = () => descriptor;
  const register = context.__ttPluginExpect.addSnapshotSerializer;
  context.__ttPluginExpect.addSnapshotSerializer = () => { throw new Error('registration rejected'); };
  assert.throws(() => runSnapshot(context), /registration rejected/);
  assert.equal(context.__ttPinnedMatcherInstalled.emotionSnapshots, undefined);
  context.__ttPluginExpect.addSnapshotSerializer = register;
  runSnapshot(context);
  assert.deepEqual(serializers, [descriptor]);
});

const INSTALL_PATH = path.join(ROOT, 'src/plugin_matcher_install.js');
const INSTALL_SOURCE = fs.readFileSync(INSTALL_PATH, 'utf8');
function installContext(overrides = {}) {
  const calls = [];
  const api = {
    extend(module) { calls.push(['extend', module]); },
    addSnapshotSerializer(plugin) { calls.push(['serializer', plugin]); },
  };
  const context = vm.createContext({ __ttPluginExpect: api, ...overrides });
  new vm.Script(INSTALL_SOURCE, { filename: INSTALL_PATH }).runInContext(context);
  return { context, calls, api };
}

test('matcher loader creates state once and preserves the existing state object', () => {
  const { context } = installContext();
  let loads = 0;
  assert.equal(Object.getOwnPropertyDescriptor(context, '__ttLoadPinnedMatcher').enumerable, false);
  assert.equal(Object.getOwnPropertyDescriptor(context, '__ttExtendPinnedMatchers').enumerable, false);
  context.__ttLoadPinnedMatcher('dom', () => { loads++; });
  const state = context.__ttPinnedMatcherInstalled;
  assert.equal(Object.getPrototypeOf(state), null);
  assert.equal(state.dom, true);
  context.__ttLoadPinnedMatcher('dom', () => { throw new Error('must not reload'); });
  context.__ttLoadPinnedMatcher('extended', () => { loads++; });
  assert.equal(context.__ttPinnedMatcherInstalled, state);
  assert.equal(loads, 2);
});

test('matcher loader leaves a failed install retryable', () => {
  const { context } = installContext({ __ttPinnedMatcherInstalled: {} });
  const error = new Error('load refused');
  assert.throws(() => context.__ttLoadPinnedMatcher('dom', () => { throw error; }), actual => actual === error);
  assert.equal(context.__ttPinnedMatcherInstalled.dom, undefined);
  context.__ttLoadPinnedMatcher('dom', () => {});
  assert.equal(context.__ttPinnedMatcherInstalled.dom, true);
});

test('DOM and extended registration use the private API without touching public expect', () => {
  const { context, calls } = installContext();
  Object.defineProperty(context, 'expect', { get() { throw new Error('must not read public expect'); } });
  const dom = { matcherFamily: 'DOM metadata fixture' };
  const extended = { matcherFamily: 'extended metadata fixture' };
  context.__ttExtendPinnedMatchers('dom', dom, undefined);
  context.__ttExtendPinnedMatchers('extended', extended, undefined);
  assert.deepEqual(calls, [['extend', dom], ['extend', extended]]);
  assert.equal(context.__ttPinnedEmotionSerializer, undefined);
});

test('Emotion registers its actual factory and DOM plugins in order', () => {
  const { context, calls } = installContext();
  const module = { matchers: { marker: 'style matcher metadata' }, createSerializer() {} };
  const plugins = { DOMElement: { marker: 'element' }, DOMCollection: { marker: 'collection' } };
  context.__ttExtendPinnedMatchers('emotion', module, plugins);
  assert.deepEqual(calls, [['extend', module.matchers], ['serializer', plugins.DOMElement], ['serializer', plugins.DOMCollection]]);
  assert.equal(context.__ttPinnedEmotionSerializer, module.createSerializer);
  assert.equal(Object.getOwnPropertyDescriptor(context, '__ttPinnedEmotionSerializer').enumerable, false);
});

test('registration can fall back to a visible framework API', () => {
  const calls = [];
  const { context } = installContext({ __ttPluginExpect: undefined, expect: { extend(value) { calls.push(value); } } });
  const module = { marker: 'visible API metadata' };
  context.__ttExtendPinnedMatchers('dom', module, undefined);
  assert.deepEqual(calls, [module]);
});

test('registration and missing prerequisites propagate instead of marking success', () => {
  const sentinel = new Error('registration denied');
  const { context } = installContext({ __ttPluginExpect: { extend() { throw sentinel; } } });
  assert.throws(() => context.__ttLoadPinnedMatcher('dom', () => {
    context.__ttExtendPinnedMatchers('dom', {}, undefined);
  }), error => error === sentinel);
  assert.equal(context.__ttPinnedMatcherInstalled.dom, undefined);
  const missing = installContext({ __ttPluginExpect: undefined }).context;
  assert.throws(() => missing.__ttExtendPinnedMatchers('dom', {}, undefined), /extend/);
});
