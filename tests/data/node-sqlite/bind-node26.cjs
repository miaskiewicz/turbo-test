// Node 26.10 also binds `undefined` as NULL.
const { it, expect } = require('vitest');
const { DatabaseSync } = require('node:sqlite');

it('--node-features 26 binds booleans, ArrayBuffers and undefined', () => {
  expect(globalThis.__ttNodeFeatures).toBe(26);
  const statement = new DatabaseSync(':memory:').prepare('SELECT ? AS v');
  expect(statement.get(true).v).toBe(1);
  expect(statement.get(undefined).v).toBe(null);
  expect(Array.from(statement.get(new Uint8Array([5, 6]).buffer).v)).toEqual([5, 6]);
  expect(Array.from(statement.get(new Uint8Array([5, 6])).v)).toEqual([5, 6]);
});
