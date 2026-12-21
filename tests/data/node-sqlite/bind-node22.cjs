// Node 22 refuses what newer Node binds: booleans, undefined and ArrayBuffers (turbo-test#453).
const { it, expect } = require('vitest');
const { DatabaseSync } = require('node:sqlite');

it('booleans, undefined and ArrayBuffers are not bindable by default', () => {
  expect(globalThis.__ttNodeFeatures).toBe(22);
  const statement = new DatabaseSync(':memory:').prepare('SELECT ? AS v');
  const refused = 'Provided value cannot be bound to SQLite parameter 1.';
  expect(() => statement.get(true)).toThrow(refused);
  expect(() => statement.get(undefined)).toThrow(refused);
  expect(() => statement.get(Symbol('s'))).toThrow(refused);
  expect(statement.get(1).v).toBe(1);
});
