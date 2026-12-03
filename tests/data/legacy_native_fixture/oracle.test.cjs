'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const addon = require('./index.cjs');
test('NAN asynchronous success returns through Node event loop', async () => {
  let returned = false;
  const result = new Promise((resolve, reject) => addon.asyncValue(42, (error, value) => {
    if (!returned) return reject(new Error('callback was synchronous'));
    if (error) reject(error); else resolve(value);
  }));
  returned = true;
  assert.equal(await result, 42);
});
test('NAN asynchronous native failure', async () => {
  await assert.rejects(new Promise((resolve, reject) => addon.asyncError(error => error ? reject(error) : resolve())), /native async failure/);
});
test('synchronous callback return, exception, and reentrancy', () => {
  assert.equal(addon.callCallback(value => addon.echo(value + 1), 4), 5);
  assert.throws(() => addon.callCallback(() => { throw new Error('guest failure'); }, 0), /guest failure/);
  assert.equal(addon.echo(11), 11);
});
test('callback receiver matches argument identity', () => {
  const value = { value: 3 };
  assert.equal(addon.callCallback(function (arg) { return this === arg; }, value, value), true);
});
test('native objects retain cycles, methods, descriptors and mutation', () => {
  const value = addon.createObject();
  assert.equal(value.self, value);
  assert.equal(value.receiver(), value);
  assert.equal(value.echo(value), value);
  assert.equal(value.hidden, 9);
  assert.equal(Object.keys(value).includes('hidden'), false);
  assert.equal(Object.getOwnPropertyDescriptor(value, 'hidden').enumerable, false);
  value.value = 12;
  assert.equal(value.receiver().value, 12);
});
test('native input validation', () => {
  assert.throws(() => addon.asyncValue('wrong', () => {}), /asyncValue/);
  assert.throws(() => addon.asyncError(0), /asyncError/);
  assert.throws(() => addon.callCallback(0, 1), /callCallback/);
});
test('Node rejects actual mismatched legacy module registration ABI', () => {
  assert.throws(() => require('./build/Release/legacy_bad_abi.node'), /NODE_MODULE_VERSION 1/);
});
