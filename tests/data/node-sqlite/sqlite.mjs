// node:sqlite through ESM `import`.
import { it, expect } from 'vitest';
import sqlite, { DatabaseSync } from 'node:sqlite';
import * as everything from 'node:sqlite';

it('default, named and namespace imports are the same module', () => {
  expect(sqlite.DatabaseSync).toBe(DatabaseSync);
  expect(everything.DatabaseSync).toBe(DatabaseSync);
  const db = new DatabaseSync(':memory:');
  expect(db.prepare('SELECT ? AS v').get('esm').v).toBe('esm');
});

it('the bare name is not a builtin', async () => {
  await expect(import('sqlite')).rejects.toThrow();
});
