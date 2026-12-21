// Node 24.21 binds booleans as 1/0 and ArrayBuffers as blobs; `undefined` waits for Node 26.10.
const { it, expect } = require('vitest');
const { DatabaseSync } = require('node:sqlite');

it('--node-features 24 binds booleans and ArrayBuffers, not undefined', () => {
  expect(globalThis.__ttNodeFeatures).toBe(24);
  const statement = new DatabaseSync(':memory:').prepare('SELECT ? AS v');
  expect(statement.get(true).v).toBe(1);
  expect(statement.get(false).v).toBe(0);
  expect(Array.from(statement.get(new Uint8Array([5, 6]).buffer).v)).toEqual([5, 6]);
  expect(() => statement.get(undefined)).toThrow('Provided value cannot be bound to SQLite parameter 1.');
});
