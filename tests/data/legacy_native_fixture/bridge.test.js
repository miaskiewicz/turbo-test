import { test, expect } from 'vitest';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const addon = require('legacy-native-fixture');

test('runs a real NAN AsyncWorker and propagates errors', async () => {
  const value = await new Promise((resolve, reject) => {
    addon.asyncValue(42, (error, value) => error ? reject(error) : resolve(value));
  });
  expect(value).toBe(42);
  await expect(new Promise((resolve, reject) => {
    addon.asyncError(error => error ? reject(error) : resolve());
  })).rejects.toThrow('native async failure');
});
test('returns synchronous callback values and reenters native code', () => {
  expect(addon.callCallback(value => addon.echo(value + 1), 4)).toBe(5);
  expect(() => addon.callCallback(() => { throw new Error('guest failure'); }, 0)).toThrow('guest failure');
  expect(addon.echo(11)).toBe(11);
});
test('preserves local callback receiver identity', () => {
  const value = { value: 3 };
  expect(addon.callCallback(function (arg) { return this === arg; }, value, value)).toBe(true);
});
test('reflects genuine native object cycles, methods, and properties', () => {
  const value = addon.createObject();
  expect(value.self).toBe(value);
  expect(value.receiver()).toBe(value);
  expect(value.echo(value)).toBe(value);
  expect(value.hidden).toBe(9);
  expect(Object.keys(value).includes('hidden')).toBe(false);
  expect(Object.getOwnPropertyDescriptor(value, 'hidden').enumerable).toBe(false);
  value.value = 12;
  expect(value.receiver().value).toBe(12);
});
